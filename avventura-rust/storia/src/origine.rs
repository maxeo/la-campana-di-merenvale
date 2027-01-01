//! Il background del personaggio e l'inizio della storia che ne viene. I dati stanno in `dati/background.json`.
use crate::creazione::{doppi, lista, CLASSI, RAZZE};
use regole::schede::{intero, Oggetto, ABILITA};
use serde_json::{json, Value};
use std::sync::LazyLock;

pub static DATI: LazyLock<Oggetto> = LazyLock::new(|| serde_json::from_str(include_str!("../dati/background.json")).expect("background.json"));
/// Le vicende che un personaggio proprio può avere: ognuna ha il suo inizio.
/// Le prime tre sono anche di un personaggio pronto, le altre sono solo di chi si crea il suo.
/// Le ultime tre vengono dalla fede: prendono il posto di `sera` per chi non segue la santa.
pub const VICENDE: [&str; 13] = ["sera", "fenwald", "pizzik", "campana", "rete", "corsia", "miniera", "tetti", "carico", "commilitone", "fede_buona", "fede_neutra", "fede_malvagia"];
pub const PERSONALIZZATO: &str = "personalizzato";
/// L'inizio che la pagina non nomina mai.
pub const RISERVATO: &str = "segreto";
const MINIMO: usize = 40;
const MASSIMO: usize = 1000;
/// Un personaggio su tanti, quando il modello ha scelto un inizio normale.
const UNO_SU: u64 = 10;

