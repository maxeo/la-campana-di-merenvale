// La carta dei viaggi: strade, destinazioni e cammino del gruppo. Tempi, rischi, incontri e arrivi li decide il server; qui si disegna e si chiede dove andare.
// Si carica solo quando serve, insieme a viaggio.css e a viaggio-carta.json (coste, fiumi, monti e città che tutti conoscono: i luoghi da scoprire li nomina il server).
import { STREMO, el, calmo, faccia, volto } from './griglia.js';

const INK = '#2a1f15', ROSSO = '#a33420', PASSO = 0.1, ZOOM = [0.75, 16];
const TINTE = { mare: '#8fb0ab', acqua: '#a9c4bb', riva: '#c3d3c4', terra: '#ecdcb0', fiume: '#6d9aa0' };
const RISCHI = ['Strada sicura', 'Strada tranquilla', 'Qualche rischio', 'Strada malfamata'];
const limita = (x, a, b) => Math.min(b, Math.max(a, x)), pausa = (ms) => new Promise((ok) => setTimeout(ok, ms)), foglio = () => new Promise((ok) => requestAnimationFrame(ok));

/* ---------- parole ---------- */
/** 90 → «1 ora e mezza»; con `giornata`, da un giorno di cammino in su si contano i giorni: «2 giorni e mezzo». Sotto si va a cinque minuti per volta: nessuno conta i passi. */
export function durata(min, giornata = Infinity) {
  if (min >= giornata * 0.9) { const g = min / giornata, m = Math.max(1, Math.round(g * 2) / 2), n = Math.floor(m), giorni = n === 1 ? '1 giorno' : `${n} giorni`; return m > n ? giorni + ' e mezzo' : (g - m > 0.1 ? 'poco più di ' : '') + giorni; }
  if (min >= 10) min = Math.round(min / 5) * 5;
  const o = Math.floor(min / 60), m = Math.round(min % 60), ore = o === 1 ? '1 ora' : `${o} ore`; if (!o) return m === 30 ? 'mezz’ora' : `${m} minuti`;
  return ore + (!m ? '' : m === 30 ? ' e mezza' : ` e ${m} minuti`);
}
const parte = (min, giornata) => { const f = min / giornata; return f <= 0.05 ? 'mattina presto' : f <= 0.35 ? 'mattina' : f <= 0.6 ? 'mezzogiorno' : f <= 0.85 ? 'pomeriggio' : 'sera'; };
/** Quando si arriva: «oggi verso sera», «il giorno 4 di sera». */
export function arrivo(a, giornata) {
  const p = parte(a.minuti, giornata); if (a.notti) return `il giorno ${a.giorno} ${{ 'mattina presto': 'di prima mattina', mattina: 'di mattina', mezzogiorno: 'a mezzogiorno', pomeriggio: 'di pomeriggio', sera: 'di sera' }[p]}`;
  return 'oggi ' + { 'mattina presto': 'di prima mattina', mattina: 'in mattinata', mezzogiorno: 'verso mezzogiorno', pomeriggio: 'nel pomeriggio', sera: 'verso sera' }[p];
}
/** Quante notti si dormono per strada, e dove. */
function notti({ notti: n, locande: l }) {
  if (!n) return ''; const f = n - l; if (l && f) return `${n} notti: ${l} in locanda, ${f} all’aperto`; return `${n === 1 ? '1 notte' : n + ' notti'} ${l ? 'in locanda' : 'all’aperto'}`;
}
const conta = (n, uno, molti) => `${n} ${n === 1 ? uno : molti}`, elenco = (l) => (l.length < 2 ? l.join('') : l.slice(0, -1).join(', ') + ' e ' + l.at(-1));
const oggi = (v) => `Giorno ${v.giorno}, ${parte(v.minuti, v.giornata)}`;
const chilometri = (n) => `${n.toLocaleString('it-IT', { maximumFractionDigits: 0 })} km`;

/* ---------- il disegno ---------- */
let dati = null, stile = null;
const anello = (p, l) => { let x = l[0] * PASSO, y = l[1] * PASSO; p.moveTo(x, y); for (let i = 2; i < l.length; i += 2) p.lineTo(x += l[i] * PASSO, y += l[i + 1] * PASSO); };
const forma = (anelli) => { const p = new Path2D(); for (const l of anelli) { anello(p, l); p.closePath(); } return p; };
function prepara(d) {
  const segni = []; for (let i = 0, x = 0, y = 0; i < d.segni.length; i += 4) segni.push([d.segni[i], x += d.segni[i + 1], y += d.segni[i + 2], d.segni[i + 3] / 50]);
  const fiumi = new Map(); for (const [w, ...l] of d.fiumi) { const k = Math.max(4, Math.round(w / 6) * 6); if (!fiumi.has(k)) fiumi.set(k, new Path2D()); anello(fiumi.get(k), l); }
  return { ...d, terra: forma(d.terra), laghi: forma(d.laghi), biomi: d.biomi.map(([c, l]) => [c, forma(l)]), fiumi: [...fiumi].map(([w, p]) => [w / 10, p]), segni };
}
/** La carta e il suo foglio di stile, una volta sola. Se la rete manca si ritenta alla prossima apertura. */
function carica() {
  stile ??= new Promise((ok) => { const l = el('link', { rel: 'stylesheet', href: new URL('viaggio.css', import.meta.url).href }); l.onload = l.onerror = ok; document.head.append(l); });
  dati ??= fetch(new URL('viaggio-carta.json', import.meta.url)).then((r) => { if (!r.ok) throw new Error(`carta: ${r.status}`); return r.json(); }).then(prepara).catch((e) => { dati = null; console.warn('La carta non si carica.', e); return null; });
  return Promise.all([dati, stile]).then(([d]) => d);
}
// I segni della carta, in un riquadro di circa 100 unità con la base in (0, 0): pieno, ombra, tratto.
const S = (pieno, ombra, tratto, colori) => ({ pieno: new Path2D(pieno), ombra: new Path2D(ombra), tratto: new Path2D(tratto), colori });
const VERDE = ['#8fa56b', '#5f7a4c'], PINO = ['#7d9a6c', '#4d6b4d'], ROCCIA = ['#e6d6b2', '#8b7a63'], SEGNI = [null,
  S('M-19 0Q-14 -10 -3 -11Q11 -11 20 0Z', 'M-19 0Q-14 -10 -3 -11Q-9 -5 -8 0Z', 'M-19 0Q-14 -10 -3 -11Q11 -11 20 0M-12 3H12', ['#d9cc98', '#a99c6c']),
  S('M0 -24L7 -13H3L8 -4H-8L-3 -13H-7Z', 'M0 -24L-7 -13H-3L-8 -4H-1Z', 'M0 -24L7 -13H3L8 -4H-8L-3 -13H-7ZM0 -4V1', PINO),
  S('M0 -23C9 -23 9 -7 0 -6C-9 -7 -9 -23 0 -23Z', 'M0 -23C-9 -23 -9 -7 0 -6C-4 -11 -4 -18 0 -23Z', 'M0 -23C9 -23 9 -7 0 -6C-9 -7 -9 -23 0 -23ZM0 -12V1', VERDE),
  S('M8 0L36 -42L66 0ZM-52 0L-6 -58L44 0Z', 'M-52 0L-6 -58L-15 -24L-22 0ZM36 -42L20 -18L32 0H44L38 -8L26 -22Z', 'M22 -23L36 -42L66 0M-52 0L-6 -58L44 0M-54 0H68M-6 -58L-13 -26L-20 0', ROCCIA),
  S('M8 0L36 -40L66 0ZM-52 0L-6 -54L44 0Z', 'M-52 0L-6 -54L-15 -24L-22 0ZM36 -40L20 -18L32 0H44L38 -8L26 -22Z', 'M22 -22L36 -40L66 0M-52 0L-6 -54L44 0M-54 0H68M-6 -54L-13 -26L-20 0', ROCCIA),
  S('M-20 0Q-4 -14 18 0Z', 'M-20 0Q-4 -14 0 -8Q-8 -6 -6 0Z', 'M-20 0Q-4 -14 18 0M-2 -8Q2 -4 8 -2', ['#ecd9a0', '#d3b878']),
  S('M-3 0V-20Q0 -24 3 -20V0Z', 'M-3 0V-20Q-1 -23 0 -22V0Z', 'M-3 0V-20Q0 -24 3 -20V0M-3 -7H-9V-14M3 -10H9V-17', VERDE),
  S('M-15 -13Q0 -25 15 -13Q0 -9 -15 -13Z', 'M-15 -13Q-8 -20 0 -20Q-6 -14 -4 -11Z', 'M-15 -13Q0 -25 15 -13Q0 -9 -15 -13ZM0 -11V1M0 -6L6 -12M0 -6L-6 -12', VERDE)];
