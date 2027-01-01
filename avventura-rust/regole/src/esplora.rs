//! Esplorazione: ci si muove senza turni finché non si incontra qualcuno.
use crate::azioni::POZIONE;
use crate::griglia::dist;
use crate::schede::{magia, Chi, Genere};
use crate::stato::*;
use crate::vista::Ostacoli;
use crate::Esito;
use std::collections::HashSet;

/// In esplorazione il movimento non ha limite; questo è quello di regole.js.
pub(crate) const SENZA_LIMITE: i32 = 999;

fn no(t: &str) -> Esito {
    Err(t.into())
}

impl Battaglia {
    /// Chi si muove in esplorazione se la mossa non lo dice.
    pub fn esploratore(&self) -> Option<usize> {
        self.unita.iter().position(|v| v.lato == Lato::G && !v.auto() && v.pf > 0 && !v.morto())
    }
    pub(crate) fn esplora(&mut self, az: &Azione) -> Esito {
        let u = match &az.di {
            Some(d) => self.trova(d),
            None => self.esploratore(),
        };
        let Some(u) = u.filter(|u| self.unita[*u].lato == Lato::G && self.unita[*u].pf > 0 && !self.unita[*u].morto()) else { return no("Non può agire.") };
        let c = az.a.as_ref().and_then(|a| self.trova(a));
        match &*az.t {
            "muovi" => self.esplora_muovi(u, az),
            "esci" => {
                if self.uscita.is_none_or(|q| dist(self.unita[u].pos, q) > 2) {
                    return no("L’uscita è lontana.");
                }
                if self.solo_prova {
                    return Ok(());
                }
                self.esito = Some("uscita".into());
                Ok(())
            }
            "usa" => self.esplora_usa(u, az),
            "pozione" => {
                let d = if az.a.is_some() { c } else { Some(u) };
                let Some(d) = d.filter(|d| self.unita[*d].lato == Lato::G && !self.oltre_ogni_cura(*d)) else { return no("Scegli un compagno.") };
                if self.pozioni <= 0 {
                    return no("Non avete pozioni.");
                }
                if self.unita[d].pf >= self.unita[d].scheda.pf_max {
                    return no("Non ha ferite.");
                }
                if self.solo_prova {
                    return Ok(());
                }
                self.pozioni -= 1;
                let n = self.rng.tira(POZIONE, false);
                self.cura(d, n);
                self.scrivi(format!("{} beve una pozione: {n} punti ferita.", self.unita[d].nome));
                Ok(())
            }
            "mani" => {
                if self.unita[u].ris("mani") == 0 {
                    return no("Non hai più punti da dare.");
                }
                let Some(c) = c.filter(|c| self.unita[*c].lato == Lato::G && !self.oltre_ogni_cura(*c)) else { return no("Scegli un compagno.") };
                let n = self.punti_mani(u, c, az)?;
                if self.solo_prova {
                    return Ok(());
                }
                self.pronto(u);
                let restano = self.unita[u].ris("mani") - n;
                self.unita[u].metti_ris("mani", restano);
                self.cura(c, n);
                self.scrivi(format!("{} impone le mani: {n} punti ferita.", self.unita[u].nome));
                Ok(())
            }
            "magia" => {
                let Some(m) = az.id.as_ref().and_then(|i| magia(i)) else { return no("Non conosci questo incantesimo.") };
                let dura = m.durata == 0 || m.durata >= 100;
                if m.genere != Genere::Scena && (!m.fuori || !dura || m.genere == Genere::Acqua || m.chi == Some(Chi::Nemici) && (&*m.id != "produrre_fiamma" || c != Some(u))) {
                    return no("Qui non serve.");
                }
                let prima = self.unita[u].az.clone();
                self.pronto(u);
                let r = self.lancia(u, az, c);
                if r.is_err() || self.solo_prova {
                    self.unita[u].az = prima;
                }
                r
            }
            "smetti" => self.smetti_apposta(u),
            "reazione" => self.accendi_reazione(u, az),
            "bacca" => {
                let d = if az.a.is_some() { c } else { Some(u) };
                let Some(d) = d.filter(|d| self.unita[*d].lato == Lato::G && self.unita[*d].pf > 0) else { return no("Scegli un compagno.") };
                self.bacca_per(d)?;
                if !self.solo_prova {
                    self.mangia_bacca(d);
                }
                Ok(())
            }
            _ => no("Qui non serve."),
        }
    }
    /// Fuori dagli scontri ogni incantesimo ha il suo tempo.
    fn pronto(&mut self, u: usize) {
        self.unita[u].az = Some(Az { mov: 0, azione: 1, bonus: 1, attacchi: None, furtivo: None, magia_bonus: false, magia_piena: false, scatto: false, rincorsa: 0, leggera: None, scarica: false, sotto: false });
    }
    fn esplora_muovi(&mut self, u: usize, az: &Azione) -> Esito {
        const NIENTE: &str = "Da qui non ci si arriva.";
        let Some(k) = az.punto().filter(|q| self.forma.dentro(*q)).map(|q| self.forma.k(q)).filter(|k| self.vista(*k)) else { return no(NIENTE) };
        let t = self.raggiungibili(u, SENZA_LIMITE, Ostacoli::SenzaCompagni, Some(k));
        let strada = (t.trovata(k) && !t.pieno(k)).then(|| t.percorso(k).into_iter().map(|q| (q, t.pieno(q))).collect::<Vec<_>>());
        self.rendi(t);
        let Some(strada) = strada else { return no(NIENTE) };
        if self.solo_prova {
            return Ok(());
        }
        let mut via = vec![strada[0].0];
        for (q, pieno) in &strada[1..] {
            self.unita[u].pos = self.forma.punto(*q);
            via.push(*q);
            self.aggiorna_vista();
            if (self.scopri() || self.incontro) && !pieno {
                break;
            }
        }
        let punti = via.iter().map(|k| self.coppia(*k)).collect();
        self.ev.push(Evento::Muovi { id: self.unita[u].id.clone(), via: punti, insieme: false, come: None });
        self.segui(u, &via);
        self.rifai_griglia();
        self.incontra();
        Ok(())
    }
    fn coppia(&self, k: usize) -> [i32; 2] {
        let q = self.forma.punto(k);
        [q.x, q.y]
    }
    /// I compagni si dispongono dietro, lungo la strada fatta.
    fn segui(&mut self, u: usize, via: &[usize]) {
        let k = |b: &Self, i: usize| b.forma.k(b.unita[i].pos);
        let t = self.raggiungibili(u, 6, Ostacoli::Nessuno, None);
        let mut attorno = t.ordine.clone();
        attorno.sort_by_key(|q| t.costo(*q as usize));
        let posti: Vec<usize> = via.iter().rev().skip(1).copied().chain(attorno.into_iter().map(|q| q as usize)).filter(|q| t.trovata(*q)).collect();
        self.rendi(t);
        let mut usati = HashSet::from([k(self, u)]);
        for (i, v) in self.unita.iter().enumerate() {
            if i != u && !v.via() && if v.lato == Lato::G { v.pf <= 0 } else { v.vivo() } {
                usati.insert(k(self, i));
            }
        }
        for v in 0..self.unita.len() {
            if v == u || self.unita[v].lato != Lato::G || self.unita[v].pf <= 0 {
                continue;
            }
            let Some(q) = posti.iter().copied().find(|q| !usati.contains(q)) else { continue };
            usati.insert(q);
            let t = self.raggiungibili(v, SENZA_LIMITE, Ostacoli::Nessuno, Some(q));
            let s = t.percorso(q);
            self.rendi(t);
            if s.len() > 1 {
                self.ev.push(Evento::Muovi { id: self.unita[v].id.clone(), via: s.iter().map(|k| self.coppia(*k)).collect(), insieme: true, come: None });
            }
            self.unita[v].pos = self.forma.punto(q);
        }
    }
    fn esplora_usa(&mut self, u: usize, az: &Azione) -> Esito {
        let Some(o) = self.cosa_da_usare(az) else { return no("Non c’è più niente da fare.") };
        let cosa = self.cose[o].clone();
        if dist(self.unita[u].pos, cosa.pos) > 1 {
            return no("Avvicinati di più.");
        }
        if cosa.serve.as_ref().is_some_and(|s| !crate::schede::vero(self.segni.get(&**s))) {
            return match &cosa.senza {
                Some(t) => no(t),
                None => Ok(()),
            };
        }
        if self.solo_prova {
            return Ok(());
        }
        self.prendi_o_apri(o)
    }
    pub(crate) fn prendi_o_apri(&mut self, o: usize) -> Esito {
        let cosa = self.cose[o].clone();
        if !cosa.resta {
            self.cose[o].fatto = Some(true);
        }
        self.segni.insert(cosa.id.to_string(), 1.into());
        if cosa.apre {
            self.forma = self.forma.con(cosa.pos, '\'');
            self.firma = None;
        }
        if let Some(t) = cosa.testo.filter(|t| !t.is_empty()) {
            self.scrivi(t.to_string());
        }
        if cosa.accende != 0 {
            self.luci.push(Luce::nuova(cosa.pos, cosa.accende));
        }
        self.pozioni += cosa.pozioni;
        self.ev.push(Evento::Cosa { id: cosa.id });
        if cosa.finisce.is_some() {
            self.esito = cosa.finisce;
            return Ok(());
        }
        self.aggiorna_vista();
        self.scopri();
        self.incontra();
        Ok(())
    }
    fn incontra(&mut self) {
        self.aggiorna_vista();
        if std::mem::take(&mut self.incontro) {
            self.ev.push(Evento::Incontro);
            self.inizia();
        }
    }
    /// Qualcuno che dormiva è in vista e vicino: si sveglia con tutto il suo gruppo.
    fn scopri(&mut self) -> bool {
        let squadra: Vec<_> = self.unita.iter().filter(|g| g.lato == Lato::G && g.pf > 0).map(|g| g.pos).collect();
        let n: Vec<usize> = (0..self.unita.len())
            .filter(|i| {
                let v = &self.unita[*i];
                v.lato == Lato::N && v.vivo() && !v.sveglio() && self.ora[self.forma.k(v.pos)] > 0 && squadra.iter().any(|g| dist(*g, v.pos) <= 7)
            })
            .collect();
        if n.is_empty() {
            return false;
        }
        let gruppi: HashSet<_> = n.iter().filter_map(|i| self.unita[*i].gruppo.clone()).filter(|g| !g.is_empty()).collect();
        for (i, v) in self.unita.iter_mut().enumerate() {
            if v.lato == Lato::N && (n.binary_search(&i).is_ok() || v.gruppo.as_ref().is_some_and(|g| gruppi.contains(g))) {
                v.sveglio = Some(true);
            }
        }
        self.incontro = true;
        true
    }
}
