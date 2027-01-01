//! Incantesimi lanciati nella storia, e la creazione del personaggio. Le pagine sono quelle della SRD 5.1 italiana.
use regole::schede::{Chi, Genere, CAR, MAGIE};
use serde_json::{json, Value};
use storia::{creazione, Avvio, Partita, Storia};

/// Quattro scene in due luoghi, due riposi e una prova.
fn storia() -> Storia {
    let nodo = |luogo: &str, piu: Value| {
        let mut n = json!({"luogo": luogo, "blocchi": [{"testo": "Qui."}]});
        n.as_object_mut().unwrap().extend(piu.as_object().unwrap().clone());
        n
    };
    let vai = |a: &str| json!({"testo": a, "a": a});
    let v = json!({
        "versione": "prova", "inizio": {"sera": "a", "fenwald": "a", "pizzik": "a", "campana": "a", "rete": "a", "corsia": "a", "miniera": "a", "tetti": "a", "carico": "a", "commilitone": "a", "fede_buona": "a", "fede_neutra": "a", "fede_malvagia": "a"}, "variabili": {},
        "nodi": {
            "a": nodo("piazza", json!({"opzioni": [vai("b"), vai("c"), vai("breve"), vai("lungo"),
                {"testo": "con la luce", "a": "b", "se": {"op": "?", "n": "attiva.luce"}},
                {"testo": "prova", "a": "b", "no": "c", "prova": {"abilita": "storia", "cd": 15}}]})),
            "b": nodo("piazza", json!({"opzioni": [vai("a")]})),
            "c": nodo("cantina", json!({"opzioni": [vai("a")]})),
            "breve": nodo("cantina", json!({"effetti": [{"t": "riposo", "tipo": "breve"}], "opzioni": [vai("a")]})),
            "lungo": nodo("cantina", json!({"effetti": [{"t": "riposo", "tipo": "lungo"}], "opzioni": [vai("a")]})),
        }
    });
    Storia::leggi(&v.to_string()).unwrap()
}
fn scelte(classe: &str) -> Value {
    let mut s = creazione::proposta(classe).unwrap();
    s["nome"] = json!("Prova");
    s
}
/// Una partita con quel personaggio; `magie` sostituisce quelle che conosce.
fn partita(classe: &str, magie: Option<&[&str]>, seme: i64) -> Partita {
    let s = scelte(classe);
    let p = Partita::nuova(&storia(), &Avvio { protagonista: s["inizio"].as_str().unwrap(), senza_ritorno: false, seme: json!(seme), id: "x", proprio: Some(&s) }).unwrap();
    let mut v = serde_json::to_value(&p).unwrap();
    if let Some(m) = magie {
        v["gruppo"][0]["magie"] = json!(m);
    }
    v["gruppo"][0]["slot"] = json!({"1": 9});
    Partita::leggi(v).unwrap()
}
fn attiva(p: &Partita, id: &str) -> bool {
    p.st.incantesimi.iter().any(|a| &*a.m.id == id)
}
fn vai(p: &mut Partita, i: usize) {
    p.mossa(&storia(), &json!({"t": "scegli", "i": i})).unwrap();
}

