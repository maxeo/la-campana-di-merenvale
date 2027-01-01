//! Le voci che si possono fare solo in partita: le battute col nome di chi gioca e quelle adattate al suo passato.
//! Le fa `progetto/attrezzi/voci-partita.mjs`, un processo solo a priorità bassa: gli si scrive una riga JSON per volta e, finito il lavoro o chiuso il gioco, esce da solo.
//! Senza node o senza l'attrezzo non succede niente: la pagina usa la voce del sistema.
use serde_json::Value;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub struct Voci {
    attrezzo: Option<PathBuf>,
    figlio: Mutex<Option<Child>>,
}
impl Voci {
    /// `scelto`: un altro attrezzo, o «no» per farne a meno.
    pub fn nuove(radice: &Path, scelto: Option<PathBuf>) -> Arc<Voci> {
        let f = scelto.unwrap_or_else(|| radice.join("..").join("progetto").join("attrezzi").join("voci-partita.mjs"));
        // node non capisce i percorsi che cominciano con \\?\
        let attrezzo = f.canonicalize().ok().filter(|f| f.is_file()).map(|f| f.to_str().and_then(|t| t.strip_prefix(r"\\?\")).map_or(f.clone(), PathBuf::from));
        Arc::new(Voci { attrezzo, figlio: Mutex::default() })
    }
    /// Consegna una richiesta senza far aspettare nessuno. Il testo passa solo dall'ingresso del programma, mai dalla riga di comando.
    pub fn chiedi(self: &Arc<Voci>, d: Value) {
        if self.attrezzo.is_none() {
            return;
        }
        let v = self.clone();
        std::thread::spawn(move || {
            // se stava giusto uscendo la richiesta si perde: si guarda poco dopo, e si riprova una volta sola
            if v.scrivi(&d) {
                std::thread::sleep(Duration::from_secs(1));
                if !v.vivo() {
                    v.scrivi(&d);
                }
            }
        });
    }
    fn vivo(&self) -> bool {
        self.figlio.lock().unwrap_or_else(|e| e.into_inner()).as_mut().is_some_and(|f| matches!(f.try_wait(), Ok(None)))
    }
    fn scrivi(&self, d: &Value) -> bool {
        let riga = format!("{d}\n");
        let mut figlio = self.figlio.lock().unwrap_or_else(|e| e.into_inner());
        let manda = |f: &mut Child| f.stdin.as_mut().is_some_and(|i| i.write_all(riga.as_bytes()).and_then(|()| i.flush()).is_ok());
        if figlio.as_mut().is_some_and(|f| matches!(f.try_wait(), Ok(None)) && manda(f)) {
            return true;
        }
        let Some(attrezzo) = &self.attrezzo else { return false };
        let mut c = Command::new("node");
        c.arg(attrezzo).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            c.creation_flags(0x0800_0000 | 0x0000_4000); // senza finestra, priorità sotto il normale
        }
        *figlio = c.spawn().ok();
        figlio.as_mut().is_some_and(manda)
    }
}
