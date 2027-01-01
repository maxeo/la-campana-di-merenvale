//! Le doti delle classi e delle razze che non sono incantesimi comuni: il warlock (patto, patroni, suppliche, dono), il soffio del
//! dragonide e l'accesso a quelle di `mestieri.rs` (barbaro, ranger, stregone). Nei file comuni ci sono solo gli agganci. Le pagine sono quelle della SRD 5.1 italiana.
use crate::colpi::probabilita_media;
use crate::griglia::P;
use crate::schede::{magia, magia_da, modificatore, num, testo, testi, Arma, Genere, Magia, Oggetto, Scheda, Testo, COS, MAGIE};
use crate::stato::*;
use serde_json::{json, Map, Value};
use std::sync::LazyLock;

/// Draghi, patroni, suppliche e doni: nomi e testi li legge anche la pagina.
pub static DOTI: LazyLock<Oggetto> = LazyLock::new(|| serde_json::from_str(include_str!("../dati/doti.json")).expect("doti.json"));
/// I dieci soffi, uno per drago, nel formato di magie.json (SRD p. 5). Non sono incantesimi: per questo non stanno in MAGIE.
pub static SOFFI_DATI: LazyLock<Oggetto> = LazyLock::new(|| {
    let uno = |(id, d): (&String, &Value)| {
        let v = json!({"nome": "Arma a soffio", "liv": 0, "tempo": "azione", "genere": "area", "forma": d["forma"], "lungo": if d["forma"] == "linea" { 6 } else { 3 },
            "ts": d["ts"], "dado": "2d6", "meta": true, "tipo": d["tipo"], "pagina": 5, "uso": "battaglia", "soffio": true, "testo": d["tratti"][1]});
        (format!("soffio_{id}"), v)
    };
    // la Mano di luce degli aasimar dell'alba: si usa come un incantesimo e non lo è
    let luce = json!({"nome": "Mano di luce", "liv": 0, "tempo": "azione", "genere": "cura", "chi": "amici", "gittata": 1, "dado": "1d8", "tipo": "radioso", "uso": "battaglia", "fuori": true, "testo": "Tocchi qualcuno e gli ridai 1d8 punti ferita, più 1 per livello. Una volta per riposo lungo."});
    voci("draghi").map(uno).chain(voci("polla").map(|(id, v)| (id.clone(), v.clone()))).chain([("mano_luce".to_string(), luce)]).chain(voci("incanalare").map(|(id, v)| (id.clone(), v.clone()))).collect()
});
pub static SOFFI: LazyLock<Vec<Magia>> = LazyLock::new(|| SOFFI_DATI.iter().map(|(id, v)| magia_da(id, v).expect("doti.json")).collect());

fn voci(k: &str) -> impl Iterator<Item = (&'static String, &'static Value)> {
    DOTI[k].as_object().into_iter().flatten()
}
fn ids(v: &Value) -> impl Iterator<Item = &str> {
    v.as_array().into_iter().flatten().filter_map(Value::as_str)
}
pub(crate) fn da_lista(v: &'static Value) -> impl Iterator<Item = &'static str> {
    v.as_array().into_iter().flatten().filter_map(Value::as_str)
}
/// Una voce di un elenco di `doti.json`, cercata per id.
pub(crate) fn voce(k: &str, id: &str) -> &'static Value {
    DOTI[k].as_array().into_iter().flatten().find(|x| x["id"] == id).unwrap_or(&Value::Null)
}
pub fn supplica(id: &str) -> Option<&'static Value> {
    DOTI["suppliche"].as_array()?.iter().find(|s| s["id"] == id)
}
pub(crate) fn soffio(m: &Magia) -> bool {
    m.id.starts_with("soffio_")
}

