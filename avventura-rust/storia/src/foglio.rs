//! La scheda da leggere: i numeri li dà la battaglia, qui si aggiunge che cosa si indossa e da dove viene la Classe Armatura.
use crate::creazione::CLASSI;
use crate::schede::{self as sk, modif, n, t};
use crate::Partita;
use regole::foglio::voce;
use regole::schede::{intero, vero, Oggetto};
use regole::{Battaglia, Definizione, Opzioni, Rng};
use serde_json::{json, Value};

/// Ciò che si indossa e le voci della Classe Armatura di base; ciò che avanza si dice a parte.
fn difesa(p: &Oggetto, base: i32, armata: bool, forma: Option<&str>) -> (Vec<Value>, Vec<Value>) {
    let classe = sk::chiave(p, "classe");
    let armatura = CLASSI.get(&classe).and_then(|c| c["armatura"].as_str()).filter(|_| !vero(p.get("senzaArmatura"))).unwrap_or("nessuna");
    let cosa = |id: &str, nome: &str, ca: &str| json!({"id": id, "nome": nome, "ca": ca});
    let (maglia, leggera, scudo) = (cosa("cotta_maglia", "Cotta di maglia", "16"), cosa("armatura_leggera", "Armatura leggera", "11 + Destrezza"), cosa("scudo_braccio", "Scudo", "+2"));
    let indossa = match armatura {
        "pesante" => vec![maglia, scudo],
        "due_mani" => vec![maglia],
        "leggera_scudo" => vec![leggera, scudo],
        "leggera" => vec![leggera],
        _ => vec![],
    };
    if let Some(nome) = forma {
        return (indossa, vec![voce(nome, base)]);
    }
    let des = ("Destrezza", modif(p, "des"));
    let mut l = match armatura {
        _ if armata => vec![("Armatura magica", 13), des],
        "pesante" => vec![("Cotta di maglia", 16), ("Scudo", 2)],
        "due_mani" => vec![("Cotta di maglia", 16), ("Stile di difesa", 1)],
        "leggera_scudo" => vec![("Armatura leggera", 11), des, ("Scudo", 2)],
        "leggera" => vec![("Armatura leggera", 11), des],
        _ if t(p, "sottoclasse") == "draconica" => vec![("Pelle di drago", 13), des],
        _ if classe == "barbaro" => vec![("Senza armatura", 10), des, ("Costituzione", modif(p, "cos"))],
        _ if classe == "monaco" => vec![("Senza armatura", 10), des, ("Saggezza", modif(p, "sag"))],
        _ => vec![("Senza armatura", 10), des],
    };
    if t(p, "stileCombattimento") == "difesa" && !armata {
        l.push(("Stile Difesa", 1));
    }
    l.push(("razza", p.get("stirpe").and_then(|x| intero(&x["ca"])).unwrap_or(0) * !armata as i32));
    let avanza = base - l.iter().map(|v| v.1).sum::<i32>();
    l.push(("altro", avanza));
    (indossa, l.into_iter().filter(|v| v.1 != 0).map(|(nome, n)| voce(nome, n)).collect())
}
fn completo(p: &Oggetto, b: &Battaglia, u: usize) -> Value {
    let mut f = b.foglio(u);
    let ca = f["ca"].take();
    let piu = ca["aggiunte"].as_array().cloned().unwrap_or_default();
    let base = b.unita[u].ca - piu.iter().filter_map(|v| intero(&v["n"])).sum::<i32>();
    let forma = b.unita[u].cond.forma.as_ref().and_then(|x| regole::classi::DOTI["forme"][&*x.id]["nome"].as_str());
    let (indossa, mut voci) = difesa(p, base, ca["armata"] == true, forma);
    voci.extend(piu);
    f["ca"] = json!({"tot": ca["tot"], "voci": voci});
    f["indossa"] = json!(indossa);
    f["forma"] = json!(forma);
    f["dadi_vita"] = json!({"facce": n(p, "dv"), "tot": n(p, "liv"), "restano": (n(p, "liv") - n(p, "dvUsati")).max(0)});
    // quelli del patto stanno fra le risorse
    let mut slot = vec![];
    for l in 1..=9 {
        let k = l.to_string();
        let patto = n(p, "patto") == l;
        let ora = b.unita[u].slot(l);
        let max = sk::pieno(p, "slot", &k).or(sk::dentro(p, "slot", &k)).unwrap_or(0) + if patto { sk::pieno(p, "ris", "patto").or(sk::dentro(p, "ris", "patto")).unwrap_or(0) } else { 0 };
        if ora.max(max) > 0 {
            slot.push(json!({"liv": l, "restano": ora, "tot": max.max(ora), "patto": patto}));
        }
    }
    f["slot"] = json!(slot);
    f
}
/// Un prato vuoto: per chi non sta combattendo si chiede alla battaglia che numeri avrebbe adesso.
fn prato(schede: &[Value]) -> Result<Battaglia, String> {
    let def = Definizione::leggi(&json!({"celle": vec![".".repeat(12); 12], "gruppo": [[5, 5]], "esplora": true}))?;
    Battaglia::nuova(&def, schede, Rng { s: 1 }, &Opzioni::default())
}
/// La scheda di chi non è ancora in partita.
pub fn di(p: &Oggetto) -> Option<Value> {
    let b = prato(&[p.clone().into()]).ok()?;
    Some(completo(p, &b, 0))
}
impl Partita {
    /// Le schede di tutto il gruppo, per id: in battaglia coi numeri di adesso.
    pub fn fogli(&self) -> Result<Value, String> {
        let schede: Vec<Value> = self.st.tutti().map(|p| p.clone().into()).collect();
        let mut fuori = prato(&schede)?;
        if self.battaglia.is_none() {
            self.porta_in_battaglia(&mut fuori);
        }
        let mut l = Oggetto::new();
        for p in self.st.tutti() {
            let id = t(p, "id");
            let qui = self.battaglia.as_ref().and_then(|b| Some((b, b.trova(id)?)));
            if let Some((b, u)) = qui.or_else(|| Some((&fuori, fuori.trova(id)?))) {
                l.insert(id.into(), completo(p, b, u));
            }
        }
        Ok(l.into())
    }
}
