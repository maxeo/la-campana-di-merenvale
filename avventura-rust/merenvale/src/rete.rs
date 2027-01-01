//! Il gioco dagli altri computer di casa, senza password. Si accende con `rete.txt` accanto al programma: dentro c'è l'inizio degli indirizzi di casa, per esempio `192.168.1.`
use std::net::{IpAddr, SocketAddr};

/// Vero se la pagina è aperta sullo stesso computer del server: con 127.0.0.1, o con l'indirizzo di casa del computer stesso.
pub fn questo_computer(da: SocketAddr, host: &str) -> bool {
    let ip = da.ip().to_canonical();
    ip.is_loopback() || host.parse::<SocketAddr>().is_ok_and(|h| h.ip() == ip)
}
/// Il nome del dispositivo che gioca. Quello degli altri lo dice la pagina, che lo tiene nel browser; vuoto se non vale.
pub fn dispositivo(qui: bool, detto: &str) -> String {
    if qui {
        return "pc".into();
    }
    let vale = (8..=64).contains(&detto.len()) && detto.bytes().all(|c| c.is_ascii_alphanumeric());
    if vale { detto.into() } else { String::new() }
}

pub struct Rete([u8; 3]);

impl Rete {
    pub fn leggi(testo: &str) -> Option<Rete> {
        let n: Vec<u8> = testo.trim_start_matches('\u{feff}').trim().strip_suffix('.')?.split('.').map(str::parse).collect::<Result<_, _>>().ok()?;
        let r = Rete(n.try_into().ok()?);
        std::net::Ipv4Addr::new(r.0[0], r.0[1], r.0[2], 1).is_private().then_some(r)
    }
    pub fn di_casa(&self, da: SocketAddr) -> bool {
        matches!(da.ip().to_canonical(), IpAddr::V4(ip) if ip.octets()[..3] == self.0)
    }
    /// L'indirizzo scritto nel browser: solo numeri di casa, così un sito con un nome suo non può farsi passare per il gioco.
    pub fn indirizzo(&self, host: &str) -> bool {
        host.parse().is_ok_and(|a| self.di_casa(a))
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn ogni_dispositivo_il_suo_nome() {
        let da = |a: &str| a.parse::<SocketAddr>().unwrap();
        assert!(questo_computer(da("127.0.0.1:5000"), "127.0.0.1:8192"));
        assert!(questo_computer(da("192.168.1.178:5000"), "192.168.1.178:8192"));
        assert!(!questo_computer(da("192.168.1.20:5000"), "192.168.1.178:8192"));
        assert_eq!(dispositivo(true, "telefono123"), "pc");
        assert_eq!(dispositivo(false, "telefono123"), "telefono123");
        for no in ["", "pc", "../../etc/passwd", "con spazi dentro"] {
            assert_eq!(dispositivo(false, no), "", "{no}");
        }
    }
    #[test]
    fn solo_di_casa() {
        let r = Rete::leggi("192.168.1.\r\n").unwrap();
        for (h, si) in [("192.168.1.178:8192", true), ("192.168.9.1:8192", false), ("10.0.0.2:8192", false), ("8.8.8.8:8192", false), ("sito.it:8192", false), ("127.0.0.1:8192", false), ("192.168.1.178", false)] {
            assert_eq!(r.indirizzo(h), si, "{h}");
        }
        for no in ["", "192.168.1", "8.8.8.", "192.168.", "a.b.c."] {
            assert!(Rete::leggi(no).is_none(), "{no}");
        }
    }
}
