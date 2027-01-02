//! I salvataggi su disco. Scrive solo questo server: `server.blocco` impedisce che ce ne sia un secondo sulla stessa cartella.
//!
//! Un posto sono due file uguali, `<posto>.a` e `<posto>.b`: un'impronta e sotto il JSON, con un numero `n` che cresce.
//! Si riscrive e si manda sul disco prima la copia più vecchia (o rotta), poi l'altra: in ogni istante almeno una è intera,
//! e quando il salvataggio è confermato lo sono tutte e due. In lettura vince la copia intera col numero più alto.
//! Chi chiama tiene il blocco della partita: qui non ce ne sono.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::io::{ErrorKind, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const COPIE: [&str; 2] = ["a", "b"];
/// Così comincia il nome di una cartella già eliminata ma non ancora svuotata.
const VIA: &str = ".via-";

/// Ciò che si risponde quando non si può. I codici sono in PROTOCOLLO.md.
#[derive(Debug, Clone)]
pub struct Errore {
    pub testo: String,
    pub codice: u16,
}
impl From<String> for Errore {
    fn from(testo: String) -> Self {
        Errore { testo, codice: 400 }
    }
}
impl From<&str> for Errore {
    fn from(t: &str) -> Self {
        t.to_string().into()
    }
}
fn disco(e: std::io::Error) -> Errore {
    Errore { testo: format!("Il disco non risponde: {e}"), codice: 500 }
}

/// Lettere e cifre, mai un nome riservato di Windows. Sempre minuscolo: per Windows Ab1 e ab1 sono la stessa cartella.
pub fn id_partita(v: &Value) -> Result<String, Errore> {
    let i = v.as_str().unwrap_or("").to_ascii_lowercase();
    let porta = |p: &str| i.strip_prefix(p).is_some_and(|n| n.len() == 1 && n.as_bytes()[0].is_ascii_digit());
    let riservato = matches!(&*i, "con" | "prn" | "aux" | "nul") || porta("com") || porta("lpt");
    if i.is_empty() || i.len() > 64 || riservato || !i.bytes().all(|c| c.is_ascii_alphanumeric()) {
        return Err("Partita non valida.".into());
    }
    Ok(i)
}
/// L'ordine dei posti: 0 per `auto`, poi i numeri da 1 in su, quanti se ne vuole. None se non è un posto.
fn ordine(p: &str) -> Option<u32> {
    if p == "auto" { Some(0) } else { p.parse().ok().filter(|n: &u32| *n > 0 && n.to_string() == p) }
}
/// Il posto, scritto come testo o come numero. Chi manca vale `auto`.
pub fn posto(v: &Value) -> Result<String, Errore> {
    let p: String = match v {
        Value::Null => "auto".into(),
        Value::String(s) => s.clone(),
        v => v.to_string(),
    };
    if ordine(&p).is_some() { Ok(p) } else { Err("Posto di salvataggio non valido.".into()) }
}

/// None se non c'è o non è intera; un errore del disco invece risale, non vale come «non c'è».
fn leggi(f: &Path) -> Result<Option<Value>, Errore> {
    let b = match fs::read(f) {
        Ok(b) => b,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(disco(e)),
    };
    let Some((impronta, corpo)) = b.split_at_checked(65) else { return Ok(None) };
    if impronta[..64] != *firma(corpo).as_bytes() || impronta[64] != b'\n' {
        return Ok(None);
    }
    Ok(serde_json::from_slice(corpo).ok())
}
fn firma(corpo: &[u8]) -> String {
    Sha256::digest(corpo).iter().map(|b| format!("{b:02x}")).collect()
}
fn scrivi(f: &Path, corpo: &[u8]) -> std::io::Result<()> {
    let mut x = fs::File::create(f)?;
    x.write_all(firma(corpo).as_bytes())?;
    x.write_all(b"\n")?;
    x.write_all(corpo)?;
    x.sync_all()
}
/// Quando è stato scritto un file e quanto è lungo.
type Quando = (Option<SystemTime>, u64);
fn quando(m: std::io::Result<fs::Metadata>) -> Option<Quando> {
    m.ok().map(|m| (m.modified().ok(), m.len()))
}
fn numero(s: &Value) -> u64 {
    s["n"].as_u64().unwrap_or(0)
}
/// Falso come in JavaScript: null, vuoto, zero.
fn pieno(v: &Value) -> bool {
    regole::schede::vero(Some(v))
}

/// Se una partita di `padrone` si può vedere da `chi`. Quelle di prima dei dispositivi non hanno padrone.
pub fn suo(padrone: &str, chi: &str) -> bool {
    padrone.is_empty() || padrone == chi
}

