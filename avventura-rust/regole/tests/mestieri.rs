//! Barbaro, ranger e stregone in battaglia: per ogni potere la riuscita, il limite e la ricarica. Le pagine sono quelle della SRD 5.1 italiana.
use regole::anteprima::Mezzo;
use regole::schede::{arma, livello5, magia, personaggio};
use regole::stato::Az;
use regole::{p, Azione, Battaglia, Definizione, Evento, Fase, Opzioni, Rng};
use serde_json::{json, Value};

const IO: usize = 0;
const SERA: usize = 1;
const N: usize = 2;

fn scheda(classe: &str, liv: i32) -> Value {
    let mut v = json!({"id": "io", "nome": "Io", "liv": liv, "classe": classe, "chiavi": {"classe": classe}, "vel": 6, "scuro": 12, "comp": ["atletica"], "slot": {}, "ris": {}, "pf": 40, "pfMax": 40});
    let piu = match classe {
        "barbaro" => json!({"ca": 14, "dv": 12, "car": {"for": 16, "des": 14, "cos": 14, "int": 8, "sag": 10, "car": 10}, "ts": ["for", "cos"], "armi": ["ascia_bipenne", "giavellotto"], "stile": "mischia", "senzaArmatura": true, "ris": {"ira": 2}}),
        "ranger" => json!({"ca": 14, "dv": 10, "car": {"for": 10, "des": 16, "cos": 14, "int": 10, "sag": 14, "car": 8}, "ts": ["for", "des"], "armi": ["spada_corta", "spada_corta", "arco_lungo"], "stile": "distanza", "incCar": "sag", "magie": ["marchio_cacciatore", "cura_ferite"], "slot": {"1": 2}}),
        _ => json!({"ca": 12, "dv": 6, "car": {"for": 8, "des": 14, "cos": 14, "int": 10, "sag": 10, "car": 16}, "ts": ["cos", "car"], "armi": ["pugnale"], "stile": "distanza", "senzaArmatura": true, "incCar": "car", "magie": ["dardo_fuoco", "stretta_folgorante", "mani_brucianti", "onda_tonante", "dardo_incantato", "palla_fuoco"], "slot": {"1": 3}, "ris": {"stregoneria": 2}}),
    };
    v.as_object_mut().unwrap().extend(piu.as_object().unwrap().clone());
    v
}
/// Io in (4,6), Sera in (3,6), i nemici chiesti; tocca a me. `piu` cambia la scheda, `celle` le righe della mappa.
fn campo_su(classe: &str, liv: i32, piu: Value, nemici: &[(&str, i32, i32)], seme: i64, celle: Vec<String>) -> Battaglia {
    let mut io = scheda(classe, liv);
    for (k, v) in piu.as_object().unwrap() {
        if k == "ris" { io["ris"].as_object_mut().unwrap().extend(v.as_object().unwrap().clone()) } else { io[k] = v.clone() }
    }
    let nemici: Vec<Value> = nemici.iter().map(|(t, x, y)| json!({"tipo": t, "x": x, "y": y, "n": 1})).collect();
    let def = json!({"id": "prato", "celle": celle, "gruppo": [[4, 6], [3, 6]], "nemici": nemici});
    let mut b = Battaglia::nuova(&Definizione::leggi(&def).unwrap(), &[io, personaggio("sera").unwrap()], Rng { s: seme }, &Opzioni { pozioni: 0, auto: None }).unwrap();
    b.unita[SERA].auto = Some(false);
    b.ordine = Some((0..b.unita.len() as u32).collect());
    for u in &mut b.unita[N..] {
        u.sveglio = Some(true);
        u.pf = 90;
    }
    tocca(&mut b, IO);
    b.ev.clear();
    b
}
fn campo(classe: &str, liv: i32, piu: Value, nemici: &[(&str, i32, i32)], seme: i64) -> Battaglia {
    campo_su(classe, liv, piu, nemici, seme, vec![".".repeat(24); 14])
}
fn tocca(b: &mut Battaglia, i: usize) {
    b.t = Some(i);
    for u in &mut b.unita {
        u.reaz = Some(1);
        if let Some(a) = &mut u.az {
            a.furtivo = Some(true);
        }
    }
    b.unita[i].az = Some(Az { mov: b.velocita(i), azione: 1, bonus: 1, attacchi: Some(0), furtivo: Some(true), magia_bonus: false, magia_piena: false, scatto: false, rincorsa: 0, leggera: None, scarica: false, sotto: false });
}
fn fai(b: &mut Battaglia, v: Value) -> Result<(), String> {
    b.agisci(&Azione::leggi(&v).unwrap())
}
fn id(b: &Battaglia, i: usize) -> String {
    b.unita[i].id.to_string()
}
fn su(b: &mut Battaglia, m: &str, i: usize) -> Result<(), String> {
    let a = id(b, i);
    fai(b, json!({"t": "magia", "id": m, "a": a}))
}
fn colpisci(b: &mut Battaglia, w: &str, i: usize) {
    let a = id(b, i);
    fai(b, json!({"t": "attacca", "arma": w, "a": a})).unwrap();
}
/// Il nemico `i` colpisce `chi`.
fn subisce(b: &mut Battaglia, i: usize, chi: usize) {
    tocca(b, i);
    let a = id(b, chi);
    fai(b, json!({"t": "attacca", "a": a})).unwrap();
}
fn ris(b: &mut Battaglia, k: &str, n: i32) {
    b.unita[IO].ris.get_or_insert_default().insert(k.into(), json!(n));
}
fn danni(b: &Battaglia, i: usize) -> i32 {
    b.ev.iter().map(|e| if let Evento::Danno { id, n } = e { if *id == b.unita[i].id { *n } else { 0 } } else { 0 }).sum()
}
/// (chi tira, quanti dadi, riuscito) di ogni d20.
fn tiri(b: &Battaglia) -> Vec<(String, usize, bool)> {
    b.ev.iter().filter_map(|e| if let Evento::D20 { id, v, ok, .. } = e { Some((id.to_string(), v.as_ref().map_or(1, Vec::len), *ok == Some(true))) } else { None }).collect()
}
fn detto(b: &Battaglia, t: &str) -> bool {
    b.ev.iter().any(|e| matches!(e, Evento::Testo { testo } if testo.contains(t)))
}
fn trova<T>(f: impl FnMut(i64) -> Option<T>) -> T {
    (1..800).find_map(f).expect("nessun seme va bene")
}
/// Salvato e riaperto è lo stesso.
fn riaperto(b: &Battaglia) -> Battaglia {
    let mut v = serde_json::to_value(b).unwrap();
    v["ev"] = json!([]);
    let c = Battaglia::leggi(v.clone()).unwrap();
    assert_eq!(serde_json::to_value(&c).unwrap(), v);
    c
}
/// Danni di un solo colpo a segno, non critico, con lo stesso seme.
fn a_segno(b: &Battaglia) -> bool {
    tiri(b).iter().any(|t| t.2) && !detto(b, "critico")
}

