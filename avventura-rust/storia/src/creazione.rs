//! Creazione del personaggio proprio: quinta edizione, livello 1. Porta creazione.js.
//! Razze e classi stanno in `dati/`, ricavate dal riferimento.
use crate::{allineamento, foglio, origine, poteri, schede as sk, sottorazze};
use regole::classi::{self, DOTI};
use regole::schede::{intero, magia, modificatore, vero, Magia, Oggetto, ABILITA, ARMI_DATI, CAR, MAGIE_DATI};
use serde_json::{json, Value};
use std::sync::LazyLock;

fn json_di(s: &str) -> Oggetto {
    serde_json::from_str(s).expect("dati inclusi nel programma")
}
pub static RAZZE: LazyLock<Oggetto> = LazyLock::new(|| json_di(include_str!("../dati/razze.json")));
pub static CLASSI: LazyLock<Oggetto> = LazyLock::new(|| json_di(include_str!("../dati/classi.json")));
static INVISIBILI: LazyLock<Vec<(u32, u32)>> = LazyLock::new(|| serde_json::from_str(include_str!("../dati/invisibili.json")).expect("invisibili.json"));
pub const SERIE: [i32; 6] = [15, 14, 13, 12, 10, 8];
pub const PUNTI: i32 = 27;
/// Costo dei valori da 8 a 15.
pub const COSTO: [i32; 8] = [0, 1, 2, 3, 4, 5, 7, 9];
const GENERI: [&str; 3] = ["m", "f", "n"];

/// Gli spazi secondo JavaScript, che non sono proprio quelli di Rust.
fn spazio(c: char) -> bool {
    matches!(c, '\t'..='\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}
fn invisibile(c: char) -> bool {
    let c = c as u32;
    INVISIBILI.binary_search_by(|(a, b)| if *b < c { std::cmp::Ordering::Less } else if *a > c { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Equal }).is_ok()
}
pub(crate) fn lista<'a>(v: Option<&'a Value>) -> Vec<&'a str> {
    v.and_then(Value::as_array).map(|l| l.iter().filter_map(Value::as_str).collect()).unwrap_or_default()
}
pub(crate) fn doppi<T: PartialEq>(l: &[T]) -> bool {
    l.iter().enumerate().any(|(i, x)| l[..i].contains(x))
}
fn n(v: Option<&Value>) -> i32 {
    v.and_then(intero).unwrap_or(0)
}
/// Razza e classe scelte, se esistono.
fn scelte(s: &Value) -> Option<(&'static Value, &'static Value)> {
    let r = sottorazze::razza_di(s)?;
    let c = CLASSI.get(s["classe"].as_str()?)?;
    Some((r, c))
}
fn tranne_sempre(c: &Value, id: &str) -> bool {
    !lista(c.get("sempre")).contains(&id)
}

/// Quante abilità scegliere in tutto, e quante almeno dall'elenco della classe.
fn quante_abilita(s: &Value, r: &Value, c: &Value) -> (i32, i32) {
    // se razza e background ne danno già quasi tutto l'elenco, bastano quelle che restano
    let (comp, sue) = (lista(r.get("comp")), origine::abilita(s));
    let restano = lista(c.get("abilita")).into_iter().filter(|x| !comp.contains(x) && !sue.iter().any(|y| y == x)).count() as i32;
    (n(c.get("quante")) + 2 + n(r.get("abilitaInPiu")), n(c.get("quante")).min(restano))
}
/// Dove vanno il +2 e il +1: scelti da chi crea, o quelli tipici della razza, completati con le caratteristiche più utili alla classe.
/// Regola nostra: la SRD 5.1 dà a ogni razza bonus fissi.
fn bonus_di(s: &Value, r: &Value, c: &Value) -> [String; 2] {
    let scelto = |k: &str| s["bonus"].get(k).and_then(Value::as_str).unwrap_or("").to_string();
    if s["bonus"].is_object() {
        return ["piu2", "piu1"].map(scelto);
    }
    let mut l = lista(r.get("tipici"));
    l.extend(lista(c.get("priorita")).into_iter().filter(|k| !lista(r.get("tipici")).contains(k)));
    [0, 1].map(|i| l.get(i).copied().unwrap_or("").into())
}
/// Caratteristiche con i bonus della razza, nell'ordine di CAR.
fn finali(s: &Value, r: &Value, c: &Value) -> [i32; 6] {
    let [due, uno] = bonus_di(s, r, c);
    CAR.map(|k| (n(s["caratteristiche"].get(k)) + if k == due { 2 } else { (k == uno) as i32 }).min(20))
}
/// Quanti incantesimi di primo livello si preparano, oltre a quelli che la classe ha sempre.
fn quanti_incantesimi(s: &Value, r: &Value, c: &Value) -> i32 {
    if let Some(q) = c.get("conosciuti").and_then(intero) {
        return q; // il warlock ne conosce un numero fisso (SRD p. 54)
    }
    match c.get("incCar").and_then(Value::as_str).and_then(regole::schede::indice_car) {
        Some(i) => (modificatore(finali(s, r, c)[i]) + 1).max(1),
        None => 0,
    }
}

