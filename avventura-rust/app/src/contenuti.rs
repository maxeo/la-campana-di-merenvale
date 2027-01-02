//! Immagini, suoni e voci non stanno nel programma: si scaricano una volta in archivi (crate `contenuti`) e poi valgono senza rete.
//! Si scarica sempre tutto: prima le immagini, senza cui non si gioca, poi musica e voci insieme, mentre si gioca.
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
/// Quanti fili lavorano adesso, e se scaricano o controllano.
#[derive(Default)]
struct Lavori {
    fili: usize,
    scarica: bool,
}
pub struct Contenuti {
    scaffali: Vec<Scaffale>,
    /// Dove stanno le Release, con la barra in fondo.
    base: String,
    attivita: Arc<Attivita>,
    lavori: Mutex<Lavori>,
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
        Contenuti { scaffali, base, attivita, lavori: Mutex::default(), annulla: AtomicBool::new(false), carta: None }
    }
    pub fn con_carta(mut self, carta: Option<Vec<u8>>) -> Contenuti {
        self.carta = carta;
        self
    }
    pub fn stato(&self) -> Value {
        // prima questo: se il lavoro finisce a metà risposta, la pagina lo richiede ancora
        let lavora = self.lavori().fili > 0;
        json!({"lavora": lavora, "gruppi": self.scaffali.iter().map(Scaffale::stato).collect::<Vec<_>>()})
    }
    fn lavori(&self) -> MutexGuard<'_, Lavori> {
        self.lavori.lock().unwrap_or_else(|e| e.into_inner())
    }
    /// Un filo già contato in `lavori`: quando finisce si toglie dal conto, comunque vada.
    fn filo(self: &Arc<Self>, fai: impl FnOnce(&Arc<Contenuti>) + Send + 'static) {
        struct Fine(Arc<Contenuti>);
        impl Drop for Fine {
            fn drop(&mut self) {
                self.0.lavori().fili -= 1;
            }
        }
        let c = Fine(self.clone());
        std::thread::spawn(move || fai(&c.0));
    }
    /// Comincia un lavoro, se non ce n'è già uno.
    fn comincia(self: &Arc<Self>, l: &mut Lavori, scarica: bool, fai: impl FnOnce(&Arc<Contenuti>) + Send + 'static) {
        *l = Lavori { fili: 1, scarica };
        self.annulla.store(false, Ordering::SeqCst);
        for s in &self.scaffali {
            s.dentro().errore = None;
        }
        self.filo(fai);
    }
    /// Il lavoro su un gruppo. `fai` dice la riga per le attività; None: niente da fare. Torna l'errore, se c'è stato.
    fn uno(&self, s: &Scaffale, inizio: &str, fai: impl FnOnce() -> Option<Result<(String, Esito), Errore>>) -> Option<Errore> {
        let id = self.attivita.segna(format!("{}: {inizio}.", s.titolo()), Esito::Corso);
        let Some(r) = fai() else {
            self.attivita.togli(id);
            return None;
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
        self.attivita.finisci(id, testo, esito);
        r.err()
    }
    /// Scarica un gruppo solo; i suoi archivi vanno sempre uno alla volta, nell'ordine dell'elenco.
    fn prendi(&self, i: usize) -> Option<Errore> {
        let s = &self.scaffali[i];
        self.uno(s, "scarico", || {
            let mut d = s.dentro();
            if s.giusti(&d) {
                return None;
            }
            d.corsa = Some(("scarica", s.totale() - s.mancano(), s.totale()));
            drop(d);
            Some(s.scarica(&self.base, &self.annulla).map(|t| (t, Esito::Bene)))
        })
    }
    /// Tutto ciò che manca: prima ciò che serve per giocare, da solo; poi musica e voci insieme, e se una si ferma l'altra continua.
    /// Mentre si scarica, riprova solo i gruppi che si sono fermati.
    pub fn scarica(self: &Arc<Self>) {
        let mut l = self.lavori();
        if l.fili > 0 {
            if l.scarica && !self.annulla.load(Ordering::SeqCst) {
                for (i, s) in self.scaffali.iter().enumerate().filter(|(_, s)| !s.gruppo.obbligatorio) {
                    if s.chiudi().errore.take().is_some() {
                        l.fili += 1;
                        self.filo(move |c| drop(c.prendi(i)));
                    }
                }
            }
            return;
        }
        self.comincia(&mut l, true, |c| {
            let (prima, poi): (Vec<usize>, Vec<usize>) = (0..c.scaffali.len()).partition(|i| c.scaffali[*i].gruppo.obbligatorio);
            // senza le immagini l’audio non serve
            if prima.into_iter().any(|i| c.prendi(i).is_some()) {
                return;
            }
            for i in poi {
                c.lavori().fili += 1;
                c.filo(move |c| drop(c.prendi(i)));
            }
        });
    }
    /// Uno alla volta: qui il lento è il disco.
    pub fn verifica(self: &Arc<Self>) {
        let mut l = self.lavori();
        if l.fili > 0 {
            return;
        }
        self.comincia(&mut l, false, |c| {
            for s in &c.scaffali {
                let e = c.uno(s, "controllo i file", || {
                    s.dentro().corsa = Some(("verifica", 0, s.totale()));
                    Some(s.verifica(&c.annulla))
                });
                if e.is_some_and(|e| matches!(e, Errore::Annullato) || s.gruppo.obbligatorio) {
                    break;
                }
            }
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

    /// Un GitHub finto con immagini, suoni e voci piccoli. `chieste`: nome del gruppo e da che byte.
    /// `insieme`: l'audio risponde solo quando sono arrivate tutte e due le richieste. `manca`: quel gruppo non c'è. `meta`: manda metà file e poi aspetta.
    #[derive(Default)]
    struct Finto {
        chieste: Vec<(String, u64)>,
        insieme: bool,
        manca: &'static str,
        meta: bool,
    }
    fn finto(d: &Path) -> (Arc<Contenuti>, Arc<Mutex<Finto>>) {
        use std::io::{Read, Write};
        for (f, t) in [("img/a.png", "immagine"), ("suoni/suoni.json", r#"{"musica":{},"effetti":{}}"#), ("suoni/a.ogg", "suono"), ("voci/indice.json", r#"{"file":{"aaa":[]}}"#), ("voci/aaa.ogg", "voce")] {
            let f = d.join("avventura").join(f);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, t).unwrap();
        }
        let attrezzo = concat!(env!("CARGO_MANIFEST_DIR"), "/../../progetto/attrezzi/contenuti.mjs");
        for g in ["immagini", "suoni", "voci"] {
            let r = std::process::Command::new("node").args([attrezzo, "crea", g]).current_dir(d).env_remove("MERENVALE_VERO").output().unwrap();
            assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
        }
        let elenco = Elenco::leggi(&std::fs::read(d.join("avventura/contenuti.json")).unwrap()).unwrap();
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}/", server.local_addr().unwrap());
        let (stato, zip) = (Arc::new(Mutex::new(Finto::default())), d.join("progetto/lavori/contenuti"));
        let st = stato.clone();
        std::thread::spawn(move || {
            for s in server.incoming() {
                let (mut s, st, zip) = (s.unwrap(), st.clone(), zip.clone());
                std::thread::spawn(move || {
                    let mut b = [0; 4096];
                    let n = s.read(&mut b).unwrap();
                    let q = String::from_utf8_lossy(&b[..n]).to_lowercase();
                    let nome = q.split(' ').nth(1).unwrap().rsplit('/').next().unwrap().to_string();
                    let da = q.split("range: bytes=").nth(1).map_or(0, |r| r.split('-').next().unwrap().parse::<usize>().unwrap());
                    let gruppo = nome.split('-').next().unwrap().to_string();
                    let (insieme, manca, meta) = {
                        let mut f = st.lock().unwrap();
                        f.chieste.push((gruppo.clone(), da as u64));
                        (f.insieme, f.manca == gruppo, f.meta)
                    };
                    if manca {
                        let _ = s.write_all(b"HTTP/1.1 404 No\r\nConnection: close\r\nContent-Length: 0\r\n\r\n");
                        return;
                    }
                    if insieme && gruppo != "immagini" {
                        aspetta(|| ["suoni", "voci"].iter().all(|g| st.lock().unwrap().chieste.iter().any(|c| c.0 == *g)));
                    }
                    let f = std::fs::read(zip.join(nome)).unwrap();
                    let testa = if da > 0 { format!("206 Parte\r\nContent-Range: bytes {da}-{}/{}", f.len() - 1, f.len()) } else { "200 Ok".into() };
                    let _ = s.write_all(format!("HTTP/1.1 {testa}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n", f.len() - da).as_bytes());
                    if meta && gruppo != "immagini" {
                        // un byte ogni tanto, così chi scarica si accorge che si è annullato
                        for b in &f[da..f.len() - 1] {
                            if s.write_all(&[*b]).is_err() {
                                return;
                            }
                            std::thread::sleep(std::time::Duration::from_millis(15));
                        }
                    } else {
                        let _ = s.write_all(&f[da..]);
                    }
                });
            }
        });
        (Arc::new(Contenuti::nuovi(&d.join("dati"), elenco, base, Arc::default())), stato)
    }
    fn aspetta(si: impl Fn() -> bool) {
        let t = std::time::Instant::now();
        while !si() {
            assert!(t.elapsed().as_secs() < 20, "non succede");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
    fn stati(c: &Contenuti) -> Vec<String> {
        c.stato()["gruppi"].as_array().unwrap().iter().map(|g| g["stato"].as_str().unwrap().to_string()).collect()
    }
    fn fermo(c: &Contenuti) -> bool {
        c.stato()["lavora"] == false
    }
    #[test]
    fn musica_e_voci_insieme_dopo_le_immagini() {
        let d = tempfile::tempdir().unwrap();
        let (c, f) = finto(d.path());
        f.lock().unwrap().insieme = true;
        c.scarica();
        c.scarica(); // premere due volte non ne fa partire altri
        aspetta(|| fermo(&c));
        assert_eq!(stati(&c), ["pronti"; 3]);
        let chieste = &f.lock().unwrap().chieste;
        assert!(chieste.len() == 3 && chieste[0].0 == "immagini", "{chieste:?}");
        assert_eq!(c.leggi("suoni/a.ogg").unwrap().unwrap(), b"suono");
        assert_eq!(c.leggi("voci/aaa.ogg").unwrap().unwrap(), b"voce");
    }
    #[test]
    fn se_la_musica_manca_le_voci_continuano_e_si_riprova() {
        let d = tempfile::tempdir().unwrap();
        let (c, f) = finto(d.path());
        f.lock().unwrap().manca = "suoni";
        f.lock().unwrap().meta = true;
        c.scarica();
        let suoni = |c: &Contenuti| c.stato()["gruppi"][1].clone();
        aspetta(|| !suoni(&c)["errore"].is_null() && f.lock().unwrap().chieste.iter().any(|c| c.0 == "voci"));
        assert!(!fermo(&c), "le voci continuano");
        // mentre arrivano le voci si riprova la musica, che si può usare subito
        f.lock().unwrap().manca = "";
        f.lock().unwrap().meta = false;
        c.scarica();
        aspetta(|| suoni(&c)["stato"] == "pronti");
        assert!(!fermo(&c) && suoni(&c)["errore"].is_null() && c.leggi("suoni/a.ogg").unwrap().is_some());
        assert_eq!(f.lock().unwrap().chieste.iter().filter(|c| c.0 == "voci").count(), 1);
        c.annulla();
        aspetta(|| fermo(&c));
        assert_eq!(stati(&c), ["pronti", "pronti", "assenti"]);
    }
    #[test]
    fn annullati_insieme_riprendono_da_dov_erano() {
        let d = tempfile::tempdir().unwrap();
        let (c, f) = finto(d.path());
        f.lock().unwrap().meta = true;
        c.scarica();
        aspetta(|| (1..3).all(|i| c.stato()["gruppi"][i]["corso"] == "scarica" && c.stato()["gruppi"][i]["fatti"].as_u64() > Some(3)));
        c.annulla();
        aspetta(|| fermo(&c));
        assert_eq!(stati(&c), ["pronti", "assenti", "assenti"]);
        assert!((1..3).all(|i| c.stato()["gruppi"][i]["errore"].is_null()), "annullare non è un errore");
        *f.lock().unwrap() = Finto::default();
        c.scarica();
        aspetta(|| fermo(&c));
        assert_eq!(stati(&c), ["pronti"; 3]);
        let chieste = &f.lock().unwrap().chieste;
        assert!(chieste.len() == 2 && chieste.iter().all(|c| c.1 > 0), "{chieste:?}");
    }
}
