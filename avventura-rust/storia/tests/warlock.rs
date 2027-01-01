//! Il warlock e il drago del dragonide fuori dalla battaglia: creazione, riposi, livello 2, poteri della storia, il capitolo dall'inizio alla fine.
use regole::classi::DOTI;
use regole::schede::Scheda;
use regole::Fase;
use serde_json::{json, Value};
use storia::{creazione, schede, Avvio, Partita, Storia};

fn storia() -> Storia {
    let v = json!({"versione": "prova", "inizio": {"pizzik": "a", "carico": "a"}, "variabili": {}, "nodi": {
        "a": {"luogo": "piazza", "blocchi": [], "opzioni": [
            {"testo": "breve", "a": "breve"}, {"testo": "lungo", "a": "lungo"}, {"testo": "livello", "a": "livello"},
            {"testo": "ascolta", "a": "a", "se": {"op": "?", "n": "ha.dote_creditore"}, "costo": {"n": 1, "cosa": "pozzo"}}]},
        "breve": {"luogo": "piazza", "blocchi": [], "effetti": [{"t": "riposo", "tipo": "breve"}], "opzioni": [{"testo": "a", "a": "a"}]},
        "lungo": {"luogo": "piazza", "blocchi": [], "effetti": [{"t": "riposo", "tipo": "lungo"}], "opzioni": [{"testo": "a", "a": "a"}]},
        "livello": {"luogo": "piazza", "blocchi": [], "speciale": {"t": "livello", "liv": 2}, "passaggi": [{"a": "a"}]},
    }});
    Storia::leggi(&v.to_string()).unwrap()
}
fn scelte(piu: Value) -> Value {
    let mut s = creazione::proposta("warlock").unwrap();
    s["nome"] = json!("Prova");
    for (k, v) in piu.as_object().unwrap() {
        s[k] = v.clone();
    }
    s
}
fn partita(s: &Value) -> Partita {
    Partita::nuova(&storia(), &Avvio { protagonista: s["inizio"].as_str().unwrap(), senza_ritorno: false, seme: json!(4), id: "x", proprio: Some(s) }).unwrap()
}
fn vai(p: &mut Partita, i: usize) -> Result<(), String> {
    p.mossa(&storia(), &json!({"t": "scegli", "i": i}))
}
fn ris(p: &Partita, k: &str) -> Value {
    p.st.gruppo[0]["ris"][k].clone()
}

