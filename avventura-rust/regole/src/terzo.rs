//! Ciò che arriva col 3° livello: Campione, Furfante, Giuramento di Devozione, deviare proiettili e gli incantesimi di 2° livello
//! che non bastava scrivere nei dati. Le pagine sono quelle della SRD 5.1 italiana.
use crate::dadi::Dadi;
use crate::effetti::Salvezza;
use crate::griglia::{dist, P};
use crate::magie::cura_in_piu;
use crate::schede::{magia, Arma, Magia, CARISMA, DES};
use crate::stato::*;

/// Nove metri.
const VICINO: i32 = 6;
/// Quante creature cura una preghiera (SRD p. 191).
const PREGHIERA: usize = 6;

/// I poteri del giuramento: si comandano come incantesimi e spendono Incanalare divinità.
pub(crate) fn incanalata(m: &Magia) -> bool {
    matches!(&*m.id, "arma_consacrata" | "scacciare_sacrileghi")
}

impl Battaglia {
    fn via_del(&self, u: usize, sotto: &str) -> bool {
        *self.unita[u].scheda.doti.sottoclasse == *sotto
    }
    pub(crate) fn paralizzato(&self, u: usize) -> bool {
        self.ha_effetto(u, "blocca_persone")
    }
    /// Arma consacrata: il Carisma in più a ogni tiro per colpire con l'arma (SRD p. 41).
    pub(crate) fn sacra(&self, u: usize, w: Option<&Arma>) -> i32 {
        if w.is_some() && self.ha_effetto(u, "arma_consacrata") { self.unita[u].scheda.modif(CARISMA).max(1) } else { 0 }
    }
    /// I non morti che si possono scacciare: entro nove metri, e che vedono o sentono.
    pub(crate) fn da_scacciare(&self, u: usize) -> Vec<usize> {
        let q = self.unita[u].pos;
        self.nemici(u).filter(|c| self.unita[*c].vivo() && (self.unita[*c].scheda.non_morto || &*self.unita[*c].scheda.natura == "immondo") && dist(q, self.unita[*c].pos) <= VICINO && !self.ha_effetto(*c, "scacciare_sacrileghi")).collect()
    }
    /// Mani veloci: il Furfante usa le cose con l'azione bonus (SRD p. 29).
    pub(crate) fn mani_veloci(&self, u: usize) -> bool {
        self.via_del(u, "furfante") && self.az(u).bonus > 0
    }
    pub(crate) fn spendi_mano(&mut self, u: usize, svelto: bool) {
        let a = self.az_mut(u);
        if svelto { a.bonus -= 1 } else { a.azione -= 1 }
    }
    /// Deviare proiettili: la reazione toglie 1d10, la Destrezza e il livello a un colpo da lontano (SRD p. 35).
    pub(crate) fn devia(&mut self, c: usize) -> i32 {
        let v = &self.unita[c];
        if &*v.scheda.doti.classe != "monaco" || v.scheda.liv < 3 || v.reaz.unwrap_or(0) < 1 || v.pf <= 0 || v.cond.forma.is_some() || self.incapacitato(c) || self.distolto(c) {
            return 0;
        }
        let piu = v.scheda.modif(DES) + v.scheda.liv;
        self.unita[c].reaz = Some(0);
        let n = self.rng.dado(10) + piu;
        self.scrivi(format!("{} devia il colpo con la mano: {n} danni in meno.", self.unita[c].nome));
        n
    }
    /// Passare senza tracce: +10 a chi sta vicino a chi l'ha lanciato (SRD p. 189).
    pub(crate) fn senza_tracce(&self, u: usize) -> i32 {
        let io = &self.unita[u];
        let vicino = |e: &Effetto| &*e.m.id == "passare_senza_tracce" && self.unita[e.di as usize].lato == io.lato && dist(self.unita[e.di as usize].pos, io.pos) <= VICINO;
        if self.effetti.iter().any(vicino) { 10 } else { 0 }
    }
    /// Chi attacca o lancia un incantesimo smette di essere invisibile (SRD p. 173).
    pub(crate) fn si_mostra(&mut self, u: usize) {
        if let Some(i) = self.effetto_su(u, "invisibilita") {
            self.togli_da(i, u);
            self.scrivi(format!("{} torna visibile.", self.unita[u].nome));
        }
    }
    /// Alla fine di ogni turno chi è bloccato o accecato riprova il tiro salvezza.
    pub(crate) fn ritenta(&mut self, u: usize) {
        for (id, bene, male) in [("blocca_persone", "Torna a muoversi.", "Resta paralizzato."), ("cecita_sordita", "Torna a vedere.", "Non vede ancora niente.")] {
            let Some(i) = self.effetto_su(u, id) else { continue };
            let (m, cd) = (self.effetti[i].m, self.effetti[i].cd);
            let s = self.salvezza(u, m, None, cd, 0);
            let nome = crate::schede::NOMI_CAR[s.ts];
            let (ok, come) = self.salva(u, s);
            self.scrivi(format!("{}, tiro salvezza su {nome}: {come}. {}", self.unita[u].nome, if ok { bene } else { male }));
            if let Some(i) = self.effetto_su(u, id).filter(|_| ok) {
                self.togli_da(i, u);
            }
        }
    }
    /// Bagliore lunare: brucia chi comincia il turno nella luce (SRD p. 135).
    pub(crate) fn sotto_la_luna(&mut self, u: usize) {
        let q = self.unita[u].pos;
        let Some(e) = self.effetti.iter().find(|e| &*e.m.id == "bagliore_lunare" && e.zona.contains(&q)) else { return };
        if !self.unita[u].vivo() {
            return;
        }
        let (m, cd, di) = (e.m, e.cd, e.di as usize);
        let base = self.rng.tira(m.dado, false);
        let (ok, come) = self.salva(u, Salvezza { cd, ..self.salvezza(u, m, None, cd, 0) });
        let n = if ok { base / 2 } else { base };
        self.scrivi(format!("La luce della luna investe {}, tiro salvezza su Costituzione: {come}. {n} danni.", self.unita[u].nome));
        self.ferisci(u, n, &m.tipo, false);
        self.abbatte(di, u);
    }
    /// Passo velato: sparisce e ricompare; nessuna presa lo trattiene (SRD p. 189).
    pub(crate) fn passa_oltre(&mut self, u: usize, q: P) {
        let da = self.unita[u].pos;
        self.libera_casella(u);
        self.unita[u].pos = q;
        self.unita[u].cond.afferrato = None;
        self.unita[u].cond.trattenuto = false;
        self.occupa_casella(u);
        if let Some(i) = self.effetto_su(u, "intralciare") {
            self.togli_da(i, u);
        }
        self.ev.push(Evento::Muovi { id: self.unita[u].id.clone(), via: vec![[da.x, da.y], [q.x, q.y]], insieme: false, come: Some("salto") });
        self.scrivi(format!("{} svanisce in una nebbia d’argento e ricompare più in là.", self.unita[u].nome));
        if self.unta(q) {
            self.scivola(u);
        }
    }
    /// Una casella libera accanto: per sapere se Passo velato si può lanciare.
    pub fn casella_vicina(&self, u: usize) -> Option<P> {
        let q = self.unita[u].pos;
        (-1..=1).flat_map(|x| (-1..=1).map(move |y| crate::p(q.x + x, q.y + y))).find(|q| self.forma.dentro(*q) && !self.forma.blocca(*q) && self.chi_e(*q).is_none())
    }
    pub(crate) fn puo_pregare_per(&self, v: &Unita) -> bool {
        v.lato == Lato::G && v.vivo() && v.pf < v.scheda.pf_max
    }
    /// Preghiera di guarigione: fino a sei compagni insieme, i più feriti per primi.
    pub(crate) fn prega(&mut self, u: usize, m: &Magia, f: Dadi, piu: i32) {
        let s = &self.unita[u].scheda;
        let forte = s.modif(s.inc_car) + cura_in_piu(s.cura_piu, piu + m.liv - 1);
        let mut l: Vec<usize> = (0..self.unita.len()).filter(|i| self.puo_pregare_per(&self.unita[*i])).collect();
        l.sort_by_key(|i| self.unita[*i].pf - self.unita[*i].scheda.pf_max);
        self.scrivi(format!("{} lancia {}.", self.unita[u].nome, m.nome_minuscolo));
        for c in l.into_iter().take(PREGHIERA) {
            let n = self.rng.tira(f, false) + forte;
            self.cura(c, n);
        }
    }

