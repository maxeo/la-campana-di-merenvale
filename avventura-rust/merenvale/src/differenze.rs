//! Che cosa è cambiato in una battaglia fra prima e dopo una mossa: unità, caselle viste, registro, turno.
use regole::{Battaglia, Unita, UnitaJson};
use serde_json::{json, Map, Value};

pub struct Istantanea {
    unita: Vec<Unita>,
    ora: Vec<u8>,
    visti: Vec<u64>,
    righe: usize,
    scritte: u64,
    campi: Map<String, Value>,
}
/// I campi della battaglia che possono cambiare, senza unità, caselle viste e registro.
fn campi(b: &Battaglia) -> Map<String, Value> {
    let Value::Object(mut m) = json!({
        "round": b.round, "t": b.t, "fase": b.fase.testo(), "esito": b.esito, "pozioni": b.pozioni, "rng": {"s": b.rng.s}, "ordine": b.ordine_id(),
        "segni": b.segni, "cose": b.cose, "arrivi": b.arrivi, "celle": b.celle(), "buio": b.buio, "luci": b.luci, "rete": b.rete, "esplorazione": b.esplorazione,
        "uscita": b.uscita.map(|q| json!({"x": q.x, "y": q.y})),
    }) else {
        unreachable!()
    };
    for k in ["t", "ordine"] {
        if m[k].is_null() {
            m.remove(k);
        }
    }
    if b.incontro {
        m.insert("incontro".into(), json!(true));
    }
    if !b.effetti.is_empty() {
        m.insert("effetti".into(), json!(b.effetti_json()));
    }
    if b.bacche > 0 {
        m.insert("bacche".into(), json!(b.bacche));
    }
    m.extend(b.altro.iter().map(|(k, v)| (k.clone(), v.clone())));
    m
}
impl Istantanea {
    pub fn di(b: &Battaglia) -> Istantanea {
        Istantanea { unita: b.unita.clone(), ora: b.ora.clone(), visti: b.visti.clone(), righe: b.log.len(), scritte: b.righe_scritte, campi: campi(b) }
    }
    /// None se la battaglia non è più quella: allora serve intera.
    pub fn verso(&self, b: &Battaglia) -> Option<Value> {
        let stesse = self.unita.len() <= b.unita.len() && self.unita.iter().zip(&b.unita).all(|(x, y)| x.id == y.id);
        if !stesse || self.ora.len() != b.ora.len() {
            return None;
        }
        let scrivi = |u: &Unita, solo_mobili: bool| serde_json::to_value(UnitaJson { b, u, solo_mobili }).ok();
        let cambiate: Vec<Value> = self.unita.iter().zip(&b.unita).filter(|(x, y)| x != y).filter_map(|(_, y)| scrivi(y, true)).collect();
        let nuove: Vec<Value> = b.unita[self.unita.len()..].iter().filter_map(|u| scrivi(u, false)).collect();
        let chiave = |k: usize| format!("{},{}", b.forma.punto(k).x, b.forma.punto(k).y);
        let ora: Map<String, Value> = (0..b.ora.len()).filter(|k| b.ora[*k] != self.ora[*k]).map(|k| (chiave(k), b.ora[k].into())).collect();
        let gia = |k: usize| self.visti[k / 64] >> (k % 64) & 1 == 1;
        let visti: Vec<String> = (0..b.ora.len()).filter(|k| b.vista(*k) && !gia(*k)).map(chiave).collect();
        let scritte = (b.righe_scritte - self.scritte) as usize;
        let piu = &b.log[b.log.len() - scritte.min(b.log.len())..];
        let adesso = campi(b);
        let tolti: Vec<&String> = self.campi.keys().filter(|k| !adesso.contains_key(*k)).collect();
        let mut d = json!({"unita": cambiate, "ora": ora, "visti": visti, "campi": {}});
        if !nuove.is_empty() {
            d["nuove"] = nuove.into();
        }
        if scritte > 0 || b.log.len() != self.righe {
            d["registro"] = json!({"piu": piu, "lunghezza": b.log.len()});
        }
        if !tolti.is_empty() {
            d["tolti"] = json!(tolti);
        }
        d["campi"] = adesso.into_iter().filter(|(k, v)| self.campi.get(k) != Some(v)).collect::<Map<_, _>>().into();
        Some(d)
    }
}
