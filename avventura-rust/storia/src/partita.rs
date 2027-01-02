//! Lo stato della partita e le mosse. Porta motore.js; il JSON dello stato è lo stesso.
use crate::schede::{self as sk, n, t};
use crate::testi::{falso, riempi, Blocco, Costo, Effetto, Nodo, Opzione, Passaggio, Prova, Speciale, Storia, Variabile};
use crate::incanti::Attivo;
use crate::viaggio::Viaggio;
use crate::{creazione, origine, PROTAGONISTI};
use regole::difficolta::{livello, predefinita};
use regole::catalogo::mappe;
use regole::schede::{intero, personaggio, pf_massimi, vero, Oggetto, ABILITA, CAR, NOMI_CAR, PERSONAGGI};
use regole::{Battaglia, Definizione, Opzioni, Rng};
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

/// Dove resta scritto l'inizio uscito. Sta nel salvataggio e non si manda mai alla pagina.
pub const TIRO: &str = "tiro_inizio";
/// I testi delle scelte fatte: si scrivono salvando e si leggono solo per adattare il salvataggio.
pub const NOMI_SCELTE: &str = "nomi_scelte";
/// Prima della caratteristica, fra i campi in più dello stato: `peso_sag`.
pub(crate) const PESO: &str = "peso_";
const MASSIMO_GRUPPO: usize = 8;
pub(crate) type Fatto = Result<(), String>;

#[derive(Clone, Debug)]
pub(crate) struct InConfronto {
    pub id: String,
    pub i: usize,
    pub pazienza: i64,
    pub sbloccate: Vec<String>,
    pub sbagli: usize,
}
/// Tutto tranne la battaglia in corso e le mappe lasciate, che pesano e si tengono a parte.
#[derive(Clone, Debug)]
pub struct Stato {
    pub storia: String,
    pub id: String,
    pub passi: i64,
    pub protagonista: String,
    pub proprio: bool,
    pub senza_ritorno: bool,
    pub seme: Value,
    pub rng: Rng,
    pub nodo: Option<String>,
    pub percorso: Vec<String>,
    pub variabili: Oggetto,
    pub oggetti: Vec<String>,
    pub monete: i64,
    pub pozioni: i64,
    pub gruppo: Vec<Oggetto>,
    pub temporanei: Vec<Oggetto>,
    /// no, auto o manuale.
    pub guida: String,
    pub guida_per_id: Oggetto,
    pub tutorial: Option<String>,
    pub diario: Vec<String>,
    pub risposta: Option<Value>,
    pub dopo: Option<String>,
    pub usate: BTreeMap<String, Vec<usize>>,
    pub(crate) confronto: Option<InConfronto>,
    pub visioni: Vec<Value>,
    pub finita: bool,
    pub morte: bool,
    pub eventi: Vec<Value>,
    /// Gli eventi della mossa sono quelli della battaglia: non si copiano.
    pub eventi_battaglia: bool,
    /// Incantesimi lanciati fuori dalla battaglia e ancora attivi.
    pub incantesimi: Vec<Attivo>,
    pub bacche: i64,
    pub viaggio: Viaggio,
    /// Il livello di difficoltà: uno di `regole::difficolta`.
    pub difficolta: String,
    pub(crate) altro: Oggetto,
}
pub struct Partita {
    pub st: Stato,
    pub battaglia: Option<Battaglia>,
    pub mappe: Oggetto,
}
/// Come comincia una partita.
pub struct Avvio<'a> {
    pub protagonista: &'a str,
    pub senza_ritorno: bool,
    pub seme: Value,
    pub id: &'a str,
    /// Le scelte di `creazione`, oppure None per un personaggio pronto.
    pub proprio: Option<&'a Value>,
}

fn no<T>(t: impl Into<String>) -> Result<T, String> {
    Err(t.into())
}
fn interno(t: impl std::fmt::Display) -> String {
    format!("Errore interno: {t}")
}
/// Come `String(x)` in JavaScript, per i valori che una variabile può avere.
fn a_testo(v: &Value) -> String {
    v.as_str().map_or_else(|| v.to_string(), String::from)
}
pub(crate) fn mappa(id: &str) -> Result<Definizione, String> {
    Definizione::leggi(mappe().get(id).ok_or_else(|| interno(format!("mappa sconosciuta: {id}")))?).map_err(interno)
}

