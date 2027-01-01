//! I tratti di razze e sottorazze che non sono caratteristiche, resistenze o incantesimi. Nei file comuni ci sono solo gli agganci.
//! Le schede di prima non hanno «stirpe»: per loro non cambia niente.
use crate::dadi::D20;
use crate::griglia::P;
use crate::schede::{num, oggetto, vero, Oggetto, Scheda};
use crate::stato::*;
use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stirpe {
    /// Un 1 sul d20 si ritira (SRD 5.2.1, Fortuna dell'halfling).
    pub fortuna: bool,
    /// Passa sulla casella di chi è più grande.
    pub attraversa: bool,
    /// Si nasconde in piena luce accanto a un compagno più grande.
    pub dietro: bool,
    pub guado: bool,
    /// Un dado in più nei critici in mischia.
    pub selvaggio: bool,
    pub veleno: bool,
    pub iniziativa: i32,
    /// Caselle in più in ogni salto.
    pub salto: i32,
    pub ca: i32,
    /// Si aggiunge a ogni tiro salvezza.
    pub ts: i32,
}
impl Stirpe {
    pub(crate) fn leggi(o: &Oggetto) -> Result<Stirpe, String> {
        let s = match o.get("stirpe") {
            None | Some(Value::Null) => return Ok(Stirpe::default()),
            Some(s) => oggetto(s)?,
        };
        let (si, n) = (|k: &str| vero(s.get(k)), |k: &str| num(s, k).map(Option::unwrap_or_default));
        Ok(Stirpe {
            fortuna: si("fortuna"),
            attraversa: si("attraversa"),
            dietro: si("dietro"),
            guado: si("guado"),
            selvaggio: si("selvaggio"),
            veleno: si("veleno"),
            iniziativa: n("iniziativa")?,
            salto: n("salto")?,
            ca: n("ca")?,
            ts: n("ts")?,
        })
    }
}
/// Il punto ferita in più per livello della Robustezza nanica. I nani di prima e Hilde ce l'hanno; quelli delle montagne no.
pub fn robusto(p: &Oggetto) -> i32 {
    let razza = p.get("chiavi").and_then(|c| c.get("razza")).or(p.get("razza")).and_then(Value::as_str);
    (matches!(razza, Some("nano" | "Nano" | "Nana")) && p.get("sottorazza").is_none_or(|s| s != "montagne")) as i32
}
/// Un incantesimo che viene dalla razza: non conta fra quelli della classe.
pub fn di_razza(p: &Oggetto, id: &str) -> bool {
    p.get("stirpe").and_then(|s| s.get("magie")).and_then(Value::as_array).is_some_and(|l| l.iter().any(|m| m == id))
}
/// Dove si contano gli usi senza slot di un incantesimo della razza, se ne ha.
pub fn usi_propri<'a>(p: &'a Oggetto, id: &str) -> Option<&'a str> {
    p.get("stirpe")?.get("propri")?.get(id)?.as_str()
}

/// Quanto è probabile che il d20 dia `n`, con vantaggio (1) o svantaggio (-1), per chi ritira gli 1 oppure no.
pub fn peso(n: i32, v: i32, fortuna: bool) -> f64 {
    let base = match v {
        0 => 20,
        1.. => 2 * n - 1,
        _ => 41 - 2 * n,
    } as f64
        / 400.0;
    if !fortuna {
        return base;
    }
    match (v, n) {
        (0, 1) => 1.0 / 400.0,
        (0, _) => base + 1.0 / 400.0,
        (1.., 1) => 1.0 / 8000.0,
        (1.., _) => base + 1.0 / 8000.0,
        (_, 1) => 2.9 / 400.0,
        _ => base + (41 - 2 * n) as f64 / 4000.0,
    }
}
/// La stessa cosa per chi deve fare almeno un certo numero, che con un tiro solo uscirebbe con probabilità `q`.
pub(crate) fn in_piu(q: f64, v: i32) -> f64 {
    match v {
        0 => q / 20.0,
        1.. => q / 400.0,
        _ => q * q / 10.0,
    }
}
/// Quando un d20 si ritira, per calcolare le probabilità.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ritiro {
    Mai,
    /// Fortuna: solo gli 1.
    Uno,
    /// Ispirazione eroica: il primo tiro fallito.
    Fallito,
}
/// Quanto aggiunge l'Ispirazione eroica a un tiro che riesce con probabilità `q` per ogni dado. Con lo svantaggio serve che l'altro dado sia già buono.
fn dopo_fallito(q: f64, v: i32) -> f64 {
    match v {
        0 => (1.0 - q) * q,
        1.. => (1.0 - q) * (1.0 - q) * q,
        _ => 2.0 * q * (1.0 - q) * q,
    }
}
impl Ritiro {
    pub(crate) fn in_piu(self, q: f64, v: i32) -> f64 {
        match self {
            Ritiro::Mai => 0.0,
            Ritiro::Uno => in_piu(q, v),
            Ritiro::Fallito => dopo_fallito(q, v),
        }
    }
}
/// Probabilità di fare almeno `serve` potendo ritirare il primo fallimento. `dadi`: ciò che può dare ogni dado in più, con la stessa probabilità.
pub fn con_eroica(serve: i32, v: i32, dadi: &[i32]) -> f64 {
    let uno = |d: &i32| {
        let q = ((21 + d - serve) as f64 / 20.0).clamp(0.0, 1.0);
        dopo_fallito(q, v) + if v > 0 { 1.0 - (1.0 - q) * (1.0 - q) } else if v < 0 { q * q } else { q }
    };
    dadi.iter().map(uno).sum::<f64>() / dadi.len() as f64
}
/// Ritira il dado tenuto, se col nuovo può uscire almeno `serve`. Vero se l'ha fatto.
pub fn ritira_fallito(rng: &mut crate::Rng, r: &mut D20, serve: i32) -> bool {
    let Some(i) = r.v.iter().position(|x| *x == r.n).filter(|_| r.n < serve && serve <= 20) else { return false };
    if r.verso < 0 && r.v.iter().enumerate().any(|(k, x)| k != i && *x < serve) {
        return false;
    }
    r.v[i] = rng.dado(20);
    r.n = r.v.iter().copied().reduce(|a, b| if r.verso > 0 { a.max(b) } else { a.min(b) }).unwrap_or(r.n);
    true
}
/// Ritira un 1 tenuto, una volta sola. Vero se è successo.
pub fn ritira(rng: &mut crate::Rng, r: &mut D20, v: i32) -> bool {
    let Some(i) = r.v.iter().position(|x| *x == 1).filter(|_| r.n == 1) else { return false };
    r.v[i] = rng.dado(20);
    r.n = r.v.iter().copied().reduce(|a, b| if v > 0 { a.max(b) } else { a.min(b) }).unwrap_or(1);
    true
}