/* ---------- barbaro ---------- */
/// Danni in più, resistenza ai colpi fisici, usi, durata (SRD p. 9).
#[test]
fn ira() {
    let con = |ira: bool, w: &'static str| move |s| {
        let mut b = campo("barbaro", 1, json!({}), &[("annegato", 5, 6)], s);
        if ira {
            fai(&mut b, json!({"t": "ira"})).unwrap();
        }
        colpisci(&mut b, w, N);
        a_segno(&b).then(|| danni(&b, N))
    };
    let seme = trova(|s| con(false, "ascia_bipenne")(s).map(|_| s));
    assert_eq!(con(true, "ascia_bipenne")(seme).unwrap(), con(false, "ascia_bipenne")(seme).unwrap() + 2);
    let seme = trova(|s| con(false, "giavellotto")(s).map(|_| s));
    assert_eq!(con(true, "giavellotto")(seme), con(false, "giavellotto")(seme), "solo in mischia");

    // il morso fa metà danno a chi è in ira
    let morso = |ira: bool, s| {
        let mut b = campo("barbaro", 1, json!({}), &[("lupo", 5, 6)], s);
        if ira {
            fai(&mut b, json!({"t": "ira"})).unwrap();
        }
        subisce(&mut b, N, IO);
        a_segno(&b).then(|| danni(&b, IO))
    };
    let seme = trova(|s| morso(false, s).map(|_| s));
    assert_eq!(morso(true, seme).unwrap(), morso(false, seme).unwrap() / 2);

    let mut b = campo("barbaro", 1, json!({}), &[("annegato", 5, 6)], 3);
    fai(&mut b, json!({"t": "ira"})).unwrap();
    assert_eq!((b.unita[IO].ris("ira"), b.unita[IO].az.as_ref().unwrap().bonus), (1, 0));
    assert!(riaperto(&b).in_ira(IO));
    assert_eq!(fai(&mut b, json!({"t": "ira"})).unwrap_err(), "È già in ira.");
    b.unita[IO].cond.ira = None;
    assert_eq!(fai(&mut b, json!({"t": "ira"})).unwrap_err(), "Hai già usato l’azione bonus.");
    tocca(&mut b, IO);
    ris(&mut b, "ira", 0);
    assert_eq!(fai(&mut b, json!({"t": "ira"})).unwrap_err(), "Hai finito le ire: serve un riposo lungo.");
    let mut r = campo("ranger", 1, json!({}), &[("annegato", 5, 6)], 3);
    assert_eq!(fai(&mut r, json!({"t": "ira"})).unwrap_err(), "Non è una sua capacità.");
}
#[test]
fn quando_finisce_l_ira() {
    let infuriato = || {
        let mut b = campo("barbaro", 1, json!({}), &[("annegato", 5, 6), ("annegato", 20, 12)], 3);
        fai(&mut b, json!({"t": "ira"})).unwrap();
        b
    };
    // un turno senza attaccare né essere feriti
    let mut b = infuriato();
    fai(&mut b, json!({"t": "fine"})).unwrap();
    assert!(!b.in_ira(IO));
    // chi attacca, anche a vuoto, resta in ira; poi basta una ferita fra un turno e l'altro
    let mut b = infuriato();
    colpisci(&mut b, "ascia_bipenne", N);
    fai(&mut b, json!({"t": "fine"})).unwrap();
    assert!(b.in_ira(IO));
    b.unita[IO].cond.acceso = true;
    tocca(&mut b, IO);
    fai(&mut b, json!({"t": "fine"})).unwrap();
    assert!(b.in_ira(IO));
    tocca(&mut b, IO);
    fai(&mut b, json!({"t": "fine"})).unwrap();
    assert!(!b.in_ira(IO));
    // dopo un minuto
    let mut b = infuriato();
    let fine = b.unita[IO].cond.ira.unwrap();
    assert_eq!(fine, b.round + 10);
    b.round = fine - 1;
    b.t = Some(b.unita.len() - 1);
    b.unita[N + 1].az = b.unita[IO].az.clone();
    fai(&mut b, json!({"t": "fine"})).unwrap();
    assert!(!b.in_ira(IO) && b.attivo() == Some(IO));
    // a terra, e a scontro finito
    let mut b = infuriato();
    b.unita[IO].pf = 1;
    trova(|_| {
        subisce(&mut b, N, IO);
        (b.unita[IO].pf < 1).then_some(())
    });
    assert!(!b.in_ira(IO));
}
#[test]
fn attacco_irruento() {
    let mut b = campo("barbaro", 2, json!({}), &[("annegato", 5, 6)], 3);
    fai(&mut b, json!({"t": "irruento"})).unwrap();
    assert!(riaperto(&b).unita[IO].cond.irruento);
    assert_eq!(fai(&mut b, json!({"t": "irruento"})).unwrap_err(), "Stai già attaccando senza difenderti.");
    assert_eq!((b.vantaggio(IO, N, false, false).v, b.vantaggio(N, IO, false, false).v, b.vantaggio(SERA, N, false, false).v), (1, 1, 0));
    assert!(!b.vantaggio(IO, N, true, false).s.contains(&"attacco irruento"));
    colpisci(&mut b, "ascia_bipenne", N);
    assert_eq!(tiri(&b)[0].1, 2);
    // fino al suo prossimo turno gli altri lo colpiscono meglio, ma lui non ha più vantaggio
    fai(&mut b, json!({"t": "fine"})).unwrap();
    assert_eq!((b.vantaggio(IO, N, false, false).v, b.vantaggio(N, IO, false, false).v), (0, 1));
    b.t = Some(N);
    fai(&mut b, json!({"t": "fine"})).unwrap();
    assert!(b.attivo() == Some(IO) && !b.unita[IO].cond.irruento);
    colpisci(&mut b, "ascia_bipenne", N);
    assert_eq!(fai(&mut b, json!({"t": "irruento"})).unwrap_err(), "Si decide prima del primo attacco del turno.");
    let mut b = campo("barbaro", 1, json!({}), &[("annegato", 5, 6)], 3);
    assert_eq!(fai(&mut b, json!({"t": "irruento"})).unwrap_err(), "Non è una sua capacità.");
}
/// Percezione del pericolo, e la Forza in ira: tiri salvezza e contese.
#[test]
fn vantaggi_del_barbaro() {
    let palla = magia("palla_fuoco").unwrap();
    let falle = |liv, dorme: bool| {
        let mut b = campo("stregone", 5, json!({"slot": {"3": 1}}), &[("annegato", 20, 6)], 3);
        let mut s = scheda("barbaro", liv);
        s["id"] = json!("bar");
        s["lato"] = json!("n");
        s["cond"] = json!({"dorme": if dorme { 5 } else { 0 }});
        (s["x"], s["y"]) = (json!(12), json!(6));
        let mut v = serde_json::to_value(&b).unwrap();
        v["unita"].as_array_mut().unwrap().push(s);
        b = Battaglia::leggi(v).unwrap();
        b.anteprima_area(IO, palla, p(12, 6), None).presi[0].probabilita.unwrap()
    };
    assert!(falle(2, false) < falle(1, false));
    let mut b = campo("barbaro", 1, json!({}), &[("annegato", 5, 6)], 3);
    let prima = b.anteprima_mosse(IO, "atterra")[0].probabilita.unwrap();
    fai(&mut b, json!({"t": "ira"})).unwrap();
    let ira = b.anteprima_mosse(IO, "atterra")[0].probabilita.unwrap();
    ris(&mut b, "sfinito", 1);
    assert!(ira > prima && b.anteprima_mosse(IO, "atterra")[0].probabilita == Some(prima));
    b.unita[IO].cond.ira = None;
    assert!(b.anteprima_mosse(IO, "atterra")[0].probabilita.unwrap() < prima);
}
/// Berserker: dal turno dopo un attacco in più, poi lo sfinimento (SRD p. 10).
#[test]
fn frenesia() {
    let nuovo = |piu: Value| {
        let mut s = json!({"sottoclasse": "berserker", "attacchi": 2});
        s.as_object_mut().unwrap().extend(piu.as_object().unwrap().clone());
        campo("barbaro", 5, s, &[("annegato", 5, 6)], 3)
    };
    let mut b = nuovo(json!({}));
    let a = id(&b, N);
    let colpo = json!({"t": "frenesia", "a": a});
    assert_eq!(fai(&mut b, colpo.clone()).unwrap_err(), "Serve essere in frenesia.");
    fai(&mut b, json!({"t": "ira"})).unwrap();
    assert_eq!(fai(&mut b, colpo.clone()).unwrap_err(), "Hai già usato l’azione bonus.");
    colpisci(&mut b, "ascia_bipenne", N);
    colpisci(&mut b, "ascia_bipenne", N);
    tocca(&mut b, IO);
    let mut b = riaperto(&b);
    assert!(b.anteprima_mosse(IO, "frenesia")[0].probabilita.is_some());
    fai(&mut b, colpo.clone()).unwrap();
    assert!(detto(&b, "frenesia") && b.unita[IO].az.as_ref().unwrap().azione == 1);
    assert_eq!(b.unita[IO].ris("sfinito"), 0);
    // finita l'ira è allo stremo: può ancora infuriarsi, ma senza frenesia
    b.unita[N].pf = 1;
    trova(|_| {
        tocca(&mut b, IO);
        colpisci(&mut b, "ascia_bipenne", N);
        b.esito.is_some().then_some(())
    });
    assert_eq!((b.unita[IO].ris("sfinito"), b.unita[IO].cond.ira), (1, None));
    let mut b = nuovo(json!({"ris": {"ira": 1, "sfinito": 1}}));
    fai(&mut b, json!({"t": "ira"})).unwrap();
    assert!(b.in_ira(IO) && !b.unita[IO].cond.frenesia);
    // e se è spenta non si paga niente
    let mut b = nuovo(json!({}));
    fai(&mut b, json!({"t": "reazione", "id": "frenesia"})).unwrap();
    fai(&mut b, json!({"t": "ira"})).unwrap();
    fai(&mut b, json!({"t": "fine"})).unwrap();
    assert_eq!((b.unita[IO].cond.ira, b.unita[IO].ris("sfinito")), (None, 0));
}
#[test]
fn risacca() {
    let nuovo = |s| campo("barbaro", 5, json!({"sottoclasse": "risacca", "attacchi": 2}), &[("annegato", 5, 6)], s);
    let via = |b: &Battaglia| b.unita[N].pos;
    let mut b = trova(|s| {
        let mut b = nuovo(s);
        fai(&mut b, json!({"t": "ira"})).unwrap();
        colpisci(&mut b, "ascia_bipenne", N);
        (via(&b) == p(7, 6)).then_some(b)
    });
    // una volta per turno
    b.unita[N].pos = p(5, 6);
    b.rifai_griglia();
    trova(|_| {
        b.unita[IO].az.as_mut().unwrap().attacchi = Some(1);
        colpisci(&mut b, "ascia_bipenne", N);
        a_segno(&b).then_some(())
    });
    assert_eq!(via(&b), p(5, 6));
    // senza ira, o spenta, non succede niente; chi supera il tiro resta lì
    for s in 1..60 {
        let mut b = nuovo(s);
        colpisci(&mut b, "ascia_bipenne", N);
        assert_eq!(via(&b), p(5, 6));
        let mut b = nuovo(s);
        fai(&mut b, json!({"t": "reazione", "id": "risacca"})).unwrap();
        fai(&mut b, json!({"t": "ira"})).unwrap();
        colpisci(&mut b, "ascia_bipenne", N);
        assert_eq!(via(&b), p(5, 6));
    }
    trova(|s| {
        let mut b = nuovo(s);
        fai(&mut b, json!({"t": "ira"})).unwrap();
        colpisci(&mut b, "ascia_bipenne", N);
        (detto(&b, "Tiene la posizione") && via(&b) == p(5, 6)).then_some(())
    });
}
fn pozza() -> Vec<String> {
    (0..14).map(|_| format!("{}{}{}", ".".repeat(5), "~".repeat(10), ".".repeat(9))).collect()
}
/// L'acqua bassa: non rallenta la Risacca, né la guida delle secche e chi le sta vicino. I rampicanti sì.
#[test]
fn acqua_bassa() {
    let lontano = |classe: &str, sotto: &str| {
        let mut b = campo_su(classe, 5, json!({"sottoclasse": sotto}), &[("annegato", 22, 12)], 3, pozza());
        let quante = |b: &mut Battaglia, u: usize| {
            tocca(b, u);
            b.anteprima_movimento(u).caselle.iter().map(|c| c[0]).max().unwrap()
        };
        (quante(&mut b, IO), quante(&mut b, SERA), b)
    };
    let (io, sera, _) = lontano("ranger", "colossi");
    assert_eq!((io, sera), (7, 6));
    assert_eq!(lontano("barbaro", "risacca").0, 10);
    let (io, sera, mut b) = lontano("ranger", "secche");
    assert_eq!((io, sera), (10, 9));
    tocca(&mut b, IO);
    fai(&mut b, json!({"t": "muovi", "x": 10, "y": 6})).unwrap();
    assert_eq!(b.unita[IO].az.as_ref().unwrap().mov, 0, "costa quanto diceva l'anteprima");
    b.unita[IO].pos = p(20, 13);
    b.rifai_griglia();
    tocca(&mut b, SERA);
    assert_eq!(b.anteprima_movimento(SERA).caselle.iter().map(|c| c[0]).max(), Some(6), "la guida è troppo lontana");
}

