//! I viaggi sulla carta: strade, ore, incontri. Decide tutto il server; la pagina mostra la carta e chiede dove andare.
//! I dati vengono da `viaggi.json`, già controllati da `compila-viaggi.mjs`. Se la storia non ha viaggi, qui non succede niente.
use crate::campo::Campo;
use crate::fato::{self, Casuali, Fascia, Frase, Momento, Spinta, GIORNO, ORA};
use crate::partita::{Fatto, Partita, Stato};
use crate::schede as sk;
use crate::testi::{Blocco, Effetto, Se, Speciale, Storia};
use regole::difficolta::viaggi as tabella;
use regole::Rng;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

type Punto = [f64; 2];
/// Quante strade al massimo si propongono per una destinazione, e di quante tratte.
const STRADE: usize = 5;
const TAPPE: usize = 4;
/// Quanto si può tirare lungo per dormire in un paese o arrivare: meno di un'ora non è una marcia forzata.
const UN_PO_PIU: i64 = 60;
/// Passando da un paese nelle ultime due ore del giorno ci si ferma lì.
const QUASI_SERA: i64 = 120;
/// Le ore in più al giorno di chi forza la marcia.
pub(crate) const FORZATA: i64 = 120;
/// Chi non dorme cammina altre otto ore, poi aspetta l'alba.
const NOTTATA: i64 = 960;
/// L'incontro in corso è un evento breve composto a caso, e non una scena scritta.
const BREVE: &str = "*";
/// Si sta leggendo che cosa succede al campo: poi il viaggio va avanti da solo.
const CAMPO: &str = "+";
/// Una tratta intera: i punti lungo la strada sono in decimillesimi, così il salvataggio li conserva esatti.
const INTERA: i64 = 10_000;

