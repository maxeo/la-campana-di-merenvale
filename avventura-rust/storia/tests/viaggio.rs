//! La carta: strade, giorni e notti, marcia forzata, incontri scritti, salvataggi. Il caso, il cibo e il sonno sono in `incontri.rs`. Una storia piccola fatta apposta, e quella dei capitoli 2 e 3.
use serde_json::{json, Value};
use storia::{Avvio, Partita, Storia};

/// a —corta/lunga— b —sola— c, più a —diretta— c, due notti all'aperto. `rischio` vale per tutte tranne la diretta. Si dorme al coperto solo a Beta. `scritti`: ci sono gli incontri obbligati.
fn dati(rischio: i32, scritti: bool) -> Value {
    let v = |ore: i64, ritorno: i64, punti: Value| json!({"nome": "Via", "motivo": "", "minuti": ore * 60, "ritorno": ritorno * 60, "km": 10, "terreno": "pianura", "rischio": rischio, "punti": punti});
    let mut diretta = v(20, 20, json!([[0, 0], [100, 100]]));
    diretta["rischio"] = json!(0);
    let mut d = json!({
        "versione": "v1", "inizio": {"kaelos": "casa"}, "variabili": {"x": {"min": 0, "max": 9, "iniziale": 0}, "segreto": {"min": 0, "max": 1, "iniziale": 0}},
        "viaggi": {"giornata": 480, "luoghi": {"a": {"nome": "Alfa", "punto": [0, 0]}, "b": {"nome": "Beta", "punto": [100, 0], "locanda": true}, "c": {"nome": "Gamma", "punto": [100, 100]}, "d": {"nome": "Delta nascosta", "punto": [0, 100], "se": {"op": "?", "n": "segreto"}}},
            "tratte": {
                "ab": {"da": "a", "a": "b", "varianti": {"corta": v(5, 3, json!([[0, 0], [50, 0], [100, 0]])), "lunga": v(6, 6, json!([[0, 0], [50, 50], [100, 0]]))}},
                "bc": {"da": "b", "a": "c", "varianti": {"sola": v(5, 4, json!([[100, 0], [100, 100]]))}},
                "ac": {"da": "a", "a": "c", "varianti": {"diretta": diretta}},
                "ad": {"da": "a", "a": "d", "varianti": {"sola": v(1, 1, json!([[0, 0], [0, 100]]))}}
            },
            "incontri": [
                {"id": "lupo", "tratte": ["ab"], "peso": 1, "obbligato": true, "dove": 0.5, "ingresso": "lupo", "effetti": [{"t": "somma", "n": "x", "d": 1}], "rientri": [{"nodo": "via"}, {"nodo": "arrivo_b", "verso": "a", "minuti": 90}], "costi": [{"se": {"op": "=", "n": "x", "v": 5}, "minuti": 60}]},
                {"id": "orso", "terreni": ["pianura"], "capitoli": [9], "peso": 1, "obbligato": true, "ingresso": "lupo", "rientri": [{"nodo": "via"}]},
                {"id": "civetta", "tratte": ["ac"], "notte": true, "peso": 1, "obbligato": true, "capitoli": [7], "ingresso": "lupo", "rientri": [{"nodo": "via"}]},
                {"id": "gufo", "tratte": ["bc:sola"], "peso": 3, "obbligato": true, "ingresso": "lupo", "rientri": [{"nodo": "via"}]}
            ]},
        "nodi": {
            "casa": {"luogo": "piazza", "speciale": {"t": "viaggio", "da": "a", "capitolo": 2, "giorno": 2, "scadenza": 2, "mete": [{"a": "a", "nodo": "resta"}, {"a": "b", "nodo": "arrivo_b", "effetti": [{"t": "monete", "d": 7}]}, {"a": "c", "nodo": "arrivo_c"}, {"a": "d", "nodo": "arrivo_c"}]}},
            "resta": {"luogo": "piazza", "blocchi": [{"testo": "Si resta."}], "passaggi": [{"a": "casa"}]},
            "lupo": {"luogo": "bosco", "blocchi": [{"testo": "Un lupo."}], "opzioni": [{"testo": "avanti", "a": "via"}, {"testo": "tardi", "a": "via", "effetti": [{"t": "poni", "n": "x", "v": 5}]}, {"testo": "indietro", "a": "arrivo_b"}]},
            "via": {"luogo": "bosco", "blocchi": [{"testo": "Non si vede mai."}], "effetti": [{"t": "monete", "d": 100}], "fine": true},
            "arrivo_b": {"luogo": "banco", "blocchi": [{"testo": "Beta."}], "passaggi": [{"a": "ponte"}]},
            "ponte": {"luogo": "banco", "speciale": {"t": "viaggio", "da": "b", "capitolo": 2, "mete": [{"a": "a", "nodo": "casa"}, {"a": "c", "nodo": "arrivo_c"}]}},
            "arrivo_c": {"luogo": "banco", "blocchi": [{"testo": "Gamma."}], "fine": true}
        }
    });
    if !scritti {
        d["viaggi"]["incontri"] = json!([]);
    }
    d
}
/// Senza rischi, ma sulla strada diretta la prima notte arriva la civetta.
fn notturna() -> Storia {
    let mut d = dati(0, true);
    d["viaggi"]["incontri"][2]["capitoli"] = json!([]);
    Storia::leggi(&d.to_string()).unwrap()
}
fn storia(rischio: i32) -> Storia {
    Storia::leggi(&dati(rischio, false).to_string()).unwrap()
}
fn scritta() -> Storia {
    Storia::leggi(&dati(0, true).to_string()).unwrap()
}
fn nuova(s: &Storia, seme: i64) -> Partita {
    Partita::nuova(s, &Avvio { protagonista: "kaelos", senza_ritorno: false, seme: json!(seme), id: "x", proprio: None }).unwrap()
}
fn parti(p: &mut Partita, s: &Storia, verso: &str, via: &str) {
    p.mossa(s, &json!({"t": "parti", "verso": verso, "via": via})).unwrap();
}
fn fai(p: &mut Partita, s: &Storia, m: Value) {
    p.mossa(s, &m).unwrap_or_else(|e| panic!("{m}: {e}"));
}
fn salvata(p: &Partita) -> Value {
    serde_json::to_value(p).unwrap()
}
fn ricarica(p: &Partita) -> Partita {
    Partita::leggi(serde_json::from_str(&serde_json::to_string(p).unwrap()).unwrap()).unwrap()
}
fn carta(p: &Partita, s: &Storia) -> Value {
    let v = p.vista(s).unwrap();
    assert_eq!(v["tipo"], "viaggio", "{v}");
    v["viaggio"].clone()
}
/// Finché è sera si mangia e si dorme. Restituisce quante notti.
fn dormi(p: &mut Partita, s: &Storia) -> i64 {
    let mut n = 0;
    while p.st.viaggio.carta.is_some() && carta(p, s)["fase"] == "campo" {
        fai(p, s, json!({"t": "campo"}));
        n += 1;
    }
    n
}
fn cammino(p: &Partita) -> &Value {
    p.st.eventi.iter().find(|e| e["t"] == "cammino").expect("manca il cammino")
}