/// Ciò che una scheda ha in più: si legge una volta e in battaglia non cambia.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Doti {
    /// Livello degli slot del patto, 0 se non ne ha. Quanti ne restano sta in `ris.patto`, separato da `slot`.
    pub patto: i32,
    pub patrono: Testo,
    pub suppliche: Vec<Testo>,
    /// L'arma del patto.
    pub lama: Testo,
    pub soffio: Option<&'static Magia>,
    /// Barbaro, ranger, stregone: la classe, l'origine o la sottoclasse, lo stile di combattimento, le opzioni di metamagia.
    pub classe: Testo,
    pub sottoclasse: Testo,
    pub stile: Testo,
    pub metamagia: Vec<Testo>,
    /// La polla del Circolo delle Sorgenti: si comanda come un incantesimo.
    pub polla: Option<&'static Magia>,
}
impl Doti {
    pub(crate) fn leggi(o: &Oggetto) -> Result<Doti, String> {
        let parola = |k| testo(o, k).map(Option::unwrap_or_default);
        let drago = parola("drago")?;
        Ok(Doti {
            patto: num(o, "patto")?.unwrap_or(0).clamp(0, 5),
            patrono: parola("patrono")?,
            suppliche: testi(o, "suppliche")?,
            lama: parola("lama")?,
            soffio: if drago.is_empty() { None } else { Some(magia(&format!("soffio_{drago}")).ok_or("Drago sconosciuto.")?) },
            classe: crate::mestieri::classe(o).into(),
            sottoclasse: parola("sottoclasse")?,
            stile: parola("stileCombattimento")?,
            metamagia: testi(o, "metamagia")?,
            polla: if o.get("sottoclasse").is_some_and(|s| s == "sorgenti") { magia("polla") } else { None },
        })
    }
    pub fn ha(&self, supplica: &str) -> bool {
        self.suppliche.iter().any(|s| &**s == supplica)
    }
    /// Lo lancia quando vuole su di sé, senza slot (SRD pp. 56-58).
    pub fn gratis(&self, magia: &str) -> bool {
        self.suppliche.iter().any(|s| supplica(s).is_some_and(|s| s["gratis"] == magia))
    }
    /// Ciò che parte da solo e si può spegnere, come una reazione.
    pub fn interruttori(&self) -> impl Iterator<Item = &'static str> + '_ {
        let s = &*self.sottoclasse;
        let opzioni = ["rapido", "potenziato", "preciso", "distante"].map(|m| (m, self.metamagia.iter().any(|x| &**x == m)));
        [
            ("conto_aperto", &*self.patrono == "creditore"),
            ("deflagrazione_respingente", self.ha("deflagrazione_respingente")),
            ("frenesia", s == "berserker"),
            ("risacca", s == "risacca"),
            ("voce_bronzo", s == "rintocco"),
            ("rimbombo", s == "rintocco"),
        ]
        .into_iter()
        .chain(opzioni)
        .filter(|i| i.1)
        .map(|i| i.0)
    }
}
impl Scheda {
    /// La difficoltà del soffio viene dalla Costituzione, quella degli incantesimi da chi li lancia.
    pub fn cd_di(&self, m: &Magia) -> i32 {
        if soffio(m) { 8 + self.modif(COS) + self.competenza() } else { self.cd() }
    }
    /// I danni in più di ogni raggio: Deflagrazione agonizzante (SRD p. 56).
    pub(crate) fn danno_in_piu(&self, m: &Magia) -> i32 {
        if &*m.id == "arma_spirituale" {
            return self.modif(self.inc_car);
        }
        if &*m.id == "deflagrazione_occulta" && self.doti.ha("deflagrazione_agonizzante") { self.modif(self.inc_car).max(0) } else { 0 }
    }
    /// Quanti punti ferita temporanei danno i patroni.
    fn dono_patrono(&self) -> i32 {
        (self.modif(self.inc_car) + self.liv).max(1)
    }
}

