// La battaglia dall’alto: Griglia disegna la mappa su Canvas, Battaglia è l’interfaccia intorno (ordine, squadra, azioni, registro, tutorial).
// Qui non si decide nessun esito: azioni, motivi, probabilità e percorsi arrivano da ponte.js, chiesti una volta per turno.
import * as ponte from './ponte.js';
import { ABILITA, ARMI, MAGIE, CREATURE } from './schede.js';
import { disegnaCosa, EFFETTI_NUOVI, FINI, PRESTITI, promessa, STILI_NUOVI, ZONE_NUOVE } from './cose-capitoli.js';

/* ---------- mattoni comuni ---------- */
export function el(tag, attr = {}, ...figli) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(attr || {})) {
    if (v === null || v === undefined || v === false) continue;
    if (k.startsWith('on')) e.addEventListener(k.slice(2), v); else if (k === 'class') e.className = v; else if (k === 'testo') e.textContent = v; else if (k === 'style') e.style.cssText = v; else e.setAttribute(k, v === true ? '' : v);
  }
  e.append(...figli.flat(9).filter((f) => f !== null && f !== undefined && f !== false && f !== '')); return e;
}
/** Schermo da telefono, in piedi o di traverso: plancia compatta, dita al posto del mouse. La stessa regola sta in gioco.css. */
const TELEFONO = '(max-width:700px),(max-height:500px)', telefono = () => matchMedia(TELEFONO).matches;
export const calmo = () => matchMedia('(prefers-reduced-motion: reduce)').matches || document.documentElement.hasAttribute('data-calmo');
const immagini = new Map(), RITENTA = 4000;
/** Carica un file di img/ una volta sola. Se fallisce dà null e lo dimentica dopo qualche secondo, così chi lo richiede ritenta. */
export function immagine(file, subito) { // `subito`: passa davanti agli altri scaricamenti
  if (!file) return { img: null, p: Promise.resolve(null) }; let v = immagini.get(file); const volte = v?.volte || 0; if (v?.persa && Date.now() - v.persa > RITENTA * 3 ** (volte - 1)) v = null; // se manca davvero, i tentativi si diradano
  if (!v) { v = { img: null, volte: volte + 1 }; v.p = new Promise((ok) => { const i = new Image(); if (subito) i.fetchPriority = 'high'; i.onload = () => { v.img = i; ok(i); }; i.onerror = () => { v.persa = Date.now(); ok(null); }; if (file.startsWith('/aspetto/')) import('./aspetto.js').then((m) => m.file(file)).then((f) => { i.viso = f.viso; i.src = f.src; }).catch(() => i.onerror()); else i.src = file.startsWith('/file/') ? file : './img/' + file; }); immagini.set(file, v); }
  return v;
}
// Dove sta la faccia nei ritratti: centro e raggio in frazioni della larghezza e dell’altezza.
const VISI = { sera: [.51, .115, .15], fenwald: [.49, .19, .2], pizzik: [.5, .14, .19], hilde: [.5, .17, .19], renzo: [.5, .115, .15], tessa: [.52, .21, .21], tea: [.52, .18, .18], bastiano: [.57, .2, .22], annegato: [.49, .23, .22], 'topo-gigante': [.58, .5, .44], 'melma-grigia': [.52, .52, .46], lupo: [.5, .5, .46], kaelos: [.5, .13, .17], mercante: [.51, .15, .18], garzone: [.485, .14, .18], coccodrillo: [.27, .38, .23], malvivente: [.49, .155, .18], bandito: [.505, .16, .18], balestriere: [.49, .14, .17], scheletro: [.51, .145, .16], 'minatore-scheletro': [.5, .155, .19], 'armatura-animata': [.505, .12, .17] };
const VISO = [.5, .16, .19], QUADRO = [.5, .3, .3];
/** Il ritratto di chi gioca col simbolo com’è adesso (fede.js): {da, a}, o null. */
let fede = null; export const suFede = (x) => { fede = x; };
const aggiornato = (id) => (fede && id === fede.da ? fede.a : id);
export const indirizzo = (id) => (/^\/(file|aspetto)\/[\w.-]+$/.test(id) ? aggiornato(id) : /^[\w-]+$/.test(id) ? id + '.avif' : null); // niente indirizzi di altri siti
const viso = (id, i) => i.viso || VISI[id] || (i.height > i.width * 1.1 ? VISO : QUADRO);
const TINTE = ['#7a4b2a', '#3f5d4c', '#5a4470', '#7a3b3b', '#38566f', '#6b5a22'];
const tinta = (s) => TINTE[[...String(s)].reduce((a, c) => (a * 31 + c.charCodeAt(0)) >>> 0, 7) % TINTE.length];
/** Il primo carattere intero, anche se è un’emoji composta. */
export const iniziale = (nome) => { const t = String(nome || '').trim() || '?', s = typeof Intl.Segmenter === 'function' ? new Intl.Segmenter('it').segment(t)[Symbol.iterator]().next().value.segment : [...t][0]; return s.toUpperCase(); };
/** Tondino col viso; l’iniziale resta sotto se l’immagine non c’è. */
export function faccia(img, nome, classe = '') {
  const e = el('span', { class: 'faccia ' + classe, 'aria-hidden': 'true', style: `background-color:${tinta(img || nome)}` }, iniziale(nome));
  if (img) immagine(indirizzo(img)).p.then((i) => {
    if (!i) return; const [cx, cy, r] = viso(img, i), k = 1 / (2 * r), a = i.height / i.width, pos = (c, s) => (Math.abs(1 - s) < 1e-6 ? 0 : ((0.5 - c * s) / (1 - s)) * 100);
    e.textContent = ''; e.style.background = `#efe4cf url("${i.src}") ${pos(cx, k)}% ${pos(cy, k * a)}% / ${k * 100}% auto no-repeat`;
  });
  return e;
}
const icone = new Map(), DISEGNATE = new Set(['ritirata', 'alzati', 'smetti', 'bacca', 'scatto', 'schiva', 'disimpegno', 'nascondi', 'soccorri', 'pozione', 'usa', 'libera', 'esci', 'mani', 'punisci', 'vento', 'impeto', 'furia', 'fine_turno', 'morso', 'movimento', 'reazione', 'spingi', 'atterra', 'afferra', 'salta', 'aiuto', 'sveglia', 'preparati', 'seconda_mano', 'pugno', 'lancia', 'soffio', 'conto_aperto', 'deflagrazione_respingente', 'benedizione_oscuro', 'ira', 'irruento', 'frenesia', 'risacca', 'voce_bronzo', 'rimbombo', 'rapido', 'potenziato', 'preciso', 'distante', 'fonte', 'sterminatore', 'devastatore', 'passo_falso', 'ispira', 'ispirazione', 'parole_taglienti', 'voce_altrove', 'arti', 'raffica', 'raffica_atterra', 'raffica_spinge', 'raffica_distoglie', 'colpo_stordente', 'paziente', 'passo_vento', 'fiato_condiviso', 'forma_lupo', 'forma_gatto', 'forma_ratto', 'forma_coccodrillo', 'torna']);
/** Icona di un’azione; finché il disegno manca resta l’iniziale sul colore del gruppo. Ogni file si chiede una volta sola per pagina. */
function icona(chiave, nome, gruppo) {
  const e = el('span', { class: 'icona g-' + gruppo, 'aria-hidden': 'true' }, iniziale(nome)), f = chiave; if (!DISEGNATE.has(f) && !ARMI[f] && !MAGIE[f]) return e;
  if (!icone.has(f)) icone.set(f, new Promise((ok) => { const i = new Image(), src = `./img/azioni/${f}.webp`; i.onload = () => ok(src); i.onerror = () => { const p = PRESTITI[f]; if (!p) return ok(null); const j = new Image(), q = `./img/azioni/${p}.webp`; j.onload = () => ok(q); j.onerror = () => ok(null); j.src = q; }; i.src = f === 'spada_lunga_duello' ? './img/azioni/spada_lunga.webp' : src; }));
  icone.get(f).then((src) => { if (src) { e.textContent = ''; e.style.backgroundImage = `url("${src}")`; } }); return e;
}
export function barraPf(pf, max) { const q = Math.max(0, Math.min(1, pf / max)); return el('span', { class: 'pf ' + (q <= 0.25 ? 'poco' : q <= 0.5 ? 'meta' : ''), 'aria-hidden': 'true' }, el('i', { style: `width:${q * 100}%` })); }
export const CONDIZIONI = { dorme: 'Addormentato', prono: 'Steso a terra', trattenuto: 'Trattenuto dalla rete', afferrato: 'Afferrato', distratto: 'Distratto', preparato: 'Pronto a colpire', nascosto: 'Nascosto', schiva: 'In difesa', disimpegno: 'Disimpegnato', lento: 'Rallentato', segnato: 'Segnato dalla luce', debito: 'In debito', ira: 'In ira', irruento: 'Non si difende', ispirato: 'Ispirato', confuso: 'Sente una voce', sviato: 'Senza reazioni', stordito: 'Stordito', armata: 'Armatura magica' };
/** Come si chiama l’effetto di un incantesimo su chi lo ha addosso; gli altri portano il nome dell’incantesimo. */
const EFFETTI = { ...EFFETTI_NUOVI, spruzzo_colorato: 'Accecato', risata_incontenibile: 'Ride a crepapelle', comando: 'Costretto a fermarsi', intralciare: 'Trattenuto dai rampicanti', luminescenza: 'Avvolto di luce', charme_persone: 'Affascinato', amicizia_animali: 'Affascinato', benedizione: 'Benedetto', marchio_cacciatore: 'Marchiato' };
/** Le condizioni in parole; con la battaglia anche gli effetti degli incantesimi. */
/** Che cosa pesa a chi è allo stremo: ogni livello si aggiunge a quelli prima. */
export const STREMO = ['svantaggio alle prove', 'velocità dimezzata', 'svantaggio ai tiri per colpire e ai tiri salvezza', 'punti ferita massimi dimezzati', 'velocità zero'];
const ferito = (u) => (u.lato === 'c' && !u.via && u.ferita ? 'Ha preso un colpo' : null);
export const statoDi = (u, b) => [ferito(u), u.morto ? 'Morto' : u.pf <= 0 ? (u.stabile ? 'A terra, stabile' : 'A terra') : null, ...Object.keys(CONDIZIONI).filter((k) => u.cond?.[k] && (k !== 'prono' || u.pf > 0)).map((k) => CONDIZIONI[k]), u.cond?.forma && `${u.cond.forma.nome}: ${u.cond.forma.pf}/${u.cond.forma.pfMax} punti ferita`, ...(b?.unita || []).filter((q) => q.cond?.afferrato === u.id).map((q) => `Tiene ${q.nome}`), u.temp > 0 && `${u.temp} pf temporanei`, u.ris?.sfinito > 0 && `Allo stremo, livello ${u.ris.sfinito}`, ...new Set(ponte.effettiSu(b, u).map((e) => EFFETTI[e.id] || MAGIE[e.id].nome)), ...(b?.effetti || []).filter((e) => e.di === u.id && MAGIE[e.id].conc && !e.su?.includes(u.id)).map((e) => `Si concentra: ${MAGIE[e.id].nome}`)].filter(Boolean);
const segno = (n) => (n >= 0 ? '+' : '−') + Math.abs(n);
const metri = (c) => String(c * 1.5).replace('.', ',') + ' m';
const chiave = (x, y) => x + ',' + y;
const dist = (a, c) => Math.max(Math.abs(a.x - c.x), Math.abs(a.y - c.y));
const eroe = (u) => u.lato === 'g' && !u.tipo, alleato = (u) => u.lato === 'g' && !!u.tipo, presente = (u) => !u.via && (u.pf > 0 || eroe(u)); // alleati ed evocazioni a 0 punti ferita spariscono
const CASELLE = { '#': { nome: 'Muro', muro: 1 }, '+': { nome: 'Porta chiusa', muro: 1 }, O: { nome: 'Colonna', muro: 1 }, F: { nome: 'Fontana', muro: 1 }, B: { nome: 'Banco del mercato', muro: 1 }, T: { nome: 'Tavolo', muro: 1 }, '~': { nome: 'Acqua bassa (costa doppio)' }, '%': { nome: 'Ingombro (costa doppio)' } };
/** Il ritratto di un’unità: un nome in img/, un indirizzo dello Studio, oppure niente (resta l’iniziale). */
export const volto = (u) => (u.ritratto !== undefined ? u.ritratto : u.img !== undefined ? u.img : u.lato === 'c' || u.tipo ? null : u.id);

/* ---------- disegno della mappa: inchiostro e pergamena ---------- */
const PX = 64, NERO = '#0d0b09';
const STILI = {
  piazza: { terra: '#dcc899', terra2: '#cfb886', inchiostro: '#3b2a1b', acqua: '#8fb0ae', muro: '#a4583c', muro2: '#7d3f2b', griglia: 'rgba(59,42,27,.17)' },
  ...STILI_NUOVI,
  cisterna: { terra: '#b3a688', terra2: '#a2967b', inchiostro: '#241c16', acqua: '#5d8d90', muro: '#4a4037', muro2: '#2f2822', griglia: 'rgba(30,22,16,.24)' },
};
const rumore = (x, y, k = 0) => { let h = Math.imul(x + 11, 374761393) ^ Math.imul(y + 7, 668265263) ^ Math.imul(k + 3, 1274126177); h = Math.imul(h ^ (h >>> 13), 1274126177); return ((h ^ (h >>> 16)) >>> 0) / 4294967296; };

function gruppi(b, c) { // riquadri delle caselle vicine con lo stesso segno
  const visti = new Set(), l = [];
  for (let y = 0; y < b.h; y++) for (let x = 0; x < b.w; x++) {
    if (b.celle[y][x] !== c || visti.has(chiave(x, y))) continue; const r = { x0: x, y0: y, x1: x, y1: y }, coda = [[x, y]]; visti.add(chiave(x, y));
    while (coda.length) { const [p, q] = coda.pop(); r.x0 = Math.min(r.x0, p); r.x1 = Math.max(r.x1, p); r.y0 = Math.min(r.y0, q); r.y1 = Math.max(r.y1, q); for (const [i, j] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) if (b.celle[q + j]?.[p + i] === c && !visti.has(chiave(p + i, q + j))) { visti.add(chiave(p + i, q + j)); coda.push([p + i, q + j]); } }
    l.push({ x: r.x0, y: r.y0, w: r.x1 - r.x0 + 1, h: r.y1 - r.y0 + 1 });
  }
  return l;
}
function disegnaMappa(b, nomeStile) {
  const S = STILI[nomeStile] || STILI.piazza, piazza = S === STILI.piazza || S.ciottoli, tela = document.createElement('canvas'), scala = Math.min(1, Math.sqrt(12e6 / (b.w * b.h)) / PX), W = b.w * PX, H = b.h * PX; tela.width = Math.round(W * scala); tela.height = Math.round(H * scala); // al massimo 12 milioni di punti, anche per le mappe grandi
  const g = tela.getContext('2d'), P = (n) => n * PX, tratto = (l, c = S.inchiostro) => { g.lineWidth = l; g.strokeStyle = c; }, C = (x, y) => (x < 0 || y < 0 || x >= b.w || y >= b.h ? '#' : b.celle[y][x]);
  const tondo = (x, y, r) => { g.beginPath(); g.arc(x, y, r, 0, 7); }, riq = (x, y, w, h, r) => { g.beginPath(); g.roundRect(x, y, w, h, r); };
  g.scale(tela.width / W, tela.height / H); g.lineCap = g.lineJoin = 'round'; g.fillStyle = S.terra; g.fillRect(0, 0, W, H);
  // pavimento
  for (let y = 0; y < b.h; y++) for (let x = 0; x < b.w; x++) {
    if (C(x, y) === '#') continue; const X = P(x), Y = P(y);
    if (piazza) for (let r = 0; r < 4; r++) for (let c = 0; c < 3; c++) { // ciottoli
      const n = rumore(x * 3 + c, y * 4 + r), w = PX / 3, h = PX / 4, sx = X + c * w + (r % 2 ? w * 0.28 : 0) + n * 2; g.fillStyle = n > 0.72 ? S.terra2 : n < 0.16 ? S.chiaro || '#e6d5ab' : S.terra; riq(sx + 1, Y + r * h + 1.5, w - 3 - n * 3, h - 3, 5); g.fill(); tratto(1, 'rgba(59,42,27,.2)'); g.stroke();
    } else { // lastre
      const n = rumore(x, y), due = n > 0.6; for (const [p, q, w, h] of due ? (n > 0.8 ? [[0, 0, 1, .5], [0, .5, 1, .5]] : [[0, 0, .5, 1], [.5, 0, .5, 1]]) : [[0, 0, 1, 1]]) { const m = rumore(x, y, p * 8 + q * 3 + 1); g.fillStyle = m > 0.6 ? S.terra2 : m < 0.2 ? S.chiaro || '#beb193' : S.terra; riq(X + P(p) + 1.5, Y + P(q) + 1.5, P(w) - 3, P(h) - 3, 4); g.fill(); tratto(1.2, 'rgba(36,28,22,.3)'); g.stroke(); }
      if (n < 0.22) { tratto(1, 'rgba(36,28,22,.35)'); g.beginPath(); g.moveTo(X + 8, Y + 14 + n * 90); g.lineTo(X + 26, Y + 24 + n * 40); g.lineTo(X + 40, Y + 20 + n * 120); g.stroke(); }
    }
    tratto(1, S.griglia); g.strokeRect(X + 0.5, Y + 0.5, PX, PX);
  }
  // acqua: macchia con riva d’inchiostro
  for (let y = 0; y < b.h; y++) for (let x = 0; x < b.w; x++) if (C(x, y) === '~') {
    const X = P(x), Y = P(y), v = (i, j) => C(x + i, y + j) === '~', a = 26; g.fillStyle = S.acqua; g.beginPath();
    g.roundRect(X, Y, PX, PX, [v(-1, 0) || v(0, -1) ? 0 : a, v(1, 0) || v(0, -1) ? 0 : a, v(1, 0) || v(0, 1) ? 0 : a, v(-1, 0) || v(0, 1) ? 0 : a]); g.fill();
    tratto(2.4, 'rgba(24,52,58,.75)'); for (const [i, j, x0, y0, x1, y1] of [[0, -1, 0, 0, 1, 0], [1, 0, 1, 0, 1, 1], [0, 1, 0, 1, 1, 1], [-1, 0, 0, 0, 0, 1]]) if (!v(i, j)) { const u = !v(j ? -1 : 0, j ? 0 : -1) ? a / PX : 0, w = !v(j ? 1 : 0, j ? 0 : 1) ? a / PX : 0; g.beginPath(); g.moveTo(X + P(x0 + (j ? u : 0)), Y + P(y0 + (i ? u : 0))); g.lineTo(X + P(x1 - (j ? w : 0)), Y + P(y1 - (i ? w : 0))); g.stroke(); }
    tratto(1.6, 'rgba(235,246,240,.55)'); for (let i = 0; i < 2; i++) { const n = rumore(x, y, i + 5), px = X + 8 + n * 20, py = Y + 16 + i * 28 + n * 8; g.beginPath(); g.moveTo(px, py); g.quadraticCurveTo(px + 8, py - 6, px + 16, py); g.quadraticCurveTo(px + 24, py + 6, px + 30, py); g.stroke(); }
  }
  // muri
  for (let y = 0; y < b.h; y++) for (let x = 0; x < b.w; x++) if (C(x, y) === '#') {
    const X = P(x), Y = P(y); g.save(); g.beginPath(); g.rect(X, Y, PX, PX); g.clip(); g.fillStyle = S.muro; g.fillRect(X, Y, PX, PX);
    if (piazza) { for (let r = 0; r < 4; r++) for (let c = -1; c < 5; c++) { const n = rumore(x * 5 + c, y * 4 + r, 2); g.fillStyle = n > 0.6 ? S.muro2 : n < 0.2 ? S.mattone || '#b96a4b' : S.muro; g.beginPath(); g.roundRect(X + c * 14 + (r % 2) * 7, Y + r * 16, 14, 17, [0, 0, 7, 7]); g.fill(); tratto(1.1, 'rgba(45,22,14,.6)'); g.stroke(); } }
    else { tratto(1.6, 'rgba(12,9,7,.55)'); for (let i = -PX; i < PX * 2; i += 9) { const n = rumore(x, y, i) * 5; g.beginPath(); g.moveTo(X + i + n, Y); g.lineTo(X + i - PX + n, Y + PX); g.stroke(); } }
    g.restore();
  }
  for (let y = 0; y < b.h; y++) for (let x = 0; x < b.w; x++) if (C(x, y) !== '#') { // bordo spesso e ombra ai piedi dei muri
    const X = P(x), Y = P(y); for (const [i, j, x0, y0, x1, y1] of [[0, -1, 0, 0, 1, 0], [1, 0, 1, 0, 1, 1], [0, 1, 0, 1, 1, 1], [-1, 0, 0, 0, 0, 1]]) if (x + i >= 0 && y + j >= 0 && x + i < b.w && y + j < b.h && C(x + i, y + j) === '#') {
      if (j === -1 || i === -1) { g.fillStyle = 'rgba(25,16,10,.24)'; g.fillRect(X, Y, i ? 9 : PX, j ? 11 : PX); } tratto(5); g.beginPath(); g.moveTo(X + P(x0), Y + P(y0)); g.lineTo(X + P(x1), Y + P(y1)); g.stroke(); }
  }
  // porte, colonne, ingombri
  for (let y = 0; y < b.h; y++) for (let x = 0; x < b.w; x++) {
    const c = C(x, y), X = P(x), Y = P(y), m = PX / 2;
    if (c === '+' || c === "'") {
      const oriz = C(x - 1, y) === '#' && C(x + 1, y) === '#'; g.save(); g.translate(X + m, Y + m); if (!oriz) g.rotate(Math.PI / 2); // l’anta sta lungo il muro
      g.fillStyle = S.inchiostro; g.fillRect(-m, -14, 7, 28); g.fillRect(m - 7, -14, 7, 28);
      if (c === '+') { g.fillStyle = '#9a6330'; g.fillRect(-m + 7, -10, PX - 14, 20); tratto(2.4); g.strokeRect(-m + 7, -10, PX - 14, 20); tratto(1.4); for (let i = 1; i < 4; i++) { g.beginPath(); g.moveTo(-m + 7 + i * 12.5, -10); g.lineTo(-m + 7 + i * 12.5, 10); g.stroke(); } g.fillStyle = '#e2b04a'; tondo(m - 15, 0, 4); g.fill(); tratto(1.4); g.stroke(); }
      else { g.fillStyle = '#9a6330'; g.fillRect(-m + 6, -m + 2, 9, m + 4); tratto(2); g.strokeRect(-m + 6, -m + 2, 9, m + 4); }
      g.restore();
    } else if (c === 'O') { g.fillStyle = 'rgba(20,14,9,.35)'; tondo(X + m + 4, Y + m + 5, 25); g.fill(); g.fillStyle = '#d8ccb0'; tondo(X + m, Y + m, 25); g.fill(); tratto(3.4); g.stroke(); g.fillStyle = '#c2b594'; tondo(X + m, Y + m, 17); g.fill(); tratto(1.6); g.stroke(); for (let i = 0; i < 8; i++) { const a = i * Math.PI / 4; g.beginPath(); g.moveTo(X + m + Math.cos(a) * 17, Y + m + Math.sin(a) * 17); g.lineTo(X + m + Math.cos(a) * 25, Y + m + Math.sin(a) * 25); g.stroke(); } }
    else if (c === '%') { tratto(2.2); g.fillStyle = '#a97a45'; for (const [p, q, w, r] of [[8, 10, 26, -.12], [30, 28, 24, .16]]) { g.save(); g.translate(X + p + w / 2, Y + q + w / 2); g.rotate(r); g.fillRect(-w / 2, -w / 2, w, w); g.strokeRect(-w / 2, -w / 2, w, w); g.beginPath(); g.moveTo(-w / 2, -w / 2); g.lineTo(w / 2, w / 2); g.moveTo(w / 2, -w / 2); g.lineTo(-w / 2, w / 2); g.stroke(); g.restore(); } g.fillStyle = '#c4a063'; tondo(X + 47, Y + 15, 10); g.fill(); g.stroke(); tondo(X + 47, Y + 15, 5); g.stroke(); tondo(X + 14, Y + 49, 8); g.fill(); g.stroke(); }
  }
  for (const r of gruppi(b, 'B')) { // banchi col tendone a strisce
    const X = P(r.x) + 5, Y = P(r.y) + 5, W = P(r.w) - 10, H = P(r.h) - 10, lungo = r.w >= r.h, n = Math.round((lungo ? W : H) / 15), k = rumore(r.x, r.y) > 0.5 ? '#a8402f' : '#3f6a62'; g.fillStyle = 'rgba(25,16,10,.35)'; riq(X + 5, Y + 7, W, H, 4); g.fill();
    g.save(); riq(X, Y, W, H, 4); g.clip(); for (let i = 0; i < n; i++) { g.fillStyle = i % 2 ? '#efe2c0' : k; if (lungo) g.fillRect(X + (i * W) / n, Y, W / n + 1, H); else g.fillRect(X, Y + (i * H) / n, W, H / n + 1); } g.fillStyle = 'rgba(0,0,0,.14)'; if (lungo) g.fillRect(X, Y + H / 2, W, H / 2); else g.fillRect(X + W / 2, Y, W / 2, H); g.restore();
    tratto(3); riq(X, Y, W, H, 4); g.stroke(); tratto(1.6); g.beginPath(); if (lungo) { g.moveTo(X, Y + H / 2); g.lineTo(X + W, Y + H / 2); } else { g.moveTo(X + W / 2, Y); g.lineTo(X + W / 2, Y + H); } g.stroke();
  }
  for (const r of gruppi(b, 'T')) { g.fillStyle = '#9a6a3a'; riq(P(r.x) + 6, P(r.y) + 6, P(r.w) - 12, P(r.h) - 12, 6); g.fill(); tratto(3); g.stroke(); }
  for (const r of gruppi(b, 'F')) { // fontana su un basamento che riempie le caselle
    const cx = P(r.x + r.w / 2), cy = P(r.y + r.h / 2), R0 = P(Math.min(r.w, r.h)) / 2; g.fillStyle = 'rgba(25,16,10,.3)'; riq(cx - R0 + 7, cy - R0 + 9, R0 * 2 - 6, R0 * 2 - 6, 26); g.fill(); g.fillStyle = '#c9bb97'; riq(cx - R0 + 3, cy - R0 + 3, R0 * 2 - 6, R0 * 2 - 6, 26); g.fill(); tratto(3); g.stroke();
    g.fillStyle = '#ddd0ae'; tondo(cx, cy, R0 * .86); g.fill(); tratto(3); g.stroke(); tratto(1.4); for (let i = 0; i < 20; i++) { const a = (i * Math.PI) / 10; g.beginPath(); g.moveTo(cx + Math.cos(a) * R0 * .7, cy + Math.sin(a) * R0 * .7); g.lineTo(cx + Math.cos(a) * R0 * .86, cy + Math.sin(a) * R0 * .86); g.stroke(); }
    g.fillStyle = S.acqua; tondo(cx, cy, R0 * .7); g.fill(); tratto(2.4); g.stroke(); tratto(1.5, 'rgba(240,248,244,.7)'); for (const k of [.58, .44]) for (let i = 0; i < 3; i++) { g.beginPath(); g.arc(cx, cy, R0 * k, i * 2.1 + k * 5, i * 2.1 + 1.2 + k * 5); g.stroke(); }
    g.fillStyle = '#d3c5a1'; tondo(cx, cy, R0 * .27); g.fill(); tratto(2.4); g.stroke(); g.fillStyle = '#b98434'; g.beginPath(); g.moveTo(cx - 13, cy + 9); g.quadraticCurveTo(cx - 8, cy + 3, cx - 8, cy - 5); g.quadraticCurveTo(cx, cy - 18, cx + 8, cy - 5); g.quadraticCurveTo(cx + 8, cy + 3, cx + 13, cy + 9); g.closePath(); g.fill(); tratto(2); g.stroke();
  }
  // macchie da carta vecchia
  for (let i = 0; i < 26; i++) { const x = rumore(i, 1) * W, y = rumore(i, 2) * H, r = 40 + rumore(i, 3) * 130, m = g.createRadialGradient(x, y, 0, x, y, r); m.addColorStop(0, 'rgba(96,62,26,.10)'); m.addColorStop(1, 'rgba(96,62,26,0)'); g.fillStyle = m; g.fillRect(x - r, y - r, r * 2, r * 2); }
  return tela;
}

