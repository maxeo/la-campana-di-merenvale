//! Quanto sono difficili gli scontri dei capitoli, a ogni livello di difficoltà, con tutti in automatico. Quelli del primo capitolo al livello 1, gli altri al 2.
use regole::{dist, p, catalogo::mappe, schede::personaggio, Azione, Battaglia, Definizione, Fase, Lato, Opzioni, Rng};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use storia::{creazione, schede, Avvio, Partita, Storia};

fn uno(id: &str, livello: i32) -> Value {
    let p = personaggio(id).unwrap_or_else(|| {
        let mut x = creazione::proposta(id).unwrap();
        x["nome"] = json!(id);
        let mut p = creazione::crea(&creazione::completa(&x).unwrap()).unwrap();
        p["id"] = json!(id);
        p
    });
    if livello == 1 {
        return p;
    }
    let mut p = schede::recluta(p.as_object().unwrap().clone());
    let prima = p.get("ris").cloned();
    if regole::classi::a_scelte(&p) {
        regole::classi::cresce(&mut p, 2, &Value::Null, true).unwrap();
        p.insert("ris".into(), prima.unwrap());
    }
    schede::sali(&mut p, None);
    p.into()
}
/// Già provati dalla giornata: tre quarti dei punti ferita e uno slot in meno.
fn stanco(mut p: Value) -> Value {
    p["pf"] = json!((p["pf"].as_i64().unwrap() * 3 + 3) / 4);
    if let Some(s) = p["slot"]["1"].as_i64() {
        p["slot"]["1"] = json!((s - 1).max(0));
    }
    p
}
/// In esplorazione si va dalla scala alla conca, aprendo quello che c'è da aprire.
fn esplora(b: &mut Battaglia, fatte: &mut BTreeSet<&'static str>) {
    let az = |v: Value| Azione::leggi(&v).unwrap();
    for id in ["porta_deposito", "casse", "porta_scala", "porta_vasca", "chiave", "porta_cisterna", "condotto", "porta_conca", "conca"] {
        let Some(qui) = b.cose.iter().find(|c| &*c.id == id && !fatte.contains(id)).map(|c| c.pos) else { continue };
        let Some(u) = b.unita.iter().position(|u| u.lato == Lato::G && u.pf > 0 && !u.morto()) else { break };
        let di = b.unita[u].id.to_string();
        if dist(b.unita[u].pos, qui) <= 1 {
            let _ = b.agisci(&az(json!({"t": "usa", "di": di, "cosa": id})));
            fatte.insert(id);
            return;
        }
        let m = b.anteprima_movimento(u);
        let q = m.caselle.iter().filter(|c| c[4] == 0).min_by_key(|c| dist(p(c[0], c[1]), qui));
        if let Some(q) = q.filter(|c| dist(p(c[0], c[1]), qui) < dist(b.unita[u].pos, qui)) {
            if b.agisci(&az(json!({"t": "muovi", "di": di, "x": q[0], "y": q[1]}))).is_ok() {
                return;
            }
        }
        fatte.insert(id);
    }
    b.esito = Some("vinta".into()); // si è visto tutto e si è ancora in piedi
}
struct Esito {
    vinte: f64,
    a_terra: f64,
    round: f64,
}
fn misura(mappa: &str, liv: &str, gruppo: &[&str], stanchi: bool, n: i32) -> Esito {
    let livello = if matches!(mappa, "fontana" | "cisterna") { 1 } else { 2 };
    let schede: Vec<Value> = gruppo.iter().map(|g| if stanchi { stanco(uno(g, livello)) } else { uno(g, livello) }).collect();
    let def = Definizione::leggi(&mappe()[mappa]).unwrap().con_difficolta(liv).unwrap();
    let (mut vinte, mut giu, mut round, mut pf, mut tot, mut salve, mut fermi) = (0, 0, 0, 0, 0, 0, 0);
    for s in 1..=n {
        let mut b = Battaglia::nuova(&def, &schede, Rng { s: (s * 104_729) as _ }, &Opzioni { pozioni: 1, auto: Some(&|_| Some(true)) }).unwrap();
        let (mut fatte, mut somma, mut prima) = (BTreeSet::new(), 0, 0);
        while b.esito.is_none() && b.round < 60 {
            if b.fase == Fase::Esplora {
                esplora(&mut b, &mut fatte);
            } else {
                assert!(b.automatico_gruppo());
            }
            // nella cisterna gli scontri sono più d'uno: i round si sommano
            if b.round < prima {
                somma += prima;
            }
            prima = b.round;
        }
        // chi è a terra può chiudere una porta e nessuno arriva più a nessuno: nel gioco vero si conta come persa (`stallo`)
        fermi += b.esito.is_none() as i32;
        vinte += b.esito.as_deref().is_some_and(|e| e != "persa") as i32;
        salve += b.segni.get("salve").and_then(Value::as_i64).unwrap_or(0) as i32;
        for u in b.unita.iter().filter(|u| u.eroe()) {
            giu += (u.pf <= 0 || u.caduto == Some(true)) as i32;
            pf += u.pf.max(0);
            tot += u.scheda.pf_max;
        }
        round += somma + b.round;
    }
    assert!(fermi * 20 <= n, "{mappa} {liv} {gruppo:?}: {fermi} scontri su {n} non finiscono");
    let m = |x: i32| x as f64 / n as f64;
    println!("{mappa:8} {liv:11} in {} {:7}: vinte {:5.1}%, a terra {:.2}, pf rimasti {:2.0}%, round {:4.1}{} {gruppo:?}", gruppo.len(), if stanchi { "stanchi" } else { "" }, m(vinte) * 100.0, m(giu), pf as f64 / tot as f64 * 100.0, m(round), if mappa == "fontana" { format!(", famiglie {:.2}", m(salve)) } else { String::new() });
    Esito { vinte: m(vinte), a_terra: m(giu), round: m(round) }
}
const LIVELLI: [&str; 4] = ["racconto", "equilibrata", "tattica", "implacabile"];
const GRUPPI: [&[&str]; 7] = [
    &["sera", "fenwald", "pizzik", "hilde"],
    &["bardo", "fenwald", "pizzik", "renzo"],
    &["monaco", "sera", "fenwald", "renzo"],
    &["kaelos", "sera", "pizzik", "hilde"],
    &["kaelos", "sera", "fenwald", "pizzik", "hilde"],
    &["monaco", "sera", "fenwald", "pizzik", "renzo"],
    &["barbaro", "kaelos", "sera", "fenwald", "pizzik", "renzo"],
];
/// Quante vittorie si vogliono da un gruppo di quattro, riposato e stanco: larghe, perché ogni gruppo è diverso. Nel primo capitolo gli scontri sono più dolci.
fn atteso(mappa: &str, liv: &str) -> [[f64; 2]; 2] {
    let dolce = matches!(mappa, "fontana" | "cisterna");
    if DI_STRADA.contains(&mappa) {
        // gli scontri di viaggio costano qualcosa, ma pesano meno di quelli della storia
        return match liv {
            "racconto" => [[0.99, 1.0], [0.98, 1.0]],
            "equilibrata" => [[0.97, 1.0], [0.94, 1.0]],
            "tattica" => [[0.9, 1.0], [0.8, 1.0]],
            _ => [[0.8, 1.0], [0.65, 1.0]],
        };
    }
    match liv {
        "racconto" => [[0.98, 1.0], [0.96, 1.0]],
        "equilibrata" => [[0.9, if dolce { 1.0 } else { 0.98 }], [0.79, if dolce { 1.0 } else { 0.93 }]],
        "tattica" => [[0.74, if dolce { 1.0 } else { 0.9 }], [0.54, if dolce { 1.0 } else { 0.75 }]],
        // alla fontana gli annegati sono due a ogni livello: qui il difficile è salvare la gente, e lo guarda avvicinamenti()
        _ if mappa == "fontana" => [[0.9, 1.0], [0.75, 1.0]],
        _ => [[0.5, if dolce { 0.9 } else { 0.73 }], [0.28, if dolce { 0.75 } else { 0.56 }]],
    }
}
const DI_STRADA: [&str; 3] = ["strada_lupi", "strada_banditi", "campo_ossa"];
#[test]
fn lupi() {
    mappa("strada_lupi");
}
#[test]
fn banditi() {
    mappa("strada_banditi");
}
#[test]
fn ossa() {
    mappa("campo_ossa");
}
fn mappa(id: &str) {
    let n = std::env::var("QUANTE").ok().and_then(|n| n.parse().ok()).unwrap_or(if id == "cisterna" { 100 } else { 200 }); // la cisterna è lunga
    let mut fuori = vec![];
    for (k, stanchi) in [false, true].into_iter().enumerate() {
        let mut prima = 2.0;
        for liv in LIVELLI {
            let l: Vec<(usize, Esito)> = GRUPPI.iter().map(|g| (g.len(), misura(id, liv, g, stanchi, n))).collect();
            let quattro = |f: fn(&Esito) -> f64| l.iter().filter(|x| x.0 == 4).map(|x| f(&x.1)).sum::<f64>() / l.iter().filter(|x| x.0 == 4).count() as f64;
            let (vinte, giu, round) = (quattro(|e| e.vinte), quattro(|e| e.a_terra), quattro(|e| e.round));
            println!("{id:8} {liv:11} {:8} in quattro: vinte {:.1}%, a terra {giu:.1}, round {round:.1}", if stanchi { "stanchi" } else { "riposati" }, vinte * 100.0);
            let [min, max] = atteso(id, liv)[k];
            if !(min..=max).contains(&vinte) || vinte > prima || round > 13.0 || l.iter().any(|x| x.1.vinte < 0.15) {
                fuori.push(format!("{id} {liv} stanchi={stanchi}: {vinte:.3} fuori da {min}-{max}, round {round:.1}"));
            }
            prima = vinte;
        }
    }
    assert!(fuori.is_empty(), "{fuori:#?}");
}
#[test]
fn fontana() {
    mappa("fontana");
}
/// Com'è andata alla fontana, in media su tutte le partite.
#[derive(Default, Clone, Copy)]
struct Piazza {
    partite: f64,
    vinte: f64,
    tutti: f64,
    vivi: f64,
    feriti: f64,
    morti: f64,
    /// Partite in cui è morto almeno un bambino. Gli altri conti sono sugli adulti.
    bambini: f64,
    /// Come finisce ogni coppia di parenti: vivi tutti e due, morto solo il bambino, morto solo l'adulto, morti tutti e due.
    casi: [f64; 4],
    round: f64,
}
fn piazza(liv: &str, primo: &str, rete: bool, n: i32) -> Piazza {
    let mut def = Definizione::leggi(&mappe()["fontana"]).unwrap().con_difficolta(liv).unwrap();
    (def.primo, def.rete_subito) = (Some(primo.into()), rete);
    let mut q = Piazza::default();
    for gruppo in GRUPPI.iter().filter(|g| g.len() == 4) {
        let schede: Vec<Value> = gruppo.iter().map(|g| uno(g, 1)).collect();
        for s in 1..=n {
            let mut b = Battaglia::nuova(&def, &schede, Rng { s: (s * 104_729) as _ }, &Opzioni { pozioni: 1, auto: Some(&|_| Some(true)) }).unwrap();
            while b.esito.is_none() && b.round < 60 {
                assert!(b.automatico_gruppo());
            }
            let sorti = b.sorti();
            let quanti = |come: &str| sorti.iter().filter(|x| x.figlio_di.is_none() && x.come == come).count() as f64;
            assert_eq!(quanti("salva") + quanti("ferita") + quanti("morta"), 4.0);
            if b.esito.as_deref() == Some("vinta") {
                assert_eq!(b.unita.iter().filter(|u| u.lato == Lato::N).count(), 2, "{liv} {primo}: gli annegati sono due");
            }
            q.partite += 1.0;
            q.vinte += (b.esito.as_deref() == Some("vinta")) as i32 as f64;
            q.tutti += (quanti("morta") == 0.0) as i32 as f64;
            q.vivi += 4.0 - quanti("morta");
            q.feriti += quanti("ferita");
            q.morti += quanti("morta");
            q.bambini += sorti.iter().any(|x| x.figlio_di.is_some() && x.come == "morta") as i32 as f64;
            for x in &sorti {
                if let Some(a) = x.figlio_di {
                    let adulto = sorti.iter().find(|y| &*y.id == a).unwrap();
                    q.casi[(adulto.come == "morta") as usize * 2 + (x.come == "morta") as usize] += 1.0;
                }
            }
            q.round += b.round as f64;
        }
    }
    for x in [&mut q.vinte, &mut q.tutti, &mut q.vivi, &mut q.feriti, &mut q.morti, &mut q.bambini, &mut q.round] {
        *x /= q.partite;
    }
    q.casi = q.casi.map(|x| x / q.partite / 3.0);
    q
}
/// I tre modi di avvicinarsi alla fontana, ai quattro livelli, con quattro eroi riposati.
#[test]
fn avvicinamenti() {
    let n = std::env::var("QUANTE").ok().and_then(|n| n.parse().ok()).unwrap_or(500);
    let casi: Vec<(&str, &str, bool)> = LIVELLI.iter().flat_map(|l| [("voce", false), ("conto", false), ("armi", false), ("conto", true), ("armi", true)].map(|(p, r)| (*l, p, r))).collect();
    let l: Vec<Piazza> = std::thread::scope(|s| casi.iter().map(|(l, p, r)| s.spawn(move || piazza(l, p, *r, n))).collect::<Vec<_>>().into_iter().map(|f| f.join().unwrap()).collect());
    for ((liv, primo, rete), q) in casi.iter().zip(&l) {
        println!("{liv:11} {primo:5}{}: vinte {:5.1}%, tutti vivi {:5.1}%, vivi {:.2}, feriti {:.2}, morti {:.2}, bambini {:4.1}%, round {:.1}, coppie: vivi {:.1}%, solo il bambino {:.2}%, solo l'adulto {:.2}%, tutti e due {:.2}%", if *rete { " + rete" } else { "       " }, q.vinte * 100.0, q.tutti * 100.0, q.vivi, q.feriti, q.morti, q.bambini * 100.0, q.round, q.casi[0] * 100.0, q.casi[1] * 100.0, q.casi[2] * 100.0, q.casi[3] * 100.0);
    }
    let mut fuori = vec![];
    for liv in LIVELLI {
        let suoi: Vec<&Piazza> = casi.iter().zip(&l).filter(|(c, _)| c.0 == liv && !c.2).map(|x| x.1).collect();
        let (min, max) = (|f: fn(&Piazza) -> f64| suoi.iter().map(|q| f(q)).fold(f64::INFINITY, f64::min), |f: fn(&Piazza) -> f64| suoi.iter().map(|q| f(q)).fold(0.0, f64::max));
        let bene = match liv {
            "racconto" => min(|q| q.tutti) >= 0.95 && min(|q| q.vinte) >= 0.98 && max(|q| q.bambini) < 0.01,
            "equilibrata" => max(|q| q.tutti) >= 0.8 && min(|q| q.tutti) >= 0.65 && min(|q| q.vinte) >= 0.98 && max(|q| q.bambini) < 0.05,
            "tattica" => suoi.iter().map(|q| q.vivi).sum::<f64>() / 3.0 >= 3.2,
            _ => (2.3..=3.0).contains(&(suoi.iter().map(|q| q.vivi).sum::<f64>() / 3.0)),
        };
        if !bene {
            fuori.push(liv);
        }
    }
    assert!(fuori.is_empty(), "fuori dagli obiettivi: {fuori:?}");
}
#[test]
fn cisterna() {
    mappa("cisterna");
}
#[test]
fn vicolo() {
    mappa("vicolo");
}
#[test]
fn grata() {
    mappa("grata");
}
#[test]
fn binari() {
    mappa("binari");
}
#[test]
fn pozzo() {
    mappa("pozzo");
}

