//! Il controllo di una storia prima di usarla: tutto ciò che contiene dev'essere roba che questo motore conosce.
//! Serde da solo lascia passare i campi sconosciuti, e un effetto o una creatura nuovi si scoprirebbero solo giocando:
//! qui si rifiutano subito. Che i testi stiano in piedi (condizioni, vicoli ciechi) lo dice `compila.mjs`.
//! Gli elenchi dei campi vanno allargati insieme al motore, quando impara qualcosa di nuovo.
use crate::testi::{Speciale, Storia};
use regole::catalogo;
use regole::schede::{Oggetto, ABILITA, CAR};
use regole::Definizione;
use serde_json::{Map, Value};

const STORIA: &str = "v versione inizio variabili oggetti parlanti luoghi diario tessere visioni frasi confronti viaggi nodi mappe creature scene regia rinominati pacchetto motore";
const NODO: &str = "titolo luogo blocchi effetti opzioni passaggi speciale evento memorabile perla una epilogo capitolo fine";
const OPZIONE: &str = "peso testo se a no prova costo animo colpe risposta effetti";
const EFFETTO: &str = "t se n v d id di tipo temporaneo";
const EFFETTI: &str = "poni somma monete pozioni razioni oggetto pf mani pozzo dimezza peso riposo fede rinuncia nuovo_dio entra esce diario guida";
const BLOCCO: &str = "chi umore img testo p se adatta";
const COSTI: &str = "monete mani pozione pozzo";
const MAPPA: &str = "id titolo stile sfondo celle gruppo nemici alleati civili cose arrivi rete avvicinamento livelli testi rete_di rete_lutto esplora buio lume uscita luci campo";
const CREATURA: &str = "nome gs car pfMax ca vel scuro ts nonMorto tenacia grande branco ia img attacco tiro attacchi natura immune immuneCond resiste vulnerabile comp cieca corrode capisce lume metallo taglia";
const ATTACCO: &str = "nome col dado tipo portata gittata atterra piu tipoPiu arma";
const IA: &str = "annegato branco arciere lenta altra";
const SCHIERA: &str = "tipo x y n id gruppo lato solo sveglio auto di da fino";
const ARRIVO: &str = "round testo vuoto";
const CIVILE: &str = "id nome x y img ferito morto figlio_di";
const COSA: &str = "id nome x y effetto testo apre resta accende pozioni serve senza finisce zona dado cd prova male quando";
const EFFETTI_COSE: &str = "rumore travolge fine";
const CAMPO: &str = "fuga vita resa rete rete_quando nota_rete rumore guardie";
const LIVELLO: &str = "vita colpire danni attacchi iniziativa civili temporanei astuzia in_piu rinforzi";
const TESTI: &str = "voce conto armi rete rete_subito";
const CELLE: &str = "#+'OFBT~%.";

type Fatto = Result<(), String>;

