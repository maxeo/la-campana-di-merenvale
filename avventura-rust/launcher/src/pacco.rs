//! I pacchi che il launcher installa: il gioco (uno zip) e sé stesso (l'installatore). Ognuno ha accanto una carta firmata
//! `{"dati": …, "firma": …}`, come quella della storia: `dati` dice che cos'è, che versione, e l'impronta del file.
//! Firmata la carta, è firmato anche il file: non si usa niente che non passi di qui.
use base64::{engine::general_purpose::STANDARD, Engine};
use minisign_verify::{PublicKey, Signature};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// Una carta è poche righe, un pacco poche decine di mega: oltre non è roba nostra.
const CARTA: u64 = 64 * 1024;
const PACCO: u64 = 300_000_000;

/// Il sistema, come lo chiamano `latest.json` e i nomi delle carte.
pub fn sistema() -> String {
    format!("{}-{}", if cfg!(target_os = "macos") { "darwin" } else { std::env::consts::OS }, std::env::consts::ARCH)
}

#[derive(Debug, PartialEq)]
pub enum Guasto {
    Annullato,
    Rete,
    /// La Release non ha questo pacco per questo sistema.
    Manca,
    /// Il server manda fuori da GitHub.
    Estraneo,
    Firma,
    Rovinato,
    Spazio,
    Disco,
    /// Il gioco è aperto: non si tocca.
    Aperto,
}
impl From<io::Error> for Guasto {
    fn from(e: io::Error) -> Guasto {
        if matches!(e.kind(), io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded) { Guasto::Spazio } else { Guasto::Disco }
    }
}
impl Guasto {
    pub fn detto(&self) -> &'static str {
        match self {
            Guasto::Annullato => "Aggiornamento fermato: riprende da dov’era.",
            Guasto::Rete => "Lo scaricamento si è interrotto. Controlla la connessione e riprova.",
            Guasto::Manca => "Questa versione non ha un aggiornamento pronto per questo computer.",
            Guasto::Estraneo => "L’aggiornamento indica un indirizzo che non è quello del gioco: non lo scarico.",
            Guasto::Firma => "L’aggiornamento non ha la firma giusta: non lo installo.",
            Guasto::Rovinato => "L’aggiornamento è arrivato rovinato e l’ho buttato. Riprova.",
            Guasto::Spazio => "Non c’è abbastanza spazio sul disco.",
            Guasto::Disco => "Non riesco a scrivere sul disco.",
            Guasto::Aperto => "Il gioco è aperto: chiudilo e riprova.",
        }
    }
}

#[derive(Deserialize)]
struct Firmata {
    dati: String,
    firma: String,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Carta {
    tipo: String,
    /// `gioco` o `launcher`.
    cosa: String,
    pub versione: Version,
    /// La Release in cui sta. Per il gioco è la sua versione; il launcher può essere rimasto indietro.
    pub uscita: Version,
    sistema: String,
    pub file: String,
    pub byte: u64,
    sha256: String,
    /// Quanto pesa aperto, per la barra. L'installatore non si apre qui: zero.
    #[serde(default)]
    pub aperto: u64,
    /// Il launcher più vecchio che lo sa installare.
    pub launcher: Version,
}
impl Carta {
    /// Una carta vale solo se l'abbiamo firmata noi, per questo sistema e per ciò che si è chiesto.
    pub fn leggi(testo: &str, cosa: &str, chiave: &str) -> Result<Carta, Guasto> {
        let f: Firmata = serde_json::from_str(testo).map_err(|_| Guasto::Firma)?;
        let apri = |t: &str| String::from_utf8(STANDARD.decode(t.trim()).ok()?).ok();
        let chiave = apri(chiave).and_then(|t| PublicKey::decode(&t).ok());
        let firma = apri(&f.firma).and_then(|t| Signature::decode(&t).ok());
        if !chiave.zip(firma).is_some_and(|(k, s)| k.verify(f.dati.as_bytes(), &s, false).is_ok()) {
            return Err(Guasto::Firma);
        }
        let c: Carta = serde_json::from_str(&f.dati).map_err(|_| Guasto::Firma)?;
        let nome = !c.file.starts_with('.') && c.file.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b));
        let giusta = c.tipo == "merenvale-programma" && c.cosa == cosa && c.sistema == sistema() && nome && (1..=PACCO).contains(&c.byte);
        if giusta { Ok(c) } else { Err(Guasto::Firma) }
    }
    /// Il file è proprio quello della carta.
    pub fn vale(&self, f: &Path) -> io::Result<bool> {
        Ok(f.metadata().is_ok_and(|m| m.len() == self.byte) && impronta(f)? == self.sha256)
    }
}
pub fn impronta(f: &Path) -> io::Result<String> {
    let (mut f, mut sha, mut b) = (File::open(f)?, Sha256::new(), [0; 65536]);
    loop {
        match f.read(&mut b)? {
            0 => return Ok(format!("{:x}", sha.finalize())),
            n => sha.update(&b[..n]),
        }
    }
}