/* ---------- ranger ---------- */
#[test]
fn stili_del_ranger() {
    let b = |stile: &str| campo("ranger", 2, json!({"stileCombattimento": stile}), &[("annegato", 5, 6)], 3);
    let bonus = |stile: &str, w: &str| b(stile).unita[IO].scheda.bonus_attacco(arma(w));
    assert_eq!((bonus("tiro", "arco_lungo"), bonus("difesa", "arco_lungo"), bonus("tiro", "spada_corta")), (7, 5, 5));
    assert_eq!(bonus("tiro", "pugnale_lanciato"), 5, "vale per archi e balestre, non per ciò che si lancia");
    let secondo = |stile: &str, s| {
        let mut b = campo("ranger", 2, json!({"stileCombattimento": stile}), &[("annegato", 5, 6)], s);
        colpisci(&mut b, "spada_corta", N);
        let a = id(&b, N);
        fai(&mut b, json!({"t": "seconda_mano", "a": a})).unwrap();
        a_segno(&b).then(|| danni(&b, N))
    };
    let seme = trova(|s| secondo("difesa", s).map(|_| s));
    assert_eq!(secondo("due_armi", seme).unwrap(), secondo("difesa", seme).unwrap() + 3);
}
/// Sterminatore di colossi: 1d8, una volta per turno, solo su chi è già ferito (SRD p. 46).
#[test]
fn sterminatore_di_colossi() {
    let nuovo = |s, pf| {
        let mut b = campo("ranger", 5, json!({"sottoclasse": "colossi", "attacchi": 2}), &[("annegato", 9, 6)], s);
        b.unita[N].pf = pf;
        b
    };
    let pieno = nuovo(1, 90).unita[N].scheda.pf_max;
    let mut b = trova(|s| {
        let mut b = nuovo(s, pieno - 1);
        colpisci(&mut b, "arco_lungo", N);
        a_segno(&b).then_some(b)
    });
    assert!(detto(&b, "sterminatore di colossi"));
    b.unita[N].pf = pieno - 1;
    colpisci(&mut b, "arco_lungo", N);
    assert!(!detto(&b, "sterminatore di colossi"));
    for s in 1..40 {
        let mut b = nuovo(s, pieno);
        colpisci(&mut b, "arco_lungo", N);
        assert!(!detto(&b, "sterminatore di colossi"), "è illeso");
    }
}
#[test]
fn devastatore_dell_orda() {
    let nuovo = |nemici: &[(&str, i32, i32)]| campo("ranger", 5, json!({"sottoclasse": "orda", "attacchi": 2}), nemici, 5);
    let attacchi = |b: &Battaglia| b.ev.iter().filter_map(|e| if let Evento::Attacco { a, .. } = e { Some(a.to_string()) } else { None }).collect::<Vec<_>>();
    let mut b = nuovo(&[("annegato", 9, 6), ("annegato", 10, 6), ("annegato", 9, 10)]);
    colpisci(&mut b, "arco_lungo", N);
    assert_eq!(attacchi(&b), [id(&b, N), id(&b, N + 1)]);
    colpisci(&mut b, "arco_lungo", N);
    assert_eq!(attacchi(&b), [id(&b, N)], "una volta per turno");
    let mut b = nuovo(&[("annegato", 9, 6), ("annegato", 9, 10)]);
    colpisci(&mut b, "arco_lungo", N);
    assert_eq!(attacchi(&b).len(), 1, "non c'è nessuno accanto al primo");
    // in mischia il secondo deve essere a portata
    let mut b = nuovo(&[("annegato", 5, 6), ("annegato", 6, 6)]);
    colpisci(&mut b, "spada_corta", N);
    assert_eq!(attacchi(&b).len(), 1);
}
/// Passo falso: danni in più e tre metri in meno fino al prossimo turno del ranger; di più a chi è già impantanato.
#[test]
fn passo_falso() {
    let colpo = |lento: bool, s| {
        let mut b = campo("ranger", 5, json!({"sottoclasse": "secche", "attacchi": 2}), &[("annegato", 9, 6)], s);
        if lento {
            b.unita[N].cond.lento = Some(SERA as u32);
        }
        colpisci(&mut b, "arco_lungo", N);
        a_segno(&b).then_some(b)
    };
    let piu = |b: &Battaglia| b.ev.iter().find_map(|e| if let Evento::Testo { testo } = e { testo.split_once(" di passo falso").and_then(|t| t.0.rsplit(' ').next()?.parse::<i32>().ok()) } else { None }).unwrap();
    let mut b = trova(|s| colpo(false, s));
    assert_eq!(b.unita[N].cond.lento, Some(IO as u32));
    colpisci(&mut b, "arco_lungo", N);
    assert!(!detto(&b, "passo falso"), "una volta per turno");
    let massimo = |lento| (1..400).filter_map(|s| colpo(lento, s)).map(|b| piu(&b)).max();
    assert_eq!((massimo(false), massimo(true)), (Some(4), Some(8)));
    b.t = Some(N);
    fai(&mut b, json!({"t": "fine"})).unwrap();
    assert!(b.attivo() == Some(IO) && b.unita[N].cond.lento.is_none());
}

