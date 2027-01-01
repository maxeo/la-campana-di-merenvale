//! Le battute «[adatta]»: per chi si è scritto il passato il modello dello studio le può ridire a modo di quel personaggio.
//! Qui si trovano quelle che può ancora incontrare, si controllano le risposte e si mettono nella partita. Una battuta si riconosce dal testo che ha nella storia:
//! vale anche se la storia cambia, e se cambia proprio quella torna il testo del file.
use crate::origine;
use crate::partita::Partita;
use crate::schede::t;
use crate::testi::{falso, Blocco, Confronto, Se, Speciale, Storia};
use serde_json::{json, Map, Value};
use std::collections::{HashSet, VecDeque};

/// Dove restano scritte nel salvataggio: testo della storia → testo di questa partita. Alla pagina non si mandano.
pub const ADATTATE: &str = "adattate";

/// Una battuta da ridire.
#[derive(Clone, Debug)]
pub struct Battuta {
    /// Com'è scritta nella storia.
    pub scritta: String,
    /// Com'è per questo personaggio, col suo genere e il suo nome, senza virgolette.
    pub detta: String,
    pub prima: String,
    pub dopo: String,
}

/// Se una condizione può valere per questo personaggio, qualunque cosa succeda: None quando dipende da come si gioca.
fn esito(se: &Se, leggi: &dyn Fn(&str) -> Option<Value>) -> Option<bool> {
    let tutte = |l: &[Se], ferma: bool| {
        let l: Vec<_> = l.iter().map(|x| esito(x, leggi)).collect();
        if l.contains(&Some(ferma)) { Some(ferma) } else if l.contains(&None) { None } else { Some(!ferma) }
    };
    match se {
        Se::E(l) => tutte(l, false),
        Se::O(l) => tutte(l, true),
        Se::Non(x) => esito(x, leggi).map(|v| !v),
        Se::Vero(n) => leggi(n).map(|v| !falso(&v)),
        Se::Cfr(n, Confronto::Uguale | Confronto::Diverso, _) => leggi(n).map(|v| se.vale(&|_| v.clone())),
        Se::Cfr(..) => None,
    }
}
fn nude(t: &str) -> &str {
    t.strip_prefix('«').and_then(|t| t.strip_suffix('»')).filter(|t| !t.contains(['«', '»'])).unwrap_or(t)
}

