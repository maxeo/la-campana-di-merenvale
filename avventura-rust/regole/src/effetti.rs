//! Effetti degli incantesimi che durano: concentrazione, scadenze, zone sul terreno, dadi in più, tiri salvezza, reazioni.
//! Le pagine sono quelle della SRD 5.1 italiana.
use crate::griglia::{dist, p, P};
use crate::schede::{magia, Chi, Genere, Magia, COS, DES, FOR, INT, NOMI_CAR, SAG};
use crate::stato::*;

/// Metri in parole, da caselle di un metro e mezzo.
pub(crate) fn metri(c: i32) -> String {
    if c % 2 == 0 { format!("{} metri", c * 3 / 2) } else { format!("{},5 metri", c * 3 / 2) }
}
/// Quanto un effetto alza la Classe Armatura.
pub(crate) fn ca_piu(id: &str) -> i32 {
    match id {
        "scudo_fede" => 2,
        "scudo" => 5,
        _ => 0,
    }
}
/// Un tiro salvezza da fare contro la magia.
pub(crate) struct Salvezza {
    pub ts: usize,
    pub cd: i32,
    /// Vantaggio (1) o svantaggio (-1).
    pub v: i32,
    /// Copertura.
    pub piu: i32,
    pub inerme: bool,
}

impl Battaglia {
    /* ---------- che cosa c'è addosso a chi ---------- */
    pub fn effetto_su(&self, u: usize, id: &str) -> Option<usize> {
        self.effetti.iter().position(|e| &*e.m.id == id && e.su.contains(&(u as u32)))
    }
    pub fn ha_effetto(&self, u: usize, id: &str) -> bool {
        self.effetto_su(u, id).is_some()
    }
    /// Quanto gli effetti addosso alzano la Classe Armatura.
    pub(crate) fn ca_magica(&self, u: usize) -> i32 {
        self.effetti.iter().filter(|e| e.su.contains(&(u as u32))).map(|e| ca_piu(&e.m.id)).sum()
    }
    /// Il tocco gelido impedisce le cure.
    pub(crate) fn senza_cure(&self, u: usize) -> bool {
        self.effetti.iter().any(|e| &*e.m.id == "tocco_gelido" && !e.al_termine && e.su.contains(&(u as u32)))
    }
    pub fn accecato(&self, u: usize) -> bool {
        self.ha_effetto(u, "spruzzo_colorato") || self.ha_effetto(u, "cecita_sordita")
    }
    /// Velocità zero: la rete o i rampicanti.
    pub fn trattenuto(&self, u: usize) -> bool {
        self.unita[u].cond.trattenuto || self.ha_effetto(u, "intralciare")
    }
    /// Non può muoversi: trattenuto o nella presa di qualcuno.
    pub fn fermato(&self, u: usize) -> bool {
        self.trattenuto(u) || self.unita[u].cond.afferrato.is_some()
    }
    /// Né azioni né reazioni (SRD p. 406).
    pub fn incapacitato(&self, u: usize) -> bool {
        self.unita[u].cond.dorme() || self.unita[u].cond.stordito.is_some() || self.ha_effetto(u, "risata_incontenibile") || self.paralizzato(u)
    }
    /// Non può agire nel suo turno.
    pub(crate) fn bloccato(&self, u: usize) -> bool {
        self.incapacitato(u) || self.ha_effetto(u, "comando") || self.ha_effetto(u, "scacciare_sacrileghi")
    }
    /// Chi l'ha affascinato: non può attaccarlo.
    pub(crate) fn affascinato_da(&self, u: usize, c: usize) -> bool {
        self.effetti.iter().any(|e| matches!(&*e.m.id, "charme_persone" | "amicizia_animali") && e.di == c as u32 && e.su.contains(&(u as u32)))
    }
    pub fn velocita(&self, u: usize) -> i32 {
        let vel = self.unita[u].scheda.vel + if self.ha_effetto(u, "passo_veloce") { 2 } else { 0 };
        // allo stremo: dal secondo livello la metà, al quinto niente (SRD, sfinimento)
        match self.unita[u].ris("sfinito") {
            ..=1 => vel,
            2..=4 => vel / 2,
            _ => 0,
        }
    }
    /// Quanto movimento costa rialzarsi: metà della velocità (SRD p. 104).
    pub fn per_alzarsi(&self, u: usize) -> i32 {
        if self.unita[u].cond.prono { self.velocita(u) / 2 } else { 0 }
    }
    /// Movimento che resta per camminare, una volta in piedi. Negativo se non basta per rialzarsi.
    pub(crate) fn passi(&self, u: usize) -> i32 {
        self.unita[u].az.as_ref().map_or(0, |a| a.mov) - self.per_alzarsi(u)
    }
    pub(crate) fn rialza(&mut self, u: usize) {
        let costo = self.per_alzarsi(u);
        if !self.unita[u].cond.prono {
            return;
        }
        if let Some(a) = &mut self.unita[u].az {
            a.mov -= costo;
        }
        self.unita[u].cond.prono = false;
        self.scrivi(format!("{} si rialza.", self.unita[u].nome));
    }
    pub(crate) fn butta_a_terra(&mut self, u: usize) {
        if !self.unita[u].scheda.immune_a("prono") {
            self.unita[u].cond.prono = true;
        }
    }

