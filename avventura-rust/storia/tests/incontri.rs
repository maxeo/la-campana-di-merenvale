//! Il caso per strada, il cibo e il sonno: un tiro per ogni ora, il d100, le fasce, chi mangia, chi dorme, lo sfinimento.
use regole::schede::Scheda;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use storia::fato::{fasce, fascia, massimo, soglia, Fascia, Momento};
use storia::{Avvio, Partita, Storia};

const LIVELLI: [&str; 4] = ["racconto", "equilibrata", "tattica", "implacabile"];
const FASCE: [&str; 6] = ["nefasto", "pericolo", "ostacolo", "stranezza", "aiuto", "meraviglioso"];
/// Una strada sola, lunga tanti giorni, da un paese a un altro. Gli eventi brevi dicono di che fascia sono; con `scritti` ce n'è anche uno unico e uno ripetibile per fascia.
fn storia(rischio: i32, giorni: i64, scritti: bool) -> Storia {
    let casuali: BTreeMap<&str, Value> = FASCE.iter().map(|f| (*f, json!({"chi": [{"testo": format!("Breve{f}.")}], "cosa": [{"testo": "Succede."}], "esito": [{"testo": "Passa."}, {"testo": "Va."}]}))).collect();
    let mut incontri = vec![];
    for f in FASCE.iter().filter(|_| scritti) {
        for notte in [false, true] {
            for (k, ripetibile) in [("unico", false), ("solito", true)] {
                incontri.push(json!({"id": format!("{f}_{k}_{notte}"), "fascia": f, "ripetibile": ripetibile, "nota": format!("{f} {k}."), "terreni": ["pianura"], "notte": notte, "peso": 2, "ingresso": "scena", "rientri": [{"nodo": "via"}]}));
            }
        }
    }
    let d = json!({
        "versione": "v1", "inizio": {"kaelos": "casa"}, "variabili": {},
        "viaggi": {"giornata": 480, "luoghi": {"a": {"nome": "Alfa", "punto": [0, 0], "locanda": true}, "b": {"nome": "Beta", "punto": [100, 0], "locanda": true}},
            "tratte": {"ab": {"da": "a", "a": "b", "varianti": {"via": {"nome": "Via", "minuti": giorni * 480, "ritorno": giorni * 480, "km": 10, "terreno": "pianura", "rischio": rischio, "punti": [[0, 0], [100, 0]]}}}},
            "incontri": incontri, "casuali": casuali,
            "frasi": [{"testo": "Il numero apparso dal fato era {n}."}, {"testo": "I dadi si fermarono sul {n}."}, {"testo": "Uscì il {n}."}, {"testo": "Il fato disse {n}."}, {"testo": "Il più basso: {n}.", "solo": 1}, {"testo": "Il più alto: {n}.", "solo": 100}, {"testo": "Il più basso, {n}.", "solo": 1}, {"testo": "Il più alto, {n}.", "solo": 100}]},
        "nodi": {
            "casa": {"luogo": "piazza", "speciale": {"t": "viaggio", "da": "a", "capitolo": 1, "giorno": 1, "mete": [{"a": "b", "nodo": "arrivo"}]}},
            "scena": {"luogo": "bosco", "blocchi": [{"testo": "Una scena."}], "passaggi": [{"a": "via"}]},
            "via": {"luogo": "bosco", "blocchi": [{"testo": "Non si vede mai."}], "fine": true},
            "arrivo": {"luogo": "banco", "blocchi": [{"testo": "Beta."}], "fine": true}
        }
    });
    Storia::leggi(&d.to_string()).unwrap()
}
fn parte(s: &Storia, seme: i64, livello: &str) -> Partita {
    let mut p = Partita::nuova(s, &Avvio { protagonista: "kaelos", senza_ritorno: false, seme: json!(seme), id: "x", proprio: None }).unwrap().con_difficolta(livello).unwrap();
    p.st.viaggio.razioni = Some(9999);
    fai(&mut p, s, json!({"t": "parti", "verso": "b", "via": "ab:via"}));
    p
}
fn fai(p: &mut Partita, s: &Storia, m: Value) {
    p.mossa(s, &m).unwrap_or_else(|e| panic!("{m}: {e}"));
}
fn salvata(p: &Partita) -> Value {
    serde_json::to_value(p).unwrap()
}
fn ricarica(p: &Partita) -> Partita {
    Partita::leggi(serde_json::from_str(&salvata(p).to_string()).unwrap()).unwrap()
}
fn fase(p: &Partita, s: &Storia) -> String {
    let v = p.vista(s).unwrap();
    v["viaggio"]["fase"].as_str().unwrap_or(if p.st.finita { "finita" } else { "scena" }).into()
}
/// La mossa più semplice in questo momento.
fn avanti(p: &mut Partita, s: &Storia) {
    let m = match fase(p, s).as_str() {
        "campo" => "campo",
        "dado" => "fato",
        "scena" => "continua",
        _ => "riprendi",
    };
    fai(p, s, json!({"t": m}));
}
/// Fino in fondo. Restituisce tutti i numeri usciti, con la loro fascia.
fn fino_in_fondo(p: &mut Partita, s: &Storia) -> Vec<(i32, Fascia, i64)> {
    let mut o = vec![];
    while !p.st.finita {
        if let Some(t) = p.st.viaggio.carta.as_ref().and_then(|c| c.corsa.as_ref()?.tiro.as_ref()) {
            o.push((t.n, t.fascia, p.st.viaggio.giorno));
        }
        avanti(p, s);
    }
    o
}

