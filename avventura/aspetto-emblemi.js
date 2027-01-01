// Gli stili dell’emblema sul tabarro del paladino: tutti calcolati dal simbolo a colori della divinità, su una tela di lavoro grande il doppio dell’abito. Lo stile «oro» è in aspetto-motore.js.
import { daOklch, oklab, oklch, rgb } from './aspetto-colori.js';
/** Gli stili, nell’ordine in cui si scelgono; il primo è quello di partenza. */
export const EMBLEMI = [['linee', 'A linee'], ['tondo', 'Tondo invertito'], ['tinto', 'Tinto nella stoffa'], ['filo', 'Filo d’oro'], ['neroro', 'Nero e oro'], ['brace', 'Nero e primario'], ['smalto', 'Nero e secondario'], ['rune', 'Sigillo di rune'], ['stelle', 'Costellazione'], ['vetrata', 'Vetrata'], ['argento', 'Argento'], ['oro', 'Oro']];
/** Quelli che prendono i colori del tabarro. */
export const DI_STOFFA = ['brace', 'smalto', 'linee', 'tondo', 'tinto', 'filo'];
/** Quanto può essere grande l’emblema, in centesimi di quello normale. */
export const GRANDEZZE = { da: 60, a: 140, normale: 100 };
const Q = 2, LARGO = 1.34; // punti di lavoro per ogni punto dell’abito; mezzo lato della tela, in raggi del simbolo
const fra = (v) => (v < 0 ? 0 : v > 1 ? 1 : v), caso = (s) => () => { s = s + 0x6d2b79f5 | 0; let t = Math.imul(s ^ s >>> 15, 1 | s); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; };
/** Una scala di colori [[quanto, r, g, b]…] in 256 gradini da 0 a 1. */
const scala = (l) => { const o = new Float32Array(768); for (let i = 0; i < 256; i++) { const q = i / 255, n = Math.max(1, l.findIndex(([x]) => x >= q)), a = l[n - 1], b = l[n], f = (q - a[0]) / (b[0] - a[0]); for (let j = 1; j < 4; j++) o[i * 3 + j - 1] = (a[j] + (b[j] - a[j]) * f) / 255; } return o; };
const DORATA = scala([[0, 38, 20, 6], [.3, 122, 74, 18], [.62, 214, 155, 48], [.85, 250, 212, 112], [1, 255, 246, 206]]), ARGENTATA = scala([[0, 44, 48, 58], [.3, 104, 112, 126], [.6, 172, 180, 192], [.85, 222, 228, 236], [1, 255, 255, 255]]);
const BUIO = .3, PIEGA = 120; // sotto quale luce una parte è piena; quanto le pieghe spostano le linee
const ORO = [.84, .64, .25], CHIARO = [.88, .72, .4], STELLA = [1, .98, .9], NERO = [.07, .065, .085], INCHIOSTRO = [.055, .04, .035];
/** I ventidue segni del sigillo: per ognuno, in centesimi, dove passa il tratto in alto, in mezzo e in basso. */
const RUNE = [44, 1, 48, -42, 11, -12, 30, -33, 37, 4, 40, -2, -7, 29, 48, -13, 47, 43, -32, 11, 20, 44, 17, -37, 0, -1, 0, 46, -15, -28, 2, 14, 44, 8, -23, 43, -1, 18, -2, -28, 19, 27, -31, -4, -14, -33, -28, 46, 38, -12, 24, -46, 42, 4, 32, -22, -12, -15, 47, -7, 0, 46, 40, -10, -19, 31];

