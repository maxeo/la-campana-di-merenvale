//! Gioca il primo capitolo vero (avventura/capitolo1.json) con le regole vere, dall'inizio all'epilogo, con ogni protagonista pronto e con personaggi creati di ogni background.
use regole::{dist, p, catalogo::mappe, Azione, Battaglia, Definizione, Fase, Lato, Opzioni, Rng};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use storia::{creazione, origine, Avvio, Partita, Storia};

fn capitolo() -> Storia {
    let f = std::env::var("CAPITOLO").map_or_else(|_| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../avventura/capitolo1.json"), Into::into);
    Storia::leggi(&std::fs::read_to_string(f).unwrap()).unwrap()
}
fn az(v: Value) -> Azione {
    Azione::leggi(&v).unwrap()
}
/// Una mossa di battaglia o di esplorazione, scelta come farebbe il gioco in automatico. `fatte`: ciò che si è già toccato.
fn passo(b: &mut Battaglia, fatte: &mut BTreeSet<&'static str>) {
    if b.fase != Fase::Esplora {
        if !b.automatico_gruppo() {
            let a = b.decidi();
            b.agisci(&a).or_else(|_| b.agisci(&az(json!({"t": "fine"})))).unwrap();
        }
        return;
    }
    for id in ["porta_deposito", "casse", "porta_scala", "porta_vasca", "chiave", "porta_cisterna", "condotto", "porta_conca", "conca"] {
        let Some(qui) = b.cose.iter().find(|c| &*c.id == id && !fatte.contains(id)).map(|c| c.pos) else { continue };
        let Some(u) = b.unita.iter().position(|u| u.lato == Lato::G && u.pf > 0 && !u.morto()) else { break };
        let di = b.unita[u].id.to_string();
        if dist(b.unita[u].pos, qui) <= 1 {
            let _ = b.agisci(&az(json!({"t": "usa", "di": di, "cosa": id})));
            fatte.insert(id);
            return;
        }
        // si va sulla casella libera più vicina; se non ci si avvicina, si passa alla cosa dopo
        let m = b.anteprima_movimento(u);
        let q = m.caselle.iter().filter(|c| c[4] == 0).min_by_key(|c| dist(p(c[0], c[1]), qui));
        if let Some(q) = q.filter(|c| dist(p(c[0], c[1]), qui) < dist(b.unita[u].pos, qui)) {
            if b.agisci(&az(json!({"t": "muovi", "di": di, "x": q[0], "y": q[1]}))).is_ok() {
                return;
            }
        }
        fatte.insert(id);
    }
    b.esito = Some("uscita".into()); // non c'è altro da toccare: si risale
}
struct Fine {
    nodi: BTreeSet<String>,
    /// Chi era alla fontana.
    fontana: Vec<String>,
    variabili: Value,
    morte: bool,
    epilogo: Vec<Value>,
}
/// Una partita intera, con le scelte a caso. `invita`: al mercato si va da Kaelos e lo si porta con sé.
fn gioca(s: &Storia, chi: &str, seme: i64, senza_ritorno: bool, invita: bool) -> Fine {
    let p = Partita::nuova(s, &Avvio { protagonista: chi, senza_ritorno, seme: json!(seme), id: "x", proprio: None }).unwrap();
    fino_in_fondo(s, p, &format!("{chi} {seme}"), seme, invita)
}
thread_local!(static NOMINATI: std::cell::RefCell<std::collections::BTreeMap<&'static str, BTreeSet<String>>> = Default::default());
/// Le righe in cui l'autore nomina apposta chi gioca, con `{nome}`: il narratore è esterno e può farlo.
fn nominati(nome: &str) -> BTreeSet<String> {
    fn cerca(v: &Value, nome: &str, l: &mut BTreeSet<String>) {
        match v {
            Value::String(t) if t.contains("{nome}") => {
                let t = t.replace("{nome}", nome);
                l.extend(t.split('\n').map(String::from));
                l.insert(t);
            }
            Value::Array(a) => a.iter().for_each(|x| cerca(x, nome, l)),
            Value::Object(o) => o.values().for_each(|x| cerca(x, nome, l)),
            _ => {}
        }
    }
    let v: Value = serde_json::from_str(&std::fs::read_to_string(std::env::var("CAPITOLO").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../avventura/capitolo1.json").into())).unwrap()).unwrap();
    let mut l = BTreeSet::new();
    cerca(&v, nome, &mut l);
    l
}
/// Chi gioca non si incontra mai: un pronto compare nel racconto solo dove l'autore ha scritto `{nome}` (o nel suo inizio), e a chi si è creato non si nomina il personaggio pronto della sua vicenda.
fn non_si_incontra(p: &Partita, v: &Value, dove: &str) {
    let nome = match &*p.st.protagonista {
        "sera" => "Sera",
        "fenwald" => "Fenwald",
        "pizzik" => "Pizzik",
        "kaelos" => "Kaelos",
        _ => return, // i ruoli solo di chi si crea il personaggio non hanno un pronto da incontrare
    };
    if !p.st.proprio && p.st.nodo.as_ref().is_some_and(|n| n.starts_with("inizio_")) {
        return;
    }
    for x in v.as_array().unwrap() {
        let t = if !p.st.proprio && x["chi"].is_string() { continue } else { x.to_string() };
        let c_e = t.split(|c: char| !c.is_alphabetic()).any(|x| x == nome);
        let apposta = c_e && !p.st.proprio && x["testo"].as_str().or(x.as_str()).is_some_and(|t| NOMINATI.with(|n| n.borrow_mut().entry(nome).or_insert_with(|| nominati(nome)).contains(t)));
        assert!(!c_e || apposta, "{dove}: {nome} compare a chi gioca la sua parte, in {:?}: {t}", p.st.nodo);
    }
}
fn fino_in_fondo(s: &Storia, mut p: Partita, dove: &str, seme: i64, invita: bool) -> Fine {
    let mut r = Rng { s: (seme * 7919 + 13) as _ };
    let (mut nodi, mut fontana, mut fatte) = (BTreeSet::new(), vec![], BTreeSet::new());
    for n in 0..20_000 {
        assert!(n < 19_999, "{dove}: non finisce, è a {:?}", p.st.nodo);
        if let Some(b) = &mut p.battaglia {
            if b.esito.is_some() {
                fatte.clear();
                p.mossa(s, &json!({"t": "chiudi_battaglia"})).unwrap();
            } else {
                if b.id.as_deref() == Some("fontana") && fontana.is_empty() {
                    fontana = b.unita.iter().filter(|u| u.eroe()).map(|u| u.id.to_string()).collect();
                }
                // a caso non si perde quasi mai: ogni tanto si perde e basta, per leggere anche quelle strade
                if (b.id.as_deref(), seme % 6) == (Some("fontana"), 1) || (b.id.as_deref(), seme % 6) == (Some("cisterna"), 2) {
                    b.esito = Some("persa".into());
                    continue;
                }
                let tocca_a_me = p.mossa(s, &json!({"t": "automatico", "blocco": true})).is_err();
                if tocca_a_me {
                    passo(p.battaglia.as_mut().unwrap(), &mut fatte);
                }
                p.st.rng = p.battaglia.as_ref().unwrap().rng;
            }
            continue;
        }
        nodi.insert(p.st.nodo.clone().unwrap());
        // un salvataggio in ogni scena si riapre uguale
        if n % 7 == 0 {
            let v = serde_json::to_value(&p).unwrap();
            p = Partita::leggi(v.clone()).unwrap();
            assert_eq!(serde_json::to_value(&p).unwrap(), v, "{dove}");
        }
        // il primo capitolo finisce al suo epilogo; gli altri li gioca capitoli.rs
        if p.st.finita || s.nodi[p.st.nodo.as_ref().unwrap()].epilogo.is_some() {
            non_si_incontra(&p, &json!(p.epilogo(s).iter().map(|x| if p.st.proprio { json!([x["titolo"], x["testo"]]) } else { x["testo"].clone() }).collect::<Vec<_>>()), dove);
            return Fine { nodi, fontana, variabili: json!(p.st.variabili), morte: p.st.morte, epilogo: p.epilogo(s) };
        }
        let v = p.vista(s).unwrap();
        for k in ["blocchi", "opzioni"] {
            non_si_incontra(&p, &v[k], dove);
        }
        let opzioni: Vec<&Value> = v["opzioni"].as_array().unwrap().iter().filter(|o| o["chiusa"].is_null() || o["chiusa"] == false).collect();
        let kaelos = opzioni.iter().find(|o| invita && ["dragonide rilegge un contratto", "Mi aiuta a chiedere ai banchi?", "mi aiuta a chiedere ai banchi?", "mi accompagna a sentire perché?"].iter().any(|t| o["testo"].as_str().unwrap().contains(t)));
        let m = match v["tipo"].as_str().unwrap() {
            "livello" if v["livello"]["quante"].is_u64() => {
                let l = &v["livello"];
                let primi = |v: &Value, n: &Value| -> Vec<Value> { v.as_array().unwrap().iter().take(n.as_u64().unwrap() as usize).map(|x| x.get("id").unwrap_or(x).clone()).collect() };
                json!({"t": "livello", "scelte": primi(&l["scelte"], &l["quante"]), "incantesimi": primi(&l["incantesimi"]["elenco"], &l["incantesimi"]["quanti"])})
            }
            "livello" if !v["livello"]["scelte"].as_array().unwrap().is_empty() => json!({"t": "livello", "scelta": v["livello"]["scelte"][0]["id"]}),
            "confronto" => match r.dado(10) {
                1..=4 => json!({"t": "incalza"}),
                5..=7 => json!({"t": "scorri", "d": 1}),
                _ => json!({"t": "rinuncia"}),
            },
            _ if let Some(o) = kaelos => json!({"t": "scegli", "i": o["i"]}),
            _ if !opzioni.is_empty() => json!({"t": "scegli", "i": opzioni[r.dado(opzioni.len() as i32) as usize - 1]["i"]}),
            _ if v["continua"] == true => json!({"t": "continua"}),
            t => panic!("{dove}: vicolo cieco in {:?} ({t})", p.st.nodo),
        };
        let e = p.mossa(s, &m);
        assert!(e.is_ok() || m["t"] == "incalza" || m["t"] == "scorri", "{dove}: {m} rifiutata: {e:?}");
    }
    unreachable!()
}
fn tutte(chi: &str, invita: bool) {
    let s = capitolo();
    let (mut visti, mut esiti) = (BTreeSet::new(), BTreeMap::new());
    for seme in 1..=60 {
        let f = gioca(&s, chi, seme, seme % 4 == 0, invita);
        let v = |k: &str| f.variabili[k].to_string();
        *esiti.entry(format!("fontana {}", if f.nodi.contains("fontana_persa") { "persa" } else { "vinta" })).or_insert(0) += 1;
        *esiti.entry(format!("fine {}", if f.morte { "con la morte" } else { "del capitolo" })).or_insert(0) += 1;
        assert!(!f.epilogo.is_empty());
        if chi == "kaelos" {
            *esiti.entry(format!("firma {}", v("firma"))).or_insert(0) += 1;
        }
        // alla fontana si è sempre in quattro: con Kaelos, Hilde o Renzo restano coi bambini
        assert_eq!(f.fontana.len(), 4, "{chi} {seme}: {:?}", f.fontana);
        assert_eq!(f.fontana.iter().any(|x| x == "kaelos"), chi == "kaelos" || f.nodi.contains("incontro_kaelos") && !f.fontana.iter().any(|x| x == "hilde" || x == "renzo"));
        if f.fontana.iter().any(|x| x == "kaelos") {
            *esiti.entry("con Kaelos alla fontana".into()).or_insert(0) += 1;
        }
        visti.extend(f.nodi);
    }
    let mai: Vec<&String> = s.nodi.keys().filter(|n| !visti.contains(*n)).collect();
    println!("{chi}{}: 60 partite, {} nodi visti su {}; {esiti:?}; mai visti: {mai:?}", if invita { " che invita Kaelos" } else { "" }, visti.len(), s.nodi.len());
}
#[test]
fn kaelos() {
    tutte("kaelos", false);
}
#[test]
fn sera() {
    tutte("sera", false);
}
#[test]
fn sera_con_kaelos() {
    tutte("sera", true);
}
#[test]
fn fenwald() {
    tutte("fenwald", false);
}
#[test]
fn fenwald_con_kaelos() {
    tutte("fenwald", true);
}
#[test]
fn pizzik() {
    tutte("pizzik", false);
}
#[test]
fn pizzik_con_kaelos() {
    tutte("pizzik", true);
}
/// La divinità che porta a uno degli inizi legati alla fede; gli altri non la guardano.
fn con_fede(mut s: Value, inizio: &str) -> Value {
    let devoto = s["classe"] == "paladino" || s["classe"] == "chierico";
    match inizio {
        "sera" => s["divinita"] = json!("sole"),
        "fede_buona" => s["divinita"] = json!("pelor"),
        "fede_malvagia" => s["divinita"] = json!("hextor"),
        "fede_neutra" => s["divinita"] = if devoto { json!("wee_jas") } else { Value::Null },
        _ => {}
    }
    s
}
/// Ogni background e ogni inizio, con tutte le classi, da solo e con Kaelos; chi si scrive il passato passa anche dall'inizio riservato.
fn creati(invita: bool) {
    let s = capitolo();
    let mut tessa_io = 0;
    let mut storie = std::collections::BTreeMap::new();
    let classi: Vec<&String> = creazione::CLASSI.keys().collect();
    let razze: Vec<&String> = creazione::RAZZE.keys().collect();
    let mut casi: Vec<(&str, &str, Option<Value>)> = vec![];
    for (id, b) in origine::DATI["background"].as_object().unwrap() {
        for i in b["inizi"].as_array().unwrap() {
            casi.push((id, i.as_str().unwrap(), None));
        }
    }
    for v in origine::VICENDE {
        casi.push((origine::PERSONALIZZATO, v, Some(json!({"inizio": v, "conosce_brel": true}))));
        casi.push((origine::PERSONALIZZATO, v, Some(json!({"inizio": v, "conosce_brel": false}))));
    }
    let (mut n, mut con_lui, mut persi, mut nuovi, mut morti) = (0, 0, 0, 0, 0);
    for (k, (background, inizio, modello)) in casi.iter().enumerate() {
        for (j, classe) in classi.iter().enumerate() {
            n += 1;
            let mut c = creazione::proposta(classe).unwrap();
            c["razza"] = json!(razze[(k + j) % razze.len()]);
            if let Some(l) = storia::sottorazze::SOTTORAZZE.get(razze[(k + j) % razze.len()]).and_then(Value::as_object) {
                c["sottorazza"] = json!(l.keys().nth(n % l.len()));
            }
            c["nome"] = json!("Prova");
            c["genere"] = json!(["f", "m", "n"][n % 3]);
            c["background"] = json!({"id": background});
            c["inizio"] = json!(inizio);
            c = con_fede(c, inizio);
            if modello.is_some() {
                c["background"] = json!({"id": background, "testo": "Vendevo carte nautiche nei porti del sud, finché una delle mie ha mandato a picco tre barche.", "abilita": [], "lingue": [], "strumenti": ["cartografo", "corno"], "privilegio": null});
            }
            c = creazione::completa(&c).unwrap();
            if modello.is_some() {
                // le due abilità del background fra quelle che non ha già
                let gia: Vec<String> = creazione::esamina(&c)["scheda"]["comp"].as_array().map(|l| l.iter().map(|x| x.as_str().unwrap().into()).collect()).unwrap_or_default();
                let sue: Vec<&String> = regole::schede::ABILITA.keys().filter(|a| !gia.contains(a) && !c["abilita"].as_array().unwrap().iter().any(|x| x == *a) && !storia::sottorazze::razza_di(&c).unwrap()["comp"].as_array().is_some_and(|l| l.iter().any(|x| x == *a))).take(2).collect();
                c["background"]["abilita"] = json!(sue);
                // e le lingue in più che dà la razza
                let sa = origine::scheda(&c)["lingue"].clone();
                let nuove: Vec<&String> = origine::DATI["lingue"].as_object().unwrap().keys().filter(|l| ![&sa, &origine::DATI["segrete"]].iter().any(|x| x.as_array().unwrap().iter().any(|y| y == *l))).take(origine::da_scegliere(&c) - 2).collect();
                c["background"]["lingue"] = json!(nuove);
                c = creazione::completa(&c).unwrap();
            }
            let dove = format!("{background}, {inizio}, {classe} {}", c["razza"]);
            let errori = creazione::controlla(&c);
            assert!(errori.is_empty(), "{dove}: {errori:?}");
            let seme = n as i64;
            let p = Partita::nuova_con(&s, &Avvio { protagonista: inizio, senza_ritorno: n % 5 == 0, seme: json!(seme), id: "x", proprio: Some(&c) }, modello.as_ref(), 0).unwrap_or_else(|e| panic!("{dove}: {e}"));
            let f = fino_in_fondo(&s, p, &dove, seme, invita);
            assert!(!f.nodi.contains("inizio_kaelos"), "{dove}");
            let riservato = modello.as_ref().is_some_and(|m| m["conosce_brel"] == false);
            assert_eq!(f.nodi.contains(&s.inizio[origine::RISERVATO]), riservato, "{dove}");
            assert_eq!(f.fontana.len(), 4, "{dove}: {:?}", f.fontana);
            con_lui += f.fontana.iter().any(|x| x == "kaelos") as i32;
            persi += f.nodi.contains("fontana_persa") as i32;
            // un ruolo nuovo sta nel gruppo come Kaelos: i tre compagni alla fontana, Hilde o Renzo coi bambini, Kaelos solo al tavolo
            if !storia::PROTAGONISTI.contains(inizio) {
                nuovi += 1;
                assert_eq!(f.fontana.iter().map(String::as_str).collect::<BTreeSet<_>>(), BTreeSet::from([*inizio, "sera", "fenwald", "pizzik"]), "{dove}");
                let v = |k: &str| f.variabili[k].as_str().unwrap_or("");
                // chi muore davvero alla fontana non arriva alla scena che lo scrive
                let morto_li = f.morte && !f.nodi.contains("fontana_dopo") && !f.nodi.contains("fontana_persa");
                assert!(!morto_li || n % 5 == 0, "{dove}");
                // vale chi ha portato via Tessa o suo figlio
                let loro = [v("salvata.tessa"), v("salvata.elio")];
                assert_eq!(v("da_tessa"), if morto_li || loro == ["no", "no"] { "nessuno" } else if loro.contains(inizio) { "io" } else { "altri" }, "{dove}: {loro:?}");
                assert_eq!(v("da_pescatore") == "io", !morto_li && v("salvata.pescatore") == *inizio, "{dove}");
                assert!(!f.nodi.contains("scala") || n % 5 == 0 || v("chiede") != "nessuno", "{dove}: nessuno chiede come muoversi");
                assert!(!f.epilogo.iter().any(|t| t["testo"] == ""), "{dove}: una tessera vuota");
                // ogni ruolo chiude con la sua storia: mai quella di Pizzik (l'ultima riga, senza condizione) o di un altro ruolo
                let Some(t) = f.epilogo.iter().find(|t| t["id"] == "personale") else {
                    // manca solo a chi è morto davvero, in «senza ritorno»: al suo posto c'è la tessera della morte
                    assert!(n % 5 == 0 && f.epilogo.len() == 1 && f.epilogo[0]["id"] == "morte", "{dove}: senza la sua storia: {:?}", f.epilogo);
                    morti += 1;
                    continue;
                };
                let sua = t["testo"].to_string();
                assert!(!sua.contains("duecento monete"), "{dove}: gli tocca la storia di Pizzik");
                assert_eq!(*storie.entry(sua).or_insert(*inizio), *inizio, "{dove}: gli tocca la storia di un altro");
                tessa_io += (v("da_tessa") == "io") as i32;
            }
        }
    }
    println!("{n} personaggi creati{}: {con_lui} con Kaelos alla fontana, {persi} fontane perse", if invita { " che invitano Kaelos" } else { "" });
    println!("{nuovi} con un ruolo nuovo, in {tessa_io} sono loro a salvare Tessa o suo figlio, {morti} morti davvero");
    assert!(nuovi > 0 && tessa_io > 0);
    assert!(!invita || con_lui == n as i32 - nuovi, "{con_lui} su {n}");
}
#[test]
fn creati_di_ogni_background() {
    creati(false);
}
#[test]
fn creati_di_ogni_background_con_kaelos() {
    creati(true);
}
/// L'inizio di Kaelos è solo suo.
#[test]
fn un_creato_non_ha_l_inizio_di_kaelos() {
    let s = capitolo();
    let mut c = creazione::proposta("warlock").unwrap();
    c["nome"] = json!("Prova");
    let avvia = |c: &Value| Partita::nuova(&s, &Avvio { protagonista: "kaelos", senza_ritorno: false, seme: json!(1), id: "x", proprio: Some(c) }).map(|p| p.st.nodo);
    assert!(avvia(&c).is_err());
    c["inizio"] = json!("kaelos");
    assert!(!creazione::controlla(&c).is_empty() && avvia(&c).is_err());
}
/// Con Kaelos la fontana non dev'essere più facile: stessi dadi, il gruppo di prima e quello con lui.
#[test]
fn la_fontana_non_diventa_piu_facile() {
    let def = Definizione::leggi(&mappe()["fontana"]).unwrap();
    let misura = |gruppo: &[&str]| {
        let schede: Vec<Value> = gruppo.iter().map(|g| regole::schede::personaggio(g).unwrap()).collect();
        let (mut vinte, mut salve, mut a_terra, mut round) = (0, 0, 0, 0);
        const N: i32 = 1500;
        for s in 1..=N {
            let mut b = Battaglia::nuova(&def, &schede, Rng { s: (s * 104_729) as _ }, &Opzioni { pozioni: 0, auto: Some(&|_| Some(true)) }).unwrap();
            let mut fatte = BTreeSet::new();
            while b.esito.is_none() {
                passo(&mut b, &mut fatte);
            }
            vinte += (b.esito.as_deref() == Some("vinta")) as i32;
            salve += b.segni.get("salve").and_then(Value::as_i64).unwrap_or(0) as i32;
            a_terra += b.unita.iter().filter(|u| u.eroe() && (u.pf <= 0 || u.caduto == Some(true))).count() as i32;
            round += b.round;
        }
        let m = |n: i32| n as f64 / N as f64;
        println!("{gruppo:?}: vinte {:.1}%, famiglie {:.2}, a terra {:.2}, round {:.1}", m(vinte) * 100.0, m(salve), m(a_terra), m(round));
        (m(vinte), m(salve), m(round))
    };
    misura(&["kaelos", "sera", "fenwald", "pizzik", "hilde"]); // in cinque, per confronto: è quello che si evita
    for (prima, dopo) in [
        (["sera", "fenwald", "pizzik", "hilde"], ["kaelos", "sera", "fenwald", "pizzik"]),
        (["fenwald", "sera", "pizzik", "hilde"], ["fenwald", "sera", "pizzik", "kaelos"]),
        (["pizzik", "sera", "fenwald", "renzo"], ["pizzik", "sera", "fenwald", "kaelos"]),
    ] {
        let (a, b) = (misura(&prima), misura(&dopo));
        assert!(b.0 <= a.0 + 0.02 && b.1 <= a.1 + 0.3 && b.2 >= a.2 - 0.2, "con Kaelos la fontana è più facile: {b:?} contro {a:?}");
    }
}
/// La scheda di Kaelos ha tutto ciò che ha un warlock creato con le stesse scelte.
#[test]
fn la_scheda_di_kaelos_e_quella_della_creazione() {
    let mut s = creazione::proposta("warlock").unwrap();
    for (k, v) in [("background", json!({"id": "garante_carovane", "lingue": ["nanico"]})), ("abilita", json!(["inganno", "indagare", "intuizione", "persuasione"])), ("nome", json!("Kaelos")), ("genere", json!("m")), ("razza", json!("dragonide")), ("patrono", json!("creditore")), ("drago", json!("bronzo")), ("bonus", json!({"piu2": "des", "piu1": "car"})), ("caratteristiche", json!({"for": 13, "des": 14, "cos": 12, "int": 8, "sag": 10, "car": 15}))] {
        s[k] = v;
    }
    let mut creato = creazione::crea(&s).unwrap();
    // la scurovisione dei dragonidi è arrivata dopo di lui: i suoi numeri non cambiano
    creato["tratti"].as_array_mut().unwrap().retain(|t| t != "Scurovisione 18 m.");
    let mio = regole::schede::personaggio("kaelos").unwrap();
    for k in ["liv", "pfMax", "ca", "vel", "car", "ts", "armi", "magie", "ris", "slot", "patto", "patrono", "drago", "resiste", "suppliche", "incCar", "dv", "stile", "classe", "razza", "comp", "tratti", "background"] {
        assert_eq!(mio[k], creato[k], "{k}");
    }
    // e mostra gli stessi poteri
    assert_eq!(storia::poteri::gruppi(mio.as_object().unwrap()), storia::poteri::gruppi(creato.as_object().unwrap()));
}
