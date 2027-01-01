// Il disegno dell’aspetto: strati ricolorati, pezzi messi coi punti di riferimento, deformazioni e segni in SVG. Tutto su canvas, senza rete oltre ai file di img/aspetto.
// Ogni strato è <nome>.webp (colori) più <nome>-z.png (codice della zona).
import { daOklch, oklch, rgb } from './aspetto-colori.js';
import { DI_STOFFA, emblema, ritaglio } from './aspetto-emblemi.js';
import { disegnoDivinita } from './poteri.js';
export const CARTELLA = './img/aspetto/'; const LATO = 512, GRIGIO = 170, LW = 720, LH = 900, OX = 104, OY = 74; // la testa (512×512) sta in una tela più grande, con lo spazio per chiome e corna
const PELLE = 1, CAPELLO = 2, SOPRA = 3, SOTTO = 4, OCCHIO = 5, CIGLIO = 6, BIANCO = 7, CORNO = 8, LABBRO = 9, OMBRA = 15, SOTTO2 = 16, VIA = 255, CODICI = { sguardo: 10, ciglia: 11, naso: 12, bocca: 13, rughe: 14 };
const tela = (w, h) => { const c = document.createElement('canvas'); c.width = w; c.height = h; return c; }, penna = (c) => c.getContext('2d', { willReadFrequently: true });
const luceDi = ([r, g, b]) => .299 * r + .587 * g + .114 * b, tra = (v, a, b) => Math.max(a, Math.min(b, v)), liscio = (t) => ((t = tra(t, 0, 1)), t * t * (3 - 2 * t)), campana = (d, s) => Math.exp(-(d * d) / (2 * s * s));
const ricorda = (m, k, v, quanti = 6) => { if (m.size >= quanti) m.delete(m.keys().next().value); m.set(k, v); return v; };
/** Una memoria con un tetto in MB (metà su chi ne ha poca): oltre, esce ciò che non si usa da più tempo. */
export function memoria(mb) {
  const tetto = mb * 1048576 * ((navigator.deviceMemory || 8) <= 4 || matchMedia('(pointer:coarse)').matches ? .5 : 1), m = new Map(); let peso = 0;
  return { peso: () => peso, prendi(k) { const x = m.get(k); if (x) { m.delete(k); m.set(k, x); } return x?.v; }, metti(k, v, quanto = v.width * v.height * 4) { const era = m.get(k); if (era) peso -= era.quanto; m.delete(k); m.set(k, { v, quanto }); peso += quanto; for (const [n, x] of m) { if (peso <= tetto || n === k) break; peso -= x.quanto; m.delete(n); } return v; }, togli(k) { peso -= m.get(k)?.quanto || 0; m.delete(k); } };
}
const tinte = memoria(48), strati = memoria(96), teste = memoria(24);