impl Battaglia {
    /// Il d20 di `u`: per chi ha la Fortuna un 1 si ritira.
    pub(crate) fn d20_di(&mut self, u: usize, v: i32) -> D20 {
        let mut r = self.rng.d20(v);
        if self.unita[u].scheda.stirpe.fortuna && ritira(&mut self.rng, &mut r, v) {
            self.scrivi(format!("{} fa 1 e ritira: Fortuna.", self.unita[u].nome));
        }
        r
    }
    fn ha_eroica(&self, u: usize) -> bool {
        self.unita[u].ris("eroica") > 0 && !self.spento(u, "ispirazione_eroica")
    }
    pub(crate) fn ritiro(&self, u: usize) -> Ritiro {
        if self.unita[u].scheda.stirpe.fortuna {
            Ritiro::Uno
        } else if self.ha_eroica(u) {
            Ritiro::Fallito
        } else {
            Ritiro::Mai
        }
    }
    /// Ispirazione eroica (SRD 5.2.1): il primo d20 fallito si ritira, se il nuovo può bastare. `serve`: quanto deve fare il dado. Vero se l'ha ritirato.
    pub(crate) fn eroica(&mut self, u: usize, r: &mut D20, serve: i32) -> bool {
        let prima = r.n;
        if !self.ha_eroica(u) || !ritira_fallito(&mut self.rng, r, serve) {
            return false;
        }
        let n = self.unita[u].ris("eroica") - 1;
        self.unita[u].metti_ris("eroica", n);
        self.scrivi(format!("{} fa {prima} e ritira: Ispirazione eroica. Ora fa {}.", self.unita[u].nome, r.n));
        true
    }
    /// `u` può passare sulla casella di `v`, anche se è un nemico.
    pub(crate) fn passa_sotto(&self, u: usize, v: usize) -> bool {
        let s = &self.unita[u].scheda;
        s.stirpe.attraversa && self.unita[v].scheda.taglia > s.taglia
    }
    /// Il goblin dei vicoli passato sotto un nemico: il prossimo attacco del turno ha vantaggio.
    pub(crate) fn sbuca(&mut self, u: usize, la: P) {
        if self.unita[u].ris("sotto") < 1 || !self.chi_e(la).is_some_and(|c| self.nemico_di(u, c)) {
            return;
        }
        if let Some(a) = &mut self.unita[u].az {
            a.sotto = true;
            self.unita[u].metti_ris("sotto", 0);
            self.scrivi(format!("{} passa sotto {}: il prossimo attacco ha vantaggio.", self.unita[u].nome, self.unita[self.chi_e(la).unwrap_or(u)].nome));
        }
    }
    pub(crate) fn sbucato(&self, u: usize) -> bool {
        self.attivo() == Some(u) && self.unita[u].az.as_ref().is_some_and(|a| a.sotto)
    }
    /// Furtività innata: basta un compagno più grande accanto.
    pub(crate) fn dietro_a_qualcuno(&self, u: usize) -> bool {
        let io = &self.unita[u];
        io.scheda.stirpe.dietro && self.vicini_vivi(io.pos).into_iter().any(|v| v != u && self.unita[v].lato == io.lato && self.unita[v].scheda.taglia > io.scheda.taglia)
    }
    /// Resistenza implacabile: resta in piedi con 1, se il colpo non lo ucciderebbe subito.
    pub(crate) fn non_cade(&mut self, c: usize, pf: i32) -> bool {
        let u = &self.unita[c];
        if u.ris("implacabile") < 1 || !u.eroe() || -pf >= u.scheda.pf_max {
            return false;
        }
        self.unita[c].metti_ris("implacabile", 0);
        self.unita[c].pf = 1;
        self.scrivi(format!("{} dovrebbe cadere e resta in piedi: Resistenza implacabile.", self.unita[c].nome));
        true
    }
    /// Scarica di adrenalina: lo scatto costa l'azione bonus.
    pub(crate) fn adrenalina(&self, u: usize) -> bool {
        self.unita[u].cond.forma.is_none() && self.unita[u].ris("adrenalina") > 0 && self.az(u).bonus > 0
    }
}
/// Quanto cura la Mano di luce, oltre al dado.
pub fn mano_luce(s: &Scheda) -> i32 {
    s.liv.max(1)
}
