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

// --- capitolo 2

/// Il testo della scena con lo stato che serve: variabili, nodi già visti e oggetti.
fn scena(s: &Storia, nodo: &str, variabili: Value, visti: &[&str], oggetti: &[&str]) -> Value {
    let mut v = al_nodo(s, "sera", &[], nodo, variabili);
    // «visto» non conta il nodo dove si è adesso, che sta in fondo al percorso
    v["percorso"] = json!([visti, &[nodo]].concat());
    v["oggetti"] = json!(oggetti);
    v
}
fn testo(s: &Storia, v: Value) -> String {
    letto(s, &Partita::leggi(v).unwrap())
}

#[test]
fn chi_scende_dalla_fune_non_ricade_nella_rete() {
    let s = capitolo();
    for volo in [true, false] {
        let t = testo(&s, scena(&s, "sp_presa", json!({"al_molo": "tessa"}), if volo { &["sp_volo"] } else { &[] }, &[]));
        assert_eq!(t.contains("scende lungo la fune"), volo, "{t}");
        assert_eq!(t.contains("Qualcuno lo prende"), !volo);
    }
}

#[test]
fn la_ruota_del_guado_non_dipende_dagli_altri_ritardi() {
    let s = capitolo();
    for persa in [0, 1] {
        let v = json!({"sp_viaggio": "guado", "sp_perso": 1, "sp_ruota_persa": persa});
        let guado = testo(&s, scena(&s, "sp_guado", v.clone(), &[], &[]));
        assert_eq!(guado.contains("pesciolino d’argento"), persa == 1, "{guado}");
        assert_eq!(guado.contains("smonta la ruota"), persa == 0);
        let molo = testo(&s, scena(&s, "sp_ghiaccio", v, &[], &[]));
        assert_eq!(molo.contains("procuro una ruota"), persa == 1, "{molo}");
        assert_eq!(molo.contains("vado a vedere che cosa serve"), persa == 0);
    }
    // la ruota si perde solo cadendo in acqua
    let grezzo: Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../avventura/capitolo1.json")).unwrap()).unwrap();
    let chi: Vec<&String> = grezzo["nodi"].as_object().unwrap().iter().filter(|(_, n)| n["effetti"].to_string().contains("sp_ruota_persa")).map(|(k, _)| k).collect();
    assert_eq!(chi, ["sp_mulinello"]);
}

#[test]
fn il_drago_si_sveglia_solo_con_il_suo_trucco() {
    let s = capitolo();
    for mossa in ["drago", "cucchiaio", "smorfia"] {
        let vinta = testo(&s, scena(&s, "sp_grazia", json!({"sp_mossa": mossa}), &[], &[]));
        let persa = testo(&s, scena(&s, "sp_scoperto", json!({"sp_mossa": mossa}), &[], &[]));
        let drago = mossa == "drago";
        assert_eq!(vinta.contains("fumo dorato"), drago, "{mossa}: {vinta}");
        assert_eq!(vinta.contains("gioca la secca"), !drago);
        assert_eq!(persa.contains("la carta del drago"), drago, "{mossa}: {persa}");
        assert_eq!(persa.contains("ferma la mano"), !drago);
    }
    let p = scegli(&s, scena(&s, "sp_mano", json!({}), &["sp_occhi"], &[]), "riflesso del cucchiaio");
    assert_eq!(p.st.variabili["sp_mossa"], json!("cucchiaio"));
}

#[test]
fn il_libro_nella_ruota_dice_chi_ce_lo_mette() {
    let s = capitolo();
    let p = scegli(&s, scena(&s, "sp_beccato", json!({}), &[], &[]), "Mi calo dalla parte");
    assert_eq!(p.st.variabili["sp_tuffo"], json!(1));
    for tuffo in [0, 1] {
        let t = testo(&s, scena(&s, "sp_ruota", json!({"sp_tuffo": tuffo}), &["sp_beccato"], &[]));
        assert_eq!(t.contains("Il cuoco afferra il registro"), tuffo == 1, "{t}");
    }
}

