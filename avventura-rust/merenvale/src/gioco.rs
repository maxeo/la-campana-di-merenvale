//! Le partite aperte e le operazioni che la pagina può chiedere. Il protocollo è in PROTOCOLLO.md.
//!
//! Ogni id di partita ha una casella col suo blocco, e tutto ciò che riguarda quella partita (aprire, muovere, salvare, chiudere,
//! eliminare) succede per intero col blocco in mano. L'elenco delle caselle si blocca solo per un istante e mai aspettando una casella:
//! un disco lento ferma una partita, non le altre, e due blocchi non si possono aspettare a vicenda.
use crate::archivio::{id_partita, posto, suo, Archivio, Dove, Errore};
use crate::differenze::Istantanea;
use regole::anteprima::{Bersaglio, Mezzo};
use regole::catalogo::mappe;
use regole::schede::{Chi, Genere};
use regole::difficolta;
use regole::schede::{livello5, personaggio};
use regole::{Definizione, Fase, Opzioni};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};
use std::time::{Instant, SystemTime};
use storia::adatta::{Battuta, ADATTATE};
use storia::allineamento::PUNTO;
use storia::fede::{FEDE, SPENTO};
use storia::{creazione, Avvio, Partita, Storia, PROTAGONISTI, TIRO};

const MASSIMO_APERTE: usize = 32;
type Esito = Result<Value, Errore>;

/// Id e contenuto di un messaggio della pagina.
pub fn richiesta(testo: &str) -> Result<(Value, Value), &'static str> {
    match serde_json::from_str(testo) {
        Ok(d @ Value::Object(_)) => {
            let id = d["id"].clone();
            if id.is_number() || id.is_string() { Ok((id, d)) } else { Err("Manca l’id della richiesta.") }
        }
        _ => Err("Messaggio non valido."),
    }
}
/// La risposta, se è riuscita e se ha tolto una partita intera. `ridite`: vedi `esegui`.
pub fn servi(gioco: &Gioco, id: Value, d: &Value, ridite: &dyn Fn(&Value) -> Map<String, Value>) -> (String, bool, bool) {
    let op = d["op"].as_str().unwrap_or("");
    let r = catch_unwind(AssertUnwindSafe(|| gioco.esegui(op, d, ridite))).unwrap_or_else(|_| Err(Errore { testo: "Errore interno.".into(), codice: 500 }));
    match r {
        Ok(mut v) => {
            v["id"] = id;
            v["ok"] = json!(true);
            (v.to_string(), true, v["tutta"] == true)
        }
        Err(e) => (json!({"id": id, "errore": e.testo, "codice": e.codice}).to_string(), false, false),
    }
}
/// Il personaggio e le battute che può ancora incontrare.
pub struct Lavoro {
    pub chi: Value,
    pub nome: Option<String>,
    pub battute: Vec<Battuta>,
    /// Campagna vera: la partita che le aspetta. None mentre si crea il personaggio.
    pub partita: Option<String>,
}

/// Una mossa già giocata in memoria ma non ancora sul disco: della risposta non esce niente finché non lo è.
struct Sospesa {
    /// La versione che la pagina conosce.
    base: u64,
    mossa: Value,
    risposta: Value,
}
struct Aperta {
    id: String,
    partita: Partita,
    storia: Arc<Storia>,
    /// Vuota per la storia vera, altrimenti il nome della storia di prova.
    campagna: String,
    /// Da dove si gioca. Vuoto finché non lo si sa.
    dispositivo: String,
    /// Uno scontro senza storia, che non si salva.
    palestra: bool,
    versione: u64,
    /// La versione che sta sul disco.
    salvata: Option<u64>,
    sospesa: Option<Sospesa>,
    usata: Instant,
    _posto: Prenotato,
}
type Casella = Arc<Mutex<Option<Aperta>>>;
type StoriaLetta = (SystemTime, Arc<Storia>);

/// Uno dei posti in memoria. Si prende prima di scrivere qualunque cosa e si libera da solo.
struct Prenotato(Arc<AtomicUsize>);
impl Drop for Prenotato {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

pub struct Gioco {
    cartella: PathBuf,
    archivio: Archivio,
    caselle: Mutex<HashMap<String, Casella>>,
    occupati: Arc<AtomicUsize>,
    storie: Mutex<HashMap<String, StoriaLetta>>,
    /// La storia scelta all'apertura del programma: se c'è, quella vera non si rilegge.
    fissa: Option<Arc<Storia>>,
    /// Riparte dall'ora: dopo un riavvio una versione vecchia non può tornare buona.
    conta: AtomicU64,
}

fn chiudi<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
fn vera(v: &Value) -> bool {
    v == true
}
fn testo<'a>(d: &'a Value, k: &str) -> &'a str {
    d[k].as_str().unwrap_or("")
}
fn senza_punto(e: String) -> String {
    e.strip_suffix('.').map(String::from).unwrap_or(e)
}
/// Il tiro per l'inizio di chi si scrive il passato: lo fa il server, non il seme che manda la pagina. MERENVALE_INIZIO lo forza nelle prove.
fn caso() -> u64 {
    match std::env::var("MERENVALE_INIZIO").as_deref() {
        Ok("normale") => 1,
        Ok("segreto") => 0,
        _ => RandomState::new().hash_one(SystemTime::now()),
    }
}
fn conflitto() -> Errore {
    Errore { testo: "Questa partita è aperta in un’altra finestra.".into(), codice: 409 }
}
fn altrove() -> Errore {
    Errore { testo: "Questa partita sta su un altro dispositivo.".into(), codice: 403 }
}
fn non_aperta() -> Errore {
    Errore { testo: "Questa partita non è aperta.".into(), codice: 404 }
}
/// Il nome di una storia di prova; vuoto per quella vera.
fn campagna(d: &Value) -> Result<&str, Errore> {
    let nome = testo(d, "storia");
    if nome.len() > 60 || !nome.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_') {
        return Err("Storia non valida.".into());
    }
    Ok(nome)
}

