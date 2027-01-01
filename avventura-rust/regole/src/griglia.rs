//! Tutto ciò che dipende solo dalla forma della mappa: muri, linee di vista, distanze sul terreno.
//! Le linee di vista si calcolano la prima volta che servono e restano in bit.
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct P {
    pub x: i32,
    pub y: i32,
}
pub const fn p(x: i32, y: i32) -> P {
    P { x, y }
}
pub fn dist(a: P, c: P) -> i32 {
    (a.x - c.x).abs().max((a.y - c.y).abs())
}

const PUNTI: [(f64, f64); 5] = [(0.5, 0.5), (0.15, 0.15), (0.85, 0.15), (0.15, 0.85), (0.85, 0.85)];
pub const LONTANISSIMO: u16 = u16::MAX;
/// Lato massimo di una mappa.
pub const LATO: usize = 512;

pub struct Forma {
    pub w: i32,
    pub h: i32,
    pub celle: Vec<char>,
    muri: Vec<bool>,
    solidi: Vec<bool>,
    lente: Vec<bool>,
    parole: usize,
    /// Per ogni casella di partenza: prima i bit «già calcolata», poi i bit «si vede».
    viste: Vec<OnceCell<Box<[Cell<u64>]>>>,
    campi: RefCell<HashMap<usize, Arc<[u16]>>>,
}