    /* ---------- chi gioca da solo ---------- */
    /// Gli incantesimi di 2° livello e i poteri del giuramento, quando valgono lo slot; `n` sono i nemici che vede, dal più vicino.
    pub(crate) fn decidi_terzo(&self, u: usize, n: &[usize]) -> Option<Azione> {
        let (io, az) = (&self.unita[u], self.az(u));
        if io.cond.forma.is_some() {
            return None;
        }
        let primo = *n.first()?;
        let su = |m: &Magia, c: usize| Azione { id: Some(m.id.clone()), a: Some(self.unita[c].id.clone()), ..Azione::di_tipo("magia") };
        let sa = |id: &str| magia(id).filter(|_| io.scheda.conosce(id));
        let puo = |m: &Magia, c: usize| self.impedimento_magia(u, m, self.unita[c].pos).is_none() && self.inutile(u, m, c).is_none();
        if let Some(m) = sa("arma_spirituale").filter(|_| az.bonus > 0) {
            let gia = self.da_spostare(u, m).is_some();
            if (gia || !az.magia_piena && io.slot_per(2).is_some()) && puo(m, primo) {
                return Some(su(m, primo));
            }
        }
        if az.azione < 1 {
            return None;
        }
        if let Some(m) = sa("scacciare_sacrileghi").filter(|m| !self.soffio_finito(u, m) && self.da_scacciare(u).len() > 1) {
            return Some(su(m, u));
        }
        let libera = |m: &&Magia| io.slot_per(m.liv).is_some() && !az.magia_bonus;
        if let Some(a) = sa("frantumare").filter(libera).and_then(|m| self.su_molti(u, n, m)) {
            return Some(a);
        }
        let forte = |c: &&usize| self.unita[**c].pf >= 12;
        if let Some(m) = sa("blocca_persone").filter(libera).filter(|_| self.concentrato(u).is_none()) {
            if let Some(c) = n.iter().filter(forte).find(|c| puo(m, **c)) {
                return Some(su(m, *c));
            }
        }
        let m = sa("raggio_rovente").filter(libera)?;
        n.iter().filter(forte).find(|c| puo(m, **c)).map(|c| su(m, *c))
    }
}
