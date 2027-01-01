//! I poteri di barbaro, ranger e stregone. Nei file comuni ci sono solo gli agganci; i dati che si scelgono stanno in `doti.json`.
//! Le pagine sono quelle della SRD 5.1 italiana.
use crate::azioni::{no, FATTO_BONUS};
use crate::classi::{aggiungi, conosce, da_lista, in_ordine, metti, prese, quanti_noti, voce, DOTI};
use crate::colpi::Colpo;
use crate::dadi::Dadi;
use crate::griglia::{dist, P};
use crate::schede::{magia, modificatore, Arma, Genere, Magia, Oggetto, Scheda, Testo, CARISMA, COS, DES, FOR};
use crate::stato::*;
use crate::Esito;
use serde_json::{json, Value};

/// Un minuto, in round.
const IRA: i32 = 10;
/// Danni in più dell'ira fino all'8° livello (SRD p. 9).
const DANNI_IRA: i32 = 2;
const FISICI: [&str; 3] = ["contundente", "perforante", "taglio"];
/// «Entro 9 metri», in caselle.
const VICINO: i32 = 6;
/// Quanti punti stregoneria costa creare uno slot di 1°, 2° e 3° livello (SRD p. 49).
const COSTO_SLOT: [i32; 3] = [2, 3, 5];
/// Le opzioni che non si sommano fra loro: una sola per incantesimo (SRD p. 50).
const UNA_SOLA: [&str; 3] = ["preciso", "rapido", "distante"];

pub(crate) fn costo_metamagia(id: &str) -> i32 {
    if id == "rapido" { 2 } else { 1 }
}

impl Scheda {
    fn barbaro(&self, liv: i32) -> bool {
        &*self.doti.classe == "barbaro" && self.liv >= liv
    }
    fn sotto(&self, id: &str) -> bool {
        *self.doti.sottoclasse == *id
    }
    /// Lo stile Tiro vale per archi e balestre, non per ciò che si lancia (SRD p. 45).
    pub(crate) fn mira(&self, w: &Arma) -> i32 {
        if &*self.doti.stile == "tiro" && w.gittata.is_some() && w.due_mani { 2 } else { 0 }
    }
    /// L'armatura magica non gli darebbe niente: ha già una difesa uguale o migliore.
    pub(crate) fn pelle_dura(&self) -> bool {
        self.sotto("draconica") || self.barbaro(1) && self.modif(COS) >= 3 || self.guardia()
    }
}