impl Partita {
    fn puo(&self, storia: &Storia, se: &Option<Se>) -> bool {
        let fisse = ["protagonista", "proprio", "genere", "classe", "razza", "background", "privilegio", "devoto", "credente"];
        // paladini e chierici possono cambiare dio, gli altri no
        let anche = if self.st.favore().is_none() { &["culto", "divinita", "pantheon", "indole", "fede"][..] } else { &[] };
        se.as_ref().is_none_or(|se| esito(se, &|n| (fisse.contains(&n) || anche.contains(&n)).then(|| self.st.leggi(storia, n))) != Some(false))
    }
    /// Chi è, per il modello. None se il passato non l'ha scritto chi gioca.
    pub fn passato(&self) -> Option<Value> {
        let p = self.st.tutti().find(|p| t(p, "id") == self.st.protagonista).filter(|_| self.st.proprio)?;
        let b = p.get("background").filter(|b| b["id"] == origine::PERSONALIZZATO)?;
        let genere = match t(p, "genere") {
            "f" => "femmina",
            "m" => "maschio",
            _ => "neutro",
        };
        Some(json!({"passato": b["testo"].as_str().filter(|t| !t.is_empty())?, "genere": genere, "razza": p["razza"], "classe": p["classe"]}))
    }
    pub fn nome(&self) -> Option<String> {
        self.st.tutti().find(|p| t(p, "id") == self.st.protagonista).map(|p| t(p, "nome").into())
    }
    /// Le battute da adattare che si possono ancora incontrare, dalla più vicina. Restano fuori quelle già adattate e quelle con dentro un numero della partita.
    /// Con `nuova` anche quelle della prima scena, che nessuno ha ancora letto.
    pub fn da_adattare(&self, storia: &Storia, nuova: bool) -> Vec<Battuta> {
        let (Some(_), Some(qui)) = (self.passato(), &self.st.nodo) else { return vec![] };
        let (mut coda, mut viste, mut messe, mut o) = (VecDeque::from([qui.as_str()]), HashSet::new(), if nuova { HashSet::new() } else { self.mostrate(storia) }, vec![]);
        let fatte = self.st.altro.get(ADATTATE).and_then(Value::as_object);
        while let Some(id) = coda.pop_front() {
            let Some((_, n)) = storia.nodi.get_key_value(id).filter(|(id, _)| viste.insert(id.as_str())) else { continue };
            let mut gruppi: Vec<Vec<&Blocco>> = vec![n.blocchi.iter().collect()];
            let prossime = |x: &str| storia.nodi.get_key_value(x).map(|(k, _)| k.as_str());
            for x in n.opzioni.iter().filter(|x| self.puo(storia, &x.se)) {
                gruppi.push(x.risposta.iter().collect());
                coda.extend([Some(&x.a), x.no.as_ref()].into_iter().flatten().filter_map(|a| prossime(a)));
            }
            coda.extend(n.passaggi.iter().filter(|p| self.puo(storia, &p.se)).filter_map(|p| prossime(&p.a)));
            match n.speciale.as_ref().filter(|s| self.puo(storia, s.se())) {
                Some(Speciale::Battaglia { esiti, .. }) => coda.extend(esiti.values().filter_map(|a| prossime(a))),
                Some(Speciale::Confronto { id, .. }) => {
                    if let Some(c) = storia.confronti.get(id) {
                        coda.extend([&c.vinto, &c.rinuncia].into_iter().filter_map(|a| prossime(a)));
                        for d in c.dichiarazioni.iter().filter(|d| self.puo(storia, &d.se)) {
                            gruppi.push(vec![&d.battuta]);
                            gruppi.extend(d.incalza.iter().map(|x| x.blocchi.iter().collect()));
                            gruppi.extend(d.oppone.iter().map(|x| x.blocchi.iter().collect()));
                        }
                    }
                }
                _ => {}
            }
            for g in gruppi {
                let g: Vec<&Blocco> = g.into_iter().filter(|b| self.puo(storia, &b.se)).collect();
                for (i, b) in g.iter().enumerate().filter(|(_, b)| b.adatta && !b.testo.contains("{v:") && !b.testo.contains("{dio") && !b.testo.contains("{simbolo")) {
                    if fatte.is_some_and(|f| f.contains_key(&b.testo)) || !messe.insert(b.testo.clone()) {
                        continue;
                    }
                    let vicina = |b: Option<&&Blocco>| b.map_or(String::new(), |b| format!("{}: {}", b.chi.as_deref().unwrap_or("Narratore"), nude(&self.st.interpola(storia, &b.testo))));
                    o.push(Battuta { scritta: b.testo.clone(), detta: nude(&self.st.interpola(storia, &b.testo)).into(), prima: vicina(i.checked_sub(1).and_then(|i| g.get(i))), dopo: vicina(g.get(i + 1)) });
                }
            }
        }
        o
    }
    /// I testi che chi gioca può avere già letto: le scene per cui è passato e le risposte avute.
    fn mostrate(&self, storia: &Storia) -> HashSet<String> {
        let st = &self.st;
        let mut o = HashSet::new();
        for (i, id) in st.percorso.iter().enumerate() {
            let Some(n) = storia.nodi.get(id) else { continue };
            o.extend(n.blocchi.iter().map(|b| b.testo.clone()));
            let qui = i + 1 == st.percorso.len() && st.risposta.is_none();
            for (_, x) in n.opzioni.iter().enumerate().filter(|(k, _)| !qui || st.usate.get(id).is_some_and(|u| u.contains(k))) {
                o.extend(x.risposta.iter().map(|b| b.testo.clone()));
            }
        }
        if let Some(c) = st.confronto.as_ref().and_then(|c| storia.confronti.get(&c.id)) {
            for d in &c.dichiarazioni {
                let blocchi = [&d.battuta].into_iter().chain(d.incalza.iter().flat_map(|x| &x.blocchi)).chain(d.oppone.iter().flat_map(|x| &x.blocchi));
                o.extend(blocchi.map(|b| b.testo.clone()));
            }
        }
        o
    }
    /// Mette le battute ridite. A partita cominciata (`nuova` falso) lascia com'erano quelle già lette. Dice se ne è entrata qualcuna.
    pub fn adatta(&mut self, storia: &Storia, ridite: &Map<String, Value>, nuova: bool) -> bool {
        let lette = if nuova { HashSet::new() } else { self.mostrate(storia) };
        let mie = self.st.altro.entry(ADATTATE).or_insert_with(|| json!({}));
        let Some(mie) = mie.as_object_mut() else { return false };
        let prima = mie.len();
        for (k, v) in ridite.iter().filter(|(k, v)| v.is_string() && !lette.contains(*k)) {
            mie.entry(k.clone()).or_insert_with(|| v.clone());
        }
        let quante = mie.len();
        if quante == 0 {
            self.st.altro.remove(ADATTATE);
        }
        quante > prima
    }
    /// Che cosa serve per fare le voci di questa partita; None per i personaggi pronti, che le hanno già, e a partita finita.
    pub fn per_le_voci(&self, storia: &Storia) -> Option<Value> {
        let st = &self.st;
        let p = st.tutti().find(|p| t(p, "id") == st.protagonista).filter(|_| st.proprio && !st.finita)?;
        let mut v = json!({"nome": p["nome"], "genere": p["genere"], "da": st.nodo.as_ref()?, ADATTATE: st.altro.get(ADATTATE).unwrap_or(&json!({}))});
        for k in ["classe", "razza", "protagonista", "background", "privilegio", "devoto", "credente", "culto", "divinita", "pantheon", "indole", "fede"] {
            v[k] = st.leggi(storia, k);
        }
        Some(v)
    }
}

