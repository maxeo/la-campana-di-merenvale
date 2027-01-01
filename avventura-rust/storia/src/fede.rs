//! Le fedi: che cosa pensa del protagonista il suo dio. Le scelte col segno `[colpa …]` offendono un culto o un dio; contano solo per
//! paladini e chierici di quella fede. Si passa da in grazia ad ammonito a in disgrazia, e se ne esce rimediando o cambiando dio (i nodi `ira_…`).
//! I poteri che il dio toglie si mettono da parte nella scheda, sotto `spento`: così battaglie, scene e campo non devono sapere niente.
use crate::creazione::{devoto, lista};
use crate::partita::{Fatto, Stato};
use crate::schede::{self as sk, t};
use crate::testi::{Effetto, Opzione, Storia};
use regole::classi::DOTI;
use regole::schede::{intero, magia, Oggetto};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::sync::LazyLock;

/// Precetti e presagio di ogni culto; precetto e simbolo di ogni divinità.
pub static DATI: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../dati/fede.json")).expect("fede.json"));
/// Dove sta la fede fra i campi in più dello stato. Se manca si è in grazia. Alla pagina si manda `vista.fede`.
pub const FEDE: &str = "fede";
/// Nella scheda: i poteri messi da parte.
pub const SPENTO: &str = "spento";
/// Prima dell'id, nel diario: la riga la scrive il motore, non la bibbia.
const NEL_DIARIO: &str = "fede_";
const NIENTE: &str = "no";
const SONNO: &str = "ira_sonno";
/// Come comincia, fra i poteri spenti, la riga di uno slot.
const SLOT: &str = "Slot di livello ";

/// Gli incantesimi che vengono dal dio: quelli di dominio e quelli del giuramento.
const DOMINIO: [&str; 3] = ["benedizione", "cura_ferite", "arma_spirituale"];
const GIURAMENTO: [&str; 2] = ["protezione_bene_male", "santuario"];

/// Il segno di una scelta: che cosa offende, e quanto.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Colpa {
    pub culto: Option<String>,
    pub dio: Option<String>,
    pub peso: Peso,
}
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Peso {
    Lieve,
    Grave,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Favore {
    Grazia,
    Ammonito,
    Disgrazia,
    /// Ha lasciato il vecchio dio e cerca il nuovo.
    Rinuncia,
}
use Favore::*;
impl Favore {
    pub const TUTTI: [Favore; 4] = [Grazia, Ammonito, Disgrazia, Rinuncia];
    pub fn id(self) -> &'static str {
        ["grazia", "ammonito", "disgrazia", "rinuncia"][self as usize]
    }
    fn da(id: &str) -> Option<Favore> {
        Favore::TUTTI.into_iter().find(|f| f.id() == id)
    }
    /// Senza il genere di chi gioca.
    fn titolo(self) -> &'static str {
        ["In grazia", "Sotto ammonizione", "In disgrazia", "Senza un dio"][self as usize]
    }
    /// Che cosa succede dopo una colpa.
    fn dopo(self, p: Peso) -> Favore {
        match (self, p) {
            (Grazia, Peso::Lieve) => Ammonito,
            (Grazia | Ammonito, _) => Disgrazia,
            (x, _) => x,
        }
    }
}

