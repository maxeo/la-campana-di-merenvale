//! Quando capita qualcosa per strada, e di che tipo: un tiro per ogni ora, poi il d100. I numeri stanno in `regole/dati/difficolta.json`, sotto «viaggi».
//! Le fasce non escono mai di qui: chi gioca vede il numero del dado e la scena, niente altro.
use crate::testi::{Effetto, Se};
use regole::difficolta::{viaggi, viaggi_di};
use regole::Rng;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// Un'ora di strada o di campo, in minuti. Il giorno va da un'alba all'altra.
pub(crate) const ORA: i64 = 60;
pub(crate) const GIORNO: i64 = 24 * ORA;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Fascia {
    /// Il numero 1.
    Nefasto,
    Pericolo,
    Ostacolo,
    Stranezza,
    Aiuto,
    /// Il numero 100.
    Meraviglioso,
}
/// Le quattro di mezzo, dal numero più basso al più alto.
const DI_MEZZO: [Fascia; 4] = [Fascia::Pericolo, Fascia::Ostacolo, Fascia::Stranezza, Fascia::Aiuto];

pub(crate) fn numero(v: &Value) -> f64 {
    v.as_f64().unwrap_or(1.0)
}
/// Quattro moltiplicatori, uno per fascia. Chi manca non cambia niente.
fn quattro(v: &Value) -> [f64; 4] {
    std::array::from_fn(|i| numero(&v[i]))
}
/// La probabilità di un incontro in un'ora: base per strada per difficoltà.
pub fn soglia(strada: i32, livello: &str, campo: bool) -> f64 {
    let base = numero(&viaggi()["ore"][if campo { "campo" } else { "marcia" }]);
    base * numero(&viaggi()["strade"][strada as usize]["ore"]) * numero(&viaggi_di(livello)["ore"])
}
/// Quanti incontri al giorno al massimo.
pub fn massimo(livello: &str) -> i64 {
    viaggi_di(livello)["massimo"].as_i64().unwrap_or(4)
}
/// Che cosa sposta le fasce in questo momento.
pub struct Momento<'a> {
    pub strada: i32,
    pub livello: &'a str,
    pub notte: bool,
    pub terreno: &'a str,
    /// Le voci di `fasce.gruppo` che valgono adesso.
    pub gruppo: Vec<&'static str>,
    /// Ciò che la storia ha deciso per questo tratto.
    pub storia: Vec<[f64; 4]>,
}
/// Quanti dei 98 numeri di mezzo tocca a ogni fascia.
pub fn fasce(m: &Momento) -> [i32; 4] {
    let t = &viaggi()["fasce"];
    let mut fattori = vec![quattro(&viaggi()["strade"][m.strada as usize]["fasce"]), quattro(&viaggi_di(m.livello)["fasce"]), quattro(&t["terreni"][m.terreno])];
    if m.notte {
        fattori.push(quattro(&t["notte"]));
    }
    fattori.extend(m.gruppo.iter().map(|k| quattro(&t["gruppo"][*k])));
    fattori.extend(&m.storia);
    let (giu, su) = (numero(&t["limiti"][0]), numero(&t["limiti"][1]));
    let pesi: [f64; 4] = std::array::from_fn(|i| numero(&t["base"][i]) * fattori.iter().map(|f| f[i]).product::<f64>().clamp(giu, su));
    let (minimo, massimo) = (numero(&t["minimo"]), numero(&t["pericolo_massimo"]));
    spartisci(pesi, minimo, [massimo, 98.0, 98.0, 98.0])
}
/// I 98 numeri in proporzione ai pesi, dentro i limiti. A parità di resto vince la fascia che viene prima.
fn spartisci(pesi: [f64; 4], minimo: f64, massimi: [f64; 4]) -> [i32; 4] {
    let mut fissi: [Option<f64>; 4] = [None; 4];
    let quote = loop {
        let liberi: f64 = (0..4).filter(|i| fissi[*i].is_none()).map(|i| pesi[i]).sum();
        let restano = 98.0 - fissi.iter().flatten().sum::<f64>();
        let quote: [f64; 4] = std::array::from_fn(|i| fissi[i].unwrap_or(restano * pesi[i] / liberi));
        let Some(i) = (0..4).find(|i| fissi[*i].is_none() && !(minimo..=massimi[*i]).contains(&quote[*i])) else { break quote };
        fissi[i] = Some(quote[i].clamp(minimo, massimi[i]));
    };
    let mut o = quote.map(|q| q.floor() as i32);
    let mut l = [0, 1, 2, 3];
    l.sort_by(|a, b| quote[*b].fract().total_cmp(&quote[*a].fract()).then(a.cmp(b)));
    let manca = 98 - o.iter().sum::<i32>();
    for i in l.into_iter().take(manca as usize) {
        o[i] += 1;
    }
    o
}
/// A quale fascia tocca un numero del d100.
pub fn fascia(n: i32, quanti: [i32; 4]) -> Fascia {
    if n <= 1 {
        return Fascia::Nefasto;
    }
    if n >= 100 {
        return Fascia::Meraviglioso;
    }
    let mut fino = 1;
    for (f, q) in DI_MEZZO.into_iter().zip(quanti) {
        fino += q;
        if n <= fino {
            return f;
        }
    }
    Fascia::Aiuto
}