/* ---------- la tela ---------- */
const DANNI = { fuoco: '#ff8a3c', freddo: '#a9def0', radioso: '#ffe28a', forza: '#c9a8ff', tuono: '#c8d6e8' };
const LONTANO = 21; // sotto questi punti per casella i segnalini si semplificano
const figure = new Map();
/** Segnalino già pronto: ritratto ridotto una volta sola, con l’anello del lato. Pieno per il gruppo, tratteggiato per gli alleati, dentellato per i nemici: non conta solo il colore. */
function figura(u, giu, misura) {
  const id = volto(u), v = id && immagine(indirizzo(id)), i = v?.img, tipo = u.lato === 'g' ? (u.tipo ? 'a' : 'g') : u.lato, k = [id ? indirizzo(id) : u.nome, tipo, giu ? 1 : 0, misura, i ? 1 : 0].join('|'); let c = figure.get(k); if (c) return c;
  c = document.createElement('canvas'); c.width = c.height = misura; const g = c.getContext('2d'), s = misura, r = s * .4, x = s / 2, y = s / 2, colore = { g: '#2f7f95', a: '#58b39a', n: '#b03a26', c: '#8c9a3a' }[tipo]; g.imageSmoothingQuality = 'high';
  g.beginPath(); g.arc(x + s * .02, y + s * .045, r, 0, 7); g.fillStyle = 'rgba(0,0,0,.4)'; g.fill(); g.save(); g.beginPath(); g.arc(x, y, r, 0, 7); g.fillStyle = '#efe4cf'; g.fill(); g.clip(); if (giu) g.filter = 'grayscale(1) brightness(.6)';
  if (i) { const [cx, cy, q] = viso(id, i), l = q * 2 * i.width; g.drawImage(i, cx * i.width - l / 2, cy * i.height - l / 2, l, l, x - r, y - r, r * 2, r * 2); }
  else { g.fillStyle = tinta(id || u.nome); g.fillRect(x - r, y - r, r * 2, r * 2); g.fillStyle = '#fff6e0'; g.font = `600 ${r * 1.1}px Georgia`; g.textAlign = 'center'; g.textBaseline = 'middle'; g.fillText(iniziale(u.nome.replace(/^(la|il|i|le|gli|lo) /i, '')), x, y + r * .06); } g.restore();
  g.lineWidth = Math.max(2, s * (tipo === 'c' ? .045 : .075)); g.strokeStyle = colore; g.beginPath(); if (tipo === 'a') { g.arc(x, y, r, 0, 7); g.stroke(); g.strokeStyle = '#f1e6c8'; g.setLineDash([r * .32, r * .466]); } g.beginPath(); g.arc(x, y, r, 0, 7); g.stroke(); g.setLineDash([]);
  if (tipo === 'n') { g.fillStyle = colore; for (let n = 0; n < 8; n++) { const w = (n * Math.PI) / 4 + Math.PI / 8, p = r + s * .02, q = r + s * .09; g.beginPath(); g.moveTo(x + Math.cos(w - .16) * p, y + Math.sin(w - .16) * p); g.lineTo(x + Math.cos(w) * q, y + Math.sin(w) * q); g.lineTo(x + Math.cos(w + .16) * p, y + Math.sin(w + .16) * p); g.fill(); } }
  if (giu) { g.strokeStyle = '#f0c9b4'; g.lineWidth = Math.max(2, s * .06); g.beginPath(); g.moveTo(x - r * .45, y - r * .45); g.lineTo(x + r * .45, y + r * .45); g.moveTo(x + r * .45, y - r * .45); g.lineTo(x - r * .45, y + r * .45); g.stroke(); }
  if (figure.size > 500) figure.clear(); figure.set(k, c); return c;
}
/** Un punto per casella: la nebbia intera si disegna con una sola immagine ingrandita. */
function velo(b, colore) { const c = document.createElement('canvas'); c.width = b.w; c.height = b.h; const g = c.getContext('2d'), d = g.createImageData(b.w, b.h); for (let y = 0, i = 0; y < b.h; y++) for (let x = 0; x < b.w; x++, i += 4) { const q = colore(chiave(x, y)); if (q) d.data.set(q, i); } g.putImageData(d, 0, 0); return c; }
const MAI = [13, 11, 9, 255], GIA = [16, 12, 10, 163], FIOCA = [18, 24, 44, 61];
const nebbia = (b, ora) => (k) => (ora[k] ? (ora[k] >= 2 ? null : FIOCA) : b.visti[k] ? GIA : MAI);

