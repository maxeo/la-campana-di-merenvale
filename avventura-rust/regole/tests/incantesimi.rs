//! Ogni incantesimo della SRD 5.1 di livello 0 e 1 che si usa in battaglia. Nel commento la pagina del PDF italiano.
//! Quelli che servono solo nella storia sono in `storia/tests/fuori.rs`.
use regole::anteprima::Mezzo;
use regole::schede::{magia, personaggio, Scheda, MAGIE};
use regole::stato::{Az, Forse, Morte};
use regole::{p, Azione, Battaglia, Definizione, Evento, Fase, Opzioni, Rng, P};
use serde_json::{json, Value};
use std::sync::Arc;

const IO: usize = 0;
const SERA: usize = 1;
const N: usize = 2;

/// Un prato di 24 caselle per 14 con «io» in (4,6), Sera in (3,6) e i nemici chiesti. Tocca a me.
fn mappa(celle: Vec<String>, magie: &[&str], nemici: &[(&str, i32, i32)], seme: i64) -> Battaglia {
    let mut io = personaggio("fenwald").unwrap();
    (io["id"], io["nome"], io["magie"], io["slot"], io["scuro"]) = (json!("io"), json!("Io"), json!(magie), json!({"1": 4}), json!(0));
    io["armi"] = json!(["pugnale", "bastone"]);
    let nemici: Vec<Value> = nemici.iter().map(|(t, x, y)| json!({"tipo": t, "x": x, "y": y, "n": 1})).collect();
    let def = json!({"id": "prato", "celle": celle, "gruppo": [[4, 6], [3, 6]], "nemici": nemici});
    let mut b = Battaglia::nuova(&Definizione::leggi(&def).unwrap(), &[io, personaggio("sera").unwrap()], Rng { s: seme }, &Opzioni { pozioni: 0, auto: None }).unwrap();
    b.unita[SERA].auto = Some(false);
    b.ordine = Some((0..b.unita.len() as u32).collect());
    tocca(&mut b, IO);
    b
}
fn campo(magie: &[&str], nemici: &[(&str, i32, i32)], seme: i64) -> Battaglia {
    mappa(vec![".".repeat(24); 14], magie, nemici, seme)
}
fn tocca(b: &mut Battaglia, i: usize) {
    b.t = Some(i);
    for u in &mut b.unita {
        u.reaz = Some(1);
    }
    b.unita[i].az = Some(Az { mov: b.velocita(i), azione: 1, bonus: 1, attacchi: Some(0), furtivo: Some(true), magia_bonus: false, magia_piena: false, scatto: false, rincorsa: 0, leggera: None, scarica: false, sotto: false });
}
fn id(b: &Battaglia, i: usize) -> String {
    b.unita[i].id.to_string()
}
fn fai(b: &mut Battaglia, v: Value) -> Result<(), String> {
    b.agisci(&Azione::leggi(&v).unwrap())
}
fn su(b: &mut Battaglia, m: &str, i: usize) -> Result<(), String> {
    let a = id(b, i);
    fai(b, json!({"t": "magia", "id": m, "a": a}))
}
fn verso(b: &mut Battaglia, m: &str, x: i32, y: i32) -> Result<(), String> {
    fai(b, json!({"t": "magia", "id": m, "x": x, "y": y}))
}
fn attacca(b: &mut Battaglia, i: usize, arma: &str) -> Result<(), String> {
    let a = id(b, i);
    fai(b, json!({"t": "attacca", "a": a, "arma": arma}))
}
fn fine(b: &mut Battaglia) {
    fai(b, json!({"t": "fine"})).unwrap();
}
/// Passa i turni, senza far muovere nessuno, finché non tocca a `i`.
fn fino_a(b: &mut Battaglia, i: usize) {
    for _ in 0..40 {
        fine(b);
        if b.attivo() == Some(i) {
            return;
        }
    }
    panic!("non tocca mai a {i}");
}
/// Prova i semi finché `f` dà qualcosa: così si vedono sia il successo sia il fallimento.
fn trova<T>(f: impl Fn(i64) -> Option<T>) -> T {
    (1..400).find_map(f).expect("nessun seme va bene")
}
fn danni(b: &Battaglia, i: usize) -> i32 {
    b.ev.iter().map(|e| if let Evento::Danno { id, n } = e { if *id == b.unita[i].id { *n } else { 0 } } else { 0 }).sum()
}
fn tiro(b: &Battaglia, nome: &str) -> Option<bool> {
    b.ev.iter().find_map(|e| if let Evento::D20 { nome: n, ok, .. } = e { if n.starts_with(nome) { *ok } else { None } } else { None })
}
fn racconto(b: &Battaglia) -> String {
    b.ev.iter().filter_map(|e| if let Evento::Testo { testo } = e { Some(testo.to_string()) } else { None }).collect::<Vec<_>>().join(" ")
}
/// Cambia la scheda di una creatura.
fn cambia(b: &mut Battaglia, i: usize, campi: Value) {
    let mut o = b.unita[i].scheda.fissi.clone();
    o.extend(campi.as_object().unwrap().clone());
    b.unita[i].scheda = Arc::new(Scheda::leggi(o).unwrap());
}
/// Un bandito: umanoide, capisce, Intelligenza 10.
fn umano(b: &mut Battaglia, i: usize) {
    cambia(b, i, json!({"natura": "umanoide", "capisce": true, "nonMorto": false, "tenacia": false, "immune": [], "car": {"for": 10, "des": 10, "cos": 10, "int": 10, "sag": 10, "car": 10}, "ts": []}));
}
fn slot(b: &Battaglia) -> i32 {
    b.unita[IO].slot(1)
}