impl Forma {
    pub fn nuova(righe: &[String]) -> Result<Forma, String> {
        let h = righe.len();
        let w = righe.first().map_or(0, |r| r.chars().count());
        if w == 0 || w > LATO || h > LATO {
            return Err("Mappa vuota o troppo grande.".into());
        }
        let celle: Vec<char> = righe.iter().flat_map(|r| r.chars()).collect();
        if righe.iter().any(|r| r.chars().count() != w) {
            return Err("Le righe della mappa non sono tutte lunghe uguali.".into());
        }
        Ok(Self::da_celle(w as i32, h as i32, celle))
    }
    fn da_celle(w: i32, h: i32, celle: Vec<char>) -> Forma {
        let f = |s: &str| celle.iter().map(|c| s.contains(*c)).collect::<Vec<bool>>();
        Forma {
            w,
            h,
            muri: f("#+O"),
            solidi: f("#+OFBT"),
            lente: f("~%"),
            parole: celle.len().div_ceil(64),
            viste: (0..celle.len()).map(|_| OnceCell::new()).collect(),
            campi: RefCell::default(),
            celle,
        }
    }
    /// La stessa mappa con una casella cambiata.
    pub fn con(&self, q: P, c: char) -> Forma {
        let mut celle = self.celle.clone();
        if self.dentro(q) {
            celle[self.k(q)] = c;
        }
        Self::da_celle(self.w, self.h, celle)
    }
    pub fn righe(&self) -> impl Iterator<Item = String> + '_ {
        self.celle.chunks(self.w as usize).map(|r| r.iter().collect())
    }
    pub fn caselle(&self) -> usize {
        self.celle.len()
    }
    pub fn dentro(&self, q: P) -> bool {
        q.x >= 0 && q.y >= 0 && q.x < self.w && q.y < self.h
    }
    /// Indice di una casella che sta dentro la mappa.
    pub fn k(&self, q: P) -> usize {
        (q.y * self.w + q.x) as usize
    }
    pub fn punto(&self, k: usize) -> P {
        p(k as i32 % self.w, k as i32 / self.w)
    }
    pub fn cella(&self, q: P) -> char {
        if self.dentro(q) { self.celle[self.k(q)] } else { '#' }
    }
    pub fn blocca(&self, q: P) -> bool {
        !self.dentro(q) || self.solidi[self.k(q)]
    }
    pub fn opaca(&self, q: P) -> bool {
        !self.dentro(q) || self.muri[self.k(q)]
    }
    pub fn lenta(&self, q: P) -> bool {
        self.dentro(q) && self.lente[self.k(q)]
    }

    /// Segmento dal centro di `a` al punto (x1, y1), una casella alla volta; quelle degli estremi non contano.
    /// Le operazioni in virgola mobile sono nello stesso ordine di regole.js: i casi di confine devono coincidere.
    fn libero(&self, a: P, x1: f64, y1: f64) -> bool {
        let (x0, y0) = (a.x as f64 + 0.5, a.y as f64 + 0.5);
        let (ax, ay) = (x1.floor() as i32, y1.floor() as i32);
        let (dx, dy) = (x1 - x0, y1 - y0);
        let segno = |d: f64| if d > 0.0 { 1 } else if d < 0.0 { -1 } else { 0 };
        let (sx, sy) = (segno(dx), segno(dy));
        let px = if sx != 0 { 1.0 / dx.abs() } else { f64::INFINITY };
        let py = if sy != 0 { 1.0 / dy.abs() } else { f64::INFINITY };
        let (mut x, mut y) = (a.x, a.y);
        let primo = |s: i32, c: i32, c0: f64, q: f64| match s {
            0 => f64::INFINITY,
            1 => ((c + 1) as f64 - c0) * q,
            _ => (c0 - c as f64) * q,
        };
        let (mut tx, mut ty) = (primo(sx, x, x0, px), primo(sy, y, y0, py));
        let muro = |x: i32, y: i32| self.muri.get((y * self.w + x) as usize).copied().unwrap_or(false);
        while x != ax || y != ay {
            if tx.min(ty) > 1.0 {
                return true;
            }
            if (tx - ty).abs() < 1e-6 {
                if muro(x + sx, y) && muro(x, y + sy) {
                    return false; // non si passa fra due spigoli
                }
                x += sx;
                y += sy;
                tx += px;
                ty += py;
            } else if tx < ty {
                x += sx;
                tx += px;
            } else {
                y += sy;
                ty += py;
            }
            if (x != ax || y != ay) && muro(x, y) {
                return false;
            }
        }
        true
    }
    fn riga(&self, a: usize) -> &[Cell<u64>] {
        self.viste[a].get_or_init(|| vec![Cell::new(0); self.parole * 2].into())
    }
    fn calcola(&self, riga: &[Cell<u64>], a: P, k: usize) -> bool {
        let c = self.punto(k);
        let si = PUNTI.iter().any(|(q, r)| self.libero(a, c.x as f64 + q, c.y as f64 + r));
        let (i, bit) = (k / 64, 1u64 << (k % 64));
        riga[i].set(riga[i].get() | bit);
        if si {
            riga[self.parole + i].set(riga[self.parole + i].get() | bit);
        }
        si
    }
    pub fn in_vista(&self, a: P, c: P) -> bool {
        if !self.dentro(a) || !self.dentro(c) {
            return false;
        }
        let (riga, k) = (self.riga(self.k(a)), self.k(c));
        if riga[k / 64].get() >> (k % 64) & 1 == 1 {
            return riga[self.parole + k / 64].get() >> (k % 64) & 1 == 1;
        }
        self.calcola(riga, a, k)
    }
    /// Aggiunge a `viste` ciò che si vede da `a`, calcolando solo le caselle che ancora mancano.
    pub fn unisci_vista(&self, a: P, viste: &mut [u64]) {
        if !self.dentro(a) {
            return;
        }
        let riga = self.riga(self.k(a));
        for (i, v) in viste.iter_mut().enumerate() {
            *v |= riga[self.parole + i].get();
            let valide = if (i + 1) * 64 <= self.caselle() { u64::MAX } else { (1u64 << (self.caselle() % 64)) - 1 };
            let mut manca = !*v & !riga[i].get() & valide;
            while manca != 0 {
                let b = manca.trailing_zeros() as usize;
                manca &= manca - 1;
                if self.calcola(riga, a, i * 64 + b) {
                    *v |= 1 << b;
                }
            }
        }
    }
    pub fn parole(&self) -> usize {
        self.parole
    }
    /// Quanti dei quattro angoli di `c` sono nascosti a chi sta in `a`.
    pub fn angoli_coperti(&self, a: P, c: P) -> usize {
        PUNTI[1..].iter().filter(|(q, r)| !self.libero(a, c.x as f64 + q, c.y as f64 + r)).count()
    }

    /// Quanto costa arrivare a `a` da ogni casella, contando solo il terreno: una mappa sola per tutto il branco.
    pub fn campo(&self, a: P) -> Arc<[u16]> {
        let k0 = self.k(a);
        if let Some(t) = self.campi.borrow().get(&k0) {
            return t.clone();
        }
        let mut t = vec![LONTANISSIMO; self.caselle()];
        t[k0] = 0;
        let mut file: Vec<Vec<u32>> = vec![vec![k0 as u32]];
        let mut c = 0;
        while c < file.len() {
            for k in std::mem::take(&mut file[c]) {
                let k = k as usize;
                if (t[k] as usize) < c {
                    continue;
                }
                let n = c + if self.lente[k] { 2 } else { 1 };
                self.vicini(self.punto(k), |q| {
                    if n < LONTANISSIMO as usize && n < t[q] as usize {
                        t[q] = n as u16;
                        if file.len() <= n {
                            file.resize_with(n + 1, Vec::new);
                        }
                        file[n].push(q as u32);
                    }
                });
            }
            c += 1;
        }
        let t: Arc<[u16]> = t.into();
        let mut campi = self.campi.borrow_mut();
        if campi.len() > 400 {
            campi.clear();
        }
        campi.insert(k0, t.clone());
        t
    }
    /// Le caselle dove si può fare un passo, nell'ordine di regole.js: conta a parità di costo.
    #[inline]
    pub fn vicini(&self, a: P, mut f: impl FnMut(usize)) {
        for dy in -1..=1 {
            for dx in -1..=1 {
                let q = p(a.x + dx, a.y + dy);
                if (dx == 0 && dy == 0) || self.blocca(q) || (dx != 0 && dy != 0 && (self.blocca(p(q.x, a.y)) || self.blocca(p(a.x, q.y)))) {
                    continue;
                }
                f(self.k(q));
            }
        }
    }
}

