//! Le versioni pubblicate su GitHub e l'aggiornamento del gioco. Si legge soltanto, senza chiavi e senza dire niente di chi gioca.
//! Si controlla quando lo chiede la pagina, e non si installa mai niente da soli.
use crate::attivita::{Attivita, Esito};
use base64::{engine::general_purpose::STANDARD, Engine};
use minisign_verify::{PublicKey, Signature};
use semver::Version;
use serde_json::{json, Value};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

const MASSIMO: u64 = 2 * 1024 * 1024;
/// Il programma pesa pochi mega: un pacco più grande di così non è il nostro.
const PACCO: u64 = 200_000_000;

#[derive(Clone, Debug)]
struct Pubblicata {
    numero: Version,
    data: String,
    note: String,
}
impl Pubblicata {
    fn tag(&self) -> String {
        format!("v{}", self.numero)
    }
}
/// Le versioni del gioco, dalla più nuova. Le altre Release, come quelle delle voci, non sono `v1.2.3` e restano fuori.
fn versioni(v: &Value) -> Vec<Pubblicata> {
    let testo = |r: &Value, k: &str| r[k].as_str().unwrap_or("").to_string();
    let mut l: Vec<_> = v.as_array().into_iter().flatten().filter(|r| r["draft"] != true && r["prerelease"] != true)
        .filter_map(|r| Some(Pubblicata { numero: Version::parse(r["tag_name"].as_str()?.strip_prefix('v')?).ok()?, data: testo(r, "published_at"), note: testo(r, "body") })).collect();
    l.sort_by(|a, b| b.numero.cmp(&a.numero));
    l
}

/// Un aggiornamento scaricato e già controllato.
#[cfg_attr(not(desktop), allow(dead_code))]
pub struct Pacco<'a> {
    pub versione: &'a str,
    pub file: &'a Path,
    /// Il `latest.json` da cui viene.
    pub elenco: &'a str,
}
/// L'ultimo passo, l'unico diverso da un sistema all'altro. Controllare e scaricare sono uguali per tutti.
pub trait Installatore: Send + Sync {
    /// Se riesce, di solito il programma si chiude qui dentro. Altrimenti dice perché a chi gioca.
    fn installa(&self, p: Pacco) -> Result<(), String>;
}