#[test]
fn le_strade_e_le_ore() {
    let s = storia(2);
    let p = nuova(&s, 1);
    let v = carta(&p, &s);
    assert_eq!((&v["fase"], &v["giorno"], &v["minuti"], &v["qui"]["nome"]), (&json!("scelta"), &json!(2), &json!(0), &json!("Alfa")));
    let mete = v["mete"].as_array().unwrap();
    assert_eq!(mete.iter().map(|m| m["nome"].as_str().unwrap()).collect::<Vec<_>>(), ["Alfa", "Beta", "Gamma"], "il luogo nascosto non si nomina");
    assert!(!v.to_string().contains("nascosta"));
    assert_eq!(mete[0]["resta"], true);
    let vie = |i: usize| mete[i]["strade"].as_array().unwrap().iter().map(|x| (x["via"].as_str().unwrap(), x["minuti"].as_i64().unwrap(), x["rischio"].as_i64().unwrap())).collect::<Vec<_>>();
    assert_eq!(vie(1), [("ab:corta", 300, 2), ("ab:lunga", 360, 2)]);
    // per Gamma: passando da Beta in dieci ore, o diritti in venti ma senza rischi
    assert_eq!(vie(2), [("ab:corta+bc:sola", 600, 2), ("ac:diretta", 1200, 0)]);
    let g = &mete[2]["strade"][0];
    assert_eq!((&g["per"], &g["km"]), (&json!(["Beta"]), &json!(20.0)));
    assert_eq!(g["arrivo"], json!({"giorno": 3, "minuti": 120, "notti": 1, "locande": 0}));
    assert_eq!(g["punti"], json!([[0.0, 0.0], [50.0, 0.0], [100.0, 0.0], [100.0, 100.0]]));
    assert_eq!(mete[2]["strade"][1]["arrivo"], json!({"giorno": 4, "minuti": 240, "notti": 2, "locande": 0}));
    // la marcia forzata si propone solo dove fa risparmiare una notte
    assert_eq!((&g["forzata"], &mete[2]["strade"][1]["forzata"]), (&json!({"giorno": 2, "minuti": 600, "notti": 0, "locande": 0, "servono": 0}), &json!({"giorno": 3, "minuti": 600, "notti": 1, "locande": 0, "servono": 1})));
    // quanto cibo serve: una razione a testa per ogni notte fuori
    assert_eq!((&g["servono"], &mete[2]["strade"][1]["servono"], &v["cibo"]), (&json!(1), &json!(2), &json!({"razioni": 3, "bacche": 0, "persone": 1, "prezzo": null})));
    assert_eq!(mete[1]["strade"][0]["forzata"], Value::Null);
}
#[test]
fn le_ore_si_sommano() {
    let s = storia(0);
    let mut p = nuova(&s, 1);
    parti(&mut p, &s, "b", "ab:corta");
    assert_eq!((p.st.nodo.as_deref(), p.st.monete, p.st.viaggio.minuti, p.st.viaggio.giorno), (Some("arrivo_b"), 7, 300, 2));
    assert_eq!(cammino(&p)["fine"], "arrivo");
    fai(&mut p, &s, json!({"t": "continua"}));
    // il ritorno costa meno, e a otto ore giuste è ancora il secondo giorno
    let v = carta(&p, &s);
    assert_eq!((&v["qui"]["nome"], &v["mete"][0]["strade"][0]["minuti"]), (&json!("Beta"), &json!(180)));
    parti(&mut p, &s, "a", "ab:corta");
    assert_eq!((p.st.viaggio.giorno, p.st.viaggio.minuti), (2, 480));
    // «giorno 2» non riporta indietro il calendario
    parti(&mut p, &s, "b", "ab:corta");
    assert_eq!((&cammino(&p)["fine"], &carta(&p, &s)["fase"]), (&json!("campo"), &json!("campo")));
    fai(&mut p, &s, json!({"t": "campo"}));
    assert_eq!((p.st.viaggio.giorno, p.st.viaggio.minuti, &cammino(&p)["soste"]), (3, 300, &json!([{"dopo": 0, "paese": null, "giorno": 2}])));
}
#[test]
fn restare_e_mosse_sbagliate() {
    let s = storia(0);
    let mut p = nuova(&s, 1);
    let prima = salvata(&p);
    for m in [json!({"t": "parti"}), json!({"t": "parti", "verso": "d", "via": "ad:sola"}), json!({"t": "parti", "verso": "b", "via": "ac:diretta"}), json!({"t": "parti", "verso": "b"}), json!({"t": "riprendi"}), json!({"t": "rientra"}), json!({"t": "continua"}), json!({"t": "scegli", "i": 0})] {
        assert!(p.mossa(&s, &m).is_err(), "{m}");
        assert_eq!(salvata(&p), prima, "{m}");
    }
    parti(&mut p, &s, "a", "");
    assert_eq!((p.st.nodo.as_deref(), p.st.viaggio.minuti), (Some("resta"), 0));
    assert!(p.mossa(&s, &json!({"t": "parti", "verso": "b", "via": "ab:corta"})).is_err(), "la carta è chiusa");
}
#[test]
fn un_incontro_una_volta_sola() {
    let s = scritta();
    let mut p = nuova(&s, 5);
    parti(&mut p, &s, "b", "ab:corta");
    assert_eq!((p.st.nodo.as_deref(), p.st.viaggio.minuti, &cammino(&p)["fine"]), (Some("lupo"), 150, &json!("incontro")));
    assert_eq!(cammino(&p)["punti"], json!([[0.0, 0.0], [50.0, 0.0]]));
    assert_eq!(p.vista(&s).unwrap()["tipo"], "scena");
    // il ritardo della scena, e il rientro che non si apre
    fai(&mut p, &s, json!({"t": "scegli", "i": 1}));
    assert_eq!((p.st.nodo.as_deref(), p.st.monete, p.st.finita, p.st.viaggio.minuti), (Some("casa"), 0, false, 210));
    let v = carta(&p, &s);
    assert_eq!((&v["fase"], &v["qui"]["punto"], &v["verso"]["nome"], &v["verso"]["minuti"], &v["indietro"]["minuti"]), (&json!("fermo"), &json!([50.0, 0.0]), &json!("Beta"), &json!(150), &json!(90)));
    fai(&mut p, &s, json!({"t": "riprendi"}));
    assert_eq!((p.st.nodo.as_deref(), p.st.viaggio.minuti, p.st.monete), (Some("arrivo_b"), 360, 7));
    fai(&mut p, &s, json!({"t": "continua"}));
    for (verso, via) in [("a", "ab:corta"), ("b", "ab:lunga")] {
        parti(&mut p, &s, verso, via);
        dormi(&mut p, &s);
        assert_eq!(cammino(&p)["fine"], "arrivo", "il lupo è già capitato");
    }
}
#[test]
fn tornare_indietro_e_cambiare_strada() {
    let s = scritta();
    let mut p = nuova(&s, 5);
    parti(&mut p, &s, "b", "ab:corta");
    let mut q = ricarica(&p);
    fai(&mut p, &s, json!({"t": "scegli", "i": 0}));
    fai(&mut p, &s, json!({"t": "rientra"}));
    let v = carta(&p, &s);
    assert_eq!((&v["fase"], &v["qui"]["nome"], p.st.viaggio.minuti), (&json!("scelta"), &json!("Alfa"), 150 + 90));
    // un rientro con «verso»: si torna verso Alfa in un’ora e mezza, e solo allora si entra nella scena
    fai(&mut q, &s, json!({"t": "scegli", "i": 2}));
    let v = carta(&q, &s);
    assert_eq!((&v["verso"]["nome"], &v["verso"]["minuti"], &v["indietro"]), (&json!("Alfa"), &json!(90), &Value::Null));
    assert!(q.mossa(&s, &json!({"t": "rientra"})).is_err());
    fai(&mut q, &s, json!({"t": "riprendi"}));
    assert_eq!((q.st.nodo.as_deref(), q.st.monete, q.st.viaggio.minuti, q.st.viaggio.luogo.as_str()), (Some("arrivo_b"), 0, 240, "a"));
}
#[test]
fn si_riprende_esattamente() {
    let s = scritta();
    let mut p = nuova(&s, 9);
    let mosse = [json!({"t": "parti", "verso": "c", "via": "ab:corta+bc:sola"}), json!({"t": "scegli", "i": 1}), json!({"t": "riprendi"}), json!({"t": "scegli", "i": 0}), json!({"t": "riprendi"})];
    for m in &mosse {
        let mut q = ricarica(&p);
        assert_eq!(salvata(&q), salvata(&p));
        assert_eq!(q.vista(&s).unwrap(), p.vista(&s).unwrap());
        fai(&mut p, &s, m.clone());
        fai(&mut q, &s, m.clone());
        assert_eq!(salvata(&q), salvata(&p), "{m}");
    }
    assert_eq!((p.st.nodo.as_deref(), p.st.viaggio.consumati.len(), p.st.viaggio.giorno, p.st.viaggio.minuti), (Some("arrivo_c"), 2, 3, 300));
}
#[test]
fn salvataggi_vecchi_rotti_e_storia_cambiata() {
    let s = scritta();
    let mut p = nuova(&s, 5);
    let mut v = salvata(&p);
    v.as_object_mut().unwrap().remove("viaggio");
    assert!(Partita::leggi(v).is_ok(), "un salvataggio senza viaggi si apre");
    let mut v = salvata(&p);
    v["viaggio"]["giri"] = json!({"ab:corta": 1});
    v["viaggio"]["estratti"] = json!({"g2": "lupo"});
    for k in ["oggi", "svegli", "razioni", "fame", "veglie", "recenti", "cronaca"] {
        v["viaggio"].as_object_mut().unwrap().remove(k);
    }
    let q = Partita::leggi(v).expect("si apre anche uno di prima del cibo e delle ore");
    assert_eq!(carta(&q, &s)["cibo"]["razioni"], 3, "tre giorni di razioni per chi c'è");
    parti(&mut p, &s, "b", "ab:corta");
    let buono = salvata(&p);
    for (dove, che) in [("/viaggio/minuti", json!(-1)), ("/viaggio/minuti", json!("x")), ("/viaggio/carta/corsa/i", json!(7)), ("/viaggio/carta/corsa/fatti", json!(9999)), ("/viaggio/carta/corsa/tappe/0/inizio", json!(10000)), ("/viaggio", json!([]))] {
        let mut v = buono.clone();
        *v.pointer_mut(dove).unwrap() = che;
        assert_eq!(Partita::leggi(v).err().as_deref(), Some("Salvataggio non valido: «viaggio»."), "{dove}");
    }
    // la strada non c'è più: si finisce la scena e basta
    let mut d = dati(0, true);
    d["versione"] = json!("v2");
    d["viaggi"]["tratte"]["ab"]["varianti"].as_object_mut().unwrap().remove("corta");
    let s2 = Storia::leggi(&d.to_string()).unwrap();
    let detto = p.allinea(&s2).unwrap().unwrap();
    assert!(detto.contains("strada"), "{detto}");
    assert!(p.st.viaggio.carta.is_none());
    fai(&mut p, &s2, json!({"t": "scegli", "i": 2}));
    assert_eq!(p.st.nodo.as_deref(), Some("arrivo_b"));
    // la carta aperta, e la storia non ha più viaggi: la partita si apre lo stesso
    let mut p = nuova(&s, 5);
    let mut d = dati(0, true);
    d["versione"] = json!("v3");
    d.as_object_mut().unwrap().remove("viaggi");
    p.allinea(&Storia::leggi(&d.to_string()).unwrap()).unwrap().unwrap();
    assert_eq!(p.vista(&Storia::leggi(&d.to_string()).unwrap()).unwrap()["tipo"], "scena");
    // se la strada c'è ancora, un aggiornamento non la tocca
    let mut p = nuova(&s, 5);
    parti(&mut p, &s, "b", "ab:corta");
    let mut d = dati(0, true);
    d["versione"] = json!("v4");
    p.allinea(&Storia::leggi(&d.to_string()).unwrap()).unwrap();
    assert!(p.st.viaggio.carta.is_some());
}