#[test]
fn con_il_solo_marchio_non_si_denuncia() {
    let s = capitolo();
    for (oggetti, prova) in [(&[][..], false), (&["sp_quietanza"][..], true)] {
        let t = testo(&s, scena(&s, "sp_voto", json!({"sp_copia": 1, "sp_impronta": 1}), &[], oggetti));
        assert_eq!(t.contains("Ho il marchio della spedizione"), !prova, "{t}");
        assert_eq!(t.contains("Tiro la fune rossa"), prova);
    }
}

#[test]
fn registro_borsa_e_chiave_secondo_quello_che_si_e_fatto() {
    let s = capitolo();
    for ivo in [0, 1] {
        let t = testo(&s, scena(&s, "sp_conto", json!({"sp_favore": "libro", "sp_ivo": ivo}), &["sp_tallone"], &[]));
        assert_eq!(t.contains("dalle mani di Ivo"), ivo == 1, "{t}");
    }
    for lancio in [0, 1] {
        let t = testo(&s, scena(&s, "sp_fuga", json!({"sp_lancio": lancio}), &[], &[]));
        assert_eq!(t.contains("la strappa via"), lancio == 0, "{t}");
    }
    for chiave in [false, true] {
        let oggetti: &[&str] = if chiave { &["sp_corvo", "sp_chiave"] } else { &["sp_corvo"] };
        let t = testo(&s, scena(&s, "sp_partenza", json!({}), &[], oggetti));
        assert!(t.contains("soldo di Valdoro è già asciutto"), "{t}");
        assert_eq!(t.contains("continua a stillare"), chiave);
    }
    let p = scegli(&s, scena(&s, "sp_culla", json!({}), &["sp_facchini"], &[]), "cercare insieme la seconda metà");
    assert_eq!(p.st.nodo.as_deref(), Some("sp_pezzi"));
}

#[test]
fn senza_monete_si_promette_e_non_si_paga_due_volte() {
    let s = capitolo();
    for (fatto, frase) in [("rammendo", "la porterò a Tessa"), ("nina", "la renderò al banco"), ("anticipo", "la rimetterò nella busta")] {
        for monete in [0, 3] {
            let p = ripara(&s, fatto, monete, json!({}));
            assert_eq!(letto(&s, &p).contains(frase), monete == 0, "{fatto} con {monete}");
        }
    }
    let p = ripara(&s, "paghe", 100, json!({"paghe": "tenute"}));
    assert_eq!(p.st.monete, 20);
    let scelte = opzioni(&s, &p);
    assert_eq!(scelte.len(), 1, "prima di finire non si esce: {scelte:?}");
    let p = scegli(&s, serde_json::to_value(&p).unwrap(), "Rendo il maltolto");
    assert_eq!(p.st.monete, 20);
    assert_eq!(p.st.variabili["ira_passo"], json!(1));
}

#[test]
fn il_risarcimento_del_portaghi_e_il_rito() {
    let s = capitolo();
    for dopo in [false, true] {
        let mut v = scena(&s, "ira_appello", json!({"ira_fatto": "guscio", "ira_passo": 0}), if dopo { &["sp_premio"] } else { &[] }, &[]);
        v["fede"] = json!({"stato": "ammonito"});
        let t = letto(&s, &scegli(&s, v, "Restituisco subito quanto devo"));
        assert_eq!(t.contains("le quindici monete che devo"), !dopo, "{t}");
        assert_eq!(t.contains("denaro trattenuto dalla scorta"), dopo);
    }
    for (fatto, persona) in [("pugno", true), ("colonna", false), ("no", false)] {
        let t = testo(&s, scena(&s, "ira_rito", json!({"ira_fatto": fatto}), &[], &[]));
        assert_eq!(t.contains("il nome della persona"), persona, "{fatto}: {t}");
        assert_eq!(t.contains("descrive il torto"), !persona);
    }
}
