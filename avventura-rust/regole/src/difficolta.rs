//! I livelli di difficoltà. Tutti i numeri stanno in `dati/difficolta.json`: qui c'è solo come si applicano a uno scontro.
//! Una battaglia porta con sé i numeri con cui è nata, sotto `difficolta`; se mancano, le creature sono quelle dei dati.
use crate::colpi::probabilita;
use crate::dadi::Dadi;
use crate::griglia::{dist, P};
use crate::schede::{intero, json, Ia, Oggetto};
use crate::stato::*;
use crate::vista::Ostacoli;
use serde_json::{Map, Value};
use std::sync::LazyLock;

/// Il livello scelto a scontro aperto, da applicare alla calma.
const DOPO: &str = "difficolta_dopo";
static DATI: LazyLock<Oggetto> = LazyLock::new(|| json(include_str!("../dati/difficolta.json")));

/// Il livello di chi non ne ha scelto uno, e dei salvataggi di prima.
pub fn predefinita() -> &'static str {
    DATI["predefinita"].as_str().expect("difficolta.json dice qual è il livello predefinito")
}
/// I livelli, dal più facile al più difficile.
pub fn livelli() -> impl Iterator<Item = &'static Value> {
    DATI["livelli"].as_array().into_iter().flatten()
}
pub fn livello(id: &str) -> Option<&'static Value> {
    livelli().find(|l| l["id"] == id)
}
/// Quanto cambia la difficoltà delle prove fuori dalla battaglia.
pub fn prove(id: &str) -> i32 {
    livello(id).and_then(|l| intero(&l["prove"])).unwrap_or(0)
}
/// I numeri dei viaggi: ore, strade, fasce del dado, cibo. Alla pagina non si mandano.
pub fn viaggi() -> &'static Value {
    &DATI["viaggi"]
}
/// I numeri dei viaggi che cambiano col livello.
pub fn viaggi_di(id: &str) -> &'static Value {
    &livello(id).or_else(|| livello(predefinita())).expect("il livello predefinito c'è")["viaggi"]
}
/// I numeri di un livello in uno scontro: quelli generali, poi quelli scritti per quello scontro.
fn numeri(id: &str, scontro: &str) -> Option<Oggetto> {
    let mut o = Map::from_iter([("id".to_string(), Value::from(id))]);
    for (k, v) in livello(id)?["nemici"].as_object()?.iter().chain(crate::catalogo::mappe().get(scontro).and_then(|m| m["livelli"][id].as_object()).into_iter().flatten()) {
        o.insert(k.clone(), v.clone());
    }
    Some(o)
}

