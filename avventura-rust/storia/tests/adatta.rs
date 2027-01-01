//! Le battute adattate al passato scritto da chi gioca: quali si chiedono, quali si prendono, che cosa resta nel salvataggio.
use serde_json::{json, Map, Value};
use storia::adatta::ADATTATE;
use storia::{creazione, Avvio, Partita, Storia};

const PASSATO: &str = "Ho lavorato per anni in un forno di montagna, poi una frana si è portata via la strada e i clienti.";

fn storia() -> Storia {
    let ab = |chi: &str, testo: &str| json!({"chi": chi, "testo": testo, "p": 1, "adatta": true});
    let se = |mut b: Value, n: &str, v: &str| {
        b["se"] = json!({"op": "=", "n": n, "v": v});
        b
    };
    let s = json!({"versione": "1", "inizio": {"sera": "a", "fenwald": "a", "pizzik": "a"}, "variabili": {"porta": {"valori": ["no", "si"], "iniziale": "no"}}, "nodi": {
        "a": {"titolo": "A", "blocchi": [{"testo": "È presto.", "p": 0}, ab("Io", "«Ho {dormito|dormita|chiuso occhio} poco.»")],
              "opzioni": [{"testo": "Resto.", "a": "resta", "risposta": [ab("Io", "«Resto qui.»")]}, {"testo": "Vado.", "a": "b"}]},
        "b": {"titolo": "B", "blocchi": [se(ab("Io", "«Da maga.»"), "classe", "mago"), se(ab("Io", "«Se la porta è aperta.»"), "porta", "si"), ab("Io", "«Mi chiamo {nome}.»"), {"chi": "Oste", "testo": "«Bene.»", "p": 1}],
              "passaggi": [{"a": "c"}]},
        "c": {"titolo": "C", "blocchi": [ab("Io", "«Ho {v:monete} monete.»"), {"chi": "Io", "testo": "«Questa non si tocca.»", "p": 1}], "fine": true},
        "altrove": {"titolo": "D", "blocchi": [ab("Io", "«Qui non si arriva.»")], "fine": true}}});
    Storia::leggi(&s.to_string()).unwrap()
}
fn partita(s: &Storia, testo: Option<&str>) -> Partita {
    let mut x = creazione::proposta("ladro").unwrap();
    x["nome"] = json!("Mirta");
    x["genere"] = json!("f");
    let ruolo = x["inizio"].clone();
    if let Some(t) = testo {
        let comp = &storia::sottorazze::razza_di(&x).unwrap()["comp"];
        let sue: Vec<Value> = x["abilita"].as_array().unwrap().iter().filter(|a| !comp.as_array().is_some_and(|c| c.contains(a))).take(2).cloned().collect();
        let piu = ["umano", "mezzelfo"].contains(&x["razza"].as_str().unwrap()) as usize;
        x["background"] = json!({"id": "personalizzato", "abilita": sue, "strumenti": ["dadi", "corno"], "lingue": (&["gigante"][..piu]), "testo": t});
        x["inizio"] = Value::Null;
    }
    Partita::nuova_con(s, &Avvio { protagonista: ruolo.as_str().unwrap_or(""), senza_ritorno: false, seme: json!(7), id: "x", proprio: Some(&x) }, None, 1).unwrap()
}
fn scritte(p: &Partita, s: &Storia, nuova: bool) -> Vec<String> {
    p.da_adattare(s, nuova).into_iter().map(|b| b.scritta).collect()
}
fn mappa(l: &[(&str, &str)]) -> Map<String, Value> {
    l.iter().map(|(k, v)| (k.to_string(), json!(v))).collect()
}
fn letti(p: &Partita, s: &Storia) -> Vec<String> {
    p.vista(s).unwrap()["blocchi"].as_array().unwrap().iter().map(|b| b["testo"].as_str().unwrap().into()).collect()
}