/* ---------- ore e fasce ---------- */
#[test]
fn le_fasce_tornano_sempre() {
    let neutro = |strada, livello| Momento { strada, livello, notte: false, terreno: "pianura", gruppo: vec![], storia: vec![] };
    assert_eq!(fasce(&neutro(2, "equilibrata")), [29, 25, 25, 19]);
    let mut dadi = regole::Rng { s: 7 };
    for strada in 0..=3 {
        for livello in LIVELLI {
            for notte in [false, true] {
                for terreno in ["pianura", "palude", "montagna", "bosco", "costa", "città"] {
                    for gruppo in [vec![], vec!["guida", "sopravvivenza", "privilegio"], vec!["forzata", "sfinito", "fame"]] {
                        for storia in [vec![], vec![[4.0, 0.1, 0.1, 0.1]], vec![[0.1, 0.1, 0.1, 4.0], [0.1, 1.0, 1.0, 4.0]]] {
                            let q = fasce(&Momento { strada, livello, notte, terreno, gruppo: gruppo.clone(), storia });
                            assert!(q.iter().sum::<i32>() == 98 && q.iter().all(|x| *x >= 5) && q[0] <= 60, "{strada} {livello} {q:?}");
                            // sempre nello stesso ordine: il pericolo in basso, l'aiuto in alto
                            let l: Vec<Fascia> = (1..=100).map(|n| fascia(n, q)).collect();
                            assert!(l.is_sorted() && l[0] == Fascia::Nefasto && l[1] == Fascia::Pericolo && l[98] == Fascia::Aiuto && l[99] == Fascia::Meraviglioso);
                            for (f, n) in [Fascia::Pericolo, Fascia::Ostacolo, Fascia::Stranezza, Fascia::Aiuto].into_iter().zip(q) {
                                assert_eq!(l.iter().filter(|x| **x == f).count() as i32, n);
                            }
                        }
                    }
                }
            }
        }
    }
    println!("fasce su 98 (pericolo, ostacolo, stranezza, aiuto), di giorno in pianura:");
    for (strada, nome) in [(1, "sicura"), (2, "normale"), (3, "pericolosa")] {
        for livello in LIVELLI {
            let q = fasce(&neutro(strada, livello));
            println!("  {nome:10} {livello:11} {q:?}");
            // e i numeri usciti rispettano la tabella
            let mut conto: BTreeMap<Fascia, i32> = BTreeMap::new();
            (0..100_000).for_each(|_| *conto.entry(fascia(dadi.dado(100), q)).or_default() += 1);
            for (f, atteso) in [Fascia::Nefasto, Fascia::Pericolo, Fascia::Ostacolo, Fascia::Stranezza, Fascia::Aiuto, Fascia::Meraviglioso].into_iter().zip([1, q[0], q[1], q[2], q[3], 1]) {
                let su = conto[&f] as f64 / 1000.0;
                assert!((su - atteso as f64).abs() < 0.6, "{f:?}: {su}% invece di {atteso}%");
            }
        }
    }
}
/// Diecimila giorni interi per ogni strada e difficoltà.
fn giorni(rischio: i32) {
    let s = storia(rischio, 26, false);
    for livello in LIVELLI {
        let (mut conto, mut giorni) = ([0i64; 6], 0);
        for seme in 0..400 {
            let mut p = parte(&s, seme * 31 + 5, livello);
            let l = fino_in_fondo(&mut p, &s);
            assert_eq!(l.len(), p.st.viaggio.cronaca.len());
            // l'ultimo giorno si arriva a sera: non è intero
            for g in 1..26 {
                conto[l.iter().filter(|x| x.2 == g).count()] += 1;
                giorni += 1;
            }
        }
        let media = conto.iter().enumerate().map(|(k, n)| k as i64 * n).sum::<i64>() as f64 / giorni as f64;
        let atteso = 8.0 * soglia(rischio, livello, false) + 16.0 * soglia(rischio, livello, true);
        println!("strada {rischio} {livello:11} {giorni} giorni: {} media {media:.2} (senza tetto {atteso:.2})", conto[..5].iter().enumerate().map(|(k, n)| format!("{k}: {:4.1}%", *n as f64 * 100.0 / giorni as f64)).collect::<Vec<_>>().join("  "));
        assert_eq!(conto[massimo(livello) as usize + 1..].iter().sum::<i64>(), 0, "mai più del massimo");
        assert!(media <= atteso * 1.05 && media >= atteso * 0.9, "{livello}: {media} e non {atteso}");
    }
}
#[test]
fn diecimila_giorni_sicura() {
    giorni(1);
}
#[test]
fn diecimila_giorni_normale() {
    giorni(2);
}
#[test]
fn diecimila_giorni_pericolosa() {
    giorni(3);
}
/// Centomila d100 usciti dalle partite, e non da un generatore a parte.
#[test]
fn il_dado_e_onesto() {
    let s = storia(3, 26, false);
    let mut conto = vec![0; 101];
    let mut seme = 0;
    while conto.iter().sum::<i32>() < 100_000 {
        seme += 1;
        // si guardano solo i tiri: si va avanti senza aprire le scene
        let p = parte(&s, seme * 97, "implacabile");
        let mut dadi = |g: i64| {
            for h in 0..24 {
                conto[p.st.dado_del_fato(g, h * 60 + seme % 60 + 1) as usize] += 1;
            }
        };
        (1..=20).for_each(&mut dadi);
    }
    let tot = conto.iter().sum::<i32>() as f64;
    let quota = |n: usize| conto[n] as f64 * 100.0 / tot;
    println!("{tot} tiri: 1 esce {:.2}%, 100 esce {:.2}%, minimo {:.2}%, massimo {:.2}%", quota(1), quota(100), (1..=100).map(quota).fold(9.0, f64::min), (1..=100).map(quota).fold(0.0, f64::max));
    assert!(conto[0] == 0 && (1..=100).all(|n| (0.85..=1.15).contains(&quota(n))));
}
#[test]
fn stesso_seme_stesso_viaggio_e_ricaricare_non_cambia() {
    let s = storia(3, 6, true);
    let mut tiri = 0;
    for seme in 0..40 {
        let (mut p, mut q) = (parte(&s, seme, "tattica"), parte(&s, seme, "tattica"));
        while !p.st.finita {
            assert_eq!(salvata(&p), salvata(&q));
            q = ricarica(&q);
            if fase(&p, &s) == "dado" {
                tiri += 1;
                // il numero è già scritto: chi ricarica prima di guardarlo ritrova lo stesso
                assert_eq!(p.vista(&s).unwrap()["viaggio"]["dado"], q.vista(&s).unwrap()["viaggio"]["dado"]);
                assert!(p.mossa(&s, &json!({"t": "riprendi"})).is_err());
            }
            avanti(&mut p, &s);
            avanti(&mut q, &s);
        }
    }
    assert!(tiri > 100);
}
/// Il tiro di ogni ora è fisso: con un'altra difficoltà cambia solo quanto basta, e quelli dei livelli facili escono anche nei difficili.
#[test]
fn la_difficolta_cambia_solo_la_soglia() {
    let s = storia(2, 4, false);
    let (mut dentro, mut tutti) = (0, 0);
    for seme in 0..150 {
        let quali = |livello| {
            let mut p = parte(&s, seme, livello);
            fino_in_fondo(&mut p, &s);
            p.st.viaggio.cronaca.iter().map(|c| (c.giorno, c.quando.clone())).collect::<BTreeSet<_>>()
        };
        let (facile, difficile) = (quali("racconto"), quali("implacabile"));
        tutti += facile.len();
        dentro += facile.intersection(&difficile).count();
        // cambiarla e rimetterla non fa ritirare niente
        let mut p = parte(&s, seme, "tattica");
        let mut q = parte(&s, seme, "tattica");
        for l in ["implacabile", "racconto", "tattica"] {
            fai(&mut q, &s, json!({"t": "difficolta", "livello": l}));
        }
        assert_eq!(fino_in_fondo(&mut p, &s), fino_in_fondo(&mut q, &s));
    }
    assert!(dentro * 100 >= tutti * 95, "{dentro} su {tutti}");
}
#[test]
fn unici_una_volta_e_la_fascia_non_si_vede() {
    let s = storia(3, 26, true);
    let mut uno_o_cento = 0;
    for seme in 0..60 {
        let mut p = parte(&s, seme, "implacabile");
        let mut numeri = vec![];
        while !p.st.finita {
            let v = p.vista(&s).unwrap();
            if fase(&p, &s) == "dado" {
                // la pagina riceve il numero, il momento e basta
                assert_eq!(v["viaggio"]["dado"].as_object().unwrap().keys().collect::<Vec<_>>(), ["n", "notte", "quando"]);
                numeri.push(v["viaggio"]["dado"]["n"].as_i64().unwrap());
            }
            // nel testo degli eventi di prova c'è il nome della fascia: si guarda tutto il resto
            let mut v = v;
            for k in ["blocchi", "cronaca"] {
                v[k] = Value::Null;
            }
            let detto = format!("{v}{:?}", p.st.eventi);
            assert!(FASCE.iter().all(|f| !detto.contains(f)) && !detto.contains("fascia"), "{detto}");
            avanti(&mut p, &s);
        }
        let c = &p.st.viaggio.cronaca;
        assert_eq!(c.len(), numeri.len());
        for (pagina, n) in c.iter().zip(&numeri) {
            assert!(pagina.frase.contains(&n.to_string()), "{pagina:?}");
            uno_o_cento += [1, 100].contains(n) as i32;
            assert_eq!(pagina.frase.starts_with("Il più"), [1, 100].contains(n));
        }
        for w in c.windows(2) {
            assert_ne!(w[0].frase, w[1].frase, "due righe vicine non dicono la stessa cosa: {w:?}");
        }
        for f in FASCE {
            assert!(c.iter().filter(|p| p.fatto == format!("{f} unico.")).count() <= 2, "uno di giorno e uno di notte, una volta sola");
        }
        assert!(c.iter().any(|p| p.fatto.contains("solito")) && c.iter().any(|p| p.fatto.starts_with("Breve")), "poi tocca ai ripetibili e agli eventi brevi");
    }
    assert!(uno_o_cento > 10, "{uno_o_cento}");
}
#[test]
fn chi_torna_indietro_non_ritira() {
    let s = storia(3, 4, false);
    let mut visti = 0;
    for seme in 0..200 {
        let mut p = parte(&s, seme, "implacabile");
        if fase(&p, &s) != "dado" {
            continue;
        }
        fai(&mut p, &s, json!({"t": "fato"}));
        fai(&mut p, &s, json!({"t": "continua"}));
        let mut q = ricarica(&p);
        fai(&mut p, &s, json!({"t": "riprendi"}));
        fai(&mut q, &s, json!({"t": "rientra"}));
        // finché si cammina, l'ora che porta qualcosa è la stessa in tutte e due le direzioni
        if fase(&p, &s) == "dado" && fase(&q, &s) == "dado" && q.st.viaggio.giorno == p.st.viaggio.giorno {
            assert_eq!(p.vista(&s).unwrap()["viaggio"]["dado"], q.vista(&s).unwrap()["viaggio"]["dado"]);
            visti += 1;
        }
    }
    assert!(visti > 5, "{visti}");
}

