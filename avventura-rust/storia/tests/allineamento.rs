//! L'allineamento: da dove parte, che cosa lo sposta, quando cambia nome, chi lo legge.
use serde_json::{json, Value};
use storia::allineamento::{ALLINEAMENTI, NEUTRALE, PUNTO};
use storia::{creazione, Avvio, Partita, Storia};

/// Una stanza dove ogni scelta riporta alla stessa stanza, e una che ci resta.
fn storia() -> Storia {
    let scelta = |testo: &str, animo: Value| json!({"testo": testo, "a": "stanza", "animo": animo});
    let mut opzioni: Vec<Value> = (0..4).map(|i| scelta(&format!("bene {i}"), json!({"bene": 1}))).collect();
    opzioni.extend((0..4).map(|i| scelta(&format!("male {i}"), json!({"bene": -1}))));
    opzioni.push(scelta("caos", json!({"legge": -3, "bene": 1})));
    opzioni.push(json!({"testo": "niente", "a": "resta", "risposta": [{"testo": "Niente."}]}));
    opzioni.push(json!({"testo": "solo ai buoni", "a": "stanza", "se": {"op": "=", "n": "allineamento", "v": "neutrale_buono"}}));
    opzioni.push(json!({"testo": "quasi buoni", "a": "stanza", "se": {"op": ">=", "n": "allineamento.bene", "v": 3}}));
    opzioni.push(json!({"testo": "fuori dalle regole", "a": "stanza", "se": {"op": "<", "n": "allineamento.legge", "v": 0}}));
    opzioni.extend((0..4).map(|i| scelta(&format!("meno {i}"), json!({"bene": -1}))));
    let inizio = json!({"sera": "stanza", "fenwald": "stanza", "pizzik": "stanza", "kaelos": "stanza"});
    let s = json!({"versione": "prova", "inizio": inizio, "variabili": {}, "nodi": {"stanza": {"blocchi": [{"testo": "Una stanza."}], "opzioni": opzioni}}});
    Storia::leggi(&s.to_string()).unwrap()
}
fn avvio<'a>(chi: &'a str, proprio: Option<&'a Value>) -> Avvio<'a> {
    Avvio { protagonista: chi, senza_ritorno: false, seme: json!(1), id: "p", proprio }
}
/// Un personaggio creato: `suo` è l'allineamento scelto, o niente come prima che ci fosse.
fn creato(suo: Option<&str>) -> Partita {
    let mut s = creazione::proposta("ladro").unwrap();
    (s["nome"], s["inizio"]) = (json!("Ada"), json!("pizzik"));
    s["background"] = storia::origine::proposto("halfling", "ladro", "pizzik");
    s = creazione::completa(&s).unwrap();
    if let Some(a) = suo {
        s["allineamento"] = json!(a);
    }
    let chi = s["inizio"].as_str().unwrap().to_string();
    let mut st = storia();
    st.inizio.insert(chi.clone(), "stanza".into());
    Partita::nuova(&st, &avvio(&chi, Some(&s))).unwrap()
}
fn mio(p: &Partita) -> Value {
    let v = p.vista(&storia()).unwrap();
    v["gruppo"].as_array().unwrap().iter().find(|x| x["id"] == *p.st.protagonista).unwrap()["allineamento"].clone()
}
fn punto(p: &Partita) -> [i64; 2] {
    let v = &serde_json::to_value(p).unwrap()[PUNTO];
    ["legge", "bene"].map(|k| v[k].as_i64().unwrap())
}
fn scegli(p: &mut Partita, testo: &str) {
    let s = storia();
    if p.st.dopo.is_some() {
        p.mossa(&s, &json!({"t": "continua"})).unwrap();
    }
    let i = s.nodi["stanza"].opzioni.iter().position(|o| o.testo == testo).unwrap();
    p.mossa(&s, &json!({"t": "scegli", "i": i})).unwrap();
}
fn cambi(p: &Partita) -> Vec<&Value> {
    p.st.eventi.iter().filter(|e| e["t"] == "allineamento").collect()
}
fn offerta(p: &Partita, testo: &str) -> bool {
    p.vista(&storia()).unwrap()["opzioni"].as_array().unwrap().iter().any(|o| o["testo"] == testo)
}