/* ---------- trucchetti che colpiscono ---------- */
/// Raggio di gelo p. 194, Dardo di fuoco p. 150, Tocco gelido p. 216, Deflagrazione occulta p. 151, Produrre fiamma p. 192: attacco a distanza.
#[test]
fn trucchetti_a_distanza() {
    for (m, max) in [("raggio_gelo", 8), ("dardo_fuoco", 10), ("tocco_gelido", 8), ("deflagrazione_occulta", 10), ("produrre_fiamma", 8)] {
        let n = trova(|s| {
            let mut b = campo(&[m], &[("lupo", 9, 6)], s);
            b.unita[N].pf = 60;
            su(&mut b, m, N).unwrap();
            assert_eq!(b.unita[IO].az.as_ref().unwrap().azione, 0, "{m} costa un'azione");
            let colpito = tiro(&b, "").unwrap();
            assert_eq!(colpito, danni(&b, N) > 0);
            colpito.then(|| danni(&b, N))
        });
        assert!((1..=max * 2).contains(&n), "{m}: {n}");
        let mut b = campo(&[m], &[("lupo", 23, 6)], 1);
        b.unita[N].pos = p(if m == "produrre_fiamma" { 11 } else { 17 }, 6);
        b.rifai_griglia();
        let lontano = su(&mut b, m, N);
        assert_eq!(lontano.is_err(), matches!(m, "raggio_gelo" | "produrre_fiamma"), "{m}: gittata");
    }
}
/// Raggio di gelo p. 194: 3 metri in meno fino al mio prossimo turno.
#[test]
fn raggio_di_gelo_rallenta() {
    trova(|s| {
        let mut b = campo(&["raggio_gelo"], &[("lupo", 9, 6)], s);
        su(&mut b, "raggio_gelo", N).unwrap();
        (danni(&b, N) > 0 && b.unita[N].vivo()).then(|| {
            fino_a(&mut b, N);
            assert_eq!(b.unita[N].az.as_ref().unwrap().mov, 6);
        })
    });
}
/// Tocco gelido p. 216: niente cure, e un non morto attacca con svantaggio chi l'ha lanciato, fino alla fine del suo turno dopo.
#[test]
fn tocco_gelido() {
    trova(|s| {
        let mut b = campo(&["tocco_gelido"], &[("annegato", 5, 6)], s);
        su(&mut b, "tocco_gelido", N).unwrap();
        (danni(&b, N) > 0).then(|| {
            assert!(b.vantaggio(N, IO, false, false).d.contains(&"tocco gelido"));
            assert!(!b.vantaggio(N, SERA, false, false).d.contains(&"tocco gelido"));
            fino_a(&mut b, IO);
            assert_eq!(b.effetti.len(), 1, "le cure tornano all'inizio del mio turno");
            fine(&mut b);
            assert!(b.effetti.is_empty());
        })
    });
    // su un vivo: nessuna cura
    let mut b = campo(&["cura_ferite"], &[("lupo", 9, 6)], 3);
    b.unita[SERA].pf = 1;
    let e: Vec<Value> = vec![json!({"id": "tocco_gelido", "di": id(&b, N), "su": ["sera"], "fine": 9})];
    let mut v = serde_json::to_value(&b).unwrap();
    v["effetti"] = json!(e);
    b = Battaglia::leggi(v).unwrap();
    assert_eq!(su(&mut b, "cura_ferite", SERA).unwrap_err(), "Per ora non può essere curato.");
}
/// Stretta folgorante p. 211: tocco in mischia, e chi è colpito non fa attacchi di opportunità.
#[test]
fn stretta_folgorante() {
    trova(|s| {
        let mut b = campo(&["stretta_folgorante"], &[("annegato", 5, 6)], s);
        su(&mut b, "stretta_folgorante", N).unwrap();
        (danni(&b, N) > 0).then(|| {
            assert_eq!(b.unita[N].reaz, Some(0));
            fai(&mut b, json!({"t": "muovi", "x": 2, "y": 3})).unwrap();
            assert!(!racconto(&b).contains("opportunità"));
        })
    });
    let mut b = campo(&["stretta_folgorante"], &[("annegato", 6, 6)], 1);
    assert_eq!(su(&mut b, "stretta_folgorante", N).unwrap_err(), "Troppo lontano.");
    // in mischia non c'è svantaggio per il nemico vicino
    let b = campo(&["stretta_folgorante"], &[("annegato", 5, 6)], 1);
    let a = b.anteprima_bersagli(IO, Mezzo::Magia(magia("stretta_folgorante").unwrap()));
    assert_eq!(a[0].vantaggio.as_ref().unwrap().v, 0);
}
/// Fiamma sacra p. 160, Spruzzo velenoso p. 211, Beffa crudele p. 136: tiro salvezza o danni.
#[test]
fn trucchetti_con_tiro_salvezza() {
    for (m, x, max) in [("fiamma_sacra", 14, 8), ("spruzzo_velenoso", 6, 12), ("beffa_crudele", 14, 4)] {
        for atteso in [true, false] {
            trova(|s| {
                let mut b = campo(&[m], &[("lupo", x, 6)], s);
                b.unita[N].pf = 60;
                su(&mut b, m, N).unwrap();
                let ok = tiro(&b, "TS").unwrap();
                let n = danni(&b, N);
                assert!(if ok { n == 0 } else { (1..=max).contains(&n) }, "{m}: {ok} {n}");
                assert_eq!(b.ha_effetto(N, "beffa_crudele"), m == "beffa_crudele" && !ok);
                (ok == atteso).then_some(())
            });
        }
    }
    // i non morti sono immuni al veleno: l'incantesimo non parte
    let mut b = campo(&["spruzzo_velenoso"], &[("annegato", 5, 6)], 1);
    assert_eq!(su(&mut b, "spruzzo_velenoso", N).unwrap_err(), "È immune.");
}
/// Beffa crudele p. 136: svantaggio al prossimo attacco, uno solo.
#[test]
fn beffa_crudele_vale_un_attacco() {
    trova(|s| {
        let mut b = campo(&["beffa_crudele"], &[("lupo", 5, 6)], s);
        b.unita[N].pf = 60;
        su(&mut b, "beffa_crudele", N).unwrap();
        b.ha_effetto(N, "beffa_crudele").then(|| {
            fino_a(&mut b, N);
            assert!(b.vantaggio(N, IO, false, false).d.contains(&"beffa crudele"));
            attacca(&mut b, IO, "").unwrap();
            assert!(!b.ha_effetto(N, "beffa_crudele"));
        })
    });
}
/// Fiotto acido p. 160: uno o due bersagli entro 1,5 metri l'uno dall'altro.
#[test]
fn fiotto_acido() {
    let mut b = campo(&["fiotto_acido"], &[("lupo", 9, 6), ("lupo", 10, 6), ("lupo", 13, 6)], 1);
    let l = [id(&b, N), id(&b, N + 1), id(&b, N + 2)];
    assert_eq!(fai(&mut b, json!({"t": "magia", "id": "fiotto_acido", "bersagli": [l[0], l[2]]})).unwrap_err(), "I due bersagli devono essere vicini tra loro.");
    assert_eq!(fai(&mut b, json!({"t": "magia", "id": "fiotto_acido", "bersagli": [l[0], l[0]]})).unwrap_err(), "Scegli bersagli diversi.");
    fai(&mut b, json!({"t": "magia", "id": "fiotto_acido", "bersagli": [l[0], l[1]]})).unwrap();
    assert_eq!(b.ev.iter().filter(|e| matches!(e, Evento::D20 { .. })).count(), 2);
}
/// Dal 5° livello i trucchetti tirano due dadi; la Deflagrazione occulta ha due raggi (p. 151).
#[test]
fn trucchetti_al_quinto_livello() {
    let mut b = campo(&["deflagrazione_occulta", "dardo_fuoco"], &[("lupo", 9, 6), ("lupo", 10, 6)], 1);
    cambia(&mut b, IO, json!({"liv": 5}));
    let (x, y) = (id(&b, N), id(&b, N + 1));
    fai(&mut b, json!({"t": "magia", "id": "deflagrazione_occulta", "bersagli": [x, y]})).unwrap();
    assert_eq!(b.ev.iter().filter(|e| matches!(e, Evento::Attacco { .. })).count(), 2);
}
/// Colpo accurato p. 142: vantaggio al primo attacco, ma nel turno dopo.
#[test]
fn colpo_accurato() {
    let mut b = campo(&["colpo_accurato"], &[("annegato", 5, 6)], 1);
    b.unita[N].pf = 60;
    su(&mut b, "colpo_accurato", N).unwrap();
    assert!(b.concentrato(IO).is_some());
    assert!(!b.vantaggio(IO, N, false, false).s.contains(&"colpo accurato"));
    fino_a(&mut b, IO);
    assert!(b.vantaggio(IO, N, false, false).s.contains(&"colpo accurato"));
    attacca(&mut b, N, "bastone").unwrap();
    assert!(b.effetti.is_empty());
}

