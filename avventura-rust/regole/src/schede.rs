//! Schede di personaggi e creature, armi e incantesimi. I dati vengono da `dati/*.json`, ricavati da schede.js.
use crate::dadi::Dadi;
use serde_json::{Map, Value};
use std::sync::{Arc, LazyLock};

pub type Testo = Arc<str>;
pub type Oggetto = Map<String, Value>;

pub const FOR: usize = 0;
pub const DES: usize = 1;
pub const COS: usize = 2;
pub const INT: usize = 3;
pub const SAG: usize = 4;
pub const CARISMA: usize = 5;
pub const CAR: [&str; 6] = ["for", "des", "cos", "int", "sag", "car"];
pub const NOMI_CAR: [&str; 6] = ["Forza", "Destrezza", "Costituzione", "Intelligenza", "Saggezza", "Carisma"];

pub fn indice_car(s: &str) -> Option<usize> {
    CAR.iter().position(|c| *c == s)
}
pub fn modificatore(n: i32) -> i32 {
    (n - 10).div_euclid(2)
}

/* ---------- lettura del JSON ---------- */
/// Un numero intero, anche scritto come 3.0, entro limiti che non fanno mai traboccare i conti.
pub fn intero(v: &Value) -> Option<i32> {
    let n = v.as_i64().or_else(|| v.as_f64().filter(|f| f.fract() == 0.0).map(|f| f as i64))?;
    (n.abs() <= 1_000_000).then_some(n as i32)
}
pub fn num(o: &Oggetto, k: &str) -> Result<Option<i32>, String> {
    match o.get(k) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => intero(v).map(Some).ok_or_else(|| format!("«{k}» non è un numero valido.")),
    }
}
pub fn testo(o: &Oggetto, k: &str) -> Result<Option<Testo>, String> {
    match o.get(k) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.as_str().into())),
        _ => Err(format!("«{k}» non è un testo.")),
    }
}
/// I punti ferita massimi di adesso: dal quarto livello di sfinimento sono la metà.
pub fn pf_massimi(p: &Oggetto) -> i32 {
    let max = p.get("pfMax").and_then(intero).unwrap_or(0);
    if p.get("ris").and_then(|r| r.get("sfinito")).and_then(intero).unwrap_or(0) >= 4 { (max / 2).max(1) } else { max }
}
/// Vero come lo intende JavaScript.
pub fn vero(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64() != Some(0.0),
        Some(Value::String(s)) => !s.is_empty(),
        _ => true,
    }
}
pub(crate) fn testi(o: &Oggetto, k: &str) -> Result<Vec<Testo>, String> {
    match o.get(k) {
        None | Some(Value::Null) => Ok(vec![]),
        Some(Value::Array(l)) => l.iter().map(|v| v.as_str().map(Testo::from).ok_or_else(|| format!("«{k}» non è un elenco di testi."))).collect(),
        _ => Err(format!("«{k}» non è un elenco.")),
    }
}
fn dadi(o: &Oggetto, k: &str) -> Result<Option<Dadi>, String> {
    testo(o, k)?.map(|s| Dadi::leggi(&s).ok_or_else(|| format!("Dado non valido: {s}."))).transpose()
}
pub(crate) fn oggetto(v: &Value) -> Result<&Oggetto, String> {
    v.as_object().ok_or_else(|| "Serve un oggetto.".into())
}

