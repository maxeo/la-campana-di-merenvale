fn main() {
    // i crediti e la riga che racconta gli scaricamenti sono quelli del gioco; la pagina può leggere solo la sua cartella
    for f in ["crediti.js", "launcher-racconto.js"] {
        let (da, a) = (format!("../../avventura/{f}"), format!("pagina/{f}"));
        println!("cargo:rerun-if-changed={da}");
        let b = std::fs::read(da).expect("il file del gioco c'è");
        if std::fs::read(&a).ok().as_ref() != Some(&b) {
            std::fs::write(a, b).expect("pagina/ si può scrivere");
        }
    }
    // l'installatore porta dentro il pacco del gioco: senza, il launcher lo scarica
    std::fs::create_dir_all("pacco").expect("pacco/ si può creare");
    let comandi = tauri_build::AppManifest::new().commands(&["launcher", "finestra"]);
    let windows = tauri_build::WindowsAttributes::new().window_icon_path("../app/icons/icon.ico");
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(comandi).windows_attributes(windows)).expect("configurazione valida");
}
