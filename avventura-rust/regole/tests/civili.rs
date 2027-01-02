//! I civili della fontana: i passi dalla ferita alla morte, l'azione bonus per salvarli, i rinforzi, i tre avvicinamenti, gli scontri salvati prima.
use regole::{catalogo::mappe, schede::personaggio};
use regole::{dist, p, Azione, Battaglia, Definizione, Evento, Lato, Opzioni, Rng, P};
use serde_json::{json, Value};

const SQUADRA: [&str; 4] = ["sera", "fenwald", "pizzik", "hilde"];
fn def(primo: &str, rete: bool) -> Definizione {
    let mut d = Definizione::leggi(&mappe()["fontana"]).unwrap();
    (d.primo, d.rete_subito) = (Some(primo.into()), rete);
    d
}
/// La fontana con un terzo annegato in arrivo: nel gioco sono due, ma i rinforzi il motore li sa fare.
fn con_rinforzo() -> Definizione {
    let mut m = mappe()["fontana"].clone();
    m["arrivi"] = json!([{"tipo": "annegato", "x": 9, "y": 5, "round": 3, "vuoto": true, "testo": "Un terzo annegato esce dalla vasca."}]);
    let mut d = Definizione::leggi(&m).unwrap();
    (d.primo, d.rete_subito) = (Some("no".into()), false);
    d
}
fn lotta(d: &Definizione, seme: i64) -> Battaglia {
    let g: Vec<Value> = SQUADRA.iter().map(|i| personaggio(i).unwrap()).collect();
    Battaglia::nuova(d, &g, Rng { s: seme }, &Opzioni { pozioni: 0, auto: None }).unwrap()
}
fn cambia(b: &Battaglia, f: impl FnOnce(&mut Value)) -> Battaglia {
    let mut v = serde_json::to_value(b).unwrap();
    f(&mut v);
    Battaglia::leggi(v).unwrap()
}
/// Mette di turno `chi`, accanto a un punto, con le azioni piene.
fn tocca(b: &Battaglia, chi: &str, dove: P) -> Battaglia {
    let i = b.trova(chi).unwrap();
    cambia(b, |v| {
        v["ordine"] = json!([chi]).as_array().unwrap().iter().chain(v["ordine"].as_array().unwrap().iter().filter(|x| *x != chi)).cloned().collect();
        v["t"] = json!(0);
        (v["unita"][i]["x"], v["unita"][i]["y"]) = (json!(dove.x), json!(dove.y));
        v["unita"][i]["az"] = json!({"mov": 6, "azione": 1, "bonus": 1, "attacchi": 0, "furtivo": true});
    })
}
fn az(v: Value) -> Azione {
    Azione::leggi(&v).unwrap()
}
/// Un annegato di fianco a `chi` colpisce finché non prende: un passo solo.
fn colpo(b: &Battaglia, chi: &str) -> Battaglia {
    let n = b.unita.iter().find(|u| u.lato == Lato::N).unwrap().id.to_string();
    let q = b.unita[b.trova(chi).unwrap()].pos;
    for s in 1..200 {
        let mut c = cambia(&tocca(b, &n, p(q.x + 1, q.y)), |v| v["rng"]["s"] = json!(s * 7919));
        c.agisci(&az(json!({"t": "attacca", "a": chi}))).unwrap();
        if c.ev.iter().any(|e| matches!(e, Evento::Danno { .. })) {
            return c;
        }
    }
    panic!("non colpisce mai {chi}");
}
/// `chi` mette in salvo `a`, standogli accanto.
fn soccorso(b: &Battaglia, chi: &str, a: &str) -> Battaglia {
    let q = b.unita[b.trova(a).unwrap()].pos;
    let mut b = tocca(b, chi, p(q.x - 1, q.y));
    b.agisci(&az(json!({"t": "usa", "a": a}))).unwrap();
    b
}
const TUTTI: [&str; 7] = ["tessa", "elio", "cordaio", "lina", "fornaia", "tito", "pescatore"];
fn sorti(b: &Battaglia) -> [&'static str; 7] {
    TUTTI.map(|id| sorte(b, id))
}
fn sorte(b: &Battaglia, id: &str) -> &'static str {
    b.sorti().into_iter().find(|s| &*s.id == id).map(|s| s.come).unwrap()
}
fn segno(b: &Battaglia, k: &str) -> i64 {
    b.segni.get(k).and_then(Value::as_i64).unwrap_or(0)
}
/// Sette persone su sette caselle: un colpo tocca solo chi lo prende, il primo ferisce e il secondo uccide, anche se in mezzo si salva e si ricarica.
#[test]
fn ognuno_per_se() {
    let b = lotta(&def("no", false), 5);
    let caselle: std::collections::BTreeSet<(i32, i32)> = TUTTI.iter().map(|id| b.unita[b.trova(id).unwrap()].pos).map(|q| (q.x, q.y)).collect();
    assert_eq!((caselle.len(), b.unita.iter().filter(|u| u.lato == Lato::C).count()), (7, 7));
    for (i, id) in TUTTI.iter().enumerate() {
        let atteso = |come| std::array::from_fn(|k| if k == i { come } else { "salva" });
        let c = b.trova(id).unwrap();
        let nome = b.unita[c].nome.trim_start_matches(['i', 'l', 'a', ' ']).to_lowercase();
        let b1 = cambia(&colpo(&b, id), |_| {});
        assert_eq!(sorti(&b1), atteso("ferita"));
        assert!(b1.unita[c].vivo() && b1.log.last().unwrap().to_lowercase().contains(&nome), "il ferito resta dov'è, e si sa chi è");
        let b2 = colpo(&b1, id);
        assert!(b2.unita[c].via() && b2.unita[c].morto() && b2.ev.iter().any(|e| matches!(e, Evento::Cade { id: x } if &**x == *id)), "{id}: la pedina se ne va");
        assert!(b2.log.iter().any(|r| r.to_lowercase().contains(&nome) && (r.contains("non respira più") || r.contains("non risponde"))));
        let b2 = cambia(&b2, |_| {});
        assert_eq!((sorti(&b2), segno(&b2, "morti"), segno(&b2, "ferite")), (atteso("morta"), 1, 0));
    }
}
/// Si porta via una persona sola: il parente resta in piazza, può morire, e non cambia la sorte di chi è già fuori.
#[test]
fn si_salva_uno_solo() {
    for (a, b) in [("tessa", "elio"), ("cordaio", "lina"), ("fornaia", "tito")] {
        for (salvo, esposto) in [(a, b), (b, a)] {
            let b = soccorso(&lotta(&def("no", false), 5), "hilde", salvo);
            let (s, e) = (b.trova(salvo).unwrap(), b.trova(esposto).unwrap());
            assert!(b.unita[s].via() && !b.unita[e].via(), "{salvo} sì, {esposto} no");
            assert!(b.segni["chi"][salvo] == "hilde" && b.segni["chi"].get(esposto).is_none());
            let b = cambia(&colpo(&cambia(&b, |_| {}), esposto), |_| {});
            assert_eq!((sorte(&b, salvo), sorte(&b, esposto)), ("salva", "ferita"));
            // da ferito si può ancora portare via
            let c = soccorso(&b, "fenwald", esposto);
            assert_eq!((sorte(&c, esposto), &c.segni["chi"][esposto], &c.segni["chi"][salvo]), ("ferita", &json!("fenwald"), &json!("hilde")));
            // oppure muore da solo
            let b = cambia(&colpo(&b, esposto), |_| {});
            assert_eq!((sorte(&b, salvo), sorte(&b, esposto), segno(&b, "salve"), segno(&b, "morti")), ("salva", "morta", 1, 1));
        }
    }
}
#[test]
fn salvare_costa_la_bonus() {
    let b = lotta(&def("no", false), 5);
    let mut b = tocca(&b, "sera", p(8, 9));
    assert!(b.salva_con_bonus(b.trova("sera").unwrap()));
    b.agisci(&az(json!({"t": "usa", "a": "tessa"}))).unwrap();
    let a = b.unita[0].az.clone().unwrap();
    assert_eq!((a.azione, a.bonus, segno(&b, "salve")), (1, 0, 1));
    assert_eq!(b.segni["chi"]["tessa"], "sera");
    // senza più bonus si spende l'azione; senza niente è rifiutata
    let mut b = cambia(&b, |v| (v["unita"][0]["x"], v["unita"][0]["y"]) = (json!(11), json!(11)));
    b.agisci(&az(json!({"t": "usa", "a": "pescatore"}))).unwrap();
    let a = b.unita[0].az.clone().unwrap();
    assert_eq!((a.azione, a.bonus), (0, 0));
    let mut b = cambia(&b, |v| (v["unita"][0]["x"], v["unita"][0]["y"]) = (json!(16), json!(8)));
    assert!(b.rifiuto(&az(json!({"t": "usa", "a": "fornaia"}))).is_some());
    let mut c = tocca(&b, "sera", p(2, 4));
    assert_eq!(c.rifiuto(&az(json!({"t": "usa", "a": "fornaia"}))).as_deref(), Some("Devi essere accanto."));
    // le altre cose costano ancora l'azione
    let mut c = tocca(&b, "sera", p(5, 3));
    c.agisci(&az(json!({"t": "usa", "cosa": "pentole"}))).unwrap();
    assert_eq!(c.unita[0].az.as_ref().map(|a| (a.azione, a.bonus)), Some((0, 1)));
}
/// Due dall'inizio alla fine, a tutti i livelli.
#[test]
fn due_a_ogni_livello() {
    for liv in ["racconto", "equilibrata", "tattica", "implacabile"] {
        for primo in ["voce", "conto", "armi"] {
            let mut b = lotta(&def(primo, false).con_difficolta(liv).unwrap(), 7);
            let annegati = |b: &Battaglia| b.unita.iter().filter(|u| u.lato == Lato::N).count();
            assert_eq!(annegati(&b), 2, "{liv} {primo}");
            while b.esito.is_none() && b.round < 9 {
                assert_eq!(annegati(&b), 2, "{liv} {primo}, round {}", b.round);
                b.agisci(&az(json!({"t": "fine"}))).unwrap();
            }
        }
    }
}
#[test]
fn il_terzo_annegato() {
    let annegati = |b: &Battaglia| b.unita.iter().filter(|u| u.lato == Lato::N).count();
    // al terzo round
    let mut b = lotta(&con_rinforzo(), 3);
    while b.round < 3 {
        assert_eq!(annegati(&b), 2);
        b.agisci(&az(json!({"t": "fine"}))).unwrap();
    }
    assert_eq!(annegati(&b), 3);
    // o appena gli altri sono a terra: lo scontro non è finito
    let b = lotta(&con_rinforzo(), 3);
    let (n1, n2) = (b.trova("annegato1").unwrap(), b.trova("annegato2").unwrap());
    for s in 1..100 {
        let mut b = cambia(&tocca(&b, "sera", p(12, 8)), |v| {
            (v["unita"][n1]["pf"], v["unita"][n2]["pf"], v["rng"]["s"]) = (json!(0), json!(1), json!(s * 7919));
        });
        b.agisci(&az(json!({"t": "attacca", "a": "annegato2", "arma": "spada_lunga"}))).unwrap();
        if b.unita[n2].vivo() {
            assert_eq!(annegati(&b), 2);
            continue;
        }
        assert!(b.esito.is_none() && b.round == 1 && annegati(&b) == 3);
        assert!(b.ordine_id().unwrap().contains(&"annegato3") && b.ev.iter().any(|e| matches!(e, Evento::Arriva { .. })));
        assert_eq!(b.attivo().map(|i| &*b.unita[i].id), Some("sera"), "il turno resta a chi ce l'ha");
        // caduto anche lui, è finita, e chi è in piazza è salvo
        let n3 = b.trova("annegato3").unwrap();
        let mut c = cambia(&b, |v| v["unita"][n3]["pf"] = json!(0));
        c.agisci(&az(json!({"t": "schiva"}))).unwrap_or_else(|_| c.agisci(&az(json!({"t": "fine"}))).unwrap());
        assert_eq!((c.esito.as_deref(), segno(&c, "salve")), (Some("vinta"), 7));
        return;
    }
    panic!("il secondo non cade mai");
}
/// Persa: muore chi era ferito ed è ancora in piazza, una volta sola; gli altri se la cavano.
#[test]
fn fine_persa() {
    let mut b = lotta(&def("no", false), 5);
    for chi in ["tessa", "lina", "fornaia", "fornaia", "tito"] {
        b = colpo(&b, chi);
    }
    let b = soccorso(&b, "hilde", "tito");
    let chiudi = |esito: &str| {
        let mut c = cambia(&b, |v| v["esito"] = json!(esito));
        c.chiudi_civili();
        c.chiudi_civili();
        cambia(&c, |_| {}) // e dopo un salvataggio non si ripete
    };
    let mut c = chiudi("persa");
    c.chiudi_civili();
    assert_eq!(sorti(&c), ["morta", "salva", "salva", "morta", "morta", "ferita", "salva"]);
    assert_eq!(["salve", "ferite", "morti"].map(|k| segno(&c, k)), [3, 1, 3]);
    let c = chiudi("vinta");
    assert_eq!(sorti(&c), ["ferita", "salva", "salva", "ferita", "morta", "ferita", "salva"]);
    assert_eq!(["salve", "ferite", "morti"].map(|k| segno(&c, k)), [3, 3, 1]);
}
#[test]
fn avvicinamenti() {
    for s in 1..40 {
        // la voce: i due più vicini alla vasca già fuori, e nel primo round gli annegati cercano chi ha gridato
        let mut b = lotta(&def("voce", true), s);
        assert_eq!((&b.segni["chi"]["tessa"], &b.segni["chi"]["cordaio"], segno(&b, "salve")), (&json!("sera"), &json!("sera"), 2));
        assert!(!b.unita.iter().any(|u| u.cond.trattenuto), "senza Tessa non c'è la rete");
        while b.round == 1 {
            let (i, prima) = (b.attivo().unwrap(), b.ev.len());
            let (qui, sera) = (b.unita[i].pos, b.unita[0].pos);
            b.agisci(&if b.unita[i].lato == Lato::N { b.decidi() } else { az(json!({"t": "fine"})) }).unwrap();
            if b.unita[i].lato == Lato::N && b.unita[i].pos != qui {
                assert!(dist(b.unita[i].pos, sera) < dist(qui, sera), "va verso la voce ({prima})");
            }
        }
        // il conto: ogni compagno accanto a una persona diversa, le più esposte per prime
        let b = lotta(&def("conto", false), s);
        for (chi, civile) in [("fenwald", "tessa"), ("pizzik", "cordaio"), ("hilde", "pescatore")] {
            assert_eq!(dist(b.unita[b.trova(chi).unwrap()].pos, b.unita[b.trova(civile).unwrap()].pos), 1, "{chi}");
        }
        // le armi: il primo turno degli annegati passa a vuoto, il secondo no
        let mut b = lotta(&def("armi", false), s);
        let fermi: Vec<P> = b.unita.iter().filter(|u| u.lato == Lato::N).map(|u| u.pos).collect();
        while b.round == 1 {
            let a = if b.unita[b.attivo().unwrap()].lato == Lato::N { b.decidi() } else { az(json!({"t": "fine"})) };
            b.agisci(&a).unwrap();
        }
        assert_eq!(b.unita.iter().filter(|u| u.lato == Lato::N).map(|u| u.pos).collect::<Vec<_>>(), fermi);
        assert!(segno(&b, "ferite") == 0 && b.unita.iter().filter(|u| u.eroe()).all(|u| u.pf == u.scheda.pf_max));
        // la rete di Tessa
        let b = lotta(&def("no", true), s);
        assert_eq!(b.unita.iter().filter(|u| u.cond.trattenuto).count(), 1);
        assert_eq!(segno(&b, "rete"), 1, "la storia sa che la rete è servita");
        assert!(!b.rete && b.log.iter().any(|r| r.starts_with("Tessa getta la rete")));
    }
}
/// I compagni salvano chi hanno accanto con la bonus e poi combattono; fra due, prima il ferito in pericolo.
#[test]
fn i_compagni_hanno_buonsenso() {
    let b = lotta(&def("no", false), 5);
    let mut b = tocca(&b, "sera", p(10, 9)); // accanto a Tessa e a un annegato
    assert_eq!((&*b.decidi().t, b.decidi().a.as_deref()), ("usa", Some("tessa")));
    let a = b.decidi();
    b.agisci(&a).unwrap();
    assert_eq!(&*b.decidi().t, "attacca");
    let b = colpo(&lotta(&def("no", false), 5), "pescatore");
    let b = tocca(&b, "sera", p(10, 10)); // fra Tessa illesa e il pescatore ferito
    let a = b.decidi();
    assert!(a.t == "muovi" || a.a.as_deref() == Some("pescatore"), "{a:?}");
}
/// Uno scontro cominciato prima: i feriti di allora sono già via, e si finisce senza errori.
#[test]
fn scontri_di_prima() {
    for s in 1..60 {
        let mut b = cambia(&lotta(&def("no", false), s), |v| {
            let o = v["unita"].as_array_mut().unwrap();
            o.retain(|u| !["elio", "lina", "tito"].iter().any(|x| u["id"] == *x)); // allora erano quattro
            for u in o.iter_mut().filter(|u| u["id"] == "tessa" || u["id"] == "cordaio") {
                if u["id"] == "tessa" {
                    u["nome"] = json!("i figli di Tessa");
                } else {
                    (u["via"], u["ferita"]) = (json!(true), json!(true));
                }
            }
            v["segni"] = json!({"ferite": 1});
        });
        assert_eq!(sorte(&b, "cordaio"), "ferita");
        while b.esito.is_none() {
            let a = b.decidi();
            b.agisci(&a).or_else(|_| b.agisci(&az(json!({"t": "fine"})))).unwrap();
            assert!(b.round < 80);
        }
        assert_eq!(segno(&b, "salve") + segno(&b, "ferite") + segno(&b, "morti"), 4);
        assert_eq!(b.unita.iter().filter(|u| u.lato == Lato::N).count(), 2);
    }
}
