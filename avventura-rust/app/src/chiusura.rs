//! Alla chiusura della finestra si aspetta che la pagina finisca di salvare (avventura/chiusura.js). Non può mai impedire di chiudere:
//! se la pagina non risponde si chiude da sé, e se il salvataggio non riesce si avvisa e la volta dopo si chiude lo stesso.
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tauri::{Manager, WebviewWindow};

/// Più del limite che si dà la pagina: serve solo se non risponde.
const PAZIENZA: Duration = Duration::from_secs(6);
/// Per quanto vale l'avviso che l'ultima mossa non è salvata.
const AVVISO: Duration = Duration::from_secs(60);

#[derive(Default)]
struct Dentro {
    /// Si aspetta la pagina; il numero distingue una domanda dall'altra.
    attende: Option<u32>,
    giro: u32,
    avvisata: Option<Instant>,
    permessa: bool,
}
#[derive(Default)]
pub struct Chiusura(Mutex<Dentro>);
impl Chiusura {
    fn dentro(&self) -> MutexGuard<'_, Dentro> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
    /// Qualcuno vuole chiudere. Some: si chiede alla pagina; None: si chiude e basta. Insistere mentre si aspetta chiude subito.
    fn chiesta(&self) -> Option<u32> {
        let mut d = self.dentro();
        if d.permessa || d.attende.is_some() {
            d.permessa = true;
            return None;
        }
        d.giro += 1;
        d.attende = Some(d.giro);
        d.attende
    }
    /// La pagina ha finito. Vero: adesso si chiude.
    fn risposta(&self, salvata: bool) -> bool {
        let mut d = self.dentro();
        if d.attende.take().is_none() {
            return false;
        }
        d.permessa = salvata || d.avvisata.is_some_and(|t| t.elapsed() < AVVISO);
        d.avvisata = Some(Instant::now());
        d.permessa
    }
    /// La pagina non ha risposto alla domanda `giro`. Vero: si chiude.
    fn scaduta(&self, giro: u32) -> bool {
        let mut d = self.dentro();
        d.permessa |= d.attende == Some(giro);
        d.permessa
    }
}

/// Vero se la finestra si può chiudere adesso; altrimenti si richiuderà da sola.
pub fn si_chiude(f: &WebviewWindow) -> bool {
    let Some(giro) = f.state::<Chiusura>().chiesta() else { return true };
    // prima che la pagina sia pronta non c'è niente da salvare
    if f.eval("Promise.resolve(window.allaChiusura?.()).then((si) => si !== false, () => false).then((salvata) => window.__TAURI__.core.invoke('chiudi', { salvata }))").is_err() {
        return f.state::<Chiusura>().scaduta(giro);
    }
    let f = f.clone();
    std::thread::spawn(move || {
        std::thread::sleep(PAZIENZA);
        if f.state::<Chiusura>().scaduta(giro) {
            let _ = f.close();
        }
    });
    false
}
/// La risposta della pagina: `salvata` se non si perde niente.
pub fn rispondi(f: &WebviewWindow, salvata: bool) {
    if f.state::<Chiusura>().risposta(salvata) {
        let _ = f.close();
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn si_chiude_sempre() {
        let c = Chiusura::default();
        assert!(!c.risposta(true), "nessuno ha chiesto di chiudere");
        assert!(c.chiesta().is_some() && c.risposta(true) && c.chiesta().is_none(), "salvata");
        let c = Chiusura::default();
        assert!(c.chiesta().is_some() && !c.risposta(false), "non salvata: si avvisa");
        assert!(c.chiesta().is_some() && c.risposta(false), "la seconda volta si chiude");
        let c = Chiusura::default();
        assert!(c.chiesta().is_some() && c.chiesta().is_none(), "insistere chiude");
        let c = Chiusura::default();
        let giro = c.chiesta().unwrap();
        assert!(!c.risposta(false) && !c.scaduta(giro), "una domanda già chiusa non scade");
        let giro = c.chiesta().unwrap();
        assert!(c.scaduta(giro) && c.chiesta().is_none(), "pagina ferma");
    }
}