fn t<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
fn ha(k: &str, id: &str) -> bool {
    DATI[k].get(id).is_some()
}
fn segrete() -> Vec<&'static str> {
    lista(DATI.get("segrete"))
}
/// Il background scelto, se esiste.
pub fn scelto(s: &Value) -> Option<(&'static str, &'static Value)> {
    let id = s["background"]["id"].as_str()?;
    DATI["background"].as_object()?.iter().find(|(k, _)| *k == id).map(|(k, v)| (k.as_str(), v))
}
/// Un privilegio per id: quello di un background, o uno di quelli che sceglie solo chi si scrive il passato.
pub fn privilegio(id: &str) -> Option<&'static Value> {
    DATI["background"].get(id).and_then(|b| b.get("privilegio")).or_else(|| DATI["privilegi_liberi"].get(id))
}
/// Le abilità che dà il background: due fisse, o quelle scelte da chi se lo scrive.
pub fn abilita(s: &Value) -> Vec<String> {
    match scelto(s) {
        Some((PERSONALIZZATO, _)) => lista(s["background"].get("abilita")).into_iter().map(String::from).collect(),
        Some((_, b)) => lista(b.get("abilita")).into_iter().map(String::from).collect(),
        None => vec![],
    }
}
/// Le lingue che si sanno già per razza e classe.
fn lingue_di(razza: &str, classe: &str) -> Vec<String> {
    let mut l = vec!["comune".to_string()];
    for (k, v) in [("lingue_razze", razza), ("lingue_classi", classe)] {
        l.extend(lista(DATI[k].get(v)).into_iter().map(String::from));
    }
    l
}
/// Quante lingue scegliere oltre a quelle; per chi si scrive il background due fra lingue e strumenti, più quella della razza.
fn quante_lingue(s: &Value, b: &Value) -> usize {
    let razza = lista(DATI.get("una_lingua_in_piu")).contains(&t(s, "razza")) as usize;
    razza + intero(&b["lingue"]).unwrap_or(0) as usize
}
/// Quanti fra strumenti e lingue sceglie chi si scrive il background.
pub fn da_scegliere(s: &Value) -> usize {
    scelto(s).filter(|(id, _)| *id == PERSONALIZZATO).map_or(0, |(_, b)| quante_lingue(s, b) + 2)
}
/// Un passato vero: abbastanza lungo, con parole diverse e non lettere a caso.
pub fn passato(testo: &str) -> Option<String> {
    let n = testo.trim().chars().count();
    if n == 0 {
        return Some("Racconta il passato del personaggio.".into());
    }
    if n > MASSIMO {
        return Some(format!("Il passato può avere al massimo {MASSIMO} caratteri: ora sono {n}."));
    }
    if n < MINIMO {
        return Some(format!("Racconta ancora un po’ del suo passato: servono almeno {MINIMO} caratteri, ora sono {n}."));
    }
    let vocale = |c: char| "aeiouyàèéìíòóùú".contains(c);
    let mut parole: Vec<String> = testo.to_lowercase().split(|c: char| !c.is_alphabetic()).filter(|p| !p.is_empty()).map(String::from).collect();
    // una parola che si può dire: ha una vocale, non ripete la stessa lettera e non è una fila di consonanti
    let vera = |p: &String| {
        let l: Vec<char> = p.chars().collect();
        l.iter().copied().any(vocale) && !l.windows(3).any(|w| w[0] == w[1] && w[1] == w[2]) && !l.split(|c| vocale(*c)).any(|x| x.len() > 5) && l.len() <= 30
    };
    let tutte = parole.len();
    parole.retain(vera);
    let buone = parole.len();
    parole.sort();
    parole.dedup();
    if parole.len() < 5 || buone * 10 < tutte * 7 {
        return Some("Scrivi almeno una frase sul suo passato, con parole vere.".into());
    }
    None
}
/// Aggiunge gli errori nelle scelte del background.
pub fn controlla(s: &Value, comp: &[&str], e: &mut Vec<String>) {
    let Some((id, b)) = scelto(s) else {
        e.push("Scegli un background.".into());
        return;
    };
    let o = &s["background"];
    let vuota = vec![];
    let elenco = |k: &str| o[k].as_array().unwrap_or(&vuota);
    let (lingue, sue) = (elenco("lingue"), lingue_di(t(s, "razza"), t(s, "classe")));
    if lingue.iter().any(|x| x.as_str().is_none_or(|x| !ha("lingue", x) || segrete().contains(&x))) {
        e.push("C’è una lingua che non si può scegliere.".into());
    } else if doppi(lingue) || lingue.iter().any(|x| sue.iter().any(|y| *x == **y)) {
        e.push("Una lingua la sai già: scegline un’altra.".into());
    }
    let quante = quante_lingue(s, b);
    if id != PERSONALIZZATO {
        if lingue.len() != quante {
            e.push(if quante == 1 { "Scegli una lingua.".into() } else { format!("Scegli {quante} lingue: ora sono {}.", lingue.len()) });
        }
        if b.get("strumento_fra").is_some_and(|l| !lista(Some(l)).contains(&t(o, "strumento"))) {
            e.push("Scegli uno strumento.".into());
        }
        if !lista(b.get("inizi")).contains(&t(s, "inizio")) {
            e.push("Scegli un inizio adatto al background.".into());
        }
        return;
    }
    e.extend(passato(t(o, "testo")));
    let (due, strumenti) = (elenco("abilita"), elenco("strumenti"));
    if due.len() != 2 || doppi(due) || due.iter().any(|x| x.as_str().is_none_or(|x| !ABILITA.contains_key(x))) {
        e.push("Scegli le due abilità del background.".into());
    } else if due.iter().any(|x| comp.iter().any(|c| x == c)) {
        e.push("Un’abilità del background ce l’hai già per la tua razza: scegline un’altra.".into());
    }
    if strumenti.iter().any(|x| x.as_str().is_none_or(|x| !ha("strumenti", x))) || doppi(strumenti) || strumenti.len() > 2 {
        e.push("Gli strumenti del background non sono validi.".into());
    } else if lingue.len() + strumenti.len() != quante + 2 {
        e.push(format!("Scegli in tutto {} fra strumenti e lingue: ora sono {}.", quante + 2, lingue.len() + strumenti.len()));
    }
    if !o["privilegio"].is_null() && privilegio(t(o, "privilegio")).is_none() {
        e.push("Scegli un privilegio dell’elenco.".into());
    }
}
/// Quello che resta sulla scheda.
pub fn scheda(s: &Value) -> Value {
    let Some((id, b)) = scelto(s) else { return Value::Null };
    let o = &s["background"];
    let mut strumenti: Vec<&str> = lista(b.get("strumenti"));
    let mut lingue = lingue_di(t(s, "razza"), t(s, "classe"));
    lingue.extend(lista(o.get("lingue")).into_iter().map(String::from));
    let proprio = id == PERSONALIZZATO;
    if proprio {
        strumenti = lista(o.get("strumenti"));
    } else if b.get("strumento_fra").is_some() {
        strumenti.push(t(o, "strumento"));
    }
    let privilegio = if proprio { o["privilegio"].clone() } else if b.get("privilegio").is_some() { json!(id) } else { Value::Null };
    let mut v = json!({"id": id, "abilita": abilita(s), "strumenti": strumenti, "lingue": lingue, "privilegio": privilegio});
    if proprio {
        v["testo"] = json!(t(o, "testo").trim());
    }
    v
}
/// Le lingue di una scheda, anche di quelle fatte prima dei background.
pub fn lingue(p: &Oggetto) -> Vec<String> {
    match p.get("background").and_then(|b| b.get("lingue")) {
        Some(l) => lista(Some(l)).into_iter().map(String::from).collect(),
        None => lingue_di(&crate::schede::chiave(p, "razza"), &crate::schede::chiave(p, "classe")),
    }
}
/// Il background consigliato per una classe, già completo.
pub fn proposto(razza: &str, classe: &str, ruolo: &str) -> Value {
    let tutti = DATI["background"].as_object().expect("background.json");
    let consigliato = crate::poteri::classe(classe)["background"].as_str().filter(|b| tutti.contains_key(*b));
    let id = consigliato.or_else(|| tutti.iter().find(|(_, b)| lista(b.get("inizi")).contains(&ruolo)).map(|(k, _)| k.as_str())).unwrap_or("soldato");
    let (b, sue) = (&tutti[id], lingue_di(razza, classe));
    let quante = quante_lingue(&json!({"razza": razza}), b);
    let libere = DATI["lingue"].as_object().expect("background.json").keys().filter(|k| !sue.contains(k) && !segrete().contains(&k.as_str())).take(quante).collect::<Vec<_>>();
    let mut v = json!({"id": id, "lingue": libere});
    if let Some(l) = b.get("strumento_fra") {
        v["strumento"] = l[0].clone();
    }
    v
}
/// Mette il background consigliato se manca, e toglie dalle scelte ciò che non vale più.
pub fn completa(s: &mut Value, classe: &str, ruolo: &str) {
    let razza = t(s, "razza").to_string();
    if scelto(s).is_none() {
        s["background"] = proposto(&razza, classe, ruolo);
    }
    let Some((id, b)) = scelto(s) else { return };
    let sue = lingue_di(&razza, classe);
    let mut lingue: Vec<String> = lista(s["background"].get("lingue")).into_iter().filter(|l| !sue.iter().any(|x| x == l)).map(String::from).collect();
    if id == PERSONALIZZATO {
        s["inizio"] = Value::Null;
        // le abilità che dà già la razza vanno scelte di nuovo
        let comp = crate::sottorazze::razza_di(s).map(|r| lista(r.get("comp"))).unwrap_or_default();
        s["background"]["abilita"] = lista(s["background"].get("abilita")).into_iter().filter(|a| !comp.contains(a)).collect();
    } else {
        let quante = quante_lingue(s, b);
        for l in DATI["lingue"].as_object().expect("background.json").keys() {
            if lingue.len() < quante && !sue.contains(l) && !lingue.contains(l) && !segrete().contains(&l.as_str()) {
                lingue.push(l.clone());
            }
        }
        lingue.truncate(quante);
        let fra = lista(b.get("strumento_fra"));
        if !fra.is_empty() && !fra.contains(&t(&s["background"], "strumento")) {
            s["background"]["strumento"] = json!(fra[0]);
        }
        if !inizi(s).contains(&t(s, "inizio")) {
            s["inizio"] = inizio(s, ruolo);
        }
    }
    s["background"]["lingue"] = json!(lingue);
}
/// Gli inizi che il background offre a questo personaggio: di quelli legati alla fede, solo il suo.
pub fn inizi(s: &Value) -> Vec<&'static str> {
    let suo = della_fede(s);
    lista(DATI["background"][t(&s["background"], "id")].get("inizi")).into_iter().filter(|x| *x == suo || *x != "sera" && !x.starts_with("fede_")).collect()
}
/// L'inizio vero di chi ha scelto `id`: fra quelli legati alla fede vale sempre quello del suo dio, anche se dopo ne ha scelto un altro.
pub(crate) fn vero_inizio<'a>(s: &Value, id: &'a str) -> &'a str {
    if id == "sera" || id.starts_with("fede_") { della_fede(s) } else { id }
}
fn della_fede(s: &Value) -> &'static str {
    crate::fede::inizio(crate::creazione::fede(s).ok().flatten())
}
/// L'inizio consigliato fra quelli del background: quello scritto apposta per lui, se c'è, altrimenti quello della classe.
pub fn inizio(s: &Value, ruolo: &str) -> Value {
    let (l, ruolo) = (inizi(s), if ruolo == "sera" { della_fede(s) } else { ruolo });
    json!(l.first().filter(|x| !crate::PROTAGONISTI.contains(x) && !x.starts_with("fede_")).or(l.iter().find(|x| **x == ruolo)).or(l.first()))
}