    /* ---------- zone ---------- */
    /// Da rifare ogni volta che cambiano gli effetti.
    pub(crate) fn rifai_zone(&mut self) {
        let k = |b: &Self, id: &[&str]| {
            let mut l: Vec<u32> = b.effetti.iter().filter(|e| id.contains(&&*e.m.id)).flat_map(|e| &e.zona).map(|q| b.forma.k(*q) as u32).collect();
            l.sort_unstable();
            l.dedup();
            l
        };
        self.nebbia = k(self, &["nube_nebbia"]);
        self.difficile = k(self, &["unto", "intralciare"]);
        self.scivoloso = k(self, &["unto"]);
        self.polle = k(self, &["polla"]);
        self.impacci = k(self, &["unto", "intralciare", "polla"]);
        self.firma = None;
    }
    fn dentro(l: &[u32], k: usize) -> bool {
        l.binary_search(&(k as u32)).is_ok()
    }
    /// Terreno difficile, della mappa o per magia.
    pub fn lenta(&self, q: P) -> bool {
        self.forma.lenta(q) || (!self.difficile.is_empty() && self.forma.dentro(q) && Self::dentro(&self.difficile, self.forma.k(q)))
    }
    /// Rampicanti o unto: terreno difficile per magia.
    pub(crate) fn incantata(&self, q: P) -> bool {
        Self::dentro(&self.difficile, self.forma.k(q))
    }
    pub(crate) fn unta(&self, q: P) -> bool {
        !self.scivoloso.is_empty() && Self::dentro(&self.scivoloso, self.forma.k(q))
    }
    /// C'è nebbia fra le due caselle, estremi compresi? La propria casella si vede sempre.
    pub(crate) fn nebbia_fra(&self, a: P, c: P) -> bool {
        if self.nebbia.is_empty() || a == c {
            return false;
        }
        let n = dist(a, c) * 2;
        (0..=n).any(|i| {
            let q = |a: i32, c: i32| (a as f64 + 0.5 + ((c - a) * i) as f64 / n as f64).floor() as i32;
            let q = p(q(a.x, c.x), q(a.y, c.y));
            self.forma.dentro(q) && Self::dentro(&self.nebbia, self.forma.k(q))
        })
    }
    /// Le luci degli incantesimi: dove, raggio di luce piena, raggio di luce fioca.
    pub(crate) fn luci_magiche(&self) -> Vec<(P, i32, i32)> {
        let mut l = vec![];
        for e in &self.effetti {
            let (piena, fioca) = match &*e.m.id {
                "luce" => (4, 8),
                "produrre_fiamma" => (2, 4),
                "luminescenza" | "luci_danzanti" => (-1, 2),
                _ => continue,
            };
            let vivi = e.su.iter().map(|i| &self.unita[*i as usize]).filter(|u| u.occupa()).map(|u| u.pos);
            l.extend(vivi.chain(e.zona.iter().copied()).map(|q| (q, piena, fioca)));
        }
        l
    }
    /// Chi entra nell'unto o ci finisce il turno. Vero se cade (SRD p. 219).
    pub(crate) fn scivola(&mut self, u: usize) -> bool {
        let k = self.unita[u].pos;
        let Some(e) = self.effetti.iter().find(|e| &*e.m.id == "unto" && e.zona.contains(&k)) else { return false };
        let (m, cd) = (e.m, e.cd);
        self.resta_in_piedi(u, m, cd)
    }
    fn resta_in_piedi(&mut self, u: usize, m: &'static Magia, cd: i32) -> bool {
        if self.unita[u].cond.prono || !self.unita[u].vivo() || self.unita[u].scheda.immune_a("prono") {
            return false;
        }
        let s = self.salvezza(u, m, None, cd, 0);
        let (ok, come) = self.salva(u, s);
        let nome = self.unita[u].nome.clone();
        self.scrivi(format!("{nome} sull’unto, tiro salvezza su Destrezza: {come}. {}", if ok { "Resta in piedi." } else { "Cade a terra." }));
        if !ok {
            self.butta_a_terra(u);
        }
        !ok
    }