/* ---------- mangiare ---------- */
fn stremo(p: &Partita, i: usize) -> i64 {
    p.st.gruppo[i]["ris"]["sfinito"].as_i64().unwrap_or(0)
}
/// Fermi la prima sera, su una strada senza incontri, in `n`.
fn sera(s: &Storia, seme: i64, livello: &str, n: usize, senza_ritorno: bool) -> Partita {
    let mut p = Partita::nuova(s, &Avvio { protagonista: "kaelos", senza_ritorno, seme: json!(seme), id: "x", proprio: None }).unwrap().con_difficolta(livello).unwrap();
    for id in ["sera", "pizzik", "fenwald"].iter().take(n - 1) {
        p.st.gruppo.push(storia::schede::recluta(regole::schede::personaggio(id).unwrap().as_object().unwrap().clone()));
    }
    p.st.viaggio.razioni = None;
    fai(&mut p, s, json!({"t": "parti", "verso": "b", "via": "ab:via"}));
    assert_eq!(fase(&p, s), "campo");
    // chi ha trovato da mangiare per strada confonde i conti
    togli_trovato(&mut p);
    p
}
fn togli_trovato(p: &mut Partita) {
    if let Some(c) = p.st.viaggio.carta.as_mut().and_then(|c| c.corsa.as_mut()?.campo.as_mut()) {
        (c.trovato, c.chi) = (0, None);
    }
}
#[test]
fn una_razione_a_testa() {
    let s = storia(0, 9, false);
    let mut p = sera(&s, 3, "equilibrata", 3, false);
    assert_eq!(p.vista(&s).unwrap()["razioni"], 9);
    p.st.bacche = 2;
    fai(&mut p, &s, json!({"t": "campo"}));
    assert_eq!((p.st.viaggio.razioni, p.st.bacche), (Some(8), 0), "prima le bacche, che domani non valgono più");
    togli_trovato(&mut p);
    fai(&mut p, &s, json!({"t": "campo", "mangia": "meta"}));
    assert_eq!((p.st.viaggio.razioni, p.st.viaggio.fame.len()), (Some(6), 3), "metà a testa, per eccesso");
    assert!((0..3).all(|i| stremo(&p, i) == 0), "mezzo pasto saltato si regge");
    togli_trovato(&mut p);
    fai(&mut p, &s, json!({"t": "campo", "mangia": ["sera"]}));
    assert_eq!(p.st.viaggio.razioni, Some(5));
    assert_eq!(serde_json::to_value(&p.st.viaggio.fame).unwrap(), json!({"kaelos": 3, "pizzik": 3}));
    p.st.viaggio.razioni = Some(1);
    togli_trovato(&mut p);
    for m in [json!("tutti"), json!("meta"), json!(["sera", "kaelos"])] {
        assert!(p.mossa(&s, &json!({"t": "campo", "mangia": m})).is_err(), "non basta per {m}");
    }
    // i compagni morti non mangiano
    p.st.gruppo.truncate(1);
    fai(&mut p, &s, json!({"t": "campo"}));
    assert_eq!(p.st.viaggio.razioni, Some(0));
}
#[test]
fn chi_digiuna_rischia() {
    let s = storia(0, 9, false);
    for (livello, cd) in [("racconto", [5, 10, 15]), ("equilibrata", [10, 15, 20]), ("implacabile", [10, 15, 20])] {
        let mut persi = [0; 3];
        for seme in 0..200 {
            let mut p = sera(&s, seme, livello, 1, false);
            p.st.viaggio.razioni = Some(0);
            for (g, cd) in cd.iter().enumerate() {
                let v = p.vista(&s).unwrap()["viaggio"]["campo"]["persone"][0].clone();
                assert_eq!(v["digiuno"]["cd"], *cd, "{livello}: 10, poi 5 in più per ogni giorno di fila");
                assert!((0..=100).contains(&v["digiuno"]["riesce"].as_i64().unwrap()));
                let prima = stremo(&p, 0);
                fai(&mut p, &s, json!({"t": "campo", "mangia": []}));
                togli_trovato(&mut p);
                assert!((prima..=prima + 1).contains(&stremo(&p, 0)), "a digiuno il sonno non toglie niente");
                persi[g] += stremo(&p, 0) - prima;
            }
            // mangiato e dormito: uno in meno
            let prima = stremo(&p, 0);
            p.st.viaggio.razioni = Some(1);
            fai(&mut p, &s, json!({"t": "campo"}));
            assert_eq!((stremo(&p, 0), p.st.viaggio.fame.len()), ((prima - 1).max(0), 0));
        }
        println!("{livello}: a digiuno perdono un livello {persi:?} su 200, il primo, il secondo e il terzo giorno");
        assert!(persi[0] < persi[1] && (persi[1] < persi[2] || livello == "racconto"), "{persi:?}");
    }
}
#[test]
fn si_compra_in_paese() {
    let s = storia(0, 2, false);
    let mut p = Partita::nuova(&s, &Avvio { protagonista: "kaelos", senza_ritorno: false, seme: json!(1), id: "x", proprio: None }).unwrap();
    p.st.monete = 5;
    let v = p.vista(&s).unwrap()["viaggio"].clone();
    assert_eq!((&v["cibo"], &v["mete"][0]["strade"][0]["servono"]), (&json!({"razioni": 3, "bacche": 0, "persone": 1, "prezzo": [1, 2, 3, 4, 5]}), &json!(1)));
    fai(&mut p, &s, json!({"t": "razioni", "n": 4}));
    assert_eq!((p.st.monete, p.st.viaggio.razioni), (1, Some(7)));
    for n in [0, -1, 2, 100] {
        assert!(p.mossa(&s, &json!({"t": "razioni", "n": n})).is_err(), "{n}");
    }
    p.st.gruppo[0]["background"] = json!({"id": "gente_banco", "privilegio": "gente_banco"});
    assert_eq!(p.vista(&s).unwrap()["viaggio"]["cibo"]["prezzo"], json!([1, 2, 3, 3, 4]), "un prezzo fra noi");
}
#[test]
fn si_trova_da_mangiare() {
    let s = storia(0, 3, false);
    let trovato = |sag: i32, comp: Value, forzata: bool| {
        let (mut volte, mut quanto) = (0, 0);
        for seme in 0..300 {
            let mut p = Partita::nuova(&s, &Avvio { protagonista: "kaelos", senza_ritorno: false, seme: json!(seme), id: "x", proprio: None }).unwrap();
            for id in ["sera", "pizzik"] {
                p.st.gruppo.push(storia::schede::recluta(regole::schede::personaggio(id).unwrap().as_object().unwrap().clone()));
            }
            p.st.gruppo[0]["car"]["sag"] = json!(sag);
            p.st.gruppo[0]["comp"] = comp.clone();
            fai(&mut p, &s, json!({"t": "parti", "verso": "b", "via": "ab:via", "forzata": forzata}));
            let v = p.vista(&s).unwrap()["viaggio"]["campo"]["trovato"].clone();
            if let Some(n) = v["n"].as_i64() {
                assert!((1..=3).contains(&n), "al massimo la cena di tutti");
                (volte, quanto) = (volte + 1, quanto + n);
            }
        }
        (volte, quanto)
    };
    let (bravo, capace, di_corsa) = (trovato(16, json!(["sopravvivenza"]), false), trovato(10, json!([]), false), trovato(16, json!(["sopravvivenza"]), true));
    println!("cibo trovato su 300 sere, in pianura: chi sa farlo {bravo:?}, chi non sa {capace:?}, a marcia forzata {di_corsa:?}");
    assert!(bravo.0 > capace.0 + 40 && di_corsa.0 == 0);
}