/// Le caselle raggiungibili, nell'ordine in cui sono state trovate. A parità di costo la strada è la più dritta:
/// meno diagonali, poi la più vicina alla retta dalla partenza.
#[derive(Default)]
pub struct Strade {
    costo: Vec<u16>,
    da: Vec<u32>,
    pieno: Vec<bool>,
    /// Per lo spareggio: lunghezza della strada (dritto 5, diagonale 7) e distanza dalla retta dell'ultimo passo.
    dritta: Vec<(u32, u32)>,
    pub ordine: Vec<u32>,
    file: Vec<Vec<u32>>,
}
pub enum Passo {
    Libero,
    /// C'è qualcuno che lascia passare: è terreno difficile e non ci si ferma (SRD p. 104).
    Pieno,
    Chiuso,
}

impl Strade {
    pub fn trovata(&self, k: usize) -> bool {
        self.costo[k] != LONTANISSIMO
    }
    pub fn costo(&self, k: usize) -> i32 {
        self.costo[k] as i32
    }
    pub fn pieno(&self, k: usize) -> bool {
        self.pieno[k]
    }
    /// La casella precedente; None per quella di partenza.
    pub fn da(&self, k: usize) -> Option<usize> {
        (self.da[k] != u32::MAX).then_some(self.da[k] as usize)
    }
    /// Caselle dove ci si può fermare.
    pub fn libere(&self) -> impl Iterator<Item = usize> + '_ {
        self.ordine.iter().map(|k| *k as usize).filter(|k| !self.pieno[*k])
    }
    pub fn percorso(&self, mut k: usize) -> Vec<usize> {
        let mut l = vec![];
        if !self.trovata(k) {
            return l;
        }
        l.push(k);
        while let Some(d) = self.da(k) {
            l.push(d);
            k = d;
        }
        l.reverse();
        l
    }
    /// Riempie da capo. Con `fino` si ferma appena la strada per quella casella è decisa: quando sono state visitate tutte quelle che
    /// costano meno, perché fino ad allora può ancora arrivarne una uguale ma più dritta.
    /// `difficile`: altre caselle che costano il doppio, in ordine; e se l'acqua bassa invece non rallenta.
    pub(crate) fn esplora(&mut self, f: &Forma, (difficile, guada): (&[u32], bool), da: P, max: i32, fino: Option<usize>, chi: impl Fn(usize) -> Passo) {
        if self.costo.len() != f.caselle() {
            self.costo = vec![LONTANISSIMO; f.caselle()];
            self.da = vec![u32::MAX; f.caselle()];
            self.pieno = vec![false; f.caselle()];
            self.dritta = vec![(0, 0); f.caselle()];
        } else {
            for k in &self.ordine {
                self.costo[*k as usize] = LONTANISSIMO;
            }
        }
        let max = max.clamp(0, 60_000) as usize; // i costi stanno in 16 bit
        self.ordine.clear();
        self.file.iter_mut().for_each(Vec::clear);
        if self.file.is_empty() {
            self.file.push(vec![]);
        }
        let k0 = f.k(da);
        (self.costo[k0], self.da[k0], self.pieno[k0]) = (0, u32::MAX, false);
        self.dritta[k0] = (0, 0);
        self.ordine.push(k0 as u32);
        self.file[0].push(k0 as u32);
        let mut c = 0;
        while c < self.file.len() {
            if fino.is_some_and(|k| (self.costo[k] as usize) <= c) {
                break;
            }
            let lista = std::mem::take(&mut self.file[c]);
            for &qui in &lista {
                if (self.costo[qui as usize] as usize) < c {
                    continue;
                }
                let (q, lunga) = (f.punto(qui as usize), self.dritta[qui as usize].0);
                f.vicini(q, |k| {
                    let lenta = (f.lente[k] && !(guada && f.cella(f.punto(k)) == '~')) || (!difficile.is_empty() && difficile.binary_search(&(k as u32)).is_ok());
                    if (self.costo[k] as usize) <= c {
                        return;
                    }
                    let pieno = match chi(k) {
                        Passo::Chiuso => return,
                        Passo::Pieno => true,
                        Passo::Libero => false,
                    };
                    let n = c + if lenta || pieno { 2 } else { 1 };
                    if n > max || (self.costo[k] as usize) < n {
                        return;
                    }
                    let v = f.punto(k);
                    let storta = ((v.x - da.x) as i64 * (q.y - da.y) as i64 - (v.y - da.y) as i64 * (q.x - da.x) as i64).unsigned_abs() as u32;
                    let dritta = (lunga + if v.x != q.x && v.y != q.y { 7 } else { 5 }, storta);
                    if self.costo[k] as usize == n {
                        if dritta < self.dritta[k] {
                            (self.da[k], self.dritta[k]) = (qui, dritta);
                        }
                        return;
                    }
                    if !self.trovata(k) {
                        self.ordine.push(k as u32);
                    }
                    (self.costo[k], self.da[k], self.pieno[k]) = (n as u16, qui, pieno);
                    self.dritta[k] = dritta;
                    if self.file.len() <= n {
                        self.file.resize_with(n + 1, Vec::new);
                    }
                    self.file[n].push(k as u32);
                });
            }
            self.file[c] = lista;
            c += 1;
        }
    }
}
