//! Ciò che resta allo studio in Python (ritratti, visioni, immagini) passa di qui: per la pagina c'è un indirizzo solo.
//! Se lo studio è spento si risponde 502 e la pagina usa le immagini di riserva.
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const MASSIMO: u64 = 64 * 1024 * 1024;
pub const SCADENZA: Duration = Duration::from_secs(20);

pub struct Risposta {
    pub codice: u16,
    pub tipo: String,
    pub cache: String,
    pub corpo: Vec<u8>,
}
/// Ciò che si può chiedere allo studio: nient'altro passa.
pub fn suo(metodo: &str, percorso: &str) -> bool {
    let v = percorso.strip_prefix("/api/avventura/");
    match metodo {
        "GET" => percorso.starts_with("/file/") || percorso == "/api/stato" || matches!(v, Some("visione" | "ritratto" | "ritratti")),
        "POST" => matches!(v, Some("visione" | "ritratto")),
        _ => false,
    }
}
/// `via` è percorso e domanda così come sono arrivati; `comando` se la pagina ha mandato X-Studio.
pub async fn chiedi(porta: u16, metodo: &str, via: &str, comando: bool, corpo: &[u8], scadenza: Duration) -> Option<Risposta> {
    tokio::time::timeout(scadenza, async {
        let mut c = tokio::time::timeout(Duration::from_secs(2), TcpStream::connect(("127.0.0.1", porta))).await.ok()?.ok()?;
        // HTTP/1.0: niente risposte a pezzi, e alla fine lo studio chiude
        let x = if comando { "X-Studio: 1\r\n" } else { "" };
        let testa = format!("{metodo} {via} HTTP/1.0\r\nHost: 127.0.0.1:{porta}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{x}\r\n", corpo.len());
        c.write_all(testa.as_bytes()).await.ok()?;
        c.write_all(corpo).await.ok()?;
        let mut b = vec![];
        c.take(MASSIMO).read_to_end(&mut b).await.ok()?;
        leggi(b)
    })
    .await
    .ok()?
}
fn leggi(b: Vec<u8>) -> Option<Risposta> {
    let fine = b.windows(4).position(|w| w == b"\r\n\r\n")?;
    let testa = std::str::from_utf8(&b[..fine]).ok()?;
    let codice = testa.split(' ').nth(1)?.parse().ok()?;
    let campo = |k: &str| testa.lines().filter_map(|r| r.split_once(':')).find(|(n, _)| n.eq_ignore_ascii_case(k)).map(|(_, v)| v.trim().to_string());
    let corpo = b[fine + 4..].to_vec();
    // tagliata a metà: meglio niente che mezza immagine
    if campo("content-length").is_some_and(|n| n.parse() != Ok(corpo.len())) {
        return None;
    }
    Some(Risposta { codice, tipo: campo("content-type")?, cache: campo("cache-control").unwrap_or_else(|| "no-store".into()), corpo })
}