    /* ---------- cominciare e finire ---------- */
    pub fn concentrato(&self, u: usize) -> Option<usize> {
        self.effetti.iter().position(|e| e.m.conc && e.di == u as u32)
    }
    /// Un effetto nuovo. Chi si concentrava su altro smette (SRD p. 116).
    pub(crate) fn metti_effetto(&mut self, e: Effetto) {
        if e.m.conc {
            self.smetti(e.di as usize, "");
        }
        for u in &e.su {
            self.unita[*u as usize].ca += ca_piu(&e.m.id);
        }
        self.effetti.push(e);
        self.rifai_zone();
    }
    pub(crate) fn togli_effetto(&mut self, i: usize) {
        let su = self.effetti[i].su.clone();
        for u in su {
            self.libera_da(i, u as usize);
        }
        self.effetti.remove(i);
        self.rifai_zone();
    }
    /// Toglie l'effetto da uno solo. L'effetto resta anche se non prende più nessuno.
    fn libera_da(&mut self, i: usize, u: usize) {
        let id = self.effetti[i].m.id.clone();
        self.effetti[i].su.retain(|x| *x != u as u32);
        self.unita[u].ca -= ca_piu(&id);
        if &*id == "eroismo" {
            self.unita[u].temp = None;
        }
    }
    /// Toglie l'effetto da uno solo, e del tutto se era l'ultimo e non c'è una zona.
    pub(crate) fn togli_da(&mut self, i: usize, u: usize) {
        self.libera_da(i, u);
        if self.effetti[i].su.is_empty() && self.effetti[i].zona.is_empty() {
            self.togli_effetto(i);
        }
    }
    /// Finisce la concentrazione. `perche` vuoto: l'ha voluto lui.
    pub(crate) fn smetti(&mut self, u: usize, perche: &str) {
        let Some(i) = self.concentrato(u) else { return };
        let nome = self.effetti[i].m.nome.clone();
        self.togli_effetto(i);
        self.scrivi(format!("{}{perche}: {nome} finisce.", self.unita[u].nome));
    }
    /// All'inizio (o alla fine) del turno di `u` finisce ciò che doveva durare fino ad allora.
    pub(crate) fn scadenze(&mut self, u: usize, al_termine: bool) {
        if al_termine {
            // il bagliore del dardo tracciante resta fino alla fine del turno successivo di chi l'ha lanciato (SRD p. 151)
            for v in &mut self.unita {
                for s in [&mut v.cond.segnato, &mut v.cond.debito, &mut v.cond.sviato, &mut v.cond.stordito] {
                    *s = s.filter(|s| s.di != u as u32 || s.r >= self.round);
                }
            }
        }
        while let Some(i) = self.effetti.iter().position(|e| e.turno == u as u32 && e.fine.is_some_and(|f| f <= self.round) && e.al_termine == al_termine) {
            let (nome, detto) = (self.effetti[i].m.nome.clone(), self.effetti[i].m.durata > 1);
            self.togli_effetto(i);
            if detto {
                self.scrivi(format!("{nome} finisce."));
            }
        }
    }
    /// Ciò che succede a `u` quando finisce il suo turno.
    pub(crate) fn chiudi_turno(&mut self, u: usize) {
        if self.unita[u].vivo() && !self.effetti.is_empty() {
            if self.unta(self.unita[u].pos) {
                self.scivola(u);
            }
            self.ride_ancora(u, 0);
            self.ritenta(u);
        }
        self.chiude_mestiere(u);
        self.scadenze(u, true);
    }
    pub(crate) fn apri_turno(&mut self, u: usize) {
        self.apre_mestiere(u);
        self.apre_arte(u);
        self.scadenze(u, false);
        self.sotto_la_luna(u);
        if let Some(i) = self.effetto_su(u, "eroismo").filter(|_| self.unita[u].pf > 0) {
            let n = self.effetti[i].piu;
            self.unita[u].temp = Some(self.unita[u].temp.unwrap_or(0).max(n));
        }
    }
    /// La risata: un altro tiro alla fine del turno e, con vantaggio, a ogni ferita (SRD p. 198).
    fn ride_ancora(&mut self, u: usize, v: i32) {
        let Some(i) = self.effetto_su(u, "risata_incontenibile") else { return };
        let (m, cd) = (self.effetti[i].m, self.effetti[i].cd);
        let s = self.salvezza(u, m, None, cd, v);
        let (ok, come) = self.salva(u, s);
        self.scrivi(format!("{}, tiro salvezza su Saggezza: {come}. {}", self.unita[u].nome, if ok { "Smette di ridere." } else { "Ride ancora." }));
        if ok {
            if let Some(i) = self.effetto_su(u, "risata_incontenibile") {
                self.togli_da(i, u);
            }
        }
    }
    /// Dopo una ferita: concentrazione, risata, creature affascinate. `n` conta anche i danni presi dai punti temporanei.
    pub(crate) fn dopo_ferita(&mut self, c: usize, n: i32) {
        if n <= 0 || self.effetti.is_empty() {
            return;
        }
        if self.unita[c].pf <= 0 {
            self.smetti(c, " cade e perde la concentrazione");
        } else if self.concentrato(c).is_some() {
            let cd = (n / 2).max(10);
            let (ok, come) = self.salva(c, Salvezza { ts: COS, cd, v: 0, piu: 0, inerme: false });
            self.scrivi(format!("{}, concentrazione: {come}. {}", self.unita[c].nome, if ok { "Resiste." } else { "La perde." }));
            if !ok {
                self.smetti(c, "");
            }
        }
        if self.unita[c].pf > 0 {
            self.ride_ancora(c, 1);
        }
        while let Some(i) = self.effetti.iter().position(|e| matches!(&*e.m.id, "charme_persone" | "amicizia_animali" | "scacciare_sacrileghi") && e.su.contains(&(c as u32))) {
            self.togli_da(i, c);
        }
    }
    /// Torna la calma: resta solo ciò che dura almeno dieci minuti.
    pub(crate) fn effetti_dopo_scontro(&mut self) {
        while let Some(i) = self.effetti.iter().position(|e| e.m.durata < 100) {
            self.togli_effetto(i);
        }
        for e in &mut self.effetti {
            e.fine = None;
        }
    }
    /// Quando comincia lo scontro il tempo si conta in round.
    pub(crate) fn effetti_in_round(&mut self) {
        let round = self.round;
        for e in self.effetti.iter_mut().filter(|e| e.fine.is_none() && e.m.durata < 600) {
            e.fine = Some(round + e.m.durata);
        }
    }

