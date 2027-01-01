//! Quanto pesa ogni classe in una squadra: le stesse battaglie, cambiando solo il quarto personaggio.
//!   cargo run --release -p storia --example forza [livello] [classe] [razze]
//! Con `razze` cambia solo la razza di quella classe: tutte le sottorazze e due draghi, coi bonus dove servono alla classe.
use regole::schede::{livello5, personaggio};
use regole::{Azione, Battaglia, Definizione, Evento, Lato, Opzioni, Rng};
use serde_json::{json, Value};
use storia::{creazione, schede};

const PROVE: i64 = 400;

fn eroe(classe: &str, liv: i32, piu: &Value) -> Value {
    let mut s = creazione::proposta(classe).unwrap();
    s["nome"] = json!("Io");
    for (k, v) in piu.as_object().unwrap() {
        s[k] = v.clone();
    }
    let mut p = creazione::crea(&s).unwrap();
    p["avanza"] = piu["avanza"].clone();
    al_livello(p, liv)
}
fn al_livello(p: Value, liv: i32) -> Value {
    match liv {
        5 => livello5(&p).unwrap(),
        2 => {
            let mut o = schede::recluta(p.as_object().unwrap().clone());
            schede::sali(&mut o, None);
            o.into()
        }
        _ => p,
    }
}
/// Vittorie, eroi a terra, danni fatti da «io» per round, punti ferita rimasti alla squadra in centesimi.
fn gioca(io: &Value, liv: i32, def: &Definizione) -> [f64; 4] {
    let mut io = io.clone();
    io["id"] = json!("io");
    let gruppo: Vec<Value> = [Ok(io), Err("sera"), Err("renzo"), Err("hilde")].into_iter().map(|x| x.unwrap_or_else(|n| al_livello(personaggio(n).unwrap(), liv))).collect();
    let mut t = [0.0; 4];
    for seme in 1..=PROVE {
        let tutti = |_: &str| Some(true);
        let mut b = Battaglia::nuova(def, &gruppo, Rng { s: seme * 7919 }, &Opzioni { pozioni: 2, auto: Some(&tutti) }).unwrap();
        let (mut fatti, mut mosse) = (0, 0);
        while b.esito.is_none() && mosse < 3000 {
            mosse += 1;
            let mio = b.attivo() == Some(0);
            let az = b.decidi();
            if b.agisci(&az).is_err() {
                b.agisci(&Azione::di_tipo("fine")).unwrap();
            }
            if mio {
                fatti += b.ev.iter().map(|e| if let Evento::Danno { id, n } = e { if b.unita.iter().any(|u| u.id == *id && u.lato == Lato::N) { *n } else { 0 } } else { 0 }).sum::<i32>();
            }
        }
        let eroi: Vec<_> = b.unita.iter().filter(|u| u.eroe()).collect();
        t[0] += (b.esito.as_deref() == Some("vinta")) as i32 as f64;
        t[1] += eroi.iter().filter(|u| u.pf <= 0).count() as f64;
        t[2] += fatti as f64 / b.round.max(1) as f64;
        t[3] += 100.0 * eroi.iter().map(|u| u.pf.max(0)).sum::<i32>() as f64 / eroi.iter().map(|u| u.scheda.pf_max).sum::<i32>() as f64;
    }
    t.map(|x| x / PROVE as f64)
}
fn main() {
    let nemico = |t: &str, n: i32, x: i32, y: i32| json!({"tipo": t, "n": n, "x": x, "y": y});
    let campo = |nemici: Vec<Value>| Definizione::leggi(&json!({"id": "prato", "celle": vec![".".repeat(24); 14], "gruppo": [[4, 5], [6, 6], [6, 8], [4, 8]], "nemici": nemici})).unwrap();
    let nuovi = [
        ("paladino", json!({})), ("chierico", json!({})), ("mago", json!({})), ("ladro", json!({})), ("guerriero", json!({})),
        ("warlock", json!({"patrono": "immondo"})), ("warlock", json!({"patrono": "creditore"})), ("warlock", json!({"patrono": "creditore", "razza": "dragonide", "drago": "bronzo", "bonus": {"piu2": "car", "piu1": "cos"}})),
        ("barbaro", json!({"avanza": {"sottoclasse": "berserker"}})), ("barbaro", json!({"avanza": {"sottoclasse": "risacca"}})),
        ("ranger", json!({"avanza": {"sottoclasse": "colossi"}})), ("ranger", json!({"avanza": {"sottoclasse": "orda"}})), ("ranger", json!({"avanza": {"sottoclasse": "secche"}})),
        ("stregone", json!({"origine": "draconica"})), ("stregone", json!({"origine": "rintocco"})),
        ("bardo", json!({"avanza": {"sottoclasse": "sapienza"}})), ("bardo", json!({"avanza": {"sottoclasse": "richiami"}})),
        ("monaco", json!({"avanza": {"sottoclasse": "mano_aperta"}})), ("monaco", json!({"avanza": {"sottoclasse": "fiato"}})),
        ("druido", json!({"avanza": {"sottoclasse": "terra"}})), ("druido", json!({"avanza": {"sottoclasse": "sorgenti"}})),
    ];
    let classe = std::env::args().nth(2);
    let mut nuovi: Vec<(&str, Value)> = nuovi.into();
    if let Some(c) = classe.as_deref().filter(|_| std::env::args().nth(3).is_some()) {
        let p = &creazione::CLASSI[c]["priorita"];
        let con = |r: &str, k: &str, x: &str| (creazione::CLASSI.get_key_value(c).unwrap().0.as_str(), json!({"razza": r, k: x, "bonus": {"piu2": p[0], "piu1": p[1]}}));
        nuovi = vec![];
        for (r, l) in storia::sottorazze::SOTTORAZZE.iter() {
            nuovi.extend(l.as_object().unwrap().keys().map(|id| con(r, "sottorazza", id)));
        }
        nuovi.extend(["rosso", "verde"].map(|d| con("dragonide", "drago", d)));
        for n in &mut nuovi {
            let mut s = creazione::proposta(c).unwrap();
            s["nome"] = json!("Io");
            for (k, v) in n.1.as_object().unwrap() {
                s[k] = v.clone();
            }
            n.1 = creazione::completa(&s).unwrap();
        }
    }
    let solo: Option<i32> = std::env::args().nth(1).and_then(|a| a.parse().ok());
    for (liv, l) in [
        (1, vec![("4 annegati", campo(vec![nemico("annegato", 4, 17, 6)])), ("5 lupi", campo(vec![nemico("lupo", 5, 17, 6)]))]),
        (2, vec![("6 annegati", campo(vec![nemico("annegato", 6, 17, 6)])), ("7 lupi", campo(vec![nemico("lupo", 7, 17, 6)]))]),
        (5, vec![("12 annegati in 4 gruppi", campo(vec![nemico("annegato", 3, 17, 2), nemico("annegato", 3, 20, 7), nemico("annegato", 3, 16, 12), nemico("annegato", 3, 9, 1)])), ("14 lupi in 4 gruppi", campo(vec![nemico("lupo", 4, 17, 2), nemico("lupo", 4, 20, 7), nemico("lupo", 3, 16, 12), nemico("lupo", 3, 9, 1)])), ("16 lupi insieme", campo(vec![nemico("lupo", 16, 17, 6)]))]),
    ] {
        if solo.is_some_and(|s| s != liv) {
            continue;
        }
        for (nome, def) in &l {
            println!("\nLivello {liv}, {nome}: vinte %, a terra, danni per round, vita rimasta %");
            for (c, piu) in nuovi.iter().filter(|n| classe.as_ref().is_none_or(|c| c == n.0)) {
                let r = gioca(&eroe(c, liv, piu), liv, def);
                println!("  {:<28}{:>5.0} {:>6.2} {:>6.1} {:>5.0}", format!("{c} {}", [&piu["patrono"], &piu["razza"], &piu["sottorazza"], &piu["origine"], &piu["avanza"]["sottoclasse"]].iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(" ")), r[0] * 100.0, r[1], r[2], r[3]);
            }
        }
    }
}