/* ---------- le divinità ---------- */
fn divinita(id: &str) -> Option<&'static Value> {
    DOTI["divinita"].get(id)
}
/// Il dio di una scheda. Ao non conta: non ha culto e non ascolta nessuno.
fn dio_di(p: &Oggetto) -> Option<&str> {
    Some(t(p, "divinita")).filter(|id| divinita(id).is_some_and(|d| d["senza_poteri"] != true))
}
fn culto(id: &str) -> &'static str {
    divinita(id).and_then(|d| d["culto"].as_str()).unwrap_or("nessuno")
}
/// Il lato del bene o del male nell'allineamento del dio; neutra anche per chi non ne ha uno.
pub(crate) fn indole(id: Option<&str>) -> &'static str {
    match id.and_then(divinita).and_then(|d| d["allineamento"].as_str()).and_then(|a| a.rsplit(' ').next()) {
        Some("buono") => "buona",
        Some("malvagio") => "malvagia",
        _ => "neutra",
    }
}
/// L'inizio che spetta a chi, per classe o background, avrebbe quello della custode: resta solo ai fedeli della santa.
pub(crate) fn inizio(dio: Option<&str>) -> &'static str {
    match indole(dio) {
        _ if dio == Some("sole") => "sera",
        "buona" => "fede_buona",
        "malvagia" => "fede_malvagia",
        _ => "fede_neutra",
    }
}
/// I tre precetti: due del culto, uno suo.
fn precetti(id: &str) -> Vec<&'static str> {
    lista(DATI["culti"][culto(id)].get("precetti")).into_iter().chain(DATI["divinita"][id]["precetto"].as_str()).collect()
}
/// Per la creazione e la scheda: ciò che si legge di un dio oltre a quello che sta in `doti.json`.
pub(crate) fn scheda_del_dio(id: &str) -> Option<Value> {
    let d = &DATI["divinita"][id];
    d.is_object().then(|| json!({"precetti": precetti(id), "simbolo": d["simbolo"], "indole": indole(Some(id))}))
}
pub fn tabella() -> Value {
    DOTI["divinita"].as_object().into_iter().flatten().filter_map(|(id, _)| Some((id.clone(), scheda_del_dio(id)?))).collect::<Oggetto>().into()
}
/// Gli articoli con cui può cominciare un nome, e le preposizioni articolate nello stesso ordine.
const ARTICOLI: [&str; 7] = ["Il ", "Lo ", "La ", "I ", "Gli ", "Le ", "L’"];
const ARTICOLATE: [(&str, [&str; 7]); 3] = [
    ("a", ["al ", "allo ", "alla ", "ai ", "agli ", "alle ", "all’"]),
    ("di", ["del ", "dello ", "della ", "dei ", "degli ", "delle ", "dell’"]),
    ("da", ["dal ", "dallo ", "dalla ", "dai ", "dagli ", "dalle ", "dall’"]),
];
/// Il nome di un dio dentro una frase: `che` è la preposizione, o niente. `inizio`: comincia la frase.
pub fn nome_del_dio(id: Option<&str>, che: &str, inizio: bool) -> String {
    let d = id.and_then(divinita);
    let nome = d.and_then(|d| d["breve"].as_str().or(d["nome"].as_str())).unwrap_or("Gli dèi");
    let (i, nudo) = ARTICOLI.iter().enumerate().find_map(|(i, a)| Some((Some(i), nome.strip_prefix(a)?))).unwrap_or((None, nome));
    let (prima, prep) = che.strip_suffix(" a").map_or(("", che), |x| (x, "a"));
    let corpo = match (i, ARTICOLATE.iter().find(|x| x.0 == prep)) {
        (Some(i), Some((_, con))) => format!("{}{nudo}", con[i]),
        (Some(i), None) => format!("{prep} {}{nudo}", ARTICOLI[i].to_lowercase()),
        // «ad Ade», ma «a Era»
        (None, _) if prep == "a" && nudo.starts_with(['A', 'À', 'Á']) => format!("ad {nudo}"),
        (None, _) => format!("{prep} {nudo}"),
    };
    let tutto = format!("{prima} {corpo}").trim().to_string();
    if inizio { maiuscola(&tutto) } else { tutto }
}
fn maiuscola(t: &str) -> String {
    t.chars().take(1).flat_map(char::to_uppercase).chain(t.chars().skip(1)).collect()
}
/// Dopo `prima` comincia una frase?
pub(crate) fn comincia(prima: &str) -> bool {
    let p = prima.trim_end();
    p.is_empty() || p.ends_with(['.', '!', '?', '…', '«', '“'])
}

