//! Le regole che prima erano diverse dalla SRD 5.1. Nel commento la pagina del PDF italiano.
use regole::anteprima::Mezzo;
use regole::schede::{arma, livello5, magia, personaggio, Scheda};
use regole::stato::{Az, Segnato};
use regole::{p, Azione, Battaglia, Definizione, Evento, Fase, Opzioni, Rng, P};
use serde_json::{json, Value};
use std::sync::Arc;

const IO: usize = 0;
const SERA: usize = 1;
const N: usize = 2;

/// Un prato di 24 caselle per 14 con «io» in (4,6), Sera in (3,6) e i nemici chiesti. Tocca a me.
fn campo_di(mut io: Value, nemici: &[(&str, i32, i32)], seme: i64) -> Battaglia {
    (io["id"], io["nome"]) = (json!("io"), json!("Io"));
    let nemici: Vec<Value> = nemici.iter().map(|(t, x, y)| json!({"tipo": t, "x": x, "y": y, "n": 1})).collect();
    let def = json!({"id": "prato", "celle": vec![".".repeat(24); 14], "gruppo": [[4, 6], [3, 6]], "nemici": nemici});
    let mut b = Battaglia::nuova(&Definizione::leggi(&def).unwrap(), &[io, personaggio("sera").unwrap()], Rng { s: seme }, &Opzioni { pozioni: 0, auto: None }).unwrap();
    b.unita[SERA].auto = Some(false);
    b.ordine = Some((0..b.unita.len() as u32).collect());
    tocca(&mut b, IO);
    b
}
fn campo(chi: &str, nemici: &[(&str, i32, i32)], seme: i64) -> Battaglia {
    campo_di(personaggio(chi).unwrap(), nemici, seme)
}
fn mago(magie: &[&str], slot: Value, nemici: &[(&str, i32, i32)], seme: i64) -> Battaglia {
    let mut io = personaggio("fenwald").unwrap();
    (io["magie"], io["slot"]) = (json!(magie), slot);
    campo_di(io, nemici, seme)
}
fn tocca(b: &mut Battaglia, i: usize) {
    b.t = Some(i);
    for u in &mut b.unita {
        u.reaz = Some(1);
    }
    b.unita[i].az = Some(Az { mov: b.velocita(i), azione: 1, bonus: 1, attacchi: Some(0), furtivo: Some(true), magia_bonus: false, magia_piena: false, scatto: false, rincorsa: 0, leggera: None, scarica: false, sotto: false });
}
fn fai(b: &mut Battaglia, v: Value) -> Result<(), String> {
    b.agisci(&Azione::leggi(&v).unwrap())
}
fn colpisci(b: &mut Battaglia, c: usize, arma: &str) -> Result<(), String> {
    let a = b.unita[c].id.to_string();
    fai(b, json!({"t": "attacca", "a": a, "arma": arma}))
}
fn vai(b: &mut Battaglia, x: i32, y: i32) -> Result<(), String> {
    fai(b, json!({"t": "muovi", "x": x, "y": y}))
}
fn metti(b: &mut Battaglia, i: usize, x: i32, y: i32) {
    b.unita[i].pos = p(x, y);
    b.rifai_griglia();
}
fn cambia(b: &mut Battaglia, i: usize, campi: Value) {
    let mut o = b.unita[i].scheda.fissi.clone();
    o.extend(campi.as_object().unwrap().clone());
    b.unita[i].scheda = Arc::new(Scheda::leggi(o).unwrap());
}
fn trova<T>(f: impl Fn(i64) -> Option<T>) -> T {
    (1..600).find_map(f).expect("nessun seme va bene")
}
fn danni(b: &Battaglia, i: usize) -> Vec<i32> {
    b.ev.iter().filter_map(|e| if let Evento::Danno { id, n } = e { (*id == b.unita[i].id).then_some(*n) } else { None }).collect()
}
fn racconto(b: &Battaglia) -> String {
    b.ev.iter().filter_map(|e| if let Evento::Testo { testo } = e { Some(testo.to_string()) } else { None }).collect::<Vec<_>>().join(" ")
}
/// Il numero scritto subito prima di `dopo`.
fn numero(t: &str, dopo: &str) -> i32 {
    let prima = &t[..t.find(dopo).unwrap_or_else(|| panic!("«{dopo}» non c'è in: {t}"))];
    prima.rsplit(|c: char| !c.is_ascii_digit()).next().unwrap().parse().unwrap()
}
fn copia(b: &Battaglia) -> Battaglia {
    Battaglia::leggi(serde_json::to_value(b).unwrap()).unwrap()
}

