//! L'elenco di ciò che il programma ha fatto da quando è aperto: lo mostra il launcher.
use serde::Serialize;
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

const MASSIMO: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Esito {
    Corso,
    Bene,
    /// Fermata da chi gioca, o rimandata: non è un guasto.
    Fermo,
    Male,
}
#[derive(Clone, Serialize)]
pub struct Riga {
    id: u64,
    /// Millisecondi, come Date.now().
    ora: u64,
    testo: String,
    esito: Esito,
}
#[derive(Default)]
pub struct Attivita(Mutex<(u64, Vec<Riga>)>);

impl Attivita {
    fn dentro(&self) -> MutexGuard<'_, (u64, Vec<Riga>)> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
    /// Una riga nuova; il numero serve a `finisci`.
    pub fn segna(&self, testo: impl Into<String>, esito: Esito) -> u64 {
        let mut d = self.dentro();
        d.0 += 1;
        let id = d.0;
        d.1.insert(0, Riga { id, ora: SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_millis() as u64), testo: testo.into(), esito });
        d.1.truncate(MASSIMO);
        id
    }
    pub fn finisci(&self, id: u64, testo: impl Into<String>, esito: Esito) {
        if let Some(r) = self.dentro().1.iter_mut().find(|r| r.id == id) {
            (r.testo, r.esito) = (testo.into(), esito);
        }
    }
    /// La riga non serviva: non c'era niente da fare.
    pub fn togli(&self, id: u64) {
        self.dentro().1.retain(|r| r.id != id);
    }
    /// Dalla più recente.
    pub fn righe(&self) -> Vec<Riga> {
        self.dentro().1.clone()
    }
}
/// I byte in MB, come li legge chi gioca.
pub fn mega(b: u64) -> String {
    format!("{} MB", (b as f64 / 1e6).round().max(1.0))
}
