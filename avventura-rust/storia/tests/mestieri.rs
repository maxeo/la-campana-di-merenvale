//! Barbaro, ranger e stregone fuori dalla battaglia: creazione, livello 2, riposi, il capitolo dall'inizio alla fine.
use regole::schede::Scheda;
use regole::Fase;
use serde_json::{json, Value};
use storia::{creazione, schede, Avvio, Partita, Storia};

/// Ogni classe con le sue scelte.
fn tutte() -> [(&'static str, Value); 4] {
    [("barbaro", json!({})), ("ranger", json!({})), ("stregone", json!({"origine": "draconica"})), ("stregone", json!({"origine": "rintocco"}))]
}
fn storia() -> Storia {
    let v = json!({"versione": "prova", "inizio": {"pizzik": "a", "fenwald": "a", "campana": "a", "rete": "a", "corsia": "a", "miniera": "a", "tetti": "a", "carico": "a", "commilitone": "a", "fede_buona": "a", "fede_neutra": "a", "fede_malvagia": "a"}, "variabili": {}, "nodi": {
        "a": {"luogo": "piazza", "blocchi": [], "opzioni": [{"testo": "breve", "a": "breve"}, {"testo": "lungo", "a": "lungo"}, {"testo": "livello", "a": "livello"}]},
        "breve": {"luogo": "piazza", "blocchi": [], "effetti": [{"t": "riposo", "tipo": "breve"}], "opzioni": [{"testo": "a", "a": "a"}]},
        "lungo": {"luogo": "piazza", "blocchi": [], "effetti": [{"t": "riposo", "tipo": "lungo"}], "opzioni": [{"testo": "a", "a": "a"}]},
        "livello": {"luogo": "piazza", "blocchi": [], "speciale": {"t": "livello", "liv": 2}, "passaggi": [{"a": "a"}]},
    }});
    Storia::leggi(&v.to_string()).unwrap()
}
fn scelte(classe: &str, piu: &Value) -> Value {
    let mut s = creazione::proposta(classe).unwrap();
    s["nome"] = json!("Prova");
    for (k, v) in piu.as_object().unwrap() {
        s[k] = v.clone();
    }
    s
}
fn partita(st: &Storia, s: &Value, seme: i64) -> Partita {
    Partita::nuova(st, &Avvio { protagonista: s["inizio"].as_str().unwrap(), senza_ritorno: false, seme: json!(seme), id: "x", proprio: Some(s) }).unwrap()
}
fn vai(p: &mut Partita, i: usize) {
    p.mossa(&storia(), &json!({"t": "scegli", "i": i})).unwrap();
}

#[test]
fn si_creano_con_ogni_razza() {
    for (classe, piu) in tutte() {
        for razza in creazione::RAZZE.keys() {
            let mut s = scelte(classe, &piu);
            (s["razza"], s["bonus"]) = (json!(razza), json!(null));
            s = creazione::completa(&s).unwrap();
            let mut p = creazione::crea(&s).unwrap_or_else(|e| panic!("{classe} {razza}: {e}"));
            // ciò che viene dalla sottorazza lo prova sottorazze.rs
            let sue = p["stirpe"]["magie"].as_array().cloned().unwrap_or_default();
            p["magie"].as_array_mut().unwrap().retain(|m| !sue.contains(m));
            p["ca"] = json!(p["ca"].as_i64().unwrap() - p["stirpe"]["ca"].as_i64().unwrap_or(0));
            let m = |k: &str| (p["car"][k].as_i64().unwrap() - 10).div_euclid(2);
            let (des, cos, car) = (m("des"), m("cos"), m("car"));
            let ca = match (classe, piu["origine"].as_str()) {
                ("barbaro", _) => 10 + des + cos,
                ("ranger", _) => 11 + des,
                (_, Some("draconica")) => 13 + des,
                _ => 10 + des,
            };
            assert_eq!(p["ca"], ca, "{classe} {razza}");
            match classe {
                "barbaro" => assert_eq!(p["ris"]["ira"], 2),
                "ranger" => assert_eq!((&p["slot"], &p["magie"]), (&json!({}), &json!([]))),
                _ => assert_eq!((&p["slot"], &p["ris"]["bronzo"]), (&json!({"1": 2}), &if piu["origine"] == "rintocco" { json!(car.max(1)) } else { json!(null) })),
            }
            assert!(!p.to_string().contains("più avanti"));
            Scheda::leggi(p.as_object().unwrap().clone()).unwrap();
        }
    }
    let e = creazione::crea(&scelte("stregone", &json!({"origine": "nessuna"}))).unwrap_err();
    assert_eq!(e, "Scegli l’origine della tua magia.");
}
#[test]
fn livello_due() {
    let s = storia();
    // il barbaro non sceglie niente
    let mut p = partita(&s, &scelte("barbaro", &json!({})), 4);
    vai(&mut p, 2);
    assert_eq!(p.vista(&s).unwrap()["continua"], true);
    p.mossa(&s, &json!({"t": "continua"})).unwrap();
    assert_eq!(p.st.gruppo[0]["liv"], 2);
    // il ranger: uno stile e due incantesimi
    let mut p = partita(&s, &scelte("ranger", &json!({})), 4);
    let ca = p.st.gruppo[0]["ca"].as_i64().unwrap();
    vai(&mut p, 2);
    let l = p.vista(&s).unwrap()["livello"].clone();
    assert_eq!((&l["quante"], &l["incantesimi"]["quanti"], &l["titolo"]), (&json!(1), &json!(2), &json!("Stile di combattimento")));
    assert!(p.mossa(&s, &json!({"t": "continua"})).is_err());
    assert!(p.mossa(&s, &json!({"t": "livello", "scelte": ["difesa"], "incantesimi": ["marchio_cacciatore", "palla_fuoco"]})).is_err());
    p.mossa(&s, &json!({"t": "livello", "scelte": ["difesa"], "incantesimi": ["marchio_cacciatore", "cura_ferite"]})).unwrap();
    let io = &p.st.gruppo[0];
    assert_eq!((&io["slot"], &io["incCar"], io["ca"].as_i64().unwrap()), (&json!({"1": 2}), &json!("sag"), ca + 1));
    assert!(["marchio_cacciatore", "cura_ferite"].iter().all(|m| io["magie"].as_array().unwrap().contains(&json!(m))));
    // lo stregone: un incantesimo, uno slot in più e i punti stregoneria
    let mut p = partita(&s, &scelte("stregone", &json!({"origine": "draconica"})), 4);
    let pf = p.st.gruppo[0]["pfMax"].as_i64().unwrap();
    vai(&mut p, 2);
    let l = p.vista(&s).unwrap()["livello"].clone();
    assert_eq!((&l["quante"], &l["incantesimi"]["quanti"]), (&json!(0), &json!(1)));
    assert!(!l["incantesimi"]["elenco"].as_array().unwrap().contains(&json!("armatura_magica")), "alla pelle di drago non serve");
    p.mossa(&s, &json!({"t": "livello", "scelte": [], "incantesimi": ["dardo_incantato"]})).unwrap();
    let io = &p.st.gruppo[0];
    let cos = (io["car"]["cos"].as_i64().unwrap() - 10).div_euclid(2);
    assert_eq!((&io["slot"]["1"], &io["ris"]["stregoneria"], io["pfMax"].as_i64().unwrap()), (&json!(3), &json!(2), pf + 5 + cos));
    // un compagno sceglie da sé
    for (classe, piu) in tutte() {
        let mut c = schede::recluta(creazione::crea(&scelte(classe, &piu)).unwrap().as_object().unwrap().clone());
        schede::sali(&mut c, None);
        assert_eq!(c["liv"], 2);
        Scheda::leggi(c).unwrap();
    }
}
#[test]
fn riposi() {
    let s = storia();
    for (classe, piu, breve) in [("barbaro", json!({}), "ira"), ("stregone", json!({"origine": "rintocco"}), "bronzo")] {
        let mut p = partita(&s, &scelte(classe, &piu), 4);
        let pieno = p.st.gruppo[0]["ris"][breve].clone();
        p.st.gruppo[0]["ris"][breve] = json!(0);
        p.st.gruppo[0]["ris"]["sfinito"] = json!(1);
        vai(&mut p, 0);
        assert_eq!((&p.st.gruppo[0]["ris"][breve], &p.st.gruppo[0]["ris"]["sfinito"]), (&json!(0), &json!(1)), "il riposo breve non basta");
        vai(&mut p, 0);
        vai(&mut p, 1);
        assert_eq!(p.st.gruppo[0]["ris"][breve], pieno);
        assert!(p.st.gruppo[0]["ris"]["sfinito"].as_i64().unwrap_or(0) == 0, "{classe}: ancora sfinito");
    }
}
/// Il capitolo vero, dall'inizio alla fine, scegliendo a caso fra ciò che è offerto.
fn finisce(classe: &str, piu: &Value) {
    let f = std::env::var("CAPITOLO").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../avventura/capitolo1.json").into());
    let s = Storia::leggi(&std::fs::read_to_string(f).unwrap()).unwrap();
    let (mut finite, mut morte) = (0, 0);
    for seme in 1..=40i64 {
        let mut p = partita(&s, &scelte(classe, piu), seme);
        let mio = p.st.protagonista.clone();
        let mut caso = seme as usize;
        for passo in 0.. {
            assert!(passo < 4000, "{classe} seme {seme}: non finisce, nodo {:?}", p.st.nodo);
            if p.st.finita || p.st.nodo.as_deref() == Some("fine") {
                break;
            }
            let v = p.vista(&s).unwrap();
            caso = (caso * 1_103_515_245 + 12_345) % 2_147_483_648;
            let m = match v["tipo"].as_str().unwrap() {
                "battaglia" => match &p.battaglia {
                    Some(b) if b.esito.is_some() => json!({"t": "chiudi_battaglia"}),
                    Some(b) if b.fase == Fase::Esplora => json!({"t": "battaglia", "az": {"t": "esci"}}),
                    Some(b) if b.attivo().is_some_and(|u| *b.unita[u].id != *mio || !b.unita[u].vivo()) => json!({"t": "automatico", "blocco": true}),
                    Some(b) => json!({"t": "battaglia", "az": b.decidi()}),
                    None => unreachable!(),
                },
                "confronto" => json!({"t": if v["continua"] == true { "continua" } else { "rinuncia" }}),
                "livello" if v["continua"] == true => json!({"t": "continua"}),
                "livello" => {
                    let l = &v["livello"];
                    let primi = |x: &Value, n: &Value| -> Value { x.as_array().unwrap().iter().take(n.as_u64().unwrap() as usize).cloned().collect() };
                    let ids: Value = l["scelte"].as_array().unwrap().iter().map(|x| x["id"].clone()).collect();
                    json!({"t": "livello", "scelte": primi(&ids, &l["quante"]), "incantesimi": primi(&l["incantesimi"]["elenco"], &l["incantesimi"]["quanti"])})
                }
                _ => {
                    let l: Vec<&Value> = v["opzioni"].as_array().unwrap().iter().filter(|o| o["chiusa"].is_null()).collect();
                    match l.get((caso >> 8) % l.len().max(1)) {
                        Some(o) => json!({"t": "scegli", "i": o["i"]}),
                        None => json!({"t": "continua"}),
                    }
                }
            };
            p.mossa(&s, &m).unwrap_or_else(|e| panic!("{classe} seme {seme} {m}: {e}, nodo {:?}", p.st.nodo));
        }
        finite += 1;
        morte += p.st.morte as i32;
        if !p.st.morte {
            assert_eq!(p.st.gruppo[0]["liv"], 2);
        }
    }
    println!("{classe} {piu}: {finite} capitoli finiti, {morte} con la morte");
}
#[test]
fn il_barbaro_finisce_il_capitolo() {
    finisce("barbaro", &json!({}));
}
#[test]
fn il_ranger_finisce_il_capitolo() {
    finisce("ranger", &json!({}));
}
#[test]
fn lo_stregone_finisce_il_capitolo() {
    finisce("stregone", &json!({"origine": "draconica"}));
    finisce("stregone", &json!({"origine": "rintocco"}));
}