/* ---------- conti su una tela quadrata di lato n ---------- */
/** Sfocatura: un nucleo vero se è stretta, tre medie mobili se è larga. */
function sfoca(a, n, s) {
  if (s <= 2) {
    const r = Math.ceil(2.2 * s), k = Float32Array.from({ length: 2 * r + 1 }, (_, i) => Math.exp(-((i - r) ** 2) / (2 * s * s))), somma = k.reduce((x, y) => x + y); k.forEach((v, i) => { k[i] = v / somma; });
    const b = new Float32Array(n * n), o = new Float32Array(n * n); for (let y = 0; y < n; y++) for (let d = -r; d <= r; d++) { const q = k[d + r], da = y * n + Math.max(0, -d), fine = y * n + Math.min(n, n - d); for (let i = da; i < fine; i++) b[i] += a[i + d] * q; }
    for (let y = 0; y < n; y++) for (let d = Math.max(-r, -y), f = Math.min(r, n - 1 - y); d <= f; d++) { const q = k[d + r]; for (let i = y * n, j = (y + d) * n, e = i + n; i < e; i++, j++) o[i] += b[j] * q; } return o;
  }
  const r = Math.max(1, Math.round((Math.sqrt(4 * s * s + 1) - 1) / 2)), w = 1 / (2 * r + 1); let b = a;
  for (let g = 0; g < 3; g++) {
    const o = new Float32Array(n * n); for (let y = 0; y < n; y++) { let t = 0; const q = y * n; for (let x = 0; x < r; x++) t += b[q + x]; for (let x = 0; x < n; x++) { if (x + r < n) t += b[q + x + r]; o[q + x] = t * w; if (x >= r) t -= b[q + x - r]; } }
    const p = new Float32Array(n * n), t = new Float32Array(n); for (let y = 0; y < r; y++) for (let x = 0; x < n; x++) t[x] += o[y * n + x]; for (let y = 0; y < n; y++) { const su = (y + r) * n, giu = (y - r) * n; if (y + r < n) for (let x = 0; x < n; x++) t[x] += o[su + x]; for (let x = 0; x < n; x++) p[y * n + x] = t[x] * w; if (y >= r) for (let x = 0; x < n; x++) t[x] -= o[giu + x]; } b = p;
  } return b;
}
/** Quanto è lontano ogni punto dalla parte piena, in punti. */
function lontano(a, n) {
  const d = new Float32Array(n * n).fill(1e4), q = Math.SQRT2; for (let i = 0; i < d.length; i++) if (a[i] > .05) d[i] = 1 - a[i];
  for (let y = 1; y < n; y++) for (let x = 1, i = y * n + 1; x < n - 1; x++, i++) { let v = d[i]; if (!v) continue; const s = i - n; v = Math.min(v, d[i - 1] + 1, d[s] + 1, d[s - 1] + q, d[s + 1] + q); d[i] = v; }
  for (let y = n - 2; y >= 0; y--) for (let x = n - 2, i = y * n + x; x > 0; x--, i--) { let v = d[i]; if (!v) continue; const s = i + n; v = Math.min(v, d[i + 1] + 1, d[s] + 1, d[s - 1] + q, d[s + 1] + q); d[i] = v; } return d;
}
/** Un disegno a due toni senza sporco: via le macchie e i buchi più piccoli di `minimo` punti o mai decisi, poi i bordi si lisciano. `peso` sopra zero ingrossa i tratti. */
function netto(k, al, n, minimo, peso = 0) {
  const m = new Uint8Array(n * n), visto = new Uint8Array(n * n), pila = new Int32Array(n * n); for (let i = 0; i < m.length; i++) m[i] = k[i] > .5 ? 1 : 0;
  for (const che of [1, 0]) { for (let i = 0; i < m.length; i++) visto[i] = al[i] > .05 ? 0 : 1; for (let i0 = 0; i0 < m.length; i0++) { if (m[i0] !== che || visto[i0]) continue; let fine = 1, punta = 0; pila[0] = i0; visto[i0] = 1;
    for (let j = 0; j < fine; j++) { const i = pila[j], x = i % n; const sicuro = che ? k[i] : 1 - k[i]; if (sicuro > punta) punta = sicuro; if (x && m[i - 1] === che && !visto[i - 1]) { visto[i - 1] = 1; pila[fine++] = i - 1; } if (x < n - 1 && m[i + 1] === che && !visto[i + 1]) { visto[i + 1] = 1; pila[fine++] = i + 1; } if (i >= n && m[i - n] === che && !visto[i - n]) { visto[i - n] = 1; pila[fine++] = i - n; } if (i + n < m.length && m[i + n] === che && !visto[i + n]) { visto[i + n] = 1; pila[fine++] = i + n; } }
    if (fine < minimo || punta < .8) for (let j = 0; j < fine; j++) m[pila[j]] = 1 - che; } }
  const o = sfoca(Float32Array.from(m), n, 1.25); for (let i = 0; i < o.length; i++) o[i] = fra((o[i] - .5 + peso) * 2.2 + .5); return o;
}

