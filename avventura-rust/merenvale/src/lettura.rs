//! `leggi`: quello che la guida sa di un salvataggio. Legge solo il disco, come `elenco`: non apre partite, non prende caselle né versioni e non scrive.
use crate::archivio::{posto, Archivio, Dove, Errore};
use serde_json::{json, Value};

pub fn leggi(archivio: &Archivio, dove: Dove, quale: &Value) -> Result<Value, Errore> {
    archivio.carica(dove, &posto(quale)?, |st| {
        let eroe = st["gruppo"].as_array().and_then(|g| g.iter().find(|p| p["id"] == st["protagonista"])).ok_or("Salvataggio illeggibile.")?;
        if !st["variabili"].is_object() || !st["percorso"].is_array() {
            return Err("Salvataggio illeggibile.".into());
        }
        let nome = Some(&eroe["intero"]).filter(|n| n.as_str().is_some_and(|n| !n.is_empty())).unwrap_or(&eroe["nome"]);
        Ok(json!({"protagonista": st["protagonista"], "nome": nome, "classe": eroe["classe"], "variabili": st["variabili"], "percorso": st["percorso"], "scelte": st["usate"]}))
    })
}

#[cfg(test)]
mod prove {
    use super::*;
    use crate::gioco::Gioco;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::SystemTime;

    /// Una cartella di salvataggi tutta sua, tolta alla fine.
    struct Banco(PathBuf, Gioco);
    impl Banco {
        fn nuovo(nome: &str) -> Banco {
            let c = std::env::temp_dir().join(format!("merenvale-leggi-{}-{nome}", std::process::id()));
            let _ = fs::remove_dir_all(&c);
            let g = Gioco::nuovo(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../avventura"), Archivio::apri(c.clone()).unwrap());
            Banco(c, g)
        }
        fn si(&self, op: &str, d: Value) -> Value {
            self.1.esegui(op, &d, &|_| Default::default()).unwrap_or_else(|e| panic!("{op}: {}", e.testo))
        }
        fn no(&self, op: &str, d: Value) -> u16 {
            self.1.esegui(op, &d, &|_| Default::default()).unwrap_err().codice
        }
        /// Ogni file con contenuto e ora di scrittura.
        fn disco(&self) -> Vec<(PathBuf, Vec<u8>, SystemTime)> {
            let (mut da, mut l) = (vec![self.0.clone()], vec![]);
            while let Some(c) = da.pop() {
                for f in fs::read_dir(c).unwrap().flatten().filter(|f| f.file_name() != "server.blocco") {
                    if f.path().is_dir() {
                        da.push(f.path());
                    } else {
                        l.push((f.path(), fs::read(f.path()).unwrap(), f.metadata().unwrap().modified().unwrap()));
                    }
                }
            }
            l.sort();
            l
        }
        /// Una mossa qualunque fra quelle permesse.
        fn avanti(&self, p: &str, q: &Value) -> Value {
            let v = &q["vista"];
            let m = match v["opzioni"].as_array().and_then(|l| l.iter().find(|o| !o["chiusa"].is_string() && o["chiusa"] != true)) {
                Some(o) if v["continua"] != true => json!({"t": "scegli", "i": o["i"]}),
                _ => json!({"t": "continua"}),
            };
            self.si("mossa", json!({"partita": p, "versione": q["versione"], "mossa": m}))
        }
    }
    impl Drop for Banco {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn nuova(p: &str, modo: &str) -> Value {
        json!({"partita": p, "protagonista": "sera", "modo": modo, "seme": 5})
    }