/* ---------- l'inizio di chi si scrive il passato ---------- */
/// Senza modello: quale vicenda gli somiglia di più, guardando classe e abilità. Quelle del background, scelte per raccontare il passato, valgono doppio.
fn punteggio(s: &Value) -> &'static str {
    let ruolo = CLASSI.get(t(s, "classe")).map_or("", |c| t(c, "ruolo"));
    let a = [lista(s.get("abilita")), lista(s["background"].get("abilita"))].concat();
    let punti = |v: &str| {
        let affini: &[&str] = match v {
            "sera" => &["medicina", "religione", "intuizione", "persuasione", "addestrare"],
            "fenwald" => &["arcano", "storia", "indagare", "natura"],
            "campana" => &["percezione", "storia", "religione", "intrattenere"],
            "rete" => &["atletica", "sopravvivenza", "natura", "percezione"],
            "corsia" => &["medicina", "intuizione", "natura", "indagare"],
            "miniera" => &["atletica", "natura", "indagare", "sopravvivenza"],
            "tetti" => &["acrobazia", "persuasione", "rapidita", "intrattenere"],
            "carico" => &["intuizione", "persuasione", "inganno", "indagare"],
            "commilitone" => &["atletica", "intimidire", "percezione", "sopravvivenza"],
            _ => &["furtivita", "rapidita", "inganno", "acrobazia", "intimidire", "atletica", "intrattenere", "sopravvivenza"],
        };
        3 * (v == ruolo) as i32 + a.iter().filter(|x| affini.contains(x)).count() as i32
    };
    let mut meglio = VICENDE.into_iter().find(|v| *v == ruolo).unwrap_or(VICENDE[2]);
    // a parità resta quella della classe, poi vince una delle nuove
    for v in VICENDE.into_iter().rev().filter(|v| !v.starts_with("fede_")) {
        if punti(v) > punti(meglio) {
            meglio = v;
        }
    }
    meglio
}
/// Vicenda e se esce l'inizio riservato. `modello` è la risposta dello studio, se c'è stata; `caso` un numero tirato dal server.
pub fn decidi(s: &Value, modello: Option<&Value>, caso: u64) -> (&'static str, bool) {
    let risposta = modello.and_then(|m| {
        let i = VICENDE.into_iter().chain([RISERVATO]).find(|v| m["inizio"] == *v)?;
        Some((i, m["conosce_brel"].as_bool()?))
    });
    let conosce = risposta.map_or_else(|| t(&s["background"], "testo").to_lowercase().split(|c: char| !c.is_alphabetic()).any(|p| p == "brel"), |r| r.1);
    // la storia della custode è solo dei fedeli della santa: agli altri tocca quella della loro fede
    let sua = |v: &'static str| vero_inizio(s, v);
    match risposta {
        Some((RISERVATO, _)) => (sua(punteggio(s)), !conosce),
        r => (sua(r.map_or_else(|| punteggio(s), |r| r.0)), !conosce && caso % UNO_SU == 0),
    }
}
/// Ciò che lo studio deve sapere per scegliere; None se l'inizio l'ha già scelto chi gioca.
pub fn domanda(s: &Value) -> Option<Value> {
    if scelto(s)?.0 != PERSONALIZZATO || passato(t(&s["background"], "testo")).is_some() {
        return None;
    }
    let genere = match t(s, "genere") {
        "f" => "femmina",
        "m" => "maschio",
        _ => "neutro",
    };
    let nomi: Vec<&str> = lista(s.get("abilita")).into_iter().filter_map(|a| ABILITA.get(a)?.get(0)?.as_str()).collect();
    let forti = {
        let mut l: Vec<(i32, &str)> = regole::schede::CAR.iter().zip(regole::schede::NOMI_CAR).map(|(k, n)| (s["caratteristiche"].get(k).and_then(intero).unwrap_or(0), n)).collect();
        l.sort_by_key(|x| -x.0);
        format!("più alte {} e {}, più bassa {}", l[0].1, l[1].1, l[5].1)
    };
    Some(json!({
        "genere": genere, "razza": RAZZE.get(t(s, "razza"))?["nome"], "classe": CLASSI.get(t(s, "classe"))?["nome"],
        "abilita": format!("{}; caratteristiche {forti}", nomi.join(", ")), "passato": t(&s["background"], "testo").trim(),
    }))
}