/// Il livello di difficoltà richiesto; se manca, quello predefinito.
fn livello(d: &Value) -> Result<&str, Errore> {
    if d["difficolta"].is_null() { Ok(difficolta::predefinita()) } else { Ok(d["difficolta"].as_str().ok_or("Livello di difficoltà sconosciuto.")?) }
}

impl Aperta {
    fn dove(&self) -> Dove<'_> {
        Dove { campagna: &self.campagna, partita: &self.id }
    }
    fn vista(&self) -> Esito {
        Ok(self.partita.vista(&self.storia)?)
    }
    /// Lo stato intero, come lo tiene la pagina.
    fn intera(&self) -> Esito {
        let scena = self.partita.scena(&self.storia)?;
        let mut r = json!({"versione": self.versione, "salvata": self.salvata == Some(self.versione), "stato": self.partita, "vista": self.vista()?, "scena": scena, "mappa": self.mappa()});
        if let Some(st) = r["stato"].as_object_mut() {
            st.remove(TIRO); // chi gioca non deve sapere com'è uscito il suo inizio
            st.remove(ADATTATE); // né leggere prima le battute
            st.remove(PUNTO); // né quanto pesano le sue scelte: il nome è nella vista
            st.remove(FEDE); // ciò che serve è in `vista.fede`, e le colpe di questa scena pesano solo quando finisce
            for k in ["gruppo", "temporanei"] {
                st.get_mut(k).and_then(Value::as_array_mut).into_iter().flatten().filter_map(Value::as_object_mut).for_each(|p| {
                    p.remove(SPENTO);
                });
            }
            st.remove("viaggio"); // né quali incontri sono già usciti: ciò che serve è in `vista.viaggio`
        }
        Ok(r)
    }
    fn mappa(&self) -> Value {
        let Some(b) = &self.partita.battaglia else { return Value::Null };
        let id = b.id.as_deref().unwrap_or("");
        let m = mappe().get(id).unwrap_or(&Value::Null);
        json!({"id": id, "titolo": m["titolo"].as_str().unwrap_or(""), "stile": m["stile"].as_str().unwrap_or("piazza")})
    }
    fn salva(&mut self, archivio: &Archivio, posto: &str) -> Result<(), Errore> {
        if self.palestra {
            return Err("Gli scontri di prova non si salvano.".into());
        }
        let v = self.vista()?;
        let luogo = v["luogo"].as_str().and_then(|l| self.storia.luoghi.get(l)).map_or("", String::as_str);
        let mut stato = serde_json::to_value(&self.partita).map_err(|e| e.to_string())?;
        if let Some(n) = self.partita.nomi_scelte(&self.storia) {
            stato[storia::NOMI_SCELTE] = n;
        }
        archivio.salva(self.dove(), posto, &stato, testo(&v, "titolo"), luogo, &self.dispositivo)?;
        self.salvata = Some(self.versione);
        Ok(())
    }
    /// In «Senza ritorno» manda sul disco ciò che non c'è ancora. Finché non ci riesce non si risponde nient'altro.
    fn conferma(&mut self, archivio: &Archivio) -> Result<(), Errore> {
        if !self.partita.st.senza_ritorno || self.palestra || self.salvata == Some(self.versione) {
            return Ok(());
        }
        self.salva(archivio, "auto").map_err(|e| Errore { testo: format!("La mossa è in sospeso: non riesco a salvarla. {}", e.testo), codice: 503 })
    }
    /// Chi vuole cambiare qualcosa deve avere davanti la partita com'è adesso.
    fn attuale(&self, d: &Value) -> Result<(), Errore> {
        if d["versione"].as_u64() == Some(self.versione) { Ok(()) } else { Err(conflitto()) }
    }
}

impl Gioco {
    pub fn nuovo(cartella: PathBuf, archivio: Archivio) -> Gioco {
        let ora = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        Gioco { cartella, archivio, caselle: Mutex::default(), occupati: Arc::default(), storie: Mutex::default(), fissa: None, conta: AtomicU64::new(ora) }
    }
    /// Usa questa storia al posto di capitolo1.json, per tutto il tempo che il programma è aperto.
    pub fn con_storia(mut self, s: Arc<Storia>) -> Gioco {
        regole::catalogo::usa(Some(&s.mappe), Some(&s.creature));
        self.fissa = Some(s);
        self
    }
    fn versione(&self) -> u64 {
        self.conta.fetch_add(1, Ordering::Relaxed) + 1
    }
    /// La storia vera, o una di prova in prove/. Si rilegge quando il file cambia.
    fn storia(&self, nome: &str) -> Result<Arc<Storia>, Errore> {
        if let Some(s) = self.fissa.as_ref().filter(|_| nome.is_empty()) {
            return Ok(s.clone());
        }
        let f = if nome.is_empty() { self.cartella.join("capitolo1.json") } else { self.cartella.join("prove").join(format!("{nome}.json")) };
        let quando = f.metadata().and_then(|m| m.modified()).map_err(|_| Errore::from("Storia non trovata."))?;
        if let Some((_, s)) = chiudi(&self.storie).get(nome).filter(|(q, _)| *q == quando) {
            return Ok(s.clone());
        }
        let s = Arc::new(Storia::leggi(&std::fs::read_to_string(&f).map_err(|e| format!("Storia non trovata: {e}"))?)?);
        if nome.is_empty() {
            regole::catalogo::usa(Some(&s.mappe), Some(&s.creature));
        }
        chiudi(&self.storie).insert(nome.into(), (quando, s.clone()));
        Ok(s)
    }