#[test]
fn si_chiede_solo_cio_che_si_puo_incontrare() {
    let s = storia();
    let p = partita(&s, Some(PASSATO));
    let (dormito, resto, porta, nome) = ("«Ho {dormito|dormita|chiuso occhio} poco.»", "«Resto qui.»", "«Se la porta è aperta.»", "«Mi chiamo {nome}.»");
    assert_eq!(scritte(&p, &s, true), [dormito, resto, porta, nome], "dalla più vicina; non la classe sbagliata, i numeri, le scene lontane");
    assert_eq!(scritte(&p, &s, false), [resto, porta, nome], "la prima scena l'ha già davanti");
    let l = p.da_adattare(&s, true);
    assert_eq!((&*l[0].detta, &*l[0].prima, &*l[0].dopo), ("Ho dormita poco.", "Narratore: È presto.", ""));
    assert_eq!((&*l[3].detta, &*l[3].dopo), ("Mi chiamo Mirta.", "Oste: Bene."));
    let chi = p.passato().unwrap();
    assert_eq!((&chi["passato"], &chi["genere"]), (&json!(PASSATO), &json!("femmina")));
    // con un background dell'elenco non si adatta niente, ma le voci servono
    let q = partita(&s, None);
    assert!(q.passato().is_none() && q.da_adattare(&s, true).is_empty());
    let v = q.per_le_voci(&s).unwrap();
    assert_eq!((&v["nome"], &v["genere"], &v["da"], &v["classe"]), (&json!("Mirta"), &json!("f"), &json!("a"), &json!("ladro")));
}
#[test]
fn resta_nel_salvataggio_e_non_cambia_cio_che_si_e_letto() {
    let s = storia();
    let mut p = partita(&s, Some(PASSATO));
    let prima = serde_json::to_value(&p).unwrap();
    assert!(prima.get(ADATTATE).is_none(), "senza battute il salvataggio è quello di sempre");
    assert!(!p.adatta(&s, &Map::new(), true) && serde_json::to_value(&p).unwrap() == prima);
    // tardi: la prima scena è già letta, la risposta e la seconda no
    assert!(p.adatta(&s, &mappa(&[("«Ho {dormito|dormita|chiuso occhio} poco.»", "«Tardi.»"), ("«Resto qui.»", "«Resto vicino al forno.»"), ("«Mi chiamo {nome}.»", "«Mirta, del forno.»")]), false));
    assert_eq!(letti(&p, &s), ["È presto.", "«Ho dormita poco.»"]);
    p.mossa(&s, &json!({"t": "scegli", "i": 0})).unwrap();
    assert_eq!(letti(&p, &s), ["«Resto vicino al forno.»"]);
    p.mossa(&s, &json!({"t": "scegli", "i": 1})).unwrap();
    assert_eq!(letti(&p, &s), ["«Mirta, del forno.»", "«Bene.»"]);
    // riaperta dice le stesse parole; una seconda versione non le cambia
    let mut r = Partita::leggi(serde_json::to_value(&p).unwrap()).unwrap();
    assert!(!r.adatta(&s, &mappa(&[("«Mi chiamo {nome}.»", "«Un’altra.»")]), true));
    assert_eq!((letti(&r, &s), serde_json::to_value(&r).unwrap()), (letti(&p, &s), serde_json::to_value(&p).unwrap()));
    assert_eq!(r.per_le_voci(&s).unwrap()[ADATTATE]["«Resto qui.»"], "«Resto vicino al forno.»");
    // la prima scena di una partita nuova, invece, si può cambiare
    let mut n = partita(&s, Some(PASSATO));
    assert!(n.adatta(&s, &mappa(&[("«Ho {dormito|dormita|chiuso occhio} poco.»", "«Mi sono alzata col forno.»"), ("«Questa non si tocca.»", "«Toccata.»")]), true));
    assert_eq!(letti(&n, &s)[1], "«Mi sono alzata col forno.»");
    for m in [json!({"t": "scegli", "i": 1}), json!({"t": "continua"})] {
        n.mossa(&s, &m).unwrap();
    }
    assert_eq!(n.st.nodo.as_deref(), Some("c"));
    assert!(letti(&n, &s).contains(&"«Questa non si tocca.»".to_string()), "solo le battute segnate");
    assert!(n.per_le_voci(&s).is_none(), "a partita finita non serve altro");
}
