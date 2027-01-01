//! I poteri di bardo, monaco e druido. Nei file comuni ci sono solo gli agganci; sottoclassi e forme stanno in `doti.json`.
//! Le pagine sono quelle della SRD 5.1 italiana.
use crate::azioni::{no, FATTO_BONUS};
use crate::classi::{aggiungi, conosce, da_lista, in_ordine, metti, prese, quanti_noti, DOTI};
use crate::colpi::Colpo;
use crate::effetti::Salvezza;
use crate::griglia::{dist, P};
use crate::mestieri::{caratteristica, classe, numero, racconta};
use crate::schede::{magia, modificatore, vero, Arma, Magia, Oggetto, Scheda, ABILITA, COS, DES, FOR, SAG};
use crate::stato::*;
use crate::Esito;
use serde_json::{json, Value};

/// 18 metri, in caselle.
const A_VOCE: i32 = 12;
/// 9 metri.
const VICINO: i32 = 6;
/// Quanto possono stare lontani i due nemici presi dalla stessa voce: 6 metri.
const FRA_LORO: i32 = 4;
const SPENTA: &str = "Hai finito le ispirazioni: serve un riposo.";
const SENZA_KI: &str = "Non hai abbastanza ki: serve un riposo.";
const NON_SUA: &str = "Non è una sua capacità.";

impl Scheda {
    fn arte(&self, classe: &str, liv: i32) -> bool {
        *self.doti.classe == *classe && self.liv >= liv
    }
    fn via(&self, id: &str) -> bool {
        *self.doti.sottoclasse == *id
    }
    /// Factotum: metà competenza alle prove che non la contano già, e all'iniziativa (SRD p. 13).
    pub(crate) fn factotum(&self) -> i32 {
        if self.arte("bardo", 2) { self.competenza() / 2 } else { 0 }
    }
    /// Quante facce ha il dado di ispirazione (SRD p. 12).
    fn facce(&self) -> i32 {
        if self.liv >= 5 { 8 } else { 6 }
    }
    fn cd_ki(&self) -> i32 {
        8 + self.competenza() + self.modif(SAG)
    }
    /// L'armatura magica non darebbe niente a chi si difende con la Saggezza.
    pub(crate) fn guardia(&self) -> bool {
        self.arte("monaco", 1) && self.modif(SAG) >= 3
    }
    fn a_mani_nude(&self) -> Option<&'static Arma> {
        self.armi.iter().find(|w| w.id.starts_with("arti_marziali")).copied()
    }
}

