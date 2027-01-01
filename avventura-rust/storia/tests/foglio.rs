//! I numeri della scheda contro quelli che escono combattendo: per ogni arma il bonus e i danni tirati davvero, la Classe Armatura contro cui si tira, l'iniziativa, le CD.
use regole::schede::{magia, personaggio, Genere, CAR, PERSONAGGI};
use regole::stato::Az;
use regole::{Azione, Battaglia, Definizione, Evento, Opzioni, Rng};
use serde_json::{json, Value};
use storia::{creazione, foglio, schede, Avvio, Partita, Storia};

fn n(v: &Value) -> i32 {
    v.as_i64().unwrap_or_else(|| panic!("non è un numero: {v}")) as i32
}
fn somma(v: &Value) -> i32 {
    v.as_array().unwrap().iter().map(|x| n(&x["n"])).sum()
}
fn nomi(v: &Value) -> Vec<&str> {
    v.as_array().unwrap().iter().map(|x| x["nome"].as_str().unwrap()).collect()
}
fn creato(classe: &str, piu: Value) -> Value {
    let mut s = creazione::proposta(classe).unwrap();
    s["nome"] = json!("Prova");
    s.as_object_mut().unwrap().extend(piu.as_object().unwrap().clone());
    creazione::crea(&creazione::completa(&s).unwrap()).unwrap()
}
/// Tutti i pronti e una classe per tipo, ai livelli 1 e 2; poi il livello 5 della Palestra.
fn tutti() -> Vec<(String, Value)> {
    let mut l: Vec<(String, Value)> = PERSONAGGI.keys().map(|k| (k.clone(), personaggio(k).unwrap())).collect();
    l.extend(creazione::CLASSI.keys().map(|c| (c.clone(), creato(c, json!({})))));
    l.push(("rintocco".into(), creato("stregone", json!({"origine": "rintocco"}))));
    let mut tutti = vec![];
    for (nome, p) in l {
        tutti.push((format!("{nome} 5"), regole::schede::livello5(&p).unwrap()));
        let scelte = schede::scelte(&schede::chiave(p.as_object().unwrap(), "classe"));
        for s in scelte.iter().map(|s| Some(s[0])).chain(scelte.is_empty().then_some(None)) {
            let mut o = schede::recluta(p.as_object().unwrap().clone());
            schede::sali(&mut o, s);
            tutti.push((format!("{nome} 2 {}", s.unwrap_or("")), o.into()));
        }
        tutti.push((nome, p));
    }
    tutti
}
fn campo(p: &Value, seme: i64) -> Battaglia {
    let def = json!({"id": "prato", "celle": vec![".".repeat(12); 12], "gruppo": [[5, 5]], "nemici": [{"tipo": "annegato", "x": 6, "y": 5, "n": 1}]});
    let mut b = Battaglia::nuova(&Definizione::leggi(&def).unwrap(), std::slice::from_ref(p), Rng { s: seme }, &Opzioni::default()).unwrap();
    b.unita[1].pf = 500;
    b.unita[1].sveglio = Some(true);
    b.ordine = Some(vec![0, 1]);
    b.t = Some(0);
    b.unita[0].az = Some(Az { mov: 6, azione: 1, bonus: 1, attacchi: Some(0), furtivo: Some(false), magia_bonus: false, magia_piena: false, scatto: false, rincorsa: 0, leggera: None, scarica: false, sotto: false });
    b.ev.clear();
    b
}
/// Il minimo e il massimo di una formula come 1d8+3.
fn estremi(f: &str) -> (i32, i32) {
    let f = f.replace('−', "-");
    let Some((q, resto)) = f.split_once('d') else { return (f.parse().unwrap(), f.parse().unwrap()) };
    let i = resto.find(['+', '-']).unwrap_or(resto.len());
    let (q, facce, piu): (i32, i32, i32) = (q.parse().unwrap(), resto[..i].parse().unwrap(), if i < resto.len() { resto[i..].parse().unwrap() } else { 0 });
    ((q + piu).max(0), q * facce + piu)
}
#[test]
fn armi_come_in_battaglia() {
    let mut quante = 0;
    for (chi, p) in tutti() {
        // la furia dei piccoli e gli altri danni di una volta sola non sono dell'arma
        let mut p = p;
        if p["ris"]["furia"].is_number() {
            p["ris"]["furia"] = json!(0);
        }
        p["sottoclasse"] = if p["sottoclasse"] == "draconica" { json!("draconica") } else { Value::Null };
        let f = foglio::di(p.as_object().unwrap()).unwrap();
        for w in f["attacchi"].as_array().unwrap() {
            let (mut min, mut max) = (i32::MAX, i32::MIN);
            assert_eq!(n(&w["bonus"]), somma(&w["bonus_voci"]), "{chi} {}", w["nome"]);
            for seme in 0..160 {
                let mut b = campo(&p, seme * 7919);
                let id = b.unita[1].id.to_string();
                b.agisci(&Azione::leggi(&json!({"t": "attacca", "arma": w["id"], "a": id})).unwrap()).unwrap_or_else(|e| panic!("{chi} {}: {e}", w["nome"]));
                let Some(Evento::D20 { bonus, n: tiro, ok, contro, .. }) = b.ev.iter().find(|e| matches!(e, Evento::D20 { .. })) else { panic!("{chi}: nessun tiro") };
                assert_eq!(*bonus, Some(n(&w["bonus"])), "{chi} {}", w["nome"]);
                assert_eq!(*contro, Some(8), "l'annegato");
                if *ok == Some(true) && *tiro != 20 {
                    let r = b.log.iter().find(|r| r.contains(" danni")).unwrap();
                    let d: i32 = r.split(" danni").next().unwrap().rsplit(' ').next().unwrap().parse().unwrap();
                    (min, max) = (min.min(d), max.max(d));
                }
            }
            let danno = w["danno"].as_str().unwrap();
            assert_eq!((min, max), estremi(danno), "{chi} {} {danno}", w["nome"]);
            quante += 1;
        }
    }
    assert!(quante > 100, "{quante}");
}
#[test]
fn difesa_iniziativa_e_incantesimi() {
    for (chi, p) in tutti() {
        let (o, f) = (p.as_object().unwrap(), foglio::di(p.as_object().unwrap()).unwrap());
        // le voci fanno il totale e niente resta senza nome
        assert_eq!((n(&f["ca"]["tot"]), n(&f["ca"]["tot"])), (somma(&f["ca"]["voci"]), n(&p["ca"])), "{chi} {}", f["ca"]);
        assert!(!nomi(&f["ca"]["voci"]).contains(&"altro"), "{chi} {}", f["ca"]);
        // l'annegato tira contro quel numero
        let mut b = campo(&p, 5);
        assert_eq!(b.unita[0].ca, n(&f["ca"]["tot"]), "{chi}");
        assert_eq!(b.velocita(0), n(&f["velocita"]["tot"]), "{chi}");
        for seme in 0..20 {
            b.rng = Rng { s: seme };
            b.inizia();
            let dado = Rng { s: seme }.dado(20);
            if dado == 1 {
                continue; // la Fortuna degli halfling lo ritira
            }
            assert_eq!(b.unita[0].ini, Some(dado + n(&f["iniziativa"]["tot"])), "{chi}");
        }
        assert_eq!(n(&f["iniziativa"]["tot"]), somma(&f["iniziativa"]["voci"]));
        assert_eq!((n(&f["passiva"]["tot"]), somma(&f["passiva"]["voci"])), (10 + schede::bonus_abilita(o, "percezione").unwrap(), n(&f["passiva"]["tot"])), "{chi}");
        for a in f["abilita"].as_array().unwrap() {
            assert_eq!((n(&a["bonus"]), somma(&a["voci"])), (schede::bonus_prova(o, a["id"].as_str().unwrap()).unwrap(), n(&a["bonus"])), "{chi} {a}");
        }
        let s = &b.unita[0].scheda;
        for (i, c) in f["caratteristiche"].as_array().unwrap().iter().enumerate() {
            assert_eq!((c["id"].as_str().unwrap(), n(&c["ts"]), somma(&c["voci"]), n(&c["mod"])), (CAR[i], s.bonus_ts(i), s.bonus_ts(i), schede::modif(o, CAR[i])), "{chi}");
        }
        let magie = p["magie"].as_array().cloned().unwrap_or_default();
        assert_eq!(f["incanti"].is_null(), magie.is_empty(), "{chi}");
        for (id, v) in magie.iter().zip(f["incanti"]["note"].as_array().into_iter().flatten()) {
            let m = magia(id.as_str().unwrap()).unwrap();
            assert_eq!((&v["id"], v["bonus"].is_null(), v["cd"].is_null()), (id, m.genere != Genere::Attacco, m.ts.is_none()), "{chi}");
            if m.ts.is_some() {
                assert_eq!((n(&v["cd"]), n(&v["cd"])), (s.cd_di(m), n(&f["incanti"]["cd"])), "{chi} {id}");
            }
        }
    }
}
#[test]
fn da_dove_viene_la_difesa() {
    let ca = |p: &Value| foglio::di(p.as_object().unwrap()).unwrap()["ca"].clone();
    for (chi, tot, voci) in [
        ("fenwald", 12, vec!["Senza armatura", "Destrezza"]),
        ("sera", 18, vec!["Cotta di maglia", "Scudo"]),
        ("pizzik", 14, vec!["Armatura leggera", "Destrezza"]),
        ("kaelos", 14, vec!["Armatura leggera", "Destrezza"]),
        ("hilde", 18, vec!["Cotta di maglia", "Scudo"]),
        ("renzo", 17, vec!["Cotta di maglia", "Stile di difesa"]),
    ] {
        let c = ca(&personaggio(chi).unwrap());
        assert_eq!((n(&c["tot"]), nomi(&c["voci"])), (tot, voci), "{chi}");
    }
    assert_eq!(nomi(&ca(&creato("barbaro", json!({})))["voci"]), ["Senza armatura", "Destrezza", "Costituzione"]);
    assert_eq!(nomi(&ca(&creato("monaco", json!({})))["voci"]), ["Senza armatura", "Destrezza", "Saggezza"]);
    assert_eq!(nomi(&ca(&creato("stregone", json!({})))["voci"])[0], "Pelle di drago");
    assert_eq!(nomi(&ca(&creato("druido", json!({})))["voci"])[0], "Armatura leggera");
    // la melma ha corroso l'armatura e la mazza
    let mut h = personaggio("hilde").unwrap();
    h["ris"] = json!({"ruggine": 2, "ruggine_mazza": 1});
    let f = foglio::di(h.as_object().unwrap()).unwrap();
    assert_eq!((n(&f["ca"]["tot"]), nomi(&f["ca"]["voci"])), (16, vec!["Cotta di maglia", "Scudo", "corrosa"]));
    assert_eq!((&f["attacchi"][0]["bonus"], &f["attacchi"][0]["danno"]), (&json!(4), &json!("1d6+1")));
}
fn storia() -> Storia {
    let v = json!({"versione": "prova", "inizio": {"fenwald": "a", "pizzik": "a"}, "variabili": {}, "nodi": {"a": {"luogo": "piazza", "blocchi": [], "opzioni": [{"testo": "a", "a": "a"}]}}});
    Storia::leggi(&v.to_string()).unwrap()
}
#[test]
fn armatura_magica_nella_storia() {
    let s = storia();
    let mut p = Partita::nuova(&s, &Avvio { protagonista: "fenwald", senza_ritorno: false, seme: json!(3), id: "x", proprio: None }).unwrap();
    let prima = serde_json::to_value(&p).unwrap();
    assert_eq!(p.fogli().unwrap()["fenwald"]["ca"]["tot"], 12);
    assert_eq!(serde_json::to_value(&p).unwrap(), prima, "leggere la scheda non cambia la partita");
    p.mossa(&s, &json!({"t": "magia", "id": "armatura_magica", "a": "fenwald"})).unwrap();
    let f = p.fogli().unwrap()["fenwald"].clone();
    assert_eq!(f["ca"], json!({"tot": 15, "voci": [{"nome": "Armatura magica", "n": 13}, {"nome": "Destrezza", "n": 2}]}));
    assert_eq!(f["ca"]["tot"], p.vista(&s).unwrap()["magie"]["ca"]["fenwald"]);
    assert_eq!(f["slot"], json!([{"liv": 1, "restano": 1, "tot": 2, "patto": false}]));
}
#[test]
fn druido_trasformato() {
    let mut o = schede::recluta(creato("druido", json!({})).as_object().unwrap().clone());
    schede::sali(&mut o, None);
    let s = storia();
    let p = Partita::nuova(&s, &Avvio { protagonista: "pizzik", senza_ritorno: false, seme: json!(3), id: "x", proprio: None }).unwrap();
    let mut v = serde_json::to_value(&p).unwrap();
    let id = v["protagonista"].clone();
    o.insert("id".into(), id.clone());
    let mut b = campo(&Value::Object(o.clone()), 3);
    b.agisci(&Azione::leggi(&json!({"t": "forma", "id": "lupo"})).unwrap()).unwrap();
    v["gruppo"] = json!([o]);
    let mut p = Partita::leggi(v).unwrap();
    p.battaglia = Some(b);
    let f = p.fogli().unwrap()[id.as_str().unwrap()].clone();
    assert_eq!((&f["forma"], &f["ca"], &f["velocita"]["tot"]), (&json!("Lupo"), &json!({"tot": 13, "voci": [{"nome": "Lupo", "n": 13}]}), &json!(8)));
    assert_eq!((f["attacchi"].as_array().unwrap().len(), &f["attacchi"][0]["nome"], &f["incanti"]["ferma"]), (1, &json!("Morso"), &json!(true)));
}
#[test]
fn slot_del_patto() {
    let f = foglio::di(personaggio("kaelos").unwrap().as_object().unwrap()).unwrap();
    assert_eq!(f["slot"], json!([{"liv": 1, "restano": 1, "tot": 1, "patto": true}]));
    let eb = f["incanti"]["note"].as_array().unwrap().iter().find(|v| v["id"] == "deflagrazione_occulta").unwrap();
    assert_eq!((&eb["bonus"], &eb["dado"], &eb["volte"]), (&json!(5), &json!("1d10"), &json!(1)));
}