/// Dardo tracciante p. 151: il bagliore dura fino alla fine del turno successivo di chi l'ha lanciato.
#[test]
fn dardo_tracciante_fino_alla_fine_del_turno() {
    let mut b = campo("pizzik", &[("annegato", 12, 6)], 1);
    b.unita[N].cond.segnato = Some(Segnato { di: IO as u32, r: b.round });
    fai(&mut b, json!({"t": "fine"})).unwrap();
    assert!(b.unita[N].cond.segnato.is_some(), "non finisce nel turno in cui è lanciato");
    while b.attivo() != Some(IO) {
        fai(&mut b, json!({"t": "fine"})).unwrap();
    }
    assert!(b.unita[N].cond.segnato.is_some(), "serve anche a chi l'ha lanciato");
    assert!(b.vantaggio(IO, N, true, false).s.contains(&"bersaglio segnato"));
    fai(&mut b, json!({"t": "fine"})).unwrap();
    assert!(b.unita[N].cond.segnato.is_none());
}

fn ladro5(nemici: &[(&str, i32, i32)], seme: i64) -> Battaglia {
    let mut b = campo_di(livello5(&personaggio("pizzik").unwrap()).unwrap(), nemici, seme);
    b.unita[IO].auto = Some(false);
    b
}
/// Schivata prodigiosa p. 28: dimezza tutti i danni dell'attacco, anche l'acido della melma, e solo di chi il ladro vede.
#[test]
fn schivata_prodigiosa_su_tutto_il_colpo() {
    let colpita = |s: i64, vede: bool| {
        let mut b = ladro5(&[("melma", 5, 6)], s);
        if !vede {
            b.buio = true;
            cambia(&mut b, IO, json!({"scuro": 0}));
        }
        tocca(&mut b, N);
        colpisci(&mut b, IO, "").unwrap();
        (danni(&b, IO).len() == 2).then(|| (danni(&b, IO), racconto(&b)))
    };
    let (d, t) = trova(|s| colpita(s, true));
    assert!(t.contains("schiva all’ultimo"));
    let tutti = numero(&t, " danni") + numero(&t, " danni. ").max(numero(&t[t.find("altri").unwrap()..], " danni"));
    assert_eq!(d.iter().sum::<i32>(), tutti / 2, "{t}");
    let (_, t) = trova(|s| colpita(s, false));
    assert!(!t.contains("schiva all’ultimo"), "non vede chi lo colpisce: {t}");
}
/// p. 28: serve un tiro per colpire. Dardi incantati e aree non si schivano.
#[test]
fn schivata_prodigiosa_non_contro_dardi_e_aree() {
    for m in ["dardo_incantato", "onda_tonante"] {
        let mut b = mago(&[m], json!({"1": 4}), &[("annegato", 5, 6)], 3);
        cambia(&mut b, N, json!({"schivata": true, "immune": []}));
        fai(&mut b, if m == "onda_tonante" { json!({"t": "magia", "id": m, "x": 5, "y": 6}) } else { json!({"t": "magia", "id": m, "a": "annegato1"}) }).unwrap();
        assert!(!danni(&b, N).is_empty());
        assert!(!racconto(&b).contains("schiva"), "{m}");
        assert_eq!(b.unita[N].reaz, Some(1));
    }
}