const NEVE = new Path2D('M-20 -40L-6 -58L10 -40L3 -43L-3 -36L-9 -42L-14 -36ZM29 -32L36 -42L44 -31L38 -33L34 -29Z');
/** Una curva morbida per i punti di una strada. */
function curva(c, p) { c.moveTo(...p[0]); if (p.length < 3) return p[1] && c.lineTo(...p[1]); for (let i = 1; i < p.length - 1; i++) { const u = i === p.length - 2, a = p[i], b = p[i + 1]; c.quadraticCurveTo(a[0], a[1], u ? b[0] : (a[0] + b[0]) / 2, u ? b[1] : (a[1] + b[1]) / 2); } }
/** Punti fitti lungo la stessa curva, con la strada fatta fin lì: su questi cammina il segnalino. */
function passi(p) {
  const o = [p[0]], Q = (a, q, b) => { for (let t = 0.125; t < 1.001; t += 0.125) o.push([(1 - t) ** 2 * a[0] + 2 * t * (1 - t) * q[0] + t * t * b[0], (1 - t) ** 2 * a[1] + 2 * t * (1 - t) * q[1] + t * t * b[1]]); };
  if (p.length < 3) { if (p[1]) Q(p[0], [(p[0][0] + p[1][0]) / 2, (p[0][1] + p[1][1]) / 2], p[1]); } else for (let i = 1, a = p[0]; i < p.length - 1; i++) { const b = i === p.length - 2 ? p[i + 1] : [(p[i][0] + p[i + 1][0]) / 2, (p[i][1] + p[i + 1][1]) / 2]; Q(a, p[i], b); a = b; }
  let s = 0; return o.map((x, i) => [x[0], x[1], s += i ? Math.hypot(x[0] - o[i - 1][0], x[1] - o[i - 1][1]) : 0]);
}

const lungo = (p) => p.slice(1).reduce((s, q, i) => s + Math.hypot(q[0] - p[i][0], q[1] - p[i][1]), 0);
/** La parte già percorsa di una strada: si cammina sulla curva disegnata, non sulla spezzata che manda il server. */
function tratto(intera, fatta) { const l = passi(intera), quota = l.at(-1)[2] * Math.min(1, lungo(fatta) / (lungo(intera) || 1)); return quota >= l.at(-1)[2] - 0.01 ? l : [...l.filter((p) => p[2] < quota), l.find((p) => p[2] >= quota)]; }

