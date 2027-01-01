//! Ciò che si incontra davvero per strada, coi testi del gioco: i 39 incontri scelta per scelta, gli eventi brevi uno per uno, i testi del campo.
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use storia::fato::{Fascia, Pezzo};
use storia::viaggio::Tiro;
use storia::{Avvio, Partita, Storia};

fn vera() -> Storia {
    Storia::leggi(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../avventura/prove/storia-viaggio.json")).unwrap()).unwrap()
}
fn fai(p: &mut Partita, s: &Storia, m: Value) {
    p.mossa(s, &m).unwrap_or_else(|e| panic!("{m}: {e} in {:?}", p.st.nodo));
}
fn ricarica(p: &Partita) -> Partita {
    Partita::leggi(serde_json::from_str(&serde_json::to_string(p).unwrap()).unwrap()).unwrap()
}
fn fase(p: &Partita, s: &Storia) -> String {
    p.vista(s).unwrap()["viaggio"]["fase"].as_str().unwrap_or("scena").into()
}
fn scena(p: &Partita, s: &Storia) -> Vec<Value> {
    p.vista(s).unwrap()["blocchi"].as_array().cloned().unwrap_or_default()
}
/// Per strada verso Pietragrigia, fermi al primo campo e senza che la storia ci metta del suo: gli incontri sono già tutti capitati e la giornata è piena.
fn al_campo(s: &Storia, gruppo: &[&str], razioni: i64) -> Partita {
    let mut p = Partita::nuova(s, &Avvio { protagonista: gruppo[0], senza_ritorno: false, seme: json!(5), id: "x", proprio: None }).unwrap();
    p.st.gruppo.truncate(1);
    for id in &gruppo[1..] {
        p.st.gruppo.push(storia::schede::recluta(regole::schede::personaggio(id).unwrap().as_object().unwrap().clone()));
    }
    fai(&mut p, s, json!({"t": "scegli", "i": 1}));
    p.st.viaggio.consumati = s.viaggi.as_ref().unwrap().incontri.iter().map(|i| i.id.clone()).collect();
    (p.st.viaggio.oggi, p.st.viaggio.razioni, p.st.monete, p.st.pozioni) = (9, Some(razioni), 20, 1);
    fai(&mut p, s, json!({"t": "parti", "verso": "pietragrigia", "via": "brocche:bassa"}));
    assert_eq!(fase(&p, s), "campo");
    p
}
/// Il dado è uscito: di notte al campo, o di giorno in cammino. Manca solo guardarlo.
fn col_dado(p: &Partita, notte: bool, fascia: Fascia, incontro: Option<&str>) -> Partita {
    let mut p = ricarica(p);
    p.st.viaggio.minuti = if notte { 480 } else { 200 };
    p.st.viaggio.svegli = notte as i64;
    let c = p.st.viaggio.carta.as_mut().unwrap().corsa.as_mut().unwrap();
    (c.campo, c.notte, c.ora, c.fatti) = (None, notte, if notte { 700 } else { 0 }, 200);
    c.tiro = Some(Tiro { n: 50, fascia, incontro: incontro.map(String::from), notte, minuto: if notte { 700 } else { 200 }, quando: "verso le 9".into() });
    p
}

/* ---------- i 39 incontri ---------- */
/// Gioca una scena in tutti i modi: ogni scelta aperta, con la prova riuscita e fallita, e ogni fine di una battaglia. Conta quante volte si torna sulla carta.
fn ogni_strada(s: &Storia, p: Partita, dove: &str, visti: &mut BTreeSet<String>, fatte: &mut BTreeSet<(String, usize, Option<bool>)>, passi: usize) -> i32 {
    assert!(passi < 40, "{dove}: non finisce, è a {:?}", p.st.nodo);
    assert!(!p.st.finita, "{dove}: finisce la partita");
    if p.battaglia.is_some() {
        return ["vinta", "persa", "fuga"].iter().map(|e| {
            let mut q = ricarica(&p);
            q.battaglia.as_mut().unwrap().esito = Some((*e).into());
            fai(&mut q, s, json!({"t": "chiudi_battaglia"}));
            ogni_strada(s, q, &format!("{dove}, {e}"), visti, fatte, passi + 1)
        }).sum();
    }
    let v = p.vista(s).unwrap();
    if v["tipo"] == "viaggio" {
        // di nuovo sulla carta: niente in sospeso, e si può ripartire
        assert_eq!((&v["viaggio"]["fase"], p.st.nodo.as_deref()), (&json!("fermo"), Some("vg_mattino")), "{dove}");
        assert!(p.st.viaggio.carta.as_ref().unwrap().corsa.as_ref().unwrap().sospeso.is_none(), "{dove}");
        let mut q = ricarica(&p);
        fai(&mut q, s, json!({"t": "riprendi"}));
        assert!(q.st.viaggio.carta.is_some(), "{dove}: mancano ancora due giorni");
        return 1;
    }
    let nodo = p.st.nodo.clone().unwrap();
    visti.insert(nodo.clone());
    for b in scena(&p, s) {
        let t = b["testo"].as_str().unwrap();
        assert!(!t.is_empty() && !t.contains(['{', '}']), "{dove}: {t}");
    }
    if v["continua"] == true {
        let mut q = p;
        fai(&mut q, s, json!({"t": "continua"}));
        return ogni_strada(s, q, dove, visti, fatte, passi + 1);
    }
    let aperte: Vec<&Value> = v["opzioni"].as_array().unwrap().iter().filter(|o| o["chiusa"].is_null()).collect();
    assert!(!aperte.is_empty(), "{dove}: fermi a {nodo}");
    let mut tornate = 0;
    for o in aperte {
        let i = o["i"].as_u64().unwrap() as usize;
        for esito in if o["prova"].is_null() { vec![None] } else { vec![Some(true), Some(false)] } {
            // una risposta che lascia nella stessa scena si dà una volta sola
            if s.nodi[&nodo].opzioni[i].a == "resta" && fatte.contains(&(nodo.clone(), i, esito)) {
                continue;
            }
            let q = (0..400).find_map(|seme| {
                let mut q = ricarica(&p);
                q.st.rng = regole::Rng { s: seme * 7919 + 1 };
                fai(&mut q, s, json!({"t": "scegli", "i": i}));
                let e = q.st.eventi.iter().find(|e| e["t"] == "prova").map(|e| e["successo"] == true);
                (e == esito).then_some(q)
            });
            let q = q.unwrap_or_else(|| panic!("{dove}: {nodo}, scelta {i}: mai {esito:?}"));
            fatte.insert((nodo.clone(), i, esito));
            tornate += ogni_strada(s, q, &format!("{dove}, {nodo} {i} {esito:?}"), visti, fatte, passi + 1);
        }
    }
    tornate
}
#[test]
fn da_ogni_incontro_si_torna_sulla_carta() {
    let s = vera();
    let (mut visti, mut fatte, mut quanti, mut strade) = (BTreeSet::new(), BTreeSet::new(), 0, 0);
    // in tanti e con le borse piene, senza niente da mangiare, e da soli
    let partenze = [al_campo(&s, &["kaelos", "sera", "pizzik", "hilde"], 12), al_campo(&s, &["sera", "fenwald", "pizzik", "renzo"], 0), al_campo(&s, &["fenwald"], 3)];
    for i in s.viaggi.as_ref().unwrap().incontri.iter().filter(|i| !i.obbligato) {
        quanti += 1;
        for p in &partenze {
            let mut p = col_dado(p, i.notte, i.fascia.unwrap(), Some(&i.id));
            fai(&mut p, &s, json!({"t": "fato"}));
            assert_eq!(p.st.nodo.as_ref(), Some(&i.ingresso));
            assert_eq!(p.st.viaggio.cronaca.last().unwrap().fatto, i.nota);
            fatte.retain(|(n, i, _): &(String, usize, Option<bool>)| s.nodi[n].opzioni[*i].a != "resta");
            let n = ogni_strada(&s, p, &i.id, &mut visti, &mut fatte, 0);
            assert!(n > 0, "{}", i.id);
            strade += n;
        }
    }
    assert_eq!(quanti, 39);
    // non resta fuori nessuna scena e nessuna scelta di viaggio.txt
    let mut mancano = vec![];
    for (nodo, n) in s.nodi.iter().filter(|(k, _)| k.starts_with("vg_") && *k != "vg_strada" && *k != "vg_inizio") {
        if n.speciale.is_some() {
            continue; // la carta e le battaglie
        }
        if !visti.contains(nodo) {
            mancano.push(nodo.clone());
        }
        for (i, o) in n.opzioni.iter().enumerate() {
            for e in if o.prova.is_none() { vec![None] } else { vec![Some(true), Some(false)] } {
                if !fatte.contains(&(nodo.clone(), i, e)) && o.a != "resta" {
                    mancano.push(format!("{nodo}, scelta {i} {e:?}"));
                }
            }
        }
    }
    println!("{quanti} incontri, {} scene, {} scelte ed esiti, {strade} strade fino alla carta", visti.len(), fatte.len());
    assert!(mancano.is_empty(), "{mancano:?}");
}

/* ---------- gli eventi brevi ---------- */
/// Il protagonista ha svantaggio alle prove di Destrezza fino al riposo lungo.
fn pesa(p: &Partita) -> bool {
    serde_json::to_string(p).unwrap().contains("\"peso_des\":1")
}
/// I soli pezzi `p` in tutte le fasce, per far capitare proprio quello.
fn solo(s: &mut Storia, fascia: Fascia, p: Pezzo) {
    s.viaggi.as_mut().unwrap().casuali.get_mut(&fascia).unwrap().chi = vec![p];
}
#[test]
fn ogni_evento_breve_fa_quello_che_dice() {
    let mut s = vera();
    let eventi: Vec<(Fascia, Pezzo)> = s.viaggi.as_ref().unwrap().casuali.iter().flat_map(|(f, t)| {
        assert!(t.cosa.is_empty() && t.esito.is_empty(), "gli eventi sono interi");
        t.chi.iter().map(|p| (*f, p.clone())).collect::<Vec<_>>()
    }).collect();
    let mut base = al_campo(&s, &["kaelos", "sera", "pizzik", "hilde"], 12);
    for p in &mut base.st.gruppo {
        p["pf"] = json!(5);
    }
    let mut provati = 0;
    for (f, pezzo) in &eventi {
        solo(&mut s, *f, Pezzo { terreni: vec![], ..pezzo.clone() });
        for notte in [false, true].into_iter().filter(|n| pezzo.notte.is_none_or(|x| x == *n)) {
            provati += 1;
            let prima = col_dado(&base, notte, *f, None);
            let mut p = ricarica(&prima);
            fai(&mut p, &s, json!({"t": "fato"}));
            // si legge intero, col nome al suo posto; nel diario ne resta la prima frase
            let l = scena(&p, &s);
            let testo = l[0]["testo"].as_str().unwrap().to_string();
            assert_eq!((l.len(), &testo), (1, &pezzo.testo.replace("{nome}", "Kaelos")));
            let c = p.st.viaggio.cronaca.last().unwrap();
            assert!(testo.starts_with(&c.fatto) && c.fatto.len() < testo.len() && c.fatto.len() < 160 && c.fatto.ends_with(['.', '!', '?', '»']) && !c.fatto.contains('{'), "{:?}", c.fatto);
            assert!(c.frase.contains("50") && c.strada.contains("Brocche"), "{c:?}");
            // gli effetti, tutti e solo quelli
            let mut atteso = ricarica(&prima);
            for e in &pezzo.effetti {
                match e.t.as_str() {
                    "pf" => {
                        for x in atteso.st.gruppo.iter_mut().filter(|x| e.di.as_deref() == Some("tutti") || x["id"] == "kaelos") {
                            x["pf"] = json!((5 + e.d).clamp(1, x["pfMax"].as_i64().unwrap()));
                        }
                    }
                    "razioni" => atteso.st.viaggio.razioni = Some(12 + e.d),
                    "monete" => atteso.st.monete += e.d,
                    "pozioni" => atteso.st.pozioni += e.d,
                    "dimezza" => atteso.st.monete = 10,
                    "peso" => assert!(pesa(&p)),
                    // il debito e il nodo si vedono fra le cose del gruppo, col loro nome
                    "oggetto" => {
                        let l = p.vista(&s).unwrap()["oggetti"].clone();
                        let o = l.as_array().unwrap().iter().find(|o| o["id"] == e.id.as_deref().unwrap());
                        assert!(o.is_some_and(|o| o["nome"].as_str().is_some_and(|n| !n.is_empty() && !n.starts_with("vg_"))), "{l}");
                    }
                    x => panic!("{x}: {testo}"),
                }
            }
            let conto = |p: &Partita| (p.st.gruppo.iter().map(|x| x["pf"].as_i64()).collect::<Vec<_>>(), p.st.viaggio.razioni, p.st.monete, p.st.pozioni);
            assert_eq!(conto(&p), conto(&atteso), "{testo}");
            // il tempo: di giorno passa subito, di notte si parte più tardi la mattina dopo
            let v = &p.st.viaggio;
            assert_eq!((v.minuti, v.ritardo), if notte { (480, pezzo.minuti) } else { (200 + pezzo.minuti, 0) }, "{testo}");
            fai(&mut p, &s, json!({"t": "continua"}));
            assert_eq!(fase(&p, &s), "fermo");
            if notte {
                let detto = p.vista(&s).unwrap()["viaggio"]["verso"]["arrivo"].clone();
                fai(&mut p, &s, json!({"t": "riprendi"}));
                assert_eq!((p.st.viaggio.giorno, p.st.viaggio.minuti, p.st.viaggio.ritardo), (prima.st.viaggio.giorno + 1, pezzo.minuti, 0));
                assert_eq!(pesa(&p), pezzo.effetti.iter().any(|e| e.t == "peso"), "chi si è fatto male stanotte lo sente ancora la mattina");
                // il testo del risveglio, poi il primo cammino
                assert_eq!(p.vista(&s).unwrap()["continua"], true);
                fai(&mut p, &s, json!({"t": "continua"}));
                assert_eq!(p.vista(&s).unwrap()["viaggio"]["verso"]["arrivo"]["giorno"], detto["giorno"]);
            }
        }
    }
    println!("{} eventi brevi, {provati} volte", eventi.len());
    assert!(eventi.len() == 72 && provati > 80, "{} {provati}", eventi.len());
}
/// Un'ora persa di notte si vede: anche se il pezzo non è di quelli scritti apposta, e per gli incontri con una scena.
#[test]
fn il_tempo_perso_di_notte_ritarda_la_partenza() {
    let mut s = vera();
    solo(&mut s, Fascia::Nefasto, Pezzo { testo: "Piove. Si aspetta.".into(), terreni: vec![], notte: None, effetti: vec![], minuti: 180 });
    let base = al_campo(&s, &["kaelos", "sera"], 12);
    let arrivo = |p: &Partita| { let a = p.vista(&s).unwrap()["viaggio"]["verso"]["arrivo"].clone(); a["giorno"].as_i64().unwrap() * 480 + a["minuti"].as_i64().unwrap() };
    let mut p = col_dado(&base, true, Fascia::Nefasto, None);
    p.st.viaggio.carta.as_mut().unwrap().corsa.as_mut().unwrap().tiro = None;
    let prima = arrivo(&p);
    let mut p = col_dado(&base, true, Fascia::Nefasto, None);
    fai(&mut p, &s, json!({"t": "fato"}));
    fai(&mut p, &s, json!({"t": "continua"}));
    assert_eq!(arrivo(&p) - prima, 180, "la carta lo dice subito");
    // un incontro scritto che costa un'ora
    let mut p = col_dado(&base, true, Fascia::Nefasto, Some("brace"));
    fai(&mut p, &s, json!({"t": "fato"}));
    for _ in 0..20 {
        let v = p.vista(&s).unwrap();
        match v["tipo"].as_str() {
            Some("viaggio") => break,
            _ if v["continua"] == true => fai(&mut p, &s, json!({"t": "continua"})),
            _ => fai(&mut p, &s, json!({"t": "scegli", "i": v["opzioni"][0]["i"]})),
        }
    }
    assert_eq!((p.st.viaggio.minuti, p.st.viaggio.ritardo), (480, 60));
    fai(&mut p, &s, json!({"t": "riprendi"}));
    assert_eq!((p.st.viaggio.minuti, p.st.viaggio.ritardo), (60, 0));
}
/// Chi cammina nel buio non vede il sole e non è al campo: gli capita solo ciò che va bene a ogni ora.
#[test]
fn camminando_di_notte_niente_scene_di_giorno() {
    let mut s = vera();
    let pezzo = |t: &str, notte| Pezzo { testo: t.into(), terreni: vec![], notte, effetti: vec![], minuti: 0 };
    s.viaggi.as_mut().unwrap().casuali.get_mut(&Fascia::Aiuto).unwrap().chi = vec![pezzo("Il sole.", Some(false)), pezzo("Il fuoco.", Some(true)), pezzo("Sempre.", None)];
    let base = al_campo(&s, &["kaelos"], 12);
    for (notte, dritto) in [(false, true), (true, true)] {
        for k in 0..20 {
            let mut p = col_dado(&base, notte, Fascia::Aiuto, None);
            let c = p.st.viaggio.carta.as_mut().unwrap().corsa.as_mut().unwrap();
            c.dritto = dritto;
            let t = c.tiro.as_mut().unwrap();
            (t.notte, t.minuto) = (false, 500 + k);
            fai(&mut p, &s, json!({"t": "fato"}));
            assert_eq!(scena(&p, &s)[0]["testo"], "Sempre.");
        }
    }
}

/* ---------- i testi del campo ---------- */
/// Una strada lunga e vuota coi testi del campo veri, più uno per riconoscerli.
fn vuota() -> (Storia, BTreeMap<String, String>) {
    let mut s = vera();
    let v = s.viaggi.as_mut().unwrap();
    v.incontri.clear();
    for x in v.tratte.get_mut("brocche").unwrap().varianti.values_mut() {
        (x.minuti, x.rischio) = (480 * 12, 0);
        x.tratti.clear();
    }
    let primi = v.campo.iter().map(|(k, l)| (l[0].testo.clone(), k.clone())).collect();
    (s, primi)
}
/// Quale testo del campo si sta leggendo, se ce n'è uno.
fn quale(p: &Partita, s: &Storia, primi: &BTreeMap<String, String>) -> Option<String> {
    let l = scena(p, s);
    let v = p.vista(s).unwrap();
    (v["tipo"] != "viaggio").then(|| {
        assert_eq!((&v["titolo"], &v["luogo"], &v["strada"]), (&json!("La Via delle Brocche"), &json!("brocche"), &json!(true)), "si è per strada, non a Brel");
        assert_eq!((v["continua"].as_bool(), v["opzioni"].as_array().unwrap().len(), l[0]["chi"].is_null()), (Some(true), 0, true), "si legge e si va avanti");
        for b in &l[1..] {
            assert_eq!(b["chi"], "Kaelos", "«Io» è chi si gioca");
        }
        primi[l[0]["testo"].as_str().unwrap()].clone()
    })
}
/// Una sera, poi avanti fino alla sera dopo. Restituisce i testi letti.
fn notte(p: &mut Partita, s: &Storia, primi: &BTreeMap<String, String>, m: Value) -> Vec<String> {
    assert_eq!(fase(p, s), "campo");
    fai(p, s, m);
    let mut o = vec![];
    while let Some(q) = quale(p, s, primi) {
        o.push(q);
        *p = ricarica(p);
        let ora = (p.st.viaggio.razioni, p.st.monete, p.st.pozioni, p.st.gruppo.clone());
        fai(p, s, json!({"t": "continua"}));
        assert_eq!((p.st.viaggio.razioni, p.st.monete, p.st.pozioni), (ora.0, ora.1, ora.2), "leggere non cambia niente");
    }
    assert!(o.len() <= 1, "uno per notte: {o:?}");
    o
}
#[test]
fn i_testi_del_campo_al_momento_giusto() {
    let (s, primi) = vuota();
    assert_eq!(primi.len(), 8);
    let campo = |m: Value, dormi: bool| json!({"t": "campo", "mangia": m, "dormi": dormi, "sicuro": true});
    let nuova = || al_campo(&s, &["kaelos", "sera", "pizzik"], 90);
    let mut p = nuova();
    assert_eq!(notte(&mut p, &s, &primi, campo(json!("tutti"), true)), ["cena"]);
    assert!(notte(&mut p, &s, &primi, campo(json!("tutti"), true)).is_empty(), "la seconda sera uguale non c'è niente da dire");
    assert_eq!(notte(&mut p, &s, &primi, campo(json!("meta"), true)), ["mezza_razione"]);
    assert_eq!(notte(&mut p, &s, &primi, campo(json!("tutti"), true)), ["cena"], "dopo un'altra cosa si può ridire");
    assert_eq!(notte(&mut p, &s, &primi, campo(json!("tutti"), false)), ["veglia"]);
    assert_eq!(notte(&mut p, &s, &primi, campo(json!("tutti"), false)), ["seconda_veglia"]);
    assert!(notte(&mut p, &s, &primi, campo(json!("tutti"), false)).is_empty());
    // chi digiuna: regge o no, secondo il tiro; se non mangia nessuno non c'è una cena da guardare
    let mut esiti = BTreeSet::new();
    for seme in 0..30 {
        for sazi in [json!(["kaelos", "sera"]), json!([])] {
            let mut p = nuova();
            p.st.seme = json!(seme);
            fai(&mut p, &s, campo(sazi.clone(), true));
            let e = p.st.eventi.iter().find(|e| e["t"] == "pasto").unwrap().clone();
            let cede = e["digiuni"].as_array().unwrap().iter().any(|d| d["regge"] == false);
            let q = quale(&p, &s, &primi);
            assert_eq!(q.as_deref(), if cede { Some("digiuno_cede") } else if sazi == json!([]) { None } else { Some("digiuno_regge") });
            esiti.insert(q);
        }
    }
    assert_eq!(esiti.len(), 3);
    // il risveglio, se la sera non si è letto niente
    for (svegli, atteso) in [(0, None), (1, Some("riposo")), (2, Some("riposo_rotto")), (3, Some("riposo_rotto"))] {
        for (detto, letto) in [("cena", atteso), ("mezza_razione", Some("cena"))] {
            let mut p = nuova();
            p.st.viaggio.detto = Some((1, detto.into()));
            p.st.viaggio.svegli = svegli;
            assert_eq!(notte(&mut p, &s, &primi, campo(json!("tutti"), true)), letto.into_iter().collect::<Vec<_>>(), "{svegli} {detto}");
        }
    }
    // chi crolla non ha voglia di chiacchiere
    let mut p = nuova();
    p.st.gruppo[1]["ris"]["sfinito"] = json!(5);
    assert!(notte(&mut p, &s, &primi, campo(json!("tutti"), false)).is_empty());
}
/// Coi testi o senza, il viaggio è lo stesso.
#[test]
fn i_testi_del_campo_non_cambiano_il_viaggio() {
    let s = vera();
    let mut muta = vera();
    muta.viaggi.as_mut().unwrap().campo.clear();
    let fine = |s: &Storia, seme: i64| {
        let mut p = al_campo(s, &["kaelos", "sera", "pizzik"], 5);
        (p.st.seme, p.st.viaggio.oggi) = (json!(seme), 0);
        let mut letti = 0;
        while p.st.viaggio.carta.is_some() {
            if let Some(b) = &mut p.battaglia {
                b.esito = Some("vinta".into());
                fai(&mut p, s, json!({"t": "chiudi_battaglia"}));
                continue;
            }
            let v = p.vista(s).unwrap();
            let campo = p.st.viaggio.carta.as_ref().unwrap().corsa.as_ref().unwrap().sospeso.as_deref() == Some("+");
            letti += campo as i32;
            let m = match v["viaggio"]["fase"].as_str() {
                Some("campo") => json!({"t": "campo", "mangia": if seme % 3 == 0 { "meta" } else { "tutti" }, "dormi": seme % 4 != 0}),
                Some("dado") => json!({"t": "fato"}),
                Some(_) => json!({"t": "riprendi"}),
                None if v["continua"] == true => json!({"t": "continua"}),
                None => json!({"t": "scegli", "i": v["opzioni"].as_array().unwrap().iter().rfind(|o| o["chiusa"].is_null()).unwrap()["i"]}),
            };
            if p.mossa(s, &m).is_err() {
                fai(&mut p, s, json!({"t": "campo", "mangia": [], "sicuro": true}));
            }
        }
        let v = &p.st.viaggio;
        (letti, json!([v.giorno, v.minuti, v.razioni, v.fame, v.cronaca, p.st.gruppo, p.st.monete]))
    };
    let mut letti = 0;
    for seme in 0..60 {
        let (a, b) = (fine(&s, seme), fine(&muta, seme));
        assert_eq!((b.0, &a.1), (0, &b.1), "{seme}");
        letti += a.0;
    }
    assert!(letti > 40, "{letti}");
}
