//! Colpire, ferire, curare, coperture e aree.
use crate::dadi::Dadi;
use crate::stirpe::Ritiro;
use crate::griglia::{dist, p, P};
use crate::schede::{Arma, Chi, Magia, Sagoma, Scheda, Testo, COS, FOR};
use crate::stato::*;

/// Vantaggio (1), svantaggio (-1) o niente (0), con i motivi a favore e contro.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vantaggio {
    pub v: i32,
    pub s: Vec<&'static str>,
    pub d: Vec<&'static str>,
}
pub(crate) struct Colpo<'a> {
    pub nome: Testo,
    pub bonus: i32,
    pub dado: Dadi,
    pub mod_danno: i32,
    pub tipo: Testo,
    /// None per gli attacchi delle creature, che nell'evento non portano il campo.
    pub lontano: Option<bool>,
    pub oltre: bool,
    pub arma: Option<&'a Arma>,
    pub magia: Option<&'static Magia>,
    pub reazione: bool,
    /// Come si racconta, se non è un attacco normale.
    pub nota: &'static str,
    pub piu: Option<(Dadi, Testo)>,
}

/// Un'arma corrosa cinque volte è distrutta; l'armatura perde al massimo i 6 punti che dà sopra il 10 (SRD p. 377).
pub(crate) const DISTRUTTA: i32 = 5;
const CONSUMATA: i32 = 6;

/// Probabilità di colpire in centesimi.
pub fn probabilita(bonus: i32, ca: i32, v: i32) -> i32 {
    probabilita_media(bonus, ca, v, &[0], Ritiro::Mai)
}
/// Come sopra, con un dado in più o in meno: `dadini` sono i suoi valori possibili.
pub(crate) fn probabilita_media(bonus: i32, ca: i32, v: i32, dadini: &[i32], ritiro: Ritiro) -> i32 {
    let q: f64 = dadini.iter().map(|d| probabilita_di(bonus + d, ca, v, ritiro)).sum::<f64>() / dadini.len() as f64;
    (100.0 * q + 0.5).floor() as i32
}
fn probabilita_di(bonus: i32, ca: i32, v: i32, ritiro: Ritiro) -> f64 {
    let q = ((21 + bonus - ca) as f64 / 20.0).clamp(0.05, 0.95);
    let p = if v > 0 { 1.0 - (1.0 - q) * (1.0 - q) } else if v < 0 { q * q } else { q };
    p + ritiro.in_piu(q, v)
}
fn virgole(n: i32, cosa: &str) -> String {
    format!(", {n} di {cosa}")
}

fn scheda_campione(s: &Scheda) -> bool {
    &*s.doti.sottoclasse == "campione"
}