/* ---------- armi e incantesimi ---------- */
#[derive(Debug, PartialEq, Eq)]
pub struct Arma {
    pub id: Testo,
    pub nome: String,
    pub nome_minuscolo: Testo,
    pub dado: Dadi,
    pub car: usize,
    pub tipo: Testo,
    /// Caselle in mischia; 0 se è un'arma a distanza.
    pub portata: i32,
    /// Gittata normale e massima.
    pub gittata: Option<[i32; 2]>,
    pub agile: bool,
    /// Randello o bastone: il randello incantato vale solo per questi.
    pub legno: bool,
    pub leggera: bool,
    pub due_mani: bool,
    /// Un solo colpo per azione.
    pub ricarica: bool,
    /// Si corrode sulla melma. Non i giavellotti: se ne porta una scorta.
    pub metallo: bool,
    /// Il dado quando un'altra mano è occupata, per le armi versatili.
    pub una_mano: Option<Dadi>,
    /// L'arma che si sta lanciando, se questa è solo il modo di lanciarla.
    pub base: Option<Testo>,
    /// Il bonus di un'arma magica, a colpire e ai danni. 0 se è un'arma comune.
    pub magica: i32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Genere {
    Attacco,
    Ts,
    Dardi,
    Cura,
    Sonno,
    Armatura,
    Area,
    /// Lascia un effetto su chi è scelto, con o senza tiro salvezza.
    Effetto,
    Colori,
    Temporanei,
    /// Un'area che resta sul terreno.
    Zona,
    Luci,
    Stabilizza,
    /// Usa una cosa da lontano.
    Mano,
    Fiuto,
    Bacche,
    Acqua,
    /// Chi lancia si sposta in un'altra casella che vede.
    Passo,
    /// Parte da sola nel turno degli altri.
    Reazione,
    /// Serve solo nella storia.
    Scena,
}
/// Su chi va un incantesimo che si lancia su qualcuno.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chi {
    Amici,
    Nemici,
    Se,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sagoma {
    Sfera { raggio: i32 },
    Cubo { lato: i32 },
    /// Parte dal lanciatore verso il punto: largo quanto è lontano.
    Cono { lungo: i32 },
    /// Dritta dal lanciatore verso il punto, larga una casella.
    Linea { lungo: i32 },
    /// Sul terreno, col punto scelto in mezzo.
    Quadrato { lato: i32 },
    /// Come una sfera, ma gira intorno agli angoli.
    Nube { raggio: i32 },
    Punto,
}
impl Sagoma {
    /// Parte da chi lancia: del punto conta solo la direzione.
    pub fn da_chi_lancia(self) -> bool {
        matches!(self, Sagoma::Cubo { .. } | Sagoma::Cono { .. } | Sagoma::Linea { .. })
    }
}
#[derive(Debug, PartialEq, Eq)]
pub struct Magia {
    pub id: Testo,
    pub nome: String,
    pub nome_minuscolo: Testo,
    pub liv: i32,
    pub bonus: bool,
    pub genere: Genere,
    pub forma: Option<Sagoma>,
    pub gittata: i32,
    pub ts: Option<usize>,
    pub dado: Dadi,
    pub numero: i32,
    pub tipo: Testo,
    pub meta: bool,
    pub spinge: i32,
    pub rallenta: bool,
    pub segna: bool,
    pub senza_copertura: bool,
    /// None se non si sceglie nessuno.
    pub chi: Option<Chi>,
    pub mischia: bool,
    /// In round: 10 al minuto. 0 se è istantaneo.
    pub durata: i32,
    pub conc: bool,
    /// Si può lanciare anche fuori dagli scontri.
    pub fuori: bool,
    pub rituale: bool,
    /// Più raggi al 5° livello, ognuno col suo tiro.
    pub raggi: bool,
}
impl Arma {
    /// Dove si segna quanto è corrosa, fra le risorse di chi la porta.
    pub(crate) fn chiave_ruggine(&self) -> String {
        format!("ruggine_{}", self.base.as_ref().unwrap_or(&self.id))
    }
}
impl Magia {
    /// Con uno slot più alto fa di più.
    pub fn cresce(&self) -> bool {
        use Genere::*;
        self.liv > 0 && (matches!(self.genere, Attacco | Ts | Dardi | Cura | Sonno | Area | Colori | Temporanei) || (self.genere == Effetto && self.numero > 0) || matches!(self.forma, Some(Sagoma::Nube { .. })))
    }
    /// Quanti bersagli al massimo, con lo slot scelto.
    pub fn quanti(&self, piu: i32) -> usize {
        (self.numero.max(1) + if self.liv > 0 && self.numero > 0 { piu } else { 0 }) as usize
    }
}

pub(crate) fn json(s: &str) -> Oggetto {
    serde_json::from_str(s).expect("dati inclusi nel programma")
}
pub static ARMI: LazyLock<Vec<Arma>> = LazyLock::new(|| {
    ARMI_DATI.iter().map(|(id, v)| arma_da(id, v).expect("armi.json")).collect()
});
/// Gli incantesimi come stanno nei dati: è da qui che la pagina prende nomi e testi.
pub static MAGIE_DATI: LazyLock<Oggetto> = LazyLock::new(|| json(include_str!("../dati/magie.json")));
pub static ARMI_DATI: LazyLock<Oggetto> = LazyLock::new(|| json(include_str!("../dati/armi.json")));
pub static MAGIE: LazyLock<Vec<Magia>> = LazyLock::new(|| {
    MAGIE_DATI.iter().map(|(id, v)| magia_da(id, v).expect("magie.json")).collect()
});
pub static CREATURE: LazyLock<Oggetto> = LazyLock::new(|| json(include_str!("../dati/creature.json")));
pub static MAPPE: LazyLock<Oggetto> = LazyLock::new(|| json(include_str!("../dati/mappe.json")));
pub static PERSONAGGI: LazyLock<Oggetto> = LazyLock::new(|| json(include_str!("../dati/personaggi.json")));
pub static ABILITA: LazyLock<Oggetto> = LazyLock::new(|| json(include_str!("../dati/abilita.json")));

fn arma_da(id: &str, v: &Value) -> Result<Arma, String> {
    let o = oggetto(v)?;
    let nome = o["nome"].as_str().ok_or("nome")?.to_string();
    let g = o.get("gittata").and_then(Value::as_array).map(|g| [intero(&g[0]).unwrap(), intero(&g[1]).unwrap()]);
    Ok(Arma {
        id: id.into(),
        nome_minuscolo: nome.to_lowercase().into(),
        nome,
        dado: dadi(o, "dado")?.ok_or("dado")?,
        car: o["car"].as_str().and_then(indice_car).ok_or("car")?,
        tipo: testo(o, "tipo")?.ok_or("tipo")?,
        portata: num(o, "portata")?.unwrap_or(0),
        gittata: g,
        agile: vero(o.get("agile")),
        legno: vero(o.get("legno")),
        leggera: vero(o.get("leggera")),
        due_mani: vero(o.get("dueMani")),
        ricarica: vero(o.get("ricarica")),
        metallo: vero(o.get("metallo")),
        una_mano: dadi(o, "unaMano")?,
        base: testo(o, "base")?,
        magica: num(o, "magica")?.unwrap_or(0),
    })
}
pub(crate) fn magia_da(id: &str, v: &Value) -> Result<Magia, String> {
    let o = oggetto(v)?;
    let nome = o["nome"].as_str().ok_or("nome")?.to_string();
    let n = |k| num(o, k).map(|n| n.unwrap_or(0));
    let genere = match o["genere"].as_str().unwrap_or("") {
        "attacco" => Genere::Attacco,
        "ts" => Genere::Ts,
        "dardi" => Genere::Dardi,
        "cura" => Genere::Cura,
        "sonno" => Genere::Sonno,
        "armatura" => Genere::Armatura,
        "area" => Genere::Area,
        "effetto" => Genere::Effetto,
        "colori" => Genere::Colori,
        "temporanei" => Genere::Temporanei,
        "zona" => Genere::Zona,
        "luci" => Genere::Luci,
        "stabilizza" => Genere::Stabilizza,
        "mano" => Genere::Mano,
        "fiuto" => Genere::Fiuto,
        "bacche" => Genere::Bacche,
        "acqua" => Genere::Acqua,
        "passo" => Genere::Passo,
        "reazione" => Genere::Reazione,
        "scena" => Genere::Scena,
        g => return Err(format!("genere {g}")),
    };
    Ok(Magia {
        id: id.into(),
        nome_minuscolo: nome.to_lowercase().into(),
        nome,
        liv: n("liv")?,
        bonus: o["tempo"] == "bonus",
        genere,
        forma: match o.get("forma").and_then(Value::as_str) {
            Some("sfera") => Some(Sagoma::Sfera { raggio: n("raggio")? }),
            Some("cubo") => Some(Sagoma::Cubo { lato: n("lato")? }),
            Some("cono") => Some(Sagoma::Cono { lungo: n("lungo")? }),
            Some("linea") => Some(Sagoma::Linea { lungo: n("lungo")? }),
            Some("quadrato") => Some(Sagoma::Quadrato { lato: n("lato")? }),
            Some("nube") => Some(Sagoma::Nube { raggio: n("raggio")? }),
            Some("punto") => Some(Sagoma::Punto),
            _ => None,
        },
        gittata: n("gittata")?,
        ts: o.get("ts").and_then(Value::as_str).and_then(indice_car),
        dado: dadi(o, "dado")?.unwrap_or(Dadi::nuovi(0, 1, 0)),
        numero: n("numero")?,
        tipo: testo(o, "tipo")?.unwrap_or_else(|| "".into()),
        meta: vero(o.get("meta")),
        spinge: n("spinge")?,
        rallenta: vero(o.get("rallenta")),
        segna: vero(o.get("segna")),
        senza_copertura: vero(o.get("senzaCopertura")),
        chi: match (o.get("chi").and_then(Value::as_str), genere) {
            (Some("amici"), _) | (None, Genere::Cura | Genere::Armatura) => Some(Chi::Amici),
            (Some("nemici"), _) | (None, Genere::Attacco | Genere::Ts | Genere::Dardi) => Some(Chi::Nemici),
            (Some("se"), _) => Some(Chi::Se),
            _ => None,
        },
        mischia: vero(o.get("mischia")),
        durata: n("durata")?,
        conc: vero(o.get("conc")),
        fuori: vero(o.get("fuori")),
        rituale: vero(o.get("rituale")),
        raggi: vero(o.get("raggi")),
    })
}
pub fn arma(id: &str) -> Option<&'static Arma> {
    ARMI.iter().find(|a| &*a.id == id)
}
pub fn magia(id: &str) -> Option<&'static Magia> {
    MAGIE.iter().chain(&*crate::classi::SOFFI).find(|m| &*m.id == id)
}

