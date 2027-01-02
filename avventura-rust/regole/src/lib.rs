//! Regole di battaglia de «La campana di Merenvale»: griglia, visione, turni, magie, chi gioca da solo.
//! Niente rete né file. Porta in Rust regole.js e schede.js: stesso seme e stesse azioni, stesso stato e stessi eventi.
pub mod anteprima;
pub mod arti;
mod azioni;
mod battaglia;
mod campo;
pub mod catalogo;
mod civili;
pub mod classi;
mod colpi;
pub mod crescita;
pub mod dadi;
mod decidi;
pub mod difficolta;
mod effetti;
mod esplora;
pub mod foglio;
pub mod griglia;
mod magie;
mod mestieri;
pub mod mosse;
pub mod schede;
pub mod stato;
pub mod stirpe;
mod terzo;
mod vista;

pub use battaglia::{Opzioni, RIGHE};
pub use civili::Sorte;
pub use colpi::{probabilita, Vantaggio};
pub use dadi::Rng;
pub use magie::cura_in_piu;
pub use griglia::{dist, p, P};
pub use vista::Ostacoli;
pub use stato::{Azione, Battaglia, Definizione, Effetto, Evento, Fase, Lato, Schiera, Unita, UnitaJson, MOBILI};

/// Errore da mostrare: il testo è quello che legge chi gioca.
pub type Esito = Result<(), String>;