class Carta {
  /** `d`: la geografia, o null se non si è caricata: strade e luoghi restano usabili sulla pergamena vuota. */
  constructor(d) {
    this.d = d; this.vista = { x: 0, y: 0, z: 1 }; this.vie = []; this.luoghi = []; this.fatta = null; this.gruppo = null;
    this.fondo = el('canvas', { class: 'fondo', tabindex: 0, role: 'img' }); this.sopra = el('canvas', { class: 'strade-carta', 'aria-hidden': 'true' }); this.segnalino = el('div', { class: 'segnalino', 'aria-hidden': 'true' }); this.puntine = el('div', { class: 'puntine', 'aria-hidden': 'true' });
    this.e = el('div', { class: 'mondo' }, this.fondo, this.sopra, this.puntine, this.segnalino); this.mira(); this.occhio = new ResizeObserver(() => this.misura()); this.occhio.observe(this.e);
  }
  chiudi() { this.occhio.disconnect(); }
  misura() { const r = this.e.getBoundingClientRect(), k = Math.min(2, devicePixelRatio || 1); if (!r.width || (this.w === r.width && this.h === r.height && this.k === k)) return; Object.assign(this, { w: r.width, h: r.height, k }); for (const t of [this.fondo, this.sopra]) { t.width = Math.round(this.w * k); t.height = Math.round(this.h * k); } if (this.quadro) this.inquadra(...this.quadro); else this.disegna(); }
  /** Porta dentro la parte libera della carta tutti i punti. */
  inquadra(punti, massimo = 11) {
    this.quadro = [punti, massimo]; if (!this.w) return; const m = this.margini?.(this.w, this.h) || [40, 40, 40, 40], xs = punti.map((p) => p[0]), ys = punti.map((p) => p[1]), a = Math.min(...xs), b = Math.max(...xs), c = Math.min(...ys), e = Math.max(...ys), w = this.w - m[1] - m[3], h = this.h - m[0] - m[2];
    const z = limita(Math.min(w / Math.max(b - a, 1), h / Math.max(e - c, 1)), ZOOM[0], massimo); this.vista = { z, x: (a + b) / 2 - (m[3] + w / 2 - this.w / 2) / z, y: (c + e) / 2 - (m[0] + h / 2 - this.h / 2) / z }; this.disegna();
  }
  sposta(dx, dy) { this.quadro = null; this.vista.x -= dx / this.vista.z; this.vista.y -= dy / this.vista.z; this.presto(); }
  ingrandisci(k, x = this.w / 2, y = this.h / 2) { this.quadro = null; const v = this.vista, z = limita(v.z * k, ...ZOOM), a = v.x + (x - this.w / 2) / v.z, b = v.y + (y - this.h / 2) / v.z; this.vista = { z, x: a - (x - this.w / 2) / z, y: b - (y - this.h / 2) / z }; this.presto(); }
  presto() { this.attesa ??= requestAnimationFrame(() => { this.attesa = null; this.disegna(); }); }
  schermo([x, y]) { const v = this.vista; return [(x - v.x) * v.z + this.w / 2, (y - v.y) * v.z + this.h / 2]; }
  mira() {
    const t = this.fondo, dita = new Map(); let mosso = 0;
    t.onpointerdown = (e) => { t.setPointerCapture(e.pointerId); dita.set(e.pointerId, [e.offsetX, e.offsetY]); mosso = 0; };
    t.onpointermove = (e) => {
      const p = dita.get(e.pointerId); if (!p) return; const n = [e.offsetX, e.offsetY], altro = [...dita].find(([i]) => i !== e.pointerId)?.[1]; mosso += Math.hypot(n[0] - p[0], n[1] - p[1]);
      if (altro) { const d = (q) => Math.hypot(q[0] - altro[0], q[1] - altro[1]); this.ingrandisci(d(n) / Math.max(8, d(p)), (n[0] + altro[0]) / 2, (n[1] + altro[1]) / 2); this.sposta((n[0] - p[0]) / 2, (n[1] - p[1]) / 2); } else if (mosso > 4) { t.classList.add('presa'); this.sposta(n[0] - p[0], n[1] - p[1]); } dita.set(e.pointerId, n);
    };
    t.onpointerup = t.onpointercancel = (e) => { dita.delete(e.pointerId); t.classList.remove('presa'); }; t.addEventListener('wheel', (e) => { e.preventDefault(); this.ingrandisci(1.0016 ** -limita(e.deltaY, -240, 240), e.offsetX, e.offsetY); }, { passive: false });
    t.onkeydown = (e) => { const f = { ArrowLeft: [70, 0], ArrowRight: [-70, 0], ArrowUp: [0, 70], ArrowDown: [0, -70] }[e.key]; if (f) this.sposta(...f); else if (e.key === '+' || e.key === '=') this.ingrandisci(1.3); else if (e.key === '-') this.ingrandisci(1 / 1.3); else return; e.preventDefault(); e.stopPropagation(); };
  }
  disegna() { if (!this.w) return; this.terreno(); this.posa(); this.strade(); }
  terreno() {
    const { d, k, w, h, vista: v } = this, c = this.fondo.getContext('2d'); c.setTransform(k, 0, 0, k, 0, 0); c.fillStyle = d ? TINTE.mare : TINTE.terra; c.fillRect(0, 0, w, h); if (!d) return; const z = v.z, px = 1 / z, X = w / 2 - v.x * z, Y = h / 2 - v.y * z;
    // onde: piccoli tratti di china, fermi sulla carta
    const g = 46 / z > 12 ? 26 : 13; c.strokeStyle = '#2a1f1540'; c.lineWidth = 1.3; c.lineCap = c.lineJoin = 'round'; c.beginPath(); for (let i = Math.floor((v.x - w / 2 / z) / g); i <= (v.x + w / 2 / z) / g; i++) for (let j = Math.floor((v.y - h / 2 / z) / g); j <= (v.y + h / 2 / z) / g; j++) { const q = ((i * 73856093) ^ (j * 19349663)) >>> 0; if (q % 3) continue; const x = (i + (q % 17) / 17) * g * z + X, y = (j + (q % 13) / 13) * g * z + Y; c.moveTo(x, y); c.quadraticCurveTo(x + 5, y - 6, x + 10, y); c.quadraticCurveTo(x + 15, y - 6, x + 20, y); } c.stroke();
    c.setTransform(k * z, 0, 0, k * z, k * X, k * Y);
    for (const [q, tinta] of [[26, TINTE.acqua], [13, TINTE.riva]]) { c.strokeStyle = tinta; c.lineWidth = q * px; c.stroke(d.terra); } c.strokeStyle = '#2a1f1530'; c.lineWidth = px; c.fillStyle = TINTE.terra; c.fill(d.terra);
    c.save(); c.clip(d.terra); for (const [tinta, p] of d.biomi) { c.fillStyle = tinta; c.fill(p); }
    for (const [q, p] of d.fiumi) { const l = Math.max(q, 0.32); c.strokeStyle = '#2a1f1590'; c.lineWidth = l + 2 * px; c.stroke(p); } for (const [q, p] of d.fiumi) { c.strokeStyle = TINTE.fiume; c.lineWidth = Math.max(q, 0.32); c.stroke(p); } c.restore();
    c.fillStyle = TINTE.fiume; c.fill(d.laghi); c.strokeStyle = INK; c.lineWidth = 1.6 * px; c.stroke(d.laghi); c.lineWidth = 2.4 * px; c.stroke(d.terra);
    const via = this.vie.flatMap((q) => q.passi ||= passi(q.punti)).filter((_, i) => i % 3 === 0), libero = (x, y, r) => !via.some((p) => Math.abs(p[0] - x) < r && y - p[1] > -1.2 && y - p[1] < r * 1.2) && !this.luoghi.some((l) => Math.abs(l.punto[0] - x) < r + 2 && y - l.punto[1] > -3 && y - l.punto[1] < r + 4);
    for (const [t, x, y, s] of d.segni) {
      const a = x * z + X, b = y * z + Y; if (a < -90 || a > w + 90 || b < -10 || b > h + 130 || (z < 2 && t < 4 && (x * 7 + y) % 3 > 0)) continue; const q = SEGNI[t], f = t > 3 && t < 6 ? 0.78 : 1; if (!libero(x, y, (t > 3 && t < 6 ? 45 : 9) * s * f)) continue;
      c.setTransform(k * z * s * f, 0, 0, k * z * s * f, k * a, k * b); c.fillStyle = q.colori[0]; c.fill(q.pieno); c.fillStyle = q.colori[1]; c.fill(q.ombra); if (t === 4) { c.fillStyle = '#fbf6e8'; c.fill(NEVE); } c.strokeStyle = INK; c.lineWidth = (t > 3 && t < 6 ? 1.5 : 1.1) / (z * s * f); c.stroke(q.tratto);
    }
  }
  /** Città e nomi. I luoghi del viaggio hanno la precedenza; un nome che ne coprirebbe un altro non si scrive. */
  nomi(c) {
    const presi = this.coperti?.() || [], tocca = (r) => presi.some((p) => r[0] < p[0] + p[2] && p[0] < r[0] + r[2] && r[1] < p[1] + p[3] && p[1] < r[1] + r[3]), miei = new Set(this.luoghi.map((l) => l.nome)), z = this.vista.z;
    const casa = (x, y, r) => { for (const [dx, dy, q] of [[-6, 0, 0.85], [6, 1, 0.8], [0, 4, 1]]) { const a = x + dx * r, b = y + dy * r, l = 5 * q * r; c.beginPath(); c.rect(a - l, b - l, 2 * l, l * 1.3); c.fillStyle = '#f6ead0'; c.fill(); c.stroke(); c.beginPath(); c.moveTo(a - l * 1.35, b - l); c.lineTo(a, b - l * 2.3); c.lineTo(a + l * 1.35, b - l); c.closePath(); c.fillStyle = '#b4553a'; c.fill(); c.stroke(); } };
    const scrivi = (nome, x, y, corpo, mio) => {
      c.font = `${mio ? 700 : 'italic 600'} ${corpo}px Georgia,serif`; const l = c.measureText(nome).width, r = mio ? 23 : 17; for (const [a, b] of [[x + r, y + 4], [x - r - l, y + 4], [x - l / 2, y + r + corpo], [x - l / 2, y - r - 6]]) { const q = [a - 3, b - corpo, l + 6, corpo * 1.35]; if (a < 4 || a + l > this.w - 4 || tocca(q)) continue; presi.push(q); c.lineWidth = 4.5; c.strokeStyle = '#f3e7c8e6'; c.strokeText(nome, a, b); c.fillStyle = INK; c.fillText(nome, a, b); return; }
    };
    c.lineJoin = 'round'; const pronti = [...this.luoghi.map((l) => [l.nome, ...l.punto, 0, true]), ...(this.d?.citta || []).filter((q) => !miei.has(q[0]))].map(([n, x, y, cap, mio]) => [n, ...this.schermo([x, y]), cap, mio]).filter(([, x, y]) => x > -30 && y > -30 && x < this.w + 30 && y < this.h + 30);
    for (const [, x, y, , mio] of pronti) if (mio) presi.push([x - 18, y - 18, 36, 36]); for (const [, x, y, cap, mio] of pronti) { c.lineWidth = 1.3; c.strokeStyle = INK; casa(x, y, mio ? 0.75 : limita(z / 5, 0.6, 1.15) * (cap ? 1.35 : 1)); if (cap) { c.fillStyle = '#d9a441'; c.beginPath(); c.arc(x, y - 15, 3.4, 0, 7); c.fill(); c.stroke(); } }
    for (const [n, x, y, cap, mio] of pronti) scrivi(n, x, y, mio ? 17 : cap ? 16 : 14, mio);
  }
  /** Le strade proposte, quella già fatta e sopra i nomi, che devono restare leggibili. */
  strade() {
    const { k, w, h } = this, c = this.sopra.getContext('2d'); c.setTransform(k, 0, 0, k, 0, 0); c.clearRect(0, 0, w, h); c.lineCap = c.lineJoin = 'round';
    const traccia = (p, l, tinta, tratti = []) => { c.beginPath(); curva(c, p.map((q) => this.schermo(q))); c.lineWidth = l; c.strokeStyle = tinta; c.setLineDash(tratti); c.stroke(); c.setLineDash([]); };
    for (const v of this.vie.filter((v) => !v.scelta)) { traccia(v.punti, 5, '#f3e7c8b0'); traccia(v.punti, 2.4, v.vicina ? '#7a4b2a' : '#5b473290', v.vicina ? [9, 7] : [2, 7]); }
    for (const v of this.vie.filter((v) => v.scelta)) { traccia(v.punti, 9, '#f7ecd0'); traccia(v.punti, 4.6, ROSSO, [13, 9]); }
    if (this.fatta?.length > 1) { for (const [l, t] of [[10, '#f7ecd0'], [5.2, ROSSO]]) { c.beginPath(); this.fatta.forEach((q, i) => c[i ? 'lineTo' : 'moveTo'](...this.schermo(q))); c.lineWidth = l; c.strokeStyle = t; c.stroke(); } }
    this.nomi(c);
  }
  /** Rimette al loro posto segnalino e puntine. */
  posa() { const metti = (e, p) => { const [x, y] = this.schermo(p); e.style.transform = `translate(${x.toFixed(1)}px,${y.toFixed(1)}px)`; }; if (this.gruppo) metti(this.segnalino, this.gruppo); for (const e of this.puntine.children) metti(e, e.punto); }
}

