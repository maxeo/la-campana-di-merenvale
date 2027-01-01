//! Bardo, monaco e druido fuori dalla battaglia: creazione, livello 2, riposi, il capitolo dall'inizio alla fine.
use regole::schede::Scheda;
use regole::Fase;
use serde_json::{json, Value};
use storia::{creazione, schede, Avvio, Partita, Storia};

const TUTTE: [&str; 3] = ["bardo", "monaco", "druido"];
fn storia() -> Storia {
    let v = json!({"versione": "prova", "inizio": {"pizzik": "a", "sera": "a", "campana": "a", "rete": "a", "corsia": "a", "miniera": "a", "tetti": "a", "carico": "a", "commilitone": "a", "fede_buona": "a", "fede_neutra": "a", "fede_malvagia": "a"}, "variabili": {}, "nodi": {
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
    for classe in TUTTE {
        for razza in creazione::RAZZE.keys() {
            let mut s = scelte(classe, &json!({}));
            (s["razza"], s["bonus"]) = (json!(razza), json!(null));
            s = creazione::completa(&s).unwrap();
            let mut p = creazione::crea(&s).unwrap_or_else(|e| panic!("{classe} {razza}: {e}"));
            // ciò che viene dalla sottorazza lo prova sottorazze.rs
            let sue = p["stirpe"]["magie"].as_array().cloned().unwrap_or_default();
            p["magie"].as_array_mut().unwrap().retain(|m| !sue.contains(m));
            p["ca"] = json!(p["ca"].as_i64().unwrap() - p["stirpe"]["ca"].as_i64().unwrap_or(0));
            let m = |k: &str| (p["car"][k].as_i64().unwrap() - 10).div_euclid(2);
            let ca = match classe {
                "bardo" => 11 + m("des"),
                "monaco" => 10 + m("des") + m("sag"),
                _ => 13 + m("des"),
            };
            assert_eq!(p["ca"], ca, "{classe} {razza}");
            match classe {
                "bardo" => assert_eq!((&p["slot"], &p["ris"]["ispirazione"], p["magie"].as_array().unwrap().len()), (&json!({"1": 2}), &json!(m("car").max(1)), 6)),
                "monaco" => assert_eq!((&p["slot"], &p["magie"], &p["senzaArmatura"]), (&json!({}), &json!([]), &json!(true))),
                _ => assert_eq!((&p["slot"], p["magie"].as_array().unwrap().len() as i64), (&json!({"1": 2}), 2 + (m("sag") + 1).max(1))),
            }
            assert!(!p.to_string().contains("più avanti"));
            Scheda::leggi(p.as_object().unwrap().clone()).unwrap();
        }
    }
}
#[test]
fn livello_due() {
    let s = storia();
    // il monaco non sceglie niente
    let mut p = partita(&s, &scelte("monaco", &json!({})), 4);
    let vel = p.st.gruppo[0]["vel"].as_i64().unwrap();
    vai(&mut p, 2);
    assert_eq!(p.vista(&s).unwrap()["continua"], true);
    p.mossa(&s, &json!({"t": "continua"})).unwrap();
    let io = &p.st.gruppo[0];
    assert_eq!((&io["liv"], &io["ris"]["ki"], &io["vel"]), (&json!(2), &json!(2), &json!(vel + 2)));
    // il bardo: un incantesimo, e Factotum
    let mut p = partita(&s, &scelte("bardo", &json!({})), 4);
    let prima = schede::bonus_abilita(&p.st.gruppo[0], "arcano").unwrap();
    vai(&mut p, 2);
    let l = p.vista(&s).unwrap()["livello"].clone();
    assert_eq!((&l["quante"], &l["incantesimi"]["quanti"]), (&json!(0), &json!(1)));
    assert!(p.mossa(&s, &json!({"t": "livello", "scelte": [], "incantesimi": ["palla_fuoco"]})).is_err());
    p.mossa(&s, &json!({"t": "livello", "scelte": [], "incantesimi": ["onda_tonante"]})).unwrap();
    let io = &p.st.gruppo[0];
    assert_eq!((&io["slot"]["1"], schede::bonus_abilita(io, "arcano"), schede::bonus_prova(io, "for")), (&json!(3), Some(prima + 1), Some(schede::modif(io, "for") + 1)));
    // il druido: un circolo e un incantesimo
    for (circolo, ha) in [("terra", "naturale"), ("sorgenti", "forma")] {
        let mut p = partita(&s, &scelte("druido", &json!({})), 4);
        let n = p.st.gruppo[0]["magie"].as_array().unwrap().len();
        vai(&mut p, 2);
        let l = p.vista(&s).unwrap()["livello"].clone();
        assert_eq!((&l["quante"], &l["incantesimi"]["quanti"], &l["titolo"]), (&json!(1), &json!(1), &json!("Circolo druidico")));
        let m = json!({"t": "livello", "scelte": [circolo], "incantesimi": [l["incantesimi"]["elenco"][0]]});
        assert!(p.mossa(&s, &json!({"t": "livello", "scelte": ["orda"], "incantesimi": m["incantesimi"]})).is_err());
        p.mossa(&s, &m).unwrap();
        let io = &p.st.gruppo[0];
        assert_eq!((&io["slot"]["1"], &io["ris"]["forma"], &io["sottoclasse"]), (&json!(3), &json!(2), &json!(circolo)));
        assert!(io["ris"][ha].as_i64().unwrap() > 0);
        assert_eq!(io["magie"].as_array().unwrap().len(), n + 2, "{circolo}: uno scelto, uno dal circolo");
    }
    for classe in TUTTE {
        let mut c = schede::recluta(creazione::crea(&scelte(classe, &json!({}))).unwrap().as_object().unwrap().clone());
        schede::sali(&mut c, None);
        assert_eq!(c["liv"], 2);
        Scheda::leggi(c).unwrap();
    }
}
#[test]
fn riposi() {
    let s = storia();
    let al_due = |classe: &str| {
        let mut p = partita(&s, &scelte(classe, &json!({})), 4);
        schede::sali(&mut p.st.gruppo[0], None);
        p
    };
    // ki e trasformazioni tornano anche col riposo breve, le ispirazioni solo con quello lungo
    for (classe, k, breve) in [("monaco", "ki", true), ("druido", "forma", true), ("bardo", "ispirazione", false)] {
        let mut p = al_due(classe);
        let pieno = p.st.gruppo[0]["ris"][k].clone();
        p.st.gruppo[0]["ris"][k] = json!(0);
        vai(&mut p, 0);
        assert_eq!(p.st.gruppo[0]["ris"][k], if breve { pieno.clone() } else { json!(0) }, "{classe}");
        p.st.gruppo[0]["ris"][k] = json!(0);
        vai(&mut p, 0);
        vai(&mut p, 1);
        assert_eq!(p.st.gruppo[0]["ris"][k], pieno, "{classe}");
    }
    // Recupero naturale: uno slot, una volta al giorno
    let mut p = al_due("druido");
    p.st.gruppo[0]["sottoclasse"] = json!("terra");
    (p.st.gruppo[0]["ris"]["naturale"], p.st.gruppo[0]["slot"]["1"]) = (json!(1), json!(0));
    vai(&mut p, 0);
    assert_eq!((&p.st.gruppo[0]["slot"]["1"], &p.st.gruppo[0]["ris"]["naturale"]), (&json!(1), &json!(0)));
    vai(&mut p, 0);
    vai(&mut p, 0);
    assert_eq!(p.st.gruppo[0]["slot"]["1"], 1);
    // Canto di riposo: fino a sei punti in più, ma solo a chi spende dadi vita
    let cura = |classe: &str, seme: i64, liv: i32| {
        let mut p = partita(&s, &scelte(classe, &json!({})), seme);
        if liv == 2 {
            schede::sali(&mut p.st.gruppo[0], None);
        }
        (p.st.gruppo[0]["pfMax"], p.st.gruppo[0]["pf"]) = (json!(60), json!(1));
        vai(&mut p, 0);
        let io = &p.st.gruppo[0];
        (io["pf"].as_i64().unwrap() - 1, io["dvUsati"].as_i64().unwrap())
    };
    let media = |liv| (1..200).map(|s| cura("bardo", s, liv)).map(|(n, dadi)| n as f64 - dadi as f64 * 5.5).sum::<f64>() / 199.0;
    assert!((2.5..4.5).contains(&media(2)) && media(1).abs() < 1.0, "{} {}", media(2), media(1));
    let mut p = al_due("bardo");
    let pf = p.st.gruppo[0]["pf"].clone();
    vai(&mut p, 0);
    assert_eq!((&p.st.gruppo[0]["pf"], p.st.gruppo[0]["dvUsati"].as_i64().unwrap()), (&pf, 0));
}
/// L'ispirazione in una prova di un compagno: si spende solo se può farla riuscire, e la probabilità mostrata è quella vera.
#[test]
fn ispirazione_nelle_prove() {
    let v = json!({"versione": "prova", "inizio": {"pizzik": "a", "sera": "a", "campana": "a", "rete": "a", "corsia": "a", "miniera": "a", "tetti": "a", "carico": "a", "commilitone": "a", "fede_buona": "a", "fede_neutra": "a", "fede_malvagia": "a"}, "variabili": {}, "nodi": {
        "a": {"luogo": "piazza", "blocchi": [], "opzioni": [{"testo": "p", "prova": {"di": "sera", "abilita": "acrobazia", "cd": 14}, "a": "b", "no": "c"}]},
        "b": {"luogo": "piazza", "blocchi": [], "opzioni": [{"testo": "a", "a": "a"}]}, "c": {"luogo": "piazza", "blocchi": [], "opzioni": [{"testo": "a", "a": "a"}]},
    }});
    let s = Storia::leggi(&v.to_string()).unwrap();
    let (mut riuscite, mut spese, mut attesa) = (0, 0, 0);
    for seme in 1..=2000 {
        let mut p = partita(&s, &scelte("bardo", &json!({})), seme);
        p.st.gruppo.push(schede::recluta(regole::schede::personaggio("sera").unwrap().as_object().unwrap().clone()));
        let prima = p.st.gruppo[0]["ris"]["ispirazione"].as_i64().unwrap();
        attesa = p.vista(&s).unwrap()["opzioni"][0]["prova"]["probabilita"].as_i64().unwrap();
        p.mossa(&s, &json!({"t": "scegli", "i": 0})).unwrap();
        let e = p.st.eventi.iter().find(|e| e["t"] == "prova").unwrap().clone();
        let spesa = prima - p.st.gruppo[0]["ris"]["ispirazione"].as_i64().unwrap();
        assert_eq!(spesa, e["ispirazione"].is_number() as i64);
        if spesa == 1 {
            let manca = 14 - e["n"].as_i64().unwrap() - e["bonus"].as_i64().unwrap();
            assert!((1..=6).contains(&manca) && e["ispirazioneDi"] == p.st.protagonista.as_str());
        }
        riuscite += (e["successo"] == true) as i64;
        spese += spesa;
    }
    assert!(spese > 100 && (riuscite as f64 / 20.0 - attesa as f64).abs() < 4.0, "{spese} {riuscite} {attesa}");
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
fn il_bardo_finisce_il_capitolo() {
    finisce("bardo", &json!({}));
}
#[test]
fn il_monaco_finisce_il_capitolo() {
    finisce("monaco", &json!({}));
}
#[test]
fn il_druido_finisce_il_capitolo() {
    finisce("druido", &json!({}));
}