/* ---------- dormire ---------- */
#[test]
fn chi_non_dorme_si_sfinisce() {
    let s = storia(0, 12, false);
    for (livello, notti) in [("equilibrata", [1, 3, 5]), ("racconto", [1, 2, 3])] {
        let mut p = sera(&s, 1, livello, 2, false);
        let max = p.st.gruppo[0]["pfMax"].clone();
        p.st.gruppo[0]["pf"] = json!(3);
        for (k, n) in notti.into_iter().enumerate() {
            let prima = (p.st.viaggio.giorno, p.st.viaggio.carta.as_ref().unwrap().corsa.as_ref().unwrap().fatti);
            fai(&mut p, &s, json!({"t": "campo", "dormi": false}));
            assert_eq!((stremo(&p, 0), stremo(&p, 1)), (n, n), "{livello}, notte {}", k + 1);
            let ora = (p.st.viaggio.giorno, p.st.viaggio.carta.as_ref().unwrap().corsa.as_ref().unwrap().fatti);
            assert_eq!((ora.0 - prima.0, ora.1 - prima.1), (1, 960), "otto ore di notte e otto di giorno");
            assert_eq!(p.st.gruppo[0]["pf"], json!(3), "senza dormire non si guarisce");
        }
        // una notte vera ne toglie uno solo, e il conto delle notti riparte
        fai(&mut p, &s, json!({"t": "campo"}));
        assert_eq!((stremo(&p, 0), p.st.viaggio.veglie), (notti[2] - 1, 0));
        assert!(p.st.gruppo[0]["pf"].as_i64() > Some(3) && p.st.gruppo[0]["pf"].as_i64() <= max.as_i64());
    }
}
#[test]
fn chi_non_ha_bisogno_di_dormire() {
    let s = storia(0, 9, false);
    let mut p = sera(&s, 1, "equilibrata", 4, false);
    p.st.gruppo[3].insert("chiavi".into(), json!({"razza": "elfo"}));
    assert_eq!(p.vista(&s).unwrap()["viaggio"]["campo"]["persone"][3]["veglia"], 0);
    fai(&mut p, &s, json!({"t": "campo", "dormi": false}));
    assert_eq!((0..4).map(|i| stremo(&p, i)).collect::<Vec<_>>(), [1, 1, 1, 0]);
}
#[test]
fn due_sveglie_rovinano_la_notte() {
    let s = storia(0, 9, false);
    for (svegli, tipo) in [(0, "lungo"), (1, "lungo"), (2, "breve"), (3, "breve")] {
        let mut p = sera(&s, 1, "equilibrata", 1, false);
        p.st.gruppo[0]["ris"]["sfinito"] = json!(1);
        p.st.viaggio.svegli = svegli;
        fai(&mut p, &s, json!({"t": "campo"}));
        assert!(p.st.eventi.iter().any(|e| e["t"] == "riposo" && e["tipo"] == tipo), "{svegli}");
        assert_eq!((stremo(&p, 0), p.st.viaggio.svegli), (if svegli < 2 { 0 } else { 1 }, 0), "non riposa, ma non sfinisce");
    }
}
#[test]
fn nessuno_muore_senza_un_avviso() {
    let s = storia(0, 9, false);
    for senza_ritorno in [false, true] {
        for chi in [0, 1] {
            let mut p = sera(&s, 1, "equilibrata", 2, senza_ritorno);
            p.st.gruppo[chi]["ris"]["sfinito"] = json!(5);
            let prima = salvata(&p);
            let detto = p.mossa(&s, &json!({"t": "campo", "dormi": false})).unwrap_err();
            assert!(detto.contains(if senza_ritorno { "morire" } else { "crollare" }), "{detto}");
            assert_eq!(salvata(&p), prima);
            fai(&mut p, &s, json!({"t": "campo", "dormi": false, "sicuro": true}));
            match (senza_ritorno, chi) {
                (true, 0) => assert!(p.st.morte && p.st.finita && p.vista(&s).unwrap()["morte"] == true),
                (true, _) => assert_eq!((p.st.gruppo.len(), &p.st.variabili["caduto.sera"], p.st.finita), (1, &json!(1), false)),
                _ => assert_eq!((stremo(&p, chi), &p.st.gruppo[chi]["pf"], p.st.gruppo.len()), (5, &json!(1), 2)),
            }
        }
    }
    // la marcia forzata non arriva mai in fondo da sola, e nel Racconto ci si ferma al terzo livello
    for (livello, fino) in [("equilibrata", 5), ("racconto", 3)] {
        for seme in 0..40 {
            let mut p = Partita::nuova(&s, &Avvio { protagonista: "kaelos", senza_ritorno: true, seme: json!(seme), id: "x", proprio: None }).unwrap().con_difficolta(livello).unwrap();
            p.st.gruppo[0]["ris"]["sfinito"] = json!(3);
            p.st.gruppo[0]["car"]["cos"] = json!(3);
            fai(&mut p, &s, json!({"t": "parti", "verso": "b", "via": "ab:via", "forzata": true}));
            assert!((3..=fino).contains(&stremo(&p, 0)) && !p.st.finita);
        }
    }
}