/// Ogni incantesimo «fuori» si lancia, resta attivo quanto deve, e finisce con la scena, il luogo o il riposo giusto.
#[test]
fn si_lanciano_tutti_nella_storia() {
    let mut quanti = 0;
    for m in MAGIE.iter().filter(|m| m.liv <= 1) {
        let mut p = partita("mago", Some(&[&*m.id]), 3);
        let io = p.st.protagonista.clone();
        if matches!(m.genere, Genere::Cura) {
            p.st.gruppo[0].insert("pf".into(), json!(1));
        }
        let mut mossa = json!({"t": "magia", "id": &*m.id});
        if m.chi == Some(Chi::Amici) {
            assert!(!m.fuori || p.mossa(&storia(), &mossa).unwrap_err() == "Scegli un compagno.");
            mossa["a"] = json!(io);
        }
        let r = p.mossa(&storia(), &mossa);
        if !m.fuori {
            assert_eq!(r.unwrap_err(), "Serve solo negli scontri.", "{}", m.id);
            continue;
        }
        r.unwrap_or_else(|e| panic!("{}: {e}", m.id));
        quanti += 1;
        assert_eq!(p.st.gruppo[0]["slot"]["1"], json!(9 - m.liv), "{}", m.id);
        let subito = matches!(m.genere, Genere::Cura | Genere::Temporanei | Genere::Bacche);
        assert_eq!(attiva(&p, &m.id), !subito, "{}", m.id);
        if subito {
            continue;
        }
        // un salvataggio non perde niente
        p = Partita::leggi(serde_json::to_value(&p).unwrap()).unwrap();
        // b: stesso luogo, altra scena
        vai(&mut p, 0);
        assert_eq!(attiva(&p, &m.id), m.durata > 10, "{} fino alla fine della scena", m.id);
        vai(&mut p, 0);
        vai(&mut p, 1);
        assert_eq!(attiva(&p, &m.id), m.durata > 100, "{} fino al luogo dopo", m.id);
        vai(&mut p, 0);
        vai(&mut p, 2);
        assert_eq!(attiva(&p, &m.id), m.durata > 600, "{} fino al riposo breve", m.id);
        vai(&mut p, 0);
        vai(&mut p, 3);
        assert_eq!(attiva(&p, &m.id), m.durata > 14_400, "{} fino al riposo lungo", m.id);
    }
    println!("{quanti} incantesimi lanciati nella storia");
}
/// La storia legge `attiva.luce`; una concentrazione alla volta (p. 116).
#[test]
fn condizioni_e_concentrazione() {
    let s = storia();
    let mut p = partita("mago", Some(&["luce", "individuazione_magico", "immagine_silenziosa"]), 1);
    let opzioni = |p: &Partita| p.vista(&s).unwrap()["opzioni"].as_array().unwrap().len();
    assert_eq!(opzioni(&p), 5);
    let io = p.st.protagonista.clone();
    p.mossa(&s, &json!({"t": "magia", "id": "luce", "a": io})).unwrap();
    assert_eq!(opzioni(&p), 6);
    assert_eq!(p.mossa(&s, &json!({"t": "magia", "id": "luce", "a": io})).unwrap_err(), "È già attivo.");
    p.mossa(&s, &json!({"t": "magia", "id": "individuazione_magico"})).unwrap();
    p.mossa(&s, &json!({"t": "magia", "id": "immagine_silenziosa"})).unwrap();
    assert!(!attiva(&p, "individuazione_magico") && attiva(&p, "immagine_silenziosa") && attiva(&p, "luce"));
    p.mossa(&s, &json!({"t": "smetti", "id": "immagine_silenziosa"})).unwrap();
    assert!(!attiva(&p, "immagine_silenziosa"));
}
/// Rituali p. 116: senza slot. Gli altri no.
#[test]
fn rituali() {
    let s = storia();
    let mut p = partita("mago", Some(&["identificare", "immagine_silenziosa"]), 1);
    p.st.gruppo[0].insert("slot".into(), json!({"1": 0}));
    assert_eq!(p.mossa(&s, &json!({"t": "magia", "id": "identificare"})).unwrap_err(), "Non hai più slot.");
    assert_eq!(p.vista(&s).unwrap()["magie"]["pronte"][0], json!({"id": "identificare", "di": "fenwald", "su": null, "chiusa": "Non hai più slot.", "rituale": true}));
    p.mossa(&s, &json!({"t": "magia", "id": "identificare", "rituale": true})).unwrap();
    assert!(attiva(&p, "identificare"));
    assert_eq!(p.mossa(&s, &json!({"t": "magia", "id": "immagine_silenziosa", "rituale": true})).unwrap_err(), "Non può lanciarlo come rituale.");
}
/// Bacche p. 135: 1 punto ferita l'una, spariscono col riposo lungo. Vita falsata p. 221: finisce col riposo.
#[test]
fn bacche_e_punti_temporanei() {
    let s = storia();
    let mut p = partita("mago", Some(&["bacche_benefiche", "vita_falsata"]), 1);
    p.mossa(&s, &json!({"t": "magia", "id": "bacche_benefiche"})).unwrap();
    assert_eq!(p.mossa(&s, &json!({"t": "bacca"})).unwrap_err(), "Non ha ferite.");
    p.st.gruppo[0].insert("pf".into(), json!(2));
    p.mossa(&s, &json!({"t": "bacca"})).unwrap();
    assert_eq!((p.st.bacche, &p.st.gruppo[0]["pf"]), (9, &json!(3)));
    p.mossa(&s, &json!({"t": "magia", "id": "vita_falsata"})).unwrap();
    assert!(p.st.gruppo[0]["temp"].as_i64().unwrap() >= 5);
    vai(&mut p, 3);
    assert!(p.st.bacche == 0 && !p.st.gruppo[0].contains_key("temp"));
}
/// Guida p. 166 nelle prove: un d4 a chi manca poco. Conta anche nella probabilità mostrata.
#[test]
fn guida_nelle_prove() {
    let s = storia();
    let probabilita = |p: &Partita| p.vista(&s).unwrap()["opzioni"].as_array().unwrap().last().unwrap()["prova"]["probabilita"].as_i64().unwrap();
    let (senza, con) = (partita("mago", Some(&["luce"]), 1), partita("mago", Some(&["guida"]), 1));
    assert_eq!(probabilita(&con) - probabilita(&senza), 13, "2,5 punti su 20");
    let (mut riuscite, mut dadi) = (0, 0);
    for seme in 0..200 {
        let mut p = partita("mago", Some(&["guida"]), seme);
        vai(&mut p, 5);
        let e = p.st.eventi.iter().find(|e| e["t"] == "prova").unwrap();
        if let Some(d) = e["guida"].as_i64() {
            dadi += 1;
            riuscite += (e["successo"] == true) as i32;
            assert_eq!(e["tot"].as_i64().unwrap(), e["n"].as_i64().unwrap() + e["bonus"].as_i64().unwrap() + d);
            assert_eq!(e["successo"] == true, e["tot"].as_i64().unwrap() >= 15);
        }
    }
    assert!(dadi > 20 && riuscite > 0 && riuscite < dadi);
}
/// Ciò che dura arriva in battaglia: l'armatura magica, la luce, i punti temporanei.
#[test]
fn dalla_storia_alla_battaglia() {
    let v: Value = json!({
        "versione": "prova", "inizio": {"sera": "a", "fenwald": "a", "pizzik": "a", "campana": "a", "rete": "a", "corsia": "a", "miniera": "a", "tetti": "a", "carico": "a", "commilitone": "a", "fede_buona": "a", "fede_neutra": "a", "fede_malvagia": "a"}, "variabili": {},
        "nodi": {"a": {"luogo": "x", "blocchi": [{"testo": "Qui."}], "speciale": {"t": "battaglia", "id": "cisterna", "esiti": {"uscita": "b", "persa": "b", "conca": "b", "vinta": "b"}}}, "b": {"luogo": "x", "blocchi": [{"testo": "Fine."}]}}
    });
    let s = Storia::leggi(&v.to_string()).unwrap();
    let scelte = scelte("mago");
    let p = Partita::nuova(&s, &Avvio { protagonista: "fenwald", senza_ritorno: false, seme: json!(1), id: "x", proprio: Some(&scelte) }).unwrap();
    let mut v = serde_json::to_value(&p).unwrap();
    v["gruppo"][0]["slot"] = json!({"1": 9});
    v["gruppo"][0]["magie"] = json!(["armatura_magica", "luce", "vita_falsata", "bacche_benefiche", "scudo"]);
    let mut p = Partita::leggi(v).unwrap();
    for m in ["armatura_magica", "luce", "vita_falsata", "bacche_benefiche"] {
        p.mossa(&s, &json!({"t": "magia", "id": m, "a": "fenwald"})).unwrap();
    }
    p.mossa(&s, &json!({"t": "continua"})).unwrap();
    let b = p.battaglia.as_ref().unwrap();
    let io = &b.unita[0];
    assert_eq!(io.ca, 13 + io.scheda.modif(1));
    assert!(io.cond.armata && io.temp.is_some() && b.ha_effetto(0, "luce") && b.bacche == 10 && b.luce(io.pos) == 2);
    // e torna nella storia
    p.battaglia.as_mut().unwrap().esito = Some("uscita".into());
    p.mossa(&s, &json!({"t": "chiudi_battaglia"})).unwrap();
    let resta = (attiva(&p, "luce"), attiva(&p, "armatura_magica"), p.st.bacche, p.st.gruppo[0].contains_key("temp"));
    assert_eq!(resta, (true, true, 10, true));
}