/* ---------- lettura dello stato ---------- */
/// Probabilità di riuscire quando si può contare sul d6 di un bardo, tirato solo se serve. `serve`: quanto deve fare il d20.
fn con_ispirazione(serve: i32, vantaggio: i32, guida: bool, fortuna: bool) -> f64 {
    let dado = |manca: i32| if manca > 6 { 0.0 } else { (7 - manca) as f64 / 6.0 };
    let una = |n: i32| match serve - n {
        ..=0 => 1.0,
        manca @ 1..=4 if guida => (1..=4).map(|d| if d >= manca { 1.0 } else { dado(manca - d) }).sum::<f64>() / 4.0,
        manca => dado(manca),
    };
    (1..=20).map(|n| regole::stirpe::peso(n, vantaggio, fortuna) * una(n)).sum()
}
impl Stato {
    pub(crate) fn tutti(&self) -> impl Iterator<Item = &Oggetto> {
        self.gruppo.iter().chain(&self.temporanei)
    }
    pub(crate) fn tutti_mut(&mut self) -> impl Iterator<Item = &mut Oggetto> {
        self.gruppo.iter_mut().chain(&mut self.temporanei)
    }
    pub(crate) fn scheda(&self, id: &str) -> Option<&Oggetto> {
        self.tutti().find(|p| t(p, "id") == id)
    }
    pub(crate) fn scheda_mut(&mut self, id: &str) -> Option<&mut Oggetto> {
        self.tutti_mut().find(|p| t(p, "id") == id)
    }
    pub(crate) fn io(&self) -> &Oggetto {
        self.scheda(&self.protagonista).expect("il protagonista è sempre nel gruppo")
    }
    pub(crate) fn possiede(&self, id: &str) -> bool {
        if id == "pozione" { self.pozioni > 0 } else { self.oggetti.iter().any(|o| o == id) }
    }
    fn in_piedi(&self, id: &str) -> bool {
        self.scheda(id).is_some_and(|p| n(p, "pf") > 0)
    }
    /// Valore di un nome: prima quelli speciali in sola lettura, poi le variabili.
    pub(crate) fn leggi(&self, storia: &Storia, nome: &str) -> Value {
        let p = self.io();
        let uno = |b: bool| json!(b as i32);
        let trovato = match nome.split_once('.') {
            None => match nome {
                "protagonista" => Some(json!(self.protagonista)),
                "classe" | "razza" => Some(json!(sk::chiave(p, nome))),
                "proprio" => Some(uno(self.proprio)),
                "genere" => p.get("genere").cloned(),
                "liv" | "pf" => Some(json!(n(p, nome))),
                "monete" => Some(json!(self.monete)),
                "pozioni" => Some(json!(self.pozioni)),
                "razioni" => Some(json!(self.razioni())),
                "modo" => Some(json!(self.modo())),
                "background" | "privilegio" => Some(self.background(nome)),
                "allineamento" => self.leggi_allineamento(None),
                "devoto" | "credente" | "culto" | "divinita" | "pantheon" | "indole" | "fede" => self.leggi_fede(nome),
                _ => None,
            },
            Some((a, b)) => match a {
                "allineamento" => self.leggi_allineamento(Some(b)),
                "car" => sk::dentro(p, "car", b).map(|n| json!(n)),
                "bonus" => sk::bonus_abilita(p, b).map(|n| json!(n)),
                "passivo" => sk::bonus_abilita(p, b).map(|n| json!(10 + n)),
                "presente" => Some(uno(self.in_piedi(b))),
                "attiva" => Some(uno(self.attiva(b))),
                // il nodo di adesso non conta: è sempre l'ultimo del percorso
                "visto" => Some(uno(self.percorso.split_last().is_some_and(|(_, prima)| prima.iter().any(|x| x == b)))),
                "ha" => Some(uno(match b.strip_prefix("magia_") {
                    Some(m) => sk::contiene(p, "magie", m),
                    None => b.strip_prefix("dote_").map_or_else(|| self.possiede(b), |d| regole::classi::ha_dote(p, d)),
                })),
                "lingua" => Some(uno(origine::lingue(p).iter().any(|l| l == b))),
                "strumento" => Some(uno(p.get("background").is_some_and(|x| creazione::lista(x.get("strumenti")).contains(&b)))),
                _ => None,
            },
        };
        trovato
            .or_else(|| self.variabili.get(nome).filter(|v| !v.is_null()).cloned())
            .or_else(|| storia.variabili.get(nome).map(|v| v.iniziale.clone()))
            .unwrap_or_else(|| json!(0))
    }
    /// «nessuno» per i personaggi pronti; chi è stato creato prima dei background ne ha uno personalizzato.
    fn background(&self, che: &str) -> Value {
        let b = self.io().get("background").unwrap_or(&Value::Null);
        match b[if che == "background" { "id" } else { che }].as_str() {
            Some(x) => json!(x),
            None if self.proprio && che == "background" => json!(origine::PERSONALIZZATO),
            None => json!("nessuno"),
        }
    }
    pub(crate) fn vero(&self, storia: &Storia, se: &Option<crate::testi::Se>) -> bool {
        se.as_ref().is_none_or(|se| se.vale(&|n| self.leggi(storia, n)))
    }
    pub fn modo(&self) -> &'static str {
        if self.senza_ritorno { "senza_ritorno" } else { "normale" }
    }
    /// Il luogo di adesso: quello del nodo, o l'ultimo indicato.
    pub(crate) fn luogo<'a>(&self, storia: &'a Storia) -> Option<&'a str> {
        self.percorso.iter().rev().filter_map(|n| storia.nodi.get(n)?.luogo.as_deref()).find(|l| !l.is_empty())
    }
    pub(crate) fn nodo<'a>(&self, storia: &'a Storia) -> Result<&'a Nodo, String> {
        let id = self.nodo.as_deref().unwrap_or("null");
        storia.nodi.get(id).ok_or_else(|| interno(format!("il nodo «{id}» non esiste in questa versione della storia")))
    }

    /* ---------- testi ---------- */
    pub(crate) fn interpola(&self, storia: &Storia, t0: &str) -> String {
        let p = self.io();
        riempi(t0, |x, prima| {
            if x == "nome" {
                return Ok(t(p, "nome").into());
            }
            if let Some(v) = x.strip_prefix("v:") {
                return Ok(a_testo(&self.leggi(storia, v.trim())));
            }
            if x == "dio" || x == "simbolo" || x.starts_with("dio:") {
                return Ok(self.nomina_dio(x, prima).unwrap_or_default());
            }
            let f: Vec<&str> = x.split('|').collect();
            let i = match t(p, "genere") {
                "f" => 1,
                "n" => 2, // la terza forma, neutra, è facoltativa
                _ => 0,
            };
            Ok(f.get(i).unwrap_or(&f[0]).to_string())
        })
        .unwrap_or_default()
    }
    /// I blocchi visibili adesso. Le righe di narrazione dello stesso paragrafo si uniscono.
    pub(crate) fn componi<'a>(&self, storia: &Storia, blocchi: impl IntoIterator<Item = &'a Blocco>) -> Vec<Value> {
        let mut o: Vec<Value> = vec![];
        let mut ultimo: Option<&Blocco> = None;
        let pieno = |s: &Option<String>| s.clone().filter(|s| !s.is_empty());
        for b in blocchi {
            if !self.vero(storia, &b.se) {
                continue;
            }
            let testo = match self.altro.get(crate::adatta::ADATTATE).and_then(|a| a[&b.testo].as_str()).filter(|_| b.adatta) {
                Some(t) => t.to_string(),
                None => self.interpola(storia, &b.testo),
            };
            let chi = pieno(&b.chi);
            if chi.is_none() && ultimo.is_some_and(|u| pieno(&u.chi).is_none() && u.p == b.p) {
                if let Some(v) = o.last_mut() {
                    v["testo"] = json!(format!("{} {testo}", v["testo"].as_str().unwrap_or("")));
                }
                continue;
            }
            let mio = chi.as_deref() == Some("Io");
            let (chi, img) = if mio {
                let img = if self.proprio { self.io().get("ritratto").cloned().unwrap_or(Value::Null) } else { json!(self.protagonista) };
                (json!(t(self.io(), "nome")), img)
            } else {
                (json!(chi), json!(pieno(&b.img)))
            };
            o.push(json!({"chi": chi, "umore": pieno(&b.umore), "img": img, "testo": testo}));
            ultimo = Some(b);
        }
        o
    }

    /* ---------- nodi ---------- */
    pub(crate) fn passaggio<'a>(&self, storia: &Storia, nodo: &'a Nodo) -> Option<&'a Passaggio> {
        nodo.passaggi.iter().find(|p| self.vero(storia, &p.se))
    }
    /// Il blocco speciale ancora da mostrare.
    pub(crate) fn speciale<'a>(&self, storia: &Storia, nodo: &'a Nodo) -> Option<&'a Speciale> {
        let s = nodo.speciale.as_ref()?;
        let gia = matches!(s, Speciale::Livello { liv, .. } if n(self.io(), "liv") >= *liv);
        (self.vero(storia, s.se()) && !gia).then_some(s)
    }
    /// Chi spende i punti di Imposizione delle mani: il protagonista, oppure il compagno indicato, se c'è e sa farlo.
    fn chi_paga(&self, c: &Costo) -> Option<&Oggetto> {
        let di = c.di.as_deref().filter(|d| !d.is_empty());
        if di == Some(&self.protagonista) {
            return None;
        }
        self.scheda(di.unwrap_or(&self.protagonista)).filter(|p| n(p, "pf") > 0 && sk::pieno(p, "ris", "mani").unwrap_or(0) != 0)
    }
    pub(crate) fn offerte<'a>(&self, storia: &Storia, nodo: &'a Nodo) -> Vec<(usize, &'a Opzione)> {
        let usate = self.nodo.as_ref().and_then(|id| self.usate.get(id));
        let c_e = |(i, o): &(usize, &Opzione)| {
            !usate.is_some_and(|l| l.contains(i))
                && self.vero(storia, &o.se)
                && o.costo.as_ref().is_none_or(|c| c.cosa != "mani" || self.chi_paga(c).is_some())
                && o.prova.as_ref().and_then(|p| p.di.as_ref()).is_none_or(|di| *di != self.protagonista && self.in_piedi(di))
        };
        nodo.opzioni.iter().enumerate().filter(c_e).collect()
    }
    pub(crate) fn mancanza(&self, storia: &Storia, c: &Option<Costo>) -> Option<String> {
        let c = c.as_ref()?;
        let (basta, detto) = match c.cosa.as_str() {
            "monete" => (self.monete >= c.n, "Non hai abbastanza monete.".to_string()),
            "mani" => (self.chi_paga(c).is_some_and(|p| sk::dentro(p, "ris", "mani").unwrap_or(0) as i64 >= c.n), "Non bastano i punti di Imposizione delle mani.".into()),
            "pozzo" => (sk::dentro(self.io(), "ris", "pozzo").unwrap_or(0) as i64 >= c.n, "L’hai già usata: torna con un riposo lungo.".into()),
            "pozione" => (self.pozioni >= c.n, "Non avete pozioni.".into()),
            id => (self.possiede(id), format!("Ti serve: {}.", nome_oggetto(storia, id))),
        };
        (!basta).then_some(detto)
    }
    /// La difficoltà vera di una prova, col livello scelto.
    fn cd(&self, p: &Prova) -> i32 {
        p.cd + regole::difficolta::prove(&self.difficolta)
    }
    pub(crate) fn dati_prova(&self, p: &Prova) -> Result<Oggetto, String> {
        let cd = self.cd(p);
        let s = self.scheda(p.di.as_deref().unwrap_or(&self.protagonista)).ok_or_else(|| interno("la prova è di chi non c'è"))?;
        let bonus = if p.salvezza { sk::bonus_salvezza(s, &p.abilita) } else { sk::bonus_prova(s, &p.abilita) }.ok_or_else(|| interno(format!("abilità sconosciuta: {}", p.abilita)))?;
        let nome = match CAR.iter().position(|c| *c == p.abilita) {
            Some(i) if p.salvezza => json!(format!("Tiro salvezza su {}", NOMI_CAR[i])),
            Some(i) => json!(NOMI_CAR[i]),
            None => ABILITA[&p.abilita][0].clone(),
        };
        // la cotta di maglia dà svantaggio alla Furtività (SRD pp. 69-70)
        let cotta = p.abilita == "furtivita" && matches!(sk::chiave(s, "classe").as_str(), "paladino" | "chierico" | "guerriero" | "guerriera");
        // allo stremo: svantaggio alle prove dal primo livello, ai tiri salvezza dal terzo (SRD, sfinimento)
        let sfinito = sk::dentro(s, "ris", "sfinito").unwrap_or(0) >= if p.salvezza { 3 } else { 1 };
        let mio = t(s, "id") == self.protagonista;
        let car = if CAR.contains(&&*p.abilita) { p.abilita.as_str() } else { ABILITA[&p.abilita][1].as_str().unwrap_or("") };
        let pesa = mio && !p.salvezza && self.altro.contains_key(&format!("{PESO}{car}"));
        let furtivo = p.abilita == "furtivita";
        let coperto = furtivo && (sk::contiene(s, "portati", "sp_mantello") || self.incantesimi.iter().any(|a| &*a.m.id == "invisibilita" && a.su.iter().any(|x| x == t(s, "id"))));
        let bonus = bonus + if furtivo && self.attiva("passare_senza_tracce") { 10 } else { 0 };
        let vantaggio = (p.vantaggio > 0 || coperto) as i32 - (p.vantaggio < 0 || cotta || sfinito || pesa) as i32;
        // con Guida un d4 in più: la probabilità è la media dei quattro casi
        let dadi: &[i32] = if !p.salvezza && self.chi_guida().is_some() { &[1, 2, 3, 4] } else { &[0] };
        let fortuna = s.get("stirpe").is_some_and(|s| vero(s.get("fortuna")));
        let una = |d: &i32| {
            if fortuna {
                return (1..=20).filter(|n| n + bonus + d >= cd).map(|n| regole::stirpe::peso(n, vantaggio, true)).sum();
            }
            let x = ((21 + bonus + d - cd) as f64 / 20.0).clamp(0.0, 1.0);
            if vantaggio > 0 { 1.0 - (1.0 - x) * (1.0 - x) } else if vantaggio < 0 { x * x } else { x }
        };
        let bardo = self.chi_ispira(t(s, "id")).is_some();
        let mut x = dadi.iter().map(una).sum::<f64>() / dadi.len() as f64;
        if sk::dentro(s, "ris", "eroica").unwrap_or(0) > 0 {
            let d6: &[i32] = if bardo { &[1, 2, 3, 4, 5, 6] } else { &[0] };
            let tutti: Vec<i32> = dadi.iter().flat_map(|a| d6.iter().map(move |b| a + b)).collect();
            x = regole::stirpe::con_eroica(cd - bonus, vantaggio, &tutti);
        } else if bardo {
            x = con_ispirazione(cd - bonus, vantaggio, dadi.len() > 1, fortuna);
        }
        let Value::Object(mut o) = json!({"abilita": p.abilita, "nome": nome, "cd": cd, "bonus": bonus, "chi": s["id"], "vantaggio": vantaggio, "probabilita": (100.0 * x + 0.5).floor() as i32}) else { unreachable!() };
        if p.salvezza {
            o.insert("salvezza".into(), json!(true));
        }
        if pesa {
            o.insert("pesa".into(), json!(true));
        }
        Ok(o)
    }

    /* ---------- effetti ---------- */
    pub(crate) fn evento(&mut self, v: Value) {
        self.eventi.push(v);
    }
    fn assegna(&mut self, storia: &Storia, nome: &str, v: Value) {
        let v = match (storia.variabili.get(nome), v.as_i64()) {
            (Some(Variabile { min, max: Some(max), .. }), Some(x)) => json!(x.max(min.unwrap_or(i64::MIN)).min(*max)),
            _ => v,
        };
        self.variabili.insert(nome.into(), v);
    }
    /// Scrive una variabile automatica adattandola ai valori dichiarati nella bibbia.
    pub(crate) fn automatica(&mut self, storia: &Storia, nome: &str, v: Value) {
        let d = storia.variabili.get(nome);
        let v = match d.and_then(|d| d.valori.as_ref()) {
            Some(l) if !l.contains(&v) => {
                if v == *self.protagonista && l.iter().any(|x| x == "io") {
                    json!("io")
                } else {
                    l.iter().find(|x| falso(x) == falso(&v)).or(d.map(|d| &d.iniziale)).cloned().unwrap_or(Value::Null)
                }
            }
            _ if d.is_some_and(|d| d.max.is_some()) && !v.is_number() => json!(!falso(&v) as i32),
            _ => v,
        };
        self.assegna(storia, nome, v);
    }
    pub(crate) fn applica(&mut self, storia: &Storia, effetti: &[Effetto]) -> Fatto {
        for e in effetti {
            if !self.vero(storia, &e.se) {
                continue;
            }
            let id = e.id.as_deref().unwrap_or("");
            match e.t.as_str() {
                "poni" => self.assegna(storia, e.n.as_deref().unwrap_or(""), e.v.clone().unwrap_or(Value::Null)),
                "somma" => {
                    let nome = e.n.as_deref().unwrap_or("");
                    let ora = self.leggi(storia, nome).as_i64().ok_or_else(|| interno(format!("«{nome}» non è un numero")))?;
                    self.assegna(storia, nome, json!(ora + e.d));
                }
                "monete" | "pozioni" => {
                    let x = if e.t == "monete" { &mut self.monete } else { &mut self.pozioni };
                    *x = e.v.as_ref().and_then(Value::as_i64).unwrap_or(*x + e.d).max(0);
                }
                "razioni" => self.metti_razioni(self.razioni() + e.d),
                "oggetto" if id == "pozione" => self.pozioni = (self.pozioni + e.d).max(0),
                "oggetto" if e.d < 0 => {
                    self.posa(id);
                    self.oggetti.retain(|o| o != id);
                }
                "oggetto" => {
                    if !self.possiede(id) {
                        self.oggetti.push(id.into());
                        self.evento(json!({"t": "oggetto", "id": id}));
                    }
                }
                "pf" => {
                    let di = e.di.clone().filter(|d| !d.is_empty()).unwrap_or_else(|| self.protagonista.clone());
                    for p in self.tutti_mut().filter(|p| di == "tutti" || t(p, "id") == di) {
                        let pf = (n(p, "pf") as i64 + e.d).max(1).min(pf_massimi(p) as i64); // fuori dalla battaglia non si muore
                        p.insert("pf".into(), pf.into());
                    }
                }
                "mani" => {
                    let di = e.di.clone().filter(|d| !d.is_empty()).unwrap_or_else(|| self.protagonista.clone());
                    if let Some(p) = self.scheda_mut(&di) {
                        if let Some(max) = sk::pieno(p, "ris", "mani").filter(|m| *m != 0) {
                            let v = (sk::dentro(p, "ris", "mani").unwrap_or(0) as i64 + e.d).max(0).min(max as i64);
                            p["ris"]["mani"] = json!(v);
                        }
                    }
                }
                "pozzo" => {
                    let mio = self.protagonista.clone();
                    if let Some(p) = self.scheda_mut(&mio).filter(|p| sk::dentro(p, "ris", "pozzo").is_some()) {
                        p["ris"]["pozzo"] = json!((sk::dentro(p, "ris", "pozzo").unwrap_or(0) as i64 + e.d).max(0));
                    }
                }
                // metà di quello che c'è nella borsa, per difetto
                "dimezza" => self.monete -= self.monete / 2,
                // svantaggio alle prove con questa caratteristica fino al riposo lungo
                "peso" => {
                    self.altro.insert(format!("{PESO}{}", e.n.as_deref().unwrap_or("")), json!(1));
                }
                "riposo" => {
                    let tipo = e.tipo.as_deref().unwrap_or("breve");
                    if tipo == "lungo" {
                        self.sazi_e_riposati();
                    }
                    self.riposa(tipo);
                    // una notte nella storia conta anche sul calendario dei viaggi, da quando è cominciato
                    if tipo == "lungo" && self.viaggio.giorno > 0 {
                        self.giorno_nuovo(self.viaggio.giorno + 1);
                    }
                }
                "fede" | "rinuncia" | "nuovo_dio" => self.cambia_fede(e)?,
                "entra" => self.entra(id, e.temporaneo)?,
                "esce" => {
                    let id = self.sostituto(id);
                    if id != self.protagonista {
                        self.gruppo.retain(|p| t(p, "id") != id);
                        self.temporanei.retain(|p| t(p, "id") != id);
                    }
                }
                "diario" => {
                    if !self.diario.iter().any(|d| d == id) {
                        self.diario.push(id.into());
                        self.evento(json!({"t": "diario", "id": id}));
                    }
                }
                "guida" => {
                    if self.guida == "no" {
                        self.guida = "auto".into();
                        self.tutorial = Some("da_fare".into());
                    }
                }
                x => return no(interno(format!("effetto sconosciuto: {x}"))),
            }
        }
        Ok(())
    }
    /// Un protagonista chierico viaggia con Renzo al posto di Hilde; un guerriero con Hilde al posto di Renzo.
    fn sostituto(&self, id: &str) -> String {
        let c = if self.proprio { sk::chiave(self.io(), "classe") } else { String::new() };
        match (id, c.as_str()) {
            ("hilde", "chierico") => "renzo",
            ("renzo", "guerriero") => "hilde",
            _ => id,
        }
        .into()
    }
    fn entra(&mut self, id: &str, temporaneo: bool) -> Fatto {
        let id = self.sostituto(id);
        let caduto = self.variabili.get(&format!("caduto.{id}")).is_some_and(|v| !falso(v));
        if self.scheda(&id).is_some() || self.tutti().count() >= MASSIMO_GRUPPO || (self.senza_ritorno && caduto) {
            return Ok(());
        }
        let Some(Value::Object(p)) = personaggio(&id) else { return no(interno(format!("personaggio sconosciuto: {id}"))) };
        let mut p = sk::recluta(p);
        if n(self.io(), "liv") >= 2 {
            sk::sali(&mut p, None);
        }
        if n(self.io(), "liv") >= 3 {
            crate::terzo::sali(&mut p, &Value::Null, true)?;
        }
        if temporaneo { &mut self.temporanei } else { &mut self.gruppo }.push(p);
        Ok(())
    }
    pub(crate) fn riposa(&mut self, tipo: &str) {
        if tipo == "lungo" && self.cede_il_riposo() {
            // il tempo passa lo stesso
            self.scadono(&["scena", "luogo", "riposo_breve", "riposo_lungo"]);
            self.bacche = 0;
            return;
        }
        self.a_poteri_accesi(|st| st.dormono(tipo));
    }
    fn dormono(&mut self, tipo: &str) {
        self.scadono(if tipo == "lungo" { &["scena", "luogo", "riposo_breve", "riposo_lungo"] } else { &["scena", "luogo", "riposo_breve"] });
        for p in self.tutti_mut() {
            p.remove("temp");
        }
        if tipo == "lungo" {
            self.bacche = 0;
            self.altro.retain(|k, _| !k.starts_with(PESO));
        }
        // Canto di riposo: chi spende dadi vita recupera 1d6 in più (SRD p. 13)
        let canto = tipo != "lungo" && self.tutti().any(|p| n(p, "liv") >= 2 && n(p, "pf") > 0 && sk::chiave(p, "classe") == "bardo");
        let mut rng = self.rng;
        let mut cure = vec![];
        let dormito: BTreeMap<String, i32> = self.tutti().map(|p| (t(p, "id").into(), self.dopo_il_sonno(p))).collect();
        for p in self.tutti_mut() {
            let stremo = dormito.get(t(p, "id")).copied().filter(|n| tipo == "lungo" && *n > 0);
            if let Some(n) = stremo {
                sk::metti(p, "ris", "sfinito", n);
            }
            let dadi = sk::n(p, "dvUsati");
            let mut n = sk::riposa(p, tipo == "lungo", &mut |f| rng.dado(f));
            if let Some(n) = stremo {
                sk::metti(p, "ris", "sfinito", n);
            }
            if canto && sk::n(p, "dvUsati") > dadi {
                let (pf, piu) = (sk::n(p, "pf"), rng.dado(6));
                let ora = (pf + piu).min(pf_massimi(p));
                p.insert("pf".into(), ora.into());
                n += ora - pf;
            }
            if n > 0 {
                cure.push(json!({"id": p["id"], "n": n}));
            }
        }
        self.rng = rng;
        self.evento(json!({"t": "riposo", "tipo": tipo, "cure": cure}));
    }
    /// Il terzo livello, per tutti: `m` sono le scelte del protagonista, i compagni fanno da soli.
    fn terzo_livello(&mut self, m: &Value) -> Fatto {
        self.passa_livello(None, &Value::Null)?;
        self.eventi.pop();
        let mio = self.protagonista.clone();
        for p in self.tutti_mut().filter(|p| n(p, "liv") < 3) {
            let io = t(p, "id") == mio;
            crate::terzo::sali(p, if io { m } else { &Value::Null }, !io)?;
        }
        self.evento(json!({"t": "livello", "liv": 3, "scelta": m.get("sottoclasse")}));
        Ok(())
    }
    fn passa_livello(&mut self, scelta: Option<&str>, m: &Value) -> Fatto {
        let (mut rng, mio) = (self.rng, self.protagonista.clone());
        for p in self.tutti_mut().filter(|p| n(p, "liv") < 2) {
            if regole::classi::a_scelte(p) && t(p, "id") == mio {
                let prima = p.get("ris").cloned().unwrap_or_default();
                regole::classi::cresce(p, 2, m, m.is_null())?;
                p.insert("ris".into(), prima); // gli slot in più li aggiunge `sali`
            }
            let s = sk::sali(p, scelta.filter(|_| t(p, "id") == mio));
            if s == Some("divinazione") {
                let v = json!([rng.dado(20), rng.dado(20)]);
                p.insert("portento".into(), v);
            }
        }
        self.rng = rng;
        self.evento(json!({"t": "livello", "liv": 2, "scelta": scelta}));
        Ok(())
    }
    fn ricorda(&mut self, storia: &Storia, evento: &str) -> Fatto {
        if self.visioni.iter().any(|v| v["evento"] == evento) {
            return Ok(());
        }
        let d = storia.visioni.get(evento).ok_or_else(|| interno(format!("visione sconosciuta: {evento}")))?;
        let prompt = riempi(&d.prompt, |f, _| {
            let r = storia.frasi.get(f).and_then(|l| l.iter().find(|r| self.vero(storia, &r.se)));
            r.map(|r| r.testo.clone()).ok_or_else(|| interno(format!("frase sconosciuta: {f}")))
        })?;
        self.visioni.push(json!({"evento": evento, "prompt": prompt, "riserva": d.riserva}));
        self.evento(json!({"t": "visione", "evento": evento}));
        Ok(())
    }
    /// I dadi degli altri, uno per prova e solo se possono bastare: Guida e l'Ispirazione di un bardo. Vero se la prova riesce.
    fn aiuti(&mut self, e: &mut Oggetto, cd: i32) -> bool {
        let mut successo = n(e, "tot") >= cd;
        let manca = cd - n(e, "tot");
        if (1..=4).contains(&manca) && !e.contains_key("guida") && !e.contains_key("salvezza") {
            if let Some(chi) = self.chi_guida().map(String::from) {
                let d = self.rng.dado(4);
                for (k, v) in [("guida", json!(d)), ("guidaDi", json!(chi)), ("tot", json!(cd - manca + d))] {
                    e.insert(k.into(), v);
                }
                successo = d >= manca;
            }
        }
        let (manca, bardo) = (cd - n(e, "tot"), self.chi_ispira(t(e, "chi")).map(String::from));
        if let Some(b) = bardo.filter(|_| (1..=6).contains(&manca) && !e.contains_key("ispirazione")) {
            let d = self.rng.dado(6);
            if let Some(r) = self.scheda_mut(&b).and_then(|s| s.get_mut("ris")) {
                r["ispirazione"] = json!(r["ispirazione"].as_i64().unwrap_or(1) - 1);
            }
            let tot = n(e, "tot") + d;
            for (k, v) in [("ispirazione", json!(d)), ("ispirazioneDi", json!(b)), ("tot", json!(tot))] {
                e.insert(k.into(), v);
            }
            successo = d >= manca;
        }
        successo
    }
    fn tira(&mut self, p: &Prova) -> Result<bool, String> {
        let cd = self.cd(p);
        let mut e = self.dati_prova(p)?;
        e.remove("probabilita");
        let mut r = self.rng.d20(n(&e, "vantaggio"));
        // Fortuna dell'halfling: un 1 si ritira
        let fortuna = self.scheda(t(&e, "chi")).and_then(|s| s.get("stirpe")).is_some_and(|s| vero(s.get("fortuna")));
        if fortuna && regole::stirpe::ritira(&mut self.rng, &mut r, n(&e, "vantaggio")) {
            e.insert("fortuna".into(), json!(true));
        }
        let bonus = n(&e, "bonus");
        for (k, v) in [("t", json!("prova")), ("dadi", json!(r.v)), ("n", json!(r.n)), ("tot", json!(r.n + bonus))] {
            e.insert(k.into(), v);
        }
        let mut successo = self.aiuti(&mut e, cd);
        if !successo {
            // Ispirazione eroica: il primo d20 fallito si ritira, se il nuovo può bastare. I dadi già aggiunti restano
            let (chi, prima, tot) = (t(&e, "chi").to_string(), r.n, n(&e, "tot"));
            let sua = self.scheda(&chi).and_then(|s| sk::dentro(s, "ris", "eroica")).unwrap_or(0);
            if sua > 0 && regole::stirpe::ritira_fallito(&mut self.rng, &mut r, cd - tot + prima) {
                if let Some(s) = self.scheda_mut(&chi).and_then(|s| s.get_mut("ris")) {
                    s["eroica"] = json!(sua - 1);
                }
                for (k, v) in [("eroica", json!(prima)), ("dadi", json!(r.v)), ("n", json!(r.n)), ("tot", json!(tot + r.n - prima))] {
                    e.insert(k.into(), v);
                }
                successo = self.aiuti(&mut e, cd);
            }
        }
        if !successo {
            for m in self.tutti_mut() {
                let Some(l) = m.get_mut("portento").and_then(Value::as_array_mut) else { continue };
                let buono = l.iter().enumerate().filter_map(|(i, x)| Some((intero(x)?, i))).filter(|(x, _)| x + bonus >= cd).min();
                if let Some((k, i)) = buono {
                    l.remove(i);
                    for (c, v) in [("portento", k), ("n", k), ("tot", k + bonus)] {
                        e.insert(c.into(), v.into());
                    }
                    successo = true;
                    break;
                }
            }
        }
        e.insert("successo".into(), successo.into());
        self.evento(e.into());
        Ok(successo)
    }
    fn sblocca(&mut self, storia: &Storia) {
        let Some(mut c) = self.confronto.take() else { return };
        for d in storia.confronti.get(&c.id).into_iter().flat_map(|d| &d.dichiarazioni) {
            if !c.sbloccate.contains(&d.id) && self.vero(storia, &d.se) {
                c.sbloccate.push(d.id.clone());
            }
        }
        self.confronto = Some(c);
    }
    /// I compagni che il giocatore non guida fanno da soli.
    pub(crate) fn comando_auto(&self, id: &str) -> bool {
        self.guida == "no" || self.guida_per_id.get(id).and_then(Value::as_str).unwrap_or(&self.guida) != "manuale"
    }
}
pub(crate) fn nome_oggetto<'a>(storia: &'a Storia, id: &'a str) -> &'a str {
    storia.oggetti.get(id).and_then(|o| o.get("nome")).and_then(Value::as_str).unwrap_or(id)
}