/* ---------- trucchetti che aiutano ---------- */
/// Luce p. 176: 6 metri di luce piena e altri 6 di fioca. Solo al buio.
#[test]
fn luce() {
    let mut b = campo(&["luce"], &[("lupo", 20, 6)], 1);
    assert_eq!(su(&mut b, "luce", IO).unwrap_err(), "Qui c’è già luce.");
    b.buio = true;
    su(&mut b, "luce", SERA).unwrap();
    assert_eq!([p(7, 6), p(11, 6), p(12, 6)].map(|q| b.luce(q)), [2, 1, 0]);
    // la luce segue chi la porta
    b.unita[SERA].pos = p(12, 6);
    b.rifai_griglia();
    assert_eq!(b.luce(p(12, 6)), 2);
}
/// Luci danzanti p. 177: quattro luci fioche, poi si spostano con un'azione bonus.
#[test]
fn luci_danzanti() {
    let mut b = campo(&["luci_danzanti"], &[("lupo", 20, 6)], 1);
    b.buio = true;
    verso(&mut b, "luci_danzanti", 10, 6).unwrap();
    assert_eq!(b.effetti[0].zona.len(), 4);
    assert_eq!(b.luce(p(10, 6)), 1);
    verso(&mut b, "luci_danzanti", 16, 6).unwrap();
    assert_eq!((b.luce(p(10, 6)), b.luce(p(16, 6)), b.effetti.len()), (0, 1, 1));
    assert_eq!(b.unita[IO].az.as_ref().unwrap().bonus, 0);
}
/// Produrre fiamma p. 192: in mano fa luce per 3 metri; scagliandola si spegne.
#[test]
fn produrre_fiamma_in_mano() {
    let mut b = campo(&["produrre_fiamma"], &[("lupo", 9, 6)], 1);
    b.buio = true;
    su(&mut b, "produrre_fiamma", IO).unwrap();
    assert_eq!([p(6, 6), p(8, 6), p(9, 6)].map(|q| b.luce(q)), [2, 1, 0]);
    tocca(&mut b, IO);
    b.buio = false;
    su(&mut b, "produrre_fiamma", N).unwrap();
    assert!(b.effetti.is_empty());
}
/// Guida p. 166: un d4 in più a una prova che sta per fallire. Resistenza p. 196: lo stesso per i tiri salvezza.
#[test]
fn guida_e_resistenza() {
    trova(|s| {
        let mut b = campo(&["guida"], &[("lupo", 20, 6)], s);
        su(&mut b, "guida", SERA).unwrap();
        b.unita[SERA].cond.trattenuto = true;
        fino_a(&mut b, SERA);
        fai(&mut b, json!({"t": "libera"})).unwrap();
        // tirato il dado, l'incantesimo finisce
        (!b.ha_effetto(SERA, "guida")).then_some(())
    });
    trova(|s| {
        let mut b = campo(&["resistenza"], &[("lupo", 20, 6)], s);
        su(&mut b, "resistenza", SERA).unwrap();
        (b.unita[SERA].pf, b.unita[SERA].morte, b.unita[SERA].stabile) = (0, Forse::C(Morte::default()), Some(false));
        fine(&mut b);
        (!b.ha_effetto(SERA, "resistenza")).then(|| assert!(racconto(&b).contains("con la magia")))
    });
}
/// Salvare i morenti p. 200: stabile senza tirare.
#[test]
fn salvare_i_morenti() {
    let mut b = campo(&["salvare_morenti"], &[("lupo", 20, 6)], 1);
    assert_eq!(su(&mut b, "salvare_morenti", SERA).unwrap_err(), "Non ha bisogno di soccorso.");
    (b.unita[SERA].pf, b.unita[SERA].morte) = (0, Forse::C(Morte { ok: 0, no: 2 }));
    su(&mut b, "salvare_morenti", SERA).unwrap();
    assert!(b.unita[SERA].stabile() && b.unita[SERA].pf == 0);
}
/// Randello incantato p. 195: 1d8 e la caratteristica da incantatore, per bastoni e randelli.
#[test]
fn randello_incantato() {
    let mut b = campo(&["randello_incantato"], &[("annegato", 5, 6)], 1);
    let bastone = |b: &Battaglia| b.anteprima_bersagli(IO, Mezzo::Arma(regole::schede::arma("bastone").unwrap()))[0].bonus.unwrap();
    let prima = bastone(&b);
    su(&mut b, "randello_incantato", IO).unwrap();
    assert_eq!(b.unita[IO].az.as_ref().unwrap().azione, 1, "è un'azione bonus");
    let s = b.unita[IO].scheda.clone();
    assert_eq!(bastone(&b) - prima, s.modif(s.inc_car) - s.modif(0));
    cambia(&mut b, IO, json!({"armi": ["pugnale"]}));
    b.effetti.clear();
    tocca(&mut b, IO);
    assert_eq!(su(&mut b, "randello_incantato", IO).unwrap_err(), "Serve un randello o un bastone.");
}
/// I numeri che legge la plancia sono quelli del tiro, con ogni cosa che li cambia: randello incantato, ira, ruggine, una mano occupata, favore divino.
#[test]
fn la_plancia_dice_i_numeri_del_tiro() {
    let campo = |s: i64, prepara: &dyn Fn(&mut Battaglia)| {
        let mut b = campo(&["randello_incantato", "favore_divino"], &[("annegato", 5, 6)], s);
        cambia(&mut b, IO, json!({"armi": ["bastone", "mazza"], "car": {"for": 12, "des": 14, "cos": 14, "int": 18, "sag": 10, "car": 10}}));
        b.unita[N].pf = 500;
        prepara(&mut b);
        tocca(&mut b, IO);
        b.ev.clear();
        b
    };
    let nudo = |_: &mut Battaglia| {};
    let randello = |b: &mut Battaglia| su(b, "randello_incantato", IO).unwrap();
    let ira = |b: &mut Battaglia| b.unita[IO].cond.ira = Some(b.round + 10);
    let ruggine = |b: &mut Battaglia| {
        b.unita[IO].ris.get_or_insert_default().insert("ruggine_mazza".into(), json!(2));
    };
    let favore = |b: &mut Battaglia| su(b, "favore_divino", IO).unwrap();
    let tutto = |b: &mut Battaglia| {
        randello(b);
        ira(b);
    };
    let casi: [(&str, &str, &dyn Fn(&mut Battaglia), i64, &str, (i32, i32)); 7] = [
        ("niente", "bastone", &nudo, 3, "1d6+1", (2, 7)),
        ("randello", "bastone", &randello, 6, "1d8+4", (5, 12)),
        ("randello, altra arma", "mazza", &randello, 3, "1d6+1", (2, 7)),
        ("ira", "mazza", &ira, 3, "1d6+3", (4, 9)),
        ("randello e ira", "bastone", &tutto, 6, "1d8+6", (7, 14)),
        ("ruggine", "mazza", &ruggine, 3, "1d6−1", (0, 5)),
        ("favore divino", "mazza", &favore, 3, "1d6+1", (3, 11)),
    ];
    for (caso, arma, prepara, bonus, danno, estremi) in casi {
        let (mut min, mut max) = (i32::MAX, i32::MIN);
        for s in 1..400 {
            let mut b = campo(s, prepara);
            let v = b.foglio_attacchi(IO).into_iter().find(|w| w["id"] == arma).unwrap();
            assert_eq!((&v["bonus"], &v["danno"], v["in_piu"].is_string()), (&json!(bonus), &json!(danno), caso == "favore divino"), "{caso}");
            let a = id(&b, N);
            fai(&mut b, json!({"t": "attacca", "a": a, "arma": arma})).unwrap();
            let Some(Evento::D20 { n, bonus: tirato, ok, .. }) = b.ev.iter().find(|e| matches!(e, Evento::D20 { .. })) else { panic!("{caso}: nessun tiro") };
            assert_eq!(*tirato, Some(bonus as i32), "{caso}");
            if *ok == Some(true) && *n != 20 {
                let d = 500 - b.unita[N].pf;
                (min, max) = (min.min(d), max.max(d));
            }
        }
        assert_eq!((min, max), estremi, "{caso}");
    }
}
/// Mano magica p. 178: apre una porta non chiusa a chiave entro 9 metri; in battaglia rovescia il banco. Servitore inosservato p. 206: lo stesso, entro 18 metri, fuori dagli scontri.
#[test]
fn mano_magica_e_servitore() {
    let def = |x: i32, piu: Value| {
        let mut porta = json!({"id": "porta", "nome": "Porta", "x": x, "y": 6, "apre": true, "testo": "Si apre."});
        porta.as_object_mut().unwrap().extend(piu.as_object().unwrap().clone());
        let mut io = personaggio("fenwald").unwrap();
        io["magie"] = json!(["mano_magica", "servitore_inosservato"]);
        let mut celle = vec![".".repeat(24); 14];
        celle[6].replace_range(x as usize..x as usize + 1, "+");
        let d = json!({"id": "prato", "celle": celle, "gruppo": [[4, 6]], "nemici": [], "cose": [porta], "esplora": true});
        Battaglia::nuova(&Definizione::leggi(&d).unwrap(), &[io], Rng { s: 1 }, &Opzioni { pozioni: 0, auto: None }).unwrap()
    };
    let mano = |b: &mut Battaglia, m: &str| fai(b, json!({"t": "magia", "id": m, "cosa": "porta"}));
    let mut b = def(9, json!({}));
    assert_eq!(b.fase, Fase::Esplora);
    mano(&mut b, "mano_magica").unwrap();
    assert_eq!(b.forma.cella(p(9, 6)), '\'');
    assert_eq!(mano(&mut def(9, json!({"serve": "chiave"})), "mano_magica").unwrap_err(), "È chiusa a chiave.");
    let mut b = def(14, json!({}));
    assert_eq!(mano(&mut b, "mano_magica").unwrap_err(), "Troppo lontano.");
    mano(&mut b, "servitore_inosservato").unwrap();
    assert_eq!(slot(&b), 1);
}