impl Battaglia {
    /* ---------- barbaro: l'ira ---------- */
    pub fn in_ira(&self, u: usize) -> bool {
        self.unita[u].cond.ira.is_some()
    }
    /// In ira i colpi fisici fanno metà danno.
    pub(crate) fn incassa(&self, c: usize, tipo: &str) -> bool {
        self.in_ira(c) && FISICI.contains(&tipo)
    }
    /// I danni in più dell'ira: solo in mischia e con la Forza.
    pub(crate) fn furore(&self, u: usize, w: &Arma) -> i32 {
        if self.in_ira(u) && w.portata > 0 && w.car == FOR { DANNI_IRA } else { 0 }
    }
    /// Vantaggio ai tiri salvezza: Forza in ira, Destrezza con Percezione del pericolo (SRD p. 9).
    pub(crate) fn avvantaggiato(&self, v: usize, ts: usize) -> bool {
        ts == FOR && self.in_ira(v) || ts == DES && self.unita[v].scheda.barbaro(2) && !self.accecato(v) && !self.incapacitato(v)
    }
    /// Vantaggio o svantaggio a una prova: l'ira aiuta la Forza, chi è sfinito va male in tutte.
    pub(crate) fn di_prova(&self, u: usize, forza: bool) -> i32 {
        (forza && self.in_ira(u)) as i32 - (self.unita[u].ris("sfinito") > 0) as i32
    }
    /// L'ira continua solo se il barbaro attacca o viene ferito.
    pub(crate) fn tiene_viva(&mut self, u: usize) {
        if self.unita[u].scheda.barbaro(1) {
            self.unita[u].cond.acceso = true;
        }
    }
    pub(crate) fn spegne_ira(&mut self, u: usize) {
        if self.unita[u].cond.ira.take().is_none() {
            return;
        }
        self.scrivi(format!("L’ira di {} si spegne.", self.unita[u].nome));
        if std::mem::take(&mut self.unita[u].cond.frenesia) {
            let ora = self.unita[u].ris("sfinito");
            self.unita[u].metti_ris("sfinito", ora.max((ora + 1).min(3)));
            self.scrivi(format!("{} è allo stremo: svantaggio alle prove fino a un riposo lungo.", self.unita[u].nome));
        }
    }
    /// Finito lo scontro, finisce anche l'ira.
    pub(crate) fn spegne_tutte(&mut self) {
        for u in 0..self.unita.len() {
            self.spegne_ira(u);
        }
    }
    pub(crate) fn apre_mestiere(&mut self, u: usize) {
        self.unita[u].cond.irruento = false;
        if self.unita[u].cond.ira.is_some_and(|r| r <= self.round) {
            self.spegne_ira(u);
        }
    }
    pub(crate) fn chiude_mestiere(&mut self, u: usize) {
        if !std::mem::take(&mut self.unita[u].cond.acceso) {
            self.spegne_ira(u);
        }
    }
    pub(crate) fn si_infuria(&mut self, u: usize) -> Esito {
        if self.unita[u].ris.as_ref().is_none_or(|r| !r.contains_key("ira")) {
            return no("Non è una sua capacità.");
        }
        if self.in_ira(u) {
            return no("È già in ira.");
        }
        if self.az(u).bonus < 1 {
            return no(FATTO_BONUS);
        }
        if self.unita[u].ris("ira") < 1 {
            return no("Hai finito le ire: serve un riposo lungo.");
        }
        if self.solo_prova {
            return Ok(());
        }
        self.az_mut(u).bonus -= 1;
        let restano = self.unita[u].ris("ira") - 1;
        self.unita[u].metti_ris("ira", restano);
        let frenesia = self.unita[u].scheda.sotto("berserker") && !self.spento(u, "frenesia") && self.unita[u].ris("sfinito") < 1;
        self.unita[u].cond.ira = Some(self.round + IRA);
        self.unita[u].cond.frenesia = frenesia;
        self.scrivi(format!("{} entra in {}.", self.unita[u].nome, if frenesia { "una frenesia cieca" } else { "ira" }));
        Ok(())
    }
    /// Attacco irruento: si decide prima del primo attacco del turno (SRD p. 9).
    pub(crate) fn si_espone(&mut self, u: usize) -> Esito {
        if !self.unita[u].scheda.barbaro(2) {
            return no("Non è una sua capacità.");
        }
        if self.unita[u].cond.irruento {
            return no("Stai già attaccando senza difenderti.");
        }
        if self.az(u).azione < 1 {
            return no("Si decide prima del primo attacco del turno.");
        }
        if !self.solo_prova {
            self.unita[u].cond.irruento = true;
            self.scrivi(format!("{} si butta avanti senza pensare a difendersi.", self.unita[u].nome));
        }
        Ok(())
    }
    /// L'attacco irruento dà vantaggio a lui in mischia, e a chiunque lo attacchi fino al suo prossimo turno.
    pub(crate) fn irruenza(&self, a: usize, c: usize, lontano: bool, magia: bool, s: &mut Vec<&'static str>) {
        if self.unita[a].cond.irruento && !lontano && !magia && self.attivo() == Some(a) {
            s.push("attacco irruento");
        }
        if self.unita[c].cond.irruento {
            s.push("il bersaglio non si difende");
        }
    }
    /// Il colpo in più della frenesia, dal turno dopo quello in cui è entrato in ira (SRD p. 10).
    pub(crate) fn colpo_frenetico(&mut self, u: usize, c: Option<usize>) -> Esito {
        if !self.unita[u].cond.frenesia {
            return no("Serve essere in frenesia.");
        }
        if self.az(u).bonus < 1 {
            return no(FATTO_BONUS);
        }
        let Some(c) = c.filter(|c| self.nemico_di(u, *c)) else { return no("Scegli un nemico accanto.") };
        if self.affascinato_da(u, c) {
            return no("È affascinato: non vuole fargli del male.");
        }
        let w = self.arma_pronta(u);
        if let Some(e) = self.impedimento_arma(u, w, c) {
            return no(format!("{e}."));
        }
        let Some(colpo) = self.colpo_di(u, w, c) else { return no("Non ha quest’arma.") };
        if self.solo_prova {
            return Ok(());
        }
        self.az_mut(u).bonus -= 1;
        self.attacca(u, c, Colpo { nota: ", frenesia", ..colpo });
        Ok(())
    }
    /// Risacca: una volta per turno, in ira, chi è colpito in mischia arretra di tre metri se non supera un tiro salvezza su Forza.
    pub(crate) fn trascina_via(&mut self, a: usize, c: usize, colpo: &Colpo) {
        let s = &self.unita[a].scheda;
        if !s.sotto("risacca") || !self.in_ira(a) || self.spento(a, "risacca") || colpo.arma.is_none_or(|w| w.portata == 0) || !self.unita[c].vivo() || self.unita[c].scheda.taglia > 3 {
            return;
        }
        let ancora = self.unita[a].az.as_ref().and_then(|z| z.attacchi).unwrap_or(0) > 0;
        if self.unita[a].auto() && ancora {
            return; // da solo prima finisce di colpirlo
        }
        let cd = 8 + s.competenza() + s.modif(FOR);
        if !self.una_volta(a) {
            return;
        }
        let v = self.avvantaggiato(c, FOR) as i32;
        let (ok, come) = self.salva(c, crate::effetti::Salvezza { ts: FOR, cd, v, piu: 0, inerme: self.cede(c) });
        self.scrivi(format!("{}, tiro salvezza su Forza: {come}. {}", self.unita[c].nome, if ok { "Tiene la posizione." } else { "La risacca lo porta via." }));
        if !ok {
            self.spingi(c, self.unita[a].pos, 2);
        }
    }
    /// Segna i poteri che valgono una volta per turno, anche in quello degli altri: è lo stesso segno dell'attacco furtivo. Falso se è già usato.
    pub(crate) fn una_volta(&mut self, u: usize) -> bool {
        let Some(z) = &mut self.unita[u].az else { return true };
        z.furtivo.replace(false) != Some(false)
    }

