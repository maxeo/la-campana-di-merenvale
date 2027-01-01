//! Le battute adattate al passato scritto da chi gioca: le ridice il modello dello studio, poche per volta, mentre chi gioca finisce la creazione o comincia a leggere.
//! Quelle che arrivano tardi valgono solo se non sono ancora state lette. Studio spento o risposta sbagliata: resta il testo della storia.
use crate::{studio, Server};
use merenvale::gioco::Lavoro;
use serde_json::{json, Map, Value};
use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use storia::adatta::{ridita, Battuta};

/// Quante battute per domanda: così le prime arrivano presto.
const PER_VOLTA: usize = 2;
const SCADENZA: Duration = Duration::from_secs(240);

/// Ciò che si sa del personaggio di adesso.
#[derive(Default)]
struct Memoria {
    chi: Value,
    ridite: Map<String, Value>,
    /// Chieste e non riuscite: non si chiedono di nuovo.
    scartate: HashSet<String>,
}
#[derive(Default)]
pub struct Adatta {
    memoria: Mutex<Memoria>,
    /// Conta solo l'ultimo lavoro cominciato. Il numero si prende subito: quello della creazione può aspettare a lungo lo studio e non deve passare davanti alla partita.
    giro: AtomicU64,
    /// Le scelte già guardate: scrivendo il nome la pagina le manda a ogni lettera.
    viste: Mutex<Value>,
}
fn chiudi<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Adatta {
    fn comincia(&self) -> u64 {
        self.giro.fetch_add(1, Ordering::SeqCst) + 1
    }
    fn scaduto(&self, mio: u64) -> bool {
        self.giro.load(Ordering::SeqCst) != mio
    }
    /// Le battute già pronte per quel personaggio.
    pub fn pronte(&self, chi: &Value) -> Map<String, Value> {
        let m = chiudi(&self.memoria);
        if m.chi == *chi { m.ridite.clone() } else { Map::new() }
    }
}
/// Mentre si crea il personaggio: appena si sa abbastanza si chiedono le battute dell'inizio più probabile, e si accende la voce.
pub fn in_creazione(s: &Arc<Server>, scelte: &Value) {
    if !scelte.is_object() {
        return; // roba mandata a caso
    }
    let pronto = scelte["nome"].as_str().is_some_and(|n| !n.trim().is_empty());
    // la pagina manda «n» anche quando il genere non è ancora scelto: allora conta il nome, che si scrive per ultimo
    if !pronto && scelte["genere"] == "n" {
        return;
    }
    let mut guardate = scelte.clone();
    guardate["nome"] = json!(pronto);
    // un passato scritto da poco può arrivare qui prima di essere chiesto allo studio: chiesto, si guarda di nuovo
    let passato = scelte["background"]["testo"].as_str().unwrap_or("").trim().to_string();
    guardate["chiesto"] = json!(s.inizi.chiesto(&passato));
    if std::mem::replace(&mut *chiudi(&s.adatta.viste), guardate.clone()) == guardate {
        return;
    }
    let (s, scelte, mio) = (s.clone(), scelte.clone(), s.adatta.comincia());
    tokio::spawn(async move {
        let modello = s.inizi.gia_chiesta(&passato).await;
        let g = s.clone();
        let Ok(Some((voci, lavoro))) = tokio::task::spawn_blocking(move || g.gioco.in_prova(&scelte, &modello)).await else { return };
        if s.adatta.scaduto(mio) {
            return;
        }
        if let Some(v) = voci {
            s.voci.chiedi(v);
        }
        if let Some(l) = lavoro {
            lavora(s, l, mio).await;
        }
    });
}
/// A partita aperta: le battute che mancano, e le voci.
pub fn in_partita(s: &Arc<Server>, partita: &Value) {
    let (s, partita, mio) = (s.clone(), partita.clone(), s.adatta.comincia());
    tokio::spawn(async move {
        let (g, p) = (s.clone(), partita.clone());
        let Ok(Some((voci, lavoro))) = tokio::task::spawn_blocking(move || g.gioco.da_preparare(&p)).await else { return };
        if let Some(v) = voci {
            s.voci.chiedi(v);
        }
        if let Some(l) = lavoro {
            lavora(s, l, mio).await;
        }
    });
}
async fn lavora(s: Arc<Server>, l: Lavoro, mio: u64) {
    let _turno = s.inizi.turno.clone().lock_owned().await;
    loop {
        if s.adatta.scaduto(mio) {
            return;
        }
        let (nuove, mancano) = {
            let mut m = chiudi(&s.adatta.memoria);
            if m.chi != l.chi {
                *m = Memoria { chi: l.chi.clone(), ..Memoria::default() };
            }
            let nuove: Map<String, Value> = l.battute.iter().filter_map(|b| m.ridite.get(&b.scritta).map(|v| (b.scritta.clone(), v.clone()))).collect();
            let mancano: Vec<Battuta> = l.battute.iter().filter(|b| !m.ridite.contains_key(&b.scritta) && !m.scartate.contains(&b.scritta)).take(PER_VOLTA).cloned().collect();
            (nuove, mancano)
        };
        if let Some(id) = l.partita.clone().filter(|_| !nuove.is_empty()) {
            let g = s.clone();
            match tokio::task::spawn_blocking(move || g.gioco.adatta(&id, &nuove)).await {
                Ok(Some(Some(v))) => s.voci.chiedi(v),
                Ok(Some(None)) => {}
                _ => return, // la partita è stata chiusa
            }
        }
        if mancano.is_empty() {
            return;
        }
        let Some(r) = domanda(s.studio, &l, &mancano).await else { return };
        let mut m = chiudi(&s.adatta.memoria);
        if m.chi != l.chi {
            return;
        }
        for (i, b) in mancano.into_iter().enumerate() {
            match r[i.to_string()].as_str().and_then(|t| ridita(&b, t, &l.chi)) {
                Some(t) => _ = m.ridite.insert(b.scritta, json!(t)),
                None => _ = m.scartate.insert(b.scritta),
            }
        }
    }
}
async fn domanda(porta: u16, l: &Lavoro, battute: &[Battuta]) -> Option<Value> {
    let mut corpo = l.chi.clone();
    if let Some(n) = &l.nome {
        corpo["nome"] = json!(n);
    }
    // la battuta dopo non si manda: il modello finiva per rispondere a quella
    corpo["battute"] = battute.iter().enumerate().map(|(i, b)| json!({"id": i.to_string(), "testo": b.detta, "prima": b.prima})).collect();
    let r = studio::chiedi(porta, "POST", "/api/avventura/adatta", true, corpo.to_string().as_bytes(), SCADENZA).await?;
    serde_json::from_slice::<Value>(&r.corpo).ok().filter(|v| r.codice == 200 && v["battute"].is_object()).map(|mut v| v["battute"].take())
}