    /* ---------- dentro e fuori dalla storia ---------- */
    /// Vero per gli incantesimi lanciati nella storia che contano anche in battaglia.
    pub fn riprende(m: &Magia) -> bool {
        m.genere == Genere::Armatura || (m.durata >= 100 && matches!(m.genere, Genere::Effetto | Genere::Fiuto | Genere::Attacco) && m.chi != Some(Chi::Nemici)) || &*m.id == "produrre_fiamma"
    }
    /// Un incantesimo che era già attivo quando si arriva sulla mappa.
    pub fn riprendi(&mut self, m: &'static Magia, di: &str, su: &[String]) {
        let Some(u) = self.trova(di).filter(|_| Self::riprende(m)) else { return };
        let su: Vec<usize> = su.iter().filter_map(|i| self.trova(i)).collect();
        if m.genere == Genere::Armatura {
            for c in su {
                self.arma_di_magia(c);
            }
            return;
        }
        let fine = (self.fase == Fase::Battaglia && m.durata < 600).then_some(self.round + m.durata);
        let su = if m.genere == Genere::Fiuto { vec![] } else { su.into_iter().map(|c| c as u32).collect() };
        self.metti_effetto(Effetto::nuovo(m, u, su, fine));
    }
    pub(crate) fn arma_di_magia(&mut self, c: usize) {
        let piu = self.ca_magica(c);
        let v = &mut self.unita[c];
        v.cond.armata = true;
        v.ca = 13 + v.scheda.modif(DES) + v.scheda.stirpe.ca + piu;
    }
    /// Ciò che dura almeno dieci minuti: incantesimo, chi l'ha lanciato, su chi.
    pub fn restano(&self) -> Vec<(&'static Magia, String, Vec<String>)> {
        let id = |i: &u32| self.unita[*i as usize].id.to_string();
        let vivi = |u: &Unita| u.eroe() && !u.morto();
        let mut l: Vec<_> = self
            .effetti
            .iter()
            .filter(|e| Self::riprende(e.m) && vivi(&self.unita[e.di as usize]))
            .map(|e| (e.m, id(&e.di), if e.m.genere == Genere::Fiuto { vec![] } else { e.su.iter().filter(|i| vivi(&self.unita[**i as usize])).map(id).collect() }))
            .collect();
        if let Some(m) = magia("armatura_magica") {
            l.extend(self.unita.iter().filter(|u| vivi(u) && u.cond.armata).map(|u| (m, u.id.to_string(), vec![u.id.to_string()])));
        }
        l
    }