/* ---------- schede ---------- */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ia {
    Annegato,
    Branco,
    /// Tira da lontano finché può.
    Arciere,
    Altra,
}
/// L'arma a distanza di una creatura, coi numeri del suo blocco.
#[derive(Debug, PartialEq, Eq)]
pub struct Tiro {
    pub arma: &'static Arma,
    pub col: i32,
    pub dado: Dadi,
    pub tipo: Testo,
}
#[derive(Debug, PartialEq, Eq)]
pub struct AttaccoCreatura {
    pub nome: Testo,
    pub col: i32,
    pub dado: Dadi,
    pub piu: Option<Dadi>,
    pub tipo_piu: Testo,
    pub tipo: Testo,
    pub portata: i32,
    pub gittata: Option<[i32; 2]>,
    /// Difficoltà del tiro salvezza su Forza per non cadere a terra.
    pub atterra: Option<i32>,
}
/// La parte della scheda che in battaglia non cambia: chi è uguale la condivide.
#[derive(Debug, PartialEq, Eq)]
pub struct Scheda {
    /// I campi così come stanno nel JSON, compresi quelli che le regole non leggono.
    pub fissi: Oggetto,
    pub tipo: Option<Testo>,
    pub liv: i32,
    pub scuro: i32,
    pub car: [i32; 6],
    pub pf_max: i32,
    pub vel: i32,
    pub ts: [bool; 6],
    pub comp: Vec<Testo>,
    pub maestria: Vec<Testo>,
    pub armi: Vec<&'static Arma>,
    pub magie: Vec<&'static Magia>,
    pub inc_car: usize,
    pub senza_armatura: bool,
    pub furtivo: i32,
    pub fuga: bool,
    pub azione_scaltra: bool,
    pub mischia: bool,
    pub astuzia: bool,
    pub cura_piu: i32,
    pub attacchi: i32,
    pub punizione: bool,
    pub schivata: bool,
    pub non_morto: bool,
    pub tenacia: bool,
    pub grande: bool,
    pub branco: bool,
    pub ia: Ia,
    pub attacco: Option<AttaccoCreatura>,
    pub tiro: Option<Tiro>,
    pub resiste: Vec<Testo>,
    /// Tipi di danno che gli fanno il doppio.
    pub vulnerabile: Vec<Testo>,
    /// Tipi di danno che non lo toccano.
    pub immune: Vec<Testo>,
    /// Condizioni che non lo toccano, coi nomi della SRD.
    pub immune_cond: Vec<Testo>,
    /// Che creatura è: non_morto, bestia, umanoide… Vuoto per i personaggi.
    pub natura: Testo,
    /// La magia non lo addormenta: elfi e mezzelfi (SRD p. 3 e 7).
    pub insonne: bool,
    /// Capisce una lingua.
    pub capisce: bool,
    /// Raggio della luce che porta con sé.
    pub lume: i32,
    /// Una mano è già presa: chi ha l'armatura pesante delle nostre classi porta lo scudo.
    pub scudo: bool,
    /// Porta un'armatura di metallo: la cotta di maglia delle nostre classi.
    pub metallo: bool,
    /// Vantaggio contro il veleno.
    pub nano: bool,
    /// Quanto lontano percepisce con la vista cieca: oltre non vede niente.
    pub cieca: i32,
    /// Consuma le armi e le armature di metallo.
    pub corrode: bool,
    /// 0 Minuscola, 1 Piccola, 2 Media, 3 Grande, 4 Enorme, 5 Mastodontica.
    pub taglia: i32,
    /// Patti, suppliche, soffio.
    pub doti: crate::classi::Doti,
    /// Tratti della razza e della sottorazza.
    pub stirpe: crate::stirpe::Stirpe,
}

