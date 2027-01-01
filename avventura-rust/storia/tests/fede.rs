//! Le fedi: condizioni, colpe, poteri che si spengono, penitenza, cambio di dio, i tre inizi, i nomi con ogni preposizione, i salvataggi di prima.
//! Le strade vere si giocano sul capitolo (variabile CAPITOLO, altrimenti quello della pagina).
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use storia::fede::{self, nome_del_dio, FEDE, SPENTO};
use storia::{creazione, origine, Avvio, Partita, Storia};

fn capitolo() -> Storia {
    let f = std::env::var("CAPITOLO").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../avventura/capitolo1.json").into());
    Storia::leggi(&std::fs::read_to_string(f).unwrap()).unwrap()
}
fn divinita() -> &'static serde_json::Map<String, Value> {
    regole::classi::DOTI["divinita"].as_object().unwrap()
}
const CULTI: [&str; 10] = ["luce", "guerra", "legge", "natura", "viaggio", "sapere", "fortuna", "mestieri", "morte", "tenebra"];

/// Una stanza con una scelta per ogni colpa, una per ogni condizione e una per ogni effetto.
fn stanza() -> Storia {
    let e = |n: &str, v: &str| json!({"op": "=", "n": n, "v": v});
    let mut o: Vec<Value> = vec![];
    for (testo, colpe) in [
        ("legge lieve", json!([{"culto": "legge", "peso": "lieve"}])),
        ("legge grave", json!([{"culto": "legge", "peso": "grave"}])),
        ("tyr grave", json!([{"dio": "tyr", "peso": "grave"}])),
        ("helm lieve", json!([{"dio": "helm", "peso": "lieve"}])),
        ("due", json!([{"culto": "guerra", "peso": "grave"}, {"culto": "legge", "peso": "lieve"}])),
        ("luce lieve", json!([{"culto": "luce", "peso": "lieve"}])),
    ] {
        o.push(json!({"testo": testo, "a": "stanza", "colpe": colpe, "effetti": [{"t": "poni", "n": "ira_fatto", "v": "parola"}, {"t": "somma", "n": "conta", "d": 1}]}));
    }
    o.push(json!({"testo": "resta", "a": "resta", "colpe": [{"culto": "legge", "peso": "lieve"}], "risposta": [{"testo": "Ecco."}]}));
    o.push(json!({"testo": "fallita", "a": "stanza", "no": "stanza", "prova": {"abilita": "inganno", "cd": 90}, "colpe": [{"culto": "legge", "peso": "grave"}]}));
    o.push(json!({"testo": "scontro", "a": "lotta", "colpe": [{"culto": "legge", "peso": "grave"}]}));
    for (testo, x) in [("grazia", json!({"t": "fede", "v": "grazia"})), ("ammonito", json!({"t": "fede", "v": "ammonito"})), ("rinuncia", json!({"t": "rinuncia"})), ("pelor", json!({"t": "nuovo_dio", "id": "pelor"})), ("riposo lungo", json!({"t": "riposo", "tipo": "lungo"})), ("riposo breve", json!({"t": "riposo", "tipo": "breve"})), ("cede", json!({"t": "poni", "n": "ira_sonno", "v": 1}))] {
        o.push(json!({"testo": testo, "a": "stanza", "effetti": [x]}));
    }
    o.push(json!({"testo": "guida pelor", "a": "stanza", "effetti": [{"t": "poni", "n": "ira_guida", "v": "pelor"}]}));
    o.push(json!({"testo": "livello 2", "a": "due"}));
    o.push(json!({"testo": "livello 3", "a": "tre"}));
    for n in ["devoto", "credente"] {
        o.push(json!({"testo": n, "a": "stanza", "se": {"op": "?", "n": n}}));
    }
    for v in CULTI.iter().chain(&["nessuno"]) {
        o.push(json!({"testo": format!("culto={v}"), "a": "stanza", "se": e("culto", v)}));
    }
    for v in ["buona", "neutra", "malvagia"] {
        o.push(json!({"testo": format!("indole={v}"), "a": "stanza", "se": e("indole", v)}));
    }
    for v in ["no", "grazia", "ammonito", "disgrazia", "rinuncia"] {
        o.push(json!({"testo": format!("fede={v}"), "a": "stanza", "se": e("fede", v)}));
    }
    for v in ["terre", "classico", "reami", "norrene", "greche", "egizie", "celtiche", "nessuno"] {
        o.push(json!({"testo": format!("pantheon={v}"), "a": "stanza", "se": e("pantheon", v)}));
    }
    for v in divinita().keys().map(String::as_str).chain(["nessuna"]) {
        o.push(json!({"testo": format!("divinita={v}"), "a": "stanza", "se": e("divinita", v)}));
    }
    let inizio: BTreeMap<&str, &str> = origine::VICENDE.iter().chain(&["kaelos"]).map(|v| (*v, "stanza")).collect();
    let variabili = json!({
        "ira_fatto": {"valori": ["no", "parola"], "iniziale": "no"}, "ira_passo": {"min": 0, "max": 3, "iniziale": 0}, "ira_errori": {"min": 0, "max": 6, "iniziale": 0}, "ira_sonno": {"min": 0, "max": 1, "iniziale": 0},
        "ira_segno": {"min": 0, "max": 1, "iniziale": 0}, "ira_guida": {"valori": ["no", "pelor"], "iniziale": "no"}, "conta": {"min": 0, "max": 99, "iniziale": 0},
    });
    let s = json!({"versione": "fede", "inizio": inizio, "variabili": variabili, "nodi": {
        "stanza": {"luogo": "x", "blocchi": [{"testo": "Davanti {dio:a}, {dio}. {dio} tace, {simbolo}."}], "opzioni": o},
        "lotta": {"luogo": "x", "blocchi": [{"testo": "Si combatte."}], "speciale": {"t": "battaglia", "id": "strada_lupi", "esiti": {"vinta": "stanza", "persa": "stanza", "fuga": "stanza"}}},
        "due": {"luogo": "x", "blocchi": [], "speciale": {"t": "livello", "liv": 2}, "passaggi": [{"a": "stanza"}]},
        "tre": {"luogo": "x", "blocchi": [], "speciale": {"t": "livello", "liv": 3}, "passaggi": [{"a": "stanza"}]},
    }});
    Storia::leggi(&s.to_string()).unwrap()
}
fn scelte(classe: &str, dio: Option<&str>) -> Value {
    let mut c = creazione::proposta(classe).unwrap();
    c["nome"] = json!("Prova");
    c["divinita"] = json!(dio);
    c["inizio"] = Value::Null;
    creazione::completa(&c).unwrap()
}
fn nuova(s: &Storia, c: &Value, seme: i64) -> Partita {
    Partita::nuova(s, &Avvio { protagonista: c["inizio"].as_str().unwrap(), senza_ritorno: false, seme: json!(seme), id: "x", proprio: Some(c) }).unwrap()
}
fn crea(s: &Storia, classe: &str, dio: Option<&str>) -> Partita {
    nuova(s, &scelte(classe, dio), 3)
}
fn mossa(s: &Storia, p: &mut Partita, m: Value) {
    p.mossa(s, &m).unwrap_or_else(|e| panic!("{m} in {:?}: {e}", p.st.nodo));
}
/// Sceglie dal testo e finisce di ascoltare. Ogni volta la partita si salva e si riapre uguale.
fn scegli(s: &Storia, p: &mut Partita, testo: &str) {
    let v = serde_json::to_value(&*p).unwrap();
    *p = Partita::leggi(v.clone()).unwrap();
    assert_eq!(serde_json::to_value(&*p).unwrap(), v);
    let vista = p.vista(s).unwrap();
    let l = vista["opzioni"].as_array().unwrap();
    let o = l.iter().find(|o| o["testo"].as_str().unwrap().contains(testo)).unwrap_or_else(|| panic!("manca «{testo}» in {:?}: {:?}", p.st.nodo, l.iter().map(|o| &o["testo"]).collect::<Vec<_>>()));
    assert!(o["chiusa"].is_null(), "{testo}: {}", o["chiusa"]);
    mossa(s, p, json!({"t": "scegli", "i": o["i"]}));
}
fn avanti(s: &Storia, p: &mut Partita) {
    while p.st.dopo.is_some() {
        mossa(s, p, json!({"t": "continua"}));
    }
}
fn stato(s: &Storia, p: &Partita) -> String {
    p.vista(s).unwrap()["fede"]["stato"].as_str().unwrap_or("no").into()
}
fn io(p: &Partita) -> Value {
    json!(p.st.gruppo.iter().find(|g| g["id"] == *p.st.protagonista).unwrap())
}
fn testi(s: &Storia, p: &Partita) -> BTreeSet<String> {
    p.vista(s).unwrap()["opzioni"].as_array().unwrap().iter().map(|o| o["testo"].as_str().unwrap().to_string()).collect()
}
fn evento(p: &Partita, t: &str) -> Value {
    p.st.eventi.iter().rev().find(|e| e["t"] == t).cloned().unwrap_or(Value::Null)
}
/// Fino al livello voluto, prendendo le prime scelte.
fn cresci(s: &Storia, p: &mut Partita, liv: i64) {
    for l in 2..=liv {
        if io(p)["liv"].as_i64().unwrap() >= l {
            continue;
        }
        scegli(s, p, &format!("livello {l}"));
        sali(s, p);
    }
}
fn sali(s: &Storia, p: &mut Partita) -> Value {
    let v = p.vista(s).unwrap()["livello"].clone();
    let mut m = json!({"t": "livello"});
    if let Some(x) = v["scelte"].get(0) {
        m["scelta"] = x["id"].clone();
    }
    for g in v["gruppi"].as_array().into_iter().flatten() {
        m[g["id"].as_str().unwrap()] = g["voci"].as_array().unwrap().iter().take(g["quanti"].as_u64().unwrap() as usize).map(|x| x["id"].clone()).collect();
    }
    mossa(s, p, m);
    v
}

