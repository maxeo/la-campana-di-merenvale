//! Ogni sottorazza si crea, si salva, cresce, e ognuno dei suoi tratti fa quello che dice. Lo stesso per i tratti di base delle razze.
use regole::schede::{livello5, Scheda};
use regole::{Azione, Battaglia, Definizione, Evento, Lato, Opzioni, Rng, Unita};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use storia::sottorazze::SOTTORAZZE;
use storia::{creazione, poteri, schede, Avvio, Partita, Storia};

fn storia() -> Storia {
    Storia::leggi(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../tracce/storia-prova.json")).expect("mancano le tracce della storia, che sono nel repository")).unwrap()
}
fn scelte(razza: &str, sotto: &str, classe: &str) -> Value {
    let mut s = creazione::proposta(classe).unwrap();
    (s["nome"], s["genere"], s["razza"], s["sottorazza"], s["bonus"]) = (json!("Prova"), json!("f"), json!(razza), json!(sotto), Value::Null);
    creazione::completa(&s).unwrap()
}
fn crea(razza: &str, sotto: &str, classe: &str) -> Value {
    let s = scelte(razza, sotto, classe);
    creazione::crea(&s).unwrap_or_else(|e| panic!("{razza} {sotto} {classe}: {e}"))
}
fn tutte() -> Vec<(&'static str, &'static str)> {
    SOTTORAZZE.iter().flat_map(|(r, l)| l.as_object().unwrap().keys().map(move |s| (r.as_str(), s.as_str()))).collect()
}
/// Un prato con l'eroe in (4,4) e un nemico in (x,y); il primo turno è dell'eroe.
fn campo(eroi: &[Value], celle: Vec<String>, nemico: (&str, i32, i32), seme: i64) -> Battaglia {
    let def = Definizione::leggi(&json!({"id": "p", "celle": celle, "gruppo": [[4, 4], [4, 5], [4, 3]], "nemici": [{"tipo": nemico.0, "n": 1, "x": nemico.1, "y": nemico.2}]})).unwrap();
    let eroi: Vec<Value> = eroi.iter().enumerate().map(|(i, e)| { let mut e = e.clone(); e["id"] = json!(format!("e{i}")); e }).collect();
    let mut b = Battaglia::nuova(&def, &eroi, Rng { s: seme }, &Opzioni { pozioni: 0, auto: None }).unwrap();
    for _ in 0..12 {
        if b.attivo() == Some(0) {
            break;
        }
        b.agisci(&Azione::di_tipo("fine")).unwrap();
    }
    assert_eq!(b.attivo(), Some(0));
    b
}
fn prato() -> Vec<String> {
    vec![".".repeat(16); 9]
}
fn az(v: Value) -> Azione {
    Azione::leggi(&v).unwrap()
}
fn nemico(b: &Battaglia) -> usize {
    b.unita.iter().position(|u| u.lato == Lato::N).unwrap()
}
fn sposta(b: &mut Battaglia, i: usize, x: i32, y: i32) {
    b.unita[i].pos = regole::p(x, y);
    b.rifai_griglia();
    b.aggiorna_vista();
}
/// Cambia un'unità passando dal JSON, come farebbe un salvataggio.
fn ritocca(b: &Battaglia, i: usize, f: impl Fn(&mut Value)) -> Battaglia {
    let mut v = serde_json::to_value(b).unwrap();
    f(&mut v["unita"][i]);
    Battaglia::leggi(v).unwrap()
}
fn passo(u: &Unita) -> i32 {
    u.az.as_ref().unwrap().mov
}
fn dice(b: &Battaglia, t: &str) -> bool {
    b.log.iter().any(|r| r.contains(t))
}

/* ---------- creazione ---------- */
#[test]
fn senza_sottorazza_non_si_crea() {
    for (r, l) in SOTTORAZZE.iter() {
        let mut s = scelte(r, l.as_object().unwrap().keys().next().unwrap(), "guerriero");
        for x in [json!(null), json!("nessuna"), json!(3)] {
            s["sottorazza"] = x;
            assert_eq!(creazione::controlla(&s), ["Scegli la sottorazza."], "{r}");
            assert_eq!(creazione::crea(&s).unwrap_err(), "Scegli la sottorazza.");
        }
        assert!(creazione::controlla(&creazione::completa(&s).unwrap()).is_empty());
    }
    assert!(scelte("dragonide", "alto", "guerriero").get("sottorazza").is_none(), "il dragonide sceglie il drago");
}
/// Ogni sottorazza con ogni classe, ai livelli 1, 2 e 5: si crea, si salva, si rilegge, e i poteri portano nome e id giusti.
#[test]
fn ogni_sottorazza_con_ogni_classe() {
    let t = poteri::tabella();
    let mut id = BTreeSet::new();
    for (r, s) in tutte() {
        let dati = &t["sottorazze"][r][s];
        for p in dati["poteri"].as_array().unwrap() {
            assert!(id.insert(p["id"].as_str().unwrap().to_string()), "{r} {s}: id doppio {}", p["id"]);
            assert!(p["tipo"].is_string() && p["testo"].as_str().unwrap().len() > 5, "{p}");
        }
        for classe in creazione::CLASSI.keys() {
            let p = crea(r, s, classe);
            assert_eq!(p["sottorazza"], s);
            let g = poteri::gruppi(p.as_object().unwrap());
            let g = g.as_array().unwrap().iter().find(|g| g["gruppo"] == "razza").unwrap();
            assert_eq!(g["nome"], dati["nomi"]["f"], "{r} {s}");
            let nomi: Vec<&str> = g["poteri"].as_array().unwrap().iter().map(|p| p["id"].as_str().unwrap_or_else(|| panic!("{r} {s}: senza id {p}"))).collect();
            for x in dati["poteri"].as_array().unwrap() {
                assert!(nomi.contains(&x["id"].as_str().unwrap()), "{r} {s} {classe}: manca {}", x["nome"]);
            }
            for x in g["poteri"].as_array().unwrap() {
                if let Some(k) = x["risorsa"].as_str() {
                    assert!(p["ris"][k].as_i64().unwrap() > 0, "{r} {s}: {k}");
                }
            }
            // nessun incantesimo due volte, e quelli della classe restano tanti quanti ne dà lei
            let m: Vec<&Value> = p["magie"].as_array().unwrap().iter().collect();
            assert_eq!(m.iter().map(|x| x.to_string()).collect::<BTreeSet<_>>().len(), m.len(), "{r} {s} {classe}");
            let mut due = schede::recluta(p.as_object().unwrap().clone());
            schede::sali(&mut due, None);
            for q in [&p, &due.into(), &livello5(&p).unwrap_or_else(|| p.clone())] {
                let o = q.as_object().unwrap().clone();
                let letta = Scheda::leggi(o).unwrap_or_else(|e| panic!("{r} {s} {classe}: {e}"));
                assert_eq!(letta.stirpe, Scheda::leggi(p.as_object().unwrap().clone()).unwrap().stirpe, "{r} {s} {classe}: crescendo perde qualcosa");
            }
        }
    }
}
/// La razza non toglie incantesimi alla classe: chi cresce ne impara tanti quanti senza.
#[test]
fn gli_incantesimi_della_razza_non_contano() {
    for classe in ["warlock", "bardo", "stregone", "ranger", "druido"] {
        let quanti = |r: &str, s: &str| {
            let mut c = scelte(r, s, classe);
            c["bonus"] = json!({"piu2": "car", "piu1": "sag"});
            let c = creazione::completa(&c).unwrap();
            let p = creazione::crea(&c).unwrap();
            let sue = p["stirpe"]["magie"].as_array().map_or(0, Vec::len);
            assert!(c["magie"].as_array().unwrap().iter().all(|m| !p["stirpe"]["magie"].as_array().is_some_and(|l| l.contains(m))));
            let mut due = schede::recluta(p.as_object().unwrap().clone());
            schede::sali(&mut due, None);
            let l = |v: &Value| v["magie"].as_array().unwrap().len() - sue;
            (l(&p), l(&due.into()), livello5(&p).map(|v| l(&v)))
        };
        let senza = quanti("umano", "versatile");
        for (r, s) in tutte() {
            assert_eq!(quanti(r, s), senza, "{classe} {r} {s}");
        }
    }
    let mut s = scelte("elfo", "alto", "mago");
    s["magie"][0] = json!("raggio_gelo");
    assert_eq!(creazione::controlla(&s), ["L’incantesimo Raggio di gelo ce l’hai già dalla razza. Scegline un altro."]);
}

/* ---------- tratti che stanno nella scheda ---------- */
#[test]
fn numeri_e_trucchetti() {
    let p = |r, s| crea(r, s, "guerriero");
    let ha = |v: &Value, k: &str, x: &str| v[k].as_array().is_some_and(|l| l.iter().any(|y| y == x));
    for r in creazione::RAZZE.keys() {
        let v = &creazione::RAZZE[r];
        assert_eq!(v["vel"], 6, "{r}: 9 metri per tutti");
        assert_eq!(v["scuro"], match r.as_str() { "umano" | "halfling" => 0, "nano" | "mezzorco" => 24, _ => 12 }, "{r}");
    }
    for (r, s, l) in [
        ("elfo", "alto", vec!["raggio_gelo", "prestidigitazione"]), ("elfo", "boschi", vec!["artificio_druidico"]), ("elfo", "drow", vec!["luci_danzanti"]),
        ("gnomo", "foreste", vec!["illusione_minore", "parlare_animali"]), ("gnomo", "rocce", vec!["riparare", "prestidigitazione"]),
        ("tiefling", "abissale", vec!["taumaturgia", "spruzzo_velenoso"]), ("tiefling", "ctonio", vec!["taumaturgia", "tocco_gelido"]), ("tiefling", "infernale", vec!["taumaturgia", "dardo_fuoco"]),
        ("aasimar", "alba", vec!["luce", "mano_luce"]), ("aasimar", "vespro", vec!["luce", "fiamma_sacra"]),
    ] {
        let v = p(r, s);
        assert_eq!(v["magie"].as_array().unwrap().len(), l.len(), "{r} {s}");
        assert!(l.iter().all(|m| ha(&v, "magie", m)) && v["incCar"].is_string(), "{r} {s}: {}", v["magie"]);
    }
    for (r, s, t) in [("halfling", "tozzo", "veleno"), ("mezzelfo", "fiume", "freddo"), ("tiefling", "abissale", "veleno"), ("tiefling", "ctonio", "necrotico"), ("tiefling", "infernale", "fuoco"), ("aasimar", "alba", "radioso"), ("aasimar", "vespro", "necrotico"), ("nano", "montagne", "veleno")] {
        assert!(Scheda::leggi(p(r, s).as_object().unwrap().clone()).unwrap().resiste.iter().any(|x| &**x == t), "{r} {s}: {t}");
    }
    for (r, s) in [("elfo", "boschi"), ("goblin", "tetti")] {
        assert_eq!(p(r, s)["vel"], 7, "{r} {s}");
    }
    assert_eq!((p("elfo", "drow")["scuro"].clone(), p("elfo", "alto")["scuro"].clone()), (json!(24), json!(12)));
    assert!(!ha(&p("elfo", "drow"), "tratti", "Scurovisione 18 m."), "una vista sola");
    assert!(ha(&p("mezzorco", "cava"), "comp", "atletica") && ha(&p("elfo", "alto"), "comp", "percezione") && ha(&p("mezzorco", "banchina"), "comp", "intimidire"));
    // Turni di guardia: +1 con l'armatura e senza, anche con l'Armatura magica
    for c in creazione::CLASSI.keys() {
        let (mut a, mut b) = (scelte("nano", "montagne", c), scelte("nano", "colline", c));
        (a["bonus"], b["bonus"]) = (json!({"piu2": "cos", "piu1": "sag"}), json!({"piu2": "cos", "piu1": "sag"}));
        let (a, b) = (creazione::crea(&a).unwrap(), creazione::crea(&b).unwrap());
        assert_eq!(a["ca"].as_i64().unwrap(), b["ca"].as_i64().unwrap() + 1, "{c}");
        // Robustezza nanica: 1 punto ferita per livello, anche crescendo
        for liv in [1, 2, 5] {
            let pf = |p: &Value| match liv {
                1 => p["pfMax"].as_i64().unwrap(),
                2 => { let mut o = schede::recluta(p.as_object().unwrap().clone()); schede::sali(&mut o, None); o["pfMax"].as_i64().unwrap() }
                _ => livello5(p).unwrap()["pfMax"].as_i64().unwrap(),
            };
            assert_eq!(pf(&b), pf(&a) + liv, "{c} livello {liv}");
        }
    }
}

/* ---------- tratti in battaglia ---------- */
/// Fortuna: nessun d20 dell'halfling resta 1 al primo tiro, e la probabilità mostrata è quella vera.
#[test]
fn fortuna() {
    let (io, lui) = (crea("halfling", "piedelesto", "guerriero"), crea("umano", "versatile", "guerriero"));
    for (p, fortunato) in [(&io, true), (&lui, false)] {
        let (mut uno, mut centri, mut attesa) = (0, 0, 0);
        const N: i64 = 6000;
        for seme in 1..=N {
            let mut b = campo(std::slice::from_ref(p), prato(), ("annegato", 5, 4), seme * 7919);
            let n = nemico(&b);
            let w = b.unita[0].scheda.arma_mischia().unwrap();
            attesa = b.anteprima_bersagli(0, regole::anteprima::Mezzo::Arma(w))[0].probabilita.unwrap();
            b.agisci(&az(json!({"t": "attacca", "a": &*b.unita[n].id, "arma": &*w.id}))).unwrap();
            let r = b.ev.iter().find_map(|e| if let Evento::D20 { n, ok: Some(ok), .. } = e { Some((*n, *ok)) } else { None }).unwrap();
            uno += (r.0 == 1) as i32;
            centri += r.1 as i32;
            assert!(fortunato || !dice(&b, "Fortuna"));
        }
        let vera = centri as f64 * 100.0 / N as f64;
        assert!((vera - attesa as f64).abs() < 2.5, "mostra {attesa}%, vale {vera:.1}%");
        if fortunato { assert!(uno < 40, "{uno} volte 1 su {N}") } else { assert!((200..400).contains(&uno), "{uno}") }
    }
    // la somma delle probabilità fa sempre uno
    for v in [-1, 0, 1] {
        for f in [false, true] {
            assert!(((1..=20).map(|n| regole::stirpe::peso(n, v, f)).sum::<f64>() - 1.0).abs() < 1e-9, "{v} {f}");
        }
    }
}
/// L'umano versatile sceglie due abilità in tutto, l'altro una; nessuna si può prendere in più.
#[test]
fn abilita_degli_umani() {
    for classe in creazione::CLASSI.keys() {
        let quante = |r: &str, s: &str| scelte(r, s, classe)["abilita"].as_array().unwrap().len();
        let base = quante("umano", "intraprendente");
        assert_eq!(quante("umano", "versatile"), base + 1, "{classe}");
        let mut s = scelte("umano", "versatile", classe);
        assert!(creazione::controlla(&s).is_empty(), "{classe}");
        let piu = regole::schede::ABILITA.keys().find(|a| !s["abilita"].as_array().unwrap().iter().any(|x| x == *a)).unwrap().clone();
        s["abilita"].as_array_mut().unwrap().push(json!(piu));
        assert!(!creazione::controlla(&s).is_empty(), "{classe}: una di troppo");
        s["sottorazza"] = json!("intraprendente");
        assert_eq!(creazione::completa(&s).unwrap()["abilita"].as_array().unwrap().len(), base, "{classe}: cambiando idea tornano giuste");
    }
}
/// «Ne hai viste tante»: +1 a ogni tiro salvezza, scritto anche nel foglio e nei tiri contro la morte. Le prove di abilità non cambiano.
#[test]
fn viste_tante() {
    let (io, lui) = (crea("umano", "versatile", "guerriero"), crea("umano", "intraprendente", "guerriero"));
    let b = campo(&[io.clone(), lui], prato(), ("annegato", 14, 4), 5);
    let (mio, suo) = (b.foglio(0), b.foglio(1));
    for c in 0..6 {
        let (m, s) = (&mio["caratteristiche"][c], &suo["caratteristiche"][c]);
        assert_eq!(m["ts"].as_i64().unwrap(), s["ts"].as_i64().unwrap() + 1, "{c}");
        assert_eq!(m["mod"], s["mod"]);
        assert!(m["voci"].to_string().contains("stirpe") && !s["voci"].to_string().contains("stirpe"));
    }
    // contro la morte: 9 col dado diventa 10 e basta, 1 resta un disastro
    let mut visti = [false; 2];
    for seme in 0..400 {
        let mut b = campo(&[io.clone(), crea("umano", "intraprendente", "guerriero")], prato(), ("annegato", 14, 4), 5);
        b.rng = Rng { s: seme * 977 + 1 };
        (b.unita[0].pf, b.unita[1].pf) = (0, 20);
        for _ in 0..12 {
            b.agisci(&Azione::di_tipo("fine")).unwrap();
            if b.unita[0].morte.valore().is_some() || b.attivo() == Some(0) {
                break;
            }
        }
        let Some(m) = b.unita[0].morte.valore() else { continue };
        if dice(&b, "tiro contro morte: 9, in tutto 10.") {
            assert_eq!((m.ok, m.no), (1, 0));
            visti[0] = true;
        } else if dice(&b, "tiro contro morte: 1, in tutto 2.") {
            assert_eq!((m.ok, m.no), (0, 2));
            visti[1] = true;
        }
    }
    assert_eq!(visti, [true; 2]);
}
fn ricarica(b: &mut Battaglia, i: usize) {
    b.unita[i].ris.get_or_insert_default().insert("eroica".into(), 1.into());
}
/// Ispirazione eroica nei tiri per colpire: si usa una volta, solo se serve e può bastare, e la probabilità mostrata è quella vera.
#[test]
fn ispirazione_eroica() {
    let io = crea("umano", "intraprendente", "guerriero");
    assert_eq!(io["ris"]["eroica"], 1);
    for (van, spenta) in [(0, false), (1, false), (-1, false), (0, true)] {
        let (mut centri, mut usate, mut attesa) = (0, 0, 0);
        const N: i64 = 4000;
        for seme in 1..=N {
            let mut b = campo(std::slice::from_ref(&io), prato(), ("annegato", 5, 4), seme * 7919);
            let n = nemico(&b);
            b.unita[n].ca = 17; // ne manca abbastanza
            ricarica(&mut b, 0);
            b.unita[n].cond.prono = van > 0;
            b.unita[0].cond.prono = van < 0;
            if spenta {
                b.agisci(&az(json!({"t": "reazione", "id": "ispirazione_eroica"}))).unwrap();
            }
            let w = b.unita[0].scheda.arma_mischia().unwrap();
            attesa = b.anteprima_bersagli(0, regole::anteprima::Mezzo::Arma(w))[0].probabilita.unwrap();
            b.agisci(&az(json!({"t": "attacca", "a": &*b.unita[n].id, "arma": &*w.id}))).unwrap();
            let ok = b.ev.iter().find_map(|e| if let Evento::D20 { ok: Some(ok), .. } = e { Some(*ok) } else { None }).unwrap();
            let usata = b.unita[0].ris("eroica") == 0;
            assert_eq!(usata, dice(&b, "e ritira: Ispirazione eroica. Ora fa"));
            assert!(!(usata && spenta), "spenta non parte");
            assert!(ok || usata || spenta || van < 0, "un fallimento la usa");
            centri += ok as i32;
            usate += usata as i32;
        }
        let vera = centri as f64 * 100.0 / N as f64;
        assert!((vera - attesa as f64).abs() < 3.0, "{van} {spenta}: mostra {attesa}%, vale {vera:.1}%");
        println!("vantaggio {van}, spenta {spenta}: {attesa}% mostrata, {vera:.1}% vera, usata {usate} volte su {N}");
    }
    assert!(!regole::stirpe::ritira_fallito(&mut Rng { s: 1 }, &mut regole::Rng { s: 5 }.d20(0), 21), "se neanche un 20 basta non si spreca");
}
/// Nei tiri salvezza, nelle prove e contro la morte.
#[test]
fn ispirazione_eroica_negli_altri_tiri() {
    let (mago, io) = (crea("elfo", "alto", "mago"), crea("umano", "intraprendente", "guerriero"));
    let m = regole::schede::magia("mani_brucianti").unwrap();
    let (mut salvi, mut usate, mut attesa) = (0, 0, 0);
    const N: i64 = 3000;
    for seme in 1..=N {
        let mut b = campo(&[mago.clone(), io.clone()], prato(), ("annegato", 14, 4), seme * 7919);
        sposta(&mut b, 1, 5, 4);
        ricarica(&mut b, 1);
        attesa = b.anteprima_area(0, m, regole::p(5, 4), None).presi.iter().find(|p| json!(p)["id"] == "e1").unwrap().probabilita.unwrap();
        b.agisci(&az(json!({"t": "magia", "id": "mani_brucianti", "x": 5, "y": 4}))).unwrap();
        salvi += b.ev.iter().find_map(|e| if let Evento::D20 { id, ok: Some(ok), .. } = e { (&**id == "e1").then_some(*ok) } else { None }).unwrap() as i32;
        usate += (b.unita[1].ris("eroica") == 0) as i32;
    }
    let falliti = 100.0 - salvi as f64 * 100.0 / N as f64;
    assert!((falliti - attesa as f64).abs() < 3.0, "mostra {attesa}%, vale {falliti:.1}%");
    assert!(usate > N as i32 / 5);
    // nascondersi non è di tutti: una spinta basta come prova
    let (mut spinte, mut morte) = (0, 0);
    for seme in 1..=300 {
        let mut b = campo(std::slice::from_ref(&io), prato(), ("annegato", 5, 4), seme * 7919);
        ricarica(&mut b, 0);
        let n = b.unita[nemico(&b)].id.clone();
        b.agisci(&az(json!({"t": "spingi", "a": &*n}))).unwrap();
        if let Some(Evento::D20 { ok, .. }) = b.ev.iter().find(|e| matches!(e, Evento::D20 { .. })) {
            let usata = b.unita[0].ris("eroica") == 0;
            assert!(*ok == Some(true) || usata || b.log.iter().any(|r| r.contains("contro")), "{:?}", b.log);
            spinte += usata as i32;
        }
        let mut b = campo(&[io.clone(), io.clone()], prato(), ("annegato", 14, 8), seme * 7919);
        ricarica(&mut b, 1);
        b.unita[1].pf = 0;
        b.agisci(&Azione::di_tipo("fine")).unwrap();
        if b.unita[1].ris("eroica") == 0 {
            morte += 1;
        }
    }
    assert!(spinte > 0 && morte > 0, "spinte {spinte}, morte {morte}");
}
/// Nelle prove della storia: la probabilità mostrata è quella vera, l'uso si consuma e l'evento dice che cosa si è ritirato.
#[test]
fn ispirazione_eroica_nella_storia() {
    let s = storia();
    let (mut viste, mut riuscite, mut attese, mut usate) = (0, 0, 0.0, 0);
    let c = scelte("umano", "intraprendente", "ladro");
    for seme in 0..1500 {
        let mut p = Partita::nuova(&s, &Avvio { protagonista: "pizzik", senza_ritorno: false, seme: json!(seme), id: "x", proprio: Some(&c) }).unwrap();
        for _ in 0..6 {
            let v = p.vista(&s).unwrap();
            let Some(l) = v["opzioni"].as_array().filter(|l| !l.is_empty()) else { break };
            let i = l.iter().position(|o| o["prova"].is_object()).unwrap_or(0);
            let prova = l[i]["prova"].clone();
            let chi = p.st.gruppo.iter().find(|g| g["id"] == prova["chi"]).map(|g| g["ris"]["eroica"].as_i64().unwrap_or(0));
            if p.mossa(&s, &json!({"t": "scegli", "i": l[i]["i"].as_u64().unwrap_or(i as u64)})).is_err() {
                break;
            }
            let ev = serde_json::to_value(&p).unwrap()["eventi"].clone();
            if let (Some(e), Some(1)) = (ev.as_array().unwrap().iter().find(|e| e["t"] == "prova"), chi) {
                viste += 1;
                attese += prova["probabilita"].as_f64().unwrap();
                riuscite += (e["successo"] == true) as i32;
                let ora = p.st.gruppo.iter().find(|g| g["id"] == prova["chi"]).unwrap()["ris"]["eroica"].clone();
                assert_eq!(ora == 0, e["eroica"].is_number(), "{e}");
                if e["eroica"].is_number() {
                    usate += 1;
                    assert!(e["eroica"].as_i64().unwrap() + e["bonus"].as_i64().unwrap() < e["cd"].as_i64().unwrap());
                    let dadi = e["guida"].as_i64().unwrap_or(0) + e["ispirazione"].as_i64().unwrap_or(0);
                    assert_eq!(e["tot"].as_i64().unwrap(), e["n"].as_i64().unwrap() + e["bonus"].as_i64().unwrap() + dadi);
                }
                break;
            }
        }
    }
    let (vera, attesa) = (riuscite as f64 * 100.0 / viste as f64, attese / viste as f64);
    println!("{viste} prove, {usate} ritirate: mostra {attesa:.1}%, vale {vera:.1}%");
    assert!(viste > 500 && usate > 50 && (vera - attesa).abs() < 4.0, "{viste} {usate} {vera:.1} {attesa:.1}");
}
/// Un umano creato prima resta senza sottorazza, coi numeri e i poteri che aveva.
#[test]
fn umani_di_prima() {
    let mut v = crea("umano", "intraprendente", "guerriero");
    let o = v.as_object_mut().unwrap();
    o.remove("sottorazza");
    o["ris"].as_object_mut().unwrap().remove("eroica");
    o.insert("tratti".into(), json!(["Versatile: un’abilità in più."]));
    let g = poteri::gruppi(o);
    let r = g.as_array().unwrap().iter().find(|g| g["gruppo"] == "razza").unwrap();
    assert_eq!((&r["nome"], &r["poteri"][0]["nome"], &r["poteri"][0]["testo"]), (&json!("Umana"), &json!("Versatile"), &json!("Un’abilità in più.")));
    assert_eq!(r["poteri"].as_array().unwrap().len(), 1);
    let b = campo(&[v], prato(), ("annegato", 5, 4), 3);
    assert!(!b.interruttori(0).contains(&"ispirazione_eroica"));
}
/// Anche nelle prove della storia: la probabilità mostrata sale, e gli 1 si ritirano.
#[test]
fn fortuna_nella_storia() {
    let s = storia();
    let mut visti = 0;
    for seme in 0..400 {
        let c = scelte("halfling", "tozzo", "ladro");
        let mut p = Partita::nuova(&s, &Avvio { protagonista: "pizzik", senza_ritorno: false, seme: json!(seme), id: "x", proprio: Some(&c) }).unwrap();
        for _ in 0..6 {
            let v = p.vista(&s).unwrap();
            let Some(l) = v["opzioni"].as_array().filter(|l| !l.is_empty()) else { break };
            let i = l.iter().position(|o| o["prova"].is_object()).unwrap_or(0);
            if p.mossa(&s, &json!({"t": "scegli", "i": l[i]["i"].as_u64().unwrap_or(i as u64)})).is_err() {
                break;
            }
            let ev = serde_json::to_value(&p).unwrap()["eventi"].clone();
            visti += ev.as_array().unwrap().iter().filter(|e| e["t"] == "prova" && e["fortuna"] == true).count();
        }
    }
    assert!(visti > 0, "in 400 partite un 1 capita");
}
#[test]
fn passare_attraverso() {
    // un corridoio con il nemico in mezzo
    let muro = |r: usize| if r == 4 { ".".repeat(16) } else { "#".repeat(16) };
    let corridoio: Vec<String> = (0..9).map(muro).collect();
    let oltre = |p: &Value, chi: &str| {
        let def = Definizione::leggi(&json!({"id": "p", "celle": corridoio, "gruppo": [[4, 4]], "nemici": [{"tipo": chi, "n": 1, "x": 5, "y": 4}]})).unwrap();
        let mut b = Battaglia::nuova(&def, std::slice::from_ref(p), Rng { s: 3 }, &Opzioni { pozioni: 0, auto: None }).unwrap();
        while b.attivo() != Some(0) {
            b.agisci(&Azione::di_tipo("fine")).unwrap();
        }
        b.unita[0].pf = 500; // gli attacchi di opportunità non c'entrano
        let ok = b.agisci(&az(json!({"t": "muovi", "x": 6, "y": 4}))).is_ok();
        (ok, b)
    };
    for (r, s, passa) in [("halfling", "piedelesto", true), ("halfling", "tozzo", true), ("goblin", "vicoli", true), ("goblin", "tetti", false), ("gnomo", "rocce", false), ("umano", "versatile", false)] {
        assert_eq!(oltre(&crea(r, s, "guerriero"), "annegato").0, passa, "{r} {s}");
    }
    // Passo sotto: il prossimo attacco dello stesso turno ha vantaggio, una volta per riposo
    let (_, mut b) = oltre(&crea("goblin", "vicoli", "guerriero"), "annegato");
    let n = nemico(&b);
    assert!(dice(&b, "passa sotto") && b.vantaggio(0, n, false, false).s.contains(&"passo sotto") && b.unita[0].ris("sotto") == 0);
    let b2 = Battaglia::leggi(serde_json::to_value(&b).unwrap()).unwrap();
    assert!(b2.vantaggio(0, n, false, false).s.contains(&"passo sotto"), "resta nel salvataggio");
    let w = b.unita[0].scheda.arma_mischia().unwrap().id.clone();
    b.agisci(&az(json!({"t": "attacca", "a": &*b.unita[n].id, "arma": &*w}))).unwrap();
    assert!(!b.vantaggio(0, n, false, false).s.contains(&"passo sotto"), "vale per un attacco solo");
    let (_, b) = oltre(&crea("halfling", "tozzo", "guerriero"), "annegato");
    assert!(!dice(&b, "passa sotto"), "l’halfling passa e basta");
}
#[test]
fn nascondersi_dietro_un_compagno() {
    let grande = crea("umano", "versatile", "guerriero");
    let prova = |sotto: &str, accanto: bool| {
        let mut b = campo(&[crea("halfling", sotto, "ladro"), grande.clone()], prato(), ("annegato", 9, 4), 5);
        if !accanto {
            sposta(&mut b, 1, 1, 8);
        }
        b.agisci(&Azione::di_tipo("nascondi"))
    };
    assert!(prova("piedelesto", true).is_ok());
    assert!(prova("piedelesto", false).is_err() && prova("tozzo", true).is_err());
}
#[test]
fn veleno() {
    // vantaggio ai tiri salvezza: si vede nella probabilità mostrata a chi lancia
    let m = regole::schede::magia("spruzzo_velenoso").unwrap();
    let fallisce = |p: &Value| {
        let mut b = campo(&[crea("tiefling", "abissale", "mago"), p.clone()], prato(), ("annegato", 9, 4), 5);
        // il compagno passa dall'altra parte solo per misurare
        b = ritocca(&b, 1, |u| u["lato"] = json!("n"));
        sposta(&mut b, 1, 5, 4);
        b.anteprima_bersagli(0, regole::anteprima::Mezzo::Magia(m)).into_iter().find(|x| &*x.id == "e1").unwrap().probabilita.unwrap()
    };
    let bonus = |mut s: Value| { s["bonus"] = json!({"piu2": "for", "piu1": "des"}); creazione::crea(&s).unwrap() };
    let (tozzo, piede, nano) = (fallisce(&bonus(scelte("halfling", "tozzo", "mago"))), fallisce(&bonus(scelte("halfling", "piedelesto", "mago"))), fallisce(&bonus(scelte("nano", "montagne", "mago"))));
    assert!(tozzo < piede && nano < piede + 5, "{tozzo} {piede} {nano}");
}
#[test]
fn passo_da_guado_e_salto() {
    let acqua: Vec<String> = vec!["~".repeat(16); 9];
    let costo = |s: &str| {
        let mut b = campo(&[crea("mezzelfo", s, "guerriero")], acqua.clone(), ("annegato", 14, 4), 5);
        let prima = passo(&b.unita[0]);
        b.agisci(&az(json!({"t": "muovi", "x": 6, "y": 4}))).unwrap();
        prima - passo(&b.unita[0])
    };
    assert_eq!((costo("fiume"), costo("citta")), (2, 4));
    let lungo = |s: &str| { let b = campo(&[crea("goblin", s, "ladro")], prato(), ("annegato", 14, 4), 5); let a = b.anteprima_salto(0); (a.adesso, a.rincorsa) };
    let (t, v) = (lungo("tetti"), lungo("vicoli"));
    assert_eq!(t, (v.0 + 1, v.1 + 1));
}
#[test]
fn iniziativa() {
    let media = |s: &str| (1..=800).map(|k| {
        let mut p = crea("mezzelfo", s, "guerriero");
        p["id"] = json!("e0");
        let def = Definizione::leggi(&json!({"id": "p", "celle": prato(), "gruppo": [[4, 4]], "nemici": [{"tipo": "annegato", "n": 1, "x": 9, "y": 4}]})).unwrap();
        Battaglia::nuova(&def, &[p], Rng { s: k * 977 }, &Opzioni { pozioni: 0, auto: None }).unwrap().unita[0].ini.unwrap()
    }).sum::<i32>();
    assert_eq!(media("citta") - media("fiume"), 3 * 800);
}
#[test]
fn mezzorco() {
    // Attacchi selvaggi: nei critici un dado in più. Un bersaglio che dorme si colpisce sempre in modo critico.
    for (s, si) in [("cava", true), ("banchina", false)] {
        let mut critici = 0;
        for seme in 1..=400 {
            let mut b = campo(&[crea("mezzorco", s, "guerriero")], prato(), ("annegato", 5, 4), seme * 31);
            let n = nemico(&b);
            let w = b.unita[0].scheda.arma_mischia().unwrap().id.clone();
            b.agisci(&az(json!({"t": "attacca", "a": &*b.unita[n].id, "arma": &*w}))).unwrap();
            if dice(&b, "Colpo critico") {
                critici += 1;
                assert_eq!(dice(&b, "attacchi selvaggi"), si, "{s}");
            }
        }
        assert!(critici > 5);
    }
    // Resistenza implacabile: una volta, e non contro un colpo che ucciderebbe subito
    for s in ["cava", "banchina"] {
        let p = crea("mezzorco", s, "guerriero");
        let mut giu = 0;
        for seme in 1..=300 {
            let mut b = ritocca(&campo(std::slice::from_ref(&p), prato(), ("annegato", 5, 4), seme * 53), 0, |u| u["pf"] = json!(1));
            b.agisci(&Azione::di_tipo("fine")).unwrap();
            for _ in 0..8 {
                if b.unita[0].ris("implacabile") == 0 || b.esito.is_some() {
                    break;
                }
                let a = if b.attivo() == Some(0) { Azione::di_tipo("fine") } else { b.decidi() };
                b.agisci(&a).unwrap();
            }
            if dice(&b, "Resistenza implacabile") {
                giu += 1;
                assert_eq!((b.unita[0].pf, b.unita[0].ris("implacabile")), (1, 0));
            }
        }
        assert!(giu > 50, "{s}: {giu}");
    }
    // Scarica di adrenalina: scatto con l'azione bonus, due volte, e i punti ferita temporanei
    let mut b = campo(&[crea("mezzorco", "banchina", "guerriero")], prato(), ("annegato", 14, 4), 5);
    let prima = passo(&b.unita[0]);
    b.agisci(&Azione::di_tipo("scatto")).unwrap();
    let u = &b.unita[0];
    let a = u.az.as_ref().unwrap();
    assert_eq!((a.azione, a.bonus, a.mov, u.temp, u.ris("adrenalina")), (1, 0, prima * 2, Some(2), 1));
    b.agisci(&Azione::di_tipo("scatto")).unwrap();
    assert_eq!((b.unita[0].az.as_ref().unwrap().azione, b.unita[0].ris("adrenalina")), (0, 1), "senza azione bonus costa l’azione");
}
#[test]
fn fuga_agile_e_retaggio_fatato() {
    for s in ["vicoli", "tetti"] {
        let mut b = campo(&[crea("goblin", s, "guerriero")], prato(), ("annegato", 5, 4), 5);
        b.agisci(&Azione::di_tipo("disimpegno")).unwrap();
        assert_eq!((b.unita[0].az.as_ref().unwrap().azione, b.unita[0].az.as_ref().unwrap().bonus), (1, 0));
    }
    for (r, s) in tutte() {
        let v = Scheda::leggi(crea(r, s, "mago").as_object().unwrap().clone()).unwrap();
        assert_eq!((v.insonne, v.astuzia, v.nano), (["elfo", "mezzelfo"].contains(&r), r == "gnomo", r == "nano" || s == "tozzo"), "{r} {s}");
        assert_eq!(v.taglia, if ["halfling", "gnomo", "goblin"].contains(&r) { 1 } else { 2 });
    }
}
#[test]
fn mano_di_luce() {
    let io = crea("aasimar", "alba", "guerriero");
    let mut b = campo(&[io.clone(), crea("umano", "versatile", "guerriero")], prato(), ("annegato", 14, 4), 5);
    b.unita[1].pf = 1;
    let mano = az(json!({"t": "magia", "id": "mano_luce", "a": "e1"}));
    b.agisci(&mano).unwrap();
    let n = b.unita[1].pf - 1;
    assert!((2..=9).contains(&n), "1d8 + 1: {n}");
    assert_eq!((b.unita[0].ris("mano_luce"), b.unita[0].az.as_ref().unwrap().azione), (0, 0));
    b.agisci(&Azione::di_tipo("fine")).unwrap();
    while b.attivo() != Some(0) {
        b.agisci(&Azione::di_tipo("fine")).unwrap();
    }
    assert_eq!(b.agisci(&mano).unwrap_err(), "Già usata: serve un riposo lungo.");
    // e dalla scheda, fuori dagli scontri
    let s = storia();
    let mut c = scelte("aasimar", "alba", "guerriero");
    c["divinita"] = json!("sole");
    c["inizio"] = json!("sera"); // questa storia di prova ha solo gli inizi di prima
    let mut p = Partita::nuova(&s, &Avvio { protagonista: c["inizio"].as_str().unwrap(), senza_ritorno: false, seme: json!(4), id: "x", proprio: Some(&c) }).unwrap();
    let lancia = json!({"t": "magia", "id": "mano_luce", "a": "sera"});
    let io = p.st.gruppo[0]["id"].clone();
    let lancia = { let mut l = lancia; l["a"] = io.clone(); l["di"] = io; l };
    p.st.gruppo[0]["pf"] = json!(1);
    p.mossa(&s, &lancia).unwrap();
    assert!((3..=10).contains(&p.st.gruppo[0]["pf"].as_i64().unwrap()) && p.st.gruppo[0]["ris"]["mano_luce"] == 0);
    assert_eq!(p.mossa(&s, &lancia).unwrap_err(), "Per lanciarlo ancora serve un riposo lungo.");
    schede::riposa(&mut p.st.gruppo[0], false, &mut |_| 1);
    assert_eq!(p.st.gruppo[0]["ris"]["mano_luce"], 0);
    schede::riposa(&mut p.st.gruppo[0], true, &mut |_| 1);
    assert_eq!(p.st.gruppo[0]["ris"]["mano_luce"], 1);
}
#[test]
fn amici_piccoli() {
    let s = storia();
    // chi non ha slot lo lancia due volte; chi ne ha, dopo le due, li spende
    for (classe, slot) in [("guerriero", 0), ("mago", 2)] {
        let mut c = scelte("gnomo", "foreste", classe);
        c["divinita"] = json!("sole");
        c["inizio"] = json!(if classe == "mago" { "fenwald" } else { "sera" });
        let mut p = Partita::nuova(&s, &Avvio { protagonista: c["inizio"].as_str().unwrap(), senza_ritorno: false, seme: json!(4), id: "x", proprio: Some(&c) }).unwrap();
        let m = json!({"t": "magia", "id": "parlare_animali", "di": p.st.gruppo[0]["id"]});
        for resta in [1, 0] {
            p.mossa(&s, &m).unwrap();
            assert_eq!(p.st.gruppo[0]["ris"]["animali"], resta, "{classe}");
            p.mossa(&s, &json!({"t": "smetti", "id": "parlare_animali"})).unwrap();
        }
        let r = p.mossa(&s, &m);
        if slot > 0 {
            r.unwrap();
            assert_eq!(p.st.gruppo[0]["slot"]["1"], slot - 1);
        } else {
            assert_eq!(r.unwrap_err(), "Per lanciarlo ancora serve un riposo lungo.");
        }
        schede::riposa(&mut p.st.gruppo[0], true, &mut |_| 1);
        assert_eq!(p.st.gruppo[0]["ris"]["animali"], 2);
    }
}
#[test]
fn il_riposo_breve_ridà_ciò_che_dice() {
    for (r, s, k, breve) in [("mezzorco", "banchina", "adrenalina", true), ("goblin", "vicoli", "sotto", true), ("mezzorco", "cava", "implacabile", false), ("gnomo", "foreste", "animali", false), ("umano", "intraprendente", "eroica", false)] {
        let mut p = schede::recluta(crea(r, s, "guerriero").as_object().unwrap().clone());
        let pieno = p["ris"][k].clone();
        p["ris"][k] = json!(0);
        schede::riposa(&mut p, false, &mut |_| 1);
        assert_eq!(p["ris"][k] == pieno, breve, "{k}");
        schede::riposa(&mut p, true, &mut |_| 1);
        assert_eq!(p["ris"][k], pieno, "{k}");
    }
}

/* ---------- chi c'era già ---------- */
/// Le schede di prima prendono il nome della sottorazza, la divinità se sono di chierici o paladini, e nient'altro.
#[test]
fn salvataggi_di_prima() {
    let vecchie: Value = serde_json::from_str(include_str!("propri.json")).unwrap();
    let s = storia();
    let base = serde_json::to_value(Partita::nuova(&s, &Avvio { protagonista: "sera", senza_ritorno: false, seme: json!(4), id: "x", proprio: None }).unwrap()).unwrap();
    let mut visti = BTreeSet::new();
    for (dove, v) in vecchie.as_object().unwrap() {
        let mut st = base.clone();
        let mut mia = v.clone();
        mia["id"] = json!("sera");
        mia["pieno"] = json!({"slot": v["slot"], "ris": v["ris"]});
        st["gruppo"][0] = mia.clone();
        let p = Partita::leggi(st).unwrap_or_else(|e| panic!("{dove}: {e}"));
        let mut ora = Value::from(p.st.gruppo[0].clone());
        let sotto = ora.as_object_mut().unwrap().remove("sottorazza");
        let fedele = ["chierico", "paladino"].contains(&v["chiavi"]["classe"].as_str().unwrap());
        assert_eq!(ora.as_object_mut().unwrap().remove("divinita"), fedele.then(|| json!("sole")), "{dove}");
        assert_eq!(ora, mia, "{dove}: cambia qualcosa oltre al nome");
        let r = v["chiavi"]["razza"].as_str().unwrap();
        assert_eq!(sotto.is_some(), !["umano", "dragonide"].contains(&r), "{dove}");
        if let Some(x) = &sotto {
            assert!(SOTTORAZZE[r].get(x.as_str().unwrap()).is_some(), "{r} {x}");
        }
        // i poteri che si leggevano prima ci sono ancora tutti
        let mut o = v.as_object().unwrap().clone();
        let nomi = |o: &regole::schede::Oggetto| poteri::gruppi(o).as_array().unwrap().iter().flat_map(|g| g["poteri"].as_array().unwrap().iter().map(|p| p["nome"].to_string()).collect::<Vec<_>>()).collect::<Vec<_>>();
        let prima = nomi(&o);
        o.insert("sottorazza".into(), sotto.unwrap_or(Value::Null));
        assert_eq!(nomi(&o), prima);
        assert_eq!(Scheda::leggi(o.clone()).unwrap().stirpe, Default::default());
        assert_eq!(schede::crescita(&o), schede::crescita(v.as_object().unwrap()));
        visti.insert(r.to_string());
    }
    println!("{} schede di prima, {} razze", vecchie.as_object().unwrap().len(), visti.len());
    // chi ha una storia scritta non cambia
    for id in ["sera", "fenwald", "pizzik", "kaelos", "hilde", "renzo"] {
        let p = regole::schede::personaggio(id).unwrap();
        let v = Scheda::leggi(p.as_object().unwrap().clone()).unwrap();
        assert!(p.get("sottorazza").is_none() && v.stirpe == Default::default(), "{id}");
        assert_eq!(poteri::gruppi(p.as_object().unwrap()).as_array().unwrap().iter().find(|g| g["gruppo"] == "razza").unwrap()["nome"], p["razza"]);
    }
}