/* ---------- stregone ---------- */
#[test]
fn voce_di_bronzo() {
    let nuovo = |s, piu: Value| campo("stregone", 1, piu, &[("annegato", 5, 6)], s);
    let subiti = |s, piu: Value, spenta: bool| {
        let mut b = nuovo(s, piu);
        if spenta {
            fai(&mut b, json!({"t": "reazione", "id": "voce_bronzo"})).unwrap();
        }
        subisce(&mut b, N, IO);
        a_segno(&b).then(|| (danni(&b, IO), b))
    };
    let rintocco = || json!({"sottoclasse": "rintocco", "ris": {"bronzo": 3}});
    let (senza, _) = trova(|s| subiti(s, json!({}), false).filter(|x| x.0 > 0));
    let _ = senza;
    let (tolti, mut b) = trova(|s| {
        let prima = subiti(s, json!({}), false)?.0;
        let (dopo, b) = subiti(s, rintocco(), false)?;
        Some((prima - dopo, b)).filter(|_| dopo > 0)
    });
    assert!((4..=9).contains(&tolti), "1d6 + 3: {tolti}");
    assert_eq!((b.unita[IO].ris("bronzo"), b.unita[IO].reaz), (2, Some(0)));
    b.ev.clear();
    let a = id(&b, IO);
    b.unita[N].az.as_mut().unwrap().azione = 9;
    for _ in 0..6 {
        fai(&mut b, json!({"t": "attacca", "a": a})).unwrap();
        assert!(!detto(&b, "risuona"), "una reazione per round");
    }
    for s in 1..60 {
        assert!(subiti(s, rintocco(), true).is_none_or(|(_, b)| !b.log.iter().any(|t| t.contains("risuona"))));
        assert!(subiti(s, json!({"sottoclasse": "rintocco", "ris": {"bronzo": 0}}), false).is_none_or(|(_, b)| !b.log.iter().any(|t| t.contains("risuona"))));
    }
}
/// Rimbombo: si accende, costa l'azione bonus e un uso, sposta di una casella per ogni dardo o raggio a segno, mai con aree e trucchetti.
#[test]
fn rimbombo() {
    let nuovo = |usi: i32, s| campo("stregone", 3, json!({"sottoclasse": "rintocco", "spente": ["rimbombo"], "magie": ["dardo_fuoco", "dardo_incantato", "raggio_rovente", "onda_tonante"], "slot": {"1": 3, "2": 2}, "ris": {"rimbombo": usi}}), &[("annegato", 9, 6), ("annegato", 9, 9)], s);
    let accendi = |b: &mut Battaglia| fai(b, json!({"t": "reazione", "id": "rimbombo"}));
    let lancia = |b: &mut Battaglia, m: &str, su: &[usize]| {
        let l: Vec<String> = su.iter().map(|i| id(b, *i)).collect();
        fai(b, json!({"t": "magia", "id": m, "bersagli": l})).unwrap();
    };
    let stato = |b: &Battaglia| (b.unita[IO].ris("rimbombo"), b.unita[IO].az.as_ref().unwrap().bonus);
    let con = |m: &'static str, su: &'static [usize], dove: (i32, i32)| {
        trova(|s| {
            let mut b = nuovo(2, s);
            accendi(&mut b).unwrap();
            lancia(&mut b, m, su);
            Some(b).filter(|b| b.unita[N].pos == p(dove.0, dove.1))
        })
    };
    // spento non fa niente
    for s in 1..40 {
        let mut b = nuovo(2, s);
        lancia(&mut b, "dardo_incantato", &[N, N, N]);
        assert!(b.unita[N].pos == p(9, 6) && stato(&b) == (2, 1));
    }
    // tre dardi sullo stesso: tre caselle; poi si spegne
    let mut b = con("dardo_incantato", &[N, N, N], (12, 6));
    assert_eq!((stato(&b), b.unita[N + 1].pos), ((1, 0), p(9, 9)));
    assert_eq!(accendi(&mut b).unwrap_err(), "Hai già usato l’azione bonus.");
    tocca(&mut b, IO);
    lancia(&mut b, "dardo_incantato", &[N, N, N]);
    assert_eq!((b.unita[N].pos, stato(&b)), (p(12, 6), (1, 1)));
    // divisi: a ognuno i suoi
    con("dardo_incantato", &[N, N, N + 1], (11, 6));
    con("raggio_rovente", &[N, N, N], (12, 6));
    // un trucchetto e un'area non lo consumano
    for s in 1..40 {
        let mut b = nuovo(2, s);
        accendi(&mut b).unwrap();
        su(&mut b, "dardo_fuoco", N).unwrap();
        assert!(b.unita[N].pos == p(9, 6) && stato(&b) == (2, 1));
        let mut b = nuovo(2, s);
        b.unita[N].pos = p(5, 6);
        accendi(&mut b).unwrap();
        fai(&mut b, json!({"t": "magia", "id": "onda_tonante", "x": 5, "y": 6})).unwrap();
        assert!(!b.log.iter().any(|t| t.contains("rimbombo")) && stato(&b) == (2, 1));
    }
    assert!(accendi(&mut nuovo(0, 1)).unwrap_err().contains("riposo lungo"));
}
#[test]
fn fonte_di_magia() {
    let nuovo = || campo("stregone", 5, json!({"slot": {"1": 1, "2": 0, "3": 1}, "ris": {"stregoneria": 5}}), &[("annegato", 9, 6)], 3);
    let mut b = nuovo();
    assert_eq!(fai(&mut b, json!({"t": "fonte", "slot": 1})).unwrap_err(), "Avresti più punti stregoneria del massimo.");
    fai(&mut b, json!({"t": "fonte", "n": 2})).unwrap();
    assert_eq!((b.unita[IO].slot(2), b.unita[IO].ris("stregoneria")), (1, 2));
    assert_eq!(fai(&mut b, json!({"t": "fonte", "n": 1})).unwrap_err(), "Hai già usato l’azione bonus.");
    tocca(&mut b, IO);
    assert_eq!(fai(&mut b, json!({"t": "fonte", "n": 2})).unwrap_err(), "Non hai abbastanza punti stregoneria.");
    assert_eq!(fai(&mut b, json!({"t": "fonte", "n": 4})).unwrap_err(), "Scegli il livello dello slot.");
    fai(&mut b, json!({"t": "fonte", "slot": 3})).unwrap();
    assert_eq!((b.unita[IO].slot(3), b.unita[IO].ris("stregoneria")), (0, 5));
    tocca(&mut b, IO);
    assert_eq!(fai(&mut b, json!({"t": "fonte", "slot": 3})).unwrap_err(), "Non hai uno slot di quel livello.");
    let mut b = campo("stregone", 1, json!({"ris": {}}), &[("annegato", 9, 6)], 3);
    b.unita[IO].ris.as_mut().unwrap().remove("stregoneria");
    assert_eq!(fai(&mut b, json!({"t": "fonte", "n": 1})).unwrap_err(), "Non è una sua capacità.");
}
fn mago(opzioni: &[&str], punti: i32, nemici: &[(&str, i32, i32)], s: i64) -> Battaglia {
    campo("stregone", 5, json!({"slot": {"1": 4, "3": 2}, "ris": {"stregoneria": punti}, "metamagia": opzioni, "spente": opzioni}), nemici, s)
}
fn accendi(b: &mut Battaglia, i: &str) -> Result<(), String> {
    fai(b, json!({"t": "reazione", "id": i}))
}
/// Rapido: l'incantesimo passa all'azione bonus, poi resta solo un trucchetto (SRD pp. 50 e 116).
#[test]
fn incantesimo_rapido() {
    let mut b = mago(&["rapido", "distante"], 3, &[("annegato", 9, 6)], 3);
    accendi(&mut b, "rapido").unwrap();
    let mut b = riaperto(&b);
    assert!(b.rapido(IO, magia("dardo_incantato").unwrap()));
    su(&mut b, "dardo_incantato", N).unwrap();
    let az = b.unita[IO].az.clone().unwrap();
    assert_eq!((az.azione, az.bonus, b.unita[IO].ris("stregoneria")), (1, 0, 1));
    assert_eq!(su(&mut b, "dardo_incantato", N).unwrap_err(), "Dopo un incantesimo bonus puoi lanciare solo un trucchetto.");
    su(&mut b, "dardo_fuoco", N).unwrap();
    assert_eq!(b.unita[IO].az.as_ref().unwrap().azione, 0);
    assert_eq!(accendi(&mut b, "rapido").unwrap_err(), "Non hai abbastanza punti stregoneria.");
    // una sola opzione per incantesimo
    let mut b = mago(&["rapido", "distante"], 5, &[("annegato", 9, 6)], 3);
    accendi(&mut b, "rapido").unwrap();
    accendi(&mut b, "distante").unwrap();
    assert!(!b.rapido(IO, magia("dardo_fuoco").unwrap()));
}
#[test]
fn incantesimo_distante() {
    let mut b = mago(&["distante"], 2, &[("annegato", 9, 6), ("annegato", 13, 6)], 3);
    let stretta = magia("stretta_folgorante").unwrap();
    assert_eq!(b.anteprima_bersagli(IO, Mezzo::Magia(stretta))[0].impedimento, Some("Troppo lontano"));
    accendi(&mut b, "distante").unwrap();
    let v = b.anteprima_bersagli(IO, Mezzo::Magia(stretta));
    assert_eq!((v[0].impedimento, v[1].impedimento), (None, Some("Troppo lontano")));
    // si paga solo se serve
    su(&mut b, "dardo_fuoco", N).unwrap();
    assert_eq!(b.unita[IO].ris("stregoneria"), 2);
    tocca(&mut b, IO);
    su(&mut b, "stretta_folgorante", N).unwrap();
    assert_eq!(b.unita[IO].ris("stregoneria"), 1);
    tocca(&mut b, IO);
    assert_eq!(su(&mut b, "stretta_folgorante", N).unwrap_err(), "Troppo lontano.", "vale per un incantesimo solo");
}
#[test]
fn incantesimo_preciso() {
    let palla = json!({"t": "magia", "id": "palla_fuoco", "x": 3, "y": 6});
    let lancia = |acceso: bool, s| {
        let mut b = mago(&["preciso"], 2, &[("annegato", 6, 6)], s);
        b.unita[IO].pos = p(12, 6);
        b.unita[SERA].pf = 44;
        b.rifai_griglia();
        if acceso {
            accendi(&mut b, "preciso").unwrap();
            let a = b.anteprima_area(IO, magia("palla_fuoco").unwrap(), p(3, 6), None);
            assert_eq!(a.presi.iter().find(|c| &*c.id == "sera").unwrap().probabilita, Some(0));
        }
        fai(&mut b, palla.clone()).unwrap();
        (danni(&b, SERA), b)
    };
    let seme = trova(|s| Some(s).filter(|s| lancia(false, *s).1.log.iter().any(|t| t.starts_with("Sera, tiro salvezza") && !t.contains("superato")) && lancia(false, *s).0 > 30));
    let (tutti, b) = lancia(false, seme);
    assert_eq!(b.unita[IO].ris("stregoneria"), 2);
    let (meta, b) = lancia(true, seme);
    assert_eq!((meta, b.unita[IO].ris("stregoneria")), (tutti / 2, 1));
}
#[test]
fn incantesimo_potenziato() {
    let lancia = |acceso: bool, s| {
        let mut b = mago(&["potenziato"], 1, &[("annegato", 12, 6)], s);
        if acceso {
            accendi(&mut b, "potenziato").unwrap();
        }
        fai(&mut b, json!({"t": "magia", "id": "palla_fuoco", "x": 12, "y": 6})).unwrap();
        (b.log.iter().any(|t| t.contains("potenziato")), danni(&b, N), b.unita[IO].ris("stregoneria"))
    };
    let media = |acceso| (1..400).map(|s| lancia(acceso, s).1).sum::<i32>() as f64 / 399.0;
    assert!(media(true) > media(false) + 2.0, "{} {}", media(true), media(false));
    assert!((1..60).all(|s| lancia(true, s).2 == !lancia(true, s).0 as i32 && lancia(false, s).2 == 1));
}
/// Chi ha già una difesa migliore non può sprecare l'armatura magica.
#[test]
fn armatura_inutile() {
    let mut b = campo("stregone", 1, json!({"magie": ["armatura_magica"], "sottoclasse": "draconica", "ca": 15}), &[("annegato", 9, 6)], 3);
    assert_eq!(su(&mut b, "armatura_magica", IO).unwrap_err(), "La sua difesa è già buona così.");
    let mut b = campo("stregone", 1, json!({"magie": ["armatura_magica"], "sottoclasse": "rintocco"}), &[("annegato", 9, 6)], 3);
    su(&mut b, "armatura_magica", IO).unwrap();
    assert_eq!(b.unita[IO].ca, 15);
}

