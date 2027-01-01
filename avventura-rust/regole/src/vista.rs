//! Visione, luce, occupazione delle caselle e strade.
use crate::griglia::{dist, p, Passo, Strade, P};
use crate::stato::{Battaglia, Lato, Unita, NESSUNO};

/// Chi conta come ostacolo quando si cercano le strade.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Ostacoli {
    Tutti,
    /// In esplorazione i compagni in piedi si spostano da soli.
    SenzaCompagni,
    Nessuno,
}

impl Battaglia {
    pub fn trova(&self, id: &str) -> Option<usize> {
        self.indice.get(id).map(|i| *i as usize)
    }
    /// L'unità di turno, durante uno scontro.
    pub fn attivo(&self) -> Option<usize> {
        if self.fase != crate::Fase::Battaglia {
            return None;
        }
        self.ordine.as_ref()?.get(self.t?).map(|i| *i as usize)
    }

    /* ---------- chi sta dove ---------- */
    /// Da chiamare dopo aver cambiato a mano posizioni o presenze.
    pub fn rifai_griglia(&mut self) {
        self.griglia.fill(NESSUNO);
        self.doppi = false;
        for i in 0..self.unita.len() {
            self.occupa_casella(i);
        }
    }
    pub(crate) fn occupa_casella(&mut self, i: usize) {
        if self.unita[i].occupa() {
            let k = self.forma.k(self.unita[i].pos);
            match self.griglia[k] {
                NESSUNO => self.griglia[k] = i as u32,
                j if j as usize != i => self.doppi = true,
                _ => {}
            }
        }
    }
    pub(crate) fn libera_casella(&mut self, i: usize) {
        if self.doppi {
            return self.rifai_griglia_senza(i);
        }
        let k = self.forma.k(self.unita[i].pos);
        if self.griglia[k] == i as u32 {
            self.griglia[k] = NESSUNO;
        }
    }
    fn rifai_griglia_senza(&mut self, i: usize) {
        self.griglia.fill(NESSUNO);
        self.doppi = false;
        for j in (0..self.unita.len()).filter(|j| *j != i) {
            self.occupa_casella(j);
        }
    }
    pub fn chi_e(&self, q: P) -> Option<usize> {
        if !self.forma.dentro(q) {
            return None;
        }
        let i = self.griglia[self.forma.k(q)];
        // con due sulla stessa casella la griglia tiene il primo della fila, come `chiE`
        (i != NESSUNO).then_some(i as usize)
    }
    /// Le unità vive entro una casella da `q`, in ordine di arrivo in campo.
    pub(crate) fn vicini_vivi(&self, q: P) -> Vec<usize> {
        if self.doppi {
            return (0..self.unita.len()).filter(|i| self.unita[*i].vivo() && dist(self.unita[*i].pos, q) <= 1).collect();
        }
        let mut l = Vec::with_capacity(8);
        for y in q.y - 1..=q.y + 1 {
            for x in q.x - 1..=q.x + 1 {
                if let Some(i) = self.chi_e(p(x, y)).filter(|i| self.unita[*i].vivo()) {
                    l.push(i);
                }
            }
        }
        l.sort_unstable();
        l
    }
    /// C'è un compagno di `u` (diverso da u) entro una casella da `q`, capace di agire (SRD pp. 27 e 426)?
    pub(crate) fn compagno_accanto(&self, u: usize, q: P) -> bool {
        let lato = self.unita[u].lato;
        let buono = |i: usize| i != u && self.unita[i].lato == lato && self.unita[i].vivo() && !self.incapacitato(i);
        if self.doppi {
            return (0..self.unita.len()).any(|i| buono(i) && dist(self.unita[i].pos, q) <= 1);
        }
        (-1..=1).any(|dy| (-1..=1).any(|dx| self.chi_e(p(q.x + dx, q.y + dy)).is_some_and(buono)))
    }
    pub(crate) fn nemico_di(&self, u: usize, v: usize) -> bool {
        let v = &self.unita[v];
        v.vivo() && v.lato != self.unita[u].lato && v.lato != Lato::C
    }
    pub fn nemici(&self, u: usize) -> impl Iterator<Item = usize> + '_ {
        (0..self.unita.len()).filter(move |v| self.nemico_di(u, *v))
    }

    /* ---------- luce e vista ---------- */
    pub fn in_vista(&self, a: P, c: P) -> bool {
        self.forma.in_vista(a, c)
    }
    /// 2 luce piena, 1 fioca, 0 buio.
    pub fn luce(&self, q: P) -> u8 {
        if !self.buio {
            return 2;
        }
        let mut l = 0;
        let lumi = self.lumi.iter().map(|i| &self.unita[*i as usize]).filter(|u| u.pf > 0).map(|u| (u.pos, u.scheda.lume));
        for (f, r) in self.luci.iter().map(|f| (f.pos, f.r)).chain(lumi) {
            let d = dist(f, q);
            if d <= r * 2 && self.in_vista(f, q) {
                l = l.max(if d <= r { 2 } else { 1 });
            }
        }
        for (f, piena, fioca) in self.luci_magiche() {
            let d = dist(f, q);
            if d <= fioca && self.in_vista(f, q) {
                l = l.max(if d <= piena { 2 } else { 1 });
            }
        }
        l
    }
    /// Se `u`, stando in `da`, vede la casella `c`.
    pub fn vede_da(&self, u: &Unita, da: P, c: P) -> bool {
        if u.scheda.cieca > 0 {
            // la vista cieca non bada a buio e nebbia, ma più in là non c'è niente (SRD p. 377)
            return u.pf > 0 && dist(da, c) <= u.scheda.cieca && self.in_vista(da, c);
        }
        u.pf > 0 && !u.cond.dorme() && self.in_vista(da, c) && !self.nebbia_fra(da, c) && (!self.buio || dist(da, c) <= u.scheda.scuro || self.luce(c) > 0)
    }
    pub fn vede(&self, u: usize, c: P) -> bool {
        !self.accecato(u) && self.vede_da(&self.unita[u], self.unita[u].pos, c)
    }
    /// Aggiorna ciò che la squadra vede ora e ciò che ha già visto. Se nessuno si è mosso non rifà i conti.
    pub fn aggiorna_vista(&mut self) {
        let mut firma: Vec<(u32, i32)> = Vec::with_capacity(16);
        let guarda = |(i, u): &(usize, &Unita)| u.lato == Lato::G && u.pf > 0 && !u.via() && !u.cond.dorme() && !self.accecato(*i);
        firma.extend(self.unita.iter().enumerate().filter(guarda).map(|(_, u)| (self.forma.k(u.pos) as u32, u.scheda.scuro.max(u.scheda.cieca))));
        let occhi = firma.len();
        if self.buio {
            firma.push((NESSUNO, self.luci.len() as i32));
            firma.extend(self.luci_magiche().into_iter().map(|(q, piena, fioca)| (self.forma.k(q) as u32, 100 + piena * 10 + fioca)));
            firma.extend(self.lumi.iter().map(|i| &self.unita[*i as usize]).filter(|u| u.pf > 0).map(|u| (self.forma.k(u.pos) as u32, u.scheda.lume)));
        }
        if self.firma.as_ref() == Some(&firma) {
            return;
        }
        let f = &self.forma;
        self.ora.fill(0);
        if self.buio {
            let luce: Vec<u8> = (0..f.caselle()).map(|k| self.luce(f.punto(k))).collect();
            for k in 0..f.caselle() {
                let c = f.punto(k);
                let visto = firma[..occhi].iter().any(|(da, scuro)| {
                    let da = f.punto(*da as usize);
                    (luce[k] > 0 || dist(da, c) <= *scuro) && f.in_vista(da, c) && !self.nebbia_fra(da, c)
                });
                if visto {
                    self.ora[k] = luce[k].max(1);
                    self.visti[k / 64] |= 1 << (k % 64);
                }
            }
        } else {
            let mut viste = vec![0u64; f.parole()];
            for (da, _) in &firma[..occhi] {
                let da = f.punto(*da as usize);
                if self.nebbia.is_empty() {
                    f.unisci_vista(da, &mut viste);
                    continue;
                }
                for k in (0..f.caselle()).filter(|k| f.in_vista(da, f.punto(*k)) && !self.nebbia_fra(da, f.punto(*k))) {
                    viste[k / 64] |= 1 << (k % 64);
                }
            }
            for (i, mut v) in viste.into_iter().enumerate() {
                self.visti[i] |= v;
                while v != 0 {
                    self.ora[i * 64 + v.trailing_zeros() as usize] = 2;
                    v &= v - 1;
                }
            }
        }
        self.firma = Some(firma);
    }

    /* ---------- strade ---------- */
    /// Le caselle che `u` raggiunge spendendo al massimo `max`. Con `fino` ci si ferma quando quella strada è decisa.
    /// Finito di usarla, la struttura si può restituire con `rendi`: così non si alloca ogni volta.
    pub fn raggiungibili(&self, u: usize, max: i32, ostacoli: Ostacoli, fino: Option<usize>) -> Strade {
        let mut t = self.riserva.take().map_or_else(Strade::default, |t| *t);
        let io = &self.unita[u];
        let guada = self.guada(u);
        let difficile = if io.lato == Lato::N { &self.impacci } else { &self.difficile };
        let conta = |i: usize| {
            let v = &self.unita[i];
            i != u && v.occupa() && (ostacoli == Ostacoli::Tutti || v.lato != Lato::G || v.pf <= 0)
        };
        let passo = |i: usize| {
            let v = &self.unita[i];
            // un civile non è un nemico della squadra: lo si può scavalcare
            let ostile = v.lato != io.lato && !(io.lato == Lato::G && v.lato == Lato::C);
            if ostile && v.pf > 0 && !self.passa_sotto(u, i) { Passo::Chiuso } else { Passo::Pieno }
        };
        if ostacoli == Ostacoli::Nessuno {
            t.esplora(&self.forma, (difficile, guada), io.pos, max, fino, |_| Passo::Libero);
        } else if self.doppi {
            // sulla stessa casella vale l'ultimo della fila, come nella mappa di regole.js
            let mut chi = vec![NESSUNO; self.forma.caselle()];
            for i in (0..self.unita.len()).filter(|i| conta(*i)) {
                chi[self.forma.k(self.unita[i].pos)] = i as u32;
            }
            t.esplora(&self.forma, (difficile, guada), io.pos, max, fino, |k| if chi[k] == NESSUNO { Passo::Libero } else { passo(chi[k] as usize) });
        } else {
            t.esplora(&self.forma, (difficile, guada), io.pos, max, fino, |k| match self.griglia[k] {
                NESSUNO => Passo::Libero,
                i if conta(i as usize) => passo(i as usize),
                _ => Passo::Libero,
            });
        }
        t
    }
    pub fn rendi(&self, t: Strade) {
        self.riserva.set(Some(Box::new(t)));
    }
}
