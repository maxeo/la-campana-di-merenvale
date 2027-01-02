//! L'ultima partita, da dire nella prima schermata. Qui i salvataggi si leggono e basta: sono del gioco (merenvale/src/archivio.rs).
use serde_json::Value;
use std::fs;
use std::path::Path;

/// Un salvataggio pesa molto meno; uno più grande non si apre per una riga di testo.
const MASSIMO: u64 = 20_000_000;

/// «Sera, Davanti alla fontana», o None se non c'è niente da riprendere.
pub fn ultima(salvataggi: &Path) -> Option<String> {
    let mut l: Vec<_> = fs::read_dir(salvataggi.join("partite")).ok()?.flatten().filter(|c| !c.file_name().to_string_lossy().starts_with('.'))
        .flat_map(|c| fs::read_dir(c.path()).into_iter().flatten().flatten())
        .filter(|f| matches!(f.path().extension().and_then(|e| e.to_str()), Some("a" | "b")))
        .filter_map(|f| f.metadata().ok().filter(|m| m.len() < MASSIMO).and_then(|m| Some((m.modified().ok()?, f.path())))).collect();
    l.sort_by_key(|f| std::cmp::Reverse(f.0));
    // se la più recente è rotta o si sta scrivendo, c'è la sua copia
    let s: Value = l.iter().take(4).find_map(|(_, f)| serde_json::from_slice(fs::read(f).ok()?.get(65..)?).ok())?;
    let st = &s["stato"];
    if !matches!(&st["finita"], Value::Null | Value::Bool(false)) {
        return None;
    }
    let testo = |v: &Value| v.as_str().filter(|t| !t.is_empty()).map(String::from);
    let eroe = st["gruppo"].as_array()?.iter().find(|p| p["id"] == st["protagonista"])?;
    let nome = testo(&eroe["nome"])?;
    Some(testo(&s["titolo"]).or_else(|| testo(&s["luogo"])).map_or(nome.clone(), |t| format!("{nome}, {t}")))
}
