use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
    sync::Mutex,
    time::Duration,
};
use Errore::*;

#[derive(Debug, thiserror::Error)]
pub enum Errore {
    #[error("Rete o server non disponibile")]
    Rete,
    #[error("Archivi non ancora pubblicati")]
    Assenti,
    #[error("Spazio libero insufficiente")]
    Spazio,
    #[error("Archivio o elenco corrotto")]
    Corrotto,
    #[error("Indirizzo fuori da quelli previsti")]
    Estraneo,
    #[error("Scaricamento annullato")]
    Annullato,
    #[error("Errore di accesso ai contenuti: {0}")]
    Disco(io::Error),
}

impl From<io::Error> for Errore {
    fn from(e: io::Error) -> Self {
        match e.kind() {
            io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => Spazio,
            io::ErrorKind::UnexpectedEof => Corrotto,
            _ => Disco(e),
        }
    }
}

type Esito<T> = Result<T, Errore>;
/// Nella cartella di un gruppo: il gruppo com'era all'ultimo scaricamento riuscito.
const ELENCO: &str = "elenco.json";

/// Tutto ciò che il gioco scarica, scritto da progetto/attrezzi/contenuti.mjs in avventura/contenuti.json.
#[derive(Serialize, Deserialize)]
pub struct Elenco {
    pub versione: u32,
    pub gruppi: Vec<Gruppo>,
}

/// Immagini, suoni, voci: ognuno ha la sua cartella sul disco e si aggiorna da solo.
#[derive(Serialize, Deserialize)]
pub struct Gruppo {
    pub nome: String,
    /// Senza, non si gioca.
    #[serde(default)]
    pub obbligatorio: bool,
    /// Le cartelle della pagina che il gruppo può riempire, per esempio `img/`.
    pub percorsi: Vec<String>,
    /// Dal più vecchio: a parità di nome vale il file dell'ultimo.
    pub archivi: Vec<Archivio>,
}

#[derive(Serialize, Deserialize, PartialEq)]
pub struct Archivio {
    pub nome: String,
    pub byte: u64,
    pub sha256: String,
    pub file: usize,
    /// La Release che lo contiene.
    pub uscita: String,
}

fn verifica(ok: bool) -> Esito<()> {
    ok.then_some(()).ok_or(Corrotto)
}

fn locale(base: &str) -> Esito<bool> {
    let uri = base.parse::<ureq::http::Uri>().map_err(|_| Corrotto)?;
    let prova = uri.scheme_str() == Some("http") && uri.host() == Some("127.0.0.1");
    verifica(
        (prova || uri.scheme_str() == Some("https"))
            && uri.host().is_some()
            && !base.contains(['@', '?', '#', '\\'])
            && base.ends_with('/'),
    )?;
    Ok(prova)
}

fn parola(s: &str) -> bool {
    (1..=100).contains(&s.len())
        && !s.starts_with('.')
        && !s.ends_with('.')
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
}

impl Elenco {
    pub fn leggi(dati: &[u8]) -> Esito<Self> {
        let e: Self = serde_json::from_slice(dati).map_err(|_| Corrotto)?;
        let mut nomi = HashSet::new();
        verifica(e.versione == 2 && e.gruppi.iter().all(|g| nomi.insert(&g.nome)))?;
        for g in &e.gruppi {
            g.verifica()?;
        }
        Ok(e)
    }
}

impl Gruppo {
    fn verifica(&self) -> Esito<()> {
        let mut nomi = HashSet::new();
        verifica(
            parola(&self.nome)
                && self.archivi.len() <= 1024
                && !self.percorsi.is_empty()
                && self.percorsi.iter().all(|p| {
                    p.strip_suffix('/')
                        .is_some_and(|p| p.split('/').all(parola))
                }),
        )?;
        for a in &self.archivi {
            verifica(
                a.sha256.len() == 64
                    && a.sha256
                        .bytes()
                        .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
                    && a.nome == format!("{}-{}.zip", self.nome, a.sha256)
                    && parola(&a.uscita)
                    && nomi.insert(&a.nome)
                    && (22..=150_000_000).contains(&a.byte)
                    && (1..=60000).contains(&a.file),
            )?;
        }
        Ok(())
    }

    /// Il file sta in una delle cartelle del gruppo, ed è un'immagine, un suono o un indice: mai codice.
    pub fn suo(&self, nome: &str) -> bool {
        let tipo = nome.rsplit_once('.').map_or("", |(_, t)| t);
        nome.len() <= 250
            && nome.split('/').all(parola)
            && self.percorsi.iter().any(|p| nome.starts_with(p.as_str()))
            && matches!(
                tipo,
                "avif" | "webp" | "png" | "jpg" | "jpeg" | "svg" | "ogg" | "opus" | "json"
            )
    }
}

