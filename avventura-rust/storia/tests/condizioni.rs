//! Condizioni del primo capitolo che dipendono da chi c'è e da che cosa si è fatto: chi chiede sulle scale, la fornaia e Kaelos, la ricevuta.
//! Si parte da un nodo vero con lo stato che serve e si sceglie un'opzione vera (variabile CAPITOLO, altrimenti quello della pagina).
use serde_json::{json, Value};
use storia::{Avvio, Partita, Storia};

fn capitolo() -> Storia {
    let f = std::env::var("CAPITOLO").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../avventura/capitolo1.json").into());
    Storia::leggi(&std::fs::read_to_string(f).unwrap()).unwrap()
}
fn nuova(s: &Storia, chi: &str) -> Value {
    let p = Partita::nuova(s, &Avvio { protagonista: chi, senza_ritorno: false, seme: json!(1), id: "x", proprio: None }).unwrap();
    serde_json::to_value(&p).unwrap()
}
/// Il protagonista e solo i compagni nominati, al nodo voluto.
fn al_nodo(s: &Storia, chi: &str, compagni: &[&str], nodo: &str, variabili: Value) -> Value {
    let mut v = nuova(s, chi);
    let mut gruppo: Vec<Value> = v["gruppo"].as_array().unwrap().iter().filter(|p| p["id"] == chi).cloned().collect();
    for c in compagni {
        gruppo.push(regole::schede::personaggio(c).unwrap());
    }
    v["gruppo"] = json!(gruppo);
    v["temporanei"] = json!([]);
    v["nodo"] = json!(nodo);
    for (k, x) in variabili.as_object().unwrap() {
        v["variabili"][k] = x.clone();
    }
    v
}
fn opzioni(s: &Storia, p: &Partita) -> Vec<Value> {
    p.vista(s).unwrap()["opzioni"].as_array().cloned().unwrap_or_default()
}
fn scegli(s: &Storia, v: Value, testo: &str) -> Partita {
    let mut p = Partita::leggi(v).unwrap();
    let o = opzioni(s, &p).into_iter().find(|o| o["testo"].as_str().unwrap().contains(testo)).unwrap_or_else(|| panic!("manca «{testo}» in {:?}", p.st.nodo));
    p.mossa(s, &json!({"t": "scegli", "i": o["i"]})).unwrap();
    // prima la risposta all'opzione, poi il nodo nuovo
    while p.vista(s).unwrap()["continua"] == true {
        p.mossa(s, &json!({"t": "continua"})).unwrap();
    }
    p
}
fn letto(s: &Storia, p: &Partita) -> String {
    p.vista(s).unwrap().to_string()
}

#[test]
fn sulle_scale_chiede_chi_ce() {
    let s = capitolo();
    for (chi, compagno) in [("sera", "kaelos"), ("fenwald", "renzo"), ("fenwald", "kaelos"), ("fenwald", "pizzik"), ("pizzik", "sera")] {
        let p = scegli(&s, al_nodo(&s, chi, &[compagno], "corridoio", json!({})), "Apro la porta.");
        assert_eq!(p.st.nodo.as_deref(), Some("scala"));
        assert_eq!(p.st.variabili["chiede"], json!(compagno), "{chi} con {compagno}");
    }
}

#[test]
fn la_fornaia_parla_solo_se_ferita() {
    let s = capitolo();
    for (sorte, bimbo, righello) in [("ferita", "salvo", true), ("salva", "salvo", false), ("morta", "salvo", false), ("ferita", "morto", false)] {
        let v = al_nodo(&s, "sera", &["kaelos"], "prima_di_tea", json!({"sorte.fornaia": sorte, "bimbo.fornaia": bimbo}));
        let t = letto(&s, &scegli(&s, v, "Mi dia le brocche."));
        assert!(t.contains("Kaelos riscrive la colonna"), "{sorte} {bimbo}: {t}");
        assert_eq!(t.contains("presta il righello"), righello, "{sorte} {bimbo}");
    }
}

#[test]
fn ammonito_non_ripone_il_foglio_a_meta() {
    let s = capitolo();
    for (fede, passo, si) in [("ammonito", 1, false), ("ammonito", 0, false), ("disgrazia", 1, true), ("disgrazia", 2, true)] {
        let mut v = al_nodo(&s, "sera", &[], "ira_riparo", json!({"ira_passo": passo, "ira_fatto": "vetro"}));
        v["fede"] = json!({"stato": fede});
        let p = Partita::leggi(v).unwrap();
        let c_e = opzioni(&s, &p).iter().any(|o| o["testo"].as_str().unwrap().contains("Ripongo il foglio"));
        assert_eq!(c_e, si, "{fede}, passo {passo}");
    }
}

fn ripara(s: &Storia, fatto: &str, monete: i64, altro: Value) -> Partita {
    let mut v = al_nodo(s, "sera", &[], "ira_appello", altro);
    v["variabili"]["ira_fatto"] = json!(fatto);
    v["variabili"]["ira_passo"] = json!(0);
    v["fede"] = json!({"stato": "ammonito"});
    v["monete"] = json!(monete);
    let p = scegli(s, v, "Restituisco subito quanto devo");
    assert_eq!(p.st.nodo.as_deref(), Some("ira_riparo"));
    p
}

#[test]
fn senza_monete_lo_si_dice() {
    let s = capitolo();
    for fatto in ["anticipo", "rammendo", "nina"] {
        for tessa in ["salva", "morta"] {
            for (monete, senza, restano) in [(0, true, 0), (1, false, 0), (3, false, 2)] {
                let p = ripara(&s, fatto, monete, json!({"sorte.tessa": tessa}));
                assert_eq!(letto(&s, &p).contains("non ho nemmeno una moneta"), senza, "{fatto} {tessa} con {monete}");
                assert_eq!(p.st.monete, restano, "{fatto} con {monete}");
            }
        }
    }
}

#[test]
fn bronzi_ricomprati_o_ancora_al_banco() {
    let s = capitolo();
    for (chi, ricomprati) in [("io", true), ("vendute", false)] {
        let p = ripara(&s, "bronzi", 50, json!({"moneta_chi": chi}));
        let t = letto(&s, &p);
        assert_eq!(t.contains("Ho ricomprato le due monete di bronzo"), ricomprati, "{chi}: {t}");
        assert_eq!(t.contains("Il banco pretende trenta monete"), !ricomprati, "{chi}");
        assert_eq!(p.st.variabili["moneta_chi"], json!("morti"));
        assert_eq!(p.st.monete, if ricomprati { 50 } else { 20 });
    }
}