impl Battaglia {
    /* ---------- lanciare ---------- */
    /// Perché questa dote non si può usare così, oppure None.
    pub(crate) fn vieta_dote(&self, u: usize, m: &Magia, c: usize) -> Option<&'static str> {
        if m.genere == Genere::Armatura && self.unita[c].scheda.pelle_dura() {
            return Some("La sua difesa è già buona così.");
        }
        (c != u && self.unita[u].scheda.doti.gratis(&m.id)).then_some("Puoi lanciarlo solo su di te.")
    }
    pub(crate) fn soffio_finito(&self, u: usize, m: &Magia) -> bool {
        soffio(m) && self.unita[u].ris("soffio") < 1 || &*m.id == "polla" && self.unita[u].ris("forma") < 1 || &*m.id == "mano_luce" && self.unita[u].ris("mano_luce") < 1 || crate::terzo::incanalata(m) && self.unita[u].ris("incanalare") < 1
    }
    /// Segna ciò che si consuma lanciando senza slot.
    pub(crate) fn paga_dote(&mut self, u: usize, m: &Magia) {
        if soffio(m) {
            self.unita[u].metti_ris("soffio", 0);
        } else if &*m.id == "polla" {
            let n = self.unita[u].ris("forma") - 1;
            self.unita[u].metti_ris("forma", n);
        } else if crate::terzo::incanalata(m) {
            self.unita[u].metti_ris("incanalare", 0);
        } else if &*m.id == "mano_luce" {
            self.unita[u].metti_ris("mano_luce", 0);
        } else if m.liv > 0 && !m.bonus {
            self.az_mut(u).magia_piena = true; // senza slot è comunque un incantesimo vero (SRD p. 116)
        }
    }
    pub(crate) fn spende_patto(&mut self, u: usize, liv: i32) -> bool {
        let n = self.unita[u].ris("patto");
        let si = self.unita[u].scheda.doti.patto == liv && n > 0;
        if si {
            self.unita[u].metti_ris("patto", n - 1);
        }
        si
    }

    /* ---------- dopo un colpo ---------- */
    pub(crate) fn temporanei(&mut self, u: usize, n: i32, perche: &str) {
        if self.unita[u].vivo() && self.unita[u].temp.unwrap_or(0) < n {
            self.unita[u].temp = Some(n); // non si sommano: resta il numero più alto (SRD p. 113)
            self.scrivi(format!("{}, {perche}: {n} punti ferita temporanei.", self.unita[u].nome));
        }
    }
    /// Benedizione dell'oscuro (SRD p. 58): `u` ha appena ferito `c`.
    pub(crate) fn abbatte(&mut self, u: usize, c: usize) {
        let lato = self.unita[c].lato; // i civili non contano, e chi è caduto non è più fra i nemici
        if self.unita[c].pf <= 0 && lato != self.unita[u].lato && lato != Lato::C && &*self.unita[u].scheda.doti.patrono == "immondo" {
            self.temporanei(u, self.unita[u].scheda.dono_patrono(), "Benedizione dell’oscuro");
        }
    }
    /// Deflagrazione respingente: due caselle in linea retta, senza tiro salvezza (SRD p. 56).
    pub(crate) fn respinge(&mut self, a: usize, c: usize, m: &Magia) {
        let u = &self.unita[a];
        if &*m.id == "deflagrazione_occulta" && u.scheda.doti.ha("deflagrazione_respingente") && !self.spento(a, "deflagrazione_respingente") && self.unita[c].vivo() {
            self.spingi(c, u.pos, 2);
        }
    }
    pub(crate) fn spento(&self, u: usize, id: &str) -> bool {
        self.unita[u].spente.iter().any(|s| &**s == id)
    }
    /// Conto aperto: chi colpisce il warlock finisce in debito. Un debitore alla volta.
    pub(crate) fn apre_conto(&mut self, u: usize, da: usize) {
        let v = &self.unita[u];
        if &*v.scheda.doti.patrono != "creditore" || v.ris("conto") < 1 || v.reaz.unwrap_or(0) < 1 || self.spento(u, "conto_aperto") || self.incapacitato(u) {
            return;
        }
        let q = self.unita[da].pos;
        if !v.vivo() || !self.unita[da].vivo() || !self.nemico_di(u, da) || crate::dist(v.pos, q) > 12 || !self.vede(u, q) {
            return;
        }
        let n = v.ris("conto") - 1;
        self.unita[u].metti_ris("conto", n);
        self.unita[u].reaz = Some(0);
        for v in &mut self.unita {
            v.cond.debito = v.cond.debito.filter(|d| d.di != u as u32);
        }
        // `r` è l'ultimo round in cui la fine del turno del warlock non chiude il conto
        self.unita[da].cond.debito = Some(Segnato { di: u as u32, r: self.prossimo_turno(u) - 1 });
        self.scrivi(format!("{} apre un conto: {} è in debito.", self.unita[u].nome, self.unita[da].nome));
    }
    /// Il primo tiro per colpire contro chi è in debito chiude il conto.
    pub(crate) fn salda(&mut self, c: usize, a_segno: bool) {
        if let Some(d) = self.unita[c].cond.debito.take().filter(|_| a_segno) {
            let u = d.di as usize;
            self.temporanei(u, self.unita[u].scheda.dono_patrono(), "conto saldato");
        }
    }
    /// Accende o spegne una dote. Falso se non ce l'ha.
    pub(crate) fn accendi_dote(&mut self, u: usize, id: &str) -> bool {
        let Some(id) = self.interruttori(u).into_iter().find(|i| *i == id) else { return false };
        if !self.solo_prova {
            let l = &mut self.unita[u].spente;
            if l.iter().any(|s| &**s == id) { l.retain(|s| &**s != id) } else { l.push(id.into()) }
        }
        true
    }

    /* ---------- chi gioca da solo ---------- */
    /// Quanti nemici prende un'area, zero se ci finirebbe dentro qualcuno della squadra.
    fn presi_bene(&self, u: usize, m: &'static Magia, q: P) -> usize {
        if self.impedimento_magia(u, m, q).is_some() {
            return 0;
        }
        let l = self.presi(u, m.forma.is_some_and(crate::schede::Sagoma::da_chi_lancia), &self.area(u, m, q, None));
        let vale = |c: &&usize| self.unita[**c].vivo() && !self.unita[**c].scheda.immune.contains(&m.tipo);
        if l.iter().all(|c| self.unita[*c].lato == Lato::N) { l.iter().filter(vale).count() } else { 0 }
    }
    /// Un incantesimo ad area sul nemico attorno a cui ne prende di più: vale la pena se sono almeno due, senza nessuno dei nostri.
    pub(crate) fn su_molti(&self, u: usize, n: &[usize], m: &'static Magia) -> Option<Azione> {
        let (quanti, c) = n.iter().map(|c| (self.presi_bene(u, m, self.unita[*c].pos), *c)).reduce(|a, b| if b.0 > a.0 { b } else { a })?;
        let q = self.unita[c].pos;
        (quanti >= 2).then(|| Azione { id: Some(m.id.clone()), x: Some(q.x), y: Some(q.y), ..Azione::di_tipo("magia") })
    }
    /// Il danno medio di un attacco, contando quanto è probabile che vada a segno.
    fn attesa(&self, u: usize, c: usize, bonus: i32, danno: i32, lontano: bool, m: Option<&Magia>) -> i32 {
        let van = self.vantaggio_con(u, c, lontano, false, m);
        let cop = if lontano { self.copertura(self.unita[u].pos, self.unita[c].pos) } else { 0 };
        probabilita_media(bonus, self.unita[c].ca + cop, van.v, &self.dadini_possibili(u), self.ritiro(u)) * danno
    }
    /// Che cosa fa da solo chi ha un patto o un soffio; `n` sono i nemici che vede, dal più vicino.
    pub(crate) fn decidi_dote(&self, u: usize, n: &[usize]) -> Option<Azione> {
        let (io, az) = (&self.unita[u], self.az(u));
        let (sch, d) = (&io.scheda, &io.scheda.doti);
        if az.azione < 1 {
            return None;
        }
        let forte = magia("palla_fuoco").filter(|m| d.patto == 0 && sch.conosce(&m.id) && io.slot_per(m.liv).is_some() && !az.magia_bonus);
        if let Some(a) = forte.and_then(|m| self.su_molti(u, n, m)) {
            return Some(a); // vale per chiunque la conosca, non solo per chi ha un patto
        }
        if d.patto == 0 && d.soffio.is_none() {
            return None;
        }
        let su = |m: &Magia| Azione { id: Some(m.id.clone()), ..Azione::di_tipo("magia") };
        let puo = |id: &str| magia(id).filter(|m| d.patto > 0 && sch.conosce(id) && io.slot_per(m.liv).is_some() && !az.magia_bonus);
        // un'area vale la pena se ne prende almeno due e nessuno dei nostri
        for m in [puo("palla_fuoco"), d.soffio.filter(|m| !self.soffio_finito(u, m)), puo("mani_brucianti")].into_iter().flatten() {
            if let Some(a) = self.su_molti(u, n, m) {
                return Some(a);
            }
        }
        let id = |c: &usize| self.unita[*c].id.clone();
        let buoni = |m: &Magia| -> Vec<usize> { n.iter().copied().filter(|c| self.impedimento_magia(u, m, self.unita[*c].pos).is_none() && self.inutile(u, m, *c).is_none()).collect() };
        if let Some(m) = puo("anatema").filter(|_| self.concentrato(u).is_none()) {
            let l = buoni(m);
            if l.len() >= 3 {
                return Some(Azione { bersagli: Some(l.iter().take(self.bersagli_di(u, m, None)).map(id).collect()), ..su(m) });
            }
        }
        let m = magia("deflagrazione_occulta").filter(|m| d.patto > 0 && sch.conosce(&m.id))?;
        let l = buoni(m);
        let c = *l.first()?;
        let danno = |dado: crate::dadi::Dadi, piu: i32| dado.n * (dado.facce + 1) + 2 * (dado.piu + piu);
        let raggi = self.bersagli_di(u, m, None);
        let vicino = n.first().filter(|c| crate::dist(io.pos, self.unita[**c].pos) <= 1).zip(self.arma_pronta(u));
        if let Some((v, w)) = vicino {
            // con un nemico addosso il raggio ha svantaggio: a volte conviene l'arma che ha in mano
            let arma = self.attesa(u, *v, self.bonus_arma(u, Some(w)), danno(w.dado, sch.modif(w.car)), false, None);
            if self.impedimento_arma(u, Some(w), *v).is_none() && arma > raggi as i32 * self.attesa(u, c, sch.bonus_incantesimi(), danno(m.dado, sch.danno_in_piu(m)), true, Some(m)) {
                return Some(Azione { a: Some(id(v)), arma: Some(w.id.clone()), ..Azione::di_tipo("attacca") });
            }
        }
        // se il primo cade con un raggio solo, il secondo va su un altro
        let altro = l.get(1).filter(|_| raggi > 1 && self.unita[c].pf <= 5);
        Some(match altro {
            Some(v) => Azione { bersagli: Some(vec![id(&c), id(v)]), ..su(m) },
            None => Azione { a: Some(id(&c)), ..su(m) },
        })
    }
}
/// L'arma del patto è magica: la melma non la rovina (SRD pp. 55 e 377).
pub(crate) fn incorruttibile(s: &Scheda, w: &Arma) -> bool {
    *s.doti.lama == *w.id || w.magica > 0
}

