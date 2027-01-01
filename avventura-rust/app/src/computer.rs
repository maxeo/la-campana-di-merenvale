//! L'ultimo passo dell'aggiornamento sul computer: lo fa il plugin ufficiale di Tauri, che ricontrolla firma e versione.
use crate::novita::{Installatore, Pacco};
use tauri::AppHandle;
use tauri_plugin_updater::{Error, Update, UpdaterExt};

pub struct Computer(pub AppHandle);

impl Computer {
    fn trova(&self, p: &Pacco) -> Result<Update, Error> {
        let u = self.0.updater_builder().endpoints(vec![p.elenco.parse()?])?.build()?;
        tauri::async_runtime::block_on(u.check())?.filter(|u| u.version == p.versione).ok_or(Error::ReleaseNotFound)
    }
}
impl Installatore for Computer {
    /// Su Windows il programma si chiude qui dentro e lo riapre l'installatore.
    fn installa(&self, p: Pacco) -> Result<(), String> {
        let u = self.trova(&p).map_err(|e| match e {
            Error::Reqwest(_) | Error::Network(_) => "Per installare serve la rete. Controlla la connessione e riprova.",
            _ => "L’installazione non è riuscita. Riprova, oppure prendi la versione dalla sua pagina.",
        })?;
        let b = std::fs::read(p.file).map_err(|_| "Non trovo più l’aggiornamento scaricato. Scaricalo di nuovo.")?;
        u.install(&b).map_err(|_| "L’installazione non è riuscita. Riprova, oppure prendi la versione dalla sua pagina.")?;
        self.0.restart()
    }
}