    /* ---------- caselle ---------- */
    /// Lavora sulla casella di una partita, aperta o no, col suo blocco in mano dall'inizio alla fine.
    fn casella<T>(&self, d: &Value, f: impl FnOnce(&str, &mut Option<Aperta>) -> Result<T, Errore>) -> Result<T, Errore> {
        let id = id_partita(&d["partita"])?;
        let c = chiudi(&self.caselle).entry(id.clone()).or_default().clone();
        let r = {
            let mut dentro = c.lock().unwrap_or_else(|e| {
                // un panico a metà di una mossa: la copia in memoria non è più affidabile, vale il disco
                let mut g = e.into_inner();
                *g = None;
                c.clear_poison();
                g
            });
            // senza dispositivo chiede il server stesso (voci e battute adattate): a ciò che arriva da fuori lo mette sempre `ascolta`
            let mio = d["dispositivo"].as_str();
            let padrone = match dentro.as_ref() {
                Some(a) => a.dispositivo.clone(),
                None => self.archivio.dispositivo(Dove { campagna: campagna(d)?, partita: &id }),
            };
            if mio.is_some_and(|m| !suo(&padrone, m)) {
                return Err(altrove());
            }
            if let (Some(a), Some(m)) = (dentro.as_mut().filter(|a| a.dispositivo.is_empty()), mio) {
                a.dispositivo = m.into(); // di nessuno: è di chi la gioca
            }
            f(&id, &mut dentro)
        };
        drop(c);
        // la casella vuota che nessun altro ha in mano se ne va
        let mut l = chiudi(&self.caselle);
        if l.get(&id).is_some_and(|c| Arc::strong_count(c) == 1 && c.try_lock().is_ok_and(|c| c.is_none())) {
            l.remove(&id);
        }
        r
    }
    /// Come `casella`, per una partita che dev'essere aperta e senza mosse in sospeso.
    fn con<T>(&self, d: &Value, f: impl FnOnce(&mut Aperta) -> Result<T, Errore>) -> Result<T, Errore> {
        self.casella(d, |_, c| {
            let a = c.as_mut().ok_or_else(non_aperta)?;
            a.usata = Instant::now();
            a.conferma(&self.archivio)?;
            f(a)
        })
    }
    /// Un posto in memoria. Se sono finiti si chiude la partita ferma da più tempo, ma mai una con passi non salvati.
    fn prenota(&self) -> Result<Prenotato, Errore> {
        loop {
            if self.occupati.try_update(Ordering::SeqCst, Ordering::SeqCst, |n| (n < MASSIMO_APERTE).then_some(n + 1)).is_ok() {
                return Ok(Prenotato(self.occupati.clone()));
            }
            let l = chiudi(&self.caselle);
            let mut via: Option<(Instant, MutexGuard<Option<Aperta>>)> = None;
            for c in l.values() {
                let Ok(g) = c.try_lock() else { continue }; // qualcuno la sta usando
                if let Some(usata) = g.as_ref().filter(|a| a.palestra || a.salvata == Some(a.versione)).map(|a| a.usata) {
                    if via.as_ref().is_none_or(|v| usata < v.0) {
                        via = Some((usata, g));
                    }
                }
            }
            match via {
                Some((_, mut g)) => *g = None,
                None => return Err("Ci sono troppe partite aperte: salvane e chiudine qualcuna.".into()),
            }
        }
    }

