// Le scene da esplorare: il luogo visto dall’alto, le persone come pedine. Si sceglie da chi andare andandoci.
// Ogni pedina è una scelta della storia (`i`, la sua posizione nel nodo; `a`, dove porta: li confronta prove/pagina.mjs). Una scelta senza pedina resta scritta sotto.
import { BORDO, terreno } from './pianta.js';
import { calmo, el, faccia, volto } from './griglia.js';

const PIAZZA = [
  '######..########..######',
  '#......................#',
  '#..BBB..........BBB....#',
  '#......................#',
  '.......%...............#',
  '..........FFF.....B.....',
  '#.........FFF.....B.....',
  '#.........FFF..........#',
  '#....................%.#',
  '#..BB..............BB..#',
  '#......................#',
  '#......%........%......#',
  '#......................#',
  '#######..######..#######',
];
/** La gomena arrotolata, vuota, dove dormiva il gatto. */
const GOMENA = `<svg viewBox="0 0 40 30" aria-hidden="true" style="display:block;width:100%"><g fill="#b98d54" stroke="#35271a" stroke-width="1.6">${[21, 17, 13].map((y) => `<ellipse cx="20" cy="${y}" rx="18" ry="7.5"/>`).join('')}<ellipse cx="20" cy="12.5" rx="10.5" ry="4" fill="#6b4a26"/></g><path d="M5 23l4 3M12 26l4 2.5M20 27l4 1.5M28 25.5l3.5 1M4 15l3 3.5M34 15l-2.5 4" stroke="#35271a" stroke-width="1.1" fill="none"/></svg>`;
export const SCENE = {
  mercato: {
    celle: PIAZZA, da: [3.6, 4.2],
    pedine: [
      { i: 0, a: 'tessa', img: 'tessa', nome: 'Tessa', chi: 'Donna con la rete', x: 9, y: 8.6 },
      { i: 1, a: 'bastiano', img: 'bastiano', nome: 'Bastiano', chi: 'L’oste e i suoi bicchieri', x: 16.6, y: 3.4 },
      { i: 2, a: 'pere', img: 'bambina', nome: 'I bambini', chi: 'Bambini sporchi di calce', x: 4, y: 11, salta: true },
      { i: 3, a: 'tea_piazza', img: 'tea', nome: 'Tea', chi: 'Donna con due brocche', x: 14.6, y: 9, giro: [[14.6, 9], [18.4, 7.8]] },
      { i: 4, a: 'incontro_fenwald', img: 'fenwald', nome: 'Fenwald', chi: 'Vecchio gnomo alla porta', x: 1.6, y: 7.2, id: 'fenwald' },
      { i: 5, a: 'incontro_sera', img: 'sera', nome: 'Sera', chi: 'Donna col sole ricamato', x: 8.6, y: 2.4, giro: [[8.6, 2.4], [11.6, 2.4]], id: 'sera' },
      { i: 6, a: 'incontro_pizzik', img: 'pizzik', nome: 'Pizzik', chi: 'Goblin coi bussolotti', x: 20.4, y: 11.2, salta: true, id: 'pizzik' },
      { i: 7, a: 'incontro_hilde', img: 'hilde', nome: 'Hilde', chi: 'Nana e mulattiere', x: 21, y: 3.6, id: 'hilde' },
      { i: 8, a: 'incontro_renzo', img: 'renzo', nome: 'Renzo', chi: 'Uomo con lo stufato', x: 21, y: 3.6, id: 'renzo' },
      { i: 9, a: 'incontro_kaelos', img: 'kaelos', nome: 'Kaelos', chi: 'Dragonide col contratto', x: 11, y: 11.4, id: 'kaelos' },
      { i: 10, a: 'rintocco', nome: 'La fontana', chi: 'Mi siedo alla fontana', x: 11, y: 6, luogo: true },
      { i: 11, a: 'fe_stoppini', img: 'contadina', nome: 'La pescivendola', chi: 'Donna con la lampada', x: 6.4, y: 5.6 },
    ],
    // fanno piazza e basta: non si cliccano
    folla: [
      { img: 'gatto', x: 16.9, y: 11, largo: 1.3, quando: (st) => (st.giri || 0) < 3, via: GOMENA }, // al terzo giro la storia dice che non c’è più: resta la gomena { img: 'mulo', x: 22, y: 5.6, se: 7, largo: 2.3 }, { img: 'cane', x: 6, y: 10.2, largo: 1.6 },
      { img: 'fornaia', x: 3.9, y: 1 }, { img: 'pellegrino', giro: [[1, 4.4], [14, 4], [22, 5]], tempo: 46 }, { img: 'facchino', giro: [[16, 12], [14.4, 11], [8, 9.9], [1, 4.6]], tempo: 38 },
    ],
  },
};
/** La scena da esplorare di questa vista, se c’è almeno una persona da cui andare. */
export const scenaDi = (v) => { const s = SCENE[v.nodo]; return s && v.opzioni.some((o) => s.pedine.some((p) => p.i === o.i)) ? s : null; };