/// Privo di sensi p. 407: è anche prono. Da vicino vantaggio, da lontano lo svantaggio lo annulla.
#[test]
fn chi_dorme_o_e_a_terra_e_prono() {
    let mut b = campo("pizzik", &[("annegato", 5, 6)], 1);
    b.unita[N].cond.dorme = Some(10);
    assert_eq!(b.vantaggio(IO, N, false, false).v, 1);
    metti(&mut b, N, 10, 6);
    let v = b.vantaggio(IO, N, true, false);
    assert_eq!(v.v, 0);
    assert!(v.s.contains(&"bersaglio inerme") && v.d.contains(&"bersaglio a terra"));
    // e vale per un compagno a 0 punti ferita
    b.unita[SERA].pf = 0;
    assert_eq!(b.vantaggio(N, SERA, true, false).v, 0);
}
/// p. 407: il Sonno butta a terra; chi viene svegliato resta prono e si rialza con metà del movimento.
#[test]
fn chi_si_sveglia_deve_rialzarsi() {
    let mut b = mago(&["sonno"], json!({"1": 4}), &[("annegato", 20, 6)], 1);
    fai(&mut b, json!({"t": "magia", "id": "sonno", "x": 3, "y": 6})).unwrap();
    assert!(b.unita[SERA].cond.dorme() && b.unita[SERA].cond.prono, "{}", racconto(&b));
    b.unita[IO].cond.dorme = None;
    b.unita[IO].cond.prono = false;
    tocca(&mut b, IO);
    fai(&mut b, json!({"t": "sveglia", "a": "sera"})).unwrap();
    assert!(!b.unita[SERA].cond.dorme() && b.unita[SERA].cond.prono);
    tocca(&mut b, SERA);
    fai(&mut b, json!({"t": "alzati"})).unwrap();
    assert_eq!(b.unita[SERA].az.as_ref().unwrap().mov, 3);
}
/// p. 407: chi torna in sé da 0 punti ferita è ancora a terra.
#[test]
fn chi_viene_curato_da_zero_e_prono() {
    let b = campo("hilde", &[("lupo", 2, 6)], 1);
    trova(|s| {
        let mut b = copia(&b);
        (b.rng.s, b.unita[SERA].pf) = (s, 1);
        tocca(&mut b, N);
        colpisci(&mut b, SERA, "").unwrap();
        (b.unita[SERA].pf == 0).then(|| {
            assert!(b.unita[SERA].cond.prono);
            tocca(&mut b, IO);
            fai(&mut b, json!({"t": "magia", "id": "cura_ferite", "a": "sera"})).unwrap();
            assert!(b.unita[SERA].pf > 0 && b.unita[SERA].cond.prono);
        })
    });
}

/// Tattiche del branco p. 426 e Attacco furtivo p. 27: l'alleato che dorme non conta.
#[test]
fn il_compagno_che_dorme_non_aiuta() {
    let mut b = campo("pizzik", &[("lupo", 2, 6), ("lupo", 3, 5)], 1);
    assert!(b.vantaggio(N, SERA, false, false).s.contains(&"branco"));
    b.unita[N + 1].cond.dorme = Some(10);
    assert!(!b.vantaggio(N, SERA, false, false).s.contains(&"branco"));
    let furtivo = |dorme: bool| {
        trova(|s| {
            let mut b = campo("pizzik", &[("annegato", 4, 7)], s);
            metti(&mut b, IO, 5, 6);
            metti(&mut b, SERA, 3, 7);
            b.unita[SERA].cond.dorme = dorme.then_some(10);
            colpisci(&mut b, N, "spada_corta").unwrap();
            (!danni(&b, N).is_empty()).then(|| racconto(&b).contains("attacco furtivo"))
        })
    };
    assert!(furtivo(false));
    assert!(!furtivo(true));
}
/// Attacchi a distanza p. 108: il nemico accanto disturba solo se vede chi tira.
#[test]
fn nemico_accanto_che_non_vede() {
    let mut b = campo("pizzik", &[("lupo", 5, 6), ("annegato", 12, 6)], 1);
    assert!(b.vantaggio(IO, N + 1, true, false).d.contains(&"nemico troppo vicino"));
    b.buio = true; // il lupo non ha scurovisione
    assert!(!b.vede(N, p(4, 6)));
    assert!(!b.vantaggio(IO, N + 1, true, false).d.contains(&"nemico troppo vicino"));
}
/// Schivare p. 106: serve vedere l'attaccante.
#[test]
fn si_schiva_solo_chi_si_vede() {
    let mut b = campo("renzo", &[("ratto", 5, 6)], 1);
    b.unita[IO].cond.schiva = true;
    assert!(b.vantaggio(N, IO, false, false).d.contains(&"il bersaglio schiva"));
    b.buio = true; // il topo ci vede, Renzo no
    assert!(!b.vantaggio(N, IO, false, false).d.contains(&"il bersaglio schiva"));
}