impl Battaglia {
    /// Quanto la copertura aggiunge alla Classe Armatura di chi sta in `c`: 0, 2 o 5.
    pub fn copertura(&self, a: P, c: P) -> i32 {
        match self.forma.angoli_coperti(a, c) {
            3.. => return 5,
            1.. => return 2,
            _ => {}
        }
        let k = dist(a, c) * 4;
        for i in 1..k {
            let q = |a: i32, c: i32| (a as f64 + 0.5 + ((c - a) * i) as f64 / k as f64).floor() as i32;
            let q = p(q(a.x, c.x), q(a.y, c.y));
            if q == a || q == c {
                continue;
            }
            if self.chi_e(q).is_some_and(|o| self.unita[o].pf > 0) || matches!(self.forma.cella(q), 'F' | 'B' | 'T') {
                return 2;
            }
        }
        0
    }
    pub fn vantaggio(&self, a: usize, c: usize, lontano: bool, oltre: bool) -> Vantaggio {
        self.vantaggio_con(a, c, lontano, oltre, None)
    }
    pub(crate) fn vantaggio_con(&self, a: usize, c: usize, lontano: bool, oltre: bool, magia: Option<&Magia>) -> Vantaggio {
        let (mut s, mut d) = (vec![], vec![]);
        let (ua, uc) = (&self.unita[a], &self.unita[c]);
        if self.inerme(c) {
            s.push("bersaglio inerme");
        }
        if self.trattenuto(c) {
            s.push("bersaglio trattenuto");
        }
        if uc.cond.segnato.is_some() {
            s.push("bersaglio segnato");
        }
        if uc.cond.debito.is_some() {
            s.push("in debito");
        }
        if uc.cond.stordito.is_some() {
            s.push("bersaglio stordito");
        }
        if self.paralizzato(c) {
            s.push("bersaglio paralizzato");
        }
        if ua.cond.stona {
            d.push("una voce lo distrae");
        }
        if ua.ris("sfinito") >= 3 {
            d.push("allo stremo");
        }
        if self.aiutato(a, c) {
            s.push("un compagno lo distrae");
        }
        if ua.cond.nascosto {
            s.push("nascosto");
        }
        if self.sbucato(a) {
            s.push("passo sotto");
        }
        if ua.scheda.branco && self.compagno_accanto(a, uc.pos) {
            s.push("branco");
        }
        if self.trattenuto(a) {
            d.push("trattenuto");
        }
        // serve vedere chi attacca, e con velocità 0 il beneficio si perde (SRD p. 106)
        if uc.cond.schiva && !self.fermato(c) && !self.incapacitato(c) && self.vede(c, ua.pos) {
            d.push("il bersaglio schiva");
        }
        if oltre {
            d.push("oltre la gittata");
        }
        // solo se quel nemico lo vede (SRD p. 108)
        if lontano && self.vicini_vivi(ua.pos).into_iter().any(|n| self.nemico_di(a, n) && !self.incapacitato(n) && self.vede(n, ua.pos)) {
            d.push("nemico troppo vicino");
        }
        if !self.vede(c, ua.pos) {
            s.push("non ti vede");
        }
        if !self.vede(a, uc.pos) {
            d.push("non lo vedi");
        }
        if uc.scheda.metallo && magia.is_some_and(|m| &*m.id == "stretta_folgorante") {
            s.push("armatura di metallo"); // SRD p. 211
        }
        self.irruenza(a, c, lontano, magia.is_some(), &mut s);
        self.vantaggio_magie(a, c, &mut s, &mut d);
        let v = if s.is_empty() == d.is_empty() { 0 } else if d.is_empty() { 1 } else { -1 };
        Vantaggio { v, s, d }
    }
    fn vantaggio_magie(&self, a: usize, c: usize, s: &mut Vec<&'static str>, d: &mut Vec<&'static str>) {
        let (ua, uc) = (&self.unita[a], &self.unita[c]);
        if ua.cond.prono {
            d.push("a terra");
        }
        // chi dorme o è a 0 punti ferita è anche prono: da lontano lo svantaggio annulla il vantaggio (SRD p. 407)
        if uc.cond.prono || self.inerme(c) {
            if dist(ua.pos, uc.pos) > 1 { d.push("bersaglio a terra") } else if !self.inerme(c) { s.push("bersaglio a terra") }
        }
        if self.effetti.is_empty() {
            return;
        }
        if self.ha_effetto(c, "luminescenza") && self.vede(a, uc.pos) {
            s.push("il bersaglio brilla");
        }
        if self.ha_effetto(a, "invisibilita") {
            s.push("invisibile");
        }
        if self.ha_effetto(c, "invisibilita") {
            d.push("bersaglio invisibile");
        }
        if self.ha_effetto(c, "sfocatura") && ua.scheda.cieca < 1 {
            d.push("bersaglio sfocato");
        }
        if self.studiato(a, c).is_some() {
            s.push("colpo accurato");
        }
        if self.ha_effetto(a, "beffa_crudele") {
            d.push("beffa crudele");
        }
        if ua.scheda.ultraterreno() && self.ha_effetto(c, "protezione_bene_male") {
            d.push("bersaglio protetto");
        }
        if ua.scheda.non_morto && self.effetti.iter().any(|e| &*e.m.id == "tocco_gelido" && e.al_termine && e.di == c as u32 && e.su.contains(&(a as u32))) {
            d.push("tocco gelido");
        }
    }
    /// Il colpo accurato di `a` contro `c`, se è il momento: il turno dopo averlo lanciato (SRD p. 142).
    fn studiato(&self, a: usize, c: usize) -> Option<usize> {
        let adesso = self.attivo() == Some(a);
        self.effetti.iter().position(|e| &*e.m.id == "colpo_accurato" && adesso && e.di == a as u32 && e.su.contains(&(c as u32)) && e.fine.is_some_and(|f| f <= self.round))
    }
    /// Privo di sensi: addormentato o a 0 punti ferita.
    pub(crate) fn inerme(&self, c: usize) -> bool {
        self.unita[c].cond.dorme() || self.unita[c].pf <= 0
    }
    /// Chi muore non occupa più la sua casella.
    pub(crate) fn muore(&mut self, c: usize) {
        self.libera_casella(c);
        self.unita[c].morto = Some(true);
        self.scrivi(format!("{} non respira più.", self.unita[c].nome));
    }
    pub(crate) fn ferisci(&mut self, c: usize, n: i32, tipo: &str, critico: bool) {
        self.ferisci_in(c, &[(n, tipo)], critico);
    }
    /// Un colpo solo con danni di più tipi: resistenze e immunità valgono per ciascuno (SRD p. 111).
    fn ferisci_in(&mut self, c: usize, parti: &[(i32, &str)], critico: bool) {
        let n = self.toglie(c, parti, critico);
        self.dopo_ferita(c, n);
    }
    /// Schivata prodigiosa: dimezza i danni di un attacco di chi il ladro vede (SRD p. 28).
    fn schiva_colpo(&mut self, a: usize, c: usize) -> bool {
        let u = &self.unita[c];
        if !u.scheda.schivata || u.reaz.unwrap_or(0) < 1 || u.pf <= 0 || self.incapacitato(c) || !self.vede(c, self.unita[a].pos) {
            return false;
        }
        self.unita[c].reaz = Some(0);
        self.scrivi(format!("{} schiva all’ultimo: danni dimezzati.", self.unita[c].nome));
        true
    }
    /// Restituisce i danni subiti da chi era in piedi, compresi quelli assorbiti dai punti temporanei.
    fn toglie(&mut self, c: usize, parti: &[(i32, &str)], critico: bool) -> i32 {
        let scheda = self.unita[c].scheda.clone();
        let (id, nome) = (self.unita[c].id.clone(), self.unita[c].nome.clone());
        let ha = |l: &[Testo], tipo: &str| l.iter().any(|t| &**t == tipo);
        if parti.iter().all(|(_, t)| ha(&scheda.immune, t)) {
            self.scrivi(format!("{nome} è immune: niente danni."));
            return 0;
        }
        let quanto = |(n, t): &(i32, &str)| {
            let doppio = 1 + ha(&scheda.vulnerabile, t) as i32;
            if ha(&scheda.immune, t) { 0 } else if ha(&scheda.resiste, t) || self.incassa(c, t) { n.div_euclid(2) * doppio } else { n * doppio }
        };
        let mut n: i32 = parti.iter().map(quanto).sum();
        let radioso = parti.iter().any(|p| p.1 == "radioso" && quanto(p) > 0);
        if self.unita[c].lato == Lato::C {
            self.colpisce_civile(c, n);
            return 0;
        }
        let eroe = self.unita[c].eroe();
        if self.unita[c].pf <= 0 {
            if !eroe {
                return 0;
            }
            self.ev.push(Evento::Danno { id, n });
            if self.unita[c].morto() || n <= 0 {
                return 0;
            }
            if n >= scheda.pf_max {
                self.muore(c);
                return 0;
            }
            let mut m = self.unita[c].morte.valore().unwrap_or_default();
            m.no += if critico { 2 } else { 1 };
            self.unita[c].stabile = Some(false);
            self.unita[c].morte = Forse::C(m);
            self.conta_morte(c);
            return 0;
        }
        if self.unita[c].lato == Lato::N && !self.unita[c].sveglio() {
            self.sveglia(c);
        }
        if n <= 0 {
            self.ev.push(Evento::Danno { id, n: 0 });
            return 0;
        }
        self.tiene_viva(c);
        let tutti = n;
        if let Some(t) = self.unita[c].temp {
            let para = t.min(n);
            n -= para;
            self.unita[c].temp = Some(t - para).filter(|t| *t > 0);
            self.scrivi(format!("{nome}: i punti ferita temporanei assorbono {para} danni."));
        }
        let visti = n;
        n = self.sulla_bestia(c, n);
        let pf = self.unita[c].pf - n;
        self.unita[c].pf = pf;
        self.unita[c].cond.dorme = None;
        self.ev.push(Evento::Danno { id: id.clone(), n: visti });
        if pf > 0 {
            return tutti;
        }
        if scheda.tenacia && !radioso && !critico {
            let t = self.rng.d20(0).n + scheda.bonus_ts(COS);
            if t >= 5 + n {
                self.unita[c].pf = 1;
                self.scrivi(format!("{nome} dovrebbe cadere e non cade: Tenacia dei non morti."));
                return tutti;
            }
        }
        if self.non_cade(c, pf) {
            return tutti;
        }
        self.unita[c].pf = 0;
        self.spegne_ira(c);
        if eroe {
            self.butta_a_terra(c); // privo di sensi, quindi prono: chi si riprende deve rialzarsi (SRD p. 407)
            if -pf >= scheda.pf_max {
                self.muore(c);
            } else {
                self.unita[c].morte = Forse::C(Morte::default());
                self.unita[c].stabile = Some(false);
                self.scrivi(format!("{nome} cade a terra."));
            }
        } else {
            self.libera_casella(c);
            self.ev.push(Evento::Cade { id });
            self.scrivi(format!("{nome} è a terra e non si rialza."));
        }
        tutti
    }
    /// Chi viene colpito mentre non si era accorto di niente entra nello scontro, con il suo gruppo.
    pub(crate) fn sveglia(&mut self, c: usize) {
        let gruppo = self.unita[c].gruppo.clone().filter(|g| !g.is_empty());
        let mut nuovi = vec![];
        for (i, v) in self.unita.iter_mut().enumerate() {
            if v.lato == Lato::N && v.vivo() && !v.sveglio() && (i == c || (gruppo.is_some() && v.gruppo == gruppo)) {
                v.sveglio = Some(true);
                nuovi.push(i);
            }
        }
        if self.fase == Fase::Battaglia && !nuovi.is_empty() {
            self.in_ordine(&nuovi);
        }
    }
    /// Morto davvero: nessuna cura lo riporta in piedi.
    pub(crate) fn oltre_ogni_cura(&self, c: usize) -> bool {
        let u = &self.unita[c];
        u.morto() || (u.pf <= 0 && !u.eroe())
    }
    pub(crate) fn cura(&mut self, c: usize, n: i32) {
        if self.oltre_ogni_cura(c) {
            return;
        }
        if self.senza_cure(c) {
            self.scrivi(format!("{} non può essere curato: il tocco gelido lo impedisce.", self.unita[c].nome));
            return;
        }
        let u = &mut self.unita[c];
        let prima = u.pf;
        u.pf = u.scheda.pf_max.min(u.pf + n);
        u.morte = Forse::Nullo;
        u.stabile = Some(false);
        let (id, n) = (u.id.clone(), u.pf - prima);
        self.ev.push(Evento::Cura { id, n });
    }
    pub(crate) fn colpo_di<'a>(&self, u: usize, arma: Option<&'a Arma>, c: usize) -> Option<Colpo<'a>> {
        let incantato = arma.is_some_and(|w| w.legno) && self.ha_effetto(u, "randello_incantato");
        let furore = arma.map_or(0, |w| self.furore(u, w));
        let (bonus, tiene) = (self.bonus_arma(u, arma), self.tenuti(u).next().is_some());
        let u = &self.unita[u];
        if let Some(t) = u.scheda.tira_con(arma) {
            let oltre = t.arma.gittata.is_some_and(|g| dist(u.pos, self.unita[c].pos) > g[0]);
            return Some(Colpo { nome: t.arma.nome_minuscolo.clone(), bonus: t.col, dado: t.dado, mod_danno: 0, tipo: t.tipo.clone(), lontano: Some(true), oltre, arma: None, magia: None, reazione: false, nota: "", piu: None });
        }
        if let Some(a) = &u.scheda.attacco {
            let piu = a.piu.map(|d| (d, a.tipo_piu.clone()));
            return Some(Colpo { nome: a.nome.clone(), bonus: a.col, dado: a.dado, mod_danno: 0, tipo: a.tipo.clone(), lontano: None, oltre: false, arma: None, magia: None, reazione: false, nota: "", piu });
        }
        let w = arma?;
        Some(Colpo {
            nome: w.nome_minuscolo.clone(),
            bonus,
            dado: if incantato { Dadi::nuovi(1, 8, 0) } else { w.una_mano.filter(|_| tiene).unwrap_or(w.dado) },
            mod_danno: u.scheda.modif(self.car_arma(incantato, &u.scheda, w)) - u.ruggine(w) + furore + w.magica,
            tipo: w.tipo.clone(),
            lontano: Some(w.gittata.is_some()),
            oltre: w.gittata.is_some_and(|g| dist(u.pos, self.unita[c].pos) > g[0]),
            arma,
            magia: None,
            reazione: false,
            nota: "",
            piu: None,
        })
    }
    /// Il randello incantato colpisce con la caratteristica da incantatore, se conviene (SRD p. 195).
    pub(crate) fn car_arma(&self, incantato: bool, s: &Scheda, w: &Arma) -> usize {
        if incantato && s.modif(s.inc_car) > s.modif(w.car) { s.inc_car } else { w.car }
    }
    pub(crate) fn bonus_arma(&self, u: usize, arma: Option<&Arma>) -> i32 {
        let s = &self.unita[u].scheda;
        match arma {
            Some(w) if s.attacco.is_none() && w.legno && self.ha_effetto(u, "randello_incantato") => s.modif(self.car_arma(true, s, w)) + s.competenza(),
            _ => s.bonus_attacco(arma) + self.sacra(u, arma),
        }
    }
    pub(crate) fn attacca(&mut self, a: usize, mut c: usize, colpo: Colpo) {
        if !self.effetti.is_empty() {
            self.rompe_santuario(a);
            if self.unita[c].pf > 0 && self.trattiene(a, c) {
                // chi non ha il coraggio può cercarsi un altro bersaglio a portata
                let altro = (0..self.unita.len())
                    .filter(|i| *i != c && !colpo.reazione && self.unita[a].scheda.tipo.is_some() && self.nemico_di(a, *i) && !self.ha_effetto(*i, "santuario") && !self.affascinato_da(a, *i))
                    .find(|i| dist(self.unita[a].pos, self.unita[*i].pos) <= 1);
                let Some(i) = altro else { return };
                c = i;
            }
        }
        self.tiene_viva(a);
        let lontano = colpo.lontano == Some(true);
        let v = self.vantaggio_con(a, c, lontano, colpo.oltre, colpo.magia);
        let (pa, pc) = (self.unita[a].pos, self.unita[c].pos);
        let cop = if lontano { self.copertura(pa, pc) } else { 0 };
        let mut r = self.d20_di(a, v.v);
        if let Some(z) = &mut self.unita[a].az {
            z.sotto = false;
        }
        let (mut piu, mut detto) = self.dadini(a);
        let mut ca = self.unita[c].ca;
        loop {
            if (2..20).contains(&r.n) {
                let q = self.ispirazione(a, ca + cop - (r.n + colpo.bonus + piu));
                if q > 0 {
                    piu += q;
                    detto.push(format!("Ispirazione +{q}"));
                }
            }
            if !self.eroica(a, &mut r, (ca + cop - colpo.bonus - piu).clamp(2, 20)) {
                break;
            }
        }
        let mut tot = r.n + colpo.bonus + piu;
        self.unita[a].cond.stona = false;
        if !self.effetti.is_empty() {
            // valgono per un attacco solo
            if let Some(i) = self.studiato(a, c) {
                self.togli_effetto(i);
            }
            if let Some(i) = self.effetto_su(a, "beffa_crudele") {
                self.togli_effetto(i);
            }
        }
        let inerme = (self.inerme(c) || self.paralizzato(c)) && dist(pa, pc) <= 1;
        let mut ok = r.n != 1 && (r.n == 20 || tot >= ca + cop);
        let (ida, idc) = (self.unita[a].id.clone(), self.unita[c].id.clone());
        self.ev.push(Evento::Attacco { da: ida.clone(), a: idc, lontano: colpo.lontano, tipo: colpo.tipo.clone() });
        if ok && r.n != 20 && self.alza_scudo(c, tot - (ca + cop) + 1) {
            ok = false;
            ca = self.unita[c].ca;
        }
        if ok && r.n != 20 {
            let via = self.parole_taglienti(a, tot - (ca + cop) + 1);
            (tot, piu) = (tot - via, piu - via);
            ok = tot >= ca + cop;
        }
        let crit = r.n == 20 || (inerme && r.n != 1 && tot >= ca) || (ok && r.n == 19 && colpo.arma.is_some() && scheda_campione(&self.unita[a].scheda));
        self.ev.push(Evento::D20 { id: ida, n: r.n, v: Some(r.v), bonus: Some(colpo.bonus + piu), tot: Some(tot), contro: Some(ca + cop), ok: Some(ok), nome: colpo.nome.clone() });
        let perche: Vec<&str> = v.s.iter().chain(&v.d).copied().chain(detto.iter().map(|t| &**t)).collect();
        let perche = if perche.is_empty() { String::new() } else { format!(" ({})", perche.join(", ")) };
        self.unita[a].cond.nascosto = false;
        self.unita[c].cond.segnato = None;
        if self.aiutato(a, c) {
            self.unita[c].cond.distratto = None;
        }
        let testa = format!(
            "{}{}, {} su {}: {tot} contro {}.",
            self.unita[a].nome,
            colpo.nota,
            colpo.nome,
            self.unita[c].nome,
            ca + cop
        );
        if !ok {
            self.salda(c, false);
            return self.scrivi(format!("{testa} Mancato{perche}."));
        }
        // con una penalità si può arrivare a 0 danni, mai sotto (SRD p. 110)
        let mut n = (self.tira_danni(a, colpo.magia, colpo.dado, crit) + colpo.mod_danno).max(0);
        let mut agg = String::new();
        let scheda = self.unita[a].scheda.clone();
        if crit && !lontano && colpo.arma.is_some() && scheda.stirpe.selvaggio {
            let x = self.rng.dado(colpo.dado.facce);
            n += x;
            agg += &virgole(x, "attacchi selvaggi");
        }
        let mut radiosi = 0; // sono radiosi solo i danni in più (SRD pp. 40 e 159)
        if scheda.furtivo > 0
            && colpo.arma.is_some_and(|w| w.agile)
            && self.unita[a].az.as_ref().and_then(|z| z.furtivo) != Some(false)
            && (v.v > 0 || (v.v == 0 && self.compagno_accanto(a, pc)))
        {
            let x = self.rng.tira(Dadi::nuovi(scheda.furtivo, 6, 0), crit);
            n += x;
            if let Some(z) = &mut self.unita[a].az {
                z.furtivo = Some(false);
            }
            agg += &virgole(x, "attacco furtivo");
        }
        if self.unita[a].ris("furia") != 0 && self.unita[c].scheda.grande && self.unita[c].lato != self.unita[a].lato {
            self.unita[a].metti_ris("furia", 0);
            n += scheda.liv;
            agg += &virgole(scheda.liv, "furia dei piccoli");
        }
        if scheda.punizione && !lontano && self.unita[a].punisci == Some(true) {
            if let Some(s) = (1..=2).find(|s| self.unita[a].slot(*s) != 0) {
                self.spendi_slot(a, s);
                let x = self.rng.tira(Dadi::nuovi(s + 1 + self.unita[c].scheda.non_morto as i32, 8, 0), crit);
                radiosi += x;
                agg += &virgole(x, "punizione divina");
            }
        }
        if !self.effetti.is_empty() && colpo.arma.is_some() {
            if self.ha_effetto(a, "favore_divino") {
                let x = self.rng.tira(Dadi::nuovi(1, 4, 0), crit);
                radiosi += x;
                agg += &virgole(x, "favore divino");
            }
            if self.effetti.iter().any(|e| &*e.m.id == "marchio_cacciatore" && e.di == a as u32 && e.su.contains(&(c as u32))) {
                let x = self.rng.tira(Dadi::nuovi(1, 6, 0), crit);
                n += x;
                agg += &virgole(x, "marchio");
            }
        }
        if let Some((x, perche)) = colpo.arma.and_then(|_| self.caccia(a, c, crit)) {
            n += x;
            agg += &virgole(x, perche);
        }
        self.scrivi(format!("{testa} {}{} danni{agg}{perche}.", if crit { "Colpo critico! " } else { "" }, n + radiosi));
        self.salda(c, true);
        let meta = self.schiva_colpo(a, c);
        let mut resto = 0;
        if meta {
            (n, radiosi, resto) = (n / 2, (radiosi + n % 2) / 2, (n + radiosi) % 2);
        }
        let mut meno = self.risuona(c);
        if lontano && colpo.magia.is_none() && meno < 1 {
            meno = self.devia(c);
        }
        if self.unita[c].eroe() && self.unita[c].vivo() {
            // contro il colpo che lo butterebbe giù
            meno += self.parole_taglienti(a, n + radiosi - meno - self.vita(c) + 1);
        }
        for x in [&mut n, &mut radiosi] {
            let via = meno.min(*x);
            (*x, meno) = (*x - via, meno - via);
        }
        let mut parti = vec![(n, &*colpo.tipo)];
        if radiosi > 0 {
            parti.push((radiosi, "radioso"));
        }
        self.ferisci_in(c, &parti, crit);
        if let Some((d, tipo)) = &colpo.piu {
            if self.unita[c].lato != Lato::C && self.unita[c].pf > 0 {
                let x = self.rng.tira(*d, crit);
                self.scrivi(format!("L’{tipo} brucia: altri {x} danni."));
                self.ferisci(c, (if meta { (x + resto) / 2 } else { x } - meno).max(0), tipo, crit);
            }
        }
        self.corrode(a, c, colpo.arma);
        if let Some(cd) = scheda.attacco.as_ref().and_then(|w| w.atterra) {
            self.strattona(c, cd);
        }
        self.abbatte(a, c);
        if let Some(m) = colpo.magia.filter(|_| self.unita[c].pf > 0) {
            self.respinge(a, c, m);
            if m.rallenta {
                self.unita[c].cond.lento = Some(a as u32);
            }
            if m.segna {
                self.unita[c].cond.segnato = Some(Segnato { di: a as u32, r: self.round });
            }
            match &*m.id {
                "stretta_folgorante" => self.unita[c].reaz = Some(0),
                "tocco_gelido" => {
                    let e = Effetto::nuovo(m, a, vec![c as u32], Some(self.round + 1));
                    if self.unita[c].scheda.non_morto {
                        self.metti_effetto(Effetto { al_termine: true, ..e.clone() });
                    }
                    self.metti_effetto(e);
                }
                _ => {}
            }
        }
        if self.unita[c].pf > 0 && self.unita[c].lato != Lato::C {
            self.rimprovera(c, a);
            self.apre_conto(c, a);
        }
        self.trascina_via(a, c, &colpo);
        self.addenta(a, c);
        self.stordisce(a, c, &colpo);
    }
    /// Il morso del lupo: chi non supera un tiro salvezza su Forza cade a terra (SRD p. 426).
    fn strattona(&mut self, c: usize, cd: i32) {
        let v = &self.unita[c];
        if v.lato == Lato::C || v.pf <= 0 || v.cond.prono || v.scheda.immune_a("prono") {
            return;
        }
        let (ok, come) = self.salva(c, crate::effetti::Salvezza { ts: FOR, cd, v: self.avvantaggiato(c, FOR) as i32, piu: 0, inerme: self.cede(c) });
        self.scrivi(format!("{}, tiro salvezza su Forza: {come}. {}", self.unita[c].nome, if ok { "Resta in piedi." } else { "Cade a terra." }));
        if !ok {
            self.butta_a_terra(c);
        }
    }
    /// La melma grigia consuma il metallo: l'arma che la colpisce e l'armatura di chi è colpito perdono 1 ogni volta (SRD p. 377).
    fn corrode(&mut self, a: usize, c: usize, arma: Option<&Arma>) {
        if self.unita[c].scheda.corrode {
            if let Some(w) = arma.filter(|w| w.metallo && self.unita[a].ruggine(w) < DISTRUTTA && !crate::classi::incorruttibile(&self.unita[a].scheda, w)) {
                let n = self.unita[a].ruggine(w) + 1;
                self.unita[a].metti_ris(&w.chiave_ruggine(), n);
                let male = if n < DISTRUTTA { format!("−{n} ai danni") } else { "è da buttare".into() };
                self.scrivi(format!("La melma corrode l’arma di {}: {male}.", self.unita[a].nome));
            }
        }
        let v = &self.unita[c];
        if self.unita[a].scheda.corrode && v.scheda.metallo && v.pf > 0 && v.ris(RUGGINE) < CONSUMATA {
            let n = v.ris(RUGGINE) + 1;
            self.unita[c].metti_ris(RUGGINE, n);
            self.unita[c].ca -= 1;
            self.scrivi(format!("L’acido corrode l’armatura di {}: Classe Armatura {}.", self.unita[c].nome, self.unita[c].ca));
        }
    }
    pub(crate) fn spendi_slot(&mut self, u: usize, liv: i32) {
        if self.spende_patto(u, liv) {
            return;
        }
        if let Some(n) = self.unita[u].slot.as_mut().and_then(|s| s[liv as usize - 1].as_mut()) {
            *n -= 1;
        }
    }
    /// Le caselle coperte da un'area. Per il cubo conta la direzione dal lanciatore al punto.
    pub fn area(&self, u: usize, m: &Magia, q: P, slot: Option<i32>) -> Vec<P> {
        self.area_con(u, m, q, self.livelli_in_piu(u, m, slot))
    }
    /// `piu`: livelli dello slot oltre il minimo. Allargano solo la nebbia.
    pub(crate) fn area_con(&self, u: usize, m: &Magia, q: P, piu: i32) -> Vec<P> {
        let mut o = vec![];
        let da = self.unita[u].pos;
        match m.forma {
            Some(Sagoma::Sfera { raggio }) => {
                let limite = raggio as f64 + 0.3;
                for y in (q.y - raggio - 1).max(0)..(q.y + raggio + 2).min(self.forma.h) {
                    for x in (q.x - raggio - 1).max(0)..(q.x + raggio + 2).min(self.forma.w) {
                        let c = p(x, y);
                        if ((x - q.x) as f64).hypot((y - q.y) as f64) <= limite && !self.forma.opaca(c) && self.in_vista(q, c) {
                            o.push(c);
                        }
                    }
                }
            }
            Some(Sagoma::Cubo { lato }) => {
                let (dx, dy) = ((q.x - da.x).signum(), (q.y - da.y).signum());
                if dx == 0 && dy == 0 {
                    return o;
                }
                let h = (lato - 1) / 2;
                for i in 0..lato {
                    for j in -h..=h {
                        let c = p(
                            if dx != 0 { da.x + dx * (1 + i) } else { da.x + j },
                            if dx != 0 && dy != 0 { da.y + dy * (1 + j + h) } else if dy != 0 { da.y + dy * (1 + i) } else { da.y + j },
                        );
                        if !self.forma.opaca(c) && self.in_vista(da, c) {
                            o.push(c);
                        }
                    }
                }
            }
            Some(Sagoma::Cono { lungo } | Sagoma::Linea { lungo }) => {
                // a ogni distanza il cono è largo quanto è lontano (SRD p. 115); la linea è larga una casella
                let linea = matches!(m.forma, Some(Sagoma::Linea { .. }));
                let (dx, dy) = ((q.x - da.x) as f64, (q.y - da.y) as f64);
                let l = dx.hypot(dy);
                if l == 0.0 {
                    return o;
                }
                for y in (da.y - lungo - 1).max(0)..(da.y + lungo + 2).min(self.forma.h) {
                    for x in (da.x - lungo - 1).max(0)..(da.x + lungo + 2).min(self.forma.w) {
                        let (cx, cy) = ((x - da.x) as f64, (y - da.y) as f64);
                        let (avanti, di_lato) = ((cx * dx + cy * dy) / l, (cx * dy - cy * dx).abs() / l);
                        let c = p(x, y);
                        if avanti > 0.01 && avanti <= lungo as f64 + 0.5 && di_lato <= if linea { 0.5 } else { avanti / 2.0 } + 0.01 && !self.forma.opaca(c) && self.in_vista(da, c) {
                            o.push(c);
                        }
                    }
                }
            }
            Some(Sagoma::Quadrato { lato }) => {
                for y in q.y - lato / 2 + 1..=q.y + lato / 2 {
                    for x in q.x - lato / 2 + 1..=q.x + lato / 2 {
                        let c = p(x, y);
                        if !self.forma.opaca(c) && self.in_vista(q, c) {
                            o.push(c);
                        }
                    }
                }
            }
            Some(Sagoma::Nube { raggio }) => {
                let limite = (raggio + piu * 4) as f64 + 0.3;
                if self.forma.opaca(q) {
                    return o;
                }
                let mut fatte = vec![false; self.forma.caselle()];
                fatte[self.forma.k(q)] = true;
                o.push(q);
                let mut i = 0;
                while i < o.len() {
                    let qui = o[i];
                    i += 1;
                    // di lato, non di spigolo: la nebbia non passa fra due muri che si toccano
                    for (x, y) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
                        let c = p(qui.x + x, qui.y + y);
                        if !self.forma.opaca(c) && ((c.x - q.x) as f64).hypot((c.y - q.y) as f64) <= limite && !std::mem::replace(&mut fatte[self.forma.k(c)], true) {
                            o.push(c);
                        }
                    }
                }
            }
            Some(Sagoma::Punto) => {
                o.extend([(-1, -1), (2, -1), (-1, 2), (2, 2)].map(|(x, y)| p(q.x + x, q.y + y)).into_iter().filter(|c| !self.forma.opaca(*c) && self.in_vista(q, *c)));
            }
            None => {}
        }
        o
    }
    /// Perché un bersaglio non va bene per un'arma, oppure None.
    pub fn impedimento_arma(&self, u: usize, arma: Option<&Arma>, c: usize) -> Option<&'static str> {
        let (a, bersaglio) = (&self.unita[u], self.unita[c].pos);
        let d = dist(a.pos, bersaglio);
        let (portata, gittata) = match (&a.scheda.attacco, arma) {
            (Some(_), Some(w)) if a.scheda.tira_con(arma).is_some() => {
                if self.scarica(u, w) {
                    return Some("Va ricaricata: un solo colpo per azione");
                }
                (0, w.gittata)
            }
            (Some(w), _) => (w.portata, w.gittata),
            (None, Some(w)) if a.scheda.ha_arma(w) => {
                if self.mani_occupate(u, w) {
                    return Some("Ha le mani occupate");
                }
                if a.ruggine(w) >= DISTRUTTA {
                    return Some("È corrosa: non serve più");
                }
                if self.scarica(u, w) && a.az.as_ref().is_some_and(|z| z.azione < 1) {
                    return Some("Va ricaricata: un solo colpo per azione");
                }
                (w.portata, w.gittata)
            }
            _ => return Some("Non ha quest’arma"),
        };
        if d > gittata.map_or(portata, |g| g[1]) {
            return Some("Troppo lontano");
        }
        if gittata.is_none() && !a.cond.dorme() && self.in_vista(a.pos, bersaglio) {
            return None; // in mischia si colpisce anche alla cieca, con svantaggio
        }
        (!self.vede(u, bersaglio)).then_some("Non lo vedi")
    }
    /// Perché un punto non va bene per un incantesimo, oppure None.
    pub fn impedimento_magia(&self, u: usize, m: &Magia, c: P) -> Option<&'static str> {
        let da = self.unita[u].pos;
        let d = dist(da, c);
        if m.gittata != 0 && d > self.gittata_di(u, m) {
            return Some("Troppo lontano");
        }
        // un compagno accanto si tocca anche al buio
        let tocco = m.gittata == 1 && d <= 1 && m.chi == Some(Chi::Amici) && self.in_vista(da, c);
        let bene = m.forma.is_some_and(Sagoma::da_chi_lancia) || d == 0 || tocco || if m.forma.is_some() { self.in_vista(da, c) } else { self.vede(u, c) };
        (!bene).then_some("Non lo vedi")
    }
}