    /* ---------- dadi ---------- */
    /// Benedizione e Anatema: 1d4 in più o in meno a tiri per colpire e tiri salvezza (SRD pp. 136 e 130).
    pub(crate) fn dadini(&mut self, u: usize) -> (i32, Vec<String>) {
        let (mut n, mut detto) = (0, vec![]);
        if self.effetti.is_empty() {
            return (n, detto);
        }
        for (id, segno) in [("benedizione", 1), ("anatema", -1)] {
            if self.ha_effetto(u, id) {
                let d = self.rng.dado(4);
                n += d * segno;
                detto.push(format!("{} {}{d}", if segno > 0 { "Benedizione" } else { "Anatema" }, if segno > 0 { '+' } else { '−' }));
            }
        }
        (n, detto)
    }
    /// Tutti i valori che può dare `dadini`, con la stessa probabilità.
    pub(crate) fn dadini_possibili(&self, u: usize) -> Vec<i32> {
        let (b, a) = (self.ha_effetto(u, "benedizione"), self.ha_effetto(u, "anatema"));
        // l'ispirazione si tira solo quando serve, ma la probabilità è la stessa
        let dado = self.unita[u].cond.ispirato.filter(|_| !self.spento(u, "ispirazione"));
        let l = match (b, a) {
            (false, false) => vec![0],
            (true, false) => (1..=4).collect(),
            (false, true) => (-4..=-1).collect(),
            _ => (1..=4).flat_map(|x| (1..=4).map(move |y| x - y)).collect(),
        };
        dado.map_or_else(|| l.clone(), |d| l.iter().flat_map(|x| (1..=d.r).map(move |y| x + y)).collect())
    }
    /// Il d4 di Guida o Resistenza: si tira solo se può bastare, poi l'incantesimo finisce (SRD pp. 166 e 196).
    pub(crate) fn dadino(&mut self, u: usize, id: &str, manca: i32) -> i32 {
        if !(1..=4).contains(&manca) {
            return 0;
        }
        let Some(i) = self.effetto_su(u, id) else { return 0 };
        self.togli_da(i, u);
        self.rng.dado(4)
    }
    /// Il tiro salvezza di `v` contro un incantesimo lanciato da `u`.
    pub(crate) fn salvezza(&self, v: usize, m: &Magia, u: Option<usize>, cd: i32, su: i32) -> Salvezza {
        let ts = m.ts.unwrap_or(COS);
        let chi = &self.unita[v];
        let inerme = matches!(ts, FOR | DES) && self.cede(v);
        let favore = su > 0 || self.avvantaggiato(v, ts) || (chi.scheda.astuzia && ts >= INT) || (chi.scheda.nano && &*m.tipo == "veleno") || (ts == DES && chi.cond.schiva && !self.fermato(v) && u.is_some_and(|u| self.vede(v, self.unita[u].pos)));
        let contro = ts == DES && self.trattenuto(v);
        Salvezza { ts, cd, v: favore as i32 - contro as i32, piu: 0, inerme }
    }
    /// Tira e scrive l'evento. Restituisce l'esito e come raccontarlo.
    pub(crate) fn salva(&mut self, v: usize, s: Salvezza) -> (bool, String) {
        let stremo = (self.unita[v].ris("sfinito") >= 3) as i32;
        let mut r = self.d20_di(v, (s.v - stremo).max(-1));
        let (d, mut detto) = self.dadini(v);
        let mut t = r.n + self.unita[v].scheda.bonus_ts(s.ts) + s.piu + d;
        while !s.inerme && t < s.cd {
            let q = self.dadino(v, "resistenza", s.cd - t);
            if q > 0 {
                t += q;
                detto.push(format!("Resistenza +{q}"));
            }
            let q = self.ispirazione(v, s.cd - t);
            if q > 0 {
                t += q;
                detto.push(format!("Ispirazione +{q}"));
            }
            let prima = r.n;
            if !self.eroica(v, &mut r, s.cd - t + prima) {
                break;
            }
            t += r.n - prima;
        }
        let ok = !s.inerme && t >= s.cd;
        let id = self.unita[v].id.clone();
        self.ev.push(Evento::D20 { id, n: r.n, v: None, bonus: None, tot: Some(t), contro: Some(s.cd), ok: Some(ok), nome: format!("TS {}", NOMI_CAR[s.ts]).into() });
        let detto = if detto.is_empty() { String::new() } else { format!(" ({})", detto.join(", ")) };
        (ok, if s.inerme { "fallito, è inerme".into() } else { format!("{t} contro {}{detto}", s.cd) })
    }
    /// Santuario: chi attacca la creatura protetta tira su Saggezza (SRD p. 200). Vero se l'attacco va a vuoto.
    pub(crate) fn trattiene(&mut self, a: usize, c: usize) -> bool {
        let Some(i) = self.effetto_su(c, "santuario") else { return false };
        let (cd, v) = (self.effetti[i].cd, if self.unita[a].scheda.astuzia { 1 } else { 0 });
        let (ok, come) = self.salva(a, Salvezza { ts: SAG, cd, v, piu: 0, inerme: false });
        self.scrivi(format!("{} vuole colpire {}, protetto dal Santuario: {come}. {}", self.unita[a].nome, self.unita[c].nome, if ok { "Ci riesce lo stesso." } else { "Non ne ha il coraggio." }));
        !ok
    }
    /// Chi è protetto e fa del male perde il Santuario.
    pub(crate) fn rompe_santuario(&mut self, u: usize) {
        self.si_mostra(u);
        if let Some(i) = self.effetto_su(u, "santuario") {
            self.togli_da(i, u);
            self.scrivi(format!("{} attacca: il Santuario finisce.", self.unita[u].nome));
        }
    }

