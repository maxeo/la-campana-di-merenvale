//! Una storia scaricata si usa solo se il motore la conosce tutta.
use serde_json::{json, Value};
use storia::controllo::controlla;

fn vera() -> Value {
    serde_json::from_str(include_str!("../../../avventura/capitolo1.json")).unwrap()
}
fn rifiutata(ritocco: impl FnOnce(&mut Value), detto: &str) {
    let mut s = vera();
    ritocco(&mut s);
    let e = controlla(&s.to_string()).err().unwrap_or_else(|| panic!("accettata, doveva dire «{detto}»"));
    assert!(e.contains(detto), "{e}");
}

#[test]
fn quella_vera_passa() {
    controlla(&vera().to_string()).unwrap();
}

#[test]
fn cio_che_il_motore_non_conosce_si_rifiuta() {
    rifiutata(|s| s["meteo"] = json!({}), "«meteo»");
    rifiutata(|s| s["nodi"]["mercato"]["musica"] = json!("festa"), "«musica»");
    rifiutata(|s| s["nodi"]["mercato"]["effetti"] = json!([{"t": "teletrasporto"}]), "«teletrasporto»");
    rifiutata(|s| s["mappe"]["fontana"]["nebbia"] = json!(true), "«nebbia»");
    rifiutata(|s| s["mappe"]["fontana"]["nemici"][0]["tipo"] = json!("drago"), "«drago»");
    rifiutata(|s| s["creature"]["annegato"]["ia"] = json!("stratega"), "«stratega»");
    rifiutata(|s| s["creature"]["annegato"]["volo"] = json!(9), "«volo»");
}

#[test]
fn una_mappa_sbagliata_si_rifiuta() {
    rifiutata(|s| s["mappe"]["fontana"]["celle"][0] = json!("###"), "celle");
    rifiutata(|s| s["mappe"]["fontana"]["nemici"][0]["x"] = json!(999), "fuori");
}