/// Le parole di un testo, in minuscolo.
fn parole(t: &str) -> Vec<String> {
    t.split(|c: char| !c.is_alphabetic()).filter(|p| !p.is_empty()).map(str::to_lowercase).collect()
}
/// La battuta ridita, pronta per la partita, se va bene: una riga sola, lunga più o meno come prima, senza segni strani, senza nomi che non c'erano e nel genere giusto.
pub fn ridita(b: &Battuta, nuova: &str, chi: &Value) -> Option<String> {
    let nuova = nude(nuova.trim()).trim().replace(['\'', '‘'], "’");
    let quanti = |t: &str| t.chars().count();
    let (era, ora) = (quanti(&b.detta), quanti(&nuova));
    let lunga = ora * 10 >= era * 4 && ora <= era * 3 / 2 + 25;
    let segni = nuova.chars().all(|c| c.is_ascii_alphanumeric() || "àèéìíòóùúÀÈÉÌÒÓÙ’“” ,.;:!?…–-".contains(c));
    if !lunga || !segni || !nuova.ends_with(['.', '!', '?', '…', '”']) || !nuova.starts_with(|c: char| c.is_uppercase() || c == '“') {
        return None;
    }
    let note: HashSet<String> = parole(&format!("{} {} {} {}", b.detta, b.prima, b.dopo, t_di(chi, "passato"))).into_iter().collect();
    let mut inizio = true;
    for p in nuova.split_whitespace() {
        let nuda = p.trim_start_matches('“');
        // «dell’Anna»: conta la parola dopo l'apostrofo
        let nome = nuda.rsplit('’').find(|x| x.chars().any(char::is_alphabetic)).unwrap_or(nuda);
        let maiuscola = nome.starts_with(char::is_uppercase);
        if maiuscola && !(inizio && nome.len() == nuda.len()) && !parole(nome).iter().all(|x| note.contains(x)) {
            return None;
        }
        inizio = p.trim_end_matches('”').ends_with(['.', '!', '?', '…', ':']);
    }
    let (l, genere) = (parole(&nuova), t_di(chi, "genere"));
    // i paragoni col passato suonano sempre spiegati
    let tutta = format!(" {} ", l.join(" "));
    if [" come quando ", " come quella volta ", " come quel giorno ", " proprio come ", " quasi come "].iter().any(|x| tutta.contains(x)) {
        return None;
    }
    // «stavo zitto», «da sola»: parole che quasi sempre dicono il genere di chi parla
    let di_se = ["zitt", "stanc", "abituat", "content", "cresciut", "nat", "cadut", "spaventat", "malat", "convint", "costrett"];
    let altro = |x: &str| match genere {
        "maschio" => x.ends_with('a'),
        "femmina" => x.ends_with('o'),
        _ => x.ends_with(['a', 'o']),
    };
    if l.iter().any(|p| altro(p) && di_se.contains(&&p[..p.len() - 1])) || l.windows(2).any(|w| w[0] == "da" && matches!(w[1].as_str(), "solo" | "sola") && altro(&w[1])) {
        return None;
    }
    // «sono stata», «ero già arrivato»: chi parla di sé nel genere sbagliato
    for (i, p) in l.iter().enumerate().filter(|(_, p)| matches!(p.as_str(), "sono" | "ero" | "fui" | "sarei" | "sarò" | "essermi" | "essere")) {
        let dopo = l[i + 1..].iter().find(|x| !matches!(x.as_str(), "già" | "mai" | "sempre" | "appena" | "ancora" | "anche" | "quasi" | "poi" | "solo" | "così" | "troppo" | "tanto" | "più" | "molto"));
        let finale = dopo.filter(|x| x.len() > 3 && ["at", "it", "ut", "st", "tt", "rs", "rt", "nt", "sc", "ns"].iter().any(|r| x[..x.len() - 1].ends_with(r))).and_then(|x| x.chars().last());
        let sbagliato = match (finale, genere) {
            (Some('o'), "maschio") | (Some('a'), "femmina") => false,
            (Some('o' | 'a'), _) => p != "essere",
            _ => false,
        };
        if sbagliato {
            return None;
        }
    }
    Some(if b.scritta.starts_with('«') { format!("«{nuova}»") } else { nuova })
}
fn t_di<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}