/* ---------- la vista ---------- */
// Dove si dorme: la tenda col fuoco, o l’insegna di una locanda.
const TENDA = '<path class="luce" d="M62 74a16 7 0 1 0 .1 0"/><path fill="#d9b77a" d="M8 78 38 22 70 78Z"/><path fill="#8a5a34" d="M38 22 27 78H50Z"/><path d="M8 78 38 22 70 78ZM38 22 27 78M38 22 50 78M38 22 34 12M38 22 43 12"/><path fill="#e8792b" d="M82 80c-9-3-8-12-3-18 1 5 4 4 4-3 7 6 10 17-1 21Z"/><path d="M72 84 93 78M72 78 93 84"/>';
const LOCANDA = '<path class="luce" d="M50 88a40 8 0 1 0 .1 0"/><path fill="#f6ead0" d="M20 44H80V86H20Z"/><path fill="#b4553a" d="M12 46 50 14 88 46Z"/><path d="M20 46V86H80V46M12 46 50 14 88 46Z"/><path fill="#7a4b2a" d="M42 86V64H58V86Z"/><path fill="#ffd36b" d="M27 54H37V65H27ZM63 54H73V65H63Z"/><path d="M42 86V64H58V86M27 54H37V65H27ZM63 54H73V65H63ZM32 54V65M68 54V65"/>';
/** Montato accanto al segnalino, su una carta più scura. */
function campo(carta, paese) { const s = el('div', { class: 'bivacco' }); s.innerHTML = `<svg viewBox="0 0 100 100">${paese ? LOCANDA : TENDA}</svg>`; carta.segnalino.append(s); return s; }
const ombra = (carta) => { const b = el('div', { class: 'buio', 'aria-hidden': 'true' }); carta.segnalino.before(b); return b; };
let ora = null; // { e, carta, v, animata }
function smonta(x = ora) { if (!x) return; x.carta.chiudi(); x.e.remove(); if (ora === x) ora = null; }
/** La parte della carta non coperta dal pannello: sopra sul telefono, a sinistra altrove. */
const margini = (e) => (w, h) => { const p = e.querySelector('.pannello-viaggio').getBoundingClientRect(), q = e.getBoundingClientRect(); return w <= 700 ? [64, 48, q.bottom - p.top + 34, 48] : [90, q.right - p.left + 70, 74, 90]; };
const tacche = (n) => el('span', { class: 'pericoli r' + n, 'aria-hidden': 'true' }, [1, 2, 3].map((i) => el('i', { class: i <= n ? 'su' : '' })));

