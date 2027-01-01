//! L'allineamento del protagonista: si sceglie da dove parte, poi lo spostano le scelte della storia coi segni `[animo …]`.
//! È un punto su due assi, da -10 a 10. Non tocca le regole. I compagni hanno il loro, che non cambia.
use crate::partita::Stato;
use crate::schede::t;
use crate::testi::Opzione;
use regole::schede::Oggetto;
use serde::Deserialize;
use serde_json::{json, Value};

/// Dove sta il punto fra i campi in più dello stato. Non si manda alla pagina: direbbe quanto pesa una scelta.
pub const PUNTO: &str = "allineamento";
/// Quello scelto creandosi, nella scheda.
pub(crate) const PARTE: &str = "allineamento_iniziale";
/// Il punto di partenza di chi non ne ha scelto uno.
pub const NEUTRALE: &str = "neutrale";
const MASSIMO: i64 = 10;
/// Quanto dista dal centro chi parte da un allineamento non neutrale.
const PARTENZA: i64 = 6;
/// Da qui in su si prende il nome di quel lato, e lo si perde solo scendendo a `ESCE`: così non va avanti e indietro.
const ENTRA: i64 = 4;
const ESCE: i64 = 2;
/// Prima dell'id, nel diario: la riga la scrive il motore, non la bibbia.
const NEL_DIARIO: &str = "allineamento_";

/// id, nome, come si comporta; poi il lato sui due assi: legge (1) o caos (-1), bene (1) o male (-1).
pub struct Allineamento {
    pub id: &'static str,
    pub nome: &'static str,
    pub frase: &'static str,
    lati: [i64; 2],
}
const fn uno(id: &'static str, nome: &'static str, lati: [i64; 2], frase: &'static str) -> Allineamento {
    Allineamento { id, nome, frase, lati }
}
/// Nell'ordine della griglia: una riga per buono, neutrale e malvagio, da legale a caotico.
pub const ALLINEAMENTI: [Allineamento; 9] = [
    uno("legale_buono", "Legale buono", [1, 1], "Mantiene la parola data e aiuta chi ha bisogno, anche quando costa."),
    uno("neutrale_buono", "Neutrale buono", [0, 1], "Aiuta come può. Le regole le segue se servono e le salta se intralciano."),
    uno("caotico_buono", "Caotico buono", [-1, 1], "Sta dalla parte di chi ha meno, e per aiutarlo disobbedisce volentieri."),
    uno("legale_neutrale", "Legale neutrale", [1, 0], "Rispetta patti e leggi, che convengano o no."),
    uno(NEUTRALE, "Neutrale", [0, 0], "Decide volta per volta, guardando chi ha davanti e che cosa c’è in gioco."),
    uno("caotico_neutrale", "Caotico neutrale", [-1, 0], "Vuole le mani libere: ordini, orari e promesse durano finché fanno comodo."),
    uno("legale_malvagio", "Legale malvagio", [1, -1], "Usa leggi e contratti per prendersi quello che vuole."),
    uno("neutrale_malvagio", "Neutrale malvagio", [0, -1], "Bada al proprio guadagno, chiunque ne paghi il prezzo."),
    uno("caotico_malvagio", "Caotico malvagio", [-1, -1], "Si prende quello che vuole, con la forza se occorre, e non rende conto a nessuno."),
];
pub fn trova(id: &str) -> Option<&'static Allineamento> {
    ALLINEAMENTI.iter().find(|a| a.id == id)
}
/// Quanti passi ci sono fra un allineamento e quello di un dio, sommando i due assi. Paladini e chierici ne possono distare uno.
pub(crate) fn passi(mio: &Allineamento, dio: &str) -> i64 {
    trova(&dio.replace(' ', "_")).map_or(0, |d| (0..2).map(|i| (mio.lati[i] - d.lati[i]).abs()).sum())
}
/// L'allineamento dei personaggi pronti. Gli alleati di passaggio non ne hanno.
fn pronto(id: &str) -> Option<&'static Allineamento> {
    trova(match id {
        "sera" | "hilde" => "legale_buono",
        "fenwald" => "neutrale_buono",
        "kaelos" => "legale_neutrale",
        "renzo" => NEUTRALE,
        "pizzik" => "caotico_neutrale",
        _ => return None,
    })
}
/// Quello di partenza, scritto nella scheda. Chi si è creato prima che ci fosse parte da Neutrale.
fn suo(p: &Oggetto) -> Option<&'static Allineamento> {
    let creato = p.contains_key("chiavi");
    trova(t(p, PARTE)).or_else(|| if creato { trova(NEUTRALE) } else { pronto(t(p, "id")) })
}
impl Allineamento {
    fn breve(&self) -> Value {
        json!({"id": self.id, "nome": self.nome, "frase": self.frase})
    }
}
/// Per la schermata di creazione.
pub fn tabella() -> Value {
    ALLINEAMENTI.iter().map(Allineamento::breve).collect()
}
/// Per la scheda di chi non è ancora in partita.
pub fn di(p: &Oggetto) -> Option<Value> {
    suo(p).map(Allineamento::breve)
}
/// La riga del diario, se `id` è una di quelle scritte qui.
pub(crate) fn nel_diario(id: &str) -> Option<String> {
    let a = trova(id.strip_prefix(NEL_DIARIO)?)?;
    Some(format!("Dopo le tue ultime scelte il tuo allineamento è {}.", a.nome))
}