impl Definizione {
    /// Lo stesso scontro a un altro livello: numeri, creature in più, rinforzi.
    pub fn con_difficolta(mut self, id: &str) -> Result<Definizione, String> {
        let mut o = numeri(id, self.id.as_deref().unwrap_or("")).ok_or("Livello di difficoltà sconosciuto.")?;
        for n in o.remove("in_piu").iter().filter_map(Value::as_array).flatten().filter_map(Value::as_object) {
            self.nemici.push(Schiera::leggi(n, Lato::N, None)?);
        }
        for a in o.remove("rinforzi").iter().filter_map(Value::as_array).flatten() {
            self.arrivi.push(Arrivo::leggi(a)?);
        }
        self.difficolta = Some(o);
        Ok(self)
    }
}
impl Battaglia {
    fn livello(&self, k: &str) -> Option<&Value> {
        self.altro.get("difficolta")?.get(k)
    }
    /// Con quale livello è cominciata.
    pub fn difficolta(&self) -> Option<&str> {
        self.livello("id")?.as_str()
    }
    /// Quanto gioca bene una creatura: chi non capisce e non caccia in branco va sempre dal più vicino.
    pub(crate) fn astuzia(&self, u: usize) -> i32 {
        let s = &self.unita[u].scheda;
        if self.unita[u].lato == Lato::N && (s.capisce || s.branco) { self.livello("astuzia").and_then(intero).unwrap_or(0) } else { 0 }
    }
    /// Quanto è più pronto un nemico quando si tira l'iniziativa.
    pub(crate) fn prontezza(&self, u: usize) -> i32 {
        if self.unita[u].lato == Lato::N { self.livello("iniziativa").and_then(intero).unwrap_or(0) } else { 0 }
    }
    /// Punti ferita, precisione e danni di un nemico.
    pub(crate) fn piu_o_meno_forte(&self, fissi: &mut Oggetto) {
        if let Some((pf, x)) = fissi.get("pfMax").and_then(Value::as_f64).zip(self.livello("vita").and_then(Value::as_f64)) {
            fissi.insert("pfMax".into(), ((pf * x).round() as i64).max(1).into());
        }
        if let Some(n) = self.livello("attacchi") {
            fissi.insert("attacchi".into(), n.clone());
        }
        let di = |k| self.livello(k).and_then(intero).unwrap_or(0);
        let (colpire, danni) = (di("colpire"), di("danni"));
        for k in ["attacco", "tiro"] {
            let Some(a) = fissi.get_mut(k).and_then(Value::as_object_mut) else { continue };
            if let Some(col) = a.get("col").and_then(intero).filter(|_| colpire != 0) {
                a.insert("col".into(), (col + colpire).into());
            }
            if let Some(d) = a.get("dado").and_then(Value::as_str).and_then(Dadi::leggi).filter(|_| danni != 0) {
                let piu = d.piu + danni;
                a.insert("dado".into(), if piu == 0 { format!("{}d{}", d.n, d.facce) } else { format!("{}d{}{piu:+}", d.n, d.facce) }.into());
            }
        }
    }
    /// L'aiuto al gruppo: punti ferita temporanei all'inizio dello scontro.
    pub(crate) fn incoraggia(&mut self, u: usize) {
        if let Some(n) = self.livello("temporanei").and_then(intero).filter(|n| *n > 0 && self.unita[u].pf > 0) {
            self.unita[u].temp = Some(self.unita[u].temp.unwrap_or(0).max(n));
        }
    }
    /// Un altro livello a mappa aperta: vale per chi non si è ancora accorto della squadra. Uno scontro già cominciato finisce coi suoi numeri, e si aspetta la calma.
    pub fn adegua(&mut self, id: &str) -> Result<(), String> {
        self.altro.remove(DOPO);
        if self.esito.is_some() || self.difficolta() == Some(id) {
            return Ok(());
        }
        if self.fase == Fase::Battaglia {
            self.altro.insert(DOPO.into(), id.into());
            return Ok(());
        }
        let mut o = numeri(id, self.id.as_deref().unwrap_or("")).ok_or("Livello di difficoltà sconosciuto.")?;
        o.remove("in_piu");
        o.remove("rinforzi");
        self.altro.insert("difficolta".into(), o.into());
        for i in 0..self.unita.len() {
            let u = &self.unita[i];
            let Some(tipo) = u.scheda.tipo.clone().filter(|_| u.lato == Lato::N && u.vivo() && !u.sveglio()) else { continue };
            let (_, _, scheda) = self.scheda_di(&tipo, Lato::N)?;
            let u = &mut self.unita[i];
            u.pf = (u.pf * scheda.pf_max / u.scheda.pf_max.max(1)).max(1);
            u.scheda = scheda;
        }
        for i in 0..self.unita.len() {
            if self.unita[i].eroe() {
                self.incoraggia(i);
            }
        }
        Ok(())
    }

    pub(crate) fn adegua_dopo(&mut self) {
        if let Some(id) = self.altro.remove(DOPO) {
            let _ = self.adegua(id.as_str().unwrap_or("")); // un nome sbagliato in un salvataggio non cambia niente
        }
    }