/* ---------- far crescere un warlock ---------- */
/// Quanto sa e quanto può un warlock dal 1° al 5° livello (SRD p. 54): trucchetti, incantesimi conosciuti, slot, suppliche.
const TABELLA: [[usize; 4]; 5] = [[2, 2, 1, 0], [2, 3, 2, 2], [2, 4, 2, 2], [3, 5, 2, 2], [3, 6, 2, 3]];

pub fn warlock(p: &Oggetto) -> bool {
    p.get("chiavi").and_then(|c| c.get("classe")).or(p.get("classe")).and_then(Value::as_str).is_some_and(|c| c.eq_ignore_ascii_case("warlock"))
}
/// Le classi che crescono scegliendo poteri o incantesimi, uno per uno.
pub fn a_scelte(p: &Oggetto) -> bool {
    warlock(p) || matches!(crate::mestieri::classe(p), "ranger" | "stregone" | "bardo" | "druido")
}
/// Le classi che in Palestra hanno qui il loro livello 5.
pub fn nuova(p: &Oggetto) -> bool {
    a_scelte(p) || matches!(crate::mestieri::classe(p), "barbaro" | "monaco")
}
pub use crate::mestieri::{gia_difeso, inizia as inizia_mestiere, rinnova_rimbombo};
pub(crate) fn conosce(p: &Oggetto, k: &str, id: &str) -> bool {
    p.get(k).is_some_and(|l| ids(l).any(|x| x == id))
}
pub(crate) fn aggiungi(p: &mut Oggetto, k: &str, v: &str) {
    if !conosce(p, k, v) {
        if let Some(l) = p.entry(k).or_insert_with(|| json!([])).as_array_mut() {
            l.push(v.into());
        }
    }
}
pub(crate) fn metti(p: &mut Oggetto, k: &str, n: i32) {
    if let Some(r) = p.entry("ris").or_insert_with(|| json!({})).as_object_mut() {
        r.insert(k.into(), n.into());
    }
}
/// Slot del patto e usi del patrono di quel livello, tutti pronti.
pub fn riserve(p: &mut Oggetto, liv: usize) {
    p.insert("patto".into(), liv.div_ceil(2).into());
    metti(p, "patto", TABELLA[liv - 1][2] as i32);
    if p.get("patrono").is_some_and(|x| x == "creditore") {
        metti(p, "conto", if liv >= 5 { 3 } else { 2 });
        metti(p, "pozzo", 1);
    }
}
/// Gli incantesimi che può ancora imparare: la sua lista e quella del patrono, fino al livello dei suoi slot.
fn da_imparare(p: &Oggetto, liv: usize) -> Vec<&'static str> {
    let patrono = &DOTI["patroni"][p.get("patrono").and_then(Value::as_str).unwrap_or("")]["incantesimi"];
    let alto = |i: &&str| magia(i).is_some_and(|m| m.liv <= liv.div_ceil(2) as i32);
    let mut l: Vec<&str> = ids(patrono).chain(ids(&DOTI["incantesimi"])).filter(alto).filter(|i| !conosce(p, "magie", i)).collect();
    l.sort_by_key(|i| std::cmp::Reverse(magia(i).map_or(0, |m| m.liv)));
    l
}
fn suppliche_per(p: &Oggetto) -> Vec<&'static Value> {
    let serve = |s: &&Value| s["serve"].as_str().is_none_or(|m| conosce(p, "magie", m));
    let utile = |s: &&Value| s["id"] != "influenza_seducente" || !(conosce(p, "comp", "inganno") && conosce(p, "comp", "persuasione"));
    DOTI["suppliche"].as_array().into_iter().flatten().filter(|s| !conosce(p, "suppliche", s["id"].as_str().unwrap_or(""))).filter(serve).filter(utile).collect()
}
pub(crate) fn quanti_noti(p: &Oggetto, trucchetti: bool) -> usize {
    // quelli delle suppliche e del libro non contano fra i conosciuti
    let fuori = |i: &str| p.get("suppliche").is_some_and(|l| ids(l).any(|s| supplica(s).is_some_and(|s| s["gratis"] == i))) || conosce(p, "tomo", i) || crate::stirpe::di_razza(p, i);
    p.get("magie").map_or(0, |l| ids(l).filter(|i| !fuori(i) && magia(i).is_some_and(|m| (m.liv == 0) == trucchetti)).count())
}
/// Che cosa si sceglie arrivando a quel livello: suppliche e incantesimi nuovi, quanti e fra quali.
pub fn da_scegliere(p: &Oggetto, liv: usize) -> Value {
    if crate::arti::mia(p) {
        return crate::arti::da_scegliere(p, liv);
    }
    if !warlock(p) {
        return crate::mestieri::da_scegliere(p, liv);
    }
    let t = TABELLA[liv - 1];
    let gia = p.get("suppliche").map_or(0, |l| ids(l).count());
    json!({
        "quante": t[3].saturating_sub(gia), "scelte": suppliche_per(p),
        "incantesimi": {"quanti": t[1].saturating_sub(quanti_noti(p, false)), "elenco": da_imparare(p, liv)},
    })
}
/// Controlla le scelte `{scelte, incantesimi}`. Quelle che mancano del tutto valgono le prime dell'elenco solo se `da_solo`.
pub(crate) fn prese(voluti: &Value, quanti: usize, elenco: &[&'static str], da_solo: bool, che: &str) -> Result<Vec<&'static str>, String> {
    if voluti.is_null() && da_solo {
        return Ok(elenco.iter().copied().take(quanti).collect());
    }
    let mut l: Vec<&'static str> = vec![];
    for v in voluti.as_array().into_iter().flatten() {
        let Some(x) = elenco.iter().find(|x| *v == **x).filter(|x| !l.contains(x)) else { return Err(format!("C’è una scelta che non vale fra {che}.")) };
        l.push(x);
    }
    if l.len() != quanti.min(elenco.len()) {
        return Err(format!("Scegli {quanti} fra {che}: ora {}.", if l.len() == 1 { "è 1".into() } else { format!("sono {}", l.len()) }));
    }
    Ok(l)
}
/// Aggiunge suppliche, incantesimi e riserve di quel livello. I punti ferita li fa crescere chi chiama.
pub fn cresce(p: &mut Oggetto, liv: usize, s: &Value, da_solo: bool) -> Result<(), String> {
    if crate::arti::mia(p) {
        return crate::arti::cresce(p, liv, s, da_solo);
    }
    if !warlock(p) {
        return crate::mestieri::cresce(p, liv, s, da_solo);
    }
    let d = da_scegliere(p, liv);
    let elenco: Vec<&'static str> = suppliche_per(p).iter().filter_map(|s| s["id"].as_str()).collect();
    let quante = |v: &Value| v.as_u64().unwrap_or(0) as usize;
    let nuove = prese(&s["scelte"], quante(&d["quante"]), &elenco, da_solo, "le suppliche")?;
    let magie = prese(&s["incantesimi"], quante(&d["incantesimi"]["quanti"]), &da_imparare(p, liv), da_solo, "gli incantesimi")?;
    for i in magie {
        aggiungi(p, "magie", i);
    }
    for id in nuove {
        aggiungi(p, "suppliche", id);
        let Some(x) = supplica(id) else { continue };
        aggiungi(p, "tratti", &format!("{}: {}", x["nome"].as_str().unwrap_or(""), x["testo"].as_str().unwrap_or("")));
        if let Some(m) = x["gratis"].as_str() {
            aggiungi(p, "magie", m);
        }
        if id == "influenza_seducente" {
            aggiungi(p, "comp", "inganno");
            aggiungi(p, "comp", "persuasione");
        }
    }
    riserve(p, liv);
    in_ordine(p);
    Ok(())
}
pub(crate) fn in_ordine(p: &mut Oggetto) {
    if let Some(l) = p.get_mut("magie").and_then(Value::as_array_mut) {
        l.sort_by_key(|i| i.as_str().and_then(magia).map_or(0, |m| m.liv));
    }
}
/// Lo stesso warlock al livello 5, per la Palestra. Le scelte si possono mettere in `avanza`: scelte, incantesimi, dono, lama, tomo.
pub fn livello5(p: &Oggetto) -> Result<Value, String> {
    if crate::arti::mia(p) {
        return crate::arti::livello5(p);
    }
    if !warlock(p) {
        return crate::mestieri::livello5(p);
    }
    let mut q = p.clone();
    let s = q.remove("avanza").unwrap_or(Value::Null);
    let n = |v: Option<&Value>| v.and_then(crate::schede::intero).unwrap_or(10);
    let car = |q: &Oggetto, k: &str| n(q.get("car").and_then(|c| c.get(k)));
    let nano = crate::stirpe::robusto(&q);
    let pf = n(q.get("pfMax")) + 4 * ((5 + modificatore(car(&q, "cos"))).max(1) + nano);
    q.insert("liv".into(), 5.into());
    q.insert("pfMax".into(), pf.into());
    q.insert("pf".into(), pf.into());
    q["car"]["car"] = (car(&q, "car") + 2).min(20).into(); // l'aumento del 4° livello
    let trucchetto = ids(&DOTI["trucchetti"]).find(|i| !conosce(&q, "magie", i));
    if let Some(i) = trucchetto.filter(|_| quanti_noti(&q, true) < TABELLA[4][0]) {
        aggiungi(&mut q, "magie", i);
    }
    dona(&mut q, &s)?;
    cresce(&mut q, 5, &s, true)?;
    Ok(Value::Object(q))
}
/// Il dono del patto, dal 3° livello: `{dono, lama, tomo}`.
pub(crate) fn dona(q: &mut Oggetto, s: &Value) -> Result<(), String> {
    match s["dono"].as_str().unwrap_or("patto_tomo") {
        "patto_catena" => aggiungi(q, "magie", "trova_famiglio"),
        "patto_lama" => {
            let lame: Vec<&'static str> = ids(&DOTI["lame"]).collect();
            let l = prese(&s["lama"].as_str().map_or(Value::Null, |l| json!([l])), 1, &lame, true, "le armi")?;
            aggiungi(q, "armi", l[0]);
            q.insert("lama".into(), l[0].into());
        }
        "patto_tomo" => {
            let gia = |i: &&'static str| !conosce(q, "magie", i);
            let tutti: Vec<&'static str> = ids(&DOTI["tomo"]).chain(MAGIE.iter().filter(|m| m.liv == 0).map(|m| &*m.id)).filter(gia).collect();
            let l = prese(&s["tomo"], 3, &tutti, true, "i trucchetti")?;
            for i in &l {
                aggiungi(q, "magie", i);
            }
            q.insert("tomo".into(), json!(l));
        }
        _ => return Err("Dono sconosciuto.".into()),
    }
    let dono = DOTI["doni"].as_array().into_iter().flatten().find(|d| d["id"] == *s["dono"].as_str().unwrap_or("patto_tomo"));
    if let Some(d) = dono {
        aggiungi(q, "tratti", &format!("{}: {}", d["nome"].as_str().unwrap_or(""), d["testo"].as_str().unwrap_or("")));
    }
    Ok(())
}
/// Ciò che un warlock appena creato ha oltre alla scheda comune.
pub fn inizia(p: &mut Oggetto, patrono: &str) {
    p.insert("patrono".into(), patrono.into());
    p.insert("suppliche".into(), json!([]));
    p.insert("slot".into(), Map::new().into());
    riserve(p, 1);
}
/// Il drago del dragonide: resistenza e soffio (SRD p. 5).
pub fn discende(p: &mut Oggetto, drago: &str) {
    p.insert("drago".into(), drago.into());
    p.insert("resiste".into(), json!([DOTI["draghi"][drago]["tipo"]]));
    metti(p, "soffio", 1);
}
/// Il soffio torna con ogni riposo.
pub fn riprende_fiato(p: &mut Oggetto) {
    if p.contains_key("drago") {
        metti(p, "soffio", 1);
    }
}
/// Per le condizioni della storia: `ha.dote_occhi_custode_rune`, `ha.dote_creditore`.
pub fn ha_dote(p: &Oggetto, id: &str) -> bool {
    conosce(p, "suppliche", id) || p.get("patrono").is_some_and(|x| x == id)
}
/// Un incantesimo che nella storia si lancia senza slot, su di sé.
pub fn gratis(p: &Oggetto, id: &str) -> bool {
    p.get("suppliche").is_some_and(|l| ids(l).any(|s| supplica(s).is_some_and(|s| s["gratis"] == id)))
}
/// Quanto serve alla pagina di un incantesimo che non usa slot.
pub fn a_volonta(u: &Unita, m: &Magia) -> bool {
    m.genere != Genere::Reazione && u.scheda.doti.gratis(&m.id)
}