/// Il segno di una scelta: che cosa dice di chi la fa. Caos e male sono sotto zero.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(try_from = "Value")]
pub struct Animo {
    pub legge: i64,
    pub bene: i64,
}
impl TryFrom<Value> for Animo {
    type Error = String;
    fn try_from(v: Value) -> Result<Animo, String> {
        let o = v.as_object().filter(|o| !o.is_empty()).ok_or("animo vuoto")?;
        let mut a = Animo { legge: 0, bene: 0 };
        for (k, v) in o {
            let asse = match k.as_str() {
                "legge" => &mut a.legge,
                "bene" => &mut a.bene,
                _ => return Err(format!("animo sconosciuto: {k}")),
            };
            *asse = v.as_i64().filter(|n| (1..=3).contains(&n.abs())).ok_or_else(|| format!("peso sbagliato nell'animo: {k}"))?;
        }
        Ok(a)
    }
}

/// Il lato su un asse, sapendo da che lato si era.
fn lato(punto: i64, prima: i64) -> i64 {
    if prima != 0 && punto * prima > ESCE {
        prima
    } else if punto.abs() >= ENTRA {
        punto.signum()
    } else {
        0
    }
}
/// Il punto di adesso e il nome che ne viene.
struct Punto {
    assi: [i64; 2],
    ora: &'static Allineamento,
}
impl Stato {
    fn partenza(&self) -> &'static Allineamento {
        suo(self.io()).or_else(|| trova(NEUTRALE)).unwrap_or(&ALLINEAMENTI[4])
    }
    /// Finché nessuna scelta lo ha spostato nel salvataggio non c'è niente, e vale la partenza.
    fn punto(&self) -> Punto {
        let da = self.partenza();
        let v = self.altro.get(PUNTO).unwrap_or(&Value::Null);
        let asse = |k: &str, lato: i64| v[k].as_i64().unwrap_or(lato * PARTENZA).clamp(-MASSIMO, MASSIMO);
        Punto { assi: [asse("legge", da.lati[0]), asse("bene", da.lati[1])], ora: v["id"].as_str().and_then(trova).unwrap_or(da) }
    }
    /// Per le condizioni della storia: `allineamento`, `allineamento.legge`, `allineamento.bene`.
    pub(crate) fn leggi_allineamento(&self, che: Option<&str>) -> Option<Value> {
        let p = self.punto();
        match che {
            None => Some(json!(p.ora.id)),
            Some("legge") => Some(json!(p.assi[0])),
            Some("bene") => Some(json!(p.assi[1])),
            _ => None,
        }
    }
    /// Che cosa si vede nella scheda: per chi gioca anche da dove è partito.
    pub(crate) fn mostra_allineamento(&self, p: &Oggetto) -> Option<Value> {
        if t(p, "id") != self.protagonista {
            return di(p);
        }
        let mut v = self.punto().ora.breve();
        v["partenza"] = self.partenza().breve();
        Some(v)
    }
    /// L'unico punto in cui i segni di una scelta hanno effetto. Ognuna conta una volta sola, anche se si può rifare.
    pub(crate) fn applica_segni(&mut self, i: usize, o: &Opzione) {
        let Some(a) = o.animo else { return };
        let chiave = json!(format!("{}:{i}", self.nodo.as_deref().unwrap_or("")));
        let mut contate = self.altro.get(PUNTO).and_then(|v| v["contate"].as_array()).cloned().unwrap_or_default();
        if contate.contains(&chiave) {
            return;
        }
        contate.push(chiave);
        let Punto { assi: [legge, bene], ora: prima } = self.punto();
        let assi = [(legge + a.legge).clamp(-MASSIMO, MASSIMO), (bene + a.bene).clamp(-MASSIMO, MASSIMO)];
        let lati = [lato(assi[0], prima.lati[0]), lato(assi[1], prima.lati[1])];
        let ora = ALLINEAMENTI.iter().find(|x| x.lati == lati).unwrap_or(prima);
        self.altro.insert(PUNTO.into(), json!({"legge": assi[0], "bene": assi[1], "id": ora.id, "contate": contate}));
        if ora.id != prima.id {
            let riga = format!("{NEL_DIARIO}{}", ora.id);
            self.diario.retain(|d| *d != riga); // se ci si torna la riga è di nuovo l'ultima
            self.diario.push(riga);
            self.evento(json!({"t": "allineamento", "id": ora.id, "nome": ora.nome}));
        }
    }
}