/* ---------- giorni e notti ---------- */
#[test]
fn otto_ore_poi_si_dorme() {
    let s = storia(0);
    let mut p = nuova(&s, 1);
    let max = p.st.gruppo[0]["pfMax"].clone();
    p.st.gruppo[0]["pf"] = json!(1);
    parti(&mut p, &s, "c", "ac:diretta");
    // due campi all'aperto, dopo otto e sedici ore su venti
    let c = cammino(&p);
    assert_eq!((&c["minuti"], &c["fine"], &c["notte"], &c["punti"], &c["soste"]), (&json!(480), &json!("campo"), &json!(false), &json!([[0.0, 0.0], [40.0, 40.0]]), &json!([])));
    assert_eq!((&p.st.gruppo[0]["pf"], p.st.viaggio.giorno, &carta(&p, &s)["verso"]["arrivo"]), (&json!(1), 2, &json!({"giorno": 4, "minuti": 240, "notti": 2, "locande": 0})), "non si è ancora dormito");
    for m in [json!({"t": "riprendi"}), json!({"t": "fato"}), json!({"t": "parti"}), json!({"t": "razioni", "n": 1})] {
        assert!(p.mossa(&s, &m).is_err(), "di sera prima si decide: {m}");
    }
    fai(&mut p, &s, json!({"t": "campo"}));
    let c = cammino(&p);
    assert_eq!((&c["fine"], &c["punti"], &c["soste"]), (&json!("campo"), &json!([[40.0, 40.0], [80.0, 80.0]]), &json!([{"dopo": 0, "paese": null, "giorno": 2}])));
    assert_eq!(p.st.gruppo[0]["pf"], max, "dormire è un riposo lungo");
    assert_eq!(dormi(&mut p, &s), 1);
    assert_eq!((&cammino(&p)["fine"], p.st.viaggio.giorno, p.st.viaggio.minuti), (&json!("arrivo"), 4, 240));
    // in giornata non si dorme e non si guarisce
    let mut p = nuova(&s, 1);
    p.st.gruppo[0]["pf"] = json!(1);
    parti(&mut p, &s, "b", "ab:corta");
    assert_eq!(p.st.gruppo[0]["pf"], json!(1));
}
#[test]
fn in_un_paese_si_dorme_in_locanda() {
    let s = storia(0);
    let mut p = nuova(&s, 1);
    // passando da Beta quando mancano due ore a sera, ci si ferma lì
    p.st.viaggio.minuti = 60;
    let v = carta(&p, &s);
    let g = v["mete"][2]["strade"].as_array().unwrap().iter().find(|x| x["via"] == "ab:corta+bc:sola").unwrap().clone();
    assert_eq!(g["arrivo"], json!({"giorno": 3, "minuti": 300, "notti": 1, "locande": 1}));
    parti(&mut p, &s, "c", "ab:corta+bc:sola");
    assert_eq!(p.st.viaggio.razioni, Some(3), "in locanda si mangia e si dorme senza chiedere");
    assert_eq!(cammino(&p)["soste"], json!([{"dopo": 2, "paese": "Beta", "giorno": 2}]));
    // meno di un'ora oltre sera si tira lungo e si arriva, di più no
    for (prima, giorno, dopo) in [(240, 2, 540), (241, 3, 61)] {
        let mut p = nuova(&s, 1);
        p.st.viaggio.minuti = prima;
        parti(&mut p, &s, "b", "ab:corta");
        dormi(&mut p, &s);
        assert_eq!((p.st.viaggio.giorno, p.st.viaggio.minuti), (giorno, dopo));
        assert!(p.st.eventi.iter().all(|e| e["t"] != "marcia"));
    }
}
#[test]
fn la_previsione_si_avvera() {
    let s = storia(0);
    for prima in [0, 100, 359, 361, 480, 555] {
        let mut p = nuova(&s, 3);
        p.st.viaggio.minuti = prima;
        for m in carta(&p, &s)["mete"].as_array().unwrap() {
            for via in m["strade"].as_array().unwrap() {
                for forzata in [false, true] {
                    let detto = &via[if forzata { "forzata" } else { "arrivo" }];
                    if detto.is_null() {
                        continue;
                    }
                    let mut q = ricarica(&p);
                    fai(&mut q, &s, json!({"t": "parti", "verso": m["verso"], "via": via["via"], "forzata": forzata}));
                    let mut locande = 0;
                    let mut fuori = 0;
                    loop {
                        locande += cammino(&q)["soste"].as_array().unwrap().iter().filter(|x| !x["paese"].is_null()).count();
                        if q.st.viaggio.carta.is_none() || carta(&q, &s)["fase"] != "campo" {
                            break;
                        }
                        fuori += 1;
                        fai(&mut q, &s, json!({"t": "campo"}));
                    }
                    let mut detto = detto.clone();
                    detto.as_object_mut().unwrap().remove("servono");
                    assert_eq!(detto, json!({"giorno": q.st.viaggio.giorno, "minuti": q.st.viaggio.minuti, "notti": locande + fuori, "locande": locande}), "{prima} {via}");
                }
            }
        }
    }
}
#[test]
fn la_marcia_forzata_si_paga() {
    let s = storia(0);
    let (mut retti, mut stremati) = (0, 0);
    for seme in 0..60 {
        let mut p = nuova(&s, seme);
        fai(&mut p, &s, json!({"t": "parti", "verso": "c", "via": "ac:diretta", "forzata": true}));
        let marcia = |p: &Partita| p.st.eventi.iter().find(|e| e["t"] == "marcia").cloned().expect("la marcia si paga la sera");
        assert_eq!(marcia(&p)["ore"], 2);
        fai(&mut p, &s, json!({"t": "campo"}));
        assert_eq!((p.st.viaggio.giorno, p.st.viaggio.minuti, &marcia(&p)["ore"]), (3, 600, &json!(2)));
        let ora = p.st.gruppo[0]["ris"]["sfinito"].as_i64().unwrap_or(0);
        if marcia(&p)["stanchi"].as_array().unwrap().is_empty() { retti += 1 } else { stremati += 1; assert!(ora > 0) }
        assert!((0..=3).contains(&ora), "due livelli al giorno al massimo, e la notte ne toglie uno: {ora}");
    }
    assert!(retti > 5 && stremati > 5, "{retti} reggono, {stremati} no");
    // chi arriva entro le otto ore non paga niente
    let mut p = nuova(&s, 1);
    let dadi = p.st.rng;
    fai(&mut p, &s, json!({"t": "parti", "verso": "b", "via": "ab:corta", "forzata": true}));
    assert!(p.st.eventi.iter().all(|e| e["t"] != "marcia"));
    assert_eq!(p.st.rng.s, dadi.s);
    // una notte toglie un livello solo
    p.st.gruppo[0]["ris"]["sfinito"] = json!(3);
    p.st.viaggio.minuti = 480;
    fai(&mut p, &s, json!({"t": "continua"}));
    parti(&mut p, &s, "a", "ab:corta");
    dormi(&mut p, &s);
    assert_eq!(p.st.gruppo[0]["ris"]["sfinito"], json!(2));
}
#[test]
fn di_notte_ci_si_sveglia_e_si_riprende() {
    let s = notturna();
    let mut p = nuova(&s, 4);
    p.st.gruppo[0]["pf"] = json!(1);
    parti(&mut p, &s, "c", "ac:diretta");
    fai(&mut p, &s, json!({"t": "campo"}));
    assert_eq!((&cammino(&p)["fine"], &cammino(&p)["notte"], p.st.viaggio.minuti, p.st.nodo.as_deref()), (&json!("incontro"), &json!(true), 480, Some("lupo")));
    assert_eq!((&p.st.gruppo[0]["pf"], p.st.viaggio.razioni), (&json!(1), Some(2)), "si è mangiato, ma non ancora dormito");
    p = ricarica(&p);
    fai(&mut p, &s, json!({"t": "scegli", "i": 0}));
    let v = carta(&p, &s);
    assert_eq!((&v["fase"], &v["notte"], &v["verso"]["arrivo"]), (&json!("fermo"), &json!(true), &json!({"giorno": 4, "minuti": 240, "notti": 2, "locande": 0})));
    let mut q = ricarica(&p);
    assert_eq!(q.vista(&s).unwrap(), p.vista(&s).unwrap());
    fai(&mut p, &s, json!({"t": "riprendi"}));
    assert_eq!((p.st.viaggio.giorno, &p.st.gruppo[0]["pf"]), (3, &p.st.gruppo[0]["pfMax"]), "svegliati una volta sola: il riposo vale");
    dormi(&mut p, &s);
    assert_eq!((p.st.nodo.as_deref(), p.st.viaggio.giorno, p.st.viaggio.minuti), (Some("arrivo_c"), 4, 240), "la civetta non torna");
    // oppure si dorme e si torna indietro
    fai(&mut q, &s, json!({"t": "rientra"}));
    assert_eq!((q.st.viaggio.luogo.as_str(), q.st.viaggio.giorno, q.st.viaggio.minuti), ("a", 3, 480));
    // si può decidere di tornare anche la sera, prima di dormire
    let mut q = nuova(&s, 4);
    parti(&mut q, &s, "c", "ac:diretta");
    fai(&mut q, &s, json!({"t": "rientra"}));
    assert_eq!((&carta(&q, &s)["fase"], &carta(&q, &s)["verso"]["nome"]), (&json!("campo"), &json!("Alfa")));
    fai(&mut q, &s, json!({"t": "campo"}));
    assert_eq!((q.st.viaggio.luogo.as_str(), q.st.viaggio.giorno, q.st.viaggio.minuti), ("a", 3, 480));
}