    /// `ridite`: le battute già adattate a un personaggio.
    pub fn esegui(&self, op: &str, d: &Value, ridite: &dyn Fn(&Value) -> Map<String, Value>) -> Esito {
        match op {
            "storia" => {
                let s = self.storia(campagna(d)?)?;
                // di un oggetto riservato la pagina sa qualcosa solo quando lo si trova
                let oggetti: Map<String, Value> = s.oggetti.iter().filter(|(_, o)| o.get("riservato").is_none()).map(|(k, o)| (k.clone(), o.clone().into())).collect();
                Ok(json!({"versione_storia": s.versione, "scene": s.scene, "regia": s.regia, "luoghi": s.luoghi, "oggetti": oggetti, "difficolta": difficolta::livelli().map(|l| json!({"id": l["id"], "nome": l["nome"], "testo": l["testo"]})).collect::<Vec<_>>(), "difficolta_predefinita": difficolta::predefinita()}))
            }
            "elenco" => {
                let nome = campagna(d)?;
                let storia = self.storia(nome).ok();
                let prosegue = |n: &str| storia.as_ref().is_some_and(|s| s.prosegue(n));
                Ok(json!({"partite": self.archivio.elenco(nome, testo(d, "dispositivo"), prosegue)}))
            }
            "leggi" => {
                let id = id_partita(&d["partita"])?;
                let dove = Dove { campagna: campagna(d)?, partita: &id };
                if !suo(&self.archivio.dispositivo(dove), testo(d, "dispositivo")) {
                    return Err(altrove());
                }
                crate::lettura::leggi(&self.archivio, dove, &d["posto"])
            }
            "creazione" => {
                let pronti: Vec<Value> = PROTAGONISTI.iter().filter_map(|i| personaggio(i)).map(|p| json!({"id": p["id"], "nome": p["nome"], "intero": p["intero"], "classe": p["classe"], "razza": p["razza"]})).collect();
                static TABELLE: LazyLock<Value> = LazyLock::new(creazione::tabelle); // sempre uguali: la pagina le chiede a ogni caricamento
                Ok(json!({"tabelle": *TABELLE, "pronti": pronti}))
            }
            "proposta" => Ok(json!({"scelte": creazione::proposta(testo(d, "classe"))?})),
            "esamina" => Ok(json!({"esame": creazione::esamina(&d["scelte"])})),
            "completa" => Ok(json!({"scelte": creazione::completa(&d["scelte"])?})),
            "nuova" => self.nuova(d, ridite),
            "palestra" => self.palestra(d),
            "carica" => self.carica(d),
            "stato" => self.con(d, |a| a.intera()),
            "poteri" => self.con(d, |a| Ok(json!({"poteri": a.partita.poteri(), "fogli": a.partita.fogli()?}))),
            "mossa" => self.mossa(d, &d["mossa"]),
            "agisci" => self.mossa(d, &json!({"t": "battaglia", "az": d["az"]})),
            "automatico" => self.mossa(d, &json!({"t": "automatico", "blocco": d["blocco"] != false})),
            "riprova" => self.riprova(d),
            "anteprima" => self.con(d, |a| anteprima(a, d)),
            "salva" => self.con(d, |a| {
                a.attuale(d)?;
                let dove = if d["posto"] == "nuovo" { self.archivio.nuovo(a.dove()) } else { posto(&d["posto"])? };
                if a.partita.st.senza_ritorno && dove != "auto" {
                    return Err("In «Senza ritorno» c’è solo il salvataggio automatico.".into());
                }
                a.salva(&self.archivio, &dove)?;
                Ok(json!({"versione": a.versione, "posto": dove}))
            }),
            "chiudi" => self.casella(d, |_, c| {
                let a = c.as_mut().ok_or_else(non_aperta)?;
                a.conferma(&self.archivio)?;
                a.attuale(d)?;
                *c = None;
                Ok(json!({}))
            }),
            "elimina" => self.elimina(d),
            _ => Err("Operazione sconosciuta.".into()),
        }
    }
    /// Mette in casella una partita appena creata. In «Senza ritorno» solo se è già sul disco.
    fn metti(&self, c: &mut Option<Aperta>, mut a: Aperta) -> Esito {
        let r = a.conferma(&self.archivio).and_then(|()| a.intera());
        match r {
            Ok(_) => *c = Some(a),
            // rifiutata: non ne deve restare niente
            Err(_) if a.partita.st.senza_ritorno && !a.palestra => _ = self.archivio.elimina(a.dove(), None),
            Err(_) => {}
        }
        r.map_err(|e| Errore { codice: if e.codice == 503 { 500 } else { e.codice }, testo: e.testo.replace("La mossa è in sospeso: non riesco a salvarla.", "Non riesco a salvare la partita nuova.") })
    }
    fn libera(&self, c: &Option<Aperta>, dove: Dove) -> Result<(), Errore> {
        if c.is_some() || self.archivio.esiste(dove) { Err("Questa partita esiste già.".into()) } else { Ok(()) }
    }
    fn nuova(&self, d: &Value, ridite: &dyn Fn(&Value) -> Map<String, Value>) -> Esito {
        let senza_ritorno = match testo(d, "modo") {
            "normale" => false,
            "senza_ritorno" => true,
            _ => return Err("Modo di gioco sconosciuto.".into()),
        };
        if d["seme"].as_f64().is_none() {
            return Err("Il seme deve essere un numero.".into());
        }
        let campagna = campagna(d)?;
        self.casella(d, |id, c| {
            self.libera(c, Dove { campagna, partita: id })?;
            let storia = self.storia(campagna)?;
            let proprio = Some(&d["proprio"]).filter(|p| !p.is_null());
            let avvio = Avvio { protagonista: testo(d, "protagonista"), senza_ritorno, seme: d["seme"].clone(), id, proprio };
            let mut partita = Partita::nuova_con(&storia, &avvio, Some(&d["modello"]).filter(|m| m.is_object()), caso())?.con_difficolta(livello(d)?)?;
            if let Some(chi) = partita.passato() {
                partita.adatta(&storia, &ridite(&chi), true);
            }
            let _posto = self.prenota()?;
            self.metti(c, Aperta { id: id.into(), partita, storia, campagna: campagna.into(), dispositivo: testo(d, "dispositivo").into(), palestra: false, versione: self.versione(), salvata: None, sospesa: None, usata: Instant::now(), _posto })
        })
    }
    /// Un personaggio quasi pronto: None se manca ancora qualcosa, altrimenti le battute dell'inizio più probabile, se il passato l'ha scritto chi gioca.
    pub fn in_prova(&self, scelte: &Value, modello: &Value) -> Option<(Option<Value>, Option<Lavoro>)> {
        let nome = scelte["nome"].as_str().unwrap_or("").trim().to_string();
        let mut scelte = scelte.clone();
        scelte["nome"] = json!("?"); // il nome può essere a metà: le battute col nome aspettano la partita
        let storia = self.storia("").ok()?;
        let avvio = Avvio { protagonista: testo(&scelte, "inizio"), senza_ritorno: false, seme: json!(1), id: "prova", proprio: Some(&scelte) };
        let p = Partita::nuova_con(&storia, &avvio, Some(modello).filter(|m| m.is_object()), 1).ok()?;
        let voci = p.per_le_voci(&storia).filter(|_| !nome.is_empty()).map(|mut v| {
            (v["nome"], v["anticipo"]) = (json!(nome), json!(true));
            v
        });
        Some((voci, p.passato().filter(|_| modello.is_object()).map(|chi| Lavoro { chi, nome: None, battute: p.da_adattare(&storia, true).into_iter().filter(|b| !b.scritta.contains("{nome}")).collect(), partita: None })))
    }
    /// Per una partita aperta: che cosa serve alle voci e quali battute mancano.
    pub fn da_preparare(&self, id: &Value) -> Option<(Option<Value>, Option<Lavoro>)> {
        self.casella(&json!({"partita": id}), |id, c| {
            let Some(a) = c.as_ref().filter(|a| a.campagna.is_empty() && !a.palestra) else { return Ok(None) };
            let lavoro = a.partita.passato().map(|chi| Lavoro { chi, nome: a.partita.nome(), battute: a.partita.da_adattare(&a.storia, false), partita: Some(id.into()) });
            Ok(Some((a.partita.per_le_voci(&a.storia), lavoro.filter(|l| !l.battute.is_empty()))))
        })
        .ok()?
    }
    /// Mette le battute adattate in una partita aperta, senza toccare quelle già lette. None se non è più aperta; dentro, che cosa serve alle voci se ne è entrata qualcuna.
    pub fn adatta(&self, id: &str, ridite: &Map<String, Value>) -> Option<Option<Value>> {
        self.casella(&json!({"partita": id}), |_, c| {
            let Some(a) = c.as_mut().filter(|a| a.campagna.is_empty() && !a.palestra) else { return Ok(None) };
            let storia = a.storia.clone();
            Ok(Some(a.partita.adatta(&storia, ridite, false).then(|| a.partita.per_le_voci(&storia)).flatten()))
        })
        .ok()?
    }
    /// Uno scontro senza storia, per la Palestra e le prove.
    fn palestra(&self, d: &Value) -> Esito {
        let m = match &d["mappa"] {
            Value::String(m) => mappe().get(m.as_str()).ok_or("Mappa sconosciuta.")?,
            m => m,
        };
        let def = Definizione::leggi(m)?.con_difficolta(livello(d)?)?;
        let mut gruppo: Vec<Value> = vec![];
        for n in d["gruppo"].as_array().ok_or("Manca il gruppo.")?.iter().take(8) {
            let mut p = match n {
                Value::String(n) => personaggio(n).ok_or("Personaggio sconosciuto.")?,
                n => creazione::crea(n)?,
            };
            if d["livello"] == 5 {
                p = match p.as_object_mut().filter(|o| regole::classi::nuova(o)) {
                    Some(o) => {
                        if n["avanza"].is_object() {
                            o.insert("avanza".into(), n["avanza"].clone());
                        }
                        regole::classi::livello5(o)?
                    }
                    None => livello5(&p).unwrap_or(p),
                };
            }
            let quanti = gruppo.iter().filter(|g| g["id"].as_str().zip(p["id"].as_str()).is_some_and(|(a, b)| a.trim_end_matches(|c: char| c.is_ascii_digit()) == b)).count();
            if quanti > 0 {
                p["nome"] = json!(format!("{} {}", testo(&p, "nome"), quanti + 1));
                p["id"] = json!(format!("{}{}", testo(&p, "id"), quanti + 1));
            }
            gruppo.push(p);
        }
        let vuota = Arc::new(Storia::leggi(r#"{"versione":"palestra","inizio":{},"variabili":{},"nodi":{}}"#)?);
        self.casella(d, |id, c| {
            self.libera(c, Dove { campagna: "", partita: id })?;
            let da_soli = vera(&d["automatici"]);
            let tutti = move |_: &str| Some(true);
            let opz = Opzioni { pozioni: d["pozioni"].as_i64().unwrap_or(0).clamp(0, 99) as i32, auto: if da_soli { Some(&tutti) } else { None } };
            let partita = Partita::palestra(id, &def, &gruppo, d["modo"] == "senza_ritorno", d["seme"].as_i64().unwrap_or(1), &opz)?.con_difficolta(livello(d)?)?;
            let _posto = self.prenota()?;
            self.metti(c, Aperta { id: id.into(), partita, storia: vuota, campagna: String::new(), dispositivo: testo(d, "dispositivo").into(), palestra: true, versione: self.versione(), salvata: None, sospesa: None, usata: Instant::now(), _posto })
        })
    }
    /// Apre un salvataggio. Se la partita è già aperta serve la versione, e in «Senza ritorno» ciò che è in memoria vale più del disco.
    fn carica(&self, d: &Value) -> Esito {
        let (campagna, dove) = (campagna(d)?, posto(&d["posto"])?);
        self.casella(d, |id, c| {
            let mut memoria = None;
            if let Some(a) = c.as_mut() {
                if a.palestra || a.campagna != campagna {
                    return Err("Questa partita appartiene a un’altra storia.".into());
                }
                a.conferma(&self.archivio)?;
                a.attuale(d)?;
                if a.partita.st.senza_ritorno {
                    a.salva(&self.archivio, "auto")?; // rimette a posto le copie, se si fossero rovinate
                    memoria = Some(serde_json::to_value(&a.partita).map_err(|e| e.to_string())?);
                }
            }
            let storia = self.storia(campagna)?;
            let apri = |v: Value| {
                let mut p = Partita::leggi(v)?;
                p.st.id = id.into();
                let prima = p.st.storia.clone();
                let avviso = p.allinea(&storia)?;
                Ok((p, avviso, prima))
            };
            let (partita, avviso, prima) = match memoria {
                Some(v) => apri(v)?,
                None => self.archivio.carica(Dove { campagna, partita: id }, &dove, apri)?,
            };
            // il salvataggio com'era resta da parte prima che qualunque cosa ci scriva sopra
            if avviso.is_some() {
                self.archivio.conserva(Dove { campagna, partita: id }, &dove, &prima)?;
            }
            let _posto = match c.take() {
                Some(a) => a._posto,
                None => self.prenota()?,
            };
            let versione = self.versione();
            let a = Aperta { id: id.into(), partita, storia: storia.clone(), campagna: campagna.into(), dispositivo: testo(d, "dispositivo").into(), palestra: false, versione, salvata: Some(versione), sospesa: None, usata: Instant::now(), _posto };
            let mut r = c.insert(a).intera()?;
            if let Some(a) = avviso {
                r["avviso"] = json!(a);
            }
            Ok(r)
        })
    }
    /// Un posto o tutta la partita. Se è aperta serve la versione.
    fn elimina(&self, d: &Value) -> Esito {
        let campagna = campagna(d)?;
        let quale = if d["posto"].is_null() { None } else { Some(posto(&d["posto"])?) };
        self.casella(d, |id, c| {
            if let Some(a) = c.as_ref() {
                if a.palestra || a.campagna != campagna {
                    return Err("Questa partita appartiene a un’altra storia.".into());
                }
                if d["versione"].as_u64() != Some(a.sospesa.as_ref().filter(|_| a.salvata != Some(a.versione)).map_or(a.versione, |s| s.base)) {
                    return Err(conflitto());
                }
            }
            let tutta = self.archivio.elimina(Dove { campagna, partita: id }, quale.as_deref())?;
            // tolto l'ultimo posto a mano, in modo normale si può andare avanti a giocare
            if quale.is_none() || c.as_ref().is_some_and(|a| tutta && a.partita.st.senza_ritorno) {
                *c = None;
            }
            Ok(json!({"tutta": tutta}))
        })
    }
    /// Di nuovo il salvataggio della mossa in sospeso; se riesce arriva finalmente l'esito.
    fn riprova(&self, d: &Value) -> Esito {
        self.casella(d, |_, c| {
            let a = c.as_mut().ok_or_else(non_aperta)?;
            a.conferma(&self.archivio)?;
            a.sospesa.as_ref().filter(|s| d["versione"].as_u64() == Some(s.base)).map(|s| s.risposta.clone()).ok_or_else(conflitto)
        })
    }
    fn mossa(&self, d: &Value, m: &Value) -> Esito {
        self.casella(d, |_, c| {
            let a = c.as_mut().ok_or_else(non_aperta)?;
            a.usata = Instant::now();
            a.conferma(&self.archivio)?;
            let base = d["versione"].as_u64();
            if let Some(s) = a.sospesa.as_ref().filter(|s| Some(s.base) == base && s.mossa == *m) {
                return Ok(s.risposta.clone()); // la stessa richiesta, ripetuta: adesso l'esito c'è
            }
            a.attuale(d)?;
            let base = a.versione;
            let stessa = matches!(testo(m, "t"), "battaglia" | "automatico" | "guida" | "tutorial_fatto" | "difficolta");
            let prima = a.partita.battaglia.as_ref().filter(|_| stessa).map(Istantanea::di);
            a.partita.mossa(&a.storia, m)?;
            a.versione = self.versione();
            a.sospesa = None;
            let risposta = a.esito(base, prima)?;
            if let Err(e) = a.conferma(&self.archivio) {
                a.sospesa = Some(Sospesa { base, mossa: m.clone(), risposta });
                return Err(e);
            }
            Ok(risposta)
        })
    }
}
impl Aperta {
    /// Che cosa è cambiato con l'ultima mossa: le differenze se la battaglia è ancora quella, altrimenti tutto.
    fn esito(&self, base: u64, prima: Option<Istantanea>) -> Esito {
        let st = &self.partita.st;
        let mut r = match self.partita.battaglia.as_ref().zip(prima).and_then(|(b, p)| p.verso(b)) {
            Some(mut x) => {
                x["versione_base"] = json!(base);
                json!({
                    "versione": self.versione, "differenze": x, "turno": self.partita.vista_battaglia(),
                    "partita": {"passi": st.passi, "finita": st.finita, "morte": st.morte, "guida": st.guida, "guidaPerId": st.guida_per_id, "difficolta": st.difficolta, "tutorial": st.tutorial, "visioni": st.visioni},
                })
            }
            None => self.intera()?,
        };
        r["eventi"] = match self.partita.battaglia.as_ref().filter(|_| st.eventi_battaglia) {
            Some(b) => json!(b.ev),
            None => json!(st.eventi),
        };
        Ok(r)
    }
}

/// Ciò che serve per decidere un turno: solo le parti chieste, tutte in una risposta.
fn anteprima(a: &mut Aperta, d: &Value) -> Esito {
    let versione = a.versione;
    let b = a.partita.battaglia.as_ref().ok_or("Non c’è nessuna battaglia.")?;
    let chi = d["unita"].as_str();
    let u = b.chi_agisce(chi).ok_or("Unità sconosciuta.")?;
    let id = b.unita[u].id.to_string();
    let mut r = Map::new();
    r.insert("versione".into(), versione.into());
    r.insert("unita".into(), json!(id));
    let punto = |v: &Value| {
        let n = |k: &str| v[k].as_i64().and_then(|n| i32::try_from(n).ok());
        n("x").zip(n("y")).map(|(x, y)| regole::p(x, y)).filter(|q| b.forma.dentro(*q)).ok_or("Punto fuori dalla mappa.")
    };
    if vera(&d["movimento"]) {
        r.insert("movimento".into(), json!(b.anteprima_movimento(u)));
    }
    if d["percorso"].is_object() {
        r.insert("percorso".into(), json!(b.anteprima_percorso(u, punto(&d["percorso"])?)));
    }
    if vera(&d["salto"]) {
        r.insert("salto".into(), json!(b.anteprima_salto(u)));
    }
    if vera(&d["colpi"]) {
        r.insert("colpi".into(), b.foglio_attacchi(u).into());
    }
    if let Some(l) = d["bersagli"].as_array() {
        let mut o = Map::new();
        for modo in l.iter().take(40) {
            let modo = modo.as_str().unwrap_or("");
            let v = match modo {
                "mani" | "pozione" => json!(b.anteprima_aiuti(u, false)),
                "soccorri" => json!(b.anteprima_aiuti(u, true)),
                "sveglia" => json!(b.anteprima_sveglia(u)),
                "spingi" | "atterra" | "afferra" | "aiuto" | "seconda_mano" | "frenesia" | "voce_altrove" | "arti" => json!(b.anteprima_mosse(u, modo)),
                "raffica" | "raffica:atterra" | "raffica:spinge" | "raffica:distoglie" => json!(b.anteprima_mosse(u, "raffica")),
                "ispira" => json!(b.anteprima_ispira(u)),
                _ => {
                    let (t, i) = modo.split_once(':').unwrap_or((modo, ""));
                    let mezzo = match t {
                        "arma" => b.mezzo(u, Some(i), None)?,
                        "magia" => b.mezzo(u, None, Some(i))?,
                        _ => return Err("Modo sconosciuto.".into()),
                    };
                    match mezzo {
                        Mezzo::Magia(m) if m.genere == Genere::Mano => b.anteprima_cose(u, m).into_iter().map(|(id, e)| json!({"cosa": id, "impedimento": e})).collect(),
                        _ => json!(b.anteprima_bersagli(u, mezzo)),
                    }
                }
            };
            o.insert(modo.into(), v);
        }
        r.insert("bersagli".into(), o.into());
    }
    if d["area"].is_object() {
        let Mezzo::Magia(m) = b.mezzo(u, None, Some(testo(&d["area"], "magia")))? else { return Err("Non conosci questo incantesimo.".into()) };
        if m.forma.is_none() {
            return Err("Questo incantesimo non copre un’area.".into());
        }
        let slot = b.slot_da_scegliere(u, m).into_iter().find(|s| d["area"]["slot"] == *s);
        let mut v = json!(b.anteprima_area(u, m, punto(&d["area"])?, slot));
        v["protetti"] = json!(storia::protetti(b, u, m, slot));
        r.insert("area".into(), v);
    }
    if vera(&d["chiuse"]) {
        let x = &b.unita[u];
        // quanti bersagli si possono scegliere e, per le reazioni, se sono accese
        let magie = x.scheda.magie.iter().map(|m| {
            let quanti = |slot| if m.genere == Genere::Dardi || m.chi.is_none() { 1 } else { b.bersagli_di(u, m, slot) };
            let mut v = json!({"quanti": quanti(None), "bonus": m.bonus || b.da_spostare(u, m).is_some() && &*m.id != "bagliore_lunare" || b.rapido(u, m)});
            if m.genere == Genere::Reazione {
                v["accesa"] = json!(!x.spente.contains(&m.id));
            }
            if regole::classi::a_volonta(x, m) {
                v["gratis"] = json!(true);
            }
            let slot = b.slot_da_scegliere(u, m);
            if !slot.is_empty() {
                v["slot"] = slot.into_iter().map(|s| json!({"liv": s, "quanti": quanti(Some(s))})).collect();
            }
            (m.id.to_string(), v)
        });
        // le doti che si accendono e si spengono come le reazioni
        let doti = b.interruttori(u).into_iter().map(|i| (i.to_string(), json!({"quanti": 1, "bonus": false, "accesa": !x.spente.iter().any(|s| &**s == i)})));
        r.insert("magie".into(), magie.chain(doti).collect::<Map<_, _>>().into());
        r.insert("salva".into(), json!(if b.salva_con_bonus(u) { "bonus" } else { "azione" }));
        r.insert("chiuse".into(), chiuse(&mut a.partita, u, &id).into());
    }
    Ok(r.into())
}
/// Per ogni azione, perché è chiusa oppure null.
fn chiuse(p: &mut Partita, u: usize, id: &str) -> Map<String, Value> {
    let Some(b) = &p.battaglia else { return Map::new() };
    let esplora = b.fase == Fase::Esplora;
    let x = &b.unita[u];
    let mut l: Vec<(String, Result<Value, &str>)> = vec![];
    // il più ferito a cui serve, o il più ferito e basta: così il motivo del rifiuto riguarda l'azione e non il bersaglio
    let adatto = |mut l: Vec<Bersaglio>| {
        let vita = |c: &Bersaglio| b.trova(&c.id).map_or(1.0, |i| b.unita[i].pf as f64 / b.unita[i].scheda.pf_max as f64);
        l.sort_by(|x, y| vita(x).total_cmp(&vita(y)));
        l.into_iter().min_by_key(|c| c.impedimento.is_some()).map(|c| c.id.to_string())
    };
    let ferito = |soccorso: bool| adatto(b.anteprima_aiuti(u, soccorso));
    if !esplora {
        let armi: Vec<&str> = if x.scheda.attacco.is_some() { vec!["attacco"] } else { regole::schede::ARMI.iter().filter(|w| x.scheda.ha_arma(w)).map(|w| &*w.id).collect() };
        for w in armi {
            // si prepara solo ciò che si ha già in mano
            if !matches!(w, "pugno" | "pugnale_lanciato") {
                l.push((format!("preparati:{w}"), Ok(json!({"t": "preparati", "arma": w}))));
            }
            let c = b.mezzo(u, Some(w), None).ok().and_then(|m| b.bersaglio_vicino(u, m));
            l.push((format!("arma:{w}"), c.map(|c| json!({"t": "attacca", "arma": w, "a": b.unita[c].id})).ok_or("Nessun nemico in vista")));
        }
        // un bersaglio su cui si può, o il più vicino: così il motivo è quello giusto
        let mut nemici: Vec<_> = b.nemici(u).filter(|c| b.ora[b.forma.k(b.unita[*c].pos)] > 0).collect();
        nemici.sort_by_key(|c| regole::dist(x.pos, b.unita[*c].pos));
        for t in ["spingi", "atterra", "afferra", "aiuto", "seconda_mano", "frenesia"] {
            if t == "seconda_mano" && !b.due_armi(u) || t == "frenesia" && !x.cond.frenesia {
                continue;
            }
            let bene = |c: &&usize| match t {
                "frenesia" => regole::dist(x.pos, b.unita[**c].pos) <= 1,
                "aiuto" => b.impedimento_aiuto(u, **c).is_none(),
                "seconda_mano" => b.seconda_arma(u, **c).is_ok_and(|w| b.impedimento_arma(u, Some(w), **c).is_none()),
                _ => b.impedimento_forza(u, t, **c).is_none(),
            };
            let c = nemici.iter().find(bene).or(nemici.first());
            l.push((t.into(), c.map(|c| json!({"t": t, "a": b.unita[*c].id})).ok_or("Nessun nemico in vista")));
        }
        let dormono = b.anteprima_sveglia(u);
        if let Some(c) = dormono.iter().min_by_key(|c| c.impedimento.is_some()) {
            l.push(("sveglia".into(), Ok(json!({"t": "sveglia", "a": c.id}))));
        }
        // bardo, monaco e druido
        let (sotto, adatta) = (&*x.scheda.doti.sottoclasse, |l: Vec<Bersaglio>| l.into_iter().min_by_key(|c| c.impedimento.is_some()).map(|c| c.id));
        if x.ris.as_ref().is_some_and(|r| r.contains_key("ispirazione")) {
            l.push(("ispira".into(), adatta(b.anteprima_ispira(u)).map(|c| json!({"t": "ispira", "a": c})).ok_or("Serve un compagno")));
        }
        let mut mosse = vec![("voce_altrove", "", sotto == "richiami"), ("arti", "", &*x.scheda.doti.classe == "monaco")];
        if x.ris.as_ref().is_some_and(|r| r.contains_key("ki")) {
            mosse.extend(["", "atterra", "spinge", "distoglie"].map(|i| ("raffica", i, (sotto == "mano_aperta") != i.is_empty())));
            l.push(("paziente".into(), Ok(json!({"t": "paziente"}))));
            for i in ["scatto", "disimpegno"] {
                l.push((format!("passo_vento:{i}"), Ok(json!({"t": "passo_vento", "id": i}))));
            }
        }
        for (t, i, _) in mosse.into_iter().filter(|m| m.2) {
            let chiave = if i.is_empty() { t.to_string() } else { format!("{t}:{i}") };
            l.push((chiave, adatta(b.anteprima_mosse(u, t)).map(|c| if i.is_empty() { json!({"t": t, "a": c}) } else { json!({"t": t, "a": c, "id": i}) }).ok_or("Nessun nemico in vista")));
        }
        if x.cond.forma.is_some() {
            l.push(("torna".into(), Ok(json!({"t": "torna"}))));
        } else if x.ris.as_ref().is_some_and(|r| r.contains_key("forma")) {
            for i in ["lupo", "gatto", "ratto", "coccodrillo"] {
                if regole::arti::forma(i).is_some_and(|f| f["liv"].as_i64().unwrap_or(2) <= x.scheda.liv as i64) {
                    l.push((format!("forma:{i}"), Ok(json!({"t": "forma", "id": i}))));
                }
            }
        }
        l.push(("soccorri".into(), ferito(true).map(|c| json!({"t": "soccorri", "a": c})).ok_or("Nessuno a terra")));
    }
    for i in b.interruttori(u) {
        l.push((format!("reazione:{i}"), Ok(json!({"t": "reazione", "id": i}))));
    }
    for m in &x.scheda.magie {
        let amici = m.chi == Some(Chi::Amici);
        if m.genere == Genere::Reazione {
            l.push((format!("reazione:{}", m.id), Ok(json!({"t": "reazione", "id": m.id}))));
            continue;
        }
        if esplora && (!m.fuori || (m.durata > 0 && m.durata < 100) || m.chi == Some(Chi::Nemici) && &*m.id != "produrre_fiamma" || matches!(m.genere, Genere::Scena | Genere::Acqua)) {
            continue;
        }
        let az = if m.genere == Genere::Mano {
            let c = b.anteprima_cose(u, m);
            c.iter().min_by_key(|c| c.1.is_some()).map(|c| json!({"t": "magia", "id": m.id, "cosa": c.0})).ok_or("Niente da prendere o aprire")
        } else if m.genere == Genere::Acqua {
            let nebbia = b.effetti.iter().filter(|e| &*e.m.id == "nube_nebbia").flat_map(|e| &e.zona).min_by_key(|q| regole::dist(x.pos, **q));
            nebbia.map(|q| json!({"t": "magia", "id": m.id, "x": q.x, "y": q.y})).ok_or("Non c’è nebbia da disperdere")
        } else if m.chi.is_none() && m.forma.is_none() || m.chi == Some(Chi::Se) || (esplora && !amici) {
            Ok(json!({"t": "magia", "id": m.id, "a": id}))
        } else if m.forma.is_some() {
            // la direzione non conta: serve solo a sapere se c'è l'azione
            let lato = if m.forma.is_some_and(regole::schede::Sagoma::da_chi_lancia) { if x.pos.x + 1 < b.forma.w { 1 } else { -1 } } else { 0 };
            // chi si sposta con la magia vuole una casella libera
            let q = if m.genere == Genere::Passo { b.casella_vicina(u).unwrap_or(x.pos) } else { regole::p(x.pos.x + lato, x.pos.y) };
            Ok(json!({"t": "magia", "id": m.id, "x": q.x, "y": q.y}))
        } else if amici {
            let c = adatto(b.anteprima_bersagli(u, Mezzo::Magia(m)));
            Ok(json!({"t": "magia", "id": m.id, "a": c.unwrap_or(id.into())}))
        } else {
            b.bersaglio_vicino(u, Mezzo::Magia(m)).map(|c| json!({"t": "magia", "id": m.id, "a": b.unita[c].id})).ok_or("Nessun nemico in vista")
        };
        l.push((format!("magia:{}", m.id), az));
    }
    let ha = |k: &str| x.ris.as_ref().is_some_and(|r| r.contains_key(k));
    for k in ["mani", "pozione"] {
        if k == "pozione" || ha(k) {
            l.push((k.into(), Ok(json!({"t": k, "a": ferito(false)}))));
        }
    }
    let mut semplici = vec![];
    if esplora {
        semplici.push("esci");
    } else {
        semplici.extend(["scatto", "schiva", "disimpegno", "salta"]);
        semplici.extend([("nascondi", x.scheda.tipo.is_none()), ("vento", ha("vento")), ("impeto", ha("impeto")), ("libera", b.fermato(u)), ("lascia", b.tenuti(u).next().is_some()), ("alzati", x.cond.prono), ("punisci", x.scheda.punizione), ("ira", ha("ira")), ("irruento", &*x.scheda.doti.classe == "barbaro" && x.scheda.liv >= 2), ("ritirata", b.ritirabile())].into_iter().filter(|(_, s)| *s).map(|(t, _)| t));
        // fonte di magia: uno slot per ogni livello che sa lanciare, da creare o da sciogliere
        for s in 1..=if ha("stregoneria") { (x.scheda.liv + 1) / 2 } else { 0 } {
            l.push((format!("fonte:crea{s}"), Ok(json!({"t": "fonte", "n": s}))));
            l.push((format!("fonte:sciogli{s}"), Ok(json!({"t": "fonte", "slot": s}))));
        }
        for c in b.unita.iter().filter(|c| c.lato == regole::Lato::C && !c.via() && regole::dist(x.pos, c.pos) <= 1) {
            l.push((format!("usa:{}", c.id), Ok(json!({"t": "usa", "a": c.id}))));
        }
    }
    for c in b.cose.iter().filter(|c| !c.fatto() && c.effetto.is_some() && regole::dist(x.pos, c.pos) <= 1) {
        l.push((format!("usa:{}", c.id), Ok(json!({"t": "usa", "cosa": c.id}))));
    }
    if b.concentrato(u).is_some() {
        semplici.push("smetti");
    }
    if b.bacche > 0 {
        semplici.push("bacca");
    }
    let uscita = b.uscita.is_some();
    for t in semplici {
        l.push((t.into(), if t == "esci" && !uscita { Err("Non c’è uscita") } else { Ok(json!({"t": t})) }));
    }
    l.into_iter()
        .map(|(k, az)| {
            let no = match az {
                Err(e) => Some(e.to_string()),
                Ok(mut az) => {
                    if esplora {
                        az["di"] = json!(id);
                    }
                    p.rifiuto(&az).map(senza_punto)
                }
            };
            (k, json!(no))
        })
        .collect()
}
