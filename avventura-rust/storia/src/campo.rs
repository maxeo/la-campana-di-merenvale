//! La sera al campo: chi mangia, se si dorme, e che cosa succede a chi non lo fa. I numeri stanno in `regole/dati/difficolta.json`, sotto «viaggi».
use crate::partita::{Fatto, Stato, PESO};
use crate::schede as sk;
use crate::testi::Storia;
use crate::viaggio::FORZATA;
use regole::difficolta::{viaggi, viaggi_di};
use regole::schede::{intero, pf_massimi, vero, Oggetto, Scheda, COS};
use regole::Rng;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Con sei livelli di sfinimento si muore (SRD, sfinimento).
const MORTALE: i32 = 6;

/// La sera, prima di decidere.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Campo {
    /// Quanti mangiano con ciò che si è trovato per strada, e chi l'ha trovato.
    pub trovato: i64,
    pub chi: Option<String>,
}
fn sfinito(p: &Oggetto) -> i32 {
    sk::dentro(p, "ris", "sfinito").unwrap_or(0)
}
fn fortunato(p: &Oggetto) -> bool {
    p.get("stirpe").is_some_and(|s| vero(s.get("fortuna")))
}
/// Dal terzo livello di sfinimento i tiri salvezza hanno svantaggio.
fn svantaggio(p: &Oggetto) -> i32 {
    -((sfinito(p) >= 3) as i32)
}
fn bonus_cos(p: &Oggetto) -> Result<i32, String> {
    Ok(Scheda::leggi(p.clone())?.bonus_ts(COS))
}
/// Un tiro salvezza su Costituzione fuori dalla battaglia.
fn resiste(p: &Oggetto, cd: i32, dadi: &mut Rng) -> Result<bool, String> {
    let v = svantaggio(p);
    let mut r = dadi.d20(v);
    if fortunato(p) {
        regole::stirpe::ritira(dadi, &mut r, v);
    }
    Ok(r.n + bonus_cos(p)? >= cd)
}
/// Quanto è probabile riuscirci, su cento.
fn quanto_resiste(p: &Oggetto, cd: i32) -> Result<i32, String> {
    let b = bonus_cos(p)?;
    let x: f64 = (1..=20).filter(|n| n + b >= cd).map(|n| regole::stirpe::peso(n, svantaggio(p), fortunato(p))).sum();
    Ok((x * 100.0).round() as i32)
}
impl Stato {
    fn sfinimento(&self) -> &'static Value {
        &viaggi_di(&self.difficolta)["sfinimento"]
    }
    /// Il livello più alto a cui un viaggio può portare.
    fn peggio(&self) -> i32 {
        intero(&self.sfinimento()["massimo"]).unwrap_or(MORTALE)
    }
    pub(crate) fn ha_privilegio(&self, che: &str) -> bool {
        let mio = self.io().get("background").and_then(|b| b["privilegio"].as_str()).unwrap_or("");
        viaggi()["privilegi"][che].as_array().is_some_and(|l| l.iter().any(|x| x == mio))
    }
    /// Il gruppo come lo mostra la pagina: allo stremo i punti ferita massimi sono quelli dimezzati.
    pub(crate) fn gruppo_in_vista(&self) -> Vec<Oggetto> {
        let mut l: Vec<Oggetto> = self.tutti().cloned().collect();
        for p in &mut l {
            p.insert("pfMax".into(), pf_massimi(p).into());
            p.remove(crate::fede::SPENTO); // che cosa manca è in `vista.fede`
            if let Some(a) = self.mostra_allineamento(p) {
                p.insert("allineamento".into(), a);
            }
        }
        l
    }
    pub(crate) fn persone(&self) -> i64 {
        self.tutti().count() as i64
    }
    /// Un salvataggio di prima, o chi parte per la prima volta, ha da mangiare per tre giorni.
    pub(crate) fn razioni(&self) -> i64 {
        self.viaggio.razioni.unwrap_or_else(|| viaggi()["cibo"]["in_partenza"].as_i64().unwrap_or(3) * self.persone())
    }
    pub(crate) fn metti_razioni(&mut self, n: i64) {
        self.viaggio.razioni = Some(n.max(0));
    }
    pub(crate) fn costo_razioni(&self, n: i64) -> i64 {
        let c = &viaggi()["cibo"];
        let sconto = if self.ha_privilegio("sconto") { c["sconto"].as_f64().unwrap_or(1.0) } else { 1.0 };
        ((n * c["prezzo"].as_i64().unwrap_or(1)) as f64 * sconto).ceil() as i64
    }
    pub(crate) fn compra_razioni(&mut self, n: i64) -> Fatto {
        if !(1..=99).contains(&n) {
            return Err("Quante razioni?".into());
        }
        let costo = self.costo_razioni(n);
        if self.monete < costo {
            return Err("Non hai abbastanza monete.".into());
        }
        self.monete -= costo;
        self.metti_razioni(self.razioni() + n);
        self.evento(json!({"t": "razioni", "n": n, "costo": costo}));
        Ok(())
    }

    /* ---------- sfinimento ---------- */
    /// Uno o più livelli in più, fino a `fino` al massimo. Restituisce il livello di adesso.
    fn sfinisci(&mut self, id: &str, n: i32, fino: i32) -> i32 {
        let fino = fino.min(self.peggio());
        let Some(p) = self.scheda_mut(id) else { return 0 };
        let ora = sfinito(p);
        let dopo = ora.max((ora + n).min(fino));
        sk::metti(p, "ris", "sfinito", dopo);
        let pf = sk::n(p, "pf").min(pf_massimi(p));
        p.insert("pf".into(), pf.into());
        dopo
    }
    /// Al sesto livello: in «Senza ritorno» si muore, altrimenti si crolla e si resta a un passo.
    fn cede(&mut self, storia: &Storia, id: &str) {
        self.evento(json!({"t": "crolla", "chi": id, "morto": self.senza_ritorno}));
        if !self.senza_ritorno || id == self.protagonista {
            let (morto, mio) = (self.senza_ritorno, id == self.protagonista);
            if let Some(p) = self.scheda_mut(id) {
                sk::metti(p, "ris", "sfinito", MORTALE - 1);
                p.insert("pf".into(), (!morto as i32).into());
            }
            if morto && mio {
                (self.morte, self.finita) = (true, true);
                self.evento(json!({"t": "morte"}));
            }
            return;
        }
        self.automatica(storia, &format!("caduto.{id}"), json!(1));
        self.gruppo.retain(|x| sk::t(x, "id") != id);
        self.temporanei.retain(|x| sk::t(x, "id") != id);
    }
    fn nomi(&self) -> Vec<String> {
        self.tutti().map(|p| sk::t(p, "id").to_string()).collect()
    }
    /// Marcia forzata: per ogni ora oltre l'ottava un tiro salvezza su Costituzione, CD 10 più le ore in più; chi sbaglia si sfinisce (SRD p. 84). Non basta mai a uccidere.
    pub(crate) fn paga_la_marcia(&mut self, giornata: i64) -> Fatto {
        let ore = ((self.viaggio.minuti - giornata) / 60).clamp(0, FORZATA / 60);
        let (mut rng, mut stanchi) = (self.rng, vec![]);
        for id in self.nomi().into_iter().filter(|_| ore > 0) {
            let Some(p) = self.scheda(&id).filter(|p| sk::n(p, "pf") > 0) else { continue };
            let mut persi = 0;
            for ora in 1..=ore as i32 {
                persi += !resiste(p, 10 + ora, &mut rng)? as i32;
            }
            if persi > 0 {
                self.sfinisci(&id, persi, MORTALE - 1);
                stanchi.push(id);
            }
        }
        self.rng = rng;
        if ore > 0 {
            self.evento(json!({"t": "marcia", "ore": ore, "stanchi": stanchi}));
        }
        Ok(())
    }

    /* ---------- cibo ---------- */
    /// Si monta il campo. Chi è più bravo in Sopravvivenza ha cercato da mangiare durante la marcia: basta al massimo per una sera. Chi forza il passo non cerca.
    pub(crate) fn accampa(&self, terreno: &str, forzata: bool) -> Campo {
        let meglio = self.tutti().filter(|p| sk::n(p, "pf") > 0).filter_map(|p| Some((sk::bonus_abilita(p, "sopravvivenza")?, p))).max_by_key(|x| x.0);
        let (Some(cd), Some((bonus, p)), false) = (intero(&viaggi()["cibo"]["cerca"][terreno]), meglio, forzata) else { return Campo::default() };
        let mut dadi = self.dadi(&format!("cibo {}", self.viaggio.giorno));
        // chi sa purificare il cibo tiene anche quello che gli altri buttano
        let aiuto = self.ha_privilegio("cerca") || self.tutti().any(|p| sk::contiene(p, "magie", "purificare_cibo_bevande"));
        if dadi.d20(aiuto as i32).n + bonus < cd {
            return Campo::default();
        }
        let n = (dadi.dado(6) + sk::modif(p, "sag")).max(1) as i64;
        Campo { trovato: n.min(self.persone()), chi: Some(sk::t(p, "id").into()) }
    }
    /// La CD di chi da tante mezze giornate non mangia abbastanza. None: regge ancora.
    fn cd_fame(&self, mezze: i64) -> Option<i32> {
        (mezze >= 2).then(|| intero(&self.sfinimento()["cd"]).unwrap_or(10) + 5 * (mezze as i32 / 2 - 1))
    }
    fn fame_di(&self, id: &str) -> i64 {
        self.viaggio.fame.get(id).copied().unwrap_or(0)
    }
    /// I livelli sicuri di una notte in piedi: di più dalla seconda di fila. Chi per razza riposa senza dormire non paga.
    fn veglia(&self, p: &Oggetto) -> i32 {
        let salta = viaggi()["riposano_senza_dormire"].as_array().is_some_and(|l| l.contains(&json!(sk::chiave(p, "razza"))));
        if salta { 0 } else { intero(&self.sfinimento()["veglia"][self.viaggio.veglie.min(1) as usize]).unwrap_or(1) }
    }
    /// La sera è decisa: si mangia, poi si dorme o si tira dritto. `mangia`: "tutti", "meta" o l'elenco di chi mangia. Restituisce quale testo della sezione «campo» racconta la serata.
    pub(crate) fn passa_la_sera(&mut self, storia: &Storia, campo: &Campo, mangia: &Value, dormi: bool, sicuro: bool) -> Result<Option<&'static str>, String> {
        let tutti = self.nomi();
        let meta = mangia == "meta";
        let sazi: Vec<String> = match mangia {
            Value::Array(l) => tutti.iter().filter(|id| l.contains(&json!(id))).cloned().collect(),
            _ if meta => vec![],
            _ => tutti.clone(),
        };
        let servono = if meta { (tutti.len() as i64 + 1) / 2 } else { sazi.len() as i64 };
        if servono > campo.trovato + self.bacche + self.razioni() {
            return Err("Non c’è da mangiare per tutti: scegliete chi mangia, o dividete.".into());
        }
        let mezze = |st: &Stato, id: &String| if sazi.contains(id) { 0 } else { st.fame_di(id) + if meta { 1 } else { 2 } };
        // nessuno arriva in fondo senza che sia stato detto prima
        let rischia = |id: &&String| {
            let p = self.scheda(id)?;
            let peggio = sfinito(p) + self.cd_fame(mezze(self, id)).is_some() as i32 + if dormi { 0 } else { self.veglia(p) };
            (peggio >= MORTALE && self.peggio() >= MORTALE).then(|| sk::t(p, "nome").to_string())
        };
        if let Some(nome) = tutti.iter().find_map(|id| rischia(&id)).filter(|_| !sicuro) {
            return Err(format!("{nome} è allo stremo: così può {}. Se volete farlo lo stesso, confermate.", if self.senza_ritorno { "morire" } else { "crollare" }));
        }
        // prima ciò che si è trovato, poi le bacche, che domani non valgono più, poi le razioni
        let resta = (servono - campo.trovato).max(0);
        let bacche = resta.min(self.bacche);
        self.bacche -= bacche;
        self.metti_razioni(self.razioni() - (resta - bacche));
        let mut digiuni = vec![];
        for id in &tutti {
            let h = mezze(self, id);
            if h == 0 {
                self.viaggio.fame.remove(id);
                continue;
            }
            self.viaggio.fame.insert(id.clone(), h);
            let regge = match (self.cd_fame(h), self.scheda(id)) {
                (Some(cd), Some(p)) => resiste(p, cd, &mut self.dadi(&format!("fame {} {id}", self.viaggio.giorno)))?,
                _ => true,
            };
            let ora = if regge { self.scheda(id).map_or(0, sfinito) } else { self.sfinisci(id, 1, MORTALE) };
            digiuni.push(json!({"id": id, "regge": regge, "stremo": ora}));
        }
        self.evento(json!({"t": "pasto", "mangiano": if meta { 0 } else { sazi.len() }, "meta": meta, "digiuni": digiuni, "razioni": self.razioni()}));
        let mut racconto = match () {
            _ if meta => Some("mezza_razione"),
            _ if digiuni.is_empty() => Some("cena"),
            _ if digiuni.iter().any(|d| d["regge"] == false) => Some("digiuno_cede"),
            _ => (!sazi.is_empty()).then_some("digiuno_regge"), // se non mangia nessuno non c'è una cena da guardare
        };
        if !dormi {
            let mut stanchi = vec![];
            for id in &tutti {
                let n = self.scheda(id).map_or(0, |p| self.veglia(p));
                if n > 0 {
                    self.sfinisci(id, n, MORTALE);
                    stanchi.push(id.clone());
                }
            }
            self.viaggio.veglie += 1;
            racconto = Some(if self.viaggio.veglie > 1 && !stanchi.is_empty() { "seconda_veglia" } else { "veglia" });
            self.evento(json!({"t": "veglia", "stanchi": stanchi}));
        }
        for id in &tutti {
            if self.scheda(id).is_some_and(|p| sfinito(p) >= MORTALE) {
                self.cede(storia, id);
                racconto = None;
            }
        }
        Ok(racconto)
    }

    /* ---------- sonno ---------- */
    pub(crate) fn giorno_nuovo(&mut self, giorno: i64) {
        let v = &mut self.viaggio;
        (v.giorno, v.minuti, v.oggi, v.svegli) = (giorno, 0, 0, 0);
    }
    /// In un paese, o quando la storia fa passare i giorni, si mangia e si dorme.
    pub(crate) fn sazi_e_riposati(&mut self) {
        self.viaggio.fame.clear();
        self.viaggio.veglie = 0;
    }
    pub(crate) fn in_locanda(&mut self) {
        self.sazi_e_riposati();
        self.riposa("lungo");
        self.giorno_nuovo(self.viaggio.giorno + 1);
    }
    /// Le caratteristiche che adesso pesano, come le segna l'effetto «peso».
    pub(crate) fn pesi(&self) -> Vec<String> {
        self.altro.keys().filter(|k| k.starts_with(PESO)).cloned().collect()
    }
    /// Finisce una notte all'aperto. Svegliati una volta si torna a dormire e il riposo vale; da due in su non è più un riposo lungo, ma non sfinisce.
    pub(crate) fn alba(&mut self, in_piedi: bool) {
        if !in_piedi {
            self.viaggio.veglie = 0;
            // chi si è fatto male stanotte si sveglia ancora dolorante
            let nuovi: Vec<String> = self.pesi().into_iter().filter(|k| !self.viaggio.pesi.contains(k)).collect();
            self.riposa(if self.viaggio.svegli < 2 { "lungo" } else { "breve" });
            self.altro.extend(nuovi.into_iter().map(|k| (k, json!(1))));
        }
        self.giorno_nuovo(self.viaggio.giorno + 1);
        self.viaggio.minuti = std::mem::take(&mut self.viaggio.ritardo);
    }
    /// Il livello di sfinimento di ognuno dopo un riposo lungo: uno in meno, ma non a digiuno.
    pub(crate) fn dopo_il_sonno(&self, p: &Oggetto) -> i32 {
        if self.fame_di(sk::t(p, "id")) > 0 { sfinito(p) } else { (sfinito(p) - 1).max(0) }
    }

    /* ---------- vista ---------- */
    /// Tutto ciò che serve per decidere la sera, con le conseguenze già contate.
    pub(crate) fn vista_campo(&self, campo: &Campo) -> Result<Value, String> {
        let mut l = vec![];
        for p in self.tutti() {
            let id = sk::t(p, "id");
            let salta = |piu: i64| -> Result<Value, String> {
                let cd = self.cd_fame(self.fame_di(id) + piu);
                Ok(json!({"cd": cd, "riesce": cd.map(|cd| quanto_resiste(p, cd)).transpose()?}))
            };
            l.push(json!({"id": id, "nome": sk::t(p, "nome"), "fame": self.fame_di(id), "stremo": sfinito(p), "digiuno": salta(2)?, "meta": salta(1)?, "veglia": self.veglia(p)}));
        }
        let trovato = campo.chi.as_ref().map(|c| json!({"n": campo.trovato, "chi": self.scheda(c).map_or("", |p| sk::t(p, "nome"))}));
        Ok(json!({"trovato": trovato, "cibo": campo.trovato + self.bacche + self.razioni(), "persone": l, "massimo": self.peggio(), "muore": self.senza_ritorno}))
    }
}