/* ---------- primo livello: danni ---------- */
/// Dardo incantato p. 151: tre dardi da 1d4+1, uno in più per livello dello slot, divisi come si vuole.
#[test]
fn dardo_incantato() {
    let mut b = campo(&["dardo_incantato"], &[("lupo", 9, 6), ("lupo", 10, 6)], 1);
    let (x, y) = (id(&b, N), id(&b, N + 1));
    fai(&mut b, json!({"t": "magia", "id": "dardo_incantato", "bersagli": [x, y, y]})).unwrap();
    assert!((2..=5).contains(&danni(&b, N)) && (4..=10).contains(&danni(&b, N + 1)));
    assert_eq!(slot(&b), 3);
}
/// Mani brucianti p. 177: cono di 4,5 metri, 3d6, metà con Destrezza, anche agli amici. Il cono dritto è largo 1, 3 e 3 caselle (p. 115).
#[test]
fn mani_brucianti() {
    let b = campo(&["mani_brucianti"], &[("lupo", 5, 6)], 1);
    let m = magia("mani_brucianti").unwrap();
    let mut dritto: Vec<P> = b.area(IO, m, p(9, 6), None);
    dritto.sort_by_key(|q| (q.x, q.y));
    assert_eq!(dritto, [p(5, 6), p(6, 5), p(6, 6), p(6, 7), p(7, 5), p(7, 6), p(7, 7)]);
    assert!(b.area(IO, m, p(7, 9), None).iter().all(|q| q.x > 4 && q.y > 6 || q.x == 4 || q.y == 6));
    for salvo in [true, false] {
        trova(|s| {
            let mut b = campo(&["mani_brucianti"], &[("lupo", 6, 6)], s);
            b.unita[N].pf = 60;
            b.unita[SERA].pos = p(7, 6);
            b.rifai_griglia();
            verso(&mut b, "mani_brucianti", 6, 6).unwrap();
            assert!(danni(&b, SERA) > 0, "prende anche gli amici");
            let n = danni(&b, N);
            assert!(if tiro(&b, "TS") == Some(true) { n <= 9 } else { n >= 3 });
            (tiro(&b, "TS") == Some(salvo)).then_some(())
        });
    }
    let mut b = campo(&["mani_brucianti"], &[("lupo", 6, 6)], 1);
    assert_eq!(verso(&mut b, "mani_brucianti", 4, 6).unwrap_err(), "Scegli una direzione.");
}
/// Onda tonante p. 186: cubo di 4,5 metri, 2d8 e spinta di 3 metri.
#[test]
fn onda_tonante() {
    trova(|s| {
        let mut b = campo(&["onda_tonante"], &[("annegato", 5, 6)], s);
        b.unita[N].pf = 60;
        verso(&mut b, "onda_tonante", 5, 6).unwrap();
        (tiro(&b, "TS") == Some(false)).then(|| assert_eq!(b.unita[N].pos, p(7, 6)))
    });
}
/// Infliggi ferite p. 171: attacco in mischia, 3d10. Dardo tracciante p. 151: 4d6 e vantaggio al prossimo attacco.
#[test]
fn infliggi_ferite_e_dardo_tracciante() {
    for (m, max) in [("infliggi_ferite", 30), ("dardo_tracciante", 24)] {
        let n = trova(|s| {
            let mut b = campo(&[m], &[("annegato", 5, 6)], s);
            b.unita[N].pf = 90;
            su(&mut b, m, N).unwrap();
            assert_eq!(slot(&b), 3);
            (danni(&b, N) > 0).then(|| {
                assert_eq!(b.unita[N].cond.segnato.is_some(), m == "dardo_tracciante");
                danni(&b, N)
            })
        });
        assert!((3..=max * 2).contains(&n));
    }
    assert_eq!(su(&mut campo(&["infliggi_ferite"], &[("annegato", 7, 6)], 1), "infliggi_ferite", N).unwrap_err(), "Troppo lontano.");
}
/// Intimorire infernale p. 172: reazione a chi ferisce, 2d10, metà con Destrezza. Si può spegnere.
#[test]
fn intimorire_infernale() {
    let colpito = |s: i64, spento: bool| {
        let mut b = campo(&["intimorire_infernale"], &[("lupo", 5, 6)], s);
        (b.unita[IO].pf, b.unita[N].pf) = (60, 60);
        if spento {
            fai(&mut b, json!({"t": "reazione", "id": "intimorire_infernale"})).unwrap();
        }
        fino_a(&mut b, N);
        attacca(&mut b, IO, "").unwrap();
        (danni(&b, IO) > 0).then_some(b)
    };
    let b = trova(|s| colpito(s, false));
    assert!(danni(&b, N) > 0 && slot(&b) == 3 && b.unita[IO].reaz == Some(0));
    let b = trova(|s| colpito(s, true));
    assert!(danni(&b, N) == 0 && slot(&b) == 4);
}

