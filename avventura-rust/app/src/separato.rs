//! Il gioco installato dal launcher per computer (avventura-rust/launcher), che è un altro programma. Lo si riconosce da `pacco.json` accanto
//! all'eseguibile. Aperto da solo funziona come sempre, ma non aggiorna sé stesso: lo fa il launcher.
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::Once;
use std::time::Duration;
use tauri::Manager;

pub struct Separato {
    /// La cartella del programma, con `avventura/`.
    pub radice: PathBuf,
    dal_launcher: bool,
    guida: bool,
    scarica: bool,
}
/// Il gioco, per un computer solo: se lo tiene aperto si sa da fuori, chiunque l'abbia aperto.
pub struct Segni {
    cartella: PathBuf,
    avvisa: bool,
    vivo: Once,
    _aperto: Option<File>,
}

pub fn leggi() -> Option<Separato> {
    let radice = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let ha = |a: &str| std::env::args().skip(1).any(|x| x == a);
    radice.join("pacco.json").is_file().then(|| Separato { radice, dal_launcher: ha("--dal-launcher"), guida: ha("--guida"), scarica: ha("--scarica") })
}
impl Separato {
    /// La pagina da cui si comincia.
    pub fn pagina(&self) -> &'static str {
        if self.dal_launcher && self.guida { "guida/" } else { "" }
    }
    /// Prima della pagina: la schermata di partenza l'ha già fatta l'altro programma, qui si va al gioco. Ciò che manca si scarica giocando.
    pub fn script(&self) -> Option<String> {
        self.dal_launcher.then(|| format!("window.MERENVALE_SEPARATO = true; try {{ localStorage.setItem('merenvale:launcher', JSON.stringify({{ controlla: false, subito: true, scarica: {} }})); }} catch {{}} if (location.hash === '#launcher') history.replaceState(history.state, '', location.pathname + location.search);", self.scarica))
    }
}
impl Segni {
    /// `pesanti` è la cartella dei dati; il launcher guarda in `gioco/`.
    pub fn nuovi(pesanti: &Path, separato: Option<&Separato>) -> Segni {
        let cartella = pesanti.join("gioco");
        let aperto = separato.and_then(|_| {
            fs::create_dir_all(&cartella).ok()?;
            let f = File::create(cartella.join("aperto")).ok()?;
            // il launcher ci guarda ogni tanto, per un attimo
            (0..40).any(|_| f.try_lock().is_ok() || { std::thread::sleep(Duration::from_millis(25)); false }).then_some(f)
        });
        Segni { cartella, avvisa: separato.is_some_and(|s| s.dal_launcher), vivo: Once::new(), _aperto: aperto }
    }
}
/// La pagina ha parlato col programma: il gioco si è aperto davvero, e il launcher che aspetta lo può sapere.
pub fn vivo(app: &tauri::AppHandle) {
    let s = app.state::<Segni>();
    if s.avvisa {
        s.vivo.call_once(|| drop(fs::write(s.cartella.join("avviato"), env!("CARGO_PKG_VERSION"))));
    }
}