/// Nascondersi p. 88 contro la Percezione passiva: per il lupo 13 (p. 426). Con la cotta di maglia svantaggio (pp. 69-70).
#[test]
fn nascondersi() {
    for (chi, cotta) in [("pizzik", false), ("renzo", true), ("hilde", true)] {
        for s in 1..30 {
            let mut b = campo(chi, &[("lupo", 12, 6)], s);
            b.buio = true;
            let atteso = Rng { s: b.rng.s }.d20(if cotta { -1 } else { 0 }).n;
            fai(&mut b, json!({"t": "nascondi"})).unwrap();
            let (n, contro) = b.ev.iter().find_map(|e| if let Evento::D20 { n, contro, .. } = e { Some((*n, *contro)) } else { None }).unwrap();
            assert_eq!((n, contro), (atteso, Some(13)), "{chi} {s}");
        }
    }
}

/// Punizione divina p. 40 e Favore divino p. 159: sono radiosi solo i danni in più.
#[test]
fn radiosi_solo_i_danni_in_piu() {
    for (cosa, slot) in [("favore divino", json!({"1": 4})), ("punizione divina", json!({"1": 4}))] {
        for (campi, mezzo) in [(json!({"resiste": ["taglio"]}), 2), (json!({"immune": ["taglio"]}), 0)] {
            trova(|s| {
                let mut io = livello5(&personaggio("sera").unwrap()).unwrap();
                (io["magie"], io["incCar"], io["slot"]) = (json!(["favore_divino"]), json!("car"), slot.clone());
                let mut b = campo_di(io, &[("lupo", 5, 6)], s);
                cambia(&mut b, N, campi.clone());
                b.unita[N].pf = 90;
                fai(&mut b, if cosa == "favore divino" { json!({"t": "magia", "id": "favore_divino", "a": "io"}) } else { json!({"t": "punisci"}) }).unwrap();
                colpisci(&mut b, N, "spada_lunga").unwrap();
                let d = danni(&b, N);
                (!d.is_empty()).then(|| {
                    let t = racconto(&b);
                    let (tutti, radiosi) = (numero(&t, " danni"), numero(&t, &format!(" di {cosa}")));
                    let arma = tutti - radiosi;
                    assert_eq!(d, [radiosi + if mezzo == 0 { 0 } else { arma / mezzo }], "{t}");
                })
            });
        }
    }
}

/// Ricarica p. 73: un solo colpo di balestra per azione, anche con due attacchi. Con un'altra arma il secondo resta.
#[test]
fn balestra_un_colpo_per_azione() {
    let mut b = campo_di(livello5(&personaggio("renzo").unwrap()).unwrap(), &[("annegato", 8, 6), ("annegato", 4, 7)], 1);
    b.unita[N].pf = 90;
    colpisci(&mut b, N, "balestra").unwrap();
    assert_eq!(colpisci(&mut b, N, "balestra").unwrap_err(), "Va ricaricata: un solo colpo per azione.");
    let mut c = copia(&b);
    assert!(colpisci(&mut c, N, "balestra").is_err(), "resta scarica anche dopo un salvataggio");
    colpisci(&mut c, N + 1, "spada_due_mani").unwrap();
    // con Azione impetuosa c'è un'altra azione, quindi un altro colpo
    fai(&mut b, json!({"t": "impeto"})).unwrap();
    colpisci(&mut b, N, "balestra").unwrap();
    let a = b.unita[IO].az.as_ref().unwrap();
    assert_eq!((a.azione, a.attacchi), (0, Some(1)));
    assert!(colpisci(&mut b, N, "balestra").is_err());
}

