//! Le sottorazze: ognuna aggiunge qualcosa alla sua razza. Il dragonide sceglie il drago, che sta in `doti.json`.
use crate::creazione::{lista, RAZZE};
use crate::schede as sk;
use regole::schede::{intero, magia, modificatore, vero, Magia, Oggetto};
use serde_json::{json, Value};
use std::sync::LazyLock;

pub static SOTTORAZZE: LazyLock<Oggetto> = LazyLock::new(|| serde_json::from_str(include_str!("../dati/sottorazze.json")).expect("sottorazze.json"));
/// Ogni razza con dentro ciascuna delle sue sottorazze: chi legge una razza non deve sapere da dove viene un tratto.
static INTERE: LazyLock<Vec<(&'static str, &'static str, Value)>> = LazyLock::new(|| {
    let tutte = SOTTORAZZE.iter().flat_map(|(r, l)| l.as_object().into_iter().flatten().map(move |(id, s)| (r, id, s)));
    tutte.map(|(r, id, s)| (r.as_str(), id.as_str(), unisci(&RAZZE[r], s))).collect()
});
const AL_BUIO: &str = "Scurovisione 18 m.";

fn unisci(razza: &Value, sua: &Value) -> Value {
    let mut r = razza.clone();
    let num = |v: &Value| intero(v).unwrap_or(0);
    r["vel"] = json!(num(&r["vel"]) + num(&sua["vel"]));
    if sua.get("abilitaInPiu").is_some() {
        r["abilitaInPiu"] = json!(num(&r["abilitaInPiu"]) + num(&sua["abilitaInPiu"]));
    }
    if num(&sua["scuro"]) > num(&r["scuro"]) {
        r["scuro"] = sua["scuro"].clone();
        r["tratti"] = lista(razza.get("tratti")).into_iter().filter(|t| *t != AL_BUIO).collect(); // ce n'è una migliore
    }
    for k in ["tratti", "comp", "resiste", "trucchetti"] {
        let l: Vec<String> = lista(r.get(k)).into_iter().chain(lista(sua.get(k))).map(String::from).collect();
        if !l.is_empty() {
            r[k] = json!(l);
        }
    }
    for k in ["ris", "stirpe"] {
        let mut o = r[k].as_object().cloned().unwrap_or_default();
        o.extend(sua[k].as_object().cloned().unwrap_or_default());
        if !o.is_empty() {
            r[k] = o.into();
        }
    }
    if vero(sua.get("robusto")) {
        r["robusto"] = json!(true);
    }
    r
}
/// La razza scelta con la sua sottorazza; da sola se la sottorazza manca o non esiste.
pub fn razza_di(s: &Value) -> Option<&'static Value> {
    let r = s["razza"].as_str()?;
    INTERE.iter().find(|x| x.0 == r && s["sottorazza"] == x.1).map(|x| &x.2).or_else(|| RAZZE.get(r))
}
/// La sottorazza scelta, se vale per quella razza.
pub fn scelta(s: &Value) -> Option<&'static Value> {
    SOTTORAZZE.get(s["razza"].as_str()?)?.get(s["sottorazza"].as_str()?)
}
pub fn manca(s: &Value) -> bool {
    s["razza"].as_str().is_some_and(|r| SOTTORAZZE.contains_key(r)) && scelta(s).is_none()
}
/// La più adatta a una classe, da proporre a chi non ha ancora scelto.
pub fn proposta(razza: &str, classe: &str) -> Option<&'static str> {
    let l = SOTTORAZZE.get(razza)?.as_object()?;
    let adatta = match (razza, classe) {
        ("elfo", "ranger" | "monaco" | "druido" | "ladro") => "boschi",
        ("elfo", "warlock") => "drow",
        ("nano", "guerriero" | "paladino" | "barbaro") => "montagne",
        ("gnomo", "mago") => "rocce",
        ("mezzelfo", _) => "citta",
        ("mezzorco", _) => "cava",
        ("tiefling", _) => "infernale",
        _ => "",
    };
    l.get_key_value(adatta).or_else(|| l.iter().next()).map(|(k, _)| k.as_str())
}
/// Gli incantesimi che vengono dalla razza: chi li ha già non li sceglie con la classe.
pub fn magie(r: &Value) -> Vec<&str> {
    let mut l = lista(r.get("trucchetti"));
    l.extend(r["stirpe"]["propri"].as_object().into_iter().flatten().map(|(k, _)| k.as_str()));
    l
}
/// Scrive nella scheda appena creata ciò che le regole devono sapere.
pub(crate) fn scrivi(p: &mut Oggetto, s: &Value, r: &Value) {
    if scelta(s).is_some() {
        p.insert("sottorazza".into(), s["sottorazza"].clone());
    }
    let mut stirpe = r["stirpe"].as_object().cloned().unwrap_or_default();
    let sue = magie(r);
    if !sue.is_empty() {
        stirpe.insert("magie".into(), json!(sue));
        let mut l: Vec<&Magia> = lista(p.get("magie")).into_iter().chain(sue).filter_map(magia).collect();
        l.sort_by_key(|m| m.liv);
        let l = json!(l.iter().map(|m| &*m.id).collect::<Vec<_>>());
        p.insert("magie".into(), l);
        if !p.contains_key("incCar") {
            // chi non è incantatore li lancia con la migliore delle tre (SRD 5.2.1: la si sceglie)
            let di = |k: &str| modificatore(sk::dentro(p, "car", k).unwrap_or(10));
            let k = ["int", "sag", "car"].into_iter().rev().max_by_key(|k| di(k)).unwrap_or("int");
            p.insert("incCar".into(), json!(k));
        }
    }
    let ca = stirpe.get("ca").and_then(intero).unwrap_or(0);
    if ca != 0 {
        p.insert("ca".into(), (sk::n(p, "ca") + ca).into());
    }
    if !stirpe.is_empty() {
        p.insert("stirpe".into(), stirpe.into());
    }
}
/// Chi è stato creato prima delle sottorazze prende il nome di quella che somiglia di più ai tratti che aveva; l'umano resta senza. Numeri e tratti restano i suoi.
pub(crate) fn battezza(p: &mut Oggetto) {
    if p.contains_key("sottorazza") {
        return;
    }
    let id = match p.get("chiavi").and_then(|c| c.get("razza")).and_then(Value::as_str) {
        Some("elfo") => "alto",
        Some("nano") => "colline",
        Some("halfling") => "piedelesto",
        Some("gnomo") => "rocce",
        Some("mezzelfo") => "citta",
        Some("mezzorco") => "cava",
        Some("tiefling") => "infernale",
        Some("aasimar") => "alba",
        Some("goblin") => "vicoli",
        _ => return,
    };
    p.insert("sottorazza".into(), id.into());
}
/// «Nana delle colline»; chi non ha sottorazza resta com'è.
pub fn nome(p: &Oggetto) -> Value {
    let sua = SOTTORAZZE.get(&sk::chiave(p, "razza")).and_then(|l| l.get(sk::t(p, "sottorazza")));
    let g = if sk::t(p, "genere").is_empty() { "n" } else { sk::t(p, "genere") };
    sua.map(|s| s["nomi"][g].clone()).filter(Value::is_string).or_else(|| p.get("razza").cloned()).unwrap_or(Value::Null)
}
