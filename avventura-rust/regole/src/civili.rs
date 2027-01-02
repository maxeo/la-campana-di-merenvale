//! I civili di uno scontro: chi si ferisce, chi si porta via, chi resta, e come ci si è avvicinati alla vasca.
//! Ogni civile è una persona sola, con la sua casella: il primo colpo lo ferisce (`ferita`), il secondo lo uccide (`morto` e `via`).
//! Di chi è figlio (`figlio_di`, nei dati della mappa) lo sa solo la storia: nello scontro non cambia niente.
use crate::azioni::no;
use crate::griglia::{dist, P};
use crate::catalogo::mappe;
use crate::schede::Testo;
use crate::stato::*;
use crate::Esito;
use serde_json::{json, Map, Value};

/// Quanto un nemico preferisce un combattente a un civile alla stessa distanza, se il livello di difficoltà non dice altro.
const RITEGNO: f64 = 0.6;
/// Fino a che round gli annegati vanno verso chi ha gridato.
const RICHIAMO: i32 = 1;
/// A quanti civili basta la voce.
const SENTONO: usize = 2;

/// Come è andata a una persona.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sorte {
    pub id: Testo,
    /// «salva», «ferita» o «morta».
    pub come: &'static str,
    /// Per un bambino, l'adulto della sua famiglia.
    pub figlio_di: Option<&'static str>,
}
fn grande(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |p| p.to_uppercase().chain(c).collect())
}
/// Chi esce dalla vasca sente la voce e si fa sorprendere; chi sta in un `gruppo` suo è già fra i banchi e non ci casca.
fn della_vasca(u: &Unita) -> bool {
    u.lato == Lato::N && u.gruppo.is_none()
}

