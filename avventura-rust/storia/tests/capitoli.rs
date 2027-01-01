//! Gioca la storia intera, dal primo capitolo alla fine del terzo: i pronti, Kaelos, i ruoli dei creati, tutte le classi, i compagni morti e chi non ha Kaelos.
use regole::schede::Scheda;
use regole::{Fase, Rng};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use storia::{creazione, origine, Avvio, Partita, Storia};

fn storia() -> Storia {
    let f = std::env::var("CAPITOLO").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../avventura/capitolo1.json").into());
    Storia::leggi(&std::fs::read_to_string(f).unwrap()).unwrap()
}
/// Le scelte di un passaggio di livello, a caso fra quelle offerte.
fn cresce(l: &Value, r: &mut Rng) -> Value {
    let Some(gruppi) = l["gruppi"].as_array() else {
        let primi = |v: &Value, n: &Value| -> Vec<Value> { v.as_array().unwrap().iter().take(n.as_u64().unwrap() as usize).map(|x| x.get("id").unwrap_or(x).clone()).collect() };
        if l["quante"].is_u64() {
            return json!({"t": "livello", "scelte": primi(&l["scelte"], &l["quante"]), "incantesimi": primi(&l["incantesimi"]["elenco"], &l["incantesimi"]["quanti"])});
        }
        return if l["scelte"].as_array().is_some_and(|l| !l.is_empty()) { json!({"t": "livello", "scelta": l["scelte"][0]["id"]}) } else { json!({"t": "continua"}) };
    };
    let mut m = json!({"t": if gruppi.is_empty() { "continua" } else { "livello" }});
    for g in gruppi {
        if g["se"].is_array() && !m[g["se"][0].as_str().unwrap()].as_array().is_some_and(|l| l.contains(&g["se"][1])) {
            continue;
        }
        let mut voci: Vec<&Value> = g["voci"].as_array().unwrap().iter().filter(|v| v["serve"] != true || m["abilita"].as_array().is_some_and(|l| l.contains(&v["id"]))).collect();
        let presi: Vec<Value> = (0..g["quanti"].as_u64().unwrap()).map(|_| voci.remove(r.dado(voci.len() as i32) as usize - 1)["id"].clone()).collect();
        m[g["id"].as_str().unwrap()] = json!(presi);
    }
    m
}
/// Scene che legge solo chi gioca Kaelos.
const DI_KAELOS: [&str; 2] = ["sp_garanzia", "sp_soldo"];
/// Scene che si leggono solo se alla fontana è morto un bambino: le percorre `lutto`.
const DEL_LUTTO: [&str; 3] = ["sp_funerale", "sp_negata", "sp_tardi"];
/// Chi muore alla fontana, se si resta al funerale e che cosa si fa quando la barca è negata.
#[derive(Clone, Copy)]
struct Lutto {
    morti: &'static [&'static str],
    funerale: bool,
    uscita: usize,
}
#[derive(Default)]
struct Conto {
    lutto: Option<Lutto>,
    nodi: BTreeSet<String>,
    cose: BTreeMap<String, i32>,
}
impl Conto {
    fn uno(&mut self, k: impl Into<String>) {
        *self.cose.entry(k.into()).or_insert(0) += 1;
    }
}
fn segreti(s: &Storia) -> BTreeSet<&String> {
    s.nodi.iter().filter(|(k, _)| k.starts_with("segreto")).map(|(k, _)| k).collect()
}
fn esito_voluto(mappa: &str, seme: i64) -> Option<&'static str> {
    match (mappa, seme % 7) {
        ("vicolo" | "grata" | "binari" | "pozzo", 1) => Some("persa"),
        ("vicolo" | "grata" | "binari" | "pozzo", 2) => Some("fuga"),
        ("strada_lupi" | "strada_banditi" | "campo_ossa", 1) => Some("persa"),
        ("strada_lupi" | "strada_banditi" | "campo_ossa", 2) => Some("fuga"),
        ("binari", 3) => Some("sbarra"),
        ("binari", 4) => Some("appello"),
        ("pozzo", 3 | 4) => Some("ruota"),
        _ => None,
    }
}
/// Una destinazione e una strada a caso fra quelle aperte; dopo un incontro si va avanti, e ogni tanto si torna indietro.
fn sulla_carta(v: &Value, r: &mut Rng, conto: &mut Conto) -> Value {
    if v["fase"] == "dado" {
        conto.uno("tiri del fato");
        return json!({"t": "fato"});
    }
    if v["fase"] == "campo" {
        // quasi sempre si mangia e si dorme; ogni tanto si divide, si digiuna o si tira dritto
        let basta = v["campo"]["cibo"].as_i64().unwrap() >= v["cibo"]["persone"].as_i64().unwrap();
        let mangia = match r.dado(10) {
            1 => json!("meta"),
            2 => json!([]),
            _ if basta => json!("tutti"),
            _ => json!([]),
        };
        let mangia = if mangia == "meta" && v["campo"]["cibo"].as_i64().unwrap() * 2 < v["cibo"]["persone"].as_i64().unwrap() { json!([]) } else { mangia };
        let dormi = r.dado(8) > 1;
        conto.uno(if dormi { "notti al campo" } else { "notti in piedi" });
        return json!({"t": "campo", "mangia": mangia, "dormi": dormi, "sicuro": true});
    }
    if v["fase"] == "fermo" {
        return if !v["indietro"].is_null() && r.dado(8) == 1 {
            conto.uno("torna sui suoi passi");
            json!({"t": "rientra"})
        } else {
            json!({"t": "riprendi"})
        };
    }
    let caso = |l: &Value, r: &mut Rng| l.as_array().filter(|l| !l.is_empty()).map(|l| l[r.dado(l.len() as i32) as usize - 1].clone());
    let m = caso(&v["mete"], r).expect("la carta non ha destinazioni");
    let s = caso(&m["strade"], r).expect("destinazione senza strade");
    conto.uno(format!("via {}", s["via"].as_str().unwrap()));
    json!({"t": "parti", "verso": m["verso"], "via": s["via"], "forzata": !s["forzata"].is_null() && r.dado(4) == 1})
}
/// Fino alla fine del terzo capitolo, o alla morte di chi gioca.
fn fino_in_fondo(s: &Storia, mut p: Partita, dove: &str, seme: i64, conto: &mut Conto) -> Partita {
    let mut r = Rng { s: (seme * 7919 + 13) as _ };
    let mio = p.st.protagonista.clone();
    let (mut capitolo, mut prima, mut lutto) = (1, 0, false);
    let mut da = String::new();
    for n in 0.. {
        assert!(n < 20_000, "{dove}: non finisce, è a {:?}", p.st.nodo);
        if n > 19_990 {
            if let Some(b) = &p.battaglia {
                let tocca = b.attivo().map(|u| b.unita[u].id.to_string());
                println!("round {} tocca a {tocca:?}: {:?}; {:?}", b.round, b.unita.iter().map(|u| (u.id.to_string(), u.pf, u.pos)).collect::<Vec<_>>(), b.decidi());
            }
        }
        if p.battaglia.is_some() {
            conto.nodi.extend(p.st.nodo.clone());
            // a caso si vince quasi sempre: ogni tanto si perde, ci si ritira o si finisce in un altro modo, per leggere anche quelle strade
            let b = p.battaglia.as_mut().unwrap();
            if let Some(l) = conto.lutto.filter(|_| b.id.as_deref() == Some("fontana") && b.esito.is_none()) {
                for u in b.unita.iter_mut().filter(|u| l.morti.contains(&&*u.id)) {
                    (u.ferita, u.morto, u.via) = (Some(true), Some(true), Some(true));
                }
                b.esito = Some("vinta".into());
            }
            if let Some(e) = esito_voluto(b.id.as_deref().unwrap_or(""), seme).filter(|_| b.esito.is_none()) {
                b.esito = Some(e.into());
            }
            let m = {
                let b = p.battaglia.as_ref().unwrap();
                match () {
                    _ if b.esito.is_some() => {
                        conto.uno(format!("{} {}", b.id.as_deref().unwrap_or(""), b.esito.as_deref().unwrap()));
                        json!({"t": "chiudi_battaglia"})
                    }
                    _ if b.fase == Fase::Esplora => json!({"t": "battaglia", "az": {"t": "esci"}}),
                    _ if b.attivo().is_some_and(|u| *b.unita[u].id != *mio || !b.unita[u].vivo() || b.unita[u].cond.dorme()) => json!({"t": "automatico", "blocco": true}),
                    _ => json!({"t": "battaglia", "az": b.decidi()}),
                }
            };
            let e = p.mossa(s, &m).or_else(|_| p.mossa(s, &json!({"t": "battaglia", "az": {"t": "fine"}})));
            assert!(e.is_ok(), "{dove}: {m}: {e:?} in {:?}", p.st.nodo);
            continue;
        }
        let nodo = p.st.nodo.clone().unwrap();
        conto.nodi.insert(nodo.clone());
        if da == "sp_negata" && nodo != da {
            conto.uno(format!("barca negata, poi {nodo}"));
        }
        da.clone_from(&nodo);
        if n % 9 == 0 {
            let v = serde_json::to_value(&p).unwrap();
            p = Partita::leggi(v.clone()).unwrap();
            assert_eq!(serde_json::to_value(&p).unwrap(), v, "{dove}");
        }
        let v = p.vista(s).unwrap();
        if let Some(c) = v["capitolo"]["n"].as_i64() {
            if c != capitolo {
                assert_eq!(c, capitolo + 1, "{dove}");
                capitolo = c;
                conto.uno(format!("capitolo {c}"));
                // ogni tanto fra un capitolo e l'altro i compagni sono morti: in «Senza ritorno» la storia va avanti con chi resta
                if p.st.senza_ritorno && seme % 2 == 0 && p.st.gruppo.len() > 1 {
                    if seme % 4 == 0 { p.st.gruppo.retain(|g| g["id"] == mio.as_str()) } else { p.st.gruppo.truncate(if c == 2 { 2 } else { 1 }) }
                    lutto = true;
                }
            }
        }
        if let Some(f) = v["finito"].as_i64() {
            assert!(!v["epilogo"].as_array().unwrap().is_empty(), "{dove}: epilogo {f} vuoto");
            assert!(p.st.finita == (f == 3), "{dove}: epilogo {f}");
        }
        assert!(p.st.monete >= 0, "{dove}: monete {}", p.st.monete);
        if p.st.finita {
            if p.st.morte {
                conto.uno("finite con la morte");
            } else {
                assert_eq!(nodo, "pg_erbe", "{dove}");
                conto.uno("finite");
                conto.uno(format!("finite in {}", p.st.gruppo.len()));
                let v = &p.st.viaggio;
                assert!(v.carta.is_none() && v.giorno >= 4, "{dove}: {v:?}");
                conto.uno(format!("finite il giorno {:02}", v.giorno));
                v.consumati.iter().for_each(|i| conto.uno(format!("incontro {i}")));
                conto.uno(format!("finite {} Kaelos", if p.st.gruppo.iter().any(|g| g["id"] == "kaelos") { "con" } else { "senza" }));
                if lutto {
                    conto.uno("finite con compagni morti");
                }
                for g in &p.st.gruppo {
                    assert_eq!(g["liv"], 3, "{dove}: {}", g["id"]);
                    Scheda::leggi(g.clone()).unwrap_or_else(|e| panic!("{dove}: {}: {e}", g["id"]));
                }
                p.fogli().unwrap();
                p.poteri();
            }
            return p;
        }
        // chi trova un oggetto da portare lo dà al primo che lo sa usare
        for o in v["oggetti"].as_array().into_iter().flatten().chain(v["taccuino"]["oggetti"].as_array().into_iter().flatten()) {
            if o["porta"].is_object() && o["porta"]["chi"].is_null() {
                if let Some(chi) = o["porta"]["possono"].get(0) {
                    p.mossa(s, &json!({"t": "equipaggia", "oggetto": o["id"], "chi": chi})).unwrap();
                    conto.uno(format!("porta {}", o["id"].as_str().unwrap()));
                }
            }
        }
        let opzioni: Vec<&Value> = v["opzioni"].as_array().into_iter().flatten().filter(|o| o["chiusa"].is_null()).collect();
        let m = match v["tipo"].as_str().unwrap() {
            "livello" => cresce(&v["livello"], &mut r),
            "viaggio" => {
                // dopo il funerale si va dritti al porto, per arrivare tardi
                let mut carta = v["viaggio"].clone();
                let porto: Vec<Value> = carta["mete"].as_array().into_iter().flatten().filter(|m| m["verso"] == "sottoporto").cloned().collect();
                if conto.lutto.is_some() && nodo == "vg_mattino" && !porto.is_empty() {
                    carta["mete"] = json!(porto);
                }
                sulla_carta(&carta, &mut r, conto)
            }
            "confronto" if v["continua"] == true => json!({"t": "continua"}),
            "confronto" => match r.dado(12) {
                // anche per caso si vince: qualche volta si mostra una delle prove che si hanno
                1..=5 if v["oggetti"][0]["id"].is_string() => {
                    let l = v["oggetti"].as_array().unwrap();
                    let sua = l.iter().find(|o| o["id"] == "sp_quietanza").unwrap_or(&l[r.dado(l.len() as i32) as usize - 1]);
                    json!({"t": "oppone", "oggetto": sua["id"]})
                }
                1..=7 => json!({"t": "incalza"}),
                8..=11 => json!({"t": "scorri", "d": 1}),
                _ => json!({"t": "rinuncia"}),
            },
            _ if !opzioni.is_empty() => {
                let mut o = opzioni[r.dado(opzioni.len() as i32) as usize - 1];
                if let Some(l) = conto.lutto {
                    let verso = |o: &Value| s.nodi[&nodo].opzioni[o["i"].as_u64().unwrap() as usize].a.as_str();
                    // il remo lo prende solo chi si è portato via la copia del disegno
                    let copia = |o: &Value| s.nodi[&nodo].opzioni[o["i"].as_u64().unwrap() as usize].effetti.iter().any(|e| { let e = format!("{e:?}"); e.contains("\"disegno\"") && e.contains("\"copia\"") });
                    let voluta = opzioni.iter().find(|o| verso(o) == "sp_negata" || l.funerale && verso(o) == "sp_funerale" || nodo == "sp_negata" && o["i"] == l.uscita || l.uscita == 1 && copia(o));
                    o = voluta.unwrap_or(&o);
                    if !l.funerale && verso(o) == "sp_funerale" {
                        continue;
                    }
                    if nodo == "sp_negata" {
                        conto.uno(format!("barca negata, scelta {}", o["i"]));
                    }
                }
                if o["prova"]["salvezza"] == true {
                    conto.uno("tiri salvezza");
                }
                if o["prova"]["pesa"] == true {
                    conto.uno("prove con la voce del sale");
                }
                json!({"t": "scegli", "i": o["i"]})
            }
            _ if v["continua"] == true => json!({"t": "continua"}),
            t => panic!("{dove}: vicolo cieco in {nodo} ({t})"),
        };
        let e = p.mossa(s, &m);
        assert!(e.is_ok() || m["t"] == "incalza" || m["t"] == "oppone" || m["t"] == "scorri", "{dove}: {m} rifiutata in {nodo}: {e:?}");
        prima = prima.max(p.st.monete);
    }
    unreachable!()
}
fn pronti(chi: &str, da: i64) {
    let s = storia();
    let mut c = Conto::default();
    // le scene di Kaelos chiedono compagni e scelte che capitano di rado: si va avanti finché non si sono viste
    let mancano = |c: &Conto| chi == "kaelos" && DI_KAELOS.iter().any(|n| !c.nodi.contains(*n));
    for seme in da..da + 900 {
        if seme >= da + 60 && !mancano(&c) {
            break;
        }
        let p = Partita::nuova(&s, &Avvio { protagonista: chi, senza_ritorno: seme % 3 == 0, seme: json!(seme), id: "x", proprio: None }).unwrap();
        fino_in_fondo(&s, p, &format!("{chi} {seme}"), seme, &mut c);
    }
    println!("{chi}: {:?}", c.cose);
    assert!(c.cose["finite"] > 25);
    assert!(!mancano(&c));
}
#[test]
fn sera() {
    pronti("sera", 1);
}
#[test]
fn fenwald() {
    pronti("fenwald", 1);
}
#[test]
fn pizzik() {
    pronti("pizzik", 1);
}
#[test]
fn kaelos() {
    pronti("kaelos", 1);
}
/// Un bambino morto alla fontana, da solo o con l'adulto, in ogni famiglia: con e senza funerale, e la barca negata con tutte le sue uscite.
#[test]
fn lutto() {
    const CASI: [(&str, &str, &[&str]); 6] = [
        ("tessa", "bambino", &["elio"]),
        ("tessa", "tutti", &["elio", "tessa"]),
        ("cordaio", "bambino", &["lina"]),
        ("cordaio", "tutti", &["lina", "cordaio"]),
        ("fornaia", "bambino", &["tito"]),
        ("fornaia", "tutti", &["tito", "fornaia"]),
    ];
    let s = storia();
    let mut tutto = Conto::default();
    let mut seme = 0;
    for (casa, perdita, morti) in CASI {
        for funerale in [true, false] {
            let mut c = Conto { lutto: Some(Lutto { morti, funerale, uscita: 0 }), ..Default::default() };
            for giro in 0..if casa == "tessa" && !funerale { 32 } else { 4 } {
                seme += 1;
                c.lutto = Some(Lutto { morti, funerale, uscita: giro % 4 });
                let chi = storia::PROTAGONISTI[giro / 4 % 4];
                let dove = format!("{morti:?} funerale={funerale} {chi} {seme}");
                let p = Partita::nuova(&s, &Avvio { protagonista: chi, senza_ritorno: false, seme: json!(seme), id: "x", proprio: None }).unwrap();
                let fine = fino_in_fondo(&s, p, &dove, seme, &mut c);
                let v = |k: &str| fine.st.variabili[k].clone();
                let atteso = |id: &str| if morti.contains(&id) { "morta" } else { "salva" };
                for id in ["tessa", "cordaio", "fornaia", "pescatore", "elio", "lina", "tito"] {
                    assert_eq!(v(&format!("sorte.{id}")), atteso(id), "{dove}: {id}");
                }
                assert_eq!((v("casa"), v("perdita"), v("bambini_morti"), v("morti")), (json!(casa), json!(perdita), json!(1), json!(morti.len() - 1)), "{dove}");
                assert_eq!((v(&format!("bimbo.{casa}")), v("funerale")), (json!("morto"), json!(if funerale { "si" } else { "no" })), "{dove}");
            }
            println!("{morti:?} funerale={funerale}: {:?}", c.cose.iter().filter(|(k, _)| k.starts_with("barca")).collect::<Vec<_>>());
            assert_eq!(["sp_funerale", "sp_tardi"].map(|n| c.nodi.contains(n)), [funerale; 2], "{morti:?}");
            assert_eq!(c.nodi.contains("sp_negata"), casa == "tessa" && !funerale, "{morti:?} {funerale}: la barca la nega solo la famiglia di Tessa, a chi non è venuto");
            tutto.nodi.append(&mut c.nodi);
            for (k, n) in c.cose {
                *tutto.cose.entry(k).or_insert(0) += n;
            }
        }
    }
    assert!(DEL_LUTTO.iter().all(|n| tutto.nodi.contains(*n)));
    for k in ["scelta 0", "scelta 1", "scelta 2", "scelta 3", "poi sp_chiglia", "poi sp_taglio", "poi sp_ala", "poi sp_fondo"] {
        assert!(tutto.cose.contains_key(&format!("barca negata, {k}")), "mai: {k}");
    }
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
/// Tutte le classi con tutti gli inizi, sottoclassi e patroni a turno: ogni scena nuova si vede almeno una volta.
#[test]
fn creati() {
    let s = storia();
    let mut c = Conto::default();
    let mut k = 0i64;
    for (id, b) in origine::DATI["background"].as_object().unwrap() {
        for i in b["inizi"].as_array().unwrap() {
            for (j, classe) in creazione::CLASSI.keys().enumerate() {
                k += 1;
                let mut x = creazione::proposta(classe).unwrap();
                x["razza"] = json!(creazione::RAZZE.keys().nth(k as usize % creazione::RAZZE.len()));
                (x["nome"], x["background"], x["inizio"]) = (json!("Prova"), json!({"id": id}), i.clone());
                let campi: &[(&str, &[&str])] = &[("origine", &["draconica", "rintocco"]), ("patrono", &["immondo", "creditore"])];
                for (campo, l) in campi {
                    if x.get(*campo).is_some() {
                        x[*campo] = json!(l[(k as usize + j) % 2]);
                    }
                }
                let x = creazione::completa(&con_fede(x, i.as_str().unwrap())).unwrap();
                let dove = format!("{id}, {i}, {classe}");
                let p = Partita::nuova_con(&s, &Avvio { protagonista: i.as_str().unwrap(), senza_ritorno: k % 4 == 0, seme: json!(k), id: "x", proprio: Some(&x) }, None, 1).unwrap_or_else(|e| panic!("{dove}: {e}"));
                fino_in_fondo(&s, p, &dove, k, &mut c);
                c.uno(format!("inizio {}", i.as_str().unwrap()));
            }
        }
    }
    let mai: Vec<&String> = s.nodi.keys().filter(|n| ["sp_", "pg_", "fe_"].iter().any(|k| n.starts_with(k)) && !c.nodi.contains(*n) && !DI_KAELOS.contains(&n.as_str()) && !DEL_LUTTO.contains(&n.as_str()) && !s.nodi[*n].blocchi.is_empty()).collect();
    println!("{k} creati: {:?}; mai visti: {mai:?}; riservati {}", c.cose, segreti(&s).len());
    assert!(mai.is_empty(), "{mai:?}");
    // troppo rari per queste partite quelli dell'1 e del 100 e quelli della sola costa, dove si cammina
    // due ore al massimo: hanno di sicuro una strada, e li gioca tutti `strada.rs`
    use storia::fato::Fascia::{Meraviglioso, Nefasto};
    let v = s.viaggi.as_ref().unwrap();
    for i in &v.incontri {
        assert!(i.terreni.is_empty() || v.tratte.values().any(|t| t.varianti.values().any(|x| i.terreni.contains(&x.terreno))), "senza strada: {}", i.id);
    }
    let raro = |i: &storia::viaggio::Incontro| matches!(i.fascia, Some(Nefasto | Meraviglioso)) || i.terreni == ["costa"];
    let mai: Vec<&String> = v.incontri.iter().filter(|i| !raro(i) && !c.cose.contains_key(&format!("incontro {}", i.id))).map(|i| &i.id).collect();
    assert!(mai.is_empty(), "mai capitati: {mai:?}");
}
/// Al 3° livello ogni classe ha da scegliere ciò che le spetta, e si rifiuta ciò che manca o non vale.
#[test]
fn il_terzo_livello() {
    use regole::crescita::{gruppi, scegli};
    let mut r = Rng { s: 5 };
    for (classe, _) in creazione::CLASSI.iter() {
        for giro in 0..24 {
            let mut x = creazione::proposta(classe).unwrap();
            x["nome"] = json!("Prova");
            let mut p = storia::schede::recluta(creazione::crea(&creazione::completa(&x).unwrap()).unwrap().as_object().unwrap().clone());
            storia::schede::sali(&mut p, None);
            let g = json!(gruppi(&p));
            let m = cresce(&json!({"gruppi": g}), &mut r);
            let mut q = p.clone();
            scegli(&mut q, &m, false).unwrap_or_else(|e| panic!("{classe} {m}: {e}"));
            Scheda::leggi(q.clone()).unwrap_or_else(|e| panic!("{classe} {m}: {e}"));
            // da sé
            scegli(&mut p.clone(), &Value::Null, true).unwrap_or_else(|e| panic!("{classe} da sé: {e}"));
            if giro > 0 {
                continue;
            }
            println!("{classe}: {}", g.as_array().unwrap().iter().map(|g| format!("{} {} di {}", g["id"], g["quanti"], g["voci"].as_array().unwrap().len())).collect::<Vec<_>>().join(", "));
            for k in m.as_object().unwrap().keys().filter(|k| *k != "t") {
                let mut manca: Map<String, Value> = m.as_object().unwrap().clone();
                manca.remove(k);
                assert!(scegli(&mut p.clone(), &manca.clone().into(), false).is_err(), "{classe}: senza {k} va bene lo stesso");
                manca.insert(k.clone(), json!(["non_esiste"]));
                assert!(scegli(&mut p.clone(), &manca.into(), false).is_err(), "{classe}: {k} sbagliato va bene lo stesso");
            }
        }
    }
}
