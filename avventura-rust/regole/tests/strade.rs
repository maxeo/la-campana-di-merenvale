//! Le strade a parità di metri, e gli id doppi.
use regole::{catalogo::mappe, schede::personaggio};
use regole::{p, Battaglia, Definizione, Opzioni, Ostacoli, Rng};
use serde_json::{json, Value};

fn lotta(mappa: &Value, chi: &[&str]) -> Result<Battaglia, String> {
    let gruppo: Vec<Value> = chi.iter().map(|i| personaggio(i).unwrap()).collect();
    Battaglia::nuova(&Definizione::leggi(mappa)?, &gruppo, Rng { s: 7 }, &Opzioni { pozioni: 0, auto: None })
}
/// La stessa battaglia su un'altra pianta, con le sole unità che servono.
fn su(b: &Battaglia, celle: Vec<String>, unita: Vec<Value>) -> Battaglia {
    let mut v = serde_json::to_value(b).unwrap();
    (v["w"], v["h"]) = (json!(celle[0].len()), json!(celle.len()));
    v["celle"] = json!(celle);
    v["ordine"] = unita.iter().map(|u| u["id"].clone()).collect();
    v["t"] = json!(0);
    v["unita"] = unita.into();
    (v["ora"], v["visti"], v["cose"], v["luci"]) = (json!({}), json!({}), json!([]), json!([]));
    Battaglia::leggi(v).unwrap()
}
#[test]
fn a_parita_di_metri_la_strada_e_la_piu_dritta() {
    let b = lotta(&mappe()["fontana"], &["sera"]).unwrap();
    let sera = serde_json::to_value(&b).unwrap()["unita"][0].clone();
    let mut n = 0;
    for da in [p(4, 3), p(0, 0), p(6, 8)] {
        let mut u = sera.clone();
        (u["x"], u["y"]) = (json!(da.x), json!(da.y));
        let b = su(&b, vec![".".repeat(12); 9], vec![u]);
        let t = b.raggiungibili(0, 20, Ostacoli::Tutti, None);
        for k in t.ordine.iter().map(|k| *k as usize) {
            let (a, dx, dy) = (b.forma.punto(k), (b.forma.punto(k).x - da.x).abs(), (b.forma.punto(k).y - da.y).abs());
            let via: Vec<_> = t.percorso(k).into_iter().map(|q| b.forma.punto(q)).collect();
            assert_eq!(t.costo(k), dx.max(dy));
            assert_eq!(via.len() as i32, t.costo(k) + 1);
            for q in &via {
                assert!((a.x.min(da.x)..=a.x.max(da.x)).contains(&q.x) && (a.y.min(da.y)..=a.y.max(da.y)).contains(&q.y), "da {da:?} a {a:?} passa da {q:?}");
            }
            assert_eq!(via.windows(2).filter(|v| v[0].x != v[1].x && v[0].y != v[1].y).count() as i32, dx.min(dy));
            n += 1;
        }
    }
    assert!(n > 300, "caselle: {n}");
}
/// Fermarsi prima (`fino`) non deve cambiare la strada: né coi muri, né col terreno lento, né in mezzo alla folla.
#[test]
fn fermarsi_prima_da_la_stessa_strada() {
    let b = lotta(&mappe()["fontana"], &["sera"]).unwrap();
    let sera = serde_json::to_value(&b).unwrap()["unita"][0].clone();
    let (mut r, mut n, mut storte) = (Rng { s: 5 }, 0, 0);
    let mut caso = move |m: u32| (r.caso() * m as f64) as u32;
    for _ in 0..40 {
        let celle: Vec<String> = (0..14).map(|_| (0..18).map(|_| ['#', '#', '~', '~', '~', '%', '.', '.', '.', '.', '.', '.'][caso(12) as usize]).collect()).collect();
        let mut libere: Vec<(usize, usize)> = (0..14).flat_map(|y| (0..18).map(move |x| (x, y))).filter(|(x, y)| celle[*y].as_bytes()[*x] == b'.').collect();
        let unita = (0..14)
            .map(|i| {
                let (x, y) = libere.swap_remove(caso(libere.len() as u32) as usize);
                let mut u = sera.clone();
                (u["id"], u["x"], u["y"]) = (json!(format!("u{i}")), json!(x), json!(y));
                if i % 3 == 1 {
                    u["lato"] = json!("n");
                }
                u
            })
            .collect();
        let b = su(&b, celle, unita);
        for (max, o) in [(999, Ostacoli::Tutti), (999, Ostacoli::SenzaCompagni), (9, Ostacoli::Tutti), (999, Ostacoli::Nessuno)] {
            let t = b.raggiungibili(0, max, o, None);
            for k in t.ordine.iter().map(|k| *k as usize) {
                let via = t.percorso(k);
                assert_eq!(b.raggiungibili(0, max, o, Some(k)).percorso(k), via);
                n += 1;
                storte += (via.len() > 6) as i32;
            }
        }
    }
    assert!(n > 5000 && storte > 1000, "{n} {storte}");
}
#[test]
fn due_id_uguali_non_si_accettano() {
    let mut m = mappe()["fontana"].clone();
    m["civili"][0]["id"] = json!("sera");
    assert_eq!(lotta(&m, &["sera"]).err().as_deref(), Some("Ci sono due «sera»."));
    // chi arriva con un nome già preso passa al primo numero libero
    let mut m = mappe()["fontana"].clone();
    m["nemici"][0]["id"] = json!("sera");
    let b = lotta(&m, &["sera"]).unwrap();
    assert_eq!(b.unita.iter().filter(|u| &*u.id == "sera").count(), 1);
    assert!(b.unita.iter().any(|u| &*u.id == "annegato1"));
    // e un salvataggio che li ha non si legge
    let mut v = serde_json::to_value(&b).unwrap();
    v["unita"][1]["id"] = v["unita"][0]["id"].clone();
    assert!(Battaglia::leggi(v).is_err());
}
