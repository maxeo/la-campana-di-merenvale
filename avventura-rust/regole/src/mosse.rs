//! Le azioni di forza e d'intesa: spingere, buttare a terra, afferrare, saltare, aiutare, svegliare, prepararsi, seconda arma.
//! Le pagine sono quelle della SRD 5.1 italiana.
use crate::azioni::{no, FATTO_BONUS};
use crate::colpi::{Colpo, DISTRUTTA};
use crate::griglia::{dist, p, P};
use crate::schede::{arma, Arma, ARMI, DES, FOR};
use crate::stato::*;
use crate::stirpe::{con_eroica, peso, Ritiro};
use crate::Esito;
use serde::Serialize;

/// Difficoltà per scavalcare un ostacolo basso e per atterrare in piedi sul terreno difficile (SRD p. 96).
const CD_SALTO: i32 = 10;
/// Caselle da fare a piedi subito prima per saltare in lungo: 3 metri.
const RINCORSA: i32 = 2;

/// Un salto possibile: le caselle dopo quella di partenza e ciò che può andare storto.
pub(crate) struct Volo {
    pub via: Vec<P>,
    /// Posto in `via` del primo ostacolo da scavalcare.
    pub ostacolo: Option<usize>,
    pub difficile: bool,
}
#[derive(Serialize)]
pub struct ProvaSalto {
    pub nome: &'static str,
    pub cd: i32,
    pub probabilita: i32,
}
#[derive(Serialize)]
pub struct Salto {
    pub x: i32,
    pub y: i32,
    pub costo: i32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub prove: Vec<ProvaSalto>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub opportunita: Vec<crate::schede::Testo>,
}
#[derive(Serialize)]
pub struct Salti {
    /// Quante caselle salta adesso, e quante con la rincorsa.
    pub adesso: i32,
    pub rincorsa: i32,
    pub caselle: Vec<Salto>,
}

/// Probabilità in centesimi di superare una prova; con Guida chi manca di poco ha un altro d4.
fn riesce(bonus: i32, cd: i32, guida: bool, v: i32, ritiro: Ritiro) -> i32 {
    if ritiro == Ritiro::Fallito {
        return (con_eroica(cd - bonus, v, if guida { &[1, 2, 3, 4] } else { &[0] }) * 100.0 + 0.5 + 1e-9).floor() as i32;
    }
    let uno = |n: i32| match cd - n - bonus {
        ..=0 => 1.0,
        manca @ 1..=4 if guida => (5 - manca) as f64 / 4.0,
        _ => 0.0,
    };
    ((1..=20).map(|n| uno(n) * peso(n, v, ritiro == Ritiro::Uno)).sum::<f64>() * 100.0 + 0.5 + 1e-9).floor() as i32
}