impl Scheda {
    pub fn leggi(fissi: Oggetto) -> Result<Scheda, String> {
        let o = &fissi;
        let mut car = [10; 6];
        if let Some(c) = o.get("car") {
            let c = oggetto(c)?;
            for (i, k) in CAR.iter().enumerate() {
                car[i] = num(c, k)?.unwrap_or(10);
            }
        }
        let mut ts = [false; 6];
        for t in testi(o, "ts")? {
            ts[indice_car(&t).ok_or("Tiro salvezza sconosciuto.")?] = true;
        }
        let n = |k| num(o, k).map(|n| n.unwrap_or(0));
        let attacco = match o.get("attacco") {
            None | Some(Value::Null) => None,
            Some(a) => {
                let a = oggetto(a)?;
                Some(AttaccoCreatura {
                    nome: testo(a, "nome")?.ok_or("Attacco senza nome.")?,
                    col: num(a, "col")?.unwrap_or(0),
                    dado: dadi(a, "dado")?.ok_or("Attacco senza dado.")?,
                    piu: dadi(a, "piu")?,
                    tipo_piu: testo(a, "tipoPiu")?.unwrap_or_else(|| "".into()),
                    tipo: testo(a, "tipo")?.unwrap_or_else(|| "".into()),
                    portata: num(a, "portata")?.unwrap_or(1),
                    gittata: match a.get("gittata").and_then(Value::as_array).map(|g| g.iter().filter_map(intero).collect::<Vec<_>>()) {
                        Some(g) if g.len() == 2 => Some([g[0], g[1]]),
                        _ => None,
                    },
                    atterra: num(a, "atterra")?,
                })
            }
        };
        let tiro = match o.get("tiro") {
            None | Some(Value::Null) => None,
            Some(a) => {
                let a = oggetto(a)?;
                Some(Tiro {
                    arma: testo(a, "arma")?.and_then(|i| arma(&i)).ok_or("Arma sconosciuta.")?,
                    col: num(a, "col")?.unwrap_or(0),
                    dado: dadi(a, "dado")?.ok_or("Attacco senza dado.")?,
                    tipo: testo(a, "tipo")?.unwrap_or_else(|| "".into()),
                })
            }
        };
        let mut magie = testi(o, "magie")?.iter().map(|i| magia(i).ok_or_else(|| format!("Incantesimo sconosciuto: {i}."))).collect::<Result<Vec<_>, _>>()?;
        let inc_car = o.get("incCar").and_then(Value::as_str).and_then(indice_car);
        if !magie.is_empty() && inc_car.is_none() {
            return Err("Chi lancia incantesimi deve avere «incCar».".into());
        }
        let doti = crate::classi::Doti::leggi(o)?;
        let stirpe = crate::stirpe::Stirpe::leggi(o)?;
        magie.extend(doti.soffio);
        magie.extend(doti.polla);
        let parola = |k: &str| o.get(k).and_then(Value::as_str).unwrap_or("");
        let nano = matches!(parola("razza"), "Nano" | "Nana");
        let mut resiste = testi(o, "resiste")?;
        if nano && !resiste.iter().any(|t| &**t == "veleno") {
            resiste.push("veleno".into()); // Resilienza nanica (SRD p. 4): Hilde e le schede salvate non ce l'hanno scritta
        }
        n("pfMax")?;
        Ok(Scheda {
            tipo: testo(o, "tipo")?,
            liv: n("liv")?,
            scuro: n("scuro")?,
            car,
            pf_max: pf_massimi(o),
            vel: n("vel")?,
            ts,
            comp: testi(o, "comp")?,
            maestria: testi(o, "maestria")?,
            armi: testi(o, "armi")?.iter().map(|i| arma(i).ok_or_else(|| format!("Arma sconosciuta: {i}."))).collect::<Result<_, _>>()?,
            magie,
            inc_car: inc_car.unwrap_or(INT),
            senza_armatura: vero(o.get("senzaArmatura")),
            furtivo: n("furtivo")?,
            fuga: vero(o.get("fuga")),
            azione_scaltra: vero(o.get("azioneScaltra")),
            mischia: o.get("stile").is_some_and(|s| s == "mischia"),
            astuzia: vero(o.get("astuzia")),
            cura_piu: n("curaPiu")?,
            attacchi: n("attacchi")?,
            punizione: vero(o.get("punizione")),
            schivata: vero(o.get("schivata")),
            non_morto: vero(o.get("nonMorto")),
            tenacia: vero(o.get("tenacia")),
            grande: vero(o.get("grande")),
            branco: vero(o.get("branco")),
            ia: match o.get("ia").and_then(Value::as_str) {
                Some("annegato") => Ia::Annegato,
                Some("branco") => Ia::Branco,
                Some("arciere") => Ia::Arciere,
                _ => Ia::Altra,
            },
            attacco,
            tiro,
            resiste,
            vulnerabile: testi(o, "vulnerabile")?,
            immune: testi(o, "immune")?,
            immune_cond: testi(o, "immuneCond")?,
            natura: testo(o, "natura")?.unwrap_or_else(|| "".into()),
            insonne: o.get("razza").and_then(Value::as_str).is_some_and(|r| matches!(r, "Elfo" | "Elfa" | "Mezzelfo" | "Mezzelfa")),
            capisce: vero(o.get("capisce")),
            lume: n("lume")?,
            scudo: o.get("classe").and_then(Value::as_str).is_some_and(|c| matches!(c, "Paladino" | "Paladina" | "Chierico" | "Chierica" | "Druido" | "Druida")),
            metallo: vero(o.get("metallo")) || matches!(parola("classe"), "Paladino" | "Paladina" | "Chierico" | "Chierica" | "Guerriero" | "Guerriera"),
            nano: nano || stirpe.veleno,
            cieca: n("cieca")?,
            corrode: vero(o.get("corrode")),
            taglia: match (o.get("taglia").and_then(Value::as_str), o.get("razza").and_then(Value::as_str)) {
                (Some(t), _) => ["minuscola", "piccola", "media", "grande", "enorme", "mastodontica"].iter().position(|x| *x == t).ok_or("Taglia sconosciuta.")? as i32,
                (None, Some("Gnomo" | "Gnoma" | "Halfling" | "Goblin")) => 1,
                _ => 2,
            },
            doti,
            stirpe,
            fissi,
        })
    }
    pub fn modif(&self, c: usize) -> i32 {
        modificatore(self.car[c])
    }
    pub fn competenza(&self) -> i32 {
        2 + (if self.liv == 0 { 1 } else { self.liv } - 1).div_euclid(4)
    }
    pub fn bonus_ts(&self, c: usize) -> i32 {
        self.modif(c) + self.stirpe.ts + if self.ts[c] { self.competenza() } else { 0 }
    }
    pub(crate) fn volte(&self, abilita: &str) -> i32 {
        if self.maestria.iter().any(|a| &**a == abilita) {
            2
        } else {
            self.comp.iter().any(|a| &**a == abilita) as i32
        }
    }
    /// Bonus di un'abilità; None se l'abilità non esiste.
    pub fn bonus_abilita(&self, abilita: &str) -> Option<i32> {
        let c = ABILITA.get(abilita)?.get(1)?.as_str().and_then(indice_car)?;
        let volte = self.volte(abilita);
        Some(self.modif(c) + if volte > 0 { volte * self.competenza() } else { self.factotum() })
    }
    pub fn passivo(&self, abilita: &str) -> Option<i32> {
        Some(10 + self.bonus_abilita(abilita)?)
    }
    pub fn bonus_attacco(&self, arma: Option<&Arma>) -> i32 {
        match (&self.attacco, arma) {
            (Some(a), w) => self.tira_con(w).map_or(a.col, |t| t.col),
            (None, Some(w)) => self.modif(w.car) + self.competenza() + self.mira(w) + w.magica,
            _ => 0,
        }
    }
    pub fn bonus_incantesimi(&self) -> i32 {
        self.competenza() + self.modif(self.inc_car)
    }
    pub fn cd(&self) -> i32 {
        8 + self.bonus_incantesimi()
    }
    /// Aberrazioni, celestiali, elementali, folletti, immondi e non morti: contro di loro protegge la Protezione dal bene e dal male.
    pub fn ultraterreno(&self) -> bool {
        self.non_morto || ["aberrazione", "celestiale", "elementale", "folletto", "immondo", "non_morto"].contains(&&*self.natura)
    }
    pub fn immune_a(&self, condizione: &str) -> bool {
        self.immune_cond.iter().any(|c| &**c == condizione)
    }
    pub fn conosce(&self, magia: &str) -> bool {
        self.magie.iter().any(|m| &*m.id == magia)
    }
    /// L'ha con sé. Pugni e calci li hanno tutti.
    pub fn ha_arma(&self, w: &Arma) -> bool {
        &*w.id == "pugno" || self.armi.iter().any(|x| x.id == *w.base.as_ref().unwrap_or(&w.id))
    }
    /// Il tiro di una creatura, se quest'arma è la sua.
    pub fn tira_con(&self, w: Option<&Arma>) -> Option<&Tiro> {
        self.tiro.as_ref().filter(|t| w.is_some_and(|w| w.id == t.arma.id))
    }
    pub fn arma_mischia(&self) -> Option<&'static Arma> {
        self.armi.iter().find(|a| a.portata > 0).copied()
    }
    pub fn arma_tiro(&self) -> Option<&'static Arma> {
        self.armi.iter().find(|a| a.gittata.is_some()).copied()
    }
}

