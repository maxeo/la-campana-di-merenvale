//! Ciò che la pagina mostra: scena, confronto, battaglia, visione, livello, fine.
use crate::lotta::da_solo;
use crate::partita::{nome_oggetto, Partita};
use crate::schede as sk;
use crate::testi::{Blocco, Costo, Speciale, Storia};
use regole::catalogo::mappe;
use regole::schede::personaggio;
use serde_json::{json, Value};

fn costo(storia: &Storia, c: &Costo) -> String {
    match c.cosa.as_str() {
        "monete" if c.n == 1 => "1 moneta".into(),
        "monete" => format!("{} monete", c.n),
        "mani" => {
            let di = c.di.as_deref().and_then(personaggio).map(|p| format!(" di {}", p["nome"].as_str().unwrap_or("")));
            format!("{} punti di Imposizione delle mani{}", c.n, di.unwrap_or_default())
        }
        "pozzo" => "la Voce nel pozzo".into(),
        "pozione" if c.n == 1 => "1 pozione".into(),
        "pozione" => format!("{} pozioni", c.n),
        id => nome_oggetto(storia, id).into(),
    }
}
impl Partita {
    /// Le due righe che servono a ogni passo di una battaglia, senza rifare tutta la vista.
    pub fn vista_battaglia(&self) -> Value {
        let Some(b) = &self.battaglia else { return Value::Null };
        json!({"id": b.id, "esito": b.esito, "turno": b.attivo().map(|i| &b.unita[i].id), "automatico": da_solo(b)})
    }
    /// Mentre si legge una risposta, il testo del nodo da cui viene: serve al palco per sapere chi c'era. Altrimenti null.
    pub fn scena(&self, storia: &Storia) -> Result<Value, String> {
        let st = &self.st;
        if st.risposta.is_none() || self.battaglia.is_some() {
            return Ok(Value::Null);
        }
        Ok(if st.finita && st.morte { json!([]) } else { st.componi(storia, &st.nodo(storia)?.blocchi).into() })
    }
    pub fn vista(&self, storia: &Storia) -> Result<Value, String> {
        let st = &self.st;
        if st.nodo.is_none() {
            return Ok(json!({"tipo": "battaglia", "nodo": null, "titolo": "Palestra", "gruppo": st.gruppo_in_vista(), "battaglia": self.vista_battaglia()}));
        }
        let nodo = st.nodo(storia)?;
        let mut capitolo = Value::Null;
        let mut luogo = st.luogo(storia);
        let titolo = nodo.titolo.as_deref().filter(|t| !t.is_empty()).or_else(|| storia.luoghi.get(luogo?).map(String::as_str)).unwrap_or("");
        let oggetti: Vec<Value> = st
            .oggetti
            .iter()
            .map(|id| {
                let mut o = storia.oggetti.get(id).cloned().unwrap_or_default();
                o.entry("id").or_insert_with(|| json!(id));
                st.chi_lo_porta(id, &mut o);
                o.into()
            })
            .collect();
        let diario: Vec<Value> = st.diario.iter().map(|id| json!({"id": id, "testo": crate::allineamento::nel_diario(id).or_else(|| crate::fede::nel_diario(id)).unwrap_or_else(|| st.interpola(storia, storia.diario.get(id).map_or("", String::as_str)))})).collect();
        if let Some(c) = &nodo.capitolo {
            capitolo = c.clone();
        }
        let disputa = st.confronto.as_ref().and_then(|c| Some((c, storia.confronti.get(&c.id)?)));
        let mut v = json!({
            "tipo": "scena", "nodo": st.nodo, "titolo": titolo, "blocchi": [], "opzioni": [], "continua": false, "gruppo": st.gruppo_in_vista(),
            "oggetti": oggetti, "monete": st.monete, "pozioni": st.pozioni, "diario": diario,
        });
        if let Some(f) = st.vista_fede() {
            v["fede"] = f;
        }
        if st.viaggio.giorno > 0 {
            (v["razioni"], v["cronaca"]) = (json!(st.razioni()), json!(st.viaggio.cronaca));
        }
        if !capitolo.is_null() && st.dopo.is_none() {
            v["capitolo"] = capitolo;
        }
        if let Some(m) = st.vista_magie().filter(|_| !st.finita && self.battaglia.is_none()) {
            v["magie"] = m;
        }
        if st.finita {
            v["tipo"] = json!("fine");
            v["morte"] = json!(st.morte);
            v["luogo"] = json!(luogo);
            if !st.morte {
                v["blocchi"] = st.componi(storia, &nodo.blocchi).into();
            }
            v["epilogo"] = self.epilogo(storia).into();
            return Ok(v);
        }
        if let Some(b) = &self.battaglia {
            let d = b.id.as_deref().and_then(|id| mappe().get(id)).unwrap_or(&Value::Null);
            (v["tipo"], v["titolo"], v["luogo"]) = (json!("battaglia"), d["titolo"].clone(), d["sfondo"].clone());
            v["battaglia"] = self.vista_battaglia();
            return Ok(v);
        }
        if let Some(l) = disputa.and_then(|(_, d)| d.luogo.as_deref()).filter(|l| !l.is_empty()) {
            luogo = Some(l);
        }
        v["luogo"] = json!(luogo);
        if let Some((sfondo, strada)) = self.per_strada(storia) {
            // non si è più dove si è aperta la carta
            (v["titolo"], v["strada"]) = (json!(strada), json!(true));
            v["luogo"] = json!(sfondo.or(luogo));
        }
        if st.dopo.is_some() {
            v["blocchi"] = st.risposta.clone().unwrap_or(Value::Null);
            v["continua"] = json!(true);
            return Ok(v);
        }
        if let Some((c, d)) = disputa {
            let visibili: Vec<_> = d.dichiarazioni.iter().filter(|x| c.sbloccate.contains(&x.id)).collect();
            let ora = d.dichiarazioni.get(c.i).ok_or("Errore interno: dichiarazione sconosciuta")?;
            let b = st.componi(storia, [&Blocco { se: None, ..ora.battuta.clone() }]).pop().unwrap_or(Value::Null);
            v["tipo"] = json!("confronto");
            v["blocchi"] = st.risposta.clone().unwrap_or_else(|| json!([]));
            v["confronto"] = json!({
                "i": visibili.iter().position(|x| x.id == ora.id).map_or(-1, |i| i as i64), "tot": visibili.len(), "chi": b["chi"], "umore": b["umore"], "img": b["img"], "testo": b["testo"],
                "pazienza": c.pazienza, "pazienzaMax": d.pazienza, "incalza": ora.incalza.is_some(), "prove": v["oggetti"],
            });
            return Ok(v);
        }
        if st.viaggio.aperta() {
            (v["tipo"], v["viaggio"]) = (json!("viaggio"), self.vista_viaggio(storia)?);
            return Ok(v);
        }
        v["blocchi"] = st.risposta.clone().unwrap_or_else(|| st.componi(storia, &nodo.blocchi).into());
        if let Some(e) = &nodo.epilogo {
            // finisce un capitolo, non la partita
            (v["tipo"], v["continua"], v["finito"]) = (json!("fine"), json!(true), json!(e.n));
            v["epilogo"] = self.epilogo(storia).into();
            return Ok(v);
        }
        match st.speciale(storia, nodo) {
            Some(Speciale::Visione { evento, .. }) => {
                (v["tipo"], v["continua"]) = (json!("visione"), json!(true));
                v["visione"] = json!({"evento": evento, "riserva": storia.visioni.get(evento).map(|x| &x.riserva)});
            }
            Some(Speciale::Livello { liv: 3, .. }) => {
                let io = st.io_intero();
                let gruppi = regole::crescita::gruppi(&io);
                (v["tipo"], v["continua"]) = (json!("livello"), json!(gruppi.is_empty()));
                v["livello"] = json!({"chi": st.protagonista, "liv": 3, "novita": crate::terzo::novita(&io), "scelte": [], "gruppi": gruppi});
            }
            Some(Speciale::Livello { liv, .. }) => {
                let c = sk::chiave(st.io(), "classe");
                let scelte: Vec<Value> = sk::scelte(&c).iter().map(|[id, nome, testo]| json!({"id": id, "nome": nome, "testo": testo})).collect();
                let mut novita = vec![format!("{} punti ferita in più.", sk::crescita(st.io()))];
                novita.extend(sk::novita(&c).iter().map(|t| t.to_string()));
                (v["tipo"], v["continua"]) = (json!("livello"), json!(scelte.is_empty()));
                v["livello"] = json!({"chi": st.protagonista, "liv": liv, "novita": novita, "scelte": scelte});
                if regole::classi::a_scelte(st.io()) {
                    v["continua"] = json!(false);
                    for (k, x) in regole::classi::da_scegliere(st.io(), 2).as_object().into_iter().flatten() {
                        v["livello"][k] = x.clone();
                    }
                }
            }
            Some(_) => v["continua"] = json!(true),
            None => {
                let mut l = vec![];
                for (i, o) in st.offerte(storia, nodo) {
                    let prova = o.prova.as_ref().map(|p| st.dati_prova(p)).transpose()?;
                    let mut x = json!({"i": i, "testo": st.interpola(storia, &o.testo), "prova": prova, "costo": o.costo.as_ref().map(|c| costo(storia, c)), "chiusa": st.mancanza(storia, &o.costo)});
                    if let Some(a) = st.avviso(o) {
                        x["colpa"] = a;
                    }
                    l.push(x);
                }
                v["opzioni"] = l.into();
                v["continua"] = json!(st.passaggio(storia, nodo).is_some());
            }
        }
        Ok(v)
    }
    /// Le tessere dell'epilogo, dalla più importante. Se il protagonista è morto resta solo la sua.
    pub fn epilogo(&self, storia: &Storia) -> Vec<Value> {
        let st = &self.st;
        // dove finisce un capitolo contano solo le sue tessere
        let sue = st.nodo(storia).ok().and_then(|n| n.epilogo.as_ref()).filter(|_| !st.morte);
        let mut l: Vec<_> = storia.tessere.iter().filter(|t| (t.id == "morte") == st.morte && sue.is_none_or(|e| e.tessere.contains(&t.id))).collect();
        l.sort_by_key(|t| -t.peso);
        l.into_iter()
            .filter_map(|t| {
                // «salta» nella bibbia: per chi gioca questa tessera non c'è
                let testo = t.varianti.iter().find(|r| st.vero(storia, &r.se)).map(|r| &r.testo).filter(|x| !x.is_empty())?;
                Some(json!({"id": t.id, "titolo": st.interpola(storia, &t.titolo), "testo": st.interpola(storia, testo)}))
            })
            .collect()
    }
}