/// Un corridoio largo una casella: io in fondo, poi chi sta in mezzo.
fn corridoio(chi: &str) -> Battaglia {
    let righe = vec!["#".repeat(12), format!("#{}#", ".".repeat(10)), "#".repeat(12)];
    let mut io = personaggio("pizzik").unwrap();
    (io["id"], io["nome"]) = (json!("io"), json!("Io"));
    let mut def = json!({"id": "c", "celle": righe, "gruppo": [[1, 1], [3, 1]], "nemici": [{"tipo": "lupo", "x": 10, "y": 1}]});
    if chi == "civile" {
        def["gruppo"] = json!([[1, 1], [1, 1]]);
        def["civili"] = json!([{"id": "ada", "nome": "Ada", "x": 3, "y": 1}]);
    }
    let gruppo = if chi == "civile" { vec![io] } else { vec![io, personaggio("sera").unwrap()] };
    let mut b = Battaglia::nuova(&Definizione::leggi(&def).unwrap(), &gruppo, Rng { s: 1 }, &Opzioni { pozioni: 0, auto: None }).unwrap();
    b.ordine = Some((0..gruppo.len() as u32 + 1).collect());
    tocca(&mut b, IO);
    b
}
fn costo(b: &Battaglia, q: P) -> Option<(i32, bool)> {
    let m = b.anteprima_movimento(IO);
    m.caselle.iter().find(|c| (c[0], c[1]) == (q.x, q.y)).map(|c| (c[2], c[4] == 1))
}
/// Muoversi attorno ad altre creature p. 104: la casella di un compagno è terreno difficile e non ci si ferma.
#[test]
fn la_casella_di_un_compagno_costa_il_doppio() {
    for a_terra in [false, true] {
        let mut b = corridoio("sera");
        if a_terra {
            b.unita[SERA].pf = 0;
        }
        assert_eq!(costo(&b, p(2, 1)), Some((1, false)));
        assert_eq!(costo(&b, p(3, 1)), Some((3, true)), "sulla sua casella non ci si ferma");
        assert_eq!(costo(&b, p(4, 1)), Some((4, false)));
        assert_eq!(costo(&b, p(7, 1)), None, "con 6 caselle non ci arriva più");
        let m = json!(b.anteprima_movimento(IO));
        let i = m["caselle"].as_array().unwrap().iter().position(|c| c[0] == 4).unwrap();
        assert!(m["attraverso"].as_array().unwrap().contains(&json!([i, ["sera"]])), "il motivo arriva alla pagina: {m}");
        let strada = json!(b.anteprima_percorso(IO, p(4, 1)).unwrap());
        assert_eq!((&strada["costo"], &strada["attraverso"]), (&json!(4), &json!(["sera"])));
        assert!(vai(&mut b, 3, 1).is_err());
        vai(&mut b, 4, 1).unwrap();
        assert_eq!(b.unita[IO].az.as_ref().unwrap().mov, 2);
    }
}
/// p. 104: più motivi non si sommano; un nemico vivo non lascia passare; un civile sì.
#[test]
fn chi_lascia_passare() {
    let mut b = corridoio("sera");
    b.forma = b.forma.con(p(3, 1), '~');
    assert_eq!(costo(&b, p(4, 1)), Some((4, false)));
    assert!(json!(b.anteprima_percorso(IO, p(4, 1)).unwrap()).get("attraverso").is_none(), "lì il terreno era già difficile");
    b.unita[SERA].lato = regole::Lato::N;
    assert_eq!(costo(&b, p(4, 1)), None);
    let mut b = corridoio("civile");
    assert_eq!(costo(&b, p(3, 1)), Some((3, true)));
    vai(&mut b, 4, 1).unwrap();
    assert_eq!(b.unita[IO].az.as_ref().unwrap().mov, 2);
}
/// Su chi è morto si passa e ci si ferma, a costo normale. Quando a fine scontro si rialza, ha una casella sua.
#[test]
fn chi_e_morto_non_occupa_la_casella() {
    let mut b = corridoio("sera");
    (b.unita[SERA].pf, b.unita[SERA].morto) = (0, Some(true));
    b.rifai_griglia();
    assert_eq!(costo(&b, p(3, 1)), Some((2, false)));
    vai(&mut b, 3, 1).unwrap();
    assert_eq!(b.unita[IO].pos, b.unita[SERA].pos);
    let mut b = copia(&b);
    b.rialza_morto(SERA);
    assert_ne!(b.unita[IO].pos, b.unita[SERA].pos);
    assert_eq!(b.unita[SERA].pf, 1);
}