/// Patrono, drago e origine scelti: valgono solo per il warlock, il dragonide e lo stregone, e se mancano sono i primi. None se non esistono.
const PATRONO: &str = "immondo";
const DRAGO: &str = "rosso";
const ORIGINE: &str = "draconica";
const DIVINITA: &str = "sole";
pub(crate) fn devoto(classe: &str) -> bool {
    matches!(classe, "chierico" | "paladino")
}
/// Chi riceve i poteri da un dio o dalla natura non può scegliere Ao, che non ne concede.
fn vuole_poteri(classe: &str) -> bool {
    devoto(classe) || classe == "druido"
}
fn dote<'a>(s: &'a Value, k: &str, di: &str, prima: &'static str) -> Option<&'a str> {
    if s[k].is_null() { Some(prima) } else { s[k].as_str().filter(|x| DOTI[di].get(x).is_some()) }
}

/// La divinità scelta: chierici e paladini ne hanno sempre una che conceda poteri, per gli altri è facoltativa; il druido può non averne, ma non può scegliere Ao. Errore se non va bene.
pub(crate) fn fede(s: &Value) -> Result<Option<&str>, &'static str> {
    let devoto = s["classe"].as_str().is_some_and(devoto);
    if s["divinita"].is_null() {
        return Ok(devoto.then_some(DIVINITA));
    }
    match s["divinita"].as_str().and_then(|k| Some((k, DOTI["divinita"].get(k)?))) {
        Some((_, d)) if s["classe"].as_str().is_some_and(vuole_poteri) && d["senza_poteri"] == true => Err("Scegli la tua divinità: questa non concede poteri."),
        Some((k, _)) => Ok(Some(k)),
        None => Err("Scegli la tua divinità."),
    }
}

/// Chi è chierico o paladino ha sempre una divinità: la riceve chi è stato creato prima che si scegliesse, e chi è già pronto.
pub(crate) fn consacra(p: &mut Oggetto) {
    if devoto(&sk::chiave(p, "classe")) && DOTI["divinita"].get(sk::t(p, "divinita")).is_none_or(|d| d["senza_poteri"] == true) {
        let sua = if sk::t(p, "id") == "hilde" && !p.contains_key("chiavi") { "fucina" } else { DIVINITA };
        p.insert("divinita".into(), sua.into());
    }
}

