//! Il server di gioco de «La campana di Merenvale»: pagina e partite, su questo computer e, se c'è `rete.txt`, su quelli di casa.
//!   merenvale [cartella dell'avventura]
//! MERENVALE_PORTA cambia la porta (8192), MERENVALE_SALVATAGGI la cartella dei salvataggi, MERENVALE_STUDIO la porta dello studio (8190).
//! MERENVALE_VOCI cambia l'attrezzo che fa le voci in partita, «no» lo toglie.
//! MERENVALE_FRETTA è solo per le prove: i salvataggi non aspettano la conferma del disco e non si rileggono.
//! Il protocollo è in PROTOCOLLO.md.
mod adatta;
mod inizi;
mod rete;
mod studio;
mod voci;

use axum::body::Body;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{ConnectInfo, FromRequestParts, Request, State};
use axum::http::{header, HeaderMap, Method, Response, StatusCode};
use axum::response::IntoResponse;
use axum::Router;
use merenvale::archivio::Archivio;
use merenvale::file::{self, decodifica, tipo};
use merenvale::gioco::{richiesta, servi, Gioco};
use serde_json::json;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

const PORTA: u16 = 8192;
const PORTA_STUDIO: u16 = 8190;
const MASSIMO_MESSAGGIO: usize = 1024 * 1024;
/// Ogni quanto si avvisa che una richiesta è ancora in corso.
const ATTESA_MS: u64 = 3000;

struct Server {
    gioco: Gioco,
    radice: PathBuf,
    /// Cartelle che non si servono mai come file.
    vietate: Vec<PathBuf>,
    ammessi: Vec<String>,
    studio: u16,
    inizi: inizi::Inizi,
    adatta: adatta::Adatta,
    voci: Arc<voci::Voci>,
    attesa: Duration,
    rete: Option<rete::Rete>,
}

fn permesso(h: &HeaderMap, ok: impl Fn(&str) -> bool) -> bool {
    let uno = |k| {
        let mut l = h.get_all(k).iter();
        let v = l.next().map(|v| v.to_str().unwrap_or(""));
        if l.next().is_some() { Some("") } else { v }
    };
    // un browser manda sempre Origin quando apre una WebSocket; chi non lo manda non è una pagina
    uno(header::HOST).is_some_and(|h| ok(h) && uno(header::ORIGIN).is_none_or(|o| o.strip_prefix("http://").is_some_and(&ok)))
}
fn risposta(codice: StatusCode, tipo: &str, corpo: impl Into<Body>) -> Response<Body> {
    let mut r = Response::new(corpo.into());
    *r.status_mut() = codice;
    let h = r.headers_mut();
    h.insert(header::CONTENT_TYPE, tipo.parse().expect("tipo valido"));
    h.insert(header::CACHE_CONTROL, "no-cache".parse().expect("valido"));
    h.insert("x-content-type-options", "nosniff".parse().expect("valido"));
    r
}
fn errore(codice: StatusCode, testo: &str) -> Response<Body> {
    risposta(codice, "application/json", json!({"errore": testo}).to_string())
}

