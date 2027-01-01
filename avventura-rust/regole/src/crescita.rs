//! Il 3° livello: che cosa si sceglie, classe per classe, e che cosa cambia nella scheda. Punti ferita e riserve li mette chi chiama.
//! I dati stanno in `doti.json`: `sottoclassi`, `livello3`, `secondo`.
use crate::arti;
use crate::classi::{aggiungi, conosce, da_lista, dona, in_ordine, prese, quanti_noti, voce, warlock, DOTI};
use crate::mestieri::{caratteristica, classe, racconta};
use crate::schede::{magia, modificatore, Oggetto, ABILITA, MAGIE, MAGIE_DATI};
use serde_json::{json, Value};

/// La classe com'è nelle chiavi; i personaggi pronti hanno solo il nome scritto.
fn di(p: &Oggetto) -> String {
    let c = classe(p);
    if !c.is_empty() {
        return c.into();
    }
    match p.get("classe").and_then(Value::as_str).unwrap_or("").to_lowercase().as_str() {
        "paladina" => "paladino".into(),
        "chierica" => "chierico".into(),
        c => c.into(),
    }
}
fn sottoclassi(c: &str) -> Vec<(&'static str, &'static Value)> {
    DOTI["sottoclassi"][c].as_object().into_iter().flatten().map(|(k, v)| (k.as_str(), v)).collect()
}
/// Le classi che al 3° livello scelgono la strada; quelle con una strada sola non hanno niente da scegliere.
fn strade(c: &str) -> Vec<(&'static str, &'static Value)> {
    if matches!(c, "barbaro" | "ranger" | "bardo" | "monaco") { sottoclassi(c) } else { vec![] }
}
fn unica(c: &str) -> Option<&'static str> {
    if matches!(c, "guerriero" | "ladro" | "paladino") { sottoclassi(c).first().map(|s| s.0) } else { None }
}
/// Quanti incantesimi nuovi impara, o prepara, arrivando al 3° livello.
fn quanti(p: &Oggetto, c: &str) -> usize {
    let noti = quanti_noti(p, false);
    match c {
        "mago" | "chierico" => 2,
        "stregone" | "warlock" => 4usize.saturating_sub(noti),
        "ranger" => 3usize.saturating_sub(noti),
        "bardo" => 6usize.saturating_sub(noti),
        "druido" => {
            let sorgenti = p.get("sottoclasse").is_some_and(|s| s == "sorgenti") as usize;
            ((modificatore(caratteristica(p, "sag")) + 3).max(1) as usize + sorgenti).saturating_sub(noti)
        }
        _ => 0,
    }
}
/// Fra quali: quelli di 2° livello, poi quelli di 1° che ancora non ha.
fn da_imparare(p: &Oggetto, c: &str) -> Vec<&'static str> {
    let patrono = p.get("patrono").and_then(Value::as_str).unwrap_or("");
    let prima = if c == "warlock" { &DOTI["incantesimi"] } else { &DOTI["da_imparare"][c] };
    let tutti = da_lista(&DOTI["secondo"][c]).chain(da_lista(&DOTI["secondo"][patrono])).chain(da_lista(&DOTI["patroni"][patrono]["incantesimi"])).chain(da_lista(prima));
    let mut l: Vec<&'static str> = vec![];
    for i in tutti.filter(|i| magia(i).is_some_and(|m| m.liv <= 2)) {
        if !l.contains(&i) && !conosce(p, "magie", i) && !(i == "armatura_magica" && p.get("sottoclasse").is_some_and(|s| s == "draconica")) {
            l.push(i);
        }
    }
    l
}
fn da_magie(l: &[&'static str]) -> Vec<Value> {
    l.iter().map(|i| json!({"id": i, "nome": MAGIE_DATI[*i]["nome"], "testo": MAGIE_DATI[*i]["testo"], "liv": MAGIE_DATI[*i]["liv"]})).collect()
}
fn voci(k: &str) -> Vec<Value> {
    DOTI[k].as_array().into_iter().flatten().map(|v| json!({"id": v["id"], "nome": v["nome"], "testo": v["testo"]})).collect()
}
fn abilita(solo: impl Fn(&str) -> bool) -> Vec<&'static str> {
    ABILITA.keys().map(|k| k.as_str()).filter(|k| solo(k)).collect()
}
fn trucchetti(p: &Oggetto) -> Vec<&'static str> {
    let gia = |i: &&'static str| !conosce(p, "magie", i);
    let mut l: Vec<&'static str> = da_lista(&DOTI["tomo"]).filter(gia).collect();
    for m in MAGIE.iter().filter(|m| m.liv == 0 && !conosce(p, "magie", &m.id)) {
        if !l.contains(&&*m.id) {
            l.push(&m.id);
        }
    }
    l
}
/// Che cosa sceglie: `[{id, titolo, manca, quanti, voci: [{id, nome, testo}], se: [gruppo, voce]}]`. Un gruppo con `se` c'è solo se è stata presa quella voce.
/// `serve`: la voce vale solo se è stata scelta nel gruppo delle abilità.
pub fn gruppi(p: &Oggetto) -> Vec<Value> {
    let c = di(p);
    let nome = |a: &str| ABILITA[a][0].clone();
    let mut l = vec![];
    let s = strade(&c);
    if !s.is_empty() {
        let titolo = match c.as_str() {
            "barbaro" => "Cammino primordiale",
            "ranger" => "Archetipo ranger",
            "bardo" => "Collegio bardico",
            _ => "Tradizione monastica",
        };
        let voci: Vec<Value> = s.iter().map(|(id, v)| json!({"id": id, "nome": v["nome"], "testo": v["testo"], "tratti": v["tratti"]})).collect();
        l.push(json!({"id": "sottoclasse", "titolo": titolo, "manca": "Scegli la tua strada.", "quanti": 1, "voci": voci}));
    }
    match c.as_str() {
        "bardo" => {
            let nuove: Vec<Value> = abilita(|a| !conosce(p, "comp", a)).into_iter().map(|a| json!({"id": a, "nome": nome(a), "testo": ""})).collect();
            let altre: Vec<Value> = nuove.iter().filter(|v| v["id"] != "percezione").cloned().collect();
            l.push(json!({"id": "abilita", "titolo": "Competenze bonus", "manca": "Scegli le abilità del collegio.", "quanti": 3, "voci": nuove, "se": ["sottoclasse", "sapienza"]}));
            l.push(json!({"id": "abilita", "titolo": "Un’altra abilità, oltre a Percezione", "manca": "Scegli un’altra abilità.", "quanti": 1, "voci": altre, "se": ["sottoclasse", "richiami"]}));
            let gia = |a: &str| p.get("maestria").and_then(Value::as_array).is_some_and(|l| l.iter().any(|x| x == a));
            let tutte: Vec<Value> = abilita(|a| !gia(a)).into_iter().map(|a| json!({"id": a, "nome": nome(a), "testo": "", "serve": !conosce(p, "comp", a)})).collect();
            l.push(json!({"id": "maestria", "titolo": "Maestria: la competenza vale doppio", "manca": "Scegli due abilità per la Maestria.", "quanti": 2, "voci": tutte}));
        }
        "stregone" => l.push(json!({"id": "metamagia", "titolo": "Metamagia", "manca": "Scegli due opzioni di metamagia.", "quanti": 2, "voci": voci("metamagia")})),
        "warlock" => {
            l.push(json!({"id": "dono", "titolo": "Dono del patto", "manca": "Scegli il dono del tuo patrono.", "quanti": 1, "voci": voci("doni")}));
            let lame: Vec<Value> = da_lista(&DOTI["lame"]).filter_map(crate::schede::arma).map(|w| json!({"id": w.id, "nome": w.nome, "testo": ""})).collect();
            l.push(json!({"id": "lama", "titolo": "L’arma del patto", "manca": "Scegli l’arma del patto.", "quanti": 1, "voci": lame, "se": ["dono", "patto_lama"]}));
            l.push(json!({"id": "tomo", "titolo": "Trucchetti del Tomo", "manca": "Scegli tre trucchetti.", "quanti": 3, "voci": da_magie(&trucchetti(p)), "se": ["dono", "patto_tomo"]}));
        }
        _ => {}
    }
    let q = quanti(p, &c);
    if q > 0 {
        // il chierico della Vita ha già pronta l'arma spirituale
        let elenco: Vec<&'static str> = da_imparare(p, &c).into_iter().filter(|i| !(*i == "arma_spirituale" && della_vita(p, &c))).collect();
        l.push(json!({"id": "incantesimi", "titolo": "Incantesimi nuovi", "manca": "Scegli gli incantesimi nuovi.", "quanti": q, "voci": da_magie(&elenco)}));
    }
    l
}
fn della_vita(p: &Oggetto, c: &str) -> bool {
    c == "chierico" && p.get("curaPiu").and_then(crate::schede::intero).unwrap_or(0) >= 3
}
fn di_strada(p: &mut Oggetto, c: &str, id: &str) {
    p.insert("sottoclasse".into(), id.into());
    for t in da_lista(&DOTI["sottoclassi"][c][id]["tratti"]) {
        aggiungi(p, "tratti", t);
    }
}
/// Applica le scelte: per ogni gruppo un elenco di id. Quelle che mancano valgono le prime solo se `da_solo`.
pub fn scegli(p: &mut Oggetto, s: &Value, da_solo: bool) -> Result<(), String> {
    let c = di(p);
    let voluti = |k: &str| if s[k].is_null() && !da_solo { json!([]) } else { s[k].clone() };
    let elenco: Vec<&'static str> = strade(&c).iter().map(|x| x.0).collect();
    let strada = prese(&voluti("sottoclasse"), !elenco.is_empty() as usize, &elenco, da_solo, "le strade")?;
    let magie = {
        let l: Vec<&'static str> = da_imparare(p, &c).into_iter().filter(|i| !(*i == "arma_spirituale" && della_vita(p, &c))).collect();
        prese(&voluti("incantesimi"), quanti(p, &c), &l, da_solo, "gli incantesimi")?
    };
    for t in da_lista(&DOTI["livello3"][c.as_str()]) {
        aggiungi(p, "tratti", t);
    }
    if let Some(id) = strada.first() {
        if matches!(c.as_str(), "bardo" | "monaco") {
            arti::entra(p, id, &json!({"abilita": voluti("abilita")}))?;
        } else {
            di_strada(p, &c, id);
        }
    } else if let Some(id) = unica(&c) {
        di_strada(p, &c, id);
    }
    match c.as_str() {
        "paladino" => {
            p.insert("incCar".into(), json!("car"));
            for m in ["protezione_bene_male", "santuario"] {
                aggiungi(p, "magie", m);
            }
        }
        "chierico" if della_vita(p, &c) => aggiungi(p, "magie", "arma_spirituale"),
        "bardo" => {
            let gia: Vec<Value> = p.get("maestria").and_then(Value::as_array).cloned().unwrap_or_default();
            let sue = abilita(|a| conosce(p, "comp", a) && !gia.iter().any(|x| x == a));
            let l = prese(&voluti("maestria"), 2, &sue, da_solo, "le abilità della maestria")?;
            p.insert("maestria".into(), gia.into_iter().chain(l.iter().map(|a| json!(a))).collect());
        }
        "stregone" => {
            let l: Vec<&'static str> = DOTI["metamagia"].as_array().into_iter().flatten().filter_map(|x| x["id"].as_str()).collect();
            let l = prese(&voluti("metamagia"), 2, &l, da_solo, "le opzioni di metamagia")?;
            for id in &l {
                racconta(p, voce("metamagia", id));
            }
            p.insert("metamagia".into(), json!(l));
            crate::mestieri::spegni(p, &l);
        }
        _ if warlock(p) => {
            let doni: Vec<&'static str> = DOTI["doni"].as_array().into_iter().flatten().filter_map(|x| x["id"].as_str()).collect();
            let dono = if da_solo && s["dono"].is_null() { "patto_tomo" } else { prese(&voluti("dono"), 1, &doni, false, "i doni")?[0] };
            let lama = s["lama"].get(0).cloned().unwrap_or(Value::Null);
            if !da_solo && dono == "patto_lama" && lama.is_null() {
                return Err("Scegli l’arma del patto.".into());
            }
            dona(p, &json!({"dono": dono, "lama": lama, "tomo": voluti("tomo")}))?;
        }
        _ => {}
    }
    for m in magie {
        aggiungi(p, "magie", m);
    }
    in_ordine(p);
    Ok(())
}
/// Quanti slot e quanta riserva ha al 3° livello: `(campo, chiave, quanti)`.
pub fn riserve(p: &Oggetto) -> Vec<(&'static str, &'static str, i32)> {
    match di(p).as_str() {
        "mago" | "chierico" | "bardo" | "druido" => vec![("slot", "1", 4), ("slot", "2", 2)],
        "stregone" => vec![("slot", "1", 4), ("slot", "2", 2), ("ris", "stregoneria", 3)],
        "paladino" => vec![("slot", "1", 3), ("ris", "mani", 15), ("ris", "incanalare", 1)],
        "ranger" => vec![("slot", "1", 3)],
        "barbaro" => vec![("ris", "ira", 3)],
        "monaco" => vec![("ris", "ki", 3)],
        _ => vec![],
    }
}