/** Disegna la carta nella pagina. `gioca` fa una mossa, `annuncia` parla allo screen reader. `valida` dice se la vista è ancora questa. */
export async function mostra(gioco, q, { gioca, annuncia, conferma, valida }) {
  const d = await carica(); if (!valida()) return; const v = q.vista.viaggio, primo = q.vista.gruppo.find((p) => p.id === q.st.protagonista) || q.vista.gruppo[0], carta = new Carta(d), scelta = v.fase === 'scelta';
  const pannello = el('div', { class: 'pannello-viaggio' }), giorno = el('p', { class: 'giorno' }, oggi(v)), e = el('section', { class: 'viaggio', 'aria-label': 'Carta del viaggio' }, carta.e, el('p', { class: 'cartiglio', 'aria-hidden': 'true' }, d && [el('b', {}, d.titolo[0]), d.titolo[1]]), pannello), tasto = (t, nome, f) => el('button', { type: 'button', 'aria-label': nome, title: nome, onclick: f }, t);
  smonta(); ora = { e, carta, v, animata: null }; carta.margini = margini(e);
  carta.coperti = () => { const q = e.getBoundingClientRect(); return [...e.querySelectorAll(`.cartiglio,.comandi-carta,.pannello-viaggio${e.classList.contains('va') ? '' : ',.pedina .faccia'}`)].filter((x) => x.checkVisibility({ visibilityProperty: true })).map((x) => { const r = x.getBoundingClientRect(); return [r.x - q.x, r.y - q.y, r.width, r.height]; }); };
  carta.fondo.setAttribute('aria-label', `Carta dei Giardini Erranti. ${v.qui.nome ? `Il gruppo è a ${v.qui.nome}.` : 'Il gruppo è in cammino.'} Con le frecce la sposti, con più e meno la ingrandisci.`);
  e.append(el('div', { class: 'comandi-carta' }, tasto('+', 'Ingrandisci la carta', () => carta.ingrandisci(1.35)), tasto('−', 'Rimpicciolisci la carta', () => carta.ingrandisci(1 / 1.35)), tasto('◎', 'Torna al gruppo', () => carta.inquadra(quadro()))));
  carta.gruppo = v.qui.punto; carta.segnalino.append(el('div', { class: 'pedina' }, q.vista.gruppo.filter((p) => p !== primo && p.pf > 0).slice(0, 3).map((p) => faccia(volto(p), p.nome, 'mini')), faccia(volto(primo), primo.nome)));
  if (v.notte || v.fase === 'campo') { campo(carta); ombra(carta).style.opacity = 0.55; }
  v.monete = q.vista.monete; let quadro; if (scelta) quadro = destinazioni(pannello, giorno, carta, v, gioca, annuncia); else if (v.fase === 'campo') quadro = sera(pannello, giorno, carta, v, gioca, conferma, annuncia, q.vista.fede?.riposo_ceduto); else quadro = fermo(pannello, giorno, carta, v, gioca);
  gioco.replaceChildren(e); carta.misura(); carta.inquadra(quadro()); (e.querySelector('[data-primo]') || pannello.querySelector('h2')).focus({ preventScroll: true });
}
let daCapo = null; // comprando le razioni la carta si ridisegna: si ritrova la strada che si stava guardando
/** Le razioni che si hanno e, dove c’è una locanda, quelle che si possono comprare: per uno o più giorni, per tutti. */
function dispensa(v, manca, gioca, prima) {
  const { razioni, persone, prezzo } = v.cibo, quante = el('p', {}, el('b', {}, conta(razioni, 'razione', 'razioni')), razioni >= persone ? `: ${conta(Math.floor(razioni / persone), 'giorno', 'giorni')} per tutti` : razioni ? ': non bastano per una sera' : '', prezzo && `. Avete ${conta(v.monete, 'moneta', 'monete')}.`); if (!prezzo) return el('div', { class: 'dispensa' }, quante);
  const giorni = limita(Math.ceil(manca / persone) || 1, 1, prezzo.length), b = el('button', { type: 'button', onclick: () => { prima(); gioca({ t: 'razioni', n: +scelta.value * persone }); } }, 'Compra'), puo = () => { b.disabled = prezzo[scelta.value - 1] > v.monete; }, scelta = el('select', { 'aria-label': 'Quante razioni comprare', onchange: puo }, prezzo.map((c, i) => el('option', { value: i + 1, selected: i + 1 === giorni || null }, `${conta((i + 1) * persone, 'razione', 'razioni')}, ${conta(c, 'moneta', 'monete')}`))); puo();
  return el('div', { class: 'dispensa' }, quante, el('div', {}, scelta, b));
}
function destinazioni(pannello, giorno, carta, v, gioca, annuncia) {
  let meta = null, via = null, forte = false; const viaggi = v.mete.filter((m) => !m.resta), conferma = el('div', { class: 'parti' }), borsa = el('div', {}), lista = el('div', { class: 'mete', role: 'group', 'aria-label': 'Destinazioni' }), righe = new Map();
  carta.luoghi = [{ nome: v.qui.nome, punto: v.qui.punto }, ...viaggi.map((m) => ({ nome: m.nome, punto: m.punto }))];
  const vie = () => { carta.vie = viaggi.flatMap((m) => m.strade.map((s) => ({ punti: s.punti, scelta: m === meta && s === via, vicina: m === meta }))); }, piena = () => [v.qui.punto, ...(meta && !meta.resta ? [meta] : viaggi).flatMap((m) => [m.punto, ...m.strade.flatMap((s) => s.punti)])];
  const quando = () => (forte ? via.forzata : via.arrivo), passo = (s) => `${durata(s.minuti, v.giornata)} · ${chilometri(s.km)} · arrivo ${arrivo(s.arrivo, v.giornata)}`;
  const servono = () => (forte ? via.forzata : via)?.servono || 0, provviste = (n) => n > 0 && el('span', { class: 'provviste' + (n > v.cibo.razioni ? ' poche' : '') }, `${n === 1 ? 'Serve 1 razione' : `Servono ${n} razioni`}, ne avete ${v.cibo.razioni}`);
  function parti() {
    borsa.replaceChildren(dispensa(v, via ? servono() - v.cibo.razioni : 0, gioca, () => { daCapo = { qui: v.qui.nome, verso: meta?.verso, via: via?.via }; }));
    const nome = meta?.nome, tardi = via && v.scadenza && quando().giorno > v.scadenza, p = tardi && el('p', { class: 'tardi', role: 'alert' }, `Arriveresti il giorno ${quando().giorno}: è tardi, il termine è il giorno ${v.scadenza}.`);
    const marcia = via?.forzata && el('label', { class: 'marcia' }, el('input', { type: 'checkbox', checked: forte || null, onchange: (x) => { forte = x.target.checked; parti(); lista.querySelector('.marcia input').focus({ preventScroll: true }); annuncia(`Arrivo ${arrivo(quando(), v.giornata)}, ${notti(quando())}.`); } }), el('span', { class: 'corpo-via' }, el('b', {}, 'Marcia forzata'), el('small', {}, `Dieci ore al giorno: arrivo ${arrivo(via.forzata, v.giornata)}, ${notti(via.forzata) || 'senza dormire fuori'}. Chi non regge finisce allo stremo.`), provviste(via.forzata.servono)));
    lista.querySelector('.marcia')?.remove(); if (marcia) righe.get(meta).vie.find(([x]) => x === via)[2].after(marcia);
    const fame = via && servono() > v.cibo.razioni && el('p', { class: 'tardi' }, `${servono() - v.cibo.razioni === 1 ? 'Manca 1 razione' : `Mancano ${servono() - v.cibo.razioni} razioni`}: qualcuno salterà la cena.`);
    conferma.replaceChildren(...[p, fame, el('button', { type: 'button', class: 'pri grande', disabled: meta && (meta.resta || via) ? null : true, onclick: () => gioca({ t: 'parti', verso: meta.verso, via: via?.via || '', ...(forte && { forzata: true }) }) }, !meta ? 'Scegli dove andare' : meta.resta ? `Resta a ${nome}` : via ? `Parti per ${nome}` : 'Scegli la strada')].filter(Boolean));
  }
  function prendi(m, s, parla = true) {
    const nuova = m !== meta; meta = m; forte = false; via = s || (m.strade.length === 1 ? m.strade[0] : null); for (const [x, r] of righe) { r.e.classList.toggle('presa', x === m); r.strade.hidden = x !== m; r.radio.checked = x === m; r.vie.forEach(([y, i]) => { i.checked = y === via; }); } for (const p of carta.puntine.children) p.classList.toggle('presa', p.meta === m);
    vie(); if (nuova && !m.resta) carta.inquadra(piena()); else carta.disegna(); parti(); if (parla) { (righe.get(m).vie.find(([x]) => x === via && m.strade.length > 1)?.[2] || righe.get(m).e).scrollIntoView({ block: 'nearest', behavior: calmo() ? 'auto' : 'smooth' }); annuncia(m.resta ? `Restate a ${m.nome}.` : via ? `${m.nome}, ${via.nome}: ${durata(via.minuti, v.giornata)}, arrivo ${arrivo(via.arrivo, v.giornata)}${via.arrivo.notti ? `, ${notti(via.arrivo)}` : ''}. ${RISCHI[via.rischio]}.` : `${m.nome}: ${m.strade.length} strade.`); }
  }
  for (const m of v.mete) {
    const vie = m.strade.map((s) => {
      const i = el('input', { type: 'radio', name: 'strada-' + m.verso, onchange: () => prendi(m, s) });
      return [s, i, el('label', { class: 'via' }, i, el('span', { class: 'corpo-via' }, el('b', {}, s.nome), s.per.length > 0 && el('small', {}, `Passando per ${s.per.join(' e ')}.`), s.motivo && el('small', {}, s.motivo), el('span', { class: 'conti' }, passo(s)), s.arrivo.notti > 0 && el('span', { class: 'notti' }, notti(s.arrivo)), provviste(s.servono), el('span', { class: 'quanto-rischio' }, tacche(s.rischio), RISCHI[s.rischio])))];
    });
    const radio = el('input', { type: 'radio', name: 'meta', onchange: () => prendi(m) }), strade = el('div', { class: 'vie', role: 'radiogroup', 'aria-label': `Strade per ${m.nome}`, hidden: true }, vie.map((x) => x[2])), corta = m.strade.reduce((a, s) => (!a || s.minuti < a.minuti ? s : a), null);
    const r = { radio, strade, vie, e: el('div', { class: 'meta' }, el('label', { class: 'nome-meta' }, radio, el('b', {}, m.resta ? `Resta a ${m.nome}` : m.nome), corta && el('span', {}, `${m.strade.length > 1 ? 'da ' : ''}${durata(corta.minuti, v.giornata)}`)), strade) }; righe.set(m, r); lista.append(r.e);
    if (!m.resta) { const p = el('button', { type: 'button', tabindex: -1, class: 'puntina', onclick: () => prendi(m) }, el('i', {})); p.punto = m.punto; p.meta = m; carta.puntine.append(p); }
  }
  pannello.append(giorno, el('h2', { tabindex: -1 }, 'Dove si va?'), el('p', { class: 'qui' }, `Siete a ${v.qui.nome}.`), lista, borsa, conferma); vie(); parti(); const era = daCapo?.qui === v.qui.nome && v.mete.find((m) => m.verso === daCapo.verso); if (era) prendi(era, era.strade.find((s) => s.via === daCapo.via), false); else if (v.mete.length === 1) prendi(v.mete[0], null, false); daCapo = null; ora.scegli = (i) => v.mete[i] && prendi(v.mete[i]);
  return piena;
}
/**
 * La sera al campo: chi mangia, poi si dorme o si tira dritto. Se c’è da mangiare per tutti basta un clic; se no si sceglie, e sotto si legge che cosa rischia ognuno.
 * Le regole e le probabilità arrivano dal server: qui si mostrano soltanto.
 */