/* ---------- primo livello: cure e difese ---------- */
/// Cura ferite p. 150 e Parola guaritrice p. 188.
#[test]
fn cure() {
    for (m, bonus) in [("cura_ferite", 0), ("parola_guaritrice", 1)] {
        let mut b = campo(&[m], &[("lupo", 20, 6)], 5);
        assert_eq!(su(&mut b, m, SERA).unwrap_err(), "Non ha ferite.");
        b.unita[SERA].pf = 1;
        su(&mut b, m, SERA).unwrap();
        let a = b.unita[IO].az.as_ref().unwrap();
        assert!(b.unita[SERA].pf > 1 && (a.azione, a.bonus) == (bonus, 1 - bonus));
    }
}
/// Armatura magica p. 134: 13 + Destrezza. Con lo Scudo della fede (p. 204) si somma +2.
#[test]
fn armatura_magica_e_scudo_della_fede() {
    let mut b = campo(&["armatura_magica", "scudo_fede"], &[("lupo", 20, 6)], 1);
    let nuda = b.unita[IO].ca;
    su(&mut b, "scudo_fede", IO).unwrap();
    assert_eq!(b.unita[IO].ca, nuda + 2);
    // nello stesso turno, dopo un incantesimo bonus, niente altro con slot (p. 114)
    assert_eq!(su(&mut b, "armatura_magica", IO).unwrap_err(), "Dopo un incantesimo bonus puoi lanciare solo un trucchetto.");
    fino_a(&mut b, IO);
    su(&mut b, "armatura_magica", IO).unwrap();
    assert_eq!(b.unita[IO].ca, 15 + b.unita[IO].scheda.modif(1));
    fai(&mut b, json!({"t": "smetti"})).unwrap();
    assert_eq!(b.unita[IO].ca, 13 + b.unita[IO].scheda.modif(1));
}
/// Scudo p. 204: +5 anche contro il colpo che l'ha provocato, fino all'inizio del mio turno. Solo se basta.
#[test]
fn scudo() {
    trova(|s| {
        let mut b = campo(&["scudo"], &[("lupo", 5, 6)], s);
        b.unita[IO].pf = 60;
        let ca = b.unita[IO].ca;
        assert_eq!(su(&mut b, "scudo", IO).unwrap_err(), "Parte da solo quando serve.");
        fino_a(&mut b, N);
        attacca(&mut b, IO, "").unwrap();
        b.ha_effetto(IO, "scudo").then(|| {
            assert_eq!((danni(&b, IO), b.unita[IO].ca, slot(&b), b.unita[IO].reaz), (0, ca + 5, 3, Some(0)));
            assert_eq!(tiro(&b, ""), Some(false));
            fino_a(&mut b, IO);
            assert_eq!(b.unita[IO].ca, ca);
        })
    });
}
/// Vita falsata p. 221: 1d4+4 punti temporanei, che si perdono per primi e non si sommano (p. 113).
#[test]
fn vita_falsata() {
    let mut b = campo(&["vita_falsata"], &[("lupo", 5, 6)], 1);
    su(&mut b, "vita_falsata", IO).unwrap();
    let t = b.unita[IO].temp.unwrap();
    assert_eq!(serde_json::to_value(&b).unwrap()["unita"][0]["temp"], json!(t));
    assert!((5..=8).contains(&t));
    fino_a(&mut b, N);
    let pf = b.unita[IO].pf;
    trova(|s| {
        let mut v = serde_json::to_value(&b).unwrap();
        v["rng"]["s"] = json!(s);
        let mut b = Battaglia::leggi(v).unwrap();
        attacca(&mut b, IO, "").unwrap();
        let (n, resta) = (danni(&b, IO), b.unita[IO].temp.unwrap_or(0));
        racconto(&b).contains("assorbono").then(|| {
            assert_eq!(b.unita[IO].pf, pf - n);
            assert!(resta < t && (n == 0 || resta == 0), "prima quelli temporanei");
        })
    });
}
/// Eroismo p. 155: punti temporanei a ogni inizio di turno.
#[test]
fn eroismo() {
    let mut b = campo(&["eroismo"], &[("lupo", 20, 6)], 1);
    su(&mut b, "eroismo", SERA).unwrap();
    fine(&mut b);
    let s = b.unita[IO].scheda.clone();
    assert_eq!((b.attivo(), b.unita[SERA].temp), (Some(SERA), Some(s.modif(s.inc_car))));
    fino_a(&mut b, IO);
    fai(&mut b, json!({"t": "smetti"})).unwrap();
    assert_eq!(b.unita[SERA].temp, None);
}
/// Benedizione p. 136 e Anatema p. 130: 1d4 in più o in meno a tiri per colpire e tiri salvezza, fino a tre creature.
#[test]
fn benedizione_e_anatema() {
    let mut b = campo(&["benedizione", "anatema"], &[("annegato", 5, 6)], 1);
    fai(&mut b, json!({"t": "magia", "id": "benedizione", "bersagli": ["io", "sera"]})).unwrap();
    let spada = |b: &Battaglia| b.anteprima_bersagli(SERA, Mezzo::Arma(regole::schede::arma("spada_lunga").unwrap()))[0].probabilita.unwrap();
    b.unita[SERA].pos = p(5, 7);
    b.unita[N].ca = 16;
    b.rifai_griglia();
    let con = spada(&b);
    b.effetti.clear();
    assert!(con - spada(&b) >= 10, "in media 2,5 su 20");
    fino_a(&mut b, SERA);
    let b = trova(|s| {
        let mut b = campo(&["anatema"], &[("annegato", 5, 6)], s);
        su(&mut b, "anatema", N).unwrap();
        assert_eq!(b.ha_effetto(N, "anatema"), tiro(&b, "TS Carisma") == Some(false));
        b.ha_effetto(N, "anatema").then_some(b)
    });
    assert_eq!(b.concentrato(IO), Some(0));
    let mut b = b;
    fino_a(&mut b, N);
    attacca(&mut b, IO, "").unwrap();
    assert!(racconto(&b).contains("Anatema −"));
}
/// Santuario p. 200: chi attacca tira su Saggezza o perde il colpo; finisce se il protetto attacca.
#[test]
fn santuario() {
    trova(|s| {
        let mut b = campo(&["santuario"], &[("annegato", 5, 6)], s);
        su(&mut b, "santuario", IO).unwrap();
        assert!(b.concentrato(IO).is_none());
        fino_a(&mut b, N);
        attacca(&mut b, IO, "").unwrap();
        racconto(&b).contains("Non ne ha il coraggio").then(|| {
            assert_eq!((danni(&b, IO), b.unita[N].az.as_ref().unwrap().azione), (0, 0));
            fino_a(&mut b, IO);
            attacca(&mut b, N, "bastone").unwrap();
            assert!(b.effetti.is_empty());
        })
    });
}
/// Protezione dal bene e dal male p. 193: i non morti attaccano con svantaggio, le bestie no.
#[test]
fn protezione_dal_bene_e_dal_male() {
    let mut b = campo(&["protezione_bene_male"], &[("annegato", 5, 6), ("lupo", 5, 7)], 1);
    su(&mut b, "protezione_bene_male", IO).unwrap();
    assert!(b.vantaggio(N, IO, false, false).d.contains(&"bersaglio protetto"));
    assert!(!b.vantaggio(N + 1, IO, false, false).d.contains(&"bersaglio protetto"));
}
/// Ritirata rapida p. 199: scatto subito e poi con l'azione bonus. Passo veloce p. 189: 3 metri in più.
#[test]
fn piu_veloci() {
    let mut b = campo(&["ritirata_rapida", "passo_veloce"], &[("lupo", 20, 6)], 1);
    let v = b.unita[IO].scheda.vel;
    su(&mut b, "ritirata_rapida", IO).unwrap();
    let a = b.unita[IO].az.clone().unwrap();
    assert_eq!((a.mov, a.azione, a.bonus), (v * 2, 1, 0));
    fino_a(&mut b, IO);
    fai(&mut b, json!({"t": "scatto"})).unwrap();
    let a = b.unita[IO].az.clone().unwrap();
    assert_eq!((a.mov, a.azione, a.bonus), (v * 2, 1, 0));
    su(&mut b, "passo_veloce", SERA).unwrap();
    fine(&mut b);
    assert_eq!(b.unita[SERA].az.as_ref().unwrap().mov, b.unita[SERA].scheda.vel + 2);
}
/// Favore divino p. 159: 1d4 in più. Marchio del cacciatore p. 178: 1d6 in più, e si sposta quando il bersaglio cade.
#[test]
fn favore_divino_e_marchio() {
    for (m, che) in [("favore_divino", "favore divino"), ("marchio_cacciatore", "marchio")] {
        trova(|s| {
            let mut b = campo(&[m], &[("annegato", 5, 6), ("lupo", 5, 7)], s);
            b.unita[N].pf = 60;
            su(&mut b, m, if m == "favore_divino" { IO } else { N }).unwrap();
            attacca(&mut b, N, "bastone").unwrap();
            (danni(&b, N) > 0).then(|| {
                assert!(racconto(&b).contains(&format!("di {che}")), "{}", racconto(&b));
                if m == "marchio_cacciatore" {
                    fino_a(&mut b, IO);
                    assert_eq!(su(&mut b, m, N).unwrap_err(), "Ce l’ha già.");
                    b.unita[N].pf = 0;
                    b.rifai_griglia();
                    su(&mut b, m, N + 1).unwrap();
                    assert!(b.ha_effetto(N + 1, m) && slot(&b) == 3);
                }
            })
        });
    }
}
/// Bacche benefiche p. 135: dieci bacche da 1 punto ferita, un'azione l'una.
#[test]
fn bacche_benefiche() {
    let mut b = campo(&["bacche_benefiche"], &[("lupo", 20, 6)], 1);
    fai(&mut b, json!({"t": "magia", "id": "bacche_benefiche"})).unwrap();
    b.unita[SERA].pf = 3;
    fine(&mut b);
    fai(&mut b, json!({"t": "bacca"})).unwrap();
    assert_eq!((b.bacche, b.unita[SERA].pf, b.unita[SERA].az.as_ref().unwrap().azione), (9, 4, 0));
}

