//! Il 3° livello nella storia: punti ferita, slot, risorse e scelte. E gli oggetti magici dei capitoli 2 e 3: chi li porta e che cosa danno.
use crate::partita::{mappa, Fatto, Stato};
use crate::schede::{self as sk, n, t};
use crate::testi::{falso, Storia};
use regole::crescita;
use regole::catalogo::mappe;
use regole::schede::{arma, vero, Oggetto};
use regole::Definizione;
use serde_json::{json, Value};

/// Gli oggetti che qualcuno porta addosso, e l'arma che danno.
const PORTATI: [(&str, &str); 4] = [("pg_spada", "spada_corta_1"), ("pg_arco", "arco_corto_1"), ("pg_martello", "martello_leggero_1"), ("sp_mantello", "")];

/// Porta una scheda dal 2° al 3° livello.
pub fn sali(p: &mut Oggetto, scelte: &Value, da_solo: bool) -> Fatto {
    crescita::scegli(p, scelte, da_solo)?;
    let piu = sk::crescita(p);
    for (k, v) in [("liv", 3), ("pfMax", n(p, "pfMax") + piu), ("pf", n(p, "pf") + piu)] {
        p.insert(k.into(), v.into());
    }
    if n(p, "furtivo") > 0 {
        p.insert("furtivo".into(), 2.into());
    }
    if n(p, "patto") > 0 {
        p.insert("patto".into(), 2.into()); // gli stessi slot, un livello più su
    }
    for (campo, k, max) in crescita::riserve(p) {
        let prima = sk::pieno(p, campo, k).or(sk::dentro(p, campo, k)).unwrap_or(0);
        let ora = sk::dentro(p, campo, k).unwrap_or(0) + (max - prima).max(0);
        sk::metti(p, campo, k, ora);
        sk::metti_pieno(p, campo, k, max.max(prima));
    }
    Ok(())
}
/// Le righe che la pagina mostra: che cosa cambia senza scegliere niente.
pub fn novita(p: &Oggetto) -> Vec<String> {
    let mut dopo = p.clone();
    let mut l = vec![format!("{} punti ferita in più.", sk::crescita(p))];
    if sali(&mut dopo, &Value::Null, true).is_ok() {
        let gia = |x: &Value| p.get("tratti").and_then(Value::as_array).is_some_and(|l| l.contains(x));
        let scelte = crescita::gruppi(p);
        // i tratti delle strade fra cui si sceglie stanno sotto la loro scelta
        let dette: Vec<&Value> = scelte.iter().flat_map(|g| g["voci"].as_array()).flatten().filter_map(|v| v["tratti"].as_array()).flatten().collect();
        let da_dire = |x: &&Value| !gia(x) && !dette.contains(x) && !scelte.iter().flat_map(|g| g["voci"].as_array()).flatten().any(|v| v["nome"].as_str().is_some_and(|n| x.as_str().is_some_and(|x| x.starts_with(n))));
        l.extend(dopo.get("tratti").and_then(Value::as_array).into_iter().flatten().filter(da_dire).filter_map(Value::as_str).map(String::from));
    }
    l
}

