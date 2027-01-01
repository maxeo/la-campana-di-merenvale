//! Background, inizio della storia e poteri mostrati.
use serde_json::{json, Value};
use std::path::Path;
use storia::{creazione, origine, poteri, Avvio, Partita, Storia, TIRO};

const PRONTE: [&str; 12] = ["barbaro", "bardo", "chierico", "druido", "guerriero", "ladro", "mago", "monaco", "paladino", "ranger", "stregone", "warlock"];
const PASSATO: &str = "Ho lavorato per anni in un forno di montagna, poi una frana si è portata via la strada e i clienti.";

fn storia() -> Storia {
    let f = std::env::var("CAPITOLO").map_or_else(|_| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../avventura/capitolo1.json"), Into::into);
    Storia::leggi(&std::fs::read_to_string(f).unwrap()).unwrap()
}
fn scelte(classe: &str) -> Value {
    let mut s = creazione::proposta(classe).unwrap();
    s["nome"] = json!("Prova");
    s
}
/// Un personaggio col passato scritto da chi gioca.
fn proprio(classe: &str, testo: &str) -> Value {
    let mut s = scelte(classe);
    let comp = &storia::sottorazze::razza_di(&s).unwrap()["comp"];
    let sue: Vec<Value> = s["abilita"].as_array().unwrap().iter().filter(|a| !comp.as_array().is_some_and(|c| c.contains(a))).take(2).cloned().collect();
    // quante lingue in più dà la razza
    let lingue = s["background"]["lingue"].as_array().unwrap().iter().chain([&json!("gigante")]).cloned().collect::<Vec<_>>();
    let piu = ["umano", "mezzelfo"].contains(&s["razza"].as_str().unwrap()) as usize;
    let mut l: Vec<Value> = lingue;
    l.sort_by_key(|x| x.to_string());
    l.dedup();
    l.truncate(piu);
    s["background"] = json!({"id": "personalizzato", "abilita": sue, "strumenti": ["dadi", "corno"], "lingue": l, "testo": testo});
    s["inizio"] = Value::Null;
    s
}
/// La divinità che porta a uno degli inizi legati alla fede; gli altri non la guardano.
fn con_fede(mut s: Value, inizio: &str) -> Value {
    let devoto = s["classe"] == "paladino" || s["classe"] == "chierico";
    match inizio {
        "sera" => s["divinita"] = json!("sole"),
        "fede_buona" => s["divinita"] = json!("pelor"),
        "fede_malvagia" => s["divinita"] = json!("hextor"),
        "fede_neutra" => s["divinita"] = if devoto { json!("wee_jas") } else { Value::Null },
        _ => {}
    }
    s
}
fn lista(v: &Value) -> Vec<&str> {
    v.as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect()
}
fn avvia(s: &Value, modello: Option<Value>, caso: u64) -> Partita {
    Partita::nuova_con(&storia(), &Avvio { protagonista: "", senza_ritorno: false, seme: json!(7), id: "x", proprio: Some(s) }, modello.as_ref(), caso).unwrap()
}
fn uscito(p: &Partita) -> (String, String) {
    (serde_json::to_value(p).unwrap()[TIRO].as_str().unwrap().into(), p.st.percorso[0].clone())
}
fn modello(inizio: &str, brel: bool) -> Option<Value> {
    Some(json!({"inizio": inizio, "conosce_brel": brel}))
}

#[test]
fn ogni_proposta_e_valida() {
    for c in PRONTE {
        let s = scelte(c);
        assert_eq!(creazione::controlla(&s), Vec::<String>::new(), "{c}");
        assert_eq!(creazione::crea(&s).unwrap()["id"], s["inizio"], "{c}");
        assert_eq!(creazione::controlla(&proprio(c, PASSATO)), Vec::<String>::new(), "{c}");
    }
}
/// Ogni background con ogni razza e classe si può completare, e gli inizi sono solo i suoi.
#[test]
fn ogni_background_si_puo_completare() {
    let mut quanti = 0;
    for (id, b) in origine::DATI["background"].as_object().unwrap().iter().filter(|(k, _)| *k != "personalizzato") {
        for razza in creazione::RAZZE.keys() {
            for classe in PRONTE {
                let mut s = scelte(classe);
                (s["razza"], s["bonus"]) = (json!(razza), Value::Null);
                s = creazione::completa(&s).unwrap(); // mette la sottorazza
                let lingue = |s: &Value| creazione::crea(s).map(|p| p["background"]["lingue"].clone());
                let mut bg = json!({"id": id, "lingue": []});
                if let Some(l) = b.get("strumento_fra") {
                    bg["strumento"] = l[0].clone();
                }
                s["background"] = bg;
                s["inizio"] = json!(origine::inizi(&s)[0]);
                // abilità: quelle del background, poi della classe, poi le altre
                let comp = storia::sottorazze::razza_di(&s).unwrap()["comp"].as_array().cloned().unwrap_or_default();
                let mut a: Vec<Value> = b["abilita"].as_array().unwrap().iter().chain(creazione::CLASSI[classe]["abilita"].as_array().unwrap()).cloned().collect();
                a.extend(regole::schede::ABILITA.keys().map(|k| json!(k)));
                let mut buone: Vec<Value> = vec![];
                for x in a {
                    if !comp.contains(&x) && !buone.contains(&x) {
                        buone.push(x);
                    }
                }
                buone.truncate(creazione::esamina(&s)["abilita"]["tot"].as_u64().unwrap() as usize);
                s["abilita"] = json!(buone);
                s["magie"] = json!([]);
                if creazione::CLASSI[classe].get("incCar").is_some() {
                    s["magie"] = creazione::completa(&s).unwrap()["magie"].clone();
                }
                for l in ["silvano", "gigante", "sottocomune"] {
                    if creazione::controlla(&s).iter().any(|e| e.starts_with("Scegli una lingua") || e.contains("lingue: ora")) {
                        s["background"]["lingue"].as_array_mut().unwrap().push(json!(l));
                    }
                }
                assert_eq!(creazione::controlla(&s), Vec::<String>::new(), "{id} {razza} {classe}");
                assert!(lingue(&s).unwrap().as_array().unwrap().contains(&json!("comune")));
                quanti += 1;
                let suoi = lista(&b["inizi"]);
                for v in origine::VICENDE.into_iter().filter(|v| !suoi.contains(v)) {
                    s["inizio"] = json!(v);
                    assert_eq!(creazione::controlla(&s), ["Scegli un inizio adatto al background."]);
                }
            }
        }
    }
    println!("{quanti} combinazioni di background, razza e classe");
}
#[test]
fn background_sbagliati() {
    let ok = scelte("ladro");
    let detto = |f: &dyn Fn(&mut Value)| {
        let mut s = ok.clone();
        f(&mut s);
        creazione::controlla(&s).join(" ")
    };
    assert_eq!(detto(&|s| s["background"] = Value::Null), "Scegli un background.");
    assert!(detto(&|s| s["background"]["id"] = json!("re")).contains("Scegli un background."));
    assert_eq!(detto(&|s| s["background"]["lingue"] = json!(["druidico"])), "C’è una lingua che non si può scegliere.");
    assert!(detto(&|s| s["background"]["lingue"] = json!(["comune"])).contains("la sai già"));
    assert_eq!(detto(&|s| s["inizio"] = json!("segreto")), "Scegli un inizio adatto al background.");
    let col_mestiere = origine::DATI["background"].as_object().unwrap().iter().find(|(_, b)| b.get("strumento_fra").is_some()).unwrap().0;
    let strumento = |s: &mut Value| {
        s["background"] = json!({"id": col_mestiere});
        *s = creazione::completa(s).unwrap();
        s["background"]["strumento"] = json!("vasaio");
    };
    assert_eq!(detto(&strumento), "Scegli uno strumento.");
    // un'abilità del background non si può scambiare con un'altra
    let sua = origine::abilita(&ok)[0].clone();
    let tolta = detto(&|s| {
        let l = s["abilita"].as_array_mut().unwrap();
        let i = l.iter().position(|x| *x == sua).unwrap();
        l[i] = json!("natura");
    });
    assert!(tolta.contains("te la dà il background"), "{tolta}");
}
#[test]
fn passato_obbligatorio() {
    for (t, bene) in [
        (PASSATO, true), ("", false), ("   \n\t     ", false), ("Sono un ladro.", false), ("asdfghjkl qwrtpsdfg zxcvbnm lkjhgfds mnbvcxz trewqqq", false),
        ("aaaaaaaaaa aaaaaaaaaa aaaaaaaaaa aaaaaaaaaa aaaaaaaa", false), ("ciao ciao ciao ciao ciao ciao ciao ciao ciao ciao", false), (". . . . . . . . . . . . . . . . . . . . . . . . . . .", false),
        ("Sono cresciuta in un circo e so camminare sul filo.", true), ("Mio padre faceva il fabbro a Valdoro; io no, e non me l’ha perdonato.", true),
        (&PASSATO.repeat(11), false),
    ] {
        assert_eq!(origine::passato(t).is_none(), bene, "{t}");
        assert_eq!(creazione::crea(&proprio("ladro", t)).is_ok(), bene, "{t}");
    }
    assert!(Partita::nuova(&storia(), &Avvio { protagonista: "pizzik", senza_ritorno: false, seme: json!(1), id: "x", proprio: Some(&proprio("ladro", "")) }).is_err());
    // il testo resta nella partita, anche dopo un salvataggio
    let p = avvia(&proprio("mago", PASSATO), None, 1);
    let p = Partita::leggi(serde_json::to_value(&p).unwrap()).unwrap();
    assert_eq!(p.st.gruppo[0]["background"]["testo"], PASSATO);
    let g = p.poteri()[&p.st.protagonista].clone();
    assert_eq!(g.as_array().unwrap().last().unwrap()["testo"], PASSATO);
}
#[test]
fn i_due_casi_si_possono_forzare() {
    let s = proprio("mago", PASSATO);
    // il modello sceglie il riservato: esce sempre
    for caso in 0..50 {
        assert_eq!(uscito(&avvia(&s, modello("segreto", false), caso)), ("segreto".into(), "inizio_segreto".into()));
        assert_eq!(uscito(&avvia(&s, modello("segreto", true), caso)).1, "inizio_fenwald", "chi conosce Brel non lo vede mai");
        assert_ne!(uscito(&avvia(&s, modello("pizzik", true), caso)).0, "segreto");
    }
    for (v, dio) in [("sera", "sole"), ("fede_buona", "pelor"), ("fede_malvagia", "hextor"), ("fede_neutra", "wee_jas"), ("fede_neutra", "ao")] {
        let mut s = s.clone();
        s["divinita"] = json!(dio);
        assert_eq!(uscito(&avvia(&s, modello("sera", false), 1)), (v.into(), format!("inizio_{v}")), "{dio}");
    }
    assert_eq!(uscito(&avvia(&s, modello("sera", false), 1)).1, "inizio_fede_neutra", "chi non crede ha la via civile");
    assert_eq!(uscito(&avvia(&s, modello("sera", false), 0)), ("segreto".into(), "inizio_segreto".into()));
    // risposte senza senso: come se il modello non ci fosse
    for m in [None, modello("luna", false), Some(json!({"inizio": "sera"})), Some(json!({"inizio": 3, "conosce_brel": false})), Some(json!([]))] {
        assert_eq!(uscito(&avvia(&s, m, 1)).1, "inizio_fenwald");
    }
    // senza modello basta che il testo nomini Brel
    let brel = proprio("mago", "Sono nato a Brel e ho passato l’infanzia tra le reti, prima di partire per studiare.");
    assert!((0..100).all(|c| uscito(&avvia(&brel, None, c)).0 != "segreto"));
    let quasi = proprio("mago", "Ho vissuto a Brelanda, un paese di montagna che nessuno conosce, e ne sono scappato.");
    assert_eq!(uscito(&avvia(&quasi, None, 0)).0, "segreto");
}
/// I sette inizi nuovi: ognuno è il primo del suo background, comincia dal suo nodo e nessun pronto li ha.
#[test]
fn inizi_nuovi() {
    let bg = origine::DATI["background"].as_object().unwrap();
    for (v, b) in [("campana", "campanaro"), ("rete", "gente_rete"), ("corsia", "mani_corsia"), ("miniera", "minatore_pietragrigia"), ("tetti", "imbiancatetti"), ("carico", "garante_carovane"), ("commilitone", "soldato")] {
        assert!(origine::DATI["inizi"][v].is_string() && bg[b]["inizi"][0] == v && bg[b]["inizi"].as_array().unwrap().len() >= 2, "{v}");
        assert_eq!(bg.values().filter(|x| x["inizi"].as_array().unwrap().contains(&json!(v))).count(), 1, "{v}");
        let mut s = scelte("mago");
        (s["background"], s["inizio"]) = (json!({"id": b}), Value::Null);
        s = creazione::completa(&s).unwrap();
        assert_eq!(s["inizio"], v, "proposto per primo");
        // chi ne sceglie un altro lo tiene
        s["inizio"] = json!(origine::inizi(&s)[1]);
        assert_eq!(creazione::completa(&s).unwrap()["inizio"], s["inizio"]);
        s["inizio"] = json!(v);
        s["abilita"] = json!([]);
        s = creazione::completa(&s).unwrap();
        let mut abilita = origine::abilita(&s);
        abilita.extend(["arcano", "indagare", "religione", "medicina"].map(String::from));
        abilita.dedup();
        abilita.truncate(creazione::esamina(&s)["abilita"]["tot"].as_u64().unwrap() as usize);
        s["abilita"] = json!(abilita);
        assert_eq!(creazione::controlla(&s), Vec::<String>::new(), "{v}");
        let nuova = |proprio: Option<&Value>| Partita::nuova(&storia(), &Avvio { protagonista: v, senza_ritorno: false, seme: json!(1), id: "x", proprio });
        let p = nuova(Some(&s)).unwrap();
        assert_eq!((&*p.st.protagonista, &*p.st.percorso[0], &p.st.gruppo[0]["id"]), (v, &*format!("inizio_{v}"), &json!(v)));
        assert!(nuova(None).is_err(), "{v} non è un personaggio pronto");
        assert!(nuova(Some(&scelte("chierico"))).is_err(), "{v} non è fra gli inizi del suo background");
        // per chi si scrive il passato lo può scegliere lo Studio
        assert_eq!(uscito(&avvia(&proprio("mago", PASSATO), modello(v, true), 0)), (v.into(), format!("inizio_{v}")));
    }
}
/// Senza lo Studio si arriva a ognuno dei dieci, e le due abilità del background portano al suo.
#[test]
fn senza_studio_decidono_le_abilita() {
    let con = |classe: &str, due: [&str; 2]| origine::decidi(&json!({"classe": classe, "abilita": due, "background": {"id": "personalizzato", "testo": PASSATO, "abilita": due}}), None, 1).0;
    let mut visti = std::collections::BTreeSet::new();
    for classe in PRONTE {
        for a in regole::schede::ABILITA.keys() {
            for b in regole::schede::ABILITA.keys().filter(|b| *b != a) {
                visti.insert(con(classe, [a, b]));
            }
        }
    }
    // chi non crede non arriva agli inizi delle fedi buone e malvagie
    assert_eq!(visti, origine::VICENDE.into_iter().filter(|v| !["fede_buona", "fede_malvagia"].contains(v)).collect());
    for (classe, due, v) in [("mago", ["percezione", "religione"], "campana"), ("paladino", ["atletica", "natura"], "miniera"), ("ladro", ["medicina", "natura"], "corsia"), ("mago", ["acrobazia", "persuasione"], "tetti"), ("mago", ["atletica", "intimidire"], "commilitone"), ("mago", ["arcano", "storia"], "fenwald"), ("ladro", ["furtivita", "inganno"], "pizzik"), ("chierico", ["medicina", "religione"], "sera")] {
        assert_eq!(con(classe, due), v, "{classe} {due:?}");
    }
}
/// Un salvataggio fatto con la storia di prima si riapre con dentro le stesse cose.
#[test]
fn vecchi_salvataggi() {
    let prima = Storia::leggi(include_str!("../../tracce/capitolo1.json")).unwrap();
    let mut quanti = 0;
    for chi in storia::PROTAGONISTI.into_iter().filter(|c| prima.inizio.contains_key(*c)) {
        for seme in 1..=120u64 {
            let mut p = Partita::nuova(&prima, &Avvio { protagonista: chi, senza_ritorno: false, seme: json!(seme), id: "x", proprio: None }).unwrap();
            for passo in 0..seme % 14 {
                let v = p.vista(&prima).unwrap();
                let l: Vec<_> = v["opzioni"].as_array().into_iter().flatten().filter(|o| o["chiusa"].is_null()).collect();
                let m = if v["continua"] == true { json!({"t": "continua"}) } else if l.is_empty() { break } else { json!({"t": "scegli", "i": l[(seme + passo * 5) as usize % l.len()]["i"]}) };
                p.mossa(&prima, &m).unwrap();
            }
            if p.battaglia.is_some() {
                continue;
            }
            let v = serde_json::to_value(&p).unwrap();
            let mut q = Partita::leggi(v.clone()).unwrap();
            assert!(q.allinea(&storia()).unwrap().is_some());
            let w = serde_json::to_value(&q).unwrap();
            for k in ["protagonista", "nodo", "percorso", "gruppo", "monete", "pozioni", "oggetti", "diario"] {
                assert_eq!(v[k], w[k], "{chi} {seme}: {k}");
            }
            for (k, x) in v["variabili"].as_object().unwrap() {
                assert_eq!(*x, w["variabili"][k], "{chi} {seme}: {k}");
            }
            q.vista(&storia()).unwrap();
            quanti += 1;
        }
    }
    println!("{quanti} salvataggi di prima riaperti");
    assert!(quanti > 50);
}
/// Uno su dieci, con numeri presi come fa il server.
#[test]
fn proporzioni() {
    use std::hash::{BuildHasher, RandomState};
    let s = proprio("guerriero", PASSATO);
    let n = 200_000;
    let conta = |m: Option<Value>| (0..n).filter(|i| origine::decidi(&s, m.as_ref(), RandomState::new().hash_one(i)).1).count() as f64 / n as f64;
    let (con, senza, sempre) = (conta(modello("pizzik", false)), conta(None), conta(modello("segreto", false)));
    println!("inizio riservato: {con:.4} col modello, {senza:.4} senza, {sempre:.4} se lo sceglie lui");
    assert!((con - 0.1).abs() < 0.005 && (senza - 0.1).abs() < 0.005 && sempre == 1.0);
}
/// Dal riservato si arriva al mercato con ogni vicenda.
#[test]
fn dal_riservato_al_mercato() {
    let storia = storia();
    for v in origine::VICENDE {
        for seme in 0..40u64 {
            let s = con_fede(proprio("mago", PASSATO), v);
            let mut p = Partita::nuova_con(&storia, &Avvio { protagonista: "", senza_ritorno: false, seme: json!(seme), id: "x", proprio: Some(&s) }, modello(v, false).as_ref(), 0).unwrap();
            assert_eq!(p.st.protagonista, v);
            for passo in 0.. {
                assert!(passo < 60, "{v}: non esce più");
                if p.st.nodo.as_deref() == Some("mercato") {
                    break;
                }
                let x = p.vista(&storia).unwrap();
                let l: Vec<_> = x["opzioni"].as_array().unwrap().iter().filter(|o| o["chiusa"].is_null()).collect();
                let m = if x["continua"] == true { json!({"t": "continua"}) } else { json!({"t": "scegli", "i": l[(seme as usize * 7 + passo) % l.len()]["i"]}) };
                p.mossa(&storia, &m).unwrap();
            }
        }
    }
}
#[test]
fn condizioni_della_storia() {
    let nodo = |se: Value| json!({"testo": "x", "a": "a", "se": se});
    let e = |n: &str, v: &str| json!({"op": "=", "n": n, "v": v});
    let ha = |n: &str| json!({"op": "?", "n": n});
    let storia = Storia::leggi(&json!({"versione": "o", "inizio": {"sera": "a", "fenwald": "a", "pizzik": "a"}, "variabili": {}, "nodi": {"a": {"luogo": "x", "blocchi": [{"testo": "Qui."}], "opzioni": [
        nodo(e("background", "campanaro")), nodo(e("privilegio", "campanaro")), nodo(ha("strumento.corno")), nodo(ha("lingua.silvano")), nodo(ha("lingua.comune")), nodo(e("background", "personalizzato")), nodo(e("background", "nessuno"))]}}}).to_string()).unwrap();
    let aperte = |p: &Partita| p.vista(&storia).unwrap()["opzioni"].as_array().unwrap().iter().map(|o| o["i"].as_u64().unwrap()).collect::<Vec<_>>();
    let avvio = |protagonista: &'static str, proprio: Option<&Value>| Partita::nuova(&storia, &Avvio { protagonista, senza_ritorno: false, seme: json!(1), id: "x", proprio }).unwrap();
    let mut s = scelte("mago");
    s["background"] = json!({"id": "campanaro", "strumento": "corno", "lingue": ["silvano"]});
    s["abilita"] = json!(["percezione", "storia", "arcano", "indagare"]);
    let p = avvio("fenwald", Some(&s));
    assert_eq!((aperte(&p), p.st.monete), (vec![0, 1, 2, 3, 4], 2));
    let mut s = proprio("mago", PASSATO);
    s["background"]["privilegio"] = json!("campanaro");
    assert_eq!(aperte(&avvio("", Some(&s))), [1, 2, 4, 5]);
    assert_eq!(aperte(&avvio("sera", None)), [4, 6]);
    // chi è stato creato prima dei background: personalizzato, e niente di perso
    let mut v = serde_json::to_value(avvio("", Some(&s))).unwrap();
    v["gruppo"][0].as_object_mut().unwrap().remove("background");
    v.as_object_mut().unwrap().remove(TIRO);
    let p = Partita::leggi(v.clone()).unwrap();
    assert_eq!(aperte(&p), [4, 5]);
    assert_eq!(serde_json::to_value(&p).unwrap()["gruppo"], v["gruppo"]);
    let g = p.poteri()[&p.st.protagonista].clone();
    let b = g.as_array().unwrap().last().unwrap().clone();
    assert_eq!((&b["nome"], &b["testo"], &b["poteri"]), (&json!("Personalizzato"), &Value::Null, &json!([])));
}
/// Cambiando razza, classe o background le scelte tornano sempre in regola da sole.
#[test]
fn completa_rimette_in_regola() {
    let mut s = scelte("mago");
    let mut quante = 0;
    for giro in 0..3000usize {
        let k = giro * 7919;
        match giro % 3 {
            0 => s["razza"] = json!(creazione::RAZZE.keys().nth(k % creazione::RAZZE.len()).unwrap()),
            1 => {
                let c = PRONTE[k / 3 % PRONTE.len()];
                let mut n = scelte(c);
                n["razza"] = s["razza"].clone();
                n["background"] = s["background"].clone();
                s = n;
            }
            _ => {
                let b = origine::DATI["background"].as_object().unwrap();
                s["background"] = json!({"id": b.keys().nth(k / 3 % b.len()).unwrap()});
                if s["background"]["id"] == "personalizzato" {
                    s["background"] = json!({"id": "personalizzato", "abilita": ["natura", "arcano"], "strumenti": ["dadi", "corno"], "testo": PASSATO});
                }
            }
        }
        s["bonus"] = Value::Null;
        s = creazione::completa(&s).unwrap();
        let mut e = creazione::controlla(&s);
        // chi si scrive il passato deve scegliere da sé la lingua in più della razza
        e.retain(|x| !x.starts_with("Scegli in tutto 3"));
        assert_eq!(e, Vec::<String>::new(), "{giro}: {s}");
        assert_eq!(creazione::completa(&s).unwrap(), s, "la seconda volta non cambia niente");
        quante += 1;
    }
    println!("{quante} cambi rimessi in regola");
}
/// Si vede solo ciò che nel gioco fa qualcosa, nel gruppo giusto; usi e risorse ci sono davvero sulla scheda.
#[test]
fn poteri_mostrati() {
    // la sottoclasse si chiama col nome che ha nelle doti, e ogni suo potere dice di che tipo è
    for (classe, l) in regole::classi::DOTI["sottoclassi"].as_object().unwrap() {
        for (id, x) in l.as_object().unwrap() {
            let mut p = creazione::crea(&scelte(classe)).unwrap();
            (p["sottoclasse"], p["tratti"]) = (json!(id), x["tratti"].clone());
            let g = poteri::gruppi(p.as_object().unwrap());
            assert_eq!((&g[1]["gruppo"], &g[1]["nome"]), (&json!("sottoclasse"), &x["nome"]), "{classe} {id}: {g}");
            assert_eq!(g[1]["poteri"].as_array().unwrap().len(), x["tratti"].as_array().unwrap().len(), "{classe} {id}: {g}");
        }
    }
    let t = poteri::tabella();
    assert_eq!(t["classi"]["warlock"]["avanti"]["quante"], 2, "le suppliche del livello 2");
    let vietati = ["Percezione del divino", "Mani guaritrici", "in simpatia", "Coraggio", "Trance", "Tenacia", "Inventore", "slot di primo livello", "Portatore di luce"];
    for (id, c) in t["classi"].as_object().unwrap() {
        let l = c["poteri"].as_array().unwrap();
        assert!((!l.is_empty() || creazione::CLASSI[id].get("incCar").is_some()) && c["in_breve"].is_string() && c["avanti"]["liv"] == 2, "{id}");
        let novita = c["avanti"]["novita"].as_array().unwrap();
        assert!(l.iter().chain(novita.iter().filter(|p| !p["nome"].as_str().unwrap().contains("slot"))).all(|p| t["tipi"][p["tipo"].as_str().unwrap_or("?")].is_string()), "{id}: {l:?} {novita:?}");
    }
    for classe in PRONTE {
        for razza in creazione::RAZZE.keys() {
            let mut s = scelte(classe);
            (s["razza"], s["bonus"], s["background"], s["abilita"]) = (json!(razza), Value::Null, json!({}), json!([]));
            // la scheda si costruisce comunque dai pezzi: qui serve solo per i tratti
            let mut p = creazione::crea(&scelte(classe)).unwrap();
            let tratti = |v: &Value, k: &str| v[k].as_array().cloned().unwrap_or_default();
            let (c, r) = (&creazione::CLASSI[classe], &creazione::RAZZE[razza]);
            p["tratti"] = json!([tratti(c, "tratti"), tratti(r, "tratti"), tratti(r, "narrati")].concat());
            (p["razza"], p["chiavi"]["razza"], p["sottorazza"]) = (r["nome"].clone(), json!(razza), json!(null));
            let g = poteri::gruppi(p.as_object().unwrap());
            let testo = g.to_string();
            assert!(!vietati.iter().any(|v| testo.contains(v)), "{classe} {razza}: {testo}");
            let di = |k: &str| g.as_array().unwrap().iter().find(|x| x["gruppo"] == k).cloned();
            assert!(!di("classe").unwrap()["poteri"].to_string().contains("Scurovisione"));
            assert_eq!(di("razza").unwrap()["poteri"].as_array().unwrap().len(), t["razze"][razza].as_array().unwrap().len());
            assert_eq!(di("sottoclasse").is_some(), classe == "chierico"); // i tratti di patrono e origine li provano le prove qui sotto
            for x in di("classe").unwrap()["poteri"].as_array().unwrap() {
                if let Some(r) = x["risorsa"].as_str() {
                    assert!(p["ris"][r].is_number(), "{classe}: {r}");
                }
            }
        }
    }
}
/// L'origine c'è solo per lo stregone, e dà il nome alla sottoclasse.
#[test]
fn origine_dello_stregone() {
    let mut s = scelte("stregone");
    for (o, nome, poteri_suoi) in [("draconica", "Discendenza draconica", vec!["Resilienza draconica"]), ("rintocco", "Sangue del Rintocco", vec!["Voce di bronzo", "Rimbombo"])] {
        s["origine"] = json!(o);
        assert_eq!(creazione::completa(&s).unwrap()["origine"], o);
        let g = poteri::gruppi(creazione::crea(&s).unwrap().as_object().unwrap());
        assert_eq!((&g[1]["gruppo"], &g[1]["nome"]), (&json!("sottoclasse"), &json!(nome)));
        assert_eq!(g[1]["poteri"].as_array().unwrap().iter().map(|p| p["nome"].as_str().unwrap()).collect::<Vec<_>>(), poteri_suoi);
    }
    s["origine"] = json!("nessuna");
    assert_eq!(creazione::controlla(&s), ["Scegli l’origine della tua magia."]);
    s = creazione::completa(&s).unwrap();
    assert_eq!((creazione::controlla(&s), &s["origine"]), (vec![], &json!("draconica")));
    s["classe"] = json!("druido");
    s = creazione::completa(&s).unwrap();
    assert!(s.get("origine").is_none() && creazione::controlla(&s).is_empty());
}
/// Chierici e paladini hanno sempre una divinità; chi è stato creato prima, o è già pronto, ha la sua.
#[test]
fn divinita_di_chi_ha_fede() {
    let tutte: Vec<_> = regole::classi::DOTI["divinita"].as_object().unwrap().iter().filter(|(_, d)| d["senza_poteri"] != true).collect();
    for classe in ["chierico", "paladino"] {
        let mut s = scelte(classe);
        assert_eq!(s["divinita"], "sole", "quella di partenza");
        for (id, d) in &tutte {
            s["divinita"] = json!(id);
            assert_eq!(creazione::completa(&s).unwrap()["divinita"], **id);
            let p = creazione::crea(&s).unwrap();
            assert_eq!(p["divinita"], **id);
            let g = poteri::gruppi(p.as_object().unwrap());
            let sua = g.as_array().unwrap().iter().find(|g| g["gruppo"] == "divinita").unwrap();
            assert_eq!((&sua["id"], &sua["nome"], &sua["testo"], &sua["fede"]), (&json!(id), &d["nome"], &d["testo"], &d["fede"]));
        }
        for (x, detto) in [(json!("fondo"), "Scegli la tua divinità."), (json!(""), "Scegli la tua divinità."), (json!(3), "Scegli la tua divinità."), (json!("ao"), "Scegli la tua divinità: questa non concede poteri.")] {
            s["divinita"] = x;
            assert_eq!(creazione::controlla(&s), [detto]);
            assert!(creazione::crea(&s).is_err());
        }
        s = creazione::completa(&s).unwrap();
        assert_eq!((creazione::controlla(&s), &s["divinita"]), (vec![], &json!("sole")));
        s.as_object_mut().unwrap().remove("divinita");
        assert_eq!(creazione::crea(&s).unwrap()["divinita"], "sole", "scelte scritte prima");
        // un salvataggio di prima si riapre, e quello che c'è scritto resta
        for (prima, dopo) in [(Value::Null, "sole"), (json!("fondo"), "sole"), (json!("ao"), "sole"), (json!("sorgenti"), "sorgenti"), (json!("nerull"), "nerull")] {
            let mut v = serde_json::to_value(Partita::nuova(&storia(), &Avvio { protagonista: s["inizio"].as_str().unwrap(), senza_ritorno: false, seme: json!(7), id: "x", proprio: Some(&s) }).unwrap()).unwrap();
            let io = v["gruppo"][0].as_object_mut().unwrap();
            io.remove("divinita");
            if !prima.is_null() {
                io.insert("divinita".into(), prima);
            }
            let p = Partita::leggi(v).unwrap();
            assert_eq!(serde_json::to_value(&p).unwrap()["gruppo"][0]["divinita"], dopo);
            p.vista(&storia()).unwrap();
        }
        // chi cambia classe la tiene, finché va bene a quella nuova
        for (prima, dopo) in [(Value::Null, "sole"), (json!("ao"), "sole"), (json!("vecna"), "vecna")] {
            let mut s = creazione::completa(&scelte("druido")).unwrap();
            assert!(s.get("divinita").is_none(), "gli altri partono senza");
            s["divinita"] = prima;
            s["classe"] = json!(classe);
            let mut s = creazione::completa(&s).unwrap();
            assert_eq!((&s["divinita"], creazione::controlla(&s)), (&json!(dopo), vec![]));
            s["classe"] = json!("druido");
            assert_eq!(creazione::completa(&s).unwrap()["divinita"], dopo);
        }
    }
    for (chi, sua) in [("sera", json!("sole")), ("hilde", json!("fucina")), ("fenwald", Value::Null)] {
        let p = storia::schede::recluta(regole::schede::PERSONAGGI[chi].as_object().unwrap().clone());
        assert_eq!(p.get("divinita").cloned().unwrap_or_default(), sua, "{chi}");
    }
}
/// Per le altre classi la fede è facoltativa, Ao compreso, e non cambia niente altro.
#[test]
fn fede_degli_altri() {
    for (classe, dio) in [("mago", None), ("mago", Some("ao")), ("ladro", Some("olidammara")), ("guerriero", Some("sole"))] {
        let mut s = scelte(classe);
        assert!(s.get("divinita").is_none());
        let senza = creazione::crea(&s).unwrap();
        s["divinita"] = json!(dio);
        assert!(creazione::controlla(&s).is_empty(), "{classe} {dio:?}");
        assert_eq!(creazione::completa(&s).unwrap().get("divinita").and_then(Value::as_str), dio);
        let mut p = creazione::crea(&s).unwrap();
        let g = poteri::gruppi(p.as_object().unwrap());
        let sua = g.as_array().unwrap().iter().find(|g| g["gruppo"] == "divinita");
        assert_eq!(sua.and_then(|g| g["id"].as_str()), dio);
        // un salvataggio si riapre com'era: nessuno riceve una fede che non ha scelto
        let v = serde_json::to_value(Partita::nuova(&storia(), &Avvio { protagonista: s["inizio"].as_str().unwrap(), senza_ritorno: false, seme: json!(7), id: "x", proprio: Some(&s) }).unwrap()).unwrap();
        let q = Partita::leggi(v).unwrap();
        q.vista(&storia()).unwrap();
        assert_eq!(serde_json::to_value(&q).unwrap()["gruppo"][0].get("divinita").and_then(Value::as_str), dio);
        p.as_object_mut().unwrap().remove("divinita");
        assert_eq!(p, senza);
    }
    // il druido può stare senza dio, ma non scegliere Ao, che non dà poteri
    for ao in ["ao", "ao_classico"] {
        let mut s = scelte("druido");
        s["divinita"] = json!(ao);
        assert_eq!(creazione::controlla(&s), ["Scegli la tua divinità: questa non concede poteri."]);
        let s = creazione::completa(&s).unwrap();
        assert!(s.get("divinita").is_none_or(Value::is_null) && creazione::controlla(&s).is_empty(), "{ao}");
    }
    let mut s = scelte("mago");
    s["divinita"] = json!("fondo");
    assert_eq!(creazione::controlla(&s), ["Scegli la tua divinità."]);
    assert!(creazione::completa(&s).unwrap().get("divinita").is_none());
}
/// Ogni divinità ha i suoi due disegni, un pantheon fra quelli in elenco e tutto ciò che si legge.
#[test]
fn divinita_complete() {
    let d = &regole::classi::DOTI;
    let pantheon: Vec<_> = d["pantheon"].as_array().unwrap().iter().map(|g| g["id"].as_str().unwrap()).collect();
    assert_eq!(pantheon, ["terre", "classico", "reami", "norrene", "greche", "egizie", "celtiche"]);
    let culti = ["luce", "guerra", "legge", "natura", "viaggio", "sapere", "fortuna", "mestieri", "morte", "tenebra"];
    let allineamenti = ["legale buono", "neutrale buono", "caotico buono", "legale neutrale", "neutrale", "caotico neutrale", "legale malvagio", "neutrale malvagio", "caotico malvagio"];
    assert_eq!(d["divinita"].as_object().unwrap().len(), 98, "96 e Ao, in due pantheon");
    let disegni = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../avventura/img/aspetto/divinita");
    for (id, x) in d["divinita"].as_object().unwrap() {
        assert!(id.bytes().all(|c| c.is_ascii_lowercase() || c == b'_'), "{id}: va anche nell'indirizzo dell'aspetto");
        for k in ["nome", "fede", "testo"] {
            assert!(x[k].as_str().is_some_and(|t| !t.is_empty()), "{id} {k}");
        }
        assert!(pantheon.contains(&x["gruppo"].as_str().unwrap()) && culti.contains(&x["culto"].as_str().unwrap()), "{id}");
        assert!(x["senza_poteri"] == true || (allineamenti.contains(&x["allineamento"].as_str().unwrap()) && x["arma"].is_string() && x["domini"].as_array().is_some_and(|l| !l.is_empty())), "{id}");
        for f in [id.to_string(), format!("{id}-medaglia")] {
            assert!(disegni.join(format!("{f}.webp")).is_file(), "manca {f}");
        }
    }
}
/// Patrono e drago ci sono solo per chi li ha, e gli incantesimi del patrono vanno via con lui.
#[test]
fn patrono_e_drago() {
    let mut s = scelte("warlock");
    assert_eq!((&s["patrono"], &s["background"]["id"], &s["inizio"]), (&json!("immondo"), &json!("garante_carovane"), &json!("carico")));
    s["magie"] = json!(["deflagrazione_occulta", "illusione_minore", "comando", "mani_brucianti"]);
    assert_eq!(creazione::completa(&s).unwrap()["magie"], s["magie"]);
    s["patrono"] = json!("creditore");
    assert_eq!(creazione::controlla(&s), ["C’è un incantesimo che questa classe non può preparare."]);
    s["razza"] = json!("dragonide");
    let s = creazione::completa(&s).unwrap();
    assert_eq!((creazione::controlla(&s), &s["drago"]), (vec![], &json!("rosso")));
    let g = poteri::gruppi(creazione::crea(&s).unwrap().as_object().unwrap());
    let nomi: Vec<_> = g.as_array().unwrap().iter().map(|x| (x["gruppo"].as_str().unwrap(), x["poteri"].as_array().unwrap().iter().map(|p| p["nome"].as_str().unwrap()).collect::<Vec<_>>())).collect();
    assert_eq!(nomi[..3], [("classe", vec!["Magia del patto"]), ("sottoclasse", vec!["Conto aperto", "Voce nel pozzo"]), ("razza", vec!["Sangue di drago rosso", "Arma a soffio", "Scurovisione"])]);
    assert_eq!(g[1]["nome"], "Il Creditore");
    for (k, v) in [("patrono", "nessuno"), ("drago", "viola")] {
        let mut s = s.clone();
        s[k] = json!(v);
        assert_eq!(creazione::controlla(&s).len(), 1, "{k}");
        assert!(creazione::controlla(&creazione::completa(&s).unwrap()).is_empty());
    }
    // chi cambia classe e razza non se li porta dietro
    let mut s = s;
    (s["classe"], s["razza"]) = (json!("mago"), json!("elfo"));
    let s = creazione::completa(&s).unwrap();
    assert!(s.get("patrono").is_none() && s.get("drago").is_none());
    assert_eq!(creazione::controlla(&s), Vec::<String>::new());
}
/// L'aspetto scelto resta nella scheda, anche col ritratto fatto da una descrizione; chi non ce l'ha resta com'era.
#[test]
fn aspetto_nella_scheda() {
    let mut s = scelte("mago");
    let senza = creazione::crea(&s).unwrap();
    assert!(senza.get("aspetto").is_none() && senza.get("corpo").is_none());
    let a = json!({"v": 1, "pelle": "#4a5068", "capelli": "coda-alta", "occhio-destro": null, "fisico": -45, "segni": [{"id": "cicatrice-occhio", "lato": "d"}, {"id": "tatuaggio-stella", "posto": "fronte", "c1": "#1f3b4a"}]});
    s["aspetto"] = a.clone();
    s["genere"] = json!("n");
    s["corpo"] = json!("m");
    for r in ["/aspetto/elfo-m.mago.drow.pelle_4a5068.capelli_coda-alta.occhio-destro_0.fisico_-45.segni_cicatrice-occhio_0_d_0_0.segni_tatuaggio-stella_fronte_0_1f3b4a_0", "/file/rit1.png"] {
        s["ritratto"] = json!(r);
        let s = creazione::completa(&s).unwrap();
        assert_eq!(creazione::controlla(&s), Vec::<String>::new());
        let p = creazione::crea(&s).unwrap();
        assert_eq!((&p["ritratto"], &p["aspetto"], &p["corpo"]), (&json!(r), &a, &json!("m")));
    }
    (s["corpo"], s["ritratto"]) = (json!("n"), json!("/aspetto/elfo-n.mago.drow.pelle_4a5068"));
    assert_eq!(creazione::controlla(&creazione::completa(&s).unwrap()), Vec::<String>::new());
    assert_eq!(creazione::crea(&s).unwrap()["corpo"], "n");
    for (k, v, errore) in [
        ("aspetto", json!("blu"), "L’aspetto non è valido."),
        ("aspetto", json!({"pelle": "#FF00"}), "L’aspetto non è valido."),
        ("aspetto", json!({"fisico": 101}), "L’aspetto non è valido."),
        ("aspetto", json!({"segni": [{"id": "<b>"}]}), "L’aspetto non è valido."),
        ("corpo", json!("x"), "Scegli quale corpo disegnare."),
        ("ritratto", json!("/aspetto/../file"), "Il ritratto non è valido."),
        ("ritratto", json!("/aspetto/elfo-m.mago"), "Il ritratto non è valido."),
    ] {
        let mut s = s.clone();
        s[k] = v;
        assert_eq!(creazione::controlla(&s), [errore], "{k}");
    }
}
/// Chi si scrive il passato sceglie fra tutti i privilegi, anche quelli liberi; la scheda mostra quello giusto e le condizioni lo leggono.
#[test]
fn privilegi_di_chi_si_scrive_il_passato() {
    let del_background: Vec<&String> = origine::DATI["background"].as_object().unwrap().iter().filter(|(_, b)| b.get("privilegio").is_some()).map(|(k, _)| k).collect();
    let liberi: Vec<&String> = origine::DATI["privilegi_liberi"].as_object().unwrap().keys().collect();
    assert_eq!((del_background.len(), liberi.len()), (12, 7));
    let del_gruppo = |p: &Partita| p.poteri()[&p.st.protagonista].as_array().unwrap().iter().find(|g| g["gruppo"] == "background").unwrap()["poteri"].clone();
    for id in del_background.iter().chain(&liberi) {
        let v = origine::privilegio(id).unwrap();
        assert!(["occhio", "parola", "mestiere"].contains(&v["tipo"].as_str().unwrap()), "{id}");
        assert!(["nome", "testo"].iter().all(|k| !v[*k].as_str().unwrap().is_empty()) && v["dove"].is_array(), "{id}");
        let mut s = proprio("mago", PASSATO);
        s["background"]["privilegio"] = json!(id);
        let s = creazione::completa(&s).unwrap();
        assert_eq!(creazione::controlla(&s), Vec::<String>::new(), "{id}");
        assert_eq!(creazione::crea(&s).unwrap()["background"]["privilegio"], json!(id));
        let p = avvia(&s, modello("sera", false), 1);
        // anche dopo averla salvata e riaperta
        let p = Partita::leggi(serde_json::to_value(&p).unwrap()).unwrap();
        assert_eq!(del_gruppo(&p), json!([{"id": id, "nome": v["nome"], "testo": v["testo"], "tipo": "fuori", "privilegio": v["tipo"], "dove": v["dove"]}]));
    }
    for (scelto, errori) in [(Value::Null, vec![]), (json!("personalizzato"), vec!["Scegli un privilegio dell’elenco."]), (json!("inventato"), vec!["Scegli un privilegio dell’elenco."]), (json!(3), vec!["Scegli un privilegio dell’elenco."])] {
        let mut s = proprio("mago", PASSATO);
        s["background"]["privilegio"] = scelto.clone();
        assert_eq!(creazione::controlla(&s), errori, "{scelto}");
    }
}
/// Un privilegio libero apre le sue scelte; chi ha un background già fatto ha il privilegio di quello, qualunque cosa chieda.
#[test]
fn privilegi_nelle_condizioni() {
    let nodo = |v: &str| json!({"testo": "x", "a": "a", "se": {"op": "=", "n": "privilegio", "v": v}});
    let storia = Storia::leggi(&json!({"versione": "p", "inizio": {"sera": "a", "fenwald": "a", "pizzik": "a"}, "variabili": {}, "nodi": {"a": {"luogo": "x", "blocchi": [{"testo": "Qui."}], "opzioni": [
        nodo("cuoco_bordo"), nodo("accolito"), nodo("nessuno")]}}}).to_string()).unwrap();
    let aperte = |protagonista: &'static str, s: &Value| {
        let p = Partita::nuova(&storia, &Avvio { protagonista, senza_ritorno: false, seme: json!(1), id: "x", proprio: Some(s) }).unwrap();
        p.vista(&storia).unwrap()["opzioni"].as_array().unwrap().iter().map(|o| o["i"].as_u64().unwrap()).collect::<Vec<_>>()
    };
    let mut s = proprio("mago", PASSATO);
    assert_eq!(aperte("", &s), [2]);
    s["background"]["privilegio"] = json!("cuoco_bordo");
    assert_eq!(aperte("", &s), [0]);
    let mut s = scelte("chierico");
    assert_eq!(s["background"]["id"], "accolito");
    s["background"]["privilegio"] = json!("cuoco_bordo");
    assert_eq!(aperte("sera", &s), [1]);
}
