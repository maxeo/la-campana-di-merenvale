//! I livelli di difficoltà dentro la partita: scelta, cambio, salvataggi di prima, prove fuori dagli scontri.
use regole::{difficolta, Fase, Lato};
use serde_json::{json, Value};
use storia::{Avvio, Partita, Storia};

fn storia() -> Storia {
    let f = std::env::var("CAPITOLO").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../avventura/capitolo1.json").into());
    Storia::leggi(&std::fs::read_to_string(f).unwrap()).unwrap()
}
/// Una partita ferma in una scena.
fn in_scena(s: &Storia, nodo: &str, liv: &str, senza_ritorno: bool, seme: i64) -> Partita {
    let p = Partita::nuova(s, &Avvio { protagonista: "sera", senza_ritorno, seme: json!(seme), id: "x", proprio: None }).unwrap().con_difficolta(liv).unwrap();
    let mut v = json(&p);
    v["nodo"] = json!(nodo);
    for id in ["fenwald", "pizzik", "hilde"] {
        let g = regole::schede::personaggio(id).unwrap();
        let pieno = json!({"slot": g["slot"], "ris": g["ris"]});
        v["gruppo"].as_array_mut().unwrap().push(g);
        v["gruppo"].as_array_mut().unwrap().last_mut().unwrap()["pieno"] = pieno;
    }
    Partita::leggi(v).unwrap()
}
fn json(p: &Partita) -> Value {
    serde_json::to_value(p).unwrap()
}
fn cambia(p: &mut Partita, s: &Storia, liv: &str) -> Result<(), String> {
    p.mossa(s, &json!({"t": "difficolta", "livello": liv}))
}
/// Tipo, punti ferita massimi e per colpire di chi sta contro.
fn nemici(p: &Partita) -> Vec<(String, i32, i32)> {
    let b = p.battaglia.as_ref().unwrap();
    b.unita.iter().filter(|u| u.lato == Lato::N).map(|u| (u.scheda.tipo.as_deref().unwrap().to_string(), u.scheda.pf_max, u.scheda.attacco.as_ref().unwrap().col)).collect()
}
fn fino_alla_calma(p: &mut Partita, s: &Storia) {
    while p.battaglia.as_ref().is_some_and(|b| b.esito.is_none() && b.fase == Fase::Battaglia) {
        if p.mossa(s, &json!({"t": "automatico", "blocco": true})).is_err() {
            let az = serde_json::to_value(p.battaglia.as_ref().unwrap().decidi()).unwrap();
            if p.mossa(s, &json!({"t": "battaglia", "az": az})).is_err() {
                p.mossa(s, &json!({"t": "battaglia", "az": {"t": "fine"}})).unwrap();
            }
        }
    }
}