/* ---------- primo livello: controllo ---------- */
/// Sonno p. 209: dal più debole, non sui non morti né su chi non può essere affascinato (la melma, p. 377).
#[test]
fn sonno() {
    let mut b = campo(&["sonno"], &[("ratto", 14, 6), ("annegato", 15, 6), ("melma", 16, 6)], 2);
    (b.unita[N + 1].pf, b.unita[N + 2].pf) = (1, 1);
    verso(&mut b, "sonno", 14, 6).unwrap();
    assert_eq!([N, N + 1, N + 2].map(|i| b.unita[i].cond.dorme()), [true, false, false]);
    // chi dorme già si salta e non consuma il tiro; la magia non addormenta gli elfi (p. 3)
    let mut b = campo(&["sonno"], &[("ratto", 14, 6), ("lupo", 15, 6)], 2);
    b.unita[N].cond.dorme = Some(3);
    let mut elfo = b.unita[N + 1].scheda.fissi.clone();
    elfo.insert("razza".into(), "Elfa".into());
    b.unita[N + 1].scheda = regole::schede::Scheda::leggi(elfo).unwrap().into();
    b.unita[N + 1].pf = 1;
    let presi = b.anteprima_area(IO, regole::schede::magia("sonno").unwrap(), p(14, 6), None).presi;
    assert_eq!(presi.iter().map(|q| q.impedimento).collect::<Vec<_>>(), [Some("Dorme già."), Some("È immune.")]);
    verso(&mut b, "sonno", 14, 6).unwrap();
    assert!(b.unita[N].cond.dorme != Some(10) && !b.unita[N + 1].cond.dorme());
}
/// Spruzzo colorato p. 210: acceca dal più debole finché bastano 6d10 punti ferita, fino al mio prossimo turno.
#[test]
fn spruzzo_colorato() {
    let mut b = campo(&["spruzzo_colorato"], &[("ratto", 5, 6), ("lupo", 6, 6), ("melma", 7, 6)], 1);
    b.unita[N + 1].pf = 90;
    verso(&mut b, "spruzzo_colorato", 6, 6).unwrap();
    assert_eq!([N, N + 1, N + 2].map(|i| b.accecato(i)), [true, false, false], "la melma è immune");
    assert!(b.vantaggio(IO, N, false, false).s.contains(&"non ti vede") && b.vantaggio(N, IO, false, false).d.contains(&"non lo vedi"));
    fino_a(&mut b, IO);
    assert!(!b.accecato(N));
}
/// Unto p. 219: terreno difficile per 1 minuto; chi è dentro, chi entra e chi ci finisce il turno tira su Destrezza o cade prono.
#[test]
fn unto() {
    let mut b = campo(&["unto"], &[("annegato", 9, 6), ("melma", 12, 6)], 1);
    verso(&mut b, "unto", 6, 6).unwrap();
    assert_eq!(b.effetti[0].zona, [p(6, 6), p(7, 6), p(6, 7), p(7, 7)]);
    assert!(b.lenta(p(6, 6)) && !b.lenta(p(8, 6)) && b.concentrato(IO).is_none());
    // il costo doppio e il rischio si vedono nell'anteprima
    let m = b.anteprima_movimento(IO);
    let casella = |x: i32, y: i32| m.caselle.iter().position(|c| c[0] == x && c[1] == y);
    let k = casella(6, 6).unwrap();
    assert_eq!(m.caselle[k][2], 3);
    assert!(m.scivola.contains(&k) && !m.scivola.contains(&casella(5, 6).unwrap()));
    trova(|s| {
        let mut v = serde_json::to_value(&b).unwrap();
        v["rng"]["s"] = json!(s);
        let mut b = Battaglia::leggi(v).unwrap();
        fai(&mut b, json!({"t": "muovi", "x": 6, "y": 7})).unwrap();
        b.unita[IO].cond.prono.then(|| {
            // rialzarsi costa metà della velocità (p. 104)
            tocca(&mut b, IO);
            assert_eq!(b.anteprima_movimento(IO).alzarsi, b.velocita(IO) / 2);
            fai(&mut b, json!({"t": "alzati"})).unwrap();
            assert_eq!(b.unita[IO].az.as_ref().unwrap().mov, b.velocita(IO) - b.velocita(IO) / 2);
        })
    });
    // chi ci sta sotto cade subito; la melma non può essere prona
    trova(|s| {
        let mut b = campo(&["unto"], &[("annegato", 9, 6), ("melma", 10, 6)], s);
        verso(&mut b, "unto", 9, 6).unwrap();
        assert!(!b.unita[N + 1].cond.prono);
        b.unita[N].cond.prono.then(|| {
            assert!(b.vantaggio(IO, N, true, false).d.contains(&"bersaglio a terra"));
            b.unita[SERA].pos = p(8, 6);
            b.rifai_griglia();
            assert!(b.vantaggio(SERA, N, false, false).s.contains(&"bersaglio a terra"));
            // chi gioca da solo si rialza per prima cosa
            tocca(&mut b, N);
            assert_eq!(b.decidi().t, "alzati");
        })
    });
}
/// Nube di nebbia p. 184: sfera di 6 metri che gira gli angoli; dentro non si vede. Creare o distruggere acqua p. 149: la disperde.
#[test]
fn nube_di_nebbia() {
    let mut b = campo(&["nube_nebbia", "creare_distruggere_acqua"], &[("annegato", 12, 6)], 1);
    let b0 = b.vede(IO, p(12, 6));
    verso(&mut b, "nube_nebbia", 12, 6).unwrap();
    assert!(b0 && !b.vede(IO, p(12, 6)) && !b.vede(N, p(4, 6)));
    assert_eq!(b.ora[b.forma.k(p(12, 6))], 0, "sparisce anche dalla mappa");
    assert!(b.concentrato(IO).is_some());
    tocca(&mut b, IO);
    b.unita[IO].pos = p(9, 6);
    b.rifai_griglia();
    verso(&mut b, "creare_distruggere_acqua", 11, 6).unwrap();
    assert!(b.vede(IO, p(12, 6)));
    // dietro un muro la nebbia ci arriva dalla porta, non attraverso
    let mut celle = vec![".".repeat(24); 14];
    for r in &mut celle {
        r.replace_range(14..15, "#");
    }
    let mut b = mappa(celle, &["nube_nebbia"], &[("annegato", 20, 6)], 1);
    verso(&mut b, "nube_nebbia", 12, 6).unwrap();
    assert!(b.effetti[0].zona.iter().all(|q| q.x < 14));
}
/// Intralciare p. 172: terreno difficile, e chi fallisce su Forza resta trattenuto finché non si libera.
#[test]
fn intralciare() {
    trova(|s| {
        let mut b = campo(&["intralciare"], &[("annegato", 10, 6)], s);
        verso(&mut b, "intralciare", 10, 6).unwrap();
        assert_eq!(b.effetti[0].zona.len(), 16);
        b.trattenuto(N).then(|| {
            assert!(b.vantaggio(IO, N, true, false).s.contains(&"bersaglio trattenuto"));
            fino_a(&mut b, N);
            assert_eq!(b.decidi().t, "libera");
            assert_eq!(fai(&mut b, json!({"t": "muovi", "x": 9, "y": 6})).unwrap_err(), "I rampicanti lo trattengono.");
            // si libera con Forza contro la mia difficoltà
            for _ in 0..80 {
                tocca(&mut b, N);
                if fai(&mut b, json!({"t": "libera"})).is_err() {
                    break;
                }
            }
            assert!(!b.trattenuto(N) && !b.effetti[0].zona.is_empty());
        })
    });
}
/// Luminescenza p. 177: chi fallisce brilla, e chi lo attacca ha vantaggio.
#[test]
fn luminescenza() {
    trova(|s| {
        let mut b = campo(&["luminescenza"], &[("annegato", 10, 6)], s);
        verso(&mut b, "luminescenza", 10, 6).unwrap();
        b.ha_effetto(N, "luminescenza").then(|| {
            assert!(b.vantaggio(IO, N, true, false).s.contains(&"il bersaglio brilla"));
            assert!(!b.lenta(p(10, 6)));
        })
    });
}
/// Risata incontenibile p. 198: a terra e incapace di agire, con un altro tiro a ogni turno e a ogni ferita. Non vale con Intelligenza 4 o meno.
#[test]
fn risata_incontenibile() {
    assert_eq!(su(&mut campo(&["risata_incontenibile"], &[("lupo", 6, 6)], 1), "risata_incontenibile", N).unwrap_err(), "Non funziona su chi ha Intelligenza 4 o meno.");
    trova(|s| {
        let mut b = campo(&["risata_incontenibile"], &[("annegato", 6, 6)], s);
        umano(&mut b, N);
        su(&mut b, "risata_incontenibile", N).unwrap();
        b.incapacitato(N).then(|| {
            assert!(b.unita[N].cond.prono);
            fino_a(&mut b, N);
            assert_eq!(b.decidi().t, "fine");
            assert_eq!(attacca(&mut b, IO, "").unwrap_err(), "Non può agire.");
            for _ in 0..200 {
                if !b.incapacitato(N) {
                    return;
                }
                fine(&mut b);
            }
            panic!("ride per sempre");
        })
    });
}
/// Charme su persone p. 141 e Amicizia con gli animali p. 130: non attacca chi l'ha incantato, finché nessuno gli fa male.
#[test]
fn affascinati() {
    assert_eq!(su(&mut campo(&["charme_persone"], &[("lupo", 6, 6)], 1), "charme_persone", N).unwrap_err(), "Funziona solo sugli umanoidi.");
    assert_eq!(su(&mut campo(&["amicizia_animali"], &[("annegato", 6, 6)], 1), "amicizia_animali", N).unwrap_err(), "Funziona solo sulle bestie.");
    for m in ["charme_persone", "amicizia_animali"] {
        trova(|s| {
            let mut b = campo(&[m, "dardo_incantato"], &[("lupo", 5, 6)], s);
            if m == "charme_persone" {
                umano(&mut b, N);
            }
            b.unita[N].pf = 60;
            su(&mut b, m, N).unwrap();
            b.ha_effetto(N, m).then(|| {
                fino_a(&mut b, N);
                assert_ne!(b.decidi().a.as_deref(), Some("io"), "cerca un altro");
                assert_eq!(attacca(&mut b, IO, "").unwrap_err(), "È affascinato: non vuole fargli del male.");
                fino_a(&mut b, IO);
                su(&mut b, "dardo_incantato", N).unwrap();
                assert!(!b.ha_effetto(N, m), "gli abbiamo fatto male");
            })
        });
    }
}
/// Comando p. 143: «Fermo», e perde il prossimo turno. Non sui non morti.
#[test]
fn comando() {
    assert_eq!(su(&mut campo(&["comando"], &[("annegato", 6, 6)], 1), "comando", N).unwrap_err(), "Non funziona sui non morti.");
    assert_eq!(su(&mut campo(&["comando"], &[("lupo", 6, 6)], 1), "comando", N).unwrap_err(), "Non capisce gli ordini.");
    trova(|s| {
        let mut b = campo(&["comando"], &[("annegato", 5, 6)], s);
        umano(&mut b, N);
        su(&mut b, "comando", N).unwrap();
        b.ha_effetto(N, "comando").then(|| {
            fino_a(&mut b, N);
            assert_eq!(b.decidi().t, "fine");
            fine(&mut b);
            assert!(b.effetti.is_empty());
        })
    });
}
/// Individuazione del bene e del male p. 170: sente i non morti entro 9 metri, anche dietro il legno ma non dietro la pietra.
#[test]
fn individuazione_del_bene_e_del_male() {
    let muro = |c: &str| {
        let mut celle = vec![".".repeat(24); 14];
        for r in &mut celle {
            r.replace_range(7..8, "#");
        }
        celle[6].replace_range(7..8, c);
        let mut b = mappa(celle, &["individuazione_bene_male"], &[("annegato", 9, 6), ("lupo", 9, 8)], 1);
        fai(&mut b, json!({"t": "magia", "id": "individuazione_bene_male"})).unwrap();
        racconto(&b)
    };
    assert!(muro("+").contains("un non morto a est, a 7,5 metri"));
    assert!(!muro("#").contains("non morto"));
}