impl Battaglia {
    /* ---------- prese ---------- */
    /// Chi è nella presa di `u`.
    pub fn tenuti(&self, u: usize) -> impl Iterator<Item = usize> + '_ {
        (0..self.unita.len()).filter(move |v| self.unita[*v].cond.afferrato == Some(u as u32))
    }
    fn mani_libere(&self, u: usize) -> i32 {
        let s = &self.unita[u].scheda;
        if matches!(&*s.natura, "bestia" | "melma") {
            return 0;
        }
        2 - s.scudo as i32 - self.tenuti(u).count() as i32
    }
    /// Chi tiene qualcuno ha una mano in meno per le armi.
    pub(crate) fn mani_occupate(&self, u: usize, w: &Arma) -> bool {
        &*w.id != "pugno" && self.tenuti(u).next().is_some() && self.mani_libere(u) < if w.due_mani { 2 } else { 1 }
    }
    /// L'arma con cui colpisce chi gli passa accanto.
    pub(crate) fn arma_pronta(&self, u: usize) -> Option<&'static Arma> {
        let w = self.unita[u].scheda.arma_mischia();
        if w.is_some_and(|w| self.mani_occupate(u, w) || self.unita[u].ruggine(w) >= DISTRUTTA) { arma("pugno") } else { w }
    }
    /// Trascinare costa il doppio, salvo qualcuno di almeno due taglie più piccolo (SRD p. 109).
    pub(crate) fn peso(&self, u: usize) -> i32 {
        let mia = self.unita[u].scheda.taglia;
        if self.tenuti(u).any(|v| self.unita[v].scheda.taglia + 1 >= mia) { 2 } else { 1 }
    }
    /// Le caselle che può ancora fare a piedi, con chi trascina.
    pub(crate) fn cammino(&self, u: usize) -> i32 {
        self.passi(u) / self.peso(u)
    }
    /// Le prese finiscono se chi tiene non può più farlo o se i due si allontanano (SRD p. 406).
    pub(crate) fn rompi_prese(&mut self) {
        for v in 0..self.unita.len() {
            let Some(u) = self.unita[v].cond.afferrato.map(|u| u as usize) else { continue };
            let vivi = self.unita[u].pf > 0 && self.unita[v].pf > 0;
            if vivi && !self.incapacitato(u) && dist(self.unita[u].pos, self.unita[v].pos) <= 1 {
                continue;
            }
            self.unita[v].cond.afferrato = None;
            if self.unita[v].pf > 0 {
                self.scrivi(format!("La presa su {} si scioglie.", self.unita[v].nome));
            }
        }
    }
    /// Chi è trascinato segue nella casella appena lasciata o in una vicina. Se non c'è posto, la presa si scioglie.
    pub(crate) fn trascina(&mut self, u: usize, qui: P, strada: &[usize], tratti: &mut Vec<(usize, Vec<[i32; 2]>)>) {
        let la = self.unita[u].pos;
        for v in self.tenuti(u).collect::<Vec<_>>() {
            let da = self.unita[v].pos;
            if dist(da, la) <= 1 {
                continue;
            }
            let mut posto = None;
            self.forma.vicini(da, |k| {
                let q = self.forma.punto(k);
                if self.griglia[k] == NESSUNO && dist(q, la) <= 1 && q != la && (q == qui || (posto.is_none() && !strada.contains(&k))) {
                    posto = Some(q);
                }
            });
            let Some(q) = posto else {
                self.unita[v].cond.afferrato = None;
                self.scrivi(format!("La presa su {} si scioglie: non c’è posto per trascinarlo.", self.unita[v].nome));
                continue;
            };
            self.libera_casella(v);
            self.unita[v].pos = q;
            self.occupa_casella(v);
            match tratti.iter_mut().find(|t| t.0 == v) {
                Some(t) => t.1.push([q.x, q.y]),
                None => tratti.push((v, vec![[da.x, da.y], [q.x, q.y]])),
            }
        }
    }
    pub(crate) fn lascia(&mut self, u: usize, c: Option<usize>) -> Esito {
        let l: Vec<usize> = self.tenuti(u).filter(|v| c.is_none_or(|c| c == *v)).collect();
        if l.is_empty() {
            return no("Non tiene nessuno.");
        }
        if self.solo_prova {
            return Ok(());
        }
        for v in l {
            self.unita[v].cond.afferrato = None;
            self.scrivi(format!("{} lascia andare {}.", self.unita[u].nome, self.unita[v].nome));
        }
        Ok(())
    }

    /* ---------- contese ---------- */
    /// Con che cosa resiste: la migliore fra Atletica e Acrobazia.
    fn difesa(&self, v: usize) -> (&'static str, i32) {
        let s = &self.unita[v].scheda;
        let b = |a| s.bonus_abilita(a).unwrap_or(0);
        // il vantaggio dell'ira vale più di tre punti
        if b("acrobazia") > b("atletica") + if self.in_ira(v) { 3 } else { 0 } { ("Acrobazia", b("acrobazia")) } else { ("Atletica", b("atletica")) }
    }
    /// Una prova contro l'altra. In parità resta tutto com'era (SRD p. 82).
    fn contesa(&mut self, u: usize, (nome, mio): (&'static str, i32), v: usize, (suo_nome, suo): (&'static str, i32)) -> (bool, String) {
        let mut ru = self.d20_di(u, self.di_prova(u, nome == "Atletica"));
        let mut rv = self.d20_di(v, self.di_prova(v, suo_nome == "Atletica"));
        let (mut a, mut d) = (ru.n + mio, rv.n + suo);
        a += self.dadino(u, "guida", d - a + 1);
        d += self.dadino(v, "guida", a - d);
        a += self.ispirazione(u, d - a + 1);
        let prima = ru.n;
        if self.eroica(u, &mut ru, d - a + 1 + prima) {
            a += ru.n - prima;
            a += self.dadino(u, "guida", d - a + 1);
            a += self.ispirazione(u, d - a + 1);
        }
        d += self.ispirazione(v, a - d);
        let prima = rv.n;
        if self.eroica(v, &mut rv, a - d + prima) {
            d += rv.n - prima;
            d += self.dadino(v, "guida", a - d);
            d += self.ispirazione(v, a - d);
        }
        a -= self.parole_taglienti(u, a - d);
        d -= self.parole_taglienti(v, d - a + 1);
        let ok = a > d;
        self.ev.push(Evento::D20 { id: self.unita[u].id.clone(), n: ru.n, v: None, bonus: None, tot: Some(a), contro: Some(d), ok: Some(ok), nome: nome.into() });
        (ok, format!("{nome} {a} contro {suo_nome} {d}"))
    }
    /// Bonus dei due e probabilità in centesimi che vinca `u`.
    pub(crate) fn stima_contesa(&self, u: usize, v: usize) -> (i32, &'static str, i32, i32) {
        let mio = self.unita[u].scheda.bonus_abilita("atletica").unwrap_or(0);
        let (nome, suo) = self.difesa(v);
        let guida = self.ha_effetto(u, "guida");
        let (vm, vs) = (self.di_prova(u, true), self.di_prova(v, nome == "Atletica"));
        let (fu, fv) = (self.ritiro(u), self.ritiro(v));
        let q: f64 = if fv == Ritiro::Fallito && fu != Ritiro::Fallito {
            // si guarda dalla parte di chi può ritirare: resiste se fa almeno quanto `u`
            (1..=20).map(|n| (100 - riesce(suo, n + mio, false, vs, fv)) as f64 * peso(n, vm, fu == Ritiro::Uno)).sum()
        } else {
            (1..=20).map(|n| riesce(mio, n + suo + 1, guida, vm, fu) as f64 * peso(n, vs, fv == Ritiro::Uno)).sum()
        };
        (mio, nome, suo, (q + 0.5 + 1e-9).floor() as i32)
    }
    /// Dove finirebbe `c` se `u` lo spingesse: una casella più in là, se c'è posto.
    pub(crate) fn arrivo_spinta(&self, u: usize, c: usize) -> Option<P> {
        let (a, q) = (self.unita[u].pos, self.unita[c].pos);
        let fin = p(q.x + (q.x - a.x).signum(), q.y + (q.y - a.y).signum());
        let mut libero = false;
        self.forma.vicini(q, |k| libero |= k == self.forma.k(fin));
        Some(fin).filter(|q| libero && self.chi_e(*q).is_none())
    }
    /// Perché `t` (spingi, atterra o afferra) non si può fare contro `c`.
    pub fn impedimento_forza(&self, u: usize, t: &str, c: usize) -> Option<&'static str> {
        let (a, v) = (&self.unita[u], &self.unita[c]);
        if dist(a.pos, v.pos) > 1 || !self.in_vista(a.pos, v.pos) {
            return Some("Troppo lontano");
        }
        if self.affascinato_da(u, c) {
            return Some("È affascinato: non vuole fargli del male");
        }
        if v.scheda.taglia > a.scheda.taglia + 1 {
            return Some("È troppo grande");
        }
        match t {
            "spingi" => self.arrivo_spinta(u, c).is_none().then_some("Dietro non c’è posto"),
            "atterra" if v.scheda.immune_a("prono") => Some("È immune"),
            "atterra" => v.cond.prono.then_some("È già a terra"),
            _ if v.cond.afferrato.is_some() => Some("È già nella presa di qualcuno"),
            _ => (self.mani_libere(u) < 1).then_some("Serve una mano libera"),
        }
    }
    /// Spingere, buttare a terra, afferrare: prendono il posto di un attacco (SRD p. 109).
    pub(crate) fn di_forza(&mut self, u: usize, az: &Azione, c: Option<usize>) -> Esito {
        self.serve_attacco(u)?;
        let Some(c) = c.filter(|c| self.nemico_di(u, *c)) else { return no("Scegli un nemico accanto.") };
        if let Some(e) = self.impedimento_forza(u, &az.t, c) {
            return no(format!("{e}."));
        }
        if self.solo_prova {
            return Ok(());
        }
        self.spendi_attacco(u);
        self.unita[u].cond.nascosto = false;
        self.rompe_santuario(u);
        if self.trattiene(u, c) {
            return Ok(());
        }
        if self.unita[c].lato == Lato::N && !self.unita[c].sveglio() {
            self.sveglia(c);
        }
        let mio = self.unita[u].scheda.bonus_abilita("atletica").unwrap_or(0);
        let (ok, come) = self.contesa(u, ("Atletica", mio), c, self.difesa(c));
        let (verbo, bene, male) = match &*az.t {
            "spingi" => ("spingere", "Arretra di un metro e mezzo.", "Non si sposta."),
            "atterra" => ("buttare a terra", "Cade a terra.", "Resta in piedi."),
            _ => ("afferrare", "La presa tiene: non può più muoversi.", "La presa non riesce."),
        };
        self.scrivi(format!("{} prova a {verbo} {}: {come}. {}", self.unita[u].nome, self.unita[c].nome, if ok { bene } else { male }));
        if !ok {
            return Ok(());
        }
        match &*az.t {
            "spingi" => {
                let da = self.unita[c].pos;
                let Some(q) = self.arrivo_spinta(u, c) else { return Ok(()) };
                self.libera_casella(c);
                self.unita[c].pos = q;
                self.occupa_casella(c);
                // non si è mosso da solo: nessuno lo colpisce al passaggio
                self.ev.push(Evento::Muovi { id: self.unita[c].id.clone(), via: vec![[da.x, da.y], [q.x, q.y]], insieme: false, come: Some("spinta") });
                if self.unta(q) && !self.unta(da) {
                    self.scivola(c);
                }
            }
            "atterra" => self.butta_a_terra(c),
            _ => self.unita[c].cond.afferrato = Some(u as u32),
        }
        Ok(())
    }
    /// Un'azione per uscire da una presa.
    pub(crate) fn divincola(&mut self, u: usize, da: usize) {
        let suo = self.unita[da].scheda.bonus_abilita("atletica").unwrap_or(0);
        let (ok, come) = self.contesa(u, self.difesa(u), da, ("Atletica", suo));
        self.scrivi(format!("{} si divincola dalla presa di {}: {come}. {}", self.unita[u].nome, self.unita[da].nome, if ok { "Si libera." } else { "Resta nella presa." }));
        if ok {
            self.unita[u].cond.afferrato = None;
        }
    }

    /* ---------- salto in lungo ---------- */
    /// Caselle che salta: un piede per punto di Forza con la rincorsa, metà da fermo (SRD p. 96).
    pub(crate) fn lungo(&self, u: usize, rincorsa: bool) -> i32 {
        self.unita[u].scheda.car[FOR] / if rincorsa { 5 } else { 10 } * if self.unita[u].cond.vento { 2 } else { 1 } + self.unita[u].scheda.stirpe.salto
    }
    fn ha_rincorsa(&self, u: usize) -> bool {
        self.unita[u].az.as_ref().is_some_and(|a| a.rincorsa >= RINCORSA)
    }
    /// Perché adesso non può saltare da nessuna parte.
    fn non_salta(&self, u: usize) -> Option<&'static str> {
        if self.unita[u].cond.prono {
            Some("È a terra: prima deve rialzarsi.")
        } else if self.fermato(u) {
            Some("È trattenuto: non può saltare.")
        } else if self.tenuti(u).next().is_some() {
            Some("Non può saltare mentre tiene qualcuno.")
        } else if self.az(u).mov < 1 {
            Some("Non gli resta movimento.")
        } else if self.lungo(u, self.ha_rincorsa(u)) < 1 {
            Some(if self.lungo(u, true) < 1 { "Non ha abbastanza Forza per saltare." } else { "Da fermo non ce la fa: prima servono due caselle di rincorsa." })
        } else {
            None
        }
    }
    pub(crate) fn volo(&self, u: usize, q: P) -> Result<Volo, &'static str> {
        let da = self.unita[u].pos;
        let n = dist(da, q);
        if !self.forma.dentro(q) || n < 1 {
            return Err("Scegli dove saltare.");
        }
        if n > self.lungo(u, self.ha_rincorsa(u)) {
            return Err(if n <= self.lungo(u, true) { "Troppo lontano: prima servono due caselle di rincorsa." } else { "È un salto troppo lungo." });
        }
        if n > self.az(u).mov {
            return Err("Non gli resta abbastanza movimento.");
        }
        if !self.vista(self.forma.k(q)) || !self.in_vista(da, q) {
            return Err("Non vede dove atterra.");
        }
        if self.forma.blocca(q) || self.chi_e(q).is_some() {
            return Err("Lì non c’è posto per atterrare.");
        }
        let via: Vec<P> = (1..=n).map(|i| p(da.x + (2 * (q.x - da.x) * i + n).div_euclid(2 * n), da.y + (2 * (q.y - da.y) * i + n).div_euclid(2 * n))).collect();
        // si scavalcano solo banchi e tavoli
        let alto = |q: P| self.forma.blocca(q) && !matches!(self.forma.cella(q), 'B' | 'T');
        let mut prima = da;
        for c in &via {
            if alto(*c) || alto(p(c.x, prima.y)) || alto(p(prima.x, c.y)) {
                return Err("C’è un ostacolo troppo alto.");
            }
            if self.chi_e(*c).is_some_and(|i| self.unita[i].vivo() && !self.unita[i].cond.prono) {
                return Err("C’è qualcuno in mezzo.");
            }
            prima = *c;
        }
        Ok(Volo { ostacolo: via.iter().position(|c| self.forma.blocca(*c)), difficile: self.frena(u, q, self.guada(u)), via })
    }
    pub(crate) fn salta(&mut self, u: usize, az: &Azione) -> Esito {
        if let Some(e) = self.non_salta(u) {
            return no(e);
        }
        let Some(q) = az.punto() else { return if self.solo_prova { Ok(()) } else { no("Scegli dove saltare.") } };
        let mut volo = self.volo(u, q)?;
        if self.solo_prova {
            return Ok(());
        }
        let (nome, scheda, intero) = (self.unita[u].nome.clone(), self.unita[u].scheda.clone(), volo.via.len());
        if let Some(i) = volo.ostacolo {
            let r = self.d20_di(u, self.di_prova(u, true));
            let tot = r.n;
            let (ok, tot) = self.prova(u, r, tot + scheda.bonus_abilita("atletica").unwrap_or(0), CD_SALTO, "Atletica");
            self.scrivi(format!("{nome} salta l’ostacolo: Atletica {tot} contro {CD_SALTO}. {}", if ok { "Passa." } else { "Ci sbatte contro e si ferma." }));
            if !ok {
                volo.via.truncate(i);
                while volo.via.last().is_some_and(|q| self.chi_e(*q).is_some()) {
                    volo.via.pop();
                }
            }
        } else {
            self.scrivi(format!("{nome} salta."));
        }
        let mancano = (intero - volo.via.len()) as i32;
        let strada: Vec<usize> = std::iter::once(self.unita[u].pos).chain(volo.via).map(|q| self.forma.k(q)).collect();
        self.cammina(u, &strada, true);
        self.az_mut(u).mov -= mancano;
        if volo.difficile && self.unita[u].pos == q && self.unita[u].vivo() && !self.unita[u].cond.prono {
            let r = self.d20_di(u, self.di_prova(u, false));
            let tot = r.n;
            let (ok, tot) = self.prova(u, r, tot + scheda.bonus_abilita("acrobazia").unwrap_or(scheda.modif(DES)), CD_SALTO, "Acrobazia");
            self.scrivi(format!("{nome} atterra sul terreno difficile: Acrobazia {tot} contro {CD_SALTO}. {}", if ok { "Resta in piedi." } else { "Cade a terra." }));
            if !ok {
                self.butta_a_terra(u);
            }
        }
        Ok(())
    }
    /// Dove può saltare adesso, con le prove da superare e chi lo colpirebbe.
    pub fn anteprima_salto(&self, u: usize) -> Salti {
        let da = self.unita[u].pos;
        let mut r = Salti { adesso: self.lungo(u, self.ha_rincorsa(u)), rincorsa: self.lungo(u, true), caselle: vec![] };
        if self.attivo() != Some(u) || self.non_salta(u).is_some() {
            return r;
        }
        let guida = self.ha_effetto(u, "guida");
        let prova = |nome, abilita| ProvaSalto { nome, cd: CD_SALTO, probabilita: riesce(self.unita[u].scheda.bonus_abilita(abilita).unwrap_or(0), CD_SALTO, guida, self.di_prova(u, abilita == "atletica"), self.ritiro(u)) };
        for y in da.y - r.adesso..=da.y + r.adesso {
            for x in da.x - r.adesso..=da.x + r.adesso {
                let Ok(volo) = self.volo(u, p(x, y)) else { continue };
                let mut s = Salto { x, y, costo: volo.via.len() as i32, prove: vec![], opportunita: vec![] };
                if volo.ostacolo.is_some() {
                    s.prove.push(prova("Atletica", "atletica"));
                }
                if volo.difficile {
                    s.prove.push(prova("Acrobazia", "acrobazia"));
                }
                let mut qui = da;
                for la in volo.via {
                    for n in self.colpi_al_passo(u, qui, la) {
                        if !s.opportunita.contains(&self.unita[n].id) {
                            s.opportunita.push(self.unita[n].id.clone());
                        }
                    }
                    qui = la;
                }
                r.caselle.push(s);
            }
        }
        r
    }

    /* ---------- aiutare, svegliare ---------- */
    pub fn impedimento_aiuto(&self, u: usize, c: usize) -> Option<&'static str> {
        if dist(self.unita[u].pos, self.unita[c].pos) > 1 {
            Some("Serve essere accanto")
        } else {
            self.unita[c].cond.distratto.is_some().then_some("Qualcuno lo sta già distraendo")
        }
    }
    /// Il prossimo attacco di un compagno contro un nemico accanto ha vantaggio (SRD p. 105).
    pub(crate) fn aiuta(&mut self, u: usize, c: Option<usize>) -> Esito {
        self.serve_azione(u)?;
        let lato = self.unita[u].lato;
        if !self.unita.iter().enumerate().any(|(i, v)| i != u && v.lato == lato && v.vivo()) {
            return no("Non c’è nessun compagno da aiutare.");
        }
        let Some(c) = c.filter(|c| self.nemico_di(u, *c)) else { return no("Scegli un nemico accanto.") };
        if let Some(e) = self.impedimento_aiuto(u, c) {
            return no(format!("{e}."));
        }
        if self.solo_prova {
            return Ok(());
        }
        self.az_mut(u).azione -= 1;
        self.unita[c].cond.distratto = Some(u as u32);
        self.scrivi(format!("{} distrae {}: il prossimo attacco di un compagno ha vantaggio.", self.unita[u].nome, self.unita[c].nome));
        Ok(())
    }
    /// Il compagno di `a` che sta distraendo `c`.
    pub(crate) fn aiutato(&self, a: usize, c: usize) -> bool {
        self.unita[c].cond.distratto.is_some_and(|h| h as usize != a && self.unita[h as usize].lato == self.unita[a].lato && self.unita[h as usize].vivo())
    }
    pub(crate) fn scuote(&mut self, u: usize, c: Option<usize>) -> Esito {
        self.serve_azione(u)?;
        let Some(c) = c.filter(|c| *c != u && self.unita[*c].lato == self.unita[u].lato && self.unita[*c].vivo() && self.unita[*c].cond.dorme()) else { return no("Non c’è nessuno da svegliare.") };
        if dist(self.unita[u].pos, self.unita[c].pos) > 1 {
            return no("Devi essere accanto.");
        }
        if self.solo_prova {
            return Ok(());
        }
        self.az_mut(u).azione -= 1;
        self.unita[c].cond.dorme = None;
        self.scrivi(format!("{} scuote {}, che si sveglia.", self.unita[u].nome, self.unita[c].nome));
        Ok(())
    }

    /* ---------- prepararsi ---------- */
    /// Mette da parte un attacco per il primo nemico che entra nella portata (SRD p. 106).
    pub(crate) fn si_prepara(&mut self, u: usize, az: &Azione) -> Esito {
        self.serve_azione(u)?;
        let w = az.arma.as_ref().and_then(|a| arma(a));
        let mia = if self.unita[u].scheda.attacco.is_some() { Some("attacco".into()) } else { w.filter(|w| self.unita[u].scheda.ha_arma(w)).map(|w| w.id.clone()) };
        let Some(mia) = mia else { return no("Non ha quest’arma.") };
        if w.is_some_and(|w| self.mani_occupate(u, w)) {
            return no("Ha le mani occupate.");
        }
        if w.is_some_and(|w| self.unita[u].ruggine(w) >= DISTRUTTA) {
            return no("È corrosa: non serve più.");
        }
        if self.solo_prova {
            return Ok(());
        }
        self.az_mut(u).azione -= 1;
        self.unita[u].cond.preparato = Some(mia);
        self.scrivi(format!("{} si prepara: colpirà il primo nemico che gli arriva a tiro.", self.unita[u].nome));
        Ok(())
    }
    /// Chi, preparato, colpisce `u` che è appena passato da `qui` a `la`.
    pub(crate) fn preparati_contro(&self, u: usize, qui: P, la: P) -> Vec<usize> {
        let a_tiro = |n: usize, q: P| {
            let v = &self.unita[n];
            let w = v.cond.preparato.as_ref().and_then(|i| arma(i));
            let (portata, gittata) = match (&v.scheda.attacco, w) {
                (Some(a), _) => (a.portata, a.gittata),
                (None, Some(w)) => (w.portata, w.gittata),
                _ => return false,
            };
            dist(v.pos, q) <= gittata.map_or(portata, |g| g[0]) && self.vede(n, q)
        };
        (0..self.unita.len())
            .filter(|n| self.unita[*n].cond.preparato.is_some() && self.nemico_di(u, *n) && self.unita[*n].reaz.unwrap_or(0) > 0 && !self.incapacitato(*n) && !self.affascinato_da(*n, u))
            .filter(|n| !a_tiro(*n, qui) && a_tiro(*n, la))
            .collect()
    }
    pub(crate) fn colpo_preparato(&mut self, n: usize, u: usize) {
        let w = self.unita[n].cond.preparato.take().and_then(|i| arma(&i));
        if self.unita[n].scheda.attacco.is_none() && w.is_some_and(|w| self.mani_occupate(n, w)) {
            return;
        }
        let Some(colpo) = self.colpo_di(n, w, u) else { return };
        self.unita[n].reaz = Some(0);
        self.attacca(n, u, Colpo { reazione: true, nota: ", attacco preparato", ..colpo });
    }

    /* ---------- seconda arma ---------- */
    /// L'arma leggera nell'altra mano, se con la prima ha colpito `prima`.
    fn altra_mano(&self, u: usize, prima: &str) -> Option<&'static Arma> {
        let armi = &self.unita[u].scheda.armi;
        let i = armi.iter().position(|w| &*w.id == prima && w.leggera)?;
        armi.iter().enumerate().find(|(j, w)| *j != i && w.leggera).map(|(_, w)| *w)
    }
    /// Due armi leggere da mischia: allora la seconda si può usare come azione bonus.
    pub fn due_armi(&self, u: usize) -> bool {
        self.unita[u].scheda.attacco.is_none() && self.unita[u].scheda.armi.iter().filter(|w| w.leggera).count() > 1
    }
    pub(crate) fn segna_leggera(&mut self, u: usize, w: Option<&Arma>) {
        let Some(id) = w.map(|w| w.base.as_ref().unwrap_or(&w.id)).filter(|i| self.altra_mano(u, i).is_some()).cloned() else { return };
        self.az_mut(u).leggera = Some(id);
    }
    /// L'arma della seconda mano contro `c`: accanto si colpisce, da lontano si lancia, se si può.
    pub fn seconda_arma(&self, u: usize, c: usize) -> Result<&'static Arma, &'static str> {
        let prima = self.unita[u].az.as_ref().and_then(|a| a.leggera.as_ref()).ok_or("Prima serve un attacco con un’arma leggera")?;
        let w = self.altra_mano(u, prima).ok_or("Serve un’altra arma leggera")?;
        let lancio = ARMI.iter().find(|x| x.base.as_ref() == Some(&w.id)).filter(|_| dist(self.unita[u].pos, self.unita[c].pos) > w.portata);
        Ok(lancio.unwrap_or(w))
    }
    pub(crate) fn con_la_seconda(&mut self, u: usize, c: Option<usize>) -> Esito {
        if self.az(u).bonus < 1 {
            return no(FATTO_BONUS);
        }
        if self.az(u).leggera.is_none() {
            return no("Prima serve un attacco con un’arma leggera.");
        }
        let Some(c) = c.filter(|c| self.nemico_di(u, *c)) else { return no("Scegli un bersaglio.") };
        let w = self.seconda_arma(u, c).map_err(|e| format!("{e}."))?;
        if self.affascinato_da(u, c) {
            return no("È affascinato: non vuole fargli del male.");
        }
        if let Some(e) = self.impedimento_arma(u, Some(w), c) {
            return no(format!("{e}."));
        }
        let Some(colpo) = self.colpo_di(u, Some(w), c) else { return no("Non ha quest’arma.") };
        if self.solo_prova {
            return Ok(());
        }
        let a = self.az_mut(u);
        a.bonus -= 1;
        a.leggera = None;
        // ai danni non si somma il modificatore, a meno che sia negativo (SRD p. 108)
        self.attacca(u, c, Colpo { mod_danno: if &*self.unita[u].scheda.doti.stile == "due_armi" { colpo.mod_danno } else { colpo.mod_danno.min(0) }, nota: ", seconda arma", ..colpo });
        Ok(())
    }
}
