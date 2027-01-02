//! Il launcher per computer di «La campana di Merenvale»: una finestra senza barra del titolo con la pagina di pagina/ e, dietro, `Direttore`.
//! Il gioco è un altro programma (avventura-rust/app), che qui si scarica, si installa e si apre. Com'è fatto: progetto/lavori/launcher-computer.md.
//! Variabili di prova: MERENVALE_APP_DATI sposta tutti i dati, MERENVALE_APP_GITHUB è un GitHub finto su questo computer (solo http://127.0.0.1:…).
//! Passano anche al gioco, che le usa allo stesso modo.
// moduli del gioco, usati da qui senza copiarli: chi li cambia cambia tutti e due
#[allow(dead_code)]
#[path = "../../app/src/attivita.rs"]
mod attivita;
#[path = "../../app/src/computer.rs"]
mod computer;
#[allow(dead_code)]
#[path = "../../app/src/contenuti.rs"]
mod contenuti;
#[allow(dead_code)]
#[path = "../../app/src/novita.rs"]
mod novita;
#[allow(dead_code)]
#[path = "../../app/src/pacchetto.rs"]
mod pacchetto;

mod deposito;
mod direttore;
mod pacco;
mod partite;
#[cfg(test)]
mod prove;

use attivita::Esito;
use direttore::{Direttore, Posti, Rete};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::webview::{Color, NewWindowResponse};
use tauri::{App, AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

const FINESTRA: &str = "launcher";

/// Ciò che la pagina chiede (`azione`); la risposta è sempre a che punto è tutto.
#[tauri::command]
async fn launcher(app: AppHandle, azione: String, quale: Option<String>, chiudi: Option<bool>, resto: Option<bool>) -> Result<Value, String> {
    let fai = move || {
        let d = app.state::<Arc<Direttore>>().inner().clone();
        match azione.as_str() {
            "cerca" => d.cerca(),
            "aggiorna" => d.aggiorna(),
            "scarica" => d.scarica(),
            "annulla" => d.annulla(),
            "verifica" => d.verifica(),
            "gioca" => {
                let (a, chiudi) = (app.clone(), chiudi.unwrap_or(false));
                d.gioca(quale.as_deref() == Some("guida"), resto.unwrap_or(true), move || if chiudi { a.exit(0) });
            }
            "apri" => {
                if let Some(u) = quale.and_then(|q| d.pagina(&q)) {
                    // nelle prove non si apre il browser di nessuno
                    if !d.per_prova() && app.opener().open_url(&u, None::<&str>).is_err() {
                        d.segna(format!("Non riesco ad aprire il browser. L’indirizzo è {u}"), Esito::Male);
                    }
                }
            }
            _ => {}
        }
        d.stato()
    };
    tauri::async_runtime::spawn_blocking(fai).await.map_err(|e| e.to_string())
}
/// I pulsanti della finestra, che non ha quelli del sistema.
#[tauri::command]
fn finestra(finestra: WebviewWindow, azione: String) -> Result<(), String> {
    match azione.as_str() {
        "riduci" => finestra.minimize(),
        "chiudi" => finestra.close(),
        // la pagina si mostra quando è disegnata, così non si vede un riquadro vuoto
        "mostra" => finestra.show().and_then(|()| finestra.set_focus()),
        _ => Ok(()),
    }
    .map_err(|e| e.to_string())
}

fn dati_di_prova() -> Option<PathBuf> {
    std::env::var_os("MERENVALE_APP_DATI").map(PathBuf::from)
}
fn finto() -> Option<String> {
    std::env::var("MERENVALE_APP_GITHUB").ok().filter(|u| u.starts_with("http://127.0.0.1:"))
}

pub fn avvia() {
    let mut contesto = tauri::generate_context!();
    let gioco = contesto.config().identifier.clone();
    // deposito e chiave sono quelli del gioco, scritti una volta sola nella sua configurazione; qui si possono cambiare per le prove
    let suoi: Value = serde_json::from_str(include_str!("../../app/tauri.conf.json")).expect("configurazione del gioco valida");
    for (nome, v) in suoi["plugins"].as_object().expect("ci sono") {
        contesto.config_mut().plugins.0.entry(nome.clone()).or_insert_with(|| v.clone());
    }
    if finto().is_some() {
        contesto.config_mut().plugins.0.get_mut("updater").expect("c'è")["dangerousInsecureTransportProtocol"] = true.into();
    }
    // «uno per volta» va col nome del programma: con quello del gioco, il gioco crederebbe di essere già aperto
    contesto.config_mut().identifier = format!("{gioco}.launcher");
    let stato = tauri_plugin_window_state::StateFlags::SIZE | tauri_plugin_window_state::StateFlags::POSITION | tauri_plugin_window_state::StateFlags::MAXIMIZED;
    let locale = cartelle(&gioco).map(|c| c.0.join("launcher").join("finestra.json").to_string_lossy().into_owned());
    let mut finestre = tauri_plugin_window_state::Builder::new().with_state_flags(stato);
    if let Some(f) = locale {
        finestre = finestre.with_filename(f);
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(f) = app.get_webview_window(FINESTRA) {
                let _ = f.show();
                let _ = f.unminimize();
                let _ = f.set_focus();
            }
        }))
        .plugin(finestre.build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_opener::Builder::new().open_js_links_on_click(false).build())
        .invoke_handler(tauri::generate_handler![launcher, finestra])
        .setup(move |app| Ok(prepara(app, &gioco)?))
        .run(contesto)
        .expect("il launcher non si avvia");
}
/// Le cartelle del gioco: quella pesante e quella delle partite. Sono le stesse da sempre.
fn cartelle(gioco: &str) -> Option<(PathBuf, PathBuf)> {
    match dati_di_prova() {
        Some(d) => Some((d.clone(), d)),
        None => Some((dirs::data_local_dir()?.join(gioco), dirs::data_dir()?.join(gioco))),
    }
}

fn prepara(app: &mut App, gioco: &str) -> tauri::Result<()> {
    let (pesanti, dati) = cartelle(gioco).ok_or(tauri::Error::UnknownPath)?;
    std::fs::create_dir_all(pesanti.join("launcher"))?;
    let config = &app.config().plugins.0;
    let testo = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let rete = Rete { deposito: testo(&config["merenvale"]["repository"]), chiave: testo(&config["updater"]["pubkey"]), finto: finto() };
    let posti = Posti { pesanti: pesanti.clone(), salvataggi: dati.join("salvataggi"), di_casa: direttore::di_casa(&app.path().resource_dir()?) };
    let d = Arc::new(Direttore::nuovo(app.package_info().version.clone(), posti, rete, Box::new(computer::Computer(app.handle().clone()))));
    app.manage(d.clone());
    d.prepara();

    WebviewWindowBuilder::new(app, FINESTRA, WebviewUrl::default())
        .title("La campana di Merenvale")
        .background_color(Color(0x0c, 0x0d, 0x1c, 0xff))
        .data_directory(pesanti.join("launcher").join("finestra"))
        .decorations(false)
        .visible(false)
        .inner_size(1280.0, 720.0)
        .min_inner_size(860.0, 520.0)
        .center()
        // nella finestra c'è solo il launcher: nessun sito, nessuna finestra in più
        .on_navigation(|u| u.host_str() == Some("tauri.localhost") || u.scheme() == "tauri")
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .build()?;
    Ok(())
}