    /// Partita aperta con passi non salvati: `leggi` dà il disco, e i passi restano dov'erano.
    #[test]
    fn aperta() {
        let b = Banco::nuovo("aperta");
        let mut q = b.si("nuova", nuova("una", "normale"));
        q = b.avanti("una", &q);
        q["versione"] = b.si("salva", json!({"partita": "una", "versione": q["versione"]}))["versione"].clone();
        let salvata = q["stato"].clone();
        for _ in 0..4 {
            q = b.avanti("una", &q);
        }
        assert_eq!(q["salvata"], false);
        assert_ne!(q["stato"]["passi"], salvata["passi"]);
        let (disco, prima) = (b.disco(), b.si("stato", json!({"partita": "una"})));
        for _ in 0..50 {
            let l = b.si("leggi", json!({"partita": "una"}));
            assert_eq!((&l["variabili"], &l["percorso"], &l["scelte"]), (&salvata["variabili"], &salvata["percorso"], &salvata["usate"]));
            assert_eq!((&l["protagonista"], &l["classe"]), (&json!("sera"), &json!("Paladina")));
            assert_eq!(l.as_object().unwrap().len(), 6, "solo quello che serve alla guida");
        }
        assert_eq!(b.si("stato", json!({"partita": "una"})), prima, "stato, versione e «salvata» com'erano");
        assert_eq!(b.disco(), disco, "nessuna scrittura");
        let dopo = b.avanti("una", &q);
        assert_eq!(dopo["versione"].as_u64().unwrap(), q["versione"].as_u64().unwrap() + 1, "nessun numero di versione consumato");
    }
    /// Partita chiusa: resta chiusa. «Senza ritorno» compreso.
    #[test]
    fn chiusa() {
        let b = Banco::nuovo("chiusa");
        for modo in ["normale", "senza_ritorno"] {
            let p = modo.replace('_', "");
            let q = b.si("nuova", nuova(&p, modo));
            let v = b.si("salva", json!({"partita": p, "versione": q["versione"]}))["versione"].clone();
            b.si("chiudi", json!({"partita": p, "versione": v}));
            let disco = b.disco();
            assert_eq!(b.si("leggi", json!({"partita": p}))["percorso"], q["stato"]["percorso"]);
            assert_eq!(b.no("stato", json!({"partita": p})), 404, "leggere non apre");
            assert_eq!(b.disco(), disco);
        }
    }
    /// Ciò che manca o è rotto si rifiuta senza creare né aggiustare niente; con una copia sola intera si legge quella.
    #[test]
    fn rotta() {
        let b = Banco::nuovo("rotta");
        for d in [json!({"partita": "nessuna"}), json!({"partita": "../una"}), json!({}), json!({"partita": "una", "posto": 0}), json!({"partita": "una", "storia": "../x"})] {
            assert_eq!(b.no("leggi", d), 400);
        }
        assert!(b.disco().is_empty() && fs::read_dir(b.0.join("partite")).unwrap().next().is_none());
        let q = b.si("nuova", nuova("una", "normale"));
        b.si("salva", json!({"partita": "una", "versione": q["versione"]}));
        fs::write(b.0.join("partite/una/auto.a"), "rovinato").unwrap();
        let disco = b.disco();
        assert_eq!(b.si("leggi", json!({"partita": "una"}))["variabili"], q["stato"]["variabili"]);
        assert_eq!(b.disco(), disco, "la copia rotta non si tocca");
        fs::write(b.0.join("partite/una/auto.b"), "rovinato").unwrap();
        assert_eq!(b.no("leggi", json!({"partita": "una"})), 400);
    }
    /// Ogni dispositivo vede e tocca solo le sue partite; quelle di prima, senza padrone, sono di chi le apre e salva.
    #[test]
    fn dispositivi() {
        let b = Banco::nuovo("dispositivi");
        let elenco = |chi: &str| {
            let mut l: Vec<String> = b.si("elenco", json!({"dispositivo": chi}))["partite"].as_array().unwrap().iter().map(|p| p["id"].as_str().unwrap().into()).collect();
            l.sort();
            l
        };
        let crea = |p: &str, chi: &str| {
            let mut d = nuova(p, "normale");
            d["dispositivo"] = json!(chi);
            let q = b.si("nuova", d);
            b.si("salva", json!({"partita": p, "versione": q["versione"], "dispositivo": chi}))["versione"].clone()
        };
        let (v, _, w) = (crea("mia", "telefono"), crea("sua", "pc"), crea("vecchia", ""));
        assert_eq!(elenco("telefono"), ["mia", "vecchia"]);
        assert_eq!(elenco("pc"), ["sua", "vecchia"]);
        // aperta o chiusa, di un altro non si tocca
        for _ in 0..2 {
            for op in ["leggi", "stato", "carica", "salva", "elimina", "chiudi"] {
                assert_eq!(b.no(op, json!({"partita": "mia", "versione": v, "dispositivo": "pc"})), 403, "{op}");
            }
            let _ = b.1.esegui("chiudi", &json!({"partita": "mia", "versione": v, "dispositivo": "telefono"}), &|_| Default::default());
        }
        b.si("chiudi", json!({"partita": "vecchia", "versione": w}));
        let q = b.si("carica", json!({"partita": "vecchia", "dispositivo": "telefono"}));
        assert_eq!(b.no("stato", json!({"partita": "vecchia", "dispositivo": "pc"})), 403, "adesso la gioca il telefono");
        b.si("salva", json!({"partita": "vecchia", "versione": q["versione"], "dispositivo": "telefono"}));
        assert_eq!(elenco("pc"), ["sua"]);
        assert_eq!(b.si("carica", json!({"partita": "mia", "dispositivo": "telefono"}))["stato"]["protagonista"], "sera");
    }
}