struct Pezzo {
    archivio: usize,
    pos: u64,
    byte: usize,
    crc: u32,
}
/// I file di un gruppo, letti direttamente dagli archivi.
pub struct Pacchetti {
    zip: Vec<Mutex<File>>,
    file: HashMap<String, Pezzo>,
}

fn corto(b: &[u8], p: usize) -> usize {
    u16::from_le_bytes([b[p], b[p + 1]]) as usize
}
fn lungo(b: &[u8], p: usize) -> u32 {
    u32::from_le_bytes(b[p..p + 4].try_into().unwrap())
}

// Accettiamo solo lo ZIP32 prodotto da contenuti.mjs, senza extra, commenti o compressione.
fn sommario(
    f: &mut File,
    g: &Gruppo,
    archivio: usize,
    file: &mut HashMap<String, Pezzo>,
) -> Esito<()> {
    let a = &g.archivi[archivio];
    verifica(f.metadata()?.len() == a.byte)?;
    f.seek(SeekFrom::End(-22))?;
    let mut fine = [0; 22];
    f.read_exact(&mut fine)?;
    let pos = lungo(&fine, 16) as u64;
    let len = lungo(&fine, 12) as usize;
    verifica(
        lungo(&fine, 0) == 0x06054b50
            && lungo(&fine, 4) == 0
            && corto(&fine, 8) == a.file
            && corto(&fine, 10) == a.file
            && corto(&fine, 20) == 0
            && pos + len as u64 + 22 == a.byte
            && len <= 301 * a.file,
    )?;
    f.seek(SeekFrom::Start(pos))?;
    let mut tabella = vec![0; len];
    f.read_exact(&mut tabella)?;
    let mut resto = &tabella[..];
    let mut offset = 0;
    for _ in 0..a.file {
        let s = resto.get(..46).ok_or(Corrotto)?;
        let n = corto(s, 28);
        let byte = lungo(s, 20) as usize;
        verifica(
            lungo(s, 0) == 0x02014b50
                && lungo(s, 8) == 0
                && lungo(s, 24) as usize == byte
                && (1..=64 * 1024 * 1024).contains(&byte)
                && n <= 255
                && s[30..42] == [0; 12]
                && lungo(s, 42) as u64 == offset,
        )?;
        let nome =
            std::str::from_utf8(resto.get(46..46 + n).ok_or(Corrotto)?).map_err(|_| Corrotto)?;
        verifica(g.suo(nome))?;
        f.seek(SeekFrom::Start(offset))?;
        let mut h = [0; 285];
        f.read_exact(&mut h[..30 + n])?;
        verifica(
            lungo(&h, 0) == 0x04034b50 && h[4..30] == s[6..32] && &h[30..30 + n] == nome.as_bytes(),
        )?;
        offset += 30 + n as u64;
        let pezzo = Pezzo {
            archivio,
            pos: offset,
            byte,
            crc: lungo(s, 16),
        };
        if let Some(vecchio) = file.insert(nome.to_owned(), pezzo) {
            verifica(vecchio.archivio != archivio)?;
        }
        offset += byte as u64;
        verifica(offset <= pos)?;
        resto = &resto[46 + n..];
    }
    verifica(resto.is_empty() && offset == pos)
}

impl Pacchetti {
    /// Quelli dell'ultimo scaricamento riuscito, col gruppo com'era allora.
    pub fn apri(cartella: impl AsRef<Path>) -> Esito<(Self, Gruppo)> {
        let d = cartella.as_ref();
        let g: Gruppo = serde_json::from_slice(&fs::read(d.join(ELENCO))?).map_err(|_| Corrotto)?;
        g.verifica()?;
        Ok((Self::da_gruppo(d, &g)?, g))
    }

    fn da_gruppo(d: &Path, g: &Gruppo) -> Esito<Self> {
        let (mut zip, mut file) = (Vec::new(), HashMap::new());
        for (i, a) in g.archivi.iter().enumerate() {
            let mut f = File::open(d.join(&a.nome))?;
            sommario(&mut f, g, i, &mut file)?;
            zip.push(Mutex::new(f));
        }
        Ok(Self { zip, file })
    }

    pub fn leggi(&self, nome: &str) -> Option<Vec<u8>> {
        let v = self.file.get(nome)?;
        let mut f = self.zip[v.archivio].lock().ok()?;
        let mut dati = vec![0; v.byte];
        f.seek(SeekFrom::Start(v.pos)).ok()?;
        f.read_exact(&mut dati).ok()?;
        (crc32fast::hash(&dati) == v.crc).then_some(dati)
    }
}

