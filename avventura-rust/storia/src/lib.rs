//! Motore della storia: nodi, scelte, prove, confronto, battaglie, epilogo e creazione del personaggio.
//! Porta motore.js e creazione.js. La storia arriva già compilata (`compila.mjs` resta in JavaScript).
pub mod adatta;
pub mod allineamento;
mod campo;
pub mod controllo;
pub mod creazione;
pub mod fede;
pub mod fato;
pub mod foglio;
mod incanti;
mod lotta;
pub mod origine;
mod partita;
pub mod poteri;
pub mod schede;
pub mod sottorazze;
mod testi;
pub mod viaggio;
mod terzo;
mod vista;

pub use partita::{Avvio, Partita, Stato, NOMI_SCELTE, TIRO};
pub use lotta::protetti;
pub use testi::Storia;

/// I protagonisti pronti; ognuno è anche un ruolo nella storia. Gli altri ruoli, solo di chi si crea il personaggio, sono in `origine::VICENDE`.
pub const PROTAGONISTI: [&str; 4] = ["sera", "fenwald", "pizzik", "kaelos"];