    /* ---------- l'acqua bassa ---------- */
    /// Cammina nell'acqua bassa senza rallentare: la Risacca, la guida delle secche e i compagni che le stanno vicini.
    pub(crate) fn guada(&self, u: usize) -> bool {
        let io = &self.unita[u];
        let guida = |v: &Unita| v.lato == io.lato && v.vivo() && v.scheda.sotto("secche") && dist(v.pos, io.pos) <= VICINO;
        io.scheda.stirpe.guado || io.scheda.sotto("risacca") || self.unita.iter().any(guida)
    }
    /// Terreno difficile per chi, quando si è mosso, sapeva guadare oppure no.
    pub(crate) fn frena(&self, u: usize, q: P, guada: bool) -> bool {
        self.impaccia(u, q) || self.lenta(q) && !(guada && self.forma.dentro(q) && self.forma.cella(q) == '~' && !self.incantata(q))
    }

    /* ---------- ranger ---------- */
    /// I danni in più di chi caccia, una volta per turno, dopo un colpo con un'arma.
    pub(crate) fn caccia(&mut self, a: usize, c: usize, crit: bool) -> Option<(i32, &'static str)> {
        let s = self.unita[a].scheda.clone();
        let v = &self.unita[c];
        if v.lato == Lato::C {
            return None;
        }
        if s.sotto("colossi") {
            // Sterminatore di colossi: solo su chi è già ferito (SRD p. 46)
            return (v.pf < v.scheda.pf_max && self.una_volta(a)).then(|| (self.rng.tira(Dadi::nuovi(1, 8, 0), crit), "sterminatore di colossi"));
        }
        if !s.sotto("secche") || !self.una_volta(a) {
            return None;
        }
        let impantanato = self.unita[c].cond.lento.is_some_and(|d| d != a as u32) || self.lenta(self.unita[c].pos);
        self.unita[c].cond.lento = Some(a as u32);
        Some((self.rng.tira(Dadi::nuovi(1, if impantanato { 8 } else { 4 }, 0), crit), "passo falso"))
    }
    /// Devastatore dell'orda: un altro attacco con la stessa arma contro chi è accanto al primo bersaglio (SRD p. 46).
    pub(crate) fn sull_orda(&mut self, u: usize, primo: usize, w: Option<&Arma>) {
        let q = self.unita[primo].pos;
        if !self.unita[u].scheda.sotto("orda") || !self.unita[u].vivo() {
            return;
        }
        let buono = |c: &usize| *c != primo && self.nemico_di(u, *c) && self.unita[*c].sveglio() && dist(self.unita[*c].pos, q) <= 1 && !self.affascinato_da(u, *c) && self.impedimento_arma(u, w, *c).is_none();
        let Some(c) = (0..self.unita.len()).filter(buono).min_by_key(|c| self.unita[*c].pf) else { return };
        let Some(colpo) = self.colpo_di(u, w, c) else { return };
        if self.una_volta(u) {
            self.attacca(u, c, Colpo { nota: ", devastatore dell’orda", ..colpo });
        }
    }