#[test]
fn si_crea() {
    for patrono in ["immondo", "creditore"] {
        for razza in creazione::RAZZE.keys() {
            let s = creazione::completa(&scelte(json!({"patrono": patrono, "razza": razza, "bonus": null}))).unwrap();
            let p = creazione::crea(&s).unwrap_or_else(|e| panic!("{patrono} {razza}: {e}"));
            assert_eq!((&p["patrono"], &p["patto"], &p["ris"]["patto"], &p["slot"]), (&json!(patrono), &json!(1), &json!(1), &json!({})));
            assert_eq!(p["ris"]["conto"], if patrono == "creditore" { json!(2) } else { json!(null) });
            Scheda::leggi(p.as_object().unwrap().clone()).unwrap();
        }
    }
    let errore = |piu: Value| creazione::crea(&scelte(piu)).unwrap_err();
    assert_eq!(errore(json!({"patrono": "nessuno"})), "Scegli un patrono.");
    assert_eq!(errore(json!({"magie": ["deflagrazione_occulta", "illusione_minore", "intimorire_infernale", "comprensione_linguaggi", "charme_persone"]})), "Puoi conoscere 2 incantesimi di primo livello: ora sono 3.");
    // la lista del patrono vale solo per chi ha quel patrono
    let anatema = json!(["deflagrazione_occulta", "illusione_minore", "anatema", "intimorire_infernale"]);
    assert_eq!(errore(json!({"magie": anatema})), "C’è un incantesimo che questa classe non può preparare.");
    creazione::crea(&scelte(json!({"patrono": "creditore", "magie": anatema}))).unwrap();
}
#[test]
fn il_drago_decide_soffio_e_resistenza() {
    for (d, x) in DOTI["draghi"].as_object().unwrap() {
        let mut s = scelte(json!({"razza": "dragonide", "drago": d}));
        let p = creazione::crea(&s).unwrap();
        assert_eq!((&p["resiste"], &p["ris"]["soffio"]), (&json!([x["tipo"]]), &json!(1)));
        assert!(p["tratti"].as_array().unwrap().contains(&x["tratti"][1]));
        assert!(Scheda::leggi(p.as_object().unwrap().clone()).unwrap().conosce(&format!("soffio_{d}")));
        s["drago"] = json!("viola");
        assert_eq!(creazione::crea(&s).unwrap_err(), "Scegli il drago da cui discendi.");
    }
    // un dragonide salvato prima resta com'era
    let mut p = creazione::crea(&scelte(json!({"razza": "dragonide"}))).unwrap();
    p.as_object_mut().unwrap().remove("drago");
    assert!(Scheda::leggi(p.as_object().unwrap().clone()).unwrap().doti.soffio.is_none());
}
#[test]
fn slot_e_riposi() {
    let mut p = partita(&scelte(json!({"patrono": "creditore", "razza": "dragonide", "drago": "bronzo"})));
    p.mossa(&storia(), &json!({"t": "magia", "id": "comprensione_linguaggi"})).unwrap();
    assert_eq!(ris(&p, "patto"), 0);
    p.mossa(&storia(), &json!({"t": "smetti", "id": "comprensione_linguaggi"})).unwrap();
    assert_eq!(p.mossa(&storia(), &json!({"t": "magia", "id": "comprensione_linguaggi"})).unwrap_err(), "Non hai più slot.");
    // Voce nel pozzo: una volta, poi serve il riposo lungo
    vai(&mut p, 3).unwrap();
    assert_eq!(vai(&mut p, 3).unwrap_err(), "L’hai già usata: torna con un riposo lungo.");
    assert_eq!(p.vista(&storia()).unwrap()["opzioni"][3]["costo"], "la Voce nel pozzo");
    for k in ["conto", "soffio"] {
        p.st.gruppo[0]["ris"][k] = json!(0);
    }
    vai(&mut p, 0).unwrap();
    assert_eq!(["patto", "conto", "soffio", "pozzo"].map(|k| ris(&p, k)), [json!(1), json!(2), json!(1), json!(0)]);
    vai(&mut p, 0).unwrap();
    vai(&mut p, 1).unwrap();
    assert_eq!(ris(&p, "pozzo"), 1);
    // con l'altro patrono l'opzione non c'è
    let p = partita(&scelte(json!({})));
    assert_eq!(p.vista(&storia()).unwrap()["opzioni"].as_array().unwrap().len(), 3);
}
#[test]
fn livello_due() {
    // chi sa già Inganno e Persuasione non si vede offrire l'Influenza seducente: qui Inganno manca
    let mut p = partita(&scelte(json!({"patrono": "creditore", "abilita": ["intuizione", "persuasione", "arcano", "natura"]})));
    p.st.gruppo[0]["ris"]["patto"] = json!(0);
    vai(&mut p, 2).unwrap();
    let v = p.vista(&storia()).unwrap();
    let l = &v["livello"];
    assert_eq!((&l["quante"], &l["incantesimi"]["quanti"], &v["continua"]), (&json!(2), &json!(1), &json!(false)));
    assert_eq!(l["scelte"].as_array().unwrap().len(), 6);
    assert!(l["incantesimi"]["elenco"].as_array().unwrap().contains(&json!("anatema")));
    let mut sale = |m: Value| p.mossa(&storia(), &m);
    assert_eq!(sale(json!({"t": "continua"})).unwrap_err(), "Scegli 2 fra le suppliche: ora sono 0.");
    assert_eq!(sale(json!({"t": "livello", "scelte": ["armatura_ombre", "armatura_ombre"], "incantesimi": ["anatema"]})).unwrap_err(), "C’è una scelta che non vale fra le suppliche.");
    assert_eq!(sale(json!({"t": "livello", "scelte": ["armatura_ombre", "vigore_immondo"], "incantesimi": ["mani_brucianti"]})).unwrap_err(), "C’è una scelta che non vale fra gli incantesimi.");
    sale(json!({"t": "livello", "scelte": ["armatura_ombre", "influenza_seducente"], "incantesimi": ["anatema"]})).unwrap();
    let io = &p.st.gruppo[0];
    assert_eq!((&io["liv"], &io["ris"]["patto"], &io["pieno"]["ris"]["patto"], &io["patto"]), (&json!(2), &json!(1), &json!(2), &json!(1)));
    assert!(["persuasione", "inganno"].iter().all(|a| io["comp"].as_array().unwrap().contains(&json!(a))));
    assert!(["anatema", "armatura_magica"].iter().all(|a| io["magie"].as_array().unwrap().contains(&json!(a))));
    // la supplica si lancia senza slot, solo su di sé, anche col cuoio
    p.st.gruppo[0]["ris"]["patto"] = json!(0);
    let io = p.st.protagonista.clone();
    p.mossa(&storia(), &json!({"t": "magia", "id": "armatura_magica", "a": io})).unwrap();
    assert_eq!(p.vista(&storia()).unwrap()["magie"]["ca"][&*p.st.protagonista], 15);
    // un compagno warlock sceglie da sé
    let mut c = schede::recluta(creazione::crea(&scelte(json!({}))).unwrap().as_object().unwrap().clone());
    schede::sali(&mut c, None);
    assert_eq!((&c["suppliche"], &c["ris"], &c["pieno"]["ris"]), (&json!(["deflagrazione_agonizzante", "deflagrazione_respingente"]), &json!({"patto": 2}), &json!({"patto": 2})));
}
/// Il capitolo vero, dall'inizio alla fine, scegliendo a caso fra ciò che è offerto.
#[test]
fn finisce_il_capitolo() {
    let f = std::env::var("CAPITOLO").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../avventura/capitolo1.json").into());
    let s = Storia::leggi(&std::fs::read_to_string(f).unwrap()).unwrap();
    let (mut finite, mut morte, mut ascoltato, mut accordo) = (0, 0, 0, 0);
    for seme in 1..=60i64 {
        let io = scelte(json!({"patrono": if seme % 2 == 0 { "immondo" } else { "creditore" }}));
        let mut p = Partita::nuova(&s, &Avvio { protagonista: io["inizio"].as_str().unwrap(), senza_ritorno: false, seme: json!(seme), id: "x", proprio: Some(&io) }).unwrap();
        let mut caso = seme as usize;
        for passo in 0.. {
            assert!(passo < 4000, "seme {seme}: non finisce, nodo {:?}", p.st.nodo);
            if p.st.finita || p.st.nodo.as_deref() == Some("fine") {
                break;
            }
            let v = p.vista(&s).unwrap();
            caso = (caso * 1_103_515_245 + 12_345) % 2_147_483_648;
            let m = match v["tipo"].as_str().unwrap() {
                "battaglia" => match &p.battaglia {
                    Some(b) if b.esito.is_some() => json!({"t": "chiudi_battaglia"}),
                    // alla cisterna si esplora: qui basta risalire le scale
                    Some(b) if b.fase == Fase::Esplora => json!({"t": "battaglia", "az": {"t": "esci"}}),
                    Some(b) if b.attivo().is_some_and(|u| *b.unita[u].id != *p.st.protagonista || b.unita[u].pf <= 0 || b.unita[u].cond.dorme()) => json!({"t": "automatico", "blocco": true}),
                    Some(b) => json!({"t": "battaglia", "az": b.decidi()}),
                    None => unreachable!(),
                },
                "confronto" => json!({"t": if v["continua"] == true { "continua" } else { "rinuncia" }}),
                "livello" => json!({"t": "livello", "scelte": ["deflagrazione_agonizzante", "vigore_immondo"], "incantesimi": [v["livello"]["incantesimi"]["elenco"][0]]}),
                _ => {
                    let l: Vec<&Value> = v["opzioni"].as_array().unwrap().iter().filter(|o| o["chiusa"].is_null()).collect();
                    match l.get((caso >> 8) % l.len().max(1)) {
                        Some(o) => {
                            ascoltato += (o["costo"] == "la Voce nel pozzo") as i32;
                            accordo += o["testo"].as_str().unwrap().contains("per iscritto") as i32;
                            json!({"t": "scegli", "i": o["i"]})
                        }
                        None => json!({"t": "continua"}),
                    }
                }
            };
            p.mossa(&s, &m).unwrap_or_else(|e| panic!("seme {seme} {m}: {e}, nodo {:?}", p.st.nodo));
        }
        finite += 1;
        morte += p.st.morte as i32;
        if !p.st.morte {
            assert_eq!(p.st.gruppo[0]["liv"], 2);
        }
    }
    println!("{finite} capitoli finiti, {morte} con la morte; Voce nel pozzo {ascoltato}, accordo scritto {accordo}");
    assert!(ascoltato > 0 && accordo > 0);
}