/// Un salvataggio già letto o scritto, buono finché il file resta quello, e il file lasciato aperto per la prossima scrittura.
struct Ricordo {
    quando: Quando,
    busta: Value,
    file: Option<fs::File>,
}
pub struct Archivio {
    radice: PathBuf,
    _blocco: fs::File,
    /// Solo per le prove, con `di_fretta`.
    ricordi: Option<Mutex<HashMap<PathBuf, Ricordo>>>,
}
/// Dove sta una partita: quelle delle storie di prova hanno cartelle loro, lontane da quelle vere.
#[derive(Clone, Copy)]
pub struct Dove<'a> {
    /// Vuota per la storia vera, altrimenti il nome della storia di prova.
    pub campagna: &'a str,
    pub partita: &'a str,
}
impl Archivio {
    /// Prende la cartella per sé finché il processo vive.
    pub fn apri(radice: PathBuf) -> Result<Archivio, String> {
        fs::create_dir_all(radice.join("partite")).map_err(|e| format!("Cartella dei salvataggi: {e}"))?;
        let blocco = fs::File::create(radice.join("server.blocco")).map_err(|e| format!("Cartella dei salvataggi: {e}"))?;
        blocco.try_lock().map_err(|_| format!("Un altro server di gioco sta già usando {}.", radice.display()))?;
        let a = Archivio { radice, _blocco: blocco, ricordi: None };
        for c in fs::read_dir(a.campagna("")).into_iter().flatten().flatten() {
            if c.file_name().to_string_lossy().starts_with(VIA) {
                let _ = fs::remove_dir_all(c.path()); // un'eliminazione rimasta a metà
            }
        }
        Ok(a)
    }
    /// Solo per le prove: non si aspetta che il disco confermi, non si rilegge ciò che si è appena scritto e i file restano aperti,
    /// perché a ogni chiusura l'antivirus li controlla da capo.
    pub fn di_fretta(self) -> Archivio {
        Archivio { ricordi: Some(Mutex::default()), ..self }
    }
    fn leggi(&self, f: &Path) -> Result<Option<Value>, Errore> {
        let Some(r) = &self.ricordi else { return leggi(f) };
        let mut r = r.lock().unwrap();
        let q = quando(match r.get(f).and_then(|x| x.file.as_ref()) { Some(x) => x.metadata(), None => fs::metadata(f) });
        if let Some(x) = r.get(f).filter(|x| Some(x.quando) == q) {
            return Ok(Some(x.busta.clone()));
        }
        let s = leggi(f)?;
        if let (Some(quando), Some(s)) = (q, &s) {
            r.insert(f.to_path_buf(), Ricordo { quando, busta: s.clone(), file: None });
        }
        Ok(s)
    }
    fn scrivi(&self, f: &Path, corpo: &[u8], busta: &Value) -> std::io::Result<()> {
        let Some(r) = &self.ricordi else { return scrivi(f, corpo) };
        let mut r = r.lock().unwrap();
        let mut x = match r.remove(f).and_then(|x| x.file).filter(|x| x.metadata().is_ok_and(|m| !m.permissions().readonly())) {
            Some(x) => x,
            None => fs::File::create(f)?,
        };
        let tutto = [firma(corpo).as_bytes(), b"\n", corpo].concat();
        x.rewind()?;
        x.write_all(&tutto)?;
        x.set_len(tutto.len() as u64)?;
        x.set_modified(SystemTime::now())?;
        if let Some(quando) = quando(x.metadata()) {
            r.insert(f.to_path_buf(), Ricordo { quando, busta: busta.clone(), file: Some(x) });
        }
        Ok(())
    }
    fn campagna(&self, nome: &str) -> PathBuf {
        if nome.is_empty() { self.radice.join("partite") } else { self.radice.join("prove").join(nome) }
    }
    fn cartella(&self, d: Dove) -> PathBuf {
        self.campagna(d.campagna).join(d.partita)
    }
    /// Vero anche se i file dentro sono rotti: quell'id non è libero.
    pub fn esiste(&self, d: Dove) -> bool {
        self.cartella(d).exists()
    }
    /// I posti che hanno almeno un file, anche rotto: `auto`, poi per numero.
    fn posti(&self, d: Dove) -> Vec<String> {
        let mut l: Vec<(u32, String)> = fs::read_dir(self.cartella(d)).into_iter().flatten().flatten()
            .filter_map(|f| { let n = f.file_name().into_string().ok()?; let p = n.split_once('.')?.0; Some((ordine(p)?, p.to_string())) }).collect();
        l.sort();
        l.dedup();
        l.into_iter().map(|(_, p)| p).collect()
    }
    /// Il primo numero dopo tutti quelli usati.
    pub fn nuovo(&self, d: Dove) -> String {
        self.posti(d).last().and_then(|p| ordine(p)).unwrap_or(0).saturating_add(1).to_string()
    }
    /// Le copie intere di un posto, dalla più avanzata.
    fn copie(&self, d: Dove, posto: &str) -> Result<Vec<(&'static str, Value)>, Errore> {
        let c = self.cartella(d);
        let mut l = vec![];
        for x in COPIE {
            // una partita della campagna sbagliata, spostata a mano, non si apre
            if let Some(s) = self.leggi(&c.join(format!("{posto}.{x}")))?.filter(|s| s["campagna"].as_str().unwrap_or("") == d.campagna) {
                l.push((x, s));
            }
        }
        l.sort_by_key(|(_, s)| std::cmp::Reverse(numero(s)));
        Ok(l)
    }
    /// Lo stato di un posto. `apri` dice se si riesce a usarlo: se no si prova l'altra copia.
    pub fn carica<T>(&self, d: Dove, posto: &str, apri: impl Fn(Value) -> Result<T, String>) -> Result<T, Errore> {
        let mut no = None;
        for (_, mut s) in self.copie(d, posto)? {
            match apri(s["stato"].take()) {
                Ok(t) => return Ok(t),
                Err(e) => no = no.or(Some(e)),
            }
        }
        Err(no.unwrap_or_else(|| "Salvataggio non trovato o illeggibile.".into()).into())
    }
    /// Il dispositivo a cui appartiene la partita; vuoto se non è ancora di nessuno.
    pub fn dispositivo(&self, d: Dove) -> String {
        self.posti(d).iter().filter_map(|p| Some(self.copie(d, p).ok()?.first()?.1["dispositivo"].as_str()?.to_string())).find(|s| !s.is_empty()).unwrap_or_default()
    }
    /// Riuscito solo quando tutte e due le copie sono sul disco. Ripeterlo dopo un errore non fa danni.
    pub fn salva(&self, d: Dove, posto: &str, stato: &impl serde::Serialize, titolo: &str, luogo: &str, dispositivo: &str) -> Result<(), Errore> {
        let copie = self.copie(d, posto)?;
        let ora = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
        let creata = match copie.first() {
            Some((_, s)) => s["creata"].clone(),
            None => self.posti(d).iter().find_map(|p| self.copie(d, p).ok()?.first().map(|(_, s)| s["creata"].clone())).unwrap_or_else(|| json!(ora)),
        };
        let n = copie.first().map_or(0, |(_, s)| numero(s)) + 1;
        let corto = |t: &str| t.chars().take(200).collect::<String>();
        let mut busta = json!({"n": n, "quando": ora, "creata": creata, "titolo": corto(titolo), "luogo": corto(luogo), "stato": stato});
        if !dispositivo.is_empty() {
            busta["dispositivo"] = json!(dispositivo);
        }
        if !d.campagna.is_empty() {
            busta["campagna"] = json!(d.campagna);
        }
        let corpo = serde_json::to_vec(&busta).map_err(|e| e.to_string())?;
        // la migliore si tocca per ultima
        let ultima = copie.first().map_or("b", |(x, _)| *x);
        let c = self.cartella(d);
        fs::create_dir_all(&c).map_err(disco)?;
        for x in COPIE.into_iter().filter(|x| *x != ultima).chain([ultima]) {
            self.scrivi(&c.join(format!("{posto}.{x}")), &corpo, &busta).map_err(disco)?;
        }
        Ok(())
    }
    /// Copia il posto com'è in `prima/<posto>-<versione della storia>`: si fa prima di adattarlo a una storia nuova.
    pub fn conserva(&self, d: Dove, posto: &str, versione: &str) -> Result<(), Errore> {
        let Some((x, _)) = self.copie(d, posto)?.into_iter().next() else { return Ok(()) };
        let c = self.cartella(d);
        let versione: String = versione.chars().filter(char::is_ascii_alphanumeric).take(40).collect();
        let (dir, nome) = (c.join("prima"), format!("{posto}-{versione}"));
        if leggi(&dir.join(&nome))?.is_some() {
            return Ok(());
        }
        fs::create_dir_all(&dir).map_err(disco)?;
        let tmp = dir.join(format!("{nome}.tmp"));
        fs::copy(c.join(format!("{posto}.{x}")), &tmp).map_err(disco)?;
        fs::File::options().write(true).open(&tmp).and_then(|f| f.sync_all()).map_err(disco)?;
        fs::rename(tmp, dir.join(nome)).map_err(disco)
    }
    /// Toglie un posto o tutta la partita. Vero se non ne resta niente.
    pub fn elimina(&self, d: Dove, posto: Option<&str>) -> Result<bool, Errore> {
        let c = self.cartella(d);
        if let Some(r) = &self.ricordi {
            r.lock().unwrap().retain(|f, _| !f.starts_with(&c)); // una cartella con file aperti non si può spostare
        }
        if let Some(p) = posto {
            // prima la copia più vecchia: se ci si ferma a metà il posto c'è ancora, com'era
            let mut l = self.copie(d, p)?.into_iter().map(|(x, _)| x).collect::<Vec<_>>();
            l.extend(COPIE.into_iter().filter(|x| !l.contains(x)).collect::<Vec<_>>());
            for x in l.into_iter().rev() {
                match fs::remove_file(c.join(format!("{p}.{x}"))) {
                    Err(e) if e.kind() != ErrorKind::NotFound => return Err(disco(e)),
                    _ => {}
                }
            }
            // con il posto se ne vanno le sue copie di prima
            for f in fs::read_dir(c.join("prima")).into_iter().flatten().flatten() {
                if f.file_name().to_string_lossy().split_once('-').is_some_and(|(n, _)| n == p) {
                    fs::remove_file(f.path()).map_err(disco)?;
                }
            }
            if !self.posti(d).is_empty() {
                return Ok(false);
            }
        }
        if c.exists() {
            // col nome cambiato è già sparita per tutti: svuotarla può anche riuscire dopo
            let via = self.campagna(d.campagna).join(format!("{VIA}{}", d.partita));
            let _ = fs::remove_dir_all(&via);
            fs::rename(&c, &via).map_err(disco)?;
            let _ = fs::remove_dir_all(&via);
        }
        Ok(true)
    }
    /// Le partite che un dispositivo ha in una campagna, più quelle che non sono ancora di nessuno: la più recente per prima. Si legge senza blocchi: di un posto che si sta scrivendo c'è sempre l'altra copia.
    /// `prosegue`: da questo nodo la storia va avanti, anche se quando si è salvato finiva lì.
    pub fn elenco(&self, campagna: &str, dispositivo: &str, prosegue: impl Fn(&str) -> bool) -> Value {
        let mut l: Vec<(f64, Value)> = vec![];
        for c in fs::read_dir(self.campagna(campagna)).into_iter().flatten().flatten() {
            let Some(id) = c.file_name().to_str().and_then(|n| id_partita(&json!(n)).ok()) else { continue };
            let d = Dove { campagna, partita: &id };
            if !suo(&self.dispositivo(d), dispositivo) {
                continue;
            }
            let posti: Vec<(String, Value)> = self.posti(d).into_iter().filter_map(|p| { let s = self.copie(d, &p).ok()?.into_iter().next()?.1; Some((p, s)) }).collect();
            let quando = |s: &Value| s["quando"].as_f64().unwrap_or(0.0);
            let Some(u) = posti.iter().map(|(_, s)| s).max_by(|a, b| quando(a).total_cmp(&quando(b))) else { continue };
            let st = &u["stato"];
            let chi = &st["protagonista"];
            let eroe = st["gruppo"].as_array().and_then(|g| g.iter().find(|p| p["id"] == *chi)).unwrap_or(&Value::Null);
            let proprio = pieno(&st["proprio"]);
            l.push((
                quando(u),
                json!({
                    "id": id, "protagonista": chi, "proprio": proprio,
                    "nome": if pieno(&eroe["intero"]) { &eroe["intero"] } else { &eroe["nome"] },
                    "ritratto": if proprio { &eroe["ritratto"] } else { chi },
                    "modo": st["modo"], "difficolta": st["difficolta"].as_str().unwrap_or(regole::difficolta::predefinita()), "creata": u["creata"], "finita": pieno(&st["finita"]) && (pieno(&st["morte"]) || !st["nodo"].as_str().is_some_and(&prosegue)),
                    "posti": posti.iter().map(|(p, s)| json!({"posto": p, "quando": s["quando"], "titolo": s["titolo"], "luogo": s["luogo"]})).collect::<Vec<_>>(),
                }),
            ));
        }
        l.sort_by(|a, b| b.0.total_cmp(&a.0));
        l.into_iter().map(|(_, v)| v).collect()
    }
}