/// La cartella di una Release, da cui si legge soltanto.
pub struct Uscita {
    /// Con la barra in fondo.
    pub base: String,
    pub prova: bool,
}
impl Uscita {
    fn chiedi(&self, file: &str, da: u64) -> Result<ureq::http::Response<ureq::Body>, Guasto> {
        archivi::chiedi(&format!("{}{file}", self.base), da, self.prova).map_err(|e| if matches!(e, archivi::Errore::Estraneo) { Guasto::Estraneo } else { Guasto::Rete })
    }
    pub fn carta(&self, cosa: &str, chiave: &str) -> Result<Carta, Guasto> {
        let mut r = self.chiedi(&format!("{cosa}-{}.json", sistema()), 0)?;
        match r.status().as_u16() {
            200 => {}
            404 | 410 => return Err(Guasto::Manca),
            _ => return Err(Guasto::Rete),
        }
        Carta::leggi(&r.body_mut().with_config().limit(CARTA).read_to_string().map_err(|_| Guasto::Rete)?, cosa, chiave)
    }
    /// Porta il file della carta in `cartella` e ne dice il posto. Riprende ciò che era a metà e torna solo con l'impronta giusta.
    pub fn prendi(&self, c: &Carta, cartella: &Path, mut avanza: impl FnMut(u64), annulla: impl Fn() -> bool) -> Result<PathBuf, Guasto> {
        fs::create_dir_all(cartella)?;
        let (pronto, parziale) = (cartella.join(&c.file), cartella.join(format!("{}.part", c.file)));
        for f in fs::read_dir(cartella)?.flatten().map(|f| f.path()).filter(|f| *f != pronto && *f != parziale) {
            let _ = fs::remove_file(f);
        }
        if pronto.exists() {
            if c.vale(&pronto)? {
                return Ok(pronto);
            }
            fs::remove_file(&pronto)?;
        }
        let mut f = File::options().create(true).truncate(false).write(true).open(&parziale)?;
        let mut fatti = f.metadata()?.len();
        if fatti > c.byte {
            f.set_len(0)?;
            fatti = 0;
        }
        if fatti < c.byte {
            let mut r = self.chiedi(&c.file, fatti)?;
            if fatti > 0 && archivi::ripresa(&r, fatti) != Some(c.byte) {
                // non riprende da qui: si riparte
                if r.status().as_u16() != 200 {
                    r = self.chiedi(&c.file, 0)?;
                }
                f.set_len(0)?;
                fatti = 0;
            }
            match r.status().as_u16() {
                200 | 206 => {}
                404 | 410 => return Err(Guasto::Manca),
                _ => return Err(Guasto::Rete),
            }
            if fs2::available_space(cartella).is_ok_and(|l| l < c.byte - fatti) {
                return Err(Guasto::Spazio);
            }
            f.seek(SeekFrom::Start(fatti))?;
            let (mut dati, mut b) = (r.body_mut().as_reader(), [0; 65536]);
            loop {
                avanza(fatti);
                if annulla() {
                    return Err(Guasto::Annullato);
                }
                let n = dati.read(&mut b).map_err(|_| Guasto::Rete)?;
                if n == 0 {
                    break;
                }
                fatti += n as u64;
                if fatti > c.byte {
                    break;
                }
                f.write_all(&b[..n])?;
            }
            f.sync_all()?;
            if fatti < c.byte {
                return Err(Guasto::Rete);
            }
        }
        drop(f);
        if !c.vale(&parziale)? {
            fs::remove_file(&parziale)?;
            return Err(Guasto::Rovinato);
        }
        fs::rename(&parziale, &pronto)?;
        Ok(pronto)
    }
}