/* ---------- la partita ---------- */
impl Partita {
    pub fn nuova(storia: &Storia, a: &Avvio) -> Result<Partita, String> {
        Partita::nuova_con(storia, a, None, 1)
    }
    /// Come `nuova`; per chi si scrive il passato l'inizio viene da `modello` (la risposta dello studio) e da `caso`, un numero del server.
    pub fn nuova_con(storia: &Storia, a: &Avvio, modello: Option<&Value>, caso: u64) -> Result<Partita, String> {
        let passato = a.proprio.filter(|s| s["background"]["id"] == origine::PERSONALIZZATO);
        let (vicenda, riservato) = passato.map_or_else(|| (a.proprio.map_or(a.protagonista, |s| origine::vero_inizio(s, a.protagonista)), false), |s| origine::decidi(s, modello, caso));
        let riservato = riservato && storia.inizio.contains_key(origine::RISERVATO);
        let a = &Avvio { protagonista: vicenda, senza_ritorno: a.senza_ritorno, seme: a.seme.clone(), id: a.id, proprio: a.proprio };
        if !PROTAGONISTI.contains(&a.protagonista) && !(a.proprio.is_some() && origine::VICENDE.contains(&a.protagonista)) {
            return no(format!("Protagonista sconosciuto: {}", a.protagonista));
        }
        let eroe = match a.proprio {
            Some(s) => {
                let mut p = creazione::crea(s)?;
                if passato.is_some() {
                    p["id"] = json!(vicenda);
                }
                if p["id"] != a.protagonista {
                    return no("L’inizio non è fra quelli del background.");
                }
                p
            }
            None => {
                let mut p = personaggio(a.protagonista).ok_or("Protagonista sconosciuto.")?;
                p["genere"] = json!(if a.protagonista == "sera" { "f" } else { "m" });
                p
            }
        };
        let Value::Object(eroe) = eroe else { return no("Scheda non valida.") };
        let mut st = Stato::vuoto(a);
        st.storia = storia.versione.clone();
        st.gruppo = vec![sk::recluta(eroe)];
        st.variabili = storia.variabili.iter().map(|(k, v)| (k.clone(), v.iniziale.clone())).collect();
        if let Some((_, b)) = a.proprio.and_then(origine::scelto) {
            st.monete = b["monete"].as_i64().unwrap_or(0);
        }
        if passato.is_some() {
            st.altro.insert(TIRO.into(), json!(if riservato { origine::RISERVATO } else { vicenda }));
        }
        let mut p = Partita { st, battaglia: None, mappe: Map::new() };
        let inizio = storia.inizio.get(if riservato { origine::RISERVATO } else { a.protagonista }).ok_or("La storia non ha un inizio per questo protagonista.")?;
        p.vai(storia, inizio)?;
        Ok(p)
    }