export class Griglia {
  constructor(tela) {
    this.tela = tela; this.g = tela.getContext('2d'); this.cam = { x: 0, y: 0, s: 44 }; this.fig = new Map(); this.moti = new Set(); this.fx = new Set(); this.sopra = {}; this.salto = false; this.chiusa = false; this.suClic = this.suPassa = () => {}; this.costo = { n: 0, ms: 0, max: 0 };
    this.oss = new ResizeObserver(() => this.misura()); this.oss.observe(tela.parentElement); this.#puntatore();
  }
  chiudi() { this.chiusa = true; this.oss.disconnect(); this.salta(); }
  misura() { const r = this.tela.parentElement.getBoundingClientRect(), d = Math.min(2, devicePixelRatio || 1); this.w = Math.max(1, r.width); this.h = Math.max(1, r.height); this.tela.width = Math.round(this.w * d); this.tela.height = Math.round(this.h * d); this.dpr = d; if (!this.inquadrata && this.b && this.w > 50) this.inquadra(this.casa); else if (this.inquadrata && this.b) this.#limita(); this.ridisegna(true); }
  /** Mostra uno stato della battaglia così com’è. */
  imposta(b, stile, prima) {
    const forma = b.celle.join(); if (this.forma !== forma) { this.forma = forma; this.fondo = disegnaMappa(b, stile); const m = (this.fondino = document.createElement('canvas')); m.width = this.fondo.width / 3; m.height = this.fondo.height / 3; const g = m.getContext('2d'); g.imageSmoothingQuality = 'high'; g.drawImage(this.fondo, 0, 0, m.width, m.height); }
    this.oraPrima = prima?.ora || null; this.b = b; this.fig = new Map(b.unita.map((u) => [u.id, { x: u.x, y: u.y, pf: u.pf, u }]));
    this.nebbia = velo(b, nebbia(b, b.ora)); this.sfuma = 0; if (this.oraPrima && !calmo() && !this.salto) { const p = nebbia(prima, this.oraPrima); let nuove = false; const v = velo(b, (k) => { if (!b.ora[k] || this.oraPrima[k]) return null; nuove = true; return p(k); }); if (nuove) { this.schiarita = v; this.sfuma = 1; this.anima(260, (k) => { this.sfuma = 1 - k; }); } } this.ridisegna();
  }
  inquadra(u, tutto = false) {
    if (!this.b) return; this.casa = u; if (!this.w || this.w < 50) return; const { b } = this; let r = { x0: 0, y0: 0, x1: b.w, y1: b.h };
    if (b.esplorazione || tutto) { r = { x0: b.w, y0: b.h, x1: 0, y1: 0 }; for (const k in b.visti) { const [x, y] = k.split(',').map(Number); r.x0 = Math.min(r.x0, x); r.y0 = Math.min(r.y0, y); r.x1 = Math.max(r.x1, x + 1); r.y1 = Math.max(r.y1, y + 1); } } // non svela quanto è grande ciò che non si è visto
    const s = Math.min((this.w - 24) / (r.x1 - r.x0), (this.h - 24) / (r.y1 - r.y0));
    if (tutto || (!b.esplorazione && s >= 25)) this.cam = { x: (r.x0 + r.x1) / 2, y: (r.y0 + r.y1) / 2, s: Math.min(64, s) }; else this.cam = { x: (u?.x ?? b.w / 2) + 0.5, y: (u?.y ?? b.h / 2) + 0.5, s: Math.max(40, Math.min(56, this.w / 17)) };
    this.inquadrata = true; this.#limita(); this.ridisegna();
  }
  #limita() { const c = this.cam; c.s = Math.max(Math.min(16, (this.w || 700) / this.b.w, (this.h || 500) / this.b.h), Math.min(110, c.s)); [c.x, c.y] = this.#dentro(c.x, c.y); }
  /** Il centro della visuale si ferma prima del bordo, così lo schermo resta pieno di mappa; se la mappa ci sta tutta, resta in mezzo. Esplorando no: si capirebbe quanto è grande ciò che non si è visto. */
  #dentro(x, y) { const { b, cam } = this, asse = (v, tot, schermo) => { if (b.esplorazione || !schermo) return Math.max(0, Math.min(tot, v)); const m = schermo / 2 / cam.s - 1; return m * 2 >= tot ? tot / 2 : Math.max(m, Math.min(tot - m, v)); }; return [asse(x, b.w, this.w), asse(y, b.h, this.h)]; }
  zoom(k, px = this.w / 2, py = this.h / 2) { const [x, y] = this.mondo(px, py), c = this.cam; c.s *= k; this.#limita(); c.x = x - (px - this.w / 2) / c.s; c.y = y - (py - this.h / 2) / c.s; this.#limita(); this.ridisegna(); }
  mondo(px, py) { const c = this.cam; return [c.x + (px - this.w / 2) / c.s, c.y + (py - this.h / 2) / c.s]; }
  schermo(x, y) { const c = this.cam; return [(x - c.x) * c.s + this.w / 2, (y - c.y) * c.s + this.h / 2]; }
  async segui(x, y, margine = 0.16) { const [px, py] = this.schermo(x + 0.5, y + 0.5), mx = this.w * margine, my = this.h * margine; if (px > mx && py > my && px < this.w - mx && py < this.h - my) return; const da = { ...this.cam }, [ax, ay] = this.#dentro(x + 0.5, y + 0.5); if (Math.hypot(ax - da.x, ay - da.y) < 0.05) return; await this.anima(calmo() ? 1 : 320, (k) => { this.cam.x = da.x + (ax - da.x) * k; this.cam.y = da.y + (ay - da.y) * k; this.#limita(); }); }

  #puntatore() {
    const t = this.tela, dove = (e) => { const r = t.getBoundingClientRect(); return [e.clientX - r.left, e.clientY - r.top]; }, casella = (e) => { const [x, y] = this.mondo(...dove(e)); return { x: Math.floor(x), y: Math.floor(y), fx: x, fy: y }; }; let giu = null, ultima = '', pizzico = null; const dita = new Map();
    const due = () => { const [a, b] = [...dita.values()]; return { d: Math.hypot(a[0] - b[0], a[1] - b[1]) || 1, x: (a[0] + b[0]) / 2, y: (a[1] + b[1]) / 2 }; };
    t.addEventListener('pointerdown', (e) => { if (e.button > 1) return; const dito = e.pointerType === 'touch'; if (dito) { if (e.isPrimary) { dita.clear(); pizzico = null; } dita.set(e.pointerId, dove(e)); t.setPointerCapture(e.pointerId); if (dita.size > 1) { if (dita.size === 2 && this.b) { const q = due(); pizzico = { d: q.d, s: this.cam.s, m: this.mondo(q.x, q.y) }; giu = null; this.suPassa(null); } return; } } giu = { p: dove(e), cam: { ...this.cam }, mosso: false, tasto: e.button, dito }; t.setPointerCapture(e.pointerId); });
    t.addEventListener('pointermove', (e) => { if (!this.b) return; if (dita.has(e.pointerId)) dita.set(e.pointerId, dove(e)); if (pizzico) { if (dita.size > 1) { const q = due(), c = this.cam; c.s = pizzico.s * q.d / pizzico.d; this.#limita(); c.x = pizzico.m[0] - (q.x - this.w / 2) / c.s; c.y = pizzico.m[1] - (q.y - this.h / 2) / c.s; this.#limita(); this.ridisegna(); } return; } if (giu) { const [x, y] = dove(e), dx = x - giu.p[0], dy = y - giu.p[1]; if (giu.mosso || Math.hypot(dx, dy) > (giu.dito ? 10 : 6)) { giu.mosso = true; t.classList.add('trascina'); this.cam.x = giu.cam.x - dx / this.cam.s; this.cam.y = giu.cam.y - dy / this.cam.s; this.#limita(); if (ultima) this.suPassa(null); ultima = ''; this.ridisegna(); return; } } if (e.pointerType === 'touch') return; const c = casella(e), k = this.cam.s < 30 ? `${c.fx.toFixed(1)},${c.fy.toFixed(1)}` : chiave(c.x, c.y); if (k !== ultima) { ultima = k; this.suPassa(c, dove(e)); } });
    const su = (e) => { dita.delete(e.pointerId); if (pizzico) { if (!dita.size) pizzico = null; giu = null; return; } const g = giu; giu = null; ultima = ''; t.classList.remove('trascina'); if (g && !g.mosso && g.tasto === 0 && e.type === 'pointerup' && this.b) this.suClic(casella(e), g.dito, dove(e)); };
    t.addEventListener('pointerup', su); t.addEventListener('pointercancel', su); t.addEventListener('pointerleave', (e) => { if (e.pointerType === 'touch') return; ultima = ''; if (!giu && !e.relatedTarget?.closest?.('.fumetto')) this.suPassa(null); }); t.addEventListener('contextmenu', (e) => { if (this.suAnnulla?.()) e.preventDefault(); });
    t.addEventListener('wheel', (e) => { if (!this.b) return; e.preventDefault(); this.zoom(Math.exp(-e.deltaY * (e.deltaMode ? 0.05 : 0.0015)), ...dove(e)); }, { passive: false });
  }

  /* animazioni: un clic le chiude tutte */
  anima(ms, fn = () => {}) { return new Promise((ok) => { if (this.salto || this.chiusa || ms <= 0) { fn(1); this.ridisegna(); return ok(); } this.moti.add({ ms, fn, ok, t0: null }); this.ridisegna(); }); }
  salta() { this.salto = true; for (const m of [...this.moti]) { this.moti.delete(m); m.fn(1); m.ok(); } this.fx.clear(); this.ridisegna(); }
  ridisegna(subito) { if (this.chiusa) return; if (subito) return this.#disegna(); this.giro ??= requestAnimationFrame((t) => this.#passo(t)); }
  #passo(t) { this.giro = null; if (this.chiusa) return; for (const m of [...this.moti]) { m.t0 ??= t; const k = Math.min(1, (t - m.t0) / m.ms); m.fn(k); if (k >= 1) { this.moti.delete(m); m.ok(); } } const a = performance.now(); this.#disegna(); const d = performance.now() - a; this.costo.n++; this.costo.ms += d; this.costo.max = Math.max(this.costo.max, d); if (this.moti.size || (!calmo() && (this.sopra.consiglio || (this.sopra.pulsa && this.sopra.bersagli?.size)))) this.ridisegna(); }
  effetto(f, ms) { f.k = 0; this.fx.add(f); return this.anima(ms, (k) => { f.k = k; if (k >= 1) this.fx.delete(f); }); }
  scritta(x, y, testo, colore, ms = 900, grande) { return this.effetto({ tipo: 'testo', x, y, testo, colore, grande }, ms); }

  /** Si disegna solo ciò che cade nella finestra: sfondo e nebbia sono immagini già pronte. */
  #disegna() {
    const { g, b, cam } = this; if (!b || !this.w) return; const s = cam.s; g.setTransform(this.dpr, 0, 0, this.dpr, 0, 0); g.fillStyle = NERO; g.fillRect(0, 0, this.w, this.h);
    const [ox, oy] = this.schermo(0, 0), X = (x) => ox + x * s, Y = (y) => oy + y * s, vx0 = Math.max(0, Math.floor(-ox / s)), vy0 = Math.max(0, Math.floor(-oy / s)), vx1 = Math.min(b.w, Math.ceil((this.w - ox) / s)), vy1 = Math.min(b.h, Math.ceil((this.h - oy) / s)); if (vx1 <= vx0 || vy1 <= vy0) return; const inVista = (x, y) => x >= vx0 - 1 && y >= vy0 - 1 && x <= vx1 && y <= vy1;
    const strato = (c) => { const kx = c.width / b.w, ky = c.height / b.h; g.drawImage(c, vx0 * kx, vy0 * ky, (vx1 - vx0) * kx, (vy1 - vy0) * ky, X(vx0), Y(vy0), (vx1 - vx0) * s, (vy1 - vy0) * s); }; g.imageSmoothingEnabled = true; strato(s * this.dpr * 2.2 < this.fondo.width / b.w ? this.fondino : this.fondo);
    const S = this.sopra, casella = (x, y, riemp, bordo, l = 2) => { if (!inVista(x, y)) return; if (riemp) { g.fillStyle = riemp; g.fillRect(X(x) + 1, Y(y) + 1, s - 2, s - 2); } if (bordo && s > 14) { g.strokeStyle = bordo; g.lineWidth = l; g.strokeRect(X(x) + l / 2 + 1, Y(y) + l / 2 + 1, s - l - 2, s - l - 2); } };
    if (b.uscita && b.visti[chiave(b.uscita.x, b.uscita.y)]) this.#scala(X(b.uscita.x), Y(b.uscita.y), s);
    for (const c of b.cose) if (inVista(c.x, c.y) && b.visti[chiave(c.x, c.y)]) this.#cosa(c, X(c.x), Y(c.y), s);
    if (S.raggi) for (const [x, y] of S.raggi) casella(x, y, 'rgba(47,127,149,.24)', 'rgba(20,84,104,.5)', 1);
    for (const f of this.fig.values()) if (f.u.lume && f.pf > 0) this.#alone(X(f.x + .5), Y(f.y + .5), f.u.lume * 1.6 * s); // la lanterna di chi guida
    g.imageSmoothingEnabled = false; strato(this.nebbia); if (this.sfuma > 0) { g.globalAlpha = this.sfuma; strato(this.schiarita); g.globalAlpha = 1; } g.imageSmoothingEnabled = true; g.strokeStyle = NERO; g.lineWidth = 2; g.strokeRect(X(0), Y(0), b.w * s, b.h * s);
    for (const e of b.effetti || []) { const c = ZONE[e.id]; if (c && e.zona) for (const [x, y] of e.zona) if (b.visti[chiave(x, y)]) casella(x, y, c[0], c[1], 1); if (LUMI[e.id]) for (const [x, y] of e.zona || (e.su || []).map((i) => this.fig.get(i)).filter((f) => f?.pf > 0).map((f) => [f.x, f.y])) this.#alone(X(x + .5), Y(y + .5), LUMI[e.id] * s); }
    if (S.area) for (const [x, y] of S.area) casella(x, y, S.areaBuona ? 'rgba(217,120,40,.42)' : 'rgba(120,110,100,.4)', 'rgba(255,200,120,.75)', 1.5);
    if (S.portata) for (const [i, q] of S.portata.r.entries()) { const x0 = Math.max(0, S.portata.x - q), y0 = Math.max(0, S.portata.y - q), x1 = Math.min(b.w, S.portata.x + q + 1), y1 = Math.min(b.h, S.portata.y + q + 1); g.setLineDash([9, 7]); for (const [c, l] of [['rgba(20,14,8,.65)', 5], [i ? 'rgba(255,217,138,.5)' : '#ffd98a', 2.5]]) { g.strokeStyle = c; g.lineWidth = l; g.strokeRect(X(x0) + 2, Y(y0) + 2, (x1 - x0) * s - 4, (y1 - y0) * s - 4); } g.setLineDash([]); }
    if (S.consiglio) { const q = calmo() ? 1 : (Math.sin(performance.now() / 260) + 1) / 2; casella(S.consiglio.x, S.consiglio.y, `rgba(90,200,235,${.25 + q * .35})`, '#e9fbff', 3); }
    if (S.via?.length > 1) { const linea = () => { g.beginPath(); S.via.forEach(([x, y], i) => (i ? g.lineTo(X(x + 0.5), Y(y + 0.5)) : g.moveTo(X(x + 0.5), Y(y + 0.5)))); g.stroke(); }; g.lineJoin = g.lineCap = 'round'; g.strokeStyle = 'rgba(20,14,8,.7)'; g.lineWidth = 7; linea(); g.strokeStyle = S.opp?.length ? '#ff9a6b' : '#ffd98a'; g.lineWidth = 3.5; g.setLineDash([2, 9]); linea(); g.setLineDash([]); const [x, y] = S.via.at(-1); casella(x, y, 'rgba(255,217,138,.28)', '#ffd98a', 2.5); }
    const giu = [], su = []; for (const f of this.fig.values()) if (inVista(f.x, f.y)) (f.pf > 0 ? su : giu).push(f); for (const l of [giu, su]) for (const f of l) this.#segnalino(f, X(f.x + 0.5 + (f.dx || 0)), Y(f.y + 0.5 + (f.dy || 0)), s);
    for (const f of this.fig.values()) { const t = f.pf > 0 && f.u.cond?.afferrato && this.fig.get(f.u.cond.afferrato); if (!t || !inVista(f.x, f.y) || (f.u.lato !== 'g' && !b.ora[chiave(f.u.x, f.u.y)])) continue; const [x0, y0, x1, y1] = [X(t.x + .5), Y(t.y + .5), X(f.x + .5), Y(f.y + .5)], q = .36; g.lineCap = 'round'; for (const [c, l] of [['#1a100a', .17], ['#e8c98a', .09]]) { g.strokeStyle = c; g.lineWidth = s * l; g.beginPath(); g.moveTo(x0 + (x1 - x0) * q, y0 + (y1 - y0) * q); g.lineTo(x1 - (x1 - x0) * q, y1 - (y1 - y0) * q); g.stroke(); } } // chi tiene chi
    for (const [da, [ax, ay]] of S.spinte || []) { const f = this.fig.get(da), w = Math.atan2(ay - f.y, ax - f.x), x = X(ax + .5), y = Y(ay + .5), l = S.spinte.length === 1; casella(ax, ay, l ? 'rgba(255,154,107,.4)' : 'rgba(255,154,107,.2)', '#ff9a6b', l ? 3 : 1.5); g.save(); g.translate(x, y); g.rotate(w); g.beginPath(); g.moveTo(-s * .55, 0); g.lineTo(s * .05, 0); g.moveTo(-s * .12, -s * .17); g.lineTo(s * .1, 0); g.lineTo(-s * .12, s * .17); g.lineCap = g.lineJoin = 'round'; g.strokeStyle = '#1a100a'; g.lineWidth = Math.max(5, s * .16); g.stroke(); g.strokeStyle = '#ffd9b8'; g.lineWidth = Math.max(2.5, s * .08); g.stroke(); g.restore(); }
    if (S.opp) for (const id of S.opp) { const f = this.fig.get(id); if (f) this.#testo('⚔', X(f.x + 0.86), Y(f.y + 0.1), Math.max(15, s * .42), '#ffb08a', '#2a0d06'); }
    if (S.cursore) { const p = Math.max(s, 14), x = X(S.cursore.x) + (s - p) / 2, y = Y(S.cursore.y) + (s - p) / 2; g.strokeStyle = '#fff3d0'; g.lineWidth = 3; g.strokeRect(x + 1.5, y + 1.5, p - 3, p - 3); }
    for (const f of this.fx) if (f.tipo === 'colpo' || f.tipo === 'lampo' || inVista(f.x, f.y)) this.#fx(f, X, Y, s);
  }
  #alone(x, y, r) { const g = this.g, l = g.createRadialGradient(x, y, 0, x, y, r); l.addColorStop(0, 'rgba(255,196,96,.42)'); l.addColorStop(.5, 'rgba(255,170,70,.17)'); l.addColorStop(1, 'rgba(255,150,50,0)'); g.save(); const [ox, oy] = this.schermo(0, 0); g.beginPath(); g.rect(ox, oy, this.b.w * this.cam.s, this.b.h * this.cam.s); g.clip(); g.globalCompositeOperation = 'soft-light'; g.fillStyle = l; g.fillRect(x - r, y - r, r * 2, r * 2); g.fillRect(x - r, y - r, r * 2, r * 2); g.restore(); }
  #testo(t, x, y, px, colore, bordo = '#1a100a') { const g = this.g; g.font = `700 ${px}px Georgia`; g.textAlign = 'center'; g.textBaseline = 'middle'; g.lineJoin = 'round'; g.lineWidth = 4.5; g.strokeStyle = bordo; g.strokeText(t, x, y); g.fillStyle = colore; g.fillText(t, x, y); }
  #scala(x, y, s) { const g = this.g; g.fillStyle = 'rgba(42,30,18,.82)'; g.fillRect(x + s * .12, y + s * .1, s * .76, s * .8); g.fillStyle = '#e4d3a8'; for (let i = 0; i < 5; i++) g.fillRect(x + s * (.18 + i * .035), y + s * (.17 + i * .145), s * (.64 - i * .07), s * .085); }
  #cosa(c, x, y, s) {
    const g = this.g, m = s / 2, i = '#2a1d12', noti = ['pentole', 'casse', 'chiave', 'condotto', 'conca']; g.save(); g.translate(x + m, y + m); g.scale(s / 64, s / 64); g.lineWidth = 2.4; g.strokeStyle = i; g.lineJoin = 'round'; if (c.fatto) g.globalAlpha = 0.6;
    const cerchio = (a, b2, r, f) => { g.beginPath(); g.arc(a, b2, r, 0, 7); g.fillStyle = f; g.fill(); g.stroke(); };
    if (c.id === 'pentole') { cerchio(-14, 3, 10, '#8b8f92'); cerchio(6, -6, 12, '#b87333'); cerchio(17, 11, 8, '#6d7276'); }
    else if (c.id === 'casse') { g.fillStyle = '#a5743f'; g.fillRect(-22, -14, 26, 26); g.strokeRect(-22, -14, 26, 26); g.fillRect(2, -4, 20, 20); g.strokeRect(2, -4, 20, 20); g.beginPath(); g.moveTo(-22, -1); g.lineTo(4, -1); g.moveTo(2, 6); g.lineTo(22, 6); g.stroke(); }
    else if (c.id === 'chiave') { if (!c.fatto) { g.fillStyle = '#ffe9a3'; g.beginPath(); for (let k = 0; k < 8; k++) { const a = (k * Math.PI) / 4, r = k % 2 ? 5 : 17; g.lineTo(Math.cos(a) * r, Math.sin(a) * r); } g.closePath(); g.fill(); g.stroke(); } }
    else if (c.id === 'condotto') { g.fillStyle = '#1c2426'; g.fillRect(-20, -20, 40, 40); g.lineWidth = 4; g.strokeStyle = '#77736a'; g.strokeRect(-20, -20, 40, 40); for (let k = -10; k <= 10; k += 10) { g.beginPath(); g.moveTo(k, -20); g.lineTo(k, 20); g.stroke(); } }
    else if (c.id === 'conca') { cerchio(0, 0, 27, '#a8752c'); cerchio(0, 0, 20, '#4f8a8c'); g.strokeStyle = 'rgba(240,250,246,.8)'; g.lineWidth = 1.6; for (const r of [6, 12]) { g.beginPath(); g.arc(0, 0, r, 0, 7); g.stroke(); } }
    else if (disegnaCosa(c, g)) g.strokeStyle = i;
    else if (!noti.includes(c.id) && !c.apre) cerchio(0, 0, 14, '#c9a35a');
    if (!c.fatto) { g.globalAlpha = 1; g.translate(19, -19); g.rotate(Math.PI / 4); g.fillStyle = '#e9b545'; g.fillRect(-7, -7, 14, 14); g.lineWidth = 2; g.strokeStyle = i; g.strokeRect(-7, -7, 14, 14); }
    g.restore();
  }
  #segnalino(f, x, y, s) {
    const { g, b } = this, u = f.u; if (u.via || (u.tipo && f.pf <= 0 && !f.cade)) return; if (u.lato !== 'g') { const k = chiave(Math.round(f.x), Math.round(f.y)); if (!b.ora[k] && !this.oraPrima?.[k] && !f.muove) return; }
    const r = s * 0.4, S = this.sopra, giu = f.pf <= 0 && !u.tipo; x += (f.scossa || 0) * s * 0.07; const alfa = (u.cond?.nascosto ? 0.6 : 1) * (f.cade ? Math.max(0, 1 - f.cade) : 1); if (alfa !== 1) g.globalAlpha = alfa;
    if (S.attivo === u.id || (S.branco && S.branco === u.branca)) { g.beginPath(); g.arc(x, y, Math.max(6, r + s * 0.075), 0, 7); g.lineWidth = Math.max(2.5, s * 0.07); g.strokeStyle = '#ffcf5e'; g.stroke(); }
    const t = S.bersagli?.get(u.id); if (t && t !== 'no' && S.pulsa && s > LONTANO) { const q = calmo() ? .5 : (Math.sin(performance.now() / 190) + 1) / 2; g.beginPath(); g.arc(x, y, r + s * (.1 + q * .09), 0, 7); g.lineWidth = s * .09; g.strokeStyle = t === 'amico' ? `rgba(255,190,90,${.85 - q * .6})` : `rgba(255,96,64,${.9 - q * .6})`; g.stroke(); } if (t) { g.beginPath(); g.arc(x, y, Math.max(6, r + s * 0.07), 0, 7); g.lineWidth = Math.max(2, s * 0.06); g.strokeStyle = t === 'no' ? 'rgba(220,210,190,.35)' : t === 'amico' ? '#f0a13c' : '#ff7657'; if (s > LONTANO) g.setLineDash([s * .14, s * .09]); g.stroke(); g.setLineDash([]); }
    if (s < LONTANO) { const q = Math.max(3.2, r); g.fillStyle = giu ? '#6b625a' : u.lato === 'n' ? '#d1492f' : u.lato === 'c' ? (ferito(u) ? '#e8894a' : '#b3c04e') : u.tipo ? '#58b39a' : '#3fa0ba'; g.strokeStyle = '#120c07'; g.lineWidth = 1.2; g.beginPath(); if (u.lato === 'n') { g.moveTo(x, y - q * 1.15); g.lineTo(x + q * 1.15, y); g.lineTo(x, y + q * 1.15); g.lineTo(x - q * 1.15, y); g.closePath(); } else g.arc(x, y, q, 0, 7); g.fill(); g.stroke(); }
    else { const p = s * this.dpr, m = p <= 48 ? 48 : p <= 96 ? 96 : 192; const id = volto(u); if (id) { const v = immagine(indirizzo(id)); if (!v.img && !v.attesa) { v.attesa = true; v.p.then((i) => i && this.ridisegna()); } } if (u.cond?.prono && !giu) { g.save(); g.translate(x, y + s * .1); g.scale(1, .72); g.rotate(Math.PI / 2); g.drawImage(figura(u, giu, m), -s / 2, -s / 2, s, s); g.restore(); } else g.drawImage(figura(u, giu, m), x - s / 2, y - s / 2, s, s); // chi è a terra si vede sdraiato
      if (u.cond?.trattenuto) { g.strokeStyle = 'rgba(245,232,200,.6)'; g.lineWidth = 1; for (let k = -2; k <= 2; k++) { const d = Math.sqrt(1 - (k / 2.6) ** 2) * r; g.beginPath(); g.moveTo(x + (k * r) / 2.6, y - d); g.lineTo(x + (k * r) / 2.6, y + d); g.moveTo(x - d, y + (k * r) / 2.6); g.lineTo(x + d, y + (k * r) / 2.6); g.stroke(); } }
      const c = u.cond, glifi = c && ((c.dorme ? 'z' : '') + (c.prono ? '⤓' : '') + (c.schiva ? '◆' : '') + (c.distratto ? '!' : '') + (c.preparato ? '◎' : '') + (c.lento ? '❄' : '') + (c.segnato ? '✶' : '') + (c.nascosto ? '◌' : '')); if (glifi) this.#testo(glifi, x + r * .75, y - r * .85, Math.max(11, s * .26), '#fff1c4'); }
    if (u.lato !== 'c' && s > 9) { const w = Math.max(7, r * 1.7), h = Math.max(2.5, s * .1), q = Math.max(0, Math.min(1, f.pf / u.pfMax)), bx = x - w / 2, by = y + r * .82; if (s >= LONTANO || q < 1) { g.fillStyle = '#17100a'; g.fillRect(bx - 1.2, by - 1.2, w + 2.4, h + 2.4); g.fillStyle = q > .5 ? '#8fc06a' : q > .25 ? '#e8b23e' : '#e8654a'; g.fillRect(bx, by, f.pf > 0 ? Math.max(w * q, Math.min(4, w * .2)) : 0, h); }
      if (u.cond?.trattenuto && f.pf > 0 && s > 26) this.#testo(`in rete · ${f.pf} pf`, x, y - r - s * .06, Math.max(12, s * .24), '#fff1c4'); }
    if (ferito(u) && s >= LONTANO) { const q = Math.max(6, s * .17), bx = x + r * .78, by = y + r * .72; g.beginPath(); g.arc(bx, by, q, 0, 7); g.fillStyle = '#fff6e0'; g.fill(); g.lineWidth = Math.max(1.5, s * .035); g.strokeStyle = '#a8321f'; g.stroke(); g.fillStyle = '#a8321f'; const l = q * .56, k = q * .2; g.fillRect(bx - l, by - k, l * 2, k * 2); g.fillRect(bx - k, by - l, k * 2, l * 2); } // una croce per chi è ferito
    const dardi = S.dardi?.get(u.id); if (dardi) { const q = Math.max(9, s * .23), dx = x - r * .85, dy = y - r * .75; g.beginPath(); g.arc(dx, dy, q, 0, 7); g.fillStyle = '#5b34b8'; g.fill(); g.lineWidth = 2; g.strokeStyle = '#efe4ff'; g.stroke(); g.fillStyle = '#fff'; g.font = `700 ${q * 1.45}px "Segoe UI",sans-serif`; g.textAlign = 'center'; g.textBaseline = 'middle'; g.fillText(dardi, dx, dy + 1); }
    if (alfa !== 1) g.globalAlpha = 1;
  }
  #fx(f, X, Y, s) {
    const g = this.g; g.save();
    if (f.tipo === 'testo') { g.globalAlpha = Math.min(1, (1 - f.k) * 3); this.#testo(f.testo, X(f.x + .5), Y(f.y) - (calmo() ? 0 : f.k * s * .55), Math.max(14, s * (f.grande ? .5 : .36)), f.colore); }
    else if (f.tipo === 'dado') { const x = X(f.x + .5), y = Y(f.y) - s * .12, r = Math.max(17, s * .36), gira = f.k < .45 && !calmo(); g.translate(x, y - r); g.save(); if (gira) g.rotate(f.k * 14); g.beginPath(); for (let i = 0; i < 6; i++) g.lineTo(Math.sin((i * Math.PI) / 3) * r, -Math.cos((i * Math.PI) / 3) * r); g.closePath(); g.fillStyle = '#f3e6c4'; g.fill(); g.lineWidth = 2.5; g.strokeStyle = '#2a1d12'; g.stroke(); g.restore(); g.textAlign = 'center'; g.textBaseline = 'middle'; g.fillStyle = '#2a1d12'; g.font = `700 ${r * .95}px Georgia`; g.fillText(gira ? 1 + Math.floor(f.k * 977) % 20 : f.n, 0, 1);
      if (!gira && f.sotto) { g.font = `600 ${Math.max(13, s * .26)}px "Segoe UI",sans-serif`; const w = g.measureText(f.sotto).width + 14, h = Math.max(20, s * .38), sotto = this.schermo(0, f.y)[1] > r * 2 + h + 12 ? -r - h - 3 : r + 3; g.fillStyle = f.ok === undefined ? '#2b2118' : f.ok ? '#2f5a2a' : '#6e2a1c'; g.beginPath(); g.roundRect(-w / 2, sotto, w, h, 5); g.fill(); g.fillStyle = '#fff6e0'; g.fillText(f.sotto, 0, sotto + h / 2 + 1); } }
    else if (f.tipo === 'colpo') { const k = Math.min(1, f.k * 1.15), x = X(f.da.x + .5 + (f.a.x - f.da.x) * k), y = Y(f.da.y + .5 + (f.a.y - f.da.y) * k), w = Math.atan2(f.a.y - f.da.y, f.a.x - f.da.x), c = DANNI[f.danno]; g.lineCap = 'round'; g.lineWidth = c ? Math.max(5, s * .13) : 3; g.strokeStyle = c || '#2a1d12'; g.beginPath(); g.moveTo(x - Math.cos(w) * s * .45, y - Math.sin(w) * s * .45); g.lineTo(x, y); g.stroke(); if (c) { g.fillStyle = '#fff'; g.beginPath(); g.arc(x, y, s * .08, 0, 7); g.fill(); } }
    else if (f.tipo === 'lampo') { g.globalAlpha = (1 - f.k) * .75; g.fillStyle = f.colore; for (const [x, y] of f.celle) g.fillRect(X(x), Y(y), s + 1, s + 1); }
    g.restore();
  }
}

/* ---------- l’interfaccia della battaglia ---------- */
const ROMANI = ['', 'I', 'II', 'III', 'IV', 'V', 'VI', 'VII', 'VIII', 'IX'];
const NUMERI = ['', 'Un', 'Due', 'Tre', 'Quattro', 'Cinque', 'Sei', 'Sette', 'Otto', 'Nove', 'Dieci', 'Undici'];
const VELOCITA = { lenta: 1.7, normale: 1, veloce: 0.35 };
const attesa = (ms) => new Promise((ok) => setTimeout(ok, ms));
/** Come si vedono sul terreno gli incantesimi che ci restano: riempimento e bordo. */
const ZONE = { ...ZONE_NUOVE, nube_nebbia: ['rgba(214,220,226,.72)', 'rgba(245,248,250,.35)'], unto: ['rgba(120,92,30,.5)', 'rgba(214,184,96,.65)'], intralciare: ['rgba(52,104,40,.45)', 'rgba(140,196,96,.7)'], luminescenza: ['rgba(150,110,220,.3)', 'rgba(204,170,255,.6)'], polla: ['rgba(48,128,190,.42)', 'rgba(150,214,245,.7)'] }, LUMI = { luce: 6, produrre_fiamma: 4, luci_danzanti: 3 };
/** Si accendono e si spengono, o si lasciano finire: non sono mosse del turno. */
const interruttore = (a) => ['punisci', 'reazione', 'smetti'].includes(a.az?.t);
/** Che cosa si sceglie, uno alla volta: [uno, tanti]. */
const pezzi = (m) => (m.genere === 'dardi' ? ['dardo', 'dardi'] : m.raggi ? ['raggio', 'raggi'] : ['bersaglio', 'bersagli']);
const maiuscola = (t) => t[0].toUpperCase() + t.slice(1);
/** Aree che non si lanciano addosso a qualcuno. */
const NIENTE = { passo_velato: 'Ricompari qui.', nube_nebbia: 'Chi è dentro non vede e non si vede.', luci_danzanti: 'Fa luce qui attorno.', creare_distruggere_acqua: 'Disperde la nebbia.', polla: 'Rallenta i nemici e cura i compagni feriti che ci entrano.' };
const magiaBersaglio = (m) => ['attacco', 'ts', 'dardi'].includes(m.genere);
/** Le mosse che dicono chi sei, dalla più tipica: nella vista essenziale entrano le prime due che si possiedono. */
const TIPICHE = ['mani', 'punisci', 'vento', 'impeto', 'frenesia', 'ira', 'irruento', 'raffica', 'raffica:atterra', 'arti', 'voce_altrove', 'ispira', 'torna', 'forma:lupo', 'magia:marchio_cacciatore', 'magia:deflagrazione_occulta', 'conto_aperto', 'magia:raggio_gelo', 'magia:dardo_fuoco', 'magia:dardo_incantato', 'magia:fiamma_sacra', 'magia:cura_ferite', 'nascondi', 'disimpegno'];
const PRIMA_MAPPA = 'fontana'; // il primo scontro: pochi comandi e la guida del primo turno
const GUIDA = ['Muoviti', 'Colpisci', 'Azione e azione bonus', 'Finisci il turno'];
const elenca = (l) => (l.length < 2 ? l.join('') : l.slice(0, -1).join(', ') + ' e ' + l.at(-1));
/** Che cosa scegliere sulla mappa per le mosse che non colpiscono. */
const DOVE = { soccorri: 'Scegli chi soccorrere sulla mappa', spingi: 'Scegli chi spingere: la freccia mostra dove finisce', atterra: 'Scegli chi buttare a terra', afferra: 'Scegli chi afferrare', aiuto: 'Scegli il nemico da distrarre', frenesia: 'Scegli chi colpire ancora', arti: 'Scegli chi colpire ancora', raffica: 'Scegli chi colpire con la raffica', ispira: 'Scegli il compagno da ispirare', voce_altrove: 'Scegli chi ingannare', sveglia: 'Scegli chi svegliare', salta: 'Scegli dove saltare' };
const uguale = (a, b) => JSON.stringify(a) === JSON.stringify(b);
/** I turni di fila di creature uguali diventano una voce sola. */
export function voci(b) {
  const per = new Map(b.unita.map((u) => [u.id, u])), l = [];
  for (const id of b.ordine) { const u = per.get(id); if (!u || !presente(u) || u.morto) continue; const k = u.tipo ? u.lato + ':' + u.tipo : u.id, p = l.at(-1); if (p && p.k === k) p.unita.push(u); else l.push({ k, unita: [u] }); }
  return l;
}
const nomeVoce = (v) => (v.unita.length > 1 ? `${CREATURE[v.unita[0].tipo]?.nome || v.unita[0].nome} ×${v.unita.length}` : v.unita[0].nome);

/** Che cosa ha fatto un branco, in una riga: «Lupo ×12: 9 attacchi, 5 a segno, 31 danni a Sera e Hilde.» */
/** Le righe che dicono che cosa è successo a un civile: in un turno di branco non stanno nel riassunto e si scrivono per intero. */
export const deiCivili = (b, eventi) => { const civili = new Set(b.unita.filter((u) => u.lato === 'c').map((u) => u.id)), l = []; let colpito = false; for (const e of eventi) { if ((e.t === 'danno' || e.t === 'cade') && civili.has(e.id)) colpito = true; else if (e.t === 'testo' && colpito) { l.push(e.testo); colpito = false; } } return l; };
export function riassunto(b, eventi, primo) {
  const per = new Map(b.unita.map((u) => [u.id, u])), capo = per.get(primo), suoi = new Set([primo]), tuoi = {}; let attacchi = 0, segno = 0, danni = 0, subiti = 0, ultimo = null, mossi = 0; const caduti = [];
  const turni = eventi.filter((e) => e.t === 'turno'); for (const e of turni) if (per.get(e.id)?.branca === capo.branca) suoi.add(e.id);
  for (const e of eventi) {
    if (e.t === 'attacco') { ultimo = e; if (suoi.has(e.da)) attacchi++; } else if (e.t === 'd20' && ultimo && e.id === ultimo.da && e.contro !== undefined) { if (suoi.has(e.id) && e.ok) segno++; } else if (e.t === 'muovi' && suoi.has(e.id)) mossi++;
    else if (e.t === 'danno') { if (suoi.has(e.id)) subiti += e.n; else if (per.get(e.id)?.lato !== 'c') { danni += e.n; tuoi[e.id] = (tuoi[e.id] || 0) + e.n; } } else if (e.t === 'cade' && !suoi.has(e.id) && per.get(e.id)?.lato !== 'c') caduti.push(per.get(e.id)?.nome);
  }
  const chi = Object.keys(tuoi).sort((a, c) => tuoi[c] - tuoi[a]).map((i) => per.get(i)), nomi = chi.length > 4 ? [...chi.slice(0, 3).map((u) => u.nome), `altri ${chi.length - 3}`] : chi.map((u) => u.nome), nome = `${CREATURE[capo.tipo]?.nome || capo.nome} ×${suoi.size}`;
  const p = attacchi ? [`${attacchi} ${attacchi > 1 ? 'attacchi' : 'attacco'}, ${segno} a segno${danni ? `, ${danni} danni a ${elenca(nomi)}` : ''}`] : [mossi ? 'avanzano' : 'restano dove sono']; if (subiti) p.push(`subiscono ${subiti} danni`); if (caduti.length) p.push(`a terra: ${caduti.length > 4 ? caduti.length : elenca(caduti)}`); return `${nome}: ${p.join('; ')}.`;
}

export class Battaglia {
  /** ctx: {mossa(m), avvisa(testo), annuncia(testo), apri(titolo, contenuto, opzioni), chiudi(), inPausa(), guida(), tutorial(), protagonista, mappa, preferenze, ricorda, scegliGuida()} */
  constructor(radice, ctx) {
    this.ctx = ctx; this.modo = { t: 'muovi' }; this.coda = []; this.occupata = true; this.cursore = null; this.capo = null; this.tut = null; this.scheda = 'squadra'; this.filtro = ''; this.soloPortata = false; this.rapido = null; this.aperte = new Set(); this.gruppi = new Map(); this.risalto = null; this.tutte = false; this.lez = null; this.dardi = [];
    const zoom = (k, s, t) => el('button', { type: 'button', title: t, 'aria-label': t, onclick: () => (k ? this.griglia.zoom(k) : this.centra()) }, s);
    this.tela = el('canvas', { tabindex: '0', role: 'application', 'aria-label': 'Mappa della battaglia. Frecce per muovere il cursore, Invio per confermare, Tab per passare fra i bersagli, C per centrare.' });
    this.parti = { ordine: el('div', { class: 'ordine' }), fumetto: el('div', { class: 'fumetto', hidden: true }), striscia: el('div', { class: 'striscia', hidden: true, role: 'status' }), tutorial: el('section', { class: 'tutorial', hidden: true, 'aria-label': 'Tutorial' }), fine: el('section', { class: 'fine-scontro', hidden: true }), linguette: el('div', { class: 'linguette', role: 'tablist' }), filtri: el('div', { class: 'filtri' }), elenco: el('div', { class: 'elenco' }), registro: el('div', { class: 'registro', role: 'log', tabindex: '0', 'aria-label': 'Registro della battaglia' }), equip: el('section', { class: 'equip', 'aria-label': 'Equipaggiamento' }), chi: el('section', { class: 'di-turno', 'aria-label': 'Chi gioca e risorse del turno' }), azioni: el('section', { class: 'azioni', 'aria-label': 'Azioni e magie' }), scheda: el('div', { 'data-voce-scheda': true, class: 'scheda-comando' }), guida: el('p', { class: 'guida-modo', role: 'status' }), intorno: el('div', { class: 'intorno' }), passo: el('div', { class: 'passo' }), lezione: el('section', { class: 'lezione', hidden: true, 'aria-label': 'Guida del primo turno' }), riflettore: el('div', { class: 'riflettore', hidden: true, 'aria-hidden': 'true' }) };
    const p = this.parti, vel = el('select', { id: 'velocita', title: 'Velocità dei turni automatici', onchange: (e) => { ctx.preferenze.velocita = e.target.value; ctx.ricorda(); } }, Object.keys(VELOCITA).map((v) => el('option', { value: v, selected: ctx.preferenze.velocita === v }, v[0].toUpperCase() + v.slice(1))));
    p.filtri.append(this.cerca = el('input', { type: 'search', placeholder: 'Cerca per nome', 'aria-label': 'Cerca per nome', oninput: (e) => { this.filtro = e.target.value.toLowerCase(); this.elenco(); } }), el('label', {}, el('input', { type: 'checkbox', onchange: (e) => { this.soloPortata = e.target.checked; this.elenco(); } }), 'A portata'));
    this.radice = el('div', { class: 'battaglia' }, p.ordine, el('div', { class: 'campo' }, this.tela, el('div', { class: 'zoom' }, zoom(1.25, '+', 'Ingrandisci'), zoom(0.8, '−', 'Rimpicciolisci'), zoom(0, '◎', 'Centra; di nuovo per vedere tutto (C)')), el('div', { class: 'apri-fianco' }, [['squadra', 'Squadra'], ['registro', 'Registro']].map(([k, t]) => el('button', { type: 'button', 'data-apre': k, onclick: () => this.apriFianco(k) }, t))), p.fumetto, p.striscia, p.tutorial, p.fine),
      el('aside', { class: 'fianco', onclick: (e) => { if (telefono() && e.target.closest('.volto,.riga-unita')) this.apriFianco(); } }, el('button', { type: 'button', class: 'chiudi-fianco', onclick: () => this.apriFianco() }, 'Chiudi'), p.linguette, p.filtri, p.elenco, el('div', { class: 'testa-registro' }, el('h2', {}, 'Registro'), el('label', { for: 'velocita' }, 'Turni automatici'), vel), p.registro), el('div', { class: 'comandi' }, el('div', { class: 'testa-plancia' }, p.guida, p.intorno), p.equip, p.chi, p.azioni, el('section', { class: 'lato', 'aria-label': 'Spiegazione' }, p.scheda), p.passo), p.riflettore, p.lezione);
    p.lezione.append(this.detto = el('div', { role: 'status' }), this.tastiLezione = el('div', { class: 'riga' })); this.oss = new ResizeObserver(() => requestAnimationFrame(() => this.#posaLezione())); this.oss.observe(this.radice); // dopo che la mappa si è rimisurata
    radice.replaceChildren(this.radice); this.griglia = new Griglia(this.tela); this.radice.battaglia = this; /* appiglio per prove/pagina.mjs */ this.griglia.suPassa = (c, d) => this.passa(c && this.mira(c), d); this.griglia.suAnnulla = () => { if (this.modo.t === 'muovi' || this.occupata) return false; this.annulla(); return true; }; this.parti.fumetto.addEventListener('pointerleave', (e) => { if (e.pointerType !== 'touch' && e.relatedTarget !== this.tela) this.passa(null); }); this.griglia.suClic = (c, dito, punto) => { if (this.apertaVoce) { this.apertaVoce = null; this.ordine(this.b, this.turnoVoce); return; } if (dito) return this.tocco(c, punto); this.dito = false; this.clic(this.mira(c)); };
    this.schermo = matchMedia(TELEFONO); this.suSchermo = () => { this.apriFianco(); this.rinfresca(); }; this.schermo.addEventListener('change', this.suSchermo);
    this.tela.addEventListener('keydown', (e) => this.tastiTela(e)); this.tela.addEventListener('blur', () => { this.cursore = null; this.passa(null); });
  }
  chiudi() { this.chiusa = true; this.oss.disconnect(); this.schermo.removeEventListener('change', this.suSchermo); this.griglia.chiudi(); }
  /** Sul telefono squadra e registro stanno chiusi, e si aprono sopra la mappa. */
  apriFianco(k) { if (!k) return void delete this.radice.dataset.aperto; this.radice.dataset.aperto = k; const r = this.parti.registro; if (k === 'registro') r.scrollTop = r.scrollHeight; }
  /** Col dito non c’è passaggio del mouse: il primo tocco mostra l’anteprima, il secondo sulla stessa casella conferma. Se non c’è niente da anticipare, uno basta. */
  async tocco(c, punto) {
    this.dito = true; const m = this.mira(c); if (this.occupata || this.b.esito || !this.mia || !this.ant || this.tut?.ferma) return this.clic(m);
    const u = this.u, k = [m.x, m.y, u.id, u.x, u.y, this.b.round, this.dardi.length, JSON.stringify(this.modo)].join();
    if (this.toccata !== k) { const agisce = await this.passa(m, punto); if (agisce === undefined) return; if (agisce) return void (this.toccata = k); }
    this.toccata = null; this.passa(null); await this.clic(m);
  }
  /** All’inizio di un turno tuo, sul telefono: in vista tu e, se ci sta, il nemico più vicino. */
  inquadraTurno() {
    const G = this.griglia, u = this.u; G.misura(); if (G.w < 50) return; const n = this.b.unita.filter((c) => c.lato === 'n' && c.pf > 0 && !c.via && this.b.ora[chiave(c.x, c.y)]).sort((a, c) => dist(u, a) - dist(u, c))[0];
    let s = 44, x = u.x + .5, y = u.y + .5; if (n) { s = Math.max(30, Math.min(48, G.w / (Math.abs(n.x - u.x) + 2), G.h / (Math.abs(n.y - u.y) + 2))); const verso = (d, m) => Math.max(-m, Math.min(m, d / 2)); x += verso(n.x - u.x, Math.max(0, G.w / 2 / s - 1.5)); y += verso(n.y - u.y, Math.max(0, G.h / 2 / s - 1.5)); }
    G.cam = { x, y, s }; G.zoom(1);
  }
  trova(id) { return this.per.get(id); }
  attivo(b = this.b) { return b.fase === 'battaglia' ? b.unita.find((u) => u.id === b.ordine[b.t]) : null; }
  get u() { return this.b.fase === 'battaglia' ? this.attivo() : this.trova(this.capo) || this.b.unita.find((v) => v.lato === 'g' && !v.auto && v.pf > 0) || this.b.unita[0]; }
  get mia() { const u = this.u; return !this.b.esito && u?.lato === 'g' && !u.auto && u.pf > 0 && !u.cond.dorme && !ponte.effettiSu(this.b, u).some((e) => e.id === 'risata_incontenibile' || e.id === 'comando'); }
  centra() { const g = this.griglia, u = this.u, vicino = Math.abs(g.cam.x - u.x - .5) < .6 && Math.abs(g.cam.y - u.y - .5) < .6 && g.cam.s > LONTANO; g.inquadrata = true; g.inquadra(u, vicino); if (!vicino && g.cam.s < 36) { g.cam.s = 44; g.cam.x = u.x + .5; g.cam.y = u.y + .5; } g.ridisegna(); }
  #tempo(ms) { return ms * (VELOCITA[this.ctx.preferenze.velocita] || 1); }

  /** Riceve la battaglia nuova: anima gli eventi, poi mostra lo stato vero. */
  async aggiorna(b, eventi, animata) {
    const prima = this.b; this.occupata = true; this.dardi = []; this.radice.classList.add('scorre'); this.passa(null); Object.assign(this.griglia.sopra, { raggi: null, bersagli: null, portata: null }); this.eventi = animata ? eventi || [] : []; this.griglia.salto = !!this.rapido;
    if (!prima) { this.b = b; this.per = new Map(b.unita.map((u) => [u.id, u])); this.griglia.imposta(b, this.ctx.mappa.stile); this.griglia.inquadra(this.trova(this.ctx.protagonista) || b.unita[0]); b.log.slice(-80).forEach((t) => this.scrivi(t)); await this.#pannelli(); if (animata && b.fase === 'battaglia') await this.annuncio('Iniziativa!'); }
    else { if (this.eventi.length) await this.anima(prima, b, this.eventi); if (this.chiusa) return; this.b = b; this.per = new Map(b.unita.map((u) => [u.id, u])); this.griglia.imposta(b, this.ctx.mappa.stile, prima); }
    if (this.chiusa) return; const u = this.u; if (prima && (prima.fase !== b.fase || (b.fase === 'battaglia' && this.attivo(prima)?.id !== u.id))) { this.modo = { t: 'muovi' }; this.tutte = false; }
    await this.#pannelli(); if (this.chiusa) return; if (telefono() && this.mia && (!prima || prima.fase !== b.fase || this.attivo(prima)?.id !== u.id)) this.inquadraTurno(); this.griglia.salto = false; this.occupata = false; this.radice.classList.remove('scorre'); this.passoTutorial(); this.passoLezione(); this.prossimo();
  }
  /** Chiede una volta sola ciò che serve per il turno e ridisegna i pannelli. */
  async #pannelli() { const b = this.b; this.ant = this.mia ? await ponte.anteprima(this.u.id) : null; if (this.chiusa || b !== this.b) return; this.l = null; if (this.modo.t !== 'muovi' && this.azioni().find((a) => a.modo && uguale(a.modo, this.modo))?.chiusa !== null) this.modo = { t: 'muovi' }; this.pannelli(); }
  /** Decide se tocca al giocatore o se lasciar scorrere un turno automatico. Il ciclo si ferma mentre è aperta una finestra. */
  async prossimo() {
    if (this.ciclo) return; this.ciclo = true;
    try {
      while (!this.chiusa) {
        if (this.coda.length) { await this.ctx.mossa(this.coda.shift()); continue; }
        const u = this.u; if (this.b.esito || this.b.fase !== 'battaglia' || this.mia) { const veloce = this.rapido; this.rapido = null; if (this.b.esito) this.finita(); else if (veloce) { this.comandi(); this.griglia.segui(u.x, u.y); } return; } if (this.tut) return;
        if (u.lato === 'g' && !u.tipo && u.id !== this.ctx.protagonista && u.pf > 0 && !u.cond.dorme && this.ctx.tutorial() === 'da_fare' && !this.spiegato) { this.rapido = null; this.apriTutorial(u); return; }
        if (this.rapido === 'nemici' && u.lato !== 'n') { this.rapido = null; this.comandi(); }
        if (this.rapido) await attesa(0); else { this.griglia.salto = false; await this.griglia.anima(this.#tempo(420)); } while (this.ctx.inPausa() && !this.chiusa) await attesa(120); if (this.chiusa || this.coda.length) continue;
        if (!(await this.ctx.mossa({ t: 'automatico', blocco: true }))) return;
      }
    } finally { this.ciclo = false; if (this.coda.length && !this.chiusa && !this.occupata) this.prossimo(); }
  }
  salta(fino) { this.rapido = fino; this.griglia.salta(); this.comandi(); }
  async chiedi(az) { if (this.occupata || this.ctx.inPausa()) return; this.occupata = true; const di = this.b.fase === 'esplora' ? { di: this.u.id } : {}; const ok = await this.ctx.mossa({ t: 'battaglia', az: { ...az, ...di } }); if (!ok) this.occupata = false; return ok; }
  guida(come, chi = {}) { this.coda.push({ t: 'guida', come, ...chi }); if (this.occupata || this.ciclo) this.griglia.salta(); else this.prossimo(); }

  /* ----- eventi ----- */
  async anima(prima, b, eventi) {
    const G = this.griglia, per = new Map(b.unita.map((u) => [u.id, u])), k = { prima, b, per, breve: false }, tracce = [[]]; for (const e of eventi) { if (e.t === 'turno') tracce.push([]); tracce.at(-1).push(e); }
    const primo = this.attivo(prima)?.id, capo = primo && per.get(primo), folla = capo?.tipo && prima.fase === 'battaglia' ? eventi.filter((e) => e.t === 'turno' && per.get(e.id)?.branca === capo.branca && b.ordine.indexOf(e.id) > b.ordine.indexOf(primo)).length : 0;
    if (folla < 1) { for (const t of tracce) await this.#traccia(t, k); return; }
    // un branco: le animazioni si sovrappongono, il registro ne fa una riga che si apre
    let fine = tracce.length; while (fine > 1 && per.get(tracce[fine - 1][0].id)?.branca !== capo.branca) fine--; const blocco = tracce.slice(0, fine), resto = tracce.slice(fine), righe = blocco.flat().filter((e) => e.t === 'testo').map((e) => e.testo);
    G.sopra.attivo = null; G.sopra.branco = capo.branca; this.ordine(b, primo); k.breve = true; const fuoco = blocco.flat().filter((e) => e.t === 'attacco' || e.t === 'muovi').map((e) => (e.t === 'attacco' ? per.get(e.a) : { x: e.via.at(-1)[0], y: e.via.at(-1)[1] })).filter((p) => p && b.ora[chiave(p.x, p.y)]);
    if (fuoco.length) await G.segui(...['x', 'y'].map((q) => Math.round(fuoco.reduce((a, p) => a + p[q], 0) / fuoco.length)), 0.22); const passo = this.#tempo(Math.min(170, 2000 / blocco.length)); await Promise.all(blocco.map((t, i) => G.anima(i * passo).then(() => this.#traccia(t, k))));
    G.sopra.branco = null; const r = riassunto(b, blocco.flat(), primo); this.scrivi(r, righe); const civili = deiCivili(b, blocco.flat()); for (const t of civili) this.scrivi(t); this.ctx.annuncia([r, ...civili].join(' ')); k.breve = false; for (const t of resto) await this.#traccia(t, k);
  }
  async #traccia(l, k) { let insieme = []; for (const e of l) { if (this.chiusa) return; if (insieme.length && !(e.t === 'muovi' && e.insieme)) { await Promise.all(insieme); insieme = []; } if (e.t === 'muovi') insieme.push(this.#evento(e, k)); else await this.#evento(e, k); } await Promise.all(insieme); }
  async #evento(e, { prima, b, per, breve }) {
    const G = this.griglia, T = (ms) => this.#tempo(ms), fermo = calmo(), F = (id) => { let f = G.fig.get(id); if (!f) { const u = per.get(id); f = { x: u.x, y: u.y, pf: u.pfMax, u }; G.fig.set(id, f); } return f; }, visibile = (id) => { const u = per.get(id), f = G.fig.get(id); return u && (u.lato === 'g' || b.ora[chiave(u.x, u.y)] || (f && prima.ora[chiave(Math.round(f.x), Math.round(f.y))])); };
    const dove = e.id ?? e.a ?? e.da; if (dove === undefined || visibile(dove) || (e.da && visibile(e.da))) document.dispatchEvent(new CustomEvent('gioco:evento', { detail: { e, da: per.get(e.da ?? e.id), dopo: e.t === 'cura' ? this.eventi[this.eventi.indexOf(e) + 1] : null, passo: T(breve ? 70 : 120) } })); // per suoni.js
    switch (e.t) {
      case 'testo': if (!breve) this.scrivi(e.testo); return;
      case 'turno': { if (breve) return; const u = per.get(e.id); G.sopra.attivo = e.id; this.ordine(b, e.id); if (visibile(e.id)) { await G.segui(u.x, u.y); if (u.lato === 'g' && !u.auto) this.ctx.annuncia('Tocca a ' + u.nome); } return G.anima(T(140)); }
      case 'muovi': {
        const f = F(e.id), n = e.via.length - 1; if (n < 1) return; if (!visibile(e.id)) { [f.x, f.y] = e.via.at(-1); return; } if (!e.insieme && !breve) await G.segui(...e.via.at(-1), 0.1); f.muove = true;
        if (e.come === 'salto' || e.come === 'spinta') { const [x0, y0] = e.via[0], [x1, y1] = e.via.at(-1), salto = e.come === 'salto'; return G.anima(fermo ? 1 : T(salto ? 300 + 90 * n : 260), (q) => { const p = salto ? q : 1 - (1 - q) ** 3; f.x = x0 + (x1 - x0) * p; f.y = y0 + (y1 - y0) * p; f.dy = salto && q < 1 ? -Math.sin(q * Math.PI) * (.35 + n * .15) : 0; if (q >= 1) f.muove = false; }); }
        return G.anima(fermo ? 1 : T(Math.min(breve ? 500 : 1300, (breve ? 70 : 120) * n)), (q) => { const p = Math.min(n - 1e-6, q * n), i = Math.floor(p), [x0, y0] = e.via[i], [x1, y1] = e.via[i + 1]; if (q >= 1) { [f.x, f.y] = e.via.at(-1); f.muove = false; } else { f.x = x0 + (x1 - x0) * (p - i); f.y = y0 + (y1 - y0) * (p - i); } }); }
      case 'attacco': { if (!visibile(e.da) && !visibile(e.a)) return; const a = F(e.da), c = F(e.a); if (e.lontano) return G.effetto({ tipo: 'colpo', da: { x: a.x, y: a.y }, a: { x: c.x, y: c.y }, danno: e.tipo }, T(fermo ? 200 : 300)); if (!fermo) await G.anima(T(breve ? 180 : 240), (q) => { const p = Math.sin(q * Math.PI) * .32; a.dx = Math.sign(c.x - a.x) * p; a.dy = Math.sign(c.y - a.y) * p; }); return; }
      case 'd20': { if (!visibile(e.id)) return; const f = F(e.id); if (breve) { if (e.ok === false) G.scritta(f.x, f.y + .15, 'mancato', '#d9ccb0', T(420)); return; } return G.effetto({ tipo: 'dado', x: f.x, y: f.y, n: e.n, ok: e.ok, sotto: e.contro !== undefined ? `${e.tot} contro ${e.contro}` : e.nome }, T(950)); }
      case 'danno': case 'cura': { const f = F(e.id), giu = e.t === 'danno'; if (f.u?.lato !== 'c') f.pf = giu ? Math.max(0, f.pf - e.n) : f.pf + e.n; if (!visibile(e.id)) return; if (giu && !fermo) G.anima(T(260), (q) => { f.scossa = q < 1 ? Math.sin(q * 22) : 0; }); const p = G.scritta(f.x + (breve ? (e.n % 5) * .12 - .24 : 0), f.y + .1, (!e.n ? '' : giu ? '−' : '+') + e.n, giu ? '#ff8f73' : '#b6e58d', T(620), !breve); if (!breve) await p; return; }
      case 'cade': { const f = F(e.id); f.pf = 0; const p = G.anima(T(380), (q) => { f.cade = q; }); if (!breve) await p; return; }
      case 'magia': { const m = MAGIE[e.magia]; if (e.area && visibile(e.id)) return G.effetto({ tipo: 'lampo', celle: e.area, colore: DANNI[m.tipo] || '#c9b6e8' }, T(520)); if (['effetto', 'armatura', 'stabilizza', 'temporanei', 'reazione'].includes(m.genere)) { const l = (e.bersagli || [e.a || e.id]).filter((id) => per.has(id) && visibile(id)).map((id) => { const f = F(id); return [f.x, f.y]; }); return l.length ? G.effetto({ tipo: 'lampo', celle: l, colore: '#c9b6e8' }, T(420)) : undefined; } if (m.genere === 'dardi') { const a = F(e.id); await Promise.all((e.bersagli || Array(m.numero).fill(e.a)).filter((id) => id && visibile(id)).map((id, i) => { const c = F(id); return G.anima(T(i * 90)).then(() => G.effetto({ tipo: 'colpo', da: { x: a.x, y: a.y }, a: { x: c.x, y: c.y }, danno: 'forza' }, T(320))); })); } return; }
      case 'salva': { const f = F(e.id); return G.scritta(f.x, f.y, 'In salvo!', '#dfe99a', T(750)); }
      case 'rete': { const f = F(e.id); return G.scritta(f.x, f.y, 'La rete!', '#f5e8c8', T(750)); }
      case 'arriva': F(e.id); return;
      case 'incontro': return this.annuncio('Iniziativa!'); case 'calma': return this.annuncio('Torna la calma');
    }
  }
  async annuncio(t) { const s = this.parti.striscia; s.textContent = t; s.hidden = false; await this.griglia.anima(this.#tempo(850)); s.hidden = true; }
  /** Una riga del registro; con i particolari diventa una riga che si apre. Le righe lontane non vengono disegnate (content-visibility). */
  scrivi(t, particolari) { const r = this.parti.registro, fondo = r.scrollHeight - r.scrollTop - r.clientHeight < 60; r.append(particolari?.length ? el('details', { ontoggle: (e) => { if (e.target.open && e.target.childElementCount === 1) e.target.append(...particolari.map((q) => el('p', {}, q))); } }, el('summary', {}, t)) : el('p', {}, t)); while (r.childElementCount > 400) r.firstChild.remove(); if (fondo) r.scrollTop = r.scrollHeight; }

  /* ----- pannelli ----- */
  pannelli() { const u = this.u; this.ordine(this.b, this.b.fase === 'battaglia' ? u.id : null); this.griglia.sopra.attivo = this.mia || this.b.fase === 'battaglia' ? u?.id : null; this.fianco(); this.comandi(); this.evidenzia(); }
  ordine(b, id) {
    if (id !== this.turnoVoce) { this.turnoVoce = id; this.apertaVoce = null; } // l’elenco aperto copre la mappa: si chiude col turno
    const p = this.parti.ordine, noto = (u) => u.lato === 'g' || b.ora[chiave(u.x, u.y)] || b.visti[chiave(u.x, u.y)]; if (b.fase !== 'battaglia') { p.replaceChildren(el('strong', { class: 'round' }, this.ctx.mappa.titolo), el('span', { class: 'sola' }, 'Esplorazione: muovetevi liberamente.')); return; }
    const l = voci(b), ora = l.findIndex((v) => v.unita.some((u) => u.id === id)), nome = (v) => (v.unita.some(noto) ? nomeVoce(v) : 'Qualcuno'), lista = el('ol', { 'aria-label': 'Ordine dei turni' }, l.map((v, i) => { const u = v.unita[0], n = v.unita.length > 1, vede = v.unita.some(noto), dentro = [faccia(vede ? volto(u) : null, vede ? u.nome : '?', 'mini'), el('span', {}, nome(v))]; return el('li', { class: `lato-${u.lato} ${u.tipo && u.lato === 'g' ? 'alleati' : ''} ${i === ora ? 'ora' : ''}`, 'aria-current': i === ora ? 'true' : null }, n && vede ? el('button', { type: 'button', 'aria-expanded': String(this.apertaVoce === v.k), title: 'Mostra una per una', onclick: () => { this.apertaVoce = this.apertaVoce === v.k ? null : v.k; this.ordine(this.b, this.b.fase === 'battaglia' ? this.u.id : null); } }, dentro) : dentro); }));
    const v = l.find((q) => q.k === this.apertaVoce && q.unita.length > 1), tocca = ora >= 0 ? l[ora] : null, x = this.per.get(id) || b.unita.find((u) => u.id === id), scorri = p.querySelector('ol')?.scrollLeft || 0; p.replaceChildren(el('strong', { class: 'round' }, 'Round ' + b.round, tocca && el('span', {}, 'Tocca a ' + (tocca.unita.length > 1 && x?.auto === false ? x.nome : nome(tocca)))), lista, v && el('ul', { class: 'singole' }, v.unita.filter(noto).map((u) => el('li', { class: u.id === id ? 'ora' : '' }, el('button', { type: 'button', onclick: () => this.mostra(u) }, el('span', {}, u.nome), el('small', {}, `${u.pf}/${u.pfMax}`), barraPf(u.pf, u.pfMax))))) || '');
    lista.scrollLeft = scorri; const q = lista.children[ora]; if (q) { const a = q.offsetLeft - lista.offsetLeft; if (a < lista.scrollLeft || a + q.offsetWidth > lista.scrollLeft + lista.clientWidth) lista.scrollLeft = a - 30; }
  }
  mostra(u) { this.griglia.segui(u.x, u.y, 0.3); if (this.mia && !this.occupata) this.metti({ x: u.x, y: u.y }); }
  fianco() {
    const b = this.b, n = b.unita.filter((u) => u.lato === 'n' && u.pf > 0 && !u.via && b.ora[chiave(u.x, u.y)]).length, a = b.unita.filter((u) => alleato(u) && presente(u)).length, l = [['squadra', 'Squadra'], ...(a ? [['alleati', `Alleati ${a}`]] : []), ['nemici', `Nemici ${n}`]]; if (!l.some(([k]) => k === this.scheda) || this.tut) { if (this.scheda !== 'squadra') this.#senzaFiltro(); this.scheda = 'squadra'; }
    this.parti.linguette.replaceChildren(...l.map(([k, t]) => el('button', { type: 'button', role: 'tab', class: k === this.scheda ? 'on' : '', 'aria-selected': String(k === this.scheda), onclick: () => { if (this.scheda !== k) this.#senzaFiltro(); this.scheda = k; this.fianco(); } }, t))); this.parti.filtri.hidden = this.scheda === 'squadra' || ((this.scheda === 'nemici' ? n : a) < 7 && !this.filtro && !this.soloPortata); this.parti.filtri.lastChild.hidden = this.scheda !== 'nemici' || !this.mia; this.elenco();
  }
  /** Cambiando scheda la ricerca riparte da capo: un filtro dimenticato nasconderebbe tutti. */
  #senzaFiltro() { this.filtro = this.cerca.value = ''; this.soloPortata = this.parti.filtri.querySelector('[type=checkbox]').checked = false; }
  elenco() { const e = this.parti.elenco, alto = e.scrollTop, fuoco = document.activeElement?.closest?.('.riga-unita') && e.contains(document.activeElement) ? document.activeElement.dataset.id : null; e.className = 'elenco ' + this.scheda; e.replaceChildren(...(this.scheda === 'squadra' ? this.#squadra() : this.scheda === 'alleati' ? this.#alleati() : this.#nemici())); e.scrollTop = alto; if (fuoco) [...e.querySelectorAll('.riga-unita')].find((q) => q.dataset.id === fuoco)?.focus({ preventScroll: true }); }
  #interruttore(auto, nome, fai) { return el('button', { type: 'button', class: 'interruttore', role: 'switch', 'aria-checked': String(!auto), 'aria-label': `Guida tu ${nome}`, title: auto ? `${nome}: fa da sé. Clicca per guidare.` : `${nome}: decidi tu. Clicca per ridare l’automatico.`, onclick: () => fai(auto ? 'manuale' : 'auto') }, auto ? 'Auto' : 'Manuale'); }
  #squadra() {
    const guida = this.ctx.guida() !== 'no', g = this.b.unita.filter(eroe), altri = this.b.unita.filter((u) => u.lato === 'g' && u.id !== this.ctx.protagonista && !u.morto && presente(u));
    return [...g.map((u) => { const slot = Object.entries(ponte.slotDi(u)).filter(([, n]) => n > 0).map(([l, n]) => `${n} di ${l}°`).join(', '), st = statoDi(u, this.b);
      return el('div', { class: `membro ${this.u === u ? 'ora' : ''} ${u.pf <= 0 ? 'giu' : ''}`, 'data-id': u.id }, el('button', { class: 'volto', type: 'button', title: `Centra su ${u.nome}`, 'aria-label': `${u.nome}, ${u.pf} punti ferita su ${u.pfMax}. Centra la mappa.`, onclick: () => this.sceglie(u) }, faccia(volto(u), u.nome)), el('div', { class: 'dati' }, el('strong', {}, u.nome), el('span', { class: 'num' }, `${Math.max(0, u.pf)}/${u.pfMax} pf · CA ${u.ca}`), barraPf(u.pf, u.pfMax), (st.length || slot) && el('small', {}, [st.join(', '), slot && 'Slot: ' + slot].filter(Boolean).join(' · '))), guida && u.id !== this.ctx.protagonista && !u.morto && this.#interruttore(u.auto, u.nome, (come) => this.guida(come, { id: u.id })));
    }), ...this.#civili(), ...(guida && altri.length > 1 ? [el('div', { class: 'tutti' }, el('button', { type: 'button', onclick: () => this.guida('manuale') }, 'Guido tutti'), el('button', { type: 'button', onclick: () => this.guida('auto') }, 'Tutti da soli'))] : [])];
  }
  /** Chi è ancora in piazza da portare via, coi feriti davanti. */
  #civili() {
    const l = this.b.unita.filter((c) => c.lato === 'c' && !c.via && this.b.visti[chiave(c.x, c.y)]).sort((a, c) => !!ferito(c) - !!ferito(a)); if (!l.length || this.b.fase !== 'battaglia') return [];
    return [el('p', { class: 'mut' }, 'Da mettere in salvo'), ...l.map((c) => el('button', { type: 'button', class: 'riga-unita civile', 'data-id': c.id, onclick: () => this.mostra(c) }, el('span', {}, c.nome[0].toUpperCase() + c.nome.slice(1)), el('small', {}, [ferito(c), this.u && metri(dist(this.u, c))].filter(Boolean).join(' · '))))];
  }
  #riga(u, extra) { return el('button', { type: 'button', class: 'riga-unita', 'data-id': u.id, onclick: () => (this.cursore && this.cursore.x === u.x && this.cursore.y === u.y && this.mia ? this.clic({ x: u.x, y: u.y }) : this.mostra(u)) }, el('span', {}, u.nome), el('small', {}, extra), barraPf(u.pf, u.pfMax)); }
  #alleati() {
    const branchi = new Map(), guida = this.ctx.guida() !== 'no'; for (const u of this.b.unita) if (alleato(u) && presente(u) && u.nome.toLowerCase().includes(this.filtro)) { if (!branchi.has(u.branca)) branchi.set(u.branca, []); branchi.get(u.branca).push(u); }
    return [...branchi].map(([branca, l]) => { const nome = `${CREATURE[l[0].tipo]?.nome || l[0].nome} ×${l.length}`, d = el('details', { open: this.aperte.has(branca), ontoggle: (e) => { this.aperte[e.target.open ? 'add' : 'delete'](branca); } }, el('summary', {}, faccia(volto(l[0]), nome, 'mini'), el('strong', {}, nome)), l.map((u) => el('div', { class: 'coppia' }, this.#riga(u, `${u.pf}/${u.pfMax}`), guida && this.#interruttore(u.auto, u.nome, (come) => this.guida(come, { id: u.id }))))); return el('div', { class: 'branco' }, d, guida && this.#interruttore(l.every((u) => u.auto), nome, (come) => this.guida(come, { branca }))); });
  }
  #nemici() {
    const u = this.u, q = this.mia && this.b.fase === 'battaglia', l = this.b.unita.filter((c) => c.lato === 'n' && c.pf > 0 && !c.via && this.b.ora[chiave(c.x, c.y)] && c.nome.toLowerCase().includes(this.filtro)).map((c) => ({ c, d: dist(u, c), ok: q && this.valido(c) })).filter((r) => !this.soloPortata || !q || r.ok).sort((a, c) => a.d - c.d);
    return l.length ? [el('p', { class: 'mut' }, q ? 'Dal più vicino. Un clic lo mostra, il secondo conferma.' : 'Dal più vicino.'), ...l.map(({ c, d, ok }) => { const r = this.#riga(c, `${this.#suDi(c) ? (this.#ripete() ? `${this.#suDi(c)} ${pezzi(MAGIE[this.modo.id])[this.#suDi(c) > 1 ? 1 : 0]} · ` : 'scelto · ') : ''}${c.pf}/${c.pfMax} · ${metri(d)}`); if (ok) r.classList.add('valido'); return r; })] : [el('p', { class: 'mut' }, 'Nessun nemico in vista.')];
  }
  async sceglie(u) { if (this.tut?.passo === 1 && u.id === this.tut.id) return this.avviaGuida(); this.griglia.segui(u.x, u.y, 0.45); if (this.b.fase === 'esplora' && !u.auto && !this.occupata && u.pf > 0 && !this.b.esito) { this.capo = u.id; this.modo = { t: 'muovi' }; await this.#pannelli(); } }
  cosePresso() { const u = this.u, b = this.b; return b.cose.filter((c) => !c.fatto && dist(u, c) <= 1 && b.visti[chiave(c.x, c.y)] && (b.fase === 'esplora' || c.effetto)); }
  /** I comandi di chi è di turno, nell’ordine della plancia: armi, azioni comuni, incantesimi per livello, capacità, oggetti. I motivi di quelli chiusi arrivano dall’anteprima. `passiva`: si legge soltanto. */
  azioni() {
    if (this.l) return this.l; const b = this.b, u = this.u, A = this.ant, l = []; if (!A || !u) return l; const esplora = b.fase === 'esplora', F = A.fatti, no = (k) => A.chiuse[k] ?? null;
    const metti = (gruppo, icona, nome, o) => l.push({ gruppo, icona, nome, costo: 'azione', chiave: o.modo ? ponte.chiaveModo(o.modo) : o.az ? o.az.t : icona, chiusa: o.modo ? no(ponte.chiaveModo(o.modo)) : null, ...o }), semplice = (gruppo, t, nome, testo, o = {}) => t in A.chiuse && metti(gruppo, t, nome, { testo, az: { t }, chiusa: no(t), ...o }), resta = (k) => `${k === 'stregoneria' || k === 'ki' ? 'Punti' : 'Usi'} rimasti: ${u.ris[k]} di ${F.ris[k]}.`;
    for (const id of u.attacco ? ['attacco'] : [...new Set(u.armi)].sort((x, y) => !!ARMI[x].gittata - !!ARMI[y].gittata)) {
      const w = u.attacco || ARMI[id], f = F.colpi['arma:' + id]; metti('armi', w.nome === 'Morso' ? 'morso' : id, w.nome, { modo: esplora ? null : { t: 'arma', id }, passiva: esplora, costo: esplora ? null : 'azione', lontano: !!w.gittata, raggio: w.gittata || [w.portata || 1], dove: w.gittata ? `Gittata ${metri(w.gittata[0])}, fino a ${metri(w.gittata[1])} con svantaggio` : 'Mischia', tiro: f.tiro, danni: f.danni, testo: esplora ? 'Pronta per quando servirà.' : u.attacchi > 1 ? `${u.attacchi} attacchi con la stessa azione.` : '' });
    }
    if (esplora) { for (const c of this.cosePresso()) metti('comuni', 'usa', `${c.apre ? 'Apri' : 'Esamina'}: ${c.nome}`, { breve: c.apre ? 'Apri' : 'Esamina', di: c.nome, az: { t: 'usa', cosa: c.id }, chiave: 'usa:' + c.id, costo: null, testo: 'È accanto a te.' }); if (b.uscita) semplice('comuni', 'esci', 'Esci', 'Torna di sopra. Bisogna essere vicino alle scale.', { costo: null }); }
    else {
      const bonus = (u.fuga || u.azioneScaltra) && u.az.bonus ? 'bonus' : 'azione';
      for (const c of [...b.unita.filter((c) => c.lato === 'c' && !c.via && dist(u, c) <= 1), ...this.cosePresso()]) metti('comuni', c.lato ? 'soccorri' : 'usa', `${c.lato ? 'Metti in salvo' : 'Usa'}: ${c.nome}`, { breve: c.lato ? 'Metti in salvo' : 'Usa', di: c.nome, serve: !!c.lato, az: { t: 'usa', ...(c.lato ? { a: c.id } : { cosa: c.id }) }, chiave: 'usa:' + c.id, chiusa: no('usa:' + c.id), ...((c.lato ? A.salva === 'bonus' : u.sottoclasse === 'furfante' && u.az.bonus > 0) && { costo: 'bonus' }), testo: c.lato ? [`È accanto a te${c.caduto ? ': sono rimasti soli' : c.ferita ? ': c’è un ferito' : ''}.`, A.salva === 'bonus' ? 'Costa l’azione bonus.' : A.salva && 'L’azione bonus è già usata: costa l’azione.'].filter(Boolean).join(' ') : promessa(c, ABILITA) });
      semplice('comuni', 'alzati', 'Alzati', `Ti rimetti in piedi: ti costa ${metri(A.alzarsi)} di movimento. Da terra attacchi con svantaggio.`, { costo: null, serve: true }); { const rami = ponte.effettiSu(b, u).find((e) => e.id === 'intralciare'), preso = !u.cond.trattenuto && !rami; semplice('comuni', 'libera', 'Liberati', preso ? `Ti divincoli: sei ${ponte.fermo(b, u)}.` : u.cond.trattenuto ? 'Strappa la rete.' : 'Strappa i rampicanti.', { tiro: preso ? 'Atletica o Acrobazia contro la sua Atletica' : `Forza contro ${u.cond.trattenuto ? 12 : rami.cd}` }); }
      const tiene = b.unita.filter((q) => q.cond?.afferrato === u.id); if (tiene.length) semplice('comuni', 'lascia', 'Lascia', `Lasci andare ${elenca(tiene.map((q) => q.nome))}. Mentre trascini qualcuno ogni passo costa il doppio.`, { icona: 'libera', costo: null, serve: true, resta: true });
      if ('sveglia' in A.chiuse) metti('comuni', 'sveglia', 'Sveglia', { modo: { t: 'sveglia' }, serve: true, raggio: [1], dove: 'Tocco', testo: 'Scuoti un compagno che dorme.' });
      if (Object.keys(A.bersagli.soccorri || {}).length) metti('comuni', 'soccorri', 'Soccorri', { modo: { t: 'soccorri' }, raggio: [1], dove: 'Tocco', tiro: 'Medicina contro 10', testo: 'Chi è a terra smette di rischiare la vita.' });
      { const spinta = u.ris?.adrenalina > 0 && u.az.bonus > 0 && !u.cond?.forma; semplice('comuni', 'scatto', 'Scatto', `Ti muovi ancora di ${metri(u.vel)}.${spinta ? ' Con la Scarica di adrenalina usi l’azione bonus e ricevi 2 punti ferita temporanei.' : ''}`, { costo: spinta || (u.azioneScaltra && u.az.bonus) ? 'bonus' : 'azione', ...(spinta && { conta: u.ris.adrenalina }) }); } semplice('comuni', 'schiva', 'Schiva', 'Chi ti attacca ha svantaggio fino al tuo prossimo turno.'); semplice('comuni', 'disimpegno', 'Disimpegno', 'Ti allontani senza subire attacchi di opportunità.', { costo: bonus }); semplice('comuni', 'ritirata', 'Ritirata', 'Tutto il gruppo lascia lo scontro e porta via chi è a terra. Si può dal secondo round. La storia va avanti lo stesso.'); semplice('comuni', 'nascondi', 'Nasconditi', 'Prova di Furtività: dal nascondiglio attacchi con vantaggio.', { costo: bonus });
      this.#forza(u, A, metti, no);
    }
    { const e = (b.effetti || []).find((q) => q.di === u.id && MAGIE[q.id].conc); if (e) semplice('comuni', 'smetti', 'Smetti di concentrarti', `Lasci finire ${MAGIE[e.id].nome}.`, { breve: 'Smetti', di: 'Smetti', costo: null }); }
    for (const id of [...(u.magie || []), ...ponte.soffioDi(u)].sort((x, y) => MAGIE[x].liv - MAGIE[y].liv)) {
      const m = MAGIE[id], f = this.#lanciata(id); if (!ponte.suMappa(id, esplora)) continue; const da = ponte.rivolta(m), piu = A.magie[id] || {};
      if (m.genere === 'reazione') { metti('magie', id, m.nome, { az: { t: 'reazione', id }, chiave: 'reazione:' + id, chiusa: no('reazione:' + id), liv: m.liv, slot: true, costo: null, acceso: !!piu.accesa, danni: f.danni, tiro: f.tiro, testo: `Ora è ${piu.accesa ? 'attivo' : 'spento'}. ${m.testo}` }); continue; }
      const suDiSe = da === 'se' || (!da && !m.forma && m.genere !== 'mano');
      const divina = ponte.DOTI.incanalare?.[id]; metti(m.soffio || divina || id === 'polla' || id === 'mano_luce' ? 'capacita' : 'magie', m.soffio ? 'soffio' : id === 'mano_luce' ? 'mani' : id, m.nome, { ...(m.soffio && { conta: u.ris.soffio }), ...(id === 'polla' && { conta: u.ris.forma }), ...(divina && { conta: u.ris.incanalare }), ...(id === 'mano_luce' && { conta: u.ris.mano_luce }), ...(suDiSe && !piu.slot ? { az: { t: 'magia', id, a: u.id }, chiave: 'magia:' + id, chiusa: no('magia:' + id) } : { modo: { t: 'magia', id } }), liv: m.liv, slot: m.liv > 0 && !piu.gratis, costo: esplora ? null : piu.bonus || m.tempo === 'bonus' ? 'bonus' : 'azione', raggio: m.gittata ? [m.gittata] : null, dove: suDiSe ? '' : m.forma === 'cubo' ? `Cubo di ${metri(m.lato)}` : m.forma === 'cono' ? `Cono di ${metri(m.lungo)}` : m.forma === 'linea' ? `Linea di ${metri(m.lungo)}` : (m.gittata === 1 ? 'Tocco' : `Gittata ${metri(m.gittata)}`) + (m.raggio ? `, raggio ${metri(m.raggio)}` : m.lato ? `, ${metri(m.lato)} per lato` : ''), tiro: f.tiro, danni: f.danni, conc: m.conc, testo: (m.genere === 'dardi' ? `${NUMERI[this.#quanti(m, f)]} dardi: scegli tu dove va ognuno, anche tutti sullo stesso nemico. Partono insieme e colpiscono sempre.` : m.testo + (m.limite ? ' ' + m.limite : '')) + (piu.gratis ? ' Per te è senza slot, ma solo su di te.' : m.liv && f.slot > m.liv ? ` Usa uno slot di livello ${ROMANI[f.slot]}.` : '') + (piu.slot ? ' Con uno slot più alto fa di più: lo scegli dopo averlo premuto.' : '') });
    }
    if (u.ris?.mani !== undefined) metti('capacita', 'mani', 'Imposizione delle mani', { modo: { t: 'mani' }, costo: esplora ? null : 'azione', raggio: [1], dove: 'Tocco', conta: u.ris.mani, testo: `Ridai punti ferita a chi hai accanto, o a te. Punti rimasti: ${u.ris.mani} di ${F.ris.mani}.` });
    if (!esplora) {
      if (u.ris?.ira !== undefined) semplice('capacita', 'ira', 'Ira', `Per un minuto fai 2 danni in più in mischia, dimezzi i danni delle armi e hai vantaggio a prove e tiri salvezza su Forza. Finisce prima se in un turno non attacchi e nessuno ti ferisce. ${resta('ira')}`, { costo: 'bonus', conta: u.ris.ira });
      semplice('capacita', 'irruento', 'Attacco irruento', 'In questo turno colpisci in mischia con vantaggio. Fino al tuo prossimo turno chi ti attacca ha vantaggio.', { costo: null, resta: true });
      if ('frenesia' in A.chiuse) metti('capacita', 'frenesia', 'Colpo frenetico', { modo: { t: 'frenesia' }, costo: 'bonus', raggio: [1], dove: 'Nemico accanto', testo: 'Un colpo in più, finché dura la frenesia.' });
      for (const [id, nome, testo, conta] of [['conto_aperto', 'Conto aperto', 'Quando un nemico entro 18 metri ti colpisce, la tua reazione lo mette in debito fino alla fine del tuo prossimo turno. Il primo attacco contro di lui ha vantaggio; se va a segno ricevi punti ferita temporanei. ', 'conto'], ['deflagrazione_respingente', 'Raggio respingente', 'Ogni raggio della deflagrazione occulta che va a segno allontana il bersaglio di 3 metri.'],
        ['frenesia', 'Ira con frenesia', 'La prossima ira sarà una frenesia: dal turno dopo hai un colpo in più con l’azione bonus. Quando finisce hai svantaggio a tutte le prove fino a un riposo lungo.'], ['risacca', 'Risacca', 'In ira, una volta per turno, chi colpisci in mischia arretra di 3 metri se non supera un tiro salvezza su Forza.'],
        ['voce_bronzo', 'Voce di bronzo', 'Quando un attacco ti colpisce, la tua reazione toglie al danno 1d6 più il Carisma. ', 'bronzo'], ['rimbombo', 'Rimbombo', 'Vale per i prossimi dardi o raggi lanciati con uno slot, poi si spegne. Chi colpisci arretra di 1,5 metri per ogni colpo, se non supera un tiro salvezza su Forza. Costa l’azione bonus, ma solo se colpisci. ', 'rimbombo'],
        ['ispirazione', 'Ispirazione ricevuta', 'Il dado di un bardo: si aggiunge da solo a un attacco, a una prova o a un tiro salvezza, solo quando può farlo riuscire. Spegnila per tenerla da parte.'], ['ispirazione_eroica', 'Ispirazione eroica', 'Il primo d20 che fallisci, in un attacco, una prova o un tiro salvezza, si ritira da solo se può ancora riuscire. Spegnila per tenerla da parte. ', 'eroica'], ['parole_taglienti', 'Parole taglienti', 'Quando un nemico sta per colpire, la tua reazione toglie al suo tiro un dado di ispirazione, se è probabile che basti. ', 'ispirazione'], ['colpo_stordente', 'Colpo stordente', 'Ogni colpo in mischia a segno spende un ki: chi non supera un tiro salvezza su Costituzione resta stordito fino alla fine del tuo prossimo turno. ', 'ki'],
        ...(ponte.DOTI.metamagia || []).map((m) => [m.id, m.nome, m.testo + ' Vale per il prossimo incantesimo adatto, poi si spegne. ', 'stregoneria'])]) if (A.magie[id]) metti('capacita', id === 'ispirazione_eroica' ? 'eroismo' : id, nome, { az: { t: 'reazione', id }, chiave: 'reazione:' + id, chiusa: no('reazione:' + id), costo: null, acceso: !!A.magie[id].accesa, ...(conta && { conta: u.ris[conta] }), testo: `Ora è ${A.magie[id].accesa ? 'attivo' : 'spento'}. ${testo}${conta ? resta(conta) : ''}` });
      for (const [quale, icona, nome, testo] of [['crea', 'fonte', 'Crea slot', (s) => `Spendi ${[2, 3, 5][s - 1]} punti stregoneria e hai uno slot di livello ${ROMANI[s]} in più.`], ['sciogli', 'fonte', 'Sciogli slot', (s) => `Uno slot di livello ${ROMANI[s]} diventa ${s === 1 ? 'un punto' : s + ' punti'} stregoneria.`]]) for (const s of [1, 2, 3]) { const k = `fonte:${quale}${s}`; if (k in A.chiuse) metti('capacita', icona, `${nome} ${ROMANI[s]}`, { az: { t: 'fonte', [quale === 'crea' ? 'n' : 'slot']: s }, chiave: k, chiusa: no(k), costo: 'bonus', resta: true, ...(quale === 'crea' && { conta: u.ris.stregoneria }), testo: `${testo(s)} ${resta('stregoneria')}` }); }
      for (const [sotto, icona, nome, testo] of [['colossi', 'sterminatore', 'Sterminatore di colossi', 'Una volta per turno il tuo colpo fa 1d8 danni in più a chi è già ferito.'], ['orda', 'devastatore', 'Devastatore dell’orda', 'Una volta per turno, quando attacchi, colpisci anche un secondo nemico accanto al primo.'], ['secche', 'passo_falso', 'Passo falso', 'Una volta per turno chi colpisci subisce 1d4 danni in più e si muove di 3 metri in meno; 1d8 se era già rallentato o su terreno difficile.']]) if (u.sottoclasse === sotto) metti('capacita', icona, nome, { passiva: true, costo: null, testo });
      if (u.patrono === 'immondo') metti('capacita', 'benedizione_oscuro', 'Benedizione dell’oscuro', { passiva: true, costo: null, danni: `${Math.max(1, Math.floor((u.car.car - 10) / 2) + u.liv)} punti ferita temporanei`, testo: 'Scatta da sola quando porti un nemico a zero punti ferita.' });
      this.#arte(u, A, metti, no, resta);
      if ('punisci' in A.chiuse) metti('capacita', 'punisci', 'Punizione divina', { az: { t: 'punisci' }, chiusa: no('punisci'), costo: null, slot: true, acceso: !!u.punisci, conta: (u.slot[1] || 0) + (u.slot[2] || 0), danni: '2d8 radioso, o 3d8 con uno slot di livello II', testo: `Ora è ${u.punisci ? 'accesa' : 'spenta'}. Da accesa, ogni colpo in mischia a segno spende uno slot. Slot rimasti: ${u.slot[1] || 0} di livello I, ${u.slot[2] || 0} di livello II.` });
      if (u.ris?.vento !== undefined) semplice('capacita', 'vento', 'Riprendi fiato', `Ridai punti ferita a te. ${resta('vento')}`, { costo: 'bonus', conta: u.ris.vento, danni: `ridà 1d10+${u.liv} punti ferita` }); if (u.ris?.impeto !== undefined) semplice('capacita', 'impeto', 'Azione impetuosa', `Un’azione in più in questo turno. ${resta('impeto')}`, { costo: null, conta: u.ris.impeto });
      if (u.ris?.furia !== undefined) metti('capacita', 'furia', 'Furia dei piccoli', { passiva: true, costo: null, conta: u.ris.furia, danni: `+${u.liv}`, testo: `Scatta da sola al primo colpo a segno contro chi è più grande. ${resta('furia')}` });
    }
    if (!u.tipo) metti('oggetti', 'pozione', 'Pozione', { modo: { t: 'pozione' }, costo: esplora ? null : 'azione', raggio: [1], dove: 'Tocco', conta: b.pozioni, danni: 'ridà 2d4+2 punti ferita', testo: `A te o a chi hai accanto. Ne avete ${b.pozioni}.` });
    if ('bacca' in A.chiuse) semplice('oggetti', 'bacca', 'Bacca benefica', `Ne mangi una. Ne avete ${b.bacche}.`, { costo: esplora ? null : 'azione', conta: b.bacche, danni: 'ridà 1 punto ferita' });
    let n = 0; for (const a of [...l.filter((q) => !q.nuova), ...l.filter((q) => q.nuova)]) if (!a.passiva) { n++; a.tasto = n < 10 ? String(n) : n === 10 ? '0' : null; } for (const a of l) if (a.breve && l.filter((q) => q.breve === a.breve).length > 1) a.breve = a.di; return (this.l = l); // due cose uguali da fare: si distinguono dal nome
  }
  /** Fra quali slot si può scegliere per l’incantesimo in mano; vuoto se non cambierebbe niente. */
  #slot() { return (this.modo.t === 'magia' && this.ant?.magie[this.modo.id]?.slot) || []; }
  /** Lo slot scelto, da aggiungere alla mossa. */
  #conSlot() { return this.#slot().some((s) => s.liv === this.slot) ? { slot: this.slot } : {}; }
  /** Tiro e danni di un incantesimo con lo slot che verrebbe speso. */
  #lanciata(id) { const F = this.ant?.fatti, { slot } = this.modo.id === id ? this.#conSlot() : {}; return slot ? F.lanciata(id, slot) : F?.colpi['magia:' + id]; }
  scegliSlot(liv) { if (this.occupata) return; this.slot = liv; this.l = null; this.dardi = []; this.#dardiCambiati(); }
  /** Quanti dardi o bersagli si scelgono con lo slot che verrebbe speso; zero se basta un clic. */
  #quanti(m = this.modo.t === 'magia' && MAGIE[this.modo.id], f = this.#lanciata(this.modo.id)) { if (m?.genere === 'dardi') return m.numero + Math.max(0, (f?.slot || m.liv) - m.liv); const n = m && this.modo.id ? (this.#slot().find((s) => s.liv === f?.slot) || this.ant?.magie[this.modo.id])?.quanti || 0 : 0; return n > 1 ? n : 0; }
  /** Lo stesso bersaglio può prendere più dardi, o più raggi. */
  #ripete() { const m = MAGIE[this.modo.id]; return m?.genere === 'dardi' || !!m?.raggi; }
  #suDi(u) { return this.dardi.filter((i) => i === u.id).length; }
  /** Un dardo su v, o tutti quelli che restano; con l’ultimo l’incantesimo parte da solo. */
  async #assegna(v, tutti) {
    if (this.occupata) return; const adatti = Object.values(this.ant.bersagli[ponte.chiaveModo(this.modo)] || {}).filter((s) => !s.imp).length, ripete = this.#ripete(), n = ripete ? this.#quanti() : Math.min(this.#quanti(), adatti), mancano = n - this.dardi.length; if (!mancano) return;
    if (!ripete && this.dardi.includes(v.id)) { this.dardi = this.dardi.filter((i) => i !== v.id); return this.#dardiCambiati(); } this.dardi.push(...Array(ripete && (tutti || adatti === 1) ? mancano : 1).fill(v.id)); this.#dardiCambiati();
    if (this.dardi.length === n && !(await this.chiedi({ t: 'magia', id: this.modo.id, bersagli: [...this.dardi], ...this.#conSlot() })) && !this.chiusa && this.dardi.length === n) { this.dardi.pop(); this.#dardiCambiati(); }
  }
  /** Conferma coi bersagli già scelti, anche se potrebbero essere di più. */
  #basta() { if (this.occupata || !this.dardi.length) return; if (this.#ripete()) return this.#assegna(this.trova(this.dardi.at(-1)), true); return this.chiedi({ t: 'magia', id: this.modo.id, bersagli: [...this.dardi], ...this.#conSlot() }); }
  #dardiCambiati() { this.comandi(); if (this.scheda === 'nemici') this.elenco(); if (this.sotto) this.passa(this.sotto); }
  #scelta(a) { return !!a.modo && uguale(a.modo, this.modo); }
  /** Nessun comando si può più usare in questo turno: resta al massimo qualche passo. */
  #finito() { return this.b.fase === 'battaglia' && this.azioni().every((a) => a.passiva || a.chiusa || a.resta || interruttore(a)); }
  /** I poteri di bardo, monaco e druido. */
  #arte(u, A, metti, no, resta) {
    const c = (t, nome, testo, o = {}) => { const k = o.id ? `${t}:${o.id}` : t; if (k in A.chiuse) metti('capacita', o.icona || t, nome, { chiave: k, chiusa: no(k), costo: 'bonus', testo, ...(o.mira ? { modo: { t, ...(o.id && { id: o.id }) } } : { az: { t, ...(o.id && { id: o.id }) } }), ...o.piu }); }, accanto = { raggio: [1], dove: 'Nemico accanto' }, ki = u.ris?.ki !== undefined && { conta: u.ris.ki };
    if (u.ris?.ispirazione !== undefined) c('ispira', 'Ispirazione bardica', `Dai un d${u.liv >= 5 ? 8 : 6} a un compagno: lo aggiunge a un attacco, a una prova o a un tiro salvezza, solo quando può farlo riuscire. ${resta('ispirazione')}`, { mira: true, piu: { conta: u.ris.ispirazione, raggio: [12], dove: 'Compagno entro 18 metri' } });
    c('voce_altrove', 'Voce altrove', 'Distrai un nemico e quello più vicino a lui. Se non superano un tiro salvezza su Saggezza, fino al tuo prossimo turno non hanno reazioni e il loro primo attacco ha svantaggio.', { mira: true, piu: { conta: u.ris?.ispirazione, raggio: [12], dove: 'Gittata 18 metri' } });
    c('arti', 'Altro pugno', 'Dopo un attacco in mischia dai un altro pugno.', { mira: true, piu: accanto });
    c('raffica', 'Raffica di colpi', 'Dopo aver attaccato dai due pugni. Spende un ki.', { mira: true, piu: { ...accanto, ...ki } });
    for (const [id, nome, testo] of [['atterra', 'Raffica che atterra', 'chi colpisci cade a terra se non supera un tiro salvezza su Destrezza'], ['spinge', 'Raffica che spinge', 'chi colpisci arretra di 4,5 metri se non supera un tiro salvezza su Forza'], ['distoglie', 'Raffica che distoglie', 'chi colpisci resta senza reazioni fino alla fine del tuo prossimo turno']]) c('raffica', nome, `Dopo aver attaccato dai due pugni: ${testo}. Spende un ki.`, { id, icona: 'raffica_' + id, mira: true, piu: { ...accanto, ...ki } });
    c('paziente', 'Difesa paziente', 'Chi ti attacca ha svantaggio fino al tuo prossimo turno. Spende un ki.', { piu: { ...ki } });
    c('passo_vento', 'Passo del vento: scatto', `Ti muovi ancora di ${metri(u.vel)} e in questo turno salti il doppio. Spende un ki.`, { id: 'scatto', piu: { ...ki, breve: 'Vento: scatto' } });
    c('passo_vento', 'Passo del vento: disimpegno', 'Ti allontani senza subire attacchi di opportunità e in questo turno salti il doppio. Spende un ki.', { id: 'disimpegno', piu: { ...ki, breve: 'Vento: disimpegno' } });
    if (u.ris?.forma !== undefined) for (const [id, f] of Object.entries(ponte.DOTI.forme || {})) c('forma', f.nome, `Diventi ${{ lupo: 'un lupo', gatto: 'un gatto', ratto: 'un topo gigante', coccodrillo: 'un coccodrillo' }[id]}: ${f.pf} punti ferita a parte, CA ${f.ca}, ti muovi di ${metri(f.vel)}. ${f.testo} ${resta('forma')}`, { id, icona: 'forma_' + id, piu: { costo: 'azione', conta: u.ris.forma } });
    c('torna', 'Torna in te', 'Riprendi la tua forma con i tuoi punti ferita.', { piu: { serve: false } });
    if (u.sottoclasse === 'fiato') metti('capacita', 'fiato_condiviso', 'Fiato condiviso', { passiva: true, costo: null, testo: 'Una volta per turno, quando spendi ki, il compagno messo peggio entro 9 metri riceve punti ferita temporanei fino al tuo prossimo turno.' });
  }
  /** Spingere, saltare e le altre mosse che sanno fare tutti. `nuova`: prende un tasto solo se ne avanza uno. */
  #forza(u, A, metti, no) {
    const un = u.attacchi > 1 ? 'Vale uno dei tuoi attacchi.' : 'Al posto dell’attacco.', F = A.fatti.colpi, S = A.salto, accanto = { nuova: true, raggio: [1], dove: 'Nemico accanto' }, gara = 'Atletica contro la sua Atletica o Acrobazia', con = (t, nome, testo, o = {}) => t in A.chiuse && metti('comuni', t, nome, { modo: { t }, ...accanto, tiro: gara, testo, ...o });
    con('spingi', 'Spingi', `Lo mandi indietro di 1,5 m: la freccia mostra dove. ${un}`); con('atterra', 'Butta a terra', `Cade: da vicino lo si colpisce con vantaggio, e per rialzarsi spende metà del movimento. ${un}`); con('afferra', 'Afferra', `Non può più muoversi e tu puoi trascinarlo. Ti serve una mano libera. ${un}`);
    if ('salta' in A.chiuse) metti('comuni', 'salta', 'Salta', { modo: { t: 'salta' }, nuova: true, resta: true, costo: null, dove: S.adesso === S.rincorsa ? `Fino a ${metri(S.adesso)}` : `${S.adesso ? `Fino a ${metri(S.adesso)}` : 'Da fermo non basta'}; con la rincorsa ${metri(S.rincorsa)}`, testo: 'Usa il movimento. La rincorsa sono due caselle a piedi subito prima. Superi acqua, ingombri, banchi e tavoli.' });
    con('aiuto', 'Aiuta', 'Distrai un nemico accanto a te: il prossimo attacco di un compagno contro di lui ha vantaggio.', { tiro: '' });
    for (const id of u.attacco ? ['attacco'] : new Set(u.armi)) { const w = u.attacco || ARMI[id], k = 'preparati:' + id; if (k in A.chiuse) metti('comuni', 'preparati', `Preparati: ${w.nome.toLowerCase()}`, { breve: w.gittata ? 'Preparati a tirare' : 'Preparati', di: 'Pronti: ' + w.nome.toLowerCase(), az: { t: 'preparati', arma: id }, chiave: k, chiusa: no(k), nuova: true, tiro: F['arma:' + id].tiro, danni: F['arma:' + id].danni, testo: `Prima del tuo prossimo turno colpisci il primo nemico che ${w.gittata ? `entra in vista entro ${metri(w.gittata[0])}` : 'ti arriva accanto'}. Usa la reazione.` }); }
    con('seconda_mano', 'Seconda arma', 'Dopo un attacco con un’arma leggera, un altro colpo con quella nell’altra mano.', { tiro: '', costo: 'bonus', dove: 'Mischia' });
    for (const id of ponte.altriColpi(u)) { const w = ARMI[id], f = F['arma:' + id], g = w.gittata; metti(g ? 'armi' : 'comuni', g ? 'lancia' : 'pugno', g ? `Lancia: ${ARMI[w.base].nome.toLowerCase()}` : w.nome, { modo: { t: 'arma', id }, nuova: true, lontano: !!g, raggio: g || [1], dove: g ? `Gittata ${metri(g[0])}, fino a ${metri(g[1])} con svantaggio` : 'Mischia', tiro: f.tiro, danni: f.danni, testo: g ? 'Lo lanci invece di colpire da vicino.' : `Un pugno, un calcio o una testata. ${un}` }); }
  }
  /** Un comando della plancia: icona, nome sotto, tasto, segno di ciò che consuma, usi rimasti. */
  #tasto(a, nota) {
    const scelto = this.#scelta(a), costo = { azione: 'azione', bonus: 'azione bonus' }[a.costo], detto = [a.nome, costo, a.slot && 'uno slot', a.conta !== undefined && `${a.conta} rimasti`, a.acceso !== undefined && (a.acceso ? 'attivo' : 'spento'), a.chiusa && `non disponibile: ${a.chiusa}`].filter(Boolean).join(', ');
    return el('button', { type: 'button', class: ['azione', scelto && 'scelta', a.acceso && 'accesa', a.chiusa && 'chiusa', a.passiva && 'passiva', nota && 'serve'].filter(Boolean).join(' '), 'data-chiave': a.chiave, 'data-costo': a.costo, 'aria-disabled': a.chiusa || a.passiva ? 'true' : null, 'aria-pressed': a.modo ? String(scelto) : a.acceso !== undefined ? String(a.acceso) : null, onclick: () => this.premi(a), onpointerenter: () => this.spiega(a), onpointerleave: () => this.spiega(null), onfocus: (e) => { if (e.target.matches(':focus-visible')) this.spiega(a); }, onblur: () => this.spiega(null) },
      el('span', { class: 'cornice', 'aria-hidden': 'true' }, icona(a.icona, a.nome, a.gruppo), a.tasto && el('kbd', {}, a.tasto), (a.costo || a.slot) && el('span', { class: 'segni' }, a.slot && el('i', { class: 'segno-slot' }), a.costo && el('i', { class: 'segno-' + a.costo })), a.conta !== undefined && el('b', { class: 'conta-usi' }, String(a.conta))), el('span', { class: 'nome', 'aria-hidden': 'true' }, a.breve || a.nome), a.gruppo === 'armi' && this.essenziale && el('small', { class: 'come', 'aria-hidden': 'true' }, a.lontano ? 'a distanza' : 'da vicino'), nota && el('small', { class: 'adesso', 'aria-hidden': 'true' }, nota), el('span', { class: 'nascosto' }, detto));
  }
  /** Prima i comandi che si possono usare, poi quelli spenti; i tasti restano sempre gli stessi. */
  #ordinati(l) { return [...l.filter((a) => !a.chiusa), ...l.filter((a) => a.chiusa)]; }
  /** Il nemico vivo che sta sulla linea dritta fra u e c, se la strada lo evita. */
  #inMezzo(u, c, via) {
    const n = dist(u, c), nella = new Set(via.map(([x, y]) => chiave(x, y)));
    for (let i = 1; i < n; i++) { const x = Math.round(u.x + ((c.x - u.x) * i) / n), y = Math.round(u.y + ((c.y - u.y) * i) / n), v = !nella.has(chiave(x, y)) && this.b.unita.find((q) => q.lato === 'n' && q.pf > 0 && !q.via && q.x === x && q.y === y && this.b.ora[chiave(x, y)]); if (v) return v; }
    return null;
  }
  /** Nel primo scontro si parte con pochi comandi; poi vale la scelta del giocatore. È solo una vista: regole e tasti non cambiano. */
  get essenziale() { const v = this.ctx.preferenze.vista; return this.b.fase === 'battaglia' && !this.tutte && !this.tut && (v ? v === 'essenziale' : this.ctx.mappa.id === PRIMA_MAPPA); }
  #vista(v) { this.tutte = false; this.ctx.preferenze.vista = v; this.ctx.ricorda(); this.comandi(); }
  /** Dopo un cambio nelle opzioni. */
  rinfresca() { if (!this.occupata && !this.chiusa) this.comandi(); }
  /** La vista essenziale: come ci si muove, le armi, le mosse tipiche e ciò che serve proprio adesso. */
  #pochi(u, l) {
    const armi = l.filter((a) => a.gruppo === 'armi'), vicina = armi.find((a) => !a.lontano), lontana = armi.find((a) => a.lontano), tipiche = TIPICHE.map((k) => l.find((a) => a.chiave === k)).filter((a) => a && (!['nascondi', 'disimpegno'].includes(a.chiave) || u.fuga || u.azioneScaltra || u.furtivo)).slice(0, 2);
    const serve = l.filter((a) => !a.chiusa && (a.serve || a.chiave === 'libera' || a.chiave === 'soccorri' || (a.chiave === 'bacca' && u.pf < u.pfMax) || (a.chiave === 'pozione' && u.pf < u.pfMax))), base = [vicina, lontana, ...tipiche].filter((a) => a && !serve.includes(a)), fermo = ponte.fermo(this.b, u), mov = u.az.mov > 0 && !fermo, scelta = this.azioni().find((a) => this.#scelta(a)); if (scelta && !serve.includes(scelta) && !base.includes(scelta)) base.push(scelta); // scelta coi numeri: si deve vedere
    return [el('h3', {}, 'Le tue azioni'), el('div', { class: 'pochi' + (serve.length + base.length > 4 ? ' fitti' : '') }, el('div', { class: 'come-muoversi' + (mov ? '' : ' finito') }, el('span', { class: 'cornice', 'aria-hidden': 'true' }, icona('movimento', 'Muoviti', 'comuni')), el('b', {}, 'Muoviti'), el('small', {}, mov ? (telefono() ? 'tocca la mappa' : 'clicca una casella azzurra') : fermo ? 'sei ' + fermo : 'movimento finito')), serve.map((a) => this.#tasto(a, 'Utile adesso')), this.#ordinati(base).map((a) => this.#tasto(a)), el('button', { type: 'button', class: 'altre', 'data-chiave': 'altre', onclick: () => { this.tutte = true; this.comandi(); } }, el('i', { 'aria-hidden': 'true' }, '…'), el('span', {}, 'Altre azioni')))];
  }
  #equip(u, l) {
    const armi = l.filter((a) => a.gruppo === 'armi'); return [el('h3', {}, 'Equipaggiamento'), el('div', { class: 'armi' }, this.#ordinati(armi).map((a) => this.#tasto(a))), el('div', { class: 'difesa' }, el('b', { title: 'Classe Armatura' }, el('span', { class: 'nascosto' }, 'Classe Armatura '), el('span', { 'aria-hidden': 'true' }, 'CA '), String(u.ca)), el('ul', {}, this.ant.fatti.difesa.map((t) => el('li', {}, t))))];
  }
  /** Ritratto, punti ferita, condizioni e, attaccate, le risorse del turno. */
  #chi(u, noto, risorse) {
    const st = noto ? statoDi(u, this.b) : [], pieno = u.az && Math.max(u.az.mov, Math.max(0, u.vel - (u.cond?.lento ? 2 : 0)) * (u.az.scatto ? 2 : 1)), risorsa = (k, nome, n) => el('button', { type: 'button', class: 'risorsa ' + (n ? 'si' : 'usata'), 'data-chiave': 'risorsa:' + k, 'aria-pressed': String(this.risalto === k), title: 'Mostra che cosa la consuma', onclick: () => { this.risalto = this.risalto === k ? null : k; this.comandi(); if (this.lez?.passo === 2 && this.risalto) this.avantiLezione(); }, onpointerenter: () => this.#risalta(k), onpointerleave: () => this.#risalta(null), onfocus: (e) => { if (e.target.matches(':focus-visible')) this.#risalta(k); }, onblur: () => this.#risalta(null) }, el('i', { class: 'segno-' + k, 'aria-hidden': 'true' }), el('b', {}, nome), el('span', {}, el('span', { class: 'nascosto' }, ', '), n ? 'disponibile' : 'usata'));
    return [el('div', { class: 'ritratto-turno' }, faccia(noto ? volto(u) : null, noto ? u.nome : '?'), el('div', {}, el('strong', {}, noto ? u.nome : 'Qualcuno nel buio'), noto && el('span', { class: 'punti' }, `${Math.max(0, u.pf)}/${u.pfMax}`, el('span', { class: 'nascosto' }, ' punti ferita')), noto && barraPf(u.pf, u.pfMax))), el('p', { class: 'condizioni' }, st.join(', ') || (this.b.fase === 'esplora' ? 'Guida il gruppo' : risorse ? '' : u.lato === 'n' ? 'Turno nemico' : u.pf <= 0 ? 'A terra' : 'Fa da sé')),
      noto && (!u.magie?.length || telefono()) && this.ant && Object.values(this.ant.fatti.slot).some(Boolean) && el('div', { class: 'slot-turno' }, Object.entries(this.ant.fatti.slot).filter(([, n]) => n).map(([k, max]) => el('span', { title: `Slot di livello ${ROMANI[k]}: ${ponte.slotDi(u)[k] || 0} su ${max}` }, el('b', {}, ROMANI[k]), el('span', { class: 'slot', 'aria-hidden': 'true' }, Array.from({ length: max }, (_, i) => el('i', { class: i < (ponte.slotDi(u)[k] || 0) ? 'pieno' : '' }))), el('span', { class: 'nascosto' }, `, ${ponte.slotDi(u)[k] || 0} slot su ${max}`)))),
      risorse && el('div', { class: 'risorse' }, risorsa('azione', u.az.attacchi > 0 ? `Attacco ×${u.az.attacchi}` : u.az.azione > 1 ? `Azione ×${u.az.azione}` : 'Azione', u.az.azione || u.az.attacchi), risorsa('bonus', telefono() ? 'Bonus' : 'Azione bonus', u.az.bonus), !this.essenziale && el('div', { class: 'risorsa reazione ' + (u.reaz > 0 ? 'si' : 'usata'), title: 'Serve fuori dal tuo turno: colpisci chi si allontana da te' }, el('span', { class: 'cornice', 'aria-hidden': 'true' }, icona('reazione', 'Reazione', 'comuni')), el('b', {}, 'Reazione'), el('span', {}, el('span', { class: 'nascosto' }, ', '), u.reaz > 0 ? 'disponibile' : 'usata')), el('div', { class: 'movimento' }, el('span', {}, 'Movimento ', el('b', {}, `${metri(u.az.mov).slice(0, -2)} di ${metri(pieno)}`)), el('span', { class: 'barra-mov', 'aria-hidden': 'true' }, el('i', { style: `width:${pieno ? (u.az.mov / pieno) * 100 : 0}%` }))))];
  }
  #risalta(k) { const v = k || this.risalto; if (v) this.parti.azioni.parentElement.dataset.risalto = v; else delete this.parti.azioni.parentElement.dataset.risalto; }
  /** Le sezioni a destra, sempre nello stesso ordine; una vuota non compare. */
  #sezioni(u, l) {
    const per = (g) => l.filter((a) => a.gruppo === g), slot = this.ant.fatti.slot, miei = ponte.slotDi(u), livelli = [...new Set([...per('magie').map((a) => a.liv), ...(per('magie').length ? Object.keys(slot).filter((k) => slot[k]).map(Number) : [])])].sort((x, y) => x - y), nomi = [['comuni', 'Azioni', 'Azioni comuni'], ['magie', 'Incantesimi', 'Incantesimi'], ['capacita', 'Capacità', 'Capacità'], ['oggetti', 'Oggetti', 'Oggetti']].filter(([k]) => per(k).length); let vista = this.gruppi.get(u.id) || 'tutto'; if (!nomi.some(([k]) => k === vista)) vista = 'tutto';
    const riga = (n) => { const magie = per('magie').filter((a) => a.liv === n), ora = miei[n] || 0, max = slot[n] || 0, finiti = n > 0 && !Object.entries(miei).some(([k, q]) => +k >= n && q > 0); return el('div', { class: 'livello' + (finiti ? ' finiti' : ''), role: 'group', 'aria-label': n ? `Incantesimi di livello ${n}, ${ora} slot su ${max}` : 'Trucchetti' }, el('div', { class: 'grado' }, el('b', {}, n ? ROMANI[n] : 'Trucchetti'), n > 0 && el('span', { class: 'slot', title: `${ora} slot su ${max}`, 'aria-hidden': 'true' }, Array.from({ length: max }, (_, i) => el('i', { class: i < ora ? 'pieno' : '' })))), el('div', { class: 'fila-icone' }, this.#ordinati(magie).map((a) => this.#tasto(a)), finiti ? el('small', {}, `Slot finiti: tornano con un riposo${u.patto ? '' : ' lungo'}.`) : !magie.length && el('small', {}, 'Potenziano gli incantesimi più bassi, quando i loro slot finiscono.'))); };
    const sceglie = (k) => { this.gruppi.set(u.id, k); this.comandi(); }, sua = (k) => (vista !== 'tutto' || !per('magie').length ? per(k) : k === 'mosse' ? per('comuni').filter((a) => a.nuova) : per(k).filter((a) => k !== 'comuni' || !a.nuova)); // con «Tutto» le mosse nuove non spingono gli incantesimi fuori dallo schermo
    return [el('div', { class: 'linguette', role: 'group', 'aria-label': 'Mostra' }, [['tutto', 'Tutto'], ...nomi].map(([k, t]) => el('button', { type: 'button', class: k === vista ? 'on' : '', 'aria-pressed': String(k === vista), 'data-chiave': 'vista:' + k, onclick: () => sceglie(k) }, t))),
      el('div', { class: 'sezioni solo-' + vista }, nomi.flatMap((q) => (q[0] === 'magie' && vista === 'tutto' && l.some((a) => a.nuova && a.gruppo === 'comuni') ? [q, ['mosse', '', 'Altre mosse']] : [q])).filter(([k]) => vista === 'tutto' || k === vista).map(([k, , t]) => el('div', { class: 'sezione s-' + k, role: 'group', 'aria-label': t }, el('h3', {}, t), k === 'magie' ? el('div', { class: 'livelli', tabindex: '-1' }, livelli.map(riga)) : el('div', { class: 'griglia-icone' }, this.#ordinati(sua(k)).map((a) => this.#tasto(a))))))];
  }
  comandi() { this.radice.classList.toggle('finito', !!this.b.esito);
    const { equip, chi, azioni, scheda, intorno, passo } = this.parti, stretto = telefono(), scorso = azioni.querySelector('.pochi,.striscia-azioni')?.scrollLeft || 0, b = this.b, u = this.u, attivo = this.mia && !this.tut?.ferma && !!this.ant, fuoco = document.activeElement?.closest?.('.comandi') ? document.activeElement.dataset.chiave : null, alto = azioni.querySelector('.livelli')?.scrollTop || 0, S = this.griglia.sopra; S.raggi = S.bersagli = S.portata = S.spinte = null; S.pulsa = false; this.spiegata = null; this.radice.classList.toggle('sole-icone', !!this.ctx.preferenze.soleIcone);
    for (const e of [equip, chi, azioni, scheda, intorno, passo]) e.replaceChildren(); azioni.parentElement.classList.remove('essenziale'); if (!u || b.esito) return this.#dice('');
    const noto = u.lato === 'g' || b.ora[chiave(u.x, u.y)]; chi.append(...this.#chi(u, noto, attivo && b.fase === 'battaglia' && !!u.az).filter(Boolean)); this.#risalta(null);
    if (!attivo) { if (this.tut) return this.#dice('Segui il tutorial sulla mappa.'); azioni.append(el('div', { class: 'salti' }, [['nemici', 'N', 'Salta il turno dei nemici', 'Mostra subito il risultato', u.lato !== 'n'], ['me', 'M', 'Salta fino a me', 'Vai al prossimo turno che guidi', false]].map(([k, t, n, s, chiuso]) => el('button', { type: 'button', class: 'salto' + (this.rapido === k ? ' scelta' : ''), 'data-chiave': k, disabled: chiuso || !!this.rapido, onclick: () => this.salta(k) }, el('kbd', {}, t), el('b', {}, n), el('small', {}, s))))); this.#dice(this.rapido ? 'Un momento…' : `Tocca a ${noto ? u.nome : 'qualcuno nel buio'}. Un clic sulla mappa salta l’animazione.`); return; }
    const l = this.azioni(), pochi = this.essenziale, primo = this.ctx.preferenze.vista !== 'completa' && this.tutte; azioni.parentElement.classList.toggle('essenziale', pochi); if (pochi) azioni.append(...this.#pochi(u, l)); else if (stretto) azioni.append(el('div', { class: 'striscia-azioni' }, this.#ordinati(l).map((a) => this.#tasto(a)))); else { equip.append(...this.#equip(u, l)); azioni.append(...this.#sezioni(u, l)); }
    const viste = [primo && el('button', { type: 'button', 'data-chiave': 'vista-completa', onclick: () => this.#vista('completa') }, 'Tienile sempre in vista'), b.fase === 'battaglia' && !pochi && !this.tut && el('button', { type: 'button', class: 'piano', 'data-chiave': 'vista-essenziale', onclick: () => { if (this.tutte) { this.tutte = false; this.comandi(); } else this.#vista('essenziale'); } }, 'Solo l’essenziale')].filter(Boolean), striscia = azioni.querySelector('.pochi,.striscia-azioni'); if (stretto) striscia?.append(...viste); // sul telefono stanno in fondo alla striscia, non accanto alla riga guida
    const livelli = this.#slot(), usato = livelli.length && this.#lanciata(this.modo.id).slot;
    intorno.append(...[livelli.length > 0 && el('span', { class: 'scelta-slot', role: 'group', 'aria-label': 'Slot da usare' }, 'Slot', livelli.map(({ liv }) => el('button', { type: 'button', class: liv === usato ? 'on' : '', 'aria-pressed': String(liv === usato), 'data-chiave': 'slot:' + liv, title: `Slot di livello ${ROMANI[liv]}: ne hai ${u.slot[liv]}`, onclick: () => this.scegliSlot(liv) }, ROMANI[liv]))), this.dardi.length > 0 && this.dardi.length < this.#quanti() && el('button', { type: 'button', 'data-chiave': 'tutti-qui', onclick: () => this.#basta() }, this.#ripete() ? `${this.#quanti() - this.dardi.length > 1 ? 'Gli altri' : 'L’ultimo'} su ${this.trova(this.dardi.at(-1)).nome} ` : `Lancia su ${this.dardi.length === 1 ? 'uno solo' : this.dardi.length} `, el('kbd', {}, 'Invio')), this.modo.t !== 'muovi' && el('button', { type: 'button', class: 'annulla', 'data-chiave': 'annulla', onclick: () => this.annulla() }, this.dardi.length ? `Togli un ${pezzi(MAGIE[this.modo.id])[0]} ` : 'Annulla ', el('kbd', {}, 'Esc')), ...(stretto ? [] : viste), el('button', { type: 'button', class: 'aiuto', 'data-chiave': 'aiuto', 'aria-label': 'Come si legge la plancia', title: 'Come si legge la plancia (?)', onclick: () => this.legenda() }, '?')].filter(Boolean)); const m = azioni.querySelector('.livelli'); if (m) m.scrollTop = alto; if (striscia) striscia.scrollLeft = scorso;
    if (b.fase === 'battaglia') passo.append(el('button', { type: 'button', class: 'fine' + (this.#finito() ? ' pronto' : ''), 'data-chiave': 'fine', onclick: () => this.chiedi({ t: 'fine' }) }, icona('fine_turno', 'Fine', 'fine'), el('b', {}, 'Fine turno'), el('kbd', {}, 'F')));
    this.spiega(null); if (fuoco) [...this.radice.querySelectorAll('.comandi [data-chiave]')].find((q) => q.dataset.chiave === fuoco)?.focus({ preventScroll: true }); this.#posaLezione();
  }
  /** La scheda fissa: il comando sotto il puntatore o col fuoco, altrimenti quello scelto. Intanto la mappa ne mostra gittata, area e bersagli. */
  spiega(a) {
    if (!this.ant || !this.mia || this.tut?.ferma || this.b.esito) return; const s = this.parti.scheda, scelto = this.azioni().find((q) => this.#scelta(q)), q = a || scelto; if (this.occupata && a) return; this.spiegata = a;
    s.replaceChildren(...(q ? [el('strong', {}, q.nome), q.chiusa && el('p', { class: 'motivo' }, q.chiusa + '.'), el('p', { class: 'quando' }, q.passiva ? (q.gruppo === 'armi' ? 'In mano.' : 'Scatta da sola.') : this.b.fase === 'esplora' && !q.costo && !q.slot ? 'Non costa niente.' : [{ azione: 'Costa: la tua azione', bonus: 'Costa: l’azione bonus' }[q.costo] || (q.slot ? '' : ['salta', 'alzati'].includes(q.chiave) ? 'Costa: movimento' : 'Non costa niente'), q.slot && (q.costo ? 'uno slot' : 'Costa: uno slot')].filter(Boolean).join(' e ') + '.'), (q.dove || q.conc) && el('p', {}, [q.dove, q.conc && 'Concentrazione'].filter(Boolean).join('. ') + '.'), (q.tiro || q.danni) && el('p', { class: 'numeri' }, [q.tiro, q.danni].filter(Boolean).join(' · ').replace(/^./, (c) => c.toUpperCase())), q.testo && el('p', {}, q.testo)] : [el('p', { class: 'mut', 'data-voce': 'no' }, 'Passa su un comando: qui leggi che cosa fa e quanto costa.')]).filter(Boolean));
    if (a && !this.#scelta(a)) this.#sullaMappa(a); else { const S = this.griglia.sopra; if (S.esempio) S.area = S.esempio = null; this.#guidaModo(); }
  }
  /** Gittata e bersagli di un comando non ancora scelto; per le aree, l’esempio sul nemico più vicino. */
  async #sullaMappa(a) {
    const S = this.griglia.sopra, u = this.u, mg = a.modo?.t === 'magia' && MAGIE[a.modo.id]; S.raggi = S.area = S.bersagli = null; S.pulsa = false; S.portata = a.raggio ? { x: u.x, y: u.y, r: a.raggio } : null; if (a.modo && !mg?.forma) S.bersagli = new Map(Object.entries(this.ant.bersagli[ponte.chiaveModo(a.modo)] || {}).map(([id, s]) => [id, s.imp ? 'no' : 'si'])); this.#segni(a.modo); this.griglia.ridisegna(); if (!mg?.forma) return;
    const c = this.b.unita.filter((c) => c.lato === 'n' && c.pf > 0 && !c.via && this.b.ora[chiave(c.x, c.y)]).sort((x, y) => dist(u, x) - dist(u, y))[0], r = c && (await ponte.area(u.id, a.modo.id, c.x, c.y)); if (!r || r.imp || this.spiegata !== a || this.chiusa) return; S.area = r.celle; S.areaBuona = S.esempio = true; S.bersagli = new Map(r.presi.map((q) => [q.id, this.trova(q.id).lato === 'n' ? 'si' : 'amico'])); this.griglia.ridisegna();
  }
  /** Dove finisce chi viene spinto e dove arriva un salto. */
  #segni(m) { const S = this.griglia.sopra; S.spinte = m?.t === 'spingi' ? Object.entries(this.ant.bersagli.spingi).filter(([, s]) => s.arrivo).map(([id, s]) => [id, s.arrivo]) : null; if (m?.t === 'salta') S.raggi = Object.values(this.ant.salto.caselle).map((c) => [c.x, c.y]); }
  /** La riga guida, grande, sopra i comandi: si riscrive solo quando cambia, così la voce non la ripete. */
  #dice(t) { if (telefono()) t = t.replace('Un clic', 'Un tocco').replace('Clicca', 'Tocca'); const g = this.parti.guida; if (this.mia) delete g.dataset.voce; else g.dataset.voce = 'no'; /* nei turni degli altri parla il registro */ g.setAttribute('aria-live', this.mia ? 'polite' : 'off'); if (g.textContent !== t) g.textContent = t; g.classList.toggle('mio', this.mia); }
  /** Che cosa si può ancora fare in questo turno, in una frase. */
  #adesso() {
    const u = this.u, l = this.azioni().filter((a) => !a.chiusa && !a.passiva && !a.resta && !interruttore(a)), mov = u.az.mov > 0 && Object.values(this.ant.raggi).some((r) => !r.pieno && r.c), va = `muoverti di ${metri(u.az.mov)}`, c = u.id === this.ctx.protagonista ? 'Tocca a te' : `Tocca a ${u.nome}`, usata = !u.az.azione && !(u.az.attacchi > 0), bonus = l.some((a) => a.costo === 'bonus');
    if (!l.length) return mov ? `${usata ? 'Hai già usato l’azione' : 'Hai fatto tutto'}: puoi ancora ${va} o finire il turno` : 'Hai fatto tutto: premi «Fine turno»';
    if (usata) return `Hai già usato l’azione: puoi ancora ${[mov && va, bonus ? 'usare l’azione bonus' : 'usare un altro comando'].filter(Boolean).join(', ')} o finire il turno`;
    if (u.az.attacchi > 0) return `${c}: hai ancora ${u.az.attacchi > 1 ? u.az.attacchi + ' attacchi' : 'un attacco'}${mov ? ` e puoi ${va}` : ''}`;
    const fai = [mov && 'muoviti', l.some((a) => a.gruppo === 'armi') && 'attacca', l.some((a) => a.gruppo === 'magie') && 'usa un incantesimo'].filter(Boolean); if (fai.length === 1 && mov) return `${c}: nessun nemico è a tiro, avvicinati o scegli un’altra azione`; if (!fai.length) return `${c}: scegli un’azione o finisci il turno`;
    return `${c}: ${fai.length > 1 ? fai.slice(0, -1).join(', ') + ' o ' + fai.at(-1) : fai[0]}`;
  }
  #guidaModo() {
    const m = this.modo, b = this.b, S = this.griglia.sopra; S.raggi = S.bersagli = S.portata = null; S.pulsa = m.t !== 'muovi'; const quanti = this.#quanti(); S.dardi = this.dardi.length ? new Map(this.dardi.map((id) => [id, this.dardi.filter((q) => q === id).length])) : null;
    if (m.t === 'muovi') { this.#dice(b.fase === 'esplora' ? 'Clicca dove vuoi andare. I rombi gialli segnano che cosa puoi aprire o esaminare' : this.#adesso()); if (b.fase === 'battaglia' && this.u.az?.mov > 0) S.raggi = Object.entries(this.ant.raggi).filter(([, v]) => !v.pieno).map(([k]) => k.split(',').map(Number)); }
    else { const mg = m.t === 'magia' && MAGIE[m.id], a = this.azioni().find((q) => this.#scelta(q)); const mano = mg?.genere === 'mano', amici = mg && ponte.rivolta(mg) === 'amici'; this.#dice(quanti && Object.values(this.ant.bersagli[ponte.chiaveModo(m)] || {}).filter((s) => !s.imp).length > 1 ? `${maiuscola(pezzi(mg)[0])} ${Math.min(quanti, this.dardi.length + 1)} di ${quanti}: scegli ${amici ? 'un compagno' : 'un nemico'}` : mg && ponte.rivolta(mg) === 'se' ? 'Clicca su di te per lanciarlo' : mano ? 'Scegli che cosa prendere o aprire' : ['cubo', 'cono', 'linea'].includes(mg?.forma) ? 'Scegli la direzione sulla mappa' : mg?.forma ? 'Scegli il punto sulla mappa' : DOVE[m.t] ? DOVE[m.t] : m.t === 'mani' || m.t === 'pozione' || mg?.genere === 'cura' ? 'Scegli chi curare sulla mappa' : mg && !magiaBersaglio(mg) ? (amici ? 'Scegli su chi usarlo sulla mappa' : 'Scegli un nemico sulla mappa') : 'Scegli chi colpire sulla mappa'); if (a?.raggio) S.portata = { x: this.u.x, y: this.u.y, r: a.raggio }; if (!mg?.forma) S.bersagli = new Map(Object.entries(this.ant.bersagli[ponte.chiaveModo(m)] || {}).map(([id, s]) => [id, s.imp ? 'no' : 'si'])); }
    if (m.t === 'magia' && MAGIE[m.id].genere === 'mano') S.raggi = b.cose.filter((c) => this.#conMano(c) === '').map((c) => [c.x, c.y]);
    this.#segni(m); this.griglia.ridisegna();
  }
  /** Perché la mano magica non può usare una cosa, '' se può, null se non le serve. */
  #conMano(o) { const s = this.modo.t === 'magia' && o && this.ant?.bersagli[ponte.chiaveModo(this.modo)]?.['cosa:' + o.id]; return s ? s.imp : null; }
  /** Con dei dardi già assegnati toglie l’ultimo; se no lascia perdere il comando. */
  annulla() { if (this.occupata) return; if (this.dardi.length) { this.dardi.pop(); return this.#dardiCambiati(); } this.modo = { t: 'muovi' }; this.comandi(); if (this.scheda === 'nemici') this.elenco(); this.passa(this.cursore); this.mostraLezione(); }
  premi(a) { if (this.occupata) return; if (a.passiva) return this.ctx.avvisa(a.testo); if (a.chiusa) return this.ctx.avvisa(a.chiusa + '.'); if (a.az) return this.chiedi(a.az); this.dardi = []; this.slot = this.l = null; this.modo = this.#scelta(a) ? { t: 'muovi' } : a.modo; this.comandi(); if (this.scheda === 'nemici') this.elenco(); this.passa(this.cursore); this.mostraLezione(); }

  /* ----- passare sulle caselle ----- */
  chi(c) { const b = this.b, u = b.unita.find((v) => v.x === c.x && v.y === c.y && presente(v)); return u && (u.lato === 'g' || b.ora[chiave(c.x, c.y)]) ? u : null; }
  cosa(c) { return this.b.visti[chiave(c.x, c.y)] ? this.b.cose.find((q) => q.x === c.x && q.y === c.y && !q.fatto) : null; }
  /** Il modo con cui il personaggio di turno colpirebbe un nemico senza aver scelto un’arma: prima la mischia, poi la gittata, poi i trucchetti. */
  #rapido(c) { const u = this.u, l = u.attacco ? [{ t: 'arma', id: 'attacco' }] : [...[...(u.armi || [])].sort((a, d) => !!ARMI[a].gittata - !!ARMI[d].gittata).map((id) => ({ t: 'arma', id })), ...(u.magie || []).filter((i) => !MAGIE[i].liv && magiaBersaglio(MAGIE[i])).map((id) => ({ t: 'magia', id })), ...ponte.altriColpi(u).map((id) => ({ t: 'arma', id }))], ok = (m) => { const s = this.ant?.bersagli[ponte.chiaveModo(m)]?.[c.id]; return s && !s.imp; }; return l.find((m) => ok(m) && !this.ant.chiuse[ponte.chiaveModo(m)]) || l.find(ok) || l[0]; }
  #modoPer(c) { const m = this.modo; return m.t === 'muovi' ? (c.lato === 'n' && this.b.fase === 'battaglia' ? this.#rapido(c) : null) : m; }
  valido(c) { const m = this.#modoPer(c), s = m && this.ant?.bersagli[ponte.chiaveModo(m)]?.[c.id]; return !!s && !s.imp; }
  /** Con i segnalini piccoli e vicini il clic va al bersaglio adatto più vicino al puntatore. */
  mira(c) {
    const s = this.griglia.cam.s; if (!this.b || c.fx === undefined || this.chi(c)) return c; const forma = this.modo.t === 'salta' || this.modo.t === 'magia' && (MAGIE[this.modo.id].forma || MAGIE[this.modo.id].genere === 'mano'); if (forma || (this.modo.t === 'muovi' && s >= LONTANO)) return c; const raggio = Math.max(.9, 11 / s); let m = null;
    for (const u of this.b.unita) { if (!presente(u) || (u.lato !== 'g' && !this.b.ora[chiave(u.x, u.y)])) continue; const d = Math.hypot(u.x + .5 - c.fx, u.y + .5 - c.fy); if (d > raggio || (this.modo.t === 'muovi' && (u.lato !== 'n' || d > .5 + 4 / s))) continue; const v = d - (this.mia && this.valido(u) ? 1.5 : 0); if (!m || v < m.v) m = { v, u }; } return m ? { x: m.u.x, y: m.u.y } : c;
  }
  strada(k) { const t = this.ant.raggi, p = []; for (let q = k; q && t[q]; q = t[q].da) p.unshift(q.split(',').map(Number)); return p; }
  opportunita(via) { return this.ant.opportunita[via.at(-1).join()] || []; }
  async passa(c, punto) {
    this.sotto = c;
    const S = this.griglia.sopra, f = this.parti.fumetto, giro = (this.giro = (this.giro || 0) + 1); S.via = S.opp = S.area = null; if (this.b && this.mia && this.ant && this.modo.t === 'spingi') this.#segni(this.modo); S.cursore = this.cursore; this.griglia.ridisegna(); if (!c || !this.b || this.occupata || this.b.esito || c.x < 0 || c.y < 0 || c.x >= this.b.w || c.y >= this.b.h) { f.hidden = true; if (!c) this.toccata = null; return false; }
    const b = this.b, u = this.u, k = chiave(c.x, c.y), v = this.chi(c), o = this.cosa(c), mio = this.mia && this.ant && !this.tut?.ferma, righe = [], m = this.modo, mg = m.t === 'magia' && MAGIE[m.id], s0 = CASELLE[b.celle[c.y][c.x]] || {}; let titolo = '', grande = null, classe = '', tutti = null;
    if (!b.visti[k]) titolo = 'Non ancora esplorato'; else if (v) { titolo = v.nome; if (v.lato !== 'c') righe.push(`${v.pf}/${v.pfMax} punti ferita · CA ${v.ca}`); const st = statoDi(v, b); if (st.length) righe.push(st.join(', ')); } else if (o) titolo = o.nome; else titolo = s0.nome || '';
    if (mio && mg?.forma) {
      const a = await ponte.area(u.id, m.id, c.x, c.y, this.#conSlot().slot); if (giro !== this.giro || this.chiusa) return; S.area = a.celle; S.areaBuona = !a.imp; titolo = mg.nome; righe.length = 0; const presi = a.presi.map((q) => ({ ...q, u: this.trova(q.id) })), amici = presi.filter((q) => q.u.lato !== 'n'), nemici = presi.filter((q) => q.u.lato === 'n');
      if (a.imp) righe.push(a.imp + '.'); else if (NIENTE[m.id]) righe.push(NIENTE[m.id]); else if (!presi.length) righe.push('Non prende nessuno.'); else { const riga = (q) => `${q.u.lato === 'n' ? '' : '⚠ '}${q.u.nome}${q.u === u ? ' (tu)' : q.u.lato === 'g' ? ' (della squadra)' : q.u.lato === 'c' ? ' (un civile!)' : ''}${q.imp ? ': ' + q.imp[0].toLowerCase() + q.imp.slice(1) : q.p !== null ? `: ${q.p}% di ${mg.dado ? 'subire tutto' : m.id === 'unto' ? 'cadere' : m.id === 'intralciare' ? 'restare fermo' : 'fallire'}` : ['sonno', 'colori'].includes(mg.genere) ? `: ${q.u.pf} pf` : ''}`; righe.push(...amici.slice(0, 4).map(riga)); if (amici.length > 4) righe.push(`⚠ e altri ${amici.length - 4} dalla vostra parte`); righe.push(...nemici.slice(0, 5).map(riga)); if (nemici.length > 5) righe.push(`e altri ${nemici.length - 5} nemici`); if (a.protetti && amici.length) righe.push(`Plasmare incantesimi: ${a.protetti} dei vostri sono al sicuro.`); }
      S.bersagli = new Map(presi.map((q) => [q.id, q.u.lato === 'n' ? 'si' : 'amico'])); if (amici.length) classe = 'attento';
    } else if (mio && mg?.genere === 'mano') { const e = this.#conMano(o); if (o) righe.push(e === '' ? (o.apre ? 'La mano la apre: clicca per confermare.' : 'La mano lo prende: clicca per confermare.') : (e || 'Qui la mano non serve') + '.');
    } else if (mio && m.t === 'salta') {
      const s = this.ant.salto.caselle[k]; if (!s) { if (v !== u) righe.push(dist(u, c) > this.ant.salto.adesso && dist(u, c) <= this.ant.salto.rincorsa ? 'Prima servono due caselle di rincorsa.' : 'Qui non può saltare.'); }
      else { grande = `Salta ${metri(s.costo)} su ${metri(u.az.mov)}`; S.via = [[u.x, u.y], [s.x, s.y]]; S.opp = s.opportunita; for (const p of s.prove) righe.push(`${p.nome} contro ${p.cd}: ${p.probabilita}%. ${p.nome === 'Atletica' ? 'Se non ti riesce, sbatti contro l’ostacolo.' : 'Se non ti riesce, cadi a terra.'}`); if (s.prove.length || S.opp.length) classe = 'attento'; if (S.opp.length) righe.push(`Attacco di opportunità: ${elenca(S.opp.map((i) => this.trova(i).nome))}`); if (!s.prove.length && !S.opp.length) righe.push('Clicca per saltare.'); }
    } else if (mio && v && (m.t !== 'muovi' || (v.lato === 'n' && b.fase === 'battaglia'))) {
      const q = this.#modoPer(v), ck = q && ponte.chiaveModo(q); let s = q && this.ant.bersagli[ck]?.[v.id];
      const nome = q && (this.azioni().find((a) => a.modo && uguale(a.modo, q))?.nome || ''); if (!s) righe.push('Non è un bersaglio adatto.'); else if (s.imp) righe.push(`${nome}: ${s.imp[0].toLowerCase() + s.imp.slice(1)}.`); else { if (s.arrivo) S.spinte = [[v.id, s.arrivo]]; if (s.p !== undefined) grande = `${nome}: ${s.p}%`; else righe.push('Clicca per confermare.'); righe.push(...(s.righe || [])); if (m.t !== 'muovi' && this.#quanti()) { const su = this.#suDi(v); if (!this.#ripete()) { if (su) righe.push('Già scelto: un clic lo toglie.'); } else if (su) righe.push(su > 1 ? `Qui vanno già ${su} ${pezzi(mg)[1]}.` : `Qui va già un ${pezzi(mg)[0]}.`); if (this.#ripete()) tutti = el('button', { type: 'button', class: 'pri', onclick: () => this.#assegna(v, true) }, this.#quanti() - this.dardi.length === 1 ? 'L’ultimo qui' : this.dardi.length > su ? 'Gli altri qui' : 'Tutti qui'); } if (this.ant.chiuse[ck]) righe.push(this.ant.chiuse[ck] + '.'); }
    } else if (mio && m.t === 'muovi' && v?.lato === 'c') righe.push(dist(u, v) <= 1 ? `Clicca per mettere in salvo${this.ant?.salva ? `: costa l’azione${this.ant.salva === 'bonus' ? ' bonus' : ''}` : ''}.` : 'Vai accanto per portare in salvo.');
    else if (mio && m.t === 'muovi' && b.visti[k] && (!v || b.fase === 'esplora') && v !== u) {
      const accanto = o && dist(u, o) <= 1, esplora = b.fase === 'esplora', k2 = o && esplora && !accanto ? this.#accanto(o) : k, t = this.ant.raggi; if (o && accanto && (esplora || o.effetto)) righe.push(o.apre ? 'Clicca per aprire.' : esplora ? 'Clicca per esaminare.' : 'Clicca per usarlo.'); else if (o && !esplora && o.effetto) righe.push('Vai accanto per usarlo.');
      if (!(o && accanto) && t[k2] && !t[k2].pieno && k2 !== chiave(u.x, u.y)) { S.via = this.strada(k2); if (!esplora) { S.opp = this.opportunita(S.via); grande = `${metri(t[k2].c)} su ${metri(u.az.mov)}`; const osta = this.#inMezzo(u, c, S.via); if (osta) righe.push(`Giri intorno ${/^a/i.test(osta.nome) ? 'ad' : 'a'} ${osta.nome}: è ancora in piedi.`); if (this.ant.alzarsi) righe.push(`Prima ti rialzi: ${metri(this.ant.alzarsi)} di movimento.`); const sopra = this.ant.attraverso[k2]; if (sopra) righe.push(`Passi dove sta ${elenca(sopra.map((i) => this.trova(i).nome))}: lì costa il doppio.`); if (S.via.some(([x, y], i) => i && this.ant.scivola.has(chiave(x, y)))) { classe = 'attento'; righe.push('Terreno unto: rischi di cadere.'); } if (S.opp.length) { classe = 'attento'; righe.push(`Attacco di opportunità: ${S.opp.length > 4 ? S.opp.length + ' nemici' : elenca(S.opp.map((i) => this.trova(i).nome))}`); } } else if (o) righe.push(o.apre ? 'Vai e apri.' : 'Vai ed esamina.'); }
      else if (!o && !s0.muro) righe.push(esplora ? 'Da qui non ci si arriva.' : ponte.fermo(b, u) ? 'Sei trattenuto.' : u.az.mov ? 'Troppo lontano per questo turno.' : 'Movimento finito.');
    }
    const agisce = !!(mio && (S.via?.length > 1 || grande || righe.some((r) => /clicca/i.test(r)) || (mg?.forma && S.areaBuona)));
    if (this.dito) { righe.forEach((r, i) => { righe[i] = r.replace('Clicca per', 'Tocca ancora per').replace('clicca per', 'tocca ancora per').replace('un clic lo toglie', 'un tocco lo toglie'); }); if (agisce && !righe.some((r) => /tocca ancora/i.test(r))) righe.push('Tocca ancora per confermare.'); }
    this.griglia.ridisegna(); if (!titolo && !righe.length && !grande) { f.hidden = true; return false; } f.className = `fumetto ${classe} ${tutti ? 'con-tasto' : ''}`; f.replaceChildren(...[titolo && el('strong', {}, titolo), grande && el('b', { class: 'grande' }, grande), ...righe.map((r) => el('span', {}, r)), tutti].filter(Boolean)); f.hidden = false;
    this.#posa(c, tutti ? null : punto, !!tutti); if (this.cursore) this.ctx.annuncia([titolo, grande, ...righe].filter(Boolean).join('. ')); return agisce;
  }
  /** `attaccato`: tocca la casella, così il puntatore ci arriva senza passare da altre. */
  #posa(c, punto, attaccato = this.parti.fumetto.classList.contains('con-tasto')) {
    const f = this.parti.fumetto, [px, py] = punto || this.griglia.schermo(c.x + .9, c.y + .5), W = this.griglia.w, H = this.griglia.h; if (this.dito) { f.style.left = Math.max(6, (W - f.offsetWidth) / 2) + 'px'; f.style.top = (this.griglia.schermo(c.x + .5, c.y + .5)[1] < H / 2 ? Math.max(6, H - f.offsetHeight - 6) : 56) + 'px'; return; } f.style.left = Math.max(6, px + 18 + f.offsetWidth > W ? px - f.offsetWidth - 14 - (punto ? 0 : this.griglia.cam.s * .8) : px + 18) + 'px'; f.style.top = Math.max(6, Math.min(H - f.offsetHeight - 6, py + 12)) + 'px';
    if (attaccato) { // il lato che copre meno bersagli: chi sta accanto deve restare cliccabile
      const G = this.griglia, z = G.cam.s, [ax, ay] = G.schermo(c.x, c.y), w = f.offsetWidth, h = f.offsetHeight, fra = (v, max) => Math.max(4, Math.min(max, v)), mx = fra(ax + z / 2 - w / 2, W - w - 4), my = fra(ay + z / 2 - h / 2, H - h - 4), altri = this.b.unita.filter((q) => q.lato === 'n' && !(q.x === c.x && q.y === c.y) && this.chi(q) === q).map((q) => G.schermo(q.x, q.y));
      const [x, y] = [[ax + z - 2, my], [ax - w + 2, my], [mx, ay - h + 2], [mx, ay + z - 2]].map(([x, y]) => [x, y, altri.filter(([a, b]) => a < x + w && a + z > x && b < y + h && b + z > y).length + (x < 0 || y < 0 || x + w > W || y + h > H ? 100 : 0)]).reduce((a, q) => (q[2] < a[2] ? q : a)); f.style.left = fra(x, W - w - 4) + 'px'; f.style.top = fra(y, H - h - 4) + 'px';
    }
  }
  #accanto(o) { const t = this.ant.raggi; let m = null; for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) { const k = chiave(o.x + dx, o.y + dy); if (t[k] && !t[k].pieno && (!m || t[k].c < t[m].c)) m = k; } return m; }
  async clic(c) {
    if (this.occupata || this.b.esito) { this.griglia.salta(); return; } const b = this.b, u = this.u, v = this.chi(c), o = this.cosa(c), m = this.modo, no = (t) => this.ctx.avvisa(t + '.');
    if (this.tut?.ferma) { if (v?.id === this.tut.id) this.avviaGuida(); return; } if (!this.mia || !this.ant) { this.griglia.salta(); return; }
    if (m.t === 'magia' && MAGIE[m.id].forma) { const a = await ponte.area(u.id, m.id, c.x, c.y, this.#conSlot().slot); return a.imp ? no(a.imp) : this.chiedi({ t: 'magia', id: m.id, x: c.x, y: c.y, ...this.#conSlot() }); }
    if (m.t === 'magia' && MAGIE[m.id].genere === 'mano') { const e = this.#conMano(o); return e === '' ? this.chiedi({ t: 'magia', id: m.id, cosa: o.id }) : no(e || 'Scegli una cosa da prendere o aprire'); }
    if (m.t === 'salta') return this.ant.salto.caselle[chiave(c.x, c.y)] ? this.chiedi({ t: 'salta', x: c.x, y: c.y }) : no(dist(u, c) > this.ant.salto.adesso && dist(u, c) <= this.ant.salto.rincorsa ? 'Prima servono due caselle di rincorsa' : 'Lì non può saltare');
    if (m.t !== 'muovi' || (v?.lato === 'n' && b.fase === 'battaglia')) { if (!v) return no('Scegli un bersaglio, oppure premi Esc per annullare'); const q = this.#modoPer(v), ck = q && ponte.chiaveModo(q), s = q && this.ant.bersagli[ck]?.[v.id]; if (!s) return no('Non è un bersaglio adatto'); return s.imp || this.ant.chiuse[ck] ? no(s.imp || this.ant.chiuse[ck]) : this.#quanti() ? this.#assegna(v) : this.chiedi({ ...ponte.azione(q, v), ...this.#conSlot() }); }
    const t = this.ant.raggi, muro = CASELLE[b.celle[c.y]?.[c.x]]?.muro;
    if (b.fase === 'esplora') {
      if (v && v !== u && v.lato === 'g' && !v.auto) return this.sceglie(v); if (o) { if (dist(u, o) <= 1) return this.chiedi({ t: 'usa', cosa: o.id }); const k = this.#accanto(o); if (!k) return no('Da qui non ci si arriva'); const [x, y] = k.split(',').map(Number), id = u.id; if (!(await this.chiedi({ t: 'muovi', x, y })) || this.chiusa || this.b.fase !== 'esplora' || this.b.esito || this.u.id !== id) return; if (dist(this.u, o) <= 1) return this.chiedi({ t: 'usa', cosa: o.id }); return; }
      const k = chiave(c.x, c.y); if (v === u || !t[k] || t[k].pieno) { if (v !== u && b.visti[k] && !muro) no('Da qui non ci si arriva'); return; } return this.chiedi({ t: 'muovi', x: c.x, y: c.y });
    }
    if (v?.lato === 'c' || (o?.effetto && !v)) { if (dist(u, v || o) > 1) return no('Devi essere accanto'); const e = this.ant.chiuse['usa:' + (v || o).id]; return e ? no(e) : this.chiedi({ t: 'usa', ...(v ? { a: v.id } : { cosa: o.id }) }); }
    if (v || muro) return; const q = t[chiave(c.x, c.y)]; if (q && !q.pieno) return this.chiedi({ t: 'muovi', x: c.x, y: c.y }); if (b.visti[chiave(c.x, c.y)]) no(ponte.fermo(b, u) ? `È trattenuto ${ponte.fermo(b, u)}` : 'Non ci arrivi con questo movimento');
  }

  /* ----- tastiera ----- */
  tastiTela(e) {
    const d = { ArrowUp: [0, -1], ArrowDown: [0, 1], ArrowLeft: [-1, 0], ArrowRight: [1, 0] }[e.key];
    if (d) { e.preventDefault(); e.stopPropagation(); const u = this.u, c = this.cursore || { x: u.x, y: u.y }; this.metti({ x: Math.max(0, Math.min(this.b.w - 1, c.x + d[0])), y: Math.max(0, Math.min(this.b.h - 1, c.y + d[1])) }); }
    else if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); e.stopPropagation(); if (this.occupata) this.griglia.salta(); else if (e.key === 'Enter' && this.dardi.length && (e.shiftKey || !this.cursore)) this.#basta(); else if (this.cursore) this.clic(this.cursore); } // Invio senza cursore, o Maiusc+Invio: gli altri dardi sull’ultimo scelto
    else if (e.key === 'Tab' && this.mia && !this.occupata) { if (this.scorriBersagli(e.shiftKey ? -1 : 1, true)) e.preventDefault(); } // dopo l’ultimo il Tab esce dalla mappa
  }
  /** I bersagli validi dal più vicino; se non ce ne sono, quelli in vista. */
  #bersagli() {
    const b = this.b, u = this.u, m = this.modo; if (m.t === 'magia' && MAGIE[m.id].genere === 'mano') return b.cose.filter((c) => this.#conMano(c) === '').sort((a, c) => dist(u, a) - dist(u, c)); if (b.fase === 'esplora' && m.t === 'muovi') return b.cose.filter((c) => this.cosa(c)).sort((a, c) => dist(u, a) - dist(u, c)); const forma = m.t === 'magia' && MAGIE[m.id].forma, l = b.unita.filter((c) => presente(c) && c !== (m.t === 'muovi' ? u : null) && this.chi(c) === c && (m.t === 'muovi' || forma ? c.lato !== 'g' : this.ant.bersagli[ponte.chiaveModo(m)]?.[c.id])), ok = forma ? [] : l.filter((c) => (c.lato === 'c' ? dist(u, c) <= 1 : this.valido(c))); return (ok.length ? ok : l).sort((a, c) => dist(u, a) - dist(u, c));
  }
  scorriBersagli(verso, esce) { const l = this.#bersagli(); if (!l.length) return false; const i = l.findIndex((c) => this.cursore && c.x === this.cursore.x && c.y === this.cursore.y), n = i < 0 ? (verso > 0 ? 0 : l.length - 1) : i + verso; if (esce && (n < 0 || n >= l.length)) return false; const c = l[(n + l.length) % l.length]; this.tela.focus({ preventScroll: true }); this.metti({ x: c.x, y: c.y }); return true; }
  metti(c) { if (this.apertaVoce) { this.apertaVoce = null; this.ordine(this.b, this.turnoVoce); } this.cursore = c; this.griglia.segui(c.x, c.y, 0.08).then(() => { if (this.cursore === c && !this.chiusa) this.#posa(c); }); this.passa(c); }
  /** Scorciatoie valide in tutta la schermata; vero se il tasto è stato usato. */
  tasto(e) {
    const k = e.key.toLowerCase(); if (k === 'escape') { if (this.modo.t === 'muovi') return false; this.annulla(); return true; } if (k === '?') { this.legenda(); return true; } if (k === 'enter' && this.dardi.length && this.mia && !this.occupata) { this.#basta(); return true; }
    if (k === 'c') { this.centra(); return true; } if (k === '+' || k === '=') { this.griglia.zoom(1.25); return true; } if (k === '-') { this.griglia.zoom(0.8); return true; } if ((k === 'n' || k === 'm') && !this.mia) { this.parti.azioni.querySelector(`[data-chiave="${k === 'n' ? 'nemici' : 'me'}"]:not(:disabled)`)?.click(); return true; }
    if (k === ' ' && this.occupata) { this.griglia.salta(); return true; } if (this.occupata || !this.mia || this.tut?.ferma) return false;
    if (/^[0-9]$/.test(k)) { const a = this.azioni().find((q) => q.tasto === k); if (a) this.premi(a); return true; } if (k === 'f' && this.b.fase === 'battaglia') { this.chiedi({ t: 'fine' }); return true; } if (k === 'q' || k === 'e') { this.scorriBersagli(k === 'e' ? 1 : -1); return true; } return false;
  }

  /* ----- tutorial: guidare un compagno ----- */
  apriTutorial(u) { this.tut = { passo: 1, id: u.id, ferma: true }; this.griglia.segui(u.x, u.y, 0.3); this.fianco(); this.mostraTutorial(); this.comandi(); }
  avviaGuida() { const id = this.tut.id; if (this.occupata || !this.tut.ferma) return; this.tut.ferma = false; this.tut.passo = 2; if (this.trova(id).auto) this.guida('manuale', { id }); else { this.pannelli(); this.mostraTutorial(); } }
  /** Dopo ogni mossa guarda se il passo è stato fatto davvero. */
  passoTutorial() {
    const t = this.tut; if (!t || t.ferma) return; const u = this.trova(t.id), suo = this.b.fase === 'battaglia' && !this.b.esito && this.attivo()?.id === t.id && !u.auto && u.pf > 0; if (!suo) return void this.finisceTutorial();
    if (t.passo === 2 && this.eventi.some((e) => e.t === 'muovi' && e.id === t.id)) t.passo = 3; if (t.passo <= 3 && (!u.az.azione || !u.az.bonus)) t.passo = 4; this.mostraTutorial();
  }
  mostraTutorial() {
    const t = this.tut, s = this.parti.tutorial; if (!t) { s.hidden = true; this.evidenzia(); return; } const n = this.trova(t.id).nome;
    const [titolo, testo] = [, ['Scegli il compagno di turno', `Tocca a ${n}, che aspetta un tuo cenno. Clicca sul segnalino cerchiato d’oro, oppure sul ritratto nella squadra.`], [`Muovi ${n}`, 'Le caselle azzurre sono quelle raggiungibili. Passaci sopra per vedere la strada e quanto costa, poi clicca.'], [`Fai agire ${n}`, 'Scegli un’arma o un’azione qui sotto, poi il bersaglio. Prima di confermare vedi la probabilità di colpire. Passando su un’icona leggi che cosa fa e, se è spenta, perché.'], ['Passa al prossimo', `Premi «Fine turno», oppure ridai a ${n} l’automatico con l’interruttore «Manuale» nella squadra.`]][t.passo];
    s.replaceChildren(el('p', { class: 'conta' }, `Guidare i compagni · passo ${t.passo} di 4`), el('h3', {}, titolo), el('p', {}, testo), el('div', { class: 'riga' }, t.passo === 1 ? el('button', { type: 'button', class: 'pri', onclick: () => this.avviaGuida() }, `Guida ${n}`) : t.passo < 4 && el('button', { type: 'button', onclick: () => { t.passo++; this.mostraTutorial(); } }, 'Passo dopo'), el('button', { type: 'button', class: 'piano', onclick: () => this.finisceTutorial() }, 'Salta il tutorial'))); const v = this.trova(t.id); s.classList.toggle('basso', this.griglia.schermo(v.x + .5, v.y + .5)[1] < this.griglia.h * .55); s.hidden = false; this.ctx.annuncia(`${titolo}. ${testo}`); this.evidenzia();
  }
  evidenzia() { const p = this.tut?.passo; for (const e of this.radice.querySelectorAll('.evidenzia')) e.classList.remove('evidenzia'); if (!p) return; if (p === 1 || p === 4) this.parti.elenco.querySelector(`[data-id="${this.tut.id}"]`)?.classList.add('evidenzia'); if (p === 3) this.parti.azioni.classList.add('evidenzia'); if (p === 4) this.parti.passo.querySelector('.fine')?.classList.add('evidenzia'); }
  async finisceTutorial() { if (!this.tut) return; this.tut = null; this.spiegato = true; this.mostraTutorial(); this.comandi(); this.coda.push({ t: 'tutorial_fatto' }); const scelta = this.ctx.scegliGuida(); this.prossimo(); const come = await scelta; if (this.chiusa) return; if (come) this.guida(come); else this.prossimo(); }

  /* ----- la guida del primo turno: quattro passi agganciati alla cosa vera ----- */
  /** Parte da sola una volta, nel primo scontro; dal «?» quando si vuole. Il ricordo sta nelle preferenze del browser. */
  passoLezione() {
    const u = this.u, mio = this.mia && this.b.fase === 'battaglia' && !this.tut; if (this.lez && (!mio || u.id !== this.lez.id)) this.finisceLezione();
    if (!this.lez) { if (mio && (this.vuoleGuida || (this.ctx.mappa.id === PRIMA_MAPPA && u.id === this.ctx.protagonista && this.ctx.preferenze.guida !== 'vista'))) this.iniziaLezione(); return; }
    for (const e of this.eventi) { if (e.t === 'muovi' && e.id === u.id) this.lez.fatti.add(0); if ((e.t === 'attacco' && e.da === u.id) || (e.t === 'magia' && e.id === u.id)) this.lez.fatti.add(1); }
    if (this.lez.passo < 2 && this.lez.fatti.has(this.lez.passo)) this.avantiLezione(); else this.mostraLezione();
  }
  iniziaLezione() { this.vuoleGuida = false; this.risalto = null; this.lez = { passo: -1, id: this.u.id, fatti: new Set(), nota: '' }; if (this.modo.t !== 'muovi') { this.modo = { t: 'muovi' }; this.comandi(); } this.avantiLezione(); }
  /** Il passo dopo; quelli che adesso non si possono fare li nomina e li salta. */
  avantiLezione() {
    const l = this.lez; if (!l) return; l.nota = ''; if (l.passo >= GUIDA.length - 1) return this.finisceLezione();
    for (l.passo++; l.passo < 2; l.passo++) { if (l.fatti.has(l.passo)) continue; const no = l.passo ? !this.#perColpire() && 'Adesso nessun nemico è a tiro, quindi per ora non puoi colpire. Avvicinati e riprova.' : !this.#versoDove() && 'Adesso non puoi muoverti. Potrai farlo al prossimo turno.'; if (!no) break; l.nota = no; }
    this.mostraLezione();
  }
  finisceLezione() { if (!this.lez) return; this.lez = null; this.ctx.preferenze.guida = 'vista'; this.ctx.ricorda(); this.mostraLezione(); }
  /** Una casella libera dalle minacce che avvicina al nemico più vicino. */
  #versoDove() {
    const u = this.u, n = this.b.unita.filter((c) => c.lato === 'n' && c.pf > 0 && !c.via && this.b.ora[chiave(c.x, c.y)]); let m = null;
    for (const [k, r] of Object.entries(this.ant?.raggi || {})) { if (r.pieno || !r.c) continue; const [x, y] = k.split(',').map(Number); if (this.chi({ x, y }) || CASELLE[this.b.celle[y][x]]) continue; const d = Math.min(...n.map((c) => dist(c, { x, y })), 99), v = (this.opportunita(this.strada(k)).length ? 100 : 0) + d * 2 + r.c * .1; if (!m || v < m.v) m = { x, y, v }; }
    return m && dist(m, u) ? m : null;
  }
  /** Il primo comando che adesso può colpire un nemico: prima le armi, poi gli incantesimi. */
  #perColpire() { return this.azioni().find((a) => a.modo && !a.chiusa && (a.gruppo === 'armi' || (a.gruppo === 'magie' && magiaBersaglio(MAGIE[a.modo.id]))) && Object.entries(this.ant.bersagli[a.chiave] || {}).some(([id, s]) => !s.imp && this.trova(id)?.lato === 'n')); }
  mostraLezione() {
    const l = this.lez, { lezione: s, riflettore: f } = this.parti, S = this.griglia.sopra; S.consiglio = null; if (!l || !this.ant) { s.hidden = f.hidden = true; this.detta = ''; this.griglia.ridisegna(); return; }
    const scelto = this.modo.t !== 'muovi', arma = l.passo === 1 && !scelto && this.#perColpire(), ultimo = l.passo === GUIDA.length - 1; if (l.passo === 0) S.consiglio = this.#versoDove();
    const testo = [() => 'Le caselle azzurre sono quelle che puoi raggiungere. Clicca quella che lampeggia, o un’altra che ti piace di più.', () => (scelto ? 'Adesso clicca un nemico col cerchio che pulsa. Se ci passi sopra vedi quante probabilità hai di colpirlo.' : arma ? `Premi «${arma.nome}» qui sotto, poi scegli il nemico sulla mappa.` : 'Adesso nessun nemico è a tiro. Vai avanti: potrai colpire quando sarai più vicino.'), () => 'A ogni turno hai un’azione: la spendi per attaccare, lanciare un incantesimo o fare altro. L’azione bonus è una cosa in più, veloce: vale solo per i comandi col triangolo arancione.', () => 'Quando non vuoi fare altro, premi «Fine turno». Al prossimo giro avrai di nuovo movimento, azione e azione bonus.'][l.passo](), t = [l.passo, l.nota, testo].join();
    if (t !== this.detta) { this.detta = t; this.detto.replaceChildren(el('p', { class: 'conta' }, `Il tuo primo turno · passo ${l.passo + 1} di ${GUIDA.length}`), ...[l.nota && el('p', { class: 'nota' }, l.nota)].filter(Boolean), el('h3', {}, GUIDA[l.passo]), el('p', {}, telefono() ? testo.replace('Clicca', 'Tocca').replace('clicca', 'tocca').replace('ci passi sopra', 'lo tocchi').replace('qui sotto, poi scegli', 'qui sotto, poi tocca due volte') : testo)); this.tastiLezione.replaceChildren(el('button', { type: 'button', class: 'piano', onclick: () => this.finisceLezione() }, 'Salta la guida'), el('button', { type: 'button', class: 'pri', onclick: () => this.avantiLezione() }, ultimo ? 'Ho capito' : 'Avanti')); }
    s.hidden = f.hidden = false; this.griglia.ridisegna(); this.#posaLezione();
  }
  /** Il riquadro sta accanto a ciò di cui parla; il resto si scurisce ma si può sempre usare. */
  #posaLezione() {
    const l = this.lez; if (!l || this.parti.lezione.hidden) return; const { lezione: s, riflettore: f, azioni, equip, chi, passo } = this.parti, R = this.radice.getBoundingClientRect(), campo = this.tela.parentElement.getBoundingClientRect(), arma = l.passo === 1 && this.modo.t === 'muovi' && this.#perColpire();
    const cosa = arma ? [...azioni.querySelectorAll('.azione'), ...equip.querySelectorAll('.azione')].find((e) => e.dataset.chiave === arma.chiave) : l.passo === 2 ? chi.querySelector('.risorse') : l.passo === 3 ? passo.querySelector('.fine') : null, striscia = cosa?.closest('.pochi,.striscia-azioni'); if (striscia && telefono()) { const a = cosa.getBoundingClientRect(), z = striscia.getBoundingClientRect(); if (a.left < z.left || a.right > z.right) striscia.scrollLeft += a.left - z.left - (z.width - a.width) / 2; }
    const q = cosa?.getBoundingClientRect() || campo, m = cosa ? 6 : 0;
    Object.assign(f.style, { left: q.left - R.left - m + 'px', top: q.top - R.top - m + 'px', width: q.width + m * 2 + 'px', height: q.height + m * 2 + 'px' }); f.classList.toggle('tondo', l.passo === 3); s.classList.toggle('punta', !!cosa);
    const w = s.offsetWidth, h = s.offsetHeight, max = R.width - w - 10; let x, y;
    if (cosa) { x = Math.max(10, Math.min(max, q.left - R.left + q.width / 2 - w / 2)); y = q.top - R.top - m - h - 14; s.style.setProperty('--punta', Math.max(18, Math.min(w - 18, q.left - R.left + q.width / 2 - x)) + 'px'); }
    else { const p = this.griglia.sopra.consiglio || this.u, G = this.griglia, [px, py] = G.schermo(p.x + .5, p.y + .5), angoli = [[10, 10], [campo.width - w - 60, 10], [10, campo.height - h - 10], [campo.width - w - 60, campo.height - h - 10]], lontano = ([a, b]) => Math.min(...[[px, py], G.schermo(this.u.x + .5, this.u.y + .5), ...this.b.unita.filter((c) => presente(c) && this.chi(c) === c).map((c) => G.schermo(c.x + .5, c.y + .5))].map(([i, j]) => Math.hypot(Math.max(a - i, 0, i - a - w), Math.max(b - j, 0, j - b - h)))), k = angoli.reduce((a, c) => (lontano(c) > lontano(a) + 8 ? c : a)); x = campo.left - R.left + k[0]; y = campo.top - R.top + k[1]; }
    s.style.left = x + 'px'; s.style.top = Math.max(6, y) + 'px';
  }
  /** Una schermata sola: sezioni, simboli, slot. Da qui si rifà anche la guida. */
  legenda() {
    if (this.ctx.inPausa()) return; const riga = (segno, nome, testo) => el('li', {}, segno && el('span', { class: 'campione', 'aria-hidden': 'true' }, segno), el('span', {}, el('b', {}, nome), ' ', testo)), pronta = this.mia && !this.occupata && this.b.fase === 'battaglia' && !this.tut;
    this.ctx.apri('Come si legge la plancia', el('div', { class: 'legenda' },
      el('section', {}, el('h3', {}, 'Le sezioni'), el('ul', {}, riga(null, 'Equipaggiamento.', 'Le armi che hai in mano e la tua Classe Armatura: chi ti attacca deve raggiungerla.'), riga(null, 'Azioni comuni.', 'Quelle che sanno fare tutti: correre, difendersi, spingere, afferrare, saltare, aiutare un compagno.'), riga(null, 'Incantesimi.', 'Una riga per livello. I trucchetti si usano quante volte vuoi.'), riga(null, 'Capacità.', 'Le mosse della tua classe.'), riga(null, 'Oggetti.', 'Quello che avete nella borsa.'))),
      el('section', {}, el('h3', {}, 'I simboli'), el('ul', {}, riga(el('i', { class: 'segno-azione' }), 'Azione.', 'Ne hai una per turno.'), riga(el('i', { class: 'segno-bonus' }), 'Azione bonus.', 'Una in più, solo per i comandi che hanno questo segno.'), riga(el('span', { class: 'cornice' }, icona('reazione', 'Reazione', 'comuni')), 'Reazione.', 'Parte da sola: colpisci chi si allontana da te o, se ti sei preparato, chi arriva.'), riga(el('i', { class: 'casella-azzurra' }), 'Casella azzurra.', 'Ci arrivi col movimento che ti resta.'), riga(el('i', { class: 'cerchio-bersaglio' }), 'Cerchio che pulsa.', 'È un bersaglio che puoi scegliere.'), riga(el('b', { class: 'conta-usi' }, '2'), 'Numero a destra.', 'Quante volte puoi ancora usarlo.'), riga(el('kbd', {}, '1'), 'Numero a sinistra.', 'Il tasto da premere al posto del clic.'), riga(el('i', { class: 'spento' }), 'Pulsante spento.', 'Adesso non si può usare. Passaci sopra e leggi perché.'))),
      el('section', {}, el('h3', {}, 'Gli slot'), el('ul', {}, riga(el('i', { class: 'segno-slot' }), 'Quadratino viola.', 'L’incantesimo consuma uno slot.'), riga(el('span', { class: 'slot' }, el('i', { class: 'pieno' }), el('i', {})), 'Pieni e vuoti.', 'Quelli pieni li hai ancora, quelli vuoti li hai spesi.')), el('p', {}, 'Gli slot sono la tua riserva di magia. Tornano dopo un riposo lungo, quindi non sprecarli.')),
      el('div', { class: 'riga' }, el('button', { type: 'button', class: 'pri', onclick: () => { this.ctx.chiudi(); if (pronta) this.iniziaLezione(); else this.vuoleGuida = true; } }, pronta ? 'Rifai la guida del turno' : 'Fammi la guida al prossimo turno'))), { classe: 'larga' });
  }

  finita() { this.radice.classList.add('finito');
    this.finisceLezione();
    const s = this.parti.fine; if (!s.hidden) return; const e = this.b.esito, seg = this.b.segni, [t, d] = { vinta: ['Lo scontro è finito', 'Restate in piedi voi.'], persa: ['Siete a terra', 'Il rumore si allontana, poi più niente.'], uscita: ['Fuori', 'Tornate verso la luce.'], ...FINI }[e] || ['Avete trovato qualcosa', this.b.log.at(-1) || ''], extra = [seg.salve && `${this.b.piazza_chiusa ? 'Vicini salvi' : 'Vicini messi in salvo'}: ${seg.salve}.`, seg.ferite && `Vicini feriti: ${seg.ferite}.`, seg.morti && `Vicini morti: ${seg.morti}.`].filter(Boolean);
    const vai = el('button', { type: 'button', class: 'pri', onclick: () => { vai.disabled = true; this.ctx.mossa({ t: 'chiudi_battaglia' }); } }, 'Continua'); s.replaceChildren(el('h2', {}, t), el('p', {}, d), ...extra.map((x) => el('p', {}, x)), vai); s.hidden = false; vai.focus({ preventScroll: true });
  }
}
