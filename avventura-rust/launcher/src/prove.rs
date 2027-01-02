//! Il launcher contro un GitHub finto, con un gioco finto: uno script che dice «sono vivo», oppure si chiude male. Chiavi fatte qui.
use crate::direttore::{Direttore, Posti, Rete};
use crate::novita::{Installatore, Pacco};
use crate::pacco::sistema;
use base64::{engine::general_purpose::STANDARD, Engine};
use semver::Version;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct Chiave(minisign::KeyPair);
impl Chiave {
    fn nuova() -> Chiave {
        Chiave(minisign::KeyPair::generate_unencrypted_keypair().unwrap())
    }
    fn pubblica(&self) -> String {
        STANDARD.encode(self.0.pk.to_box().unwrap().to_string())
    }
    fn carta(&self, dati: &Value) -> Vec<u8> {
        let dati = dati.to_string();
        let firma = minisign::sign(Some(&self.0.pk), &self.0.sk, Cursor::new(&dati), None, None).unwrap().into_string();
        json!({"dati": dati, "firma": STANDARD.encode(firma)}).to_string().into_bytes()
    }
}
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn zip(file: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(Cursor::new(vec![]));
    for (n, b) in file {
        z.start_file(*n, zip::write::SimpleFileOptions::default().unix_permissions(0o755)).unwrap();
        z.write_all(b).unwrap();
    }
    z.finish().unwrap().into_inner()
}
const ESEGUIBILE: &str = if cfg!(windows) { "gioco.cmd" } else { "gioco.sh" };
fn script(sano: bool) -> Vec<u8> {
    match (cfg!(windows), sano) {
        (true, true) => "@echo off\r\necho si> ..\\avviato\r\n",
        (true, false) => "@exit /b 3\r\n",
        (false, true) => "#!/bin/sh\necho si > ../avviato\n",
        (false, false) => "#!/bin/sh\nexit 3\n",
    }.into()
}
/// Un gioco vero per il launcher: eseguibile, pagina con l'elenco dei contenuti, `pacco.json`. Un po' di peso a caso, per poterlo interrompere.
fn gioco(v: &str, sano: bool, contenuti: &Value) -> Vec<u8> {
    let mut caso = 88_172_645_463_325_252u64;
    let peso: Vec<u8> = (0..1_000_000).map(|_| {
        caso ^= caso << 13;
        caso ^= caso >> 7;
        caso ^= caso << 17;
        caso as u8
    }).collect();
    let mut file = vec![(ESEGUIBILE, script(sano)), ("avventura/contenuti.json", contenuti.to_string().into_bytes()), ("avventura/capitolo1.json", br#"{"pacchetto":5}"#.to_vec()), ("avventura/peso.bin", peso)];
    let elenco = json!({"versione": v, "eseguibile": ESEGUIBILE, "file": file.iter().map(|(n, b)| json!([n, b.len(), sha(b)])).collect::<Vec<_>>()});
    file.push(("pacco.json", elenco.to_string().into_bytes()));
    zip(&file)
}
fn dati(cosa: &str, versione: &str, uscita: &str, file: &str, b: &[u8]) -> Value {
    json!({"tipo": "merenvale-programma", "cosa": cosa, "versione": versione, "uscita": uscita, "sistema": sistema(), "file": file, "byte": b.len(), "sha256": sha(b), "launcher": "0.1.0"})
}

#[derive(Default)]
struct Server {
    /// Percorso → contenuto.
    file: HashMap<String, Vec<u8>>,
    /// Dopo quanti byte cade la linea.
    taglia: Option<usize>,
    /// Le richieste: percorso e byte da cui si parte.
    chieste: Vec<(String, usize)>,
    versioni: Vec<Value>,
}
type Rc = Arc<Mutex<Server>>;
fn server() -> (String, Rc) {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let (qui, s) = (format!("http://{}", l.local_addr().unwrap()), Rc::default());
    let c = s.clone();
    std::thread::spawn(move || {
        for x in l.incoming() {
            let (mut x, mut b) = (x.unwrap(), [0; 4096]);
            let n = x.read(&mut b).unwrap_or(0);
            let t = String::from_utf8_lossy(&b[..n]).into_owned();
            let via = t.split_whitespace().nth(1).unwrap_or_default().to_string();
            let da = t.to_lowercase().lines().find_map(|r| r.strip_prefix("range: bytes=")?.trim_end_matches('-').parse().ok()).unwrap_or(0);
            let mut s = c.lock().unwrap();
            s.chieste.push((via.clone(), da));
            let corpo = if via.starts_with("/repos/") { Some(Value::from(s.versioni.clone()).to_string().into_bytes()) } else { s.file.get(&via).cloned() };
            let _ = match corpo {
                None => x.write_all(b"HTTP/1.1 404 No\r\nConnection: close\r\nContent-Length: 0\r\n\r\n"),
                Some(b) => {
                    let testa = if da > 0 { format!("HTTP/1.1 206 Parziale\r\nContent-Range: bytes {da}-{}/{}\r\n", b.len() - 1, b.len()) } else { "HTTP/1.1 200 OK\r\n".into() };
                    let fine = s.taglia.filter(|_| via.ends_with(".zip")).map_or(b.len(), |t| (da + t).min(b.len()));
                    x.write_all(format!("{testa}Connection: close\r\nContent-Length: {}\r\n\r\n", b.len() - da).as_bytes()).and_then(|()| x.write_all(&b[da..fine]))
                }
            };
        }
    });
    (qui, s)
}

/// Ciò che si è dato all'installatore del launcher.
#[derive(Clone, Default)]
struct Finto(Arc<Mutex<Vec<(String, Vec<u8>, String)>>>);
impl Installatore for Finto {
    fn installa(&self, p: Pacco) -> Result<(), String> {
        self.0.lock().unwrap().push((p.versione.into(), fs::read(p.file).unwrap(), p.elenco.into()));
        Ok(())
    }
}
struct Banco {
    d: tempfile::TempDir,
    casa: tempfile::TempDir,
    chiave: Chiave,
    server: Rc,
    qui: String,
    installatore: Finto,
}
impl Banco {
    fn nuovo() -> Banco {
        let (qui, server) = server();
        Banco { d: tempfile::tempdir().unwrap(), casa: tempfile::tempdir().unwrap(), chiave: Chiave::nuova(), server, qui, installatore: Finto::default() }
    }
    fn di_casa(&self, v: &str, sano: bool) {
        let b = gioco(v, sano, &vuoti());
        fs::write(self.casa.path().join("g.zip"), &b).unwrap();
        fs::write(self.casa.path().join(format!("gioco-{}.json", sistema())), self.chiave.carta(&dati("gioco", v, v, "g.zip", &b))).unwrap();
    }
    fn metti(&self, v: &str, nome: &str, b: Vec<u8>) {
        self.server.lock().unwrap().file.insert(format!("/a/b/releases/download/v{v}/{nome}"), b);
    }
    fn esce(&self, v: &str) {
        self.server.lock().unwrap().versioni.insert(0, json!({"tag_name": format!("v{v}"), "body": "note"}));
    }
    fn pubblica(&self, v: &str, sano: bool) {
        let b = gioco(v, sano, &vuoti());
        self.metti(v, &format!("gioco-{}.json", sistema()), self.chiave.carta(&dati("gioco", v, v, "g.zip", &b)));
        self.metti(v, "g.zip", b);
        self.esce(v);
    }
    /// Il launcher, appena aperto.
    fn apri(&self) -> Arc<Direttore> {
        let d = self.d.path();
        let posti = Posti { pesanti: d.into(), salvataggi: d.join("salvataggi"), di_casa: self.casa.path().into() };
        let rete = Rete { deposito: "a/b".into(), chiave: self.chiave.pubblica(), finto: Some(self.qui.clone()) };
        let m = Arc::new(Direttore::nuovo(Version::new(0, 2, 0), posti, rete, Box::new(self.installatore.clone())));
        m.prepara();
        quieto(&m);
        m
    }
    fn cerca(&self, m: &Arc<Direttore>) -> Value {
        m.cerca();
        quieto(m)
    }
    fn aggiorna(&self, m: &Arc<Direttore>) -> Value {
        m.aggiorna();
        quieto(m)
    }
    fn gioca(&self, m: &Arc<Direttore>) -> (Value, bool) {
        let aperto = Arc::new(Mutex::new(false));
        let a = aperto.clone();
        m.gioca(false, true, move || *a.lock().unwrap() = true);
        let s = quieto(m);
        let si = *aperto.lock().unwrap();
        (s, si)
    }
    fn gioco(&self, f: &str) -> PathBuf {
        self.d.path().join("gioco").join(f)
    }
}
fn vuoti() -> Value {
    json!({"versione": 2, "gruppi": []})
}
fn quieto(m: &Direttore) -> Value {
    let t = Instant::now();
    loop {
        let s = m.stato();
        if s["lavoro"] == "" && s["cercato"] != "corso" && s["contenuti"]["lavora"] != true && s["storia"]["lavora"] != true {
            return s;
        }
        assert!(t.elapsed() < Duration::from_secs(40), "{s}");
        std::thread::sleep(Duration::from_millis(10));
    }
}
/// Tutti i file sotto una cartella, con l'impronta.
fn foto(d: &Path) -> Vec<(PathBuf, String)> {
    let mut l = vec![];
    for f in fs::read_dir(d).into_iter().flatten().flatten() {
        if f.path().is_dir() { l.extend(foto(&f.path())) } else { l.push((f.path(), sha(&fs::read(f.path()).unwrap()))) }
    }
    l.sort();
    l
}

#[test]
fn si_installa_si_aggiorna_e_si_gioca() {
    let b = Banco::nuovo();
    b.di_casa("0.2.0", true);
    let m = b.apri();
    assert_eq!(m.stato()["gioco"], "0.2.0", "senza rete c'è quello dell'installatore");
    assert!(b.gioca(&m).1);
    b.pubblica("0.2.1", true);
    let s = b.cerca(&m);
    assert_eq!((&s["nuova"]["versione"], &s["nuova"]["gioco"], &s["nuova"]["launcher"], &s["gioco"]), (&json!("0.2.1"), &json!(true), &json!(false), &json!("0.2.0")), "{s}");
    let s = b.aggiorna(&m);
    assert_eq!((&s["gioco"], &s["nuova"], &s["male"]), (&json!("0.2.1"), &Value::Null, &json!(false)), "{s}");
    assert!(b.gioco("0.2.0").exists(), "quella di prima resta");
    let (s, aperto) = b.gioca(&m);
    assert!(aperto && s["male"] == false, "{s}");
    // alla prossima versione la più vecchia se ne va
    b.pubblica("0.2.2", true);
    b.cerca(&m);
    assert_eq!(b.aggiorna(&m)["gioco"], "0.2.2");
    assert!(!b.gioco("0.2.0").exists() && b.gioco("0.2.1").exists());
    assert_eq!(b.apri().stato()["gioco"], "0.2.2", "anche riaprendo, col pacco vecchio nell'installatore");
}
#[test]
fn senza_la_firma_giusta_non_si_tocca_niente() {
    let b = Banco::nuovo();
    b.di_casa("0.2.0", true);
    let m = b.apri();
    let prima = foto(&b.gioco("0.2.0"));
    let (z, nome) = (gioco("0.3.0", true, &vuoti()), format!("gioco-{}.json", sistema()));
    b.metti("0.3.0", "g.zip", z.clone());
    b.esce("0.3.0");
    let buona = dati("gioco", "0.3.0", "0.3.0", "g.zip", &z);
    let mut ritoccata: Value = serde_json::from_slice(&b.chiave.carta(&buona)).unwrap();
    ritoccata["dati"] = ritoccata["dati"].as_str().unwrap().replace(&sha(&z), &sha(b"altro")).into();
    let mut altrui = buona.clone();
    altrui["sistema"] = "altro-x86_64".into();
    for (perche, c) in [
        ("un'altra chiave", Chiave::nuova().carta(&buona)), ("dati ritoccati", ritoccata.to_string().into_bytes()), ("un altro sistema", b.chiave.carta(&altrui)),
        ("una versione vecchia rimessa in giro", b.chiave.carta(&dati("gioco", "0.1.0", "0.1.0", "g.zip", &z))), ("il launcher al posto del gioco", b.chiave.carta(&dati("launcher", "0.3.0", "0.3.0", "g.zip", &z))),
        ("un nome che esce", b.chiave.carta(&dati("gioco", "0.3.0", "0.3.0", "../g.zip", &z))), ("niente firma", b"{}".to_vec()),
    ] {
        b.metti("0.3.0", &nome, c);
        let s = b.cerca(&m);
        assert!(s["nuova"].is_null() && s["perche"].as_str().unwrap().contains("firma"), "{perche}: {s}");
    }
    assert!(!b.server.lock().unwrap().chieste.iter().any(|c| c.0.ends_with("g.zip")), "il pacco non si chiede nemmeno");
    // la carta è buona ma il file è un altro
    b.metti("0.3.0", &nome, b.chiave.carta(&buona));
    let mut rovinato = z.clone();
    rovinato[1000] ^= 1;
    b.metti("0.3.0", "g.zip", rovinato);
    assert!(b.cerca(&m)["nuova"].is_object());
    let s = b.aggiorna(&m);
    assert!(s["male"] == true && s["detto"].as_str().unwrap().contains("rovinato") && s["gioco"] == "0.2.0", "{s}");
    assert_eq!(foto(&b.gioco("0.2.0")), prima);
    assert!(!b.gioco("0.3.0").exists() && fs::read_dir(b.gioco("scaricati")).unwrap().count() == 0);
    assert!(b.gioca(&m).1, "si gioca ancora");
}
#[test]
fn se_la_rete_cade_si_riprende() {
    let b = Banco::nuovo();
    b.di_casa("0.2.0", true);
    let m = b.apri();
    b.pubblica("0.2.1", true);
    b.cerca(&m);
    b.server.lock().unwrap().taglia = Some(100_000);
    let s = b.aggiorna(&m);
    assert!(s["gioco"] == "0.2.0" && s["detto"].as_str().unwrap().contains("interrotto") && s["nuova"].is_object(), "{s}");
    assert!(b.gioca(&m).1, "intanto si gioca");
    // anche chiudendo e riaprendo il launcher
    let m = b.apri();
    b.server.lock().unwrap().taglia = None;
    b.cerca(&m);
    assert_eq!(b.aggiorna(&m)["gioco"], "0.2.1");
    let l = b.server.lock().unwrap();
    let pacchi: Vec<_> = l.chieste.iter().filter(|c| c.0.ends_with("g.zip")).map(|c| c.1).collect();
    assert!(pacchi.len() == 2 && pacchi[0] == 0 && pacchi[1] > 0, "{pacchi:?}");
}
#[test]
fn se_non_si_apre_torna_quella_di_prima() {
    let b = Banco::nuovo();
    b.di_casa("0.2.0", true);
    let m = b.apri();
    assert!(b.gioca(&m).1);
    b.pubblica("0.2.1", false);
    b.cerca(&m);
    assert_eq!(b.aggiorna(&m)["gioco"], "0.2.1");
    let (s, aperto) = b.gioca(&m);
    assert!(!aperto && s["gioco"] == "0.2.0" && s["male"] == true && s["detto"].as_str().unwrap().contains("ho rimesso la 0.2.0"), "{s}");
    assert!(!b.gioco("0.2.1").exists());
    assert!(b.gioca(&m).1);
    // la versione guasta non rientra da sola, nemmeno dall'installatore; chiedendolo sì
    b.di_casa("0.2.1", false);
    let m = b.apri();
    assert_eq!(m.stato()["gioco"], "0.2.0");
    assert_eq!(b.cerca(&m)["nuova"]["guasta"], true);
    // una versione che si è già aperta bene non si toglie: può essere colpa d'altro
    fs::write(b.gioco("0.2.0").join(ESEGUIBILE), script(false)).unwrap();
    let (s, aperto) = b.gioca(&m);
    assert!(!aperto && s["detto"].as_str().unwrap().contains("Controlla i file"), "{s}");
}
#[test]
fn spento_a_meta() {
    let b = Banco::nuovo();
    b.di_casa("0.2.0", true);
    assert!(b.gioca(&b.apri()).1);
    // mentre si apriva il pacco, e dopo averlo rinominato ma prima di scriverlo in attuale.json
    fs::create_dir_all(b.gioco("in-arrivo/avventura")).unwrap();
    fs::write(b.gioco("in-arrivo/gioco.cmd"), "mezz").unwrap();
    fs::create_dir_all(b.gioco("0.2.1")).unwrap();
    fs::write(b.gioco("0.2.1/pacco.json"), "{").unwrap();
    fs::write(b.gioco("attuale.tmp"), "{\"vers").unwrap();
    let m = b.apri();
    assert_eq!(m.stato()["gioco"], "0.2.0");
    assert!(!b.gioco("in-arrivo").exists() && !b.gioco("0.2.1").exists());
    // attuale.json perso
    fs::write(b.gioco("attuale.json"), "").unwrap();
    assert_eq!(b.apri().stato()["gioco"], "0.2.0");
    // la versione nuova ha perso un file: si usa quella di prima
    b.pubblica("0.2.1", true);
    let m = b.apri();
    b.cerca(&m);
    assert_eq!(b.aggiorna(&m)["gioco"], "0.2.1");
    fs::remove_file(b.gioco("0.2.1/avventura/peso.bin")).unwrap();
    assert_eq!(b.apri().stato()["gioco"], "0.2.0");
}
#[test]
fn a_gioco_aperto_non_si_cambia() {
    let b = Banco::nuovo();
    b.di_casa("0.2.0", true);
    let m = b.apri();
    b.pubblica("0.2.1", true);
    b.cerca(&m);
    let f = File::create(b.gioco("aperto")).unwrap();
    f.try_lock().unwrap();
    let s = b.aggiorna(&m);
    assert!(s["aperto"] == true && s["gioco"] == "0.2.0" && s["detto"].as_str().unwrap().contains("chiudilo"), "{s}");
    b.di_casa("0.2.2", true);
    assert_eq!(b.apri().stato()["gioco"], "0.2.0", "nemmeno quello dell'installatore");
    drop(f);
    assert_eq!(m.stato()["aperto"], false);
    assert_eq!(b.aggiorna(&m)["gioco"], "0.2.1");
}
#[test]
fn i_file_rovinati_si_rimettono() {
    let b = Banco::nuovo();
    b.di_casa("0.2.0", true);
    let m = b.apri();
    let f = b.gioco("0.2.0/avventura/peso.bin");
    let giusto = sha(&fs::read(&f).unwrap());
    let mut x = fs::read(&f).unwrap();
    x[7] ^= 1;
    fs::write(&f, x).unwrap();
    m.verifica();
    let s = quieto(&m);
    assert!(s["male"] == false && s["gioco"] == "0.2.0", "{s}");
    assert_eq!(sha(&fs::read(&f).unwrap()), giusto);
}
#[test]
fn il_launcher_aggiorna_se_stesso() {
    let b = Banco::nuovo();
    b.di_casa("0.2.0", true);
    let m = b.apri();
    b.pubblica("0.2.1", true);
    let (nome, setup) = (format!("launcher-{}.json", sistema()), b"installatore".repeat(1000));
    b.metti("0.2.1", "setup.exe", setup.clone());
    // rimasto alla versione di adesso: cambia solo il gioco
    b.metti("0.2.1", &nome, b.chiave.carta(&dati("launcher", "0.2.0", "0.2.1", "setup.exe", &setup)));
    assert_eq!(b.cerca(&m)["nuova"]["launcher"], false);
    // preso da un'altra Release, o firmato da altri
    for c in [b.chiave.carta(&dati("launcher", "0.9.0", "0.2.0", "setup.exe", &setup)), Chiave::nuova().carta(&dati("launcher", "0.2.1", "0.2.1", "setup.exe", &setup))] {
        b.metti("0.2.1", &nome, c);
        assert!(b.cerca(&m)["perche"].as_str().unwrap().contains("firma"));
    }
    b.metti("0.2.1", &nome, b.chiave.carta(&dati("launcher", "0.2.1", "0.2.1", "setup.exe", &setup)));
    let s = b.cerca(&m);
    assert!(s["nuova"]["launcher"] == true && s["nuova"]["byte"] == setup.len(), "{s}");
    b.aggiorna(&m);
    let l = b.installatore.0.lock().unwrap();
    assert_eq!(*l, [("0.2.1".to_string(), setup, format!("{}/a/b/releases/download/v0.2.1/latest.json", b.qui))]);
    assert!(!b.server.lock().unwrap().chieste.iter().any(|c| c.0.ends_with("g.zip")), "il gioco nuovo arriva con lui");
}
#[test]
fn chi_viene_dalla_0_1_ritrova_tutto() {
    let b = Banco::nuovo();
    let d = b.d.path();
    // com'è il disco dopo la 0.1: archivi, storia, finestra, e un salvataggio vero
    let immagini = {
        // il formato degli archivi è quello di contenuti.mjs: senza compressione e senza altro
        let attrezzo = concat!(env!("CARGO_MANIFEST_DIR"), "/../../progetto/attrezzi/contenuti.mjs");
        let lavoro = tempfile::tempdir().unwrap();
        fs::create_dir_all(lavoro.path().join("avventura/img")).unwrap();
        fs::write(lavoro.path().join("avventura/img/a.png"), "a").unwrap();
        assert!(std::process::Command::new("node").args([attrezzo, "crea", "immagini"]).current_dir(lavoro.path()).env_remove("MERENVALE_VERO").output().unwrap().status.success());
        let elenco: Value = serde_json::from_slice(&fs::read(lavoro.path().join("avventura/contenuti.json")).unwrap()).unwrap();
        fs::create_dir_all(d.join("contenuti/immagini")).unwrap();
        let nome = elenco["gruppi"][0]["archivi"][0]["nome"].as_str().unwrap();
        fs::copy(lavoro.path().join("progetto/lavori/contenuti").join(nome), d.join("contenuti/immagini").join(nome)).unwrap();
        fs::write(d.join("contenuti/immagini/elenco.json"), elenco["gruppi"][0].to_string()).unwrap();
        elenco
    };
    fs::create_dir_all(d.join("salvataggi/partite/s1")).unwrap();
    fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/../merenvale/tests/salvataggio-0.1.0.auto"), d.join("salvataggi/partite/s1/auto.a")).unwrap();
    fs::create_dir_all(d.join("storia/v6")).unwrap();
    fs::write(d.join("storia/v6/elenco.json"), "{}").unwrap();
    fs::write(d.join("finestra.json"), "{}").unwrap();
    let prima = foto(d);
    fs::create_dir_all(d.join("aggiornamento")).unwrap();
    fs::write(d.join("aggiornamento/0.2.0"), "installatore").unwrap();

    let z = gioco("0.2.0", true, &immagini);
    fs::write(b.casa.path().join("g.zip"), &z).unwrap();
    fs::write(b.casa.path().join(format!("gioco-{}.json", sistema())), b.chiave.carta(&dati("gioco", "0.2.0", "0.2.0", "g.zip", &z))).unwrap();
    let m = b.apri();
    let s = m.stato();
    assert_eq!((&s["gioco"], &s["contenuti"]["gruppi"][0]["stato"], &s["storia"]["numero"]), (&json!("0.2.0"), &json!("pronti"), &json!(6)), "{s}");
    assert!(s["partita"].as_str().is_some_and(|p| p.contains(", ")), "{}", s["partita"]);
    m.scarica();
    quieto(&m);
    assert!(b.gioca(&m).1);
    assert!(!b.server.lock().unwrap().chieste.iter().any(|c| c.0.contains("immagini")), "niente si riscarica");
    assert_eq!(foto(d).into_iter().filter(|f| !f.0.starts_with(b.gioco(""))).collect::<Vec<_>>(), prima, "partite e file sono com'erano");
}
#[test]
fn uno_zip_non_esce_dalla_sua_cartella() {
    let b = Banco::nuovo();
    b.di_casa("0.2.0", true);
    let m = b.apri();
    b.esce("0.3.0");
    for nome in ["../fuori.txt", "/fuori.txt", "C:/fuori.txt", "a/../../fuori.txt"] {
        let z = zip(&[(nome, b"x".to_vec())]);
        b.metti("0.3.0", "g.zip", z.clone());
        b.metti("0.3.0", &format!("gioco-{}.json", sistema()), b.chiave.carta(&dati("gioco", "0.3.0", "0.3.0", "g.zip", &z)));
        b.cerca(&m);
        let s = b.aggiorna(&m);
        assert!(s["male"] == true && s["gioco"] == "0.2.0", "{nome}: {s}");
        assert!(!b.gioco("fuori.txt").exists() && !b.d.path().join("fuori.txt").exists());
    }
}
