//! La storia è un contenuto a sé: testi, scelte, scontri e mappe si scaricano senza un programma nuovo.
//! Ce n'è sempre una dentro il programma; se ne è arrivata una più nuova, e il motore la sa giocare tutta, vale quella.
//! Si sceglie all'apertura e non cambia più: ciò che si scarica mentre il gioco è aperto entra la volta dopo.
//!
//! In `releases/download/storia/` stanno `storia.json` e gli archivi. `storia.json` è `{"dati": …, "firma": …}`: `dati` è il testo
//! dell'elenco (numero della storia, programma più vecchio che la gioca, archivi con la loro impronta), `firma` la sua firma
//! minisign, con la stessa chiave degli aggiornamenti. Sta tutto in un file perché si sostituisca in un colpo solo.
//! Sul disco ogni storia ha la sua cartella `v<numero>`: quella di prima resta finché non ne arriva un'altra buona.
use crate::attivita::{Attivita, Esito};
use archivi::{aggiorna, controlla, Gruppo, Pacchetti};
use base64::{engine::general_purpose::STANDARD, Engine};
use minisign_verify::{PublicKey, Signature};
use semver::Version;
use serde::Deserialize;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use storia::Storia;

/// L'elenco è piccolo, e la storia pesa meno di un mega: oltre non è roba nostra.
const ELENCO: u64 = 256 * 1024;
const ARCHIVI: u64 = 50_000_000;
const TESTI: &str = "storia/capitolo1.json";
const CARTA: &str = "storia/viaggio-carta.json";

#[derive(Deserialize)]
struct Firmato {
    dati: String,
    firma: String,
}
#[derive(Deserialize)]
struct Dati {
    tipo: String,
    versione: u64,
    motore: Version,
    gruppo: Gruppo,
}

/// La storia scaricata che si gioca adesso.
pub struct Scaricata {
    pub numero: u64,
    pub storia: Arc<Storia>,
    /// La carta dei viaggi, che la pagina legge per conto suo.
    pub carta: Option<Vec<u8>>,
}

#[derive(Default)]
struct Dentro {
    lavora: bool,
    fatti: u64,
    totale: u64,
    /// Scaricata adesso: entra alla prossima apertura.
    pronta: Option<u64>,
    detto: String,
}
pub struct Pacchetto {
    cartella: PathBuf,
    /// Le Release, con la barra in fondo.
    base: String,
    chiave: String,
    mia: Version,
    /// Il numero di quella che si sta giocando: scaricata, o quella dentro il programma.
    numero: u64,
    attivita: Arc<Attivita>,
    dentro: Mutex<Dentro>,
    annulla: AtomicBool,
}

/// Perché un pacchetto non si usa, detto a chi gioca.
fn rifiuto(e: impl std::fmt::Display) -> String {
    format!("La storia scaricata non va bene e non la uso. ({e})")
}
fn firmato(dati: &str, firma: &str, chiave: &str) -> bool {
    let testo = |t: &str| String::from_utf8(STANDARD.decode(t.trim()).ok()?).ok();
    let chiave = testo(chiave).and_then(|t| PublicKey::decode(&t).ok());
    let firma = testo(firma).and_then(|t| Signature::decode(&t).ok());
    chiave.zip(firma).is_some_and(|(k, f)| k.verify(dati.as_bytes(), &f, false).is_ok())
}
/// Il numero della storia dentro il programma.
pub fn di_base(avventura: &Path) -> u64 {
    fs::read(avventura.join("capitolo1.json")).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).and_then(|v| v["pacchetto"].as_u64()).unwrap_or(0)
}
/// Una cartella `v<numero>` letta e controllata per intero: impronte, testi, e ciò che il motore deve saper fare.
fn apri(cartella: &Path, numero: u64, mia: &Version) -> Result<Scaricata, String> {
    let (p, g) = Pacchetti::apri(cartella).map_err(rifiuto)?;
    let esame = controlla(&g, cartella, |_, _| {}, || false).map_err(rifiuto)?;
    if !esame.mancanti.is_empty() || !esame.rovinati.is_empty() {
        return Err(rifiuto("i file sono rovinati"));
    }
    let testo = p.leggi(TESTI).and_then(|b| String::from_utf8(b).ok()).ok_or_else(|| rifiuto("mancano i testi"))?;
    let s = storia::controllo::controlla(&testo).map_err(rifiuto)?;
    let motore = s.motore.as_deref().and_then(|m| Version::parse(m).ok()).ok_or_else(|| rifiuto("non dice che programma vuole"))?;
    if motore > *mia || s.pacchetto != numero {
        return Err(rifiuto("non è per questo programma"));
    }
    Ok(Scaricata { numero, carta: p.leggi(CARTA), storia: Arc::new(s) })
}
/// Le cartelle delle storie scaricate, dalla più nuova.
fn cartelle(d: &Path) -> Vec<(u64, PathBuf)> {
    let mut l: Vec<_> = fs::read_dir(d).into_iter().flatten().flatten().filter_map(|f| Some((f.file_name().to_str()?.strip_prefix('v')?.parse().ok()?, f.path()))).collect();
    l.sort_by_key(|x| std::cmp::Reverse(x.0));
    l
}
/// All'apertura: la più nuova che va bene, se è più nuova di quella dentro il programma. Con lei resta quella di prima;
/// le altre, e quelle rotte, si tolgono.
pub fn scegli(d: &Path, base: u64, mia: &Version, attivita: &Attivita) -> Option<Scaricata> {
    let (mut scelta, mut di_riserva) = (None, false);
    for (numero, cartella) in cartelle(d) {
        if numero > base && scelta.is_none() {
            match apri(&cartella, numero, mia) {
                Ok(s) => {
                    scelta = Some(s);
                    continue;
                }
                Err(e) => {
                    attivita.segna(e, Esito::Male);
                }
            }
        } else if numero > base && !di_riserva {
            di_riserva = true;
            continue;
        }
        let _ = fs::remove_dir_all(cartella);
    }
    scelta
}

