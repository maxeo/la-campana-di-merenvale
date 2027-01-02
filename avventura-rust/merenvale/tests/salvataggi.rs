//! I salvataggi devono continuare quando cambia la storia: quelli fatti con la 0.1.0, quelli su un nodo tolto o rinominato,
//! le scelte già fatte quando se ne aggiungono altre. Si gioca sulla storia vera, ritoccata in memoria.
use merenvale::archivio::Archivio;
use merenvale::gioco::Gioco;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use storia::Storia;

/// Salvato dalla 0.1.0 nello scontro della fontana, con alcune scelte già fatte al mercato.
const VECCHIO: &str = include_str!("salvataggio-0.1.0.auto");

fn avventura() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../avventura")
}
fn vera() -> Value {
    serde_json::from_str(&std::fs::read_to_string(avventura().join("capitolo1.json")).unwrap()).unwrap()
}
/// Una cartella dei salvataggi con dentro quello vecchio.
fn cartella() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(d.path().join("partite/s1")).unwrap();
    std::fs::write(d.path().join("partite/s1/auto.a"), VECCHIO).unwrap();
    d
}
/// Il gioco con una storia ritoccata, come se fosse arrivata dal pacchetto.
fn gioco(salvataggi: &Path, ritocco: impl FnOnce(&mut Value)) -> Gioco {
    let mut s = vera();
    ritocco(&mut s);
    let s = Storia::leggi(&s.to_string()).unwrap();
    Gioco::nuovo(avventura(), Archivio::apri(salvataggi.into()).unwrap()).con_storia(Arc::new(s))
}
fn chiedi(g: &Gioco, op: &str, mut d: Value) -> Value {
    d["partita"] = json!("s1");
    d["dispositivo"] = json!("pc");
    g.esegui(op, &d, &|_| Map::new()).unwrap_or_else(|e| panic!("{op}: {}", e.testo))
}
/// Lo stato scritto nell'ultimo salvataggio automatico.
fn scritto(salvataggi: &Path) -> Value {
    ["a", "b"].iter().filter_map(|x| {
        let t = std::fs::read_to_string(salvataggi.join(format!("partite/s1/auto.{x}"))).ok()?;
        serde_json::from_str::<Value>(t.split_once('\n')?.1).ok()
    }).max_by_key(|v| v["n"].as_u64()).unwrap()["stato"].clone()
}
fn copie(salvataggi: &Path) -> usize {
    std::fs::read_dir(salvataggi.join("partite/s1/prima")).map_or(0, |d| d.count())
}
fn salva(g: &Gioco, r: &Value) {
    chiedi(g, "salva", json!({"versione": r["versione"], "posto": "auto"}));
}

#[test]
fn si_apre_quello_della_0_1_0_e_resta_la_copia_di_prima() {
    let d = cartella();
    let g = gioco(d.path(), |_| ());
    let r = chiedi(&g, "carica", json!({"posto": "auto"}));
    assert!(r["avviso"].as_str().unwrap().contains("La storia è stata aggiornata"), "{r}");
    assert!(r["stato"]["battaglia"].is_object(), "lo scontro continua: {}", r["avviso"]);
    assert_eq!(copie(d.path()), 1);
    salva(&g, &r);
    let s = scritto(d.path());
    assert_eq!(s["usate"]["mercato"], json!([7, 3, 10]), "senza i testi restano le posizioni");
    assert_eq!(s["nomi_scelte"]["mercato"].as_array().unwrap().len(), 3);
}

#[test]
fn una_scelta_aggiunta_non_sposta_quelle_gia_fatte() {
    let d = cartella();
    let g = gioco(d.path(), |_| ());
    let r = chiedi(&g, "carica", json!({"posto": "auto"}));
    salva(&g, &r);
    drop(g);
    let g = gioco(d.path(), |s| {
        s["versione"] = json!("nuova");
        s["nodi"]["mercato"]["opzioni"].as_array_mut().unwrap().insert(0, json!({"peso": "colore", "testo": "Guardo il cielo.", "a": "mercato"}));
    });
    let r = chiedi(&g, "carica", json!({"posto": "auto"}));
    salva(&g, &r);
    assert_eq!(scritto(d.path())["usate"]["mercato"], json!([8, 4, 11]));
}

#[test]
fn un_nodo_rinominato_si_ritrova() {
    let d = cartella();
    let g = gioco(d.path(), |s| {
        let n = s["nodi"].as_object_mut().unwrap().remove("fontana").unwrap();
        s["nodi"]["fontana_grande"] = n;
        s["rinominati"] = json!({"fontana": "fontana_grande"});
    });
    let r = chiedi(&g, "carica", json!({"posto": "auto"}));
    assert!(!r["avviso"].as_str().unwrap().contains("non esiste più"), "{}", r["avviso"]);
    assert!(r["stato"]["battaglia"].is_object());
    salva(&g, &r);
    assert_eq!(scritto(d.path())["nodo"], "fontana_grande");
}

#[test]
fn su_un_nodo_tolto_si_riparte_dall_ultimo_che_c_e() {
    let d = cartella();
    let prima = serde_json::from_str::<Value>(VECCHIO.split_once('\n').unwrap().1).unwrap()["stato"]["percorso"].clone();
    let g = gioco(d.path(), |s| {
        s["versione"] = json!("senza");
        s["nodi"].as_object_mut().unwrap().remove("fontana").unwrap();
    });
    let r = chiedi(&g, "carica", json!({"posto": "auto"}));
    assert!(r["avviso"].as_str().unwrap().contains("non esiste più"), "{r}");
    salva(&g, &r);
    let s = scritto(d.path());
    assert!(prima.as_array().unwrap().contains(&s["nodo"]) && s["nodo"] != "fontana", "{} {prima}", s["nodo"]);
    assert_eq!(copie(d.path()), 1);
}