async fn rispondi(State(s): State<Arc<Server>>, ConnectInfo(da): ConnectInfo<SocketAddr>, r: Request) -> Response<Body> {
    let percorso = r.uri().path().to_string();
    if !da.ip().is_loopback() {
        if !s.rete.as_ref().is_some_and(|c| c.di_casa(da) && permesso(r.headers(), |host| c.indirizzo(host))) {
            return errore(StatusCode::FORBIDDEN, "Accesso negato.");
        }
    } else if !permesso(r.headers(), |host| s.ammessi.iter().any(|a| a.eq_ignore_ascii_case(host))) {
        return errore(StatusCode::FORBIDDEN, "Accesso negato.");
    }
    if percorso == "/gioco" {
        let (mut parti, _) = r.into_parts();
        return match WebSocketUpgrade::from_request_parts(&mut parti, &()).await {
            Ok(w) => {
                let qui = rete::questo_computer(da, parti.headers.get(header::HOST).and_then(|h| h.to_str().ok()).unwrap_or(""));
                w.max_message_size(MASSIMO_MESSAGGIO).max_frame_size(MASSIMO_MESSAGGIO).on_upgrade(move |w| ascolta(s, w, qui))
            }
            Err(e) => e.into_response(),
        };
    }
    if percorso == "/salute" {
        return risposta(StatusCode::OK, "application/json", json!({"ok": true, "gioco": "merenvale"}).to_string());
    }
    if studio::suo(r.method().as_str(), &percorso) {
        return dallo_studio(&s, r).await;
    }
    if !matches!(*r.method(), Method::GET | Method::HEAD) {
        return errore(StatusCode::METHOD_NOT_ALLOWED, "Qui si legge soltanto.");
    }
    if matches!(&*percorso, "/" | "/avventura") {
        let mut r = risposta(StatusCode::FOUND, "text/plain; charset=utf-8", "");
        r.headers_mut().insert(header::LOCATION, "/avventura/".parse().expect("valido"));
        return r;
    }
    // finché non se ne sono fatte l'elenco è vuoto, non mancante
    if percorso == "/avventura/voci-partita/indice.json" && file::trova(&s.radice, &s.vietate, "voci-partita/indice.json").is_none() {
        return risposta(StatusCode::OK, "application/json", "{}");
    }
    let Some(f) = percorso.strip_prefix("/avventura/").and_then(decodifica).and_then(|p| file::trova(&s.radice, &s.vietate, &p)) else {
        return errore(StatusCode::NOT_FOUND, "Non trovato.");
    };
    // il browser tiene la copia e chiede solo se è cambiata: dalla rete di casa riscaricare tutto a ogni apertura costa secondi
    let segno = tokio::fs::metadata(&f).await.ok().and_then(|m| Some(format!("\"{:x}-{:x}\"", m.len(), m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_nanos())));
    let uguale = segno.is_some() && r.headers().get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok()) == segno.as_deref();
    let mut o = if uguale {
        risposta(StatusCode::NOT_MODIFIED, tipo(&f), "")
    } else {
        match tokio::fs::read(&f).await {
            Ok(b) => risposta(StatusCode::OK, tipo(&f), b),
            Err(_) => return errore(StatusCode::NOT_FOUND, "Non trovato."),
        }
    };
    // dalla rete, disegni e suoni già visti si usano subito e si ricontrollano dopo; su questo computer, dove si lavora, si controllano sempre
    if !da.ip().is_loopback() && ["/avventura/img/", "/avventura/suoni/", "/avventura/voci/", "/avventura/guida/voci/"].iter().any(|c| percorso.starts_with(c)) && !percorso.ends_with(".json") {
        o.headers_mut().insert(header::CACHE_CONTROL, "max-age=600, stale-while-revalidate=2592000".parse().expect("valido"));
    }
    if let Some(v) = segno.and_then(|s| s.parse().ok()) {
        o.headers_mut().insert(header::ETAG, v);
    }
    o
}
/// X-Studio lo deve mettere la pagina: un altro sito non può, e senza lo studio rifiuta i comandi.
async fn dallo_studio(s: &Server, r: Request) -> Response<Body> {
    let (parti, corpo) = r.into_parts();
    let Ok(corpo) = axum::body::to_bytes(corpo, MASSIMO_MESSAGGIO).await else {
        return errore(StatusCode::PAYLOAD_TOO_LARGE, "Richiesta troppo grande.");
    };
    let via = parti.uri.path_and_query().map_or("/", |v| v.as_str());
    let comando = parti.headers.get("x-studio").is_some_and(|v| v == "1");
    let Some(x) = studio::chiedi(s.studio, parti.method.as_str(), via, comando, &corpo, studio::SCADENZA).await else {
        return errore(StatusCode::BAD_GATEWAY, "Lo studio dei disegni è spento.");
    };
    let mut r = risposta(StatusCode::from_u16(x.codice).unwrap_or(StatusCode::BAD_GATEWAY), "application/json", x.corpo);
    for (k, v) in [(header::CONTENT_TYPE, x.tipo), (header::CACHE_CONTROL, x.cache)] {
        if let Ok(v) = v.parse() {
            r.headers_mut().insert(k, v);
        }
    }
    r
}
/// I messaggi di una finestra si servono uno alla volta, nell'ordine in cui arrivano.
/// `qui`: la finestra è sul computer del server, che è un dispositivo solo con qualunque browser e indirizzo.
async fn ascolta(s: Arc<Server>, mut w: WebSocket, qui: bool) {
    while let Some(Ok(m)) = w.recv().await {
        let testo = match m {
            Message::Text(t) => t.to_string(),
            Message::Binary(_) => String::new(),
            Message::Close(_) => return,
            _ => continue,
        };
        let (id, mut d) = match richiesta(&testo) {
            Ok(q) => q,
            Err(e) => {
                let r = json!({"id": null, "errore": e, "codice": 400}).to_string();
                if w.send(Message::Text(r.into())).await.is_err() {
                    return;
                }
                continue;
            }
        };
        d["dispositivo"] = json!(rete::dispositivo(qui, d["dispositivo"].as_str().unwrap_or("")));
        match d["op"].as_str() {
            Some("prepara") => {
                s.inizi.prepara(s.studio, &d["scelte"]);
                if w.send(Message::Text(json!({"id": id, "ok": true}).to_string().into())).await.is_err() {
                    return;
                }
                continue;
            }
            // ciò che dice il modello lo mette il server: dalla pagina non si accetta
            Some("nuova") => d["modello"] = s.inizi.risposta(s.studio, &d["proprio"]).await,
            Some("esamina") => adatta::in_creazione(&s, &d["scelte"]),
            _ => {}
        }
        let (g, di) = (s.clone(), id.clone());
        // solo la storia vera ha le voci
        let aperta = (matches!(d["op"].as_str(), Some("nuova" | "carica")) && d["storia"].as_str().unwrap_or("").is_empty()).then(|| d["partita"].clone());
        let elimina = (d["op"] == "elimina").then(|| d["partita"].as_str().unwrap_or("").to_ascii_lowercase());
        // i conti e il disco non devono fermare le altre finestre
        let mut lavoro = tokio::task::spawn_blocking(move || servi(&g.gioco, di, &d, &|chi| g.adatta.pronte(chi)));
        let (r, riuscita, tutta) = loop {
            tokio::select! {
                r = &mut lavoro => break r.unwrap_or_else(|_| (json!({"id": id, "errore": "Errore interno.", "codice": 500}).to_string(), false, false)),
                _ = tokio::time::sleep(s.attesa) => {
                    // il lavoro va avanti anche se la finestra se n'è andata
                    let _ = w.send(Message::Text(json!({"id": id, "attesa": true}).to_string().into())).await;
                }
            }
        };
        if let Some(partita) = aperta.filter(|_| riuscita) {
            adatta::in_partita(&s, &partita);
        }
        if let Some(partita) = elimina.filter(|p| riuscita && tutta && !s.radice.join("salvataggi").join(p).exists()) {
            // le visioni di quella partita stanno nello studio; se è spento restano là. Con un vecchio salvataggio dello stesso nome non si tocca niente
            let porta = s.studio;
            tokio::spawn(async move { studio::chiedi(porta, "POST", "/api/avventura/elimina", true, json!({"partita": partita}).to_string().as_bytes(), studio::SCADENZA).await });
        }
        if w.send(Message::Text(r.into())).await.is_err() {
            return;
        }
    }
}
#[tokio::main(worker_threads = 2)]
async fn main() {
    if let Err(e) = avvia().await {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
fn numero<T: std::str::FromStr>(nome: &str, solito: T) -> Result<T, String> {
    std::env::var(nome).map_or(Ok(solito), |v| v.parse().map_err(|_| format!("{nome} non è valida: {v}")))
}
async fn avvia() -> Result<(), String> {
    // senza argomenti va bene da qualunque cartella: i percorsi sono quelli del progetto
    let progetto = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("sta dentro il progetto");
    let cartella = std::env::args_os().nth(1).map_or_else(|| progetto.join("../avventura"), PathBuf::from);
    let radice = cartella.canonicalize().map_err(|e| format!("Cartella dell'avventura non trovata ({}): {e}", cartella.display()))?;
    let (porta, studio) = (numero("MERENVALE_PORTA", PORTA)?, numero("MERENVALE_STUDIO", PORTA_STUDIO)?);
    let salvataggi = std::env::var_os("MERENVALE_SALVATAGGI").map_or_else(|| progetto.join("salvataggi"), PathBuf::from);
    // prima la porta: chi non può servire non deve nemmeno toccare la cartella
    // la rete di casa vale solo per il gioco vero: le prove, su altre porte, restano su questo computer
    let rete = std::env::current_exe().ok().filter(|_| porta == PORTA).and_then(|e| std::fs::read_to_string(e.with_file_name("rete.txt")).ok()).and_then(|t| rete::Rete::leggi(&t));
    let l = tokio::net::TcpListener::bind((if rete.is_some() { "0.0.0.0" } else { "127.0.0.1" }, porta)).await.map_err(|e| format!("La porta {porta} non è libera: {e}"))?;
    let mut archivio = Archivio::apri(salvataggi.clone())?;
    if std::env::var_os("MERENVALE_FRETTA").is_some() {
        archivio = archivio.di_fretta();
    }
    let mut vietate = file::vietate(&radice);
    vietate.push(salvataggi.canonicalize().map_err(|e| e.to_string())?);
    let ammessi = [format!("127.0.0.1:{porta}"), format!("localhost:{porta}")].into();
    let attesa = Duration::from_millis(numero("MERENVALE_ATTESA_MS", ATTESA_MS)?.max(1));
    let voci = voci::Voci::nuove(&radice, std::env::var_os("MERENVALE_VOCI").map(PathBuf::from));
    let s = Arc::new(Server { gioco: Gioco::nuovo(radice.clone(), archivio), radice, vietate, ammessi, studio, inizi: Default::default(), adatta: Default::default(), voci, attesa, rete });
    println!("Merenvale è su http://127.0.0.1:{porta}/avventura/");
    axum::serve(l, Router::new().fallback(rispondi).with_state(s).into_make_service_with_connect_info::<SocketAddr>()).await.map_err(|e| e.to_string())
}
