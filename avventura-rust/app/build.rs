fn main() {
    // elencati qui, i comandi dell'app hanno un permesso ciascuno: la pagina può usare solo quelli dati in tauri.conf.json
    let comandi = tauri_build::AppManifest::new().commands(&["gioco", "schermo_intero", "launcher", "chiudi"]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(comandi)).expect("configurazione valida");
}
