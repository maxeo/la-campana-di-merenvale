//! Le azioni di forza, il salto, l'aiuto e le altre: per ognuna una riuscita, un fallimento e i casi vietati.
use regole::schede::{personaggio, Scheda};
use regole::stato::Az;
use regole::{Azione, Battaglia, Definizione, Evento, Opzioni, Rng, P};
use serde_json::{json, Value};
use std::sync::Arc;

const RENZO: usize = 0;
const SERA: usize = 1;
const N: usize = 2;

/// Un prato con Renzo in (4,6), Sera in (3,6) e i nemici chiesti. Tocca a Renzo. `cambi` riscrive caselle.
fn campo(cambi: &[(usize, usize, char)], nemici: &[(&str, i32, i32)], seme: i64) -> Battaglia {
    let mut celle = vec![vec!['.'; 24]; 14];
    for (x, y, c) in cambi {
        celle[*y][*x] = *c;
    }
    let celle: Vec<String> = celle.into_iter().map(|r| r.into_iter().collect()).collect();
    let nemici: Vec<Value> = nemici.iter().map(|(t, x, y)| json!({"tipo": t, "x": x, "y": y, "n": 1})).collect();
    let def = json!({"id": "prato", "celle": celle, "gruppo": [[4, 6], [3, 6]], "nemici": nemici});
    let gruppo = [personaggio("renzo").unwrap(), personaggio("sera").unwrap()];
    let mut b = Battaglia::nuova(&Definizione::leggi(&def).unwrap(), &gruppo, Rng { s: seme }, &Opzioni { pozioni: 0, auto: None }).unwrap();
    b.unita[SERA].auto = Some(false);
    b.ordine = Some((0..b.unita.len() as u32).collect());
    tocca(&mut b, RENZO);
    b
}
fn tocca(b: &mut Battaglia, i: usize) {
    b.t = Some(i);
    for u in &mut b.unita {
        u.reaz = Some(1);
    }
    b.unita[i].az = Some(Az { mov: b.velocita(i), azione: 1, bonus: 1, attacchi: Some(0), furtivo: Some(true), magia_bonus: false, magia_piena: false, scatto: false, rincorsa: 0, leggera: None, scarica: false, sotto: false });
}
fn fai(b: &mut Battaglia, v: Value) -> Result<(), String> {
    let az = Azione::leggi(&v).unwrap();
    let motivo = b.rifiuto(&az);
    let r = b.agisci(&az);
    assert_eq!(motivo, r.clone().err(), "il motivo mostrato prima non è quello vero");
    // lo stato si salva e si rilegge uguale
    let testo = serde_json::to_string(&*b).unwrap();
    assert_eq!(serde_json::to_string(&Battaglia::leggi(serde_json::from_str(&testo).unwrap()).unwrap()).unwrap().len(), testo.len() - serde_json::to_string(&b.ev).unwrap().len() + 2);
    r
}
fn su(b: &mut Battaglia, t: &str, i: usize) -> Result<(), String> {
    let a = b.unita[i].id.to_string();
    fai(b, json!({"t": t, "a": a}))
}
fn vai(b: &mut Battaglia, t: &str, x: i32, y: i32) -> Result<(), String> {
    fai(b, json!({"t": t, "x": x, "y": y}))
}
fn rifiuta(r: Result<(), String>, testo: &str) {
    let e = r.expect_err(testo);
    assert!(e.contains(testo), "«{e}» invece di «{testo}»");
}
fn fino_a(b: &mut Battaglia, i: usize) {
    for _ in 0..10 {
        fai(b, json!({"t": "fine"})).unwrap();
        if b.attivo() == Some(i) {
            return;
        }
    }
    panic!("non tocca mai a {i}");
}
fn trova<T>(f: impl Fn(i64) -> Option<T>) -> T {
    (1..600).find_map(f).expect("nessun seme va bene")
}
fn tiro(b: &Battaglia, nome: &str) -> Option<bool> {
    b.ev.iter().find_map(|e| if let Evento::D20 { nome: n, ok, .. } = e { if **n == *nome { *ok } else { None } } else { None })
}
fn dadi(b: &Battaglia) -> Vec<usize> {
    b.ev.iter().filter_map(|e| if let Evento::D20 { v: Some(v), .. } = e { Some(v.len()) } else { None }).collect()
}
fn danni(b: &Battaglia) -> Option<i32> {
    b.ev.iter().find_map(|e| if let Evento::Danno { n, .. } = e { Some(*n) } else { None })
}
fn racconto(b: &Battaglia) -> String {
    b.ev.iter().filter_map(|e| if let Evento::Testo { testo } = e { Some(testo.to_string()) } else { None }).collect::<Vec<_>>().join(" ")
}
fn come(b: &Battaglia) -> Vec<&'static str> {
    b.ev.iter().filter_map(|e| if let Evento::Muovi { come, .. } = e { *come } else { None }).collect()
}
fn cambia(b: &mut Battaglia, i: usize, k: &str, v: Value) {
    let mut o = b.unita[i].scheda.fissi.clone();
    o.insert(k.into(), v);
    b.unita[i].scheda = Arc::new(Scheda::leggi(o).unwrap());
}
fn posto(b: &Battaglia, i: usize) -> (i32, i32) {
    (b.unita[i].pos.x, b.unita[i].pos.y)
}
/// Con lo stesso campo, il primo seme in cui la mossa riesce o no.
fn esito(ok: bool, t: &str) -> Battaglia {
    trova(|s| {
        let mut b = campo(&[], &[("annegato", 5, 6)], s);
        su(&mut b, t, N).unwrap();
        (tiro(&b, "Atletica") == Some(ok)).then_some(b)
    })
}

