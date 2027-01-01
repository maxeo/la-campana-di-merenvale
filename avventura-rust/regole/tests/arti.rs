//! Bardo, monaco e druido in battaglia: per ogni potere la riuscita, il limite e la ricarica. Le pagine sono quelle della SRD 5.1 italiana.
use regole::anteprima::Mezzo;
use regole::schede::{arma, livello5, personaggio};
use regole::stato::{Az, Segnato};
use regole::{p, Azione, Battaglia, Definizione, Evento, Fase, Opzioni, Rng};
use serde_json::{json, Value};

const IO: usize = 0;
const SERA: usize = 1;
const N: usize = 2;

fn scheda(classe: &str, liv: i32) -> Value {
    let mut v = json!({"id": "io", "nome": "Io", "liv": liv, "classe": classe, "chiavi": {"classe": classe}, "vel": 6, "scuro": 12, "comp": ["atletica"], "slot": {"1": 3}, "ris": {}, "pf": 40, "pfMax": 40, "dv": 8});
    let piu = match classe {
        "bardo" => json!({"ca": 14, "car": {"for": 8, "des": 16, "cos": 12, "int": 10, "sag": 10, "car": 16}, "ts": ["des", "car"], "armi": ["stocco", "pugnale"], "stile": "distanza", "incCar": "car", "magie": ["beffa_crudele", "mano_magica", "cura_ferite", "risata_incontenibile"], "ris": {"ispirazione": 3}}),
        "monaco" => json!({"ca": 16, "car": {"for": 10, "des": 16, "cos": 14, "int": 8, "sag": 16, "car": 8}, "ts": ["for", "des"], "armi": ["spada_corta", "arti_marziali", "dardo"], "stile": "mischia", "senzaArmatura": true, "slot": {}, "ris": {"ki": 2}}),
        _ => json!({"ca": 15, "car": {"for": 10, "des": 14, "cos": 14, "int": 10, "sag": 16, "car": 8}, "ts": ["int", "sag"], "armi": ["scimitarra"], "stile": "mischia", "incCar": "sag", "magie": ["produrre_fiamma", "guida", "cura_ferite", "intralciare", "luminescenza"], "ris": {"forma": 2}}),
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
    let mut b = Battaglia::nuova(&Definizione::leggi(&def).unwrap(), &[io, personaggio("sera").unwrap()], Rng { s: seme }, &Opzioni { pozioni: 1, auto: None }).unwrap();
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
/// L'azione `t` su `i`.
fn su(b: &mut Battaglia, t: &str, i: usize) -> Result<(), String> {
    let a = id(b, i);
    fai(b, json!({"t": t, "a": a}))
}
fn colpisci(b: &mut Battaglia, w: &str, i: usize) {
    let a = id(b, i);
    fai(b, json!({"t": "attacca", "arma": w, "a": a})).unwrap();
}
/// Il nemico `i` colpisce `chi`.
fn subisce(b: &mut Battaglia, i: usize, chi: usize) {
    tocca(b, i);
    su(b, "attacca", chi).unwrap();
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
fn passa(b: &mut Battaglia) {
    fai(b, json!({"t": "fine"})).unwrap();
}

/* ---------- bardo ---------- */
/// Ispirazione bardica (SRD p. 12): azione bonus, 18 metri, un dado per volta, non a sé stessi.
#[test]
fn ispirazione() {
    let mut b = campo("bardo", 1, json!({}), &[("annegato", 5, 6)], 3);
    assert_eq!(su(&mut b, "ispira", IO).unwrap_err(), "Serve un compagno: a te stesso non puoi darla.");
    assert_eq!(su(&mut b, "ispira", N).unwrap_err(), "Scegli un compagno.");
    su(&mut b, "ispira", SERA).unwrap();
    assert_eq!((b.unita[IO].ris("ispirazione"), b.unita[IO].az.as_ref().unwrap().bonus, b.unita[SERA].cond.ispirato), (2, 0, Some(Segnato { di: 0, r: 6 })));
    assert_eq!(su(&mut b, "ispira", SERA).unwrap_err(), "Hai già usato l’azione bonus.");
    assert_eq!(riaperto(&b).unita[SERA].cond.ispirato, b.unita[SERA].cond.ispirato);
    assert!(b.interruttori(SERA).contains(&"ispirazione") && !b.interruttori(IO).contains(&"ispirazione"));
    tocca(&mut b, IO);
    assert_eq!(su(&mut b, "ispira", SERA).unwrap_err(), "Ha già un’ispirazione.");
    b.unita[SERA].cond.ispirato = None;
    b.unita[SERA].pos = p(20, 6);
    assert_eq!(su(&mut b, "ispira", SERA).unwrap_err(), "Troppo lontano.");
    b.unita[SERA].pos = p(3, 6);
    ris(&mut b, "ispirazione", 0);
    assert_eq!(su(&mut b, "ispira", SERA).unwrap_err(), "Hai finito le ispirazioni: serve un riposo.");
    let mut b = campo("bardo", 5, json!({}), &[("annegato", 5, 6)], 3);
    su(&mut b, "ispira", SERA).unwrap();
    assert_eq!(b.unita[SERA].cond.ispirato.unwrap().r, 8, "d8 dal quinto livello");
    let mut b = campo("monaco", 1, json!({}), &[("annegato", 5, 6)], 3);
    assert_eq!(su(&mut b, "ispira", SERA).unwrap_err(), "Non è una sua capacità.");
}
/// Il dado si tira solo quando può cambiare l'esito: chi colpisce già, o manca di troppo, lo tiene. Si può tenere spento.
#[test]
fn il_dado_solo_quando_serve() {
    let (mut usati, mut salvati, mut tenuti) = (0, 0, 0);
    for s in 1..300 {
        let prova = |con: bool, spento: bool| {
            let mut b = campo("bardo", 1, json!({}), &[("annegato", 4, 7)], s);
            if con {
                b.unita[SERA].cond.ispirato = Some(Segnato { di: 0, r: 6 });
            }
            if spento {
                b.unita[SERA].spente.push("ispirazione".into());
            }
            b.unita[N].ca = 18;
            tocca(&mut b, SERA);
            colpisci(&mut b, "spada_lunga", N);
            let ok = tiri(&b)[0].2;
            (ok, b.unita[SERA].cond.ispirato.is_some())
        };
        let (senza, con) = (prova(false, false).0, prova(true, false));
        assert_eq!(prova(true, true), (senza, true), "spento non si tocca");
        if senza {
            assert_eq!(con, (true, true), "chi colpisce da sé non lo spende");
        } else if con.1 {
            tenuti += 1;
            assert!(!con.0);
        } else {
            usati += 1;
            salvati += con.0 as i32;
        }
    }
    assert!(usati > 20 && salvati > 5 && salvati < usati && tenuti > 5, "{usati} {salvati} {tenuti}");
}
/// L'ispirazione vale anche nei tiri salvezza.
#[test]
fn ispirazione_nei_tiri_salvezza() {
    let conta = |con: bool| {
        (1..250)
            .filter(|s| {
                let mut b = campo("bardo", 1, json!({}), &[("lupo", 4, 7)], *s);
                if con {
                    b.unita[IO].cond.ispirato = Some(Segnato { di: 1, r: 6 });
                }
                subisce(&mut b, N, IO);
                b.unita[IO].cond.prono
            })
            .count()
    };
    let (con, senza) = (conta(true), conta(false));
    assert!(con < senza, "{con} {senza}");
}
/// Parole taglienti (SRD p. 14): reazione e un'ispirazione contro un colpo che andrebbe a segno.
#[test]
fn parole_taglienti() {
    let sapienza = json!({"sottoclasse": "sapienza"});
    let prova = |s, reaz: u8| {
        let mut b = campo("bardo", 5, sapienza.clone(), &[("annegato", 3, 7)], s);
        tocca(&mut b, N);
        b.unita[IO].reaz = Some(reaz as _);
        su(&mut b, "attacca", SERA).unwrap();
        (tiri(&b).iter().any(|t| t.2), b)
    };
    let b = trova(|s| {
        let (senza, _) = prova(s, 0);
        let (con, b) = prova(s, 1);
        (senza && !con).then_some(b)
    });
    assert_eq!((b.unita[IO].ris("ispirazione"), b.unita[IO].reaz), (2, Some(0)));
    assert!(detto(&b, "lo confonde con una battuta"));
    for s in 1..80 {
        let mut b = campo("bardo", 5, sapienza.clone(), &[("annegato", 3, 7)], s);
        b.unita[IO].spente.push("parole_taglienti".into());
        subisce(&mut b, N, SERA);
        assert_eq!(b.unita[IO].ris("ispirazione"), 3, "spente non partono");
        let mut b = campo("bardo", 5, json!({"sottoclasse": "richiami"}), &[("annegato", 3, 7)], s);
        subisce(&mut b, N, SERA);
        assert_eq!(b.unita[IO].ris("ispirazione"), 3, "solo il Collegio della Sapienza");
    }
}
/// Voce altrove: due nemici vicini, tiro salvezza su Saggezza, niente reazioni e svantaggio al primo attacco fino al prossimo turno.
#[test]
fn voce_altrove() {
    let nuovo = |s| campo("bardo", 5, json!({"sottoclasse": "richiami"}), &[("lupo", 5, 6), ("lupo", 7, 6), ("lupo", 15, 6)], s);
    let mut b = trova(|s| {
        let mut b = nuovo(s);
        su(&mut b, "voce_altrove", N).unwrap();
        assert!(b.unita[N + 2].cond.confuso.is_none(), "il terzo è lontano");
        (b.unita[N].cond.confuso.is_some() && b.unita[N + 1].cond.confuso.is_some()).then_some(b)
    });
    assert_eq!((b.unita[IO].ris("ispirazione"), b.unita[IO].az.as_ref().unwrap().bonus), (2, 0));
    assert_eq!(riaperto(&b).unita[N].cond.confuso, Some(0));
    b.ev.clear();
    fai(&mut b, json!({"t": "muovi", "x": 4, "y": 3})).unwrap();
    assert!(tiri(&b).is_empty(), "nessun attacco di opportunità");
    b.unita[IO].pos = p(4, 6);
    subisce(&mut b, N, IO);
    assert_eq!(tiri(&b)[0].1, 2, "svantaggio");
    assert!(!b.unita[N].cond.stona && b.unita[N].cond.confuso.is_some());
    // al prossimo turno del bardo finisce
    b.t = Some(b.unita.len() - 1);
    b.unita[N + 2].az = b.unita[N].az.clone();
    passa(&mut b);
    assert!(b.unita[N].cond.confuso.is_none());
    let mut b = nuovo(1);
    b.unita[N].cond.dorme = Some(5);
    assert_eq!(su(&mut b, "voce_altrove", N).unwrap_err(), "Non può sentirla adesso.");
    ris(&mut b, "ispirazione", 0);
    assert_eq!(su(&mut b, "voce_altrove", N + 1).unwrap_err(), "Hai finito le ispirazioni: serve un riposo.");
    let mut b = campo("bardo", 5, json!({"sottoclasse": "sapienza"}), &[("lupo", 5, 6)], 1);
    assert_eq!(su(&mut b, "voce_altrove", N).unwrap_err(), "Non è una sua capacità.");
}
/// Factotum (SRD p. 13): metà competenza dove non è competente, dal secondo livello.
#[test]
fn factotum() {
    for (liv, piu) in [(1, 0), (2, 1), (5, 1)] {
        let b = campo("bardo", liv, json!({"comp": ["furtivita"]}), &[("annegato", 5, 6)], 1);
        let s = &b.unita[IO].scheda;
        assert_eq!(s.bonus_abilita("atletica"), Some(-1 + piu));
        assert_eq!(s.bonus_abilita("furtivita"), Some(3 + s.competenza()), "dove è competente non si somma");
    }
}

/* ---------- monaco ---------- */
/// Arti marziali (SRD p. 34): il pugno usa la Destrezza e, dopo un attacco in mischia, ne arriva un altro con l'azione bonus.
#[test]
fn arti_marziali() {
    let mut b = campo("monaco", 1, json!({}), &[("annegato", 5, 6)], 4);
    assert_eq!(su(&mut b, "arti", N).unwrap_err(), "Prima serve un attacco in mischia.");
    let w = arma("arti_marziali").unwrap();
    let col = b.anteprima_bersagli(IO, Mezzo::Arma(w))[0].bonus.unwrap();
    assert_eq!(col, 5, "Destrezza e competenza");
    colpisci(&mut b, "spada_corta", N);
    su(&mut b, "arti", N).unwrap();
    assert_eq!((tiri(&b).len(), b.unita[IO].az.as_ref().unwrap().bonus), (1, 0));
    assert_eq!(su(&mut b, "arti", N).unwrap_err(), "Hai già usato l’azione bonus.");
    // un dardo tirato non basta
    let mut b = campo("monaco", 1, json!({}), &[("annegato", 7, 6)], 4);
    colpisci(&mut b, "dardo", N);
    b.unita[N].pos = p(5, 6);
    assert_eq!(su(&mut b, "arti", N).unwrap_err(), "Prima serve un attacco in mischia.");
    assert_eq!(su(&mut b, "raffica", N).unwrap_err(), "Non è una sua capacità.", "dal secondo livello");
}
/// Raffica di colpi (SRD p. 35): due pugni per un ki, anche dopo un attacco a distanza; se il primo cade il secondo va all'altro.
#[test]
fn raffica() {
    let mut b = campo("monaco", 2, json!({}), &[("annegato", 5, 6)], 4);
    assert_eq!(su(&mut b, "raffica", N).unwrap_err(), "Prima serve un attacco.");
    colpisci(&mut b, "arti_marziali", N);
    b.ev.clear();
    su(&mut b, "raffica", N).unwrap();
    assert_eq!((tiri(&b).len(), b.unita[IO].ris("ki"), b.unita[IO].az.as_ref().unwrap().bonus), (2, 1, 0));
    tocca(&mut b, IO);
    ris(&mut b, "ki", 0);
    colpisci(&mut b, "arti_marziali", N);
    assert_eq!(su(&mut b, "raffica", N).unwrap_err(), "Non hai abbastanza ki: serve un riposo.");
    su(&mut b, "arti", N).unwrap();
    let a = id(&b, N);
    tocca(&mut b, IO);
    ris(&mut b, "ki", 1);
    assert_eq!(fai(&mut b, json!({"t": "raffica", "a": a, "id": "atterra"})).unwrap_err(), "Non conosce questa tecnica.");
    trova(|s| {
        let mut b = campo("monaco", 2, json!({}), &[("annegato", 5, 6), ("annegato", 5, 7)], s);
        colpisci(&mut b, "arti_marziali", N);
        b.unita[N].pf = 1;
        su(&mut b, "raffica", N).unwrap();
        (!b.unita[N].vivo() && b.unita[N + 1].pf < 90).then_some(())
    });
}
/// Tecnica della mano aperta (SRD p. 37): a terra, spinto di tre caselle o senza reazioni.
#[test]
fn mano_aperta() {
    let con = |s, tecnica: &str| {
        let mut b = campo("monaco", 5, json!({"sottoclasse": "mano_aperta", "spente": ["colpo_stordente"]}), &[("annegato", 5, 6)], s);
        colpisci(&mut b, "arti_marziali", N);
        let a = id(&b, N);
        fai(&mut b, json!({"t": "raffica", "a": a, "id": tecnica})).unwrap();
        b
    };
    trova(|s| con(s, "atterra").unita[N].cond.prono.then_some(()));
    trova(|s| (con(s, "spinge").unita[N].pos == p(8, 6)).then_some(()));
    let mut b = trova(|s| Some(con(s, "distoglie")).filter(|b| b.unita[N].cond.sviato.is_some()));
    assert!(riaperto(&b).unita[N].cond.sviato.is_some());
    b.ev.clear();
    fai(&mut b, json!({"t": "muovi", "x": 4, "y": 2})).unwrap();
    assert!(tiri(&b).is_empty(), "non può reagire");
}
/// Difesa paziente (SRD p. 35): chi attacca ha svantaggio fino al prossimo turno.
#[test]
fn difesa_paziente() {
    let mut b = campo("monaco", 2, json!({}), &[("annegato", 5, 6)], 4);
    fai(&mut b, json!({"t": "paziente"})).unwrap();
    assert_eq!((b.unita[IO].ris("ki"), b.unita[IO].az.as_ref().unwrap().azione), (1, 1));
    b.ev.clear();
    subisce(&mut b, N, IO);
    assert_eq!(tiri(&b)[0].1, 2);
    let mut b = campo("monaco", 2, json!({"ris": {"ki": 0}}), &[("annegato", 5, 6)], 4);
    assert_eq!(fai(&mut b, json!({"t": "paziente"})).unwrap_err(), "Non hai abbastanza ki: serve un riposo.");
}
/// Passo del vento (SRD p. 35): scatto o disimpegno con l'azione bonus.
#[test]
fn passo_del_vento() {
    let nuovo = || campo("monaco", 2, json!({}), &[("annegato", 5, 6)], 4);
    let mut b = nuovo();
    assert_eq!(fai(&mut b, json!({"t": "passo_vento"})).unwrap_err(), "Scegli se scattare o disimpegnarti.");
    let prima = b.unita[IO].az.as_ref().unwrap().mov;
    fai(&mut b, json!({"t": "passo_vento", "id": "scatto"})).unwrap();
    let az = b.unita[IO].az.as_ref().unwrap();
    assert_eq!((az.mov, az.azione, az.bonus, b.unita[IO].ris("ki")), (prima * 2, 1, 0, 1));
    assert!(b.unita[IO].cond.vento);
    let mut b = nuovo();
    fai(&mut b, json!({"t": "passo_vento", "id": "disimpegno"})).unwrap();
    b.ev.clear();
    fai(&mut b, json!({"t": "muovi", "x": 4, "y": 2})).unwrap();
    assert!(tiri(&b).is_empty());
}
/// Colpo stordente (SRD p. 36): un ki, tiro salvezza su Costituzione; lo stordito salta il turno e si colpisce con vantaggio.
#[test]
fn colpo_stordente() {
    let nuovo = |s, spento: bool| {
        let mut b = campo("monaco", 5, json!({"spente": if spento { json!(["colpo_stordente"]) } else { json!([]) }}), &[("annegato", 5, 6)], s);
        colpisci(&mut b, "arti_marziali", N);
        b
    };
    let (s, mut b) = trova(|s| Some((s, nuovo(s, false))).filter(|(_, b)| b.unita[N].cond.stordito.is_some()));
    assert_eq!(b.unita[IO].ris("ki"), 1);
    assert!(riaperto(&b).unita[N].cond.stordito.is_some());
    let w = arma("arti_marziali").unwrap();
    assert!(serde_json::to_string(&b.anteprima_bersagli(IO, Mezzo::Arma(w))[0]).unwrap().contains("bersaglio stordito"));
    assert_eq!(nuovo(s, true).unita[IO].ris("ki"), 2, "spento non spende");
    // il suo turno passa senza attacchi
    b.ev.clear();
    b.t = Some(SERA);
    b.unita[SERA].az = b.unita[IO].az.clone();
    passa(&mut b);
    b.automatico_gruppo();
    assert!(tiri(&b).iter().all(|t| t.0 != id(&b, N)));
    trova(|s| Some(nuovo(s, false)).filter(|b| b.unita[IO].ris("ki") == 1 && b.unita[N].cond.stordito.is_none() && detto(b, "Regge il colpo")));
}
/// Fiato condiviso: spendendo ki il compagno vicino riceve punti ferita temporanei, una volta per turno, che poi finiscono.
#[test]
fn fiato_condiviso() {
    let mut b = campo("monaco", 5, json!({"sottoclasse": "fiato", "ris": {"ki": 5}, "spente": ["colpo_stordente"]}), &[("annegato", 5, 6)], 4);
    fai(&mut b, json!({"t": "paziente"})).unwrap();
    assert_eq!((b.unita[SERA].temp, b.unita[SERA].cond.fiato), (Some(4), Some(Segnato { di: 0, r: 4 })));
    riaperto(&b);
    b.unita[SERA].temp = None;
    b.unita[IO].az.as_mut().unwrap().bonus = 1;
    fai(&mut b, json!({"t": "paziente"})).unwrap();
    assert_eq!(b.unita[SERA].temp, None, "una volta per turno");
    b.unita[SERA].temp = Some(4);
    b.t = Some(N);
    b.unita[N].az = b.unita[IO].az.clone();
    passa(&mut b);
    assert_eq!((b.t, b.unita[SERA].temp), (Some(IO), None), "finiscono al suo turno");
    b.unita[SERA].pos = p(15, 6);
    fai(&mut b, json!({"t": "paziente"})).unwrap();
    assert_eq!(b.unita[SERA].temp, None, "troppo lontana");
}

/* ---------- druido ---------- */
fn forma(b: &mut Battaglia, f: &str) -> Result<(), String> {
    fai(b, json!({"t": "forma", "id": f}))
}
/// Forma selvatica (SRD p. 20): azione, due per riposo, punti ferita a parte, niente incantesimi, si torna con l'azione bonus.
#[test]
fn forma_selvatica() {
    let mut b = campo("druido", 2, json!({}), &[("annegato", 5, 6)], 4);
    assert_eq!(forma(&mut b, "coccodrillo").unwrap_err(), "Serve un livello più alto.");
    assert_eq!(forma(&mut b, "drago").unwrap_err(), "Scegli in che cosa trasformarti.");
    assert_eq!(fai(&mut b, json!({"t": "torna"})).unwrap_err(), "Non è trasformato.");
    let (ca, pf, prima) = (b.unita[IO].ca, b.unita[IO].pf, serde_json::to_value(b.unita[IO].scheda.fissi.clone()).unwrap());
    forma(&mut b, "lupo").unwrap();
    let io = &b.unita[IO];
    assert_eq!((io.ca, io.pf, io.cond.forma.as_ref().unwrap().pf, io.ris("forma"), io.az.as_ref().unwrap().azione), (13, pf, 11, 1, 0));
    assert_eq!((b.velocita(IO), io.scheda.modif(4), io.scheda.modif(1)), (8, 3, 2), "la Saggezza resta la sua");
    assert_eq!(io.az.as_ref().unwrap().mov, 8);
    let c = riaperto(&b);
    assert_eq!((c.unita[IO].ca, c.velocita(IO), &c.unita[IO].cond.forma), (13, 8, &b.unita[IO].cond.forma));
    tocca(&mut b, IO);
    let a = id(&b, SERA);
    assert!(fai(&mut b, json!({"t": "magia", "id": "cura_ferite", "a": a})).is_err(), "da bestia non si lancia");
    assert_eq!(fai(&mut b, json!({"t": "pozione", "a": a})).unwrap_err(), "In forma di bestia non può.");
    assert_eq!(forma(&mut b, "gatto").unwrap_err(), "Prima torna nella tua forma.");
    b.ev.clear();
    su(&mut b, "attacca", N).unwrap();
    assert_eq!(tiri(&b).len(), 1, "il morso");
    fai(&mut b, json!({"t": "torna"})).unwrap();
    let io = &b.unita[IO];
    assert_eq!((io.ca, io.pf, io.az.as_ref().unwrap().bonus, io.cond.forma.is_none()), (ca, pf, 0, true));
    assert_eq!(serde_json::to_value(io.scheda.fissi.clone()).unwrap(), prima);
    assert_eq!(b.velocita(IO), 6);
    tocca(&mut b, IO);
    forma(&mut b, "ratto").unwrap();
    fai(&mut b, json!({"t": "torna"})).unwrap();
    tocca(&mut b, IO);
    assert_eq!(forma(&mut b, "gatto").unwrap_err(), "Hai finito le trasformazioni: serve un riposo.");
    let mut b = campo("druido", 1, json!({}), &[("annegato", 5, 6)], 4);
    assert_eq!(forma(&mut b, "lupo").unwrap_err(), "Non è una sua capacità.");
}
/// I danni li prende la bestia; ciò che avanza passa alla forma vera.
#[test]
fn i_punti_ferita_della_bestia() {
    let mut visti = (false, false);
    for s in 1..80 {
        let mut b = campo("druido", 2, json!({}), &[("annegato", 5, 6)], s);
        forma(&mut b, "lupo").unwrap();
        b.unita[IO].cond.forma.as_mut().unwrap().pf = 3;
        b.ev.clear();
        subisce(&mut b, N, IO);
        let n = danni(&b, IO);
        let io = &b.unita[IO];
        assert_eq!(io.pf, 40 - (n - 3).max(0));
        assert_eq!(io.cond.forma.as_ref().map(|f| f.pf), Some(3 - n).filter(|n| *n > 0));
        visti = (visti.0 || n == 0, visti.1 || n > 3);
    }
    assert_eq!(visti, (true, true));
}
/// La concentrazione continua anche da bestia, e finito lo scontro si torna in sé.
#[test]
fn concentrazione_e_fine_scontro() {
    let mut b = campo("druido", 2, json!({}), &[("annegato", 10, 6)], 4);
    fai(&mut b, json!({"t": "magia", "id": "intralciare", "x": 10, "y": 6})).unwrap();
    assert!(b.concentrato(IO).is_some());
    tocca(&mut b, IO);
    forma(&mut b, "lupo").unwrap();
    assert!(b.concentrato(IO).is_some());
    b.unita[N].pf = 1;
    b.unita[N].pos = p(5, 6);
    for _ in 0..60 {
        if b.esito.is_some() {
            break;
        }
        tocca(&mut b, IO);
        let _ = su(&mut b, "attacca", N);
    }
    assert!(b.esito.is_some() && b.unita[IO].cond.forma.is_none());
}
/// Il coccodrillo afferra chi morde (SRD p. 415) e lo lascia quando torna umano.
#[test]
fn coccodrillo() {
    let mut b = trova(|s| {
        let mut b = campo("druido", 5, json!({}), &[("annegato", 5, 6)], s);
        forma(&mut b, "coccodrillo").unwrap();
        tocca(&mut b, IO);
        su(&mut b, "attacca", N).unwrap();
        b.unita[N].cond.afferrato.is_some().then_some(b)
    });
    assert_eq!(b.unita[IO].cond.forma.as_ref().unwrap().pf, 19);
    fai(&mut b, json!({"t": "torna"})).unwrap();
    assert!(b.unita[N].cond.afferrato.is_none());
}
/// Polla: una trasformazione e l'azione bonus; rallenta i nemici e cura una volta sola ogni compagno ferito che ci entra.
#[test]
fn polla() {
    let mut b = campo("druido", 5, json!({"sottoclasse": "sorgenti"}), &[("annegato", 15, 6)], 4);
    b.unita[SERA].pf = 1;
    b.unita[SERA].pos = p(3, 10);
    fai(&mut b, json!({"t": "magia", "id": "polla", "x": 5, "y": 6})).unwrap();
    assert_eq!((b.unita[IO].ris("forma"), b.unita[IO].az.as_ref().unwrap().bonus, b.unita[IO].az.as_ref().unwrap().azione), (1, 0, 1));
    riaperto(&b);
    tocca(&mut b, SERA);
    fai(&mut b, json!({"t": "muovi", "x": 4, "y": 7})).unwrap();
    let pf = b.unita[SERA].pf;
    assert!((2..=5).contains(&pf), "{pf}");
    assert!(detto(&b, "L’acqua della polla ridà"));
    fai(&mut b, json!({"t": "muovi", "x": 4, "y": 6})).unwrap_or(());
    tocca(&mut b, SERA);
    b.unita[SERA].pos = p(3, 10);
    fai(&mut b, json!({"t": "muovi", "x": 4, "y": 7})).unwrap();
    assert_eq!(b.unita[SERA].pf, pf, "una volta sola");
    // ai nemici ogni passo nell'acqua costa il doppio, ai nostri no
    let spesi = |b: &mut Battaglia, i: usize, y: i32| {
        b.unita[i].pos = p(9, y);
        tocca(b, i);
        let prima = b.unita[i].az.as_ref().unwrap().mov;
        fai(b, json!({"t": "muovi", "x": 7, "y": y})).unwrap();
        prima - b.unita[i].az.as_ref().unwrap().mov
    };
    assert_eq!(spesi(&mut b, SERA, 6), 2);
    b.unita[SERA].pos = p(3, 10);
    assert!(spesi(&mut b, N, 7) > 2);
    let mut b = campo("druido", 5, json!({"sottoclasse": "sorgenti", "ris": {"forma": 0}}), &[("annegato", 15, 6)], 4);
    assert!(fai(&mut b, json!({"t": "magia", "id": "polla", "x": 5, "y": 6})).is_err());
    let mut b = campo("druido", 5, json!({"sottoclasse": "terra"}), &[("annegato", 15, 6)], 4);
    assert!(fai(&mut b, json!({"t": "magia", "id": "polla", "x": 5, "y": 6})).is_err());
}

/* ---------- livello 5 e gioco automatico ---------- */
#[test]
fn al_quinto_livello() {
    for (classe, sotto) in [("bardo", ["sapienza", "richiami"]), ("monaco", ["mano_aperta", "fiato"]), ("druido", ["terra", "sorgenti"])] {
        for x in sotto {
            let mut v = scheda(classe, 2);
            v["avanza"] = json!({"sottoclasse": x});
            v["chiavi"]["razza"] = json!("umano");
            let q = livello5(&v).unwrap();
            assert_eq!((&q["liv"], &q["sottoclasse"]), (&json!(5), &json!(x)));
            match classe {
                "monaco" => assert_eq!((&q["ris"]["ki"], &q["vel"], &q["attacchi"], q["armi"][1].as_str()), (&json!(5), &json!(8), &json!(2), Some("arti_marziali_d6"))),
                "bardo" => assert_eq!((&q["ris"]["ispirazione"], q["maestria"].as_array().unwrap().len()), (&json!(4), 2)),
                _ => assert_eq!(q["ris"]["forma"], 2),
            }
            let mut storto = v.clone();
            storto["avanza"]["sottoclasse"] = json!("campione");
            assert!(livello5(&storto).is_none());
        }
    }
}
/// Chi gioca da solo finisce lo scontro, usa i poteri della sua classe e non sceglie mai una mossa rifiutata.
#[test]
fn da_soli() {
    for (classe, sotto, cerca) in [
        ("bardo", "sapienza", vec![" ispira ", "lo confonde con una battuta"]),
        ("bardo", "richiami", vec!["fa nascere una voce"]),
        ("monaco", "mano_aperta", vec!["raffica", "Cade a terra", "Resta stordito"]),
        ("monaco", "fiato", vec!["fiato condiviso"]),
        ("druido", "terra", vec!["ora è un coccodrillo"]),
        ("druido", "sorgenti", vec!["acqua della polla"]),
    ] {
        let mut v = scheda(classe, 2);
        (v["avanza"], v["chiavi"]["razza"]) = (json!({"sottoclasse": sotto}), json!("umano"));
        let io = livello5(&v).unwrap();
        let mut log = String::new();
        for s in 1..=25 {
            let nemici = json!([{"tipo": "annegato", "n": 6, "x": 14, "y": 6}, {"tipo": "lupo", "n": 5, "x": 16, "y": 9}]);
            let def = Definizione::leggi(&json!({"id": "prato", "celle": vec![".".repeat(24); 14], "gruppo": [[4, 6], [3, 6]], "nemici": nemici})).unwrap();
            let tutti = |_: &str| Some(true);
            let mut b = Battaglia::nuova(&def, &[io.clone(), livello5(&personaggio("sera").unwrap()).unwrap()], Rng { s: s * 31 }, &Opzioni { pozioni: 0, auto: Some(&tutti) }).unwrap();
            for _ in 0..2500 {
                if b.esito.is_some() || b.fase != Fase::Battaglia {
                    break;
                }
                let az = b.decidi();
                b.agisci(&az).unwrap_or_else(|e| panic!("{classe} seme {s}: {az:?} {e}"));
            }
            assert!(b.esito.is_some(), "{classe} {sotto} seme {s}: non finisce");
            log += &b.log.join("\n");
        }
        for t in cerca {
            assert!(log.contains(t), "{classe} {sotto}: mai «{t}»");
        }
    }
}