/* ---------- l’abito ---------- */
const piazze = new WeakMap(), larga = (grande) => LARGO * Math.max(1, grande / 100);
/** Il posto dell’emblema su un abito: la riga fra le due metà, le pieghe, quanto manca al bordo e il tondo più grande che ci sta. */
function piazza(s, D, largo = LARGO) {
  const fatte = piazze.get(s) || piazze.set(s, new Map()).get(s); if (fatte.has(largo)) return fatte.get(largo); const S = D.simbolo, cx = S.centro[0] - D.riquadro[0], cy = S.centro[1] - D.riquadro[1], m = Math.ceil(largo * S.raggio), x0 = Math.round(cx) - m, y0 = Math.round(cy) - m, n = 2 * m, zona = (x, y) => s.zone[(y + y0) * s.w + x + x0], tab = new Float32Array(n * n), pila = [m * n + m - 8];
  const sinistra = zona(m - 8, m), destra = zona(m + 8, m); tab[pila[0]] = 1; while (pila.length) { const i = pila.pop(), x = i % n, y = (i / n) | 0; for (const [a, b] of [[x - 1, y], [x + 1, y], [x, y - 1], [x, y + 1]]) if (a >= 0 && b >= 0 && a < n && b < n && !tab[b * n + a] && (zona(a, b) === sinistra || zona(a, b) === destra)) { tab[b * n + a] = 1; pila.push(b * n + a); } }
  // la riga: dove una metà diventa l’altra, riga per riga; dove non c’è vale quella più vicina
  const grezza = Array.from({ length: n }, (_, y) => { for (let x = m - 14; x < m + 14; x++) if (tab[y * n + x] && tab[y * n + x + 1] && zona(x, y) === sinistra && zona(x + 1, y) === destra) return x + 1; return null; }), prima = grezza.find((x) => x !== null) ?? m; let ultima = prima; const riga = grezza.map((x) => (ultima = x ?? ultima)), confine = riga.map((x, y) => ((riga[y - 1] ?? x) + 2 * x + (riga[y + 1] ?? x)) / 4);
  const luce = (r) => .299 * r[0] + .587 * r[1] + .114 * r[2], rif = { [sinistra]: luce(D.rif.sotto), [destra]: luce(D.rif.sopra) }, piega = new Float32Array(n * n); for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) if (tab[y * n + x]) { const i = ((y + y0) * s.w + x + x0) * 4; piega[y * n + x] = luce([s.dati[i], s.dati[i + 1], s.dati[i + 2]]) / rif[zona(x, y)]; }
  const a = sfoca(piega, n, 1.6), b = sfoca(tab, n, 1.6), bordo = lontano(tab.map((v) => 1 - v), n); for (let i = 0; i < a.length; i++) piega[i] = b[i] > .02 ? Math.max(.55, Math.min(1.12, a[i] / b[i])) : 1;
  let tondo = { r: 0 }; for (let y = m - 12; y < m + 18; y++) { const x = Math.round(confine[y]), r = Math.min(bordo[y * n + x], bordo[y * n + x - 1]) - 2.5; if (r - Math.abs(y - m) * .04 > tondo.r) tondo = { x: confine[y], y, r }; }
  // pieghe e riga già alla grandezza di lavoro: `lato` vale 1 a sinistra e 0 a destra
  const W = n * Q, luce2 = new Float32Array(W * W), lato = new Float32Array(W * W); for (let y = 0, i = 0; y < W; y++) { const uy = Math.max(0, (y + .5) / Q - .5), b0 = uy | 0, b1 = Math.min(n - 1, b0 + 1), f = uy - b0, x1 = (confine[b0] * (1 - f) + confine[b1] * f) * Q; for (let x = 0; x < W; x++, i++) { const ux = Math.max(0, (x + .5) / Q - .5), a0 = ux | 0, a1 = Math.min(n - 1, a0 + 1), e = ux - a0; luce2[i] = (piega[b0 * n + a0] * (1 - e) + piega[b0 * n + a1] * e) * (1 - f) + (piega[b1 * n + a0] * (1 - e) + piega[b1 * n + a1] * e) * f; lato[i] = fra(x1 - x); } }
  const p = { n, x0, y0, cx: cx - x0, cy: cy - y0, raggio: S.raggio, luce: luce2, lato, bordo, tondo }; if (fatte.size > 2) fatte.delete([...fatte.keys()].find((k) => k !== LARGO)); fatte.set(largo, p); return p;
}
/** La sagoma del tabarro, per tagliare un emblema più grande della stoffa: la tela e dove va. */
export function ritaglio(s, D, grande) { const P = piazza(s, D, larga(grande)), c = Object.assign(document.createElement('canvas'), { width: P.n, height: P.n }), g = c.getContext('2d'), m = g.createImageData(P.n, P.n); for (let i = 0; i < P.bordo.length; i++) m.data[i * 4 + 3] = 255 * fra((P.bordo[i] - 1) / 2); g.putImageData(m, 0, 0); return { c, x: P.x0, y: P.y0, l: P.n }; }