/// Scelta dello slot p. 115: i dardi con uno slot di 2° sono quattro; un livello che manca si rifiuta senza spendere.
#[test]
fn scelta_dello_slot() {
    let mut b = mago(&["dardo_incantato", "benedizione", "raggio_gelo", "scudo_fede"], json!({"1": 1, "2": 1, "3": 1}), &[("annegato", 10, 6)], 1);
    let m = |i: &str| magia(i).unwrap();
    assert_eq!(b.slot_da_scegliere(IO, m("dardo_incantato")), [1, 2, 3]);
    assert!(b.slot_da_scegliere(IO, m("raggio_gelo")).is_empty() && b.slot_da_scegliere(IO, m("scudo_fede")).is_empty(), "non cambierebbe niente");
    assert_eq!((b.bersagli_di(IO, m("benedizione"), None), b.bersagli_di(IO, m("benedizione"), Some(3))), (3, 5));
    for no in [0, 4, 9, -1, 99] {
        assert_eq!(fai(&mut b, json!({"t": "magia", "id": "dardo_incantato", "a": "annegato1", "slot": no})).unwrap_err(), "Non hai uno slot di quel livello.");
    }
    assert_eq!(b.unita[IO].az.as_ref().unwrap().azione, 1);
    fai(&mut b, json!({"t": "magia", "id": "dardo_incantato", "a": "annegato1", "slot": 2})).unwrap();
    assert!(racconto(&b).contains("quattro dardi"), "{}", racconto(&b));
    assert_eq!((1..=3).map(|s| b.unita[IO].slot(s)).collect::<Vec<_>>(), [1, 0, 1]);
    // senza scelta resta il più basso
    tocca(&mut b, IO);
    fai(&mut b, json!({"t": "magia", "id": "dardo_incantato", "a": "annegato1"})).unwrap();
    assert!(racconto(&b).contains("tre dardi"));
    assert_eq!((1..=3).map(|s| b.unita[IO].slot(s)).collect::<Vec<_>>(), [0, 0, 1]);
}
/// p. 115: anche danni e ampiezza seguono lo slot scelto.
#[test]
fn lo_slot_cambia_danni_e_area() {
    let media = |slot: i32| {
        let mut tot = 0;
        for s in 1..60 {
            let mut b = mago(&["mani_brucianti"], json!({"1": 1, "3": 1}), &[("annegato", 5, 6)], s);
            b.unita[N].pf = 200;
            cambia(&mut b, N, json!({"pfMax": 200}));
            fai(&mut b, json!({"t": "magia", "id": "mani_brucianti", "x": 5, "y": 6, "slot": slot})).unwrap();
            tot += danni(&b, N).iter().sum::<i32>();
        }
        tot
    };
    assert!(media(3) * 10 > media(1) * 14, "5d6 contro 3d6");
    let b = mago(&["nube_nebbia"], json!({"1": 1, "2": 1}), &[("annegato", 20, 6)], 1);
    let m = magia("nube_nebbia").unwrap();
    assert!(b.anteprima_area(IO, m, p(10, 6), Some(2)).caselle.len() > b.anteprima_area(IO, m, p(10, 6), None).caselle.len());
}
/// Dominio della Vita p. 18: 2 + il livello dello slot. Il dominio di Hilde, che è nostro, resta a 2.
#[test]
fn dominio_della_vita() {
    for (piu, slot, atteso) in [(3, 1, 3), (3, 2, 4), (2, 1, 2), (2, 2, 2)] {
        for s in 1..20 {
            let mut io = personaggio("hilde").unwrap();
            (io["slot"], io["curaPiu"]) = (json!({"1": 1, "2": 1}), json!(piu));
            let mut b = campo_di(io, &[("annegato", 20, 6)], s);
            cambia(&mut b, SERA, json!({"pfMax": 99}));
            b.unita[SERA].pf = 1;
            let dado = Rng { s }.tira(regole::dadi::Dadi::nuovi(slot, 8, 0), false);
            b.rng.s = s;
            fai(&mut b, json!({"t": "magia", "id": "cura_ferite", "a": "sera", "slot": slot})).unwrap();
            assert_eq!(b.unita[SERA].pf - 1, dado + 3 + atteso, "in più {piu}, slot {slot}");
        }
    }
}