#[test]
fn nomi_con_ogni_preposizione() {
    assert_eq!(divinita().len(), 98);
    let attesi = [
        ("pelor", ["Pelor", "a Pelor", "di Pelor", "da Pelor", "per Pelor", "davanti a Pelor"]),
        ("fucina", ["Brando", "a Brando", "di Brando", "da Brando", "per Brando", "davanti a Brando"]),
        ("apripista", ["Oreva", "a Oreva", "di Oreva", "da Oreva", "per Oreva", "davanti a Oreva"]),
        ("due_mani", ["Aldera", "ad Aldera", "di Aldera", "da Aldera", "per Aldera", "davanti ad Aldera"]),
        ("sorgenti", ["Nara, Bel e Sima", "a Nara, Bel e Sima", "di Nara, Bel e Sima", "da Nara, Bel e Sima", "per Nara, Bel e Sima", "davanti a Nara, Bel e Sima"]),
        ("sole", ["Santa Maren", "a Santa Maren", "di Santa Maren", "da Santa Maren", "per Santa Maren", "davanti a Santa Maren"]),
        ("g_ade", ["Ade", "ad Ade", "di Ade", "da Ade", "per Ade", "davanti ad Ade"]),
    ];
    for (id, l) in attesi {
        for (che, atteso) in ["", "a", "di", "da", "per", "davanti a"].iter().zip(l) {
            assert_eq!(nome_del_dio(Some(id), che, false), atteso);
        }
    }
    assert_eq!(nome_del_dio(Some("fucina"), "a", true), "A Brando");
    assert_eq!(nome_del_dio(None, "di", false), "degli dèi");
    for id in divinita().keys().filter(|d| !d.starts_with("ao")) {
        for che in ["", "a", "di", "da", "per", "davanti a"] {
            let (x, su) = (nome_del_dio(Some(id), che, false), nome_del_dio(Some(id), che, true));
            assert!(!x.contains("  ") && x.trim() == x && su.chars().next().unwrap().is_uppercase(), "{x}");
            for a in [" Il ", " Lo ", " La ", " I ", " Gli ", " Le ", " a il ", " di il ", " da il ", " a gli ", " di gli ", " da gli ", " a le ", " di le ", " da le ", " a la ", " a i "] {
                assert!(!format!(" {x} ").contains(a), "{x}");
            }
        }
        let d = &fede::tabella()[id];
        assert_eq!(d["precetti"].as_array().unwrap().len(), 3, "{id}");
        assert!(d["precetti"].as_array().unwrap().iter().chain([&d["simbolo"]]).all(|x| x.as_str().is_some_and(|x| !x.is_empty())), "{id}");
    }
    for c in CULTI {
        assert!(!fede::DATI["culti"][c]["presagio"].as_str().unwrap().is_empty());
    }
}
/// Ogni condizione, con ogni dio, per chi è devoto, per chi crede e per chi no.
#[test]
fn condizioni() {
    let s = stanza();
    let vere = |p: &Partita| testi(&s, p).into_iter().filter(|t| t.contains('=') || t == "devoto" || t == "credente").collect::<BTreeSet<_>>();
    let set = |l: &[String]| l.iter().cloned().collect::<BTreeSet<_>>();
    for (id, d) in divinita() {
        let ao = d["senza_poteri"] == true;
        for classe in ["paladino", "chierico", "ladro"] {
            if ao && classe != "ladro" {
                continue;
            }
            let p = crea(&s, classe, Some(id));
            let indole = match d["allineamento"].as_str().unwrap_or("").rsplit(' ').next() {
                Some("buono") => "buona",
                Some("malvagio") => "malvagia",
                _ => "neutra",
            };
            let mut l = if ao { vec!["culto=nessuno".into(), format!("divinita={id}")] } else { vec!["credente".into(), format!("culto={}", d["culto"].as_str().unwrap()), format!("divinita={id}")] };
            l.extend([format!("pantheon={}", d["gruppo"].as_str().unwrap()), format!("indole={indole}"), format!("fede={}", if classe == "ladro" { "no" } else { "grazia" })]);
            if classe != "ladro" {
                l.push("devoto".into());
            }
            assert_eq!(vere(&p), set(&l), "{id} {classe}");
        }
    }
    assert_eq!(vere(&crea(&s, "mago", None)), set(&["culto=nessuno", "divinita=nessuna", "pantheon=nessuno", "indole=neutra", "fede=no"].map(String::from)));
    let p = crea(&s, "ladro", Some("apripista"));
    assert_eq!(p.vista(&s).unwrap()["blocchi"][0]["testo"], "Davanti a Oreva, Oreva. Oreva tace, stella.");
    assert!(p.vista(&s).unwrap()["fede"].is_null());
}
/// Le colpe valgono solo per il proprio culto o dio, si vedono prima e pesano a fine scena.
#[test]
fn colpe_e_stati() {
    let s = stanza();
    let avvisi = |p: &Partita| -> BTreeMap<String, String> { p.vista(&s).unwrap()["opzioni"].as_array().unwrap().iter().filter(|o| o["colpa"].is_object()).map(|o| (o["testo"].as_str().unwrap().into(), o["colpa"]["peso"].as_str().unwrap().into())).collect() };
    let mut p = crea(&s, "paladino", Some("tyr"));
    let a = avvisi(&p);
    assert_eq!(a.keys().map(String::as_str).collect::<Vec<_>>(), ["due", "fallita", "legge grave", "legge lieve", "resta", "scontro", "tyr grave"]);
    assert_eq!((&*a["due"], &*a["tyr grave"]), ("lieve", "grave"));
    assert!(avvisi(&crea(&s, "ladro", Some("tyr"))).is_empty(), "chi non è devoto non vede niente");
    assert_eq!(avvisi(&crea(&s, "chierico", Some("pelor"))).len(), 1);
    // quella di un altro culto non conta, e non cancella ciò che si ricorda
    scegli(&s, &mut p, "luce lieve");
    assert_eq!((stato(&s, &p).as_str(), &p.st.variabili["ira_fatto"], &p.st.variabili["conta"]), ("grazia", &json!("no"), &json!(1)));
    // resta nella scena: pesa quando si esce
    scegli(&s, &mut p, "resta");
    assert_eq!(stato(&s, &p), "grazia");
    scegli(&s, &mut p, "luce lieve");
    assert_eq!(stato(&s, &p), "ammonito");
    let e = evento(&p, "fede");
    assert_eq!((&e["stato"], &e["prima"], &e["testo"], &e["simbolo"]), (&json!("ammonito"), &json!("grazia"), &fede::DATI["culti"]["legge"]["presagio"], &json!("acceso")));
    scegli(&s, &mut p, "legge lieve");
    assert_eq!((stato(&s, &p).as_str(), &p.st.variabili["ira_fatto"]), ("disgrazia", &json!("parola")));
    assert_eq!(evento(&p, "fede")["simbolo"], "spento");
    // in disgrazia una colpa fa ricominciare la penitenza
    (p.st.variabili["ira_passo"], p.st.variabili["ira_errori"]) = (json!(2), json!(3));
    scegli(&s, &mut p, "legge lieve");
    assert_eq!((stato(&s, &p).as_str(), &p.st.variabili["ira_passo"], &p.st.variabili["ira_errori"]), ("disgrazia", &json!(0), &json!(0)));
    // chi ha rinunciato risponde già al nuovo dio
    scegli(&s, &mut p, "guida pelor");
    scegli(&s, &mut p, "rinuncia");
    p.st.variabili["ira_passo"] = json!(2);
    assert_eq!(avvisi(&p).keys().collect::<Vec<_>>(), ["luce lieve"]);
    scegli(&s, &mut p, "legge grave");
    assert_eq!(p.st.variabili["ira_passo"], 2);
    scegli(&s, &mut p, "luce lieve");
    assert_eq!((stato(&s, &p).as_str(), &p.st.variabili["ira_passo"]), ("rinuncia", &json!(1)));
    esatta(&s, &mut p, "pelor");
    assert_eq!(stato(&s, &p), "ammonito");
    for (scelta, dopo) in [("legge grave", "disgrazia"), ("tyr grave", "disgrazia"), ("due", "ammonito"), ("fallita", "disgrazia"), ("helm lieve", "grazia")] {
        let mut p = crea(&s, "chierico", Some("tyr"));
        scegli(&s, &mut p, scelta);
        assert_eq!(stato(&s, &p), dopo, "{scelta}");
    }
    // in uno scontro il simbolo è già spento quando si comincia, e non cambia più
    let mut p = crea(&s, "paladino", Some("tyr"));
    scegli(&s, &mut p, "scontro");
    assert_eq!(stato(&s, &p), "disgrazia");
}
fn esatta(s: &Storia, p: &mut Partita, testo: &str) {
    let i = p.vista(s).unwrap()["opzioni"].as_array().unwrap().iter().find(|o| o["testo"] == testo).unwrap()["i"].clone();
    mossa(s, p, json!({"t": "scegli", "i": i}));
}
/// Ciò che si spegne in ogni stato, e che torna uguale.
#[test]
fn poteri_spenti() {
    let s = stanza();
    for (classe, dio) in [("paladino", "tyr"), ("chierico", "san_cuthbert")] {
        for liv in 1..=3 {
            let mut p = crea(&s, classe, Some(dio));
            cresci(&s, &mut p, liv);
            esatta(&s, &mut p, "riposo lungo");
            let sana = io(&p);
            let ha = |v: &Value, m: &str| v["magie"].as_array().is_some_and(|l| l.contains(&json!(m)));
            scegli(&s, &mut p, "legge lieve");
            let v = io(&p);
            assert!(v["ris"]["incanalare"].is_null() && v["pieno"]["ris"]["incanalare"].is_null());
            assert_eq!((&v["magie"], &v["ris"]["mani"], &v["punizione"]), (&sana["magie"], &sana["ris"]["mani"], &sana["punizione"]), "{classe} {liv}");
            let mut slot = sana["slot"].clone();
            if classe == "chierico" {
                let alto = if liv == 3 { "2" } else { "1" };
                slot[alto] = json!(slot[alto].as_i64().unwrap() - 1);
            }
            assert_eq!(v["slot"], slot, "{classe} {liv}");
            for r in ["riposo breve", "riposo lungo"] {
                esatta(&s, &mut p, r);
                assert_eq!(io(&p)["slot"], slot, "{classe} {liv} {r}");
            }
            scegli(&s, &mut p, "legge lieve");
            let v = io(&p);
            assert!(v["ris"]["mani"].is_null() && v["punizione"].is_null() && v["ris"]["incanalare"].is_null(), "{v}");
            for (k, n) in sana["slot"].as_object().unwrap() {
                assert_eq!(v["slot"][k].as_i64(), n.as_i64().map(|n| (n + 1) / 2), "{classe} {liv}: slot {k}");
            }
            let divini: &[&str] = if classe == "chierico" { &["benedizione", "cura_ferite", "arma_spirituale"] } else if liv == 3 { &["protezione_bene_male", "santuario"] } else { &[] };
            assert!(divini.iter().all(|m| !ha(&v, m)));
            let tolte = sana["magie"].as_array().map_or(0, |l| l.iter().filter(|m| divini.contains(&m.as_str().unwrap())).count());
            assert_eq!(v["magie"].as_array().map_or(0, Vec::len) + tolte, sana["magie"].as_array().map_or(0, Vec::len), "gli altri restano");
            assert_eq!((&v["pf"], &v["comp"], &v["armi"], &v["ca"]), (&sana["pf"], &sana["comp"], &sana["armi"], &sana["ca"]));
            // i riposi ridanno solo ciò che resta
            for r in ["riposo breve", "riposo lungo"] {
                esatta(&s, &mut p, r);
                let w = io(&p);
                assert_eq!((&w["slot"], &w["ris"], &w["magie"]), (&v["slot"], &v["ris"], &v["magie"]), "{classe} {liv} {r}");
            }
            // la scheda spiega
            let f = p.vista(&s).unwrap()["fede"].clone();
            assert_eq!(f["simbolo"]["stato"], "spento");
            assert!(f["spenti"].as_array().unwrap().iter().all(|x| x["nome"].is_string() && x["perche"].is_string()));
            assert!(!sana["slot"].as_object().is_some_and(|o| o.contains_key("1")) || !f["spenti"].as_array().unwrap().is_empty());
            let poteri = p.poteri()[&p.st.protagonista].clone();
            let spenti: Vec<&Value> = poteri.as_array().unwrap().iter().flat_map(|g| g["poteri"].as_array().unwrap()).filter(|x| x["spento"].is_object()).map(|x| &x["nome"]).collect();
            assert_eq!(spenti.len(), match (classe, liv) { ("chierico", _) => 1, (_, 1) => 1, (_, 2) => 2, _ => 4 }, "{classe} {liv}: {spenti:?}");
            // in battaglia
            esatta(&s, &mut p, "scontro");
            mossa(&s, &mut p, json!({"t": "continua"}));
            let b = p.battaglia.as_ref().unwrap();
            let u = b.unita.iter().find(|u| *u.id == *p.st.protagonista).unwrap();
            assert!(!u.scheda.punizione && !serde_json::to_string(b).unwrap().contains(SPENTO));
            p.battaglia.as_mut().unwrap().esito = Some("vinta".into());
            mossa(&s, &mut p, json!({"t": "chiudi_battaglia"}));
            assert_eq!(io(&p)["magie"], v["magie"]);
            // rinuncia: solo trucchetti
            esatta(&s, &mut p, "rinuncia");
            let w = io(&p);
            assert!(w["slot"].as_object().unwrap().values().all(|n| n == 0) && w["pieno"]["slot"].as_object().unwrap().values().all(|n| n == 0));
            let propri = w["stirpe"]["propri"].as_object().cloned().unwrap_or_default();
            assert!(w["magie"].as_array().into_iter().flatten().all(|m| propri.contains_key(m.as_str().unwrap()) || regole::schede::magia(m.as_str().unwrap()).unwrap().liv == 0));
            // in grazia torna tutto
            esatta(&s, &mut p, "grazia");
            let mut w = io(&p);
            (w["slot"], w["ris"]) = (sana["slot"].clone(), w["ris"].clone());
            assert!(w[SPENTO].is_null());
            esatta(&s, &mut p, "riposo lungo");
            let w = io(&p);
            for k in ["slot", "ris", "pieno", "magie", "punizione"] {
                assert_eq!(w[k], sana[k], "{classe} {liv}: {k}");
            }
        }
    }
}
/// L'ammonizione del chierico: uno slot in meno del livello più alto, mai l'ultimo; avvisi e scheda dicono la cosa giusta per ogni classe.
#[test]
fn ammonizione_per_classe() {
    let s = stanza();
    let poi = |p: &Partita| p.vista(&s).unwrap()["opzioni"].as_array().unwrap().iter().find(|o| o["testo"] == "legge lieve").unwrap()["colpa"]["poi"].as_str().unwrap().to_string();
    for (classe, liv, costo, nella_scheda, spento) in [
        ("chierico", 1, "Avrai uno slot di livello 1 in meno finché non avrai rimediato.", "hai uno slot di livello 1 in meno", "Slot di livello 1: 1 su 2"),
        ("chierico", 3, "Avrai uno slot di livello 2 in meno finché non avrai rimediato.", "hai uno slot di livello 2 in meno", "Slot di livello 2: 1 su 2"),
        ("paladino", 1, "La prossima colpa ti farà cadere in disgrazia.", "non hai perso nessun potere", ""),
        ("paladino", 3, "Non potrai usare Incanalare divinità finché non avrai rimediato.", "non puoi usare Incanalare", "Incanalare divinità"),
    ] {
        let mut p = crea(&s, classe, Some("tyr"));
        cresci(&s, &mut p, liv);
        esatta(&s, &mut p, "riposo lungo");
        let sana = io(&p);
        assert_eq!(poi(&p), format!("Riceverai un’ammonizione. {costo}"));
        esatta(&s, &mut p, "legge lieve");
        let f = p.vista(&s).unwrap()["fede"].clone();
        assert!(f["testo"].as_str().unwrap().contains(nella_scheda), "{classe} {liv}: {}", f["testo"]);
        assert_eq!(f["spenti"].as_array().unwrap().iter().map(|x| x["nome"].as_str().unwrap()).collect::<Vec<_>>(), if spento.is_empty() { vec![] } else { vec![spento] });
        assert_eq!(poi(&p), "Cadrai in disgrazia. Il simbolo si spegnerà e perderai molti dei tuoi poteri.");
        esatta(&s, &mut p, "grazia");
        assert_eq!(io(&p)["slot"], sana["slot"], "{classe} {liv}: tornano");
    }
    // chi ne ha già speso uno non lo ritrova
    let mut p = crea(&s, "chierico", Some("tyr"));
    for ora in 0..=2 {
        for g in &mut p.st.gruppo {
            g["slot"]["1"] = json!(ora);
        }
        esatta(&s, &mut p, "ammonito");
        assert_eq!(io(&p)["slot"]["1"], ora.min(1));
        esatta(&s, &mut p, "grazia");
        assert_eq!(io(&p)["slot"]["1"], ora);
    }
    // mai sotto uno slot in tutto
    for g in &mut p.st.gruppo {
        (g["slot"], g["pieno"]["slot"]) = (json!({"1": 1}), json!({"1": 1}));
    }
    esatta(&s, &mut p, "ammonito");
    assert_eq!((&io(&p)["slot"]["1"], &io(&p)["pieno"]["slot"]["1"]), (&json!(1), &json!(1)));
    assert!(p.vista(&s).unwrap()["fede"]["spenti"].as_array().unwrap().is_empty());
}
/// Ciò che si è già speso non torna col perdono, e non si guadagna niente spegnendo e riaccendendo.
#[test]
fn niente_slot_gratis() {
    let s = stanza();
    let mut p = crea(&s, "chierico", Some("tyr"));
    cresci(&s, &mut p, 3);
    let pieni = io(&p)["slot"]["1"].as_i64().unwrap();
    for ora in 0..=pieni {
        for g in &mut p.st.gruppo {
            g["slot"]["1"] = json!(ora);
        }
        esatta(&s, &mut p, "legge grave");
        assert_eq!(io(&p)["slot"]["1"], ora.min((pieni + 1) / 2));
        esatta(&s, &mut p, "rinuncia");
        esatta(&s, &mut p, "grazia");
        assert_eq!(io(&p)["slot"]["1"], ora);
    }
}
/// Si sale di livello in ogni stato: i poteri nuovi arrivano spenti, e ci sono tutti quando torna la grazia.
#[test]
fn livello_in_disgrazia() {
    let s = stanza();
    for classe in ["paladino", "chierico"] {
        for quando in ["ammonito", "disgrazia", "rinuncia"] {
            let (mut p, mut q) = (crea(&s, classe, Some("tyr")), crea(&s, classe, Some("tyr")));
            cresci(&s, &mut q, 3);
            if quando != "ammonito" {
                esatta(&s, &mut p, "legge grave");
            }
            if quando != "disgrazia" {
                esatta(&s, &mut p, quando);
            }
            assert_eq!(stato(&s, &p), quando);
            cresci(&s, &mut p, 3);
            let v = io(&p);
            assert_eq!((v["liv"].as_i64(), &v["pfMax"]), (Some(3), &io(&q)["pfMax"]));
            assert!(v["ris"]["incanalare"].is_null());
            assert_eq!(v["punizione"].is_null(), quando != "ammonito" || classe == "chierico");
            esatta(&s, &mut p, "grazia");
            for p in [&mut p, &mut q] {
                esatta(&s, p, "riposo lungo");
            }
            for k in ["slot", "ris", "pieno", "magie", "punizione", "tratti"] {
                assert_eq!(io(&p)[k], io(&q)[k], "{classe} {quando}: {k}");
            }
        }
    }
}
/// Il riposo ceduto: una volta sola, e poi si dorme di nuovo.
#[test]
fn riposo_ceduto() {
    let s = stanza();
    let mut p = crea(&s, "paladino", Some("tyr"));
    cresci(&s, &mut p, 2);
    for g in &mut p.st.gruppo {
        (g["pf"], g["slot"]["1"]) = (json!(1), json!(0));
    }
    esatta(&s, &mut p, "cede");
    assert_eq!(p.vista(&s).unwrap()["fede"]["riposo_ceduto"], true);
    esatta(&s, &mut p, "riposo lungo");
    assert_eq!((&io(&p)["pf"], &io(&p)["slot"]["1"], evento(&p, "riposo_ceduto")["testo"].is_string()), (&json!(1), &json!(0), true));
    esatta(&s, &mut p, "riposo lungo");
    assert_eq!((&io(&p)["pf"], &io(&p)["slot"]["1"]), (&io(&p)["pfMax"], &json!(2)));
}
/// Un devoto in disgrazia, alla prima sosta del capitolo vero.
fn alla_sosta(s: &Storia, classe: &str, dio: &str, fatto: &str, seme: i64, visti: &[&str]) -> Partita {
    let mut v = serde_json::to_value(nuova(s, &scelte(classe, Some(dio)), seme)).unwrap();
    for n in visti.iter().chain(&["letti"]) {
        v["percorso"].as_array_mut().unwrap().push(json!(n));
    }
    (v["nodo"], v["variabili"]["ira_fatto"], v["risposta"], v["dopo"]) = (json!("letti"), json!(fatto), Value::Null, Value::Null);
    (v["fede"], v["monete"]) = (json!({"stato": "disgrazia"}), json!(5));
    Partita::leggi(v).unwrap()
}
const CARRO: &str = "Mi fermo al carro dei cambi";
fn prova(s: &Storia, p: &Partita) -> Option<(i64, String)> {
    p.vista(s).unwrap()["opzioni"].as_array().unwrap().iter().find(|o| o["prova"].is_object()).map(|o| (o["prova"]["cd"].as_i64().unwrap(), o["testo"].as_str().unwrap().into()))
}
/// Ripete una prova finché riesce; restituisce le CD viste.
fn finche_riesce(s: &Storia, p: &mut Partita) -> Vec<i64> {
    let mut viste = vec![];
    while p.st.nodo.as_deref() != Some("ira_esito") {
        let (cd, testo) = prova(s, p).unwrap();
        viste.push(cd);
        // a volte si rimanda alla sosta dopo
        let rimanda = viste.len() % 3 == 0;
        scegli(s, p, &testo);
        avanti(s, p);
        if p.st.nodo.as_deref() == Some("ira_errore") {
            scegli(s, p, if rimanda { "rimando la prova" } else { "riprov" });
            avanti(s, p);
            if rimanda {
                scegli(s, p, if stato(s, p) == "rinuncia" { "Mi presento per la prova" } else { "Riprendo il rito" });
            }
        }
        assert!(viste.len() < 200);
    }
    viste
}
/// Le CD scendono di uno a ogni fallimento, fino a 10.
fn scendono(s: &Storia, viste: &[i64], da: i64) {
    let _ = s;
    for (i, cd) in viste.iter().enumerate() {
        assert_eq!(*cd, (da - i as i64).max(10), "{viste:?}");
    }
}
/// Il pentimento intero, per ogni colpa che la storia ricorda.
#[test]
fn penitenza() {
    let s = capitolo();
    let fatti: Vec<String> = s.variabili["ira_fatto"].valori.as_ref().unwrap().iter().map(|v| v.as_str().unwrap().into()).collect();
    assert!(fatti.len() > 25);
    let mut peggio = 0;
    for (k, fatto) in fatti.iter().enumerate() {
        for classe in ["paladino", "chierico"] {
            let mut p = alla_sosta(&s, classe, "tyr", fatto, k as i64 * 13 + 1, &[]);
            p = p.con_difficolta("equilibrata").unwrap();
            scegli(&s, &mut p, CARRO);
            assert_eq!(stato(&s, &p), "disgrazia");
            scegli(&s, &mut p, "Mi impegno a restituire");
            scegli(&s, &mut p, "Rendo il maltolto");
            avanti(&s, &mut p);
            assert_eq!(p.vista(&s).unwrap()["fede"]["passi"][0]["fatto"], true);
            scegli(&s, &mut p, "cedo il prossimo riposo lungo");
            assert!(p.st.monete >= 0);
            let piu = prova(&s, &p).unwrap().0 - 13;
            let viste: Vec<i64> = finche_riesce(&s, &mut p).iter().map(|c| c - piu).collect();
            peggio = peggio.max(viste.len());
            scendono(&s, &viste, 13);
            scegli(&s, &mut p, "Riprendo il simbolo");
            assert_eq!((stato(&s, &p).as_str(), p.st.nodo.as_deref()), ("grazia", Some("ira_appello")), "{fatto}");
            assert!(io(&p)[SPENTO].is_null() && p.st.variabili["ira_fatto"] == "no" && p.st.variabili["ira_sonno"] == 1);
            scegli(&s, &mut p, "Per ora torno");
            assert_eq!(p.st.nodo.as_deref(), Some("letti"));
            assert!(!testi(&s, &p).iter().any(|t| t.contains(CARRO)));
        }
    }
    println!("penitenza: {} colpe, al peggio {peggio} tentativi", fatti.len());
    assert!(peggio >= 5, "non si è mai arrivati a 10");
}
/// Da ammonito basta riparare, e non c'è nessuna prova.
#[test]
fn ammonimento() {
    let s = capitolo();
    for dio in ["tyr", "pelor", "tempus", "silvanus", "fharlanghn", "boccob", "tymora", "moradin", "nerull", "vecna"] {
        let mut p = alla_sosta(&s, "chierico", dio, "parola", 5, &[]);
        let mut v = serde_json::to_value(&p).unwrap();
        v["fede"] = json!({"stato": "ammonito"});
        p = Partita::leggi(v).unwrap();
        scegli(&s, &mut p, CARRO);
        let culto = divinita()[dio]["culto"].as_str().unwrap();
        let detto = json!(p.vista(&s).unwrap()["blocchi"]).to_string();
        assert!(detto.contains(fede::DATI["culti"][culto]["presagio"].as_str().unwrap()), "{dio}: il presagio della storia è un altro");
        scegli(&s, &mut p, "Restituisco subito");
        scegli(&s, &mut p, "Rendo il maltolto");
        avanti(&s, &mut p);
        scegli(&s, &mut p, "Faccio anche il turno promesso");
        scegli(&s, &mut p, "Riprendo il simbolo");
        assert_eq!(stato(&s, &p), "grazia");
    }
}
/// Il cambio di dio fino in fondo, coi quattro garanti.
#[test]
fn nuovo_dio() {
    let s = capitolo();
    let mut peggio = 0;
    for (nuovo, nome) in [("pelor", "Pelor"), ("nerull", "Nerull"), ("fharlanghn", "Fharlanghn"), ("hextor", "Hextor")] {
        for classe in ["paladino", "chierico"] {
            for seme in 1..=12 {
                let mut p = alla_sosta(&s, classe, "tyr", "parola", seme * 17, &["sp_colazione", "pg_paese"]).con_difficolta("equilibrata").unwrap();
                // uno negato per tutto, così si vedono anche le ultime CD
                for g in &mut p.st.gruppo {
                    (g["car"], g["comp"]) = (json!({"for": 3, "des": 3, "cos": 3, "int": 3, "sag": 3, "car": 3}), json!([]));
                }
                scegli(&s, &mut p, CARRO);
                scegli(&s, &mut p, "Prima di rinunciare a Tyr");
                scegli(&s, &mut p, &format!("Chiedo a chi serve {nome}"));
                assert_eq!(stato(&s, &p), "rinuncia");
                assert_eq!(p.vista(&s).unwrap()["fede"]["nuovo"]["divinita"], nuovo);
                let prima = testi(&s, &p).into_iter().next().unwrap();
                scegli(&s, &mut p, &prima);
                // ci si può fermare a metà
                scegli(&s, &mut p, "Torno dai miei");
                scegli(&s, &mut p, "Raggiungo chi mi deve dare il cambio");
                let avanti_cosi = testi(&s, &p).into_iter().find(|t| !t.starts_with("Torno")).unwrap();
                scegli(&s, &mut p, &avanti_cosi);
                let piu = prova(&s, &p).unwrap().0 - 16;
                let viste: Vec<i64> = finche_riesce(&s, &mut p).iter().map(|c| c - piu).collect();
                peggio = peggio.max(viste.len());
                scendono(&s, &viste, 16);
                scegli(&s, &mut p, "Conservo il foglio");
                scegli(&s, &mut p, "pronunciare il voto");
                scegli(&s, &mut p, &format!("Faccio voto a {nome}"));
                avanti(&s, &mut p);
                let v = p.vista(&s).unwrap()["fede"].clone();
                assert_eq!((&v["stato"], &v["divinita"], &v["segno"], &v["simbolo"]["stato"]), (&json!("ammonito"), &json!(nuovo), &json!(true), &json!("acceso")));
                assert!(io(&p)["magie"].as_array().map_or(0, Vec::len) >= 1 || classe == "paladino");
                assert!(p.st.diario.contains(&format!("fede_voto_{nuovo}")));
                // e da ammoniti si rimedia
                scegli(&s, &mut p, "Restituisco subito");
                scegli(&s, &mut p, "Rendo il maltolto");
                avanti(&s, &mut p);
                scegli(&s, &mut p, "Faccio anche il turno promesso");
                scegli(&s, &mut p, "Riprendo il simbolo");
                assert_eq!(stato(&s, &p), "grazia");
            }
        }
    }
    println!("nuovo dio: al peggio {peggio} tentativi");
    assert!(peggio >= 8, "non si è mai arrivati a 10");
}
/// Il dio che si lascia non garantisce per sé.
#[test]
fn il_vecchio_dio_non_garantisce() {
    let s = capitolo();
    for (dio, nome) in [("pelor", "Pelor"), ("nerull", "Nerull"), ("fharlanghn", "Fharlanghn"), ("hextor", "Hextor")] {
        let mut p = alla_sosta(&s, "chierico", dio, "no", 2, &["sp_colazione", "pg_paese"]);
        scegli(&s, &mut p, CARRO);
        scegli(&s, &mut p, "Prima di rinunciare");
        let t = testi(&s, &p);
        assert!(t.len() == 4 && !t.iter().any(|t| t.contains(&format!("chi serve {nome}"))), "{t:?}");
    }
}
/// Ogni scelta della storia che è una colpa: chi la vede, e che non si ricorda niente a chi non riguarda.
#[test]
fn colpe_della_storia() {
    let s = capitolo();
    let mut quante = BTreeMap::new();
    for (id, n) in &s.nodi {
        for o in n.opzioni.iter().filter(|o| !o.colpe.is_empty()) {
            assert!(o.effetti.iter().any(|e| e.n.as_deref() == Some("ira_fatto")), "{id}: colpa senza ira_fatto: {}", o.testo);
            for c in &o.colpe {
                *quante.entry(c.culto.clone().or(c.dio.clone()).unwrap()).or_insert(0) += 1;
            }
        }
    }
    println!("colpe per culto: {quante:?}");
    assert_eq!(quante.len(), 10, "ogni culto ha almeno una colpa");
}
/// I tre inizi, per classi e dèi rappresentativi, da soli fino alla storia comune.
#[test]
fn inizi_delle_fedi() {
    let s = capitolo();
    let (mut partite, mut visti) = (0, BTreeSet::new());
    for (inizio, dei) in [("fede_buona", vec![Some("pelor"), Some("fucina"), Some("apripista"), Some("sorgenti"), Some("heironeous")]), ("fede_neutra", vec![Some("due_mani"), Some("wee_jas"), Some("g_ade"), Some("sentieri"), Some("ao"), None]), ("fede_malvagia", vec![Some("hextor"), Some("nerull"), Some("vecna"), Some("n_hel"), Some("n_loki"), Some("drusco"), Some("malora")]), ("sera", vec![Some("sole")])] {
        for classe in ["paladino", "chierico", "druido", "monaco", "ladro"] {
            for dio in &dei {
                if ["paladino", "chierico"].contains(&classe) && dio.is_none_or(|d| d == "ao") {
                    continue;
                }
                if classe == "druido" && *dio == Some("ao") {
                    continue;
                }
                let mut c = scelte(classe, *dio);
                c["background"] = json!({"id": "accolito"});
                if origine::scelto(&c).is_none() {
                    let id = origine::DATI["background"].as_object().unwrap().iter().find(|(_, b)| b["inizi"][0] == "sera").unwrap().0;
                    c["background"] = json!({"id": id});
                }
                c["inizio"] = Value::Null;
                c = creazione::completa(&c).unwrap();
                assert_eq!((&c["inizio"], &creazione::esamina(&c)["inizi"]), (&json!(inizio), &json!([inizio])), "{classe} {dio:?}");
                for seme in 0..12 {
                    let mut p = nuova(&s, &c, seme);
                    assert_eq!(p.st.percorso[0], format!("inizio_{inizio}"));
                    let mut nominato = 0;
                    for passo in 0.. {
                        assert!(passo < 60, "{inizio} {classe}: non esce più, è a {:?}", p.st.nodo);
                        visti.extend(p.st.nodo.clone());
                        if p.st.nodo.as_deref() == Some("mercato") {
                            break;
                        }
                        let v = p.vista(&s).unwrap();
                        let tutto = v["blocchi"].to_string() + &v["opzioni"].to_string();
                        assert!(!tutto.contains("gli dèi") && !tutto.contains('{') || !tutto.contains("{dio"), "{tutto}");
                        nominato += dio.filter(|d| *d != "ao").is_some_and(|d| tutto.contains(nome_del_dio(Some(d), "", false).split_once(' ').map_or(&*nome_del_dio(Some(d), "", false), |x| x.1))) as i32;
                        let l: Vec<_> = v["opzioni"].as_array().unwrap().iter().filter(|o| o["chiusa"].is_null()).collect();
                        let m = if v["continua"] == true { json!({"t": "continua"}) } else { json!({"t": "scegli", "i": l[(seme as usize * 7 + passo * 3) % l.len()]["i"]}) };
                        mossa(&s, &mut p, m);
                    }
                    assert!(nominato > 0 || dio.is_none_or(|d| d == "ao") || inizio == "sera", "{inizio} {dio:?}: il dio non si sente");
                    partite += 1;
                }
            }
        }
    }
    let mai: Vec<&String> = s.nodi.keys().filter(|n| ["fede_buona", "fede_neutra", "fede_malvagia"].iter().any(|k| n.contains(k)) && !visti.contains(*n)).collect();
    println!("{partite} inizi giocati; mai visti {mai:?}");
    assert!(mai.is_empty());
}
/// Chi cambia dio dopo aver scelto l'inizio parte lo stesso, con quello giusto.
#[test]
fn inizio_dopo_aver_cambiato_dio() {
    let s = capitolo();
    for (dio, inizio) in [("pelor", "fede_buona"), ("vecna", "fede_malvagia"), ("tyr", "fede_buona"), ("helm", "fede_neutra"), ("sole", "sera")] {
        let mut c = scelte("chierico", Some("sole"));
        assert_eq!(c["inizio"], "sera");
        c["divinita"] = json!(dio);
        assert!(creazione::controlla(&c).is_empty());
        assert_eq!(nuova(&s, &c, 1).st.protagonista, inizio);
        assert_eq!(creazione::completa(&c).unwrap()["inizio"], inizio);
    }
}
/// Lo stato che si manda non dice ciò che non si deve sapere, ma la fede si legge.
#[test]
fn vista_della_fede() {
    let s = stanza();
    let mut p = crea(&s, "paladino", Some("tyr"));
    let f = p.vista(&s).unwrap()["fede"].clone();
    assert_eq!((&f["stato"], f["passi"].as_array().unwrap().len(), f["precetti"].as_array().unwrap().len(), &f["prossimo"]), (&json!("grazia"), 0, 3, &Value::Null));
    for (scelta, quanti) in [("legge lieve", 2), ("legge lieve", 3), ("rinuncia", 4)] {
        esatta(&s, &mut p, scelta);
        let v = p.vista(&s).unwrap();
        assert_eq!(v["fede"]["passi"].as_array().unwrap().len(), quanti);
        assert!(v["fede"]["prossimo"].is_string() && v["fede"]["dove"].is_string());
        assert!(v["gruppo"].as_array().unwrap().iter().all(|g| g[SPENTO].is_null()));
        assert!(v["diario"].as_array().unwrap().iter().any(|d| d["testo"].as_str().is_some_and(|t| !t.is_empty())));
    }
}
/// Salvataggi di prima: senza fede, con una che non c'è più, con Ao, o con uno stato rotto.
#[test]
fn salvataggi_di_prima() {
    let s = capitolo();
    for classe in ["paladino", "chierico", "ladro", "mago"] {
        let v = serde_json::to_value(nuova(&s, &scelte(classe, None), 4)).unwrap();
        for dio in [Value::Null, json!("dio_sparito"), json!("ao"), json!(3)] {
            for fede in [Value::Null, json!({}), json!({"stato": "boh"}), json!({"stato": "disgrazia", "attesa": "rotta"}), json!("testo")] {
                let mut v = v.clone();
                v["gruppo"][0]["divinita"] = dio.clone();
                v[FEDE] = fede.clone();
                let p = Partita::leggi(v).unwrap();
                p.vista(&s).unwrap();
                p.poteri();
                assert_eq!(stato(&s, &p) == "no", !["paladino", "chierico"].contains(&classe));
            }
        }
    }
    // copie di salvataggi veri, se ci sono: SALVATAGGI è una cartella con dentro una partita per file
    let Ok(dir) = std::env::var("SALVATAGGI") else { return };
    let (mut aperti, mut prima_rotti) = (0, 0);
    for f in std::fs::read_dir(dir).unwrap().flatten() {
        // la prima riga è l'impronta
        let testo = std::fs::read_to_string(f.path()).unwrap();
        let Ok(v) = serde_json::from_str::<Value>(testo.split_once('\n').map_or("", |x| x.1)) else { prima_rotti += 1; continue };
        let v = if v["partita"].is_object() { v["partita"].clone() } else if v["stato"].is_object() { v["stato"].clone() } else { v };
        let chi = f.file_name();
        let mut p = Partita::leggi(v.clone()).unwrap_or_else(|e| panic!("{chi:?}: {e}"));
        p.allinea(&s).unwrap_or_else(|e| panic!("{chi:?}: {e}"));
        let w = p.vista(&s).unwrap_or_else(|e| panic!("{chi:?}: {e}"));
        p.poteri();
        assert!(["no", "grazia"].contains(&&*stato(&s, &p)), "{chi:?}");
        // e si va avanti di una mossa
        if p.battaglia.is_none() && !p.st.finita {
            let l: Vec<_> = w["opzioni"].as_array().into_iter().flatten().filter(|o| o["chiusa"].is_null()).collect();
            if let Some(o) = l.first() {
                mossa(&s, &mut p, json!({"t": "scegli", "i": o["i"]}));
            } else if w["continua"] == true {
                mossa(&s, &mut p, json!({"t": "continua"}));
            }
        }
        let y = serde_json::to_value(&p).unwrap();
        assert_eq!(serde_json::to_value(Partita::leggi(y.clone()).unwrap()).unwrap(), y, "{chi:?}");
        aperti += 1;
    }
    println!("{aperti} salvataggi veri riaperti, {prima_rotti} illeggibili già prima");
    assert!(aperti > 0);
}
