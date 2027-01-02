//! Il motore dentro il programma: gli stessi messaggi di PROTOCOLLO.md, senza WebSocket e con lo Studio sempre spento.
use merenvale::archivio::Archivio;
use merenvale::gioco::{richiesta, servi, Gioco};
use serde_json::{json, Map, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use storia::Storia;

pub struct Motore {
    radice: PathBuf,
    salvataggi: PathBuf,
    /// Quella scaricata, se si gioca quella; altrimenti il motore legge capitolo1.json dal programma.
    storia: Option<Arc<Storia>>,
    /// Si apre alla prima richiesta: se i salvataggi non si possono usare lo dice la pagina, e «Riprova» riprova.
    gioco: Mutex<Option<Arc<Gioco>>>,
}
impl Motore {
    pub fn nuovo(radice: PathBuf, salvataggi: PathBuf) -> Motore {
        Motore { radice, salvataggi, storia: None, gioco: Mutex::default() }
    }
    pub fn con_storia(mut self, storia: Option<Arc<Storia>>) -> Motore {
        self.storia = storia;
        self
    }
    fn gioco(&self) -> Result<Arc<Gioco>, String> {
        let mut g = self.gioco.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(g) = g.as_ref() {
            return Ok(g.clone());
        }
        let mut nuovo = Gioco::nuovo(self.radice.clone(), Archivio::apri(self.salvataggi.clone())?);
        if let Some(s) = &self.storia {
            nuovo = nuovo.con_storia(s.clone());
        }
        Ok(g.insert(Arc::new(nuovo)).clone())
    }
    /// La risposta a un messaggio della pagina.
    pub fn rispondi(&self, testo: &str) -> String {
        let (id, mut d) = match richiesta(testo) {
            Ok(q) => q,
            Err(e) => return json!({"id": null, "errore": e, "codice": 400}).to_string(),
        };
        // il dispositivo è uno solo, e si chiama come quello di chi gioca sul computer del server
        d["dispositivo"] = json!("pc");
        match d["op"].as_str() {
            Some("prepara") => return json!({"id": id, "ok": true}).to_string(),
            // ciò che dice il modello dello Studio non si accetta dalla pagina, e qui non c'è
            Some("nuova") => d["modello"] = Value::Null,
            _ => {}
        }
        match self.gioco() {
            Ok(g) => servi(&g, id, &d, &|_| Map::new()).0,
            Err(e) => json!({"id": id, "errore": e, "codice": 500}).to_string(),
        }
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn come_il_server_a_studio_spento() {
        let dati = std::env::temp_dir().join(format!("merenvale-app-{}", std::process::id()));
        let avventura = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../avventura");
        let chiedi = |m: &Motore, d: Value| serde_json::from_str::<Value>(&m.rispondi(&d.to_string())).unwrap();
        let m = Motore::nuovo(avventura.clone(), dati.join("salvataggi"));
        assert_eq!(chiedi(&m, json!({"op": "elenco"})), json!({"id": null, "errore": "Manca l’id della richiesta.", "codice": 400}));
        assert_eq!(chiedi(&m, json!({"id": 1, "op": "prepara", "scelte": {}})), json!({"id": 1, "ok": true}));
        let nuova = json!({"id": 2, "op": "nuova", "partita": "a1", "protagonista": "sera", "modo": "normale", "seme": 7, "modello": {"inizio": "sera"}});
        let r = chiedi(&m, nuova.clone());
        assert_eq!((&r["id"], &r["ok"]), (&json!(2), &json!(true)), "{r}");
        assert_eq!(chiedi(&m, nuova)["codice"], 400);
        assert_eq!(chiedi(&m, json!({"id": 3, "op": "salva", "partita": "a1", "versione": 1}))["codice"], 409);
        assert_eq!(chiedi(&m, json!({"id": 4, "op": "salva", "partita": "a1", "versione": r["versione"]}))["posto"], "auto");
        // la cartella è di un programma solo; lasciata, le partite ci sono ancora
        let altro = Motore::nuovo(avventura, dati.join("salvataggi"));
        assert_eq!(chiedi(&altro, json!({"id": 5, "op": "elenco"}))["codice"], 500);
        drop(m);
        assert_eq!(chiedi(&altro, json!({"id": 6, "op": "elenco"}))["partite"][0]["id"], "a1");
        drop(altro);
        std::fs::remove_dir_all(dati).unwrap();
    }
}