fn integro(p: &Path, a: &Archivio, annulla: &impl Fn() -> bool) -> Esito<bool> {
    if !p.try_exists()? || p.metadata()?.len() != a.byte {
        return Ok(false);
    }
    let mut f = File::open(p)?;
    let mut sha = Sha256::new();
    let mut b = [0; 65536];
    loop {
        verifica_annullo(annulla)?;
        let n = f.read(&mut b)?;
        if n == 0 {
            break;
        }
        sha.update(&b[..n]);
    }
    Ok(format!("{:x}", sha.finalize()) == a.sha256)
}

fn verifica_annullo(annulla: &impl Fn() -> bool) -> Esito<()> {
    if annulla() {
        Err(Annullato)
    } else {
        Ok(())
    }
}

/// Le Release stanno su github.com, che manda i file a questi: altrove non si va.
const MAGAZZINI: [&str; 2] = [
    "release-assets.githubusercontent.com",
    "objects.githubusercontent.com",
];

/// Un reindirizzamento si segue solo sullo stesso computer o nei magazzini di GitHub.
fn ammesso(da: &ureq::http::Uri, a: &ureq::http::Uri, prova: bool) -> bool {
    let stesso = a.authority().is_some() && a.authority() == da.authority();
    a.scheme() == da.scheme()
        && (stesso
            || !prova && a.port().is_none() && a.host().is_some_and(|h| MAGAZZINI.contains(&h)))
}

/// Una richiesta, dal byte `da`. Solo https, salvo in `prova`, con scadenze corte per accorgersi che la linea è caduta.
/// Gli errori del server non sono errori qui: si guarda lo stato della risposta.
pub fn chiedi(indirizzo: &str, da: u64, prova: bool) -> Esito<ureq::http::Response<ureq::Body>> {
    // ring evita di richiedere CMake e AWS-LC nelle compilazioni mobili e MinGW.
    #[allow(deprecated)] // Il provider ring non offre lo scambio post-quantistico.
    let tls = ureq::tls::TlsConfig::builder()
        .unversioned_rustls_crypto_provider(std::sync::Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .build();
    let agente: ureq::Agent = ureq::Agent::config_builder()
        .tls_config(tls)
        .https_only(!prova)
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .timeout_resolve(Some(Duration::from_secs(15)))
        .timeout_per_read(Some(Duration::from_secs(15)))
        .timeout_per_write(Some(Duration::from_secs(15)))
        .build()
        .into();
    let mut qui: ureq::http::Uri = indirizzo.parse().map_err(|_| Estraneo)?;
    for _ in 0..5 {
        let mut q = agente
            .get(&qui)
            .header("User-Agent", "merenvale")
            .header("Accept-Encoding", "identity");
        if da > 0 {
            q = q.header("Range", format!("bytes={da}-"));
        }
        let r = q.call().map_err(|_| Rete)?;
        if !matches!(r.status().as_u16(), 301 | 302 | 303 | 307 | 308) {
            return Ok(r);
        }
        let verso = r
            .headers()
            .get("Location")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse().ok())
            .ok_or(Estraneo)?;
        if !ammesso(&qui, &verso, prova) {
            return Err(Estraneo);
        }
        qui = verso;
    }
    Err(Rete)
}

/// Quanto è grande in tutto il file, se la risposta riprende proprio dal byte `da`.
pub fn ripresa<T>(r: &ureq::http::Response<T>, da: u64) -> Option<u64> {
    let v = r.headers().get("Content-Range")?.to_str().ok()?;
    let (fine, totale) = v.strip_prefix(&format!("bytes {da}-"))?.split_once('/')?;
    let (fine, totale) = (fine.parse::<u64>().ok()?, totale.parse::<u64>().ok()?);
    (fine.checked_add(1) == Some(totale) && da < totale).then_some(totale)
}

/// Lo spazio che gli scaricamenti in corso devono ancora riempire: due insieme non contano sugli stessi byte liberi.
static PROMESSI: Mutex<u64> = Mutex::new(0);
struct Posto(u64);
impl Posto {
    fn tieni(p: &Path, byte: u64) -> Esito<Self> {
        let mut promessi = PROMESSI.lock().unwrap_or_else(|e| e.into_inner());
        if fs2::available_space(p).is_ok_and(|libero| libero < promessi.saturating_add(byte)) {
            return Err(Spazio);
        }
        *promessi += byte;
        Ok(Self(byte))
    }
    fn usa(&mut self, byte: u64) {
        let n = byte.min(self.0);
        self.0 -= n;
        *PROMESSI.lock().unwrap_or_else(|e| e.into_inner()) -= n;
    }
}
impl Drop for Posto {
    fn drop(&mut self) {
        self.usa(self.0);
    }
}