impl Battaglia {
    /// Le doti che questa unità può accendere e spegnere adesso.
    pub fn interruttori(&self, u: usize) -> Vec<&'static str> {
        let v = &self.unita[u];
        let mie = [("ispirazione", v.cond.ispirato.is_some()), ("parole_taglienti", v.scheda.via("sapienza")), ("colpo_stordente", v.scheda.arte("monaco", 5)), ("ispirazione_eroica", v.ris.as_ref().is_some_and(|r| r.contains_key("eroica")))];
        v.scheda.doti.interruttori().chain(mie.into_iter().filter(|i| i.1).map(|i| i.0)).collect()
    }
    /// Il motivo per cui un potere che costa l'azione bonus e una risorsa non parte.
    pub(crate) fn bonus_e(&self, u: usize, risorsa: &str, finita: &'static str) -> Esito {
        if self.az(u).bonus < 1 {
            return no(FATTO_BONUS);
        }
        if self.unita[u].ris(risorsa) < 1 { no(finita) } else { Ok(()) }
    }
    fn consuma(&mut self, u: usize, risorsa: &str) {
        let n = self.unita[u].ris(risorsa) - 1;
        self.unita[u].metti_ris(risorsa, n);
    }
    /// Cominciando il suo turno finisce ciò che durava fino ad allora.
    pub(crate) fn apre_arte(&mut self, u: usize) {
        let io = &mut self.unita[u].cond;
        (io.marziale, io.vento) = (0, false);
        for v in &mut self.unita {
            if v.cond.confuso == Some(u as u32) {
                (v.cond.confuso, v.cond.stona) = (None, false);
            }
            if let Some(f) = v.cond.fiato.filter(|f| f.di == u as u32) {
                v.cond.fiato = None;
                v.temp = v.temp.filter(|t| *t > f.r); // se nel frattempo ne ha avuti di più, sono altri
            }
        }
        self.disseta(u);
    }
    /// Non può usare la reazione.
    pub(crate) fn distolto(&self, u: usize) -> bool {
        let c = &self.unita[u].cond;
        c.sviato.is_some() || c.confuso.is_some_and(|b| self.unita[b as usize].vivo())
    }

    /* ---------- bardo ---------- */
    /// Ispirazione bardica: un dado a un compagno che lo sente (SRD p. 12).
    pub(crate) fn ispira(&mut self, u: usize, c: Option<usize>) -> Esito {
        if !self.unita[u].scheda.arte("bardo", 1) {
            return no(NON_SUA);
        }
        self.bonus_e(u, "ispirazione", SPENTA)?;
        let Some(c) = c.filter(|c| self.unita[*c].lato == self.unita[u].lato) else { return no("Scegli un compagno.") };
        if let Some(e) = self.impedimento_ispira(u, c) {
            return no(format!("{e}."));
        }
        if self.solo_prova {
            return Ok(());
        }
        self.az_mut(u).bonus -= 1;
        self.consuma(u, "ispirazione");
        let facce = self.unita[u].scheda.facce();
        let v = &mut self.unita[c];
        v.cond.ispirato = Some(Segnato { di: u as u32, r: facce });
        v.spente.retain(|s| &**s != "ispirazione");
        self.scrivi(format!("{} ispira {}: un d{facce} da usare quando serve.", self.unita[u].nome, self.unita[c].nome));
        Ok(())
    }
    pub fn impedimento_ispira(&self, u: usize, c: usize) -> Option<&'static str> {
        let v = &self.unita[c];
        if c == u {
            Some("Serve un compagno: a te stesso non puoi darla")
        } else if !v.vivo() || v.cond.dorme() {
            Some("Non può sentirti")
        } else if v.cond.ispirato.is_some() {
            Some("Ha già un’ispirazione")
        } else {
            (dist(self.unita[u].pos, v.pos) > A_VOCE).then_some("Troppo lontano")
        }
    }
    /// Il dado ricevuto da un bardo: si tira solo se può cambiare l'esito, poi non c'è più. `manca`: quanto serve per riuscire.
    pub(crate) fn ispirazione(&mut self, u: usize, manca: i32) -> i32 {
        let Some(d) = self.unita[u].cond.ispirato.filter(|d| (1..=d.r).contains(&manca)) else { return 0 };
        if self.spento(u, "ispirazione") {
            return 0;
        }
        self.unita[u].cond.ispirato = None;
        self.rng.dado(d.r)
    }
    /// Parole taglienti: un bardo dall'altra parte toglie il suo dado a un tiro di `a` (SRD p. 14). Parte da sola se è più sì che no;
    /// `serve`: quanto bisogna togliere.
    pub(crate) fn parole_taglienti(&mut self, a: usize, serve: i32) -> i32 {
        let (lato, q) = (self.unita[a].lato, self.unita[a].pos);
        if serve < 1 || lato == Lato::C || self.unita[a].scheda.immune_a("affascinato") {
            return 0;
        }
        let puo = |b: &usize| {
            let v = &self.unita[*b];
            v.scheda.via("sapienza") && v.lato != lato && v.vivo() && v.reaz.unwrap_or(0) > 0 && v.ris("ispirazione") > 0 && serve <= v.scheda.facce() / 2 + 1
                && !self.incapacitato(*b) && !self.spento(*b, "parole_taglienti") && dist(v.pos, q) <= A_VOCE && self.vede(*b, q)
        };
        let Some(b) = (0..self.unita.len()).find(puo) else { return 0 };
        self.unita[b].reaz = Some(0);
        self.consuma(b, "ispirazione");
        let n = self.rng.dado(self.unita[b].scheda.facce());
        self.scrivi(format!("{} lo confonde con una battuta: −{n} al tiro di {}.", self.unita[b].nome, self.unita[a].nome));
        n
    }
    /// Voce altrove: `c` e il nemico più vicino a lui, se cascano nell'inganno, si distraggono fino al prossimo turno del bardo.
    pub(crate) fn voce_altrove(&mut self, u: usize, c: Option<usize>) -> Esito {
        if !self.unita[u].scheda.via("richiami") {
            return no(NON_SUA);
        }
        self.bonus_e(u, "ispirazione", SPENTA)?;
        let Some(c) = c.filter(|c| self.nemico_di(u, *c)) else { return no("Scegli un nemico.") };
        if let Some(e) = self.impedimento_voce(u, c) {
            return no(format!("{e}."));
        }
        if self.solo_prova {
            return Ok(());
        }
        self.az_mut(u).bonus -= 1;
        self.consuma(u, "ispirazione");
        let presi: Vec<usize> = std::iter::once(c).chain(self.secondo(u, c)).collect();
        self.scrivi(format!("{} fa nascere una voce alle spalle di {}.", self.unita[u].nome, presi.iter().map(|c| &*self.unita[*c].nome).collect::<Vec<_>>().join(" e ")));
        let cd = self.unita[u].scheda.cd();
        for v in presi {
            let (ok, come) = self.salva(v, Salvezza { ts: SAG, cd, v: 0, piu: 0, inerme: false });
            self.scrivi(format!("{}, tiro salvezza su Saggezza: {come}. {}", self.unita[v].nome, if ok { "Non ci casca." } else { "Si volta a cercarla." }));
            if !ok {
                (self.unita[v].cond.confuso, self.unita[v].cond.stona) = (Some(u as u32), true);
            }
        }
        Ok(())
    }
    pub fn impedimento_voce(&self, u: usize, c: usize) -> Option<&'static str> {
        let (q, v) = (self.unita[u].pos, &self.unita[c]);
        if dist(q, v.pos) > A_VOCE {
            Some("Troppo lontano")
        } else if !self.vede(u, v.pos) {
            Some("Non lo vedi")
        } else {
            (v.cond.confuso.is_some() || v.cond.dorme()).then_some("Non può sentirla adesso")
        }
    }
    fn secondo(&self, u: usize, c: usize) -> Option<usize> {
        let q = self.unita[c].pos;
        let buono = |v: &usize| *v != c && self.nemico_di(u, *v) && self.unita[*v].sveglio() && dist(self.unita[*v].pos, q) <= FRA_LORO && self.impedimento_voce(u, *v).is_none();
        (0..self.unita.len()).filter(buono).min_by_key(|v| dist(self.unita[*v].pos, q))
    }

    /* ---------- monaco ---------- */
    /// Dopo l'azione di Attacco: 1 se può fare la raffica, 2 se ha colpito con un'arma da monaco e può dare un altro pugno (SRD p. 34).
    pub(crate) fn segna_marziale(&mut self, u: usize, w: Option<&Arma>) {
        if self.unita[u].scheda.arte("monaco", 1) {
            let adatta = w.is_some_and(|w| w.portata > 0 && !w.due_mani);
            let c = &mut self.unita[u].cond;
            c.marziale = c.marziale.max(1 + adatta as i32);
        }
    }
    fn pugno(&mut self, u: usize, c: usize, nota: &'static str) -> bool {
        let w = self.unita[u].scheda.a_mani_nude();
        let Some(colpo) = self.colpo_di(u, w, c) else { return false };
        let da = self.ev.len();
        self.attacca(u, c, Colpo { nota, ..colpo });
        let io = &self.unita[u].id;
        self.ev[da..].iter().any(|e| matches!(e, Evento::D20 { id, v: Some(_), ok: Some(true), .. } if id == io))
    }
    pub(crate) fn pugno_da_monaco(&self, u: usize) -> Option<&'static Arma> {
        self.unita[u].scheda.a_mani_nude()
    }
    fn colpibile(&self, u: usize, c: usize) -> Option<&'static str> {
        if self.affascinato_da(u, c) {
            return Some("È affascinato: non vuole fargli del male");
        }
        self.impedimento_arma(u, self.unita[u].scheda.a_mani_nude(), c)
    }
    /// Il pugno in più delle arti marziali, con l'azione bonus.
    pub(crate) fn altro_pugno(&mut self, u: usize, c: Option<usize>) -> Esito {
        if !self.unita[u].scheda.arte("monaco", 1) {
            return no(NON_SUA);
        }
        if self.az(u).bonus < 1 {
            return no(FATTO_BONUS);
        }
        if self.unita[u].cond.marziale < 2 {
            return no("Prima serve un attacco in mischia.");
        }
        let Some(c) = c.filter(|c| self.nemico_di(u, *c)) else { return no("Scegli un nemico accanto.") };
        if let Some(e) = self.colpibile(u, c) {
            return no(format!("{e}."));
        }
        if self.solo_prova {
            return Ok(());
        }
        self.az_mut(u).bonus -= 1;
        self.pugno(u, c, ", arti marziali");
        Ok(())
    }
    /// Raffica di colpi: due pugni per un punto di ki (SRD p. 35). Se il primo nemico cade, il secondo va a un altro accanto.
    /// `id`: che cosa fa chi segue la Via della Mano Aperta a ogni colpo a segno (SRD p. 37).
    pub(crate) fn raffica(&mut self, u: usize, az: &Azione, c: Option<usize>) -> Esito {
        if !self.unita[u].scheda.arte("monaco", 2) {
            return no(NON_SUA);
        }
        let tecnica = az.id.as_deref().unwrap_or("");
        if !tecnica.is_empty() && !(self.unita[u].scheda.via("mano_aperta") && ["atterra", "spinge", "distoglie"].contains(&tecnica)) {
            return no("Non conosce questa tecnica.");
        }
        self.bonus_e(u, "ki", SENZA_KI)?;
        if self.unita[u].cond.marziale < 1 {
            return no("Prima serve un attacco.");
        }
        let Some(c) = c.filter(|c| self.nemico_di(u, *c)) else { return no("Scegli un nemico accanto.") };
        if let Some(e) = self.colpibile(u, c) {
            return no(format!("{e}."));
        }
        if self.solo_prova {
            return Ok(());
        }
        self.az_mut(u).bonus -= 1;
        self.spende_ki(u);
        let mut spinte = vec![];
        for _ in 0..2 {
            let buono = |v: &usize| self.nemico_di(u, *v) && self.unita[*v].vivo() && self.colpibile(u, *v).is_none();
            let Some(v) = Some(c).filter(buono).or_else(|| (0..self.unita.len()).filter(buono).min_by_key(|v| self.unita[*v].pf)) else { break };
            if !self.unita[u].vivo() {
                break;
            }
            if self.pugno(u, v, ", raffica") && self.unita[v].vivo() {
                match tecnica {
                    "spinge" => spinte.push(v), // si spinge alla fine: prima il secondo pugno deve poter arrivare
                    "" => {}
                    _ => self.tecnica(u, v, tecnica),
                }
            }
        }
        let qui = self.unita[u].pos;
        for v in spinte {
            if self.unita[v].vivo() && dist(qui, self.unita[v].pos) <= 1 {
                self.tecnica(u, v, "spinge");
            }
        }
        Ok(())
    }
    fn tecnica(&mut self, u: usize, v: usize, quale: &str) {
        let (cd, chi, nome) = (self.unita[u].scheda.cd_ki(), &self.unita[v], self.unita[v].nome.clone());
        let ts = match quale {
            "atterra" if !chi.cond.prono && !chi.scheda.immune_a("prono") => DES,
            "spinge" if chi.scheda.taglia <= 3 => FOR,
            _ => {
                self.unita[v].cond.sviato = Some(Segnato { di: u as u32, r: self.prossimo_turno(u) - 1 });
                return self.scrivi(format!("{nome} perde il fiato: niente reazioni."));
            }
        };
        let (ok, come) = self.salva(v, Salvezza { ts, cd, v: self.avvantaggiato(v, ts) as i32, piu: 0, inerme: self.cede(v) });
        let (che, bene, male) = if ts == DES { ("Destrezza", "Resta in piedi.", "Cade a terra.") } else { ("Forza", "Non si sposta.", "Vola indietro.") };
        self.scrivi(format!("{nome}, tiro salvezza su {che}: {come}. {}", if ok { bene } else { male }));
        if ok {
            return;
        }
        if ts == DES { self.butta_a_terra(v) } else { self.spingi(v, self.unita[u].pos, 3) }
    }
    /// Colpo stordente: un punto di ki dopo un colpo in mischia a segno (SRD p. 36). Chi gioca da solo non lo spreca su chi sta per cadere.
    pub(crate) fn stordisce(&mut self, a: usize, c: usize, colpo: &Colpo) {
        let (io, v) = (&self.unita[a], &self.unita[c]);
        if !io.scheda.arte("monaco", 5) || io.ris("ki") < 1 || colpo.arma.is_none_or(|w| w.portata == 0) || !v.vivo() || v.lato == Lato::C || v.cond.stordito.is_some() {
            return;
        }
        if if io.auto() { v.pf <= 8 } else { self.spento(a, "colpo_stordente") } {
            return;
        }
        let cd = io.scheda.cd_ki();
        self.spende_ki(a);
        let (ok, come) = self.salva(c, Salvezza { ts: COS, cd, v: 0, piu: 0, inerme: false });
        self.scrivi(format!("{}, tiro salvezza su Costituzione: {come}. {}", self.unita[c].nome, if ok { "Regge il colpo." } else { "Resta stordito." }));
        if !ok {
            self.unita[c].cond.stordito = Some(Segnato { di: a as u32, r: self.prossimo_turno(a) - 1 });
            self.smetti(c, " perde la concentrazione");
        }
    }
    fn stordito(&self, u: usize) -> bool {
        self.unita[u].cond.stordito.is_some()
    }
    /// Fallisce da sé i tiri salvezza su Forza e Destrezza: privo di sensi o stordito (SRD p. 407).
    pub(crate) fn cede(&self, u: usize) -> bool {
        self.inerme(u) || self.stordito(u) || self.paralizzato(u)
    }
    /// Difesa paziente (SRD p. 35).
    pub(crate) fn paziente(&mut self, u: usize) -> Esito {
        if !self.unita[u].scheda.arte("monaco", 2) {
            return no(NON_SUA);
        }
        self.bonus_e(u, "ki", SENZA_KI)?;
        if self.solo_prova {
            return Ok(());
        }
        self.az_mut(u).bonus -= 1;
        self.unita[u].cond.schiva = true;
        self.scrivi(format!("{} si mette in guardia: chi l’attacca ha svantaggio.", self.unita[u].nome));
        self.spende_ki(u);
        Ok(())
    }
    /// Passo del vento: scatto o disimpegno con l'azione bonus, e in questo turno il salto vale il doppio (SRD p. 35).
    pub(crate) fn passo_vento(&mut self, u: usize, az: &Azione) -> Esito {
        if !self.unita[u].scheda.arte("monaco", 2) {
            return no(NON_SUA);
        }
        let Some(che) = az.id.as_deref().filter(|i| ["scatto", "disimpegno"].contains(i)) else { return no("Scegli se scattare o disimpegnarti.") };
        self.bonus_e(u, "ki", SENZA_KI)?;
        if self.solo_prova {
            return Ok(());
        }
        self.az_mut(u).bonus -= 1;
        self.unita[u].cond.vento = true;
        if che == "scatto" {
            self.scatta(u);
        } else {
            self.unita[u].cond.disimpegno = true;
            self.scrivi(format!("{} scivola via leggero come il vento.", self.unita[u].nome));
        }
        self.spende_ki(u);
        Ok(())
    }
    /// Un punto di ki in meno. Via del Fiato: una volta per turno il compagno vicino messo peggio riceve punti ferita temporanei.
    fn spende_ki(&mut self, u: usize) {
        self.consuma(u, "ki");
        let io = &self.unita[u];
        let n = 1 + io.scheda.modif(SAG).max(0);
        let buono = |v: &usize| {
            let c = &self.unita[*v];
            *v != u && c.lato == io.lato && c.vivo() && c.temp.unwrap_or(0) < n && dist(c.pos, io.pos) <= VICINO
        };
        if !io.scheda.via("fiato") {
            return;
        }
        let meno = |v: &usize| self.unita[*v].pf * 1000 / self.unita[*v].scheda.pf_max.max(1);
        let Some(v) = (0..self.unita.len()).filter(buono).min_by_key(meno) else { return };
        if self.una_volta(u) {
            self.unita[v].cond.fiato = Some(Segnato { di: u as u32, r: n });
            self.temporanei(v, n, "fiato condiviso");
        }
    }

    /* ---------- druido ---------- */
    /// Forma selvatica: con l'azione diventa una bestia (SRD p. 20). I punti ferita della bestia stanno a parte e si perdono per primi.
    pub(crate) fn si_trasforma(&mut self, u: usize, az: &Azione) -> Esito {
        if !self.unita[u].scheda.arte("druido", 2) {
            return no(NON_SUA);
        }
        let Some(f) = az.id.as_ref().and_then(|i| forma(i)) else { return no("Scegli in che cosa trasformarti.") };
        if self.unita[u].scheda.liv < f["liv"].as_i64().unwrap_or(2) as i32 {
            return no("Serve un livello più alto.");
        }
        if self.unita[u].cond.forma.is_some() {
            return no("Prima torna nella tua forma.");
        }
        self.serve_azione(u)?;
        if self.unita[u].ris("forma") < 1 {
            return no("Hai finito le trasformazioni: serve un riposo.");
        }
        let id = az.id.clone().unwrap_or_default();
        let Some(bestia) = bestia(&self.unita[u].scheda, &id) else { return no("Scegli in che cosa trasformarti.") };
        if self.solo_prova {
            return Ok(());
        }
        self.az_mut(u).azione -= 1;
        self.consuma(u, "forma");
        let (prima, magica) = (self.velocita(u), self.ca_magica(u));
        let n = |k: &str| f[k].as_i64().unwrap_or(0) as i32;
        let v = &mut self.unita[u];
        v.cond.forma = Some(Bestia { id, pf: n("pf"), ca: v.ca - magica });
        v.scheda = bestia.into();
        v.ca = n("ca") + magica;
        let dopo = self.velocita(u);
        self.az_mut(u).mov += dopo - prima;
        self.scrivi(format!("{} si trasforma: {}.", self.unita[u].nome, f["diventa"].as_str().unwrap_or("")));
        Ok(())
    }
    /// Tornare in sé è un'azione bonus.
    pub(crate) fn torna_in_se(&mut self, u: usize) -> Esito {
        if self.unita[u].cond.forma.is_none() {
            return no("Non è trasformato.");
        }
        if self.az(u).bonus < 1 {
            return no(FATTO_BONUS);
        }
        if !self.solo_prova {
            self.az_mut(u).bonus -= 1;
            self.riprende_forma(u);
        }
        Ok(())
    }
    pub(crate) fn riprende_forma(&mut self, u: usize) {
        let Some(vera) = self.unita[u].cond.forma.as_ref().and_then(|_| Scheda::leggi(self.unita[u].scheda.fissi.clone()).ok()) else { return };
        let (prima, magica) = (self.velocita(u), self.ca_magica(u));
        let v = &mut self.unita[u];
        v.ca = v.cond.forma.take().map_or(v.ca, |f| f.ca + magica);
        v.scheda = vera.into();
        let dopo = self.velocita(u);
        if let Some(a) = &mut self.unita[u].az {
            a.mov = (a.mov + dopo - prima).max(0);
        }
        for v in &mut self.unita {
            if v.cond.afferrato == Some(u as u32) {
                v.cond.afferrato = None; // le fauci non ci sono più
            }
        }
        self.scrivi(format!("{} riprende la sua forma.", self.unita[u].nome));
    }
    /// Finito lo scontro tutti tornano in sé.
    pub(crate) fn tutti_in_se(&mut self) {
        for u in 0..self.unita.len() {
            self.riprende_forma(u);
        }
    }
    /// I danni che si prende la bestia. Quando cade, ciò che avanza passa alla forma vera.
    pub(crate) fn sulla_bestia(&mut self, c: usize, n: i32) -> i32 {
        let Some(f) = &mut self.unita[c].cond.forma else { return n };
        let para = f.pf.min(n);
        f.pf -= para;
        if f.pf < 1 {
            self.riprende_forma(c);
        }
        n - para
    }
    /// Il morso del coccodrillo non molla la presa (SRD p. 415).
    pub(crate) fn addenta(&mut self, a: usize, c: usize) {
        let v = &self.unita[c];
        if self.unita[a].cond.forma.as_ref().is_some_and(|f| &*f.id == "coccodrillo") && v.vivo() && v.lato != Lato::C && v.cond.afferrato.is_none() && v.scheda.taglia <= 3 && self.tenuti(a).next().is_none() {
            self.unita[c].cond.afferrato = Some(a as u32);
            self.scrivi(format!("Le fauci si chiudono su {}: non può più muoversi.", self.unita[c].nome));
        }
    }
    /// L'acqua della polla rallenta solo i nemici di chi l'ha fatta nascere.
    pub(crate) fn impaccia(&self, u: usize, q: P) -> bool {
        !self.polle.is_empty() && self.unita[u].lato == Lato::N && self.forma.dentro(q) && self.polle.binary_search(&(self.forma.k(q) as u32)).is_ok()
    }
    fn polla_per(&self, u: usize) -> Option<usize> {
        let v = &self.unita[u];
        if self.polle.is_empty() || !v.vivo() || v.pf >= v.scheda.pf_max {
            return None;
        }
        self.effetti.iter().position(|e| &*e.m.id == "polla" && e.zona.contains(&v.pos) && !e.su.contains(&(u as u32)) && self.unita[e.di as usize].lato == v.lato)
    }
    pub(crate) fn ha_sete(&self, u: usize) -> bool {
        self.polla_per(u).is_some()
    }
    /// La prima volta che un compagno ferito entra nella polla, o ci comincia il turno, recupera 1d4.
    pub(crate) fn disseta(&mut self, u: usize) {
        let Some(i) = self.polla_per(u) else { return };
        self.effetti[i].su.push(u as u32);
        let n = self.rng.dado(4);
        self.scrivi(format!("L’acqua della polla ridà {n} punti ferita a {}.", self.unita[u].nome));
        self.cura(u, n);
    }

    /* ---------- chi gioca da solo ---------- */
    pub(crate) fn decidi_arte(&self, u: usize, n: &[usize]) -> Option<Azione> {
        let (io, az) = (&self.unita[u], self.az(u));
        let (primo, sch) = (*n.first()?, &io.scheda);
        let accanto = |c: usize| dist(io.pos, self.unita[c].pos) <= 1;
        let resta = az.azione > 0 || az.attacchi.unwrap_or(0) > 0;
        let su = |t: &'static str, c: usize| Azione { a: Some(self.unita[c].id.clone()), ..Azione::di_tipo(t) };
        let sa = |id: &str| magia(id).filter(|m| sch.conosce(id) && io.slot_per(m.liv).is_some() && !az.magia_bonus);
        let lancia = |m: &Magia, c: usize| Azione { id: Some(m.id.clone()), ..su("magia", c) };
        if let Some(m) = sa("cura_ferite").filter(|_| az.azione > 0) {
            if let Some(giu) = self.unita.iter().position(|c| c.eroe() && !c.morto() && c.pf <= 0 && dist(c.pos, io.pos) <= 1) {
                return Some(lancia(m, giu));
            }
        }
        match &*sch.doti.classe {
            "bardo" => {
                if az.bonus > 0 && io.ris("ispirazione") > 0 {
                    if sch.via("richiami") && self.impedimento_voce(u, primo).is_none() && self.secondo(u, primo).is_some() {
                        return Some(su("voce_altrove", primo));
                    }
                    // a chi sta già combattendo da vicino serve di più
                    let addosso = |c: &usize| n.iter().any(|v| dist(self.unita[*v].pos, self.unita[*c].pos) <= 1);
                    let buoni = |c: &usize| self.unita[*c].lato == io.lato && self.unita[*c].eroe() && self.impedimento_ispira(u, *c).is_none();
                    let tiene = sch.via("sapienza") && io.ris("ispirazione") < 2;
                    if let Some(c) = (0..self.unita.len()).filter(buoni).filter(|_| !tiene).max_by_key(|c| (addosso(c), self.unita[*c].scheda.mischia)) {
                        return Some(su("ispira", c));
                    }
                }
                if az.azione < 1 {
                    return None;
                }
                if let Some(a) = sa("sonno").and_then(|m| self.assopisce(u, n, m)) {
                    return Some(a);
                }
                if let Some(a) = sa("onda_tonante").and_then(|m| self.su_molti(u, n, m)) {
                    return Some(a);
                }
                let m = sa("risata_incontenibile").filter(|_| self.concentrato(u).is_none())?;
                let c = n.iter().copied().filter(|c| self.unita[*c].pf >= 10 && self.impedimento_magia(u, m, self.unita[*c].pos).is_none() && self.inutile(u, m, *c).is_none()).max_by_key(|c| self.unita[*c].pf)?;
                Some(lancia(m, c))
            }
            "monaco" if az.bonus > 0 => {
                let ki = sch.liv >= 2 && io.ris("ki") > 0;
                if accanto(primo) && !resta && self.colpibile(u, primo).is_none() {
                    if ki && io.pf * 3 <= sch.pf_max && n.iter().filter(|c| accanto(**c)).count() > 1 {
                        return Some(Azione::di_tipo("paziente"));
                    }
                    if ki && io.cond.marziale > 0 {
                        return Some(Azione { id: sch.via("mano_aperta").then(|| "atterra".into()), ..su("raffica", primo) });
                    }
                    return (io.cond.marziale > 1).then(|| su("arti", primo));
                }
                let d = dist(io.pos, self.unita[primo].pos) - 1;
                let corre = az.azione > 0 && ki && !self.fermato(u) && d > az.mov && d <= az.mov + self.velocita(u);
                corre.then(|| Azione { id: Some("scatto".into()), ..Azione::di_tipo("passo_vento") })
            }
            "druido" => {
                let feriti = |c: &usize| self.unita[*c].lato == io.lato && self.unita[*c].vivo() && self.unita[*c].pf * 3 <= self.unita[*c].scheda.pf_max * 2 && dist(self.unita[*c].pos, io.pos) <= A_VOCE;
                if let Some(m) = sch.doti.polla.filter(|m| az.bonus > 0 && !self.soffio_finito(u, m) && self.polle.is_empty()) {
                    let l: Vec<usize> = (0..self.unita.len()).filter(feriti).collect();
                    let intorno = |c: &usize| l.iter().filter(|v| dist(self.unita[**v].pos, self.unita[*c].pos) <= 1).count();
                    if let Some(c) = l.iter().max_by_key(|c| intorno(c)).filter(|c| intorno(c) > 1 && self.impedimento_magia(u, m, self.unita[**c].pos).is_none()) {
                        let q = self.unita[*c].pos;
                        return Some(Azione { id: Some(m.id.clone()), x: Some(q.x), y: Some(q.y), ..Azione::di_tipo("magia") });
                    }
                }
                if az.azione < 1 || io.cond.forma.is_some() {
                    return None;
                }
                let libero = self.concentrato(u).is_none();
                if let Some(a) = sa("intralciare").filter(|_| libero).and_then(|m| self.su_molti(u, n, m)) {
                    return Some(a);
                }
                if let Some(a) = sa("onda_tonante").and_then(|m| self.su_molti(u, n, m)) {
                    return Some(a);
                }
                let forma = if sch.liv >= 4 { "coccodrillo" } else { "lupo" };
                (accanto(primo) && io.ris("forma") > 0 && sch.liv >= 2).then(|| Azione { id: Some(forma.into()), ..Azione::di_tipo("forma") })
            }
            _ => None,
        }
    }
    /// Il sonno sul gruppo di nemici più deboli: almeno due che i dadi addormentano di solito, nessuno dei nostri.
    fn assopisce(&self, u: usize, n: &[usize], m: &'static Magia) -> Option<Azione> {
        let media = m.dado.n * (m.dado.facce + 1) / 2;
        let quanti = |q: P| {
            if self.impedimento_magia(u, m, q).is_some() {
                return 0;
            }
            let l = self.presi(u, false, &self.area(u, m, q, None));
            if l.iter().any(|c| self.unita[*c].lato != Lato::N) {
                return 0;
            }
            let mut pf: Vec<i32> = l.iter().filter(|c| self.unita[**c].vivo() && self.non_si_addormenta(**c).is_none()).map(|c| self.unita[*c].pf).collect();
            pf.sort_unstable();
            let mut restano = media;
            pf.iter().take_while(|p| { restano -= **p; restano >= 0 }).count()
        };
        let (k, q) = n.iter().map(|c| self.unita[*c].pos).map(|q| (quanti(q), q)).reduce(|a, b| if b.0 > a.0 { b } else { a })?;
        (k >= 2).then(|| Azione { id: Some(m.id.clone()), x: Some(q.x), y: Some(q.y), ..Azione::di_tipo("magia") })
    }
}