/// La scheda iniziale di un personaggio, nel formato JSON di sempre.
pub fn personaggio(id: &str) -> Option<Value> {
    PERSONAGGI.get(id).cloned()
}
/// Chi è stato creato con una delle prime cinque classi, al livello 5: parte dalla sua scheda, non da quella del personaggio pronto con lo stesso id.
fn livello5_creato(mut q: Oggetto) -> Option<Value> {
    use crate::classi::metti;
    use crate::mestieri::{caratteristica, classe, numero};
    use serde_json::json;
    let c = classe(&q).to_string();
    let forte = match c.as_str() {
        "paladino" | "guerriero" => "for",
        "mago" => "int",
        "ladro" => "des",
        "chierico" => "sag",
        _ => return None,
    };
    let pf = numero(&q, "pfMax") + 4 * ((numero(&q, "dv") / 2 + 1 + modificatore(caratteristica(&q, "cos"))).max(1) + crate::stirpe::robusto(&q));
    let (prima, dopo) = (caratteristica(&q, forte), (caratteristica(&q, forte) + 2).min(20));
    q["car"][forte] = dopo.into(); // l'aumento del 4° livello
    for (k, v) in [("liv", 5), ("pfMax", pf), ("pf", pf)] {
        q.insert(k.into(), v.into());
    }
    match c.as_str() {
        "paladino" => {
            q.insert("slot".into(), json!({"1": 4, "2": 2}));
            q.insert("punizione".into(), true.into());
            q.insert("attacchi".into(), 2.into());
            metti(&mut q, "mani", 25);
        }
        "guerriero" => {
            q.insert("attacchi".into(), 2.into());
            metti(&mut q, "impeto", 1);
        }
        "ladro" => {
            // l'armatura leggera segue la Destrezza
            let ca = numero(&q, "ca") + modificatore(dopo) - modificatore(prima);
            for (k, v) in [("ca", json!(ca)), ("furtivo", json!(3)), ("schivata", json!(true)), ("azioneScaltra", json!(true))] {
                q.insert(k.into(), v);
            }
        }
        _ => {
            q.insert("slot".into(), json!({"1": 4, "2": 3, "3": 2}));
        }
    }
    crate::classi::riprende_fiato(&mut q);
    Some(Value::Object(q))
}
/// La stessa scheda al livello 5, per la Palestra. None se il personaggio non ha un livello 5.
pub fn livello5(p: &Value) -> Option<Value> {
    use serde_json::json;
    let mut q = p.as_object()?.clone();
    if crate::classi::nuova(&q) {
        return crate::classi::livello5(&q).ok();
    }
    if q.contains_key("chiavi") {
        return livello5_creato(q); // i personaggi pronti non hanno `chiavi`
    }
    let id = q.get("id")?.as_str()?.to_string();
    let (extra, forte) = match id.as_str() {
        "sera" => (json!({"pfMax":44,"attacchi":2,"slot":{"1":4,"2":2},"punizione":true,"ris":{"mani":25,"senso":4,"luce":1}}), "car"),
        "fenwald" => {
            let mut m = q.get("magie")?.as_array()?.clone();
            m.push(json!("palla_fuoco"));
            (json!({"pfMax":32,"slot":{"1":4,"2":3,"3":2},"magie":m}), "int")
        }
        "pizzik" => (json!({"pfMax":38,"furtivo":3,"schivata":true,"azioneScaltra":true}), "des"),
        "hilde" => (json!({"pfMax":43,"slot":{"1":4,"2":3,"3":2}}), "sag"),
        "renzo" => {
            let mut ris = q.get("ris")?.clone();
            ris["impeto"] = json!(1);
            (json!({"pfMax":44,"attacchi":2,"ris":ris}), "for")
        }
        _ => return None,
    };
    q.extend(extra.as_object()?.clone());
    q.insert("liv".into(), json!(5));
    let c = q.get_mut("car")?.get_mut(forte)?;
    *c = json!(c.as_i64()? + 2);
    if id == "pizzik" {
        q.insert("ca".into(), json!(q["ca"].as_i64()? + 1));
    }
    q.insert("pf".into(), q["pfMax"].clone());
    crate::classi::riprende_fiato(&mut q);
    Some(Value::Object(q))
}