/* ---------- il simbolo ---------- */
const PICCOLO = 96, misure = new Map();
/** Che cosa si sa di un simbolo prima di disegnarlo: quanto è largo davvero, dove sta il suo centro e di che colore è. */
function misura(s) {
  const gia = misure.get(s.src); if (gia) return gia; const c = Object.assign(document.createElement('canvas'), { width: PICCOLO, height: PICCOLO }), g = c.getContext('2d', { willReadFrequently: true }); g.drawImage(s, 0, 0, PICCOLO, PICCOLO); const d = g.getImageData(0, 0, PICCOLO, PICCOLO).data, orlo = [], conta = new Float32Array(36), seni = new Float32Array(36), coseni = new Float32Array(36); let tutto = 0, x0 = 1, x1 = 0, y0 = 1, y1 = 0;
  for (let i = 0; i < PICCOLO * PICCOLO; i++) {
    const a = d[i * 4 + 3] / 255, x = (i % PICCOLO + .5) / PICCOLO, y = (((i / PICCOLO) | 0) + .5) / PICCOLO; if (a < .3) continue; x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, y); y1 = Math.max(y1, y); if ([-4, 4, -4 * PICCOLO, 4 * PICCOLO].some((q) => !(d[i * 4 + q + 3] > 76))) orlo.push([x, y]);
    const [r, v, b] = [d[i * 4] / 255, d[i * 4 + 1] / 255, d[i * 4 + 2] / 255], M = Math.max(r, v, b), q = M - Math.min(r, v, b); tutto += a; if (!q) continue; const h = (M === r ? ((v - b) / q + 6) % 6 : M === v ? (b - r) / q + 2 : (r - v) / q + 4) / 6, w = a * (q / M) ** 3 * M * (h > .03 && h < .15 ? .45 : 1), k = Math.min(35, (h * 36) | 0); conta[k] += w; seni[k] += w * Math.sin(h * 2 * Math.PI); coseni[k] += w * Math.cos(h * 2 * Math.PI);
  }
  const tre = (l, k) => l[(k + 35) % 36] + l[k] + l[(k + 1) % 36]; let k = 0; for (let i = 1; i < 36; i++) if (tre(conta, i) > tre(conta, k)) k = i;
  const cx = (x0 + x1) / 2, cy = (y0 + y1) / 2, r = { cx, cy, orlo, raggio: Math.max(...orlo.map(([x, y]) => Math.hypot(x - cx, y - cy))), tinta: fra((Math.atan2(tre(seni, k), tre(coseni, k)) / (2 * Math.PI) + 1) % 1), vivo: tre(conta, k) / tutto }; misure.set(s.src, r); return r;
}
/** Il simbolo sulla tela di lavoro, col centro in (cx, cy) e largo `lato`: sagoma, chiaroscuro da 0 a 1 e colori. */
function leggi(s, n, cx, cy, lato) {
  const c = Object.assign(document.createElement('canvas'), { width: n, height: n }), g = c.getContext('2d', { willReadFrequently: true }); g.imageSmoothingQuality = 'high'; g.drawImage(s, cx - lato / 2, cy - lato / 2, lato, lato); const d = g.getImageData(0, 0, n, n).data, al = new Float32Array(n * n), t = new Float32Array(n * n), conta = new Uint32Array(256); let quanti = 0;
  for (let i = 0, j = 0; j < al.length; i += 4, j++) { const a = d[i + 3]; if (!a) continue; al[j] = a / 255; const l = .299 * d[i] + .587 * d[i + 1] + .114 * d[i + 2]; t[j] = l; if (a > 204) { conta[l | 0]++; quanti++; } }
  const parte = (q) => { let t = 0, i = 0; while (i < 255 && (t += conta[i]) < q * quanti) i++; return i; }, buio = parte(.06), largo = Math.max(1, parte(.96) - buio); for (let i = 0; i < t.length; i++) if (al[i]) t[i] = fra((t[i] - buio) / largo) ** .8; return { al, t, d };
}
/** Una tela grande la metà, e da quella di nuovo intera: ciò che è sfocato si calcola in piccolo, quattro volte più in fretta. */
function dimezza(a, n) { const h = n / 2, o = new Float32Array(h * h); for (let y = 0, k = 0; y < h; y++) for (let x = 0, i = 2 * y * n; x < h; x++, i += 2, k++) o[k] = (a[i] + a[i + 1] + a[i + n] + a[i + n + 1]) / 4; return o; }
function raddoppia(a, n) { const h = n / 2, o = new Float32Array(n * n), riga = new Float32Array(h + 1); for (let y = 0; y < n; y++) { const b = Math.max(0, (y - 1) >> 1) * h, c = Math.min(h - 1, (y + 1) >> 1) * h, f = y & 1 ? .25 : .75; for (let x = 0; x < h; x++) riga[x] = a[b + x] * (1 - f) + a[c + x] * f; riga[h] = riga[h - 1]; for (let x = 0, i = y * n, p = riga[0]; x < h; x++, i += 2) { const q = riga[x]; o[i] = p * .25 + q * .75; o[i + 1] = q * .75 + riga[x + 1] * .25; p = q; } } return o; }
/** Il chiaroscuro senza la grana, coi contorni ancora netti (filtro guidato da sé stesso), e com’è in media lì attorno, fino a `largo` punti. */
function piani(al, t, n, largo = 0) {
  const h = n / 2, N = h * h, w0 = dimezza(al, n), p = new Float32Array(n * n), q = new Float32Array(n * n); for (let i = 0; i < p.length; i++) { p[i] = t[i] * al[i]; q[i] = p[i] * t[i]; } const p0 = dimezza(p, n), w = sfoca(w0, h, 1.2), m = sfoca(p0, h, 1.2), v = sfoca(dimezza(q, n), h, 1.2), a = new Float32Array(N), b = new Float32Array(N);
  for (let i = 0; i < N; i++) { const k = Math.max(w[i], .02), e = m[i] / k, x = Math.max(0, v[i] / k - e * e); a[i] = x / (x + .012); b[i] = e * (1 - a[i]); } const A = raddoppia(sfoca(a, h, .6), n), u = raddoppia(sfoca(b, h, .6), n); for (let i = 0; i < u.length; i++) if (al[i] > .05) u[i] += A[i] * t[i]; if (!largo) return { u };
  const c = sfoca(w0, h, largo / 2), d = sfoca(p0, h, largo / 2); for (let i = 0; i < N; i++) d[i] /= Math.max(c[i], .05); return { u, m: raddoppia(d, n) };
}
/** I tratti scuri del disegno. */
function tratti(al, t, n) { const { u, m } = piani(al, t, n, 6.5), k = new Float32Array(n * n); for (let i = 0; i < k.length; i++) k[i] = al[i] > .3 ? fra((m[i] - u[i] - .085) * 9 + .35) : 0; return k; }
const linee = (al, t, n) => netto(tratti(al, t, n), al, n, 46, .1);
/** La sagoma senza i tratti, ripulita: niente filetti staccati lungo il contorno. */
const sagoma = (al, t, n) => { const k = tratti(al, t, n); for (let i = 0; i < k.length; i++) k[i] = al[i] * (1 - k[i]); return netto(k, al, n, 60, -.1); };
/** Le parti in luce: conta quanto un punto è più chiaro di ciò che ha attorno e, meno, quanto è chiaro. */
function luci(al, t, n, soglia, ampie = .45) { const { u, m } = piani(al, t, n, 9), k = new Float32Array(n * n); for (let i = 0; i < k.length; i++) k[i] = al[i] > .4 ? fra((u[i] - m[i] + ampie * (u[i] - .5) - soglia) * 8 + .5) : 0; return netto(k, al, n, 40); }
/** Il simbolo a sole linee: le parti chiare restano vuote, col contorno e i tratti; quelle davvero scure si riempiono, con le creste più chiare lasciate vuote. Nel dubbio, vuote. */
function aLinee(al, t, d, n) {
  const { u, m } = piani(al, t, n, 7), lume = new Float32Array(n * n), dentro = lontano(al.map((a) => 1 - a), n), o = new Float32Array(n * n); for (let i = 0; i < o.length; i++) if (al[i]) lume[i] = al[i] * (.299 * d[i * 4] + .587 * d[i * 4 + 1] + .114 * d[i * 4 + 2]) / 255;
  const mezza = dimezza(al, n), a = sfoca(mezza, n / 2, 3.2), b = sfoca(dimezza(lume, n), n / 2, 3.2); for (let i = 0; i < a.length; i++) b[i] = a[i] > .03 ? fra((BUIO - b[i] / a[i]) * 14 + .5) : 0; const pieno = raddoppia(netto(b, mezza, n / 2, 225), n);
  for (let i = 0; i < o.length; i++) { if (al[i] < .05) continue; const s = m[i] - u[i], giro = fra(3.9 - dentro[i]), vuoto = Math.max(giro, fra((s - .07) * 9 + .4)), colmo = Math.max(fra(2.4 - dentro[i]), 1 - fra((-s - .045) * 13 + .4)), p = pieno[i]; o[i] = al[i] * (vuoto + (colmo - vuoto) * p); } return netto(o, al, n, 64, .12);
}
/** Quanto le pieghe della stoffa spostano il disegno, in punti di lavoro. */
function pieghe(P, n) {
  if (P.sposta) return P.sposta; const h = n / 2, l = sfoca(dimezza(P.luce, n), h, 3), x = new Float32Array(h * h), y = new Float32Array(h * h), c = (v) => Math.max(-5, Math.min(5, v * PIEGA)); for (let b = 1; b < h - 1; b++) for (let a = 1, i = b * h + 1; a < h - 1; a++, i++) { x[i] = c(l[i + 1] - l[i - 1]); y[i] = c(l[i + h] - l[i - h]); } return P.sposta = { x: raddoppia(sfoca(x, h, 2), n), y: raddoppia(sfoca(y, h, 2), n) };
}
/** Il disegno che segue le pieghe. */
function piegato(k, P, n) { const { x: dx, y: dy } = pieghe(P, n), o = new Float32Array(n * n); for (let y = 6; y < n - 7; y++) for (let x = 6, i = y * n + 6; x < n - 7; x++, i++) { const a = x + dx[i], b = y + dy[i], u = a | 0, v = b | 0, j = v * n + u, e = a - u, f = b - v; o[i] = (k[j] * (1 - e) + k[j + 1] * e) * (1 - f) + (k[j + n] * (1 - e) + k[j + n + 1] * e) * f; } return o; }
function rilievo(al, t, n) { const d = lontano(al.map((v) => 1 - v), n), g = sfoca(t, n, 1.1), h = new Float32Array(n * n), o = new Float32Array(n * n); for (let i = 0; i < h.length; i++) h[i] = Math.min(d[i], 6) * .2 + g[i] * .9; const q = sfoca(h, n, .9); for (let y = 1; y < n - 1; y++) for (let x = 1, i = y * n + 1; x < n - 1; x++, i++) o[i] = Math.max(-1, Math.min(1, -(q[i + 1] - q[i - 1] + q[i + n] - q[i - n]) * 1.35)); return o; }

