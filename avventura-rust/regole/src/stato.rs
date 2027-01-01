//! Lo stato di una battaglia: strutture veloci dentro, lo stesso JSON di regole.js fuori.
use crate::dadi::Rng;
use crate::griglia::{p, Forma, Strade, P};
use crate::schede::{intero, magia, num, oggetto, testo, vero, Arma, Magia, Oggetto, Scheda, Testo};
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};
use serde_json::{json, Map, Value};
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::Arc;

pub const NESSUNO: u32 = u32::MAX;
/// La risorsa che dice quanto è corrosa l'armatura.
pub const RUGGINE: &str = "ruggine";
/// Creature al massimo in una battaglia: oltre, uno stato è senz'altro sbagliato.
pub const MASSIMO_UNITA: usize = 20_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lato {
    /// La squadra e i suoi alleati.
    G,
    /// I nemici.
    N,
    /// I civili.
    C,
}
impl Lato {
    fn leggi(s: &str) -> Option<Lato> {
        Some(match s {
            "g" => Lato::G,
            "n" => Lato::N,
            "c" => Lato::C,
            _ => return None,
        })
    }
    pub fn testo(self) -> &'static str {
        match self {
            Lato::G => "g",
            Lato::N => "n",
            Lato::C => "c",
        }
    }
}
/// Distingue il campo che manca da quello scritto null, come fa il JSON di oggi.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Forse<T> {
    #[default]
    Manca,
    Nullo,
    C(T),
}
impl<T> Forse<T> {
    pub fn valore(self) -> Option<T> {
        match self {
            Forse::C(v) => Some(v),
            _ => None,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Morte {
    pub ok: i32,
    pub no: i32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Segnato {
    pub di: u32,
    pub r: i32,
}
/// Condizioni. `lento` e `segnato` puntano a chi le ha causate.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Cond {
    pub lento: Option<u32>,
    pub segnato: Option<Segnato>,
    /// Il conto aperto del warlock: `r` come per `segnato`.
    pub debito: Option<Segnato>,
    pub rumore: Forse<P>,
    pub dorme: Option<i32>,
    pub schiva: bool,
    pub disimpegno: bool,
    pub nascosto: bool,
    pub trattenuto: bool,
    pub armata: bool,
    pub fermo: bool,
    /// A terra, ma non svenuto.
    pub prono: bool,
    /// Chi lo tiene: finché dura non si muove.
    pub afferrato: Option<u32>,
    /// Chi lo distrae: il prossimo attacco di un compagno di costui ha vantaggio.
    pub distratto: Option<u32>,
    /// L'arma con cui colpirà il primo nemico che gli arriva a tiro.
    pub preparato: Option<Testo>,
    /// L'ira del barbaro: il round in cui finisce, all'inizio del suo turno.
    pub ira: Option<i32>,
    /// È entrato in ira con frenesia.
    pub frenesia: bool,
    /// Ha attaccato o è stato ferito dalla fine del suo ultimo turno: l'ira continua.
    pub acceso: bool,
    /// Attacca senza difendersi, fino al suo prossimo turno.
    pub irruento: bool,
    /// Il dado ricevuto da un bardo: `r` è quante facce ha.
    pub ispirato: Option<Segnato>,
    /// Una voce del bardo lo distrae fino al suo prossimo turno: niente reazioni.
    pub confuso: Option<u32>,
    /// ...e svantaggio al primo tiro per colpire.
    pub stona: bool,
    /// Senza reazioni o stordito per un colpo del monaco: `r` come per `segnato`.
    pub sviato: Option<Segnato>,
    pub stordito: Option<Segnato>,
    /// I punti ferita temporanei avuti da un monaco, `r`, che finiscono al suo prossimo turno.
    pub fiato: Option<Segnato>,
    /// Il monaco ha appena attaccato: vedi `segna_marziale`.
    pub marziale: i32,
    /// Passo del vento: in questo turno il salto vale il doppio.
    pub vento: bool,
    /// La bestia in cui un druido è trasformato.
    pub forma: Option<Bestia>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bestia {
    pub id: Testo,
    pub pf: i32,
    /// La Classe Armatura della forma vera, senza la magia.
    pub ca: i32,
}
impl Cond {
    pub fn dorme(&self) -> bool {
        self.dorme.is_some()
    }
}
/// Ciò che resta da fare nel turno.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Az {
    pub mov: i32,
    pub azione: i32,
    pub bonus: i32,
    pub attacchi: Option<i32>,
    pub furtivo: Option<bool>,
    pub magia_bonus: bool,
    pub magia_piena: bool,
    pub scatto: bool,
    /// Caselle fatte a piedi subito prima, per il salto.
    pub rincorsa: i32,
    /// L'arma leggera con cui ha appena attaccato, se ne ha un'altra nell'altra mano.
    pub leggera: Option<Testo>,
    /// Ha già tirato, con questa azione, un'arma che va ricaricata.
    pub scarica: bool,
    /// È passato sotto un nemico: il prossimo attacco ha vantaggio.
    pub sotto: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Unita {
    pub scheda: Arc<Scheda>,
    pub id: Testo,
    pub nome: Testo,
    pub lato: Lato,
    pub gruppo: Option<Testo>,
    pub branca: Option<Testo>,
    pub evocato: Option<Testo>,
    pub pos: P,
    pub pf: i32,
    pub ca: i32,
    pub cond: Cond,
    pub az: Option<Az>,
    pub reaz: Option<i32>,
    pub ini: Option<i32>,
    pub spareggio: Option<f64>,
    pub morte: Forse<Morte>,
    pub auto: Option<bool>,
    pub sveglio: Option<bool>,
    pub stabile: Option<bool>,
    pub morto: Option<bool>,
    pub via: Option<bool>,
    pub ferita: Option<bool>,
    pub salva: Option<bool>,
    pub punisci: Option<bool>,
    /// È morto in battaglia ma la storia l'ha rimesso in piedi: lo scrive il motore.
    pub caduto: Option<bool>,
    /// Slot per livello, da 1 a 9.
    pub slot: Option<[Option<i32>; 9]>,
    pub ris: Option<Box<Oggetto>>,
    /// Punti ferita temporanei: si perdono prima degli altri.
    pub temp: Option<i32>,
    /// Le reazioni che partirebbero da sole e che ha spento.
    pub spente: Vec<Testo>,
}

/// I campi di un'unità che possono cambiare in battaglia: nelle differenze chi non c'è va tolto.
pub const MOBILI: [&str; 23] = [
    "x", "y", "pf", "ca", "cond", "az", "reaz", "ini", "spareggio", "morte", "auto", "sveglio", "stabile", "morto", "via", "ferita", "salva", "punisci", "caduto", "slot", "ris", "temp", "spente",
];

impl Unita {
    /// Gli eroi del gruppo. Alleati ed evocazioni stanno dalla stessa parte ma hanno un tipo: a 0 punti ferita sono morti e basta.
    pub fn eroe(&self) -> bool {
        self.lato == Lato::G && self.scheda.tipo.is_none()
    }
    pub fn via(&self) -> bool {
        self.via == Some(true)
    }
    pub fn morto(&self) -> bool {
        self.morto == Some(true)
    }
    pub fn stabile(&self) -> bool {
        self.stabile == Some(true)
    }
    pub fn sveglio(&self) -> bool {
        self.sveglio == Some(true)
    }
    pub fn auto(&self) -> bool {
        self.auto == Some(true)
    }
    pub fn vivo(&self) -> bool {
        !self.via() && self.pf > 0
    }
    /// Chi è morto non occupa niente: ci si passa sopra e ci si può fermare.
    pub fn occupa(&self) -> bool {
        !self.via() && (self.pf > 0 || self.eroe() && !self.morto())
    }
    pub fn ris(&self, k: &str) -> i32 {
        self.ris.as_ref().and_then(|r| r.get(k)).and_then(intero).unwrap_or(0)
    }
    /// Quanto è corrosa un'arma che porta.
    pub(crate) fn ruggine(&self, w: &Arma) -> i32 {
        if w.metallo { self.ris(&w.chiave_ruggine()) } else { 0 }
    }
    pub(crate) fn metti_ris(&mut self, k: &str, n: i32) {
        self.ris.get_or_insert_default().insert(k.into(), n.into());
    }
    pub fn slot(&self, liv: i32) -> i32 {
        let patto = if self.scheda.doti.patto == liv { self.ris("patto") } else { 0 };
        patto + self.slot.as_ref().and_then(|s| s[liv as usize - 1]).unwrap_or(0)
    }
    pub fn slot_per(&self, liv: i32) -> Option<i32> {
        (1..=9).find(|s| *s >= liv && self.slot(*s) > 0)
    }

    /// Il riferimento a un'altra unità resta da risolvere: si rimanda a `nomi`, che conosce gli id.
    pub(crate) fn leggi(mut o: Oggetto, schede: &mut HashMap<String, Arc<Scheda>>, nomi: &dyn Fn(&str) -> Option<u32>) -> Result<Unita, String> {
        fn flag(o: &mut Oggetto, k: &str) -> Result<Option<bool>, String> {
            match o.remove(k) {
                None | Some(Value::Null) => Ok(None),
                Some(Value::Bool(b)) => Ok(Some(b)),
                _ => Err(format!("«{k}» deve essere vero o falso.")),
            }
        }
        fn togli(o: &mut Oggetto, k: &str) -> Result<Option<i32>, String> {
            let n = num(o, k)?;
            o.remove(k);
            Ok(n)
        }
        fn parola(o: &mut Oggetto, k: &str) -> Result<Option<Testo>, String> {
            let t = testo(o, k)?;
            o.remove(k);
            Ok(t)
        }
        let id = parola(&mut o, "id")?.ok_or("Un'unità non ha «id».")?;
        let dentro = |e: String| format!("{id}: {e}");
        let mut leggi = || -> Result<Unita, String> {
            let o = &mut o;
            let cond = match o.remove("cond") {
                None | Some(Value::Null) => Cond::default(),
                Some(c) => {
                    let c = oggetto(&c)?;
                    let segno = |k: &str| match c.get(k) {
                        None | Some(Value::Null) => Ok(None),
                        Some(s) => {
                            let di = s.get("di").and_then(Value::as_str).and_then(nomi).ok_or("Una condizione punta a chi non c'è.")?;
                            Ok::<_, String>(Some(Segnato { di, r: num(oggetto(s)?, "r")?.unwrap_or(0) }))
                        }
                    };
                    let di = |v: Option<&Value>| v.and_then(Value::as_str).and_then(nomi).ok_or("Una condizione punta a chi non c'è.");
                    Cond {
                        lento: if vero(c.get("lento")) { Some(di(c.get("lento"))?) } else { None },
                        segnato: segno("segnato")?,
                        debito: segno("debito")?,
                        rumore: match c.get("rumore") {
                            None => Forse::Manca,
                            Some(Value::Null) => Forse::Nullo,
                            Some(r) => Forse::C(punto_di(oggetto(r)?)?),
                        },
                        dorme: num(c, "dorme")?.filter(|n| *n != 0),
                        schiva: vero(c.get("schiva")),
                        disimpegno: vero(c.get("disimpegno")),
                        nascosto: vero(c.get("nascosto")),
                        trattenuto: vero(c.get("trattenuto")),
                        armata: vero(c.get("armata")),
                        fermo: vero(c.get("fermo")),
                        prono: vero(c.get("prono")),
                        afferrato: if vero(c.get("afferrato")) { Some(di(c.get("afferrato"))?) } else { None },
                        distratto: if vero(c.get("distratto")) { Some(di(c.get("distratto"))?) } else { None },
                        preparato: testo(c, "preparato")?,
                        ira: num(c, "ira")?,
                        frenesia: vero(c.get("frenesia")),
                        acceso: vero(c.get("acceso")),
                        irruento: vero(c.get("irruento")),
                        ispirato: segno("ispirato")?,
                        confuso: if vero(c.get("confuso")) { Some(di(c.get("confuso"))?) } else { None },
                        stona: vero(c.get("stona")),
                        sviato: segno("sviato")?,
                        stordito: segno("stordito")?,
                        fiato: segno("fiato")?,
                        marziale: num(c, "marziale")?.unwrap_or(0),
                        vento: vero(c.get("vento")),
                        forma: match c.get("forma") {
                            None | Some(Value::Null) => None,
                            Some(f) => {
                                let f = oggetto(f)?;
                                Some(Bestia { id: testo(f, "id")?.filter(|i| crate::arti::forma(i).is_some()).ok_or("Forma sconosciuta.")?, pf: num(f, "pf")?.unwrap_or(1), ca: num(f, "caVera")?.unwrap_or(10) })
                            }
                        },
                    }
                }
            };
            let az = match o.remove("az") {
                None | Some(Value::Null) => None,
                Some(a) => {
                    let a = oggetto(&a)?;
                    Some(Az {
                        mov: num(a, "mov")?.unwrap_or(0),
                        azione: num(a, "azione")?.unwrap_or(0),
                        bonus: num(a, "bonus")?.unwrap_or(0),
                        attacchi: num(a, "attacchi")?,
                        furtivo: a.get("furtivo").and_then(Value::as_bool),
                        magia_bonus: vero(a.get("magiaBonus")),
                        magia_piena: vero(a.get("magiaPiena")),
                        scatto: vero(a.get("scatto")),
                        rincorsa: num(a, "rincorsa")?.unwrap_or(0),
                        leggera: testo(a, "leggera")?,
                        scarica: vero(a.get("scarica")),
                        sotto: vero(a.get("sotto")),
                    })
                }
            };
            let morte = match o.remove("morte") {
                None => Forse::Manca,
                Some(Value::Null) => Forse::Nullo,
                Some(m) => {
                    let m = oggetto(&m)?;
                    Forse::C(Morte { ok: num(m, "ok")?.unwrap_or(0), no: num(m, "no")?.unwrap_or(0) })
                }
            };
            let slot = match o.remove("slot") {
                None | Some(Value::Null) => None,
                Some(s) => {
                    let mut l = [None; 9];
                    for (k, v) in oggetto(&s)? {
                        let i: usize = k.parse().ok().filter(|i| (1..=9).contains(i)).ok_or("Livello di slot non valido.")?;
                        l[i - 1] = Some(intero(v).ok_or("Slot non valido.")?);
                    }
                    Some(l)
                }
            };
            let ris = match o.remove("ris") {
                None | Some(Value::Null) => None,
                Some(Value::Object(r)) => Some(Box::new(r)),
                _ => return Err("«ris» non è un oggetto.".into()),
            };
            let pos = p(togli(o, "x")?.ok_or("Manca «x».")?, togli(o, "y")?.ok_or("Manca «y».")?);
            let pf = togli(o, "pf")?.ok_or("Manca «pf».")?;
            let ca = togli(o, "ca")?.unwrap_or(10);
            let (reaz, ini) = (togli(o, "reaz")?, togli(o, "ini")?);
            let temp = togli(o, "temp")?.filter(|n| *n > 0);
            let spente = elenco(o.remove("spente").as_ref(), |v| v.as_str().map(Testo::from).ok_or_else(|| "«spente» non è un elenco di testi.".into()))?;
            let spareggio = o.remove("spareggio").and_then(|v| v.as_f64());
            let lato = parola(o, "lato")?.and_then(|l| Lato::leggi(&l)).ok_or("«lato» non valido.")?;
            let forma = cond.forma.as_ref().map(|f| f.id.clone());
            Ok(Unita {
                id: id.clone(),
                nome: parola(o, "nome")?.ok_or("Manca «nome».")?,
                lato,
                gruppo: parola(o, "gruppo")?,
                branca: parola(o, "branca")?,
                evocato: parola(o, "evocato")?,
                pos,
                pf,
                ca,
                cond,
                az,
                reaz,
                ini,
                spareggio,
                morte,
                auto: flag(o, "auto")?,
                sveglio: flag(o, "sveglio")?,
                stabile: flag(o, "stabile")?,
                morto: flag(o, "morto")?,
                via: flag(o, "via")?,
                ferita: flag(o, "ferita")?,
                salva: flag(o, "salva")?,
                punisci: flag(o, "punisci")?,
                caduto: flag(o, "caduto")?,
                slot,
                ris,
                temp,
                spente,
                scheda: {
                    let fissi = std::mem::take(o);
                    let chiave = serde_json::to_string(&fissi).map_err(|e| e.to_string())?;
                    let vera = match schede.get(&chiave) {
                        Some(s) => s.clone(),
                        None => {
                            let s = Arc::new(Scheda::leggi(fissi)?);
                            schede.insert(chiave, s.clone());
                            s
                        }
                    };
                    match forma {
                        Some(f) => Arc::new(crate::arti::bestia(&vera, &f).ok_or("Forma sconosciuta.")?),
                        None => vera,
                    }
                },
            })
        };
        leggi().map_err(dentro)
    }
}
pub(crate) fn punto_di(o: &Oggetto) -> Result<P, String> {
    Ok(p(num(o, "x")?.ok_or("Manca «x».")?, num(o, "y")?.ok_or("Manca «y».")?))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Luce {
    pub pos: P,
    pub r: i32,
    /// L'oggetto com'era, per non perdere campi in più.
    dati: Oggetto,
}
impl Luce {
    pub(crate) fn nuova(pos: P, r: i32) -> Luce {
        let Value::Object(dati) = json!({"x": pos.x, "y": pos.y, "r": r}) else { unreachable!() };
        Luce { pos, r, dati }
    }
    fn leggi(v: &Value) -> Result<Luce, String> {
        let o = oggetto(v)?;
        Ok(Luce { pos: punto_di(o)?, r: num(o, "r")?.unwrap_or(0), dati: o.clone() })
    }
}
/// Ciò che un incantesimo ha lasciato addosso a qualcuno o sul terreno.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Effetto {
    pub m: &'static Magia,
    pub di: u32,
    pub su: Vec<u32>,
    pub zona: Vec<P>,
    /// Il round in cui finisce, nel turno di `turno`. None: dura più dello scontro.
    pub fine: Option<i32>,
    pub turno: u32,
    /// Finisce alla fine di quel turno e non all'inizio.
    pub al_termine: bool,
    pub cd: i32,
    /// Un numero che serve solo ad alcuni.
    pub piu: i32,
}
impl Effetto {
    pub(crate) fn nuovo(m: &'static Magia, di: usize, su: Vec<u32>, fine: Option<i32>) -> Effetto {
        Effetto { m, di: di as u32, su, zona: vec![], fine, turno: di as u32, al_termine: false, cd: 0, piu: 0 }
    }
    fn leggi(v: &Value, nomi: &dyn Fn(&str) -> Option<u32>) -> Result<Effetto, String> {
        let o = oggetto(v)?;
        let chi = |v: Option<&Value>| v.and_then(Value::as_str).and_then(nomi).ok_or_else(|| "Un effetto riguarda chi non c'è.".to_string());
        let di = chi(o.get("di"))?;
        Ok(Effetto {
            m: o.get("id").and_then(Value::as_str).and_then(magia).ok_or("Effetto sconosciuto.")?,
            di,
            su: elenco(o.get("su"), |v| chi(Some(v)))?,
            zona: elenco(o.get("zona"), punto_xy)?,
            fine: num(o, "fine")?,
            turno: if o.contains_key("turno") { chi(o.get("turno"))? } else { di },
            al_termine: vero(o.get("alTermine")),
            cd: num(o, "cd")?.unwrap_or(0),
            piu: num(o, "piu")?.unwrap_or(0),
        })
    }
}
fn punto_xy(v: &Value) -> Result<P, String> {
    match v.as_array().map(|l| l.iter().filter_map(intero).collect::<Vec<_>>()) {
        Some(l) if l.len() == 2 => Ok(p(l[0], l[1])),
        _ => Err("Un punto è [x, y].".into()),
    }
}
/// Una cosa da usare: porta, cassa, chiave…
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cosa {
    pub id: Testo,
    pub pos: P,
    pub effetto: Option<Testo>,
    pub testo: Option<Testo>,
    pub serve: Option<Testo>,
    pub senza: Option<Testo>,
    pub finisce: Option<Testo>,
    pub apre: bool,
    pub resta: bool,
    pub accende: i32,
    pub pozioni: i32,
    pub fatto: Option<bool>,
    pub(crate) dati: Arc<Oggetto>,
}
impl Cosa {
    fn leggi(v: &Value) -> Result<Cosa, String> {
        let mut o = oggetto(v)?.clone();
        Ok(Cosa {
            id: testo(&o, "id")?.ok_or("Una cosa non ha «id».")?,
            pos: punto_di(&o)?,
            effetto: testo(&o, "effetto")?.filter(|t| !t.is_empty()),
            testo: testo(&o, "testo")?,
            serve: testo(&o, "serve")?.filter(|t| !t.is_empty()),
            senza: testo(&o, "senza")?.filter(|t| !t.is_empty()),
            finisce: testo(&o, "finisce")?.filter(|t| !t.is_empty()),
            apre: vero(o.get("apre")),
            resta: vero(o.get("resta")),
            accende: num(&o, "accende")?.unwrap_or(0),
            pozioni: num(&o, "pozioni")?.unwrap_or(0),
            fatto: o.remove("fatto").and_then(|v| v.as_bool()),
            dati: Arc::new(o),
        })
    }
    pub fn fatto(&self) -> bool {
        self.fatto == Some(true)
    }
}
/// Creature da mettere in campo attorno a un punto.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Schiera {
    pub tipo: Testo,
    pub pos: P,
    pub n: i32,
    pub id: Option<Testo>,
    pub gruppo: Option<Testo>,
    pub lato: Lato,
    pub solo: bool,
    pub sveglio: bool,
    pub auto: bool,
    pub di: Option<Testo>,
    /// C'è solo se i personaggi sono almeno tanti.
    pub da: i32,
    /// C'è solo se i personaggi sono al massimo tanti; 0 se non importa.
    pub fino: i32,
}
impl Schiera {
    pub(crate) fn leggi(o: &Oggetto, lato: Lato, pos: Option<P>) -> Result<Schiera, String> {
        Ok(Schiera {
            da: num(o, "da")?.unwrap_or(0),
            fino: num(o, "fino")?.unwrap_or(0),
            tipo: testo(o, "tipo")?.ok_or("Manca «tipo».")?,
            pos: match pos {
                Some(q) if !o.contains_key("x") => q,
                _ => punto_di(o)?,
            },
            n: match num(o, "n")? {
                None | Some(0) => 1,
                Some(n) => n.clamp(0, MASSIMO_UNITA as i32),
            },
            id: testo(o, "id")?.filter(|t| !t.is_empty()),
            gruppo: testo(o, "gruppo")?,
            lato: match testo(o, "lato")? {
                Some(l) => Lato::leggi(&l).filter(|l| *l != Lato::C).ok_or("«lato» non valido.")?,
                None => lato,
            },
            solo: vero(o.get("solo")),
            sveglio: o.get("sveglio") != Some(&Value::Bool(false)),
            auto: o.get("auto") != Some(&Value::Bool(false)),
            di: testo(o, "di")?,
        })
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arrivo {
    pub chi: Schiera,
    pub round: i32,
    pub testo: Option<Testo>,
    pub fatto: Option<bool>,
    /// Arriva anche prima, appena in campo non restano nemici.
    pub vuoto: bool,
    dati: Oggetto,
}
impl Arrivo {
    pub(crate) fn leggi(v: &Value) -> Result<Arrivo, String> {
        let mut o = oggetto(v)?.clone();
        let fatto = o.remove("fatto").and_then(|v| v.as_bool());
        Ok(Arrivo { chi: Schiera::leggi(&o, Lato::N, None)?, round: num(&o, "round")?.unwrap_or(0), testo: testo(&o, "testo")?.filter(|t| !t.is_empty()), fatto, vuoto: vero(o.get("vuoto")), dati: o })
    }
}
fn elenco<T>(v: Option<&Value>, f: impl Fn(&Value) -> Result<T, String>) -> Result<Vec<T>, String> {
    match v {
        None | Some(Value::Null) => Ok(vec![]),
        Some(Value::Array(l)) => l.iter().map(f).collect(),
        _ => Err("Serve un elenco.".into()),
    }
}

/* ---------- la mappa di partenza ---------- */
/// Una mappa di MAPPE, o scritta nello stesso formato.
pub struct Definizione {
    pub id: Option<Testo>,
    pub celle: Vec<String>,
    pub buio: bool,
    pub luci: Vec<Luce>,
    pub gruppo: Vec<P>,
    pub nemici: Vec<Schiera>,
    pub alleati: Vec<Schiera>,
    pub civili: Vec<Oggetto>,
    pub cose: Vec<Cosa>,
    pub arrivi: Vec<Arrivo>,
    pub uscita: Option<P>,
    pub rete: bool,
    /// Come ci si è avvicinati: «voce», «conto», «armi». Vedi `civili.rs`.
    pub primo: Option<Testo>,
    /// Tessa getta la rete prima che si cominci.
    pub rete_subito: bool,
    /// Regole di questo solo scontro: ritirata, resa, chi fa la guardia. Vedi `campo.rs`.
    pub campo: Option<Value>,
    /// I numeri del livello di difficoltà: vedi `difficolta.rs`. None: le creature come stanno nei dati.
    pub difficolta: Option<Oggetto>,
    pub esplora: bool,
    /// Raggio della lanterna di chi guida, 0 se non ce l'ha.
    pub lume: i32,
}
fn righe(v: Option<&Value>) -> Result<Vec<String>, String> {
    elenco(v, |r| r.as_str().map(String::from).ok_or_else(|| "Le celle sono righe di testo.".into()))
}
impl Definizione {
    pub fn leggi(v: &Value) -> Result<Definizione, String> {
        let o = oggetto(v)?;
        let punto = |v: &Value| match v.as_array().map(|l| l.iter().filter_map(intero).collect::<Vec<_>>()) {
            Some(l) if l.len() == 2 => Ok(p(l[0], l[1])),
            _ => Err("Un punto è [x, y].".to_string()),
        };
        Ok(Definizione {
            id: testo(o, "id")?,
            celle: righe(o.get("celle"))?,
            buio: vero(o.get("buio")),
            luci: elenco(o.get("luci"), Luce::leggi)?,
            gruppo: elenco(o.get("gruppo"), punto)?,
            nemici: elenco(o.get("nemici"), |n| Schiera::leggi(oggetto(n)?, Lato::N, None))?,
            alleati: elenco(o.get("alleati"), |n| {
                let mut s = Schiera::leggi(oggetto(n)?, Lato::G, None)?;
                s.lato = Lato::G;
                Ok(s)
            })?,
            civili: elenco(o.get("civili"), |n| {
                let c = oggetto(n)?;
                let mut u = Map::new();
                for k in ["id", "nome", "x", "y", "img"] {
                    if let Some(v) = c.get(k) {
                        u.insert(k.into(), v.clone());
                    }
                }
                let Value::Object(resto) = json!({"lato": "c", "pf": 1, "pfMax": 1, "ca": 10, "car": {}, "cond": {}, "vel": 0}) else { unreachable!() };
                u.extend(resto);
                Ok(u)
            })?,
            cose: elenco(o.get("cose"), Cosa::leggi)?,
            arrivi: elenco(o.get("arrivi"), Arrivo::leggi)?,
            uscita: o.get("uscita").filter(|v| !v.is_null()).map(|v| punto_di(oggetto(v)?)).transpose()?,
            rete: vero(o.get("rete")),
            primo: testo(o, "primo")?,
            rete_subito: vero(o.get("rete_subito")),
            campo: o.get("campo").filter(|c| c.is_object()).cloned(),
            difficolta: None,
            esplora: vero(o.get("esplora")),
            lume: num(o, "lume")?.unwrap_or(0),
        })
    }
}

/* ---------- eventi ---------- */
/// Ciò che la pagina anima. I nomi dei campi sono quelli di regole.js.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "t", rename_all = "lowercase")]
pub enum Evento {
    Testo { testo: Testo },
    Turno { id: Testo },
    D20 {
        id: Testo,
        n: i32,
        #[serde(skip_serializing_if = "Option::is_none")]
        v: Option<Vec<i32>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        bonus: Option<i32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        tot: Option<i32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        contro: Option<i32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        ok: Option<bool>,
        nome: Testo,
    },
    Attacco {
        da: Testo,
        a: Testo,
        #[serde(skip_serializing_if = "Option::is_none")]
        lontano: Option<bool>,
        tipo: Testo,
    },
    Danno { id: Testo, n: i32 },
    Cura { id: Testo, n: i32 },
    Cade { id: Testo },
    Muovi {
        id: Testo,
        via: Vec<[i32; 2]>,
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        insieme: bool,
        /// «salto», «spinta» o «trascinato», se non cammina.
        #[serde(skip_serializing_if = "Option::is_none")]
        come: Option<&'static str>,
    },
    Magia {
        id: Testo,
        magia: Testo,
        x: i32,
        y: i32,
        area: Option<Vec<[i32; 2]>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        a: Option<Testo>,
        /// Un id per dardo.
        #[serde(skip_serializing_if = "Option::is_none")]
        bersagli: Option<Vec<Testo>>,
    },
    Arriva { id: Testo },
    Rete { id: Testo },
    Salva { id: Testo },
    Cosa { id: Testo },
    Calma,
    Incontro,
}

/* ---------- azioni ---------- */
/// Una mossa, con gli stessi campi del JSON di oggi.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Azione {
    pub t: std::borrow::Cow<'static, str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub di: Option<Testo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub a: Option<Testo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arma: Option<Testo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<Testo>,
    /// Per i dardi, un id per ciascuno; vuoto se quello che è arrivato non è un elenco.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bersagli: Option<Vec<Testo>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cosa: Option<Testo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n: Option<i32>,
    /// Livello dello slot da spendere; se manca, il più basso.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slot: Option<i32>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub scorda: bool,
    /// Senza spendere lo slot, prendendosi dieci minuti in più.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub rituale: bool,
}
impl Azione {
    pub fn di_tipo(t: &'static str) -> Azione {
        Azione { t: t.into(), ..Default::default() }
    }
    pub fn leggi(v: &Value) -> Result<Azione, String> {
        let o = v.as_object().ok_or("Azione sconosciuta.")?;
        let parola = |k| testo(o, k).map(|t| t.filter(|t| !t.is_empty())).map_err(|_| "Azione non valida.".to_string());
        let numero = |k| num(o, k).map_err(|_| "Azione non valida.".to_string());
        let az = Azione {
            t: testo(o, "t").ok().flatten().ok_or("Azione sconosciuta.")?.to_string().into(),
            di: parola("di")?,
            a: parola("a")?,
            arma: parola("arma")?,
            id: parola("id")?,
            bersagli: o.get("bersagli").map(|l| l.as_array().into_iter().flatten().map(|v| v.as_str().unwrap_or("").into()).collect()),
            cosa: parola("cosa")?,
            x: numero("x")?,
            y: numero("y")?,
            n: numero("n")?,
            slot: numero("slot")?,
            scorda: vero(o.get("scorda")),
            rituale: vero(o.get("rituale")),
        };
        if az.x.is_some() != az.y.is_some() {
            return Err("Punto fuori dalla mappa.".into());
        }
        Ok(az)
    }
    pub(crate) fn punto(&self) -> Option<P> {
        Some(p(self.x?, self.y?))
    }
}

/* ---------- la battaglia ---------- */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fase {
    Esplora,
    Battaglia,
}
pub struct Battaglia {
    pub id: Option<Testo>,
    pub forma: Forma,
    pub buio: bool,
    pub luci: Vec<Luce>,
    pub cose: Vec<Cosa>,
    pub rng: Rng,
    /// Caselle già viste, in bit.
    pub visti: Vec<u64>,
    /// Ciò che la squadra vede ora: 0 niente, 1 luce fioca, 2 luce piena.
    pub ora: Vec<u8>,
    pub unita: Vec<Unita>,
    pub log: Vec<Testo>,
    /// Righe di registro scritte da quando la battaglia è in memoria, anche se poi tolte.
    pub righe_scritte: u64,
    pub ev: Vec<Evento>,
    pub round: i32,
    pub fase: Fase,
    pub esito: Option<Testo>,
    pub segni: Oggetto,
    pub arrivi: Vec<Arrivo>,
    pub rete: bool,
    pub esplorazione: bool,
    pub uscita: Option<P>,
    pub pozioni: i32,
    /// Indici in `unita`. None prima del primo scontro.
    pub ordine: Option<Vec<u32>>,
    pub t: Option<usize>,
    pub incontro: bool,
    /// Gli incantesimi che durano.
    pub effetti: Vec<Effetto>,
    /// Le bacche benefiche rimaste.
    pub bacche: i32,
    /// Campi che le regole non conoscono: tornano fuori come sono entrati.
    pub altro: Oggetto,
    /// Chi porta una luce con sé.
    pub(crate) lumi: Vec<u32>,
    pub(crate) solo_prova: bool,
    pub(crate) indice: HashMap<Testo, u32>,
    pub(crate) griglia: Vec<u32>,
    /// Due unità sulla stessa casella (solo da uno stato vecchio): si torna a cercare in fila.
    pub(crate) doppi: bool,
    pub(crate) firma: Option<Vec<(u32, i32)>>,
    pub(crate) riserva: Cell<Option<Box<Strade>>>,
    pub(crate) schede: HashMap<String, Arc<Scheda>>,
    /// Caselle cambiate dagli effetti, in ordine: vedi `rifai_zone`.
    pub(crate) nebbia: Vec<u32>,
    pub(crate) difficile: Vec<u32>,
    /// Le polle dei druidi, e il terreno difficile che trova chi non è dei loro.
    pub(crate) polle: Vec<u32>,
    pub(crate) impacci: Vec<u32>,
    pub(crate) scivoloso: Vec<u32>,
}

impl Battaglia {
    pub(crate) fn vuota(def: &Definizione, forma: Forma, rng: Rng, pozioni: i32) -> Battaglia {
        let n = forma.caselle();
        Battaglia {
            id: def.id.clone(),
            buio: def.buio,
            luci: def.luci.clone(),
            cose: def.cose.clone(),
            rng,
            visti: vec![0; forma.parole()],
            ora: vec![0; n],
            unita: vec![],
            log: vec![],
            righe_scritte: 0,
            ev: vec![],
            round: 0,
            fase: Fase::Esplora,
            esito: None,
            segni: Map::new(),
            arrivi: def.arrivi.clone(),
            rete: def.rete,
            esplorazione: def.esplora,
            uscita: def.uscita,
            pozioni,
            ordine: None,
            t: None,
            incontro: false,
            effetti: vec![],
            bacche: 0,
            nebbia: vec![],
            difficile: vec![],
            polle: vec![],
            impacci: vec![],
            scivoloso: vec![],
            altro: def.campo.iter().map(|c| ("campo".to_string(), c.clone())).chain(def.difficolta.iter().map(|d| ("difficolta".to_string(), d.clone().into()))).collect(),
            lumi: vec![],
            solo_prova: false,
            indice: HashMap::new(),
            griglia: vec![NESSUNO; n],
            doppi: false,
            firma: None,
            riserva: Cell::new(None),
            schede: HashMap::new(),
            forma,
        }
    }
    pub fn vista(&self, k: usize) -> bool {
        self.visti[k / 64] >> (k % 64) & 1 == 1
    }
    pub(crate) fn chiave(&self, k: usize) -> String {
        let q = self.forma.punto(k);
        format!("{},{}", q.x, q.y)
    }

    /// Legge lo stato scritto da regole.js o da `serde_json::to_value`.
    pub fn leggi(v: Value) -> Result<Battaglia, String> {
        let Value::Object(mut o) = v else { return Err("Lo stato della battaglia non è valido.".into()) };
        let celle = righe(o.get("celle"))?;
        let forma = Forma::nuova(&celle)?;
        let Some(Value::Array(lista)) = o.remove("unita") else { return Err("Mancano le unità.".into()) };
        if lista.len() > MASSIMO_UNITA {
            return Err("Troppe creature.".into());
        }
        let mut indice: HashMap<Testo, u32> = HashMap::with_capacity(lista.len());
        for (i, u) in lista.iter().enumerate() {
            let id = u.get("id").and_then(Value::as_str).ok_or("Un'unità non ha «id».")?;
            if indice.insert(id.into(), i as u32).is_some() {
                return Err(format!("Ci sono due «{id}»."));
            }
        }
        let mut schede = HashMap::new();
        let nomi = |id: &str| indice.get(id).copied();
        let mut unita = Vec::with_capacity(lista.len());
        for u in lista {
            let Value::Object(u) = u else { return Err("Un'unità non è valida.".into()) };
            let u = Unita::leggi(u, &mut schede, &nomi)?;
            if !forma.dentro(u.pos) {
                return Err(format!("{} è fuori dalla mappa.", u.nome));
            }
            unita.push(u);
        }
        let casella = |k: &str| {
            let (x, y) = k.split_once(',')?;
            let q = p(x.parse().ok()?, y.parse().ok()?);
            forma.dentro(q).then(|| forma.k(q))
        };
        let (mut visti, mut ora) = (vec![0u64; forma.parole()], vec![0u8; forma.caselle()]);
        for (k, _) in o.get("visti").and_then(Value::as_object).into_iter().flatten() {
            let k = casella(k).ok_or("Casella vista fuori dalla mappa.")?;
            visti[k / 64] |= 1 << (k % 64);
        }
        for (k, v) in o.get("ora").and_then(Value::as_object).into_iter().flatten() {
            ora[casella(k).ok_or("Casella vista fuori dalla mappa.")?] = intero(v).filter(|n| (0..=2).contains(n)).ok_or("Luce non valida.")? as u8;
        }
        let ordine = match o.get("ordine") {
            None | Some(Value::Null) => None,
            Some(v) => Some(elenco(Some(v), |i| i.as_str().and_then(nomi).ok_or_else(|| "L'ordine dei turni nomina chi non c'è.".into()))?),
        };
        let fase = match o.get("fase").and_then(Value::as_str) {
            Some("esplora") => Fase::Esplora,
            Some("battaglia") => Fase::Battaglia,
            _ => return Err("Fase non valida.".into()),
        };
        let effetti = elenco(o.get("effetti"), |v| Effetto::leggi(v, &nomi))?;
        if effetti.iter().flat_map(|e| &e.zona).any(|q| !forma.dentro(*q)) {
            return Err("Un effetto è fuori dalla mappa.".into());
        }
        let t = num(&o, "t")?.map(|t| t.max(0) as usize);
        if fase == Fase::Battaglia {
            let u = ordine.as_ref().zip(t).and_then(|(l, t)| l.get(t)).ok_or("Non si sa di chi è il turno.")?;
            if unita[*u as usize].az.is_none() {
                return Err("Chi è di turno non ha azioni.".into());
            }
        }
        let mut b = Battaglia {
            id: testo(&o, "id")?,
            buio: vero(o.get("buio")),
            luci: elenco(o.get("luci"), Luce::leggi)?,
            cose: elenco(o.get("cose"), Cosa::leggi)?,
            rng: Rng { s: o.get("rng").and_then(|r| r.get("s")).and_then(Value::as_i64).ok_or("Manca il generatore dei dadi.")? },
            visti,
            ora,
            unita,
            log: elenco(o.get("log"), |r| r.as_str().map(Testo::from).ok_or_else(|| "Registro non valido.".into()))?,
            righe_scritte: 0,
            ev: vec![],
            round: num(&o, "round")?.unwrap_or(0),
            fase,
            esito: testo(&o, "esito")?.filter(|t| !t.is_empty()),
            segni: o.get("segni").and_then(Value::as_object).cloned().unwrap_or_default(),
            arrivi: elenco(o.get("arrivi"), Arrivo::leggi)?,
            rete: vero(o.get("rete")),
            esplorazione: vero(o.get("esplorazione")),
            uscita: o.get("uscita").filter(|v| !v.is_null()).map(|v| punto_di(oggetto(v)?)).transpose()?,
            pozioni: num(&o, "pozioni")?.unwrap_or(0),
            ordine,
            t,
            incontro: vero(o.get("incontro")),
            effetti,
            bacche: num(&o, "bacche")?.unwrap_or(0),
            nebbia: vec![],
            difficile: vec![],
            polle: vec![],
            impacci: vec![],
            scivoloso: vec![],
            altro: Map::new(),
            lumi: vec![],
            solo_prova: false,
            indice,
            griglia: vec![NESSUNO; forma.caselle()],
            doppi: false,
            firma: None,
            riserva: Cell::new(None),
            schede,
            forma,
        };
        for k in [
            "id", "w", "h", "celle", "buio", "luci", "cose", "rng", "visti", "ora", "log", "ev", "round", "fase", "esito", "segni", "arrivi", "rete", "esplorazione", "uscita", "pozioni", "ordine", "t", "incontro",
            "effetti", "bacche", "errore",
        ] {
            o.remove(k);
        }
        b.altro = o;
        b.lumi = (0..b.unita.len()).filter(|i| b.unita[*i].scheda.lume != 0).map(|i| i as u32).collect();
        b.rifai_griglia();
        b.rifai_zone();
        Ok(b)
    }
}

/* ---------- scrittura ---------- */
/// Un'unità nel suo JSON. Con `solo_mobili` restano l'id e i campi di MOBILI.
pub struct UnitaJson<'a> {
    pub b: &'a Battaglia,
    pub u: &'a Unita,
    pub solo_mobili: bool,
}
struct CondJson<'a>(&'a Battaglia, &'a Cond);
struct PuntoJson(P);
struct AzJson<'a>(&'a Az);

impl Serialize for PuntoJson {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut m = s.serialize_map(Some(2))?;
        m.serialize_entry("x", &self.0.x)?;
        m.serialize_entry("y", &self.0.y)?;
        m.end()
    }
}
impl Serialize for CondJson<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let (b, c) = (self.0, self.1);
        let mut m = s.serialize_map(None)?;
        for (k, v) in [("lento", c.lento), ("afferrato", c.afferrato), ("distratto", c.distratto), ("confuso", c.confuso)] {
            if let Some(i) = v {
                m.serialize_entry(k, &b.unita[i as usize].id)?;
            }
        }
        if let Some(w) = &c.preparato {
            m.serialize_entry("preparato", w)?;
        }
        for (k, g) in [("segnato", c.segnato), ("debito", c.debito), ("ispirato", c.ispirato), ("sviato", c.sviato), ("stordito", c.stordito), ("fiato", c.fiato)] {
            if let Some(g) = g {
                m.serialize_entry(k, &json!({"di": &*b.unita[g.di as usize].id, "r": g.r}))?;
            }
        }
        match c.rumore {
            Forse::Manca => {}
            Forse::Nullo => m.serialize_entry("rumore", &())?,
            Forse::C(q) => m.serialize_entry("rumore", &PuntoJson(q))?,
        }
        if let Some(n) = c.dorme {
            m.serialize_entry("dorme", &n)?;
        }
        if let Some(n) = c.ira {
            m.serialize_entry("ira", &n)?;
        }
        if c.marziale > 0 {
            m.serialize_entry("marziale", &c.marziale)?;
        }
        if let Some(f) = &c.forma {
            m.serialize_entry("forma", &crate::arti::forma_json(f))?;
        }
        for (k, v) in [("schiva", c.schiva), ("disimpegno", c.disimpegno), ("nascosto", c.nascosto), ("trattenuto", c.trattenuto), ("armata", c.armata), ("fermo", c.fermo), ("prono", c.prono), ("frenesia", c.frenesia), ("acceso", c.acceso), ("irruento", c.irruento), ("stona", c.stona), ("vento", c.vento)] {
            if v {
                m.serialize_entry(k, &true)?;
            }
        }
        m.end()
    }
}
impl Serialize for AzJson<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let a = self.0;
        let mut m = s.serialize_map(None)?;
        m.serialize_entry("mov", &a.mov)?;
        m.serialize_entry("azione", &a.azione)?;
        m.serialize_entry("bonus", &a.bonus)?;
        if let Some(n) = a.attacchi {
            m.serialize_entry("attacchi", &n)?;
        }
        if let Some(f) = a.furtivo {
            m.serialize_entry("furtivo", &f)?;
        }
        if a.magia_bonus {
            m.serialize_entry("magiaBonus", &true)?;
        }
        if a.magia_piena {
            m.serialize_entry("magiaPiena", &true)?;
        }
        if a.scatto {
            m.serialize_entry("scatto", &true)?;
        }
        if a.rincorsa > 0 {
            m.serialize_entry("rincorsa", &a.rincorsa)?;
        }
        if let Some(w) = &a.leggera {
            m.serialize_entry("leggera", w)?;
        }
        if a.scarica {
            m.serialize_entry("scarica", &true)?;
        }
        if a.sotto {
            m.serialize_entry("sotto", &true)?;
        }
        m.end()
    }
}
impl Serialize for UnitaJson<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let u = self.u;
        let mut m = s.serialize_map(None)?;
        m.serialize_entry("id", &u.id)?;
        if !self.solo_mobili {
            m.serialize_entry("nome", &u.nome)?;
            m.serialize_entry("lato", u.lato.testo())?;
            for (k, v) in [("gruppo", &u.gruppo), ("branca", &u.branca), ("evocato", &u.evocato)] {
                if let Some(v) = v {
                    m.serialize_entry(k, v)?;
                }
            }
            for (k, v) in &u.scheda.fissi {
                m.serialize_entry(k, v)?;
            }
        }
        m.serialize_entry("x", &u.pos.x)?;
        m.serialize_entry("y", &u.pos.y)?;
        m.serialize_entry("pf", &u.pf)?;
        m.serialize_entry("ca", &u.ca)?;
        m.serialize_entry("cond", &CondJson(self.b, &u.cond))?;
        if let Some(a) = &u.az {
            m.serialize_entry("az", &AzJson(a))?;
        }
        for (k, v) in [("reaz", u.reaz), ("ini", u.ini)] {
            if let Some(v) = v {
                m.serialize_entry(k, &v)?;
            }
        }
        if let Some(n) = u.spareggio {
            // come JavaScript: 2 e non 2.0
            if n.fract() == 0.0 {
                m.serialize_entry("spareggio", &(n as i64))?;
            } else {
                m.serialize_entry("spareggio", &n)?;
            }
        }
        match u.morte {
            Forse::Manca => {}
            Forse::Nullo => m.serialize_entry("morte", &())?,
            Forse::C(q) => m.serialize_entry("morte", &json!({"ok": q.ok, "no": q.no}))?,
        }
        for (k, v) in [
            ("auto", u.auto),
            ("sveglio", u.sveglio),
            ("stabile", u.stabile),
            ("morto", u.morto),
            ("via", u.via),
            ("ferita", u.ferita),
            ("salva", u.salva),
            ("punisci", u.punisci),
            ("caduto", u.caduto),
        ] {
            if let Some(v) = v {
                m.serialize_entry(k, &v)?;
            }
        }
        if let Some(l) = &u.slot {
            let l: Map<String, Value> = l.iter().enumerate().filter_map(|(i, n)| n.map(|n| ((i + 1).to_string(), n.into()))).collect();
            m.serialize_entry("slot", &l)?;
        }
        if let Some(r) = &u.ris {
            m.serialize_entry("ris", r)?;
        }
        if let Some(n) = u.temp {
            m.serialize_entry("temp", &n)?;
        }
        if !u.spente.is_empty() {
            m.serialize_entry("spente", &u.spente)?;
        }
        m.end()
    }
}
impl Serialize for Luce {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.dati.serialize(s)
    }
}
fn con_fatto<S: Serializer>(s: S, dati: &Oggetto, fatto: Option<bool>) -> Result<S::Ok, S::Error> {
    let mut m = s.serialize_map(None)?;
    for (k, v) in dati {
        m.serialize_entry(k, v)?;
    }
    if let Some(f) = fatto {
        m.serialize_entry("fatto", &f)?;
    }
    m.end()
}
impl Serialize for Cosa {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        con_fatto(s, &self.dati, self.fatto)
    }
}
impl Serialize for Arrivo {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        con_fatto(s, &self.dati, self.fatto)
    }
}
impl Fase {
    pub fn testo(self) -> &'static str {
        match self {
            Fase::Esplora => "esplora",
            Fase::Battaglia => "battaglia",
        }
    }
}
struct Visti<'a>(&'a Battaglia);
impl Serialize for Visti<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_map((0..self.0.forma.caselle()).filter(|k| self.0.vista(*k)).map(|k| (self.0.chiave(k), 1)))
    }
}
struct Ora<'a>(&'a Battaglia);
impl Serialize for Ora<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_map(self.0.ora.iter().enumerate().filter(|(_, l)| **l > 0).map(|(k, l)| (self.0.chiave(k), l)))
    }
}
struct Unitas<'a>(&'a Battaglia);
impl Serialize for Unitas<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(self.0.unita.iter().map(|u| UnitaJson { b: self.0, u, solo_mobili: false }))
    }
}
impl Battaglia {
    /// Gli id nell'ordine dei turni.
    pub fn ordine_id(&self) -> Option<Vec<&str>> {
        self.ordine.as_ref().map(|l| l.iter().map(|i| &*self.unita[*i as usize].id).collect())
    }
    pub fn celle(&self) -> Vec<String> {
        self.forma.righe().collect()
    }
    /// Gli incantesimi che durano, con gli id al posto degli indici.
    pub fn effetti_json(&self) -> Vec<Value> {
        let id = |i: &u32| &*self.unita[*i as usize].id;
        let uno = |e: &Effetto| {
            let mut v = json!({"id": &*e.m.id, "di": id(&e.di), "su": e.su.iter().map(id).collect::<Vec<_>>()});
            if !e.zona.is_empty() {
                v["zona"] = e.zona.iter().map(|q| json!([q.x, q.y])).collect();
            }
            if let Some(f) = e.fine {
                v["fine"] = json!(f);
            }
            if e.turno != e.di {
                v["turno"] = json!(id(&e.turno));
            }
            if e.al_termine {
                v["alTermine"] = json!(true);
            }
            for (k, n) in [("cd", e.cd), ("piu", e.piu)] {
                if n != 0 {
                    v[k] = json!(n);
                }
            }
            v
        };
        self.effetti.iter().map(uno).collect()
    }
}
impl Serialize for Battaglia {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut m = s.serialize_map(None)?;
        for (k, v) in &self.altro {
            m.serialize_entry(k, v)?;
        }
        if let Some(id) = &self.id {
            m.serialize_entry("id", id)?;
        }
        m.serialize_entry("w", &self.forma.w)?;
        m.serialize_entry("h", &self.forma.h)?;
        m.serialize_entry("celle", &self.celle())?;
        m.serialize_entry("buio", &self.buio)?;
        m.serialize_entry("luci", &self.luci)?;
        m.serialize_entry("cose", &self.cose)?;
        m.serialize_entry("rng", &json!({"s": self.rng.s}))?;
        m.serialize_entry("visti", &Visti(self))?;
        m.serialize_entry("ora", &Ora(self))?;
        m.serialize_entry("unita", &Unitas(self))?;
        m.serialize_entry("log", &self.log)?;
        m.serialize_entry("ev", &self.ev)?;
        m.serialize_entry("round", &self.round)?;
        m.serialize_entry("fase", self.fase.testo())?;
        m.serialize_entry("esito", &self.esito)?;
        m.serialize_entry("segni", &self.segni)?;
        m.serialize_entry("arrivi", &self.arrivi)?;
        m.serialize_entry("rete", &self.rete)?;
        m.serialize_entry("esplorazione", &self.esplorazione)?;
        m.serialize_entry("uscita", &self.uscita.map(PuntoJson))?;
        m.serialize_entry("pozioni", &self.pozioni)?;
        if let Some(l) = self.ordine_id() {
            m.serialize_entry("ordine", &l)?;
        }
        if let Some(t) = self.t {
            m.serialize_entry("t", &t)?;
        }
        if self.incontro {
            m.serialize_entry("incontro", &true)?;
        }
        if !self.effetti.is_empty() {
            m.serialize_entry("effetti", &self.effetti_json())?;
        }
        if self.bacche > 0 {
            m.serialize_entry("bacche", &self.bacche)?;
        }
        m.end()
    }
}