/* ---------- eventi composti ---------- */
/// Un pezzo di evento: dove e quando può capitare.
#[derive(Clone, Debug, Deserialize)]
pub struct Pezzo {
    pub testo: String,
    #[serde(default)]
    pub terreni: Vec<String>,
    /// Solo di notte, o solo di giorno.
    pub notte: Option<bool>,
    #[serde(default)]
    pub effetti: Vec<Effetto>,
    #[serde(default)]
    pub minuti: i64,
}
/// Un evento breve è chi o che cosa si incontra, che cosa succede, come va a finire.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Tabella {
    pub chi: Vec<Pezzo>,
    pub cosa: Vec<Pezzo>,
    pub esito: Vec<Pezzo>,
}
/// Come il diario racconta il numero uscito.
#[derive(Clone, Debug, Deserialize)]
pub struct Frase {
    pub testo: String,
    #[serde(default)]
    pub terreni: Vec<String>,
    pub notte: Option<bool>,
    /// Solo per l'1 o solo per il 100.
    pub solo: Option<i32>,
}
/// Ciò che la storia cambia nelle fasce di una strada.
#[derive(Clone, Debug, Deserialize)]
pub struct Spinta {
    pub se: Option<Se>,
    pub per: [f64; 4],
}
pub type Casuali = BTreeMap<Fascia, Tabella>;

/// Pesca un elemento adatto. Se si può, uno che non è uscito da poco: `recenti` ricorda gli ultimi testi.
pub(crate) fn pesca<'a, T>(l: &'a [T], buono: impl Fn(&T) -> bool, testo: impl Fn(&T) -> &str, recenti: &mut Vec<String>, dadi: &mut Rng) -> Option<&'a T> {
    let adatti: Vec<&T> = l.iter().filter(|x| buono(x)).collect();
    let quando = |x: &T| recenti.iter().rposition(|r| *r == impronta(testo(x)));
    let nuovi: Vec<&T> = adatti.iter().copied().filter(|x| quando(x).is_none()).collect();
    // se sono già usciti tutti, torna quello che manca da più tempo
    let x = if nuovi.is_empty() { adatti.into_iter().min_by_key(|x| quando(x))? } else { nuovi[dadi.dado(nuovi.len() as i32) as usize - 1] };
    recenti.push(impronta(testo(x)));
    let troppi = recenti.len().saturating_sub(24);
    recenti.drain(..troppi);
    Some(x)
}
/// La prima frase di un testo: basta quella, nel diario.
pub(crate) fn prima_frase(t: &str) -> &str {
    let mut l = t.char_indices().peekable();
    while let Some((i, c)) = l.next() {
        if !matches!(c, '.' | '!' | '?' | '…') {
            continue;
        }
        let mut fine = i + c.len_utf8();
        if let Some((k, x)) = l.peek().filter(|(_, x)| *x == '»') {
            fine = k + x.len_utf8();
        }
        if t[fine..].is_empty() || t[fine..].starts_with(char::is_whitespace) {
            return &t[..fine];
        }
    }
    t
}
/// Un testo in poche lettere, per ricordarlo nel salvataggio.
fn impronta(t: &str) -> String {
    format!("{:08x}", hash(t))
}
pub(crate) fn hash(t: &str) -> u32 {
    t.bytes().fold(0x811c_9dc5_u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193))
}
/// L'ora del giorno, a parole. Le otto ore di marcia, con le soste, vanno dalle sette alle cinque del pomeriggio; il resto è sera e notte.
pub fn orologio(minuti: i64, giornata: i64, campo: bool) -> String {
    let h = if campo { 17.0 + (minuti - giornata).max(0) as f64 * 14.0 / (GIORNO - giornata) as f64 } else { 7.0 + minuti as f64 * 10.0 / giornata as f64 };
    match (h.round() as i64) % 24 {
        0 => "a mezzanotte".into(),
        12 => "a mezzogiorno".into(),
        1 => "verso l’una di notte".into(),
        13 => "verso l’una".into(),
        h @ 2..=5 => format!("verso le {h} di notte"),
        h => format!("verso le {h}"),
    }
}
