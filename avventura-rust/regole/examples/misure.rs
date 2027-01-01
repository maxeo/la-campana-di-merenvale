//! Misure su folle vere, la stessa mappa di avventura/prove/folla.mjs:
//!   cargo run --release -p regole --example misure
use regole::{anteprima::Mezzo, p, schede, Azione, Battaglia, Definizione, Fase, Opzioni, Rng, Unita};
use serde_json::{json, Value};
use std::time::Instant;

fn mappa(nemici: i32, alleati: i32, buio: bool) -> Value {
    let mut r = Rng { s: 4 };
    let celle: Vec<String> = (0..60)
        .map(|y| (0..80).map(|x| if x == 0 || y == 0 || x == 79 || y == 59 { '#' } else if r.caso() < 0.05 { 'O' } else if r.caso() < 0.05 { '%' } else { '.' }).collect())
        .collect();
    let b = |t: &str, i: usize| json!({"tipo": t, "n": nemici / 4, "gruppo": format!("b{i}"), "x": ([12, 68, 14, 66][i]), "y": ([10, 12, 48, 50][i])});
    json!({"id": "campo", "celle": celle, "gruppo": [[40, 30]], "buio": buio, "lume": if buio { 6 } else { 0 },
        "nemici": [b("lupo", 0), b("annegato", 1), b("ratto", 2), b("lupo", 3)], "alleati": [{"tipo": "lupo", "n": alleati, "gruppo": "amici", "x": 40, "y": 34}]})
}
fn eroi() -> Vec<Value> {
    ["sera", "fenwald", "pizzik", "hilde", "renzo", "sera", "renzo", "hilde"]
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let mut e = schede::livello5(&schede::personaggio(n).unwrap()).unwrap();
            if i > 4 {
                e["id"] = json!(format!("{n}{i}"));
            }
            e
        })
        .collect()
}
fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}
struct Tempi(Vec<f64>);
impl Tempi {
    fn scrivi(&mut self, nome: &str) {
        self.0.sort_by(f64::total_cmp);
        let l = &self.0;
        if l.is_empty() {
            return println!("  {nome}: nessuna misura");
        }
        println!("  {nome}: {} misure, mediana {:.2} ms, 99% {:.2} ms, peggiore {:.2} ms", l.len(), l[l.len() / 2], l[(l.len() * 99) / 100], l[l.len() - 1]);
    }
}
fn controlla(b: &Battaglia) {
    let mut visti = std::collections::HashSet::new();
    for u in b.unita.iter().filter(|u: &&Unita| u.occupa()) {
        assert!(visti.insert(u.pos), "due sulla stessa casella: {}", u.nome);
        assert!(!b.forma.blocca(u.pos));
    }
}
fn main() {
    let tutti = |_: &str| Some(true);
    for (nemici, alleati, buio) in [(132, 12, false), (132, 17, false), (456, 36, false), (948, 44, false), (948, 44, true)] {
        let def = Definizione::leggi(&mappa(nemici, alleati, buio)).unwrap();
        let nuova = || Battaglia::nuova(&def, &eroi(), Rng { s: 3 }, &Opzioni { pozioni: 3, auto: Some(&tutti) }).unwrap();
        let mut prep = Tempi(vec![]);
        for _ in 0..10 {
            let t = Instant::now();
            let b = nuova();
            prep.0.push(ms(t));
            assert_eq!(b.unita.len() as i32, 8 + nemici + alleati);
        }
        println!("{} creature{}", 8 + nemici + alleati, if buio { " al buio con lanterna" } else { "" });
        prep.scrivi("preparazione");

        // tutta la battaglia a blocchi
        let mut b = nuova();
        let (mut blocchi, mut grandi, mut quanti) = (Tempi(vec![]), Tempi(vec![]), 0);
        while b.esito.is_none() && blocchi.0.len() < 1500 {
            let t = Instant::now();
            assert!(b.automatico_gruppo());
            let q = ms(t);
            blocchi.0.push(q);
            let turni = b.ev.iter().filter(|e| matches!(e, regole::Evento::Turno { .. })).count();
            quanti = quanti.max(turni);
            if turni * 5 >= nemici as usize {
                grandi.0.push(q);
            }
            controlla(&b);
        }
        blocchi.scrivi("blocchi");
        grandi.scrivi(&format!("blocchi grandi (fino a {quanti} turni)"));
        println!("  esito {:?} al round {}", b.esito, b.round);

        // un'azione alla volta, con le anteprime prima di ogni mossa degli eroi
        let mut b = nuova();
        let (mut azioni, mut fuoco, mut mov, mut bers, mut area, mut json_) = (Tempi(vec![]), Tempi(vec![]), Tempi(vec![]), Tempi(vec![]), Tempi(vec![]), Tempi(vec![]));
        let mut gira = 0;
        while b.esito.is_none() && azioni.0.len() < 6000 {
            let Some(u) = b.attivo() else { break };
            if b.unita[u].eroe() && b.unita[u].pf > 0 {
                let t = Instant::now();
                b.anteprima_movimento(u);
                mov.0.push(ms(t));
                let s = b.unita[u].scheda.clone();
                for w in &s.armi {
                    let t = Instant::now();
                    b.anteprima_bersagli(u, Mezzo::Arma(w));
                    bers.0.push(ms(t));
                }
                for m in &s.magie {
                    let t = Instant::now();
                    b.anteprima_bersagli(u, Mezzo::Magia(m));
                    bers.0.push(ms(t));
                    if m.forma.is_some() {
                        let q = b.unita[u].pos;
                        let t = Instant::now();
                        b.anteprima_area(u, m, p(q.x + 6, q.y), None);
                        area.0.push(ms(t));
                    }
                }
                gira += 1;
                if s.conosce("palla_fuoco") {
                    let q = b.unita[u].pos;
                    let az = Azione::leggi(&json!({"t": "magia", "id": "palla_fuoco", "x": q.x + 5, "y": q.y})).unwrap();
                    let t = Instant::now();
                    if b.agisci(&az).is_ok() {
                        fuoco.0.push(ms(t));
                    }
                }
            }
            let t = Instant::now();
            let az = b.decidi();
            if b.agisci(&az).is_err() {
                b.agisci(&Azione::di_tipo("fine")).unwrap();
            }
            azioni.0.push(ms(t));
            if azioni.0.len() % 400 == 0 {
                let t = Instant::now();
                let s = serde_json::to_string(&b).unwrap();
                json_.0.push(ms(t));
                if azioni.0.len() == 400 {
                    println!("  stato intero {} KB", s.len() / 1024);
                }
            }
        }
        azioni.scrivi("azione singola (scelta compresa)");
        fuoco.scrivi("palla di fuoco");
        mov.scrivi(&format!("anteprima movimento ({gira} volte)"));
        bers.scrivi("anteprima bersagli di un mezzo");
        area.scrivi("anteprima area");
        json_.scrivi("stato intero in JSON");
        // esplorazione con la folla che dorme
        let mut d = mappa(nemici, alleati, buio);
        d["esplora"] = json!(true);
        for n in d["nemici"].as_array_mut().unwrap() {
            n["sveglio"] = json!(false);
        }
        let mut b = Battaglia::nuova(&Definizione::leggi(&d).unwrap(), &eroi(), Rng { s: 3 }, &Opzioni::default()).unwrap();
        let mut passi = Tempi(vec![]);
        for i in 0..400 {
            if b.fase != Fase::Esplora {
                break;
            }
            let q = p(33 + i * 7 % 14, 24 + i * 5 % 12);
            let t = Instant::now();
            if b.agisci(&Azione::leggi(&json!({"t": "muovi", "x": q.x, "y": q.y})).unwrap()).is_ok() {
                passi.0.push(ms(t));
            }
        }
        passi.scrivi("spostamento in esplorazione");
    }
}