/* ---------- creazione ---------- */
/// Mago p. 30 e chierico p. 16: tre trucchetti e tanti preparati quanto il modificatore più il livello.
#[test]
fn trucchetti_e_preparati() {
    for (classe, sempre) in [("mago", 0), ("chierico", 2)] {
        let s = scelte(classe);
        assert_eq!(creazione::controlla(&s), Vec::<String>::new());
        let e = creazione::esamina(&s);
        let quanti = e["incantesimi"].as_u64().unwrap() as usize;
        let c = creazione::CLASSI[classe]["incCar"].as_str().unwrap();
        assert_eq!((e["trucchetti"].as_i64(), quanti as i64), (Some(3), (e["finali"][c].as_i64().unwrap() - 10) / 2 + 1));
        assert_eq!(s["magie"].as_array().unwrap().len(), 3 + quanti);
        assert_eq!(creazione::crea(&s).unwrap()["magie"].as_array().unwrap().len(), 3 + quanti + sempre + storia::sottorazze::magie(storia::sottorazze::razza_di(&s).unwrap()).len());
        let mut meno = s.clone();
        meno["magie"].as_array_mut().unwrap().remove(0);
        assert_eq!(creazione::controlla(&meno), ["Scegli 3 trucchetti: ora sono 2."]);
        let mut piu = s.clone();
        let altro = creazione::CLASSI[classe]["incantesimi"].as_array().unwrap().iter().find(|i| !s["magie"].as_array().unwrap().contains(i) && !["benedizione", "cura_ferite"].contains(&i.as_str().unwrap())).unwrap();
        piu["magie"].as_array_mut().unwrap().push(altro.clone());
        assert_eq!(creazione::controlla(&piu), [format!("Puoi preparare {quanti} incantesimi di primo livello: ora sono {}.", quanti + 1)]);
    }
}
/// Ogni incantesimo della lista si può scegliere.
#[test]
fn ogni_incantesimo_si_puo_scegliere() {
    for classe in ["mago", "chierico"] {
        for (k, quanti) in [("trucchetti", 3), ("incantesimi", 1)] {
            let l = creazione::CLASSI[classe][k].as_array().unwrap();
            for i in 0..l.len() {
                let mut s = scelte(classe);
                (s["razza"], s["sottorazza"]) = (json!("umano"), Value::Null); // la razza non ne dà nessuno
                s = creazione::completa(&s).unwrap();
                let altri = |n: usize| (0..n).map(|d| l[(i + d) % l.len()].clone());
                let trucchetti = creazione::CLASSI[classe]["trucchetti"].as_array().unwrap().iter().take(3).cloned();
                s["magie"] = if k == "trucchetti" { altri(quanti).collect() } else { trucchetti.chain(altri(1)).collect() };
                assert!(creazione::crea(&s).is_ok(), "{classe}: {}", l[i]);
            }
        }
    }
}
/// Regola nostra: ogni razza dà +2 e +1 a due caratteristiche diverse, a scelta.
#[test]
fn bonus_a_scelta() {
    for razza in creazione::RAZZE.keys() {
        for classe in ["mago", "chierico", "paladino", "ladro", "guerriero"] {
            let mut s = scelte(classe);
            (s["razza"], s["bonus"]) = (json!(razza), Value::Null);
            let e = creazione::esamina(&s);
            let base: i64 = CAR.iter().map(|k| s["caratteristiche"][k].as_i64().unwrap()).sum();
            assert_eq!(CAR.iter().map(|k| e["finali"][k].as_i64().unwrap()).sum::<i64>(), base + 3, "{razza} {classe}");
            assert_ne!(e["bonus"]["piu2"], e["bonus"]["piu1"]);
            for due in CAR {
                for uno in CAR {
                    s["bonus"] = json!({"piu2": due, "piu1": uno});
                    let e = creazione::esamina(&s);
                    let detto = e["errori"].to_string().contains("Il +2 e il +1 vanno a due caratteristiche diverse.");
                    assert_eq!(detto, due == uno);
                    if due != uno {
                        assert_eq!(e["finali"][due].as_i64().unwrap(), s["caratteristiche"][due].as_i64().unwrap() + 2);
                    }
                }
            }
        }
    }
    let mut s = scelte("mago");
    assert_eq!(s["bonus"], json!({"piu2": "int", "piu1": "cos"}), "lo gnomo");
    for b in [json!(["for", "des"]), json!({"piu2": "for"}), json!({"piu2": "forza", "piu1": "des"}), json!("for")] {
        s["bonus"] = b;
        assert_eq!(creazione::controlla(&s), ["Scegli a quale caratteristica dare +2 e a quale +1."]);
    }
    // l'umano non ha bonus tipici: valgono i più utili alla classe, e un'abilità in più
    let s = scelte("guerriero");
    assert_eq!((&s["bonus"], s["abilita"].as_array().unwrap().len()), (&json!({"piu2": "for", "piu1": "cos"}), 5));
}
/// Le partite salvate prima degli incantesimi nuovi si aprono e si giocano.
#[test]
fn salvataggi_di_prima() {
    let propri: Value = serde_json::from_str(include_str!("propri.json")).unwrap();
    for scheda in propri.as_object().unwrap().values() {
        let mut v = serde_json::to_value(partita("mago", None, 1)).unwrap();
        let mut g = scheda.clone();
        g["pieno"] = json!({"slot": g["slot"], "ris": g["ris"]});
        (v["protagonista"], v["gruppo"]) = (g["id"].clone(), json!([g]));
        let mut p = Partita::leggi(v).unwrap();
        p.vista(&storia()).unwrap();
        vai(&mut p, 0);
    }
}