#[derive(Default)]
struct Dentro {
    /// `mai`, `controllo`, `fermo` (non si è potuto sapere), `aggiornato`, `nuova`, `scarica`, `pronto`, `installa`.
    stato: &'static str,
    detto: String,
    pubblicate: Vec<Pubblicata>,
    corsa: (u64, u64),
    /// Il pacco pronto e il suo elenco.
    pacco: Option<(PathBuf, String)>,
    /// L'installazione non è riuscita: resta la pagina della versione.
    rifiutato: bool,
}
pub struct Novita {
    /// `proprietario/nome`, da tauri.conf.json.
    deposito: String,
    /// La chiave pubblica con cui si riconoscono gli aggiornamenti, da tauri.conf.json.
    chiave: String,
    mia: Version,
    /// Dove si tengono i pacchi scaricati.
    cartella: PathBuf,
    /// Solo nelle prove: un GitHub finto su questo computer.
    finto: Option<String>,
    installatore: Option<Box<dyn Installatore>>,
    attivita: Arc<Attivita>,
    dentro: Mutex<Dentro>,
    annulla: AtomicBool,
    /// Il pacco più grande che si accetta, in byte.
    massimo: u64,
}
impl Novita {
    pub fn nuove(deposito: String, chiave: String, mia: Version, cartella: PathBuf, finto: Option<String>, installatore: Option<Box<dyn Installatore>>, attivita: Arc<Attivita>) -> Novita {
        Novita { deposito, chiave, mia, cartella, finto, installatore, attivita, dentro: Mutex::new(Dentro { stato: "mai", ..Dentro::default() }), annulla: AtomicBool::new(false), massimo: PACCO }
    }
    fn dentro(&self) -> MutexGuard<'_, Dentro> {
        self.dentro.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn nuova(&self, d: &Dentro) -> Option<Pubblicata> {
        d.pubblicate.first().filter(|p| p.numero > self.mia).cloned()
    }
    pub fn stato(&self) -> Value {
        let d = self.dentro();
        let intera = |p: &Pubblicata| json!({"versione": p.numero.to_string(), "data": p.data, "note": p.note});
        json!({
            "versione": self.mia.to_string(), "deposito": format!("github.com/{}", self.deposito), "stato": d.stato, "detto": d.detto, "installabile": self.installatore.is_some(), "rifiutato": d.rifiutato, "fatti": d.corsa.0, "totale": d.corsa.1,
            "nuova": self.nuova(&d).as_ref().map(intera), "pubblicate": d.pubblicate.iter().take(10).map(intera).collect::<Vec<_>>(),
        })
    }
    /// L'elenco delle versioni, oppure perché non si può sapere, detto a chi gioca.
    fn chiedi(&self) -> Result<Vec<Pubblicata>, String> {
        let api = self.finto.as_deref().unwrap_or("https://api.github.com");
        let strano = || "GitHub non risponde come dovrebbe. Riprova più tardi.".to_string();
        let mut r = archivi::chiedi(&format!("{api}/repos/{}/releases?per_page=50", self.deposito), 0, self.finto.is_some())
            .map_err(|_| "Non c’è rete: per ora non so se ci sono versioni nuove.".to_string())?;
        let conta = |k: &str| r.headers().get(k).and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<u64>().ok());
        match r.status().as_u16() {
            200 => {}
            404 => return Ok(vec![]), // il deposito non c'è o non è pubblico: per chi gioca non c'è ancora niente di pubblicato
            429 => return Err("GitHub ha ricevuto troppe richieste da questa rete. Riprova fra un’ora.".into()),
            403 if conta("x-ratelimit-remaining") == Some(0) || conta("retry-after").is_some() => return Err("GitHub ha ricevuto troppe richieste da questa rete. Riprova fra un’ora.".into()),
            _ => return Err(strano()),
        }
        let t = r.body_mut().with_config().limit(MASSIMO).read_to_string().map_err(|_| strano())?;
        let v: Value = serde_json::from_str(&t).map_err(|_| strano())?;
        if v.is_array() { Ok(versioni(&v)) } else { Err(strano()) }
    }
    pub fn controlla(self: &Arc<Self>) {
        let mut d = self.dentro();
        if matches!(d.stato, "controllo" | "scarica" | "pronto" | "installa") {
            return;
        }
        (d.stato, d.detto, d.rifiutato) = ("controllo", String::new(), false);
        drop(d);
        let (n, id) = (self.clone(), self.attivita.segna("Cerco versioni nuove del gioco.", Esito::Corso));
        std::thread::spawn(move || {
            let r = n.chiedi();
            let mut d = n.dentro();
            let esito = match r {
                Ok(l) => {
                    d.pubblicate = l;
                    (d.stato, d.detto) = match n.nuova(&d) {
                        Some(p) => ("nuova", format!("C’è la versione {}.", p.numero)),
                        None if d.pubblicate.is_empty() => ("aggiornato", "Non ci sono ancora versioni pubblicate.".into()),
                        None => ("aggiornato", "Hai la versione più nuova.".into()),
                    };
                    Esito::Bene
                }
                Err(e) => {
                    (d.stato, d.detto) = (if n.nuova(&d).is_some() { "nuova" } else { "fermo" }, e);
                    Esito::Fermo
                }
            };
            n.attivita.finisci(id, d.detto.clone(), esito);
        });
    }
    pub fn scarica(self: &Arc<Self>) {
        let mut d = self.dentro();
        let Some(p) = self.nuova(&d).filter(|_| d.stato == "nuova" && self.installatore.is_some()) else { return };
        (d.stato, d.detto, d.corsa, d.rifiutato) = ("scarica", String::new(), (0, 0), false);
        drop(d);
        self.annulla.store(false, Ordering::SeqCst);
        let (n, id) = (self.clone(), self.attivita.segna(format!("Scarico la versione {} del gioco.", p.numero), Esito::Corso));
        std::thread::spawn(move || {
            let r = n.prendi(&p);
            let mut d = n.dentro();
            let (testo, esito) = match r {
                Ok(pacco) => {
                    (d.stato, d.pacco) = ("pronto", Some(pacco));
                    (format!("Versione {} scaricata, con la firma giusta.", p.numero), Esito::Bene)
                }
                Err(g) => {
                    let (t, esito) = g.detto();
                    (d.stato, d.detto, d.rifiutato) = ("nuova", if g == Guasto::Annullato { String::new() } else { t.into() }, g == Guasto::Manca);
                    (t.into(), esito)
                }
            };
            n.attivita.finisci(id, testo, esito);
        });
    }
    pub fn annulla(&self) {
        self.annulla.store(true, Ordering::SeqCst);
    }
    fn prendi(&self, p: &Pubblicata) -> Result<(PathBuf, String), Guasto> {
        let web = self.finto.as_deref().unwrap_or("https://github.com");
        let uscita = format!("{web}/{}/releases/download/{}/", self.deposito, p.tag());
        let elenco = format!("{uscita}latest.json");
        let chiedi = |u: &str, da: u64| archivi::chiedi(u, da, self.finto.is_some()).map_err(|e| if matches!(e, archivi::Errore::Estraneo) { Guasto::Estraneo } else { Guasto::Rete });
        let buona = |r: ureq::http::Response<ureq::Body>| match r.status().as_u16() {
            200 | 206 => Ok(r),
            404 | 410 => Err(Guasto::Manca),
            _ => Err(Guasto::Rete),
        };
        let t = buona(chiedi(&elenco, 0)?)?.body_mut().with_config().limit(MASSIMO).read_to_string().map_err(|_| Guasto::Rete)?;
        let v: Value = serde_json::from_str(&t).map_err(|_| Guasto::Manca)?;
        let sistema = if cfg!(target_os = "macos") { "darwin" } else { std::env::consts::OS };
        let mio = &v["platforms"][format!("{sistema}-{}", std::env::consts::ARCH)];
        let (Some(u), Some(firma)) = (mio["url"].as_str(), mio["signature"].as_str()) else { return Err(Guasto::Manca) };
        // l’elenco non è firmato: può indicare solo un file della sua stessa Release
        if !u.strip_prefix(&uscita).is_some_and(|n| !n.is_empty() && !n.starts_with('.') && n.bytes().all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))) {
            return Err(Guasto::Estraneo);
        }

        // resta solo il pacco di questa versione
        fs::create_dir_all(&self.cartella)?;
        let (pronto, parziale) = (self.cartella.join(p.numero.to_string()), self.cartella.join(format!("{}.part", p.numero)));
        for f in fs::read_dir(&self.cartella)?.flatten().map(|f| f.path()).filter(|f| *f != pronto && *f != parziale) {
            let _ = fs::remove_file(f);
        }
        if pronto.exists() {
            if firmato(&pronto, firma, &self.chiave, &p.numero)? {
                return Ok((pronto, elenco));
            }
            fs::remove_file(&pronto)?;
        }
        let mut f = File::options().create(true).truncate(false).write(true).open(&parziale)?;
        let mut fatti = f.metadata()?.len();
        let mut r = chiedi(u, fatti)?;
        let mut totale = archivi::ripresa(&r, fatti).filter(|_| r.status().as_u16() == 206);
        if fatti > 0 && totale.is_none() {
            // il parziale non c'entra più col pacco: si riparte
            if matches!(r.status().as_u16(), 206 | 416) {
                r = chiedi(u, 0)?;
            }
            f.set_len(0)?;
            fatti = 0;
        }
        r = buona(r)?;
        totale = totale.or(r.body().content_length());
        if totale.is_some_and(|t| t > self.massimo) {
            return Err(Guasto::Grande);
        }
        f.seek(SeekFrom::Start(fatti))?;
        let (mut dati, mut b) = (r.body_mut().as_reader(), [0; 65536]);
        loop {
            self.dentro().corsa = (fatti, totale.unwrap_or(0));
            if self.annulla.load(Ordering::SeqCst) {
                return Err(Guasto::Annullato);
            }
            let n = dati.read(&mut b).map_err(|_| Guasto::Rete)?;
            if n == 0 {
                break;
            }
            fatti += n as u64;
            if fatti > self.massimo {
                f.set_len(0)?;
                return Err(Guasto::Grande);
            }
            f.write_all(&b[..n])?;
        }
        f.sync_all()?;
        drop(f);
        if !firmato(&parziale, firma, &self.chiave, &p.numero)? {
            fs::remove_file(&parziale)?;
            return Err(Guasto::Firma);
        }
        fs::rename(&parziale, &pronto)?;
        Ok((pronto, elenco))
    }
    /// Solo un pacco pronto, e solo se lo chiede chi gioca.
    pub fn installa(self: &Arc<Self>) {
        let mut d = self.dentro();
        let (Some(i), Some((file, elenco)), Some(p)) = (&self.installatore, d.pacco.clone(), self.nuova(&d)) else { return };
        if d.stato != "pronto" {
            return;
        }
        d.stato = "installa";
        drop(d);
        let id = self.attivita.segna(format!("Installo la versione {}.", p.numero), Esito::Corso);
        let r = i.installa(Pacco { versione: &p.numero.to_string(), file: &file, elenco: &elenco });
        let mut d = self.dentro();
        d.stato = "pronto";
        match r {
            Ok(()) => self.attivita.finisci(id, format!("Installazione della versione {} avviata.", p.numero), Esito::Bene),
            Err(e) => {
                self.attivita.finisci(id, e.clone(), Esito::Male);
                (d.detto, d.rifiutato) = (e, true);
            }
        }
    }
    /// La pagina da aprire nel browser: il progetto, le versioni, o una versione fra quelle che si conoscono.
    pub fn pagina(&self, quale: &str) -> Option<String> {
        let base = format!("https://github.com/{}", self.deposito);
        match quale {
            "progetto" => Some(base),
            "versioni" => Some(format!("{base}/releases")),
            v => self.dentro().pubblicate.iter().find(|p| p.numero.to_string() == v).map(|p| format!("{base}/releases/tag/{}", p.tag())),
        }
    }
    /// Nelle prove non si apre il browser di nessuno.
    pub fn per_prova(&self) -> bool {
        self.finto.is_some()
    }
}