fn scarica(
    a: &Archivio,
    base: &str,
    prova: bool,
    p: &Path,
    mut avanza: impl FnMut(u64),
    annulla: &impl Fn() -> bool,
) -> Esito<()> {
    let mut f = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(p)?;
    let mut pos = f.metadata()?.len();
    if pos >= a.byte {
        pos = 0;
        f.set_len(0)?;
    }
    let mut risposta = chiedi(&format!("{base}{}/{}", a.uscita, a.nome), pos, prova)?;
    match risposta.status().as_u16() {
        200 => {
            pos = 0;
            f.set_len(0)?;
        }
        206 => verifica(ripresa(&risposta, pos) == Some(a.byte))?,
        404 | 410 => return Err(Assenti),
        _ => return Err(Rete),
    }
    if let Some(len) = risposta.headers().get("Content-Length") {
        verifica(len.to_str().ok().and_then(|s| s.parse::<u64>().ok()) == Some(a.byte - pos))?;
    }
    let mut posto = Posto::tieni(p, a.byte - pos)?;
    f.seek(SeekFrom::Start(pos))?;
    avanza(pos);
    let mut dati = risposta.body_mut().as_reader();
    let mut b = [0; 65536];
    loop {
        verifica_annullo(annulla)?;
        let n = dati.read(&mut b).map_err(|_| Rete)?;
        if n == 0 {
            break;
        }
        pos += n as u64;
        verifica(pos <= a.byte)?;
        f.write_all(&b[..n])?;
        posto.usa(n as u64);
        avanza(pos);
    }
    f.sync_all()?;
    verifica(pos == a.byte)
}

/// Gli archivi che non vanno, per nome.
#[derive(Debug, Default, PartialEq)]
pub struct Esame {
    pub mancanti: Vec<String>,
    pub rovinati: Vec<String>,
}

/// Bloccante e senza rete: rilegge per intero gli archivi del gruppo.
pub fn controlla(
    gruppo: &Gruppo,
    cartella: impl AsRef<Path>,
    mut avanzamento: impl FnMut(u64, u64),
    annulla: impl Fn() -> bool,
) -> Esito<Esame> {
    gruppo.verifica()?;
    let d = cartella.as_ref();
    let totale = gruppo.archivi.iter().map(|a| a.byte).sum();
    let (mut fatti, mut esame) = (0, Esame::default());
    for a in &gruppo.archivi {
        let p = d.join(&a.nome);
        if !p.try_exists()? {
            esame.mancanti.push(a.nome.clone());
        } else if !integro(&p, a, &annulla)? {
            esame.rovinati.push(a.nome.clone());
        }
        fatti += a.byte;
        avanzamento(fatti, totale);
    }
    Ok(esame)
}

/// Il gruppo non si apre più finché non si riscarica. Si toglie prima l'elenco: anche se poi un archivio rovinato
/// resta sul disco perché non si lascia cancellare, nessuno lo riapre. Quelli buoni restano e non si riscaricano.
pub fn scarta(cartella: impl AsRef<Path>, rovinati: &[String]) -> Esito<()> {
    let d = cartella.as_ref();
    fs::remove_file(d.join(ELENCO))?;
    for n in rovinati {
        fs::remove_file(d.join(n))?;
    }
    Ok(())
}