/* ---------- gli effetti dello sfinimento ---------- */
#[test]
fn lo_sfinimento_pesa_davvero() {
    use regole::{Battaglia, Definizione, Opzioni, Rng};
    let def = Definizione::leggi(&regole::catalogo::mappe()["fontana"]).unwrap();
    let base = regole::schede::personaggio("sera").unwrap();
    let max = base["pfMax"].as_i64().unwrap() as i32;
    let vel = base["vel"].as_i64().unwrap() as i32;
    for (n, pf, passi) in [(0, max, vel), (1, max, vel), (2, max, vel / 2), (3, max, vel / 2), (4, max / 2, vel / 2), (5, max / 2, 0)] {
        let mut p = storia::schede::recluta(base.as_object().unwrap().clone());
        p["ris"]["sfinito"] = json!(n);
        assert_eq!(Scheda::leggi(p.clone()).unwrap().pf_max, pf, "{n}");
        let b = Battaglia::nuova(&def, &[Value::Object(p)], Rng { s: 1 }, &Opzioni { pozioni: 0, auto: None }).unwrap();
        let u = b.unita.iter().position(|u| &*u.id == "sera").unwrap();
        assert_eq!(b.velocita(u), passi, "{n}");
        let nemico = b.unita.iter().position(|u| u.lato == regole::Lato::N).unwrap();
        let v = b.vantaggio(u, nemico, false, false).d;
        assert_eq!(format!("{v:?}").contains("allo stremo"), n >= 3, "{n}: {v:?}");
    }
}