/* ---------- i poteri ---------- */
/// Gli incantesimi che restano in questo stato.
fn resta(p: &Oggetto, f: Favore, id: &str) -> bool {
    let divini: &[&str] = match sk::chiave(p, "classe").as_str() {
        "chierico" => &DOMINIO,
        "paladino" if t(p, "sottoclasse") == "devozione" => &GIURAMENTO,
        _ => &[],
    };
    match f {
        Grazia | Ammonito => true,
        Disgrazia => !divini.contains(&id),
        // quelli della razza non vengono dal dio
        Rinuncia => magia(id).is_none_or(|m| m.liv == 0) || regole::stirpe::usi_propri(p, id).is_some(),
    }
}
/// Rimette nella scheda tutto ciò che si era messo da parte.
pub(crate) fn riaccendi(p: &mut Oggetto) {
    let Some(Value::Object(mut s)) = p.remove(SPENTO) else { return };
    for (che, l) in [("slot", s.remove("slot")), ("ris", s.remove("ris"))] {
        for (k, v) in l.as_ref().and_then(Value::as_object).into_iter().flatten() {
            let (ora, max) = (intero(&v[0]).unwrap_or(0), intero(&v[1]).unwrap_or(0));
            sk::metti_pieno(p, che, k, max);
            sk::metti(p, che, k, (sk::dentro(p, che, k).unwrap_or(0) + ora).min(max));
        }
    }
    for k in ["magie", "punizione"] {
        if let Some(v) = s.remove(k) {
            p.insert(k.into(), v);
        }
    }
}
/// Il chierico non ha Incanalare divinità: l'ammonizione gli toglie uno slot del livello più alto che ha, purché gliene resti almeno uno. Vale sulla scheda intera.
fn slot_dell_ammonito(p: &Oggetto) -> Option<String> {
    if sk::chiave(p, "classe") != "chierico" {
        return None;
    }
    let slot: Vec<(&String, i32)> = p.get("pieno")?["slot"].as_object()?.iter().filter_map(|(k, v)| Some((k, intero(v)?))).filter(|x| x.1 > 0).collect();
    (slot.iter().map(|x| x.1).sum::<i32>() > 1).then(|| slot.iter().max_by_key(|x| x.0.parse::<i32>().unwrap_or(0)).map(|x| x.0.clone()))?
}
/// Che cosa costa un'ammonizione a chi ha questa scheda intera: per la scelta, e per la scheda.
fn costo_dell_ammonizione(p: &Oggetto) -> (String, String) {
    if sk::pieno(p, "ris", "incanalare").is_some_and(|n| n != 0) {
        return ("Non potrai usare Incanalare divinità finché non avrai rimediato.".into(), "Finché non rimedi, non puoi usare Incanalare divinità.".into());
    }
    match slot_dell_ammonito(p) {
        Some(k) => (format!("Avrai uno slot di livello {k} in meno finché non avrai rimediato."), format!("Finché non rimedi, hai uno slot di livello {k} in meno.")),
        None => ("La prossima colpa ti farà cadere in disgrazia.".into(), "Per ora non hai perso nessun potere.".into()),
    }
}
/// Toglie dalla scheda ciò che il dio non concede più. Di slot e risorse si mette da parte `[quanti ce n'erano in più, il massimo]`.
fn spegni(p: &mut Oggetto, f: Favore) {
    riaccendi(p);
    if f == Grazia {
        return;
    }
    let (mut slot, mut ris) = (Map::new(), Map::new());
    for k in if f == Ammonito { &["incanalare"][..] } else { &["incanalare", "mani"] } {
        if let Some(max) = sk::pieno(p, "ris", k).filter(|x| *x != 0) {
            ris.insert(k.to_string(), json!([sk::dentro(p, "ris", k).unwrap_or(0), max]));
            if let Some(o) = p.get_mut("ris").and_then(Value::as_object_mut) {
                o.remove(*k);
            }
            if let Some(o) = p.get_mut("pieno").and_then(|x| x["ris"].as_object_mut()) {
                o.remove(*k);
            }
        }
    }
    let mut s = json!({"stato": f.id(), "ris": ris});
    let livelli: Vec<String> = p.get("pieno").and_then(|x| x["slot"].as_object()).into_iter().flatten().map(|(k, _)| k.clone()).collect();
    let meno = if f == Ammonito { slot_dell_ammonito(p) } else { None };
    for k in livelli.into_iter().filter(|k| f >= Disgrazia || Some(k) == meno.as_ref()) {
        let (max, ora) = (sk::pieno(p, "slot", &k).unwrap_or(0), sk::dentro(p, "slot", &k).unwrap_or(0));
        let nuovo = match f {
            Rinuncia => 0,
            Disgrazia => (max + 1) / 2,
            _ => max - 1,
        };
        slot.insert(k.clone(), json!([(ora - nuovo).max(0), max]));
        sk::metti_pieno(p, "slot", &k, nuovo);
        sk::metti(p, "slot", &k, ora.min(nuovo));
    }
    if !slot.is_empty() {
        s["slot"] = slot.into();
    }
    if f >= Disgrazia {
        if let Some(x) = p.remove("punizione") {
            s["punizione"] = x;
        }
        if let Some(l) = p.get("magie").cloned() {
            let restano: Vec<Value> = l.as_array().into_iter().flatten().filter(|m| m.as_str().is_some_and(|m| resta(p, f, m))).cloned().collect();
            p.insert("magie".into(), restano.into());
            s["magie"] = l;
        }
    }
    p.insert(SPENTO.into(), s);
}
/// Di un potere con questo nome: perché adesso non c'è. Il secondo valore è vero se ne resta una parte.
pub(crate) fn potere_spento(p: &Oggetto, nome: &str) -> Option<(&'static str, bool)> {
    let f = Favore::da(p.get(SPENTO)?["stato"].as_str()?)?;
    let (da, parte) = match nome {
        "Incanalare divinità" => (Ammonito, false),
        "Imposizione delle mani" | "Punizione divina" | "Incantesimi del giuramento" => (Disgrazia, false),
        // il bonus alle altre cure viene dallo studio, non dalla preghiera
        "Dominio della Vita" => (Disgrazia, true),
        _ => return None,
    };
    (f >= da).then(|| (perche(f), parte))
}
fn perche(f: Favore) -> &'static str {
    match f {
        Grazia => "",
        Ammonito => "Hai ricevuto un’ammonizione. Potrai usare di nuovo Incanalare divinità quando avrai rimediato alla colpa.",
        Disgrazia => "Hai perso il favore del tuo dio. Per recuperare i poteri, completa la penitenza o fai voto a un’altra divinità.",
        Rinuncia => "Hai lasciato il tuo dio. Per recuperare i poteri devi fare voto alla nuova divinità.",
    }
}