impl Pacchetto {
    pub fn nuovo(cartella: PathBuf, base: String, chiave: String, mia: Version, numero: u64, attivita: Arc<Attivita>) -> Pacchetto {
        Pacchetto { cartella, base, chiave, mia, numero, attivita, dentro: Mutex::default(), annulla: AtomicBool::new(false) }
    }
    fn dentro(&self) -> MutexGuard<'_, Dentro> {
        self.dentro.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn stato(&self) -> Value {
        let d = self.dentro();
        json!({"numero": self.numero, "pronta": d.pronta, "lavora": d.lavora, "fatti": d.fatti, "totale": d.totale, "detto": d.detto})
    }
    /// Cerca una storia nuova e, se il programma la sa giocare, la scarica: pesa poco ed entra solo alla prossima apertura.
    pub fn controlla(self: &Arc<Self>) {
        let mut d = self.dentro();
        if d.lavora {
            return;
        }
        (d.lavora, d.fatti, d.totale, d.detto) = (true, 0, 0, String::new());
        drop(d);
        // nelle attività finisce solo ciò che è successo: una storia arrivata, o una che non si può usare
        let p = self.clone();
        std::thread::spawn(move || {
            let r = p.prendi();
            let mut d = p.dentro();
            d.lavora = false;
            let notizia = match r {
                Ok(Some(n)) => {
                    d.pronta = Some(n);
                    Some(("La storia nuova è arrivata: entra la prossima volta che apri il gioco.".to_string(), Esito::Bene))
                }
                Ok(None) => None,
                Err((t, e)) => {
                    d.detto.clone_from(&t);
                    Some((t, e)).filter(|_| !matches!(e, Esito::Corso))
                }
            };
            drop(d);
            if let Some((testo, esito)) = notizia {
                p.attivita.segna(testo, esito);
            }
        });
    }
    /// Il numero della storia appena arrivata, o None se non ce n'è di più nuove.
    fn prendi(&self) -> Result<Option<u64>, (String, Esito)> {
        // `Corso` sta per «non è una notizia»: senza rete lo dice già il controllo delle versioni
        let rete = || ("Non c’è rete: per ora resta la storia che hai.".to_string(), Esito::Corso);
        let male = |t: &str| (format!("{t} Resta la storia che hai."), Esito::Male);
        let prova = self.base.starts_with("http://127.0.0.1:");
        let mut r = archivi::chiedi(&format!("{}storia/storia.json", self.base), 0, prova).map_err(|_| rete())?;
        match r.status().as_u16() {
            200 => {}
            404 | 410 => return Ok(None), // non ne è ancora uscita nessuna
            _ => return Err(rete()),
        }
        let t = r.body_mut().with_config().limit(ELENCO).read_to_string().map_err(|_| rete())?;
        let f: Firmato = serde_json::from_str(&t).map_err(|_| male("L’elenco della storia è rovinato."))?;
        if !firmato(&f.dati, &f.firma, &self.chiave) {
            return Err(male("La firma della storia non è la nostra."));
        }
        let dati: Dati = serde_json::from_str(&f.dati).map_err(|_| male("L’elenco della storia è rovinato."))?;
        if dati.tipo != "merenvale-storia" || dati.gruppo.nome != "storia" || dati.gruppo.percorsi != ["storia/"] {
            return Err(male("L’elenco della storia è rovinato."));
        }
        // indietro non si torna: un elenco vecchio, anche se firmato, non vale
        let mia = cartelle(&self.cartella).first().map_or(0, |x| x.0).max(self.numero);
        if dati.versione <= mia {
            return Ok(Some(mia).filter(|n| *n > self.numero));
        }
        if dati.motore > self.mia {
            return Err((format!("C’è una storia nuova, ma vuole il gioco {}: aggiorna il gioco. Per ora resta quella che hai.", dati.motore), Esito::Fermo));
        }
        let totale = dati.gruppo.archivi.iter().fold(0u64, |n, a| n.saturating_add(a.byte));
        if totale > ARCHIVI {
            return Err(male("La storia pubblicata è troppo grande."));
        }
        let uscita = dati.gruppo.archivi.first().map_or("", |a| a.uscita.as_str());
        if uscita != "storia" {
            return Err(male("L’elenco della storia è rovinato."));
        }
        // si scarica in disparte: la cartella prende il suo nome solo dopo che il controllo è passato
        let parziale = self.cartella.join("in-arrivo");
        aggiorna(&dati.gruppo, &self.base, &parziale, |f, t| (self.dentro().fatti, self.dentro().totale) = (f, t), || self.annulla.load(Ordering::SeqCst)).map_err(|e| match e {
            archivi::Errore::Rete | archivi::Errore::Assenti => rete(),
            archivi::Errore::Corrotto => male("La storia è arrivata rovinata."),
            _ => male("Non riesco a scrivere la storia sul disco."),
        })?;
        if let Err(e) = apri(&parziale, dati.versione, &self.mia) {
            let _ = fs::remove_dir_all(&parziale);
            return Err((e, Esito::Male));
        }
        fs::rename(&parziale, self.cartella.join(format!("v{}", dati.versione))).map_err(|_| male("Non riesco a scrivere la storia sul disco."))?;
        Ok(Some(dati.versione))
    }
}
