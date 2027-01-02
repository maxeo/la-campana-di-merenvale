//! L'ultimo passo dell'aggiornamento su Android: l'APK, già controllato da `novita`, si consegna all'installatore del sistema (Installa.kt).
use crate::novita::{Installatore, Pacco};
use serde_json::{json, Value};
use tauri::plugin::{Builder, PluginHandle, TauriPlugin};
use tauri::{Manager, Wry};

#[derive(Clone)]
pub struct Telefono(PluginHandle<Wry>);

pub fn aggancio() -> TauriPlugin<Wry> {
    Builder::new("installa").setup(|app, api| {
        app.manage(Telefono(api.register_android_plugin("it.merenvale.gioco", "Installa")?));
        Ok(())
    }).build()
}
impl Installatore for Telefono {
    /// Torna subito: se chi gioca conferma, Android chiude il gioco e lo sostituisce.
    fn installa(&self, p: Pacco) -> Result<(), String> {
        if !p.file.exists() {
            return Err("Non trovo più l’aggiornamento scaricato. Scaricalo di nuovo.".into());
        }
        self.0.run_mobile_plugin::<Value>("installa", json!({"file": p.file})).map(|_| ()).map_err(|_| "L’installazione non è riuscita. Riprova, oppure prendi la versione dalla sua pagina.".into())
    }
}