/* ---------- lo stato ---------- */
/// La riga del diario, se `id` è una di quelle scritte qui.
pub(crate) fn nel_diario(id: &str) -> Option<String> {
    let id = id.strip_prefix(NEL_DIARIO)?;
    if let Some(d) = id.strip_prefix("voto_") {
        return divinita(d).map(|_| format!("Hai fatto voto {}. Inizi il servizio con un’ammonizione.", nome_del_dio(Some(d), "a", false)));
    }
    Some(match Favore::da(id)? {
        Grazia => "Hai rimediato alla tua colpa. Il tuo dio ti ascolta di nuovo.",
        Ammonito => "Hai ricevuto un’ammonizione. Se non rimedi, la prossima colpa ti farà cadere in disgrazia.",
        Disgrazia => "Hai perso il favore del tuo dio. Il simbolo si è spento.",
        Rinuncia => "Hai lasciato il tuo dio. Fino al nuovo voto puoi usare solo i trucchetti e gli incantesimi innati della tua razza.",
    }.into())
}
impl Stato {
    fn e_devoto(&self) -> bool {
        devoto(&sk::chiave(self.io(), "classe"))
    }
    /// None per chi non è paladino o chierico.
    pub(crate) fn favore(&self) -> Option<Favore> {
        self.e_devoto().then(|| self.altro.get(FEDE).and_then(|v| v["stato"].as_str()).and_then(Favore::da).unwrap_or(Grazia))
    }
    /// Le colpe di questa scena: pesano quando finisce.
    fn attesa(&self) -> Vec<Peso> {
        self.altro.get(FEDE).and_then(|v| serde_json::from_value(v["attesa"].clone()).ok()).unwrap_or_default()
    }
    fn numero(&self, nome: &str) -> i64 {
        self.variabili.get(nome).and_then(Value::as_i64).unwrap_or(0)
    }
    fn guida_scelta(&self) -> Option<&str> {
        self.variabili.get("ira_guida").and_then(Value::as_str).filter(|g| divinita(g).is_some())
    }
    /// Il dio a cui adesso si deve rispondere: chi ha rinunciato vive già secondo i precetti del nuovo.
    fn a_chi_risponde(&self) -> Option<&str> {
        match self.favore()? {
            Rinuncia => self.guida_scelta(),
            _ => dio_di(self.io()),
        }
    }
    /// Per le condizioni della storia.
    pub(crate) fn leggi_fede(&self, che: &str) -> Option<Value> {
        let dio = dio_di(self.io());
        // anche Ao, che non conta per il resto
        let scelto = Some(t(self.io(), "divinita")).filter(|id| divinita(id).is_some());
        Some(match che {
            "devoto" => json!(self.e_devoto() as i32),
            "credente" => json!(dio.is_some() as i32),
            "culto" => json!(dio.map_or("nessuno", culto)),
            "divinita" => json!(scelto.unwrap_or("nessuna")),
            "pantheon" => json!(scelto.and_then(|id| DOTI["divinita"][id]["gruppo"].as_str()).unwrap_or("nessuno")),
            "indole" => json!(indole(dio)),
            "fede" => json!(self.favore().map_or(NIENTE, Favore::id)),
            _ => return None,
        })
    }
    /// `{dio}`, `{dio:a}` e `{simbolo}` dentro un testo; `prima` è ciò che si è già scritto.
    pub(crate) fn nomina_dio(&self, segno: &str, prima: &str) -> Option<String> {
        let dio = dio_di(self.io());
        match segno {
            "simbolo" => Some(dio.and_then(|d| DATI["divinita"][d]["simbolo"].as_str()).unwrap_or("simbolo").into()),
            "dio" => Some(nome_del_dio(dio, "", comincia(prima))),
            _ => Some(nome_del_dio(dio, segno.strip_prefix("dio:")?.trim(), comincia(prima))),
        }
    }