#[cfg(test)]
mod prove {
    use super::*;
    fn battuta() -> Battuta {
        Battuta { scritta: "«Mi succede ancora di svegliarmi con la paura di aver fatto tardi.»".into(), detta: "Mi succede ancora di svegliarmi con la paura di aver fatto tardi.".into(), prima: "Bastiano: A Brel ne abbiamo due.".into(), dopo: String::new() }
    }
    #[test]
    fn si_prendono_solo_le_battute_buone() {
        let chi = |g: &str| json!({"passato": "Facevo il sarto a Lumen con mia sorella Ada.", "genere": g});
        let si = |t: &str, g: &str| ridita(&battuta(), t, &chi(g)).is_some();
        assert_eq!(ridita(&battuta(), " Mi sveglio ancora cercando l'ago fra le lenzuola. ", &chi("neutro")).as_deref(), Some("«Mi sveglio ancora cercando l’ago fra le lenzuola.»"));
        assert!(si("«Mi sveglio ancora cercando l’ago di Ada fra le lenzuola.»", "neutro"), "un nome del passato");
        for no in ["", "Sì.", "Mi sveglio ancora cercando {nome} fra le lenzuola.", "Mi sveglio ancora.\nE cerco l’ago fra le lenzuola di casa.", "Mi sveglio ancora 🙂 cercando l’ago fra le lenzuola.", "Mi sveglio ancora cercando l’ago fra le lenzuola", "*Mi sveglio* ancora cercando l’ago fra le lenzuola.", "Mi sveglio ancora pensando a Kaelos e alle sue mani.", "mi sveglio ancora cercando l’ago fra le lenzuola."] {
            assert!(!si(no, "neutro"), "{no}");
        }
        assert!(!si(&"Mi sveglio ancora cercando l’ago. ".repeat(6), "neutro"));
        let (lui, lei) = ("Da quando sono arrivato qui mi sveglio cercando l’ago.", "Da quando sono già arrivata qui mi sveglio cercando l’ago.");
        assert!(si(lui, "maschio") && !si(lui, "femmina") && !si(lui, "neutro"));
        assert!(si("Mi sveglio ancora cercando l’ago, da sola e zitta.", "femmina") && !si("Mi sveglio ancora cercando l’ago, da sola.", "neutro") && !si("Mi sveglio ancora zitto cercando l’ago.", "neutro"));
        assert!(!si("Mi sveglio ancora cercando l’ago, come quando cucivo.", "neutro"));
        assert!(si(lei, "femmina") && !si(lei, "maschio") && !si(lei, "neutro"));
    }
}
