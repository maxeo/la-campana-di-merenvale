//! Ripete le partite giocate da motore.js il 29 dicembre 2026 (tracce/, non si rifanno più): stato, eventi, rifiuti e vista a ogni passo, creazione e allineamento.
//! Le regole degli scontri ora seguono la SRD e non più regole.js: alla prima differenza dentro uno scontro, o in una
//! prova di Furtività con la cotta di maglia, la partita si interrompe lì. Alla fontana succede già entrando: i civili sono altri.
//! Fuori dagli scontri tutto deve restare identico.
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use storia::{creazione, origine, Avvio, Partita, Storia};

fn cartella(p: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(p)
}
fn breve(v: &impl Serialize) -> String {
    // passare da Value mette le chiavi in ordine, come `canonico` in prove/comune.mjs
    let v = serde_json::to_value(v).unwrap();
    let d = Sha256::digest(serde_json::to_string(&v).unwrap());
    d[..8].iter().map(|b| format!("{b:02x}")).collect()
}
/// motore.js non li ha: li hanno aggiunti gli incantesimi.
fn togli_nuovi(v: &mut Value) {
    match v {
        Value::Object(o) => {
            if o.contains_key("pfMax") {
                o.remove("sottorazza"); // il nome che prende chi è stato creato prima delle sottorazze
                o.remove("divinita");
            }
            if o.contains_key("pfMax") && ["cordaio", "fornaia", "pescatore"].iter().any(|n| o.get("img").is_some_and(|i| i == n)) {
                o.remove("img"); // tre civili della fontana ora hanno un volto
            }
            if o.contains_key("pfMax") && o.contains_key("tipo") {
                for k in ["natura", "immune", "immuneCond", "comp", "cieca", "corrode"] {
                    if o.remove(k).is_some() && k == "cieca" {
                        o.insert("scuro".into(), json!(12)); // la melma, prima, aveva la scurovisione
                    }
                }
                if let Some(a) = o.get_mut("attacco").and_then(Value::as_object_mut) {
                    a.remove("atterra");
                }
                // il livello «Equilibrata» fa colpire un po' meglio i nemici della cisterna: qui si rimette il numero dei dati
                if let Some(col) = o["tipo"].as_str().map(|t| regole::catalogo::creature()[t]["attacco"]["col"].clone()) {
                    o["attacco"]["col"] = col;
                }
            }
            o.values_mut().for_each(togli_nuovi);
        }
        Value::Array(l) => l.iter_mut().for_each(togli_nuovi),
        _ => {}
    }
}
fn vista(p: &Partita, storia: &Storia) -> Value {
    let mut v = p.vista(storia).unwrap();
    v.as_object_mut().unwrap().remove("magie");
    v.as_object_mut().unwrap().remove("fede"); // la fede dei devoti è venuta dopo motore.js
    for p in v["gruppo"].as_array_mut().into_iter().flatten().filter_map(Value::as_object_mut) {
        p.remove("sottorazza");
        p.remove("divinita");
        p.remove("allineamento");
    }
    v
}
/// Con la cotta di maglia la Furtività ora ha svantaggio (SRD p. 69): dove si offre quella prova la vista è diversa apposta.
fn rumorosa(p: &Partita, storia: &Storia) -> Vec<bool> {
    let cotta = |o: &Value| {
        let s = p.st.gruppo.iter().find(|s| s["id"] == o["prova"]["chi"]).unwrap_or(&p.st.gruppo[0]);
        o["prova"]["abilita"] == "furtivita" && regole::schede::Scheda::leggi(s.clone()).unwrap().metallo
    };
    p.vista(storia).map(|v| v["opzioni"].as_array().into_iter().flatten().map(cotta).collect()).unwrap_or_default()
}
fn impronta(p: &Partita) -> (String, Value) {
    let mut v = serde_json::to_value(p).unwrap();
    togli_nuovi(&mut v);
    let o = v.as_object_mut().unwrap();
    o.remove("incantesimi"); // gli incantesimi che durano oltre lo scontro: motore.js teneva solo `cond.armata`
    o.remove("difficolta"); // i livelli sono venuti dopo
    for m in o["mappe"].as_object_mut().into_iter().flatten().filter_map(|(_, m)| m.as_object_mut()) {
        m.remove("difficolta");
    }
    let ev = o.remove("eventi").unwrap();
    if let Some(b) = v["battaglia"].as_object_mut() {
        b.remove("difficolta");
        b.remove("ev"); // l'ultima azione: è già in `eventi`, e da un salvataggio non si rilegge
        // la rincorsa serve solo a saltare
        for u in b["unita"].as_array_mut().unwrap() {
            if let Some(az) = u.get_mut("az").and_then(Value::as_object_mut) {
                az.remove("rincorsa");
            }
        }
    }
    (breve(&v), ev)
}
fn leggi_storia(nome: &str) -> Storia {
    let f = cartella("tracce").join(format!("{nome}.json"));
    Storia::leggi(&std::fs::read_to_string(f).expect("mancano le tracce della storia, che sono nel repository")).unwrap()
}
fn righe(nome: &str) -> Vec<Value> {
    let testo = std::fs::read_to_string(cartella("tracce").join(format!("{nome}.jsonl"))).expect("mancano le tracce della storia, che sono nel repository");
    testo.lines().map(|r| serde_json::from_str(r).unwrap()).collect()
}
fn differenza(p: &Partita, storia: &Storia, dove: &str, che: &str) -> ! {
    let c = cartella("target/differenze");
    std::fs::create_dir_all(&c).unwrap();
    let f = c.join(format!("{}.json", dove.replace(' ', "_")));
    std::fs::write(&f, json!({"st": p, "vista": p.vista(storia).unwrap()}).to_string()).unwrap();
    panic!("{dove}: {che} diverso (node prove/differenza.mjs {})", f.display());
}
/// Le tracce partono da personaggi creati con le regole di creazione.js (un trucchetto, bonus fissi): se ne crea uno con quelle di adesso
/// e gli si rimette la scheda di allora, che sta in `propri.json`.
fn con_scheda_vecchia(storia: &Storia, a: &Avvio, vecchia: &Value) -> Partita {
    let s = a.proprio.unwrap();
    let mut nuova = creazione::proposta(s["classe"].as_str().unwrap()).unwrap();
    for k in ["nome", "genere", "razza", "ritratto", "caratteristiche", "bonus"] {
        nuova[k] = s[k].clone();
    }
    nuova["bonus"] = Value::Null;
    nuova["sottorazza"] = json!(storia::sottorazze::proposta(s["razza"].as_str().unwrap(), s["classe"].as_str().unwrap()));
    nuova["magie"] = json!([]);
    // un background che apre quell'inizio; allora non c'erano, e le monete tornano quelle di un personaggio pronto
    let chiave = |k: &str| s[k].as_str().unwrap();
    nuova["background"] = origine::proposto(chiave("razza"), chiave("classe"), a.protagonista);
    nuova["inizio"] = json!(a.protagonista);
    let sue: Vec<Value> = origine::abilita(&nuova).into_iter().map(Value::from).collect();
    // abilità quante ne vuole la razza: prima quelle del background e della classe
    let quante = creazione::esamina(&nuova)["abilita"]["tot"].as_u64().unwrap() as usize;
    let gia = storia::sottorazze::razza_di(&nuova).unwrap()["comp"].clone();
    let di_classe = creazione::CLASSI[s["classe"].as_str().unwrap()]["abilita"].as_array().unwrap().clone();
    let tutte = regole::schede::ABILITA.keys().map(|k| json!(k)).filter(|k| !di_classe.contains(k)).collect::<Vec<_>>();
    nuova["abilita"] = sue.iter().cloned().chain(di_classe.iter().filter(|k| !sue.contains(k)).cloned()).chain(tutte.into_iter().filter(|k| !sue.contains(k))).filter(|k| !gia.as_array().is_some_and(|l| l.contains(k))).take(quante).collect();
    if creazione::CLASSI[s["classe"].as_str().unwrap()]["predefiniti"]["trucchetti"].is_array() {
        nuova["magie"] = creazione::completa(&nuova).unwrap()["magie"].clone();
    }
    let p = Partita::nuova(storia, &Avvio { proprio: Some(&nuova), seme: a.seme.clone(), ..*a }).unwrap();
    let mut v = serde_json::to_value(&p).unwrap();
    v["monete"] = json!(Partita::nuova(storia, &Avvio { proprio: None, seme: a.seme.clone(), ..*a }).unwrap().st.monete);
    let g = &mut v["gruppo"][0];
    let pieno = json!({"slot": vecchia["slot"], "ris": vecchia["ris"]});
    *g = vecchia.clone();
    g["pieno"] = pieno;
    Partita::leggi(v).unwrap()
}
fn ripeti(file: &str, storie: &[(&str, Storia)]) -> (usize, usize, usize) {
    let propri: Value = serde_json::from_str(include_str!("propri.json")).unwrap();
    let (mut partite, mut passi, mut interrotte) = (0, 0, 0);
    for (riga, t) in righe(file).iter().enumerate() {
        let storia = &storie.iter().find(|s| t["storia"] == s.0).unwrap().1;
        let a = &t["avvio"];
        let avvio = || Avvio {
            protagonista: a["protagonista"].as_str().unwrap(),
            senza_ritorno: a["modo"] == "senza_ritorno",
            seme: a["seme"].clone(),
            id: a["id"].as_str().unwrap(),
            proprio: Some(&a["proprio"]).filter(|p| !p.is_null()),
        };
        // gli scontri di prova partono da uno stato già in battaglia
        let mut p = if t["st"].is_null() && !a["proprio"].is_null() {
            con_scheda_vecchia(storia, &avvio(), &propri[&format!("{file} {riga}")])
        } else if t["st"].is_null() { Partita::nuova(storia, &avvio()).unwrap() } else { Partita::leggi(t["st"].clone()).unwrap() };
        let controlla = |p: &Partita, atteso: &Value, dove: &str| {
            let (h, ev) = impronta(p);
            if h != atteso["h"].as_str().unwrap() {
                differenza(p, storia, dove, "stato");
            }
            assert_eq!(ev, atteso["ev"], "{dove}: eventi diversi");
            let v = vista(p, storia);
            if !rumorosa(p, storia).contains(&true) && breve(&v) != atteso["v"].as_str().unwrap() {
                differenza(p, storia, dove, "vista");
            }
        };
        if t["st"].is_null() {
            controlla(&p, t, &format!("{file} {riga} -1"));
        }
        for (i, m) in t["passi"].as_array().unwrap().iter().enumerate() {
            let dove = format!("{file} {riga} {i}");
            let in_lotta = p.battaglia.is_some() || m["m"]["i"].as_u64().is_some_and(|i| rumorosa(&p, storia).get(i as usize) == Some(&true));
            let prima = if m["err"].is_string() { Some(impronta(&p)) } else { None };
            let err = p.mossa(storia, &m["m"]).err();
            // la piazza della fontana non è più quella di motore.js: sette civili e non quattro famiglie
            let in_lotta = in_lotta || p.battaglia.as_ref().is_some_and(|b| b.id.as_deref() == Some("fontana"));
            if in_lotta && (err.as_deref() != m["err"].as_str() || err.is_none() && impronta(&p) != (m["h"].as_str().unwrap().into(), m["ev"].clone())) {
                interrotte += 1;
                break;
            }
            assert_eq!(err.as_deref(), m["err"].as_str(), "{dove}: rifiuto diverso per {}", m["m"]);
            match prima {
                Some(h) => assert_eq!(impronta(&p), h, "{dove}: un rifiuto ha cambiato lo stato o gli eventi"),
                None => controlla(&p, m, &dove),
            }
            passi += 1;
            if passi % 13 == 0 {
                p = Partita::leggi(serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap()).unwrap();
            }
        }
        partite += 1;
    }
    (partite, passi, interrotte)
}
fn parte(da: usize) {
    let fili: Vec<_> = (da..da + 4)
        .map(|i| std::thread::spawn(move || ripeti(&format!("storia-{i}"), &["storia-prova", "capitolo1"].map(|n| (n, leggi_storia(n))))))
        .collect();
    let (partite, passi, interrotte) = fili.into_iter().map(|f| f.join().unwrap()).fold((0, 0, 0), |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2));
    println!("storia {da}-{}: {partite} partite, {passi} passi identici, {interrotte} interrotte", da + 3);
    assert!(partite > 0 && passi > 0);
}
#[test]
fn partite_prima_meta() {
    parte(0);
}
#[test]
fn partite_seconda_meta() {
    parte(4);
}
#[test]
fn allineamento() {
    let mut quanti = 0;
    for i in 0..4 {
        let storia = leggi_storia(&format!("ridotta-{i}"));
        for (riga, t) in righe(&format!("allinea-{i}")).iter().enumerate() {
            let dove = format!("allinea-{i} {riga} 0");
            let mut p = Partita::leggi(t["st"].clone()).unwrap();
            let avviso = p.allinea(&storia).unwrap();
            assert_eq!(json!(avviso), t["avviso"], "{dove}");
            if impronta(&p).0 != t["h"].as_str().unwrap() {
                differenza(&p, &storia, &dove, "stato");
            }
            if breve(&vista(&p, &storia)) != t["v"].as_str().unwrap() {
                differenza(&p, &storia, &dove, "vista");
            }
            quanti += 1;
        }
    }
    println!("allineamento: {quanti} salvataggi identici");
}