/* ---------- i colori ---------- */
/** Gli dèi il cui colore non si ricava bene dal simbolo: [tinta, quanto è carica; 1 è il solito]. */
const TINTE = { due_mani: [.55, 1], /* azzurro */ drusco: [.985, 1.5], /* ceralacca */ c_manannan: [.46, 1], /* mare */ g_poseidone: [.46, 1], sorgenti: [.48, 1], e_nefti: [.83, 1], /* ali viola */ g_dioniso: [.92, 1.1], /* uva */ e_sobek: [.34, 1], /* coccodrillo */ g_era: [.42, 1], /* pavone */ n_skadi: [.55, .6], /* neve */ nerull: [.6, .3] /* ossa e ferro */ };
const hsv = (h, s, v) => [5, 3, 1].map((n) => { const k = (n + h * 6) % 6; return v - v * s * Math.max(0, Math.min(k, 4 - k, 1)); });
/**
 * I colori delle due metà, ognuna col suo e con quello che ci si disegna sopra: esattamente quello dell’altra. Se le due stoffe sono scure o chiare uguali, `filo` è il colore
 * del contorno sottile che stacca il disegno. `dorata`: su una delle due il filo d’oro si perderebbe. Se sono proprio lo stesso colore, il disegno è più chiaro o più scuro.
 */
