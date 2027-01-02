//! La storia compilata e le sue condizioni.
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

type Tavola<T> = BTreeMap<String, T>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Confronto {
    Uguale,
    Diverso,
    AlmenoUguale,
    AlPiuUguale,
    Maggiore,
    Minore,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(try_from = "Value")]
pub enum Se {
    E(Vec<Se>),
    O(Vec<Se>),
    Non(Box<Se>),
    Vero(String),
    Cfr(String, Confronto, Value),
}
impl TryFrom<Value> for Se {
    type Error = String;
    fn try_from(v: Value) -> Result<Se, String> {
        let op = v["op"].as_str().ok_or("condizione senza operatore")?;
        let nome = || v["n"].as_str().map(String::from).ok_or("condizione senza nome");
        let piu = || v["di"].as_array().ok_or("condizione rotta")?.iter().map(|x| Se::try_from(x.clone())).collect::<Result<Vec<_>, _>>();
        let cfr = |c| Ok(Se::Cfr(nome()?, c, v["v"].clone()));
        match op {
            "e" => piu().map(Se::E),
            "o" => piu().map(Se::O),
            "non" => Ok(Se::Non(Box::new(Se::try_from(v["di"].clone())?))),
            "?" => Ok(Se::Vero(nome()?)),
            "=" => cfr(Confronto::Uguale),
            "!=" => cfr(Confronto::Diverso),
            ">=" => cfr(Confronto::AlmenoUguale),
            "<=" => cfr(Confronto::AlPiuUguale),
            ">" => cfr(Confronto::Maggiore),
            "<" => cfr(Confronto::Minore),
            _ => Err(format!("operatore sconosciuto: {op}")),
        }
    }
}
/// I valori che in una condizione contano come «no».
pub fn falso(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Bool(b) => !b,
        Value::Number(n) => n.as_f64() == Some(0.0),
        Value::String(s) => matches!(s.as_str(), "" | "no" | "nessuno" | "nessuna"),
        _ => false,
    }
}
impl Se {
    pub fn vale(&self, leggi: &dyn Fn(&str) -> Value) -> bool {
        match self {
            Se::E(l) => l.iter().all(|x| x.vale(leggi)),
            Se::O(l) => l.iter().any(|x| x.vale(leggi)),
            Se::Non(x) => !x.vale(leggi),
            Se::Vero(n) => !falso(&leggi(n)),
            Se::Cfr(n, c, b) => {
                let a = leggi(n);
                match c {
                    Confronto::Uguale => a == *b,
                    Confronto::Diverso => a != *b,
                    // il compilatore ammette l'ordine solo fra numeri
                    _ => match (a.as_f64(), b.as_f64()) {
                        (Some(a), Some(b)) => match c {
                            Confronto::AlmenoUguale => a >= b,
                            Confronto::AlPiuUguale => a <= b,
                            Confronto::Maggiore => a > b,
                            _ => a < b,
                        },
                        _ => false,
                    },
                }
            }
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Blocco {
    pub chi: Option<String>,
    pub umore: Option<String>,
    pub img: Option<String>,
    pub testo: String,
    /// Paragrafo: le righe di narrazione con lo stesso numero si uniscono.
    pub p: Option<i64>,
    pub se: Option<Se>,
    /// Per chi si scrive il passato la può ridire il modello (`adatta.rs`).
    #[serde(default)]
    pub adatta: bool,
}
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Effetto {
    pub t: String,
    pub se: Option<Se>,
    pub n: Option<String>,
    pub v: Option<Value>,
    #[serde(default)]
    pub d: i64,
    pub id: Option<String>,
    pub di: Option<String>,
    pub tipo: Option<String>,
    #[serde(default)]
    pub temporaneo: bool,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Prova {
    pub abilita: String,
    pub cd: i32,
    #[serde(default)]
    pub vantaggio: i32,
    /// È un tiro salvezza: `abilita` è una caratteristica.
    #[serde(default)]
    pub salvezza: bool,
    pub di: Option<String>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Costo {
    pub cosa: String,
    #[serde(default)]
    pub n: i64,
    pub di: Option<String>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Opzione {
    pub testo: String,
    pub se: Option<Se>,
    pub a: String,
    pub no: Option<String>,
    pub prova: Option<Prova>,
    pub costo: Option<Costo>,
    /// Che cosa dice di chi la sceglie: lo applica `Stato::applica_segni`.
    pub animo: Option<crate::allineamento::Animo>,
    /// Chi offende: conta solo per il devoto di quel culto o di quel dio (`fede.rs`).
    #[serde(default)]
    pub colpe: Vec<crate::fede::Colpa>,
    #[serde(default)]
    pub risposta: Vec<Blocco>,
    #[serde(default)]
    pub effetti: Vec<Effetto>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Passaggio {
    pub a: String,
    pub se: Option<Se>,
    #[serde(default)]
    pub effetti: Vec<Effetto>,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "t", rename_all = "lowercase")]
pub enum Speciale {
    Battaglia { id: String, esiti: Tavola<String>, se: Option<Se> },
    Confronto { id: String, se: Option<Se> },
    Visione { evento: String, se: Option<Se> },
    Livello { liv: i32, se: Option<Se> },
    Viaggio {
        da: String,
        #[serde(default)]
        capitolo: i64,
        #[serde(default)]
        giorno: i64,
        #[serde(default)]
        scadenza: i64,
        mete: Vec<crate::viaggio::Meta>,
        se: Option<Se>,
    },
}
impl Speciale {
    pub fn se(&self) -> &Option<Se> {
        match self {
            Speciale::Battaglia { se, .. } | Speciale::Confronto { se, .. } | Speciale::Visione { se, .. } | Speciale::Livello { se, .. } | Speciale::Viaggio { se, .. } => se,
        }
    }
}
/// Dove finisce un capitolo: il suo numero e le tessere che lo riassumono.
#[derive(Clone, Debug, Deserialize)]
pub struct Epilogo {
    pub n: i64,
    pub tessere: Vec<String>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Nodo {
    pub titolo: Option<String>,
    pub luogo: Option<String>,
    #[serde(default)]
    pub blocchi: Vec<Blocco>,
    #[serde(default)]
    pub effetti: Vec<Effetto>,
    #[serde(default)]
    pub opzioni: Vec<Opzione>,
    #[serde(default)]
    pub passaggi: Vec<Passaggio>,
    pub speciale: Option<Speciale>,
    pub evento: Option<String>,
    pub epilogo: Option<Epilogo>,
    /// Qui comincia un capitolo: numero e titolo, per la pagina.
    pub capitolo: Option<Value>,
    #[serde(default)]
    pub una: bool,
    #[serde(default)]
    pub fine: bool,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Variabile {
    pub valori: Option<Vec<Value>>,
    pub min: Option<i64>,
    pub max: Option<i64>,
    pub iniziale: Value,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Variante {
    pub se: Option<Se>,
    pub testo: String,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Tessera {
    pub id: String,
    pub peso: i64,
    pub titolo: String,
    pub varianti: Vec<Variante>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Visione {
    pub riserva: Value,
    pub prompt: String,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Incalza {
    #[serde(default)]
    pub blocchi: Vec<Blocco>,
    #[serde(default)]
    pub effetti: Vec<Effetto>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Oppone {
    pub oggetto: String,
    pub a: String,
    #[serde(default)]
    pub blocchi: Vec<Blocco>,
    #[serde(default)]
    pub effetti: Vec<Effetto>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Dichiarazione {
    pub id: String,
    pub se: Option<Se>,
    pub battuta: Blocco,
    pub incalza: Option<Incalza>,
    pub oppone: Option<Oppone>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Disputa {
    pub luogo: Option<String>,
    pub pazienza: i64,
    pub vinto: String,
    pub rinuncia: String,
    #[serde(default)]
    pub sbaglio: Vec<Blocco>,
    pub dichiarazioni: Vec<Dichiarazione>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Storia {
    pub versione: String,
    pub inizio: Tavola<String>,
    pub variabili: Tavola<Variabile>,
    #[serde(default)]
    pub oggetti: Tavola<serde_json::Map<String, Value>>,
    #[serde(default)]
    pub luoghi: Tavola<String>,
    #[serde(default)]
    pub diario: Tavola<String>,
    #[serde(default)]
    pub tessere: Vec<Tessera>,
    #[serde(default)]
    pub visioni: Tavola<Visione>,
    #[serde(default)]
    pub frasi: Tavola<Vec<Variante>>,
    #[serde(default)]
    pub confronti: Tavola<Disputa>,
    pub viaggi: Option<crate::viaggio::Viaggi>,
    pub nodi: Tavola<Nodo>,
    /// Le mappe e le creature di questa storia: sostituiscono quelle dentro il programma, o se ne aggiungono.
    #[serde(default)]
    pub mappe: serde_json::Map<String, Value>,
    #[serde(default)]
    pub creature: serde_json::Map<String, Value>,
    /// Per la pagina: le scene da esplorare e ciò che si aggiunge alla regia.
    #[serde(default)]
    pub scene: Value,
    #[serde(default)]
    pub regia: Value,
    /// Nodi che hanno cambiato nome (o tolti, con una stringa vuota): serve ai salvataggi.
    #[serde(default)]
    pub rinominati: Tavola<String>,
    /// Il numero di questo pacchetto, e il programma più vecchio che lo sa giocare.
    #[serde(default)]
    pub pacchetto: u64,
    pub motore: Option<String>,
}
impl Storia {
    /// Nel nodo finisce un capitolo ma non la storia.
    pub fn prosegue(&self, nodo: &str) -> bool {
        self.nodi.get(nodo).is_some_and(|n| n.epilogo.is_some() && !n.fine)
    }
    pub fn leggi(testo: &str) -> Result<Storia, String> {
        serde_json::from_str(testo).map_err(|e| format!("Storia non valida: {e}"))
    }
}
/// Sostituisce i segnaposto {…}, come `/\{([^{}]*)\}/g`. `f` riceve anche ciò che si è già scritto.
pub fn riempi(t: &str, mut f: impl FnMut(&str, &str) -> Result<String, String>) -> Result<String, String> {
    let mut o = String::with_capacity(t.len());
    let mut resto = t;
    while let Some(i) = resto.find('{') {
        o += &resto[..i];
        let dopo = &resto[i + 1..];
        match dopo.find(['{', '}']) {
            Some(j) if dopo.as_bytes()[j] == b'}' => {
                let x = f(&dopo[..j], &o)?;
                o += &x;
                resto = &dopo[j + 1..];
            }
            _ => {
                o.push('{');
                resto = dopo;
            }
        }
    }
    Ok(o + resto)
}