#[test]
fn spingi() {
    let b = esito(true, "spingi");
    assert_eq!(posto(&b, N), (6, 6));
    assert_eq!(come(&b), ["spinta"]);
    assert_eq!(b.unita[RENZO].reaz, Some(1), "chi è spinto non provoca attacchi");
    assert_eq!(b.unita[RENZO].az.as_ref().unwrap().azione, 0);
    assert!(racconto(&b).contains("contro Atletica"), "{}", racconto(&b));
    assert_eq!(posto(&esito(false, "spingi"), N), (5, 6));
    // muro, banco o qualcuno dietro
    for c in ['#', 'B', 'F'] {
        rifiuta(su(&mut campo(&[(6, 6, c)], &[("annegato", 5, 6)], 1), "spingi", N), "Dietro non c’è posto");
    }
    rifiuta(su(&mut campo(&[], &[("annegato", 5, 6), ("ratto", 6, 6)], 1), "spingi", N), "Dietro non c’è posto");
    // in diagonale non passa accanto a uno spigolo
    rifiuta(su(&mut campo(&[(6, 7, '#')], &[("annegato", 5, 7)], 1), "spingi", N), "Dietro non c’è posto");
    rifiuta(su(&mut campo(&[], &[("annegato", 6, 6)], 1), "spingi", N), "Troppo lontano");
    let mut b = campo(&[], &[("annegato", 5, 6)], 1);
    cambia(&mut b, N, "taglia", json!("grande"));
    assert_eq!(b.impedimento_forza(RENZO, "spingi", N), None, "una taglia in più va bene");
    cambia(&mut b, N, "taglia", json!("enorme"));
    rifiuta(su(&mut b, "spingi", N), "troppo grande");
}
#[test]
fn spingi_vale_un_attacco() {
    let mut b = campo(&[], &[("annegato", 5, 6)], 3);
    cambia(&mut b, RENZO, "attacchi", json!(2));
    su(&mut b, "atterra", N).unwrap();
    let a = b.unita[N].id.to_string();
    fai(&mut b, json!({"t": "attacca", "arma": "spada_due_mani", "a": a})).unwrap();
    rifiuta(su(&mut b, "spingi", N), "Hai già usato l’azione");
}
#[test]
fn la_stima_e_giusta() {
    let b = campo(&[], &[("annegato", 5, 6)], 1);
    let s = json!(b.anteprima_mosse(RENZO, "spingi"));
    assert_eq!((&s[0]["bonus"], &s[0]["resiste"], &s[0]["arrivo"]), (&json!(5), &json!(["Atletica", 1]), &json!([6, 6])));
    let n = 4000;
    let ok = (1..=n).filter(|s| {
        let mut b = campo(&[], &[("annegato", 5, 6)], s * 31);
        b.agisci(&Azione::leggi(&json!({"t": "spingi", "a": "annegato1"})).unwrap()).unwrap();
        tiro(&b, "Atletica") == Some(true)
    });
    let vera = ok.count() as f64 * 100.0 / n as f64;
    let detta = s[0]["probabilita"].as_f64().unwrap();
    assert!((vera - detta).abs() < 3.0, "detta {detta}, vera {vera}");
}
#[test]
fn atterra() {
    let mut b = esito(true, "atterra");
    assert!(b.unita[N].cond.prono);
    assert!(b.vantaggio(SERA, N, true, false).d.contains(&"bersaglio a terra"));
    rifiuta(su(&mut b, "atterra", N), "Hai già usato");
    tocca(&mut b, RENZO);
    rifiuta(su(&mut b, "atterra", N), "È già a terra");
    assert!(!esito(false, "atterra").unita[N].cond.prono);
    rifiuta(su(&mut campo(&[], &[("melma", 5, 6)], 1), "atterra", N), "È immune");
}
#[test]
fn afferra_e_trascina() {
    let mut b = esito(true, "afferra");
    assert_eq!(b.unita[N].cond.afferrato, Some(0));
    // trascinare costa il doppio: con 6 di movimento si fanno 3 caselle
    rifiuta(vai(&mut b, "muovi", 4, 2), "Non ci arrivi");
    vai(&mut b, "muovi", 4, 3).unwrap();
    assert_eq!(b.unita[RENZO].az.as_ref().unwrap().mov, 0);
    assert_eq!(posto(&b, N), (4, 4), "gli viene dietro");
    assert!(come(&b).contains(&"trascinato"));
    assert_eq!(b.unita[N].cond.afferrato, Some(0));
    // con una mano sola la spada lunga fa 1d8
    tocca(&mut b, RENZO);
    rifiuta(fai(&mut b, json!({"t": "attacca", "arma": "balestra", "a": "annegato1"})), "mani occupate");
    // il nemico non si allontana: attacca chi lo tiene, e può divincolarsi
    fino_a(&mut b, N);
    rifiuta(vai(&mut b, "muovi", 4, 5), "nella presa");
    assert_eq!(&*b.decidi().t, "attacca");
    let mut c = trova(|s| {
        let mut c = esito(true, "afferra");
        fino_a(&mut c, N);
        c.rng.s = s;
        fai(&mut c, json!({"t": "libera"})).unwrap();
        c.unita[N].cond.afferrato.is_none().then_some(c)
    });
    assert_eq!(c.unita[N].az.as_ref().unwrap().azione, 0);
    vai(&mut c, "muovi", 6, 6).unwrap();
    // lasciarlo non costa niente
    tocca(&mut b, RENZO);
    fai(&mut b, json!({"t": "lascia"})).unwrap();
    assert_eq!((b.unita[N].cond.afferrato, b.unita[RENZO].az.as_ref().unwrap().azione), (None, 1));
    rifiuta(fai(&mut b, json!({"t": "lascia"})), "Non tiene nessuno");
    assert_eq!(esito(false, "afferra").unita[N].cond.afferrato, None);
}
#[test]
fn la_presa_finisce() {
    // chi tiene cade
    let mut b = esito(true, "afferra");
    b.unita[RENZO].pf = 0;
    fai(&mut b, json!({"t": "fine"})).unwrap();
    assert_eq!(b.unita[N].cond.afferrato, None);
    // un compagno lo spinge via
    let b = trova(|s| {
        let mut b = esito(true, "afferra");
        b.unita[SERA].pos = P { x: 4, y: 7 };
        b.unita[N].pos = P { x: 5, y: 6 };
        b.rifai_griglia();
        tocca(&mut b, SERA);
        b.rng.s = s;
        su(&mut b, "spingi", N).unwrap();
        (tiro(&b, "Atletica") == Some(true)).then_some(b)
    });
    assert_eq!((posto(&b, N), b.unita[N].cond.afferrato), ((6, 5), None));
}
#[test]
fn afferra_vuole_una_mano() {
    // Sera ha lo scudo: con la mano dell'arma ne tiene uno, non due, e non usa più la spada
    let mut b = trova(|s| {
        let mut b = campo(&[], &[("annegato", 3, 5), ("annegato", 3, 7)], s);
        tocca(&mut b, SERA);
        su(&mut b, "afferra", N).unwrap();
        b.unita[N].cond.afferrato.is_some().then_some(b)
    });
    tocca(&mut b, SERA);
    rifiuta(su(&mut b, "afferra", N + 1), "Serve una mano libera");
    rifiuta(fai(&mut b, json!({"t": "attacca", "arma": "spada_lunga", "a": "annegato1"})), "mani occupate");
    rifiuta(su(&mut b, "afferra", N), "già nella presa");
    fai(&mut b, json!({"t": "attacca", "arma": "pugno", "a": "annegato1"})).unwrap();
    // una bestia non ha mani
    let mut b = campo(&[], &[("lupo", 5, 6)], 1);
    tocca(&mut b, N);
    rifiuta(su(&mut b, "afferra", RENZO), "Serve una mano libera");
}
#[test]
fn salta() {
    // da fermo Renzo (Forza 16) fa una casella, con la rincorsa tre
    let mut b = campo(&[], &[("annegato", 20, 1)], 1);
    rifiuta(vai(&mut b, "salta", 7, 6), "rincorsa");
    vai(&mut b, "muovi", 6, 6).unwrap();
    rifiuta(vai(&mut b, "salta", 10, 6), "troppo lungo");
    let s = json!(b.anteprima_salto(RENZO));
    assert_eq!((&s["adesso"], &s["rincorsa"]), (&json!(3), &json!(3)));
    vai(&mut b, "salta", 9, 6).unwrap();
    assert_eq!((posto(&b, RENZO), b.unita[RENZO].az.as_ref().unwrap().mov), ((9, 6), 1));
    assert_eq!(come(&b), ["salto"]);
    // la rincorsa vale solo subito prima
    let mut b = campo(&[], &[("annegato", 20, 1)], 1);
    vai(&mut b, "muovi", 6, 6).unwrap();
    fai(&mut b, json!({"t": "schiva"})).unwrap();
    rifiuta(vai(&mut b, "salta", 9, 6), "rincorsa");
    // Forza 8 da fermo non basta nemmeno per una casella
    let mut b = campo(&[], &[("annegato", 20, 1)], 1);
    let mut car = b.unita[RENZO].scheda.fissi["car"].clone();
    car["for"] = json!(8);
    cambia(&mut b, RENZO, "car", car);
    rifiuta(vai(&mut b, "salta", 5, 6), "Da fermo");
    // muri, fontane e chi sta in piedi non si scavalcano
    for c in ['#', 'O', 'F'] {
        let mut b = campo(&[(7, 6, c)], &[("annegato", 20, 1)], 1);
        vai(&mut b, "muovi", 6, 6).unwrap();
        assert!(vai(&mut b, "salta", 8, 6).is_err());
    }
    let mut b = campo(&[], &[("annegato", 7, 6)], 1);
    vai(&mut b, "muovi", 6, 6).unwrap();
    rifiuta(vai(&mut b, "salta", 8, 6), "qualcuno in mezzo");
    b.unita[RENZO].cond.prono = true;
    rifiuta(vai(&mut b, "salta", 8, 6), "rialzarsi");
}
#[test]
fn salta_un_banco() {
    let prova = |s| {
        let mut b = campo(&[(7, 6, 'B')], &[("annegato", 20, 1)], s);
        vai(&mut b, "muovi", 6, 6).unwrap();
        let p = json!(b.anteprima_salto(RENZO));
        let c = p["caselle"].as_array().unwrap().iter().find(|c| c["x"] == 8 && c["y"] == 6).unwrap();
        assert_eq!(c["prove"], json!([{"nome": "Atletica", "cd": 10, "probabilita": 80}]));
        vai(&mut b, "salta", 8, 6).unwrap();
        b
    };
    let b = trova(|s| Some(prova(s)).filter(|b| tiro(b, "Atletica") == Some(true)));
    assert_eq!(posto(&b, RENZO), (8, 6));
    let b = trova(|s| Some(prova(s)).filter(|b| tiro(b, "Atletica") == Some(false)));
    assert_eq!((posto(&b, RENZO), b.unita[RENZO].az.as_ref().unwrap().mov), ((6, 6), 2), "si ferma davanti, il movimento è speso");
}
#[test]
fn salta_sul_difficile_e_davanti_ai_nemici() {
    for ok in [true, false] {
        let b = trova(|s| {
            let mut b = campo(&[(8, 6, '~'), (7, 6, '~')], &[("annegato", 20, 1)], s);
            vai(&mut b, "muovi", 6, 6).unwrap();
            vai(&mut b, "salta", 8, 6).unwrap();
            (tiro(&b, "Acrobazia") == Some(ok)).then_some(b)
        });
        assert_eq!((posto(&b, RENZO), b.unita[RENZO].cond.prono), ((8, 6), !ok));
        assert_eq!(b.unita[RENZO].az.as_ref().unwrap().mov, 2, "l’acqua saltata non rallenta");
    }
    // uscire dalla portata provoca lo stesso l'attacco
    let mut b = campo(&[], &[("annegato", 6, 5)], 2);
    vai(&mut b, "muovi", 6, 6).unwrap();
    let p = json!(b.anteprima_salto(RENZO));
    assert!(p["caselle"].as_array().unwrap().iter().any(|c| c["x"] == 9 && c["y"] == 6 && c["opportunita"] == json!(["annegato1"])));
    vai(&mut b, "salta", 9, 6).unwrap();
    assert!(racconto(&b).contains("attacco di opportunità"));
}
#[test]
fn aiuto() {
    let mut b = campo(&[], &[("annegato", 5, 6)], 5);
    su(&mut b, "aiuto", N).unwrap();
    assert_eq!(b.unita[N].cond.distratto, Some(0));
    assert!(!b.vantaggio(RENZO, N, false, false).s.contains(&"un compagno lo distrae"), "non vale per chi aiuta");
    b.unita[SERA].pos = P { x: 5, y: 5 };
    b.rifai_griglia();
    tocca(&mut b, SERA);
    fai(&mut b, json!({"t": "attacca", "arma": "spada_lunga", "a": "annegato1"})).unwrap();
    assert_eq!(dadi(&b), [2], "vantaggio");
    assert_eq!(b.unita[N].cond.distratto, None, "vale una volta sola");
    // se nessuno ne approfitta finisce al turno dopo
    let mut b = campo(&[], &[("annegato", 5, 6)], 5);
    su(&mut b, "aiuto", N).unwrap();
    fino_a(&mut b, RENZO);
    assert_eq!(b.unita[N].cond.distratto, None);
    rifiuta(su(&mut campo(&[], &[("annegato", 7, 6)], 1), "aiuto", N), "accanto");
    let mut b = campo(&[], &[("annegato", 5, 6)], 1);
    b.unita[SERA].pf = 0;
    rifiuta(su(&mut b, "aiuto", N), "nessun compagno");
}
#[test]
fn sveglia() {
    let mut b = campo(&[], &[("annegato", 20, 1)], 1);
    rifiuta(su(&mut b, "sveglia", SERA), "nessuno da svegliare");
    b.unita[SERA].cond.dorme = Some(5);
    su(&mut b, "sveglia", SERA).unwrap();
    assert!(!b.unita[SERA].cond.dorme());
    b.unita[SERA].cond.dorme = Some(5);
    rifiuta(su(&mut b, "sveglia", SERA), "Hai già usato");
    tocca(&mut b, RENZO);
    vai(&mut b, "muovi", 6, 6).unwrap();
    rifiuta(su(&mut b, "sveglia", SERA), "accanto");
}
#[test]
fn preparati() {
    let pronto = |s| {
        let mut b = campo(&[], &[("annegato", 7, 6)], s);
        fai(&mut b, json!({"t": "preparati", "arma": "spada_due_mani"})).unwrap();
        assert_eq!(b.unita[RENZO].az.as_ref().unwrap().azione, 0);
        b
    };
    let mut b = pronto(4);
    fino_a(&mut b, N);
    vai(&mut b, "muovi", 5, 6).unwrap();
    assert!(racconto(&b).contains("attacco preparato"), "{}", racconto(&b));
    assert_eq!((b.unita[RENZO].reaz, &b.unita[RENZO].cond.preparato), (Some(0), &None));
    // chi si muove restando lontano non lo fa scattare; al suo turno dopo è svanito
    let mut b = pronto(4);
    fino_a(&mut b, N);
    vai(&mut b, "muovi", 7, 7).unwrap();
    assert!(!racconto(&b).contains("preparato"));
    fino_a(&mut b, RENZO);
    assert_eq!(b.unita[RENZO].cond.preparato, None);
    // chi dorme non reagisce
    let mut b = pronto(4);
    b.unita[RENZO].cond.dorme = Some(5);
    tocca(&mut b, N);
    vai(&mut b, "muovi", 5, 6).unwrap();
    assert!(!racconto(&b).contains("preparato"));
    let mut b = campo(&[], &[("annegato", 7, 6)], 1);
    rifiuta(fai(&mut b, json!({"t": "preparati", "arma": "mazza"})), "Non ha quest’arma");
}
#[test]
fn seconda_mano() {
    let armato = |armi: Value, s| {
        let mut b = campo(&[], &[("annegato", 5, 6)], s);
        cambia(&mut b, RENZO, "armi", armi);
        b
    };
    let mut b = armato(json!(["spada_corta", "pugnale"]), 1);
    assert!(b.due_armi(RENZO));
    rifiuta(su(&mut b, "seconda_mano", N), "Prima serve un attacco");
    // For 16 e Des 13: col pugnale il +1 ai danni non si somma
    let b = trova(|s| {
        let mut b = armato(json!(["spada_corta", "pugnale"]), s);
        fai(&mut b, json!({"t": "attacca", "arma": "spada_corta", "a": "annegato1"})).unwrap();
        su(&mut b, "seconda_mano", N).unwrap();
        assert!(racconto(&b).contains("seconda arma, pugnale"), "{}", racconto(&b));
        (danni(&b) == Some(1)).then_some(b)
    });
    assert_eq!(b.unita[RENZO].az.as_ref().unwrap().bonus, 0);
    // anche mancando
    trova(|s| {
        let mut b = armato(json!(["spada_corta", "pugnale"]), s);
        fai(&mut b, json!({"t": "attacca", "arma": "spada_corta", "a": "annegato1"})).unwrap();
        su(&mut b, "seconda_mano", N).unwrap();
        racconto(&b).contains("Mancato").then_some(())
    });
    // serve un'altra arma leggera, usata con un'arma leggera
    let mut b = armato(json!(["spada_corta", "arco_corto"]), 1);
    assert!(!b.due_armi(RENZO));
    fai(&mut b, json!({"t": "attacca", "arma": "spada_corta", "a": "annegato1"})).unwrap();
    rifiuta(su(&mut b, "seconda_mano", N), "Prima serve");
    // il pugnale nell'altra mano si può lanciare
    let mut b = armato(json!(["spada_corta", "pugnale"]), 1);
    b.unita[N].pf = 200;
    fai(&mut b, json!({"t": "attacca", "arma": "spada_corta", "a": "annegato1"})).unwrap();
    (b.unita[N].pf, b.unita[N].pos) = (20, P { x: 7, y: 6 });
    b.rifai_griglia();
    su(&mut b, "seconda_mano", N).unwrap();
    assert!(racconto(&b).contains("pugnale lanciato"));
}
#[test]
fn pugno() {
    let b = trova(|s| {
        let mut b = campo(&[], &[("annegato", 5, 6)], s);
        fai(&mut b, json!({"t": "attacca", "arma": "pugno", "a": "annegato1"})).unwrap();
        danni(&b).is_some().then_some(b)
    });
    assert_eq!(danni(&b), Some(4), "1 più Forza");
    assert!(racconto(&b).contains("colpo senz’armi"));
    trova(|s| {
        let mut b = campo(&[], &[("annegato", 5, 6)], s);
        fai(&mut b, json!({"t": "attacca", "arma": "pugno", "a": "annegato1"})).unwrap();
        danni(&b).is_none().then_some(())
    });
    let mut b = campo(&[], &[("annegato", 6, 6)], 1);
    rifiuta(fai(&mut b, json!({"t": "attacca", "arma": "pugno", "a": "annegato1"})), "Troppo lontano");
}
#[test]
fn lancia_il_pugnale() {
    let campo = |x, s| {
        let mut b = campo(&[], &[("annegato", x, 6)], s);
        cambia(&mut b, RENZO, "armi", json!(["pugnale"]));
        b
    };
    let tira = json!({"t": "attacca", "arma": "pugnale_lanciato", "a": "annegato1"});
    let b = trova(|s| {
        let mut b = campo(8, s);
        fai(&mut b, tira.clone()).unwrap();
        danni(&b).is_some().then_some(b)
    });
    assert_eq!(dadi(&b), [1]);
    // oltre i 6 metri ha svantaggio, oltre i 18 non arriva
    let mut b = campo(12, 1);
    fai(&mut b, tira.clone()).unwrap();
    assert_eq!(dadi(&b), [2]);
    rifiuta(fai(&mut campo(17, 1), tira.clone()), "Troppo lontano");
    let mut b = campo(8, 1);
    cambia(&mut b, RENZO, "armi", json!(["mazza"]));
    rifiuta(fai(&mut b, tira), "Non ha quest’arma");
}
/// I nemici: gli umanoidi usano la forza ogni tanto, bestie e annegati mai.
#[test]
fn nemici_con_criterio() {
    let conta = |natura: &str| {
        let mut mosse = std::collections::BTreeMap::new();
        for s in 1..60 {
            let mut b = campo(&[], &[("annegato", 5, 6), ("annegato", 5, 7)], s);
            for i in [N, N + 1] {
                cambia(&mut b, i, "natura", json!(natura));
                cambia(&mut b, i, "comp", json!(["atletica"]));
                cambia(&mut b, i, "car", json!({"for": 20}));
            }
            b.round = s as i32;
            tocca(&mut b, N);
            *mosse.entry(b.decidi().t.to_string()).or_insert(0) += 1;
        }
        mosse
    };
    assert_eq!(conta("umanoide"), [("attacca".to_string(), 39), ("atterra".to_string(), 20)].into());
    for n in ["bestia", "non_morto"] {
        assert_eq!(conta(n), [("attacca".to_string(), 59)].into());
    }
}
