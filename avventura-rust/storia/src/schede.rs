//! Le schede del gruppo fuori dalla battaglia: restano oggetti JSON, qui si leggono e si fanno crescere.
use regole::schede::{indice_car, intero, modificatore, pf_massimi, vero, Oggetto, ABILITA};
use serde_json::{json, Value};

pub fn n(p: &Oggetto, k: &str) -> i32 {
    p.get(k).and_then(intero).unwrap_or(0)
}
pub fn t<'a>(p: &'a Oggetto, k: &str) -> &'a str {
    p.get(k).and_then(Value::as_str).unwrap_or("")
}
/// Un valore dentro un campo: `dentro(p, "slot", "1")`.
pub fn dentro(p: &Oggetto, k: &str, s: &str) -> Option<i32> {
    p.get(k)?.get(s).and_then(intero)
}
pub fn contiene(p: &Oggetto, k: &str, v: &str) -> bool {
    p.get(k).and_then(Value::as_array).is_some_and(|l| l.iter().any(|x| x == v))
}
pub(crate) fn metti(p: &mut Oggetto, k: &str, s: &str, v: i32) {
    if let Some(o) = p.entry(k).or_insert_with(|| json!({})).as_object_mut() {
        o.insert(s.into(), v.into());
    }
}
/// Scrive anche in `pieno`, ciò che i riposi ridanno.
pub(crate) fn metti_pieno(p: &mut Oggetto, k: &str, s: &str, v: i32) {
    if let Some(o) = p.get_mut("pieno").and_then(Value::as_object_mut) {
        metti(o, k, s, v);
    }
}
pub fn pieno(p: &Oggetto, k: &str, s: &str) -> Option<i32> {
    p.get("pieno").and_then(Value::as_object).and_then(|o| dentro(o, k, s))
}
pub fn modif(p: &Oggetto, c: &str) -> i32 {
    modificatore(dentro(p, "car", c).unwrap_or(10))
}
fn competenza(p: &Oggetto) -> i32 {
    2 + (n(p, "liv").max(1) - 1) / 4
}
pub fn bonus_abilita(p: &Oggetto, a: &str) -> Option<i32> {
    let c = ABILITA.get(a)?.get(1)?.as_str()?;
    let volte = if contiene(p, "maestria", a) { 2 } else { contiene(p, "comp", a) as i32 };
    Some(modif(p, c) + if volte > 0 { volte * competenza(p) } else { factotum(p) })
}
/// Factotum: dal secondo livello il bardo aggiunge metà competenza dove non è competente (SRD p. 13).
fn factotum(p: &Oggetto) -> i32 {
    if n(p, "liv") >= 2 && chiave(p, "classe") == "bardo" { competenza(p) / 2 } else { 0 }
}
/// Bonus di una prova: un'abilità, o una caratteristica pura.
pub fn bonus_prova(p: &Oggetto, a: &str) -> Option<i32> {
    if indice_car(a).is_some() { Some(modif(p, a) + factotum(p)) } else { bonus_abilita(p, a) }
}
/// Bonus a un tiro salvezza (SRD p. 90).
pub fn bonus_salvezza(p: &Oggetto, c: &str) -> Option<i32> {
    indice_car(c)?;
    let stirpe = p.get("stirpe").and_then(|s| intero(&s["ts"])).unwrap_or(0);
    Some(modif(p, c) + stirpe + if contiene(p, "ts", c) { competenza(p) } else { 0 })
}
/// Classe o razza come si scrivono nelle condizioni: sempre al maschile.
pub fn chiave(p: &Oggetto, che: &str) -> String {
    if let Some(c) = p.get("chiavi").and_then(|c| c.get(che)).and_then(Value::as_str).filter(|c| !c.is_empty()) {
        return c.into();
    }
    match t(p, che).to_lowercase().as_str() {
        "paladina" => "paladino".into(),
        "chierica" => "chierico".into(),
        "nana" => "nano".into(),
        "umana" => "umano".into(),
        c => c.into(),
    }
}
/// Scheda pronta a giocare: `pieno` ricorda slot e risorse da ridare coi riposi.
pub fn recluta(mut p: Oggetto) -> Oggetto {
    let o = |k: &str| p.get(k).filter(|v| v.is_object()).cloned().unwrap_or_else(|| json!({}));
    let v = json!({"slot": o("slot"), "ris": o("ris")});
    p.insert("pieno".into(), v);
    crate::creazione::consacra(&mut p);
    p
}