/* ---------- i capitoli 2 e 3 ---------- */
fn vera() -> Storia {
    Storia::leggi(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../avventura/prove/storia-viaggio.json")).unwrap()).unwrap()
}
/// Gioca dalla carta di Brel verso una meta, scegliendo a caso, finché si arriva. Restituisce gli incontri fatti.
fn gioca(s: &Storia, seme: i64, verso: &str, via: usize) -> Vec<String> {
    let mut p = nuova(s, seme);
    fai(&mut p, s, json!({"t": "scegli", "i": 1}));
    let v = carta(&p, s);
    let m = v["mete"].as_array().unwrap().iter().find(|m| m["verso"] == verso).unwrap().clone();
    let strade = m["strade"].as_array().unwrap();
    parti(&mut p, s, verso, strade[via % strade.len()]["via"].as_str().unwrap());
    let mut dadi = regole::Rng { s: seme };
    for _ in 0..3000 {
        let v = p.vista(s).unwrap();
        if p.st.viaggio.carta.is_none() {
            assert!(["sp_latte", "sp_banchina", "pg_lume"].contains(&p.st.nodo.as_deref().unwrap()), "arrivo in {:?}", p.st.nodo);
            assert!(p.st.viaggio.cronaca.iter().all(|x| !x.fatto.is_empty() && !x.strada.is_empty()));
            return p.st.viaggio.consumati.iter().cloned().collect();
        }
        let m = if v["tipo"] == "viaggio" {
            json!({"t": match v["viaggio"]["fase"].as_str().unwrap() { "campo" => "campo", "dado" => "fato", _ => "riprendi" }})
        } else if v["tipo"] == "battaglia" {
            let b = p.battaglia.as_ref().unwrap();
            match b.attivo() {
                _ if b.esito.is_some() => json!({"t": "chiudi_battaglia"}),
                Some(u) if *b.unita[u].id == *p.st.protagonista && b.unita[u].vivo() => {
                    let az = b.decidi();
                    if p.mossa(s, &json!({"t": "battaglia", "az": az})).is_ok() {
                        continue;
                    }
                    json!({"t": "battaglia", "az": {"t": "fine"}})
                }
                _ => json!({"t": "automatico", "blocco": true}),
            }
        } else if v["continua"] == true {
            json!({"t": "continua"})
        } else {
            let l: Vec<&Value> = v["opzioni"].as_array().unwrap().iter().filter(|o| o["chiusa"].is_null()).collect();
            json!({"t": "scegli", "i": l[dadi.dado(l.len() as i32) as usize - 1]["i"]})
        };
        fai(&mut p, s, m);
        if p.battaglia.is_none() {
            p = ricarica(&p);
        }
    }
    panic!("seme {seme}: il viaggio non finisce")
}
#[test]
fn i_capitoli_si_percorrono() {
    let s = vera();
    let mut visti = std::collections::BTreeSet::new();
    for seme in 0..150 {
        for (verso, vie) in [("santa_maren", 3), ("pietragrigia", 2), ("sottoporto", 1)] {
            for via in 0..vie {
                let l = gioca(&s, seme, verso, via);
                visti.extend(l);
            }
        }
    }
    // gli obbligati sempre; degli altri 39 quanti ne bastano per dire che girano
    assert!(["guado", "lucertola", "pecora", "remo"].iter().all(|i| visti.contains(*i)), "{visti:?}");
    let scritti = &s.viaggi.as_ref().unwrap().incontri;
    let caso = scritti.iter().filter(|i| !i.obbligato && visti.contains(&i.id)).count();
    println!("incontri del caso visti: {caso}");
    assert!(caso >= 20, "{caso}: {visti:?}");
}
/// Una partita ferma a un nodo dei capitoli veri, col calendario dato.
fn a_nodo(s: &Storia, nodo: &str, visti: &[&str], giorno: i64) -> Partita {
    let mut p = nuova(s, 5);
    p.st.nodo = Some(nodo.into());
    p.st.percorso = visti.iter().chain([&nodo]).map(|x| x.to_string()).collect();
    p.st.viaggio.giorno = giorno;
    ricarica(&p)
}
#[test]
fn le_scene_portano_alla_carta() {
    let s = vera();
    // da ogni scena, scegliendo l'opzione che andava lontano, si apre la carta con le mete giuste
    for (nodo, visti, carta_attesa, mete) in [
        ("sp_colazione", vec![], "vg_mattino", vec!["sottoporto", "santa_maren", "pietragrigia"]),
        ("sp_discesa", vec!["sp_latte"], "vg_discesa", vec!["sottoporto"]),
        ("sp_discesa", vec!["sp_latte", "sp_conto"], "vg_discesa", vec!["brel"]),
        ("sp_partenza", vec!["sp_conto"], "vg_sera", vec!["santa_maren", "pietragrigia"]),
        ("sp_partenza", vec!["sp_conto", "sp_latte", "pg_lume", "pg_paga"], "vg_sera", vec!["velhaven"]),
        ("pg_ritorno", vec!["pg_lume", "pg_paga"], "vg_ritorno", vec!["sottoporto"]),
        ("pg_ritorno", vec!["pg_lume", "pg_paga", "sp_conto"], "vg_ritorno", vec!["velhaven"]),
    ] {
        let p = a_nodo(&s, nodo, &visti, 2);
        let mut viste = 0;
        for i in 0..s.nodi[nodo].opzioni.len() {
            let mut q = ricarica(&p);
            if q.mossa(&s, &json!({"t": "scegli", "i": i})).is_err() {
                continue;
            }
            for _ in 0..9 {
                if q.st.viaggio.carta.is_none() && q.vista(&s).unwrap()["continua"] == true {
                    fai(&mut q, &s, json!({"t": "continua"}));
                }
            }
            if q.st.viaggio.carta.is_some() {
                viste += 1;
                assert_eq!(q.st.nodo.as_deref(), Some(carta_attesa), "{nodo}");
                let l: Vec<String> = carta(&q, &s)["mete"].as_array().unwrap().iter().map(|m| m["verso"].as_str().unwrap().to_string()).collect();
                assert_eq!(l, mete, "{nodo} {visti:?}");
            }
        }
        assert!(viste > 0, "{nodo} {visti:?}: la carta non si apre");
    }
}
#[test]
fn la_notte_da_bastiano() {
    let s = vera();
    let mut p = a_nodo(&s, "sp_premio", &["sp_conto"], 2);
    let i = s.nodi["sp_premio"].opzioni.iter().position(|o| o.a == "vg_notte").unwrap();
    fai(&mut p, &s, json!({"t": "scegli", "i": i}));
    while p.st.viaggio.carta.is_none() {
        fai(&mut p, &s, json!({"t": "continua"}));
    }
    assert_eq!((p.st.viaggio.giorno, p.st.viaggio.minuti), (3, 0), "la notte passa sul calendario");
    let via = carta(&p, &s)["mete"][0]["strade"][0]["via"].as_str().unwrap().to_string();
    parti(&mut p, &s, "santa_maren", &via);
    assert_eq!(p.st.nodo.as_deref(), Some("sp_bivio"), "la mattina la racconta la scena di Remo");
}

#[test]
fn i_giorni_veri_e_la_scadenza() {
    let s = vera();
    let mut p = nuova(&s, 5);
    fai(&mut p, &s, json!({"t": "scegli", "i": 4}));
    let v = carta(&p, &s);
    assert_eq!((&v["scadenza"], &v["giorno"]), (&json!(3), &json!(2)));
    let strade = v["mete"][0]["strade"].as_array().unwrap();
    let g = |via: &str| strade.iter().find(|x| x["via"] == via).unwrap_or_else(|| panic!("manca {via}")).clone();
    let b = g("brocche:bassa");
    assert_eq!((&b["km"], &b["arrivo"]["giorno"], &b["arrivo"]["notti"], &b["arrivo"]["locande"], &b["forzata"]["giorno"]), (&json!(54.0), &json!(4), &json!(2), &json!(0), &json!(3)), "{b}");
}