/* ---------- dati ---------- */
#[derive(Clone, Debug, Deserialize)]
pub struct Viaggi {
    /// Minuti di cammino in un giorno.
    pub giornata: i64,
    pub luoghi: BTreeMap<String, Luogo>,
    pub tratte: BTreeMap<String, Tratta>,
    #[serde(default)]
    pub incontri: Vec<Incontro>,
    /// Gli eventi brevi composti a caso, per fascia.
    #[serde(default)]
    pub casuali: Casuali,
    /// Le frasi con cui il diario racconta un tiro.
    #[serde(default)]
    pub frasi: Vec<Frase>,
    /// Che cosa si legge al campo: la cena, il digiuno, la veglia, il risveglio.
    #[serde(default)]
    pub campo: BTreeMap<String, Vec<Blocco>>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Luogo {
    pub nome: String,
    pub punto: Punto,
    /// Ci si dorme al coperto, e di notte non succede niente.
    #[serde(default)]
    pub locanda: bool,
    pub se: Option<Se>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Tratta {
    pub da: String,
    pub a: String,
    pub se: Option<Se>,
    /// Lo sfondo degli eventi brevi: un luogo della bibbia.
    pub luogo: Option<String>,
    pub varianti: BTreeMap<String, Variante>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Variante {
    pub nome: String,
    #[serde(default)]
    pub motivo: String,
    pub minuti: i64,
    pub ritorno: i64,
    pub km: f64,
    pub terreno: String,
    /// 0 senza incontri, 1 sicura, 2 normale, 3 pericolosa.
    pub rischio: i32,
    /// I pezzi con un rischio diverso: fino a che punto della strada, e quanto.
    #[serde(default)]
    pub tratti: Vec<(f64, i32)>,
    #[serde(default)]
    pub fasce: Vec<Spinta>,
    pub se: Option<Se>,
    pub punti: Vec<Punto>,
}
impl Variante {
    /// Quanto è pericolosa in un punto, da 0 a 1 nel verso in cui è scritta.
    fn rischio_a(&self, punto: f64) -> i32 {
        self.tratti.iter().find(|(fino, _)| punto <= *fino).map_or(self.rischio, |x| x.1)
    }
    fn peggio(&self) -> i32 {
        self.tratti.iter().map(|x| x.1).chain([self.rischio]).max().unwrap_or(0)
    }
}
#[derive(Clone, Debug, Deserialize)]
pub struct Incontro {
    pub id: String,
    /// A quale fascia del d100 appartiene. Gli incontri obbligati non passano dal dado.
    pub fascia: Option<Fascia>,
    /// Può capitare più volte.
    #[serde(default)]
    pub ripetibile: bool,
    /// Che cosa ne resta nel diario di viaggio.
    #[serde(default)]
    pub nota: String,
    #[serde(default)]
    pub tratte: Vec<String>,
    #[serde(default)]
    pub terreni: Vec<String>,
    #[serde(default)]
    pub capitoli: Vec<i64>,
    /// Capita mentre si dorme all'aperto, e non in cammino.
    #[serde(default)]
    pub notte: bool,
    pub se: Option<Se>,
    pub peso: i64,
    #[serde(default)]
    pub obbligato: bool,
    pub dove: Option<f64>,
    pub ingresso: String,
    #[serde(default)]
    pub effetti: Vec<Effetto>,
    pub rientri: Vec<Rientro>,
    #[serde(default)]
    pub costi: Vec<Ritardo>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Rientro {
    pub nodo: String,
    pub verso: Option<String>,
    pub minuti: Option<i64>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Ritardo {
    pub se: Option<Se>,
    pub minuti: i64,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Meta {
    pub a: String,
    pub nodo: String,
    pub se: Option<Se>,
    #[serde(default)]
    pub effetti: Vec<Effetto>,
}

/* ---------- stato ---------- */
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Viaggio {
    pub luogo: String,
    pub giorno: i64,
    /// Minuti di cammino già fatti nel giorno: si sommano da un viaggio all'altro.
    pub minuti: i64,
    /// Gli incontri già capitati. Solo quelli ripetibili possono tornare.
    pub consumati: BTreeSet<String>,
    pub carta: Option<Carta>,
    /// Quanti incontri oggi, da un'alba all'altra, e quanti da quando il campo è montato.
    #[serde(default)]
    pub oggi: i64,
    #[serde(default)]
    pub svegli: i64,
    /// Le razioni del gruppo. Manca finché non si è mai aperta la carta: allora se ne trovano per tre giorni.
    #[serde(default)]
    pub razioni: Option<i64>,
    /// Da quanto ognuno non mangia, in mezze giornate.
    #[serde(default)]
    pub fame: BTreeMap<String, i64>,
    /// Le notti di fila senza dormire.
    #[serde(default)]
    pub veglie: i64,
    /// Il tempo perso di notte: si parte più tardi la mattina dopo.
    #[serde(default)]
    pub ritardo: i64,
    /// Che cosa pesava già quando si è montato il campo.
    #[serde(default)]
    pub pesi: Vec<String>,
    /// L'ultimo testo del campo, e in quale notte.
    #[serde(default)]
    pub detto: Option<(i64, String)>,
    /// Gli ultimi testi usciti a caso, per non ripeterli.
    #[serde(default)]
    pub recenti: Vec<String>,
    /// Il diario di viaggio.
    #[serde(default)]
    pub cronaca: Vec<Pagina>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pagina {
    pub giorno: i64,
    pub strada: String,
    pub quando: String,
    /// La frase col numero uscito. Gli incontri della storia non ce l'hanno.
    pub frase: String,
    pub fatto: String,
}
/// Il d100 tirato e non ancora guardato. Sta nel salvataggio prima che la pagina lo mostri.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tiro {
    pub n: i32,
    pub fascia: Fascia,
    /// L'incontro scritto che ne viene; niente per un evento breve.
    pub incontro: Option<String>,
    pub notte: bool,
    /// Il minuto del giorno.
    pub minuto: i64,
    pub quando: String,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Carta {
    /// Il nodo con «@viaggio» che l'ha aperta.
    pub nodo: String,
    pub corsa: Option<Corsa>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Corsa {
    pub da: String,
    pub verso: String,
    /// La scena d'arrivo; niente se si torna al punto di partenza.
    pub arrivo: Option<String>,
    pub tappe: Vec<Tappa>,
    pub i: usize,
    /// Minuti fatti della tappa `i`.
    pub fatti: i64,
    /// Un incontro ha cambiato la strada: non si torna indietro.
    #[serde(default)]
    pub deviata: bool,
    /// Si cammina dieci ore al giorno invece di otto.
    #[serde(default)]
    pub forzata: bool,
    /// Il campo è montato e non è ancora l'alba.
    #[serde(default)]
    pub notte: bool,
    /// La sera, prima di decidere chi mangia e se si dorme.
    #[serde(default)]
    pub campo: Option<Campo>,
    /// Stanotte non si dorme: si cammina.
    #[serde(default)]
    pub dritto: bool,
    /// Il minuto del giorno fino a cui la notte è passata.
    #[serde(default)]
    pub ora: i64,
    #[serde(default)]
    pub tiro: Option<Tiro>,
    /// L'incontro che si sta giocando.
    pub sospeso: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tappa {
    pub tratta: String,
    pub variante: String,
    /// Si va da `a` verso `da`.
    pub inverso: bool,
    /// Da dove comincia, in decimillesimi della tratta nel verso di marcia.
    pub inizio: i64,
    /// Minuti da `inizio` alla fine.
    pub minuti: i64,
}
impl Tappa {
    fn chiave(&self) -> String {
        format!("{}:{}", self.tratta, self.variante)
    }
    /// Lo stesso punto, da 0 a 1 nel verso in cui la strada è scritta.
    fn punto(&self, fatti: i64) -> f64 {
        let q = self.quota(fatti) as f64 / INTERA as f64;
        if self.inverso { 1.0 - q } else { q }
    }
    /// A che punto della tratta si è dopo tanti minuti.
    fn quota(&self, fatti: i64) -> i64 {
        if self.minuti <= 0 { INTERA } else { self.inizio + (INTERA - self.inizio) * fatti / self.minuti }
    }
}
impl Viaggio {
    pub fn leggi(v: Value) -> Result<Viaggio, String> {
        if v.is_null() {
            return Ok(Viaggio::default());
        }
        let v: Viaggio = serde_json::from_value(v).map_err(|_| ROTTO)?;
        let buona = |t: &Tappa| (0..INTERA).contains(&t.inizio) && t.minuti >= 0;
        let c = v.carta.as_ref().and_then(|c| c.corsa.as_ref());
        let corsa = c.is_none_or(|c| c.tappe.iter().all(buona) && c.tappe.get(c.i).is_some_and(|t| (0..=t.minuti).contains(&c.fatti)));
        let conti = v.minuti >= 0 && v.ritardo >= 0 && v.giorno >= 0 && v.razioni.is_none_or(|r| r >= 0) && v.fame.values().all(|f| *f >= 0);
        let tiro = c.and_then(|c| c.tiro.as_ref()).is_none_or(|t| (1..=100).contains(&t.n));
        if !conti || !tiro || !corsa { Err(ROTTO.into()) } else { Ok(v) }
    }
    /// La carta è davanti a chi gioca, e non sotto la scena di un incontro.
    pub fn aperta(&self) -> bool {
        self.carta.as_ref().is_some_and(|c| c.corsa.as_ref().is_none_or(|c| c.sospeso.is_none()))
    }
    pub(crate) fn corsa(&self) -> Option<&Corsa> {
        self.carta.as_ref()?.corsa.as_ref()
    }
    fn corsa_mut(&mut self) -> Option<&mut Corsa> {
        self.carta.as_mut()?.corsa.as_mut()
    }
    /// Il tempo che porta via un incontro: di notte si parte più tardi il giorno dopo.
    fn perde(&mut self, notte: bool, minuti: i64) {
        *if notte { &mut self.ritardo } else { &mut self.minuti } += minuti;
    }
}
const ROTTO: &str = "Salvataggio non valido: «viaggio».";
pub(crate) fn sparito(x: &str) -> String {
    format!("Errore interno: nei viaggi manca «{x}»")
}

/* ---------- giorni e notti ---------- */
/// Il prossimo pezzo di viaggio: a piedi fino a `fatti` minuti della tappa, oppure a dormire (in un paese, se c'è il nome).
enum Passo {
    Strada(i64),
    Notte(Option<String>),
}
/// Come si cammina oggi.
#[derive(Clone, Copy)]
pub(crate) struct Ritmo {
    pub forzata: bool,
    pub dritto: bool,
}
/// Come andrà un viaggio, se non capita niente.
#[derive(Default, PartialEq)]
struct Previsione {
    giorno: i64,
    minuti: i64,
    locande: i64,
    fuori: i64,
}
impl Previsione {
    fn json(&self) -> Value {
        json!({"giorno": self.giorno, "minuti": self.minuti, "notti": self.locande + self.fuori, "locande": self.locande})
    }
}
impl Viaggi {
    /// Che cosa si fa adesso, con `minuti` già camminati oggi. Lo stesso conto serve per camminare e per dire prima quando si arriva.
    fn passo(&self, tappe: &[Tappa], i: usize, fatti: i64, minuti: i64, r: Ritmo) -> Result<Passo, String> {
        let t = tappe.get(i).ok_or_else(|| sparito("tappa"))?;
        let (limite, piu) = match r {
            Ritmo { dritto: true, .. } => (NOTTATA, 0),
            Ritmo { forzata: true, .. } => (self.giornata + FORZATA, 0),
            _ => (self.giornata, UN_PO_PIU),
        };
        let resta = t.minuti - fatti;
        let finale: i64 = resta + tappe[i + 1..].iter().map(|t| t.minuti).sum::<i64>();
        if minuti + finale <= limite + piu {
            return Ok(Passo::Strada(t.minuti));
        }
        if !r.dritto {
            let paese = if fatti == 0 && t.inizio == 0 { Some(self.fine(&Tappa { inverso: !t.inverso, ..t.clone() })?) } else { None };
            let paese = paese.filter(|p| self.luoghi.get(*p).is_some_and(|l| l.locanda));
            if paese.is_some() && minuti >= limite - QUASI_SERA {
                return Ok(Passo::Notte(paese.map(String::from)));
            }
            if self.luogo(self.fine(t)?)?.locanda && minuti + resta <= limite + piu {
                return Ok(Passo::Strada(t.minuti));
            }
        }
        Ok(if minuti >= limite { Passo::Notte(None) } else { Passo::Strada(fatti + resta.min(limite - minuti)) })
    }
    /// `notte`: si è già accampati, e si dorme prima di ripartire; i minuti di `ora` sono quelli della mattina dopo. `r.dritto` vale solo per questa notte.
    fn prevedi(&self, tappe: &[Tappa], mut fatti: i64, ora: (i64, i64), mut r: Ritmo, notte: bool) -> Result<Previsione, String> {
        let mut o = Previsione { giorno: ora.0, minuti: ora.1, ..Default::default() };
        let mut i = 0;
        if notte {
            (o.giorno, o.fuori) = (o.giorno + 1, !r.dritto as i64);
            r.dritto = false;
        }
        while i < tappe.len() {
            match self.passo(tappe, i, fatti, o.minuti, r)? {
                Passo::Strada(a) => {
                    o.minuti += a - fatti;
                    (i, fatti) = if a >= tappe[i].minuti { (i + 1, 0) } else { (i, a) };
                }
                Passo::Notte(paese) => {
                    if paese.is_some() {
                        o.locande += 1;
                    } else if !r.dritto {
                        o.fuori += 1;
                    }
                    (o.giorno, o.minuti, r.dritto) = (o.giorno + 1, 0, false);
                }
            }
        }
        Ok(o)
    }
}

/* ---------- strade ---------- */
/// Una strada proposta: tutte le sue tappe, da un luogo a un altro.
#[derive(Clone)]
struct Strada {
    tappe: Vec<Tappa>,
    minuti: i64,
    rischio: i32,
}
impl Strada {
    fn via(&self) -> String {
        self.tappe.iter().map(Tappa::chiave).collect::<Vec<_>>().join("+")
    }
}
impl Viaggi {
    pub(crate) fn variante(&self, t: &Tappa) -> Result<&Variante, String> {
        self.tratte.get(&t.tratta).and_then(|x| x.varianti.get(&t.variante)).ok_or_else(|| sparito(&t.chiave()))
    }
    fn luogo(&self, id: &str) -> Result<&Luogo, String> {
        self.luoghi.get(id).ok_or_else(|| sparito(id))
    }
    /// Il luogo in cui finisce una tappa.
    fn fine(&self, t: &Tappa) -> Result<&str, String> {
        let x = self.tratte.get(&t.tratta).ok_or_else(|| sparito(&t.tratta))?;
        Ok(if t.inverso { &x.da } else { &x.a })
    }
    /// Le strade aperte da un luogo a un altro. `libere`: per tornare al sicuro dopo un incontro valgono anche quelle chiuse.
    fn strade(&self, st: &Stato, storia: &Storia, da: &str, a: &str, libere: bool) -> Vec<Strada> {
        let aperta = |se: &Option<Se>| libere || st.vero(storia, se);
        let (mut giri, mut coda) = (vec![], vec![(da, Vec::<(&str, bool)>::new(), vec![da])]);
        while let Some((qui, fatte, visti)) = coda.pop() {
            if qui == a {
                giri.push(fatte);
                continue;
            }
            if fatte.len() == TAPPE {
                continue;
            }
            for (id, t) in self.tratte.iter().filter(|(_, t)| aperta(&t.se)) {
                let (poi, inverso) = if t.da == qui { (t.a.as_str(), false) } else if t.a == qui { (t.da.as_str(), true) } else { continue };
                if visti.contains(&poi) || !self.luoghi.get(poi).is_some_and(|l| aperta(&l.se)) {
                    continue;
                }
                let (mut fatte, mut visti) = (fatte.clone(), visti.clone());
                fatte.push((id, inverso));
                visti.push(poi);
                coda.push((poi, fatte, visti));
            }
        }
        let mut tutte: Vec<Strada> = vec![];
        for g in &giri {
            let mut l = vec![Strada { tappe: vec![], minuti: 0, rischio: 0 }];
            for (id, inverso) in g {
                let vie = self.tratte[*id].varianti.iter().filter(|(_, v)| aperta(&v.se)).collect::<Vec<_>>();
                l = l
                    .iter()
                    .flat_map(|s| {
                        vie.iter().map(move |(k, v)| {
                            let minuti = if *inverso { v.ritorno } else { v.minuti };
                            let mut tappe = s.tappe.clone();
                            tappe.push(Tappa { tratta: id.to_string(), variante: k.to_string(), inverso: *inverso, inizio: 0, minuti });
                            Strada { tappe, minuti: s.minuti + minuti, rischio: s.rischio.max(v.peggio()) }
                        })
                    })
                    .collect();
            }
            if g.len() > 1 {
                // di un giro lungo bastano la strada più svelta e la più tranquilla
                let svelta = l.iter().min_by_key(|s| (s.minuti, s.rischio)).cloned();
                let calma = l.iter().min_by_key(|s| (s.rischio, s.minuti)).cloned();
                l = svelta.into_iter().chain(calma).collect();
            }
            tutte.extend(l);
        }
        tutte.sort_by_key(|s| (s.tappe.len() > 1, s.minuti, s.rischio));
        let mut buone: Vec<Strada> = vec![];
        for s in tutte {
            let inutile = s.tappe.len() > 1 && buone.iter().any(|b| b.minuti <= s.minuti && b.rischio <= s.rischio);
            if !inutile {
                buone.push(s);
            }
        }
        buone.truncate(STRADE);
        buone.sort_by_key(|s| (s.minuti, s.rischio));
        buone
    }
    /// Il pezzo di strada di una tappa fra due quote, nel verso di marcia.
    fn pezzo(&self, t: &Tappa, da: i64, a: i64) -> Result<Vec<Punto>, String> {
        let mut punti = self.variante(t)?.punti.clone();
        if t.inverso {
            punti.reverse();
        }
        Ok(taglia(&punti, da as f64 / INTERA as f64, a as f64 / INTERA as f64))
    }
    /// I punti di più tappe di fila, dalla tappa `i` a `fatti` minuti.
    fn linea(&self, tappe: &[Tappa], fatti: i64) -> Result<Vec<Punto>, String> {
        let mut o = vec![];
        for (k, t) in tappe.iter().enumerate() {
            unisci(&mut o, self.pezzo(t, t.quota(if k == 0 { fatti } else { 0 }), INTERA)?);
        }
        Ok(o)
    }
}
fn unisci(o: &mut Vec<Punto>, piu: Vec<Punto>) {
    for p in piu {
        if o.last() != Some(&p) {
            o.push(p);
        }
    }
}
/// La parte di una linea fra due frazioni della sua lunghezza.
fn taglia(punti: &[Punto], da: f64, a: f64) -> Vec<Punto> {
    let lungo = |p: &[Punto]| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
    let tot: f64 = punti.windows(2).map(lungo).sum();
    let Some(primo) = punti.first().filter(|_| tot > 0.0) else { return punti.to_vec() };
    let tondo = |x: f64| (x * 10.0).round() / 10.0;
    let a_quota = |f: f64| {
        let mut resta = f * tot;
        for p in punti.windows(2) {
            let l = lungo(p);
            if resta <= l && l > 0.0 {
                return [tondo(p[0][0] + (p[1][0] - p[0][0]) * resta / l), tondo(p[0][1] + (p[1][1] - p[0][1]) * resta / l)];
            }
            resta -= l;
        }
        *punti.last().unwrap_or(primo)
    };
    let mut o = vec![a_quota(da)];
    let mut fatta = 0.0;
    for p in punti.windows(2) {
        fatta += lungo(p) / tot;
        if fatta > da && fatta < a {
            unisci(&mut o, vec![p[1]]);
        }
    }
    unisci(&mut o, vec![a_quota(a)]);
    o
}

/* ---------- incontri ---------- */
impl Stato {
    fn puo_capitare(&self, storia: &Storia, i: &Incontro, t: &Tappa, v: &Variante, capitolo: i64, notte: bool) -> bool {
        let qui = if i.tratte.is_empty() { i.terreni.contains(&v.terreno) } else { i.tratte.contains(&t.tratta) || i.tratte.contains(&t.chiave()) };
        let ancora = i.ripetibile || !self.viaggio.consumati.contains(&i.id);
        qui && i.notte == notte && (i.capitoli.is_empty() || i.capitoli.contains(&capitolo)) && ancora && self.vero(storia, &i.se)
    }
    /// Dadi a parte, che vengono solo dal seme e da `chiave`: non spostano quelli della partita.
    pub(crate) fn dadi(&self, chiave: &str) -> Rng {
        Rng { s: fato::hash(&format!("{}|{chiave}", self.seme)) as i32 as i64 }
    }
    /// L'incontro scritto che capita per forza in questo pezzo di strada (`tratto`, in minuti) o in questa notte, e dove.
    fn obbligato<'a>(&self, storia: &Storia, w: &'a Viaggi, t: &Tappa, capitolo: i64, notte: bool, tratto: (i64, i64)) -> Result<Option<(&'a Incontro, i64)>, String> {
        let v = w.variante(t)?;
        let l = w.incontri.iter().filter(|i| i.obbligato && self.puo_capitare(storia, i, t, v, capitolo, notte));
        Ok(l.filter_map(|i| Some((i, self.dove(i, t, tratto, notte)?))).min_by_key(|(_, m)| *m))
    }
    /// A quanti minuti della tappa si ferma il gruppo. None: quel punto non è in questo pezzo di strada.
    fn dove(&self, i: &Incontro, t: &Tappa, (da, a): (i64, i64), notte: bool) -> Option<i64> {
        if notte {
            return Some(da);
        }
        let Some(f) = i.dove else { return Some(da + (a - da) * (6 + self.dadi(&format!("{} {}", t.chiave(), i.id)).dado(8) as i64) / 20) };
        let quota = (if t.inverso { 1.0 - f } else { f } * INTERA as f64) as i64;
        let m = t.minuti * (quota - t.inizio).max(0) / (INTERA - t.inizio);
        (da..a).contains(&m).then_some(m)
    }
    /// Quanti incontri obbligati aspettano ancora oggi: il loro posto non lo prende il caso.
    fn attesi(&self, storia: &Storia, w: &Viaggi, c: &Corsa, capitolo: i64) -> Result<i64, String> {
        if c.arrivo.is_none() || c.deviata {
            return Ok(0);
        }
        let (mut n, mut minuti, mut da) = (0, self.viaggio.minuti, c.fatti);
        for t in c.tappe.iter().skip(c.i) {
            let v = w.variante(t)?;
            for i in w.incontri.iter().filter(|i| i.obbligato && (!i.notte || !c.dritto)) {
                let presto = self.dove(i, t, (da, t.minuti), i.notte).is_some_and(|m| i.notte || minuti + m - da <= NOTTATA);
                n += (presto && self.puo_capitare(storia, i, t, v, capitolo, i.notte)) as i64;
            }
            minuti += t.minuti - da;
            da = 0;
            if minuti > NOTTATA {
                break;
            }
        }
        Ok(n)
    }
    /// Un tiro per ogni ora, da un minuto a un altro del giorno: il primo che dice di sì. Il numero e il minuto vengono dal seme e non cambiano mai; cambia la soglia, con la strada (`rischio`, minuto per minuto) e con la difficoltà.
    pub(crate) fn colpo(&self, da: i64, a: i64, campo: bool, rischio: impl Fn(i64) -> i32) -> Option<i64> {
        (da / ORA..=(a - 1) / ORA).find_map(|h| {
            let mut dadi = self.dadi(&format!("ora {} {h}", self.viaggio.giorno));
            let m = h * ORA + dadi.dado(ORA as i32) as i64;
            (m > da && m <= a && dadi.caso() < fato::soglia(rischio(m), &self.difficolta, campo)).then_some(m)
        })
    }
    /// Che cosa, nel gruppo, sposta le fasce.
    fn aiuti_e_guai(&self, forzata: bool) -> Vec<&'static str> {
        let guide = &tabella()["guide"];
        let e_guida = |p| guide.as_array().is_some_and(|l| l.contains(&json!(sk::chiave(p, "classe"))));
        [
            ("guida", self.tutti().any(e_guida)),
            ("sopravvivenza", self.tutti().filter_map(|p| sk::bonus_abilita(p, "sopravvivenza")).max().unwrap_or(0) >= 5),
            ("privilegio", self.ha_privilegio("bestie")),
            ("forzata", forzata),
            ("sfinito", self.tutti().any(|p| sk::dentro(p, "ris", "sfinito").unwrap_or(0) > 0)),
            ("fame", self.viaggio.fame.values().any(|f| *f > 1)),
        ]
        .into_iter()
        .filter_map(|(k, si)| si.then_some(k))
        .collect()
    }
    /// Il numero scritto per quel minuto di quel giorno.
    pub fn dado_del_fato(&self, giorno: i64, minuto: i64) -> i32 {
        self.dadi(&format!("fato {giorno} {minuto}")).dado(100)
    }
    /// Il d100 di un incontro, e che cosa ne viene. Tutto dal seme.
    fn tira_il_fato(&self, storia: &Storia, w: &Viaggi, c: &Corsa, t: &Tappa, capitolo: i64, minuto: i64) -> Result<Tiro, String> {
        // al campo, o in cammino col buio
        let (notte, buio) = (c.notte && !c.dritto, c.notte || c.dritto);
        let v = w.variante(t)?;
        let n = self.dado_del_fato(self.viaggio.giorno, minuto);
        let mut dadi = self.dadi(&format!("sorte {} {minuto}", self.viaggio.giorno));
        let storia_dice = v.fasce.iter().filter(|s| self.vero(storia, &s.se)).map(|s| s.per).collect();
        let strada = v.rischio_a(t.punto(c.fatti));
        let quanti = fato::fasce(&Momento { strada, livello: &self.difficolta, notte: buio, terreno: &v.terreno, gruppo: self.aiuti_e_guai(c.forzata), storia: storia_dice });
        let fascia = fato::fascia(n, quanti);
        // chi cammina al buio non incontra scene scritte per il giorno o per il campo: gli restano gli eventi brevi
        let l: Vec<&Incontro> = w.incontri.iter().filter(|i| notte == buio && i.fascia == Some(fascia) && self.puo_capitare(storia, i, t, v, capitolo, notte)).collect();
        // prima quelli che capitano una volta sola; poi i ripetibili insieme agli eventi brevi, mai due volte di fila lo stesso
        let unici: Vec<&Incontro> = l.iter().copied().filter(|i| !i.ripetibile).collect();
        let brevi = if unici.is_empty() && w.casuali.contains_key(&fascia) { tabella()["casuali"].as_i64().unwrap_or(0) } else { 0 };
        let l = if unici.is_empty() { l.into_iter().filter(|i| !self.viaggio.recenti.iter().rev().take(4).any(|r| *r == i.id)).collect() } else { unici };
        let mut k = dadi.dado((brevi + l.iter().map(|i| i.peso).sum::<i64>()).max(1) as i32) as i64 - brevi;
        let mut incontro = None;
        for i in l {
            if k > 0 && k <= i.peso {
                incontro = Some(i.id.clone());
            }
            k -= i.peso;
        }
        Ok(Tiro { n, fascia, incontro, notte, minuto, quando: fato::orologio(minuto, w.giornata, buio) })
    }
    /// Una riga nel diario di viaggio. `n`: il numero del dado, se si è tirato.
    fn annota(&mut self, w: &Viaggi, v: &Variante, quando: String, notte: bool, n: Option<i32>, fatto: String) {
        let giorno = self.viaggio.giorno;
        let frase = n.map(|n| {
            let mut dadi = self.dadi(&format!("diario {giorno} {quando} {n}"));
            let proprie = w.frasi.iter().any(|f| f.solo == Some(n));
            let buona = |f: &Frase| if proprie { f.solo == Some(n) } else { f.solo.is_none() && f.notte.is_none_or(|x| x == notte) && (f.terreni.is_empty() || f.terreni.contains(&v.terreno)) };
            let f = fato::pesca(&w.frasi, buona, |f| &f.testo, &mut self.viaggio.recenti, &mut dadi);
            f.map_or("Il numero apparso dal fato era {n}.", |f| &f.testo).replace("{n}", &n.to_string())
        });
        self.viaggio.cronaca.push(Pagina { giorno, strada: v.nome.clone(), quando, frase: frase.unwrap_or_default(), fatto });
    }
}

/* ---------- mosse ---------- */
fn viaggi(storia: &Storia) -> Result<&Viaggi, String> {
    storia.viaggi.as_ref().ok_or_else(|| sparito("viaggi.json"))
}
/// Il blocco «@viaggio» del nodo che ha aperto la carta.
fn blocco<'a>(storia: &'a Storia, nodo: &str) -> Result<(i64, i64, &'a [Meta]), String> {
    match storia.nodi.get(nodo).and_then(|n| n.speciale.as_ref()) {
        Some(Speciale::Viaggio { capitolo, scadenza, mete, .. }) => Ok((*capitolo, *scadenza, mete)),
        _ => Err(sparito(nodo)),
    }
}
/// Torna sui propri passi: le stesse strade al contrario, senza altri incontri.
fn al_contrario(w: &Viaggi, c: &Corsa) -> Result<Vec<Tappa>, String> {
    let mut l = vec![];
    for (k, t) in c.tappe[..=c.i].iter().enumerate().rev() {
        let fatta = if k == c.i { t.quota(c.fatti) } else { INTERA };
        if fatta <= 0 {
            continue;
        }
        let v = w.variante(t)?;
        let intera = if t.inverso { v.minuti } else { v.ritorno };
        l.push(Tappa { inverso: !t.inverso, inizio: INTERA - fatta, minuti: intera * fatta / INTERA, ..t.clone() });
    }
    Ok(l)
}
/// Ciò che la pagina deve far vedere di una mossa: la strada fatta e le notti, ognuna dopo il punto numero `dopo`.
#[derive(Default)]
struct Cammino {
    punti: Vec<Punto>,
    minuti: i64,
    soste: Vec<Value>,
    notte: bool,
}
impl Cammino {
    /// Si dorme qui: `paese` se c'è un tetto.
    fn sosta(&mut self, st: &Stato, paese: Option<&str>) {
        self.soste.push(json!({"dopo": self.punti.len().max(1) - 1, "paese": paese, "giorno": st.viaggio.giorno}));
    }
    fn evento(&self, w: &Viaggi, c: &Corsa, fine: &str) -> Result<Value, String> {
        Ok(json!({"t": "cammino", "punti": self.punti, "minuti": self.minuti, "soste": self.soste, "da": w.luogo(&c.da)?.nome, "a": w.luogo(&c.verso)?.nome, "fine": fine, "notte": self.notte}))
    }
}
impl Partita {
    pub(crate) fn apri_carta(&mut self, storia: &Storia, da: &str, giorno: i64) -> Fatto {
        let nodo = self.st.nodo.clone().unwrap_or_default();
        viaggi(storia)?.luogo(da)?;
        if giorno.max(1) > self.st.viaggio.giorno {
            // i giorni passati nella storia: si è mangiato e dormito
            self.st.giorno_nuovo(giorno.max(1));
            self.st.sazi_e_riposati();
        }
        self.st.metti_razioni(self.st.razioni());
        let v = &mut self.st.viaggio;
        v.luogo = da.into();
        v.carta = Some(Carta { nodo, corsa: None });
        Ok(())
    }
    /// Le mosse con la carta aperta.
    pub(crate) fn sulla_carta(&mut self, storia: &Storia, mossa: &str, m: &Value) -> Fatto {
        let w = viaggi(storia)?;
        let carta = self.st.viaggio.carta.clone().ok_or_else(|| sparito("carta"))?;
        if let Some(c) = &carta.corsa {
            if c.tiro.is_some() && mossa != "fato" {
                return Err("Prima il dado.".into());
            }
            if c.campo.is_some() && !matches!(mossa, "campo" | "rientra") {
                return Err("Prima decidete come passare la notte.".into());
            }
        }
        match (mossa, carta.corsa) {
            ("parti", None) => {
                let verso = m["verso"].as_str().unwrap_or("");
                let mete = blocco(storia, &carta.nodo)?.2;
                let Some(meta) = mete.iter().find(|x| x.a == verso && self.st.vero(storia, &x.se)) else { return Err("Quella destinazione adesso non è aperta.".into()) };
                let qui = self.st.viaggio.luogo.clone();
                if qui == meta.a {
                    self.st.viaggio.carta = None;
                    self.st.applica(storia, &meta.effetti)?;
                    return self.vai(storia, &meta.nodo);
                }
                let l = w.strade(&self.st, storia, &qui, verso, false);
                let Some(s) = l.into_iter().find(|s| m["via"].as_str() == Some(&s.via())) else { return Err("Quella strada adesso non è aperta.".into()) };
                let corsa = Corsa { da: qui, verso: verso.into(), arrivo: Some(meta.nodo.clone()), tappe: s.tappe, forzata: m["forzata"] == true, ..Default::default() };
                self.st.viaggio.carta = Some(Carta { nodo: carta.nodo, corsa: Some(corsa) });
                self.cammina(storia, Cammino::default())
            }
            ("razioni", None) if w.luogo(&self.st.viaggio.luogo)?.locanda => self.st.compra_razioni(m["n"].as_i64().unwrap_or(0)),
            ("riprendi", Some(_)) => self.cammina(storia, Cammino::default()),
            ("fato", Some(c)) => match &c.tiro {
                Some(t) => self.guarda_il_fato(storia, w, &c, t),
                None => Err("Adesso non si può.".into()),
            },
            ("campo", Some(c)) => {
                let Some(campo) = &c.campo else { return Err("Adesso non si può.".into()) };
                let dormi = m["dormi"] != false;
                let racconto = self.st.passa_la_sera(storia, campo, &m["mangia"], dormi, m["sicuro"] == true)?;
                self.metti(|c| (c.campo, c.dritto, c.notte) = (None, !dormi, dormi));
                if self.st.finita {
                    return Ok(());
                }
                if self.racconta(storia, w, self.st.viaggio.giorno, racconto) {
                    return Ok(());
                }
                let mut fatto = Cammino { punti: self.qui(w)?, ..Default::default() };
                if dormi {
                    fatto.sosta(&self.st, None);
                }
                self.cammina(storia, fatto)
            }
            ("rientra", Some(c)) if !c.deviata && c.arrivo.is_some() => {
                let tappe = al_contrario(w, &c)?;
                let sera = c.campo.is_some();
                let corsa = Corsa { da: c.verso, verso: c.da, arrivo: None, tappe, i: 0, fatti: 0, ..c };
                self.st.viaggio.carta = Some(Carta { nodo: carta.nodo, corsa: Some(corsa) });
                // dal campo si torna indietro domani: prima si passa la notte
                if sera { Ok(()) } else { self.cammina(storia, Cammino::default()) }
            }
            _ => Err("Adesso non si può.".into()),
        }
    }
    /// Il punto della strada in cui si è fermi.
    fn qui(&self, w: &Viaggi) -> Result<Vec<Punto>, String> {
        let c = self.st.viaggio.corsa().ok_or_else(|| sparito("corsa"))?;
        let t = c.tappe.get(c.i).ok_or_else(|| sparito("tappa"))?;
        Ok(w.pezzo(t, t.quota(c.fatti).min(INTERA - 1), INTERA)?[..1].to_vec())
    }
    /// Avanti fino all'arrivo, alla sera o al prossimo incontro.
    fn cammina(&mut self, storia: &Storia, mut fatto: Cammino) -> Fatto {
        let w = viaggi(storia)?;
        let nodo = self.st.viaggio.carta.as_ref().map(|c| c.nodo.clone()).unwrap_or_default();
        let capitolo = blocco(storia, &nodo)?.0;
        loop {
            let Some(c) = self.st.viaggio.corsa().cloned() else { return Err(sparito("corsa")) };
            let Some(t) = c.tappe.get(c.i) else {
                // arrivati
                if c.forzata && !c.dritto {
                    self.st.paga_la_marcia(w.giornata)?;
                }
                self.st.viaggio.luogo = c.verso.clone();
                self.st.evento(fatto.evento(w, &c, "arrivo")?);
                let Some(arrivo) = c.arrivo else {
                    if let Some(c) = &mut self.st.viaggio.carta {
                        c.corsa = None;
                    }
                    return Ok(());
                };
                self.st.viaggio.carta = None;
                if !c.deviata {
                    let meta = blocco(storia, &nodo)?.2.iter().find(|m| m.a == c.verso);
                    self.st.applica(storia, meta.map_or(&[], |m| &m.effetti))?;
                }
                return self.vai(storia, &arrivo);
            };
            let v = w.variante(t)?;
            // chi torna indietro non trova gli incontri scritti; chi è stato deviato dalla storia non trova niente
            let scritti = c.arrivo.is_some() && !c.deviata;
            let posto = !c.deviata && self.st.viaggio.oggi + self.st.attesi(storia, w, &c, capitolo)? < fato::massimo(&self.st.difficolta);
            if c.notte {
                fatto.notte = true;
                if fatto.punti.is_empty() {
                    fatto.punti = self.qui(w)?;
                }
                if let Some((i, _)) = if scritti { self.st.obbligato(storia, w, t, capitolo, true, (c.fatti, c.fatti))? } else { None } {
                    return self.comincia(storia, w, &fatto, i, true);
                }
                let strada = v.rischio_a(t.punto(c.fatti));
                if let Some(m) = self.st.colpo(c.ora.max(self.st.viaggio.minuti), GIORNO, true, |_| strada).filter(|_| posto) {
                    self.metti(|c| c.ora = m);
                    return self.tocca_al_dado(storia, w, &fatto, t, capitolo, m);
                }
                fatto.notte = false;
                let (notte, svegli) = (self.st.viaggio.giorno, self.st.viaggio.svegli);
                self.st.alba(c.dritto);
                self.metti(|c| (c.notte, c.dritto, c.ora) = (false, false, 0));
                let racconto = match svegli {
                    _ if c.dritto => None,
                    0 => None,
                    1 => Some("riposo"),
                    _ => Some("riposo_rotto"),
                };
                if self.racconta(storia, w, notte, racconto) {
                    return self.fermi(w, &fatto, "incontro");
                }
                continue;
            }
            let minuti = self.st.viaggio.minuti;
            match w.passo(&c.tappe, c.i, c.fatti, minuti, Ritmo { forzata: c.forzata, dritto: c.dritto })? {
                Passo::Notte(_) if c.dritto => self.metti(|c| (c.notte, c.ora) = (true, 0)), // le ultime ore prima dell'alba
                Passo::Notte(paese) => {
                    if c.forzata {
                        self.st.paga_la_marcia(w.giornata)?;
                    }
                    if fatto.punti.is_empty() {
                        fatto.punti = self.qui(w)?;
                    }
                    if let Some(p) = paese {
                        fatto.sosta(&self.st, Some(&w.luogo(&p)?.nome));
                        self.st.in_locanda();
                        continue;
                    }
                    let campo = self.st.accampa(&v.terreno, c.forzata);
                    self.st.viaggio.pesi = self.st.pesi();
                    self.metti(|c| (c.notte, c.ora, c.campo) = (true, 0, Some(campo)));
                    return self.fermi(w, &fatto, "campo");
                }
                Passo::Strada(fino) => {
                    let scritto = if scritti { self.st.obbligato(storia, w, t, capitolo, false, (c.fatti, fino))? } else { None };
                    let rischio = |m: i64| v.rischio_a(t.punto(c.fatti + m - minuti));
                    let caso = self.st.colpo(minuti, minuti + fino - c.fatti, false, rischio).filter(|_| posto);
                    // vince chi viene prima lungo la strada
                    let caso = caso.map(|m| c.fatti + m - minuti).filter(|m| scritto.is_none_or(|(_, s)| *m < s));
                    let fino = caso.or(scritto.map(|s| s.1)).unwrap_or(fino).clamp(c.fatti, fino);
                    unisci(&mut fatto.punti, w.pezzo(t, t.quota(c.fatti), t.quota(fino))?);
                    fatto.minuti += fino - c.fatti;
                    self.st.viaggio.minuti += fino - c.fatti;
                    self.metti(|c| c.fatti = fino);
                    if caso.is_some() {
                        return self.tocca_al_dado(storia, w, &fatto, t, capitolo, self.st.viaggio.minuti);
                    }
                    if let Some((i, _)) = scritto {
                        return self.comincia(storia, w, &fatto, i, false);
                    }
                    if fino >= t.minuti {
                        self.st.viaggio.luogo = w.fine(t)?.into();
                        self.metti(|c| (c.i, c.fatti) = (c.i + 1, 0));
                    }
                }
            }
        }
    }
    /// La pagina fa vedere il cammino fin qui, poi la carta resta aperta.
    fn fermi(&mut self, w: &Viaggi, fatto: &Cammino, perche: &str) -> Fatto {
        let c = self.st.viaggio.corsa().ok_or_else(|| sparito("corsa"))?;
        let e = fatto.evento(w, c, perche)?;
        self.st.evento(e);
        Ok(())
    }
    /// Un testo del campo, da leggere come un evento breve: uno per notte, e mai lo stesso due volte di fila. Vero se c'è qualcosa da leggere.
    fn racconta(&mut self, storia: &Storia, w: &Viaggi, notte: i64, quale: Option<&str>) -> bool {
        let Some(quale) = quale.filter(|q| self.st.viaggio.detto.as_ref().is_none_or(|(n, k)| *n != notte && k != q)) else { return false };
        let testo = w.campo.get(quale).map(|l| self.st.componi(storia, l)).unwrap_or_default();
        if testo.is_empty() {
            return false;
        }
        self.st.viaggio.detto = Some((notte, quale.into()));
        self.leggi_sulla_carta(testo, CAMPO);
        true
    }
    /// Un testo sopra la carta, che poi si riapre.
    fn leggi_sulla_carta(&mut self, testo: Vec<Value>, sospeso: &str) {
        let st = &mut self.st;
        (st.risposta, st.dopo) = (Some(testo.into()), st.viaggio.carta.as_ref().map(|c| c.nodo.clone()));
        self.metti(|c| c.sospeso = Some(sospeso.into()));
    }
    /// Un'ora ha detto di sì: si tira il d100, e il numero resta scritto prima che qualcuno lo veda.
    fn tocca_al_dado(&mut self, storia: &Storia, w: &Viaggi, fatto: &Cammino, t: &Tappa, capitolo: i64, minuto: i64) -> Fatto {
        let c = self.st.viaggio.corsa().cloned().ok_or_else(|| sparito("corsa"))?;
        let tiro = self.st.tira_il_fato(storia, w, &c, t, capitolo, minuto)?;
        self.st.viaggio.oggi += 1;
        self.st.viaggio.svegli += c.notte as i64;
        self.metti(|c| c.tiro = Some(tiro));
        self.fermi(w, fatto, "tiro")
    }
    /// Un incontro della storia, che non passa dal dado.
    fn comincia(&mut self, storia: &Storia, w: &Viaggi, fatto: &Cammino, i: &Incontro, notte: bool) -> Fatto {
        self.fermi(w, fatto, "incontro")?;
        self.st.viaggio.oggi += 1;
        self.st.viaggio.svegli += notte as i64;
        self.entra_in(storia, w, i, None)
    }
    /// Si apre la scena di un incontro scritto. `n`: il numero del dado.
    fn entra_in(&mut self, storia: &Storia, w: &Viaggi, i: &Incontro, n: Option<&Tiro>) -> Fatto {
        let c = self.st.viaggio.corsa().cloned().ok_or_else(|| sparito("corsa"))?;
        let v = w.variante(c.tappe.get(c.i).ok_or_else(|| sparito("tappa"))?)?;
        if n.is_some() || !i.nota.is_empty() {
            let quando = n.map_or_else(|| fato::orologio(self.st.viaggio.minuti, w.giornata, c.notte), |t| t.quando.clone());
            let fatto = self.st.interpola(storia, &i.nota);
            self.st.annota(w, v, quando, c.notte, n.map(|t| t.n), fatto);
        }
        self.st.viaggio.consumati.insert(i.id.clone());
        if i.ripetibile {
            self.st.viaggio.recenti.push(i.id.clone());
        }
        self.metti(|c| c.sospeso = Some(i.id.clone()));
        self.st.applica(storia, &i.effetti)?;
        self.vai(storia, &i.ingresso)
    }
    /// Il numero è stato visto: comincia ciò che ha portato.
    fn guarda_il_fato(&mut self, storia: &Storia, w: &Viaggi, c: &Corsa, t: &Tiro) -> Fatto {
        self.metti(|c| c.tiro = None);
        if let Some(i) = t.incontro.as_ref().and_then(|id| w.incontri.iter().find(|i| i.id == *id)) {
            return self.entra_in(storia, w, i, Some(t));
        }
        // un evento breve: chi, che cosa, come va a finire
        let v = w.variante(c.tappe.get(c.i).ok_or_else(|| sparito("tappa"))?)?;
        let st = &mut self.st;
        let mut dadi = st.dadi(&format!("breve {} {}", st.viaggio.giorno, t.minuto));
        let vuota = fato::Tabella::default();
        let l = w.casuali.get(&t.fascia).unwrap_or(&vuota);
        // chi cammina di notte non è al campo e non vede il sole: gli va bene solo ciò che capita a ogni ora
        let al_buio = !t.notte && (c.notte || c.dritto);
        let buono = |p: &fato::Pezzo| p.notte.is_none_or(|n| n == t.notte && !al_buio) && (p.terreni.is_empty() || p.terreni.contains(&v.terreno));
        let pezzi: Vec<&fato::Pezzo> = [&l.chi, &l.cosa, &l.esito].into_iter().filter_map(|l| fato::pesca(l, buono, |p| &p.testo, &mut st.viaggio.recenti, &mut dadi)).collect();
        let blocchi: Vec<Blocco> = pezzi.iter().enumerate().map(|(i, p)| Blocco { testo: p.testo.clone(), p: Some(i as i64 / 2 + 1), ..Default::default() }).collect();
        let detto = st.componi(storia, &blocchi);
        if detto.is_empty() {
            return Ok(());
        }
        let fatto = detto.iter().filter_map(|b| b["testo"].as_str()).collect::<Vec<_>>().join(" ");
        st.annota(w, v, t.quando.clone(), t.notte, Some(t.n), fato::prima_frase(&fatto).into());
        for p in &pezzi {
            st.applica(storia, &p.effetti)?;
            st.viaggio.perde(c.notte, p.minuti);
        }
        self.leggi_sulla_carta(detto, BREVE);
        Ok(())
    }
    /// Lo sfondo e il nome della strada, se si sta leggendo un evento breve o un testo del campo.
    pub(crate) fn per_strada<'a>(&self, storia: &'a Storia) -> Option<(Option<&'a str>, &'a str)> {
        let c = self.st.viaggio.corsa().filter(|c| matches!(c.sospeso.as_deref(), Some(BREVE | CAMPO)))?;
        let (w, t) = (storia.viaggi.as_ref()?, c.tappe.get(c.i)?);
        Some((w.tratte.get(&t.tratta)?.luogo.as_deref(), &w.variante(t).ok()?.nome))
    }
    fn metti(&mut self, f: impl FnOnce(&mut Corsa)) {
        if let Some(c) = self.st.viaggio.corsa_mut() {
            f(c);
        }
    }
    /// La storia sta per entrare in `id`: se è il rientro dell'incontro in corso si torna sulla carta, e la scena non si apre.
    pub(crate) fn rientra_sulla_carta(&mut self, storia: &Storia, id: &str) -> Result<bool, String> {
        let Some((carta, c)) = self.st.viaggio.carta.clone().and_then(|c| Some((c.nodo, c.corsa?))) else { return Ok(false) };
        let Some(sospeso) = &c.sospeso else { return Ok(false) };
        let w = viaggi(storia)?;
        if sospeso == BREVE {
            // un evento breve finisce sempre dov'è cominciato
            return if id == carta { self.sulla_strada(carta, Corsa { sospeso: None, ..c }) } else { Ok(false) };
        }
        if sospeso == CAMPO {
            if id != carta {
                return Ok(false);
            }
            let dorme = c.notte && !c.dritto;
            self.sulla_strada(carta, Corsa { sospeso: None, ..c })?;
            let mut fatto = Cammino { punti: self.qui(w)?, ..Default::default() };
            if dorme {
                fatto.sosta(&self.st, None);
            }
            return self.cammina(storia, fatto).map(|_| true);
        }
        let i = w.incontri.iter().find(|i| i.id == *sospeso).ok_or_else(|| sparito(sospeso))?;
        let Some(r) = i.rientri.iter().find(|r| r.nodo == id) else { return Ok(false) };
        let costo = i.costi.iter().find(|x| self.st.vero(storia, &x.se)).map_or(0, |x| x.minuti);
        self.st.viaggio.perde(c.notte, costo);
        let nuova = match &r.verso {
            None => Corsa { sospeso: None, ..c },
            Some(verso) => Corsa { verso: verso.clone(), arrivo: Some(r.nodo.clone()), tappe: self.devia(storia, w, &c, verso, r.minuti)?, i: 0, fatti: 0, deviata: true, sospeso: None, ..c },
        };
        self.sulla_strada(carta, nuova)
    }
    /// Si torna sulla carta, con questo cammino da finire.
    fn sulla_strada(&mut self, carta: String, corsa: Corsa) -> Result<bool, String> {
        let st = &mut self.st;
        st.viaggio.carta = Some(Carta { nodo: carta.clone(), corsa: Some(corsa) });
        st.percorso.push(carta.clone());
        st.nodo = Some(carta);
        st.scadono(&["scena", "luogo"]);
        (st.risposta, st.dopo, st.confronto) = (None, None, None);
        Ok(true)
    }
    /// Da metà strada fino a `verso`, avanti o indietro: la via più corta. `minuti`: quanto ci vuole in tutto, se lo dice la storia.
    fn devia(&self, storia: &Storia, w: &Viaggi, c: &Corsa, verso: &str, minuti: Option<i64>) -> Result<Vec<Tappa>, String> {
        let t = c.tappe.get(c.i).ok_or_else(|| sparito("tappa"))?;
        let quota = t.quota(c.fatti).clamp(0, INTERA - 1);
        let avanti = Tappa { inizio: quota, minuti: t.minuti - c.fatti, ..t.clone() };
        let indietro = al_contrario(w, &Corsa { tappe: vec![t.clone()], i: 0, ..c.clone() })?;
        let mut vie = vec![];
        for (primo, da) in [(Some(avanti), w.fine(t)?), (indietro.into_iter().next(), w.fine(&Tappa { inverso: !t.inverso, ..t.clone() })?)] {
            let resto = if da == verso { Some(vec![]) } else { w.strade(&self.st, storia, da, verso, true).into_iter().next().map(|s| s.tappe) };
            if let Some(r) = resto {
                vie.push(primo.into_iter().chain(r).collect::<Vec<_>>());
            }
        }
        let tot = |l: &Vec<Tappa>| l.iter().map(|t| t.minuti).sum::<i64>();
        let mut via = vie.into_iter().min_by_key(tot).ok_or_else(|| sparito(verso))?;
        if let Some(m) = minuti {
            let (prima, mut resta, n) = (tot(&via).max(1), m, via.len());
            for (k, t) in via.iter_mut().enumerate() {
                t.minuti = if k + 1 == n { resta } else { m * t.minuti / prima };
                resta -= t.minuti;
            }
        }
        Ok(via)
    }
    /// Dopo un aggiornamento della storia: se la strada non c'è più si riparte dalla carta. Vero se qualcosa è cambiato.
    pub(crate) fn allinea_viaggio(&mut self, storia: &Storia) -> bool {
        let st = &mut self.st;
        let Some(c) = &st.viaggio.carta else { return false };
        let buono = || {
            let w = viaggi(storia)?;
            blocco(storia, &c.nodo)?;
            w.luogo(&st.viaggio.luogo)?;
            if let Some(c) = &c.corsa {
                w.luogo(&c.da)?;
                w.luogo(&c.verso)?;
                c.tappe.iter().try_for_each(|t| w.variante(t).map(|_| ()))?;
                let c_e = c.arrivo.as_ref().is_none_or(|n| storia.nodi.contains_key(n)) && c.sospeso.as_ref().is_none_or(|s| matches!(s.as_str(), BREVE | CAMPO) || w.incontri.iter().any(|i| i.id == *s));
                return if c_e { Ok(()) } else { Err(sparito("arrivo")) };
            }
            Ok::<(), String>(())
        };
        if buono().is_ok() && (!st.viaggio.aperta() || st.nodo.as_ref() == Some(&c.nodo)) {
            return false;
        }
        st.viaggio.carta = None;
        true
    }

    /* ---------- vista ---------- */
    pub(crate) fn vista_viaggio(&self, storia: &Storia) -> Result<Value, String> {
        let (st, w) = (&self.st, viaggi(storia)?);
        let v = &st.viaggio;
        let carta = v.carta.as_ref().ok_or_else(|| sparito("carta"))?;
        let (_, scadenza, mete) = blocco(storia, &carta.nodo)?;
        let mut o = json!({"giorno": v.giorno, "minuti": v.minuti, "giornata": w.giornata, "scadenza": (scadenza > 0).then_some(scadenza)});
        o["cibo"] = json!({"razioni": st.razioni(), "bacche": st.bacche, "persone": st.persone(), "prezzo": Value::Null});
        let arrivo = |tappe: &[Tappa], fatti: i64, r: Ritmo, notte: bool| w.prevedi(tappe, fatti, (v.giorno, if notte { v.ritardo } else { v.minuti }), r, notte);
        if let Some(c) = &carta.corsa {
            let t = c.tappe.get(c.i).ok_or_else(|| sparito("tappa"))?;
            let punti = w.linea(&c.tappe[c.i..], c.fatti)?;
            let resta = c.tappe[c.i..].iter().map(|t| t.minuti).sum::<i64>() - c.fatti;
            let verso = w.luogo(&c.verso)?;
            let r = Ritmo { forzata: c.forzata, dritto: c.dritto };
            o["fase"] = json!(if c.tiro.is_some() { "dado" } else if c.campo.is_some() { "campo" } else { "fermo" });
            o["notte"] = json!(c.notte);
            o["dritto"] = json!(c.dritto);
            o["qui"] = json!({"nome": "", "punto": punti.first().copied().unwrap_or(w.luogo(&v.luogo)?.punto)});
            o["verso"] = json!({"nome": verso.nome, "punto": verso.punto, "minuti": resta, "arrivo": arrivo(&c.tappe[c.i..], c.fatti, r, c.notte)?.json(), "punti": punti, "strada": w.variante(t)?.nome, "deviata": c.deviata});
            if !c.deviata && c.arrivo.is_some() {
                let tappe = al_contrario(w, c)?;
                let indietro: i64 = tappe.iter().map(|t| t.minuti).sum();
                o["indietro"] = json!({"nome": w.luogo(&c.da)?.nome, "minuti": indietro, "arrivo": arrivo(&tappe, 0, r, c.notte)?.json()});
            }
            if let Some(t) = &c.tiro {
                o["dado"] = json!({"n": t.n, "quando": t.quando, "notte": t.notte});
            }
            if let Some(campo) = &c.campo {
                o["campo"] = st.vista_campo(campo)?;
                o["campo"]["dritto"] = arrivo(&c.tappe[c.i..], c.fatti, Ritmo { dritto: true, ..r }, false)?.json();
            }
            return Ok(o);
        }
        let qui = w.luogo(&v.luogo)?;
        if qui.locanda {
            o["cibo"]["prezzo"] = json!((1..=5).map(|n| st.costo_razioni(n * st.persone())).collect::<Vec<_>>());
        }
        o["fase"] = json!("scelta");
        o["qui"] = json!({"nome": qui.nome, "punto": qui.punto});
        let mut l = vec![];
        for m in mete.iter().filter(|m| st.vero(storia, &m.se)) {
            let d = w.luogo(&m.a)?;
            if m.a == v.luogo {
                l.push(json!({"verso": m.a, "nome": d.nome, "punto": d.punto, "resta": true, "strade": []}));
                continue;
            }
            let mut strade = vec![];
            for s in w.strade(st, storia, &v.luogo, &m.a, false) {
                let ritmo = |forzata| Ritmo { forzata, dritto: false };
                let (calma, forzata) = (arrivo(&s.tappe, 0, ritmo(false), false)?, arrivo(&s.tappe, 0, ritmo(true), false)?);
                let vie = s.tappe.iter().map(|t| w.variante(t)).collect::<Result<Vec<_>, _>>()?;
                let unici = |f: fn(&Variante) -> &str| {
                    let mut l: Vec<&str> = vec![];
                    vie.iter().map(|v| f(v)).filter(|x| !x.is_empty()).for_each(|x| if !l.contains(&x) { l.push(x) });
                    l
                };
                let per = s.tappe[..s.tappe.len() - 1].iter().map(|t| Ok(w.luogo(w.fine(t)?)?.nome.as_str())).collect::<Result<Vec<_>, String>>()?;
                strade.push(json!({
                    "via": s.via(), "nome": unici(|v| &v.nome).join(", poi "), "motivo": unici(|v| &v.motivo).join(" "), "per": per, "terreno": unici(|v| &v.terreno),
                    "km": vie.iter().map(|v| v.km).sum::<f64>(), "minuti": s.minuti, "arrivo": calma.json(),
                    // la marcia forzata si propone solo se fa risparmiare una notte
                    "forzata": (forzata.giorno < calma.giorno).then(|| { let mut f = forzata.json(); f["servono"] = json!(forzata.fuori * st.persone()); f }),
                    "rischio": s.rischio, "servono": calma.fuori * st.persone(), "punti": w.linea(&s.tappe, 0)?,
                }));
            }
            if !strade.is_empty() {
                l.push(json!({"verso": m.a, "nome": d.nome, "punto": d.punto, "strade": strade}));
            }
        }
        o["mete"] = l.into();
        Ok(o)
    }
}
