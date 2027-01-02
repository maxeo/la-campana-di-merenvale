//! Chi fa che cosa e quando: installa il gioco, tiene i suoi contenuti, cerca le versioni nuove e lo apre.
//! Un lavoro per volta sul programma; immagini, suoni, voci e storia hanno i loro (app/src).
use crate::attivita::{Attivita, Esito};
use crate::contenuti::Contenuti;
use crate::deposito::{Deposito, Versione};
use crate::novita::{Installatore, Novita, Pacco};
use crate::pacchetto::{self, Pacchetto};
use crate::pacco::{sistema, Carta, Guasto, Uscita};
use crate::partite;
use semver::Version;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// Quanto si aspetta che il gioco dia segno di vita. Oltre, se è ancora aperto, è solo lento.
const PAZIENZA: Duration = Duration::from_secs(60);

pub struct Posti {
    /// La cartella dei dati che Windows non porta da un computer all'altro: contenuti, storia, programma.
    pub pesanti: PathBuf,
    pub salvataggi: PathBuf,
    /// Dove sta il pacco del gioco arrivato con l'installatore.
    pub di_casa: PathBuf,
}
pub struct Rete {
    /// `proprietario/nome`.
    pub deposito: String,
    pub chiave: String,
    /// Solo nelle prove: un GitHub finto su questo computer.
    pub finto: Option<String>,
}
impl Rete {
    fn uscite(&self) -> String {
        format!("{}/{}/releases/download/", self.finto.as_deref().unwrap_or("https://github.com"), self.deposito)
    }
    fn uscita(&self, v: &Version) -> Uscita {
        Uscita { base: format!("{}v{v}/", self.uscite()), prova: self.finto.is_some() }
    }
}

/// Il gioco installato e ciò che gli serve, coi moduli che usa lui.
struct Mondo {
    versione: Versione,
    contenuti: Arc<Contenuti>,
    storia: Arc<Pacchetto>,
}
/// Ciò che la Release più nuova ha per questo computer e qui non c'è ancora.
#[derive(Clone)]
struct Nuova {
    uscita: Version,
    gioco: Option<Carta>,
    launcher: Option<Carta>,
}
#[derive(Default)]
struct Dentro {
    /// Vuoto, `prepara`, `scarica`, `installa`, `launcher`, `verifica`, `apre`.
    lavoro: &'static str,
    corsa: (u64, u64),
    /// L'ultima cosa da dire a chi gioca, e se è un guaio.
    detto: String,
    male: bool,
    /// La ricerca di versioni nuove, che non occupa il turno: `mai`, `corso`, `bene`, `male` e allora perché.
    cercato: &'static str,
    perche: String,
    mondo: Option<Arc<Mondo>>,
    novita: Option<Arc<Novita>>,
    nuova: Option<Nuova>,
    partita: Option<String>,
    /// Il gioco era aperto all'ultima occhiata.
    aperto: bool,
}
pub struct Direttore {
    mia: Version,
    posti: Posti,
    rete: Rete,
    deposito: Deposito,
    attivita: Arc<Attivita>,
    installatore: Box<dyn Installatore>,
    dentro: Mutex<Dentro>,
    annulla: AtomicBool,
}