function sera(pannello, giorno, carta, v, gioca, conferma, annuncia, ceduto) {
  const { verso, campo: c } = v, n = c.persone.length, tutti = c.cibo >= n, bisogno = [...c.persone].sort((a, b) => b.stremo - a.stremo || b.fame - a.fame), presi = new Set(bisogno.slice(0, c.cibo).map((p) => p.id));
  let cena = tutti ? 'tutti' : !c.cibo ? 'nessuno' : c.cibo >= Math.ceil(n / 2) ? 'meta' : 'scelti'; carta.luoghi = [{ nome: verso.nome, punto: verso.punto }]; carta.vie = [{ punti: verso.punti, scelta: true }];
  const salta = (p) => (cena === 'tutti' || (cena === 'scelti' && presi.has(p.id)) ? null : cena === 'meta' ? p.meta : p.digiuno), consumo = () => (cena === 'tutti' ? n : cena === 'meta' ? Math.ceil(n / 2) : cena === 'scelti' ? presi.size : 0);
  const fine = c.massimo >= 6 ? (c.muore ? 'morire' : 'crollare') : '', rischia = (p, veglia) => fine && p.stremo + (salta(p)?.cd ? 1 : 0) + (veglia ? p.veglia : 0) >= 6, nomi = (l) => elenco(l.map((p) => p.nome));
  const effetti = el('ul', { class: 'conseguenze', role: 'status' }), dorme = el('button', { type: 'button', class: 'pri grande', 'data-primo': '', onclick: () => vai(true) }), prosegue = el('button', { type: 'button', onclick: () => vai(false) }), nota = el('p', { class: 'veglia' });
  async function vai(dormi) {
    const male = c.persone.filter((p) => rischia(p, !dormi)); if (male.length && !(await conferma(`${nomi(male)} ${male.length > 1 ? 'sono' : 'è'} allo stremo: così ${male.length > 1 ? 'possono' : 'può'} ${fine}. Volete farlo lo stesso?`, dormi ? 'Dormiamo così' : 'Tiriamo dritto'))) return;
    gioca({ t: 'campo', mangia: cena === 'tutti' || cena === 'meta' ? cena : cena === 'scelti' ? [...presi] : [], dormi, ...(male.length && { sicuro: true }) });
  }
  function scrivi() {
    const giu = c.persone.map((p) => [p, salta(p)]).filter(([, s]) => s), tiene = giu.filter(([, s]) => !s.cd).map(([p]) => p), righe = giu.filter(([, s]) => s.cd).map(([p, s]) => el('li', { class: rischia(p, false) ? 'grave' : '' }, el('b', {}, p.nome), `: tiro salvezza su Costituzione, CD ${s.cd} (${s.riesce}%). Se fallisce, allo stremo di livello ${p.stremo + 1}.`));
    if (tiene.length) righe.push(el('li', {}, el('b', {}, nomi(tiene)), tiene.length > 1 ? ': per stasera reggono, domani avranno più fame.' : ': per stasera regge, domani avrà più fame.')); const sale = giu.length ? c.persone.filter((p) => !salta(p) && p.stremo) : c.persone.filter((p) => p.stremo);
    effetti.replaceChildren(...righe, ...(sale.length ? [el('li', {}, `Se dormite, ${nomi(sale)} ${sale.length > 1 ? 'si riprendono' : 'si riprende'} di un livello.`)] : [])); effetti.hidden = !effetti.children.length;
    const resta = c.cibo - consumo(); dorme.textContent = consumo() ? 'Mangiate e dormite' : 'Dormite a digiuno'; prosegue.textContent = consumo() ? 'Mangiate e tirate dritto' : 'Tirate dritto a digiuno'; avanzo.textContent = consumo() ? (resta ? `Dopo cena ne ${resta === 1 ? 'resta 1' : `restano ${resta}`}.` : 'Dopo cena non resta niente.') : '';
    const svegli = c.persone.filter((p) => p.veglia > 0), liv = Math.max(0, ...svegli.map((p) => p.veglia)), grave = c.persone.filter((p) => rischia(p, true)); nota.replaceChildren(`Tirando dritto non riposate e ${svegli.length === n ? 'tutti peggiorano' : `${nomi(svegli)} ${svegli.length > 1 ? 'peggiorano' : 'peggiora'}`} di ${conta(liv, 'livello', 'livelli')} allo stremo, senza tiro. Arrivo ${c.dritto.giorno > v.giorno ? arrivo({ ...c.dritto, notti: 1 }, v.giornata) : 'prima dell’alba'}.`, grave.length > 0 && fine ? el('b', {}, ` ${nomi(grave)} ${grave.length > 1 ? 'possono' : 'può'} ${fine}.`) : '');
  }
  const caselle = bisogno.map((p) => el('label', {}, el('input', { type: 'checkbox', checked: presi.has(p.id) || null, onchange: (e) => { if (e.target.checked) presi.add(p.id); else presi.delete(p.id); quali(); scrivi(); } }), el('span', {}, p.nome, p.stremo > 0 && el('small', {}, `allo stremo, livello ${p.stremo}`), p.fame > 1 && el('small', {}, 'a digiuno da ieri')))), chi = el('div', { class: 'chi-mangia', role: 'group', 'aria-label': 'Chi mangia' }, caselle), quali = () => { for (const x of caselle) { const i = x.firstChild; i.disabled = !i.checked && presi.size >= c.cibo; } }; quali();
  const voci = [tutti && ['tutti', 'Mangiano tutti', conta(n, 'razione', 'razioni')], c.cibo >= Math.ceil(n / 2) && ['meta', 'Dividete: mezza razione a testa', conta(Math.ceil(n / 2), 'razione', 'razioni')], c.cibo > 0 && ['scelti', 'Scegliete chi mangia', 'una razione a testa']].filter(Boolean), aggiorna = (k) => { cena = k; chi.hidden = k !== 'scelti'; scrivi(); annuncia(effetti.innerText || 'Nessuna conseguenza.'); };
  const menu = el('div', { class: 'cena', role: 'radiogroup', 'aria-label': 'Chi mangia stasera' }, voci.map(([k, nome, q]) => [el('label', {}, el('input', { type: 'radio', name: 'cena', value: k, checked: k === cena || null, onchange: () => aggiorna(k) }), el('span', {}, nome, q && el('small', {}, q))), k === 'scelti' && chi])); chi.hidden = cena !== 'scelti';
  const avanzo = el('span', {}), peggio = Math.max(0, ...c.persone.map((p) => p.stremo));
  pannello.classList.add('breve', 'sera'); pannello.append(...[giorno, el('h2', { tabindex: -1 }, 'La sera al campo'), el('p', { class: 'qui' }, `Ancora ${durata(verso.minuti, v.giornata)} di strada per ${verso.nome}.`),
    c.trovato && el('p', { class: 'trovato' }, `Per strada ${c.trovato.chi} ha trovato da mangiare per ${c.trovato.n === 1 ? 'uno' : c.trovato.n}.`), el('p', { class: 'cibo' + (tutti ? '' : ' poco') }, el('b', {}, c.cibo ? `${c.cibo === 1 ? 'C’è' : 'Ci sono'} ${conta(c.cibo, 'razione', 'razioni')}` : 'Non c’è niente da mangiare'), `, siete in ${n}. `, avanzo),
    el('div', { class: 'mete' }, tutti ? el('details', {}, el('summary', {}, 'Cambia la cena'), menu) : c.cibo > 0 && menu, peggio > 0 && el('p', { class: 'stremo' }, `Allo stremo, livello ${peggio}: ${STREMO.slice(0, peggio).join(', ')}.`)), el('div', { class: 'parti' }, effetti, ceduto && el('p', { class: 'riposo-ceduto' }, 'Hai rinunciato a questo riposo lungo: se dormite, nessuno recupera le forze.'), dorme, prosegue, nota)].filter(Boolean));
  scrivi(); return () => [v.qui.punto, ...verso.punti];
}
function fermo(pannello, giorno, carta, v, gioca) {
  const { verso, indietro } = v; carta.luoghi = [{ nome: verso.nome, punto: verso.punto }]; carta.vie = [{ punti: verso.punti, scelta: true }];
  pannello.classList.add('breve'); pannello.append(giorno, el('h2', { tabindex: -1 }, v.notte ? 'Al campo, di notte' : `In cammino verso ${verso.nome}`), el('p', { class: 'qui' }, verso.minuti > 0 ? `Ancora ${durata(verso.minuti, v.giornata)} di strada${v.notte ? ` per ${verso.nome}` : ''}. Arrivo ${arrivo(verso.arrivo, v.giornata)}${verso.arrivo.notti ? `, ${notti(verso.arrivo)}` : ''}.` : 'Siete quasi arrivati.'), verso.deviata && el('p', { class: 'qui' }, 'Avete cambiato strada.'),
    v.fase !== 'dado' && el('div', { class: 'parti' }, el('button', { type: 'button', class: 'pri grande', 'data-primo': '', onclick: () => gioca({ t: 'riprendi' }) }, v.notte && !v.dritto ? 'Torna a dormire' : 'Riprendi il cammino'), indietro && el('button', { type: 'button', onclick: () => gioca({ t: 'rientra' }) }, `Torna a ${indietro.nome}`, el('small', {}, durata(indietro.minuti, v.giornata)))));
  pannello.replaceChildren(...[...pannello.childNodes].filter((n) => n.nodeType === 1)); return () => [v.qui.punto, ...verso.punti];
}