/// Gli incantesimi di primo livello che si possono scegliere: quelli del patrono, se c'è, e quelli della classe.
fn di_primo(s: &Value, c: &'static Value) -> Vec<&'static str> {
    let mut l: Vec<&str> = vec![];
    if s["classe"] == "warlock" {
        let suoi = lista(DOTI["patroni"][dote(s, "patrono", "patroni", PATRONO).unwrap_or(PATRONO)].get("incantesimi"));
        l.extend(suoi.into_iter().filter(|i| magia(i).is_some_and(|m| m.liv == 1)));
    }
    l.extend(lista(c.get("incantesimi")));
    l
}

/// Scelte già complete per una classe: resta da scrivere il nome.
pub fn proposta(classe: &str) -> Result<Value, String> {
    let c = CLASSI.get(classe).ok_or_else(|| format!("Classe non disponibile: {classe}"))?;
    let (razza, prime): (&str, &[&str]) = match classe {
        "paladino" => ("mezzelfo", &["persuasione", "religione", "atletica", "intuizione", "percezione", "storia"]),
        "chierico" => ("nano", &["medicina", "religione", "intuizione", "natura"]),
        "mago" => ("gnomo", &["arcano", "storia", "indagare", "medicina"]),
        "ladro" => ("halfling", &["furtivita", "rapidita", "inganno", "percezione", "indagare", "acrobazia"]),
        "guerriero" => ("umano", &["atletica", "percezione", "intimidire", "sopravvivenza", "storia"]),
        "warlock" => ("tiefling", &["inganno", "arcano", "intuizione", "percezione"]),
        "barbaro" => ("mezzorco", &["atletica", "sopravvivenza", "percezione", "natura"]),
        "ranger" => ("elfo", &["natura", "sopravvivenza", "furtivita", "indagare", "atletica", "intuizione"]),
        "stregone" => ("tiefling", &["persuasione", "arcano", "inganno", "intuizione"]),
        "bardo" => ("mezzelfo", &["persuasione", "inganno", "percezione", "intuizione", "furtivita", "indagare", "intrattenere"]),
        "monaco" => ("elfo", &["acrobazia", "intuizione", "furtivita", "atletica", "storia"]),
        "druido" => ("nano", &["natura", "sopravvivenza", "medicina", "percezione", "intuizione"]),
        _ => return Err(format!("Classe non disponibile: {classe}")),
    };
    let car: Oggetto = lista(c.get("priorita")).iter().zip(SERIE).map(|(k, v)| (k.to_string(), v.into())).collect();
    let mut s = json!({"nome": "", "genere": "n", "razza": razza, "classe": classe, "caratteristiche": car, "abilita": [], "magie": [], "ritratto": null});
    s["sottorazza"] = json!(sottorazze::proposta(razza, classe));
    if s["sottorazza"].is_null() {
        s.as_object_mut().map(|o| o.remove("sottorazza"));
    }
    let r = sottorazze::razza_di(&s).unwrap_or(&Value::Null);
    let [due, uno] = bonus_di(&s, r, c);
    s["bonus"] = json!({"piu2": due, "piu1": uno});
    let ruolo = c["ruolo"].as_str().unwrap_or("");
    s["background"] = origine::proposto(razza, classe, ruolo);
    s["inizio"] = origine::inizio(&s, ruolo);
    // prima quelle del background, poi le consigliate della classe, poi le altre
    let (comp, elenco, dal_background) = (lista(r.get("comp")), lista(c.get("abilita")), origine::abilita(&s));
    let mut scelte: Vec<&str> = vec![];
    let consigliate = prime.iter().copied().filter(|x| elenco.contains(x)).chain(elenco.iter().copied().filter(|x| !prime.contains(x)));
    let di_classe = consigliate.filter(|x| !dal_background.iter().any(|y| y == x)).take(n(c.get("quante")) as usize);
    for x in dal_background.iter().map(String::as_str).chain(di_classe).chain(prime.iter().copied()).chain(elenco.iter().copied()).chain(ABILITA.keys().map(String::as_str)) {
        if !comp.contains(&x) && !scelte.contains(&x) {
            scelte.push(x);
        }
    }
    scelte.truncate(quante_abilita(&s, r, c).0 as usize);
    s["abilita"] = json!(scelte);
    if classe == "warlock" {
        s["patrono"] = json!(PATRONO);
    }
    if classe == "stregone" {
        s["origine"] = json!(ORIGINE);
    }
    if devoto(classe) {
        s["divinita"] = json!(DIVINITA);
    }
    if c.get("incCar").is_some() {
        let quanti = quanti_incantesimi(&s, r, c) as usize;
        let p = &c["predefiniti"];
        // quelli che dà già la razza lasciano il posto al prossimo dell'elenco
        let sue = sottorazze::magie(r);
        let mut magie: Vec<&str> = vec![];
        for (k, quanti) in [("trucchetti", lista(p.get("trucchetti")).len()), ("incantesimi", quanti.min(lista(p.get("incantesimi")).len()))] {
            let da = magie.len();
            for x in lista(p.get(k)).into_iter().chain(lista(c.get(k))) {
                if magie.len() < da + quanti && !magie.contains(&x) && !sue.contains(&x) && tranne_sempre(c, x) {
                    magie.push(x);
                }
            }
        }
        s["magie"] = json!(magie);
    }
    Ok(s)
}

fn controlla_nome(s: &Value) -> Option<&'static str> {
    let nome = s["nome"].as_str().unwrap_or("").trim_matches(spazio);
    if nome.is_empty() {
        Some("Scrivi un nome.")
    } else if nome.chars().count() > 30 {
        Some("Il nome può avere al massimo 30 caratteri.")
    } else if nome.chars().any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}')) {
        Some("Il nome contiene caratteri che non si possono scrivere.")
    } else if nome.chars().all(invisibile) {
        Some("Scrivi un nome che si possa leggere.")
    } else {
        None
    }
}
fn ritratto_valido(v: &Value) -> bool {
    v.as_str().is_some_and(|t| {
        // un aspetto disegnato dalla pagina è scritto per intero nell'indirizzo: «/aspetto/umano-m.guerriero.0.pelle_eec3a8…», una scelta per campo
        if let Some(a) = t.strip_prefix("/aspetto/") {
            let campo = |c: &str| (1..=90).contains(&c.len()) && c.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_');
            return t.len() <= 1500 && (3..=90).contains(&a.split('.').count()) && a.split('.').all(campo);
        }
        t.encode_utf16().count() <= 300 && t.starts_with('/') && !t.starts_with("//") && !t.chars().any(|c| spazio(c) || matches!(c, '"' | '\'' | '<' | '>' | '\\'))
    })
}
fn nome_aspetto(t: &str) -> bool {
    (1..=32).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
}
/// L'aspetto è un oggetto di sole scelte: un nome, un colore «#rrggbb», una misura da -100 a 100, niente; i segni sono un elenco di oggetti fatti allo stesso modo.
/// Quali capelli e lineamenti esistano, e quali colori ammetta ogni razza, lo sa la pagina, che riporta in regola ciò che non riconosce.
fn aspetto_valido(v: &Value) -> bool {
    let valore = |x: &Value| match x {
        Value::Null => true,
        Value::String(t) => nome_aspetto(t) || t.strip_prefix('#').is_some_and(|c| c.len() == 6 && c.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))),
        _ => x.as_i64().is_some_and(|n| (-100..=100).contains(&n)),
    };
    let semplice = |x: &Value, quanti: usize| x.as_object().is_some_and(|o| o.len() <= quanti && o.iter().all(|(k, x)| nome_aspetto(k.trim_end_matches(['1', '2'])) && valore(x)));
    v.as_object().is_some_and(|o| o.len() <= 80 && o.iter().all(|(k, x)| nome_aspetto(k) && (valore(x) || x.as_array().is_some_and(|l| l.len() <= 8 && l.iter().all(|s| semplice(s, 6))))))
}
/// Elenco degli errori nelle scelte; vuoto se si può creare.
pub fn controlla(s: &Value) -> Vec<String> {
    if !s.is_object() && !s.is_array() {
        return vec!["Mancano le scelte.".into()];
    }
    let mut e: Vec<String> = vec![];
    e.extend(controlla_nome(s).map(String::from));
    if !s["genere"].as_str().is_some_and(|g| GENERI.contains(&g)) {
        e.push("Scegli il genere.".into());
    }
    if !s["razza"].as_str().is_some_and(|r| RAZZE.contains_key(r)) {
        e.push("Scegli una razza.".into());
    }
    if sottorazze::manca(s) {
        e.push("Scegli la sottorazza.".into());
    }
    if s["classe"].as_str().is_none_or(|c| !CLASSI.contains_key(c)) {
        e.push("Scegli una classe.".into());
    }
    if !s["ritratto"].is_null() && !ritratto_valido(&s["ritratto"]) {
        e.push("Il ritratto non è valido.".into());
    }
    if !s["aspetto"].is_null() && !aspetto_valido(&s["aspetto"]) {
        e.push("L’aspetto non è valido.".into());
    }
    if !s["corpo"].is_null() && !matches!(s["corpo"].as_str(), Some("m" | "f" | "n")) {
        e.push("Scegli quale corpo disegnare.".into());
    }
    let valori: Vec<i32> = CAR.iter().filter_map(|k| s["caratteristiche"].get(k).and_then(intero)).filter(|v| (8..=15).contains(v)).collect();
    let valide = valori.len() == 6;
    if !valide {
        e.push("Ogni caratteristica va da 8 a 15.".into());
    } else {
        let spesi: i32 = valori.iter().map(|v| COSTO[*v as usize - 8]).sum();
        if spesi > PUNTI {
            e.push(format!("Hai speso {spesi} punti su {PUNTI}."));
        }
    }
    let Some((r, c)) = scelte(s) else { return e };
    if !s["bonus"].is_null() {
        let [due, uno] = bonus_di(s, r, c);
        if !s["bonus"].is_object() || !CAR.contains(&&*due) || !CAR.contains(&&*uno) {
            e.push("Scegli a quale caratteristica dare +2 e a quale +1.".into());
            return e;
        }
        if due == uno {
            e.push("Il +2 e il +1 vanno a due caratteristiche diverse.".into());
            return e;
        }
    }
    if s["classe"] == "warlock" && dote(s, "patrono", "patroni", PATRONO).is_none() {
        e.push("Scegli un patrono.".into());
    }
    if s["classe"] == "stregone" && dote(s, "origine", "origini", ORIGINE).is_none() {
        e.push("Scegli l’origine della tua magia.".into());
    }
    let dio = fede(s);
    if let Err(x) = dio {
        e.push(x.into());
    }
    // chi non lo dice parte da Neutrale
    match (s["allineamento"].as_str().and_then(allineamento::trova), dio.ok().flatten().and_then(|k| DOTI["divinita"].get(k))) {
        (None, _) if !s["allineamento"].is_null() => e.push("Scegli il tuo allineamento di partenza.".into()),
        // solo chi riceve i poteri da un dio deve stargli vicino
        (Some(a), Some(d)) if s["classe"].as_str().is_some_and(devoto) && d["allineamento"].as_str().is_some_and(|x| allineamento::passi(a, x) > 1) => {
            e.push(format!("Il tuo allineamento è troppo lontano da quello della tua divinità, che è {}.", d["allineamento"].as_str().unwrap_or("")));
        }
        _ => {}
    }
    if s["razza"] == "dragonide" && dote(s, "drago", "draghi", DRAGO).is_none() {
        e.push("Scegli il drago da cui discendi.".into());
    }
    let vuota = vec![];
    let (a, comp) = (s["abilita"].as_array().unwrap_or(&vuota), lista(r.get("comp")));
    let (tot, di_classe) = quante_abilita(s, r, c);
    if a.iter().any(|x| x.as_str().is_none_or(|x| !ABILITA.contains_key(x))) {
        e.push("C’è un’abilità che non esiste.".into());
    } else if doppi(a) {
        e.push("Un’abilità è scelta due volte.".into());
    } else {
        let a = lista(s.get("abilita"));
        if let Some(gia) = a.iter().find(|x| comp.contains(x)) {
            e.push(format!("{} ce l’hai già per la tua razza: scegline un’altra.", ABILITA[*gia][0].as_str().unwrap_or("")));
        }
        let elenco = lista(c.get("abilita"));
        let sue: Vec<String> = origine::abilita(s).into_iter().filter(|x| !comp.contains(&x.as_str())).collect();
        if let Some(manca) = sue.iter().find(|x| !a.contains(&x.as_str())).and_then(|x| ABILITA.get(x)) {
            e.push(format!("{} te la dà il background: non si può togliere.", manca[0].as_str().unwrap_or("")));
        }
        if a.len() != tot as usize {
            e.push(format!("Scegli {tot} abilità: ora sono {}.", a.len()));
        } else if a.iter().filter(|x| elenco.contains(x) && !sue.iter().any(|y| y == *x)).count() < di_classe as usize {
            e.push(format!("Almeno {di_classe} abilità vanno prese fra quelle della classe."));
        }
    }
    origine::controlla(s, &comp, &mut e);
    if !s["maestria"].is_null() {
        let l = s["maestria"].as_array();
        let ce = |x: &Value| a.contains(x) || x.as_str().is_some_and(|x| comp.contains(&x));
        if s["classe"] != "ladro" || l.is_none_or(|l| l.len() != 2 || doppi(l) || !l.iter().all(ce)) {
            e.push("La maestria vale per due abilità che possiedi, e solo per chi è ladro.".into());
        }
    }
    let m = s["magie"].as_array().unwrap_or(&vuota);
    if c.get("incCar").is_none() {
        if !m.is_empty() {
            e.push("Questa classe non lancia incantesimi.".into());
        }
        return e;
    }
    let mut ammesse: Vec<&str> = ["trucchetti", "sempre"].iter().flat_map(|k| lista(c.get(*k))).collect();
    ammesse.extend(di_primo(s, c));
    if m.iter().any(|x| x.as_str().is_none_or(|x| !ammesse.contains(&x))) {
        e.push("C’è un incantesimo che questa classe non può preparare.".into());
    } else if doppi(m) {
        e.push("Un incantesimo è scelto due volte.".into());
    } else if let Some(gia) = lista(s.get("magie")).into_iter().find(|x| sottorazze::magie(r).contains(x)).and_then(magia) {
        e.push(format!("L’incantesimo {} ce l’hai già dalla razza. Scegline un altro.", gia.nome));
    } else {
        let m: Vec<&Magia> = lista(s.get("magie")).into_iter().filter_map(magia).collect();
        let (trucchetti, servono) = (m.iter().filter(|m| m.liv == 0).count() as i32, n(c.get("quantiTrucchetti")));
        if trucchetti != servono {
            e.push(format!("Scegli {servono} trucchetti: ora sono {trucchetti}."));
        }
        let quanti = m.iter().filter(|m| m.liv > 0 && tranne_sempre(c, &m.id)).count() as i32;
        if valide && quanti > quanti_incantesimi(s, r, c) {
            let verbo = if c.get("conosciuti").is_some() { "conoscere" } else { "preparare" };
            e.push(format!("Puoi {verbo} {} incantesimi di primo livello: ora sono {quanti}.", quanti_incantesimi(s, r, c)));
        }
    }
    e
}