    /// Entra in un nodo; attraversa da solo quelli senza niente da mostrare.
    pub(crate) fn vai(&mut self, storia: &Storia, id: &str) -> Fatto {
        let mut id = id.to_string();
        let luogo = self.st.luogo(storia).map(String::from);
        self.st.sconta(storia);
        for _ in 0..100 {
            if self.rientra_sulla_carta(storia, &id)? {
                return Ok(());
            }
            let st = &mut self.st;
            st.nodo = Some(id.clone());
            let nodo = st.nodo(storia)?;
            st.percorso.push(id);
            st.scadono(&["scena"]);
            if st.luogo(storia) != luogo.as_deref() {
                st.scadono(&["luogo"]);
            }
            (st.risposta, st.dopo, st.confronto) = (None, None, None);
            st.applica(storia, &nodo.effetti)?;
            if let Some(e) = &nodo.evento {
                st.ricorda(storia, e)?;
            }
            if nodo.fine {
                st.finita = true;
                return Ok(());
            }
            let s = st.speciale(storia, nodo);
            match s {
                Some(Speciale::Visione { evento, .. }) => return st.ricorda(storia, evento),
                Some(Speciale::Livello { .. }) => return Ok(()),
                _ => {}
            }
            if !st.componi(storia, &nodo.blocchi).is_empty() || (s.is_none() && !st.offerte(storia, nodo).is_empty()) {
                return Ok(());
            }
            if let Some(s) = s {
                return self.avvia(storia, s);
            }
            let Some(p) = st.passaggio(storia, nodo) else { return Ok(()) };
            st.applica(storia, &p.effetti)?;
            id = p.a.clone();
        }
        no(interno(format!("giro senza fine di nodi vuoti da {id}")))
    }
    fn avvia(&mut self, storia: &Storia, s: &Speciale) -> Fatto {
        match s {
            Speciale::Confronto { id, .. } => {
                let c = storia.confronti.get(id).ok_or_else(|| interno(format!("confronto sconosciuto: {id}")))?;
                self.st.confronto = Some(InConfronto { id: id.clone(), i: 0, pazienza: c.pazienza, sbloccate: vec![], sbagli: 0 });
                self.st.sblocca(storia);
                if let Some(q) = &mut self.st.confronto {
                    q.i = c.dichiarazioni.iter().position(|d| q.sbloccate.contains(&d.id)).unwrap_or(0);
                }
                Ok(())
            }
            Speciale::Battaglia { id, .. } => {
                let def = self.st.mappa_di_adesso(storia, id)?.con_difficolta(&self.st.difficolta).map_err(interno)?;
                let st = &self.st;
                let auto = |id: &str| Some(id != st.protagonista && st.comando_auto(id));
                let opz = Opzioni { pozioni: st.pozioni as i32, auto: Some(&auto) };
                let gruppo: Vec<Value> = st.tutti().map(|p| p.iter().filter(|(k, _)| *k != crate::fede::SPENTO).map(|(k, v)| (k.clone(), v.clone())).collect::<Oggetto>().into()).collect();
                let b = match self.mappe.get(id) {
                    Some(v) => Battaglia::rientra(Battaglia::leggi(v.clone()).map_err(interno)?, &def, &gruppo, st.rng, &opz),
                    None => Battaglia::nuova(&def, &gruppo, st.rng, &opz),
                }
                .map_err(interno)?;
                let mut b = b;
                b.adegua(&self.st.difficolta).map_err(interno)?; // dove si rientra c'è ancora chi c'era
                self.porta_in_battaglia(&mut b);
                self.st.rng = b.rng;
                self.st.evento(json!({"t": "battaglia", "id": id}));
                self.st.eventi.extend(b.ev.iter().filter_map(|e| serde_json::to_value(e).ok()));
                self.battaglia = Some(b);
                Ok(())
            }
            Speciale::Viaggio { da, giorno, .. } => self.apri_carta(storia, da, *giorno),
            _ => Err(interno("niente da avviare")),
        }
    }
    fn prosegui(&mut self, storia: &Storia) -> Fatto {
        let nodo = self.st.nodo(storia)?;
        let Some(p) = self.st.passaggio(storia, nodo) else { return no("Da qui non si prosegue.") };
        self.st.applica(storia, &p.effetti)?;
        self.vai(storia, &p.a)
    }
    fn scegli(&mut self, storia: &Storia, i: Option<usize>) -> Fatto {
        let st = &mut self.st;
        let nodo = st.nodo(storia)?;
        if st.speciale(storia, nodo).is_some() {
            return no("Adesso non c’è niente da scegliere.");
        }
        let Some((i, o)) = st.offerte(storia, nodo).into_iter().find(|(k, _)| Some(*k) == i) else { return no("Questa scelta non c’è.") };
        if let Some(chiusa) = st.mancanza(storia, &o.costo) {
            return no(chiusa);
        }
        if let Some(c) = &o.costo {
            let (t, id, di) = match c.cosa.as_str() {
                "monete" => ("monete", None, None),
                "mani" => ("mani", None, c.di.clone()),
                "pozzo" => ("pozzo", None, None),
                x => ("oggetto", Some(x.to_string()), None),
            };
            st.applica(storia, &[Effetto { t: t.into(), d: -c.n, id, di, ..Default::default() }])?;
        }
        let a = match &o.prova {
            Some(p) if !st.tira(p)? => o.no.as_deref().unwrap_or("undefined"),
            _ => &o.a,
        };
        if a == "resta" || nodo.una {
            st.usate.entry(st.nodo.clone().unwrap_or_default()).or_default().push(i);
        }
        st.applica_segni(i, o);
        let effetti = st.pecca(o);
        st.applica(storia, &effetti)?;
        self.rispondi(storia, &o.risposta, Some(a).filter(|a| *a != "resta"))
    }
    /// Mostra una risposta e poi va a destinazione (None: si resta).
    fn rispondi<'a>(&mut self, storia: &Storia, blocchi: impl IntoIterator<Item = &'a Blocco>, a: Option<&str>) -> Fatto {
        let r = self.st.componi(storia, blocchi);
        let vuota = r.is_empty();
        self.st.risposta = (!vuota).then(|| r.into());
        match a {
            None => Ok(()),
            Some(a) if vuota => self.vai(storia, a),
            Some(a) => {
                self.st.dopo = Some(a.into());
                Ok(())
            }
        }
    }

    /* ---------- confronto ---------- */
    fn contesta(&mut self, storia: &Storia, mossa: &str, m: &Value) -> Fatto {
        let Some(c) = self.st.confronto.clone() else { return no("Adesso non si può.") };
        let disputa = storia.confronti.get(&c.id).ok_or_else(|| interno(format!("confronto sconosciuto: {}", c.id)))?;
        let tutte = &disputa.dichiarazioni;
        let d = tutte.get(c.i).ok_or_else(|| interno("dichiarazione sconosciuta"))?;
        // la prossima dichiarazione sbloccata in quella direzione
        let salta = |c: &InConfronto, avanti: bool| {
            let buona = |i: &usize| c.sbloccate.contains(&tutte[*i].id);
            if avanti { (c.i + 1..tutte.len()).find(buona) } else { (0..c.i).rev().find(buona) }
        };
        match mossa {
            "scorri" => {
                let avanti = match m["d"].as_f64() {
                    Some(1.0) => true,
                    Some(-1.0) => false,
                    _ => return no("Mossa sconosciuta."),
                };
                let Some(i) = salta(&c, avanti) else { return no(if avanti { "È l’ultima dichiarazione." } else { "È la prima dichiarazione." }) };
                self.st.confronto = Some(InConfronto { i, ..c });
                self.st.risposta = None;
                Ok(())
            }
            "incalza" => {
                let Some(x) = &d.incalza else { return no("Non c’è altro da chiedere su questo.") };
                self.st.applica(storia, &x.effetti)?;
                self.st.sblocca(storia);
                self.rispondi(storia, &x.blocchi, None)
            }
            "rinuncia" => self.vai(storia, &disputa.rinuncia),
            "oppone" => {
                let oggetto = m["oggetto"].as_str().unwrap_or("");
                if !self.st.possiede(oggetto) {
                    return no("Non hai questa prova.");
                }
                if let Some(o) = d.oppone.as_ref().filter(|o| o.oggetto == oggetto) {
                    self.st.applica(storia, &o.effetti)?;
                    self.st.sblocca(storia);
                    self.st.evento(json!({"t": "opposta", "ok": true, "oggetto": oggetto}));
                    if o.a == "avanti" {
                        if let Some(q) = &mut self.st.confronto {
                            q.i = salta(q, true).unwrap_or(q.i);
                        }
                    }
                    return self.rispondi(storia, &o.blocchi, (o.a == "vinto").then_some(disputa.vinto.as_str()));
                }
                let pazienza = c.pazienza - 1;
                self.st.evento(json!({"t": "opposta", "ok": false, "oggetto": oggetto, "pazienza": pazienza}));
                let solita = Blocco { testo: "Non c’entra niente, e si vede.".into(), ..Default::default() };
                let quante = disputa.sbaglio.len();
                let detto = if quante > 0 { &disputa.sbaglio[c.sbagli % quante] } else { &solita };
                let sbagli = c.sbagli + (quante > 0) as usize;
                self.st.confronto = Some(InConfronto { pazienza, sbagli, ..c });
                self.rispondi(storia, [detto], (pazienza <= 0).then_some(disputa.rinuncia.as_str()))
            }
            _ => no("Adesso non si può."),
        }
    }

    /* ---------- mosse ---------- */
    /// Una mossa. Se è rifiutata resta tutto com'era, eventi compresi.
    pub fn mossa(&mut self, storia: &Storia, m: &Value) -> Fatto {
        let eventi = (std::mem::take(&mut self.st.eventi), std::mem::take(&mut self.st.eventi_battaglia));
        let mossa = m["t"].as_str().unwrap_or("");
        let lotta = !self.st.finita && self.battaglia.is_some() && matches!(mossa, "battaglia" | "automatico");
        let r = if lotta {
            // già tutto o niente: niente copia, che con mille creature conta
            if mossa == "automatico" { self.automatico(m["blocco"] == true) } else { self.combatti(&m["az"]) }
        } else {
            let prima = self.st.clone();
            let r = self.muovi(storia, mossa, m);
            if r.is_err() {
                self.st = prima;
            }
            r
        };
        match r {
            Ok(()) => self.st.passi += 1,
            Err(_) => (self.st.eventi, self.st.eventi_battaglia) = eventi,
        }
        r
    }
    fn muovi(&mut self, storia: &Storia, mossa: &str, m: &Value) -> Fatto {
        if mossa.is_empty() {
            return no("Mossa sconosciuta.");
        }
        if self.st.finita {
            return no("La partita è finita.");
        }
        match mossa {
            "tutorial_fatto" => {
                if self.st.tutorial.as_deref() != Some("da_fare") {
                    return no("Non c’è nessuna spiegazione da chiudere.");
                }
                self.st.tutorial = Some("fatto".into());
                return Ok(());
            }
            "guida" => return self.guida(m),
            "difficolta" => return self.cambia_difficolta(m["livello"].as_str().unwrap_or("")),
            "magia" if self.battaglia.is_none() => return self.st.lancia(m),
            "smetti" if self.battaglia.is_none() => return self.st.smetti(m),
            "bacca" if self.battaglia.is_none() => return self.st.mangia(m),
            "equipaggia" if self.battaglia.is_none() => return self.st.equipaggia(storia, m),
            _ => {}
        }
        if self.battaglia.is_some() {
            return if mossa == "chiudi_battaglia" { self.chiudi(storia) } else { no("C’è una battaglia in corso.") };
        }
        if let Some(dopo) = self.st.dopo.clone() {
            return if mossa == "continua" { self.vai(storia, &dopo) } else { no("Prima finisci di ascoltare.") };
        }
        if self.st.confronto.is_some() {
            return self.contesta(storia, mossa, m);
        }
        if self.st.viaggio.aperta() {
            return self.sulla_carta(storia, mossa, m);
        }
        let nodo = self.st.nodo(storia)?;
        let s = self.st.speciale(storia, nodo);
        match (mossa, s) {
            ("scegli", _) => self.scegli(storia, m["i"].as_u64().map(|i| i as usize)),
            ("livello" | "continua", Some(Speciale::Livello { liv: 3, .. })) => {
                self.st.a_poteri_accesi(|st| st.terzo_livello(m))?;
                self.prosegui(storia)
            }
            ("livello" | "continua", Some(Speciale::Livello { .. })) => {
                let scelte = sk::scelte(&sk::chiave(self.st.io(), "classe"));
                if scelte.is_empty() && !m["scelta"].is_null() {
                    return no("La tua classe qui non prevede scelte.");
                }
                let x = scelte.iter().map(|x| x[0]).find(|x| m["scelta"] == *x);
                if !scelte.is_empty() && x.is_none() {
                    return no("Scegli come crescere.");
                }
                self.st.a_poteri_accesi(|st| st.passa_livello(x, m))?;
                self.prosegui(storia)
            }
            ("continua", Some(s)) if !matches!(s, Speciale::Visione { .. }) => self.avvia(storia, s),
            ("continua", _) => self.prosegui(storia),
            _ => no("Adesso non si può."),
        }
    }

    /* ---------- difficoltà ---------- */
    /// Una partita appena creata, col livello scelto da chi gioca.
    pub fn con_difficolta(mut self, id: &str) -> Result<Partita, String> {
        self.st.difficolta = livello(id).map(|_| id.into()).ok_or("Livello di difficoltà sconosciuto.")?;
        Ok(self)
    }
    /// Durante la partita: vale subito, tranne che per lo scontro in corso.
    fn cambia_difficolta(&mut self, id: &str) -> Fatto {
        let Some(l) = livello(id) else { return no("Livello di difficoltà sconosciuto.") };
        if self.st.nodo.is_none() {
            return no("Negli scontri di prova la difficoltà si sceglie prima di cominciare.");
        }
        if self.st.senza_ritorno {
            return no("In «Senza ritorno» la difficoltà si sceglie all’inizio e non cambia: ogni scelta vale fino alla fine.");
        }
        let dopo = self.battaglia.as_ref().is_some_and(|b| b.fase == regole::Fase::Battaglia && b.esito.is_none());
        if let Some(b) = &mut self.battaglia {
            b.adegua(id)?;
        }
        self.st.difficolta = id.into();
        self.st.evento(json!({"t": "difficolta", "livello": id, "nome": l["nome"], "dopo": dopo}));
        Ok(())
    }

    /* ---------- caricamento ---------- */
    pub fn leggi(v: Value) -> Result<Partita, String> {
        let Value::Object(mut o) = v else { return no("Salvataggio non valido.") };
        let battaglia = match o.remove("battaglia") {
            None | Some(Value::Null) => None,
            Some(b) => Some(Battaglia::leggi(b)?),
        };
        let mappe = match o.remove("mappe") {
            Some(Value::Object(m)) => m,
            _ => Map::new(),
        };
        let mut st = Stato::leggi_json(o)?;
        st.tutti_mut().for_each(crate::sottorazze::battezza);
        st.tutti_mut().for_each(creazione::consacra);
        if st.scheda(&st.protagonista).is_none() && battaglia.is_none() {
            return no("Nel salvataggio manca il protagonista.");
        }
        Ok(Partita { st, battaglia, mappe })
    }
    /// Le scelte già fatte, col loro testo e dove portano: nel salvataggio, per ritrovarle se la storia cambia.
    pub fn nomi_scelte(&self, storia: &Storia) -> Option<Value> {
        let nomi: Map<String, Value> = self.st.usate.iter().filter_map(|(id, l)| {
            let n = storia.nodi.get(id)?;
            Some((id.clone(), l.iter().map(|i| n.opzioni.get(*i).map_or(Value::Null, |o| json!([o.testo, o.a]))).collect()))
        }).collect();
        (!nomi.is_empty()).then(|| nomi.into())
    }
    /// Porta i nodi che hanno cambiato nome sotto quello nuovo e ritrova le scelte già fatte: prima per testo, poi per
    /// destinazione. I salvataggi di prima della 0.1.2 non dicono i testi e tengono le posizioni.
    fn rinomina(&mut self, storia: &Storia, nomi: &Value) {
        let nuovo = |id: &str| {
            let mut x = id;
            for _ in 0..storia.rinominati.len() {
                match storia.rinominati.get(x).filter(|a| !a.is_empty()) {
                    Some(a) if !storia.nodi.contains_key(x) => x = a,
                    _ => break,
                }
            }
            x.to_string()
        };
        let st = &mut self.st;
        for n in st.percorso.iter_mut().chain(st.nodo.iter_mut()).chain(st.dopo.iter_mut()) {
            *n = nuovo(n);
        }
        // dove sono finite le scelte, per ritrovare anche quelle già contate per l'allineamento
        let mut spostate = BTreeMap::new();
        for (id, l) in std::mem::take(&mut st.usate) {
            let ora = nuovo(&id);
            let ritrovate: Vec<usize> = match (storia.nodi.get(&ora), nomi[&id].as_array()) {
                (Some(n), Some(nomi)) => l.iter().zip(nomi).filter_map(|(i, x)| {
                    let (testo, a) = (x[0].as_str()?, nuovo(x[1].as_str()?));
                    let dove = |f: &dyn Fn(&Opzione) -> bool| n.opzioni.iter().position(f);
                    let sole = n.opzioni.iter().filter(|o| o.a == a).count() == 1;
                    let qui = dove(&|o| o.testo == testo && o.a == a)
                        .or_else(|| dove(&|o| o.testo == testo))
                        .or_else(|| n.opzioni.get(*i).filter(|o| o.a == a).map(|_| *i))
                        .or_else(|| dove(&|o| o.a == a).filter(|_| sole))?;
                    spostate.insert(format!("{id}:{i}"), format!("{ora}:{qui}"));
                    Some(qui)
                }).collect(),
                _ => l,
            };
            st.usate.entry(ora).or_default().extend(ritrovate);
        }
        for x in st.altro.get_mut(crate::allineamento::PUNTO).and_then(|v| v["contate"].as_array_mut()).into_iter().flatten() {
            let Some(c) = x.as_str() else { continue };
            *x = match (spostate.get(c), c.rsplit_once(':')) {
                (Some(ora), _) => json!(ora),
                (None, Some((id, i))) => json!(format!("{}:{i}", nuovo(id))),
                _ => continue,
            };
        }
    }
    /// Adatta un salvataggio alla storia di adesso. Non ripete gli effetti dei nodi. None se non è cambiato niente.
    pub fn allinea(&mut self, storia: &Storia) -> Result<Option<String>, String> {
        let nomi = self.st.altro.remove(NOMI_SCELTE).unwrap_or(Value::Null);
        if self.st.storia == storia.versione {
            return Ok(None);
        }
        self.rinomina(storia, &nomi);
        let mut detto = vec!["La storia è stata aggiornata dopo questo salvataggio."];
        let st = &mut self.st;
        st.storia = storia.versione.clone();
        st.eventi.clear();
        // Quelle scritte dal motore restano anche se la bibbia non le dichiara: dicono, per esempio, chi è caduto.
        let del_motore = |n: &str| ["salve", "ferite", "morti", "bambini_morti"].contains(&n) || ["salvata.", "sorte.", "bimbo.", "segno.", "caduto."].iter().any(|p| n.starts_with(p));
        st.variabili.retain(|n, _| storia.variabili.contains_key(n) || del_motore(n));
        for (n, d) in &storia.variabili {
            let ora = st.variabili.get(n).cloned().unwrap_or(Value::Null);
            let v = match (&d.valori, ora.as_i64()) {
                (Some(l), _) if l.contains(&ora) => ora,
                (None, Some(x)) => json!(x.max(d.min.unwrap_or(i64::MIN)).min(d.max.unwrap_or(i64::MAX))),
                _ => d.iniziale.clone(),
            };
            st.variabili.insert(n.clone(), v);
        }
        let quanti = st.oggetti.len();
        st.oggetti.retain(|o| storia.oggetti.contains_key(o));
        if st.oggetti.len() < quanti {
            detto.push("Qualche oggetto non esiste più.");
        }
        st.diario.retain(|d| storia.diario.get(d).is_some_and(|t| !t.is_empty()) || crate::allineamento::nel_diario(d).is_some() || crate::fede::nel_diario(d).is_some());
        let mut da_capo = false;
        let c_e = |n: &String| storia.nodi.contains_key(n);
        if !st.nodo.as_ref().is_some_and(c_e) {
            while st.percorso.last().is_some_and(|n| !c_e(n)) {
                st.percorso.pop();
            }
            if st.percorso.is_empty() {
                st.percorso.push(storia.inizio.get(&st.protagonista).ok_or("La storia non ha un inizio per questo protagonista.")?.clone());
            }
            st.nodo = st.percorso.last().cloned();
            da_capo = true;
            detto.push("La scena in cui eri non esiste più: riparti dall’ultima che c’è ancora.");
        }
        if self.allinea_viaggio(storia) {
            detto.push("La strada che stavate facendo è cambiata: si riparte da qui.");
        }
        let st = &mut self.st;
        let nodo = st.nodo(storia)?;
        st.usate.remove(st.nodo.as_deref().unwrap_or(""));
        if let Some(b) = self.battaglia.as_ref().filter(|_| !da_capo) {
            let mia = b.id.as_deref().unwrap_or("");
            if !(mappe().contains_key(mia) && matches!(&nodo.speciale, Some(Speciale::Battaglia { id, .. }) if id == mia)) {
                da_capo = true;
                detto.push("Lo scontro in corso non esiste più: la scena ricomincia, con le forze di prima.");
            }
        }
        if let Some(mut c) = st.confronto.clone().filter(|_| !da_capo) {
            match storia.confronti.get(&c.id).filter(|_| matches!(&nodo.speciale, Some(Speciale::Confronto { id, .. }) if *id == c.id)) {
                None => {
                    da_capo = true;
                    detto.push("Il confronto in corso non esiste più: la scena ricomincia.");
                }
                Some(d) => {
                    c.sbloccate.retain(|id| d.dichiarazioni.iter().any(|x| x.id == *id));
                    st.confronto = Some(c);
                    st.sblocca(storia);
                    if let Some(c) = &mut st.confronto {
                        if !d.dichiarazioni.get(c.i).is_some_and(|x| c.sbloccate.contains(&x.id)) {
                            c.i = d.dichiarazioni.iter().position(|x| c.sbloccate.contains(&x.id)).unwrap_or(0);
                        }
                    }
                }
            }
        }
        if da_capo {
            (st.confronto, st.risposta, st.dopo) = (None, None, None);
            self.battaglia = None;
        }
        if st.dopo.as_ref().is_some_and(|d| !c_e(d)) {
            match st.confronto.as_ref().and_then(|c| storia.confronti.get(&c.id)) {
                Some(d) => st.dopo = Some(d.rinuncia.clone()),
                None => {
                    (st.risposta, st.dopo) = (None, None);
                    detto.push("La strada che avevi preso non esiste più: scegli di nuovo.");
                }
            }
        }
        st.finita = st.morte || nodo.fine; // chi aveva finito il primo capitolo adesso può proseguire
        Ok(Some(detto.join(" ")))
    }
}