/* ---------- la strada ---------- */
/** Da un punto a un altro girando attorno a muri, banchi e fontana. Ci si ferma accanto a chi si va a trovare. */
export function strada(celle, da, a, accanto = 1.7) {
  const W = celle[0].length, H = celle.length, k = (x, y) => y * W + x, chiuso = (x, y) => x < 0 || y < 0 || x >= W || y >= H || /[#BFOT]/.test(celle[y][x]), q = ([x, y]) => [Math.max(0, Math.min(W - 1, Math.round(x))), Math.max(0, Math.min(H - 1, Math.round(y)))];
  const [sx, sy] = q(da), dista = (x, y) => Math.hypot(x - a[0], y - a[1]), costo = new Map([[k(sx, sy), 0]]), prima = new Map(), fila = [[0, sx, sy]]; let meglio = [sx, sy];
  while (fila.length) {
    fila.sort((p, r) => p[0] - r[0]); const [c, x, y] = fila.shift(); if (c > costo.get(k(x, y))) continue; if (dista(x, y) < dista(...meglio)) meglio = [x, y]; if (dista(x, y) <= accanto) { meglio = [x, y]; break; }
    for (let i = -1; i < 2; i++) for (let j = -1; j < 2; j++) { const X = x + i, Y = y + j, n = c + Math.hypot(i, j); if ((!i && !j) || chiuso(X, Y) || (i && j && (chiuso(X, y) || chiuso(x, Y))) || n >= (costo.get(k(X, Y)) ?? Infinity)) continue; costo.set(k(X, Y), n); prima.set(k(X, Y), [x, y]); fila.push([n, X, Y]); }
  }
  const l = []; for (let c = meglio; c; c = prima.get(k(...c))) l.unshift(c); l[0] = da; return l;
}

/* ---------- la scena ---------- */
/**
 * @param {Object} s scena di SCENE  @param {Object} v vista del server
 * @param {{io:Object, compagni:Object[], visti:string[], testo:Node, voce:Node, scegli:(i:number)=>void, avvisa:(t:string)=>void, nota:(o:Object)=>Node}} g `visti`: i nodi già passati, in ordine.
 */
export function esplora(s, v, g) {
  const W = s.celle[0].length, H = s.celle.length, sx = (x) => ((x + 0.5 + BORDO) / (W + 2 * BORDO)) * 100 + '%', sy = (y) => ((y + 0.5 + BORDO) / (H + 2 * BORDO)) * 100 + '%', fermo = calmo();
  const metti = (e, x, y) => { e.style.left = sx(x); e.style.top = sy(y); }, tappe = (l) => l.map(([x, y]) => ({ left: sx(x), top: sy(y) })), lunga = (l) => l.slice(1).reduce((t, p, i) => t + Math.hypot(p[0] - l[i][0], p[1] - l[i][1]), 0);
  /** Lungo una strada, a passo costante. */
  const cammina = (e, l, ms, altro) => { const tot = lunga(l) || 1; let fatta = 0; return e.animate(tappe(l).map((t, i) => { if (i) fatta += Math.hypot(l[i][0] - l[i - 1][0], l[i][1] - l[i - 1][1]); return { ...t, offset: Math.min(1, fatta / tot) }; }), { duration: ms, ...altro }); };
  const campo = el('div', { class: 'campo' }), riga = el('p', { class: 'cosa-faccio' }), suoi = new Set(g.compagni.map((p) => p.id));
  campo.innerHTML = `<svg class="terra" viewBox="${-BORDO} ${-BORDO} ${W + 2 * BORDO} ${H + 2 * BORDO}" aria-hidden="true">${terreno(s.celle)}<polyline class="via" points=""/></svg>`; const via = campo.querySelector('.via');

  const ultima = [...g.visti].reverse().map((n) => s.pedine.find((p) => p.a === n)).find(Boolean), parto = ultima && !ultima.luogo ? strada(s.celle, s.da, [ultima.x, ultima.y]).at(-1) : s.da;
  let qui = parto, corsa = null, andato = false;

  for (const f of s.folla || []) { if (f.se !== undefined && !v.opzioni.some((o) => o.i === f.se)) continue; const manca = f.quando && !f.quando(g.variabili || {}); if (manca && !f.via) continue; const e = manca ? el('div', { class: 'bestia', style: `--w:${f.largo}`, 'data-manca': f.img }) : f.largo ? el('img', { class: 'bestia', src: `img/sagome/${f.img}.avif`, alt: '', style: `--w:${f.largo}` }) : el('div', { class: 'passante', 'aria-hidden': 'true' }, faccia(f.img, '')); if (manca) e.innerHTML = f.via; metti(e, ...(f.giro?.[0] || [f.x, f.y])); campo.append(e); if (f.giro && !fermo) cammina(e, f.giro, f.tempo * 1000, { iterations: Infinity, direction: 'alternate', easing: 'linear', delay: -f.tempo * 300 }); }

  const mostra = (o) => { riga.textContent = o ? o.testo : ''; riga.classList.toggle('vuota', !o); if (!o) riga.textContent = innerWidth <= 700 ? 'Trascina la piazza e tocca chi vuoi raggiungere.' : 'Scegli da chi andare.'; const c = o && g.colpa(o); if (c) riga.append(c); };
  const traccia = (l) => via.setAttribute('points', l ? l.map(([x, y]) => `${x + 0.5},${y + 0.5}`).join(' ') : '');
  const lista = el('ol', { class: 'scelte esplorabili', 'aria-label': 'Da chi vai' }), restano = [];
  for (const o of v.opzioni) {
    const p = s.pedine.find((x) => x.i === o.i), n = lista.childElementCount + 1; if (!p) { restano.push(o); continue; }
    const noto = g.visti.includes(p.a), arriva = () => strada(s.celle, qui, [p.x, p.y], p.luogo ? 2.3 : 1.7), b = el('button', { type: 'button', class: 'scelta pedina' + (p.luogo ? ' luogo' : '') + (o.chiusa ? ' chiusa' : ''), 'aria-label': o.testo, 'aria-disabled': o.chiusa ? 'true' : null, onclick: () => (o.chiusa ? g.avvisa(o.chiusa) : vado(o, arriva(), li)) },
      p.luogo ? el('span', { class: 'goccia', 'aria-hidden': 'true' }) : el('span', { class: 'tondo', 'aria-hidden': 'true' }, faccia(p.img, p.nome)), el('kbd', {}, n < 10 ? n : '·'), el('span', { class: 'cosa' }, noto || p.luogo ? (p.luogo ? p.chi : p.nome) : p.chi));
    const li = el('li', { class: p.salta && !fermo ? 'salta' : '' }, b); metti(li, p.x, p.y); let anda = null; if (p.giro && !fermo) anda = cammina(li, p.giro, lunga(p.giro) * 2600, { iterations: Infinity, direction: 'alternate', easing: 'ease-in-out' });
    const sopra = () => { if (andato) return; anda?.pause(); mostra(o); traccia(arriva()); }, via_ = () => { if (andato) return; anda?.play(); mostra(null); traccia(null); };
    b.onpointerenter = b.onfocus = sopra; b.onpointerleave = b.onblur = via_; lista.append(li);
  }
  // chi si è già incontrato resta in piazza, se non viene con te
  for (const p of s.pedine) if (!p.luogo && !suoi.has(p.id) && g.visti.includes(p.a) && !v.opzioni.some((o) => o.i === p.i)) { const e = el('div', { class: 'passante noto', 'aria-hidden': 'true' }, faccia(p.img, ''), el('span', {}, p.nome)); metti(e, p.x, p.y); campo.append(e); }

  const io = el('div', { class: 'io-pedina', 'aria-hidden': 'true' }, el('span', { class: 'tondo' }, faccia(volto(g.io), g.io.nome))), dietro = g.compagni.slice(0, 4).map((p) => el('div', { class: 'passante mio', 'aria-hidden': 'true' }, faccia(volto(p), p.nome)));
  const intorno = [[-1.5, 0.7], [-1.3, -0.9], [0.2, 1.6], [-2.6, 0]]; metti(io, ...qui); dietro.forEach((e, k) => metti(e, qui[0] + intorno[k][0], qui[1] + intorno[k][1])); campo.append(...dietro, lista, io);
  /** Sul telefono la pianta è più larga dello schermo: scorre col dito e segue chi cammina. */
  const segui = ([x], piano = true) => { const m = campo.parentElement; if (m && m.scrollWidth > m.clientWidth + 2) m.scrollTo({ left: ((x + 0.5 + BORDO) / (W + 2 * BORDO)) * m.scrollWidth - m.clientWidth / 2, behavior: piano && !fermo ? 'smooth' : 'auto' }); };
  /** La pedina va; un secondo clic la fa arrivare subito. */
  function muovi(l) {
    corsa?.cancel(); const fine = l.at(-1), ms = fermo ? 0 : Math.min(1500, 160 + lunga(l) * 130); qui = fine; segui(fine); metti(io, ...fine); dietro.forEach((e, k) => metti(e, fine[0] + intorno[k][0], fine[1] + intorno[k][1])); if (!ms) return Promise.resolve();
    io.classList.add('cammina'); corsa = cammina(io, l, ms, { easing: 'linear' }); dietro.forEach((e, k) => cammina(e, l.map(([x, y]) => [x + intorno[k][0], y + intorno[k][1]]), ms, { delay: 90 * (k + 1), fill: 'backwards' })); const mia = corsa; return mia.finished.catch(() => {}).then(() => { if (corsa === mia) io.classList.remove('cammina'); });
  }
  async function vado(o, l, li) {
    if (andato) { corsa?.finish(); return; } andato = true; mostra(o); traccia(l); for (const a of li.getAnimations()) a.pause(); campo.classList.add('andato'); li.classList.add('meta'); await muovi(l); if (campo.isConnected) g.scegli(o.i);
  }
  // un clic per terra: ci si sposta e basta
  campo.addEventListener('click', (e) => { e.stopPropagation(); if (andato) return void corsa?.finish(); if (e.target.closest('button')) return; const r = campo.getBoundingClientRect(); muovi(strada(s.celle, qui, [((e.clientX - r.left) / r.width) * (W + 2 * BORDO) - BORDO - 0.5, ((e.clientY - r.top) / r.height) * (H + 2 * BORDO) - BORDO - 0.5], 0.5)); });
  mostra(null); const mappa = el('div', { class: 'mappa' }, campo); requestAnimationFrame(() => segui(qui, false));
  return el('div', { class: 'scena esplora' }, el('div', { class: 'cornice-campo' }, mappa, g.voce), el('section', { class: 'carta' }, g.testo, riga, restano.length > 0 && el('div', { class: 'altre' }, restano.map((o) => el('button', { type: 'button', class: 'scelta', 'aria-disabled': o.chiusa ? 'true' : null, onclick: () => (o.chiusa ? g.avvisa(o.chiusa) : g.scegli(o.i)) }, el('span', { class: 'cosa' }, o.testo), g.nota(o), g.colpa(o))))));
}