    /* ---------- le colpe ---------- */
    /// La colpa più pesante di questa scelta fra quelle che valgono per chi gioca.
    fn colpa(&self, o: &Opzione) -> Option<Peso> {
        let dio = self.a_chi_risponde()?;
        o.colpe.iter().filter(|c| c.dio.as_deref() == Some(dio) || c.culto.as_deref() == Some(culto(dio))).map(|c| c.peso).max()
    }
    /// Segna la colpa di una scelta e dà gli effetti da applicare: che cosa si è fatto si ricorda solo se era una colpa per il suo dio.
    pub(crate) fn pecca<'a>(&mut self, o: &'a Opzione) -> std::borrow::Cow<'a, [Effetto]> {
        let Some(p) = self.colpa(o) else {
            return if o.colpe.is_empty() { (&o.effetti[..]).into() } else { o.effetti.iter().filter(|e| e.n.as_deref() != Some("ira_fatto")).cloned().collect::<Vec<_>>().into() };
        };
        let mut l = self.attesa();
        l.push(p);
        let l: Vec<&str> = l.iter().map(|p| if *p == Peso::Grave { "grave" } else { "lieve" }).collect();
        let stato = self.favore().unwrap_or(Grazia).id();
        self.altro.insert(FEDE.into(), json!({"stato": stato, "attesa": l}));
        (&o.effetti[..]).into()
    }
    /// Finisce una scena: le colpe commesse pesano adesso, mai in mezzo a uno scontro.
    pub(crate) fn sconta(&mut self, storia: &Storia) {
        let (Some(era), colpe) = (self.favore(), self.attesa()) else { return };
        if colpe.is_empty() {
            return;
        }
        let ora = colpe.into_iter().fold(era, Favore::dopo);
        // ogni colpa interrompe la penitenza; chi ha rinunciato torna al turno col garante
        for (k, v) in [("ira_passo", (ora == Rinuncia) as i64), ("ira_errori", 0)] {
            if storia.variabili.contains_key(k) {
                self.variabili.insert(k.into(), v.into());
            }
        }
        self.passa_a(ora);
        if ora == era {
            let testo = if ora == Rinuncia { "Non hai rispettato l’impegno. Devi ripetere il turno con il garante." } else { "Hai commesso un’altra colpa. Devi ricominciare la penitenza." };
            self.evento(json!({"t": "fede", "stato": ora.id(), "prima": era.id(), "titolo": ora.titolo(), "testo": testo, "simbolo": "spento"}));
        } else {
            let testo = match dio_di(self.io()) {
                Some(d) if ora == Ammonito => DATI["culti"][culto(d)]["presagio"].as_str().unwrap_or("").to_string(),
                d => format!("Hai perso il favore {}. Il tuo simbolo si è spento.", nome_del_dio(d, "di", false)),
            };
            self.racconta_fede(era, testo, None);
        }
    }
    /// Cambia stato: accende o spegne i poteri e fa finire gli incantesimi che non si hanno più.
    fn passa_a(&mut self, f: Favore) {
        if f == Grazia {
            self.altro.remove(FEDE);
        } else {
            self.altro.insert(FEDE.into(), json!({"stato": f.id()}));
        }
        self.spegni_i_poteri();
        let (mio, magie) = (self.protagonista.clone(), self.io().get("magie").cloned().unwrap_or(Value::Null));
        if f >= Disgrazia {
            self.incantesimi.retain(|a| a.di != mio || magie.as_array().is_some_and(|l| l.iter().any(|m| m == &*a.m.id)));
        }
    }
    fn racconta_fede(&mut self, era: Favore, testo: String, dio: Option<&str>) {
        let ora = self.favore().unwrap_or(Grazia);
        let riga = dio.map_or_else(|| format!("{NEL_DIARIO}{}", ora.id()), |d| format!("{NEL_DIARIO}voto_{d}"));
        self.diario.retain(|d| *d != riga); // se ci si torna la riga è di nuovo l'ultima
        self.diario.push(riga);
        self.evento(json!({"t": "fede", "stato": ora.id(), "prima": era.id(), "titolo": ora.titolo(), "testo": testo, "simbolo": simbolo(ora), "dio": dio}));
    }
    /// `! fede …`, `! rinuncia`, `! nuovo dio …`. Chi non è devoto non ha niente da cambiare.
    pub(crate) fn cambia_fede(&mut self, e: &Effetto) -> Fatto {
        let Some(era) = self.favore() else { return Ok(()) };
        let (ora, dio) = match e.t.as_str() {
            "fede" => (e.v.as_ref().and_then(Value::as_str).and_then(Favore::da).ok_or("Errore interno: fede sconosciuta")?, None),
            "rinuncia" => (Rinuncia, None),
            _ => (Ammonito, Some(e.id.as_deref().filter(|d| divinita(d).is_some_and(|x| x["senza_poteri"] != true)).ok_or("Errore interno: divinità sconosciuta")?)),
        };
        if ora == era && dio.is_none() {
            return Ok(());
        }
        if let Some(d) = dio {
            let (d, mio) = (json!(d), self.protagonista.clone());
            if let Some(p) = self.scheda_mut(&mio) {
                p.insert("divinita".into(), d);
            }
        }
        let prima = self.io().get(SPENTO).is_some();
        self.passa_a(ora);
        let suo = nome_del_dio(dio_di(self.io()), "a", false);
        let testo = match (ora, dio) {
            (_, Some(_)) => format!("Hai fatto voto {suo}. Recuperi i poteri, ma inizi con un’ammonizione. {}", costo_dell_ammonizione(&self.io_intero()).1),
            (Grazia, _) if prima => "Il simbolo ha ripreso luce. I tuoi poteri sono tornati.".into(),
            _ => nel_diario(&format!("{NEL_DIARIO}{}", ora.id())).unwrap_or_default(),
        };
        self.racconta_fede(era, testo, dio);
        Ok(())
    }

    /* ---------- i poteri ---------- */
    /// Mette da parte ciò che il dio non concede.
    pub(crate) fn spegni_i_poteri(&mut self) {
        let (f, mio) = (self.favore().unwrap_or(Grazia), self.protagonista.clone());
        if let Some(p) = self.scheda_mut(&mio) {
            spegni(p, f);
        }
    }
    /// Riposi e livelli lavorano sulla scheda intera; poi si rimette da parte ciò che è spento.
    pub(crate) fn a_poteri_accesi<T>(&mut self, f: impl FnOnce(&mut Stato) -> T) -> T {
        self.tutti_mut().for_each(riaccendi);
        let r = f(self);
        self.spegni_i_poteri();
        r
    }
    /// La scheda di chi gioca com'è davvero, anche se il dio tace.
    pub(crate) fn io_intero(&self) -> Oggetto {
        let mut p = self.io().clone();
        riaccendi(&mut p);
        p
    }
    /// Chi ha ceduto il prossimo riposo lungo lo salta: la notte passa, ma nessuno recupera. Vero se era questo.
    pub(crate) fn cede_il_riposo(&mut self) -> bool {
        if self.numero(SONNO) <= 0 {
            return false;
        }
        self.variabili.insert(SONNO.into(), json!(0));
        self.evento(json!({"t": "riposo_ceduto", "testo": "Hai rinunciato a questo riposo lungo. Lavori tutta la notte e nessuno nel gruppo recupera le forze."}));
        true
    }

    /* ---------- vista ---------- */
    /// L'avviso su una scelta, solo per il devoto che offende.
    pub(crate) fn avviso(&self, o: &Opzione) -> Option<Value> {
        let peso = self.colpa(o)?;
        let era = self.attesa().into_iter().fold(self.favore()?, Favore::dopo);
        let poi = match (era, era.dopo(peso)) {
            (Rinuncia, _) => "Dovrai ripetere il turno con il garante.",
            (Disgrazia, _) => "Dovrai ricominciare la penitenza.",
            (_, Ammonito) => &*format!("Riceverai un’ammonizione. {}", costo_dell_ammonizione(&self.io_intero()).0),
            _ => "Cadrai in disgrazia. Il simbolo si spegnerà e perderai molti dei tuoi poteri.",
        };
        let grave = peso == Peso::Grave;
        let testo = format!("Colpa {} {}", if grave { "grave" } else { "lieve" }, nome_del_dio(self.a_chi_risponde(), "davanti a", false));
        Some(json!({"peso": if grave { "grave" } else { "lieve" }, "testo": testo, "poi": poi}))
    }
    /// Lo stato della fede per la scheda: None per chi non è paladino o chierico.
    pub(crate) fn vista_fede(&self) -> Option<Value> {
        let f = self.favore()?;
        let id = dio_di(self.io())?;
        let d = divinita(id)?;
        let (passo, errori) = (self.numero("ira_passo"), self.numero("ira_errori"));
        let cd = |da: i64| (da - errori).max(10) + regole::difficolta::prove(&self.difficolta) as i64;
        let passi: Vec<(String, bool)> = match f {
            Grazia => vec![],
            Ammonito => vec![("Restituire a chi ha subito il torto ciò che gli spetta e rinunciare al prossimo riposo lungo.".into(), passo > 0), ("Coprire per intero il turno della persona danneggiata.".into(), false)],
            Disgrazia => vec![
                ("Riparare al danno con chi l’ha subito.".into(), passo > 0),
                ("Cedere un premio o rinunciare al prossimo riposo lungo per coprire due turni.".into(), passo > 1),
                (format!("Compiere il rito superando una prova di Religione con CD {}.", cd(13)), false),
            ],
            Rinuncia => vec![
                ("Trovare chi garantisca per te.".into(), true),
                ("Svolgere il turno rispettando i precetti del nuovo culto.".into(), passo > 1),
                (format!("Superare la prova del nuovo culto, con CD {}.", cd(16)), passo > 2),
                ("Pronunciare il voto.".into(), false),
            ],
        };
        let testo = match f {
            Grazia => format!("Hai il favore {}.", nome_del_dio(Some(id), "di", false)),
            Ammonito => format!("{} Un’altra colpa, anche lieve, ti fa cadere in disgrazia.", costo_dell_ammonizione(&self.io_intero()).1),
            Disgrazia => format!("Il tuo simbolo è spento. Conservi i trucchetti e metà degli slot di ogni livello, arrotondata per eccesso.{}", match sk::chiave(self.io(), "classe").as_str() {
                "chierico" => " Non puoi usare gli Incantesimi di dominio.",
                _ if t(self.io(), "sottoclasse") == "devozione" => " Non puoi usare gli Incantesimi del giuramento.",
                _ => "",
            }),
            Rinuncia => "Hai lasciato il tuo dio. Fino al nuovo voto puoi usare solo i trucchetti e gli incantesimi innati della tua razza.".into(),
        };
        let mut v = json!({
            "stato": f.id(), "titolo": f.titolo(), "testo": testo, "divinita": id, "nome": d["nome"], "frase": d["testo"], "precetti": precetti(id),
            "simbolo": {"parola": DATI["divinita"][id]["simbolo"], "stato": simbolo(f)},
            "passi": passi.iter().map(|(t, fatto)| json!({"testo": t, "fatto": fatto})).collect::<Vec<_>>(),
            "prossimo": passi.iter().find(|p| !p.1).map(|p| &p.0), "dove": (f != Grazia).then_some("Cerca il carro dei cambi a Brel, a Sottoporto, tra le case di Pietragrigia o a Velhaven."),
            "spenti": self.spenti(f), "riposo_ceduto": self.numero(SONNO) > 0, "segno": self.numero("ira_segno") > 0,
        });
        if f == Disgrazia {
            v["altra_strada"] = json!("Puoi anche lasciare il tuo dio e cercarne un altro. È un percorso più difficile. Fino al nuovo voto puoi usare solo i trucchetti e gli incantesimi innati della tua razza.");
        }
        if let (Rinuncia, Some(g)) = (f, self.guida_scelta()) {
            v["nuovo"] = json!({"divinita": g, "nome": divinita(g)?["nome"], "precetti": precetti(g)});
        }
        Some(v)
    }
    fn spenti(&self, f: Favore) -> Vec<Value> {
        let p = self.io();
        let Some(s) = p.get(SPENTO) else { return vec![] };
        let mut l: Vec<String> = [("incanalare", "Incanalare divinità"), ("mani", "Imposizione delle mani")].into_iter().filter(|(k, _)| s["ris"].get(k).is_some()).map(|x| x.1.into()).collect();
        if s.get("punizione").is_some() {
            l.push("Punizione divina".into());
        }
        let ora = p.get("magie").and_then(Value::as_array);
        let tolte: Vec<&str> = lista(s.get("magie")).into_iter().filter(|m| !ora.is_some_and(|l| l.iter().any(|x| x == m))).filter_map(|m| magia(m).map(|m| &*m.nome)).collect();
        if !tolte.is_empty() {
            l.push(format!("{}: {}", if f == Rinuncia { "Incantesimi" } else if sk::chiave(p, "classe") == "paladino" { "Incantesimi del giuramento" } else { "Incantesimi di dominio" }, tolte.join(", ")));
        }
        for (k, v) in s["slot"].as_object().into_iter().flatten() {
            let (max, ora) = (intero(&v[1]).unwrap_or(0), sk::pieno(p, "slot", k).unwrap_or(0));
            if max > ora {
                l.push(format!("{SLOT}{k}: {ora} su {max}"));
            }
        }
        l.into_iter().map(|nome| json!({"nome": nome, "perche": if f == Ammonito && nome.starts_with(SLOT) { "Hai ricevuto un’ammonizione. Recupererai lo slot quando avrai rimediato alla colpa." } else { perche(f) }})).collect()
    }
}
fn simbolo(f: Favore) -> &'static str {
    if f >= Disgrazia { "spento" } else { "acceso" }
}