/* ---------- file ---------- */
const testi = new Map(), disegnini = new Map();
const apri = (src) => new Promise((ok) => { const i = new Image(); i.onload = () => ok(i); i.onerror = () => ok(null); i.src = src; });
/** Uno strato: i suoi colori e le sue zone. Null se manca uno dei due file: chi lo chiede ne fa a meno. */
export function strato(nome) {
  const gia = strati.prendi(nome); if (gia) return gia;
  const p = Promise.all([apri(CARTELLA + nome + '.webp'), apri(CARTELLA + nome + '-z.png')]).then(([i, z]) => {
    if (!i || !z || i.naturalWidth !== z.naturalWidth || i.naturalHeight !== z.naturalHeight) { strati.togli(nome); return null; }
    const punti = (x) => { const g = penna(tela(x.naturalWidth, x.naturalHeight)); g.drawImage(x, 0, 0); return g.getImageData(0, 0, x.naturalWidth, x.naturalHeight); }, q = punti(i), codici = punti(z).data, zone = new Uint8Array(q.width * q.height); for (let k = 0; k < zone.length; k++) zone[k] = codici[k * 4];
    strati.metti(nome, p, zone.length * 5); return { nome, w: q.width, h: q.height, dati: q.data, zone };
  });
  return strati.metti(nome, p, 0);
}
/** Un segno in SVG coi colori scelti. */
function segno(file, colori) {
  const k = file + colori.join(); if (disegnini.has(k)) return disegnini.get(k); if (!testi.has(file)) testi.set(file, fetch(CARTELLA + 'segni/' + file).then((r) => (r.ok ? r.text() : null)).catch(() => null));
  return ricorda(disegnini, k, testi.get(file).then(async (t) => {
    if (!t) { testi.delete(file); return null; } t = t.replace(/var\(--c([12]),(#[0-9a-f]{3,6})\)/gi, (_, n, poi) => colori[n - 1] || poi); const [, w, h] = /viewBox="0 0 (\d+) (\d+)"/.exec(t) || [0, 1000, 1000]; if (!/^<svg[^>]* width=/.test(t)) t = t.replace('<svg', `<svg width="${w}" height="${h}"`);
    const immagine = (x) => apri('data:image/svg+xml;charset=utf-8,' + encodeURIComponent(x)), labbra = /<path[^>]* d="M(\d+) (\d+)[^"]*"[^>]*\/>/g; let rossetto = null; // il rossetto è a parte, perché segue la bocca
    const senza = t.replace(labbra, (p, x, y) => (y > 670 && y < 730 && x > 420 && x < 580 && /fill="(?!none)/.test(p) && file.startsWith('trucco') ? ((rossetto = p), '') : p)); return { i: await immagine(senza), bocca: rossetto && await immagine(t.slice(0, t.indexOf('>') + 1) + rossetto + '</svg>'), w: +w, h: +h };
  }), 60);
}

/* ---------- colore ---------- */
/** Ricolora le zone date: {codice: {tinta, rif, canali, poi}}. La luce di ogni punto resta quella del disegno, così ombre e inchiostro si conservano; `canali` tiene anche le sfumature, come il rosa delle labbra. `mescola(k)` dà quanta seconda tinta va in un punto. */
function tingi(s, colori, chiave, poi) {
  chiave = s.nome + '|' + chiave; const gia = tinte.prendi(chiave); if (gia) return gia; const c = tela(s.w, s.h), g = penna(c), q = g.createImageData(s.w, s.h), o = q.data, d = s.dati, z = s.zone, tab = [];
  const tavola = (tinta, rif, canali) => rgb(tinta).map((v, i) => { const l = new Uint8ClampedArray(256); for (let x = 0; x < 256; x++) { const f = x / Math.max(canali ? rif[i] : luceDi(rif), 24); l[x] = f <= 1 ? v * f : v + (255 - v) * Math.min(1, (f - 1) * .55); } return l; });
  for (const [cod, { tinta, rif, canali, seconda, mescola }] of Object.entries(colori)) tab[cod] = { t: tavola(tinta, rif, canali), t2: seconda && tavola(seconda, rif, false), mescola, canali, T: rgb(tinta), luce: luceDi(rif), soglia: .5 * luceDi(rif) };
  for (let k = 0, i = 0; k < z.length; k++, i += 4) {
    const a = d[i + 3]; if (!a) continue; const m = tab[z[k]]; o[i + 3] = a; if (!m) { o[i] = d[i]; o[i + 1] = d[i + 1]; o[i + 2] = d[i + 2]; continue; }
    const y = (d[i] * 77 + d[i + 1] * 150 + d[i + 2] * 29) >> 8;
    if (m.canali && y > m.soglia) { o[i] = m.t[0][d[i]]; o[i + 1] = m.t[1][d[i + 1]]; o[i + 2] = m.t[2][d[i + 2]]; } else if (m.canali) { const f = y / m.luce; o[i] = m.T[0] * f; o[i + 1] = m.T[1] * f; o[i + 2] = m.T[2] * f; } // nell’inchiostro conta solo la luce: le sue sfumature sono rumore
    else { const f = m.t2 ? m.mescola(k % s.w, (k / s.w) | 0) : 0; for (let j = 0; j < 3; j++) o[i + j] = f ? m.t[j][y] * (1 - f) + m.t2[j][y] * f : m.t[j][y]; }
  }
  poi?.(o); g.putImageData(q, 0, 0); return tinte.metti(chiave, c);
}
/** Una maschera di certe zone, piena o data da una funzione. */
function maschera(s, chiave, vale) { const c = tela(s.w, s.h), g = penna(c), q = g.createImageData(s.w, s.h); for (let k = 0; k < s.zone.length; k++) q.data[k * 4 + 3] = vale(s.zone[k], k); g.putImageData(q, 0, 0); (s.maschere ||= new Map()).set(chiave, c); return c; }
const fissa = (s, chiave, vale) => s.maschere?.get(chiave) || maschera(s, chiave, vale);
/** Sopracciglia: dove c’era l’inchiostro va il colore dei capelli, più scuro. */
const ciglia = (s, rif, pelle, tinta) => (o) => { const P = rgb(pelle), T = rgb(tinta).map((v) => v * .58), L = luceDi(rif); for (let k = 0, i = 0; k < s.zone.length; k++, i += 4) if (s.zone[k] === CIGLIO) { const f = tra(1.12 - luceDi([s.dati[i], s.dati[i + 1], s.dati[i + 2]]) / L, 0, 1); for (let j = 0; j < 3; j++) o[i + j] = P[j] * (1 - f) + T[j] * f; } };
/** Le labbra di chi non le tinge: la sua pelle, un po’ più scura e, se è una pelle calda, più rosa. */
const labbraDi = (pelle) => { const { l, c, h } = oklch(pelle); return h < 95 || h > 340 ? daOklch(l * .85, Math.min(.11, c + .02), 34) : daOklch(l * .82, c * .9, h); }, ombraDi = (pelle) => { const { l, c, h } = oklch(pelle); return daOklch(l * .8, c * 1.12, h < 95 || h > 340 ? (h + 720 - 14) % 360 : h); };
/** Occhi: iride, pupilla, fondo e luce. `occhi` e `riquadro` nei punti dello strato. */
const sguardo = (s, occhi, [x0, y0], v, pieni) => (o) => {
  if (v.sclera) { const S = rgb(v.sclera); for (let k = 0, i = 0; k < s.zone.length; k++, i += 4) if (s.zone[k] === BIANCO) { const f = Math.min(1, luceDi([s.dati[i], s.dati[i + 1], s.dati[i + 2]]) / 245); for (let j = 0; j < 3; j++) o[i + j] = S[j] * f; } }
  if (pieni && v.pupille === 'normali') { // occhi di un colore solo, o con la loro pupilla: conta la luce del disegno
    const mezzo = (occhi[0][0] + occhi[1][0]) / 2 - x0; for (let k = 0, i = 0; k < s.zone.length; k++, i += 4) if (s.zone[k] === OCCHIO) { const T = rgb(k % s.w > mezzo && v.destro ? v.destro : v.occhi), f = luceDi([s.dati[i], s.dati[i + 1], s.dati[i + 2]]) / pieni; for (let j = 0; j < 3; j++) o[i + j] = f <= 1 ? T[j] * f : T[j] + (255 - T[j]) * Math.min(1, (f - 1) * 1.4); } return;
  }
  if (pieni) { const S = rgb(v.sclera || '#f4f0ea'); for (let k = 0, i = 0; k < s.zone.length; k++, i += 4) if (s.zone[k] === OCCHIO) { const f = Math.min(1, luceDi([s.dati[i], s.dati[i + 1], s.dati[i + 2]]) / pieni); for (let j = 0; j < 3; j++) o[i + j] = S[j] * f; } }
  occhi.forEach(([cx, cy, r], n) => {
    const T = rgb(n && v.destro ? v.destro : v.occhi), chiaro = luceDi(T), R = r * 1.06;
    for (let y = Math.floor(cy - r - 3); y <= cy + r + 3; y++) for (let x = Math.floor(cx - r - 3); x <= cx + r + 3; x++) {
      const px = x - Math.round(x0), py = y - Math.round(y0), k = py * s.w + px; if (px < 0 || py < 0 || px >= s.w || py >= s.h || s.zone[k] !== OCCHIO) continue; const i = k * 4, l = (s.dati[i] + s.dati[i + 1] + s.dati[i + 2]) / 3, dx = (x - cx) / R, dy = (y - cy) / R, d = Math.hypot(dx, dy);
      if (l > 188 && d < .62 && v.pupille !== 'luminose' && !pieni) continue; if (pieni && d > 1) continue; // il riflesso resta
      const pup = v.pupille === 'assenti' || v.pupille === 'luminose' ? 0 : 1 - liscio((v.pupille === 'verticali' ? Math.hypot(dx / .2, dy / .86) : d / .46) * 4 - 3.4), bordo = 1 - liscio((d - .8) / .2), su = (dy < -.15 ? .74 : dy > .25 ? 1.2 : 1) * (chiaro < 60 ? 1.25 : 1), brilla = v.pupille === 'luminose' ? 1 - liscio(d / .8) : 0;
      for (let j = 0; j < 3; j++) { let c = Math.min(255, T[j] * su) * (.28 + .72 * bordo); c = c * (1 - pup) + 16 * pup; if (brilla) c += (255 - c) * brilla * .8; o[i + j] = c; }
    }
  });
};
/** Rumore morbido, sempre uguale a parità di seme. */
const sorte = (x, y) => { const t = Math.sin(x * 127.1 + y * 311.7) * 43758.5453; return t - Math.floor(t); }, onde = (x, y) => { const a = Math.floor(x), b = Math.floor(y), u = liscio(x - a), v = liscio(y - b); return (sorte(a, b) * (1 - u) + sorte(a + 1, b) * u) * (1 - v) + (sorte(a, b + 1) * (1 - u) + sorte(a + 1, b + 1) * u) * v; };
/** Ciocche lungo il verso dei capelli: il verso si legge dalle righe d’inchiostro, e un rumore a macchie si stira lungo quello. Dà un numero da 0 a 1 per ogni punto, spartito in parti uguali. */
function correnti(s, w, grana) {
  const versi = (s.versi ||= new Map()); if (versi.has(grana)) return versi.get(grana); const Q = 4, W = Math.ceil(s.w / Q) + 1, H = Math.ceil(s.h / Q) + 1, luce = new Float32Array(W * H).fill(-1), pelo = new Uint8Array(W * H); let somma = 0, quanti = 0;
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) { let l = 0, m = 0; for (let b = 0; b < Q; b++) for (let a = 0; a < Q; a++) { const px = x * Q + a, py = y * Q + b, k = py * s.w + px; if (px < s.w && py < s.h && s.zone[k] === CAPELLO && s.dati[k * 4 + 3] > 128) { l += s.dati[k * 4 + 1]; m++; } } if (m) { luce[y * W + x] = l / m; pelo[y * W + x] = 1; somma += l / m; quanti++; } }
  const media = somma / Math.max(1, quanti); for (let k = 0; k < luce.length; k++) if (luce[k] < 0) luce[k] = media; let a = new Float32Array(W * H), b = new Float32Array(W * H), c = new Float32Array(W * H);
  for (let y = 1; y < H - 1; y++) for (let x = 1; x < W - 1; x++) { const k = y * W + x, gx = luce[k + 1] - luce[k - 1], gy = luce[k + W] - luce[k - W]; a[k] = gx * gx; b[k] = gx * gy; c[k] = gy * gy; }
  const sfuma = (m) => { for (const passo of [1, W, 1, W]) { const o = new Float32Array(m.length); for (let k = 3 * W; k < m.length - 3 * W; k++) { let t = 0; for (let d = -3; d <= 3; d++) t += m[k + d * passo]; o[k] = t / 7; } m = o; } return m; }; a = sfuma(a); b = sfuma(b); c = sfuma(c);
  const dx = new Float32Array(W * H), dy = new Float32Array(W * H); for (let k = 0; k < dx.length; k++) { const t = .5 * Math.atan2(2 * b[k], a[k] - c[k]) + Math.PI / 2; dx[k] = Math.cos(t); dy[k] = Math.sin(t); }
  const v = new Float32Array(W * H), N = Math.round(.42 * w / Q), g = grana * w / Q;
  for (let k = 0; k < v.length; k++) if (pelo[k]) { let t = 0, m = 0; for (const verso of [1, -1]) { let x = k % W, y = (k / W) | 0, ox = dx[k] * verso, oy = dy[k] * verso; for (let n = 0; n < N; n++) { const q = Math.round(y) * W + Math.round(x); if (!pelo[q]) break; t += onde(x / g + 11, y / g + 5); m++; const segno = dx[q] * ox + dy[q] * oy < 0 ? -1 : 1; ox = dx[q] * segno; oy = dy[q] * segno; x += ox; y += oy; if (x < 0 || y < 0 || x > W - 1 || y > H - 1) break; } } v[k] = t / Math.max(1, m); }
  const liscia = v.slice(); for (let y = 1; y < H - 1; y++) for (let x = 1; x < W - 1; x++) { const k = y * W + x; if (!pelo[k]) continue; let t = 0, m = 0; for (const d of [-W - 1, -W, 1 - W, -1, 0, 1, W - 1, W, W + 1]) if (pelo[k + d]) { t += v[k + d]; m++; } liscia[k] = t / m; } v.set(liscia);
  const ordine = [...v.keys()].filter((k) => pelo[k]).sort((p, q) => v[p] - v[q]); ordine.forEach((k, n) => { v[k] = n / ordine.length; });
  const f = (x, y) => { const i = Math.min(W - 2, (x / Q) | 0), j = Math.min(H - 2, (y / Q) | 0), e = x / Q - i, f = y / Q - j, k = j * W + i; return (v[k] * (1 - e) + v[k + 1] * e) * (1 - f) + (v[k + W] * (1 - e) + v[k + W + 1] * e) * f; }; versi.set(grana, f); return f;
}
/** L’ultima riga con dei peli. */
const fondoDi = (s) => { if (!s.fondo) for (let k = s.zone.length - 1; k >= 0; k--) if (s.zone[k] === CAPELLO && s.dati[k * 4 + 3] > 128) { s.fondo = (k / s.w) | 0; break; } return s.fondo || s.h; };
/** Dove va la seconda tinta di una chioma o di una barba. */
function mescole(v, P, s) {
  const cima = P.cima?.[1] ?? P.bocca[1] - 40, w = P.dx[0] - P.sx[0], cx = (P.dx[0] + P.sx[0]) / 2, lunghi = fondoDi(s) - cima, lato = (x) => (x - cx) / w, mossa = (y) => .025 * Math.sin(y / (.16 * w)), una = (d) => liscio((.085 - Math.abs(d)) * 26); // le ciocche seguono un’onda leggera, non una riga dritta
  switch (v.seconda) {
    case 'ciocche': { const f = correnti(s, w, .14); return (x, y) => liscio((f(x, y) - .66) * 12 + .5); }
    case 'riflessi': { const f = correnti(s, w, .085); return (x, y) => .8 * liscio((f(x, y) - .7) * 9 + .5); }
    case 'punte': { const da = Math.min(1.05 * w, .6 * lunghi), quanto = Math.min(.3 * w, .25 * lunghi); return (x, y) => liscio((y - cima - da + .4 * quanto * onde(x / 9, 3)) / quanto); }
    case 'sfumatura': { const quanto = Math.min(1.25 * w, lunghi); return (x, y) => liscio((y - cima) / quanto); }
    case 'radici': return (x, y) => 1 - liscio((y - cima - .16 * w + .14 * w * onde(x / 9, 5)) / (.3 * w));
    case 'meta': return (x, y) => liscio(lato(x) * 28 + .5 + 8 * mossa(y));
    case 'ciocca': return P.cima && ((x, y) => una(lato(x) - .27 + mossa(y)));
    case 'viso': return P.cima && ((x, y) => una(Math.abs(lato(x)) - .4 + mossa(y)) * liscio((y - cima - .12 * w) / (.2 * w)));
  }
}
const canute = (P) => { const w = P.dx[0] - P.sx[0], cx = (P.dx[0] + P.sx[0]) / 2, y = P.sx[1]; return { parziali: (px, py) => liscio((Math.abs(px - cx) / w - .3) * 7) * liscio(1 - Math.abs(py - y + .1 * w) / (.75 * w)) * (.45 + .55 * onde(px / 5, py / 40)), completi: (px, py) => .72 + .28 * onde(px / 6, py / 60) }; };
const mischia = (a, b, f) => '#' + rgb(a).map((v, i) => Math.round(v + (rgb(b)[i] - v) * f).toString(16).padStart(2, '0')).join('');

/* ---------- forme ---------- */
const PASSO = 8;
/** Applica uno spostamento a una tela, anche se ne tiene solo una parte rimpicciolita (`parte`). `sposta(x, y)` dice di quanto si muove un punto: si calcola su una griglia larga, si inverte e si legge il colore di partenza fra quattro punti vicini. */
function deforma(c, sposta, [X0, Y0, X1, Y1]) {
  const { x: px, y: py, q: qq } = c.parte, passo = PASSO / qq; X0 = (X0 - px) * qq; X1 = (X1 - px) * qq; Y0 = (Y0 - py) * qq; Y1 = (Y1 - py) * qq;
  const W = c.width, H = c.height; X0 = Math.max(0, X0 | 0); Y0 = Math.max(0, Y0 | 0); X1 = Math.min(W, Math.ceil(X1)); Y1 = Math.min(H, Math.ceil(Y1)); const w = X1 - X0, h = Y1 - Y0; if (w < 1 || h < 1) return; const nx = Math.ceil(w / PASSO) + 1, ny = Math.ceil(h / PASSO) + 1, gx = new Float32Array(nx * ny), gy = new Float32Array(nx * ny);
  for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) { const x = px + X0 / qq + i * passo, y = py + Y0 / qq + j * passo; let d = sposta(x, y); d = sposta(x - d[0], y - d[1]); d = sposta(x - d[0], y - d[1]); gx[j * nx + i] = d[0] * qq; gy[j * nx + i] = d[1] * qq; }
  const g = penna(c), S = g.getImageData(X0, Y0, w, h), F = g.createImageData(w, h), a = new Uint32Array(S.data.buffer), s = S.data, o = F.data, ou = new Uint32Array(o.buffer);
  for (let y = 0; y < h; y++) {
    const j = (y / PASSO) | 0, v = y / PASSO - j;
    for (let i = 0; i < nx - 1; i++) {
      const p = j * nx + i, l = gx[p] * (1 - v) + gx[p + nx] * v, r = gx[p + 1] * (1 - v) + gx[p + nx + 1] * v, t = gy[p] * (1 - v) + gy[p + nx] * v, b = gy[p + 1] * (1 - v) + gy[p + nx + 1] * v, da = i * PASSO, fine = Math.min(w, da + PASSO), pari = Math.abs(l) + Math.abs(r) + Math.abs(t) + Math.abs(b) < .02;
      for (let x = da; x < fine; x++) {
        const q = y * w + x; if (pari) { ou[q] = a[q]; continue; } const u = (x - da) / PASSO, fx = x - (l + (r - l) * u), fy = y - (t + (b - t) * u), ix = Math.floor(fx), iy = Math.floor(fy); if (ix < 0 || iy < 0 || ix >= w - 1 || iy >= h - 1) continue;
        const k = iy * w + ix; if (!(a[k] | a[k + 1] | a[k + w] | a[k + w + 1])) continue; const e = fx - ix, f = fy - iy, k0 = k * 4, k1 = k0 + 4, k2 = k0 + w * 4, k3 = k2 + 4, a0 = (1 - e) * (1 - f) * s[k0 + 3], a1 = e * (1 - f) * s[k1 + 3], a2 = (1 - e) * f * s[k2 + 3], a3 = e * f * s[k3 + 3], A = a0 + a1 + a2 + a3; if (A < .5) continue; const n = q * 4;
        o[n] = (s[k0] * a0 + s[k1] * a1 + s[k2] * a2 + s[k3] * a3) / A; o[n + 1] = (s[k0 + 1] * a0 + s[k1 + 1] * a1 + s[k2 + 1] * a2 + s[k3 + 1] * a3) / A; o[n + 2] = (s[k0 + 2] * a0 + s[k1 + 2] * a1 + s[k2 + 2] * a2 + s[k3 + 2] * a3) / A; o[n + 3] = A;
      }
    }
  }
  g.putImageData(F, X0, Y0);
}
/** Le misure del viso che servono alle forme, nella tela grande. */
function misure(P) {
  const m = ([x, y]) => [x + OX, y + OY], [e, f] = P.occhi.map(m), u = f[0] - e[0], cx = P.cima[0] + OX, ey = (e[1] + f[1]) / 2, my = P.mento[1] + OY, by = P.bocca[1] + OY, top = P.cima[1] + OY, hw = (P.dx[0] - P.sx[0]) / 2, jw = (P.mdx[0] - P.msx[0]) / 2;
  const largo = (y) => (y <= ey ? hw : y <= by ? hw + (jw - hw) * (y - ey) / (by - ey) : y <= my ? jw * (1 - .55 * ((y - by) / (my - by)) ** 1.5) : jw * .45); return { u, cx, ey, my, by, top, hw, jw, largo, occhi: [e, f], naso: m(P.naso), bocca: m(P.bocca), lobi: P.lobi.map(m), corna: (P.corna || []).map(m) };
}
/** La forma del viso: larghezza per altezza del viso e lunghezza sotto gli occhi. Occhi, naso e bocca si spostano interi. */
function forma(M, f) {
  const v = (k) => tra((f[k] || 0) / 100, -1.3, 1.3), { u, cx, ey, my, by, top, largo } = M, zone = [[(top + ey) / 2 - .1 * u, .75 * u, .075 * v('fronte')], [ey + .32 * u, .36 * u, .08 * v('zigomi')], [by - .22 * u, .36 * u, .09 * v('guance')], [by + .14 * u, .36 * u, .15 * v('mandibola')], [my, .3 * u, .24 * v('mento')]], giu = v('lungo') * .17 * (my - ey);
  const lati = (y) => zone.reduce((s, [c, d, a]) => s + (a ? a * campana(y - c, d) : 0), 0) * (y > my ? 1 - liscio((y - my) / (.9 * u)) : 1), scende = (y) => (y <= ey ? 0 : y <= my ? giu * liscio((y - ey) / (my - ey)) * .35 + giu * .65 * (y - ey) / (my - ey) : giu * (1 - liscio((y - my) / (2.2 * u))));
  const grezzo = (x, y) => { const d = x - cx; return [lati(y) * tra(d, -largo(y), largo(y)), scende(y)]; }, fermi = [[...M.occhi[0], .3 * u, .2 * u], [...M.occhi[1], .3 * u, .2 * u], [M.naso[0], M.naso[1] - .08 * u, .24 * u, .22 * u], [M.bocca[0], M.bocca[1] + .02 * u, .4 * u, .2 * u]].map(([x, y, a, b]) => ({ x, y, a, b, d: grezzo(x, y) }));
  return (x, y) => { const d = grezzo(x, y); let somma = 0, dx = 0, dy = 0; for (const q of fermi) { const r = ((x - q.x) / q.a) ** 2 + ((y - q.y) / q.b) ** 2; if (r > 9) continue; const w = Math.exp(-.5 * r * r * .35); somma += w; dx += w * q.d[0]; dy += w * q.d[1]; } if (somma < .001) return d; const w = Math.min(1, somma); return [d[0] * (1 - w) + dx / somma * w, d[1] * (1 - w) + dy / somma * w]; };
}
/** Orecchie e corna: si allungano, si inclinano e si aprono dal loro attacco; il cranio non si muove. L’inclinazione cresce con la distanza dalla testa e sposta solo in verticale, così l’attacco non si strappa. */
function sporgenze(M, f) {
  const v = (k) => (f[k] || 0) / 100, { u, cx, ey, hw, largo } = M;
  return (x, y) => {
    const n = x < cx ? 0 : 1, lato = n ? 1 : -1, c = M.corna[n]; if (c && y < c[1] + .1 * u) { const k = v('corna') * .38 + (n ? v('corno') * .4 : 0), dx = x - c[0], dy = y - c[1], m = liscio((c[1] + .1 * u - y) / (.35 * u)); return [m * (dx * k * .6 + lato * -dy * .28 * v('aperte')), m * dy * k]; }
    const d = Math.max(0, Math.abs(x - cx) - hw), giu = v('cadenti') * .62 * d * d / (d + .12 * u), fuori = Math.abs(x - cx) - (y < ey ? hw : largo(y)); if (fuori <= 0) return [0, 0]; const ax = cx + lato * hw, ay = ey + .28 * u, m = liscio(fuori / (.16 * u)) * liscio((y - ey + 1.6 * u) / (.3 * u)) * liscio((ey + 1.05 * u - y) / (.2 * u)); if (!m) return [0, giu];
    const k = v('orecchie') * .42 + (n ? v('orecchia') * .45 : 0), dx = x - ax, dy = y - ay; return [m * dx * k, m * dy * k * .55 + giu];
  };
}

/* ---------- segni ---------- */
const POSTI = { guancia: [394, 606, .62], fronte: [500, 360, .8], collo: [500, 868, .5], capelli: [655, 290, .62], barba: [500, 850, .5], treccia: [500, 850, .5] };
const alCollo = (s) => s.d.spazio !== 'figura' && (s.posto || s.d.posti[0]) === 'collo';
/** Una tela della testa, o di una sua parte: `parte` = {x, y, w, h} nella tela grande e `q`, quanto è rimpicciolita. Si disegna sempre coi punti della tela grande. */
const INTERA = { x: 0, y: 0, w: LW, h: LH, q: 1 }, telaDi = (parte) => { const c = tela(Math.round(parte.w * parte.q), Math.round(parte.h * parte.q)); c.parte = parte; return c; };
const inQuadro = (g) => { const { x, y, q } = g.canvas.parte || INTERA; g.setTransform(q, 0, 0, q, -x * q, -y * q); return g; };
/** Copia o ritaglia una tela della testa su un’altra della stessa parte. */
const sopraA = (g, t) => { g.setTransform(1, 0, 0, 1, 0, 0); g.drawImage(t, 0, 0); inQuadro(g); };
/** Disegna un segno su una tela della testa: 200 unità del disegno sono la distanza fra le pupille. */
function posa(g, d, s, P, lobo) {
  const [e, f] = P.occhi, u = Math.hypot(f[0] - e[0], f[1] - e[1]), k = u / 200, x = (e[0] + f[0]) / 2 + OX, y = (e[1] + f[1]) / 2 + OY, posti = d.posti || ['viso'], qui = s.posto || posti[0], specchio = s.lato === 'd'; let dy = 0, ky = 1;
  if (qui === 'naso') dy = (P.naso[1] - (y - OY)) / k - 125; else if (qui === 'bocca') dy = (P.bocca[1] - (y - OY)) / k - 200; else if (qui === 'collo' || qui === 'mento') dy = (P.mento[1] - (y - OY)) / k - 340 + (qui === 'collo' && d.strato === 'pelle' ? 55 : 0); /* sotto l’ombra del mento */ else if (qui === 'testa') dy = (P.cima[1] - (y - OY)) / k + 346; else if (qui === 'viso') ky = tra((P.mento[1] - (y - OY)) / k / 340, .85, 1.12);
  g.save(); g.translate(x, y); g.scale(specchio ? -k : k, k * ky); g.translate(-500, -500 + dy);
  if (lobo) { const q = P.lobi[specchio ? 1 : 0], [px, py] = d.punto; g.translate((specchio ? -1 : 1) * (q[0] + OX - x) / k + 500 - px, (q[1] + OY - y) / k + 500 - py); } else if (d.posto === 'libero') { const [a, b, c] = POSTI[qui] || POSTI.guancia; g.translate(a, b); g.scale(c, c); g.translate(-500, -500); }
  g.drawImage(s.i.i, 0, 0);
  if (s.i.bocca) { const [bx, by, mezza] = P.bocca; inQuadro(g); g.translate(bx + OX, by + OY); g.scale((mezza || .36 * u) / 72, k); g.translate(-500, -701); g.drawImage(s.i.bocca, 0, 0); }
  g.restore();
}

/* ---------- composizione ---------- */
/** Mette un pezzo sulla testa facendo coincidere i suoi punti con quelli della base. Restituisce [x, y, scala x, scala y] nella tela grande. */
function posto(gruppo, q, P) {
  const p = q.punti, [rx, ry] = q.riquadro, su = (kx, ky, [ax, ay], [bx, by]) => [bx + OX + (rx - ax) * kx, by + OY + (ry - ay) * ky, kx, ky], mezzo = ([a, b]) => [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2], u = P.occhi[1][0] - P.occhi[0][0];
  if (gruppo === 'capelli') { const k = (P.dx[0] - P.sx[0]) / (p.dx[0] - p.sx[0]), ky = tra((P.sx[1] - P.cima[1]) / (p.sx[1] - p.cima[1]), k * .85, k * 1.15); return su(k, ky, [(p.sx[0] + p.dx[0]) / 2, p.cima[1]], [(P.sx[0] + P.dx[0]) / 2, P.cima[1]]); }
  if (gruppo === 'barbe') { const k = (P.mdx[0] - P.msx[0]) / (p.dx[0] - p.sx[0]), ky = tra((P.mento[1] - P.bocca[1]) / (p.mento[1] - p.bocca[1]), k * .8, k * 1.25); return su(k, ky, [(p.sx[0] + p.dx[0]) / 2, p.bocca[1]], [(P.msx[0] + P.mdx[0]) / 2, P.bocca[1]]); }
  if (p.centro && gruppo !== 'naso' && gruppo !== 'bocca') return su(u / q.u, u / q.u, p.centro, mezzo(P.occhi));
  if (p.occhi || p.archi) { const a = p.occhi || p.archi, b = p.occhi ? P.occhi : P.archi || P.occhi, k = (b[1][0] - b[0][0]) / (a[1][0] - a[0][0]); return su(k, k, mezzo(a), mezzo(b)); }
  const r = su(u / q.u, u / q.u, p[gruppo], P[gruppo]); if (gruppo === 'naso') r[1] -= Math.max(0, r[1] + q.riquadro[3] * r[3] - (P.bocca[1] + OY - .2 * u)); return r; // un naso lungo sale, non copre la bocca
}
/** Il simbolo di una divinità; se il suo disegno non c’è, quello di partenza. */
const simboloDi = async (id, medaglia) => { for (const k of [id, 'sole']) { const s = await apri(disegnoDivinita(k, medaglia)); if (s) return s; } return null; };
/** Carica tutto ciò che serve a un aspetto già tradotto in valori (vedi `valori` in aspetto.js). Ciò che manca si lascia fuori. */
export async function prepara(I, v) {
  const k = [v.base, `umano-${v.corpo}`].find((x) => I.basi[x]); if (!k) throw new Error('Mancano le immagini dell’aspetto.'); const B = I.basi[k], kt = I.basi[v.testa] ? v.testa : k, nomi = Object.entries(v.pezzi).filter(([g, id]) => I.pezzi[g]?.[id]), abiti = v.abito ? [`${v.abito}-${v.base}`, `${v.abito}-${v.corpo}`].filter((x) => I.abiti[x]) : [];
  const S = I.abiti[abiti[0]]?.simbolo, [testa, corpo, vuoto, abito, simbolo, ...pezzi] = await Promise.all([strato(kt + '-testa'), strato(k + '-corpo'), strato(kt + '-vuoto'), abiti[0] && strato('abito-' + abiti[0]), S && simboloDi(v.divinita, S.medaglia), ...nomi.map(([g, id]) => strato(`${g}-${id}`))]); if (!testa || !corpo) throw new Error('Mancano le immagini dell’aspetto.');
  const segni = (await Promise.all(v.segni.map(async (s) => { const i = await segno(s.d.file, s.colori); return i?.i && { ...s, i }; }))).filter(Boolean);
  const dietro = v.pezzi.capelli && I.pezzi.capelli?.[v.pezzi.capelli]?.dietro && await strato(`capelli-${v.pezzi.capelli}-dietro`);
  return { B, Bt: I.basi[kt], dietro, testa, corpo, vuoto, abito, simbolo, D: abito && { nome: abiti[0], ...I.abiti[abiti[0]] }, pezzi: Object.fromEntries(nomi.map(([g, id], n) => [g, pezzi[n] && { s: pezzi[n], q: I.pezzi[g][id] }]).filter(([g, x]) => x && (vuoto || g === 'capelli' || g === 'barbe'))), segni };
}
/** La testa finita, nella tela grande o solo in una sua parte. */
function laTesta(L, v, parte = INTERA) {
  const chiave = JSON.stringify([Object.values(parte), v.base, v.testa, v.corpo, v.pelle, v.occhi, v.destro, v.sclera, v.pupille, v.luce, v.labbra, v.tinta, v.tintaBarba, v.seconda, v.secondaTinta, v.grigi, v.corna, v.togli, v.forma, Object.keys(L.pezzi).map((g) => g + v.pezzi[g]), v.segni.map((s) => [s.id, s.posto, s.lato, s.colori])]); const gia = teste.prendi(chiave); if (gia) return gia;
  const { Bt: B, testa, vuoto, pezzi } = L, P = B.punti, c = telaDi(parte), g = inQuadro(penna(c)), pelle = { tinta: v.pelle, rif: B.pelle, canali: true }, M = misure(P), metti = (g, q, r) => g.drawImage(q, Math.round(r[0] + OX), Math.round(r[1] + OY));
  metti(g, tingi(testa, { [PELLE]: pelle, ...(v.corna && B.corno && { [CORNO]: { tinta: v.corna, rif: B.corno } }) }, [v.pelle, v.occhi, v.destro, v.sclera, v.pupille, v.tinta, v.corna].join(), (o) => { sguardo(testa, P.occhi, B.testa, v, B.pieni && (B.luce || 170))(o); ciglia(testa, B.pelle, v.pelle, v.tinta)(o); }), B.testa);
  const tolti = ['sguardo', 'ciglia', 'naso', 'bocca'].filter((x) => pezzi[x]).concat(v.togli ? ['rughe'] : []);
  if (tolti.length && vuoto) { // sotto i lineamenti scelti la pelle torna liscia
    const k = 'vuoto' + tolti.join(), m = fissa(vuoto, k, (z) => (tolti.some((x) => CODICI[x] === z) ? 255 : 0)), t = tela(vuoto.w, vuoto.h), h = penna(t); h.filter = 'blur(1.6px)'; h.drawImage(m, 0, 0); h.filter = 'none'; h.globalCompositeOperation = 'source-in'; h.drawImage(tingi(vuoto, Object.fromEntries([0, 10, 11, 12, 13, 14].map((z) => [z, pelle])), v.pelle), 0, 0); metti(g, t, B.vuoto);
  }
  const metta = (h, q, x, y, kx, ky) => h.drawImage(q, x, y, q.width * kx, q.height * ky); let occhi = [testa, [B.testa[0] + OX, B.testa[1] + OY, 1, 1]];
  for (const x of ['bocca', 'naso', 'sguardo', 'ciglia']) if (pezzi[x]) { const { s, q } = pezzi[x], dove = posto(x, q, P); if (x === 'sguardo') occhi = [s, dove]; metta(g, tingi(s, { [CAPELLO]: { tinta: v.tinta, rif: [GRIGIO, GRIGIO, GRIGIO] }, [LABBRO]: { tinta: v.labbra || labbraDi(v.pelle), rif: [152, 152, 152] }, [OMBRA]: { tinta: ombraDi(v.pelle), rif: [GRIGIO, GRIGIO, GRIGIO] } }, [v.pelle, v.labbra, v.occhi, v.destro, v.sclera, v.pupille, v.tinta].join(), (o) => { if (x === 'sguardo') sguardo(s, q.punti.occhi, q.riquadro, v)(o); }), ...dove); }
  const bocca = pezzi.bocca ? [P.bocca[0], P.bocca[1], pezzi.bocca.q.punti.bocca[2] * posto('bocca', pezzi.bocca.q, P)[2]] : P.bocca, Q = { ...P, bocca }, apertura = (h) => metta(h, fissa(occhi[0], 'apertura', (z) => (z === OCCHIO || z === BIANCO ? 255 : 0)), ...occhi[1]);
  const suTesta = (s) => (s.d.spazio !== 'figura' && !alCollo(s)), diStrato = (n) => L.segni.filter((s) => s.d.strato === n && suTesta(s)), pelleSegni = diStrato('pelle');
  if (pelleSegni.length) { // sulla pelle: sotto l’inchiostro del disegno e mai sull’occhio
    const t = telaDi(parte), h = inQuadro(penna(t)); for (const s of pelleSegni) posa(h, s.d, s, Q); const x0 = Math.max(0, Math.round((OX - parte.x) * parte.q)), y0 = Math.max(0, Math.round((OY - parte.y) * parte.q)), w = Math.min(c.width, Math.round((OX + LATO - parte.x) * parte.q)) - x0, alta = Math.min(c.height, Math.round((OY + LATO - parte.y) * parte.q)) - y0, dati = h.getImageData(x0, y0, w, alta), o = dati.data, b = g.getImageData(x0, y0, w, alta).data, T = luceDi(rgb(v.pelle)); for (let i = 0; i < o.length; i += 4) if (o[i + 3]) o[i + 3] *= b[i + 3] / 255 * tra(((b[i] * .299 + b[i + 1] * .587 + b[i + 2] * .114) / T - .3) / .3, 0, 1);
    h.putImageData(dati, x0, y0); h.globalCompositeOperation = 'destination-out'; apertura(h); sopraA(g, t); }
  for (const s of diStrato('viso')) { if (s.id !== 'occhio-cieco') { posa(g, s.d, s, Q, !!s.d.punto); continue; } const t = telaDi(parte), h = inQuadro(penna(t)); posa(h, s.d, s, Q); h.globalCompositeOperation = 'destination-in'; apertura(h); sopraA(g, t); }
  if (['orecchie', 'cadenti', 'orecchia', 'corna', 'aperte', 'corno'].some((k) => v.forma[k])) deforma(c, sporgenze(M, v.forma), [0, 0, LW, OY + LATO]);
  let sotto = null; if (B.corno && B.punti.corna) { sotto = telaDi(parte); penna(sotto).drawImage(c, 0, 0); }
  const pelo = ['barbe', 'capelli'].filter((x) => pezzi[x]).map((x) => { const { s, q } = pezzi[x], tinta = x === 'barbe' ? v.tintaBarba : v.tinta, p = Object.fromEntries(Object.entries(q.punti).map(([n, [a, b]]) => [n, [a - q.riquadro[0], b - q.riquadro[1]]])), grigi = v.grigi && canute(p)[v.grigi], due = v.seconda && mescole(v, p, s);
    const colori = { tinta: due && grigi ? mischia(tinta, '#c9c6c0', v.grigi === 'completi' ? .75 : .15) : tinta, rif: [GRIGIO, GRIGIO, GRIGIO] }; if (due) Object.assign(colori, { seconda: v.secondaTinta, mescola: due }); else if (grigi) Object.assign(colori, { seconda: '#cfccc6', mescola: grigi }); return { s, dove: posto(x, q, P), f: tingi(s, { [CAPELLO]: colori }, [tinta, due && v.seconda + v.secondaTinta, v.grigi].join()) }; });
  g.globalCompositeOperation = 'destination-out'; for (const { s, dove } of pelo) metta(g, fissa(s, 'gomma', (z) => (z === VIA ? 255 : 0)), ...dove); g.globalCompositeOperation = 'source-over'; for (const { f, dove } of pelo) metta(g, f, ...dove);
  if (pelo.length && B.corno && B.punti.corna) { const k = 'corna', m = fissa(testa, k, (z) => (z === CORNO ? 255 : 0)), t = telaDi(parte), h = inQuadro(penna(t)); h.filter = `blur(${.6 * parte.q}px)`; metti(h, m, B.testa); h.filter = 'none'; h.globalCompositeOperation = 'source-in'; sopraA(h, sotto); sopraA(g, t); } // le corna escono dai capelli
  if (L.dietro && pezzi.capelli) { // ciò che sta dietro il collo ha una tela sua, e segue le stesse forme
    const { q } = pezzi.capelli, d = c.dietro = telaDi(parte), x = posto('capelli', { ...q, riquadro: q.dietro }, P); metta(inQuadro(penna(d)), tingi(L.dietro, { [CAPELLO]: { tinta: v.grigi === 'completi' ? mischia(v.tinta, '#c9c6c0', .75) : v.tinta, rif: [GRIGIO, GRIGIO, GRIGIO] } }, v.tinta + v.grigi), ...x); }
  for (const s of diStrato('sopra')) posa(g, s.d, s, Q); for (const s of diStrato('davanti')) posa(g, s.d, s, Q);
  if (['fronte', 'zigomi', 'guance', 'mandibola', 'mento', 'lungo'].some((k) => v.forma[k])) for (const x of [c, c.dietro]) if (x) deforma(x, forma(M, v.forma), [0, 0, LW, LH]);
  return teste.metti(chiave, c, c.width * c.height * 4 * (c.dietro ? 2 : 1));
}
const corpi = new Map();
const ORO = [[0, 38, 20, 6], [.3, 122, 74, 18], [.62, 214, 155, 48], [.85, 250, 212, 112], [1, 255, 246, 206]];
/** Il simbolo sul tabarro: tutto d’oro. Restano la sagoma e il chiaroscuro del disegno, portati dallo scuro più scuro alla luce più chiara. */
function dorato(s, lato) {
  const c = tela(lato, lato), g = c.getContext('2d'); g.imageSmoothingQuality = 'high'; g.drawImage(s, 0, 0, lato, lato); const m = g.getImageData(0, 0, lato, lato), d = m.data, l = [], luci = []; for (let i = 0; i < d.length; i += 4) { l.push(luceDi([d[i], d[i + 1], d[i + 2]])); if (d[i + 3] > 200) luci.push(l.at(-1)); }
  luci.sort((a, b) => a - b); const buio = luci[Math.floor(luci.length * .06)] || 0, chiaro = Math.max(buio + 1e-3, luci[Math.floor(luci.length * .96)] || 1);
  for (let i = 0; i < d.length; i += 4) { const q = tra((l[i / 4] - buio) / (chiaro - buio), 0, 1) ** .8, n = Math.max(1, ORO.findIndex(([x]) => x >= q)), [x0, ...da] = ORO[n - 1], [x1, ...al] = ORO[n]; for (let j = 0; j < 3; j++) d[i + j] = da[j] + (al[j] - da[j]) * (q - x0) / (x1 - x0); }
  g.putImageData(m, 0, 0); return c;
}
/** Il simbolo quando il dio tace: grigio e senza luce. */
function smorto(s) {
  const c = Object.assign(document.createElement('canvas'), { width: s.width, height: s.height }), g = c.getContext('2d'); g.drawImage(s, 0, 0);
  for (const [come, tinta] of [['saturation', '#808080'], ['source-over', '#16130fa0']]) { g.globalCompositeOperation = come; g.fillStyle = tinta; g.fillRect(0, 0, c.width, c.height); } g.globalCompositeOperation = 'destination-in'; g.drawImage(s, 0, 0); return c;
}
/** Gli emblemi già fatti, nello stile scelto per il tabarro: la tela e dove va, nei punti dell’abito. Quelli tinti con la stoffa dipendono anche dai suoi colori. */
const emblemi = memoria(16);
function emblemaDi(L, v) {
  const S = L.D.simbolo, raggio = S.raggio * v.grandezza / 100, k = [L.simbolo.src, v.emblema, v.grandezza, L.D.nome, v.spento, DI_STOFFA.includes(v.emblema) && [v.sopra, v.sotto]].join(), gia = emblemi.prendi(k); if (gia) return gia;
  const r = v.emblema === 'oro' ? { c: dorato(L.simbolo, Math.ceil(4 * raggio)), x: S.centro[0] - L.D.riquadro[0] - raggio, y: S.centro[1] - L.D.riquadro[1] - raggio, l: 2 * raggio } : emblema(L.simbolo, L.abito, L.D, v);
  if (v.grandezza > 100) { /* ciò che non sta sulla stoffa si taglia */ const m = ritaglio(L.abito, L.D, v.grandezza), g = r.c.getContext('2d'), q = r.c.width / r.l; g.globalCompositeOperation = 'destination-in'; g.drawImage(m.c, (m.x - r.x) * q, (m.y - r.y) * q, m.l * q, m.l * q); g.globalCompositeOperation = 'source-over'; }
  if (v.spento) r.c = smorto(r.c); return emblemi.metti(k, r, r.c.width * r.c.height * 4);
}
/** L’abito, o il corpo, coi suoi colori e senza simbolo. */
function stoffa(L, v) {
  const s = L.abito || L.corpo, D = L.abito ? L.D : L.B.corpo, [sopra, sotto] = L.abito ? [v.sopra, v.sotto] : v.stoffe, collo = L.segni.filter(alCollo), chiave = [s.nome, v.pelle, sopra, sotto, v.corna].join(), colori = { [PELLE]: { tinta: v.pelle, rif: D.rif.pelle || L.B.pelle, canali: true } };
  if (v.corna && D.rif.corno) colori[CORNO] = { tinta: v.corna, rif: D.rif.corno }; if (sopra && D.rif.sopra) colori[SOPRA] = { tinta: sopra, rif: D.rif.sopra }; if (sotto && D.rif.sotto) colori[SOTTO] = { tinta: sotto, rif: D.rif.sotto }; if (sotto && D.rif.sotto2) colori[SOTTO2] = { tinta: sotto, rif: D.rif.sotto2 }; return { s, D, collo, chiave, base: tingi(s, colori, chiave) };
}
/** Il corpo vestito, col simbolo della divinità sugli abiti che ne hanno il posto (`simbolo` in indice.json: centro e raggio) e coi segni del collo. */
function ilCorpo(L, v) {
  const { s, D, collo, chiave, base } = stoffa(L, v), S = L.simbolo && D.simbolo; if (!collo.length && !S) return { c: base, D };
  const k2 = chiave + v.base + (S ? v.divinita + v.emblema + v.grandezza + (v.spento ? '-' : '') : '') + JSON.stringify(collo.map((x) => [x.id, x.lato, x.colori])); if (corpi.has(k2)) return { c: corpi.get(k2), D };
  const c = tela(s.w, s.h), g = c.getContext('2d'), [x, y, l] = L.B.quadro, metti = (h, m) => h.drawImage(m, x - OX * l / LATO - D.riquadro[0], y - OY * l / LATO - D.riquadro[1], LW * l / LATO, LH * l / LATO); g.drawImage(base, 0, 0);
  if (S && v.spento && S.medaglia) { /* anche il metallo perde l’oro, non solo l’incisione */ g.save(); g.beginPath(); g.arc(S.centro[0] - D.riquadro[0], S.centro[1] - D.riquadro[1], S.raggio * 1.5, 0, 7); g.clip(); for (const [come, tinta] of [['saturation', '#808080'], ['multiply', '#8f8f8f']]) { g.globalCompositeOperation = come; g.fillStyle = tinta; g.fillRect(0, 0, c.width, c.height); } g.restore(); }
  if (S) { const q = S.medaglia ? { c: v.spento ? smorto(L.simbolo) : L.simbolo, x: S.centro[0] - D.riquadro[0] - S.raggio, y: S.centro[1] - D.riquadro[1] - S.raggio, l: 2 * S.raggio } : emblemaDi(L, v); g.imageSmoothingQuality = 'high'; g.drawImage(q.c, q.x, q.y, q.l, q.l); }
  for (const q of collo) { const t = tela(LW, LH); posa(t.getContext('2d'), q.d, q, L.B.punti); if (q.d.strato !== 'pelle') { metti(g, t); continue; } const m = tela(s.w, s.h), h = m.getContext('2d'); metti(h, t); h.globalCompositeOperation = 'destination-in'; h.drawImage(fissa(s, 'nuda', (z, n) => (z === PELLE ? 255 * tra((luceDi([s.dati[n * 4], s.dati[n * 4 + 1], s.dati[n * 4 + 2]]) / luceDi(D.rif.pelle || L.B.pelle) - .3) / .3, 0, 1) : 0)), 0, 0); g.drawImage(m, 0, 0); }
  return { c: ricorda(corpi, k2, c), D };
}
/** Solo il petto, attorno all’emblema: una tela quadrata per le anteprime. Null se l’abito non ne ha uno. */
export function petto(L, v, lato) {
  const S = L.simbolo && L.D?.simbolo; if (!S || S.medaglia) return null; const { base, D } = stoffa(L, v), m = 1.3 * S.raggio, k = lato / (2 * m), x = S.centro[0] - D.riquadro[0] - m, y = S.centro[1] - D.riquadro[1] - m, e = emblemaDi(L, v), c = tela(lato, lato), g = c.getContext('2d');
  g.imageSmoothingQuality = 'high'; g.drawImage(base, x, y, 2 * m, 2 * m, 0, 0, lato, lato); g.drawImage(e.c, (e.x - x) * k, (e.y - y) * k, e.l * k, e.l * k); return c;
}
/** Ridisegna `m` riga per riga: `va(y)` porta una riga di partenza in quella d’arrivo (sempre crescente), `largo(y)` la allarga attorno a `cx`. Le righe d’arrivo sono punti interi, così i bordi restano lisci. */
function fasce(g, m, va, largo, x0, w, cx) {
  const n = m.height, t = new Float32Array(n + 1); for (let j = 0; j <= n; j++) t[j] = va(j); let j = 0; const giu = Math.min(g.canvas.height, Math.ceil(t[n])), righe = Math.max(0, Math.floor(t[0])), prima = (y) => { while (j < n - 1 && t[j + 1] <= y) j++; return j + tra((y - t[j]) / Math.max(1e-4, t[j + 1] - t[j]), 0, 1); };
  let a = prima(righe); for (let y = righe; y < giu; y++) { const b = prima(y + 1), f = largo((a + b) / 2), alta = Math.max(.02, b - a); g.drawImage(m, 0, Math.min(a, n - alta), m.width, alta, cx + (x0 - cx) * f, y, w * f, 1); a = b; }
}
/**
 * Disegna la figura o il viso. @param {'figura'|'busto'|'viso'|'tratti'} taglio
 * Corporatura: ogni riga del corpo si allarga secondo la sua altezza, le gambe e il busto si allungano, la testa sale e scende col collo. I piedi restano a terra.
 * Le proporzioni della razza vengono per ultime, a fasce continue sulla figura già composta: capelli, barbe e abiti le seguono insieme al corpo. L’altezza della tela è quella di una persona alta, così chi è basso resta basso; con `stretto` la tela è alta quanto lui.
 */
export function componi(L, v, taglio, altezza, stretto, rapporto = 1, finale = 0) {
  const { B, Bt } = L, [qx, qy, l] = B.quadro, k = l / LATO, kt = Bt.quadro[2] / LATO, P = Bt.punti, { c, D } = ilCorpo(L, v), n = (x) => tra((v.fisica[x] || 0) / 100, -1, 1), piedi = B.corpo.riquadro[1] + B.corpo.riquadro[3], mento = qy + B.punti.mento[1] * k, cx = qx + B.punti.mento[0] * k, H = piedi - mento;
  const alto = 1 + .075 * n('altezza'), collo = n('collo') * .022 * H, base = mento + .045 * H, spalle = mento + .13 * H, sale = (piedi - base) * (alto - 1) + collo, testa = 1 + .012 * n('altezza') + .03 * n('fisico'), fermo = !n('altezza') && !n('fisico') && !n('spalle') && !n('collo') && !v.fasce, R = v.proporzioni;
  const mezza = (y) => { const l = v.fasce; if (!l) return 1; const q = (y - mento) / H, i = l.findIndex(([a]) => a >= q); if (i < 1) return (i ? l.at(-1) : l[0])[1]; const [a, b] = l[i - 1], [d, e] = l[i]; return b + (e - b) * (q - a) / (d - a); }; // il corpo neutro: larghezze a metà fra le due figure
  const largo = (y) => { const t = liscio((y - base) / (.07 * H)); return mezza(y) * (1 + t * (.12 * n('fisico') * (.72 + .28 * campana(y - mento - .42 * H, .2 * H)) + .085 * n('spalle') * campana(Math.max(0, y - spalle), .17 * H) + .015 * n('altezza')) + (1 - t) * .05 * n('fisico')); }, piu = Math.max(1, largo(mento + .3 * H), largo(spalle));
  const [x, y, w, h] = B.tutto, su = Math.max(0, sale), pieno = [x - w * (piu - 1) / 2, y - su, w * piu, h + su], testaY = mento - sale, r = (P.dx[0] - P.sx[0]) * kt, allunga = (v.forma.lungo || 0) / 100 * 10, viso = [cx - r * .98, testaY - (P.mento[1] - P.cima[1]) * kt * 1.24 - allunga * .3, r * 1.96, r * 1.96], busto = [cx - r * 1.55, viso[1] - r * .2, r * 3.1, r * 3.1 * rapporto], tratti = [cx - r * .52, testaY - (P.mento[1] - P.naso[1]) * kt - r * .64, r * 1.04, r * 1.04];
  if (L.abito) { const q = H / (D.piedi - D.collo[1]) * piu, x0 = Math.min(pieno[0], cx + (D.riquadro[0] - D.collo[0]) * q), x1 = Math.max(pieno[0] + pieno[2], cx + (D.riquadro[0] + D.riquadro[2] - D.collo[0]) * q); pieno[0] = x0; pieno[2] = x1 - x0; } // maniche e mantelli larghi escono dalla sagoma del corpo
  if (L.segni.some((s) => s.d.spazio === 'figura')) { const q = (h + su) / 1750, x0 = Math.min(pieno[0], cx - 500 * q), x1 = Math.max(pieno[0] + pieno[2], cx + 500 * q); pieno[0] = x0; pieno[2] = x1 - x0; pieno[1] -= 90 * q; pieno[3] += 90 * q; } // aure e faville hanno bisogno di spazio ai lati
  // una miniatura compone solo la parte di testa che mostra, e a metà quando basta: `finale` è l’altezza a cui si vedrà
  const riquadro = { viso, tratti, busto }[taglio] || pieno, piccola = finale && finale < 300, ks = kt * testa; let parte;
  if (piccola) { const q = finale / riquadro[3] * ks * 1.35 <= .5 ? .5 : 1, a = 16, lati = taglio === 'viso' || taglio === 'tratti' ? [(riquadro[0] - cx) / ks + P.mento[0] + OX, (riquadro[1] - testaY) / ks + P.mento[1] + OY, (riquadro[0] + riquadro[2] - cx) / ks + P.mento[0] + OX, (riquadro[1] + riquadro[3] - testaY) / ks + P.mento[1] + OY] : [0, 0, LW, LH], x = Math.max(0, Math.floor((lati[0] - 64) / a) * a), y = Math.max(0, Math.floor((lati[1] - 64) / a) * a); parte = { x, y, w: Math.min(LW, Math.ceil((lati[2] + 64) / a) * a) - x, h: Math.min(LH, Math.ceil((lati[3] + 64) / a) * a) - y, q }; }
  const T = laTesta(L, v, parte), nuova = (w, h) => { const t = tela(w, h); if (piccola) penna(t); return t; };
  /** La figura intera, senza proporzioni di razza, dentro un riquadro. */
  const intera = (g, z, vx, vy) => {
    g.imageSmoothingQuality = 'high'; g.setTransform(z, 0, 0, z, -vx * z, -vy * z); const metti = (q) => q && g.drawImage(q, cx + (q.parte.x - P.mento[0] - OX) * ks, testaY + (q.parte.y - P.mento[1] - OY) * ks, q.parte.w * ks, q.parte.h * ks);
    const effetti = (strato) => { for (const s of L.segni) if (s.d.spazio === 'figura' && s.d.strato === strato) { const q = (h + su) / 1750; g.drawImage(s.i.i, cx - 500 * q, y - su + (h + su) / 2 - 1020 * q, 1000 * q, 2000 * q); } }; effetti('dietro'); metti(T.dietro);
    const corpo = (c, D, abito) => {
      const [bx, by, bw, bh] = D.riquadro, scala = abito ? H / (D.piedi - D.collo[1]) : 1, sx = abito ? cx - D.collo[0] * scala : 0, sy = abito ? piedi - D.piedi * scala : 0; if (fermo) return g.drawImage(c, bx * scala + sx, by * scala + sy, bw * scala, bh * scala);
      const dove = (q) => (q >= base ? piedi - (piedi - q) * alto : q >= mento - .03 * H ? base - sale + collo - (base - q) * (1 + collo / (.075 * H)) : q - sale); g.setTransform(1, 0, 0, 1, 0, 0); fasce(g, c, (j) => (dove((by + j * bh / c.height) * scala + sy) - vy) * z, (j) => largo((by + j * bh / c.height) * scala + sy), (bx * scala + sx - vx) * z, bw * scala * z, (cx - vx) * z); g.setTransform(z, 0, 0, z, -vx * z, -vy * z); };
    const senza = L.abito && !D.rif.pelle; if (senza) corpo(nuda(L, v), B.corpo); corpo(c, D, !!L.abito); if (senza && D.mani) { const m = leMani(L, v); corpo(m.c, m.D, true); } metti(T); effetti('davanti');
  };
  const esci = (t, [vx, vy, vw, vh], my, s = 1) => { t.viso = [(cx - vx) / vw, (my - vy) / vh, r * .98 * s / vw]; return t; }, mezzoViso = viso[1] + r * .98;
  if (!R || taglio === 'viso' || taglio === 'tratti') { const q = taglio === 'viso' ? viso : taglio === 'tratti' ? tratti : taglio === 'busto' ? busto : pieno, z = altezza / q[3], t = nuova(Math.round(q[2] * z), Math.round(altezza)); intera(t.getContext('2d'), z, q[0], q[1]); return esci(t, q, mezzoViso); }
  const alta = piedi - (testaY - (P.mento[1] - P.cima[1]) * kt), cima = piedi - alta, c0 = cima + R.collo * alta, c1 = cima + R.vita * alta, corta = (q) => q <= c0 ? q - c0 : q <= c1 ? (q - c0) * R.busto : (c1 - c0) * R.busto + (q - c1) * R.gambe, fondo = corta(piedi), stretta = (q) => 1 - (1 - R.largo) * liscio((q - c0 + .02 * alta) / (.075 * alta)); // il punto fermo è il collo; la larghezza cambia piano fra mento e spalle
  const intero = taglio === 'busto' || stretto, scala = intero ? 1 : R.scala, q = taglio === 'busto' ? busto : stretto ? [pieno[0], piedi - fondo - c0 + pieno[1], pieno[2], fondo + c0 - pieno[1]] : pieno, z = altezza / q[3], za = z * scala, m = nuova(Math.round(pieno[2] * za), Math.round(pieno[3] * za)); intera(m.getContext('2d'), za, pieno[0], pieno[1]);
  const t = nuova(Math.round(q[2] * z), Math.round(altezza)), g = t.getContext('2d'), giu = taglio === 'busto' ? c0 : piedi - fondo * scala; g.imageSmoothingQuality = 'high'; fasce(g, m, (j) => (giu + corta(pieno[1] + j / za) * scala - q[1]) * z, (j) => stretta(pieno[1] + j / za), (cx - q[0]) * z + (pieno[0] - cx) * za, m.width, (cx - q[0]) * z);
  return esci(t, q, giu + corta(mezzoViso) * scala, scala);
}
/** Le mani della base attaccate alle maniche dell’abito: al polso prendono la larghezza della manica e più giù tornano verso la loro; l’orlo le copre. Stanno sulla figura dell’abito, con un margine perché quelle grosse sporgono. */
function leMani(L, v) {
  const { corpo: s, B, D } = L, M = 40, [x0, y0, w] = D.riquadro, k = 'mani' + D.nome + v.base + v.pelle + v.corna; const fine = { ...D, riquadro: [x0 - M, y0, w + 2 * M, D.riquadro[3]] }; if (corpi.has(k)) return { c: corpi.get(k), D: fine };
  const c = tela(w + 2 * M, D.riquadro[3]), g = c.getContext('2d'), tinta = laPelle(L, v); g.imageSmoothingQuality = 'high';
  D.mani.forEach(({ polso, nocca, orlo }, i) => {
    const b = B.corpo.mani[i], [bx, by, bw, bh] = b.riquadro, stretto = polso[1] / b.polso[1], grande = Math.sqrt(stretto), m = tela(bw, bh), cx = polso[0] - x0 + M, ny = nocca - y0, su = ny + (by - b.nocca) * grande, cima = Math.min(...orlo.map((p) => p[1])) - y0 - 2; m.getContext('2d').drawImage(tinta, bx, by, bw, bh, 0, 0, bw, bh);
    g.save(); g.beginPath(); orlo.forEach(([x, y], n) => g[n ? 'lineTo' : 'moveTo'](x - x0 + M + (n ? n === orlo.length - 1 ? 40 : 0 : -40), y - y0 - 1.5)); g.lineTo(cx + 90, c.height); g.lineTo(cx - 90, c.height); g.clip();
    if (su > cima) g.drawImage(m, 0, 0, bw, 2, cx + (bx - b.polso[0]) * stretto, cima, bw * stretto, su - cima + 1); // il polso continua dentro la manica
    fasce(g, m, (j) => su + j * grande, (j) => stretto + (grande - stretto) * liscio(j / 34), cx + bx - b.polso[0], bw, cx);
    g.globalCompositeOperation = 'source-atop'; g.lineWidth = 9; g.strokeStyle = '#00000048'; g.beginPath(); orlo.forEach(([x, y], n) => g[n ? 'lineTo' : 'moveTo'](x - x0 + M, y - y0)); g.stroke(); g.restore(); // l’ombra della manica
  });
  return { c: ricorda(corpi, k, c), D: fine };
}
/** Il corpo della base con la tinta della sua pelle. */
const laPelle = (L, v) => tingi(L.corpo, { [PELLE]: { tinta: v.pelle, rif: L.B.corpo.rif.pelle || L.B.pelle, canali: true }, ...(v.corna && L.B.corpo.rif.corno && { [CORNO]: { tinta: v.corna, rif: L.B.corpo.rif.corno } }) }, 'nuda' + v.pelle + v.corna);
/** Il collo della base, e le sue mani finché un abito non sa dove attaccarle. */
function nuda(L, v) { const { corpo: s, B } = L, k = 'nuda' + v.pelle + v.corna + !!L.D.mani; if (corpi.has(k + v.base)) return corpi.get(k + v.base); const c = tela(s.w, s.h), g = c.getContext('2d'); g.drawImage(fissa(s, 'solo-pelle', (z) => (z === PELLE || z === CORNO ? 255 : 0)), 0, 0); g.globalCompositeOperation = 'source-in'; g.drawImage(laPelle(L, v), 0, 0); if (L.D.mani) g.clearRect(0, s.h * .35, s.w, s.h);
  const q = B.quadro[2] / LATO, x = B.quadro[0] + B.punti.mento[0] * q - B.corpo.riquadro[0], y = B.quadro[1] + B.punti.mento[1] * q - B.corpo.riquadro[1], u = (B.punti.occhi[1][0] - B.punti.occhi[0][0]) * q; // uno scollo aperto scende più della camicia: sotto c’è pelle
  const gola = (L.D.gola || 0) * (s.h + B.corpo.riquadro[1] - B.quadro[1] - B.punti.mento[1] * q) / (L.D.piedi - L.D.collo[1]), f = Math.min(1, 1.06 * gola / (B.corpo.gola || 1) || 1); // un collo largo prende la larghezza di quello per cui è disegnato l’abito, che ne ha già i contorni
  if (f < .97) { const t = tela(s.w, Math.ceil(s.h * .35)), h = B.corpo.riquadro[3] * .9; t.getContext('2d').drawImage(c, 0, 0); g.globalCompositeOperation = 'source-over'; g.clearRect(0, 0, s.w, s.h); fasce(g, t, (j) => j, (j) => f + (1 - f) * liscio((j - y - .025 * h) / (.055 * h)), 0, s.w, x); g.clearRect(0, 0, x - gola - 3, y + .012 * h); g.clearRect(x + gola + 3, 0, s.w, y + .012 * h); }
  g.globalCompositeOperation = 'destination-over'; g.fillStyle = B.corpo.rif.corno && v.corna || v.pelle; { const m = Math.max(.42 * u, gola + 1); g.fillRect(x - m, y - .15 * u, 2 * m, .7 * u); } g.beginPath(); g.moveTo(x - .7 * u, y + .45 * u); g.lineTo(x + .7 * u, y + .45 * u); g.lineTo(x + .12 * u, y + 2.3 * u); g.lineTo(x - .12 * u, y + 2.3 * u); g.fill(); return ricorda(corpi, k + v.base, c); }
/** Le tinte di partenza di un segno, secondo la pelle. */
export function coloriDi(d, pelle) { const o = oklch(pelle); return (o.l < .5 && d.coloriPelleScura) || (o.c > .09 && (o.h < 40 || o.h > 340) && d.coloriPelleRossa) || d.colori || []; }