    /* ---------- chi gioca meglio ---------- */
    /// Quanto conviene colpire `c`: quanta della sua vita se ne andrebbe, e che cosa si toglie alla squadra.
    fn convenienza(&self, u: usize, c: usize, da_lontano: bool) -> f64 {
        let (io, lui) = (&self.unita[u].scheda, &self.unita[c]);
        let media = |d: Dadi| d.n as f64 * (d.facce + 1) as f64 / 2.0 + d.piu as f64;
        let (col, male) = match (&io.tiro, &io.attacco) {
            (Some(t), _) if da_lontano => (t.col, media(t.dado)),
            (_, Some(a)) => (a.col, (media(a.dado) + a.piu.map_or(0.0, media)) * io.attacchi.max(1) as f64),
            _ => (0, 1.0),
        };
        let v = (io.branco && self.compagno_accanto(u, lui.pos) || !da_lontano && lui.cond.prono) as i32;
        let atteso = male * probabilita(col, lui.ca + self.ca_magica(c), v) as f64 / 100.0;
        let vita = lui.pf.max(1) as f64;
        (atteso / vita).min(1.0)
            + if atteso >= vita { 0.4 } else { 0.0 }
            + if self.concentrato(c).is_some() { 0.3 } else { 0.0 }
            + if lui.scheda.mischia { 0.0 } else { 0.15 }
            + if self.compagno_accanto(u, lui.pos) { 0.1 } else { 0.0 }
    }
    /// Il bersaglio di chi sceglie: fra chi può raggiungere adesso quello che conviene di più, altrimenti nessuno. `v`: nemici per distanza.
    pub(crate) fn bersaglio_migliore(&self, u: usize, v: &[(i32, u32)]) -> Option<usize> {
        let io = &self.unita[u];
        let arciere = io.scheda.ia == Ia::Arciere && io.scheda.tiro.is_some();
        let preso = v.iter().any(|(d, c)| *d <= 1 && self.in_vista(io.pos, self.unita[*c as usize].pos));
        let t = self.raggiungibili(u, if self.fermato(u) { 0 } else { self.cammino(u).max(0) }, Ostacoli::Tutti, None);
        let mut posti: Vec<P> = t.libere().map(|k| self.forma.punto(k)).collect();
        self.rendi(t);
        posti.push(io.pos);
        let mut meglio: Option<(f64, usize)> = None;
        for (d, c) in v.iter().map(|(d, c)| (*d, *c as usize)).filter(|(_, c)| self.unita[*c].lato != Lato::C) {
            let q = self.unita[c].pos;
            let accanto = d <= 1 && self.in_vista(io.pos, q);
            let tira = arciere && !preso && self.impedimento_arma(u, io.scheda.tiro.as_ref().map(|t| t.arma), c).is_none();
            let arriva = accanto || !tira && self.vede(u, q) && posti.iter().any(|p| dist(*p, q) <= 1 && self.in_vista(*p, q));
            if !tira && !arriva {
                continue;
            }
            // andarsene da chi si ha accanto costa un attacco di opportunità
            let n = self.convenienza(u, c, tira) - if preso && !accanto { 0.35 } else { 0.0 };
            if meglio.is_none_or(|m| n > m.0 + 1e-9) {
                meglio = Some((n, c));
            }
        }
        meglio.map(|m| m.1)
    }
    /// Un arciere che ha già tirato usa i passi che restano per stare lontano, senza perdere di vista la squadra.
    pub(crate) fn si_allontana(&self, u: usize, v: &[(i32, u32)]) -> Option<P> {
        let io = &self.unita[u];
        let gittata = io.scheda.tiro.as_ref().filter(|_| io.scheda.ia == Ia::Arciere)?.arma.gittata?[0];
        let nemici: Vec<P> = v.iter().map(|(_, c)| self.unita[*c as usize].pos).collect();
        let lontano = |p: P| nemici.iter().map(|q| dist(p, *q)).min().unwrap_or(0);
        let ora = lontano(io.pos);
        if self.fermato(u) || ora <= 1 || ora > 6 || self.cammino(u) < 1 {
            return None;
        }
        let t = self.raggiungibili(u, self.cammino(u), Ostacoli::Tutti, None);
        let bene = |p: P| lontano(p) <= gittata.min(8) && nemici.iter().any(|q| self.in_vista(p, *q));
        let mut meglio = (ora, 0, io.pos);
        for k in t.libere() {
            let p = self.forma.punto(k);
            if (lontano(p), -t.costo(k)) > (meglio.0, -meglio.1) && lontano(p) > ora && bene(p) {
                meglio = (lontano(p), t.costo(k), p);
            }
        }
        self.rendi(t);
        Some(meglio.2).filter(|p| *p != io.pos)
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    /// La tabella è completa: quattro livelli, e gli scontri nominano solo livelli e mappe che esistono.
    #[test]
    fn tabella() {
        let l: Vec<&str> = livelli().map(|l| l["id"].as_str().unwrap()).collect();
        assert_eq!(l, ["racconto", "equilibrata", "tattica", "implacabile"]);
        assert!(livello(predefinita()).is_some());
        for l in livelli() {
            assert!(["nome", "testo"].iter().all(|k| l[k].as_str().is_some_and(|t| !t.is_empty())) && l["nemici"].is_object());
            assert!(prove(l["id"].as_str().unwrap()).abs() <= 2);
        }
        for (s, m) in crate::catalogo::mappe() {
            let Some(o) = m["livelli"].as_object() else { continue };
            for id in o.keys() {
                assert!(livello(id).is_some(), "{s}: {id}");
            }
            for id in &l {
                assert!(Definizione::leggi(m).unwrap().con_difficolta(id).is_ok_and(|d| d.difficolta.is_some()));
            }
        }
        assert!(Definizione::leggi(&crate::catalogo::mappe()["fontana"]).unwrap().con_difficolta("boh").is_err());
    }
}