    /* ---------- stregone ---------- */
    /// Voce di bronzo: la reazione toglie 1d6 + Carisma ai danni di un attacco.
    pub(crate) fn risuona(&mut self, c: usize) -> i32 {
        let v = &self.unita[c];
        if !v.scheda.sotto("rintocco") || v.ris("bronzo") < 1 || v.reaz.unwrap_or(0) < 1 || v.pf <= 0 || self.incapacitato(c) || self.spento(c, "voce_bronzo") {
            return 0;
        }
        let (restano, car) = (v.ris("bronzo") - 1, v.scheda.modif(CARISMA));
        self.unita[c].metti_ris("bronzo", restano);
        self.unita[c].reaz = Some(0);
        let n = (self.rng.dado(6) + car).max(0);
        self.scrivi(format!("{} risuona come bronzo: {n} danni in meno.", self.unita[c].nome));
        n
    }
    /// Rimbombo, se è acceso: con l'azione bonus chi è stato colpito da dardi o raggi arretra di una casella per ognuno. `colpi`: chi e quante volte. Se non ha colpito nessuno resta acceso e non costa niente.
    pub(crate) fn rimbomba(&mut self, u: usize, colpi: &[(usize, i32)]) {
        let io = &self.unita[u];
        if !io.scheda.sotto("rintocco") || self.spento(u, "rimbombo") || !io.vivo() || io.ris("rimbombo") < 1 || io.az.as_ref().is_none_or(|a| a.bonus < 1) {
            return;
        }
        let (qui, cd, restano) = (io.pos, io.scheda.cd(), io.ris("rimbombo") - 1);
        let presi: Vec<(usize, i32)> = colpi.iter().copied().filter(|(c, _)| self.nemico_di(u, *c) && self.unita[*c].vivo() && self.unita[*c].scheda.taglia <= 3).collect();
        if presi.is_empty() {
            return;
        }
        self.az_mut(u).bonus -= 1;
        self.unita[u].metti_ris("rimbombo", restano);
        self.unita[u].spente.push("rimbombo".into());
        for (c, n) in presi {
            let v = self.avvantaggiato(c, FOR) as i32;
            let (ok, come) = self.salva(c, crate::effetti::Salvezza { ts: FOR, cd, v, piu: 0, inerme: self.cede(c) });
            self.scrivi(format!("Il rimbombo investe {}, tiro salvezza su Forza: {come}. {}", self.unita[c].nome, if ok { "Resta dov’è." } else { "Arretra." }));
            if !ok {
                self.spingi(c, qui, n);
            }
        }
    }
    /// Perché non può accendere Rimbombo.
    pub(crate) fn prepara_rimbombo(&self, u: usize) -> Esito {
        if !self.unita[u].scheda.sotto("rintocco") || !self.spento(u, "rimbombo") {
            return Ok(());
        }
        self.bonus_e(u, "rimbombo", "Hai finito gli usi di Rimbombo: tornano con un riposo lungo.")
    }
    /// Punti ferita e temporanei insieme.
    pub(crate) fn vita(&self, c: usize) -> i32 {
        self.unita[c].pf + self.unita[c].temp.unwrap_or(0)
    }
    /// L'opzione è accesa e i punti bastano.
    pub(crate) fn metamagia(&self, u: usize, id: &str) -> bool {
        let v = &self.unita[u];
        v.scheda.doti.metamagia.iter().any(|m| &**m == id) && !self.spento(u, id) && v.ris("stregoneria") >= costo_metamagia(id)
    }
    /// Vale per il prossimo incantesimo, poi si spegne.
    pub(crate) fn usa_metamagia(&mut self, u: usize, id: &'static str) {
        let n = self.unita[u].ris("stregoneria") - costo_metamagia(id);
        self.unita[u].metti_ris("stregoneria", n);
        self.unita[u].spente.push(id.into());
        self.scrivi(format!("{}: incantesimo {id}.", self.unita[u].nome));
    }
    /// Perché non può accendere questa opzione; se può, spegne quelle che non si sommano.
    pub(crate) fn prepara_metamagia(&mut self, u: usize, id: &str) -> Esito {
        let v = &self.unita[u];
        if !v.scheda.doti.metamagia.iter().any(|m| &**m == id) || !self.spento(u, id) {
            return Ok(());
        }
        if v.ris("stregoneria") < costo_metamagia(id) {
            return no("Non hai abbastanza punti stregoneria.");
        }
        if !self.solo_prova && UNA_SOLA.contains(&id) {
            let altre: Vec<Testo> = v.scheda.doti.metamagia.iter().filter(|m| &***m != id && UNA_SOLA.contains(&&***m) && !self.spento(u, m)).cloned().collect();
            self.unita[u].spente.extend(altre);
        }
        Ok(())
    }
    /// Un incantesimo da un'azione che ora si lancia con l'azione bonus.
    pub fn rapido(&self, u: usize, m: &Magia) -> bool {
        self.fase == Fase::Battaglia && !m.bonus && !matches!(m.genere, Genere::Mano | Genere::Reazione | Genere::Scena) && !crate::classi::soffio(m) && self.metamagia(u, "rapido")
    }
    /// La gittata, raddoppiata se è accesa Distante; ciò che si lancia toccando arriva a 9 metri (SRD p. 50).
    pub(crate) fn gittata_di(&self, u: usize, m: &Magia) -> i32 {
        if m.gittata < 1 || crate::classi::soffio(m) || !self.metamagia(u, "distante") { m.gittata } else if m.gittata == 1 { VICINO } else { m.gittata * 2 }
    }
    /// Chi dei suoi supera da solo il tiro salvezza, con Preciso: tanti quanto il Carisma.
    pub(crate) fn risparmiati(&self, u: usize, m: &Magia, presi: &[usize]) -> Vec<usize> {
        if m.genere != Genere::Area || crate::classi::soffio(m) || !self.metamagia(u, "preciso") {
            return vec![];
        }
        let lato = self.unita[u].lato;
        presi.iter().copied().filter(|c| self.unita[*c].lato == lato && self.unita[*c].vivo()).take(self.unita[u].scheda.modif(CARISMA).max(1) as usize).collect()
    }
    /// I dadi dei danni. Con Potenziato ritira i più bassi, tanti quanto il Carisma, se sono sotto la metà.
    pub(crate) fn tira_danni(&mut self, u: usize, m: Option<&Magia>, d: Dadi, crit: bool) -> i32 {
        if d.n < 1 || !m.is_some_and(|m| !crate::classi::soffio(m)) || !self.metamagia(u, "potenziato") {
            return self.rng.tira(d, crit);
        }
        let mut l: Vec<i32> = (0..d.n * if crit { 2 } else { 1 }).map(|_| self.rng.dado(d.facce)).collect();
        l.sort_unstable();
        let quanti = self.unita[u].scheda.modif(CARISMA).max(1) as usize;
        let bassi = l.iter().take(quanti).filter(|n| **n * 2 <= d.facce).count();
        if bassi > 0 {
            self.usa_metamagia(u, "potenziato");
            for n in l.iter_mut().take(bassi) {
                *n = self.rng.dado(d.facce);
            }
        }
        (l.iter().sum::<i32>() + d.piu).max(0)
    }
    /// Fonte di magia: con l'azione bonus punti in uno slot (`n`), o uno slot in punti (`slot`) (SRD p. 49).
    pub(crate) fn fonte(&mut self, u: usize, az: &Azione) -> Esito {
        let v = &self.unita[u];
        if v.ris.as_ref().is_none_or(|r| !r.contains_key("stregoneria")) {
            return no("Non è una sua capacità.");
        }
        if self.az(u).bonus < 1 {
            return no(FATTO_BONUS);
        }
        let punti = v.ris("stregoneria");
        let massimo = (v.scheda.liv + 1) / 2; // il livello più alto che sa lanciare
        if let Some(s) = az.slot {
            if !(1..=massimo).contains(&s) || v.slot(s) < 1 {
                return no("Non hai uno slot di quel livello.");
            }
            if punti + s > v.scheda.liv {
                return no("Avresti più punti stregoneria del massimo.");
            }
            if self.solo_prova {
                return Ok(());
            }
            self.spendi_slot(u, s);
            self.unita[u].metti_ris("stregoneria", punti + s);
            self.scrivi(format!("{} scioglie uno slot di {s}° livello in punti stregoneria.", self.unita[u].nome));
        } else {
            let Some(s) = az.n.filter(|s| (1..=massimo).contains(s)) else { return no("Scegli il livello dello slot.") };
            let costo = COSTO_SLOT[s as usize - 1];
            if punti < costo {
                return no("Non hai abbastanza punti stregoneria.");
            }
            if self.solo_prova {
                return Ok(());
            }
            self.unita[u].metti_ris("stregoneria", punti - costo);
            let l = self.unita[u].slot.get_or_insert_default();
            l[s as usize - 1] = Some(l[s as usize - 1].unwrap_or(0) + 1);
            self.scrivi(format!("{} crea uno slot di {s}° livello.", self.unita[u].nome));
        }
        self.az_mut(u).bonus -= 1;
        Ok(())
    }

