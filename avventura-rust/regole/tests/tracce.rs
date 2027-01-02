//! Le partite di prove/tracce.mjs (mappa, gruppo, seme, evocazioni, rientri) rigiocate con le regole di adesso.
//! Fino alla terza fase si confrontava ogni passo con regole.js; ora le regole seguono la SRD e i due non vanno più di pari passo:
//! qui si controlla ciò che deve restare vero in ogni partita. Le regole, una per una, sono in `correzioni.rs`, `azioni.rs` e `incantesimi.rs`.
use regole::{dadi::Rng, schede, Azione, Battaglia, Definizione, Fase, Lato, Opzioni};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Lo stato senza gli eventi dell'ultima mossa: è ciò che resta in un salvataggio.
fn stato(b: &Battaglia) -> String {
    let mut v = serde_json::to_value(b).unwrap();
    v.as_object_mut().unwrap().remove("ev");
    v.to_string()
}
fn sano(b: &Battaglia, dove: &str) {
    assert_eq!(b.id_doppi(), 0, "{dove}: id ripetuti");
    let mut caselle = HashSet::new();
    for u in &b.unita {
        assert!((0..=u.scheda.pf_max.max(1)).contains(&u.pf), "{dove}: {} ha {} punti ferita", u.id, u.pf);
        assert!(u.az.as_ref().is_none_or(|a| a.mov >= 0 && a.azione >= 0 && a.bonus >= 0), "{dove}: {} ha speso troppo: {:?}", u.id, u.az);
        if u.occupa() && b.fase == Fase::Battaglia && u.lato != Lato::C {
            assert!(caselle.insert((u.pos.x, u.pos.y)), "{dove}: due sulla casella di {}", u.id);
        }
        if u.occupa() {
            assert!(!b.forma.blocca(u.pos), "{dove}: {} sta in un muro", u.id);
        }
    }
}
/// Un passo: la mossa della traccia se si può, altrimenti quella che sceglierebbe chi gioca da solo.
fn passo(b: &mut Battaglia, p: &Value, dove: &str) {
    b.ev.clear();
    match p["k"].as_str().unwrap() {
        "a" => {
            let az = Azione::leggi(&p["az"]).unwrap();
            let Some(motivo) = b.rifiuto(&az) else { return b.agisci(&az).unwrap_or_else(|e| panic!("{dove}: sembrava andar bene {az:?}, ma {e}")) };
            let prima = stato(b);
            assert_eq!(b.agisci(&az).unwrap_err(), motivo, "{dove}");
            assert_eq!(stato(b), prima, "{dove}: un rifiuto ha cambiato lo stato");
        }
        "b" if b.automatico_gruppo() => return,
        "e" => {
            b.evoca(p["o"].as_object().unwrap()).unwrap();
            return;
        }
        _ => {}
    }
    if b.fase == Fase::Battaglia && b.esito.is_none() {
        let az = b.decidi();
        b.agisci(&az).unwrap_or_else(|e| panic!("{dove}: ha scelto da solo {az:?}, ma {e}"));
    }
}
/// Come `squadra` in prove/comune.mjs.
fn squadra(l: &Value) -> Vec<Value> {
    let nomi: Vec<&str> = l.as_array().unwrap().iter().map(|n| n.as_str().unwrap()).collect();
    let base = |n: &str| n.trim_end_matches(['5', '*']).to_string();
    let mut v = vec![];
    for (i, n) in nomi.iter().enumerate() {
        let id = base(n);
        let mut p = schede::personaggio(&id).unwrap();
        if n.contains('5') {
            p = schede::livello5(&p).unwrap();
        }
        if n.ends_with('*') {
            // l'ordine degli incantesimi conta per chi sceglie da solo: è quello di schede.js
            p["magie"] = json!(["raggio_gelo", "fiamma_sacra", "dardo_incantato", "onda_tonante", "sonno", "armatura_magica", "cura_ferite", "parola_guaritrice", "dardo_tracciante", "palla_fuoco"]);
            p["slot"] = json!({"1": 1, "3": 1, "4": 2});
        }
        if nomi[..i].iter().any(|q| base(q) == id) {
            p["nome"] = json!(format!("{} {i}", p["nome"].as_str().unwrap()));
            p["id"] = json!(format!("{id}{i}"));
        }
        v.push(p);
    }
    v
}
fn definizione(m: &Value) -> Definizione {
    Definizione::leggi(m.as_str().map_or(m, |id| &regole::catalogo::mappe()[id])).unwrap()
}
fn ripeti(file: &Path) -> (usize, usize) {
    let nome = file.file_stem().unwrap().to_string_lossy().to_string();
    let testo = std::fs::read_to_string(file).unwrap();
    let (mut partite, mut passi) = (0, 0);
    for (riga, t) in testo.lines().enumerate() {
        let t: Value = serde_json::from_str(t).unwrap();
        let tutti = |_: &str| Some(true);
        let opz = Opzioni { pozioni: t["pozioni"].as_i64().unwrap() as i32, auto: if t["tutti"] == true { Some(&tutti) } else { None } };
        let rng = Rng { s: t["seme"].as_i64().unwrap() };
        let mut b = Battaglia::nuova(&definizione(&t["mappa"]), &squadra(&t["gruppo"]), rng, &opz).unwrap();
        for (i, p) in t["passi"].as_array().unwrap().iter().enumerate() {
            let dove = format!("{nome} {riga} {i}");
            if p["k"] == "r" {
                let opz = Opzioni { pozioni: p["pozioni"].as_i64().unwrap() as i32, auto: None };
                b = Battaglia::rientra(b, &definizione(&p["mappa"]), &squadra(&p["gruppo"]), Rng { s: p["seme"].as_i64().unwrap() }, &opz).unwrap();
            } else if passi % 13 == 0 {
                // salva e ricarica: il seguito deve restare identico
                let mut copia = Battaglia::leggi(serde_json::from_str(&serde_json::to_string(&b).unwrap()).unwrap()).unwrap();
                assert_eq!(stato(&copia), stato(&b), "{dove}: riletta, è diversa");
                passo(&mut b, p, &dove);
                passo(&mut copia, p, &dove);
                assert_eq!(stato(&copia), stato(&b), "{dove}: dopo il salvataggio va in un altro modo");
                assert_eq!(json!(copia.ev), json!(b.ev), "{dove}: dopo il salvataggio racconta altro");
            } else {
                passo(&mut b, p, &dove);
            }
            sano(&b, &dove);
            passi += 1;
        }
        partite += 1;
    }
    (partite, passi)
}
fn parte(p: &str, attese: usize) {
    let cartella = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tracce");
    let file: Vec<PathBuf> = std::fs::read_dir(&cartella)
        .expect("mancano le tracce: node prove/tracce.mjs")
        .map(|f| f.unwrap().path())
        .filter(|f| f.file_name().unwrap().to_string_lossy().starts_with(&format!("{p}-")))
        .collect();
    let (mut partite, mut passi) = (0, 0);
    for gruppo in file.chunks(4) {
        let fili: Vec<_> = gruppo.iter().cloned().map(|f| std::thread::spawn(move || ripeti(&f))).collect();
        for f in fili {
            let (a, b) = f.join().unwrap();
            (partite, passi) = (partite + a, passi + b);
        }
    }
    println!("{p}: {partite} partite, {passi} passi giusti");
    assert_eq!(partite, attese, "partite nelle tracce");
}
#[test]
fn fontane() {
    parte("fontane", 200);
}
#[test]
fn cisterne() {
    parte("cisterne", 200);
}
#[test]
fn magie() {
    parte("magie", 72);
}
#[test]
fn evocazioni() {
    parte("evocazioni", 60);
}
#[test]
fn rientri() {
    parte("rientri", 40);
}
#[test]
fn folla() {
    parte("folla", 4);
}
#[test]
fn livello_cinque() {
    let attesi: Value = serde_json::from_str(include_str!("../dati/livello5.json")).unwrap();
    for (id, atteso) in attesi.as_object().unwrap() {
        assert_eq!(&schede::livello5(&schede::personaggio(id).unwrap()).unwrap(), atteso);
    }
}
