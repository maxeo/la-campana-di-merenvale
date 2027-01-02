//! Le versioni del gioco sul disco, una cartella ciascuna, e quale si usa. Una versione nuova si prepara in disparte:
//! quella di prima resta intera finché `attuale.json` non cambia, e cambia in un colpo solo, per ultimo.
use crate::pacco::{impronta, Carta, Guasto};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};

/// L'elenco dei file di una versione, scritto da attrezzi/pacco.mjs. Accanto al gioco, gli dice anche di essere quello separato.
const ELENCO: &str = "pacco.json";
const ATTUALE: &str = "attuale.json";
/// Aperto, il gioco pesa meno di questo; serve contro uno zip fatto per riempire il disco.
const APERTO: u64 = 1_000_000_000;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Attuale {
    versione: Option<Version>,
    /// Quella di prima, se c'è ancora.
    prima: Option<Version>,
    /// Quella attuale si è già aperta bene almeno una volta.
    provata: bool,
    /// Non si sono aperte: si possono riprovare, ma solo se lo chiede chi gioca.
    guaste: Vec<Version>,
}
#[derive(Deserialize)]
struct Elenco {
    versione: Version,
    eseguibile: String,
    file: Vec<(String, u64, String)>,
}
#[derive(Clone, Debug)]
pub struct Versione {
    pub numero: Version,
    pub cartella: PathBuf,
    pub eseguibile: PathBuf,
}
pub struct Deposito(PathBuf);