    /* ---------- reazioni ---------- */
    /// Slot da spendere per una reazione che parte da sola, se si può.
    fn reazione(&self, u: usize, id: &str) -> Option<(&'static Magia, i32)> {
        let v = &self.unita[u];
        if v.reaz.unwrap_or(0) < 1 || !v.scheda.conosce(id) || v.pf <= 0 || self.fase != Fase::Battaglia || self.incapacitato(u) || v.spente.iter().any(|s| &**s == id) {
            return None;
        }
        let m = magia(id)?;
        Some((m, v.slot_per(m.liv)?))
    }
    fn reagisce(&mut self, u: usize, m: &'static Magia, slot: i32, q: P) {
        self.unita[u].reaz = Some(0);
        self.spendi_slot(u, slot);
        self.ev.push(Evento::Magia { id: self.unita[u].id.clone(), magia: m.id.clone(), x: q.x, y: q.y, area: None, a: None, bersagli: None });
    }
    /// Scudo: +5 anche contro il colpo che l'ha fatto scattare (SRD p. 204). Parte solo se basta.
    pub(crate) fn alza_scudo(&mut self, u: usize, serve: i32) -> bool {
        if !(1..=5).contains(&serve) {
            return false;
        }
        let Some((m, slot)) = self.reazione(u, "scudo") else { return false };
        self.reagisce(u, m, slot, self.unita[u].pos);
        self.metti_effetto(Effetto::nuovo(m, u, vec![u as u32], Some(self.round + 1)));
        self.scrivi(format!("{} alza lo Scudo: Classe Armatura {}.", self.unita[u].nome, self.unita[u].ca));
        true
    }
    /// Intimorire infernale contro chi l'ha appena ferito (SRD p. 172).
    pub(crate) fn rimprovera(&mut self, u: usize, da: usize) {
        if !self.unita[da].vivo() || !self.nemico_di(u, da) {
            return;
        }
        let Some((m, slot)) = self.reazione(u, "intimorire_infernale") else { return };
        let q = self.unita[da].pos;
        if self.impedimento_magia(u, m, q).is_some() {
            return;
        }
        self.reagisce(u, m, slot, q);
        let mut f = m.dado;
        f.n += slot - m.liv;
        self.investe(u, m, q, vec![da], f);
    }

