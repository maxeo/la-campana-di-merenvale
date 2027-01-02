//! Quanto costa un viaggio: 1, 3 e 6 giorni su strada sicura, normale e pericolosa, a ogni difficoltà, coi testi e gli incontri veri; poi lo scontro del vicolo con chi è appena arrivato.
use regole::{catalogo::mappe, schede::{personaggio, Oggetto}};
use regole::{Battaglia, Definizione, Opzioni, Rng};
use serde_json::{json, Value};
use storia::{schede, Avvio, Partita, Storia};

const LIVELLI: [&str; 4] = ["racconto", "equilibrata", "tattica", "implacabile"];
const GRUPPO: [&str; 4] = ["kaelos", "sera", "pizzik", "hilde"];
fn al_secondo(id: &str) -> Oggetto {
    let mut p = schede::recluta(personaggio(id).unwrap().as_object().unwrap().clone());
    schede::sali(&mut p, None);
    p
}
/// La storia vera, con una strada sola al posto della carta.
fn storia(rischio: i32, giorni: i64) -> Storia {
    let f = std::env::var("CAPITOLO").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../avventura/capitolo1.json").into());
    let mut d: Value = serde_json::from_str(&std::fs::read_to_string(f).unwrap()).unwrap();
    d["viaggi"]["luoghi"] = json!({"a": {"nome": "Alfa", "punto": [0, 0], "locanda": true}, "b": {"nome": "Beta", "punto": [100, 0], "locanda": true}});
    d["viaggi"]["tratte"] = json!({"ab": {"da": "a", "a": "b", "varianti": {"via": {"nome": "Via", "minuti": giorni * 480, "ritorno": giorni * 480, "km": 10, "terreno": "collina", "rischio": rischio, "punti": [[0, 0], [100, 0]]}}}});
    d["viaggi"]["incontri"].as_array_mut().unwrap().retain(|i| i["ripetibile"] == true);
    d["inizio"]["kaelos"] = json!("bil_casa");
    d["nodi"]["bil_casa"] = json!({"luogo": "brocche", "speciale": {"t": "viaggio", "da": "a", "capitolo": 2, "giorno": 1, "mete": [{"a": "b", "nodo": "bil_arrivo"}]}});
    d["nodi"]["bil_arrivo"] = json!({"luogo": "brocche", "blocchi": [{"testo": "Beta."}], "fine": true});
    Storia::leggi(&d.to_string()).unwrap()
}
#[derive(Default)]
struct Conto {
    incontri: f64,
    lotte: f64,
    perse: f64,
    pf: f64,
    /// Punti ferita persi in tutto il viaggio, su quelli del gruppo.
    danni: f64,
    /// Il momento peggiore: quanti ne restano.
    minimo: f64,
    slot: f64,
    stremo: f64,
    in_piedi: f64,
}
/// Un viaggio intero. Si mangia e si dorme ogni sera; davanti a un incontro si sceglie a caso.
fn viaggia(s: &Storia, seme: i64, livello: &str, giorni: i64, c: &mut Conto) -> Vec<Oggetto> {
    let mut p = Partita::nuova(s, &Avvio { protagonista: "kaelos", senza_ritorno: false, seme: json!(seme), id: "x", proprio: None }).unwrap().con_difficolta(livello).unwrap();
    p.st.gruppo = GRUPPO.iter().map(|g| al_secondo(g)).collect();
    (p.st.viaggio.razioni, p.st.monete) = (Some(giorni * 4 + 2), 20);
    let mut r = Rng { s: (seme * 7919 + 13) as _ };
    let vita = |p: &Partita| match &p.battaglia {
        Some(b) => b.unita.iter().filter(|u| u.eroe()).map(|u| u.pf.max(0) as i64).sum::<i64>(),
        None => p.st.gruppo.iter().map(|p| p["pf"].as_i64().unwrap().max(0)).sum(),
    } as f64;
    let (intera, mut persi, mut minimo) = (vita(&p), 0.0, vita(&p));
    for n in 0.. {
        assert!(n < 5000, "non finisce: {:?}", p.st.nodo);
        let m = if let Some(b) = &p.battaglia {
            if b.esito.is_some() {
                c.lotte += 1.0;
                c.perse += (b.esito.as_deref() == Some("persa")) as i32 as f64;
                json!({"t": "chiudi_battaglia"})
            } else if b.attivo().is_some_and(|u| *b.unita[u].id != *p.st.protagonista || !b.unita[u].vivo() || b.unita[u].cond.dorme()) {
                json!({"t": "automatico", "blocco": true})
            } else {
                json!({"t": "battaglia", "az": b.decidi()})
            }
        } else {
            let v = p.vista(s).unwrap();
            match v["viaggio"]["fase"].as_str() {
                Some("scelta") => json!({"t": "parti", "verso": "b", "via": "ab:via"}),
                Some("dado") => {
                    c.incontri += 1.0;
                    json!({"t": "fato"})
                }
                Some("campo") => json!({"t": "campo", "mangia": if v["viaggio"]["campo"]["cibo"].as_i64() >= Some(4) { json!("tutti") } else { json!([]) }, "sicuro": true}),
                Some(_) => json!({"t": "riprendi"}),
                None if p.st.nodo.as_deref() == Some("bil_arrivo") => break,
                None => match v["opzioni"].as_array().map(|l| l.iter().filter(|o| o["chiusa"].is_null()).collect::<Vec<_>>()).filter(|l| !l.is_empty()) {
                    Some(l) => json!({"t": "scegli", "i": l[r.dado(l.len() as i32) as usize - 1]["i"]}),
                    None => json!({"t": "continua"}),
                },
            }
        };
        let prima = vita(&p);
        p.mossa(s, &m).or_else(|_| p.mossa(s, &json!({"t": "battaglia", "az": {"t": "fine"}}))).unwrap_or_else(|e| panic!("{m}: {e} in {:?}", p.st.nodo));
        persi += (prima - vita(&p)).max(0.0);
        minimo = f64::min(minimo, vita(&p));
    }
    c.danni += persi / intera;
    c.minimo += minimo / intera;
    let slot = |p: &Oggetto| p["slot"].as_object().map_or(0, |s| s.values().filter_map(Value::as_i64).sum::<i64>());
    let (mut pf, mut max, mut resta, mut tot) = (0, 0, 0, 0);
    for (p, id) in p.st.gruppo.iter().zip(GRUPPO) {
        let intero = al_secondo(id);
        pf += p["pf"].as_i64().unwrap();
        max += intero["pfMax"].as_i64().unwrap();
        resta += slot(p);
        tot += slot(&intero);
        c.stremo += p["ris"]["sfinito"].as_i64().unwrap_or(0) as f64 / 4.0;
        c.in_piedi += (p["pf"].as_i64() > Some(0)) as i32 as f64 / 4.0;
    }
    c.pf += pf as f64 / max as f64;
    c.slot += resta as f64 / tot as f64;
    p.st.gruppo.clone()
}
fn vicolo(gruppo: &[Oggetto], livello: &str, seme: i64) -> bool {
    let def = Definizione::leggi(&mappe()["vicolo"]).unwrap().con_difficolta(livello).unwrap();
    let l: Vec<Value> = gruppo.iter().map(|p| p.clone().into()).collect();
    let mut b = Battaglia::nuova(&def, &l, Rng { s: (seme * 104_729) as _ }, &Opzioni { pozioni: 1, auto: Some(&|_| Some(true)) }).unwrap();
    while b.esito.is_none() && b.round < 60 {
        assert!(b.automatico_gruppo());
    }
    b.esito.as_deref().is_some_and(|e| e != "persa")
}
fn strada(rischio: i32, nome: &str) {
    let n: i64 = std::env::var("QUANTI").ok().and_then(|n| n.parse().ok()).unwrap_or(100);
    let riposati: Vec<Oggetto> = GRUPPO.iter().map(|g| al_secondo(g)).collect();
    for livello in LIVELLI {
        let sani = (0..n * 3).filter(|s| vicolo(&riposati, livello, s + 1)).count() as f64 / (n * 3) as f64;
        for giorni in [1, 3, 6] {
            let s = storia(rischio, giorni);
            let (mut c, mut vinti) = (Conto::default(), 0);
            for seme in 0..n {
                let g = viaggia(&s, seme * 31 + 7, livello, giorni, &mut c);
                vinti += vicolo(&g, livello, seme + 1) as i64;
            }
            let (m, dopo) = (n as f64, vinti as f64 / n as f64);
            println!(
                "{nome:10} {livello:11} {giorni} g: incontri/g {:.2}, battaglie/g {:.2}, perse {:4.1}%, persi/g {:4.1}%, momento peggiore {:3.0}%, all'arrivo pf {:3.0}% slot {:3.0}%, stremo {:.2}, in piedi {:3.0}%; vicolo {:3.0}% (riposati {:3.0}%)",
                c.incontri / m / giorni as f64, c.lotte / m / giorni as f64, 100.0 * c.perse / c.lotte.max(1.0), 100.0 * c.danni / m / giorni as f64, 100.0 * c.minimo / m, 100.0 * c.pf / m, 100.0 * c.slot / m, c.stremo / m, 100.0 * c.in_piedi / m, 100.0 * dopo, 100.0 * sani
            );
            assert!(c.in_piedi / m > 0.9, "si arriva quasi tutti in piedi");
            assert!(c.lotte / m / giorni as f64 <= 1.6, "le battaglie di viaggio non sono il gioco");
        }
    }
}
#[test]
fn sicura() {
    strada(1, "sicura");
}
#[test]
fn normale() {
    strada(2, "normale");
}
#[test]
fn pericolosa() {
    strada(3, "pericolosa");
}