impl Battaglia {
    /// Ciò che la mappa di questo scontro dice di sé: vale anche per gli scontri salvati quando non c'era.
    pub(crate) fn della_mappa(&self, k: &str) -> Option<&'static Value> {
        mappe().get(self.id.as_deref()?)?.get(k)
    }
    /// Una frase della mappa, sotto `testi`.
    pub(crate) fn testo_mappa(&self, k: &str, riserva: &str) -> String {
        self.della_mappa("testi").and_then(|t| t[k].as_str()).unwrap_or(riserva).into()
    }
    /// Un testo del civile, dai dati della mappa: vale anche per gli scontri salvati quando non c'era.
    fn del_civile(&self, c: usize, k: &str) -> Option<&'static str> {
        self.della_mappa("civili")?.as_array()?.iter().find(|x| x["id"] == *self.unita[c].id)?[k].as_str()
    }
    fn civili(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.unita.len()).filter(|c| self.unita[*c].lato == Lato::C)
    }
    /// Un colpo a un civile, qualunque sia il danno.
    pub(crate) fn colpisce_civile(&mut self, c: usize, n: i32) {
        self.ev.push(Evento::Danno { id: self.unita[c].id.clone(), n });
        self.peggiora(c);
        self.conta_civili();
    }
    /// Il passo dopo: ferito, poi morto.
    fn peggiora(&mut self, c: usize) {
        let nome = grande(&self.unita[c].nome);
        let muore = self.unita[c].ferita == Some(true);
        let (passo, riserva) = if muore { ("morto", "non respira più.") } else { ("ferito", "ha preso un colpo.") };
        let testo = self.del_civile(c, passo).map_or_else(|| format!("{nome} {riserva}"), String::from);
        self.unita[c].ferita = Some(true);
        if muore {
            self.libera_casella(c);
            self.unita[c].via = Some(true);
            self.unita[c].morto = Some(true);
            self.ev.push(Evento::Cade { id: self.unita[c].id.clone() });
        }
        self.scrivi(testo);
    }
    /// Costa l'azione bonus; chi l'ha già usata può spendere l'azione.
    pub(crate) fn mette_in_salvo(&mut self, u: usize, c: usize) -> Esito {
        if dist(self.unita[u].pos, self.unita[c].pos) > 1 {
            return no("Devi essere accanto.");
        }
        let bonus = self.salva_con_bonus(u);
        if !bonus {
            self.serve_azione(u)?;
        }
        if self.solo_prova {
            return Ok(());
        }
        self.spendi_mano(u, bonus);
        self.porta_via(u, c);
        self.ev.push(Evento::Salva { id: self.unita[c].id.clone() });
        self.scrivi(format!("{} mette in salvo {}.", self.unita[u].nome, self.unita[c].nome));
        Ok(())
    }
    pub fn salva_con_bonus(&self, u: usize) -> bool {
        self.unita[u].az.as_ref().is_some_and(|a| a.bonus > 0)
    }
    fn porta_via(&mut self, u: usize, c: usize) {
        self.libera_casella(c);
        self.unita[c].via = Some(true);
        self.unita[c].salva = Some(true);
        let (id, chi) = (self.unita[c].id.to_string(), self.unita[u].id.to_string());
        let tabella = self.segni.entry("chi").or_insert_with(|| Value::Object(Map::new()));
        if let Some(t) = tabella.as_object_mut() {
            t.insert(id, chi.into());
        }
        self.conta_civili();
    }
    /// Come sta adesso ognuno, portato via o no.
    pub fn sorti(&self) -> Vec<Sorte> {
        self.civili()
            .map(|c| {
                let u = &self.unita[c];
                let come = if u.morto() { "morta" } else if u.ferita == Some(true) { "ferita" } else { "salva" };
                Sorte { id: u.id.clone(), come, figlio_di: self.del_civile(c, "figlio_di") }
            })
            .collect()
    }
    /// I segni `salve`, `ferite` e `morti`, su tutte le persone. A scontro aperto è salvo solo chi è già stato portato via.
    fn conta_civili(&mut self) {
        let finita = self.esito.is_some();
        let (mut salve, mut ferite, mut morti) = (0, 0, 0);
        for s in self.sorti() {
            match s.come {
                "salva" => salve += (finita || self.trova(&s.id).is_some_and(|c| self.unita[c].via())) as i32,
                "ferita" => ferite += 1,
                _ => morti += 1,
            }
        }
        for (k, n) in [("salve", salve), ("ferite", ferite), ("morti", morti)] {
            if n > 0 || self.segni.contains_key(k) {
                self.segni.insert(k.into(), n.into());
            }
        }
    }
    /// A scontro finito chi è in piazza è salvo; se si è perso, chi era ferito muore. Vale una volta sola.
    pub fn chiudi_civili(&mut self) {
        if self.esito.is_none() || self.altro.contains_key("piazza_chiusa") || self.civili().next().is_none() {
            return;
        }
        self.altro.insert("piazza_chiusa".into(), true.into());
        if self.esito.as_deref() == Some("persa") {
            for c in self.civili().filter(|c| !self.unita[*c].via() && self.unita[*c].ferita == Some(true)).collect::<Vec<_>>() {
                self.peggiora(c);
            }
        }
        self.conta_civili();
    }

    /* ---------- l'avvicinamento ---------- */
    /// Che cosa cambia prima dell'iniziativa: chi ha gridato, chi ha contato i rimasti, chi ha messo mano alle armi; e la rete di Tessa.
    pub(crate) fn si_avvicina(&mut self, def: &Definizione) {
        // chi è più vicino alla vasca: lo dicono gli annegati che ne escono
        let vasca: Vec<P> = self.unita.iter().filter(|u| della_vasca(u)).map(|u| u.pos).collect();
        let mut esposti: Vec<usize> = self.civili().collect();
        esposti.sort_by_key(|c| vasca.iter().map(|q| dist(*q, self.unita[*c].pos)).min());
        let io = self.unita[0].nome.clone();
        match def.primo.as_deref() {
            Some("voce") => {
                let fuori: Vec<usize> = esposti.into_iter().take(SENTONO).collect();
                for c in &fuori {
                    self.porta_via(0, *c);
                }
                let nomi: Vec<&str> = fuori.iter().map(|c| &*self.unita[*c].nome).collect();
                let detto = self.testo_mappa("voce", "La voce di {io} arriva in tempo: {nomi} sono già lontano.").replace("{io}", &io).replace("{nomi}", &nomi.join(" e "));
                self.altro.insert("richiamo".into(), (*self.unita[0].id).into());
                self.scrivi(detto);
            }
            Some("conto") => {
                let compagni: Vec<usize> = (1..self.unita.len()).filter(|i| self.unita[*i].eroe()).collect();
                let coppie: Vec<(usize, usize)> = compagni.into_iter().zip(esposti).collect();
                for (u, c) in &coppie {
                    self.accosta(*u, self.unita[*c].pos);
                }
                if !coppie.is_empty() {
                    let detto = self.testo_mappa("conto", "{io} ha contato chi è rimasto indietro.").replace("{io}", &io);
                    self.scrivi(detto);
                }
            }
            Some("armi") => {
                let fermi: Vec<Value> = self.unita.iter().filter(|u| della_vasca(u)).map(|u| json!(&*u.id)).collect();
                self.altro.insert("sorpresi".into(), fermi.into());
                let detto = self.testo_mappa("armi", "{io} ha già le armi in mano.").replace("{io}", &io);
                self.scrivi(detto);
            }
            _ => {}
        }
        if def.rete_subito {
            self.rete_di_tessa();
        }
    }
    /// Sposta qualcuno accanto a un punto, il più lontano possibile dai nemici.
    fn accosta(&mut self, u: usize, q: P) {
        let nemici: Vec<P> = self.nemici(u).map(|n| self.unita[n].pos).collect();
        let lontano = |p: &P| nemici.iter().map(|n| dist(*p, *n)).min().unwrap_or(0);
        let posti = self.posti_liberi(q, 9);
        let Some(p) = posti.into_iter().filter(|p| dist(*p, q) <= 1 && self.in_vista(*p, q)).max_by_key(lontano) else { return };
        self.libera_casella(u);
        self.unita[u].pos = p;
        self.occupa_casella(u);
    }
    /// `rete_di`: chi l'ha aiutata prima se la ritrova accanto: la rete è una sola, e dopo non torna.
    fn rete_di_tessa(&mut self) {
        let Some(chi) = self.della_mappa("rete_di").and_then(Value::as_str) else { return };
        let Some(t) = self.trova(chi).filter(|t| self.unita[*t].lato == Lato::C && self.unita[*t].vivo()) else { return };
        let qui = self.unita[t].pos;
        let Some(n) = (0..self.unita.len()).filter(|i| self.unita[*i].lato == Lato::N && self.unita[*i].vivo()).min_by_key(|i| dist(self.unita[*i].pos, qui)) else { return };
        self.rete = false;
        self.segni.insert("rete".into(), 1.into());
        self.unita[n].cond.trattenuto = true;
        self.ev.push(Evento::Rete { id: self.unita[n].id.clone() });
        let detto = self.testo_mappa("rete_subito", "Qualcuno getta una rete su {}.").replace("{}", &self.unita[n].nome);
        self.scrivi(detto);
    }
    /// Nel primo turno chi è stato sorpreso non agisce.
    pub(crate) fn sorpreso(&self, u: usize) -> bool {
        self.round <= 1 && self.altro.get("sorpresi").and_then(Value::as_array).is_some_and(|l| l.iter().any(|x| *x == *self.unita[u].id))
    }
    /// Chi ha gridato, finché gli annegati lo cercano.
    pub(crate) fn richiamo(&self, u: usize) -> Option<usize> {
        let chi = self.altro.get("richiamo").filter(|_| self.round <= RICHIAMO && della_vasca(&self.unita[u]))?.as_str()?;
        self.trova(chi).filter(|c| self.unita[*c].vivo())
    }
    pub(crate) fn ritegno(&self) -> f64 {
        self.altro.get("difficolta").and_then(|d| d["civili"].as_f64()).unwrap_or(RITEGNO)
    }

    /* ---------- i compagni da soli ---------- */
    /// Un nemico può raggiungerlo nel suo prossimo turno?
    fn in_pericolo(&self, c: usize) -> bool {
        let q = self.unita[c].pos;
        self.unita.iter().enumerate().any(|(i, n)| n.lato == Lato::N && n.vivo() && !self.fermato(i) && dist(n.pos, q) <= self.velocita(i) + 1)
    }
    /// È il più vicino fra i compagni in piedi, prima chi non ha nemici addosso? Verso un ferito lontano ne parte uno solo.
    fn tocca_a_lui(&self, u: usize, q: P) -> bool {
        let quanto = |i: usize| (self.nemici(i).any(|n| dist(self.unita[n].pos, self.unita[i].pos) <= 1), dist(self.unita[i].pos, q), i);
        (0..self.unita.len()).filter(|i| self.unita[*i].eroe() && self.unita[*i].vivo()).all(|i| quanto(u) <= quanto(i))
    }
    /// Il civile da portare via adesso, e come. Prima i feriti in pericolo. `n`: i nemici che vede, dal più vicino.
    pub(crate) fn soccorre(&self, u: usize, n: &[usize], svelto: bool) -> Option<Azione> {
        let (bonus, azione) = (self.salva_con_bonus(u), self.az(u).azione > 0);
        if !bonus && !azione {
            return None;
        }
        let io = &self.unita[u];
        let mut l: Vec<(i32, i32, usize)> = self
            .civili()
            .filter(|c| !self.unita[*c].via())
            .map(|c| {
                let urgenza = match (self.in_pericolo(c), self.unita[c].ferita == Some(true)) {
                    (true, true) => 0,
                    (true, false) => 1,
                    (false, true) => 2,
                    _ => 3,
                };
                (urgenza, dist(io.pos, self.unita[c].pos), c)
            })
            .collect();
        l.sort_unstable();
        // un'azione intera solo se serve davvero, o se non c'è nessuno da combattere
        l.retain(|(urgenza, ..)| bonus || n.is_empty() || *urgenza == 0 || svelto && *urgenza == 1);
        let preso = n.first().is_some_and(|c| dist(io.pos, self.unita[*c].pos) <= 1) && !io.cond.disimpegno;
        for (urgenza, d, c) in l {
            let q = self.unita[c].pos;
            if d <= 1 {
                return Some(Azione { a: Some(self.unita[c].id.clone()), ..Azione::di_tipo("usa") });
            }
            // voltare le spalle a un nemico costa un colpo: solo per un ferito, e se si regge
            if preso && (urgenza > 0 || io.pf * 2 <= io.scheda.pf_max) {
                continue;
            }
            if let Some(p) = self.passo_verso(u, q, 1).filter(|p| dist(*p, q) <= 1 || n.is_empty() || urgenza == 0 && self.tocca_a_lui(u, q)) {
                return Some(Azione { x: Some(p.x), y: Some(p.y), ..Azione::di_tipo("muovi") });
            }
        }
        None
    }
}