function coppia(D, v) {
  const esa = (q) => '#' + q.map((x) => Math.round(x).toString(16).padStart(2, '0')).join(''), l = [v.sotto || esa(D.rif.sotto), v.sopra || esa(D.rif.sopra)], su = (t) => rgb(t).map((x) => x / 255), [a, b] = l.map(oklab), luce = (a[0] + b[0]) / 2;
  const stacca = (t) => { const o = oklch(t); return daOklch(o.l > .58 ? o.l - .34 : o.l + .34, o.c, o.h); }, uguali = Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]) < .07;
  const oro = oklab(esa(ORO.map((x) => x * 255))), dorata = [a, b].some((t) => Math.hypot(t[0] - oro[0], t[1] - oro[1], t[2] - oro[2]) < .2);
  return { dorata, scure: [a, b].map((t) => t[0] < .33), sue: l.map(su), altre: uguali ? l.map((t) => su(stacca(t))) : [su(l[1]), su(l[0])], filo: !uguali && Math.abs(a[0] - b[0]) < .24 && (luce < .36 ? CHIARO : INCHIOSTRO) };
}

/* ---------- gli stili ---------- */
/** Quanto si può ingrandire il simbolo senza toccare i bordi del tabarro; `orlo` è ciò che gli sta attorno. */
function grandezza(P, M, voluta, orlo) { let z = voluta; for (; z > .86; z -= .02) if (M.orlo.every(([x, y]) => { const a = Math.round(P.cx + (x - .5) * 2 * P.raggio * z), b = Math.round(P.cy + (y - .5) * 2 * P.raggio * z); return a >= 0 && b >= 0 && a < P.n && b < P.n && P.bordo[b * P.n + a] > orlo + 1; })) break; return z; }
/**
 * Disegna un emblema. @param {HTMLImageElement} s il simbolo a colori @param {object} abito lo strato dell’abito @param {object} D i suoi dati in indice.json @param {{emblema:string, sopra?:string, sotto?:string}} v
 * `v.grandezza` rimpicciolisce tutto; oltre 100 i tondi restano del loro posto e cresce solo il simbolo che hanno dentro
 * @returns {{c:HTMLCanvasElement, x:number, y:number, l:number}} la tela e dove va, nei punti dell’abito
 */