/* ---------- le forme del druido ---------- */
/// Una delle bestie di `doti.json`.
pub fn forma(id: &str) -> Option<&'static Value> {
    DOTI["forme"].get(id)
}
/// La scheda di chi è trasformato: Intelligenza, Saggezza, Carisma e competenze restano le sue. `fissi` non cambia: è da lì che si torna indietro.
pub(crate) fn bestia(vera: &Scheda, id: &str) -> Option<Scheda> {
    let f = forma(id)?;
    let mut o = vera.fissi.clone();
    for k in ["for", "des", "cos"] {
        o.get_mut("car")?[k] = f["car"][k].clone();
    }
    for k in ["vel", "attacco", "taglia"] {
        o.insert(k.into(), f[k].clone());
    }
    for (k, v) in [("armi", json!([])), ("magie", json!([])), ("natura", json!("bestia")), ("stile", json!("mischia")), ("branco", json!(vero(f.get("branco")))), ("scuro", json!(vera.scuro.max(f["scuro"].as_i64().unwrap_or(0) as i32)))] {
        o.insert(k.into(), v);
    }
    for a in da_lista(&f["comp"]) {
        aggiungi(&mut o, "comp", a);
    }
    let mut s = Scheda::leggi(o).ok()?;
    s.magie = vec![];
    s.fissi = vera.fissi.clone();
    Some(s)
}

