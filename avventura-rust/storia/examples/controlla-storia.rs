//! `controlla-storia <capitolo1.json>`: dice se il motore di questi sorgenti sa giocare tutta la storia. Lo usa l'attrezzo che la pubblica.
fn main() {
    let Some(f) = std::env::args().nth(1) else { panic!("uso: controlla-storia <capitolo1.json>") };
    match std::fs::read_to_string(&f).map_err(|e| e.to_string()).and_then(|t| storia::controllo::controlla(&t)) {
        Ok(s) => println!("Il motore {} la sa giocare: storia {}, versione {}, {} nodi.", env!("CARGO_PKG_VERSION"), s.pacchetto, s.versione, s.nodi.len()),
        Err(e) => {
            eprintln!("Il motore rifiuta la storia: {e}");
            std::process::exit(1);
        }
    }
}