export function emblema(s, abito, D, v) {
  const grande = v.grandezza / 100, k0 = Math.min(1, grande), P = piazza(abito, D, larga(v.grandezza)), M = misura(s), n = P.n * Q, N = n * n, T = { x: P.tondo.x * Q, y: P.tondo.y * Q, r: P.tondo.r * Q * k0 }, stile = v.emblema, o = new Float32Array(N * 4);
  /** Mette un colore sopra ciò che c’è già in un punto. */
  const metti = (i, a, c) => { if (a <= 0) return; const k = i * 4, q = 1 - a; o[k] = o[k] * q + c[0] * a; o[k + 1] = o[k + 1] * q + c[1] * a; o[k + 2] = o[k + 2] * q + c[2] * a; o[k + 3] = o[k + 3] * q + a; };
  const libero = (voluta, orlo) => leggi(s, n, P.cx * Q, P.cy * Q, 2 * P.raggio * Q * grandezza(P, M, voluta, orlo / Q) * grande), neltondo = (quanto, orlo) => { const lato = Math.min(T.r * quanto / M.raggio, 2 * P.raggio * Q * 1.1 * k0) * Math.max(1, grande), r = leggi(s, n, T.x - (M.cx - .5) * lato, T.y - (M.cy - .5) * lato, lato); if (grande > 1) for (let i = 0; i < N; i++) if (r.al[i]) r.al[i] *= fra(T.r - orlo - dal(i)); return r; }, dal = (i) => { const x = i % n + .5 - T.x, y = ((i / n) | 0) + .5 - T.y; return Math.sqrt(x * x + y * y); };
  const C = DI_STOFFA.includes(stile) && coppia(D, v), q = [0, 0, 0];
  /** Il colore di una stoffa in un punto, con le sue pieghe; `l`: i colori della metà sinistra e della destra. */
  const stoffa = (l, i) => { const sx = P.lato[i], dx = 1 - sx, f = P.luce[i], scuro = Math.min(1, f), chiaro = f > 1 ? (f - 1) * .55 : 0; for (let j = 0; j < 3; j++) { const c = (l[0][j] * sx + l[1][j] * dx) * scuro; q[j] = c + (1 - c) * chiaro; } return q; };
  // il colore del dio: quello scritto in TINTE o quello del simbolo; chi è quasi grigio prende una luce d’argento
  const suo = TINTE[s.src.match(/([^/]+)\.\w+(?:\?.*)?$/)?.[1]], grigio = M.vivo < (M.tinta < .17 || M.tinta > .95 ? .02 : .004), [h, forte] = suo || (grigio ? [.6, .3] : [M.tinta, 1]), accesa = hsv(h, .5 * forte, 1), cupa = hsv(h, Math.min(1, .9 * forte), .62);
  /** Il contorno sottile attorno a un disegno, se le due stoffe si somigliano. */
  const contorna = (k, dove = () => true) => { if (!C.filo) return; const d = lontano(k, n); for (let i = 0; i < N; i++) if (d[i] < 3.4 && dove(i)) metti(i, fra(2.4 - d[i]), C.filo); };
  /** Come «nero e oro», ma con uno dei due colori della stoffa al posto dell’oro; sulle stoffe quasi nere i tratti sono chiari. */
  const dueTinte = (quale) => { const { al, t } = libero(1.25, 5), k = luci(al, t, n, -.02), d = lontano(al, n), l = [C.sue[quale], C.sue[quale]], tratto = C.scure[quale] ? CHIARO : NERO; for (let i = 0; i < N; i++) { if (d[i] > 7) continue; metti(i, fra(5.2 - d[i]), stoffa(l, i)); metti(i, fra(2.6 - d[i]), tratto); metti(i, al[i] * k[i], stoffa(l, i)); } };
  const S = { /* ogni stile riempie `o` */
    linee() { const { al, t, d } = libero(1.25, 3), k = piegato(aLinee(al, t, d, n), P, n); contorna(k); for (let i = 0; i < N; i++) if (k[i]) metti(i, k[i], stoffa(C.altre, i)); },
    tondo() {
      const { al, t } = neltondo(.9, 13), k = sagoma(al, t, n), R = T.r - 3.4; for (let i = 0; i < N; i++) { const r = dal(i); if (r > T.r + 1) continue; metti(i, fra(T.r - r + .5), ORO); metti(i, fra(R + 1 - r), NERO); if (r < R) metti(i, fra(R - r), stoffa(C.altre, i)); } contorna(k, (i) => dal(i) < R); for (let i = 0; i < N; i++) { const r = dal(i); if (r > T.r + 1) continue; const a = Math.max(fra(1.6 - Math.abs(r - R + 7 * k0)), k[i]); if (a) metti(i, a, stoffa(C.sue, i)); }
    },
    tinto() { const { al, t } = libero(1.25, 1), k = sagoma(al, t, n); contorna(k); for (let i = 0; i < N; i++) if (k[i]) metti(i, k[i], stoffa(C.altre, i)); },
    filo() { const { al, t } = libero(1.25, C.dorata ? 6 : 4), k = sagoma(al, t, n), d = lontano(al, n), e = C.dorata && lontano(k, n); for (let i = 0; i < N; i++) { if (d[i] > 8) continue; if (e) metti(i, fra(6.2 - d[i]), INCHIOSTRO); metti(i, fra(4.2 - d[i]), ORO); if (e) metti(i, fra(2 - e[i]), INCHIOSTRO); if (k[i]) metti(i, k[i], stoffa(C.altre, i)); } },
    neroro() {
      const { al, t } = libero(1.25, 5), k = luci(al, t, n, .05), d = lontano(al, n); let su = N, giu = 0; for (let i = 0; i < N; i++) if (al[i] > .5) { su = Math.min(su, i); giu = i; } su = (su / n) | 0; giu = (giu / n) | 0;
      for (let i = 0; i < N; i++) { if (d[i] > 7) continue; metti(i, fra(5.2 - d[i]), ORO); metti(i, fra(1.8 - d[i]), NERO); const c = 3 * ((255 * (.95 - .4 * (((i / n) | 0) - su) / (giu - su))) | 0); metti(i, al[i] * k[i], DORATA.subarray(c, c + 3)); }
    },
    brace() { dueTinte(1); },
    rune() {
      const { al, t } = neltondo(.77, 29), k = luci(al, t, n, -.02), d = lontano(al, n), R = T.r - 3; for (let i = 0; i < N; i++) {
        const r = dal(i); if (r > T.r + 1) continue; metti(i, fra(T.r - r + .5), ORO); metti(i, fra(R - r), NERO); metti(i, .8 * fra(1.1 - Math.abs(r - R + 23 * k0)), accesa); metti(i, k[i], accesa); metti(i, .9 * fra(1.9 - d[i]) * (1 - al[i]), accesa);
        const y = (r - (R - 12 * k0)) / (7.5 * k0); if (Math.abs(y) > 1.2) continue; const g = (Math.atan2(((i / n) | 0) + .5 - T.y, i % n + .5 - T.x) / (2 * Math.PI) * 22 + 22) % 22, z = g | 0, x = ((g - z) * 2 - 1) * .95, [a, b, c] = [0, 1, 2].map((j) => RUNE[z * 3 + j] / 100), tratto = (ax, ay, bx, by) => { const u = fra(((x - ax) * (bx - ax) + (y - ay) * (by - ay)) / ((bx - ax) ** 2 + (by - ay) ** 2)); return Math.hypot(x - ax - u * (bx - ax), y - ay - u * (by - ay)); };
        metti(i, .9 * fra(2.3 - 8 * Math.min(tratto(a, -.9, b, 0), tratto(b, 0, c, .9), tratto(-.45, -.9, -.45, .9))), accesa);
      }
    },
    smalto() { dueTinte(0); },
    stelle() {
      const { al, t } = neltondo(.84, 7), ln = linee(al, t, n), d = lontano(al, n), e = lontano(al.map((a) => 1 - a), n), R = T.r - 3, sorte = caso(7), l = hsv(h, .3 * forte, 1), onda = Float32Array.from({ length: n }, (_, x) => Math.sin(x / 47)), bordo = [];
      for (let i = 0; i < N; i++) { const r = dal(i); if (r > T.r + 1) continue; const x = i % n, y = (i / n) | 0, q = .5 + .25 * (Math.sin(x / 31 + 2 * onda[y]) + Math.sin(y / 37 + 1.7 * onda[x])); metti(i, fra(T.r - r + .5), ORO); metti(i, fra(R - r), [.035 + .065 * q, .05 + .11 * q, .13 + .23 * q]); metti(i, al[i] * .1, l); metti(i, .62 * al[i] * ln[i], l); const b = al[i] > .5 ? e[i] : d[i]; metti(i, .9 * fra(1.9 - b), l); if (al[i] > .5 && e[i] <= 1.5) bordo.push(i); }
      const stella = (x, y, r, raggi) => { const m = Math.ceil(Math.max(r, raggi)) + 1; for (let b = Math.max(0, Math.floor(y - m)); b <= Math.min(n - 1, y + m); b++) for (let a = Math.max(0, Math.floor(x - m)); a <= Math.min(n - 1, x + m); a++) { const p = Math.hypot(a - x, b - y); metti(b * n + a, Math.max(fra(r + .5 - p), raggi ? fra(1.3 - Math.min(Math.abs(a - x), Math.abs(b - y))) * fra(1 - p / raggi) : 0), STELLA); } };
      for (let i = 0; i < 46; i++) { const a = sorte() * 7, r = Math.sqrt(sorte()) * (R - 7), x = T.x + r * Math.cos(a), y = T.y + r * Math.sin(a); if (d[(y | 0) * n + (x | 0)] > 4) stella(x, y, .4 + .6 * sorte(), 0); }
      const messe = []; for (let j = bordo.length - 1; j > 0; j--) { const k = (sorte() * (j + 1)) | 0; [bordo[j], bordo[k]] = [bordo[k], bordo[j]]; } for (const i of bordo) { const x = i % n, y = (i / n) | 0; if (messe.every(([a, b]) => Math.hypot(a - x, b - y) > 23)) { messe.push([x, y]); stella(x, y, 2.6, 9); } }
    },
    vetrata() {
      const { al, t, d: c } = libero(1.15, 6), passo = 19, G = Math.ceil(n / passo), sorte = caso(3), px = Float32Array.from({ length: G * G }, (_, k) => (k % G + .1 + .8 * sorte()) * passo), py = Float32Array.from({ length: G * G }, (_, k) => (((k / G) | 0) + .1 + .8 * sorte()) * passo), pezzo = new Uint16Array(N), filo = new Float32Array(N), somme = new Float32Array(G * G * 4), ln = linee(al, t, n), d = lontano(al, n), ampia = raddoppia(sfoca(dimezza(t, n), n / 2, 2.2), n);
      for (let i = 0; i < N; i++) { if (!al[i]) continue; const x = i % n, y = (i / n) | 0, gx = (x / passo) | 0, gy = (y / passo) | 0; let a = 1e9, b = 1e9, k = 0; for (let v = Math.max(0, gy - 2); v <= Math.min(G - 1, gy + 2); v++) for (let u = Math.max(0, gx - 2); u <= Math.min(G - 1, gx + 2); u++) { const q = v * G + u, e = (px[q] - x) ** 2 + (py[q] - y) ** 2; if (e < a) { b = a; a = e; k = q; } else if (e < b) b = e; } pezzo[i] = k; filo[i] = Math.sqrt(b) - Math.sqrt(a); const w = al[i] * (1 - .9 * ln[i]); for (let j = 0; j < 3; j++) somme[k * 4 + j] += w * c[i * 4 + j] / 255; somme[k * 4 + 3] += w; }
      for (let i = 0; i < N; i++) { if (d[i] > 8) continue; metti(i, fra(6.5 - d[i]), INCHIOSTRO); if (!al[i]) continue; const k = pezzo[i] * 4, w = somme[k + 3] || 1, q = [somme[k] / w, somme[k + 1] / w, somme[k + 2] / w], m = .299 * q[0] + .587 * q[1] + .114 * q[2], f = .82 + .4 * ampia[i]; metti(i, al[i], q.map((x) => fra(((m + (x - m) * 1.1) * 1.3 + .07) * f))); metti(i, al[i] * Math.max(.9 * ln[i], .8 * fra(1.9 - filo[i])), INCHIOSTRO); }
    },
    argento() { const { al, t } = libero(1.15, 5), { u } = piani(al, t, n), e = rilievo(al, u, n), d = lontano(al, n); for (let i = 0; i < N; i++) { if (d[i] > 7) continue; metti(i, fra(5.6 - d[i]), INCHIOSTRO); const c = (255 * fra(u[i] * .9 + .05)) | 0, f = 1 + .22 * e[i]; metti(i, al[i], [fra(ARGENTATA[c * 3] * f), fra(ARGENTATA[c * 3 + 1] * f), fra(ARGENTATA[c * 3 + 2] * f)]); } },
  }; S[stile]();
  const c = Object.assign(document.createElement('canvas'), { width: n, height: n }), g = c.getContext('2d'), m = g.createImageData(n, n); for (let i = 0; i < N * 4; i += 4) { const a = o[i + 3]; if (!a) continue; for (let j = 0; j < 3; j++) m.data[i + j] = 255 * o[i + j] / a + .5; m.data[i + 3] = 255 * a + .5; } g.putImageData(m, 0, 0); return { c, x: P.x0, y: P.y0, l: P.n };
}