    /* ---------- chi gioca da solo ---------- */
    /// Che cosa fanno da soli barbaro, ranger e stregone prima delle mosse di tutti; `n` sono i nemici che vedono, dal più vicino.
    pub(crate) fn decidi_mestiere(&self, u: usize, n: &[usize]) -> Option<Azione> {
        let (io, az, d) = (&self.unita[u], self.az(u), &self.unita[u].scheda.doti);
        let primo = *n.first()?;
        let accanto = dist(io.pos, self.unita[primo].pos) <= 1;
        let resta = az.azione > 0 || az.attacchi.unwrap_or(0) > 0;
        let su = |t: &'static str, c: usize| Azione { a: Some(self.unita[c].id.clone()), ..Azione::di_tipo(t) };
        match &*d.classe {
            "barbaro" if accanto => {
                if resta && az.bonus > 0 && !self.in_ira(u) && io.ris("ira") > 0 {
                    return Some(Azione::di_tipo("ira"));
                }
                // in ira i colpi fanno metà danno: finché sta bene conviene
                if az.azione > 0 && io.scheda.barbaro(2) && self.in_ira(u) && !io.cond.irruento && io.pf * 2 > io.scheda.pf_max {
                    return Some(Azione::di_tipo("irruento"));
                }
                (io.cond.frenesia && az.bonus > 0 && self.impedimento_arma(u, self.arma_pronta(u), primo).is_none()).then(|| su("frenesia", primo))
            }
            "ranger" => {
                if az.bonus < 1 {
                    return None;
                }
                let c = if accanto { primo } else { n.iter().copied().find(|c| self.compagno_accanto(u, self.unita[*c].pos)).unwrap_or(primo) };
                if accanto && az.leggera.is_some() && self.seconda_arma(u, primo).is_ok_and(|w| self.impedimento_arma(u, Some(w), primo).is_none()) {
                    return Some(su("seconda_mano", primo));
                }
                let m = magia("marchio_cacciatore").filter(|m| resta && io.scheda.conosce(&m.id) && !az.magia_piena)?;
                let sposta = self.da_spostare(u, m).is_some();
                let nuovo = self.concentrato(u).is_none() && io.slot_per(1).is_some() && self.unita[c].pf >= 8;
                let bene = (sposta || nuovo) && self.impedimento_magia(u, m, self.unita[c].pos).is_none() && self.inutile(u, m, c).is_none();
                bene.then(|| Azione { id: Some(m.id.clone()), ..su("magia", c) })
            }
            "stregone" if az.azione > 0 => {
                let sa = |id: &str| magia(id).filter(|m| io.scheda.conosce(id) && io.slot_per(m.liv).is_some() && !az.magia_bonus);
                let palla = sa("palla_fuoco").and_then(|m| self.su_molti(u, n, m));
                if palla.is_some() {
                    let conviene = az.bonus > 0 && !az.magia_piena && self.spento(u, "rapido") && io.ris("stregoneria") >= 2 && d.metamagia.iter().any(|m| &**m == "rapido");
                    return if conviene { Some(Azione { id: Some("rapido".into()), ..Azione::di_tipo("reazione") }) } else { palla };
                }
                if let Some(a) = ["mani_brucianti", "onda_tonante"].into_iter().filter_map(sa).find_map(|m| self.su_molti(u, n, m)) {
                    return Some(a);
                }
                (az.bonus > 0 && io.slot_per(1).is_none() && io.ris("stregoneria") >= COSTO_SLOT[0]).then(|| Azione { n: Some(1), ..Azione::di_tipo("fonte") })
            }
            _ => self.decidi_arte(u, n),
        }
    }
}

