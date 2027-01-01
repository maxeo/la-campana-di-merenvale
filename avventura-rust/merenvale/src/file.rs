//! I file della pagina: quali si possono leggere, e di che tipo sono.
use std::path::{Path, PathBuf};

/// Cartelle e file che non si servono mai. La storia intera non si scarica: la pagina ne riceve una scena alla volta.
pub fn vietate(radice: &Path) -> Vec<PathBuf> {
    vec![radice.join("capitolo1.json"), radice.join("storia"), radice.join("voci").join("registro.json"), radice.join("voci-partita").join("registro.json"), radice.join("prove"), radice.join("salvataggi")]
}
pub fn decodifica(p: &str) -> Option<String> {
    let b = p.as_bytes();
    let (mut o, mut i) = (Vec::with_capacity(b.len()), 0);
    while i < b.len() {
        if b[i] == b'%' {
            let c = b.get(i + 1..i + 3).filter(|c| c.iter().all(u8::is_ascii_hexdigit))?;
            o.push(u8::from_str_radix(std::str::from_utf8(c).ok()?, 16).ok()?);
            i += 3;
        } else {
            o.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(o).ok()
}
/// Il file vero, se sta dentro la cartella e non fra i salvataggi.
pub fn trova(radice: &Path, vietate: &[PathBuf], p: &str) -> Option<PathBuf> {
    // su Windows i due punti aprono i flussi nascosti di un file o un altro disco
    if p.contains([':', '\\', '\0']) || p.starts_with('/') {
        return None;
    }
    let pagina = if p.is_empty() || p.ends_with('/') { "index.html" } else { "" }; // di una cartella, la sua pagina
    let f = radice.join(format!("{p}{pagina}")).canonicalize().ok()?;
    // compilatore e prove non servono alla pagina
    let dentro = f.starts_with(radice) && f.extension().is_none_or(|e| !e.eq_ignore_ascii_case("mjs")) && !vietate.iter().any(|v| f.starts_with(v));
    (dentro && f.is_file()).then_some(f)
}
pub fn tipo(f: &Path) -> &'static str {
    match f.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript",
        "css" => "text/css",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "woff2" => "font/woff2",
        "ico" => "image/x-icon",
        "map" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}
