//! Immagini, suoni e voci non stanno nel programma: si scaricano una volta in archivi (crate `contenuti`) e poi valgono senza rete.
//! Si scarica sempre tutto, nell'ordine dell'elenco: prima le immagini, senza cui non si gioca, poi l'audio mentre si gioca.
use crate::attivita::{mega, Attivita, Esito};
use archivi::{aggiorna, controlla, scarta, Elenco, Errore, Gruppo, Pacchetti};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, Once};

pub trait Fonte: Send + Sync {
    /// Un file della pagina, per esempio `img/piazza.jpg`. None: non è di un gruppo. Some(None): lo sarebbe, ma non c'è.
    fn leggi(&self, percorso: &str) -> Option<Option<Vec<u8>>>;
    /// Il gruppo è arrivato, anche se di una versione di prima.
    fn ci_sono(&self, gruppo: &str) -> bool;
}

#[derive(Default)]
struct Dentro {
    /// Quelli che si usano adesso, col gruppo da cui vengono; durante un aggiornamento restano i vecchi.
    aperti: Option<(Arc<Pacchetti>, Arc<Gruppo>)>,
    /// `scarica` o `verifica`, coi byte fatti e totali.
    corsa: Option<(&'static str, u64, u64)>,
    /// Perché l'ultimo lavoro non è riuscito.
    errore: Option<&'static str>,
}
struct Scaffale {
    gruppo: Gruppo,
    cartella: PathBuf,
    dentro: Mutex<Dentro>,
    /// Gli archivi si aprono alla prima domanda, non all'avvio: sono migliaia di file da guardare.
    prima: Once,
}
pub struct Contenuti {
    scaffali: Vec<Scaffale>,
    /// Dove stanno le Release, con la barra in fondo.
    base: String,
    attivita: Arc<Attivita>,
    lavora: AtomicBool,
    annulla: AtomicBool,
    /// La carta dei viaggi di una storia scaricata, al posto di quella del programma.
    carta: Option<Vec<u8>>,
}
fn lungo(f: &Path) -> u64 {
    f.metadata().map_or(0, |m| m.len())
}
fn perche(e: &Errore) -> &'static str {
    match e {
        Errore::Annullato => "",
        Errore::Rete => "Non riesco a scaricare. Controlla la connessione e riprova.",
        Errore::Assenti => "I file non sono ancora stati pubblicati. Riprova più avanti.",
        Errore::Spazio => "Non c’è abbastanza spazio sul disco.",
        Errore::Estraneo => "Il server manda a un indirizzo che non conosco: mi sono fermato.",
        Errore::Corrotto => "I file sono arrivati rovinati. Riprova.",
        Errore::Disco(_) => "Non riesco a scrivere sul disco.",
    }
}
impl Scaffale {
    fn dentro(&self) -> MutexGuard<'_, Dentro> {
        self.prima.call_once(|| self.riapri());
        self.chiudi()
    }
    fn chiudi(&self) -> MutexGuard<'_, Dentro> {
        self.dentro.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn riapri(&self) {
        let aperti = Pacchetti::apri(&self.cartella).ok().map(|(p, g)| (Arc::new(p), Arc::new(g)));
        self.chiudi().aperti = aperti;
    }
    /// Quelli aperti sono di questa versione del gioco.
    fn giusti(&self, d: &Dentro) -> bool {
        d.aperti.as_ref().is_some_and(|(_, g)| g.archivi == self.gruppo.archivi)
    }
    fn totale(&self) -> u64 {
        self.gruppo.archivi.iter().map(|a| a.byte).sum()
    }
    /// I byte ancora da prendere: ciò che è arrivato prima di un'interruzione non si riscarica.
    fn mancano(&self) -> u64 {
        self.gruppo.archivi.iter().map(|a| {
            let f = self.cartella.join(&a.nome);
            if lungo(&f) == a.byte { 0 } else { a.byte.saturating_sub(lungo(&f.with_extension("part"))) }
        }).sum()
    }
    fn stato(&self) -> Value {
        let d = self.dentro();
        let giusti = self.giusti(&d);
        let (corso, fatti, totale) = d.corsa.unwrap_or(("", 0, 0));
        json!({
            "nome": self.gruppo.nome, "obbligatorio": self.gruppo.obbligatorio, "stato": if giusti { "pronti" } else if d.aperti.is_some() { "vecchi" } else { "assenti" },
            "corso": corso, "fatti": fatti, "totale": if corso.is_empty() { self.totale() } else { totale }, "mancano": if giusti { 0 } else { self.mancano() }, "errore": d.errore,
        })
    }
    fn scarica(&self, base: &str, annulla: &AtomicBool) -> Result<String, Errore> {
        aggiorna(&self.gruppo, base, &self.cartella, |f, t| self.chiudi().corsa = Some(("scarica", f, t)), || annulla.load(Ordering::SeqCst))?;
        self.riapri();
        Ok(format!("{}: tutto scaricato e controllato, {}.", self.titolo(), mega(self.totale())))
    }
    /// Rilegge gli archivi che si stanno usando, anche se di una versione di prima. Se qualcosa non va li mette da parte tutti:
    /// si riscarica solo ciò che manca. Dice la riga per le attività.
    fn verifica(&self, annulla: &AtomicBool) -> Result<(String, Esito), Errore> {
        let t = self.titolo();
        let Some(g) = self.dentro().aperti.as_ref().map(|(_, g)| g.clone()) else {
            return Ok((format!("{t}: non ci sono file da controllare. Scaricali."), Esito::Fermo));
        };
        let e = controlla(&g, &self.cartella, |f, t| self.chiudi().corsa = Some(("verifica", f, t)), || annulla.load(Ordering::SeqCst))?;
        let guai = match (e.mancanti.is_empty(), e.rovinati.is_empty()) {
            (true, true) if self.giusti(&self.chiudi()) => return Ok((format!("{t}: i file sono a posto."), Esito::Bene)),
            (true, true) => return Ok((format!("{t}: i file di prima sono a posto, ma ce ne sono di nuovi da scaricare."), Esito::Bene)),
            (false, true) => "mancano dei file",
            (true, false) => "c’erano file rovinati e li ho tolti",
            (false, false) => "mancano dei file, e altri erano rovinati e li ho tolti",
        };
        // prima di toccare il disco: se non si lascia scrivere, qui non risulta comunque niente di pronto
        self.chiudi().aperti = None;
        scarta(&self.cartella, &e.rovinati)?;
        Ok((format!("{t}: {guai}. Scaricali di nuovo."), Esito::Male))
    }
    fn titolo(&self) -> &str {
        match self.gruppo.nome.as_str() {
            "immagini" => "Immagini",
            "suoni" => "Musica ed effetti",
            "voci" => "Voci",
            n => n,
        }
    }
}
impl Contenuti {
    pub fn nuovi(cartella: &Path, elenco: Elenco, base: String, attivita: Arc<Attivita>) -> Contenuti {
        let scaffali = elenco.gruppi.into_iter().map(|g| Scaffale { cartella: cartella.join(&g.nome), gruppo: g, dentro: Mutex::default(), prima: Once::new() }).collect();
        Contenuti { scaffali, base, attivita, lavora: AtomicBool::new(false), annulla: AtomicBool::new(false), carta: None }
    }
    pub fn con_carta(mut self, carta: Option<Vec<u8>>) -> Contenuti {
        self.carta = carta;
        self
    }
    pub fn stato(&self) -> Value {
        // prima questo: se il lavoro finisce a metà risposta, la pagina lo richiede ancora
        let lavora = self.lavora.load(Ordering::SeqCst);
        json!({"lavora": lavora, "gruppi": self.scaffali.iter().map(Scaffale::stato).collect::<Vec<_>>()})
    }
    /// Un lavoro lungo per volta, in un filo suo. `fai` riceve i gruppi uno alla volta e dice la riga per le attività; None: niente da fare.
    fn corri(self: &Arc<Self>, inizio: &'static str, fai: impl Fn(&Contenuti, &Scaffale) -> Option<Result<(String, Esito), Errore>> + Send + 'static) {
        if self.lavora.swap(true, Ordering::SeqCst) {
            return;
        }
        self.annulla.store(false, Ordering::SeqCst);
        for s in &self.scaffali {
            s.dentro().errore = None;
        }
        let c = self.clone();
        std::thread::spawn(move || {
            for s in &c.scaffali {
                let id = c.attivita.segna(format!("{}: {inizio}.", s.titolo()), Esito::Corso);
                let Some(r) = fai(&c, s) else {
                    c.attivita.togli(id);
                    continue;
                };
                let errore = r.as_ref().err().map(perche).filter(|t| !t.is_empty());
                let (testo, esito) = match &r {
                    Ok((t, e)) => (t.clone(), *e),
                    Err(Errore::Annullato) => (format!("{}: fermato. Riprende da dov’era.", s.titolo()), Esito::Fermo),
                    Err(e) => (format!("{}: {}", s.titolo(), perche(e)), if matches!(e, Errore::Rete | Errore::Assenti) { Esito::Fermo } else { Esito::Male }),
                };
                let mut d = s.chiudi();
                (d.corsa, d.errore) = (None, errore);
                drop(d);
                c.attivita.finisci(id, testo, esito);
                // senza rete, o fermato da chi gioca, non ha senso passare al prossimo; e senza le immagini l’audio non serve
                if matches!(r, Err(Errore::Annullato | Errore::Rete | Errore::Spazio)) || r.is_err() && s.gruppo.obbligatorio {
                    break;
                }
            }
            c.lavora.store(false, Ordering::SeqCst);
        });
    }
    /// Tutto ciò che manca.
    pub fn scarica(self: &Arc<Self>) {
        self.corri("scarico", |c, s| {
            let mut d = s.dentro();
            if s.giusti(&d) {
                return None;
            }
            d.corsa = Some(("scarica", s.totale() - s.mancano(), s.totale()));
            drop(d);
            Some(s.scarica(&c.base, &c.annulla).map(|t| (t, Esito::Bene)))
        });
    }
    pub fn verifica(self: &Arc<Self>) {
        self.corri("controllo i file", |c, s| {
            s.dentro().corsa = Some(("verifica", 0, s.totale()));
            Some(s.verifica(&c.annulla))
        });
    }
    pub fn annulla(&self) {
        self.annulla.store(true, Ordering::SeqCst);
    }
}
impl Fonte for Contenuti {
    fn leggi(&self, percorso: &str) -> Option<Option<Vec<u8>>> {
        if let Some(c) = self.carta.as_ref().filter(|_| percorso == "viaggio-carta.json") {
            return Some(Some(c.clone()));
        }
        let s = self.scaffali.iter().find(|s| s.gruppo.suo(percorso))?;
        let aperti = s.dentro().aperti.clone();
        Some(aperti.and_then(|(p, _)| p.leggi(percorso)))
    }
    fn ci_sono(&self, gruppo: &str) -> bool {
        self.scaffali.iter().any(|s| s.gruppo.nome == gruppo && s.dentro().aperti.is_some())
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn prima_le_immagini_e_ognuno_legge_il_suo() {
        let elenco = Elenco::leggi(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../avventura/contenuti.json")).unwrap()).unwrap();
        let d = std::env::temp_dir().join("merenvale-non-esiste");
        let c = Arc::new(Contenuti::nuovi(&d, elenco, "http://127.0.0.1:1/".into(), Arc::default()));
        let s = c.stato();
        assert_eq!(s["gruppi"].as_array().unwrap().iter().map(|g| (g["nome"].as_str().unwrap(), g["obbligatorio"] == true, g["stato"].as_str().unwrap())).collect::<Vec<_>>(), [("immagini", true, "assenti"), ("suoni", false, "assenti"), ("voci", false, "assenti")]);
        assert!(c.leggi("gioco.js").is_none() && c.leggi("img/../capitolo1.json").is_none());
        assert!(c.leggi("img/piazza.jpg").unwrap().is_none() && c.leggi("guida/voci/a.ogg").unwrap().is_none());
    }

    /// Uno scaffale di immagini già piene, fatte con l’attrezzo vero. `novita`: il gioco ne vuole anche altre.
    fn pieno(d: &Path, novita: bool) -> Scaffale {
        let crea = |f: &str| -> Gruppo {
            std::fs::create_dir_all(d.join("avventura/img")).unwrap();
            std::fs::write(d.join("avventura/img").join(f), f).unwrap();
            let attrezzo = concat!(env!("CARGO_MANIFEST_DIR"), "/../../progetto/attrezzi/contenuti.mjs");
            assert!(std::process::Command::new("node").args([attrezzo, "crea", "immagini"]).current_dir(d).env_remove("MERENVALE_VERO").output().unwrap().status.success());
            Elenco::leggi(&std::fs::read(d.join("avventura/contenuti.json")).unwrap()).unwrap().gruppi.remove(0)
        };
        let (mut g, cartella) = (crea("a.png"), d.join("progetto/lavori/contenuti"));
        std::fs::write(cartella.join("elenco.json"), serde_json::to_vec(&g).unwrap()).unwrap();
        if novita {
            g = crea("b.png");
            assert_eq!(g.archivi.len(), 2);
            std::fs::remove_file(cartella.join(&g.archivi[1].nome)).unwrap();
        }
        Scaffale { cartella, gruppo: g, dentro: Mutex::default(), prima: Once::new() }
    }
    fn rovina(f: &Path) {
        let mut b = std::fs::read(f).unwrap();
        b[40] ^= 1;
        std::fs::write(f, b).unwrap();
    }
    #[test]
    fn si_controlla_cio_che_si_usa() {
        let no = AtomicBool::new(false);
        for novita in [false, true] {
            let d = tempfile::tempdir().unwrap();
            let s = pieno(d.path(), novita);
            let f = s.cartella.join(&s.gruppo.archivi[0].nome);
            assert_eq!(s.stato()["stato"], if novita { "vecchi" } else { "pronti" });
            let (t, e) = s.verifica(&no).unwrap();
            assert!(t.contains("a posto") && e == Esito::Bene && t.contains("nuovi") == novita, "{t}");
            rovina(&f);
            let (t, e) = s.verifica(&no).unwrap();
            assert!(t.contains("rovinati") && !t.contains("mancano") && e == Esito::Male, "{t}");
            assert!(!f.exists() && s.stato()["stato"] == "assenti");
            assert!(s.verifica(&no).unwrap().0.contains("non ci sono file"));

            let d = tempfile::tempdir().unwrap();
            let s = pieno(d.path(), novita);
            assert_eq!(s.stato()["stato"], if novita { "vecchi" } else { "pronti" });
            std::fs::remove_file(s.cartella.join(&s.gruppo.archivi[0].nome)).unwrap();
            let (t, e) = s.verifica(&no).unwrap();
            assert!(t.contains("mancano") && !t.contains("rovinati") && e == Esito::Male, "{t}");
            assert_eq!(s.stato()["stato"], "assenti");
        }
    }
    /// Un altro programma tiene il file rovinato e non lo lascia togliere.
    #[cfg(windows)]
    #[test]
    fn se_non_si_toglie_non_si_gioca() {
        use std::os::windows::fs::OpenOptionsExt;
        let d = tempfile::tempdir().unwrap();
        let s = pieno(d.path(), false);
        let f = s.cartella.join(&s.gruppo.archivi[0].nome);
        assert_eq!(s.stato()["stato"], "pronti");
        rovina(&f);
        let tiene = std::fs::File::options().read(true).share_mode(3).open(&f).unwrap();
        assert!(matches!(s.verifica(&AtomicBool::new(false)), Err(Errore::Disco(_))));
        assert_eq!(s.stato()["stato"], "assenti");
        s.riapri(); // come a un nuovo avvio
        assert_eq!(s.stato()["stato"], "assenti");
        drop(tiene);
    }
    #[test]
    fn senza_immagini_non_si_passa_all_audio() {
        use std::io::{Read, Write};
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}/", server.local_addr().unwrap());
        let chieste = Arc::new(Mutex::new(vec![]));
        let c = chieste.clone();
        std::thread::spawn(move || {
            for s in server.incoming() {
                let (mut s, mut b) = (s.unwrap(), [0; 4096]);
                let n = s.read(&mut b).unwrap();
                c.lock().unwrap().push(String::from_utf8_lossy(&b[..n]).lines().next().unwrap_or_default().to_string());
                let _ = s.write_all(b"HTTP/1.1 404 No\r\nConnection: close\r\nContent-Length: 0\r\n\r\n");
            }
        });
        let d = tempfile::tempdir().unwrap();
        let elenco = Elenco::leggi(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../avventura/contenuti.json")).unwrap()).unwrap();
        let c = Arc::new(Contenuti::nuovi(d.path(), elenco, base, Arc::default()));
        for volta in 1..=2 {
            c.scarica();
            while c.stato()["lavora"] == true {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            let l = chieste.lock().unwrap();
            assert!(l.len() == volta && l.iter().all(|r| r.contains("/immagini-")), "{l:?}");
        }
    }
}