#[test]
fn da_dove_si_parte() {
    for a in &ALLINEAMENTI {
        let p = creato(Some(a.id));
        let v = mio(&p);
        assert_eq!((&v["id"], &v["nome"], &v["partenza"]["id"]), (&json!(a.id), &json!(a.nome), &json!(a.id)));
        assert!(serde_json::to_value(&p).unwrap().get(PUNTO).is_none(), "finché non si sposta non si scrive niente");
    }
    // il punto parte a 6: con -1 sono 5
    let mut p = creato(Some("legale_buono"));
    scegli(&mut p, "male 0");
    assert_eq!(punto(&p), [6, 5]);
    let mut p = creato(Some("caotico_malvagio"));
    scegli(&mut p, "male 0");
    assert_eq!(punto(&p), [-6, -7]);
    for (chi, suo) in [("sera", "legale_buono"), ("fenwald", "neutrale_buono"), ("pizzik", "caotico_neutrale"), ("kaelos", "legale_neutrale")] {
        assert_eq!(mio(&Partita::nuova(&storia(), &avvio(chi, None)).unwrap())["id"], suo, "{chi}");
    }
}
#[test]
fn le_scelte_lo_spostano_e_cambia_nome() {
    let mut p = creato(None);
    for i in 0..3 {
        scegli(&mut p, &format!("bene {i}"));
        assert!(cambi(&p).is_empty() && p.st.diario.is_empty());
    }
    assert_eq!((punto(&p), &mio(&p)["id"]), ([0, 3], &json!(NEUTRALE)));
    scegli(&mut p, "bene 3");
    assert_eq!(cambi(&p), [&json!({"t": "allineamento", "id": "neutrale_buono", "nome": "Neutrale buono"})]);
    assert_eq!((&mio(&p)["id"], &mio(&p)["partenza"]["id"]), (&json!("neutrale_buono"), &json!(NEUTRALE)));
    let v = p.vista(&storia()).unwrap();
    assert_eq!(v["diario"], json!([{"id": "allineamento_neutrale_buono", "testo": "Dopo le tue ultime scelte il tuo allineamento è Neutrale buono."}]));
    // l'aggiornamento della storia non toglie la riga
    let nuova = Storia { versione: "altra".into(), ..storia() };
    p.allinea(&nuova).unwrap();
    assert_eq!(p.st.diario, ["allineamento_neutrale_buono"]);
    assert_eq!((mio(&p)["id"].clone(), punto(&p)), (json!("neutrale_buono"), [0, 4]));
}
#[test]
fn il_nome_non_va_avanti_e_indietro() {
    let mut p = creato(None);
    (0..4).for_each(|i| scegli(&mut p, &format!("bene {i}")));
    scegli(&mut p, "male 0");
    assert_eq!((punto(&p), &mio(&p)["id"]), ([0, 3], &json!("neutrale_buono")), "a 3 resta buono");
    scegli(&mut p, "male 1");
    assert_eq!((punto(&p), &mio(&p)["id"]), ([0, 2], &json!(NEUTRALE)), "a 2 non più");
    assert_eq!(p.st.diario, ["allineamento_neutrale_buono", "allineamento_neutrale"]);
    // fino in fondo, poi il punto si ferma a -10
    let mut p = creato(Some("neutrale_malvagio"));
    for t in ["male 0", "male 1", "male 2", "male 3", "meno 0", "meno 1"] {
        scegli(&mut p, t);
    }
    assert_eq!(punto(&p), [0, -10]);
}
#[test]
fn ogni_scelta_conta_una_volta() {
    let mut p = creato(None);
    (0..5).for_each(|_| scegli(&mut p, "caos"));
    assert_eq!(punto(&p), [-3, 1]);
    scegli(&mut p, "niente");
    assert_eq!(punto(&p), [-3, 1]);
    // e resta contata dopo un salvataggio
    let mut p = Partita::leggi(serde_json::to_value(&p).unwrap()).unwrap();
    scegli(&mut p, "caos");
    assert_eq!(punto(&p), [-3, 1]);
}
#[test]
fn le_condizioni_lo_leggono() {
    let mut p = creato(None);
    (0..3).for_each(|i| scegli(&mut p, &format!("bene {i}")));
    assert!(offerta(&p, "quasi buoni") && !offerta(&p, "solo ai buoni") && !offerta(&p, "fuori dalle regole"));
    scegli(&mut p, "bene 3");
    assert!(offerta(&p, "solo ai buoni"));
    scegli(&mut p, "caos");
    assert!(offerta(&p, "fuori dalle regole"));
}
#[test]
fn salvataggi_di_prima() {
    // chi si era creato non ha niente scritto, e nemmeno i pronti
    let mut p = Partita::leggi(serde_json::to_value(creato(None)).unwrap()).unwrap();
    assert_eq!(mio(&p)["id"], NEUTRALE);
    scegli(&mut p, "bene 0");
    assert_eq!(punto(&p), [0, 1]);
    let sera = Partita::leggi(serde_json::to_value(Partita::nuova(&storia(), &avvio("sera", None)).unwrap()).unwrap()).unwrap();
    assert_eq!(mio(&sera)["id"], "legale_buono");
    // un campo rovinato non ferma la partita
    let mut v = serde_json::to_value(creato(None)).unwrap();
    (v[PUNTO], v["gruppo"][0]["allineamento_iniziale"]) = (json!({"legge": "x", "id": 3}), json!("inventato"));
    assert_eq!(mio(&Partita::leggi(v).unwrap())["id"], NEUTRALE);
}
#[test]
fn creazione_e_segni_sbagliati() {
    let mut s = creazione::proposta("ladro").unwrap();
    s["nome"] = json!("Ada");
    s = creazione::completa(&s).unwrap();
    assert_eq!((creazione::controlla(&s), &creazione::esamina(&s)["allineamento"]["id"]), (vec![], &json!(NEUTRALE)));
    s["allineamento"] = json!("caotico_buono");
    assert_eq!(creazione::completa(&s).unwrap()["allineamento"], "caotico_buono");
    assert_eq!(creazione::esamina(&s)["allineamento"]["nome"], "Caotico buono");
    // paladini e chierici stanno al massimo a un passo dal dio, su uno solo dei due assi; gli altri dove vogliono
    let tutti: Vec<&str> = ALLINEAMENTI.iter().map(|a| a.id).collect();
    let mut chierico = creazione::proposta("chierico").unwrap();
    chierico["nome"] = json!("Ada");
    let chierico = creazione::completa(&chierico).unwrap();
    for (dio, suoi) in [
        ("fucina", vec!["legale_buono", "neutrale_buono", "legale_neutrale"]),
        ("malora", vec!["caotico_neutrale", "neutrale_malvagio", "caotico_malvagio"]),
        ("sentieri", vec!["neutrale_buono", "legale_neutrale", NEUTRALE, "caotico_neutrale", "neutrale_malvagio"]),
    ] {
        for (base, attesi) in [(&chierico, &suoi), (&s, &tutti)] {
            let mut c = base.clone();
            c["divinita"] = json!(dio);
            let vanno: Vec<&str> = ALLINEAMENTI.iter().map(|a| a.id).filter(|id| { c["allineamento"] = json!(id); creazione::controlla(&c).is_empty() }).collect();
            assert_eq!(&vanno, attesi, "{dio} {}", base["classe"]);
        }
    }
    s["divinita"] = Value::Null;
    s["allineamento"] = json!("inventato");
    assert_eq!(creazione::controlla(&s), ["Scegli il tuo allineamento di partenza."]);
    assert_eq!(creazione::tabelle()["allineamenti"].as_array().unwrap().len(), 9);
    for animo in [json!({}), json!({"bene": 4}), json!({"bene": 0}), json!({"ordine": 1}), json!("bene")] {
        let s = json!({"versione": "x", "inizio": {}, "variabili": {}, "nodi": {"n": {"opzioni": [{"testo": "t", "a": "n", "animo": animo}]}}});
        assert!(Storia::leggi(&s.to_string()).is_err(), "{animo}");
    }
}
