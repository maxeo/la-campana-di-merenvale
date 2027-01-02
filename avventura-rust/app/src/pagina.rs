//! I file della pagina, con gli stessi percorsi del server (/avventura/…) ma senza porte aperte: li chiede solo la finestra del gioco.
use crate::contenuti::Fonte;
use merenvale::file;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::http::{header, Method, Request, Response, StatusCode};

/// Solo roba del programma. Gli stili in linea servono: la pagina li mette da sé sugli elementi. `ipc:` sono i comandi di Tauri.
const POLITICA: &str = "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; media-src 'self' blob:; font-src 'self'; manifest-src 'self'; connect-src 'self' ipc: http://ipc.localhost; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

pub struct Pagina {
    radice: PathBuf,
    vietate: Vec<PathBuf>,
    contenuti: Arc<dyn Fonte>,
}
impl Pagina {
    pub fn nuova(radice: PathBuf, contenuti: Arc<dyn Fonte>) -> Pagina {
        Pagina { vietate: file::vietate(&radice), radice, contenuti }
    }
    fn leggi(&self, percorso: &str) -> Option<(&'static str, Vec<u8>)> {
        let p = percorso.strip_prefix("/avventura/").and_then(file::decodifica)?;
        // le voci fatte mentre si gioca le registra lo Studio
        if p == "voci-partita/indice.json" {
            return Some(("application/json", b"{}".to_vec()));
        }
        match self.contenuti.leggi(&p) {
            Some(Some(b)) => return Some((file::tipo(p.as_ref()), b)),
            // finché le voci non ci sono l'elenco è vuoto, non mancante
            Some(None) if p == "voci/indice.json" => return Some(("application/json", b"{}".to_vec())),
            // e senza i suoni nemmeno si sa quali sono: così nessuno li chiede
            _ if p == "suoni/suoni.json" && !self.contenuti.ci_sono("suoni") => return Some(("application/json", b"{}".to_vec())),
            // gli altri JSON dei gruppi stanno nel programma
            Some(None) if !p.ends_with(".json") || p.starts_with("voci/") => return None,
            _ => {}
        }
        let f = file::trova(&self.radice, &self.vietate, &p)?;
        Some((file::tipo(&f), std::fs::read(&f).ok()?))
    }
    pub fn rispondi(&self, r: &Request<Vec<u8>>) -> Response<Vec<u8>> {
        let (codice, tipo, corpo) = if !matches!(*r.method(), Method::GET | Method::HEAD) {
            (StatusCode::METHOD_NOT_ALLOWED, "text/plain; charset=utf-8", "Qui si legge soltanto.".into())
        } else {
            match self.leggi(r.uri().path()) {
                Some((tipo, corpo)) => (StatusCode::OK, tipo, corpo),
                None => (StatusCode::NOT_FOUND, "text/plain; charset=utf-8", "Non trovato.".into()),
            }
        };
        Response::builder()
            .status(codice)
            .header(header::CONTENT_TYPE, tipo)
            .header(header::CACHE_CONTROL, "no-cache")
            .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
            .header(header::CONTENT_SECURITY_POLICY, POLITICA)
            .body(corpo)
            .expect("risposta valida")
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    /// Contenuti finti: del gruppo sono img/, suoni/ e voci/; il falso non ha ancora scaricato niente.
    struct Finti(bool);
    impl Fonte for Finti {
        fn leggi(&self, p: &str) -> Option<Option<Vec<u8>>> {
            let suo = ["img/", "suoni/", "voci/"].iter().any(|c| p.starts_with(c)) && !p.contains("..");
            suo.then(|| (self.0 && !p.contains("manca") && (!p.ends_with(".json") || p == "voci/indice.json")).then(|| p.into()))
        }
        fn ci_sono(&self, _: &str) -> bool {
            self.0
        }
    }
    fn chiedi(p: &Pagina, metodo: &str, via: &str) -> (u16, Vec<u8>) {
        let r = p.rispondi(&Request::builder().method(metodo).uri(format!("merenvale://localhost{via}")).body(vec![]).unwrap());
        (r.status().as_u16(), r.into_body())
    }
    #[test]
    fn serve_la_pagina_e_non_la_storia() {
        let radice = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../avventura").canonicalize().unwrap();
        let p = Pagina::nuova(radice.clone(), Arc::new(Finti(false)));
        for via in ["/avventura/", "/avventura/index.html", "/avventura/gioco.js", "/avventura/copertine/molo.avif", "/avventura/guida/", "/avventura/guida/guida.js", "/avventura/img/elenco.json", "/avventura/im%67/elenco.json", "/avventura/suoni/suoni.json"] {
            assert_eq!(chiedi(&p, "GET", via).0, 200, "{via}");
        }
        for via in ["/", "/avventura", "/gioco", "/api/stato", "/file/x.png", "/avventura/capitolo1.json", "/avventura/CAPITOLO1.JSON", "/avventura/capitolo%31.json", "/avventura/storia/bibbia.txt", "/avventura/prove/storia-prova.json", "/avventura/compila.mjs", "/avventura/salvataggi/", "/avventura/../avventura-rust/Cargo.toml", "/avventura/..%2favventura-rust%2fCargo.toml", "/avventura/..%5cavventura-rust%5cCargo.toml", "/avventura/voci/registro.json", "/avventura/voci-partita/registro.json", "/avventura/voci/a.ogg", "/avventura/img/piazza.jpg", "/avventura/suoni/musica/titolo.ogg"] {
            assert_eq!(chiedi(&p, "GET", via).0, 404, "{via}");
        }
        assert_eq!(chiedi(&p, "POST", "/avventura/").0, 405);
        for via in ["/avventura/voci/indice.json", "/avventura/voci-partita/indice.json", "/avventura/suoni/suoni.json"] {
            assert_eq!(chiedi(&p, "GET", via), (200, b"{}".to_vec()), "{via}");
        }
        let p = Pagina::nuova(radice, Arc::new(Finti(true)));
        assert_eq!(chiedi(&p, "GET", "/avventura/voci/a1.ogg"), (200, b"voci/a1.ogg".to_vec()));
        assert_eq!(chiedi(&p, "GET", "/avventura/voci/indice.json"), (200, b"voci/indice.json".to_vec()));
        assert_eq!(chiedi(&p, "GET", "/avventura/img/nuova.avif"), (200, b"img/nuova.avif".to_vec()));
        assert!(chiedi(&p, "GET", "/avventura/suoni/suoni.json").1.len() > 1000 && chiedi(&p, "GET", "/avventura/img/elenco.json").1.len() > 1000);
        for via in ["/avventura/voci/manca.ogg", "/avventura/voci/registro.json", "/avventura/voci/..%2fcapitolo1.json"] {
            assert_eq!(chiedi(&p, "GET", via).0, 404, "{via}");
        }
    }
}
