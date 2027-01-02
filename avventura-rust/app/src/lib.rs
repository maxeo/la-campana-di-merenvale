//! «La campana di Merenvale» come programma a sé: una finestra con la pagina di avventura/ e, dietro, il motore.
//! Variabili di prova: MERENVALE_APP_DATI sposta salvataggi, contenuti e dati della finestra, MERENVALE_APP_CONTENUTI è un altro elenco dei contenuti,
//! MERENVALE_APP_GITHUB un GitHub finto su questo computer (solo http://127.0.0.1:…), e con quello MERENVALE_APP_CHIAVE_STORIA un'altra chiave per la storia.
mod attivita;
#[cfg(desktop)]
mod chiusura;
#[cfg(desktop)]
mod computer;
mod contenuti;
mod motore;
mod novita;
mod pacchetto;
mod pagina;
#[cfg(desktop)]
mod separato;
#[cfg(target_os = "android")]
mod telefono;

use attivita::{Attivita, Esito};
use contenuti::Contenuti;
use motore::Motore;
use novita::{Installatore, Novita};
use pacchetto::Pacchetto;
use pagina::Pagina;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;
use tauri::ipc::Response;
use tauri::webview::{Color, NewWindowResponse};
use tauri::{App, AppHandle, Manager, State, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

/// Il protocollo della pagina. Su Windows e Android il sistema lo scrive http://merenvale.localhost
const PROTOCOLLO: &str = "merenvale";
const FINESTRA: &str = "gioco";

/// Un messaggio della pagina al motore, e la sua risposta: lo stesso JSON della WebSocket.
#[tauri::command]
async fn gioco(motore: State<'_, Arc<Motore>>, richiesta: String) -> Result<Response, String> {
    let m = motore.inner().clone();
    let r = tauri::async_runtime::spawn_blocking(move || m.rispondi(&richiesta)).await.map_err(|e| e.to_string())?;
    Ok(Response::new(r))
}
#[tauri::command]
fn schermo_intero(finestra: WebviewWindow) -> Result<(), String> {
    #[cfg(desktop)]
    finestra.is_fullscreen().and_then(|si| finestra.set_fullscreen(!si)).map_err(|e| e.to_string())?;
    #[cfg(mobile)]
    let _ = finestra;
    Ok(())
}

/// La pagina ha finito di salvare, e la finestra che si voleva chiudere si chiude.
#[tauri::command]
fn chiudi(finestra: WebviewWindow, salvata: bool) {
    #[cfg(desktop)]
    chiusura::rispondi(&finestra, salvata);
    #[cfg(mobile)]
    let _ = (finestra, salvata);
}

/// Il launcher: fa ciò che gli si chiede (`azione`) e risponde sempre a che punto è tutto.
#[tauri::command]
async fn launcher(app: AppHandle, azione: String, quale: Option<String>) -> Result<Value, String> {
    #[cfg(desktop)]
    separato::vivo(&app);
    let fai = move || {
        let (contenuti, novita, attivita) = (app.state::<Arc<Contenuti>>(), app.state::<Arc<Novita>>(), app.state::<Arc<Attivita>>());
        match azione.as_str() {
            "scarica" => contenuti.scarica(),
            "annulla" => contenuti.annulla(),
            "verifica" => contenuti.verifica(),
            "controlla" => {
                app.state::<Arc<Pacchetto>>().controlla();
                novita.controlla();
            }
            "aggiorna_scarica" => novita.scarica(),
            "aggiorna_annulla" => novita.annulla(),
            "aggiorna_installa" => novita.installa(),
            "apri" => {
                if let Some(u) = quale.and_then(|q| novita.pagina(&q)) {
                    // nelle prove non si apre il browser di nessuno
                    let aperta = novita.per_prova() || app.opener().open_url(&u, None::<&str>).is_ok();
                    if aperta { attivita.segna(format!("Aperta nel browser: {u}"), Esito::Bene) } else { attivita.segna(format!("Non riesco ad aprire il browser. L’indirizzo è {u}"), Esito::Male) };
                }
            }
            _ => {}
        }
        json!({"contenuti": contenuti.stato(), "gioco": novita.stato(), "storia": app.state::<Arc<Pacchetto>>().stato(), "attivita": attivita.righe()})
    };
    tauri::async_runtime::spawn_blocking(fai).await.map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn avvia() {
    let b = tauri::Builder::default();
    #[cfg(desktop)]
    let b = computer(b);
    #[cfg(target_os = "android")]
    let b = b.plugin(telefono::aggancio());
    let mut contesto = tauri::generate_context!();
    if finto().is_some() {
        contesto.config_mut().plugins.0.get_mut("updater").expect("c'è")["dangerousInsecureTransportProtocol"] = true.into();
    }
    b.plugin(tauri_plugin_opener::Builder::new().open_js_links_on_click(false).build())
    .register_asynchronous_uri_scheme_protocol(PROTOCOLLO, |c, r, esito| {
        let p = c.app_handle().state::<Arc<Pagina>>().inner().clone();
        tauri::async_runtime::spawn_blocking(move || esito.respond(p.rispondi(&r)));
    })
    .invoke_handler(tauri::generate_handler![gioco, schermo_intero, launcher, chiudi])
    .setup(|app| Ok(prepara(app)?))
    .run(contesto)
    .expect("il gioco non si avvia");
}

/// Ciò che ha senso solo su un computer: un programma aperto per volta, e la finestra dove la si era lasciata.
#[cfg(desktop)]
fn computer(b: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    use tauri_plugin_window_state::StateFlags;
    let mut stato = tauri_plugin_window_state::Builder::new().with_state_flags(StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED);
    if let Some(d) = dati_di_prova() {
        stato = stato.with_filename(d.join("finestra.json").to_string_lossy());
    }
    b.plugin(tauri_plugin_single_instance::init(|app, _, _| {
        if let Some(f) = app.get_webview_window(FINESTRA) {
            let _ = f.unminimize();
            let _ = f.set_focus();
        }
    }))
    .plugin(stato.build())
    .plugin(tauri_plugin_updater::Builder::new().build())
}
fn dati_di_prova() -> Option<PathBuf> {
    std::env::var_os("MERENVALE_APP_DATI").map(PathBuf::from)
}
fn finto() -> Option<String> {
    std::env::var("MERENVALE_APP_GITHUB").ok().filter(|u| u.starts_with("http://127.0.0.1:"))
}

/// Le pagine che la finestra può aprire: solo quelle del nostro protocollo, come le scrive questo sistema.
fn del_gioco(u: &Url) -> bool {
    let (schema, host) = if cfg!(any(windows, target_os = "android")) { ("http", "merenvale.localhost") } else { (PROTOCOLLO, "localhost") };
    u.scheme() == schema && u.host_str() == Some(host) && u.port().is_none() && u.username().is_empty() && u.password().is_none()
}

fn prepara(app: &mut App) -> tauri::Result<()> {
    // su Android le risorse non sono file veri: prima di arrivare qui le ha copiate in una cartella Risorse.kt
    let risorse = if cfg!(target_os = "android") { app.path().app_data_dir()?.join("programma") } else { app.path().resource_dir()? };
    #[cfg(desktop)]
    let separato = separato::leggi();
    #[cfg(desktop)]
    let risorse = separato.as_ref().map_or(risorse, |s| s.radice.clone());
    let radice = risorse.join("avventura").canonicalize()?;
    let prova = dati_di_prova();
    // i contenuti pesano: nella cartella che Windows non porta da un computer all'altro
    let (dati, pesanti) = match &prova {
        Some(d) => (d.clone(), d.clone()),
        None => (app.path().app_data_dir()?, app.path().app_local_data_dir()?),
    };
    #[cfg(desktop)]
    app.manage(separato::Segni::nuovi(&pesanti, separato.as_ref()));
    let attivita = Arc::<Attivita>::default();
    let config = &app.config().plugins.0;
    let testo = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let deposito = testo(&config["merenvale"]["repository"]);
    let elenco = std::env::var_os("MERENVALE_APP_CONTENUTI").map_or_else(|| radice.join("contenuti.json"), PathBuf::from);
    let elenco = archivi::Elenco::leggi(&std::fs::read(elenco)?).map_err(std::io::Error::other)?;
    let base = format!("{}/{deposito}/releases/download/", finto().as_deref().unwrap_or("https://github.com"));
    // la storia si sceglie qui, una volta: ciò che si scarica dopo entra alla prossima apertura
    let mia = app.package_info().version.clone();
    let di_base = pacchetto::di_base(&radice);
    let scaricata = pacchetto::scegli(&pesanti.join("storia"), di_base, &mia, &attivita);
    let chiave_storia = finto().and_then(|_| std::env::var("MERENVALE_APP_CHIAVE_STORIA").ok()).unwrap_or_else(|| testo(&config["updater"]["pubkey"]));
    let numero = scaricata.as_ref().map_or(di_base, |s| s.numero);
    app.manage(Arc::new(Pacchetto::nuovo(pesanti.join("storia"), base.clone(), chiave_storia, mia, numero, attivita.clone())));
    let contenuti = Arc::new(Contenuti::nuovi(&pesanti.join("contenuti"), elenco, base, attivita.clone()).con_carta(scaricata.as_ref().and_then(|s| s.carta.clone())));
    #[cfg(desktop)]
    let installatore: Option<Box<dyn Installatore>> = separato.is_none().then(|| Box::new(computer::Computer(app.handle().clone())) as _);
    #[cfg(target_os = "android")]
    let installatore: Option<Box<dyn Installatore>> = Some(Box::new(app.state::<telefono::Telefono>().inner().clone()));
    // iPhone: nessuno, le versioni le dà Apple
    #[cfg(target_os = "ios")]
    let installatore: Option<Box<dyn Installatore>> = None;
    // su Android l'installatore può leggere solo questa cartella (res/xml/file_paths.xml)
    let aggiornamento = pesanti.join(if cfg!(target_os = "android") { "files/aggiornamento" } else { "aggiornamento" });
    app.manage(Arc::new(Novita::nuove(deposito, testo(&config["updater"]["pubkey"]), app.package_info().version.clone(), aggiornamento, finto(), installatore, attivita.clone())));
    app.manage(attivita);
    app.manage(contenuti.clone());
    app.manage(Arc::new(Motore::nuovo(radice.clone(), dati.join("salvataggi")).con_storia(scaricata.map(|s| s.storia))));
    app.manage(Arc::new(Pagina::nuova(radice, contenuti)));

    #[cfg(desktop)]
    let inizio = separato.as_ref().map_or("", |s| s.pagina());
    #[cfg(mobile)]
    let inizio = "";
    let indirizzo = format!("{PROTOCOLLO}://localhost/avventura/{inizio}").parse().expect("indirizzo valido");
    let mut f = WebviewWindowBuilder::new(app, FINESTRA, WebviewUrl::CustomProtocol(indirizzo))
        .background_color(Color(0x17, 0x13, 0x10, 0xff))
        // nella finestra c'è solo il gioco: nessun sito, nessuna finestra in più
        .on_navigation(del_gioco)
        .on_new_window(|_, _| NewWindowResponse::Deny);
    if let Some(d) = prova {
        f = f.data_directory(d.join("finestra"));
    }
    #[cfg(desktop)]
    {
        f = f.title("La campana di Merenvale").inner_size(1280.0, 800.0).min_inner_size(800.0, 600.0).center()
            .initialization_script("addEventListener('keydown', (e) => { if (e.key !== 'F11') return; e.preventDefault(); if (!e.repeat) window.__TAURI__.core.invoke('schermo_intero'); }, true);");
    }
    #[cfg(desktop)]
    if let Some(s) = separato.as_ref().and_then(|s| s.script()) {
        f = f.initialization_script(s);
    }
    // la guida non chiede niente al programma: basta che si carichi
    #[cfg(desktop)]
    if !inizio.is_empty() {
        f = f.on_page_load(|f, _| separato::vivo(f.app_handle()));
    }
    #[cfg(desktop)]
    app.manage(chiusura::Chiusura::default());
    let f = f.build()?;
    // la misura da ricordare è quella della finestra, non dello schermo
    #[cfg(desktop)]
    f.clone().on_window_event(move |e| {
        if let tauri::WindowEvent::CloseRequested { api, .. } = e {
            if !chiusura::si_chiude(&f) {
                api.prevent_close();
            } else if f.is_fullscreen().unwrap_or_default() && f.set_fullscreen(false).is_ok() {
                api.prevent_close();
                let _ = f.close();
            }
        }
    });
    #[cfg(mobile)]
    drop(f);
    Ok(())
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn si_naviga_solo_nel_gioco() {
        let va = |u: &str| del_gioco(&u.parse().unwrap());
        let (si, no) = ("http://merenvale.localhost/avventura/", "merenvale://localhost/avventura/");
        let (si, no) = if cfg!(any(windows, target_os = "android")) { (si, no) } else { (no, si) };
        assert!(va(si));
        for u in [no, "https://merenvale.localhost/", "http://merenvale.localhost:8080/", "ftp://merenvale.localhost/", "merenvale://altro/", "http://merenvale.localhost@example.com/", "http://a@merenvale.localhost/", "http://localhost/", "about:blank"] {
            assert!(!va(u), "{u}");
        }
    }
}
