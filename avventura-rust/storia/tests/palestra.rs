//! Il livello 5 della Palestra per chi è stato creato con una delle prime cinque classi: sale dalla sua scheda, non da quella del personaggio pronto con lo stesso id.
use regole::schede::{livello5, personaggio};
use serde_json::{json, Value};
use storia::creazione;

fn creato(classe: &str, piu: Value) -> Value {
    let mut s = creazione::proposta(classe).unwrap();
    s["nome"] = json!("Prova");
    s.as_object_mut().unwrap().extend(piu.as_object().unwrap().clone());
    creazione::crea(&creazione::completa(&s).unwrap()).unwrap()
}
/// La scheda di prima con i soli campi che devono cambiare.
fn con(p: &Value, campi: Value) -> Value {
    let mut q = p.clone();
    for (k, v) in campi.as_object().unwrap() {
        match v.as_object().filter(|_| k == "car" || k == "ris") {
            Some(o) => q[k].as_object_mut().unwrap().extend(o.clone()),
            None => q[k] = v.clone(),
        }
    }
    q
}
#[test]
fn chi_e_creato_sale_dal_suo() {
    let tanti = json!({"1": 4, "2": 3, "3": 2});
    let car = json!({"for": 14, "des": 14, "cos": 12, "int": 12, "sag": 13, "car": 8});
    // con Costituzione 12 (+1) ogni livello dà la media del dado vita più 2
    for (classe, forte, per_livello, campi) in [
        ("paladino", "for", 7, json!({"slot": {"1": 4, "2": 2}, "punizione": true, "attacchi": 2, "ris": {"mani": 25}})),
        ("mago", "int", 5, json!({"slot": tanti})),
        ("ladro", "des", 6, json!({"furtivo": 3, "schivata": true, "azioneScaltra": true})),
        ("chierico", "sag", 6, json!({"slot": tanti})),
        ("guerriero", "for", 7, json!({"attacchi": 2, "ris": {"impeto": 1}})),
    ] {
        // un +2 e un +1 lontani dalla Costituzione
        let p = creato(classe, json!({"razza": "umano", "sottorazza": null, "caratteristiche": car, "bonus": {"piu2": forte, "piu1": "car"}, "magie": Value::Null}));
        let pf = p["pfMax"].as_i64().unwrap() + 4 * per_livello;
        let mut atteso = con(&con(&p, campi), json!({"liv": 5, "pfMax": pf, "pf": pf, "car": {forte: p["car"][forte].as_i64().unwrap() + 2}}));
        if classe == "ladro" {
            atteso["ca"] = json!(p["ca"].as_i64().unwrap() + 1);
        }
        assert_eq!(livello5(&p).unwrap(), atteso, "{classe}");
        // il limite è 20, e la Classe Armatura si muove solo col modificatore
        for (prima, dopo, ca) in [(15, 17, 1), (19, 20, 1), (20, 20, 0)] {
            let mut p = p.clone();
            p["car"][forte] = json!(prima);
            let q = livello5(&p).unwrap();
            let ca = if classe == "ladro" { ca } else { 0 };
            assert_eq!((&q["car"][forte], q["ca"].as_i64()), (&json!(dopo), p["ca"].as_i64().map(|n| n + ca)), "{classe} {prima}");
        }
    }
}
/// L'id dipende dall'inizio scelto, non dalla classe: un ladro con l'inizio di Sera resta un ladro.
#[test]
fn conta_la_classe_e_non_l_id() {
    let mut p = creato("ladro", json!({}));
    for id in ["sera", "fenwald", "pizzik", "hilde", "renzo", "kaelos"] {
        p["id"] = json!(id);
        let q = livello5(&p).unwrap();
        assert_eq!((&q["furtivo"], q.get("attacchi"), &q["slot"], &q["magie"]), (&json!(3), None, &p["slot"], &p["magie"]), "{id}");
    }
}
/// I personaggi pronti sono quelli di sempre, al byte.
#[test]
fn i_pronti_non_cambiano() {
    let attesi: Value = serde_json::from_str(include_str!("../../regole/dati/livello5.json")).unwrap();
    for (id, atteso) in attesi.as_object().unwrap().iter().filter(|(id, _)| *id != "kaelos") {
        assert_eq!(livello5(&personaggio(id).unwrap()).unwrap().to_string(), atteso.to_string(), "{id}");
    }
}