/// Un percorso dentro la cartella della versione, mai fuori.
fn dentro(p: &str) -> bool {
    !p.is_empty() && !p.contains(['\\', ':']) && Path::new(p).components().all(|c| matches!(c, Component::Normal(_)))
}
fn elenco(d: &Path) -> Option<Elenco> {
    let e: Elenco = serde_json::from_slice(&fs::read(d.join(ELENCO)).ok()?).ok()?;
    (dentro(&e.eseguibile) && e.file.iter().all(|f| dentro(&f.0)) && e.file.iter().any(|f| f.0 == e.eseguibile)).then_some(e)
}
/// Scrive un file intero o niente, anche se manca la corrente a metà.
fn scrivi(f: &Path, b: &[u8]) -> io::Result<()> {
    let tmp = f.with_extension("tmp");
    let mut x = File::create(&tmp)?;
    x.write_all(b)?;
    x.sync_all()?;
    drop(x);
    fs::rename(tmp, f)
}
/// Su Windows un antivirus può tenere un file per un attimo.
fn insisti<T>(mut fai: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    for _ in 0..20 {
        if let Ok(t) = fai() {
            return Ok(t);
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    fai()
}

impl Deposito {
    pub fn nuovo(cartella: PathBuf) -> Deposito {
        Deposito(cartella)
    }
    pub fn scaricati(&self) -> PathBuf {
        self.0.join("scaricati")
    }
    /// Il gioco lo scrive quando la sua pagina è viva.
    pub fn avviato(&self) -> PathBuf {
        self.0.join("avviato")
    }
    /// Il gioco tiene questo file per sé finché è aperto, anche se l'ha aperto qualcun altro.
    pub fn aperto(&self) -> bool {
        File::open(self.0.join("aperto")).is_ok_and(|f| matches!(f.try_lock_shared(), Err(fs::TryLockError::WouldBlock)))
    }
    fn stato(&self) -> Attuale {
        fs::read(self.0.join(ATTUALE)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }
    fn segna(&self, a: &Attuale) -> io::Result<()> {
        scrivi(&self.0.join(ATTUALE), &serde_json::to_vec(a)?)
    }
    /// La versione, se sul disco c'è tutta: i file ci sono e sono lunghi il giusto. Le impronte le guarda `rovinati`.
    fn intera(&self, v: &Version) -> Option<Versione> {
        let cartella = self.0.join(v.to_string());
        let e = elenco(&cartella).filter(|e| e.versione == *v)?;
        e.file.iter().all(|(f, n, _)| cartella.join(f).metadata().is_ok_and(|m| m.len() == *n)).then(|| Versione { numero: v.clone(), eseguibile: cartella.join(&e.eseguibile), cartella })
    }
    /// Quella che si usa: l'attuale o, se è rovinata, quella di prima.
    pub fn attuale(&self) -> Option<Versione> {
        let a = self.stato();
        a.versione.iter().chain(&a.prima).find_map(|v| self.intera(v)).or_else(|| {
            // `attuale.json` si è perso: la più nuova fra quelle intere
            let mut l: Vec<Version> = fs::read_dir(&self.0).ok()?.flatten().filter_map(|f| Version::parse(f.file_name().to_str()?).ok()).filter(|v| !a.guaste.contains(v)).collect();
            l.sort();
            l.iter().rev().find_map(|v| self.intera(v))
        })
    }
    pub fn guasta(&self, v: &Version) -> bool {
        self.stato().guaste.contains(v)
    }
    /// All'apertura, a gioco chiuso: via ciò che è rimasto a metà e le versioni che non servono più.
    pub fn pulisci(&self) {
        if self.aperto() {
            return;
        }
        let (a, usata) = (self.stato(), self.attuale().map(|v| v.numero));
        for f in fs::read_dir(&self.0).into_iter().flatten().flatten() {
            let nome = f.file_name().to_string_lossy().into_owned();
            let serve = |v: &Version| usata.as_ref() == Some(v) || a.prima.as_ref() == Some(v) || a.versione.as_ref() == Some(v) && self.intera(v).is_some();
            if nome == "in-arrivo" || nome.starts_with("via-") || Version::parse(&nome).is_ok_and(|v| !serve(&v)) {
                let _ = fs::remove_dir_all(f.path());
            }
        }
    }
    /// Apre il pacco e lo mette al posto di quello di adesso. Il file dev'essere già stato confrontato con la carta: qui si rifà, subito prima di aprirlo.
    pub fn installa(&self, c: &Carta, file: &Path, avanza: impl FnMut(u64)) -> Result<Versione, Guasto> {
        if self.aperto() {
            return Err(Guasto::Aperto);
        }
        if !c.vale(file)? {
            return Err(Guasto::Rovinato);
        }
        let (arrivo, posto) = (self.0.join("in-arrivo"), self.0.join(c.versione.to_string()));
        if arrivo.exists() {
            insisti(|| fs::remove_dir_all(&arrivo))?;
        }
        fs::create_dir_all(&arrivo)?;
        let prepara = || -> Result<(), Guasto> {
            apri_zip(file, &arrivo, avanza)?;
            let e = elenco(&arrivo).filter(|e| e.versione == c.versione).ok_or(Guasto::Rovinato)?;
            let giusti = e.file.iter().all(|(f, n, _)| arrivo.join(f).metadata().is_ok_and(|m| m.len() == *n));
            if giusti { Ok(()) } else { Err(Guasto::Rovinato) }
        };
        if let Err(g) = prepara() {
            let _ = fs::remove_dir_all(&arrivo);
            return Err(g);
        }
        // il gioco si può aprire anche da solo, mentre si preparava
        if self.aperto() {
            return Err(Guasto::Aperto);
        }
        // quella a cui tornare è l'ultima che si è aperta bene; se l'attuale non si è mai aperta, quella prima di lei
        let (adesso, a) = (self.attuale().map(|v| v.numero).filter(|v| *v != c.versione), self.stato());
        let vecchia = a.prima.filter(|v| *v != c.versione && self.intera(v).is_some());
        let prima = if a.provata { adesso.or(vecchia) } else { vecchia.or(adesso) };
        if posto.exists() {
            // la stessa versione, da rimettere a posto
            let via = self.0.join(format!("via-{}", c.versione));
            let _ = fs::remove_dir_all(&via);
            insisti(|| fs::rename(&posto, &via))?;
            if let Err(e) = insisti(|| fs::rename(&arrivo, &posto)) {
                let _ = fs::rename(&via, &posto);
                return Err(e.into());
            }
            let _ = fs::remove_dir_all(via);
        } else {
            insisti(|| fs::rename(&arrivo, &posto))?;
        }
        let mut a = self.stato();
        a.guaste.retain(|v| *v != c.versione);
        (a.versione, a.prima, a.provata) = (Some(c.versione.clone()), prima, false);
        self.segna(&a)?;
        self.pulisci();
        self.intera(&c.versione).ok_or(Guasto::Disco)
    }
    /// La versione si è aperta: d'ora in poi ci si fida.
    pub fn bene(&self, v: &Version) {
        let mut a = self.stato();
        if a.versione.as_ref() == Some(v) && !a.provata {
            a.provata = true;
            let _ = self.segna(&a);
        }
    }
    /// La versione nuova non si è aperta: si rimette quella di prima, se c'è ed è intera.
    pub fn torna_indietro(&self, v: &Version) -> Option<Versione> {
        let mut a = self.stato();
        if a.versione.as_ref() != Some(v) || a.provata {
            return None;
        }
        let prima = a.prima.take().and_then(|p| self.intera(&p))?;
        a.guaste.push(v.clone());
        (a.versione, a.provata) = (Some(prima.numero.clone()), false);
        self.segna(&a).ok()?;
        self.pulisci();
        Some(prima)
    }
    /// Rilegge tutti i file della versione. Quanti non sono più quelli del pacco.
    pub fn rovinati(&self, v: &Versione, mut avanza: impl FnMut(u64, u64)) -> usize {
        let Some(e) = elenco(&v.cartella) else { return 1 };
        let (totale, mut fatti) = (e.file.iter().map(|f| f.1).sum(), 0);
        e.file.iter().filter(|(f, n, sha)| {
            fatti += n;
            avanza(fatti, totale);
            impronta(&v.cartella.join(f)).ok().as_ref() != Some(sha)
        }).count()
    }
}

fn apri_zip(file: &Path, dove: &Path, mut avanza: impl FnMut(u64)) -> Result<(), Guasto> {
    let mut z = zip::ZipArchive::new(io::BufReader::new(File::open(file)?)).map_err(|_| Guasto::Rovinato)?;
    let mut resta = APERTO;
    for i in 0..z.len() {
        let mut f = z.by_index(i).map_err(|_| Guasto::Rovinato)?;
        let nome = f.name().map_err(|_| Guasto::Rovinato)?.into_owned();
        if !dentro(&nome) || f.is_dir() || f.is_symlink() {
            return Err(Guasto::Rovinato);
        }
        resta = resta.checked_sub(f.size()).ok_or(Guasto::Rovinato)?;
        let p = dove.join(&nome);
        fs::create_dir_all(p.parent().expect("sta in una cartella"))?;
        let mut x = File::create(&p)?;
        let atteso = f.size();
        // gli errori di lettura sono dello zip, quelli di scrittura del disco
        let mut b = [0; 65536];
        let mut scritti = 0;
        loop {
            let n = io::Read::read(&mut f, &mut b).map_err(|_| Guasto::Rovinato)?;
            if n == 0 {
                break;
            }
            scritti += n as u64;
            if scritti > atteso {
                return Err(Guasto::Rovinato);
            }
            x.write_all(&b[..n])?;
            avanza(APERTO - resta - atteso + scritti);
        }
        x.sync_all()?;
        #[cfg(unix)]
        if f.unix_mode().is_some_and(|m| m & 0o100 != 0) {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&p, fs::Permissions::from_mode(0o755))?;
        }
    }
    Ok(())
}