/* ---------- JSON ---------- */
impl Stato {
    fn vuoto(a: &Avvio) -> Stato {
        Stato {
            storia: String::new(),
            id: a.id.into(),
            passi: 0,
            protagonista: a.protagonista.into(),
            proprio: a.proprio.is_some(),
            senza_ritorno: a.senza_ritorno,
            rng: Rng { s: a.seme.as_i64().map(|s| s as i32).or(a.seme.as_f64().map(|s| s as i64 as i32)).unwrap_or(0) as i64 },
            seme: a.seme.clone(),
            nodo: None,
            percorso: vec![],
            variabili: Map::new(),
            oggetti: vec![],
            monete: 0,
            pozioni: 0,
            gruppo: vec![],
            temporanei: vec![],
            guida: "no".into(),
            guida_per_id: Map::new(),
            tutorial: None,
            diario: vec![],
            risposta: None,
            dopo: None,
            usate: BTreeMap::new(),
            confronto: None,
            visioni: vec![],
            finita: false,
            morte: false,
            eventi: vec![],
            eventi_battaglia: false,
            incantesimi: vec![],
            bacche: 0,
            viaggio: Viaggio::default(),
            difficolta: predefinita().into(),
            altro: Map::new(),
        }
    }
    /// Uno scontro di prova, senza storia.
    pub(crate) fn di_prova(id: &str, eroe: &str, senza_ritorno: bool, seme: Value) -> Stato {
        let mut st = Stato::vuoto(&Avvio { protagonista: eroe, senza_ritorno, seme, id, proprio: None });
        st.storia = "palestra".into();
        st
    }
    fn leggi_json(mut o: Oggetto) -> Result<Stato, String> {
        let rotto = |k: &str| format!("Salvataggio non valido: «{k}».");
        let mut togli = |k: &str| o.remove(k).unwrap_or(Value::Null);
        let testo = |k: &str, v: Value| v.as_str().map(String::from).ok_or_else(|| rotto(k));
        let numero = |k: &str, v: Value| v.as_i64().ok_or_else(|| rotto(k));
        let testi = |k: &str, v: Value| serde_json::from_value::<Vec<String>>(v).map_err(|_| rotto(k));
        let schede = |k: &str, v: Value| {
            let mut l = serde_json::from_value::<Vec<Oggetto>>(v).map_err(|_| rotto(k))?;
            l.iter_mut().for_each(regole::classi::rinnova_rimbombo);
            Ok::<_, String>(l)
        };
        let mappa = |v: Value| if let Value::Object(m) = v { m } else { Map::new() };
        let forse = |v: Value| v.as_str().map(String::from);
        let lista = |v: Value| if let Value::Array(l) = v { l } else { vec![] };
        let st = Stato {
            storia: testo("storia", togli("storia"))?,
            id: testo("id", togli("id"))?,
            passi: numero("passi", togli("passi"))?,
            protagonista: testo("protagonista", togli("protagonista"))?,
            proprio: vero(Some(&togli("proprio"))),
            senza_ritorno: match testo("modo", togli("modo"))?.as_str() {
                "normale" => false,
                "senza_ritorno" => true,
                _ => return no(rotto("modo")),
            },
            seme: togli("seme"),
            rng: Rng { s: togli("rng")["s"].as_i64().ok_or_else(|| rotto("rng"))? },
            nodo: forse(togli("nodo")),
            percorso: testi("percorso", togli("percorso"))?,
            variabili: mappa(togli("variabili")),
            oggetti: testi("oggetti", togli("oggetti"))?,
            monete: numero("monete", togli("monete"))?,
            pozioni: numero("pozioni", togli("pozioni"))?,
            gruppo: schede("gruppo", togli("gruppo"))?,
            temporanei: schede("temporanei", togli("temporanei"))?,
            guida: testo("guida", togli("guida"))?,
            guida_per_id: mappa(togli("guidaPerId")),
            tutorial: forse(togli("tutorial")),
            diario: testi("diario", togli("diario"))?,
            risposta: Some(togli("risposta")).filter(|r| !r.is_null()),
            dopo: forse(togli("dopo")),
            usate: serde_json::from_value(Value::Object(mappa(togli("usate")))).map_err(|_| rotto("usate"))?,
            confronto: match togli("confronto") {
                Value::Null => None,
                c => Some(InConfronto {
                    id: testo("confronto", c["id"].clone())?,
                    i: numero("confronto", c["i"].clone())?.max(0) as usize,
                    pazienza: numero("confronto", c["pazienza"].clone())?,
                    sbloccate: testi("confronto", c["sbloccate"].clone())?,
                    sbagli: c["sbagli"].as_u64().unwrap_or(0) as usize,
                }),
            },
            visioni: lista(togli("visioni")),
            finita: vero(Some(&togli("finita"))),
            morte: vero(Some(&togli("morte"))),
            eventi: lista(togli("eventi")),
            eventi_battaglia: false,
            incantesimi: togli("incantesimi").as_array().into_iter().flatten().filter_map(Attivo::leggi).collect(),
            bacche: togli("bacche").as_i64().unwrap_or(0),
            viaggio: Viaggio::leggi(togli("viaggio"))?,
            difficolta: match forse(togli("difficolta")) {
                Some(d) if livello(&d).is_none() => return no(rotto("difficolta")),
                d => d.unwrap_or_else(|| predefinita().into()), // i salvataggi di prima non ce l'hanno
            },
            altro: Map::new(),
        };
        for k in ["v", "errore"] {
            o.remove(k);
        }
        Ok(Stato { altro: o, ..st })
    }
}
impl Serialize for Partita {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let st = &self.st;
        let mut m = s.serialize_map(None)?;
        for (k, v) in &st.altro {
            m.serialize_entry(k, v)?;
        }
        m.serialize_entry("v", &1)?;
        m.serialize_entry("storia", &st.storia)?;
        m.serialize_entry("id", &st.id)?;
        m.serialize_entry("passi", &st.passi)?;
        m.serialize_entry("protagonista", &st.protagonista)?;
        m.serialize_entry("proprio", &st.proprio)?;
        m.serialize_entry("modo", st.modo())?;
        m.serialize_entry("difficolta", &st.difficolta)?;
        m.serialize_entry("seme", &st.seme)?;
        m.serialize_entry("rng", &json!({"s": st.rng.s}))?;
        m.serialize_entry("nodo", &st.nodo)?;
        m.serialize_entry("percorso", &st.percorso)?;
        m.serialize_entry("variabili", &st.variabili)?;
        m.serialize_entry("oggetti", &st.oggetti)?;
        m.serialize_entry("monete", &st.monete)?;
        m.serialize_entry("pozioni", &st.pozioni)?;
        m.serialize_entry("gruppo", &st.gruppo)?;
        m.serialize_entry("temporanei", &st.temporanei)?;
        m.serialize_entry("guida", &st.guida)?;
        m.serialize_entry("guidaPerId", &st.guida_per_id)?;
        m.serialize_entry("tutorial", &st.tutorial)?;
        m.serialize_entry("diario", &st.diario)?;
        m.serialize_entry("risposta", &st.risposta)?;
        m.serialize_entry("dopo", &st.dopo)?;
        m.serialize_entry("usate", &st.usate)?;
        m.serialize_entry("battaglia", &self.battaglia)?;
        let c = st.confronto.as_ref().map(|c| json!({"id": c.id, "i": c.i, "pazienza": c.pazienza, "sbloccate": c.sbloccate, "sbagli": c.sbagli}));
        m.serialize_entry("confronto", &c)?;
        m.serialize_entry("mappe", &self.mappe)?;
        m.serialize_entry("visioni", &st.visioni)?;
        if !st.incantesimi.is_empty() {
            m.serialize_entry("incantesimi", &crate::incanti::in_json(&st.incantesimi))?;
        }
        if st.bacche > 0 {
            m.serialize_entry("bacche", &st.bacche)?;
        }
        if st.viaggio != Viaggio::default() {
            m.serialize_entry("viaggio", &st.viaggio)?;
        }
        m.serialize_entry("finita", &st.finita)?;
        m.serialize_entry("morte", &st.morte)?;
        match self.battaglia.as_ref().filter(|_| st.eventi_battaglia) {
            Some(b) => m.serialize_entry("eventi", &b.ev)?,
            None => m.serialize_entry("eventi", &st.eventi)?,
        }
        m.end()
    }
}
/// Chi è un personaggio della storia, e non un alleato di passaggio.
pub(crate) fn della_storia(id: &str) -> bool {
    PERSONAGGI.contains_key(id)
}