fn capitolo() -> Storia {
    let f = std::env::var("CAPITOLO").map_or_else(|_| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../avventura/capitolo1.json"), Into::into);
    Storia::leggi(&std::fs::read_to_string(f).unwrap()).unwrap()
}
/// Dal rintocco alla piazza, con la scelta che mette `primo` a `come`.
fn al_rintocco(s: &Storia, primo: &str, rammendo: &str) -> Partita {
    let mut p = Partita::nuova(s, &Avvio { protagonista: "sera", senza_ritorno: false, seme: json!(9), id: "x", proprio: None }).unwrap();
    p.st.nodo = Some("rintocco".into());
    p.st.variabili.insert("rammendo".into(), json!(rammendo));
    let v = p.vista(s).unwrap();
    let i = v["opzioni"].as_array().unwrap().iter().find(|o| {
        s.nodi["rintocco"].opzioni[o["i"].as_u64().unwrap() as usize].effetti.iter().any(|e| {
            let e = format!("{e:?}");
            e.contains("\"primo\"") && e.contains(&format!("\"{primo}\""))
        })
    }).unwrap()["i"].clone();
    p.mossa(s, &json!({"t": "scegli", "i": i})).unwrap();
    while p.battaglia.is_none() {
        p.mossa(s, &json!({"t": "continua"})).unwrap();
    }
    p
}
/// La scelta nel nodo `rintocco` e l'aiuto a Tessa arrivano fino allo scontro.
#[test]
fn la_scelta_cambia_la_piazza() {
    let s = capitolo();
    let b = |primo: &str, r: &str| al_rintocco(&s, primo, r).battaglia.unwrap();
    let detto = |b: &Battaglia, t: &str| b.log.iter().any(|r| r.contains(t));
    let voce = b("voce", "aiuto");
    assert!(voce.segni["chi"]["tessa"] == "sera" && voce.segni["chi"]["cordaio"] == "sera" && !detto(&voce, "getta la rete"));
    let conto = b("conto", "aiuto");
    assert!(detto(&conto, "ha contato") && detto(&conto, "Tessa getta la rete"));
    let armi = b("armi", "pagato");
    assert!(detto(&armi, "le armi in mano") && !detto(&armi, "getta la rete"));
}
/// Che cosa sa la storia quando lo scontro è chiuso, anche con uno scontro aperto prima di queste regole.
#[test]
fn la_sorte_passa_alla_storia() {
    let s = capitolo();
    for (esito, attesi) in [("vinta", [2, 1, 1, 1]), ("persa", [2, 0, 2, 2])] {
        let p = al_rintocco(&s, "conto", "no");
        let mut v = serde_json::to_value(&p).unwrap();
        for u in v["battaglia"]["unita"].as_array_mut().unwrap() {
            match u["id"].as_str().unwrap() {
                // Nico è in salvo e Tessa no; per la fornaia e Tito è il contrario
                "tessa" | "tito" => (u["ferita"], u["morto"], u["via"]) = (json!(true), json!(true), json!(true)),
                "elio" | "fornaia" => u["via"] = json!(true),
                "lina" | "pescatore" => u["ferita"] = json!(true),
                _ => {}
            }
        }
        v["battaglia"]["segni"] = json!({"chi": {"fornaia": "hilde", "elio": "renzo"}});
        v["battaglia"]["esito"] = json!(esito);
        let mut p = Partita::leggi(v).unwrap();
        p.mossa(&s, &json!({"t": "chiudi_battaglia"})).unwrap();
        let leggi = |k: &str| p.st.variabili[k].clone();
        assert_eq!(["salve", "ferite", "morti", "bambini_morti"].map(|k| leggi(k).as_i64().unwrap()), attesi, "{esito}");
        let dopo = if esito == "vinta" { "ferita" } else { "morta" };
        assert_eq!(["tessa", "cordaio", "fornaia", "pescatore", "elio", "lina", "tito"].map(|c| leggi(&format!("sorte.{c}"))), ["morta", "salva", "salva", dopo, "salva", dopo, "morta"]);
        assert_eq!(["tessa", "cordaio", "fornaia"].map(|c| leggi(&format!("bimbo.{c}"))), ["salvo", if esito == "vinta" { "salvo" } else { "morto" }, "morto"]);
        assert_eq!(["fornaia", "elio", "tessa", "tito"].map(|c| leggi(&format!("salvata.{c}"))), ["hilde", "renzo", "no", "no"]);
        assert!(!p.st.variabili.keys().any(|k| ["segno.morti", "segno.chi", "segno.salve"].contains(&k.as_str())));
        // un salvataggio così si riapre, e quello che il motore ha scritto resta
        let mut q = Partita::leggi(serde_json::to_value(&p).unwrap()).unwrap();
        q.st.storia = "prima".into();
        q.allinea(&s).unwrap();
        assert_eq!(q.st.variabili["sorte.tessa"], "morta");
    }
}
