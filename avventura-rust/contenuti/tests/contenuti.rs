use contenuti::{aggiorna, controlla, scarta, Elenco, Errore, Esame, Gruppo, Pacchetti};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    path::Path,
    process::{Command, Output},
    sync::{Arc, Mutex},
    thread,
};

fn strumento(d: &Path, args: &[&str]) -> Output {
    Command::new("node")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../progetto/attrezzi/contenuti.mjs"
        ))
        .args(args)
        .current_dir(d)
        .env_remove("MERENVALE_VERO")
        .output()
        .unwrap()
}

fn crea(d: &Path, azione: &str, gruppo: &str) -> Gruppo {
    let r = strumento(d, &[azione, gruppo]);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let e = Elenco::leggi(&fs::read(d.join("avventura/contenuti.json")).unwrap()).unwrap();
    e.gruppi.into_iter().find(|g| g.nome == gruppo).unwrap()
}

fn prepara(d: &Path) -> Gruppo {
    let v = d.join("avventura/voci");
    fs::create_dir_all(&v).unwrap();
    fs::write(v.join("indice.json"), br#"{"file":{"aaa":[],"bbb":[]}}"#).unwrap();
    for k in ["aaa.ogg", "bbb.ogg", "orfano.ogg", "registro.json"] {
        fs::write(v.join(k), k).unwrap();
    }
    fs::create_dir_all(d.join("avventura/guida/voci")).unwrap();
    fs::write(d.join("avventura/guida/voci/d01.ogg"), "guida").unwrap();
    let e = crea(d, "crea", "voci");
    assert_eq!((e.archivi.len(), e.archivi[0].file), (1, 4));
    e
}

#[test]
fn ripetibile_e_solo_a_registrazione_ferma() {
    let fonte = tempfile::tempdir().unwrap();
    let d = fonte.path();
    let e = prepara(d);
    for azione in ["controlla", "crea", "ricompatta"] {
        let bis = crea(d, azione, "voci");
        assert_eq!(
            serde_json::to_vec(&e).unwrap(),
            serde_json::to_vec(&bis).unwrap()
        );
    }
    let blocco = d.join("progetto/lavori/voci/in-corso.json");
    let errore = || {
        let r = strumento(d, &["crea", "voci"]);
        assert!(!r.status.success());
        String::from_utf8(r.stderr).unwrap()
    };
    fs::create_dir_all(blocco.parent().unwrap()).unwrap();
    fs::write(&blocco, format!(r#"{{"pid":{}}}"#, std::process::id())).unwrap();
    assert!(errore().contains("in corso"));
    fs::remove_file(blocco).unwrap();
    fs::remove_file(d.join("avventura/voci/aaa.ogg")).unwrap();
    assert!(errore().contains("aaa.ogg"));
}

#[derive(Default)]
struct Stato {
    modo: &'static str,
    richieste: Vec<usize>,
}

#[test]
fn scaricamento() {
    let fonte = tempfile::tempdir().unwrap();
    let d = fonte.path();
    let dest = tempfile::tempdir().unwrap();
    let p = dest.path();
    let e = prepara(d);
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}/", server.local_addr().unwrap());
    let stato = Arc::new(Mutex::new(Stato::default()));
    let s = stato.clone();
    let zip = d.join("progetto/lavori/contenuti");
    let fine = thread::spawn(move || {
        for conn in server.incoming() {
            let mut c = conn.unwrap();
            let mut righe = BufReader::new(&c).lines().map(Result::unwrap);
            let Some(r) = righe.next() else { break };
            let nome = r
                .split_whitespace()
                .nth(1)
                .unwrap()
                .strip_prefix("/voci-001/")
                .unwrap();
            let mut dati = fs::read(zip.join(nome)).unwrap();
            let mut pos = 0;
            for r in righe.take_while(|r| !r.is_empty()) {
                if let Some(n) = r.to_lowercase().strip_prefix("range: bytes=") {
                    pos = n.trim_end_matches('-').parse().unwrap();
                }
            }
            let modo = {
                let mut st = s.lock().unwrap();
                st.richieste.push(pos);
                st.modo
            };
            if modo == "corrotto" {
                dati[40] ^= 1;
            }
            if modo == "intero" {
                pos = 0;
            }
            let n = dati.len();
            let codice = if pos == 0 {
                "200 OK".to_owned()
            } else {
                format!(
                    "206 Partial Content\r\nContent-Range: bytes {pos}-{}/{n}",
                    n - 1
                )
            };
            write!(
                c,
                "HTTP/1.1 {codice}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n",
                n - pos
            )
            .unwrap();
            let fine = if modo == "interrotto" { n / 2 } else { n };
            let _ = c.write_all(&dati[pos..fine]);
        }
    });
    let scarica = |e: &Gruppo| aggiorna(e, &base, p, |x, y| assert!(x <= y), || false);
    scarica(&e).unwrap();
    scarica(&e).unwrap();
    assert_eq!(stato.lock().unwrap().richieste.len(), 1);
    let prima = Pacchetti::apri(p).unwrap().0;
    assert!(prima.leggi("voci/../voci/aaa.ogg").is_none());
    assert!(prima.leggi("voci/orfano.ogg").is_none());
    assert_eq!(prima.leggi("guida/voci/d01.ogg").unwrap(), b"guida");
    fs::write(d.join("avventura/voci/aaa.ogg"), vec![1; 200000]).unwrap();
    let nuova = crea(d, "crea", "voci");
    assert_eq!(nuova.archivi.len(), 2);
    assert_eq!(nuova.archivi[1].file, 1);
    stato.lock().unwrap().modo = "corrotto";
    assert!(matches!(scarica(&nuova), Err(Errore::Corrotto)));
    stato.lock().unwrap().modo = "interrotto";
    assert!(scarica(&nuova).is_err());
    assert_eq!(
        Pacchetti::apri(p).unwrap().0.leggi("voci/aaa.ogg").unwrap(),
        b"aaa.ogg"
    );
    stato.lock().unwrap().modo = "";
    scarica(&nuova).unwrap();
    assert_eq!(
        stato.lock().unwrap().richieste[3],
        nuova.archivi[1].byte as usize / 2
    );
    assert_eq!(
        Pacchetti::apri(p).unwrap().0.leggi("voci/aaa.ogg").unwrap(),
        vec![1; 200000]
    );
    fs::write(
        d.join("avventura/voci/indice.json"),
        br#"{"file":{"aaa":[]}}"#,
    )
    .unwrap();
    let piccola = crea(d, "crea", "voci");
    scarica(&piccola).unwrap();
    assert_eq!(stato.lock().unwrap().richieste.len(), 5); // solo l'indice
    let compatta = crea(d, "ricompatta", "voci");
    let stop = std::cell::Cell::new(false);
    assert!(matches!(
        aggiorna(&compatta, &base, p, |x, _| stop.set(x > 0), || stop.get()),
        Err(Errore::Annullato)
    ));
    assert!(Pacchetti::apri(p).is_ok());
    stato.lock().unwrap().modo = "intero";
    scarica(&compatta).unwrap();
    assert!(!p.join(&e.archivi[0].nome).exists());
    assert_eq!(prima.leggi("voci/bbb.ogg").unwrap(), b"bbb.ogg");
    let esame = || controlla(&compatta, p, |x, y| assert!(x <= y), || false).unwrap();
    assert_eq!(esame(), Esame::default());
    let guasto = &compatta.archivi[0].nome;
    let mut b = fs::read(p.join(guasto)).unwrap();
    b[40] ^= 1;
    fs::write(p.join(guasto), b).unwrap();
    assert_eq!(esame().rovinati, std::slice::from_ref(guasto));
    fs::remove_file(p.join(guasto)).unwrap();
    assert_eq!(
        (esame().mancanti, esame().rovinati),
        (vec![guasto.clone()], vec![])
    );
    // un archivio che non si lascia togliere non si riapre comunque
    fs::create_dir(p.join(guasto)).unwrap();
    assert!(scarta(p, std::slice::from_ref(guasto)).is_err());
    assert!(Pacchetti::apri(p).is_err());
    drop(
        std::net::TcpStream::connect(base.trim_start_matches("http://").trim_end_matches('/'))
            .unwrap(),
    );
    fine.join().unwrap();
}

#[test]
fn i_gruppi_non_si_mescolano() {
    let fonte = tempfile::tempdir().unwrap();
    let d = fonte.path();
    prepara(d);
    fs::create_dir_all(d.join("avventura/img/azioni")).unwrap();
    for f in ["a.avif", "azioni/b.webp", "elenco.json", "c.css"] {
        fs::write(d.join("avventura/img").join(f), f).unwrap();
    }
    let g = crea(d, "crea", "immagini");
    assert!(g.obbligatorio);
    assert_eq!(g.archivi[0].file, 2); // json e stili stanno nel programma
    let e = Elenco::leggi(&fs::read(d.join("avventura/contenuti.json")).unwrap()).unwrap();
    assert_eq!(
        e.gruppi.iter().map(|g| &g.nome[..]).collect::<Vec<_>>(),
        ["immagini", "voci"]
    );
    fs::write(d.join("avventura/img/d.js"), "x").unwrap();
    assert!(!strumento(d, &["crea", "immagini"]).status.success());
}

#[test]
fn zip_ostili() {
    let fonte = tempfile::tempdir().unwrap();
    let d = fonte.path();
    let g = prepara(d);
    let z = d.join("progetto/lavori/contenuti");
    let p = z.join(&g.archivi[0].nome);
    fs::write(z.join("elenco.json"), serde_json::to_vec(&g).unwrap()).unwrap();
    assert!(Pacchetti::apri(&z).is_ok());
    let dati = fs::read(&p).unwrap();
    for nome in [
        b"voci/../.ogg",
        b"voci/bbb.ogg",
        b"voci/aaa.exe",
        b"suon/aaa.ogg",
    ] {
        let mut b = dati.clone();
        for (i, _) in dati
            .windows(12)
            .enumerate()
            .filter(|(_, n)| *n == b"voci/aaa.ogg")
        {
            b[i..i + 12].copy_from_slice(nome);
        }
        fs::write(&p, b).unwrap();
        assert!(matches!(Pacchetti::apri(&z), Err(Errore::Corrotto)));
    }
    for i in [8, 18, 22, 26, dati.len() - 6] {
        let mut b = dati.clone();
        b[i] = 255;
        fs::write(&p, b).unwrap();
        assert!(matches!(Pacchetti::apri(&z), Err(Errore::Corrotto)));
    }
}
