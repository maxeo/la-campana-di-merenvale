//! I conti da mostrare prima di agire: dove si arriva, chi colpisce chi passa, con che probabilità si va a segno.
//! Non cambia niente e non svela i nemici che la squadra non vede.
use crate::colpi::probabilita_media;
use crate::esplora::SENZA_LIMITE;
use crate::griglia::P;
use crate::schede::{arma, magia, Arma, Chi, Genere, Magia, Sagoma, Testo, NOMI_CAR};
use crate::stato::*;
use crate::vista::Ostacoli;
use serde::Serialize;

#[derive(Serialize)]
pub struct Movimento {
    pub id: Testo,
    /// Movimento che resta; null in esplorazione, dove non c'è limite.
    pub movimento: Option<i32>,
    /// [x, y, costo, indice della casella precedente (-1 se non c'è o non si è mai vista), 1 se c'è qualcuno e non ci si può fermare]. La prima è quella di partenza.
    pub caselle: Vec<[i32; 5]>,
    /// Attacchi di opportunità: [indice della casella, [id di chi colpisce lungo la strada]].
    pub opportunita: Vec<(usize, Vec<Testo>)>,
    /// Passare sulla casella di qualcuno costa il doppio: [indice della casella, [id di chi si scavalca lungo la strada]]. Solo negli scontri.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub attraverso: Vec<(usize, Vec<Testo>)>,
    /// Movimento che serve prima per rialzarsi.
    #[serde(skip_serializing_if = "zero")]
    pub alzarsi: i32,
    /// Indici delle caselle dove si può scivolare a terra.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub scivola: Vec<usize>,
}
fn zero(n: &i32) -> bool {
    *n == 0
}
#[derive(Serialize)]
pub struct Percorso {
    pub via: Vec<[i32; 2]>,
    pub costo: i32,
    pub opportunita: Vec<Testo>,
    /// Chi si scavalca: ogni sua casella costa il doppio.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub attraverso: Vec<Testo>,
    /// La strada passa sull'unto.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub scivola: bool,
}
#[derive(Serialize)]
pub struct Bersaglio {
    pub id: Testo,
    /// Perché non si può, o null.
    pub impedimento: Option<&'static str>,
    /// In centesimi: colpire, oppure subire tutto l'effetto se c'è un tiro salvezza. null se non c'è un tiro.
    pub probabilita: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bonus: Option<i32>,
    /// Classe Armatura (senza copertura) o difficoltà del tiro salvezza.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contro: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copertura: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub salvezza: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vantaggio: Option<VantaggioJson>,
    /// La prova con cui resiste e il suo bonus, se è una gara di forza.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resiste: Option<(&'static str, i32)>,
    /// Dove finisce chi viene spinto.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arrivo: Option<[i32; 2]>,
    /// Non può evitare l'incantesimo: è a terra o dorme.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub inerme: bool,
}
impl Bersaglio {
    fn nudo(v: &Unita, impedimento: Option<&'static str>) -> Bersaglio {
        Bersaglio { id: v.id.clone(), impedimento, probabilita: None, bonus: None, contro: None, copertura: None, salvezza: None, vantaggio: None, resiste: None, arrivo: None, inerme: false }
    }
}
#[derive(Serialize)]
pub struct VantaggioJson {
    pub v: i32,
    pub favore: Vec<&'static str>,
    pub contro: Vec<&'static str>,
}
#[derive(Serialize)]
pub struct Area {
    pub impedimento: Option<&'static str>,
    pub caselle: Vec<[i32; 2]>,
    pub presi: Vec<Bersaglio>,
}
/// Un'arma o un incantesimo.
#[derive(Clone, Copy)]
pub enum Mezzo {
    Arma(&'static Arma),
    /// L'attacco proprio di una creatura.
    Naturale,
    Magia(&'static Magia),
}

fn coppia(q: P) -> [i32; 2] {
    [q.x, q.y]
}

impl Battaglia {
    /// Chi può agire adesso, o si può muovere in esplorazione.
    pub fn chi_agisce(&self, id: Option<&str>) -> Option<usize> {
        match id {
            Some(i) => self.trova(i),
            None if self.fase == Fase::Battaglia => self.attivo(),
            None => self.esploratore(),
        }
    }
    fn strade_di(&self, u: usize, fino: Option<usize>) -> crate::griglia::Strade {
        match self.fase {
            Fase::Esplora => self.raggiungibili(u, SENZA_LIMITE, Ostacoli::SenzaCompagni, fino),
            Fase::Battaglia => {
                let fermo = self.fermato(u) || self.attivo() != Some(u);
                let mov = if fermo { 0 } else { self.cammino(u).max(0) };
                self.raggiungibili(u, mov, Ostacoli::Tutti, fino)
            }
        }
    }
    /// Chi colpisce `u` nel passo da `qui` a `la`, fra i nemici che si vedono. `u` va pensato in `qui`.
    pub(crate) fn colpi_al_passo(&self, u: usize, qui: P, la: P) -> Vec<usize> {
        if self.fase != Fase::Battaglia || self.unita[u].cond.disimpegno {
            return vec![];
        }
        let visto = |n: usize| self.ora[self.forma.k(self.unita[n].pos)] > 0;
        self.vicini_vivi(qui).into_iter().filter(|n| self.nemico_di(u, *n) && visto(*n) && self.opportunita(*n, u, qui, la)).collect()
    }
    /// Chi, stando in `q`, fa costare il doppio il passo. Sul terreno già difficile non cambia niente.
    fn scavalca(&self, u: usize, q: P) -> Option<usize> {
        self.chi_e(q).filter(|i| *i != u && self.fase == Fase::Battaglia && !self.frena(u, q, self.guada(u)))
    }
    pub fn anteprima_movimento(&self, u: usize) -> Movimento {
        let (t, peso) = (self.strade_di(u, None), self.peso(u));
        let mut l: Vec<usize> = t.ordine.iter().map(|k| *k as usize).filter(|k| self.vista(*k)).collect();
        l.sort_by_key(|k| t.costo(*k)); // chi viene prima sulla strada sta prima nell'elenco
        let mut dove = vec![usize::MAX; self.forma.caselle()];
        let mut colpi: Vec<Vec<usize>> = Vec::with_capacity(l.len());
        let mut sopra: Vec<Vec<usize>> = Vec::with_capacity(l.len());
        let mut m = Movimento { id: self.unita[u].id.clone(), movimento: None, caselle: Vec::with_capacity(l.len()), opportunita: vec![], attraverso: vec![], alzarsi: self.per_alzarsi(u), scivola: vec![] };
        if self.fase == Fase::Battaglia {
            m.movimento = Some(self.unita[u].az.as_ref().map_or(0, |a| a.mov));
        }
        for k in l {
            let q = self.forma.punto(k);
            // di una casella mai vista non si dice niente: la strada si mostra da qui in poi
            let da = t.da(k).map(|d| (d, dove[d])).filter(|(_, i)| *i != usize::MAX);
            let (mut c, mut s) = (vec![], vec![]);
            if let Some((d, i)) = da {
                (c, s) = (colpi[i].clone(), sopra[i].clone());
                s.extend(self.scavalca(u, q));
                for n in self.colpi_al_passo(u, self.forma.punto(d), q) {
                    if !c.contains(&n) {
                        c.push(n);
                    }
                }
            }
            dove[k] = m.caselle.len();
            if !c.is_empty() {
                m.opportunita.push((dove[k], c.iter().map(|n| self.unita[*n].id.clone()).collect()));
            }
            if !s.is_empty() {
                m.attraverso.push((dove[k], s.iter().map(|n| self.unita[*n].id.clone()).collect()));
            }
            colpi.push(c);
            sopra.push(s);
            if da.is_some() && self.unta(q) {
                m.scivola.push(dove[k]);
            }
            m.caselle.push([q.x, q.y, t.costo(k) * peso, da.map_or(-1, |(_, i)| i as i32), t.pieno(k) as i32]);
        }
        self.rendi(t);
        m
    }
    /// La strada che farebbe `muovi`, o None se lì non ci si arriva.
    pub fn anteprima_percorso(&self, u: usize, q: P) -> Option<Percorso> {
        let k = Some(q).filter(|q| self.forma.dentro(*q)).map(|q| self.forma.k(q)).filter(|k| self.vista(*k))?;
        let t = self.strade_di(u, Some(k));
        let bene = t.trovata(k) && !t.pieno(k);
        let (via, costo) = if bene { (t.percorso(k), t.costo(k) * self.peso(u)) } else { (vec![], 0) };
        self.rendi(t);
        if !bene {
            return None;
        }
        let via: Vec<P> = via.into_iter().map(|k| self.forma.punto(k)).collect();
        let mut c: Vec<usize> = vec![];
        for s in via.windows(2) {
            for n in self.colpi_al_passo(u, s[0], s[1]) {
                if !c.contains(&n) {
                    c.push(n);
                }
            }
        }
        let scivola = via.windows(2).any(|s| self.unta(s[1]) && !self.unta(s[0]));
        let attraverso = via[1..].iter().filter_map(|q| self.scavalca(u, *q)).map(|n| self.unita[n].id.clone()).collect();
        Some(Percorso { attraverso, scivola, via: via.into_iter().map(coppia).collect(), costo, opportunita: c.into_iter().map(|n| self.unita[n].id.clone()).collect() })
    }
    /// Trova l'arma o l'incantesimo fra quelli di `u`.
    pub fn mezzo(&self, u: usize, id_arma: Option<&str>, id_magia: Option<&str>) -> Result<Mezzo, String> {
        let s = &self.unita[u].scheda;
        if let Some(i) = id_magia {
            return magia(i).filter(|_| s.conosce(i)).map(Mezzo::Magia).ok_or_else(|| "Non conosci questo incantesimo.".into());
        }
        if s.attacco.is_some() {
            return Ok(Mezzo::Naturale);
        }
        id_arma.and_then(arma).filter(|w| s.ha_arma(w)).map(Mezzo::Arma).ok_or_else(|| "Non ha quest’arma.".into())
    }
    /// Vantaggio, copertura e probabilità contro ogni nemico in vista.
    pub fn anteprima_bersagli(&self, u: usize, mezzo: Mezzo) -> Vec<Bersaglio> {
        let chi = if let Mezzo::Magia(m) = mezzo { m.chi } else { Some(Chi::Nemici) };
        let fiamma = matches!(mezzo, Mezzo::Magia(m) if &*m.id == "produrre_fiamma");
        (0..self.unita.len())
            .filter(|c| {
                let v = &self.unita[*c];
                match chi {
                    Some(Chi::Amici) => v.lato == Lato::G && v.occupa(),
                    Some(Chi::Se) => *c == u,
                    _ => (fiamma && *c == u) || self.nemico_di(u, *c) && self.ora[self.forma.k(v.pos)] > 0,
                }
            })
            .map(|c| self.stima(u, mezzo, c))
            .collect()
    }
    /// Chi può ricevere mani, pozione o soccorso.
    pub fn anteprima_aiuti(&self, u: usize, soccorso: bool) -> Vec<Bersaglio> {
        let vicino = |v: &Unita| self.fase == Fase::Esplora || crate::dist(self.unita[u].pos, v.pos) <= 1;
        self.unita
            .iter()
            .filter(|v| v.lato == Lato::G && v.occupa() && (!soccorso || (v.pf <= 0 && !v.stabile())))
            .map(|v| {
                let impedimento = if !soccorso && v.pf >= v.scheda.pf_max { Some("Non ha ferite.") } else { (!vicino(v)).then_some("Serve essere accanto.") };
                Bersaglio::nudo(v, impedimento)
            })
            .collect()
    }
    /// Spingere, buttare a terra, afferrare, aiutare contro un nemico, colpire con la seconda arma.
    pub fn anteprima_mosse(&self, u: usize, t: &str) -> Vec<Bersaglio> {
        let visto = |c: &usize| self.nemico_di(u, *c) && self.ora[self.forma.k(self.unita[*c].pos)] > 0;
        (0..self.unita.len())
            .filter(visto)
            .map(|c| {
                let v = &self.unita[c];
                match t {
                    "aiuto" => Bersaglio::nudo(v, self.impedimento_aiuto(u, c)),
                    "voce_altrove" => Bersaglio::nudo(v, self.impedimento_voce(u, c)),
                    "arti" | "raffica" => self.pugno_da_monaco(u).map_or_else(|| Bersaglio::nudo(v, Some("Non ha quest’arma")), |w| self.stima(u, Mezzo::Arma(w), c)),
                    "seconda_mano" => match self.seconda_arma(u, c) {
                        Ok(w) => self.stima(u, Mezzo::Arma(w), c),
                        Err(e) => Bersaglio::nudo(v, Some(e)),
                    },
                    "frenesia" => self.arma_pronta(u).map_or_else(|| Bersaglio::nudo(v, Some("Non ha quest’arma")), |w| self.stima(u, Mezzo::Arma(w), c)),
                    _ => {
                        let impedimento = self.impedimento_forza(u, t, c);
                        if impedimento.is_some() {
                            return Bersaglio::nudo(v, impedimento);
                        }
                        let (mio, nome, suo, q) = self.stima_contesa(u, c);
                        let arrivo = if t == "spingi" { self.arrivo_spinta(u, c).map(coppia) } else { None };
                        Bersaglio { probabilita: Some(q), bonus: Some(mio), resiste: Some((nome, suo)), arrivo, ..Bersaglio::nudo(v, None) }
                    }
                }
            })
            .collect()
    }
    /// I compagni a cui un bardo può dare l'ispirazione.
    pub fn anteprima_ispira(&self, u: usize) -> Vec<Bersaglio> {
        (0..self.unita.len()).filter(|c| *c != u && self.unita[*c].lato == self.unita[u].lato && self.unita[*c].vivo()).map(|c| Bersaglio::nudo(&self.unita[c], self.impedimento_ispira(u, c))).collect()
    }
    /// I compagni che dormono.
    pub fn anteprima_sveglia(&self, u: usize) -> Vec<Bersaglio> {
        let io = &self.unita[u];
        let dormono = self.unita.iter().filter(|v| v.lato == io.lato && v.vivo() && v.cond.dorme());
        dormono.map(|v| Bersaglio::nudo(v, (crate::dist(io.pos, v.pos) > 1).then_some("Serve essere accanto"))).collect()
    }
    /// Le cose che una mano magica può usare, con il motivo se adesso non può.
    pub fn anteprima_cose(&self, u: usize, m: &Magia) -> Vec<(Testo, Option<&'static str>)> {
        (0..self.cose.len())
            .filter(|o| !self.cose[*o].fatto() && self.vista(self.forma.k(self.cose[*o].pos)))
            .map(|o| (self.cose[o].id.clone(), self.mano_impedita(u, m, o)))
            .filter(|(_, e)| *e != Some("Qui la mano non serve."))
            .collect()
    }
    /// Il nemico in vista più vicino che si può colpire, altrimenti il più vicino e basta.
    pub fn bersaglio_vicino(&self, u: usize, mezzo: Mezzo) -> Option<usize> {
        let da = self.unita[u].pos;
        let mut l: Vec<usize> = (0..self.unita.len()).filter(|c| self.nemico_di(u, *c) && self.ora[self.forma.k(self.unita[*c].pos)] > 0).collect();
        l.sort_by_key(|c| crate::dist(da, self.unita[*c].pos));
        let si = |c: &usize| match mezzo {
            Mezzo::Magia(m) => self.impedimento_magia(u, m, self.unita[*c].pos).is_none() && self.inutile(u, m, *c).is_none(),
            Mezzo::Naturale => self.impedimento_arma(u, None, *c).is_none(),
            Mezzo::Arma(w) => self.impedimento_arma(u, Some(w), *c).is_none(),
        };
        l.iter().copied().find(si).or(l.first().copied())
    }
    fn stima(&self, u: usize, mezzo: Mezzo, c: usize) -> Bersaglio {
        let (a, v) = (&self.unita[u], &self.unita[c]);
        let vuoto = |impedimento| Bersaglio::nudo(v, impedimento);
        let rifiuta = self.affascinato_da(u, c).then_some("È affascinato: non vuole fargli del male");
        let (imp, lontano, oltre, bonus) = match mezzo {
            Mezzo::Magia(m) => (self.impedimento_magia(u, m, v.pos), !m.mischia, false, a.scheda.bonus_incantesimi()),
            Mezzo::Naturale => (self.impedimento_arma(u, None, c).or(rifiuta), false, false, a.scheda.bonus_attacco(None)),
            Mezzo::Arma(w) => {
                let oltre = w.gittata.is_some_and(|g| crate::dist(a.pos, v.pos) > g[0]);
                (self.impedimento_arma(u, Some(w), c).or(rifiuta), w.gittata.is_some(), oltre, self.bonus_arma(u, Some(w)))
            }
        };
        if imp.is_some() {
            return vuoto(imp);
        }
        if let Mezzo::Magia(m) = mezzo {
            if c == u && m.genere == Genere::Attacco {
                return vuoto(self.ha_effetto(u, &m.id).then_some("Ce l’hai già in mano."));
            }
            if let Some(e) = self.vieta_dote(u, m, c).or_else(|| self.inutile(u, m, c)) {
                return vuoto(Some(e));
            }
            match m.genere {
                Genere::Attacco => {}
                Genere::Passo => return vuoto(None),
                Genere::Dardi => return Bersaglio { probabilita: Some(100), ..vuoto(None) },
                _ if m.ts.is_some() => return self.stima_salvezza(u, m, v.pos, c),
                _ => return vuoto(None),
            }
        }
        let van = self.vantaggio_con(u, c, lontano, oltre, if let Mezzo::Magia(m) = mezzo { Some(m) } else { None });
        let cop = if lontano { self.copertura(a.pos, v.pos) } else { 0 };
        Bersaglio {
            probabilita: Some(probabilita_media(bonus, v.ca + cop, van.v, &self.dadini_possibili(u), self.ritiro(u))),
            bonus: Some(bonus),
            contro: Some(v.ca),
            copertura: Some(cop),
            vantaggio: Some(VantaggioJson { v: van.v, favore: van.s, contro: van.d }),
            ..vuoto(None)
        }
    }
    /// Probabilità che `c` fallisca il tiro salvezza, con le stesse eccezioni del lancio vero.
    fn stima_salvezza(&self, u: usize, m: &Magia, q: P, c: usize) -> Bersaglio {
        let v = &self.unita[c];
        let mut r = Bersaglio::nudo(v, None);
        let Some(ts) = m.ts.filter(|_| v.lato != Lato::C) else { return r };
        let favore = (&*m.id == "charme_persone" && self.fase == Fase::Battaglia) as i32;
        let s = self.salvezza(c, m, Some(u), self.unita[u].scheda.cd_di(m), favore);
        let cop = self.copre(u, m, q, c);
        let (cd, bonus) = (s.cd, v.scheda.bonus_ts(ts) + cop);
        r.inerme = s.inerme;
        let resiste = self.ha_effetto(c, "resistenza");
        let dadini = self.dadini_possibili(c);
        // quanto è probabile fallire, tiro per tiro: con Resistenza chi manca di poco ha un altro d4
        let fallisce = |t: i32| match cd - t {
            ..=0 => 0.0,
            manca @ 1..=4 if resiste => (manca - 1) as f64 / 4.0,
            _ => 1.0,
        };
        let peso = |n: i32| crate::stirpe::peso(n, s.v, v.scheda.stirpe.fortuna);
        let uno = |d: &i32| (1..=20).map(|n| peso(n) * fallisce(n + bonus + d)).sum::<f64>();
        let eroica = || {
            let d4: &[i32] = if resiste { &[1, 2, 3, 4] } else { &[0] };
            let dadi: Vec<i32> = dadini.iter().flat_map(|a| d4.iter().map(move |b| a + b)).collect();
            1.0 - crate::stirpe::con_eroica(cd - bonus, s.v, &dadi)
        };
        let q = if s.inerme { 1.0 } else if self.ritiro(c) == crate::stirpe::Ritiro::Fallito { eroica() } else { dadini.iter().map(uno).sum::<f64>() / dadini.len() as f64 };
        (r.probabilita, r.bonus, r.contro) = (Some((q * 100.0 + 0.5 + 1e-9).floor() as i32), Some(bonus), Some(cd));
        (r.copertura, r.salvezza) = (Some(cop), Some(NOMI_CAR[ts]));
        r
    }
    /// Le caselle coperte e chi ci sta dentro. I nemici che non si vedono non compaiono.
    pub fn anteprima_area(&self, u: usize, m: &'static Magia, q: P, slot: Option<i32>) -> Area {
        if let Some(e) = self.impedimento_magia(u, m, q) {
            return Area { impedimento: Some(e), caselle: vec![], presi: vec![] };
        }
        let l = self.area(u, m, q, slot);
        let presi = self.presi(u, m.forma.is_some_and(Sagoma::da_chi_lancia), &l);
        let salvi = self.risparmiati(u, m, &presi);
        let presi = presi
            .into_iter()
            .filter(|c| self.unita[*c].lato == Lato::G || self.ora[self.forma.k(self.unita[*c].pos)] > 0)
            .map(|c| {
                let v = &self.unita[c].scheda;
                let immune = |si: bool| si.then_some("È immune.");
                let salvo = match &*m.id {
                    "sonno" => self.non_si_addormenta(c),
                    "spruzzo_colorato" => immune(v.immune_a("accecato") || self.accecato(c)),
                    "unto" => immune(v.immune_a("prono")),
                    _ => None,
                };
                let b = Bersaglio { impedimento: salvo, ..self.stima_salvezza(u, m, q, c) };
                if salvi.contains(&c) { Bersaglio { probabilita: Some(0), ..b } } else { b }
            })
            .collect();
        Area { impedimento: None, caselle: l.into_iter().map(coppia).collect(), presi }
    }
}