/* ---------- il cammino ---------- */
/** Il gruppo percorre la strada. Finisce quando arriva o quando qualcosa lo ferma; clic, Spazio, Invio ed Esc saltano. La carta resta sopra la pagina e si apre da sola quando sotto c’è la scena. */
export async function cammina(ev, annuncia, dopo) {
  const x = ora; if (!x?.e.isConnected || !ev.punti.length) return; const { e, carta, v } = x, ritorno = v.indietro?.nome === ev.a && v.verso.nome === ev.da, intera = (!ritorno && carta.vie.find((s) => s.scelta)?.punti) || ev.punti, l = tratto(intera, ev.punti), tot = l.at(-1)[2], fine = l.at(-1), lento = !calmo() && (tot > 0 || ev.soste.length), ferma = ev.fine === 'incontro' || ev.fine === 'tiro', incontro = ev.fine === 'incontro'; let salta = false;
  e.classList.add('va'); const riga = el('p', { class: 'didascalia' }, `Verso ${ev.a}`), b = el('button', { type: 'button', class: 'salta', onclick: () => { salta = true; } }, 'Salta ', el('kbd', {}, 'Spazio')), buio = ombra(carta); e.querySelectorAll('.bivacco').forEach((x) => x.remove()); buio.previousElementSibling?.matches('.buio') && buio.previousElementSibling.remove(); e.append(el('div', { class: 'in-cammino' }, riga, b)); b.focus({ preventScroll: true });
  const tasto = (k) => { if ([' ', 'Enter', 'Escape'].includes(k.key)) { k.preventDefault(); k.stopImmediatePropagation(); if (!k.repeat) salta = true; } }; addEventListener('keydown', tasto, true); e.addEventListener('click', () => { salta = true; });
  carta.margini = (w, h) => (w <= 700 ? [70, 50, 150, 50] : [110, 90, 130, 90]); carta.vie = [{ punti: intera, scelta: true }]; carta.puntine.replaceChildren(); carta.inquadra([...ev.punti, ...intera], 12);
  if (lento) {
    // tutto il viaggio sta in sei secondi: più notti ci sono, più passano in fretta
    const soste = ev.soste.map((q) => ({ ...q, s: tot * Math.min(1, lungo(ev.punti.slice(0, q.dopo + 1)) / (lungo(ev.punti) || 1)) })), ms = limita(1500 + tot * 16, 1700, 3600), notte = Math.min(1150, (5600 - ms) / (soste.length || 1)); let i = 0, s = 0;
    const tempo = async (ms, passo) => { for (const da = performance.now(); !salta && e.isConnected; ) { const t = limita((await foglio() - da) / ms, 0, 1); passo(t); if (t >= 1) return; } };
    const vai = async (a) => { const da = s; if (a - da < 0.01) return; carta.segnalino.classList.add('cammina'); await tempo(Math.max(350, ms * (a - da) / tot), (t) => { s = da + (a - da) * (t < 0.5 ? 2 * t * t : 1 - 2 * (1 - t) ** 2); while (i < l.length - 2 && l[i + 1][2] < s) i++; const p = l[i], q = l[i + 1], f = limita((s - p[2]) / (q[2] - p[2] || 1), 0, 1); carta.gruppo = [p[0] + (q[0] - p[0]) * f, p[1] + (q[1] - p[1]) * f]; carta.fatta = [...l.slice(0, i + 1), carta.gruppo]; carta.strade(); carta.posa(); }); carta.segnalino.classList.remove('cammina'); };
    for (const [k, q] of soste.entries()) {
      await vai(q.s); if (salta) break; const resta = ev.notte && k === soste.length - 1, tenda = campo(carta, q.paese); riga.textContent = q.paese ? `Notte a ${q.paese}, in locanda` : 'Notte all’aperto, si monta il campo';
      await tempo(notte, (t) => { buio.style.opacity = 0.66 * (resta ? Math.min(1, t * 2.5) : Math.sin(Math.PI * t) ** 0.6); }); if (salta || !resta) tenda.remove(); if (!resta) riga.textContent = `Verso ${ev.a}`;
    }
    if (!salta) await vai(tot);
  }
  carta.gruppo = fine; carta.fatta = l.length > 1 ? l : null; carta.strade(); carta.posa(); buio.style.opacity = ev.notte ? 0.6 : 0; if (ev.notte && !e.querySelector('.bivacco')) campo(carta);
  const n = ev.soste.length, detto = ev.fine === 'campo' ? 'Si fa sera: si monta il campo.' : ev.fine === 'tiro' && dopo?.dado ? `${dopo.giorno > v.giorno ? `Il giorno ${dopo.giorno}, ` : ''}${dopo.dado.quando}, qualcosa vi ferma.`.replace(/^./, (x) => x.toUpperCase()) : ev.notte ? 'Di notte, al campo, qualcosa vi sveglia.' : ferma ? (n ? `Il giorno ${v.giorno + n}, per strada, qualcosa vi ferma.` : `Dopo ${durata(ev.minuti)} qualcosa vi ferma.`) : `${n ? `Dopo ${n === 1 ? 'una notte' : n + ' notti'} per strada siete` : 'Siete'} arrivati a ${ev.a}.`; riga.textContent = detto; annuncia(detto); if (ferma) carta.segnalino.classList.add('fermato'); b.hidden = true;
  const fino = performance.now() + (salta ? 250 : 900); salta = false; while (!salta && performance.now() < fino) await pausa(30); removeEventListener('keydown', tasto, true); if (!e.isConnected) return;
  // via dalla pagina ma ancora davanti agli occhi: la scena si prepara sotto
  const r = e.getBoundingClientRect(); e.classList.add('sopra'); e.style.cssText = `left:${r.x}px;top:${r.y}px;width:${r.width}px;height:${r.height}px`; e.inert = true; document.body.append(e); ora = null; apriSulla(x, incontro);
}
async function apriSulla(x, buco) {
  const { e, carta } = x, pronta = () => document.querySelector('#gioco > :not(.attesa)') && !document.body.dataset.passaggio; for (let i = 0; i < 150 && !pronta(); i++) await pausa(20);
  if (!calmo()) { const [px, py] = carta.schermo(carta.gruppo), raggio = Math.hypot(Math.max(px, carta.w - px), Math.max(py, carta.h - py)), da = performance.now(); e.style.setProperty('--x', px + 'px'); e.style.setProperty('--y', py + 'px'); if (buco) e.classList.add('bucata'); for (let t = 0; t < 1; ) { t = limita((await foglio() - da) / (buco ? 620 : 380), 0, 1); if (buco) e.style.setProperty('--r', raggio * t * t + 'px'); else e.style.opacity = 1 - t; } }
  smonta(x);
}

// I numeri scelgono la destinazione, come le risposte nelle scene.
addEventListener('keydown', (e) => { if (!ora?.scegli || !ora.e.isConnected || ora.e.classList.contains('va') || e.ctrlKey || e.altKey || e.metaKey || document.querySelector('dialog[open]') || !/^[1-9]$/.test(e.key)) return; e.preventDefault(); ora.scegli(e.key - 1); });