/* ---------- far crescere una scheda ---------- */
pub(crate) fn classe(p: &Oggetto) -> &str {
    p.get("chiavi").and_then(|c| c.get("classe")).and_then(Value::as_str).unwrap_or("")
}
/// Quanti incantesimi conoscono ai livelli da 1 a 5 (SRD pp. 45 e 48).
fn conosciuti(classe: &str, liv: usize) -> usize {
    match classe {
        "ranger" => [0, 2, 3, 3, 4][liv - 1],
        "stregone" => liv + 1,
        _ => 0,
    }
}
fn da_imparare(p: &Oggetto, liv: usize) -> Vec<&'static str> {
    let c = classe(p);
    let alto = if c == "ranger" { (liv as i32 + 3) / 4 } else { (liv as i32 + 1) / 2 };
    let mut l: Vec<&str> = da_lista(&DOTI["da_imparare"][c]).filter(|i| magia(i).is_some_and(|m| m.liv <= alto.max(1))).filter(|i| !conosce(p, "magie", i) && !(*i == "armatura_magica" && p.get("sottoclasse").is_some_and(|s| s == "draconica"))).collect();
    l.sort_by_key(|i| std::cmp::Reverse(magia(i).map_or(0, |m| m.liv)));
    l
}
fn stili(p: &Oggetto, liv: usize) -> &'static [Value] {
    let serve = classe(p) == "ranger" && liv >= 2 && p.get("stileCombattimento").is_none_or(Value::is_null);
    if serve { DOTI["stili"].as_array().map_or(&[], |l| l) } else { &[] }
}
pub(crate) fn da_scegliere(p: &Oggetto, liv: usize) -> Value {
    let (s, quanti) = (stili(p, liv), conosciuti(classe(p), liv).saturating_sub(quanti_noti(p, false)));
    json!({"titolo": "Stile di combattimento", "manca": "Scegli uno stile di combattimento.", "quante": !s.is_empty() as i32, "scelte": s, "incantesimi": {"quanti": quanti, "elenco": da_imparare(p, liv)}})
}
pub(crate) fn racconta(p: &mut Oggetto, x: &Value) {
    aggiungi(p, "tratti", &format!("{}: {}", x["nome"].as_str().unwrap_or(""), x["testo"].as_str().unwrap_or("")));
}
/// Stile e incantesimi di quel livello. Punti ferita, slot e risorse li mette chi chiama.
pub(crate) fn cresce(p: &mut Oggetto, liv: usize, s: &Value, da_solo: bool) -> Result<(), String> {
    let elenco: Vec<&'static str> = stili(p, liv).iter().filter_map(|x| x["id"].as_str()).collect();
    let stile = prese(&s["scelte"], !elenco.is_empty() as usize, &elenco, da_solo, "gli stili")?;
    let quanti = conosciuti(classe(p), liv).saturating_sub(quanti_noti(p, false));
    let magie = prese(&s["incantesimi"], quanti, &da_imparare(p, liv), da_solo, "gli incantesimi")?;
    if let Some(id) = stile.first() {
        p.insert("stileCombattimento".into(), json!(id));
        racconta(p, voce("stili", id));
        if *id == "difesa" {
            let ca = numero(p, "ca") + 1;
            p.insert("ca".into(), ca.into());
        }
    }
    if classe(p) == "ranger" && liv >= 2 {
        p.insert("incCar".into(), json!("sag"));
    }
    for m in magie {
        aggiungi(p, "magie", m);
    }
    in_ordine(p);
    Ok(())
}
pub(crate) fn numero(p: &Oggetto, k: &str) -> i32 {
    p.get(k).and_then(crate::schede::intero).unwrap_or(0)
}
pub(crate) fn caratteristica(p: &Oggetto, k: &str) -> i32 {
    p.get("car").and_then(|c| c.get(k)).and_then(crate::schede::intero).unwrap_or(10)
}
/// Barbaro, ranger e stregone al livello 5, per la Palestra. In `avanza`: sottoclasse, scelte, incantesimi, metamagia.
pub(crate) fn livello5(p: &Oggetto) -> Result<Value, String> {
    let mut q = p.clone();
    let s = q.remove("avanza").unwrap_or(Value::Null);
    let c = classe(&q).to_string();
    let forte = match c.as_str() {
        "barbaro" => "for",
        "ranger" => "des",
        _ => "car",
    };
    let nano = crate::stirpe::robusto(&q);
    let drago = q.get("sottoclasse").is_some_and(|s| s == "draconica") as i32;
    let pf = numero(&q, "pfMax") + 4 * ((numero(&q, "dv") / 2 + 1 + modificatore(caratteristica(&q, "cos"))).max(1) + nano + drago);
    let (prima, dopo) = (caratteristica(&q, forte), (caratteristica(&q, forte) + 2).min(20));
    q["car"][forte] = dopo.into(); // l'aumento del 4° livello
    for (k, v) in [("liv", 5), ("pfMax", pf), ("pf", pf)] {
        q.insert(k.into(), v.into());
    }
    for t in da_lista(&DOTI["livello5"][c.as_str()]) {
        aggiungi(&mut q, "tratti", t);
    }
    cresce(&mut q, 5, &s, true)?;
    if c != "stregone" {
        let elenco: Vec<&'static str> = DOTI["sottoclassi"][c.as_str()].as_object().into_iter().flatten().map(|(k, _)| k.as_str()).collect();
        let voluta = s["sottoclasse"].as_str().map_or(Value::Null, |x| json!([x]));
        let scelta = prese(&voluta, 1, &elenco, true, "le sottoclassi")?[0];
        q.insert("sottoclasse".into(), scelta.into());
        for t in da_lista(&DOTI["sottoclassi"][c.as_str()][scelta]["tratti"]) {
            aggiungi(&mut q, "tratti", t);
        }
        q.insert("attacchi".into(), 2.into());
    }
    match c.as_str() {
        "barbaro" => {
            metti(&mut q, "ira", 3);
            let vel = numero(&q, "vel") + 2;
            q.insert("vel".into(), vel.into());
        }
        "ranger" => {
            q.insert("slot".into(), json!({"1": 4, "2": 2}));
            let ca = numero(&q, "ca") + modificatore(dopo) - modificatore(prima);
            q.insert("ca".into(), ca.into());
        }
        _ => {
            q.insert("slot".into(), json!({"1": 4, "2": 3, "3": 2}));
            metti(&mut q, "stregoneria", 5);
            if q.get("sottoclasse").is_some_and(|s| s == "rintocco") {
                metti(&mut q, "bronzo", modificatore(dopo).max(1));
                metti(&mut q, "rimbombo", usi_rimbombo(dopo));
            }
            let trucchetto = da_lista(&DOTI["da_imparare"]["trucchetti"]).find(|i| !conosce(&q, "magie", i));
            if let Some(i) = trucchetto.filter(|_| quanti_noti(&q, true) < 5) {
                aggiungi(&mut q, "magie", i);
                in_ordine(&mut q);
            }
            let elenco: Vec<&'static str> = DOTI["metamagia"].as_array().into_iter().flatten().filter_map(|x| x["id"].as_str()).collect();
            let scelte = prese(&s["metamagia"], 2, &elenco, true, "le opzioni di metamagia")?;
            for id in &scelte {
                racconta(&mut q, voce("metamagia", id));
            }
            q.insert("metamagia".into(), json!(scelte));
            spegni(&mut q, &scelte);
        }
    }
    Ok(Value::Object(q))
}
/// Come `pelle_dura`, per una scheda fuori dalla battaglia.
pub fn gia_difeso(p: &Oggetto) -> bool {
    p.get("sottoclasse").is_some_and(|s| s == "draconica") || classe(p) == "barbaro" && modificatore(caratteristica(p, "cos")) >= 3 || classe(p) == "monaco" && modificatore(caratteristica(p, "sag")) >= 3
}
/// Rimbombo: metà del modificatore di Carisma per eccesso, almeno una volta.
fn usi_rimbombo(car: i32) -> i32 {
    ((modificatore(car) + 1) / 2).max(1)
}
/// Ciò che lo stregone accende una volta per volta, quando serve: le opzioni di metamagia e Rimbombo.
pub(crate) fn spegni(p: &mut Oggetto, metamagia: &[&'static str]) {
    let suo = p.get("sottoclasse").is_some_and(|s| s == "rintocco").then_some("rimbombo");
    let l: Vec<&str> = metamagia.iter().copied().chain(suo).collect();
    p.insert("spente".into(), json!(l));
}
/// Una scheda salvata quando Rimbombo era sempre acceso: riceve i suoi usi e la spiegazione di adesso.
pub fn rinnova_rimbombo(p: &mut Oggetto) {
    if p.get("sottoclasse").is_none_or(|s| s != "rintocco") || p.get("pieno").is_some_and(|x| !x["ris"]["rimbombo"].is_null()) {
        return;
    }
    let n = usi_rimbombo(caratteristica(p, "car"));
    metti(p, "rimbombo", n);
    if let Some(r) = p.get_mut("pieno").and_then(|x| x.get_mut("ris")).and_then(Value::as_object_mut) {
        r.insert("rimbombo".into(), n.into());
    }
    aggiungi(p, "spente", "rimbombo");
    let nuovo = da_lista(&DOTI["origini"]["rintocco"]["tratti"]).find(|t| t.starts_with("Rimbombo:"));
    if let (Some(l), Some(t)) = (p.get_mut("tratti").and_then(Value::as_array_mut), nuovo) {
        for x in l.iter_mut().filter(|x| x.as_str().is_some_and(|x| x.starts_with("Rimbombo:"))) {
            *x = t.into();
        }
    }
}
/// Le riserve di un personaggio appena creato, e l'origine dello stregone.
pub fn inizia(p: &mut Oggetto, origine: Option<&str>) {
    match classe(p) {
        "barbaro" => metti(p, "ira", 2),
        "ranger" => {
            p.insert("slot".into(), json!({})); // gli incantesimi arrivano col livello 2
        }
        _ => crate::arti::inizia(p),
    }
    let Some(o) = origine else { return };
    p.insert("sottoclasse".into(), o.into());
    if o == "rintocco" {
        let n = modificatore(caratteristica(p, "car")).max(1);
        metti(p, "bronzo", n);
        let n = usi_rimbombo(caratteristica(p, "car"));
        metti(p, "rimbombo", n);
        spegni(p, &[]);
    }
}
