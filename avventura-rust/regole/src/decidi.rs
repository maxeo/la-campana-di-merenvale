//! Chi gioca da solo: nemici, alleati e compagni in automatico.
use crate::griglia::{dist, LONTANISSIMO, P};
use crate::schede::{magia, Arma, Genere, Ia, Magia, Testo};
use crate::stato::*;
use crate::vista::Ostacoli;

fn vai(q: P) -> Azione {
    Azione { x: Some(q.x), y: Some(q.y), ..Azione::di_tipo("muovi") }
}

impl Battaglia {
    /// La prossima azione di chi è di turno.
    pub fn decidi(&self) -> Azione {
        let Some(u) = self.attivo() else { return Azione::di_tipo("fine") };
        if self.unita[u].pf <= 0 || self.bloccato(u) {
            return Azione::di_tipo("fine");
        }
        if self.unita[u].cond.prono && !self.fermato(u) && self.az(u).mov > 0 && self.passi(u) >= 0 {
            return Azione::di_tipo("alzati");
        }
        let az = if self.unita[u].scheda.tipo.is_some() { self.decidi_creatura(u) } else { self.decidi_compagno(u) };
        az.unwrap_or_else(|| Azione::di_tipo("fine"))
    }
    fn contro(&self, t: &'static str, c: usize) -> Option<Azione> {
        Some(Azione { a: Some(self.unita[c].id.clone()), ..Azione::di_tipo(t) })
    }
    fn colpisci(&self, arma: Option<&Arma>, c: usize) -> Option<Azione> {
        Some(Azione { arma: arma.map(|w| w.id.clone()), ..self.contro("attacca", c)? })
    }
    fn lancia_su(&self, id: &Testo, c: usize) -> Option<Azione> {
        Some(Azione { id: Some(id.clone()), ..self.contro("magia", c)? })
    }
    /// Il passo migliore, con il movimento che resta, per arrivare a `vicino` caselle da `q`.
    pub(crate) fn passo_verso(&self, u: usize, q: P, vicino: i32) -> Option<P> {
        let mov = self.cammino(u);
        if self.fermato(u) || mov < 1 {
            return None;
        }
        let t = self.raggiungibili(u, mov, Ostacoli::Tutti, None);
        let campo = self.forma.campo(q);
        let mut m: Option<(u16, i32, usize)> = None;
        for k in t.libere() {
            let qui = self.forma.punto(k);
            let d = if dist(qui, q) <= vicino && self.in_vista(qui, q) { 0 } else { campo[k] };
            // a parità vince la casella trovata per prima
            if m.is_none_or(|m| (d, t.costo(k)) < (m.0, m.1)) {
                m = Some((d, t.costo(k), k));
            }
        }
        self.rendi(t);
        m.filter(|m| m.0 < LONTANISSIMO).map(|m| self.forma.punto(m.2)).filter(|q| *q != self.unita[u].pos)
    }
    fn decidi_creatura(&self, u: usize) -> Option<Azione> {
        let (pos, lato, ia) = (self.unita[u].pos, self.unita[u].lato, self.unita[u].scheda.ia);
        let (azione, mov) = (self.az(u).azione != 0, self.az(u).mov);
        if self.sorpreso(u) {
            return None;
        }
        let ancora = azione || self.az(u).attacchi.unwrap_or(0) > 0;
        if self.trattenuto(u) && azione {
            return Some(Azione::di_tipo("libera"));
        }
        if let Forse::C(r) = self.unita[u].cond.rumore {
            if mov > 0 && dist(pos, r) > 1 {
                if let Some(q) = self.passo_verso(u, r, 1) {
                    return Some(vai(q));
                }
            }
            return Some(Azione { scorda: true, ..Azione::di_tipo("fine") });
        }
        // il più vicino che percepisce; il branco preferisce chi ha già un compagno addosso
        let mut v: Vec<(i32, u32)> = Vec::new();
        for (i, c) in self.unita.iter().enumerate() {
            if c.lato != lato && (c.lato != Lato::C || lato == Lato::N) && c.vivo() && !self.affascinato_da(u, i) && !self.non_lo_riguarda(u, c.pos) {
                v.push((dist(pos, c.pos), i as u32));
            }
        }
        v.sort_unstable(); // a pari distanza, chi è in campo da prima
        if let Some(chi) = self.richiamo(u).filter(|c| v.iter().any(|x| x.1 == *c as u32)) {
            v.retain(|x| x.1 == chi as u32);
        }
        let ritegno = self.ritegno();
        let (mut scelto, mut meglio) = (None, f64::INFINITY);
        for (d, c) in &v {
            let c = *c as usize;
            if *d as f64 + ritegno.min(0.0) > meglio {
                break;
            }
            let q = self.unita[c].pos;
            if *d > 8 && !self.vede(u, q) {
                continue;
            }
            let peso = *d as f64 + if self.unita[c].lato == Lato::C { ritegno } else { 0.0 } + if ia == Ia::Branco && !self.compagno_accanto(u, q) { 0.5 } else { 0.0 };
            if peso < meglio {
                (meglio, scelto) = (peso, Some(c));
            }
        }
        let astuto = self.astuzia(u) > 0;
        if let Some(c) = scelto.filter(|c| astuto && !(ritegno < 0.0 && self.unita[*c].lato == Lato::C)).and_then(|_| self.bersaglio_migliore(u, &v)) {
            scelto = Some(c);
        }
        let Some(scelto) = scelto else { return self.cerca(u, v.first().map(|x| x.1 as usize)).map(vai) };
        // chi è accanto ma dietro uno spigolo non si può colpire: ci si gira intorno
        let mut accanto = v.iter().take_while(|(d, _)| *d <= 1).map(|(_, c)| *c as usize).filter(|c| self.in_vista(pos, self.unita[*c].pos)).peekable();
        if astuto && !ancora {
            return self.si_allontana(u, &v).map(vai);
        }
        // chi gioca bene lascia stare chi ha accanto, se vale la pena arrivare a un altro
        if astuto && azione && dist(pos, self.unita[scelto].pos) > 1 && accanto.peek().is_some() && !self.fermato(u) {
            let q = self.unita[scelto].pos;
            if let Some(p) = self.passo_verso(u, q, 1).filter(|p| dist(*p, q) <= 1) {
                return Some(vai(p));
            }
        }
        let Some(&primo) = accanto.peek() else {
            if self.fermato(u) {
                return azione.then(|| Azione::di_tipo("libera"));
            }
            if let Some(a) = self.tira_da_lontano(u, scelto) {
                return Some(a);
            }
            if !azione && !self.az(u).scatto {
                return None;
            }
            let q = self.unita[scelto].pos;
            let fermo = azione && mov >= self.velocita(u) && dist(pos, q) > 1;
            return self.passo_verso(u, q, 1).map(vai).or_else(|| fermo.then(|| Azione::di_tipo("scatto")));
        };
        if !ancora {
            return None;
        }
        let c = accanto.find(|c| *c == scelto).unwrap_or(primo);
        self.contro(self.di_mestiere(u, c).filter(|_| azione).unwrap_or("attacca"), c)
    }
    /// Gli umanoidi ogni tanto, invece di colpire, usano la forza: una volta ogni tre round e solo se è più sì che no.
    fn di_mestiere(&self, u: usize, c: usize) -> Option<&'static str> {
        let (io, lui) = (&self.unita[u], &self.unita[c]);
        if &*io.scheda.natura != "umanoide" || !lui.eroe() || (self.round + u as i32) % (3 - self.astuzia(u).clamp(0, 2)) != 0 {
            return None;
        }
        let t = if self.compagno_accanto(u, lui.pos) {
            "atterra" // così anche gli altri lo colpiscono meglio
        } else if !lui.scheda.mischia {
            "afferra" // chi combatte da lontano non deve scappare
        } else if io.pf * 2 <= io.scheda.pf_max {
            "spingi"
        } else {
            return None;
        };
        (self.impedimento_forza(u, t, c).is_none() && self.stima_contesa(u, c).3 >= 50).then_some(t)
    }
    fn decidi_compagno(&self, u: usize) -> Option<Azione> {
        let b = self;
        let io = &b.unita[u];
        let (pos, sch, az, nome) = (io.pos, &io.scheda, b.az(u), &*io.id);
        // chi si è creato può avere qualunque ruolo nella storia: per lui conta la classe
        let di_classe = |id: &str, classe: &str| nome == id || crate::mestieri::classe(&sch.fissi) == classe;
        let lontano = |c: usize| dist(pos, b.unita[c].pos);
        let mut n: Vec<usize> = b.nemici(u).filter(|c| !b.affascinato_da(*c, u) && b.vede(u, b.unita[*c].pos) || (!b.affascinato_da(*c, u) && lontano(*c) <= 1 && b.in_vista(pos, b.unita[*c].pos))).collect();
        n.sort_by_key(|c| lontano(*c));
        let puo = |id: &str, c: usize| magia(id).is_some_and(|m| b.impedimento_magia(u, m, b.unita[c].pos).is_none());

        if io.cond.forma.is_none() && b.tenuti(u).next().is_some() {
            return Some(Azione::di_tipo("lascia")); // da solo combatte meglio con le mani libere
        }
        if az.azione != 0 && !sch.mischia && io.cond.afferrato.is_some_and(|da| b.stima_contesa(da as usize, u).3 <= 50) {
            return Some(Azione::di_tipo("libera"));
        }
        if let Some(giu) = b.unita.iter().position(|c| c.eroe() && !c.morto() && c.pf <= 0) {
            if sch.conosce("parola_guaritrice") && io.slot_per(1).is_some() && az.bonus != 0 && !az.magia_piena && puo("parola_guaritrice", giu) {
                return b.lancia_su(&"parola_guaritrice".into(), giu);
            }
            if az.azione != 0 && sch.conosce("salvare_morenti") && !b.unita[giu].stabile() && lontano(giu) <= 1 {
                return b.lancia_su(&"salvare_morenti".into(), giu);
            }
            let (mani, luce) = (io.ris("mani") != 0, sch.conosce("mano_luce") && io.ris("mano_luce") > 0);
            if az.azione != 0 && io.cond.forma.is_none() && (mani || luce || b.pozioni > 0) {
                if lontano(giu) <= 1 {
                    if luce && !mani && puo("mano_luce", giu) {
                        return b.lancia_su(&"mano_luce".into(), giu);
                    }
                    return b.contro(if mani { "mani" } else { "pozione" }, giu);
                }
                let t = b.raggiungibili(u, if b.fermato(u) { 0 } else { az.mov }, Ostacoli::Tutti, None);
                let arriva = t.libere().any(|k| dist(b.forma.punto(k), b.unita[giu].pos) <= 1);
                b.rendi(t);
                if arriva {
                    return b.passo_verso(u, b.unita[giu].pos, 1).map(vai);
                }
            }
            if !b.unita[giu].stabile() && az.azione != 0 && lontano(giu) <= 1 && b.unita[giu].morte.valore().is_some_and(|m| m.no >= 1) {
                return b.contro("soccorri", giu);
            }
        }
        if io.ris("vento") != 0 && az.bonus != 0 && io.pf * 2 <= sch.pf_max {
            return Some(Azione::di_tipo("vento"));
        }
        if let Some(a) = b.soccorre(u, &n, di_classe("pizzik", "ladro")) {
            return Some(a);
        }
        let Some(&primo) = n.first() else {
            let Some(c) = b.unita.iter().position(|c| c.lato == Lato::N && c.vivo() && b.ora[b.forma.k(c.pos)] > 0) else {
                return b.cerca(u, b.nemici(u).filter(|c| b.unita[*c].vivo()).min_by_key(|c| lontano(*c))).map(vai);
            };
            return if az.azione != 0 { b.passo_verso(u, b.unita[c].pos, 5).map(vai) } else { None };
        };
        if let Some(a) = b.decidi_terzo(u, &n).or_else(|| b.decidi_mestiere(u, &n)).or_else(|| b.decidi_dote(u, &n)) {
            return Some(a);
        }
        if az.azione == 0 && az.attacchi.unwrap_or(0) <= 0 {
            if io.ris("impeto") != 0 && lontano(primo) <= 1 {
                return Some(Azione::di_tipo("impeto"));
            }
            if lontano(primo) > 1 || az.mov <= 0 || b.fermato(u) {
                return None;
            }
            if sch.fuga && az.bonus != 0 {
                return Some(Azione::di_tipo("disimpegno"));
            }
            if !io.cond.disimpegno {
                return None;
            }
            let t = b.raggiungibili(u, az.mov, Ostacoli::Tutti, None);
            let via = t.libere().filter(|k| n.iter().all(|c| dist(b.forma.punto(*k), b.unita[*c].pos) > 1)).min_by_key(|k| t.costo(*k));
            b.rendi(t);
            return via.map(|k| vai(b.forma.punto(k)));
        }
        let tiro = sch.arma_tiro();
        let tira = |c: usize| tiro.is_some() && b.impedimento_arma(u, tiro, c).is_none();
        if sch.mischia {
            if lontano(primo) <= 1 {
                return b.colpisci(b.arma_pronta(u), primo);
            }
            let passo = b.passo_verso(u, b.unita[primo].pos, 1);
            if passo.is_some_and(|q| dist(q, b.unita[primo].pos) <= 1) {
                return passo.map(vai);
            }
            if passo.is_some() && !az.scatto && b.adrenalina(u) && (io.ris("ira") <= 0 || io.cond.ira.is_some()) {
                return Some(Azione::di_tipo("scatto"));
            }
            let bersaglio = n.iter().copied().find(|c| lontano(*c) > 1 && tira(*c));
            return match (bersaglio, passo) {
                (Some(c), passo) if passo.is_none() || lontano(c) > 3 => b.colpisci(tiro, c),
                (_, passo) => passo.map(vai),
            };
        }
        if lontano(primo) <= 1 && az.mov > 0 && !io.cond.fermo && !di_classe("fenwald", "mago") {
            if let Some(w) = b.arma_pronta(u) {
                return b.colpisci(Some(w), primo);
            }
        }
        if !sch.magie.is_empty() {
            let forte = if sch.conosce("dardo_incantato") { "dardo_incantato" } else { "dardo_tracciante" };
            let riserva = if nome == "hilde" { 1 } else { 0 };
            if io.slot_per(1).is_some() && sch.conosce(forte) && b.unita[primo].pf >= 8 && io.slot(1) > riserva && !az.magia_bonus && puo(forte, primo) {
                return b.lancia_su(&forte.into(), primo);
            }
            // fra i trucchetti che servono contro di lui, quello che fa più male; a parità il primo della scheda
            let serve = |m: &&&Magia| m.liv == 0 && matches!(m.genere, Genere::Attacco | Genere::Ts) && puo(&m.id, primo) && b.inutile(u, m, primo).is_none() && !(m.mischia && lontano(primo) > 1) && !(tira(primo) && crate::stirpe::di_razza(&sch.fissi, &m.id));
            let male = |m: &Magia| m.dado.n * (m.dado.facce + 1);
            if let Some(m) = sch.magie.iter().filter(serve).reduce(|a, c| if male(c) > male(a) { c } else { a }) {
                return b.lancia_su(&m.id, primo);
            }
        }
        // meglio chi ha già un compagno addosso: vale per il furtivo
        let c = n.iter().copied().find(|c| b.compagno_accanto(u, b.unita[*c].pos)).unwrap_or(primo);
        if tira(c) {
            return b.colpisci(tiro, c);
        }
        b.passo_verso(u, b.unita[primo].pos, 5).map(vai)
    }
}