/* ---------- livello 5 e chi gioca da solo ---------- */
fn al_cinque(classe: &str, avanza: Value) -> Result<Value, String> {
    let mut s = scheda(classe, 1);
    if classe == "ranger" {
        for k in ["incCar", "magie"] {
            s.as_object_mut().unwrap().remove(k);
        }
        s["slot"] = json!({});
    }
    if classe == "stregone" {
        s["magie"] = json!(["dardo_fuoco", "stretta_folgorante", "luce", "prestidigitazione", "mani_brucianti", "scudo"]);
        s["sottoclasse"] = json!("rintocco");
    }
    s["avanza"] = avanza;
    regole::classi::livello5(s.as_object().unwrap())
}
#[test]
fn al_quinto_livello() {
    let v = al_cinque("barbaro", json!({"sottoclasse": "risacca"})).unwrap();
    assert_eq!((&v["attacchi"], &v["vel"], &v["ris"]["ira"], &v["car"]["for"], &v["sottoclasse"], &v["pfMax"]), (&json!(2), &json!(8), &json!(3), &json!(18), &json!("risacca"), &json!(76)));
    let v = al_cinque("ranger", json!({"scelte": ["difesa"]})).unwrap();
    assert_eq!((&v["slot"], &v["incCar"], &v["ca"], &v["sottoclasse"], v["magie"].as_array().unwrap().len()), (&json!({"1": 4, "2": 2}), &json!("sag"), &json!(16), &json!("colossi"), 4));
    let v = al_cinque("stregone", json!({"metamagia": ["preciso", "distante"]})).unwrap();
    assert_eq!((&v["slot"], &v["ris"]["stregoneria"], &v["ris"]["bronzo"], &v["metamagia"], &v["spente"]), (&json!({"1": 4, "2": 3, "3": 2}), &json!(5), &json!(4), &json!(["preciso", "distante"]), &json!(["preciso", "distante", "rimbombo"])));
    let quante = |zero: bool| v["magie"].as_array().unwrap().iter().filter(|m| (magia(m.as_str().unwrap()).unwrap().liv == 0) == zero).count();
    assert_eq!((quante(true), quante(false)), (5, 6));
    assert!(v["magie"].as_array().unwrap().contains(&json!("palla_fuoco")));
    assert_eq!(al_cinque("barbaro", json!({"sottoclasse": "orda"})).unwrap_err(), "C’è una scelta che non vale fra le sottoclassi.");
    assert_eq!(al_cinque("stregone", json!({"metamagia": ["rapido"]})).unwrap_err(), "Scegli 2 fra le opzioni di metamagia: ora è 1.");
    assert!(livello5(&al_cinque("ranger", json!({})).unwrap()).is_some());
}
/// Da soli usano i loro poteri, e nessuna mossa viene rifiutata.
#[test]
fn da_soli_li_usano() {
    for (classe, avanza, servono) in [
        ("barbaro", json!({"sottoclasse": "berserker"}), vec!["frenesia cieca", "senza pensare", ", frenesia"]),
        ("barbaro", json!({"sottoclasse": "risacca"}), vec!["entra in ira", "risacca lo porta via"]),
        ("ranger", json!({}), vec!["marchio del cacciatore", "sterminatore di colossi", "seconda arma"]),
        ("ranger", json!({"sottoclasse": "orda"}), vec!["devastatore dell’orda"]),
        ("ranger", json!({"sottoclasse": "secche"}), vec!["passo falso"]),
        ("stregone", json!({}), vec!["incantesimo rapido", "palla di fuoco", "risuona come bronzo", "crea uno slot"]),
    ] {
        let mut log = String::new();
        for s in 1..=25 {
            let mut io = al_cinque(classe, avanza.clone()).unwrap();
            io["id"] = json!("io");
            let nemici = json!([{"tipo": "annegato", "n": 6, "x": 14, "y": 6}, {"tipo": "lupo", "n": 5, "x": 16, "y": 9}]);
            let def = Definizione::leggi(&json!({"id": "prato", "celle": vec![".".repeat(24); 14], "gruppo": [[4, 6], [3, 6]], "nemici": nemici})).unwrap();
            let tutti = |_: &str| Some(true);
            let mut b = Battaglia::nuova(&def, &[io, livello5(&personaggio("sera").unwrap()).unwrap()], Rng { s: s * 31 }, &Opzioni { pozioni: 0, auto: Some(&tutti) }).unwrap();
            for _ in 0..2500 {
                if b.esito.is_some() || b.fase != Fase::Battaglia {
                    break;
                }
                let az = b.decidi();
                b.agisci(&az).unwrap_or_else(|e| panic!("{classe} seme {s}: {az:?} {e}"));
            }
            assert!(b.esito.is_some(), "{classe} seme {s}: non finisce");
            log += &b.log.join("\n").to_lowercase();
        }
        for t in servono {
            assert!(log.contains(t), "{classe} non usa mai «{t}»");
        }
    }
}
/// Una scheda salvata quando Rimbombo era sempre acceso riceve gli usi e la spiegazione nuova, una volta sola.
#[test]
fn rimbombo_di_prima() {
    let mut p = json!({"sottoclasse": "rintocco", "car": {"car": 17}, "ris": {"bronzo": 1}, "pieno": {"ris": {"bronzo": 3}, "slot": {}}, "tratti": ["Rimbombo: una volta per turno."]}).as_object().unwrap().clone();
    regole::classi::rinnova_rimbombo(&mut p);
    assert_eq!((&p["ris"], &p["pieno"]["ris"], &p["spente"]), (&json!({"bronzo": 1, "rimbombo": 2}), &json!({"bronzo": 3, "rimbombo": 2}), &json!(["rimbombo"])));
    assert!(p["tratti"][0].as_str().unwrap().contains("azione bonus"));
    p["ris"]["rimbombo"] = json!(0);
    let prima = p.clone();
    regole::classi::rinnova_rimbombo(&mut p);
    assert_eq!(p, prima);
}