fn conosce(elenco: &str, x: &str) -> bool {
    elenco.split(' ').any(|y| y == x)
}
fn campi(dove: &str, o: &Oggetto, noti: &[&str]) -> Fatto {
    match o.keys().find(|k| !noti.iter().any(|n| conosce(n, k))) {
        Some(k) => Err(format!("{dove}: il motore non conosce «{k}».")),
        None => Ok(()),
    }
}
fn oggetto<'a>(dove: &str, v: &'a Value) -> Result<&'a Oggetto, String> {
    v.as_object().ok_or_else(|| format!("{dove}: non è un oggetto."))
}
fn elenco(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

/// Effetti e battute, dovunque siano: nodi, confronti, viaggi.
fn ovunque(v: &Value) -> Fatto {
    match v {
        Value::Array(l) => l.iter().try_for_each(ovunque),
        Value::Object(o) => {
            for e in o.get("effetti").into_iter().flat_map(elenco) {
                let x = oggetto("effetto", e)?;
                campi("effetto", x, &[EFFETTO])?;
                let t = e["t"].as_str().unwrap_or("");
                if !conosce(EFFETTI, t) {
                    return Err(format!("Il motore non conosce l’effetto «{t}»."));
                }
            }
            o.values().try_for_each(ovunque)
        }
        _ => Ok(()),
    }
}

fn mappa(id: &str, v: &Value, creature: &Oggetto) -> Fatto {
    let dove = format!("mappa «{id}»");
    let m = oggetto(&dove, v)?;
    campi(&dove, m, &[MAPPA])?;
    let righe: Vec<&str> = elenco(&v["celle"]).filter_map(Value::as_str).collect();
    let larga = righe.first().map_or(0, |r| r.chars().count());
    if larga == 0 || righe.iter().any(|r| r.chars().count() != larga || r.chars().any(|c| !CELLE.contains(c))) {
        return Err(format!("{dove}: le celle devono essere righe lunghe uguali, coi caratteri {CELLE}"));
    }
    let dentro = |x: &Value, y: &Value| x.as_u64().zip(y.as_u64()).is_some_and(|(x, y)| (x as usize) < larga && (y as usize) < righe.len());
    if elenco(&v["gruppo"]).count() == 0 || elenco(&v["gruppo"]).any(|p| !dentro(&p[0], &p[1])) {
        return Err(format!("{dove}: il gruppo sta fuori dalla mappa."));
    }
    let piazzati = ["nemici", "alleati", "civili", "cose"].iter().flat_map(|k| elenco(&v[*k]));
    if piazzati.into_iter().any(|p| !dentro(&p["x"], &p["y"])) {
        return Err(format!("{dove}: qualcosa sta fuori dalla mappa."));
    }
    let schiera = |x: &Value, piu: &str| -> Fatto {
        campi(&dove, oggetto(&dove, x)?, &[SCHIERA, piu])?;
        let t = x["tipo"].as_str().unwrap_or("");
        if creature.contains_key(t) { Ok(()) } else { Err(format!("{dove}: creatura sconosciuta «{t}».")) }
    };
    for x in ["nemici", "alleati"].iter().flat_map(|k| elenco(&v[*k])) {
        schiera(x, "")?;
    }
    for x in elenco(&v["arrivi"]) {
        schiera(x, ARRIVO)?;
    }
    for c in elenco(&v["civili"]) {
        campi(&dove, oggetto(&dove, c)?, &[CIVILE])?;
    }
    for c in elenco(&v["cose"]) {
        campi(&dove, oggetto(&dove, c)?, &[COSA])?;
        if let Some(e) = c["effetto"].as_str().filter(|e| !e.is_empty() && !conosce(EFFETTI_COSE, e)) {
            return Err(format!("{dove}: il motore non conosce l’effetto «{e}» di una cosa."));
        }
    }
    for (k, noti) in [("campo", CAMPO), ("testi", TESTI)] {
        if let Some(o) = m.get(k) {
            campi(&dove, oggetto(&dove, o)?, &[noti])?;
        }
    }
    for l in m.get("livelli").and_then(Value::as_object).into_iter().flat_map(Map::values) {
        campi(&dove, oggetto(&dove, l)?, &[LIVELLO])?;
        for x in elenco(&l["in_piu"]) {
            schiera(x, "")?;
        }
        for x in elenco(&l["rinforzi"]) {
            schiera(x, ARRIVO)?;
        }
        // si legge come la leggerebbe il motore, con ciò che quel livello aggiunge
        let mut con = v.clone();
        for (k, piu) in [("nemici", "in_piu"), ("arrivi", "rinforzi")] {
            con[k] = Value::Array(elenco(&v[k]).chain(elenco(&l[piu])).cloned().collect());
        }
        Definizione::leggi(&con).map_err(|e| format!("{dove}: {e}"))?;
    }
    Definizione::leggi(v).map(|_| ()).map_err(|e| format!("{dove}: {e}"))
}

/// La storia, se questo motore la sa giocare per intero; altrimenti il primo motivo per cui no.
pub fn controlla(testo: &str) -> Result<Storia, String> {
    let v: Value = serde_json::from_str(testo).map_err(|e| format!("Storia non valida: {e}"))?;
    let s = Storia::leggi(testo)?;
    campi("storia", oggetto("storia", &v)?, &[STORIA])?;
    let (mappe, creature) = catalogo::unite(Some(&s.mappe), Some(&s.creature));
    for (id, c) in &creature {
        let dove = format!("creatura «{id}»");
        let o = oggetto(&dove, c)?;
        campi(&dove, o, &[CREATURA])?;
        for k in ["attacco", "tiro"] {
            if let Some(a) = o.get(k) {
                campi(&dove, oggetto(&dove, a)?, &[ATTACCO])?;
            }
        }
        if let Some(ia) = c["ia"].as_str().filter(|x| !conosce(IA, x)) {
            return Err(format!("{dove}: il motore non sa comportarsi da «{ia}»."));
        }
        catalogo::controlla_creatura(o).map_err(|e| format!("{dove}: {e}"))?;
    }
    for (id, m) in &mappe {
        mappa(id, m, &creature)?;
    }
    ovunque(&v)?;
    let nodi = v["nodi"].as_object().ok_or("La storia non ha nodi.")?;
    for (id, n) in nodi {
        let dove = format!("nodo «{id}»");
        campi(&dove, oggetto(&dove, n)?, &[NODO])?;
        for o in elenco(&n["opzioni"]) {
            campi(&dove, oggetto(&dove, o)?, &[OPZIONE])?;
        }
        for b in elenco(&n["blocchi"]).chain(elenco(&n["opzioni"]).flat_map(|o| elenco(&o["risposta"]))) {
            campi(&dove, oggetto(&dove, b)?, &[BLOCCO])?;
        }
    }
    let c_e = |dove: &str, a: &str| if s.nodi.contains_key(a) { Ok(()) } else { Err(format!("{dove}: porta a «{a}», che non c’è.")) };
    for a in s.inizio.values() {
        c_e("inizio", a)?;
    }
    for p in crate::PROTAGONISTI {
        if !s.inizio.contains_key(p) {
            return Err(format!("Manca l’inizio di «{p}»."));
        }
    }
    for (id, n) in &s.nodi {
        for o in &n.opzioni {
            for a in [Some(&o.a), o.no.as_ref()].into_iter().flatten().filter(|a| *a != "resta") {
                c_e(id, a)?;
            }
            if let Some(p) = &o.prova {
                if !ABILITA.contains_key(&p.abilita) && !CAR.contains(&p.abilita.as_str()) {
                    return Err(format!("nodo «{id}»: abilità sconosciuta «{}».", p.abilita));
                }
            }
            if let Some(c) = o.costo.as_ref().filter(|c| !conosce(COSTI, &c.cosa) && !s.oggetti.contains_key(&c.cosa)) {
                return Err(format!("nodo «{id}»: non si può pagare con «{}».", c.cosa));
            }
        }
        for p in &n.passaggi {
            c_e(id, &p.a)?;
        }
        match &n.speciale {
            Some(Speciale::Battaglia { id: m, esiti, .. }) => {
                if !mappe.contains_key(m) {
                    return Err(format!("nodo «{id}»: mappa sconosciuta «{m}»."));
                }
                for a in esiti.values() {
                    c_e(id, a)?;
                }
            }
            Some(Speciale::Confronto { id: c, .. }) if !s.confronti.contains_key(c) => return Err(format!("nodo «{id}»: confronto sconosciuto «{c}».")),
            _ => {}
        }
    }
    for c in s.confronti.values() {
        c_e("confronto", &c.vinto)?;
        c_e("confronto", &c.rinuncia)?;
    }
    Ok(s)
}