impl Direttore {
    pub fn nuovo(mia: Version, posti: Posti, rete: Rete, installatore: Box<dyn Installatore>) -> Direttore {
        let deposito = Deposito::nuovo(posti.pesanti.join("gioco"));
        Direttore { mia, posti, rete, deposito, attivita: Arc::default(), installatore, dentro: Mutex::new(Dentro { cercato: "mai", ..Dentro::default() }), annulla: AtomicBool::new(false) }
    }
    fn dentro(&self) -> MutexGuard<'_, Dentro> {
        self.dentro.lock().unwrap_or_else(|e| e.into_inner())
    }
    /// Prende il turno per un lavoro. Falso: ce n'è già uno.
    fn comincia(&self, lavoro: &'static str) -> bool {
        let mut d = self.dentro();
        let libero = d.lavoro.is_empty();
        if libero {
            (d.lavoro, d.corsa, d.detto, d.male) = (lavoro, (0, 0), String::new(), false);
            self.annulla.store(false, Ordering::SeqCst);
        }
        libero
    }
    fn finisci(&self, detto: impl Into<String>, male: bool) {
        let mut d = self.dentro();
        (d.lavoro, d.corsa, d.detto, d.male) = ("", (0, 0), detto.into(), male);
    }
    fn avanza(&self, fatti: u64, totale: u64) {
        self.dentro().corsa = (fatti, totale);
    }
    fn mondo(&self) -> Option<Arc<Mondo>> {
        self.dentro().mondo.clone()
    }
    fn fermo(&self) -> bool {
        self.annulla.load(Ordering::SeqCst)
    }

    /// Rilegge dal disco che gioco c'è, e con lui i contenuti e la storia che vuole.
    fn apri_mondo(&self) -> Option<Arc<Mondo>> {
        let versione = self.deposito.attuale();
        let mondo = versione.and_then(|versione| {
            let radice = versione.cartella.join("avventura");
            let elenco = archivi::Elenco::leggi(&std::fs::read(radice.join("contenuti.json")).ok()?).ok()?;
            let contenuti = Arc::new(Contenuti::nuovi(&self.posti.pesanti.join("contenuti"), elenco, self.rete.uscite(), self.attivita.clone()));
            let cartella = self.posti.pesanti.join("storia");
            // qui si guarda solo che numero c'è: quale storia va bene lo decide il gioco quando si apre
            let scaricata = std::fs::read_dir(&cartella).into_iter().flatten().flatten().filter_map(|f| f.file_name().to_str()?.strip_prefix('v')?.parse().ok()).max().unwrap_or(0);
            let numero = pacchetto::di_base(&radice).max(scaricata);
            let storia = Arc::new(Pacchetto::nuovo(cartella, self.rete.uscite(), self.rete.chiave.clone(), versione.numero.clone(), numero, self.attivita.clone()));
            Some(Arc::new(Mondo { versione, contenuti, storia }))
        });
        let numero = mondo.as_ref().map_or(Version::new(0, 0, 0), |m| m.versione.numero.clone());
        let novita = Arc::new(Novita::nuove(self.rete.deposito.clone(), self.rete.chiave.clone(), numero, self.deposito.scaricati(), self.rete.finto.clone(), None, self.attivita.clone()));
        let mut d = self.dentro();
        (d.mondo, d.novita) = (mondo.clone(), Some(novita));
        mondo
    }
    /// All'apertura: via i resti, il gioco arrivato con l'installatore se è più nuovo, e si guarda che cosa c'è.
    pub fn prepara(self: &Arc<Self>) {
        if !self.comincia("prepara") {
            return;
        }
        let m = self.clone();
        std::thread::spawn(move || {
            m.deposito.pulisci();
            // l'installatore con cui la 0.1 è arrivata fin qui
            let _ = std::fs::remove_dir_all(m.posti.pesanti.join("aggiornamento"));
            let detto = m.di_casa();
            m.apri_mondo();
            m.dentro().partita = partite::ultima(&m.posti.salvataggi);
            let male = detto.is_some();
            m.finisci(detto.unwrap_or_default(), male);
        });
    }
    /// Il gioco che sta nell'installatore. Dice qualcosa solo se non va.
    fn di_casa(&self) -> Option<String> {
        let testo = std::fs::read_to_string(self.posti.di_casa.join(format!("gioco-{}.json", sistema()))).ok()?;
        let ho = self.deposito.attuale().map(|v| v.numero);
        let esito = Carta::leggi(&testo, "gioco", &self.rete.chiave).and_then(|c| {
            if ho.as_ref().is_some_and(|v| *v >= c.versione) || self.deposito.guasta(&c.versione) || c.launcher > self.mia {
                return Ok(());
            }
            let id = self.attivita.segna(format!("Preparo il gioco {}.", c.versione), Esito::Corso);
            let r = self.deposito.installa(&c, &self.posti.di_casa.join(&c.file), |f| self.avanza(f, c.aperto));
            match &r {
                Ok(_) => self.attivita.finisci(id, format!("Il gioco {} è pronto.", c.versione), Esito::Bene),
                Err(g) => self.attivita.finisci(id, g.detto(), Esito::Male),
            }
            r.map(|_| ())
        });
        match esito {
            // col gioco aperto si aspetta: resta quello che si sta giocando
            Ok(()) | Err(Guasto::Aperto) => None,
            Err(_) if ho.is_some() => Some("Il gioco nuovo non si è installato: resta quello di prima.".into()),
            Err(g) => Some(g.detto().into()),
        }
    }

    /// Cerca versioni nuove del gioco e del launcher, e una storia nuova.
    pub fn cerca(self: &Arc<Self>) {
        let mut d = self.dentro();
        let Some(novita) = d.novita.clone().filter(|_| d.cercato != "corso") else { return };
        (d.cercato, d.perche) = ("corso", String::new());
        drop(d);
        let m = self.clone();
        std::thread::spawn(move || {
            if let Some(w) = m.mondo().filter(|_| !m.deposito.aperto()) {
                w.storia.controlla();
            }
            novita.controlla();
            let s = loop {
                let s = novita.stato();
                if s["stato"] != "controllo" {
                    break s;
                }
                std::thread::sleep(Duration::from_millis(50));
            };
            // dopo un errore di rete «pubblicate» può essere quello di prima: vale lo stesso, ma lo si dice
            let senza = s["detto"].as_str().unwrap_or_default().to_string();
            let ultima = s["pubblicate"][0]["versione"].as_str().and_then(|v| Version::parse(v).ok());
            let bene = s["stato"] == "aggiornato" || s["stato"] == "nuova" && senza.starts_with("C’è");
            let esito = if bene { ultima.map_or(Ok(None), |v| m.confronta(v)) } else { Err(senza) };
            let mut d = m.dentro();
            match esito {
                Ok(n) => (d.nuova, d.cercato) = (n, "bene"),
                Err(e) => (d.cercato, d.perche) = ("male", e),
            }
        });
    }
    /// Che cosa c'è di nuovo nella Release `v` per questo computer.
    fn confronta(&self, v: Version) -> Result<Option<Nuova>, String> {
        let u = self.rete.uscita(&v);
        let carta = |cosa: &str| match u.carta(cosa, &self.rete.chiave) {
            // un elenco vecchio o preso da un'altra Release non vale, anche se firmato
            Ok(c) if c.uscita != v || cosa == "gioco" && c.versione != v => Err(Guasto::Firma),
            Ok(c) => Ok(Some(c)),
            Err(Guasto::Manca) => Ok(None),
            Err(g) => Err(g),
        };
        let prendi = || Ok::<_, Guasto>((carta("gioco")?, carta("launcher")?));
        let (gioco, launcher) = prendi().map_err(|g| {
            if g != Guasto::Rete {
                self.attivita.segna(g.detto(), Esito::Male);
            }
            g.detto().to_string()
        })?;
        let ho = self.mondo().map(|m| m.versione.numero.clone());
        let n = Nuova { uscita: v, gioco: gioco.filter(|c| ho.as_ref().is_none_or(|h| c.versione > *h)), launcher: launcher.filter(|c| c.versione > self.mia) };
        // un gioco che vuole un launcher che non c'è non si può installare
        let n = Nuova { gioco: n.gioco.filter(|c| c.launcher <= self.mia || n.launcher.is_some()), ..n };
        Ok((n.gioco.is_some() || n.launcher.is_some()).then_some(n))
    }

    /// Scarica e installa ciò che c'è di nuovo. Il launcher nuovo ha dentro il gioco nuovo: in quel caso basta lui.
    pub fn aggiorna(self: &Arc<Self>) {
        let Some(n) = self.dentro().nuova.clone() else { return };
        if self.deposito.aperto() {
            let mut d = self.dentro();
            (d.detto, d.male) = (Guasto::Aperto.detto().into(), true);
            return;
        }
        if !self.comincia("scarica") {
            return;
        }
        let m = self.clone();
        std::thread::spawn(move || {
            let id = m.attivita.segna(format!("Scarico la versione {}.", n.uscita), Esito::Corso);
            let r = m.porta(&n);
            let (testo, esito) = match &r {
                Ok(t) => (t.clone(), Esito::Bene),
                Err((t, e)) => (t.clone(), *e),
            };
            m.attivita.finisci(id, testo.clone(), esito);
            if r.is_ok() {
                m.dentro().nuova = None;
                m.apri_mondo();
                m.finisci("", false);
                // da qui le novità si contano sulla versione nuova
                m.cerca();
            } else {
                m.finisci(testo, esito == Esito::Male);
            }
        });
    }
    fn porta(self: &Arc<Self>, n: &Nuova) -> Result<String, (String, Esito)> {
        let guaio = |g: Guasto| (g.detto().to_string(), if matches!(g, Guasto::Rete | Guasto::Annullato | Guasto::Manca | Guasto::Aperto) { Esito::Fermo } else { Esito::Male });
        let c = n.launcher.as_ref().or(n.gioco.as_ref()).expect("c'è qualcosa di nuovo");
        let u = self.rete.uscita(&n.uscita);
        // scaricare e scompattare sono una corsa sola
        let totale = c.byte + c.aperto;
        self.avanza(0, totale);
        let file = u.prendi(c, &self.deposito.scaricati(), |f| self.avanza(f, totale), || self.fermo()).map_err(guaio)?;
        if self.deposito.aperto() {
            return Err(guaio(Guasto::Aperto));
        }
        if n.launcher.is_some() {
            self.dentro().lavoro = "launcher";
            // se riesce il programma si chiude qui dentro
            let elenco = format!("{}latest.json", u.base);
            self.ferma_contenuti();
            self.installatore.installa(Pacco { versione: &n.uscita.to_string(), file: &file, elenco: &elenco }).map_err(|e| (e, Esito::Male))?;
            return Ok("Installazione avviata.".into());
        }
        self.dentro().lavoro = "installa";
        self.ferma_contenuti();
        let v = self.deposito.installa(c, &file, |f| self.avanza(c.byte + f, totale)).map_err(guaio)?;
        let _ = std::fs::remove_file(file);
        Ok(format!("Il gioco è aggiornato alla versione {}.", v.numero))
    }

    /// Aspetta che nessuno stia più scrivendo immagini, suoni, voci e storia.
    fn ferma_contenuti(&self) {
        let Some(w) = self.mondo() else { return };
        w.contenuti.annulla();
        let t = Instant::now();
        while (w.contenuti.stato()["lavora"] == true || w.storia.stato()["lavora"] == true) && t.elapsed() < Duration::from_secs(20) {
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    pub fn scarica(&self) {
        // a gioco aperto i file li scarica lui
        if let Some(w) = self.mondo().filter(|_| !self.deposito.aperto() && self.dentro().lavoro.is_empty()) {
            w.contenuti.scarica();
        }
    }
    pub fn annulla(&self) {
        self.annulla.store(true, Ordering::SeqCst);
        if let Some(w) = self.mondo() {
            w.contenuti.annulla();
        }
    }
    /// Rilegge tutti i file: prima il programma, poi i contenuti.
    pub fn verifica(self: &Arc<Self>) {
        let Some(w) = self.mondo().filter(|_| !self.deposito.aperto()) else { return };
        if w.contenuti.stato()["lavora"] == true || !self.comincia("verifica") {
            return;
        }
        let m = self.clone();
        std::thread::spawn(move || {
            let id = m.attivita.segna("Programma: controllo i file.", Esito::Corso);
            let n = m.deposito.rovinati(&w.versione, |f, t| m.avanza(f, t));
            if n == 0 {
                m.attivita.finisci(id, "Programma: i file sono a posto.", Esito::Bene);
                m.finisci("", false);
            } else {
                let rimesso = m.ripara(&w.versione.numero);
                let (t, e) = if rimesso { ("Programma: c’erano file rovinati e li ho rimessi a posto.", Esito::Bene) } else { ("Programma: ci sono file rovinati. Serve Internet per riscaricarli: riprova.", Esito::Male) };
                m.attivita.finisci(id, t, e);
                m.apri_mondo();
                m.finisci(if rimesso { "" } else { t }, !rimesso);
            }
            if let Some(w) = m.mondo() {
                w.contenuti.verifica();
            }
        });
    }
    /// Rimette la stessa versione, dal pacco dell'installatore o dalla sua Release.
    fn ripara(&self, v: &Version) -> bool {
        let casa = || {
            let c = Carta::leggi(&std::fs::read_to_string(self.posti.di_casa.join(format!("gioco-{}.json", sistema()))).ok()?, "gioco", &self.rete.chiave).ok().filter(|c| c.versione == *v)?;
            self.deposito.installa(&c, &self.posti.di_casa.join(&c.file), |f| self.avanza(f, c.aperto)).ok()
        };
        let fuori = || {
            let u = self.rete.uscita(v);
            let c = u.carta("gioco", &self.rete.chiave).ok().filter(|c| c.versione == *v)?;
            let f = u.prendi(&c, &self.deposito.scaricati(), |f| self.avanza(f, c.byte + c.aperto), || self.fermo()).ok()?;
            self.deposito.installa(&c, &f, |f| self.avanza(c.byte + f, c.byte + c.aperto)).ok()
        };
        casa().or_else(fuori).is_some()
    }

    /// Apre il gioco. `resto`: ciò che manca lo scarica lui mentre si gioca. `chiudi` si chiama quando è aperto per davvero.
    pub fn gioca(self: &Arc<Self>, guida: bool, resto: bool, chiudi: impl FnOnce() + Send + 'static) {
        let Some(w) = self.mondo() else { return };
        // mentre si scarica un aggiornamento si può giocare: lo scaricamento si ferma e riprende un'altra volta
        if self.dentro().lavoro == "scarica" {
            self.annulla.store(true, Ordering::SeqCst);
            let t = Instant::now();
            while !self.dentro().lavoro.is_empty() && t.elapsed() < Duration::from_secs(20) {
                std::thread::sleep(Duration::from_millis(20));
            }
        }
        if !self.comincia("apre") {
            return;
        }
        let m = self.clone();
        std::thread::spawn(move || {
            m.ferma_contenuti();
            let id = m.attivita.segna("Apro il gioco.", Esito::Corso);
            match m.apri(&w.versione, guida, resto) {
                Ok(()) => {
                    m.attivita.finisci(id, "Il gioco è aperto.", Esito::Bene);
                    m.dentro().aperto = true;
                    m.finisci("", false);
                    chiudi();
                }
                Err(e) => {
                    let testo = match m.deposito.torna_indietro(&w.versione.numero) {
                        Some(p) => format!("La versione {} non si è aperta: ho rimesso la {}. Le partite sono a posto.", w.versione.numero, p.numero),
                        None => e,
                    };
                    m.attivita.finisci(id, testo.clone(), Esito::Male);
                    m.apri_mondo();
                    m.finisci(testo, true);
                }
            }
        });
    }
    fn apri(&self, v: &Versione, guida: bool, resto: bool) -> Result<(), String> {
        let chiuso = || "Il gioco non si è aperto. Nella scheda File prova «Controlla i file».".to_string();
        let segno = self.deposito.avviato();
        let gia = self.deposito.aperto();
        let _ = std::fs::remove_file(&segno);
        let mut c = Command::new(&v.eseguibile);
        c.current_dir(&v.cartella).arg("--dal-launcher");
        if guida {
            c.arg("--guida");
        }
        if resto {
            c.arg("--scarica");
        }
        let mut p = c.spawn().map_err(|_| chiuso())?;
        let t = Instant::now();
        loop {
            if segno.exists() {
                self.deposito.bene(&v.numero);
                return Ok(());
            }
            if let Ok(Some(_)) = p.try_wait() {
                // era già aperto: quello nuovo ha solo portato davanti la sua finestra
                return if gia && self.deposito.aperto() { Ok(()) } else { Err(chiuso()) };
            }
            if t.elapsed() > PAZIENZA {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    pub fn pagina(&self, quale: &str) -> Option<String> {
        self.dentro().novita.clone()?.pagina(quale)
    }
    pub fn per_prova(&self) -> bool {
        self.rete.finto.is_some()
    }
    pub fn segna(&self, testo: String, esito: Esito) {
        self.attivita.segna(testo, esito);
    }
    pub fn stato(&self) -> Value {
        let aperto = self.deposito.aperto();
        if !aperto && std::mem::replace(&mut self.dentro().aperto, aperto) {
            // si è appena finito di giocare: nuove voci, un'altra partita, forse un'altra storia
            self.dentro().partita = partite::ultima(&self.posti.salvataggi);
            if self.dentro().lavoro.is_empty() {
                self.apri_mondo();
            }
        }
        self.dentro().aperto = aperto;
        let d = self.dentro();
        let novita = d.novita.as_ref().map(|n| n.stato()).unwrap_or_default();
        let nuova = d.nuova.as_ref().map(|n| {
            let c = n.launcher.as_ref().or(n.gioco.as_ref());
            json!({"versione": n.uscita.to_string(), "byte": c.map(|c| c.byte), "gioco": n.gioco.is_some(), "launcher": n.launcher.is_some(), "guasta": n.launcher.is_none() && self.deposito.guasta(&n.uscita)})
        });
        json!({
            "launcher": self.mia.to_string(), "deposito": format!("github.com/{}", self.rete.deposito),
            "lavoro": d.lavoro, "fatti": d.corsa.0, "totale": d.corsa.1, "detto": d.detto, "male": d.male, "cercato": d.cercato, "perche": d.perche, "aperto": aperto, "partita": d.partita,
            "gioco": d.mondo.as_ref().map(|m| m.versione.numero.to_string()), "nuova": nuova, "pubblicate": novita["pubblicate"],
            "contenuti": d.mondo.as_ref().map(|m| m.contenuti.stato()), "storia": d.mondo.as_ref().map(|m| m.storia.stato()), "attivita": self.attivita.righe(),
        })
    }
}
/// Il pacco del gioco accanto al programma.
pub fn di_casa(risorse: &Path) -> PathBuf {
    risorse.join("pacco")
}