/* ---------- far crescere una scheda ---------- */
pub(crate) fn mia(p: &Oggetto) -> bool {
    matches!(classe(p), "bardo" | "monaco" | "druido")
}
fn modif(p: &Oggetto, k: &str) -> i32 {
    modificatore(caratteristica(p, k))
}
fn sotto(p: &Oggetto) -> &str {
    p.get("sottoclasse").and_then(Value::as_str).unwrap_or("")
}
/// Quanti incantesimi può ancora conoscere (bardo, SRD p. 13) o preparare (druido, SRD p. 20).
fn mancano(p: &Oggetto, liv: usize) -> usize {
    let tutti = match classe(p) {
        "bardo" => liv + 3,
        "druido" => (modif(p, "sag") + liv as i32).max(1) as usize + (sotto(p) == "sorgenti") as usize, // uno è sempre pronto e non conta
        _ => 0,
    };
    tutti.saturating_sub(quanti_noti(p, false))
}
fn da_imparare(p: &Oggetto, k: &str) -> Vec<&'static str> {
    da_lista(&DOTI["da_imparare"][k]).filter(|i| !conosce(p, "magie", i)).collect()
}
/// I circoli, da scegliere al livello 2.
fn circoli(p: &Oggetto, liv: usize) -> Vec<Value> {
    if classe(p) != "druido" || liv < 2 || !sotto(p).is_empty() {
        return vec![];
    }
    DOTI["sottoclassi"]["druido"].as_object().into_iter().flatten().map(|(id, c)| json!({"id": id, "nome": c["nome"], "testo": c["testo"]})).collect()
}
pub(crate) fn da_scegliere(p: &Oggetto, liv: usize) -> Value {
    let s = circoli(p, liv);
    json!({"titolo": "Circolo druidico", "manca": "Scegli un circolo.", "quante": !s.is_empty() as i32, "scelte": s, "incantesimi": {"quanti": mancano(p, liv), "elenco": da_imparare(p, classe(p))}})
}
/// La sottoclasse coi suoi tratti e ciò che dà subito.
pub(crate) fn entra(p: &mut Oggetto, id: &str, s: &Value) -> Result<(), String> {
    let c = classe(p).to_string();
    p.insert("sottoclasse".into(), id.into());
    for t in da_lista(&DOTI["sottoclassi"][c.as_str()][id]["tratti"]) {
        aggiungi(p, "tratti", t);
    }
    match id {
        "terra" => {
            let elenco = da_imparare(p, "trucchetti_druido");
            for i in prese(&s["trucchetto"].as_str().map_or(Value::Null, |x| json!([x])), 1, &elenco, true, "i trucchetti")? {
                aggiungi(p, "magie", i);
            }
            metti(p, "naturale", 1);
        }
        "sorgenti" => aggiungi(p, "magie", "purificare_cibo_bevande"),
        "sapienza" | "richiami" => {
            if id == "richiami" && !conosce(p, "comp", "percezione") {
                aggiungi(p, "comp", "percezione");
            }
            let quante = if id == "sapienza" { 3 } else { 2 - conosce(p, "comp", "percezione") as usize };
            let elenco: Vec<&'static str> = ABILITA.keys().map(|k| k.as_str()).filter(|a| !conosce(p, "comp", a)).collect();
            for a in prese(&s["abilita"], quante, &elenco, true, "le abilità")? {
                aggiungi(p, "comp", a);
            }
        }
        _ => {}
    }
    Ok(())
}
/// Circolo e incantesimi di quel livello. Punti ferita, slot e risorse li mette chi chiama.
pub(crate) fn cresce(p: &mut Oggetto, liv: usize, s: &Value, da_solo: bool) -> Result<(), String> {
    let elenco: Vec<&'static str> = if circoli(p, liv).is_empty() { vec![] } else { DOTI["sottoclassi"]["druido"].as_object().into_iter().flatten().map(|(k, _)| k.as_str()).collect() };
    let circolo = prese(&s["scelte"], !elenco.is_empty() as usize, &elenco, da_solo, "i circoli")?;
    let magie = prese(&s["incantesimi"], mancano(p, liv), &da_imparare(p, classe(p)), da_solo, "gli incantesimi")?;
    for m in magie {
        aggiungi(p, "magie", m);
    }
    if let Some(c) = circolo.first() {
        entra(p, c, s)?;
        // l'aveva già preparato: al suo posto ne prepara un altro
        if let Some(m) = da_imparare(p, "druido").first().filter(|_| mancano(p, liv) > 0) {
            aggiungi(p, "magie", m);
        }
    }
    in_ordine(p);
    Ok(())
}
/// Le riserve di un personaggio appena creato.
pub(crate) fn inizia(p: &mut Oggetto) {
    if classe(p) == "bardo" {
        let n = modif(p, "car").max(1);
        metti(p, "ispirazione", n);
    }
}
/// Bardo, monaco e druido al livello 5, per la Palestra. In `avanza`: sottoclasse, incantesimi, trucchetto, abilita, maestria.
pub(crate) fn livello5(p: &Oggetto) -> Result<Value, String> {
    let mut q = p.clone();
    let s = q.remove("avanza").unwrap_or(Value::Null);
    let c = classe(&q).to_string();
    let forte = match c.as_str() {
        "bardo" => "car",
        "monaco" => "des",
        _ => "sag",
    };
    let nano = crate::stirpe::robusto(&q);
    let pf = numero(&q, "pfMax") + 4 * ((numero(&q, "dv") / 2 + 1 + modif(&q, "cos")).max(1) + nano);
    let prima = modif(&q, forte);
    let dopo = (caratteristica(&q, forte) + 2).min(20); // l'aumento del 4° livello
    q["car"][forte] = dopo.into();
    for (k, v) in [("liv", 5), ("pfMax", pf), ("pf", pf)] {
        q.insert(k.into(), v.into());
    }
    for t in da_lista(&DOTI["livello5"][c.as_str()]) {
        aggiungi(&mut q, "tratti", t);
    }
    if c != "monaco" {
        q.insert("slot".into(), json!({"1": 4, "2": 3, "3": 2}));
        let trucchetti = da_imparare(&q, if c == "bardo" { "trucchetti_bardo" } else { "trucchetti_druido" });
        if let Some(i) = trucchetti.first().filter(|_| quanti_noti(&q, true) < 3) {
            aggiungi(&mut q, "magie", i);
        }
    }
    let elenco: Vec<&'static str> = DOTI["sottoclassi"][c.as_str()].as_object().into_iter().flatten().map(|(k, _)| k.as_str()).collect();
    let voluta = s["sottoclasse"].as_str().map_or(Value::Null, |x| json!([x]));
    let scelta = prese(&voluta, 1, &elenco, true, "le sottoclassi")?[0];
    entra(&mut q, scelta, &s)?;
    cresce(&mut q, 5, &json!({"incantesimi": s["incantesimi"]}), true)?;
    match c.as_str() {
        "bardo" => {
            let n = modif(&q, "car").max(1);
            metti(&mut q, "ispirazione", n);
            let sue: Vec<&'static str> = ABILITA.keys().map(|k| k.as_str()).filter(|a| conosce(&q, "comp", a)).collect();
            let l = prese(&s["maestria"], 2, &sue, true, "le abilità della maestria")?;
            let nome = |a: &&str| ABILITA[*a][0].as_str().unwrap_or("").to_string();
            racconta(&mut q, &json!({"nome": "Maestria", "testo": format!("{} e {}: la competenza vale doppio.", nome(&l[0]), nome(&l[1]))}));
            q.insert("maestria".into(), json!(l));
        }
        "monaco" => {
            metti(&mut q, "ki", 5);
            let (ca, vel) = (numero(&q, "ca") + modificatore(dopo) - prima, numero(&q, "vel") + 2);
            for (k, v) in [("ca", ca), ("vel", vel), ("attacchi", 2)] {
                q.insert(k.into(), v.into());
            }
            if let Some(l) = q.get_mut("armi").and_then(Value::as_array_mut) {
                for w in l.iter_mut().filter(|w| **w == "arti_marziali") {
                    *w = json!("arti_marziali_d6");
                }
            }
            q.insert("spente".into(), json!(["colpo_stordente"]));
        }
        _ => metti(&mut q, "forma", 2),
    }
    Ok(Value::Object(q))
}
/// Quello che una scheda in battaglia dice della forma presa: la pagina non conosce le bestie.
pub(crate) fn forma_json(f: &Bestia) -> Value {
    let mut v = forma(&f.id).cloned().unwrap_or(Value::Null);
    (v["id"], v["pfMax"], v["pf"], v["caVera"]) = (json!(f.id), v["pf"].clone(), json!(f.pf), json!(f.ca));
    v
}