/// Resilienza nanica p. 4: vantaggio e metà danni contro il veleno, anche per le schede salvate senza.
#[test]
fn nani_e_veleno() {
    let hilde = Scheda::leggi(personaggio("hilde").unwrap().as_object().unwrap().clone()).unwrap();
    assert!(hilde.nano && hilde.resiste.iter().any(|t| &**t == "veleno"));
    let stima = |razza: &str| {
        let mut b = mago(&["spruzzo_velenoso", "onda_tonante"], json!({"1": 4}), &[("lupo", 5, 6)], 1);
        cambia(&mut b, N, json!({"razza": razza}));
        ["spruzzo_velenoso", "onda_tonante"].map(|m| b.anteprima_bersagli(IO, Mezzo::Magia(magia(m).unwrap()))[0].probabilita)
    };
    let (umano, nano) = (stima("Umano"), stima("Nano"));
    assert!(nano[0] < umano[0], "contro il veleno resiste meglio");
    assert_eq!(nano[1], umano[1], "contro il resto no");
}

/// Morso del lupo p. 426: tiro salvezza su Forza con CD 11 o si cade proni.
#[test]
fn il_lupo_butta_a_terra() {
    let (mut cade, mut resta) = (0, 0);
    for s in 1..80 {
        let mut b = campo("renzo", &[("lupo", 5, 6)], s);
        b.unita[IO].pf = 99;
        cambia(&mut b, IO, json!({"pfMax": 99}));
        tocca(&mut b, N);
        colpisci(&mut b, IO, "").unwrap();
        let ts = b.ev.iter().find_map(|e| if let Evento::D20 { nome, ok, contro, .. } = e { (&**nome == "TS Forza").then_some((*ok, *contro)) } else { None });
        assert_eq!(ts.is_some(), !danni(&b, IO).is_empty(), "solo se colpisce");
        if let Some((ok, contro)) = ts {
            assert_eq!(contro, Some(11));
            assert_eq!(b.unita[IO].cond.prono, ok == Some(false));
            if ok == Some(true) { resta += 1 } else { cade += 1 }
        }
    }
    assert!(cade > 3 && resta > 3, "{cade} {resta}");
}
/// Chi cade mentre si allontana si ferma lì, e il movimento che gli resta può servirgli per rialzarsi.
#[test]
fn il_morso_al_passaggio_ferma() {
    trova(|s| {
        let mut b = campo("renzo", &[("lupo", 5, 6)], s);
        b.unita[IO].pf = 99;
        vai(&mut b, 1, 5).unwrap();
        b.unita[IO].cond.prono.then(|| {
            assert_eq!(b.unita[IO].pos, p(4, 6));
            assert_eq!(b.unita[IO].az.as_ref().unwrap().mov, 6);
            fai(&mut b, json!({"t": "alzati"})).unwrap();
            vai(&mut b, 3, 5).unwrap();
        })
    });
}