/* ---------- livello 2 ---------- */
/// id, nome e testo delle scelte di una classe.
pub fn scelte(classe: &str) -> &'static [[&'static str; 3]] {
    match classe {
        "paladino" => &[
            ["difesa", "Stile Difesa", "Finché porti l’armatura hai +1 alla Classe Armatura."],
            ["duello", "Stile Duello", "Con un’arma da mischia in una sola mano fai 2 danni in più."],
        ],
        "mago" => &[
            ["invocazione", "Tradizione dell’Invocazione", "Plasmare incantesimi: quando lanci un’invocazione ad area, due compagni presi in mezzo non subiscono niente."],
            ["divinazione", "Tradizione della Divinazione", "Portento: tiri due d20 e li tieni da parte. Quando una prova tua o di un compagno sta per fallire, uno dei due prende il posto del dado, se basta a riuscire."],
        ],
        _ => &[],
    }
}
pub fn novita(classe: &str) -> &'static [&'static str] {
    match classe {
        "paladino" => &[
            "Punizione divina: quando colpisci in mischia puoi spendere uno slot per 2d8 danni radiosi in più, 3d8 contro i non morti.",
            "Due slot di primo livello.",
            "Imposizione delle mani: 10 punti al giorno.",
        ],
        "mago" | "chierico" => &["Un terzo slot di primo livello."],
        "ladro" => &["Azione scaltra: ti disimpegni, ti nascondi o scatti con un’azione bonus."],
        "warlock" => &["Un secondo slot del patto: tornano tutti e due con ogni riposo, anche breve."],
        "barbaro" => &[
            "Attacco irruento: prima di attaccare puoi rinunciare a difenderti. In quel turno colpisci in mischia con vantaggio, e chi ti attacca ha vantaggio fino al tuo prossimo turno.",
            "Percezione del pericolo: vantaggio ai tiri salvezza su Destrezza.",
        ],
        "ranger" => &["Incantesimi: due slot di primo livello, che tornano con un riposo lungo. La loro forza viene dalla Saggezza."],
        "stregone" => &["Un terzo slot di primo livello.", "Fonte di magia: hai 2 punti stregoneria. Con l’azione bonus li trasformi in uno slot, o trasformi uno slot in punti. Tornano con un riposo lungo."],
        "guerriero" => &["Azione impetuosa: una volta per riposo, un’azione in più nello stesso turno."],
        "bardo" => &[
            "Un terzo slot di primo livello.",
            "Factotum: nelle prove in cui non sei competente aggiungi metà della competenza. Vale anche per l’iniziativa.",
            "Canto di riposo: durante un riposo breve chi spende dadi vita recupera 1d6 punti ferita in più.",
        ],
        "monaco" => &[
            "Ki: hai 2 punti, che tornano con ogni riposo.",
            "Raffica di colpi: dopo aver attaccato spendi un ki e dai due pugni con l’azione bonus.",
            "Difesa paziente: spendi un ki e ti metti in guardia con l’azione bonus. Chi ti attacca ha svantaggio.",
            "Passo del vento: spendi un ki e scatti, o ti disimpegni, con l’azione bonus. In quel turno salti il doppio.",
            "Movimento senza armatura: 3 metri in più.",
        ],
        "druido" => &[
            "Un terzo slot di primo livello.",
            "Forma selvatica: con l’azione diventi un lupo, un gatto o un topo gigante, due volte per riposo. La bestia ha i suoi punti ferita: quando finiscono riprendi la tua forma. Da bestia non lanci incantesimi, ma quelli su cui ti concentri continuano.",
        ],
        _ => &[],
    }
}
/// Punti ferita di un livello: media del dado vita + Costituzione, più 1 per chi ha la robustezza nanica o la Resilienza draconica.
pub fn crescita(p: &Oggetto) -> i32 {
    (n(p, "dv") / 2 + 1 + modif(p, "cos")).max(1) + regole::stirpe::robusto(p) + (t(p, "sottoclasse") == "draconica") as i32
}
/// Porta una scheda al livello 2. Senza scelta vale la prima della classe. Restituisce la scelta fatta.
pub fn sali(p: &mut Oggetto, scelta: Option<&str>) -> Option<&'static str> {
    let c = chiave(p, "classe");
    let s = scelte(&c).iter().find(|x| scelta.is_none_or(|s| s == x[0]));
    let piu = crescita(p);
    for (k, v) in [("liv", 2), ("pfMax", n(p, "pfMax") + piu), ("pf", n(p, "pf") + piu)] {
        p.insert(k.into(), v.into());
    }
    let mut tratti = p.get("tratti").and_then(Value::as_array).cloned().unwrap_or_default();
    tratti.extend(novita(&c).iter().map(|t| json!(t)));
    match c.as_str() {
        "paladino" => {
            p.insert("slot".into(), json!({"1": 2}));
            p["pieno"]["slot"] = json!({"1": 2});
            p.insert("punizione".into(), json!(true));
            let (a, b) = (dentro(p, "ris", "mani").unwrap_or(0) + 5, pieno(p, "ris", "mani").unwrap_or(0) + 5);
            metti(p, "ris", "mani", a);
            metti_pieno(p, "ris", "mani", b);
            p.insert("stileCombattimento".into(), json!(s.map(|s| s[0])));
            if s.is_some_and(|s| s[0] == "difesa") {
                p.insert("ca".into(), (n(p, "ca") + 1).into());
            } else if let Some(armi) = p.get_mut("armi").and_then(Value::as_array_mut) {
                for a in armi.iter_mut().filter(|a| **a == "spada_lunga") {
                    *a = json!("spada_lunga_duello");
                }
            }
        }
        "mago" | "chierico" => {
            let (a, b) = (dentro(p, "slot", "1").unwrap_or(0) + 1, pieno(p, "slot", "1").unwrap_or(0) + 1);
            metti(p, "slot", "1", a);
            metti_pieno(p, "slot", "1", b);
            if c == "mago" {
                p.insert("tradizione".into(), json!(s.map(|s| s[0])));
            }
        }
        "ladro" => {
            p.insert("azioneScaltra".into(), json!(true));
        }
        "warlock" => {
            // chi non ha scelto prende le prime suppliche e il primo incantesimo dell'elenco
            let ora = p.get("ris").cloned().unwrap_or_default();
            let _ = regole::classi::cresce(p, 2, &Value::Null, true);
            for k in ["patto", "conto", "pozzo"] {
                if let (Some(max), prima) = (dentro(p, "ris", k), pieno(p, "ris", k).unwrap_or(0)) {
                    metti(p, "ris", k, ora.get(k).and_then(intero).unwrap_or(0) + max - prima);
                    metti_pieno(p, "ris", k, max);
                }
            }
            tratti = p.get("tratti").and_then(Value::as_array).cloned().unwrap_or_default();
            tratti.extend(novita(&c).iter().map(|t| json!(t)));
        }
        "ranger" | "stregone" => {
            let _ = regole::classi::cresce(p, 2, &Value::Null, true); // chi ha già scelto non prende altro
            if c == "ranger" {
                metti(p, "slot", "1", 2);
                metti_pieno(p, "slot", "1", 2);
            } else {
                let (a, b) = (dentro(p, "slot", "1").unwrap_or(0) + 1, pieno(p, "slot", "1").unwrap_or(0) + 1);
                metti(p, "slot", "1", a);
                metti_pieno(p, "slot", "1", b);
                metti(p, "ris", "stregoneria", 2);
                metti_pieno(p, "ris", "stregoneria", 2);
            }
            tratti = p.get("tratti").and_then(Value::as_array).cloned().unwrap_or_default();
            tratti.extend(novita(&c).iter().map(|t| json!(t)));
        }
        "monaco" => {
            metti(p, "ris", "ki", 2);
            metti_pieno(p, "ris", "ki", 2);
            p.insert("vel".into(), (n(p, "vel") + 2).into());
        }
        "bardo" | "druido" => {
            let _ = regole::classi::cresce(p, 2, &Value::Null, true); // chi ha già scelto non prende altro
            let (a, b) = (dentro(p, "slot", "1").unwrap_or(0) + 1, pieno(p, "slot", "1").unwrap_or(0) + 1);
            metti(p, "slot", "1", a);
            metti_pieno(p, "slot", "1", b);
            if c == "druido" {
                metti(p, "ris", "forma", 2);
                metti_pieno(p, "ris", "forma", 2);
            }
            if t(p, "sottoclasse") == "terra" {
                metti(p, "ris", "naturale", 1);
                metti_pieno(p, "ris", "naturale", 1);
            }
            tratti = p.get("tratti").and_then(Value::as_array).cloned().unwrap_or_default();
            tratti.extend(novita(&c).iter().map(|t| json!(t)));
        }
        "guerriero" => {
            metti(p, "ris", "impeto", 1);
            metti_pieno(p, "ris", "impeto", 1);
        }
        _ => {}
    }
    if let Some(s) = s {
        tratti.push(json!(format!("{}: {}", s[1], s[2])));
    }
    p.insert("tratti".into(), tratti.into());
    s.map(|s| s[0])
}
/// Riposo di una scheda. `dado` tira un dado di n facce; restituisce i punti ferita ripresi.
pub fn riposa(p: &mut Oggetto, lungo: bool, dado: &mut dyn FnMut(i32) -> i32) -> i32 {
    let prima = n(p, "pf");
    let mut usati = n(p, "dvUsati");
    let (max, liv) = (pf_massimi(p), n(p, "liv"));
    if lungo {
        p.insert("pf".into(), max.into());
        for k in ["slot", "ris"] {
            let v = p["pieno"][k].clone();
            p.insert(k.into(), v);
        }
        usati = (usati - (liv / 2).max(1)).max(0);
        if t(p, "tradizione") == "divinazione" {
            let v = json!([dado(20), dado(20)]);
            p.insert("portento".into(), v);
        }
    } else {
        let mut pf = prima;
        while pf < max && usati < liv {
            usati += 1;
            pf = max.min(pf + (dado(n(p, "dv")) + modif(p, "cos")).max(0));
        }
        p.insert("pf".into(), pf.into());
        for k in ["vento", "furia", "impeto", "patto", "conto", "soffio", "ki", "forma", "adrenalina", "sotto", "incanalare"] {
            if let Some(v) = pieno(p, "ris", k).filter(|v| *v != 0) {
                metti(p, "ris", k, v);
            }
        }
        for k in ["recupero", "naturale"].into_iter().filter(|k| vero(p.get("ris").and_then(|r| r.get(*k)))).collect::<Vec<_>>() {
            // slot per un totale di livelli pari a metà del suo, per eccesso: prima i più alti (SRD pp. 21 e 31)
            let mut restano = (liv + 1) / 2;
            for s in (1..=restano).rev() {
                let c = s.to_string();
                while let (Some(a), Some(b)) = (dentro(p, "slot", &c), pieno(p, "slot", &c)) {
                    if a >= b || restano < s {
                        break;
                    }
                    metti(p, "ris", k, 0);
                    metti(p, "slot", &c, a + 1);
                    restano -= s;
                }
            }
        }
    }
    p.insert("dvUsati".into(), usati.into());
    n(p, "pf") - prima
}