/// Bloccante. Prende da `base` solo gli archivi che mancano, e riprende quelli a metà.
/// Avanzamento in byte disponibili e totali, compresi gli archivi già presenti.
pub fn aggiorna(
    gruppo: &Gruppo,
    base: &str,
    cartella: impl AsRef<Path>,
    mut avanzamento: impl FnMut(u64, u64),
    annulla: impl Fn() -> bool,
) -> Esito<()> {
    gruppo.verifica()?;
    let prova = locale(base)?;
    verifica_annullo(&annulla)?;
    let d = cartella.as_ref();
    fs::create_dir_all(d)?;
    let blocco = File::create(d.join("in-corso.lock"))?;
    blocco.try_lock().map_err(io::Error::from)?;
    let totale = gruppo.archivi.iter().map(|a| a.byte).sum();
    let mut fatti = 0;
    for a in &gruppo.archivi {
        let p = d.join(&a.nome);
        if !integro(&p, a, &annulla)? {
            let tmp = p.with_extension("part");
            if !integro(&tmp, a, &annulla)? {
                verifica_annullo(&annulla)?;
                scarica(
                    a,
                    base,
                    prova,
                    &tmp,
                    |n| avanzamento(fatti + n, totale),
                    &annulla,
                )?;
                if !integro(&tmp, a, &annulla)? {
                    fs::remove_file(tmp)?;
                    return Err(Corrotto);
                }
            }
            fs::rename(tmp, p)?;
        }
        fatti += a.byte;
        avanzamento(fatti, totale);
    }
    Pacchetti::da_gruppo(d, gruppo)?;
    let tmp = d.join("elenco.tmp");
    let mut f = File::create(&tmp)?;
    f.write_all(&serde_json::to_vec(gruppo).map_err(|_| Corrotto)?)?;
    f.sync_all()?;
    drop(f);
    verifica_annullo(&annulla)?;
    fs::rename(tmp, d.join(ELENCO))?;
    // Solo dopo il cambio di elenco possiamo eliminare i vecchi ZIP e i parziali abbandonati.
    for voce in fs::read_dir(d).into_iter().flatten().flatten() {
        let nome = voce.file_name();
        let nome = nome.to_string_lossy();
        if (nome.ends_with(".zip") || nome.ends_with(".part"))
            && !gruppo.archivi.iter().any(|a| a.nome == nome)
        {
            let _ = fs::remove_file(voce.path());
        }
    }
    Ok(())
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn indirizzi() {
        assert!(!locale("https://github.com/esempio/").unwrap());
        assert!(locale("http://127.0.0.1:8123/").unwrap());
        for base in [
            "http://localhost/",
            "http://127.0.0.1.example/",
            "http://127.0.0.1@host/",
            "file:///",
        ] {
            assert!(locale(base).is_err());
        }
    }

    #[test]
    fn due_insieme_non_contano_sullo_stesso_spazio() {
        let d = std::env::temp_dir();
        let parte = fs2::available_space(&d).unwrap() / 10;
        let mut uno = Posto::tieni(&d, parte * 6).unwrap();
        assert!(matches!(Posto::tieni(&d, parte * 6), Err(Spazio)));
        uno.usa(parte * 4);
        drop(Posto::tieni(&d, parte * 6).unwrap());
        drop(uno);
        assert_eq!(*PROMESSI.lock().unwrap(), 0);
    }

    #[test]
    fn reindirizzamenti() {
        let va =
            |da: &str, a: &str, prova| ammesso(&da.parse().unwrap(), &a.parse().unwrap(), prova);
        let qui = "https://github.com/a/b/releases/download/v1/x";
        for a in [
            "https://release-assets.githubusercontent.com/x?sig=1",
            "https://objects.githubusercontent.com/x",
            "https://github.com/c/d",
        ] {
            assert!(va(qui, a, false), "{a}");
        }
        for a in [
            "http://github.com/c",
            "https://example.com/x",
            "https://raw.githubusercontent.com/x",
            "https://github.com.example.com/x",
            "https://x@example.com/",
            "https://release-assets.githubusercontent.com:8443/x",
            "/x",
        ] {
            assert!(!va(qui, a, false), "{a}");
        }
        assert!(va("http://127.0.0.1:81/x", "http://127.0.0.1:81/y", true));
        assert!(!va("http://127.0.0.1:81/x", "http://127.0.0.1:82/y", true));
    }

    #[test]
    fn nomi() {
        let g = Gruppo {
            nome: "voci".into(),
            obbligatorio: false,
            percorsi: vec!["voci/".into(), "guida/voci/".into()],
            archivi: vec![],
        };
        assert!(g.verifica().is_ok());
        for nome in ["voci/indice.json", "voci/a9.ogg", "guida/voci/d02-1a.ogg"] {
            assert!(g.suo(nome), "{nome}");
        }
        for nome in [
            "a.ogg",
            "img/a.png",
            "voci/",
            "voci/.ogg",
            "voci/../a.ogg",
            "voci/a/../../a.ogg",
            "voci//a.ogg",
            "/voci/a.ogg",
            "voci\\a.ogg",
            "voci/a:b.ogg",
            "voci/è.ogg",
            "voci/a.js",
            "voci/a.html",
            "voci/a",
        ] {
            assert!(!g.suo(nome), "{nome}");
        }
        for p in ["", "/", "../", "voci", "a/../b/", "C:/"] {
            let percorsi = vec![p.to_owned()];
            assert!(
                Gruppo {
                    nome: "voci".into(),
                    obbligatorio: false,
                    percorsi,
                    archivi: vec![]
                }
                .verifica()
                .is_err(),
                "{p}"
            );
        }
    }
}