/// Sa usare quest'arma? Le armi semplici le sanno usare quasi tutti (SRD pp. 8-60 e 72).
fn sa_usare(p: &Oggetto, a: &str) -> bool {
    match (a, sk::chiave(p, "classe").as_str()) {
        ("", _) => true,
        (_, "mago" | "stregone" | "druido") => false,
        ("spada_corta_1", "chierico" | "warlock") => false,
        _ => true,
    }
}
impl Stato {
    /// Dice alla pagina se l'oggetto si può portare, chi ce l'ha addosso e chi può prenderlo.
    pub(crate) fn chi_lo_porta(&self, id: &str, o: &mut Oggetto) {
        let Some((_, a)) = PORTATI.iter().find(|x| x.0 == id) else { return };
        let chi = self.tutti().find(|p| sk::contiene(p, "portati", id)).map(|p| t(p, "id"));
        let possono: Vec<&str> = self.gruppo.iter().filter(|p| sa_usare(p, a)).map(|p| t(p, "id")).collect();
        o.insert("porta".into(), json!({"chi": chi, "possono": possono}));
    }
    /// L'oggetto torna nella borsa comune.
    pub(crate) fn posa(&mut self, id: &str) {
        let Some((_, a)) = PORTATI.iter().find(|x| x.0 == id) else { return };
        for p in self.tutti_mut().filter(|p| sk::contiene(p, "portati", id)) {
            for (k, v) in [("portati", id), ("armi", *a)] {
                if let Some(l) = p.get_mut(k).and_then(Value::as_array_mut) {
                    l.retain(|x| x != v);
                }
            }
        }
    }
    /// `{oggetto, chi}`: lo dà a uno del gruppo, o lo rimette nella borsa se `chi` manca.
    pub(crate) fn equipaggia(&mut self, storia: &Storia, m: &Value) -> Fatto {
        let id = m["oggetto"].as_str().unwrap_or("").to_string();
        let Some((_, a)) = PORTATI.iter().find(|x| x.0 == id) else { return Err("Questo non si porta addosso.".into()) };
        if !self.possiede(&id) {
            return Err("Non ce l’avete.".into());
        }
        let Some(chi) = m["chi"].as_str().filter(|c| !c.is_empty()).map(String::from) else {
            self.posa(&id);
            return Ok(());
        };
        let Some(p) = self.scheda(&chi) else { return Err("Non è nel gruppo.".into()) };
        if !sa_usare(p, a) {
            return Err(format!("{} non sa usare quest’arma.", t(p, "nome")));
        }
        self.posa(&id);
        let nome = crate::partita::nome_oggetto(storia, &id).to_string();
        let Some(p) = self.scheda_mut(&chi) else { return Ok(()) };
        if let Some(w) = arma(a) {
            let forza = |w: &regole::schede::Arma| w.dado.n * (w.dado.facce + 1) + 2 * (w.dado.piu + 2 * w.magica + sk::modif(p, regole::schede::CAR[w.car]));
            let vecchie: Vec<&regole::schede::Arma> = p.get("armi").and_then(Value::as_array).into_iter().flatten().filter_map(|x| arma(x.as_str()?)).collect();
            // davanti alla prima dello stesso tipo, se è migliore: chi gioca da solo usa la prima
            let dove = vecchie.iter().position(|x| (x.portata > 0) == (w.portata > 0) && forza(w) >= forza(x)).unwrap_or(vecchie.len());
            if let Some(l) = p.entry("armi").or_insert_with(|| json!([])).as_array_mut() {
                l.insert(dove.min(l.len()), json!(a));
            }
        }
        if let Some(l) = p.entry("portati").or_insert_with(|| json!([])).as_array_mut() {
            l.push(json!(id));
        }
        let e = json!({"t": "equipaggiato", "id": id, "chi": chi, "nome": nome});
        self.evento(e);
        Ok(())
    }
    /// La mappa con ciò che c'è adesso, e come ci si è avvicinati: `avvicinamento` dice da quali variabili si capisce.
    pub(crate) fn mappa_di_adesso(&self, storia: &Storia, id: &str) -> Result<Definizione, String> {
        let mut def = self.mappa_con_le_sue_cose(storia, id)?;
        let a = mappe().get(id).map_or(&Value::Null, |v| &v["avvicinamento"]);
        let leggi = |n: &Value| n.as_str().map(|n| self.leggi(storia, n));
        def.primo = leggi(&a["primo"]).and_then(|v| v.as_str().map(Into::into));
        def.rete_subito = leggi(&a["rete"][0]).is_some_and(|v| v == a["rete"][1]);
        Ok(def)
    }
    /// Le cose con `quando` e la rete dipendono da come è andata la storia.
    fn mappa_con_le_sue_cose(&self, storia: &Storia, id: &str) -> Result<Definizione, String> {
        let Some(v) = mappe().get(id).filter(|v| v["campo"].is_object()) else { return mappa(id) };
        let mut v = v.clone();
        let vale = |n: &Value| n.as_str().is_none_or(|n| !falso(&self.leggi(storia, n)));
        if let Some(l) = v["cose"].as_array_mut() {
            l.retain(|c| vale(&c["quando"]));
        }
        v["rete"] = json!(vero(v.get("rete")) && vale(&v["campo"]["rete_quando"]));
        Definizione::leggi(&v)
    }
}