/* ---------- le correzioni della terza fase ---------- */
/// Scelta dello slot p. 115 e Dominio della Vita p. 18, anche nella storia.
#[test]
fn slot_scelto_nella_storia() {
    let mut p = partita("chierico", Some(&["cura_ferite"]), 3);
    (p.st.gruppo[0]["slot"], p.st.gruppo[0]["pf"], p.st.gruppo[0]["pfMax"]) = (json!({"1": 1, "2": 1}), json!(1), json!(99));
    let io = p.st.protagonista.clone();
    let pronte = p.vista(&storia()).unwrap()["magie"]["pronte"].clone();
    assert_eq!(pronte[0]["slot"], json!([1, 2]));
    let lancia = |p: &mut Partita, slot: Value| p.mossa(&storia(), &json!({"t": "magia", "id": "cura_ferite", "a": io, "slot": slot}));
    assert_eq!(lancia(&mut p, json!(3)).unwrap_err(), "Non ha uno slot di quel livello.");
    let dado = regole::Rng { s: p.st.rng.s }.tira(regole::dadi::Dadi::nuovi(2, 8, 0), false);
    let forte = regole::schede::modificatore(p.st.gruppo[0]["car"]["sag"].as_i64().unwrap() as i32);
    lancia(&mut p, json!(2)).unwrap();
    assert_eq!(p.st.gruppo[0]["pf"], json!(1 + dado + forte + 4));
    assert_eq!(p.st.gruppo[0]["slot"], json!({"1": 1, "2": 0}));
    assert!(p.vista(&storia()).unwrap()["magie"]["pronte"][0].get("slot").is_none(), "resta un livello solo: niente da scegliere");
}
/// Melma grigia p. 377: l'armatura resta corrosa anche dopo lo scontro; il riposo lungo la rimette a posto.
#[test]
fn armatura_corrosa_fino_al_riposo_lungo() {
    let mut p = partita("guerriero", None, 3);
    p.st.gruppo[0]["ris"]["ruggine"] = json!(2);
    let io = p.st.protagonista.clone();
    let ca = |p: &Partita| p.vista(&storia()).unwrap()["magie"]["ca"][&io].clone();
    assert_eq!(ca(&p), json!(15));
    vai(&mut p, 2);
    assert_eq!(ca(&p), json!(15), "il riposo breve non basta");
    vai(&mut p, 0);
    vai(&mut p, 3);
    assert_eq!(ca(&p), Value::Null);
}
/// Cotta di maglia pp. 69-70: svantaggio alla Furtività anche nelle prove della storia.
#[test]
fn la_cotta_fa_rumore() {
    let storia = Storia::leggi(&json!({"versione": "f", "inizio": {"sera": "a", "fenwald": "a", "pizzik": "a", "campana": "a", "rete": "a", "corsia": "a", "miniera": "a", "tetti": "a", "carico": "a", "commilitone": "a", "fede_buona": "a", "fede_neutra": "a", "fede_malvagia": "a"}, "variabili": {}, "nodi": {"a": {"luogo": "x", "blocchi": [{"testo": "Qui."}], "opzioni": [
        {"testo": "piano", "a": "a", "no": "a", "prova": {"abilita": "furtivita", "cd": 12}}, {"testo": "forza", "a": "a", "no": "a", "prova": {"abilita": "atletica", "cd": 12}}]}}}).to_string()).unwrap();
    for (classe, atteso) in [("paladino", -1), ("chierico", -1), ("guerriero", -1), ("ladro", 0), ("mago", 0)] {
        let s = scelte(classe);
        let mut p = Partita::nuova(&storia, &Avvio { protagonista: s["inizio"].as_str().unwrap(), senza_ritorno: false, seme: json!(1), id: "x", proprio: Some(&s) }).unwrap();
        let o = p.vista(&storia).unwrap()["opzioni"].clone();
        assert_eq!((&o[0]["prova"]["vantaggio"], &o[1]["prova"]["vantaggio"]), (&json!(atteso), &json!(0)), "{classe}");
        p.mossa(&storia, &json!({"t": "scegli", "i": 0})).unwrap();
        let e = p.st.eventi.iter().find(|e| e["t"] == "prova").unwrap();
        assert_eq!(e["dadi"].as_array().unwrap().len(), if atteso < 0 { 2 } else { 1 }, "{classe}: due dadi con lo svantaggio");
    }
}