#[derive(Debug, PartialEq)]
enum Guasto {
    Annullato,
    Rete,
    /// Per questo sistema la versione non ha un pacco.
    Manca,
    /// L'elenco, o il server, manda fuori dalla Release di questa versione.
    Estraneo,
    Grande,
    Firma,
    Disco,
}
impl From<std::io::Error> for Guasto {
    fn from(_: std::io::Error) -> Guasto {
        Guasto::Disco
    }
}
impl Guasto {
    fn detto(&self) -> (&'static str, Esito) {
        match self {
            Guasto::Annullato => ("Aggiornamento fermato: riprende da dov’era.", Esito::Fermo),
            Guasto::Rete => ("Lo scaricamento si è interrotto. Controlla la connessione e riprova.", Esito::Fermo),
            Guasto::Manca => ("Questa versione non ha un aggiornamento pronto per questo dispositivo.", Esito::Fermo),
            Guasto::Estraneo => ("L’aggiornamento indica un indirizzo che non è quello del gioco: non lo scarico.", Esito::Male),
            Guasto::Grande => ("L’aggiornamento è troppo grande per essere quello giusto: non lo scarico.", Esito::Male),
            Guasto::Firma => ("L’aggiornamento non ha la firma giusta: l’ho buttato e non lo installo.", Esito::Male),
            Guasto::Disco => ("Non riesco a scrivere l’aggiornamento sul disco. Controlla che ci sia spazio.", Esito::Male),
        }
    }
}
/// Il file è quello firmato con la nostra chiave, e per quella versione: un elenco ritoccato non può far tornare indietro il gioco.
fn firmato(f: &Path, firma: &str, chiave: &str, v: &Version) -> std::io::Result<bool> {
    let testo = |t: &str| String::from_utf8(STANDARD.decode(t.trim()).ok()?).ok();
    let (Some(k), Some(s)) = (testo(chiave).and_then(|t| PublicKey::decode(&t).ok()), testo(firma).and_then(|t| Signature::decode(&t).ok())) else { return Ok(false) };
    let Ok(mut c) = k.verify_stream(&s) else { return Ok(false) };
    let (mut f, mut b) = (File::open(f)?, [0; 65536]);
    loop {
        match f.read(&mut b)? {
            0 => break,
            n => c.update(&b[..n]),
        }
    }
    // il commento vale solo dopo finalize, che controlla anche quello
    Ok(c.finalize().is_ok() && s.trusted_comment().split('\t').find_map(|c| c.strip_prefix("version:")).and_then(|t| Version::parse(t).ok()).as_ref() == Some(v))
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn solo_le_versioni_del_gioco() {
        let l = versioni(&json!([
            {"tag_name": "voci-001", "body": "voci"}, {"tag_name": "v0.2.0", "published_at": "2027-01-02T10:00:00Z", "body": "<b>note</b>"}, {"tag_name": "v0.10.0"},
            {"tag_name": "v0.11.0", "draft": true}, {"tag_name": "v1.0.0", "prerelease": true}, {"tag_name": "0.3.0"}, {"tag_name": "v1/../x"}, {}
        ]));
        assert_eq!(l.iter().map(Pubblicata::tag).collect::<Vec<_>>(), ["v0.10.0", "v0.2.0"]);
        assert_eq!(l[1].note, "<b>note</b>");
        assert!(versioni(&json!({"message": "Not Found"})).is_empty());
    }
    #[test]
    fn si_aprono_solo_pagine_del_progetto() {
        let n = Novita::nuove("a/b".into(), String::new(), Version::new(0, 1, 0), "non-esiste".into(), None, None, Arc::default());
        n.dentro().pubblicate = versioni(&json!([{"tag_name": "v0.2.0"}]));
        assert_eq!(n.pagina("progetto").unwrap(), "https://github.com/a/b");
        assert_eq!(n.pagina("0.2.0").unwrap(), "https://github.com/a/b/releases/tag/v0.2.0");
        assert!(n.pagina("https://example.com").is_none());
        assert!(n.pagina("0.3.0").is_none());
    }

    type Risposte = Arc<Mutex<Vec<(String, String)>>>;
    /// Un GitHub finto: a ogni richiesta (`percorso`, `da`) la risposta intera, testate comprese. Tiene il conto delle richieste.
    fn finge(fai: impl Fn(&str, &str, &str) -> Vec<u8> + Send + 'static) -> (String, Risposte) {
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let qui = format!("http://{}", server.local_addr().unwrap());
        let (chieste, casa) = (Risposte::default(), qui.clone());
        let c = chieste.clone();
        std::thread::spawn(move || {
            for s in server.incoming() {
                let (mut s, mut b) = (s.unwrap(), [0; 4096]);
                let n = s.read(&mut b).unwrap();
                let t = String::from_utf8_lossy(&b[..n]).to_lowercase();
                let via = t.split_whitespace().nth(1).unwrap_or_default().to_string();
                let da = t.lines().find_map(|r| r.strip_prefix("range: bytes=")).unwrap_or_default().trim_end_matches('-').to_string();
                c.lock().unwrap().push((via.clone(), da.clone()));
                let _ = s.write_all(&fai(&casa, &via, &da));
            }
        });
        (qui, chieste)
    }
    fn intera(stato: &str, testate: &str, corpo: &[u8]) -> Vec<u8> {
        [format!("HTTP/1.1 {stato}\r\nConnection: close\r\n{testate}\r\n").as_bytes(), corpo].concat()
    }
    fn lunga(corpo: &[u8]) -> Vec<u8> {
        intera("200 OK", &format!("Content-Length: {}\r\n", corpo.len()), corpo)
    }
    fn latest(u: &str) -> Vec<u8> {
        let sistema = if cfg!(target_os = "macos") { "darwin" } else { std::env::consts::OS };
        lunga(json!({"platforms": {format!("{sistema}-{}", std::env::consts::ARCH): {"url": u, "signature": "no"}}}).to_string().as_bytes())
    }
    fn prende(qui: &str, d: &Path, massimo: u64) -> Result<(PathBuf, String), Guasto> {
        let mut n = Novita::nuove("a/b".into(), String::new(), Version::new(0, 1, 0), d.into(), Some(qui.into()), None, Arc::default());
        n.massimo = massimo;
        n.prendi(&versioni(&json!([{"tag_name": "v0.2.0"}]))[0])
    }
    const USCITA: &str = "/a/b/releases/download/v0.2.0/";
    #[test]
    fn solo_dalla_release_della_versione() {
        for u in ["https://example.invalid/x.exe", "QUI/a/b/releases/download/v0.1.0/x.exe", "QUI/c/d/releases/download/v0.2.0/x.exe", "QUI/a/b/releases/download/v0.2.0/../v0.1.0/x.exe", "QUI/a/b/releases/download/v0.2.0/%2e%2e/x.exe", "QUI/a/b/releases/download/v0.2.0/", "QUI/a/b/releases/download/v0.2.0/x.exe?a=1"] {
            let (qui, chieste) = finge(move |casa, _, _| latest(&u.replace("QUI", casa)));
            let d = tempfile::tempdir().unwrap();
            assert_eq!(prende(&qui, d.path(), PACCO), Err(Guasto::Estraneo), "{u}");
            assert_eq!(chieste.lock().unwrap().len(), 1, "{u}: il pacco non si chiede nemmeno");
        }
    }
    #[test]
    fn non_si_seguono_altri_siti() {
        let (altrove, visite) = finge(|_, _, _| lunga(b"pacco"));
        let (qui, _) = finge(move |casa, via, _| if via.ends_with("json") { latest(&format!("{casa}{USCITA}x.exe")) } else { intera("302 Found", &format!("Location: {altrove}/x.exe\r\nContent-Length: 0\r\n"), b"") });
        let d = tempfile::tempdir().unwrap();
        assert_eq!(prende(&qui, d.path(), PACCO), Err(Guasto::Estraneo));
        assert!(visite.lock().unwrap().is_empty());
    }
    #[test]
    fn un_pacco_troppo_grande_si_ferma() {
        // una volta lo dice prima, l’altra si scopre leggendo
        for dice in [true, false] {
            let (qui, _) = finge(move |casa, via, _| if via.ends_with("json") { latest(&format!("{casa}{USCITA}x.exe")) } else if dice { lunga(&[7; 5000]) } else { intera("200 OK", "", &[7; 500_000]) });
            let d = tempfile::tempdir().unwrap();
            assert_eq!(prende(&qui, d.path(), 4000), Err(Guasto::Grande), "{dice}");
            assert_eq!(fs::metadata(d.path().join("0.2.0.part")).unwrap().len(), 0);
        }
    }
    #[test]
    fn si_riprende_solo_dal_punto_giusto() {
        // il server dice di riprendere, ma da un altro punto: il pezzo già preso non vale e si riparte da capo
        for (pezzo, attese) in [("bytes 3-9/10", vec!["4", ""]), ("bytes 4-8/10", vec!["4", ""]), ("", vec!["4", ""]), ("bytes 4-9/10", vec!["4"])] {
            let (qui, chieste) = finge(move |casa, via, da| match da {
                _ if via.ends_with("json") => latest(&format!("{casa}{USCITA}x.exe")),
                "" => lunga(b"0123456789"),
                _ => intera("206 Partial Content", &format!("{}Content-Length: 6\r\n", if pezzo.is_empty() { String::new() } else { format!("Content-Range: {pezzo}\r\n") }), b"456789"),
            });
            let d = tempfile::tempdir().unwrap();
            fs::write(d.path().join("0.2.0.part"), b"0123").unwrap();
            assert_eq!(prende(&qui, d.path(), PACCO), Err(Guasto::Firma)); // arriva tutto, e la firma finta non passa
            assert_eq!(chieste.lock().unwrap().iter().skip(1).map(|c| c.1.as_str()).collect::<Vec<_>>(), attese, "{pezzo}");
        }
    }
}
