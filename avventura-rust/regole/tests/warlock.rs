//! Il warlock e il soffio del dragonide in battaglia: per ogni potere la riuscita, il limite e la ricarica. Le pagine sono quelle della SRD 5.1 italiana.
use regole::anteprima::Mezzo;
use regole::classi::{self, DOTI, SOFFI};
use regole::schede::{livello5, magia, personaggio};
use regole::stato::Az;
use regole::{p, Azione, Battaglia, Definizione, Evento, Fase, Opzioni, Rng};
use serde_json::{json, Value};

const IO: usize = 0;
const SERA: usize = 1;
const N: usize = 2;

/// Un warlock in (4,6), Sera in (3,6), i nemici chiesti; tocca al warlock. `piu` cambia la scheda.
fn campo(liv: i32, piu: Value, nemici: &[(&str, i32, i32)], seme: i64) -> Battaglia {
    let mut io = json!({"id": "io", "nome": "Io", "liv": liv, "classe": "Warlock", "chiavi": {"classe": "warlock"}, "pf": 30, "pfMax": 30, "ca": 13, "vel": 6, "scuro": 12, "dv": 8,
        "car": {"for": 8, "des": 14, "cos": 14, "int": 10, "sag": 10, "car": 16}, "ts": ["sag", "car"], "comp": [], "armi": ["pugnale", "balestra"], "incCar": "car", "stile": "distanza",
        "magie": ["deflagrazione_occulta", "intimorire_infernale"], "slot": {}, "ris": {"patto": 2}, "patto": (liv + 1) / 2});
    for (k, v) in piu.as_object().unwrap() {
        if k == "ris" { io["ris"].as_object_mut().unwrap().extend(v.as_object().unwrap().clone()) } else { io[k] = v.clone() }
    }
    let nemici: Vec<Value> = nemici.iter().map(|(t, x, y)| json!({"tipo": t, "x": x, "y": y, "n": 1})).collect();
    let def = json!({"id": "prato", "celle": vec![".".repeat(24); 14], "gruppo": [[4, 6], [3, 6]], "nemici": nemici});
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
fn su(b: &mut Battaglia, m: &str, i: usize) -> Result<(), String> {
    let a = b.unita[i].id.to_string();
    fai(b, json!({"t": "magia", "id": m, "a": a}))
}
fn colpisce(b: &mut Battaglia, i: usize) {
    let a = b.unita[i].id.to_string();
    fai(b, json!({"t": "attacca", "a": a})).unwrap();
}
fn danni(b: &Battaglia, i: usize) -> i32 {
    b.ev.iter().map(|e| if let Evento::Danno { id, n } = e { if *id == b.unita[i].id { *n } else { 0 } } else { 0 }).sum()
}
/// (chi tira, dado, bonus, vantaggio, riuscito) di ogni d20.
fn tiri(b: &Battaglia) -> Vec<(String, bool, bool)> {
    b.ev.iter().filter_map(|e| if let Evento::D20 { id, v, ok, .. } = e { Some((id.to_string(), v.as_ref().is_some_and(|v| v.len() > 1), *ok == Some(true))) } else { None }).collect()
}
fn trova<T>(f: impl Fn(i64) -> Option<T>) -> T {
    (1..500).find_map(f).expect("nessun seme va bene")
}
fn con(suppliche: &[&str]) -> Value {
    json!({"suppliche": suppliche})
}

/// Un raggio, due dal livello 5, anche su bersagli diversi (SRD p. 151); il Carisma con la supplica (p. 56).
#[test]
fn deflagrazione() {
    let due = [("ratto", 9, 6), ("ratto", 9, 8)];
    let mut b = campo(1, json!({}), &due, 1);
    su(&mut b, "deflagrazione_occulta", N).unwrap();
    assert_eq!(tiri(&b).len(), 1);
    assert_eq!(su(&mut b, "deflagrazione_occulta", N).unwrap_err(), "Hai già usato l’azione.");
    let mut b = campo(5, json!({}), &due, 1);
    let (x, y) = (b.unita[N].id.to_string(), b.unita[N + 1].id.to_string());
    fai(&mut b, json!({"t": "magia", "id": "deflagrazione_occulta", "bersagli": [x, y]})).unwrap();
    assert_eq!(tiri(&b).len(), 2);
    assert_eq!(b.unita[IO].ris("patto"), 2, "un trucchetto non usa slot");
    // con lo stesso seme i dadi sono gli stessi: la differenza è solo il Carisma
    for seme in 1..60 {
        let tira = |piu: Value| {
            let mut b = campo(1, piu, &due[..1], seme);
            su(&mut b, "deflagrazione_occulta", N).unwrap();
            (danni(&b, N), b.unita[N].pos)
        };
        let ((liscia, qui), (forte, _), (_, la)) = (tira(json!({})), tira(con(&["deflagrazione_agonizzante"])), tira(con(&["deflagrazione_respingente"])));
        assert_eq!(forte, if liscia > 0 { liscia + 3 } else { 0 });
        assert_eq!((qui, la), (p(9, 6), if liscia > 0 { p(11, 6) } else { p(9, 6) }));
    }
}
/// La spinta si spegne e si riaccende, e si ferma contro chi sta dietro.
#[test]
fn respingente_a_scelta() {
    let s = con(&["deflagrazione_respingente"]);
    let spinto = |spenta: bool, dietro: bool| {
        trova(|seme| {
            let mut l = vec![("ratto", 9, 6)];
            if dietro { l.push(("ratto", 11, 6)) }
            let mut b = campo(1, s.clone(), &l, seme);
            if spenta {
                fai(&mut b, json!({"t": "reazione", "id": "deflagrazione_respingente"})).unwrap();
            }
            su(&mut b, "deflagrazione_occulta", N).unwrap();
            (danni(&b, N) > 0).then_some(b.unita[N].pos)
        })
    };
    assert_eq!((spinto(false, false), spinto(true, false), spinto(false, true)), (p(11, 6), p(9, 6), p(10, 6)));
    let mut b = campo(1, json!({}), &[("ratto", 9, 6)], 1);
    assert_eq!(fai(&mut b, json!({"t": "reazione", "id": "deflagrazione_respingente"})).unwrap_err(), "Non ha questa reazione.");
}
/// Gli slot del patto stanno a parte, si spendono al loro livello e finiscono (SRD p. 53).
#[test]
fn slot_del_patto() {
    let mut b = campo(5, json!({"magie": ["palla_fuoco", "mani_brucianti"], "patrono": "immondo"}), &[("ratto", 12, 6)], 3);
    assert_eq!((b.unita[IO].slot_per(1), b.unita[IO].slot(3), b.unita[IO].slot(1)), (Some(3), 2, 0));
    for resta in [1, 0] {
        tocca(&mut b, IO);
        fai(&mut b, json!({"t": "magia", "id": "palla_fuoco", "x": 13, "y": 6})).unwrap();
        assert_eq!(b.unita[IO].ris("patto"), resta);
    }
    tocca(&mut b, IO);
    assert_eq!(fai(&mut b, json!({"t": "magia", "id": "mani_brucianti", "x": 5, "y": 6})).unwrap_err(), "Non hai più slot.");
    let v = serde_json::to_value(&b).unwrap();
    assert_eq!((&v["unita"][IO]["slot"], &v["unita"][IO]["ris"]["patto"]), (&json!({}), &json!(0)));
    assert_eq!(serde_json::to_value(Battaglia::leggi(v.clone()).unwrap()).unwrap(), v);
}
/// Parte da solo contro chi ferisce, spende uno slot, e al 3° livello brucia un dado in più (SRD p. 172).
#[test]
fn intimorire_infernale() {
    let (b, prima) = trova(|seme| {
        let mut b = campo(3, json!({}), &[("ratto", 5, 6)], seme);
        tocca(&mut b, N);
        colpisce(&mut b, IO);
        (danni(&b, IO) > 0).then_some((b, 90))
    });
    assert_eq!((b.unita[IO].ris("patto"), b.unita[IO].reaz), (1, Some(0)));
    assert!(b.unita[N].pf <= prima - 1 && prima - b.unita[N].pf <= 30, "3d10 o metà");
    // spento o senza slot non parte
    for piu in [json!({"spente": ["intimorire_infernale"]}), json!({"ris": {"patto": 0}})] {
        let b = trova(|seme| {
            let mut b = campo(3, piu.clone(), &[("ratto", 5, 6)], seme);
            tocca(&mut b, N);
            colpisce(&mut b, IO);
            (danni(&b, IO) > 0).then_some(b)
        });
        assert_eq!((b.unita[N].pf, b.unita[IO].reaz), (90, Some(1)));
    }
}
/// Chi abbatte un nemico riceve Carisma + livello punti temporanei, senza sommarli (SRD p. 58).
#[test]
fn benedizione_dell_oscuro() {
    let cade = |patrono: &str, temp: i32| {
        trova(|seme| {
            let mut b = campo(2, json!({"patrono": patrono, "temp": temp}), &[("ratto", 9, 6), ("ratto", 15, 6)], seme);
            b.unita[N].pf = 1;
            su(&mut b, "deflagrazione_occulta", N).unwrap();
            (b.unita[N].pf == 0).then_some(b.unita[IO].temp)
        })
    };
    assert_eq!((cade("immondo", 0), cade("immondo", 8), cade("creditore", 0)), (Some(5), Some(8), None));
    // anche con un'area, e non quando il nemico resta in piedi
    let mut b = campo(5, json!({"patrono": "immondo", "magie": ["palla_fuoco"]}), &[("ratto", 12, 6), ("ratto", 20, 1)], 2);
    b.unita[N].pf = 1;
    fai(&mut b, json!({"t": "magia", "id": "palla_fuoco", "x": 13, "y": 6})).unwrap();
    assert_eq!(b.unita[IO].temp, Some(8));
    let mut b = campo(5, json!({"patrono": "immondo", "magie": ["palla_fuoco"]}), &[("ratto", 12, 6)], 2);
    fai(&mut b, json!({"t": "magia", "id": "palla_fuoco", "x": 13, "y": 6})).unwrap();
    assert_eq!(b.unita[IO].temp, None);
}
/// Un warlock col Creditore appena colpito dal nemico N.
fn indebitato(ris: i32, spente: Value) -> Battaglia {
    trova(|seme| {
        let mut b = campo(1, json!({"patrono": "creditore", "magie": ["deflagrazione_occulta"], "ris": {"conto": ris}, "spente": spente}), &[("ratto", 5, 6), ("ratto", 5, 7)], seme);
        tocca(&mut b, N);
        colpisce(&mut b, IO);
        (danni(&b, IO) > 0).then_some(b)
    })
}
/// Conto aperto: reazione, vantaggio al primo tiro di chiunque, punti temporanei se va a segno, un debitore alla volta.
#[test]
fn conto_aperto() {
    let b = indebitato(2, json!([]));
    assert!(b.unita[N].cond.debito.is_some());
    assert_eq!((b.unita[IO].ris("conto"), b.unita[IO].reaz), (1, Some(0)));
    let v = serde_json::to_value(&b).unwrap();
    let w = serde_json::to_value(Battaglia::leggi(v.clone()).unwrap()).unwrap();
    for (k, x) in v.as_object().unwrap().iter().filter(|(k, _)| *k != "ev") {
        assert_eq!(*x, w[k], "{k}");
    }
    // il tiro lo fa Sera: vantaggio, e il conto si chiude che vada a segno o no
    let mut visti = [false; 2];
    for seme in 1..40 {
        let mut c = Battaglia::leggi(v.clone()).unwrap();
        c.rng = Rng { s: seme };
        tocca(&mut c, SERA);
        c.unita[SERA].pos = p(5, 5);
        c.aggiorna_vista();
        c.ev.clear();
        let a = c.unita[N].id.to_string();
        fai(&mut c, json!({"t": "attacca", "a": a, "arma": "spada_lunga"})).unwrap();
        let (_, vantaggio, ok) = tiri(&c)[0].clone();
        assert!(vantaggio && c.unita[N].cond.debito.is_none());
        assert_eq!(c.unita[IO].temp, ok.then_some(4), "Carisma 3 + livello 1");
        visti[ok as usize] = true;
    }
    assert_eq!(visti, [true, true]);
    // un altro nemico lo colpisce: il debito passa a lui
    let mut c = Battaglia::leggi(v.clone()).unwrap();
    c.unita[IO].pf = 30;
    for _ in 0..40 {
        tocca(&mut c, N + 1);
        colpisce(&mut c, IO);
        c.unita[IO].pf = 30;
        if c.unita[N + 1].cond.debito.is_some() {
            break;
        }
    }
    assert!(c.unita[N].cond.debito.is_none() && c.unita[N + 1].cond.debito.is_some());
    // finiti gli usi, o spento, non parte
    for b in [indebitato(0, json!([])), indebitato(2, json!(["conto_aperto"]))] {
        assert!(b.unita[N].cond.debito.is_none() && b.unita[IO].reaz == Some(1));
    }
}
/// Dura fino alla fine del prossimo turno del warlock.
#[test]
fn il_conto_scade() {
    let mut b = indebitato(2, json!([]));
    for _ in 0..12 {
        let chi = b.attivo();
        for u in &mut b.unita {
            u.pf = u.pf.max(20);
        }
        fai(&mut b, json!({"t": "fine"})).unwrap();
        if chi == Some(IO) {
            assert!(b.unita[N].cond.debito.is_none(), "finito il turno del warlock il conto è chiuso");
            return;
        }
        assert!(b.unita[N].cond.debito.is_some());
    }
    panic!("il warlock non ha mai giocato");
}
/// Le suppliche a volontà: senza slot, solo su di sé, e dopo niente incantesimo bonus (SRD pp. 56-58).
#[test]
fn suppliche_a_volonta() {
    let piu = json!({"suppliche": ["armatura_ombre", "vigore_immondo", "vista_occulto"], "magie": ["armatura_magica", "vita_falsata", "individuazione_magico"], "ris": {"patto": 0}});
    let mut b = campo(2, piu.clone(), &[("ratto", 15, 6)], 1);
    assert_eq!(su(&mut b, "armatura_magica", SERA).unwrap_err(), "Puoi lanciarlo solo su di te.");
    let l = b.anteprima_bersagli(IO, Mezzo::Magia(magia("armatura_magica").unwrap()));
    assert_eq!(l.iter().map(|x| x.impedimento).collect::<Vec<_>>(), [None, Some("Puoi lanciarlo solo su di te.")]);
    su(&mut b, "armatura_magica", IO).unwrap();
    assert_eq!(b.unita[IO].ca, 15, "13 + Destrezza, anche col cuoio");
    assert!(b.unita[IO].az.as_ref().unwrap().magia_piena);
    tocca(&mut b, IO);
    assert_eq!(su(&mut b, "armatura_magica", IO).unwrap_err(), "Non serve a chi porta già un’armatura.");
    for _ in 0..3 {
        tocca(&mut b, IO);
        su(&mut b, "vita_falsata", IO).unwrap();
        assert!((5..=8).contains(&b.unita[IO].temp.unwrap()));
    }
    // senza la supplica serve uno slot
    let mut c = campo(2, json!({"magie": ["vita_falsata"], "ris": {"patto": 0}}), &[("ratto", 15, 6)], 1);
    assert_eq!(su(&mut c, "vita_falsata", IO).unwrap_err(), "Non hai più slot.");
}
/// I dieci draghi: danno, forma, tiro salvezza, metà a chi resiste, una volta per riposo (SRD p. 5).
#[test]
fn soffio() {
    let soffi = || SOFFI.iter().filter(|m| m.id.starts_with("soffio_"));
    assert_eq!(soffi().count(), 10);
    for m in soffi() {
        let drago = m.id.strip_prefix("soffio_").unwrap();
        let mut b = campo(1, json!({"drago": drago, "ris": {"soffio": 1}}), &[("ratto", 6, 6), ("ratto", 9, 6), ("ratto", 6, 9)], 5);
        let az = json!({"t": "magia", "id": &*m.id, "x": 6, "y": 6});
        let area = b.anteprima_area(IO, m, p(6, 6), None);
        assert_eq!(area.presi[0].contro, Some(12), "8 + Costituzione 2 + competenza 2");
        let linea = DOTI["draghi"][drago]["forma"] == "linea";
        if linea {
            assert_eq!(area.caselle, (5..=10).map(|x| [x, 6]).collect::<Vec<_>>(), "nove metri dritti");
        }
        fai(&mut b, az.clone()).unwrap();
        let prese: Vec<i32> = (N..N + 3).map(|i| danni(&b, i)).collect();
        assert!((1..=12).contains(&prese[0]) && (prese[1] > 0) == linea && prese[2] == 0, "{drago}: {prese:?}");
        assert_eq!((b.unita[IO].ris("soffio"), b.unita[IO].ris("patto")), (0, 2));
        tocca(&mut b, IO);
        assert_eq!(fai(&mut b, az).unwrap_err(), "Già usato: serve un riposo.");
    }
    // in diagonale la linea resta larga una casella
    let b = campo(1, json!({"drago": "bronzo", "ris": {"soffio": 1}}), &[("ratto", 15, 6)], 5);
    let l = b.anteprima_area(IO, magia("soffio_bronzo").unwrap(), p(7, 9), None).caselle;
    assert!(l.iter().all(|q| q[0] - 4 == q[1] - 6) && l.len() >= 4, "{l:?}");
}
/// L'arma del patto è magica: la melma non la rovina.
#[test]
fn lama_del_patto() {
    let colpi = |lama: Value| {
        let mut b = campo(3, json!({"armi": ["spada_lunga"], "lama": lama}), &[("melma", 5, 6)], 4);
        for _ in 0..4 {
            tocca(&mut b, IO);
            b.unita[N].pf = 90;
            let a = b.unita[N].id.to_string();
            fai(&mut b, json!({"t": "attacca", "a": a, "arma": "spada_lunga"})).unwrap();
        }
        b.unita[IO].ris("ruggine_spada_lunga")
    };
    assert!(colpi(json!(null)) > 0);
    assert_eq!(colpi(json!("spada_lunga")), 0);
}
/// Al livello 5: 2 slot di 3°, sei incantesimi, tre suppliche e il dono, scelti o proposti.
#[test]
fn livello_cinque() {
    let base = json!({"id": "pizzik", "nome": "Io", "liv": 1, "classe": "Warlock", "chiavi": {"classe": "warlock"}, "patrono": "creditore", "suppliche": [], "pf": 9, "pfMax": 9, "dv": 8,
        "car": {"for": 8, "des": 14, "cos": 13, "int": 10, "sag": 12, "car": 17}, "incCar": "car", "comp": ["inganno"], "armi": ["pugnale"], "tratti": [],
        "magie": ["deflagrazione_occulta", "illusione_minore", "intimorire_infernale", "comprensione_linguaggi"], "slot": {}, "ris": {"patto": 1, "conto": 2, "pozzo": 1}, "patto": 1});
    let quanti = |p: &Value, zero: bool| p["magie"].as_array().unwrap().iter().filter(|i| (magia(i.as_str().unwrap()).unwrap().liv == 0) == zero).count();
    let p5 = livello5(&base).unwrap();
    assert_eq!((&p5["patto"], &p5["ris"], &p5["pfMax"], &p5["car"]["car"]), (&json!(3), &json!({"patto": 2, "conto": 3, "pozzo": 1}), &json!(33), &json!(19)));
    assert_eq!(p5["suppliche"].as_array().unwrap().len(), 3);
    assert_eq!((quanti(&p5, true), quanti(&p5, false)), (6, 7), "3 trucchetti e 3 del Tomo; 6 incantesimi e Armatura magica");
    let con = |a: Value| {
        let mut b = base.as_object().unwrap().clone();
        b.insert("avanza".into(), a);
        classi::livello5(&b)
    };
    let l = con(json!({"dono": "patto_lama", "lama": "spada_due_mani", "scelte": ["deflagrazione_agonizzante", "influenza_seducente", "vista_occulto"]})).unwrap();
    assert_eq!((&l["lama"], &l["armi"], &l["comp"]), (&json!("spada_due_mani"), &json!(["pugnale", "spada_due_mani"]), &json!(["inganno", "persuasione"])));
    for (a, e) in [
        (json!({"scelte": ["deflagrazione_agonizzante"]}), "Scegli 3 fra le suppliche: ora è 1."),
        (json!({"scelte": ["volare", "a", "b"]}), "C’è una scelta che non vale fra le suppliche."),
        (json!({"dono": "patto_ignoto"}), "Dono sconosciuto."),
        (json!({"incantesimi": ["anatema", "anatema", "identificare", "charme_persone"]}), "C’è una scelta che non vale fra gli incantesimi."),
    ] {
        assert_eq!(con(a).unwrap_err(), e);
    }
}
/// Da solo usa i suoi poteri: i raggi divisi, il soffio su due nemici, mai sui compagni; e ogni sua mossa è valida.
#[test]
fn gioca_da_solo() {
    let mut b = campo(5, json!({"drago": "bronzo", "ris": {"soffio": 1}}), &[("ratto", 7, 6), ("ratto", 9, 6)], 1);
    assert_eq!(b.decidi().id.as_deref(), Some("soffio_bronzo"));
    b.unita[SERA].pos = p(5, 6);
    b.aggiorna_vista();
    b.unita[N].pf = 3;
    let az = b.decidi();
    assert_eq!((az.id.as_deref(), az.bersagli.map(|l| l.len())), (Some("deflagrazione_occulta"), Some(2)));
    for seme in 1..40 {
        for (liv, patrono) in [(1, "immondo"), (5, "creditore")] {
            let piu = json!({"patrono": patrono, "drago": "rosso", "ris": {"soffio": 1, "conto": 2, "patto": 1}, "suppliche": ["deflagrazione_agonizzante", "deflagrazione_respingente"]});
            let mut b = campo(liv, piu, &[("ratto", 7, 6), ("lupo", 9, 7), ("annegato", 12, 3)], seme);
            for u in &mut b.unita {
                u.auto = Some(true);
                u.pf = u.pf.min(25);
            }
            for _ in 0..400 {
                if b.fase != Fase::Battaglia || b.esito.is_some() {
                    break;
                }
                let az = b.decidi();
                b.agisci(&az).unwrap_or_else(|e| panic!("{seme} {az:?}: {e}"));
            }
            assert!(b.esito.is_some(), "lo scontro finisce");
        }
    }
}
