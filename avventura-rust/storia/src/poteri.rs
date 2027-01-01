//! I poteri di un personaggio, divisi per provenienza. La fonte sono i «tratti» di classi, razze e livelli («Nome: testo»);
//! `dati/poteri.json` aggiunge tipo e risorsa, e nasconde ciò che nel gioco non fa niente.
use crate::creazione::{lista, CLASSI, RAZZE};
use crate::origine;
use crate::schede as sk;
use crate::sottorazze::{self, SOTTORAZZE};
use regole::classi::DOTI;
use regole::schede::{vero, Oggetto, ABILITA};
use serde_json::{json, Value};
use std::sync::LazyLock;

static DATI: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../dati/poteri.json")).expect("poteri.json"));

/// Che cosa si dice di una classe quando la si sceglie.
pub fn classe(id: &str) -> &'static Value {
    &DATI["classi"][id]
}
/// Dopo i due punti si comincia minuscolo: qui il testo sta da solo.
fn maiuscola(t: &str) -> String {
    t.chars().take(1).flat_map(char::to_uppercase).chain(t.chars().skip(1)).collect()
}
/// Un tratto come lo legge chi gioca; None se non ha effetto nel gioco.
fn potere(tratto: &str) -> Option<Value> {
    let (nome, testo) = tratto.split_once(": ").unwrap_or((tratto, ""));
    let d = DATI["poteri"].get(tratto).or_else(|| DATI["poteri"].get(nome)).unwrap_or(&Value::Null);
    if vero(d.get("nascosto")) {
        return None;
    }
    let mut v = json!({"nome": d["nome"].as_str().unwrap_or(nome), "testo": maiuscola(d["testo"].as_str().unwrap_or(testo))});
    for k in ["tipo", "risorsa", "ricarica", "usi", "gruppo", "id"] {
        if let Some(x) = d.get(k) {
            v[k] = x.clone();
        }
    }
    Some(v)
}
/// Senza doppioni: di un potere che cresce resta l'ultima versione.
fn poteri<'a>(tratti: impl IntoIterator<Item = &'a str>) -> Vec<Value> {
    let mut l: Vec<Value> = vec![];
    for v in tratti.into_iter().filter_map(potere) {
        match l.iter_mut().find(|x| x["nome"] == v["nome"]) {
            Some(x) => *x = v,
            None => l.push(v),
        }
    }
    l
}
/// Come `poteri`, con l'id per intero anche per i tratti che più razze hanno in comune.
fn della_razza<'a>(razza: &str, tratti: impl IntoIterator<Item = &'a str>) -> Vec<Value> {
    let mut l = poteri(tratti);
    for v in &mut l {
        if let Some(id) = v["id"].as_str().filter(|i| i.ends_with('*')) {
            v["id"] = json!(id.replace('*', razza));
        }
    }
    l
}
/// Le sottorazze di una razza coi loro poteri, come i draghi.
fn sottorazze_di(razza: &str, l: &Value) -> Oggetto {
    l.as_object().into_iter().flatten().map(|(id, s)| {
        let mut p = della_razza(razza, lista(s.get("tratti")));
        for (v, id) in p.iter_mut().zip(lista(s.get("id_tratti"))) {
            v["id"] = json!(id);
        }
        (id.clone(), json!({"nome": s["nome"], "nomi": s["nomi"], "testo": s["testo"], "pelle": s["pelle"], "poteri": p}))
    }).collect()
}
/// Le suppliche, scritte come tratti.
fn suppliche() -> Vec<String> {
    DOTI["suppliche"].as_array().into_iter().flatten().map(|s| format!("{}: {}", s["nome"].as_str().unwrap_or(""), s["testo"].as_str().unwrap_or(""))).collect()
}
/// Patroni, draghi o origini coi loro poteri, per id.
fn doti(k: &str) -> Oggetto {
    DOTI[k].as_object().into_iter().flatten().map(|(id, d)| (id.clone(), json!({"nome": d["nome"], "testo": d["testo"], "poteri": poteri(lista(d.get("tratti")))}))).collect()
}
/// Ciò che la classe dà al livello 2, senza ripetere i poteri che ha già.
fn avanti(id: &str, gia: &[Value]) -> Value {
    let novita: Vec<Value> = sk::novita(id).iter().map(|t| {
        let (nome, testo) = t.split_once(": ").unwrap_or((t, ""));
        potere(t).unwrap_or_else(|| json!({"nome": nome, "testo": maiuscola(testo)}))
    }).filter(|v| !gia.iter().any(|x| x["nome"] == v["nome"])).collect();
    let chi: Oggetto = [("classe".to_string(), json!(id))].into_iter().collect();
    if id == "warlock" {
        let quante = regole::classi::da_scegliere(&chi, 2)["quante"].clone();
        return json!({"liv": 2, "novita": novita, "scelte": poteri(suppliche().iter().map(String::as_str)), "quante": quante});
    }
    let scelte = if regole::classi::nuova(&chi) {
        let l = regole::classi::da_scegliere(&chi, 2)["scelte"].as_array().cloned().unwrap_or_default();
        l.iter().filter_map(|x| potere(&format!("{}: {}", x["nome"].as_str().unwrap_or(""), x["testo"].as_str().unwrap_or("")))).collect()
    } else {
        sk::scelte(id).iter().map(|[_, nome, testo]| json!({"nome": nome, "testo": testo})).collect::<Vec<_>>()
    };
    json!({"liv": 2, "novita": novita, "scelte": scelte, "quante": 1})
}
/// Per la creazione: ogni classe e ogni razza coi loro poteri.
pub fn tabella() -> Value {
    let classi: Oggetto = CLASSI.iter().map(|(id, c)| {
        let mut suoi = poteri(lista(c.get("tratti")));
        if classe(id)["maestria"].is_number() {
            suoi.push(json!({"nome": "Maestria", "tipo": "passivo", "testo": "La competenza vale doppio in due abilità che scegli tu."}));
        }
        let mut v = json!({"avanti": avanti(id, &suoi), "poteri": suoi});
        for k in ["in_breve", "per_chi", "difficolta", "maestria"] {
            v[k] = classe(id)[k].clone();
        }
        (id.clone(), v)
    }).collect();
    let razze: Oggetto = RAZZE.iter().map(|(id, r)| (id.clone(), json!(della_razza(id, lista(r.get("tratti")).into_iter().chain(lista(r.get("narrati"))))))).collect();
    let sotto: Oggetto = SOTTORAZZE.iter().map(|(r, l)| (r.clone(), sottorazze_di(r, l).into())).collect();
    json!({"classi": classi, "razze": razze, "sottorazze": sotto, "patroni": doti("patroni"), "draghi": doti("draghi"), "origini": doti("origini"), "tipi": DATI["tipi"]})
}
impl crate::Partita {
    /// I poteri di tutto il gruppo, per id.
    pub fn poteri(&self) -> Value {
        self.st.tutti().map(|p| (sk::t(p, "id").to_string(), gruppi(p))).collect::<Oggetto>().into()
    }
}
/// I poteri di una scheda divisi in gruppi: classe, sottoclasse, divinità (che non ne ha), suppliche, razza, background.
pub fn gruppi(p: &Oggetto) -> Value {
    let razza = sk::chiave(p, "razza");
    let della_razza: Vec<Value> = RAZZE.get(&razza).map(|r| poteri(lista(r.get("tratti")).into_iter().chain(lista(r.get("narrati"))))).unwrap_or_default();
    let (mut c, mut s, mut u, mut r) = (vec![], vec![], vec![], vec![]);
    for mut v in self::della_razza(&razza, lista(p.get("tratti"))) {
        if let Some((perche, parte)) = v["nome"].as_str().and_then(|n| crate::fede::potere_spento(p, n)) {
            v["spento"] = json!({"perche": perche, "in_parte": parte});
        }
        match v["gruppo"].as_str() {
            Some("sottoclasse") => s.push(v),
            Some("suppliche") => u.push(v),
            Some("razza") => r.push(v),
            _ if della_razza.iter().any(|x| x["nome"] == v["nome"]) => r.push(v),
            _ => c.push(v),
        }
    }
    // la vista di un drow ha un'icona sua: gli id della sottorazza valgono più di quelli della razza
    if let Some(sue) = SOTTORAZZE.get(&razza).and_then(|l| sottorazze_di(&razza, l).remove(sk::t(p, "sottorazza"))) {
        for v in &mut r {
            if let Some(x) = sue["poteri"].as_array().into_iter().flatten().find(|x| x["nome"] == v["nome"]) {
                v["id"] = x["id"].clone();
            }
        }
    }
    let maestria: Vec<&str> = lista(p.get("maestria")).into_iter().filter_map(|a| ABILITA.get(a)?.get(0)?.as_str()).collect();
    if !maestria.is_empty() {
        c.push(json!({"nome": "Maestria", "tipo": "passivo", "testo": format!("La competenza vale doppio in {}.", maestria.join(" e "))}));
    }
    // patroni, origini e sottoclassi di `doti.json` hanno un nome loro; le altre si chiamano come il loro potere
    let suo = |tab: &Value, k: &str| p.get(k).and_then(Value::as_str).and_then(|x| tab.get(x)?.get("nome").cloned());
    let nome = suo(&DOTI["patroni"], "patrono").or_else(|| suo(&DOTI["origini"], "sottoclasse")).or_else(|| suo(&DOTI["sottoclassi"][sk::chiave(p, "classe").as_str()], "sottoclasse"));
    let sotto = s.first().map(|v| nome.unwrap_or_else(|| v["nome"].clone()));
    let mut l = vec![json!({"gruppo": "classe", "nome": p.get("classe"), "poteri": c})];
    if let Some(nome) = sotto {
        l.push(json!({"gruppo": "sottoclasse", "nome": nome, "poteri": s}));
    }
    let id = sk::t(p, "divinita");
    if let Some(d) = DOTI["divinita"].get(id) {
        let mut g = json!({"gruppo": "divinita", "id": id, "nome": d["nome"], "fede": d["fede"], "testo": d["testo"], "allineamento": d["allineamento"], "domini": d["domini"], "arma": d["arma"], "poteri": []});
        if let Some(x) = DOTI["pantheon"].as_array().and_then(|l| l.iter().find(|x| x["id"] == d["gruppo"])) {
            g["pantheon"] = x["nome"].clone();
        }
        for (k, x) in crate::fede::scheda_del_dio(id).iter().filter_map(Value::as_object).flatten() {
            g[k] = x.clone();
        }
        l.push(g);
    }
    if !u.is_empty() {
        l.push(json!({"gruppo": "suppliche", "nome": null, "poteri": u}));
    }
    l.push(json!({"gruppo": "razza", "nome": sottorazze::nome(p), "poteri": r}));
    // chi si è creato ha sempre un background, anche se prima non si sceglieva; fra gli altri l'ha solo chi ce l'ha scritto nella scheda
    if p.contains_key("chiavi") || p.get("background").is_some_and(Value::is_object) {
        let b = p.get("background").unwrap_or(&Value::Null);
        let id = b["id"].as_str().unwrap_or(origine::PERSONALIZZATO);
        let suo = b["privilegio"].as_str().and_then(|k| Some((k, origine::privilegio(k)?)));
        let nomi = |k: &str, l: Vec<String>| l.iter().map(|x| origine::DATI[k][x].clone()).filter(|x| !x.is_null()).collect::<Vec<_>>();
        l.push(json!({
            "gruppo": "background", "nome": origine::DATI["background"][id]["nome"], "testo": b["testo"], "lingue": nomi("lingue", origine::lingue(p)),
            "strumenti": nomi("strumenti", lista(b.get("strumenti")).into_iter().map(String::from).collect()),
            "poteri": suo.map(|(k, v)| json!({"id": k, "nome": v["nome"], "testo": v["testo"], "tipo": "fuori", "privilegio": v["tipo"], "dove": v["dove"]})).into_iter().collect::<Vec<_>>(),
        }));
    }
    l.into()
}