/// La scheda completa, come quelle dei personaggi pronti. L'id è la vicenda scelta; chi si scrive il passato la scopre cominciando.
pub fn crea(s: &Value) -> Result<Value, String> {
    let errori = controlla(s);
    if !errori.is_empty() {
        return Err(errori.join(" "));
    }
    let (r, c) = scelte(s).ok_or("Mancano le scelte.")?;
    let testo = |v: &Value| v.as_str().unwrap_or("").to_string();
    let (classe, genere) = (testo(&s["classe"]), testo(&s["genere"]));
    let car = finali(s, r, c);
    let [forza, des, cos, _, saggezza, carisma] = car;
    let armatura = testo(&c["armatura"]);
    let pesante = armatura == "pesante" || armatura == "due_mani";
    let lento = pesante && forza < 13 && !vero(r.get("passoPesante")); // la cotta di maglia chiede Forza 13
    let robusto = vero(r.get("robusto"));
    let antenato = classe == "stregone" && dote(s, "origine", "origini", ORIGINE) == Some("draconica");
    let pf = (n(c.get("dv")) + modificatore(cos)).max(1) + robusto as i32 + antenato as i32;
    let mut comp = lista(s.get("abilita"));
    comp.extend(lista(r.get("comp")).into_iter().filter(|x| !s["abilita"].as_array().is_some_and(|l| l.iter().any(|y| y == x))));
    let mut ris = r.get("ris").and_then(Value::as_object).cloned().unwrap_or_default();
    match classe.as_str() {
        "paladino" => ris.extend([("mani".into(), json!(5)), ("senso".into(), json!((1 + modificatore(carisma)).max(1)))]),
        "mago" => ris.extend([("recupero".into(), json!(1))]),
        "guerriero" => ris.extend([("vento".into(), json!(1))]),
        _ => {}
    }
    let maestria: Vec<&str> = if classe == "ranger" {
        ["natura", "sopravvivenza"].into_iter().filter(|x| comp.contains(x)).collect() // Esploratore nato: tutta la storia è sulla costa (SRD p. 45)
    } else if classe != "ladro" {
        vec![]
    } else if vero(s.get("maestria")) {
        lista(s.get("maestria"))
    } else {
        let mut l = vec!["furtivita", "rapidita"];
        l.extend(comp.iter().filter(|x| !["furtivita", "rapidita"].contains(x)));
        l.into_iter().filter(|x| comp.contains(x)).take(2).collect()
    };
    let incanta = c.get("incCar").is_some();
    let mut magie: Vec<&Magia> = vec![];
    if incanta {
        for m in lista(s.get("magie")).into_iter().chain(lista(c.get("sempre"))).filter_map(magia) {
            if !magie.contains(&m) {
                magie.push(m);
            }
        }
        magie.sort_by_key(|m| m.liv);
    }
    let mut tratti = lista(c.get("tratti"));
    let patrono = dote(s, "patrono", "patroni", PATRONO).filter(|_| classe == "warlock");
    let origine = dote(s, "origine", "origini", ORIGINE).filter(|_| classe == "stregone");
    tratti.extend(origine.iter().flat_map(|x| lista(DOTI["origini"][*x].get("tratti"))));
    let drago = dote(s, "drago", "draghi", DRAGO).filter(|_| s["razza"] == "dragonide");
    tratti.extend(patrono.iter().flat_map(|x| lista(DOTI["patroni"][*x].get("tratti"))));
    tratti.extend(drago.iter().flat_map(|d| lista(DOTI["draghi"][*d].get("tratti"))));
    tratti.extend(lista(r.get("tratti")));
    if lento {
        tratti.push("L’armatura pesa troppo per la tua Forza: ti muovi di 3 metri in meno.");
    }
    tratti.extend(lista(r.get("narrati")));
    let nome = s["nome"].as_str().unwrap_or("").trim_matches(spazio);
    let ca = match armatura.as_str() {
        "pesante" => 18,
        "due_mani" => 17,
        "leggera" => 11 + modificatore(des),
        "leggera_scudo" => 13 + modificatore(des), // cuoio e scudo di legno
        _ if antenato => 13 + modificatore(des),
        _ if classe == "barbaro" => 10 + modificatore(des) + modificatore(cos),
        _ if classe == "monaco" => 10 + modificatore(des) + modificatore(saggezza),
        _ => 10 + modificatore(des),
    };
    // l'ascia bipenne e l'arco lungo sono armi pesanti: chi è piccolo ne porta una più adatta (SRD p. 73)
    let piccolo = matches!(s["razza"].as_str(), Some("gnomo" | "halfling" | "goblin"));
    let adatta = |w: &str| match w {
        "ascia_bipenne" if piccolo => "spada_due_mani".to_string(),
        "arco_lungo" if piccolo => "arco_corto".to_string(),
        w => w.to_string(),
    };
    let armi: Vec<String> = lista(c.get("armi")).into_iter().map(adatta).collect();
    let mut p = json!({
        "liv": 1, "scuro": r["scuro"], "maestria": maestria, "slot": if incanta { json!({"1": 2}) } else { json!({}) },
        "magie": magie.iter().map(|m| &*m.id).collect::<Vec<_>>(), "ris": ris, "tratti": tratti, "pf": pf, "cond": {},
        "id": if let Some(i) = s["inizio"].as_str().filter(|_| s["background"]["id"] != origine::PERSONALIZZATO) { origine::vero_inizio(s, i).into() } else { c["ruolo"].clone() }, "nome": nome, "intero": nome, "classe": c["nomi"][&genere], "razza": r["nomi"][&genere], "genere": genere,
        "ritratto": Value::Null, "pfMax": pf, "ca": ca, "vel": n(r.get("vel")) - if lento { 2 } else { 0 }, "comp": comp,
        "ts": c["ts"], "armi": armi, "dv": c["dv"], "stile": c["stile"],
    });
    p["chiavi"] = json!({"classe": classe, "razza": s["razza"]});
    p["background"] = origine::scheda(s);
    p["car"] = CAR.iter().zip(car).map(|(k, v)| (k.to_string(), v.into())).collect::<Oggetto>().into();
    if vero(s.get("ritratto")) {
        p["ritratto"] = s["ritratto"].clone();
    }
    // per riaprirlo: resta anche quando il ritratto viene da una descrizione
    for k in ["aspetto", "corpo"] {
        if vero(s.get(k)) {
            p[k] = s[k].clone();
        }
    }
    if let Ok(Some(d)) = fede(s) {
        p["divinita"] = json!(d);
    }
    if let Some(a) = s["allineamento"].as_str() {
        p[allineamento::PARTE] = json!(a);
    }
    if armatura == "nessuna" {
        p["senzaArmatura"] = json!(true);
    }
    if incanta {
        p["incCar"] = c["incCar"].clone();
    }
    match classe.as_str() {
        "chierico" => p["curaPiu"] = json!(3),
        "ladro" => p["furtivo"] = json!(1),
        _ => {}
    }
    for k in ["fuga", "astuzia", "robusto"] {
        if vero(r.get(k)) {
            p[k] = json!(true);
        }
    }
    if let Some(l) = r.get("resiste") {
        p["resiste"] = l.clone();
    }
    if let Some(o) = p.as_object_mut() {
        if let Some(x) = patrono {
            classi::inizia(o, x);
        }
        if let Some(d) = drago {
            classi::discende(o, d);
        }
        classi::inizia_mestiere(o, origine);
        sottorazze::scrivi(o, s, r);
    }
    Ok(p)
}
/// Che cosa manca, quanto si può scegliere e la scheda che ne verrebbe (null se manca altro oltre al nome).
pub fn esamina(s: &Value) -> Value {
    let errori = controlla(s);
    let nome = s["nome"].as_str().unwrap_or("").trim_matches(spazio).to_string();
    let mut prova = s.clone();
    if nome.is_empty() && prova.is_object() {
        prova["nome"] = json!("?");
    }
    let scheda = crea(&prova).ok().map(|mut p| {
        (p["nome"], p["intero"]) = (json!(nome), json!(nome));
        p
    });
    let Some((r, c)) = scelte(s) else { return json!({"errori": errori, "abilita": null, "incantesimi": 0, "trucchetti": 0, "bonus": null, "finali": null, "scheda": null, "poteri": null}) };
    let (tot, classe) = quante_abilita(s, r, c);
    let [due, uno] = bonus_di(s, r, c);
    let finali: Oggetto = CAR.iter().zip(finali(s, r, c)).map(|(k, v)| (k.to_string(), v.into())).collect();
    json!({"errori": errori, "abilita": {"tot": tot, "classe": classe}, "incantesimi": quanti_incantesimi(s, r, c), "trucchetti": n(c.get("quantiTrucchetti")), "bonus": {"piu2": due, "piu1": uno}, "finali": finali, "background": errori_background(s, r), "inizi": origine::inizi(s), "lingue": origine::scheda(s)["lingue"], "lingueOStrumenti": origine::da_scegliere(s), "consigliato": origine::proposto(s["razza"].as_str().unwrap_or(""), s["classe"].as_str().unwrap_or(""), c["ruolo"].as_str().unwrap_or(""))["id"], "poteri": scheda.as_ref().and_then(Value::as_object).map(poteri::gruppi), "allineamento": scheda.as_ref().and_then(Value::as_object).and_then(allineamento::di), "foglio": scheda.as_ref().and_then(Value::as_object).and_then(foglio::di), "scheda": scheda})
}
fn errori_background(s: &Value, r: &Value) -> Vec<String> {
    let mut e = vec![];
    origine::controlla(s, &lista(r.get("comp")), &mut e);
    e
}
/// Rimette in regola le scelte dopo un cambio di razza, classe, background o caratteristiche, tenendo ciò che vale ancora.
pub fn completa(s: &Value) -> Result<Value, String> {
    scelte(s).ok_or("Mancano razza o classe.")?;
    let mut s = s.clone();
    let classe = &*s["classe"].as_str().unwrap_or("").to_string();
    if sottorazze::manca(&s) {
        s["sottorazza"] = json!(sottorazze::proposta(s["razza"].as_str().unwrap_or(""), classe));
    } else if let (None, Some(o)) = (sottorazze::scelta(&s), s.as_object_mut()) {
        o.remove("sottorazza");
    }
    let (r, c) = scelte(&s).ok_or("Mancano razza o classe.")?;
    let ruolo = c["ruolo"].as_str().unwrap_or("");
    let (consigliate, sue) = (proposta(classe)?, sottorazze::magie(r));
    // patrono, drago e origine ci sono solo per chi li ha
    for (k, di, prima, serve) in [("patrono", "patroni", PATRONO, classe == "warlock"), ("drago", "draghi", DRAGO, s["razza"] == "dragonide"), ("origine", "origini", ORIGINE, classe == "stregone")] {
        if serve {
            s[k] = json!(dote(&s, k, di, prima).unwrap_or(prima));
        } else if let Some(o) = s.as_object_mut() {
            o.remove(k);
        }
    }
    // la divinità si tiene finché va bene; chi non può farne a meno riceve la prima
    match fede(&s).unwrap_or(devoto(classe).then_some(DIVINITA)).map(str::to_string) {
        Some(d) => s["divinita"] = d.into(),
        None => {
            s.as_object_mut().map(|o| o.remove("divinita"));
        }
    }
    origine::completa(&mut s, classe, ruolo);
    let (comp, elenco) = (lista(r.get("comp")), lista(c.get("abilita")));
    let (tot, di_classe) = quante_abilita(&s, r, c);
    let mut a: Vec<String> = origine::abilita(&s).into_iter().filter(|x| !comp.contains(&x.as_str())).collect();
    // fuori dall'elenco della classe ci stanno solo quelle libere
    let mut libere = (tot - di_classe) as usize - a.len().min((tot - di_classe) as usize);
    let prime = lista(s.get("abilita")).into_iter().chain(lista(consigliate.get("abilita"))).chain(elenco.iter().copied()).chain(ABILITA.keys().map(String::as_str));
    for x in prime {
        if a.len() >= tot as usize || comp.contains(&x) || !ABILITA.contains_key(x) || a.iter().any(|y| y == x) {
            continue;
        }
        if !elenco.contains(&x) {
            if libere == 0 {
                continue;
            }
            libere -= 1;
        }
        a.push(x.into());
    }
    let possiede = |x: &&str| comp.contains(x) || a.iter().any(|y| y == x);
    if s["maestria"].is_array() && lista(s.get("maestria")).iter().filter(|x| possiede(x)).count() < 2 {
        s["maestria"] = Value::Null;
    }
    s["abilita"] = json!(a);
    let mut magie: Vec<&str> = vec![];
    if c.get("incCar").is_some() {
        let p = &c["predefiniti"];
        for (k, quanti) in [("trucchetti", n(c.get("quantiTrucchetti"))), ("incantesimi", quanti_incantesimi(&s, r, c))] {
            let l = if k == "trucchetti" { lista(c.get(k)) } else { di_primo(&s, c) };
            let buone = lista(s.get("magie")).into_iter().chain(lista(p.get(k))).filter(|x| l.contains(x) && tranne_sempre(c, x)).chain(l.iter().copied().filter(|x| tranne_sempre(c, x)));
            let mut scelte: Vec<&str> = vec![];
            for x in buone {
                if scelte.len() < quanti as usize && !scelte.contains(&x) && !sue.contains(&x) {
                    scelte.push(x);
                }
            }
            magie.extend(scelte);
        }
    }
    s["magie"] = json!(magie);
    Ok(s)
}
/// Tutto ciò che serve alla schermata di creazione.
pub fn tabelle() -> Value {
    let costo: Oggetto = COSTO.iter().enumerate().map(|(i, c)| ((i + 8).to_string(), (*c).into())).collect();
    json!({"razze": *RAZZE, "sottorazze": *sottorazze::SOTTORAZZE, "classi": *CLASSI, "serie": SERIE, "punti": PUNTI, "costo": costo, "abilita": *ABILITA, "magie": *MAGIE_DATI, "armi": *ARMI_DATI, "doti": *DOTI, "allineamenti": allineamento::tabella(), "soffi": *classi::SOFFI_DATI, "origini": *origine::DATI, "poteri": poteri::tabella(), "precetti": crate::fede::tabella()})
}