/* ---------- concentrazione, slot, anteprime ---------- */
/// Concentrazione p. 116: una alla volta; tiro su Costituzione a ogni ferita (10 o metà dei danni); finisce a 0 punti ferita.
#[test]
fn concentrazione() {
    let mut b = campo(&["scudo_fede", "nube_nebbia", "protezione_bene_male"], &[("lupo", 5, 6)], 1);
    su(&mut b, "scudo_fede", SERA).unwrap();
    let ca = b.unita[SERA].ca;
    fino_a(&mut b, IO);
    su(&mut b, "protezione_bene_male", SERA).unwrap();
    assert_eq!((b.effetti.len(), b.unita[SERA].ca), (1, ca - 2));
    for resiste in [true, false] {
        trova(|s| {
            let mut v = serde_json::to_value(&b).unwrap();
            v["rng"]["s"] = json!(s);
            let mut b = Battaglia::leggi(v).unwrap();
            b.unita[IO].pf = 60;
            fino_a(&mut b, N);
            attacca(&mut b, IO, "").unwrap();
            if danni(&b, IO) == 0 {
                return None;
            }
            assert!(racconto(&b).contains("contro 10"));
            assert_eq!(b.concentrato(IO).is_some(), tiro(&b, "TS Costituzione").unwrap());
            (tiro(&b, "TS Costituzione") == Some(resiste)).then_some(())
        });
    }
    trova(|s| {
        let mut v = serde_json::to_value(&b).unwrap();
        v["rng"]["s"] = json!(s);
        let mut b = Battaglia::leggi(v).unwrap();
        b.unita[IO].pf = 1;
        fino_a(&mut b, N);
        attacca(&mut b, IO, "").unwrap();
        (b.unita[IO].pf == 0).then(|| assert!(b.effetti.is_empty()))
    });
}
/// Le durate in round: 1 minuto sono dieci dei miei turni.
#[test]
fn durate() {
    let mut b = campo(&["benedizione"], &[("lupo", 20, 6)], 1);
    su(&mut b, "benedizione", IO).unwrap();
    for i in 0..10 {
        assert!(b.ha_effetto(IO, "benedizione"), "round {i}");
        fino_a(&mut b, IO);
    }
    assert!(b.effetti.is_empty());
}
/// Salvare e ricaricare non cambia niente, con ogni effetto in corso.
#[test]
fn gli_effetti_si_salvano() {
    let mut b = campo(&["nube_nebbia", "santuario", "unto", "vita_falsata", "scudo"], &[("annegato", 9, 6)], 1);
    for (m, x) in [("nube_nebbia", 12), ("unto", 9)] {
        verso(&mut b, m, x, 6).unwrap();
        tocca(&mut b, IO);
    }
    su(&mut b, "santuario", SERA).unwrap();
    tocca(&mut b, IO);
    su(&mut b, "vita_falsata", IO).unwrap();
    fai(&mut b, json!({"t": "reazione", "id": "scudo"})).unwrap();
    let v = serde_json::to_value(&b).unwrap();
    let c = Battaglia::leggi(v.clone()).unwrap();
    assert_eq!(serde_json::to_value(&c).unwrap(), v);
    assert!(c.lenta(p(9, 6)) && !c.vede(IO, p(12, 6)));
}
/// Ogni incantesimo da battaglia o si lancia o dice perché no, e l'anteprima risponde per tutti.
#[test]
fn nessuno_resta_senza_risposta() {
    assert_eq!(MAGIE.iter().filter(|m| m.liv <= 1).count(), 73);
    for m in MAGIE.iter() {
        for buio in [false, true] {
            let mut b = campo(&[&*m.id], &[("lupo", 5, 6), ("annegato", 5, 7)], 4);
            b.buio = buio;
            b.unita[SERA].pf = 1;
            b.anteprima_bersagli(IO, Mezzo::Magia(m));
            if m.forma.is_some() {
                assert!(!b.anteprima_area(IO, m, p(6, 6), None).caselle.is_empty(), "{}", m.id);
            }
            for i in [IO, SERA, N, N + 1] {
                let prima = serde_json::to_value(&b).unwrap();
                let az = Azione::leggi(&json!({"t": "magia", "id": &*m.id, "a": id(&b, i)})).unwrap();
                let rifiuto = b.rifiuto(&az);
                assert_eq!(serde_json::to_value(&b).unwrap(), prima, "{}: il controllo ha cambiato lo stato", m.id);
                let mut c = Battaglia::leggi(prima).unwrap();
                assert_eq!(c.agisci(&az).err(), rifiuto, "{}", m.id);
            }
        }
    }
}
/// Cento scontri giocati da soli con tutti gli incantesimi addosso: nessun blocco.
#[test]
fn da_soli_arrivano_in_fondo() {
    let tutti: Vec<&str> = MAGIE.iter().map(|m| &*m.id).collect();
    for s in 0..100 {
        let mut b = campo(&tutti, &[("lupo", 9, 5), ("annegato", 10, 7), ("ratto", 11, 6), ("melma", 12, 6)], s);
        for u in &mut b.unita[..2] {
            u.auto = Some(true);
        }
        let mut giri = 0;
        while b.esito.is_none() && b.automatico_gruppo() {
            giri += 1;
            assert!(giri < 3000, "seme {s}");
        }
        assert!(b.esito.is_some());
    }
}