#[test]
fn si_sceglie_all_inizio() {
    let s = storia();
    let avvia = || Partita::nuova(&s, &Avvio { protagonista: "sera", senza_ritorno: false, seme: json!(1), id: "x", proprio: None }).unwrap();
    assert_eq!(json(&avvia())["difficolta"], "equilibrata");
    for l in difficolta::livelli() {
        let id = l["id"].as_str().unwrap();
        assert_eq!(json(&avvia().con_difficolta(id).unwrap())["difficolta"], id);
    }
    assert!(avvia().con_difficolta("facilissima").is_err());
}
/// Ogni scontro della storia usa il livello della partita, e a livelli diversi i nemici sono diversi.
#[test]
fn tutti_gli_scontri_la_usano() {
    let s = storia();
    for nodo in ["fontana", "cisterna", "sp_lotta", "sp_colata", "pg_turnisti", "pg_ponte"] {
        let mut visti = vec![];
        for l in difficolta::livelli() {
            let id = l["id"].as_str().unwrap();
            let mut p = in_scena(&s, nodo, id, false, 5);
            p.mossa(&s, &json!({"t": "continua"})).unwrap();
            assert_eq!(p.battaglia.as_ref().unwrap().difficolta(), Some(id), "{nodo}");
            let b = p.battaglia.as_ref().unwrap();
            assert_eq!(b.unita.iter().filter(|u| u.eroe()).all(|u| u.temp.unwrap_or(0) > 0), id == "racconto");
            visti.push((nemici(&p), b.arrivi.len()));
        }
        assert!((0..visti.len()).all(|i| !visti[..i].contains(&visti[i])), "{nodo}: due livelli uguali");
    }
}
#[test]
fn salvataggi_di_prima() {
    let s = storia();
    let mut v = json(&in_scena(&s, "sp_lotta", "tattica", false, 5));
    v.as_object_mut().unwrap().remove("difficolta");
    let mut p = Partita::leggi(v.clone()).unwrap();
    p.allinea(&s).unwrap();
    assert_eq!(p.st.difficolta, "equilibrata");
    v["difficolta"] = json!("boh");
    assert!(Partita::leggi(v).is_err());
    // uno scontro cominciato prima dei livelli: si riapre identico e finisce coi suoi numeri
    p.mossa(&s, &json!({"t": "continua"})).unwrap();
    let mut v = json(&p);
    v.as_object_mut().unwrap().remove("difficolta");
    v["battaglia"].as_object_mut().unwrap().remove("difficolta");
    for u in v["battaglia"]["unita"].as_array_mut().unwrap().iter_mut().filter(|u| u["lato"] == "n") {
        u["pfMax"] = json!(17);
        u["pf"] = json!(9);
    }
    let prima = v["battaglia"].clone();
    let mut p = Partita::leggi(v).unwrap();
    p.allinea(&s).unwrap();
    assert_eq!(json(&p)["battaglia"]["unita"], prima["unita"]);
    fino_alla_calma(&mut p, &s);
    assert!(p.battaglia.as_ref().unwrap().difficolta().is_none() && nemici(&p).iter().all(|n| n.1 == 17));
}
#[test]
fn a_scontro_aperto_vale_dal_prossimo() {
    let s = storia();
    let mut p = in_scena(&s, "sp_lotta", "equilibrata", false, 5);
    p.mossa(&s, &json!({"t": "continua"})).unwrap();
    let (prima, unita) = (nemici(&p), json(&p)["battaglia"]["unita"].clone());
    cambia(&mut p, &s, "implacabile").unwrap();
    let e = p.st.eventi.iter().find(|e| e["t"] == "difficolta").unwrap();
    assert_eq!((&e["dopo"], &e["nome"]), (&json!(true), &json!("Implacabile")));
    assert_eq!((nemici(&p), &json(&p)["battaglia"]["unita"]), (prima.clone(), &unita), "niente di cambiato");
    p = Partita::leggi(json(&p)).unwrap();
    fino_alla_calma(&mut p, &s);
    assert_eq!((nemici(&p), p.battaglia.as_ref().unwrap().difficolta()), (prima, Some("equilibrata")));
    assert_eq!(p.st.difficolta, "implacabile", "il prossimo sì");
}
/// Nella cisterna gli scontri sono più d'uno sulla stessa mappa: chi non si è ancora accorto di nessuno segue il livello nuovo, ma alla calma.
#[test]
fn nella_cisterna_cambia_chi_dorme() {
    let s = storia();
    let di = |p: &Partita, t: &str| nemici(p).into_iter().find(|n| n.0 == t).unwrap();
    let mut p = in_scena(&s, "cisterna", "tattica", false, 5);
    p.mossa(&s, &json!({"t": "continua"})).unwrap();
    let forte = di(&p, "melma");
    cambia(&mut p, &s, "racconto").unwrap();
    assert_eq!(p.st.eventi.last().unwrap()["dopo"], false);
    let debole = di(&p, "melma");
    assert!(debole.1 < forte.1 && debole.2 < forte.2, "{debole:?} {forte:?}");
    // si apre la porta: comincia lo scontro coi topi
    for m in [json!({"t": "muovi", "x": 5, "y": 3}), json!({"t": "usa", "cosa": "porta_scala"}), json!({"t": "muovi", "x": 9, "y": 3})] {
        let _ = p.mossa(&s, &json!({"t": "battaglia", "az": m}));
    }
    for (x, y) in [(10, 3), (11, 3), (12, 3)] {
        if p.battaglia.as_ref().unwrap().fase == Fase::Esplora {
            let _ = p.mossa(&s, &json!({"t": "battaglia", "az": {"t": "muovi", "x": x, "y": y}}));
        }
    }
    assert_eq!(p.battaglia.as_ref().unwrap().fase, Fase::Battaglia, "i topi si svegliano");
    cambia(&mut p, &s, "implacabile").unwrap();
    assert_eq!(p.st.eventi.last().unwrap()["dopo"], true);
    assert_eq!(di(&p, "melma"), debole, "a scontro aperto no");
    p = Partita::leggi(json(&p)).unwrap();
    fino_alla_calma(&mut p, &s);
    assert_eq!(p.battaglia.as_ref().unwrap().fase, Fase::Esplora);
    assert!(di(&p, "melma").1 > forte.1 && p.battaglia.as_ref().unwrap().difficolta() == Some("implacabile"));
}
#[test]
fn senza_ritorno_resta_quella() {
    let s = storia();
    let mut p = in_scena(&s, "campana_panca", "tattica", true, 5);
    let prima = json(&p);
    let e = cambia(&mut p, &s, "racconto").unwrap_err();
    assert!(e.contains("Senza ritorno") && e.contains("all’inizio"), "{e}");
    assert_eq!(json(&p), prima);
    let mut p = in_scena(&s, "campana_panca", "tattica", false, 5);
    assert!(cambia(&mut p, &s, "boh").is_err() && p.st.difficolta == "tattica");
}
/// Le prove cambiano di poco, e la percentuale mostrata è quella che esce davvero.
#[test]
fn prove_fuori_dagli_scontri() {
    let s = storia();
    let mut cd = vec![];
    for l in difficolta::livelli() {
        let id = l["id"].as_str().unwrap();
        let mostrata = |p: &Partita| p.vista(&s).unwrap()["opzioni"][0]["prova"].clone();
        let v = mostrata(&in_scena(&s, "campana_panca", id, false, 1));
        // cambiata a metà scena vale subito
        let mut p = in_scena(&s, "campana_panca", "equilibrata", false, 1);
        cambia(&mut p, &s, id).unwrap();
        assert_eq!(mostrata(&p), v);
        let n = 4000;
        let mut bene = 0;
        for seme in 0..n {
            let mut p = in_scena(&s, "campana_panca", id, false, seme * 7919);
            p.mossa(&s, &json!({"t": "scegli", "i": 0})).unwrap();
            let e = p.st.eventi.iter().find(|e| e["t"] == "prova").unwrap();
            assert_eq!(e["cd"], v["cd"]);
            assert_eq!(e["successo"] == true, e["tot"].as_i64() >= v["cd"].as_i64());
            bene += (e["successo"] == true) as i64;
        }
        let (vera, detta) = (bene as f64 / n as f64 * 100.0, v["probabilita"].as_f64().unwrap());
        println!("{id}: difficoltà {}, mostrata {detta}%, uscita {vera:.1}%", v["cd"]);
        assert!((vera - detta).abs() < 3.0, "{id}: {vera} contro {detta}");
        cd.push(v["cd"].as_i64().unwrap());
    }
    assert!(cd.windows(2).all(|c| c[0] <= c[1]) && cd[3] - cd[0] <= 3, "{cd:?}");
}
#[test]
fn stesso_seme_stesso_risultato() {
    let s = storia();
    for l in difficolta::livelli() {
        let id = l["id"].as_str().unwrap();
        let gioca = || {
            let mut p = in_scena(&s, "pg_ponte", id, false, 77);
            p.mossa(&s, &json!({"t": "continua"})).unwrap();
            fino_alla_calma(&mut p, &s);
            json(&p)
        };
        assert_eq!(gioca(), gioca(), "{id}");
    }
}
