//! Dadi. Lo stato del generatore sta nel salvataggio: stesso seme, stessi tiri.

/// Generatore mulberry32, identico a `caso` di regole.js.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rng {
    /// Come nel JSON: prima del primo tiro può uscire dai 32 bit.
    pub s: i64,
}

impl Rng {
    pub fn caso(&mut self) -> f64 {
        let s = (self.s as u32).wrapping_add(0x6d2b_79f5);
        self.s = s as i32 as i64;
        let mut t = (s ^ (s >> 15)).wrapping_mul(1 | s);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        (t ^ (t >> 14)) as f64 / 4_294_967_296.0
    }
    pub fn dado(&mut self, facce: i32) -> i32 {
        1 + (self.caso() * facce as f64).floor() as i32
    }
    /// d20 con vantaggio (1), svantaggio (-1) o liscio (0).
    pub fn d20(&mut self, v: i32) -> D20 {
        let a = self.dado(20);
        if v == 0 {
            return D20 { n: a, v: vec![a], verso: 0 };
        }
        let b = self.dado(20);
        D20 { n: if v > 0 { a.max(b) } else { a.min(b) }, v: vec![a, b], verso: v }
    }
    pub fn tira(&mut self, d: Dadi, critico: bool) -> i32 {
        let quanti = d.n * if critico { 2 } else { 1 };
        let mut tot = d.piu;
        for _ in 0..quanti {
            tot += self.dado(d.facce);
        }
        tot.max(0)
    }
}

pub struct D20 {
    pub n: i32,
    pub v: Vec<i32>,
    /// Vantaggio (1), svantaggio (-1) o niente (0).
    pub verso: i32,
}

/// Una formula come 2d4+2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dadi {
    pub n: i32,
    pub facce: i32,
    pub piu: i32,
}

impl Dadi {
    pub const fn nuovi(n: i32, facce: i32, piu: i32) -> Self {
        Dadi { n, facce, piu }
    }
    pub fn leggi(s: &str) -> Option<Self> {
        let (n, resto) = s.split_once('d')?;
        let (facce, piu) = match resto.find(['+', '-']) {
            Some(i) => (&resto[..i], resto[i..].parse().ok()?),
            None => (resto, 0),
        };
        let d = Dadi { n: n.parse().ok()?, facce: facce.parse().ok()?, piu };
        // limiti larghi: servono solo a non far girare a vuoto una scheda scritta male
        ((0..=1000).contains(&d.n) && (1..=1000).contains(&d.facce) && d.piu.abs() <= 10_000).then_some(d)
    }
}