/// Melma grigia p. 377: ogni colpo le lascia l'arma peggiore, alla quinta volta è da buttare. Chi gioca da solo passa ai pugni.
#[test]
fn la_melma_corrode_le_armi() {
    let mut b = campo("renzo", &[("melma", 5, 6)], 5);
    let spada = arma("spada_due_mani").unwrap();
    let mut colpi = 0;
    for _ in 0..200 {
        if colpi == 5 {
            break;
        }
        b.unita[N].pf = 22;
        tocca(&mut b, IO);
        colpisci(&mut b, N, "spada_due_mani").unwrap();
        if racconto(&b).contains("corrode l’arma") {
            colpi += 1;
            assert_eq!(b.unita[IO].ris("ruggine_spada_due_mani"), colpi);
        }
        b = copia(&b);
    }
    assert_eq!(colpi, 5);
    tocca(&mut b, IO);
    assert_eq!(b.impedimento_arma(IO, Some(spada), N), Some("È corrosa: non serve più"));
    assert!(colpisci(&mut b, N, "spada_due_mani").is_err() && fai(&mut b, json!({"t": "preparati", "arma": "spada_due_mani"})).is_err());
    let az = b.decidi();
    assert_eq!(az.arma.as_deref(), Some("pugno"));
    colpisci(&mut b, N, "pugno").unwrap();
    assert!(!racconto(&b).contains("corrode"), "i pugni no");
}
/// p. 377: l'armatura di metallo perde 1 di Classe Armatura a ogni colpo, al massimo 6; il cuoio no.
#[test]
fn la_melma_corrode_le_armature() {
    for (chi, meno) in [("renzo", 6), ("pizzik", 0)] {
        let mut b = campo(chi, &[("melma", 5, 6)], 5);
        let ca = b.unita[IO].ca;
        for _ in 0..80 {
            b.unita[IO].pf = b.unita[IO].scheda.pf_max.max(30);
            tocca(&mut b, N);
            colpisci(&mut b, IO, "").unwrap();
        }
        assert_eq!(b.unita[IO].ca, ca - meno, "{chi}");
    }
    // la prossima battaglia comincia con l'armatura com'è rimasta
    let mut io = personaggio("renzo").unwrap();
    io["ris"]["ruggine"] = json!(2);
    assert_eq!(campo_di(io, &[("melma", 5, 6)], 1).unita[IO].ca, 15);
}
/// p. 377: vista cieca 18 metri. Buio e nebbia non le danno fastidio, ma più in là non vede niente.
#[test]
fn la_melma_ha_la_vista_cieca() {
    let mut b = campo("pizzik", &[("melma", 5, 6)], 1);
    assert!(b.vede(N, p(17, 6)) && !b.vede(N, p(18, 6)));
    b.buio = true;
    assert!(b.vede(N, p(17, 6)));
    let mut b = mago(&["nube_nebbia"], json!({"1": 1}), &[("melma", 5, 6), ("lupo", 5, 7)], 1);
    fai(&mut b, json!({"t": "magia", "id": "nube_nebbia", "x": 5, "y": 6})).unwrap();
    assert!(b.vede(N, p(9, 6)) && !b.vede(N + 1, p(9, 7)));
}

/// Tiri per i danni p. 110: con una penalità si può arrivare a 0. E 0 danni non svegliano e non contano contro la morte.
#[test]
fn zero_danni() {
    trova(|s| {
        let mut b = mago(&[], json!({}), &[("annegato", 5, 6)], s); // Forza 8: il pugno fa 1 − 1
        b.unita[N].cond.dorme = Some(10);
        colpisci(&mut b, N, "pugno").unwrap();
        (danni(&b, N) == [0]).then(|| {
            assert!(racconto(&b).contains(" 0 danni"));
            assert_eq!(b.unita[N].pf, 22);
            assert!(b.unita[N].cond.dorme(), "non l'ha ferito");
        })
    });
}
/// Stretta folgorante p. 211: vantaggio contro chi porta un'armatura di metallo.
#[test]
fn stretta_folgorante_e_metallo() {
    let stima = |campi: Value| {
        let mut b = mago(&["stretta_folgorante", "tocco_gelido"], json!({}), &[("lupo", 5, 6)], 1);
        cambia(&mut b, N, campi);
        b.anteprima_bersagli(IO, Mezzo::Magia(magia("stretta_folgorante").unwrap())).remove(0).vantaggio.unwrap()
    };
    assert_eq!(stima(json!({})).v, 0);
    let v = stima(json!({"metallo": true}));
    assert_eq!((v.v, v.favore), (1, vec!["armatura di metallo"]));
    assert_eq!(stima(json!({"classe": "Guerriero"})).v, 1);
}
/// Una partita di prima, senza i campi nuovi, si apre e va avanti.
#[test]
fn salvataggi_di_prima() {
    let mut b = campo("hilde", &[("lupo", 5, 6), ("melma", 8, 6)], 1);
    let mut v = serde_json::to_value(&b).unwrap();
    for u in v["unita"].as_array_mut().unwrap() {
        let u = u.as_object_mut().unwrap();
        for k in ["cieca", "corrode"] {
            u.remove(k);
        }
        if let Some(a) = u.get_mut("attacco").and_then(Value::as_object_mut) {
            a.remove("atterra");
        }
    }
    b = Battaglia::leggi(v).unwrap();
    assert_eq!(b.fase, Fase::Battaglia);
    for _ in 0..60 {
        if b.esito.is_some() {
            break;
        }
        let az = b.decidi();
        b.agisci(&az).unwrap();
    }
}