    /* ---------- fiuto ---------- */
    /// Individuazione del bene e del male: dice dove stanno, anche dietro una porta (SRD p. 170). Ognuno una volta sola.
    pub(crate) fn percepisce(&mut self) {
        for i in 0..self.effetti.len() {
            if &*self.effetti[i].m.id != "individuazione_bene_male" {
                continue;
            }
            let u = self.effetti[i].di as usize;
            let da = self.unita[u].pos;
            for c in 0..self.unita.len() {
                let v = &self.unita[c];
                let d = dist(da, v.pos);
                if c == u || !v.vivo() || !v.scheda.ultraterreno() || d > 6 || self.effetti[i].su.contains(&(c as u32)) || self.pietra_fra(da, v.pos) {
                    continue;
                }
                let che = if v.scheda.non_morto { "un non morto" } else { "una creatura che non è di questo mondo" };
                let dove = match ((v.pos.x - da.x).signum(), (v.pos.y - da.y).signum()) {
                    (0, -1) => "a nord",
                    (0, 1) => "a sud",
                    (1, 0) => "a est",
                    (-1, 0) => "a ovest",
                    (1, -1) => "a nord-est",
                    (-1, -1) => "a nord-ovest",
                    (1, 1) => "a sud-est",
                    _ => "a sud-ovest",
                };
                self.effetti[i].su.push(c as u32);
                self.scrivi(format!("{} sente {che} {dove}, a {}.", self.unita[u].nome, metri(d)));
            }
        }
    }
    fn pietra_fra(&self, a: P, c: P) -> bool {
        let n = dist(a, c) * 2;
        (1..n).any(|i| {
            let q = |a: i32, c: i32| (a as f64 + 0.5 + ((c - a) * i) as f64 / n as f64).floor() as i32;
            matches!(self.forma.cella(p(q(a.x, c.x), q(a.y, c.y))), '#' | 'O')
        })
    }
}
