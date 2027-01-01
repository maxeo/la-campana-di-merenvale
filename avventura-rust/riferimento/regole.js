// Griglia, visione e battaglia. agisci(b, azione) non tocca lo stato ricevuto: ne restituisce uno nuovo, con gli eventi da mostrare in b.ev.
import { ARMI, MAGIE, CREATURE, mod, competenza, bonusTs, bonusAbilita, NOMI_CAR } from './schede.js';

/* ---------- dadi: lo stato del generatore sta nel salvataggio ---------- */
export function caso(r) { r.s = (r.s + 0x6d2b79f5) | 0; let t = Math.imul(r.s ^ (r.s >>> 15), 1 | r.s); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; }
export const dado = (r, n) => 1 + Math.floor(caso(r) * n);
export function tiraDadi(r, f, critico) { const m = /^(\d+)d(\d+)([+-]\d+)?$/.exec(f), v = []; for (let i = 0; i < +m[1] * (critico ? 2 : 1); i++) v.push(dado(r, +m[2])); return { v, tot: Math.max(0, v.reduce((a, b) => a + b, 0) + +(m[3] || 0)) }; }
/** d20 con vantaggio (1), svantaggio (-1) o liscio (0). */
export function d20(r, v = 0) { const a = dado(r, 20); if (!v) return { n: a, v: [a] }; const b = dado(r, 20); return { n: v > 0 ? Math.max(a, b) : Math.min(a, b), v: [a, b] }; }

/* ---------- mappa ---------- */
const MURO = new Set(['#', '+', 'O']), SOLIDO = new Set(['#', '+', 'O', 'F', 'B', 'T']), DIFFICILE = new Set(['~', '%']);
// Tutto ciò che dipende solo dalla forma della mappa si calcola una volta: muri, linee di vista, distanze. Chi cambia una casella deve creare un nuovo b.celle.
const forme = new WeakMap(), perForma = new Map();
function forma(b) {
  let m = forme.get(b.celle); if (m) return m; const k = b.celle.join('/'); m = perForma.get(k);
  if (!m) { if (perForma.size > 12) perForma.clear(); const w = b.celle[0].length, l = [...b.celle.join('')], f = (S) => Uint8Array.from(l, (c) => S.has(c)); m = { w, h: b.celle.length, muri: f(MURO), solidi: f(SOLIDO), lente: f(DIFFICILE), viste: [], campi: new Map() }; perForma.set(k, m); }
  forme.set(b.celle, m); return m;
}
const dentro = (b, x, y) => x >= 0 && y >= 0 && x < b.w && y < b.h;
export const cella = (b, x, y) => (dentro(b, x, y) ? b.celle[y][x] : '#');
export const blocca = (b, x, y) => !dentro(b, x, y) || forma(b).solidi[y * b.w + x] === 1;
const opaca = (b, x, y) => !dentro(b, x, y) || forma(b).muri[y * b.w + x] === 1, lenta = (b, x, y) => forma(b).lente[y * b.w + x] === 1;
export const dist = (a, c) => Math.max(Math.abs(a.x - c.x), Math.abs(a.y - c.y));
function libero(b, x0, y0, x1, y1) { // segmento fra due punti in coordinate di casella, una casella alla volta; quelle degli estremi non contano
  const { muri, w } = forma(b), ax = Math.floor(x1), ay = Math.floor(y1), dx = x1 - x0, dy = y1 - y0, sx = Math.sign(dx), sy = Math.sign(dy), px = sx ? 1 / Math.abs(dx) : Infinity, py = sy ? 1 / Math.abs(dy) : Infinity;
  let x = Math.floor(x0), y = Math.floor(y0), tx = sx ? (sx > 0 ? x + 1 - x0 : x0 - x) * px : Infinity, ty = sy ? (sy > 0 ? y + 1 - y0 : y0 - y) * py : Infinity;
  while (x !== ax || y !== ay) {
    if (Math.min(tx, ty) > 1) return true;
    if (Math.abs(tx - ty) < 1e-6) { if (muri[y * w + x + sx] && muri[(y + sy) * w + x]) return false; x += sx; y += sy; tx += px; ty += py; } // non si passa fra due spigoli
    else if (tx < ty) { x += sx; tx += px; } else { y += sy; ty += py; }
    if ((x !== ax || y !== ay) && muri[y * w + x]) return false;
  }
  return true;
}
const PUNTI = [[0.5, 0.5], [0.15, 0.15], [0.85, 0.15], [0.15, 0.85], [0.85, 0.85]];
export function inVista(b, a, c) {
  if (!dentro(b, a.x, a.y) || !dentro(b, c.x, c.y)) return false;
  const t = (forma(b).viste[a.y * b.w + a.x] ??= new Uint8Array(b.w * b.h)), k = c.y * b.w + c.x; // 0 da calcolare, 1 no, 2 sì
  if (!t[k]) t[k] = PUNTI.some(([p, q]) => libero(b, a.x + 0.5, a.y + 0.5, c.x + p, c.y + q)) ? 2 : 1; return t[k] === 2;
}
/** 2 luce piena, 1 fioca, 0 buio */
export function luce(b, x, y) {
  if (!b.buio) return 2; let l = 0;
  for (const f of [...b.luci, ...b.unita.filter((u) => u.lume && u.pf > 0).map((u) => ({ x: u.x, y: u.y, r: u.lume }))]) { const d = dist(f, { x, y }); if (d <= f.r * 2 && inVista(b, f, { x, y })) l = Math.max(l, d <= f.r ? 2 : 1); }
  return l;
}
export function vede(b, u, c, chiaro = luce(b, c.x, c.y)) { return u.pf > 0 && !u.cond?.dorme && (chiaro > 0 || dist(u, c) <= (u.scuro || 0)) && inVista(b, u, c); }
/** Aggiorna ciò che la squadra vede ora (b.ora) e ciò che ha già visto (b.visti). */
export function aggiornaVista(b) {
  const g = b.unita.filter((u) => u.lato === 'g' && u.pf > 0 && !u.via && !u.cond?.dorme); b.ora = {};
  for (let y = 0; y < b.h; y++) for (let x = 0; x < b.w; x++) { const c = { x, y }; if (b.buio) { const l = luce(b, x, y); if (g.some((u) => vede(b, u, c, l))) { b.ora[x + ',' + y] = l || 1; b.visti[x + ',' + y] = 1; } } else if (g.some((u) => inVista(b, u, c))) { b.ora[x + ',' + y] = 2; b.visti[x + ',' + y] = 1; } }
  return b;
}
/** Gli eroi del gruppo (al massimo 8). Alleati ed evocazioni stanno dalla stessa parte ma hanno `tipo`: a 0 punti ferita sono morti e basta. */
export const eroe = (u) => u.lato === 'g' && !u.tipo;
const occupa = (u) => !u.via && (u.pf > 0 || eroe(u));
export const chiE = (b, x, y) => b.unita.find((u) => u.x === x && u.y === y && occupa(u));
const vivo = (u) => !u.via && u.pf > 0;
export const nemici = (b, u) => b.unita.filter((v) => vivo(v) && v.lato !== u.lato && v.lato !== 'c');
/** Caselle raggiungibili: {"x,y": {c: costo, da: chiave precedente}}. A parità di costo la strada è la più dritta: meno diagonali (l), poi la più vicina alla retta (s). */
export function raggiungibili(b, u, max) {
  const chi = new Map(); for (const v of b.unita) if (v !== u && occupa(v)) chi.set(v.y * b.w + v.x, v);
  const t = { [u.x + ',' + u.y]: { c: 0, da: null } }, dritta = { [u.x + ',' + u.y]: { l: 0, s: 0 } }, file = [[[u.x, u.y]]]; // file[c]: caselle da visitare al costo c
  for (let c = 0; c < file.length; c++) for (const [x, y] of file[c] || []) {
    const qui = x + ',' + y; if (t[qui].c < c) continue;
    for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) {
      if (!dx && !dy) continue; const nx = x + dx, ny = y + dy; if (blocca(b, nx, ny) || (dx && dy && (blocca(b, nx, y) || blocca(b, x, ny)))) continue;
      const o = chi.get(ny * b.w + nx); if (o && o.lato !== u.lato && o.pf > 0) continue;
      const n = c + (lenta(b, nx, ny) ? 2 : 1), k = nx + ',' + ny; if (n > max || (t[k] && t[k].c < n)) continue; const l = dritta[qui].l + (dx && dy ? 7 : 5), s = Math.abs((nx - u.x) * (y - u.y) - (ny - u.y) * (x - u.x)), d = dritta[k];
      if (t[k]?.c === n) { if (l < d.l || (l === d.l && s < d.s)) { t[k].da = qui; dritta[k] = { l, s }; } continue; } dritta[k] = { l, s }; t[k] = o ? { c: n, da: qui, pieno: true } : { c: n, da: qui }; (file[n] ??= []).push([nx, ny]);
    }
  }
  return t;
}
/** Le n caselle libere più vicine a (x, y), anche in mezzo alla folla. */
function postiLiberi(b, x, y, n) {
  const presi = new Set(b.unita.filter(occupa).map((u) => u.y * b.w + u.x)), visti = new Set([y * b.w + x]), coda = [[x, y]], l = [];
  for (const [cx, cy] of coda) { if (!blocca(b, cx, cy) && !presi.has(cy * b.w + cx) && l.push([cx, cy]) >= n) break; for (const [dx, dy] of [[1, 0], [0, 1], [-1, 0], [0, -1], [1, 1], [-1, 1], [1, -1], [-1, -1]]) { const X = cx + dx, Y = cy + dy, k = Y * b.w + X; if (!dentro(b, X, Y) || visti.has(k) || (blocca(b, X, Y) && !blocca(b, cx, cy))) continue; visti.add(k); coda.push([X, Y]); } }
  return l;
}
export const postoLibero = (b, x, y) => postiLiberi(b, x, y, 1)[0] || null;
/** Quanto costa arrivare a p da ogni casella, contando solo il terreno: una mappa sola per tutto il branco. */
function campo(b, p) {
  const m = forma(b), k0 = p.y * b.w + p.x; let t = m.campi.get(k0); if (t) return t; if (m.campi.size > 400) m.campi.clear(); t = new Uint16Array(b.w * b.h).fill(65535); t[k0] = 0; const file = [[k0]];
  for (let c = 0; c < file.length; c++) for (const k of file[c] || []) { if (t[k] < c) continue; const x = k % b.w, y = (k - x) / b.w; for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) { const X = x + dx, Y = y + dy, q = Y * b.w + X; if ((!dx && !dy) || blocca(b, X, Y) || (dx && dy && (blocca(b, X, y) || blocca(b, x, Y)))) continue; const n = c + (m.lente[k] ? 2 : 1); if (n < t[q]) { t[q] = n; (file[n] ??= []).push(q); } } }
  m.campi.set(k0, t); return t;
}
export function percorso(t, k) { const p = []; while (k && t[k]) { p.unshift(k.split(',').map(Number)); k = t[k].da; } return p; }

/* ---------- preparazione ---------- */
/** def: {celle:[righe], buio, luci, gruppo:[[x,y]...], nemici:[{tipo,x,y,...}], cose:[{id,tipo,x,y}], esplora} */
export function nuovaBattaglia(def, gruppo, rng, opz = {}) {
  const b = { id: def.id, w: def.celle[0].length, h: def.celle.length, celle: def.celle.map((r) => r), buio: !!def.buio, luci: def.luci || [], cose: structuredClone(def.cose || []), rng, visti: {}, ora: {}, unita: [], log: [], ev: [], round: 0, fase: 'esplora', esito: null, segni: {}, arrivi: structuredClone(def.arrivi || []), rete: !!def.rete, esplorazione: !!def.esplora, uscita: def.uscita || null, pozioni: opz.pozioni || 0 };
  gruppo.forEach((p, i) => { const [x, y] = postoLibero(b, ...(def.gruppo[i] || def.gruppo[0])); b.unita.push({ ...structuredClone(p), lato: 'g', x, y, auto: opz.auto?.(p.id) ?? i > 0, cond: {} }); });
  if (def.lume && b.unita[0]) b.unita[0].lume = def.lume; // chi guida porta la lanterna
  for (const n of def.nemici || []) schiera(b, n);
  for (const n of def.alleati || []) schiera(b, { ...n, lato: 'g' });
  for (const c of def.civili || []) b.unita.push({ id: c.id, nome: c.nome, lato: 'c', x: c.x, y: c.y, pf: 1, pfMax: 1, ca: 10, car: {}, cond: {}, vel: 0, img: c.img });
  aggiornaVista(b); if (!def.esplora) inizia(b); return b;
}
/** Rientra in una mappa già esplorata: restano porte aperte, cose usate, nemici e caselle viste; cambia solo la squadra. */
export function rientra(vecchia, def, gruppo, rng, opz = {}) {
  const b = nuovaBattaglia({ ...def, nemici: [], alleati: [], civili: [], esplora: true }, gruppo, rng, opz);
  for (const k of ['celle', 'luci', 'cose', 'segni', 'visti', 'arrivi', 'rete']) b[k] = structuredClone(vecchia[k]);
  b.unita.push(...structuredClone(vecchia.unita.filter((u) => u.lato !== 'g')).map((u) => { delete u.az; if (u.lato === 'n') { u.cond = {}; u.sveglio = false; } return u; })); for (const n of def.alleati || []) schiera(b, { ...n, lato: 'g' }); // dopo i vecchi, o ne prenderebbero l'id
  for (const c of b.cose) if (c.finisce) c.fatto = false; return aggiornaVista(b);
}
function creatura(b, n) { const c = structuredClone(CREATURE[n.tipo]); let k = b.unita.filter((u) => u.tipo === n.tipo).length + 1; while (!n.id && trova(b, n.tipo + k)) k++; // dopo un rientro il numero può essere già preso
  return { ...c, id: n.id || n.tipo + k, tipo: n.tipo, nome: c.nome + (n.solo ? '' : ' ' + k), lato: n.lato || 'n', x: n.x, y: n.y, pf: c.pfMax, cond: {}, gruppo: n.gruppo, sveglio: n.sveglio !== false, branca: [n.lato || 'n', n.tipo, n.gruppo || ''].join(':'), ...(n.lato === 'g' ? { auto: n.auto !== false, evocato: n.di } : {}) }; }
/** Mette in campo n.n creature uguali (una se manca) attorno a (x, y). Chi non trova posto resta fuori. */
function schiera(b, n) { return postiLiberi(b, n.x, n.y, n.n || 1).map(([x, y]) => { const u = creatura(b, { ...n, x, y, id: n.n > 1 ? undefined : n.id }); b.unita.push(u); return u; }); }
/** Fa arrivare creature a battaglia in corso. o: {tipo, n, x, y, lato, di, gruppo}. Tirano un'iniziativa sola e agiscono dal loro posto nell'ordine. Cambia b. */
export function evoca(b, o) {
  const di = o.di && trova(b, o.di), l = schiera(b, { lato: 'g', x: di?.x, y: di?.y, gruppo: 'ev' + b.unita.length, ...o }); if (!l.length) return l;
  if (b.fase === 'battaglia') inOrdine(b, l); for (const u of l) b.ev.push({ t: 'arriva', id: u.id }); return l;
}
/** Inserisce i nuovi arrivati nell'ordine senza spostare il turno di chi sta agendo. */
function inOrdine(b, nuovi) { const ora = b.ordine[b.t]; tiraTutti(b, nuovi); b.ordine.push(...nuovi.map((u) => u.id)); b.ordine = b.ordine.map((i) => trova(b, i)).sort(perIniziativa).map((u) => u.id); b.t = b.ordine.indexOf(ora); }
const tiraIniziativa = (b, u) => { u.ini = d20(b.rng).n + mod(u.car.des); u.spareggio = mod(u.car.des) + (u.lato === 'g' ? 0.5 : 0); };
// Le creature uguali dello stesso branco tirano una volta sola, come nel manuale: agiscono di fila.
const tiraTutti = (b, l) => { const fatte = {}; for (const u of l) { const f = u.branca && fatte[u.branca]; if (f) { u.ini = f.ini; u.spareggio = f.spareggio; } else { tiraIniziativa(b, u); if (u.branca) fatte[u.branca] = u; } } };
const perIniziativa = (a, c) => c.ini - a.ini || c.spareggio - a.spareggio || ((a.branca || '') < (c.branca || '') ? -1 : (a.branca || '') > (c.branca || '') ? 1 : 0);
export function inizia(b) {
  b.fase = 'battaglia'; b.round = 1;
  tiraTutti(b, b.unita.filter((u) => u.lato !== 'c' && (u.lato === 'g' || u.sveglio)));
  b.ordine = b.unita.filter((u) => u.lato !== 'c' && !u.via && (u.lato === 'g' || u.sveglio)).sort(perIniziativa).map((u) => u.id); b.t = 0;
  const righe = new Map(); for (const i of b.ordine) { const u = trova(b, i), k = u.branca || u.id, q = righe.get(k); if (q) q.n++; else righe.set(k, { u, n: 1 }); }
  scrivi(b, 'Iniziativa: ' + [...righe.values()].map(({ u, n }) => `${n > 1 ? `${CREATURE[u.tipo].nome} ×${n}` : u.nome} ${u.ini}`).join(', ') + '.'); inizioTurno(b); return b;
}
export const trova = (b, id) => b.unita.find((u) => u.id === id);
export const attivo = (b) => (b.fase === 'battaglia' ? trova(b, b.ordine[b.t]) : null);
const scrivi = (b, t) => { b.log.push(t); b.ev.push({ t: 'testo', testo: t }); };

/* ---------- turni ---------- */
function inizioTurno(b) {
  const u = attivo(b); for (const v of b.unita) if (v.az) v.az.furtivo = true; /* il furtivo vale una volta per turno, anche in quello degli altri */ u.az = { mov: Math.max(0, u.vel - (u.cond.lento ? 2 : 0)), azione: 1, bonus: 1, attacchi: 0, furtivo: true }; u.reaz = 1; delete u.cond.schiva; delete u.cond.disimpegno;
  for (const v of b.unita) if (v.cond.lento === u.id) delete v.cond.lento;
  for (const v of b.unita) if (v.cond.segnato?.di === u.id && v.cond.segnato.r < b.round) delete v.cond.segnato;
  b.ev.push({ t: 'turno', id: u.id });
  if (u.pf <= 0 && eroe(u) && !u.stabile && !u.morto) {
    const n = dado(b.rng, 20); u.morte ??= { ok: 0, no: 0 }; b.ev.push({ t: 'd20', id: u.id, n, nome: 'Tiro salvezza contro morte' });
    if (n === 20) { u.pf = 1; u.morte = null; scrivi(b, `${u.nome}: 20 naturale! Riapre gli occhi con 1 punto ferita.`); }
    else { if (n === 1) u.morte.no += 2; else if (n < 10) u.morte.no++; else u.morte.ok++; scrivi(b, `${u.nome}, tiro contro morte: ${n}. ${u.morte.ok} successi, ${Math.min(3, u.morte.no)} fallimenti.`); contaMorte(b, u); }
  }
}
function contaMorte(b, u) { if (u.morte.no >= 3) { u.morto = true; scrivi(b, `${u.nome} non respira più.`); } else if (u.morte.ok >= 3) { u.stabile = true; u.morte = null; scrivi(b, `${u.nome} è fuori pericolo, ma non può combattere.`); } }
function fineTurno(b) {
  for (let i = 0; i < b.ordine.length + 1; i++) {
    b.t++; if (b.t >= b.ordine.length) { b.t = 0; b.round++; arrivi(b); lanciaRete(b); }
    const u = attivo(b); if (!eroe(u) ? vivo(u) : !u.via && !u.morto && !u.stabile) { inizioTurno(b); if (u.pf > 0 && !u.cond.dorme) return; if (b.esito) return; if (u.cond.dorme && --u.cond.dorme <= 0) delete u.cond.dorme; }
  }
}
// I figli di Tessa aiutano una volta sola, se la squadra se la vede brutta.
function lanciaRete(b) {
  if (!b.rete || !b.unita.some((u) => u.lato === 'g' && u.pf <= u.pfMax / 2)) return;
  const g = b.unita.filter((u) => u.lato === 'g'), n = b.unita.filter((u) => u.lato === 'n' && vivo(u)).sort((a, c) => Math.min(...g.map((u) => dist(u, a))) - Math.min(...g.map((u) => dist(u, c))))[0]; if (!n) return;
  b.rete = false; b.segni.rete = 1; n.cond.trattenuto = true; b.ev.push({ t: 'rete', id: n.id }); scrivi(b, `Quattro ragazzi grandi e grossi tirano una rete su ${n.nome}. Per una volta prende qualcosa.`);
}
function arrivi(b) {
  for (const a of b.arrivi) if (!a.fatto && b.round >= a.round) { a.fatto = true; const l = schiera(b, a); if (!l.length) continue; inOrdine(b, l); scrivi(b, a.testo || (l.length > 1 ? `Arrivano ${l.length} creature: ${CREATURE[a.tipo].nome}.` : `Arriva ${l[0].nome}.`)); for (const u of l) b.ev.push({ t: 'arriva', id: u.id }); }
}
function controllaFine(b) {
  if (b.esito || b.fase !== 'battaglia') return;
  if (!b.unita.some((u) => u.lato === 'g' && u.pf > 0)) b.esito = 'persa';
  else if (!b.unita.some((u) => u.lato === 'n' && vivo(u) && u.sveglio) && b.arrivi.every((a) => a.fatto)) {
    if (!b.esplorazione) { b.esito = 'vinta'; return; }
    b.fase = 'esplora'; b.ev.push({ t: 'calma' }); scrivi(b, 'Torna la calma.');
    for (const u of b.unita) if (u.lato === 'g' && occupa(u)) { if (u.pf <= 0 && !u.morto) { u.pf = 1; u.morte = null; u.stabile = false; scrivi(b, `${u.nome} si rialza a fatica, con 1 punto ferita.`); } u.cond = u.cond.armata ? { armata: true } : {}; delete u.az; }
    aggiornaVista(b);
  }
}

/* ---------- colpire ---------- */
export function copertura(b, a, c) {
  let n = 0; for (const [p, q] of PUNTI.slice(1)) if (!libero(b, a.x + 0.5, a.y + 0.5, c.x + p, c.y + q)) n++;
  let v = n >= 3 ? 5 : n >= 1 ? 2 : 0;
  if (!v) { const k = Math.ceil(dist(a, c) * 4); for (let i = 1; i < k; i++) { const X = Math.floor(a.x + 0.5 + ((c.x - a.x) * i) / k), Y = Math.floor(a.y + 0.5 + ((c.y - a.y) * i) / k); if ((X === a.x && Y === a.y) || (X === c.x && Y === c.y)) continue; const o = chiE(b, X, Y); if ((o && o.pf > 0) || 'FBT'.includes(cella(b, X, Y))) { v = 2; break; } } }
  return v;
}
export function vantaggio(b, a, c, lontano, oltre) {
  const s = [], d = [];
  if (c.cond.dorme || c.pf <= 0) s.push('bersaglio inerme'); if (c.cond.trattenuto) s.push('bersaglio trattenuto'); if (c.cond.segnato) s.push('bersaglio segnato'); if (a.cond.nascosto) s.push('nascosto');
  if (a.branco && b.unita.some((u) => u !== a && u.lato === a.lato && vivo(u) && dist(u, c) <= 1)) s.push('branco');
  if (a.cond.trattenuto) d.push('trattenuto'); if (c.cond.schiva) d.push('il bersaglio schiva'); if (oltre) d.push('oltre la gittata');
  if (lontano && nemici(b, a).some((n) => dist(n, a) <= 1 && !n.cond.dorme)) d.push('nemico troppo vicino');
  if (!vede(b, c, a)) s.push('non ti vede'); if (!vede(b, a, c)) d.push('non lo vedi');
  return { v: s.length && d.length ? 0 : s.length ? 1 : d.length ? -1 : 0, s, d };
}
export const bonusAttacco = (u, arma) => (u.attacco ? u.attacco.col : mod(u.car[ARMI[arma].car]) + competenza(u));
const CD = (u) => 8 + competenza(u) + mod(u.car[u.incCar]);
export const probabilita = (bonus, ca, v) => { const p = Math.min(0.95, Math.max(0.05, (21 + bonus - ca) / 20)); return Math.round(100 * (v > 0 ? 1 - (1 - p) ** 2 : v < 0 ? p * p : p)); };
function ferisci(b, c, n, tipo, critico, di) {
  if (c.resiste?.includes(tipo)) n = Math.floor(n / 2);
  if (c.schivata && c.reaz > 0 && di && c.pf > 0 && tipo !== 'fuoco') { c.reaz = 0; n = Math.floor(n / 2); scrivi(b, `${c.nome} schiva all’ultimo: danni dimezzati.`); }
  if (c.lato === 'c') { c.via = true; c.ferita = true; b.segni.ferite = (b.segni.ferite || 0) + 1; b.ev.push({ t: 'danno', id: c.id, n }); scrivi(b, `${c.nome}: qualcuno resta a terra con un braccio rotto. I vicini lo trascinano via.`); return; }
  if (c.pf <= 0 && !eroe(c)) return;
  if (c.pf <= 0) { b.ev.push({ t: 'danno', id: c.id, n }); if (c.morto) return; if (n >= c.pfMax) { c.morto = true; scrivi(b, `${c.nome} non respira più.`); return; } c.stabile = false; c.morte ??= { ok: 0, no: 0 }; c.morte.no += critico ? 2 : 1; contaMorte(b, c); return; }
  if (c.lato === 'n' && !c.sveglio) sveglia(b, c);
  c.pf -= n; delete c.cond.dorme; b.ev.push({ t: 'danno', id: c.id, n });
  if (c.pf > 0) return;
  if (c.tenacia && tipo !== 'radioso' && !critico) { const t = d20(b.rng).n + bonusTs(c, 'cos'); if (t >= 5 + n) { c.pf = 1; scrivi(b, `${c.nome} dovrebbe cadere e non cade: Tenacia dei non morti.`); return; } }
  if (eroe(c)) { if (-c.pf >= c.pfMax) { c.morto = true; scrivi(b, `${c.nome} non respira più.`); } else { c.morte = { ok: 0, no: 0 }; c.stabile = false; scrivi(b, `${c.nome} cade a terra.`); } c.pf = 0; }
  else { c.pf = 0; b.ev.push({ t: 'cade', id: c.id }); scrivi(b, `${c.nome} è a terra e non si rialza.`); }
}
/** Chi viene colpito mentre non si era accorto di niente entra nello scontro, con il suo gruppo. */
function sveglia(b, c) { const nuovi = []; for (const v of b.unita) if (v.lato === 'n' && vivo(v) && !v.sveglio && (v === c || (c.gruppo && v.gruppo === c.gruppo))) { v.sveglio = true; if (b.fase === 'battaglia') { nuovi.push(v); } } if (nuovi.length) inOrdine(b, nuovi); }
function cura(b, c, n) { if (c.morto || (c.pf <= 0 && !eroe(c))) return; const prima = c.pf; c.pf = Math.min(c.pfMax, c.pf + n); c.morte = null; c.stabile = false; b.ev.push({ t: 'cura', id: c.id, n: c.pf - prima }); }
function attacca(b, a, c, { nome, bonus, dado: f, modDanno, tipo, lontano, oltre, arma, magia, reazione, piu, tipoPiu }) {
  const V = vantaggio(b, a, c, lontano, oltre), cop = lontano ? copertura(b, a, c) : 0, r = d20(b.rng, V.v), tot = r.n + bonus, vicino = dist(a, c) <= 1, inerme = (c.cond.dorme || c.pf <= 0) && vicino, crit = r.n === 20 || (inerme && r.n !== 1 && tot >= c.ca), ok = r.n !== 1 && (r.n === 20 || tot >= c.ca + cop);
  b.ev.push({ t: 'attacco', da: a.id, a: c.id, lontano, tipo }); b.ev.push({ t: 'd20', id: a.id, n: r.n, v: r.v, bonus, tot, contro: c.ca + cop, ok, nome });
  const perche = [...V.s.map((s) => s), ...V.d].join(', '); delete a.cond.nascosto; delete c.cond.segnato;
  if (!ok) { scrivi(b, `${a.nome}${reazione ? ', attacco di opportunità' : ''}, ${nome} su ${c.nome}: ${tot} contro ${c.ca + cop}. Mancato${perche ? ` (${perche})` : ''}.`); return false; }
  const d = tiraDadi(b.rng, f, crit); let n = Math.max(1, d.tot + (modDanno || 0)), agg = '';
  if (a.furtivo && arma?.agile && a.az?.furtivo !== false && (V.v > 0 || (V.v === 0 && b.unita.some((u) => u !== a && u.lato === a.lato && vivo(u) && dist(u, c) <= 1)))) { const x = tiraDadi(b.rng, a.furtivo + 'd6', crit).tot; n += x; if (a.az) a.az.furtivo = false; agg += `, ${x} di attacco furtivo`; }
  if (a.ris?.furia && c.grande && c.lato !== a.lato) { a.ris.furia = 0; n += a.liv; agg += `, ${a.liv} di furia dei piccoli`; }
  if (a.punizione && !lontano && a.punisci && (a.slot[1] || a.slot[2])) { const s = a.slot[1] ? 1 : 2; a.slot[s]--; const x = tiraDadi(b.rng, s + 1 + (c.nonMorto ? 1 : 0) + 'd8', crit).tot; n += x; agg += `, ${x} di punizione divina`; }
  scrivi(b, `${a.nome}${reazione ? ', attacco di opportunità' : ''}, ${nome} su ${c.nome}: ${tot} contro ${c.ca + cop}. ${crit ? 'Colpo critico! ' : ''}${n} danni${agg}${perche ? ` (${perche})` : ''}.`);
  ferisci(b, c, n, agg.includes('punizione') ? 'radioso' : tipo, crit, a);
  if (piu && c.lato !== 'c' && !(c.pf <= 0)) { const x = tiraDadi(b.rng, piu, crit).tot; scrivi(b, `L’${tipoPiu} brucia: altri ${x} danni.`); ferisci(b, c, x, tipoPiu, crit); }
  if (magia?.rallenta && c.pf > 0) c.cond.lento = a.id; if (magia?.segna && c.pf > 0) c.cond.segnato = { di: a.id, r: b.round };
  return true;
}
const attaccoDi = (u, id, c) => { if (u.attacco) return { ...u.attacco, bonus: u.attacco.col, modDanno: 0 }; const w = ARMI[id]; return { nome: w.nome.toLowerCase(), bonus: bonusAttacco(u, id), dado: w.dado, modDanno: mod(u.car[w.car]), tipo: w.tipo, arma: w, lontano: !!w.gittata, oltre: w.gittata && dist(u, c) > w.gittata[0] }; };
/** Le caselle coperte da un'area. Per il cubo conta la direzione dal lanciatore al punto. */
export function area(b, u, m, p) {
  const o = [];
  if (m.forma === 'sfera') { for (let y = 0; y < b.h; y++) for (let x = 0; x < b.w; x++) if (Math.hypot(x - p.x, y - p.y) <= m.raggio + 0.3 && !opaca(b, x, y) && inVista(b, p, { x, y })) o.push([x, y]); }
  else { const dx = Math.sign(p.x - u.x), dy = Math.sign(p.y - u.y); if (!dx && !dy) return o; const l = m.lato, h = (l - 1) / 2; for (let i = 0; i < l; i++) for (let j = -h; j <= h; j++) { const x = dx ? u.x + dx * (1 + i) : u.x + j, y = dx && dy ? u.y + dy * (1 + j + h) : dy ? u.y + dy * (1 + i) : u.y + j; if (!opaca(b, x, y) && inVista(b, u, { x, y })) o.push([x, y]); } }
  return o;
}
/** Perché un bersaglio non è valido, oppure '' */
export function impedimento(b, u, tipo, id, c) {
  if (tipo === 'arma') { const w = u.attacco || (u.armi.includes(id) && ARMI[id]), d = dist(u, c); if (!w) return 'Non ha quest’arma'; if (w.gittata ? d > w.gittata[1] : d > w.portata) return 'Troppo lontano'; if (!w.gittata && !u.cond.dorme && inVista(b, u, c)) return ''; /* in mischia si colpisce anche alla cieca, con svantaggio */ return vede(b, u, c) ? '' : 'Non lo vedi'; }
  const m = MAGIE[id]; if (m.gittata && dist(u, c) > m.gittata) return 'Troppo lontano'; return m.forma === 'cubo' || (dist(u, c) === 0 || (m.forma ? inVista(b, u, c) : vede(b, u, c))) ? '' : 'Non lo vedi';
}
const NUMERI = ['', 'un', 'due', 'tre', 'quattro', 'cinque', 'sei', 'sette', 'otto', 'nove', 'dieci', 'undici'];
export const slotPer = (u, liv) => [1, 2, 3, 4, 5, 6, 7, 8, 9].find((s) => s >= liv && u.slot[s] > 0);

/* ---------- azioni ---------- */
const RIGHE = 400; // il registro tiene solo le ultime: con centinaia di creature crescerebbe senza fine
/** `tolte` serve subito a motore.js per il conto: non è enumerabile, quindi non finisce nei salvataggi né nelle copie. */
const accorcia = (b) => { const n = b.log.length - RIGHE; if (n > 0) { b.log.splice(0, n); Object.defineProperty(b, 'tolte', { value: n }); } return b; };
export function agisci(prima, az) { const b = structuredClone({ ...prima, ev: [] }), e = esegui(b, az); if (e) return { ...prima, ev: [], errore: e }; delete b.errore; aggiornaVista(b); controllaFine(b); return accorcia(b); }
/** Chi cade mentre passa sulla casella di un compagno finisce sull'ultima casella libera della strada fatta. */
function cadeQui(b, u, tutti) {
  const pieno = (x, y) => b.unita.some((v) => v !== u && v.x === x && v.y === y && occupa(v)); if (!occupa(u) || !pieno(u.x, u.y)) return;
  const p = [...tutti].reverse().find(([x, y]) => !pieno(x, y)) || postoLibero(b, u.x, u.y); if (p) { b.ev.push({ t: 'muovi', id: u.id, via: [[u.x, u.y], p] }); [u.x, u.y] = p; }
}
function cammina(b, u, strada) {
  const fatti = [[u.x, u.y]], tutti = [[u.x, u.y]];
  for (const [x, y] of strada.slice(1)) {
    if (b.fase === 'battaglia' && !u.cond.disimpegno) for (const n of nemici(b, u)) if (n.reaz > 0 && !n.cond.dorme && dist(n, u) <= 1 && dist(n, { x, y }) > 1 && vede(b, n, u) && (n.lato === 'n' ? n.sveglio : true)) {
      n.reaz = 0; const id = n.attacco ? null : n.armi.find((i) => ARMI[i].portata); if (n.attacco || id) { if (fatti.length > 1) { b.ev.push({ t: 'muovi', id: u.id, via: fatti.splice(0, fatti.length - 1).concat([[u.x, u.y]]) }); } attacca(b, n, u, { ...attaccoDi(n, id, u), reazione: true }); if (u.pf <= 0 || u.via) { cadeQui(b, u, tutti); return; } } }
    if (u.az) u.az.mov -= lenta(b, x, y) ? 2 : 1; u.x = x; u.y = y; fatti.push([x, y]); tutti.push([x, y]); delete u.cond.nascosto;
  }
  if (fatti.length > 1) b.ev.push({ t: 'muovi', id: u.id, via: fatti });
}
function esegui(b, az) {
  if (b.esito) return 'La battaglia è finita.';
  if (b.fase === 'esplora') return esplora(b, az);
  const u = attivo(b); if (az.di && az.di !== u.id) return 'Non è il suo turno.';
  if (az.t === 'fine') { if (az.scorda) delete u.cond.rumore; fineTurno(b); return; }
  if (u.pf <= 0 || u.cond.dorme) return 'Non può agire.';
  const c = az.a && trova(b, az.a), usa = (tempo) => { if (u.az[tempo] < 1) return tempo === 'bonus' ? 'Hai già usato l’azione bonus.' : 'Hai già usato l’azione.'; };
  switch (az.t) {
    case 'muovi': { if (u.cond.trattenuto) return 'È trattenuto dalla rete.'; const t = raggiungibili(b, u, u.az.mov), k = az.x + ',' + az.y; if (!t[k] || t[k].pieno) return 'Non ci arrivi con questo movimento.'; cammina(b, u, percorso(t, k)); return; }
    case 'attacca': {
      if (u.az.attacchi <= 0) { const e = usa('azione'); if (e) return e; } if (!c || (c.pf <= 0 && c.lato !== 'g') || c.via) return 'Scegli un bersaglio.'; if (u.lato === 'g' && c.lato !== 'n') return 'Non è un nemico.'; const e = impedimento(b, u, 'arma', az.arma, c); if (e) return e + '.';
      if (u.az.attacchi > 0) u.az.attacchi--; else { u.az.azione--; u.az.attacchi = (u.attacchi || 1) - 1; } attacca(b, u, c, attaccoDi(u, az.arma, c)); return; }
    case 'magia': return magia(b, u, az, c);
    case 'scatto': { const e = usa('azione'); if (e) return e; u.az.azione--; u.az.mov += Math.max(0, u.vel - (u.cond.lento ? 2 : 0)); u.az.scatto = true; scrivi(b, `${u.nome} scatta.`); return; }
    case 'schiva': { const e = usa('azione'); if (e) return e; u.az.azione--; u.cond.schiva = true; scrivi(b, `${u.nome} si mette sulla difensiva: chi l’attacca ha svantaggio.`); return; }
    case 'disimpegno': case 'nascondi': {
      const tempo = (u.fuga || u.azioneScaltra) && u.az.bonus ? 'bonus' : 'azione', e = usa(tempo); if (e) return e;
      if (az.t === 'disimpegno') { u.az[tempo]--; u.cond.disimpegno = true; scrivi(b, `${u.nome} si disimpegna: può allontanarsi senza subire attacchi.`); return; }
      if (nemici(b, u).some((n) => vede(b, n, u) && copertura(b, n, u) < 5 && luce(b, u.x, u.y) === 2)) return 'Un nemico ti vede bene: serve un riparo o la penombra.';
      u.az[tempo]--; const r = d20(b.rng), tot = r.n + mod(u.car.des) + (u.maestria?.includes('furtivita') ? 2 : u.comp?.includes('furtivita') ? 1 : 0) * competenza(u), cd = Math.max(8, ...nemici(b, u).map((n) => 10 + mod(n.car.sag))); b.ev.push({ t: 'd20', id: u.id, n: r.n, tot, contro: cd, ok: tot >= cd, nome: 'Furtività' });
      if (tot >= cd) u.cond.nascosto = true; scrivi(b, `${u.nome} prova a nascondersi: ${tot} contro ${cd}. ${tot >= cd ? 'Sparito.' : 'Lo vedono.'}`); return; }
    case 'mani': { const e = usa('azione'); if (e) return e; if (!u.ris?.mani) return 'Non hai più punti da dare.'; if (!c || c.lato !== 'g' || c.morto || !occupa(c) || dist(u, c) > 1) return 'Serve un compagno accanto.'; const n = Math.min(u.ris.mani, c.pfMax - c.pf, az.n || 99); if (n < 1) return 'Non ha ferite.'; u.az.azione--; u.ris.mani -= n; cura(b, c, n); scrivi(b, `${u.nome} impone le mani su ${c === u ? 'se stessa' : c.nome}: ${n} punti ferita.`); return; }
    case 'vento': { const e = usa('bonus'); if (e) return e; if (!u.ris?.vento) return 'Già usato: serve un riposo.'; u.ris.vento = 0; u.az.bonus--; const n = dado(b.rng, 10) + u.liv; cura(b, u, n); scrivi(b, `${u.nome} riprende fiato: ${n} punti ferita.`); return; }
    case 'pozione': { const e = usa('azione'); if (e) return e; if (!(b.pozioni > 0)) return 'Non avete pozioni.'; const d = az.a ? c : u; if (!d || d.lato !== 'g' || d.morto || !occupa(d) || dist(u, d) > 1) return 'Serve un compagno accanto.'; if (d.pf >= d.pfMax) return 'Non ha ferite.'; b.pozioni--; u.az.azione--; const n = tiraDadi(b.rng, '2d4+2').tot; cura(b, d, n); scrivi(b, `${u.nome} usa una pozione${d === u ? '' : ' su ' + d.nome}: ${n} punti ferita.`); return; }
    case 'usa': { const e = usa('azione'); if (e) return e; const o = b.cose.find((q) => q.id === az.cosa && !q.fatto) || (c?.lato === 'c' && !c.via ? c : null); if (!o) return 'Non c’è niente da usare.'; if (o.lato !== 'c' && !o.effetto) return 'Non ora: c’è uno scontro in corso.'; if (dist(u, o) > 1) return 'Devi essere accanto.'; u.az.azione--;
      if (o.lato === 'c') { o.via = true; o.salva = true; b.segni.salve = (b.segni.salve || 0) + 1; (b.segni.chi ??= {})[o.id] = u.id; b.ev.push({ t: 'salva', id: o.id }); scrivi(b, `${u.nome} mette in salvo ${o.nome}.`); }
      else { o.fatto = true; b.segni[o.id] = 1; if (o.effetto === 'rumore') for (const n of nemici(b, u)) if (n.ia === 'annegato') n.cond.rumore = { x: o.x, y: o.y }; scrivi(b, o.testo); } return; }
    case 'libera': { const e = usa('azione'); if (e) return e; if (!u.cond.trattenuto) return 'Non è trattenuto.'; u.az.azione--; const n = d20(b.rng).n, tot = n + mod(u.car.for), ok = tot >= 12; b.ev.push({ t: 'd20', id: u.id, n, tot, contro: 12, ok, nome: 'Forza' }); if (ok) delete u.cond.trattenuto; scrivi(b, `${u.nome} strattona la rete: ${tot} contro 12. ${ok ? 'Si libera.' : 'Resta impigliato.'}`); return; }
    case 'soccorri': { const e = usa('azione'); if (e) return e; if (!c || c.lato !== 'g' || c.pf > 0 || c.morto || c.stabile || !occupa(c)) return 'Non ha bisogno di soccorso.'; if (dist(u, c) > 1) return 'Devi essere accanto.'; u.az.azione--; const n = d20(b.rng).n, tot = n + bonusAbilita(u, 'medicina'), ok = tot >= 10; b.ev.push({ t: 'd20', id: u.id, n, tot, contro: 10, ok, nome: 'Medicina' }); if (ok) { c.stabile = true; c.morte = null; } scrivi(b, `${u.nome} soccorre ${c.nome}: ${tot} contro 10. ${ok ? 'È fuori pericolo.' : 'Non basta.'}`); return; }
    case 'impeto': if (!u.ris?.impeto) return 'Già usata: serve un riposo.'; u.ris.impeto = 0; u.az.azione++; scrivi(b, `${u.nome} trova il tempo per un’altra azione.`); return;
    case 'punisci': if (!u.punizione) return 'Non è una sua capacità.'; u.punisci = !u.punisci; return;
  }
  return 'Azione sconosciuta.';
}
/** I dardi accettano `bersagli`, un id per dardo; con il solo `a` vanno tutti lì. */
function magia(b, u, az, c) {
  const m = MAGIE[az.id]; if (!m || !u.magie?.includes(az.id)) return 'Non conosci questo incantesimo.'; if (az.bersagli !== undefined) { if (m.genere !== 'dardi' || !Array.isArray(az.bersagli) || !az.bersagli.length) return 'Bersagli non validi.'; c = trova(b, az.bersagli[0]); if (!c) return 'Scegli un nemico.'; } const tempo = m.tempo === 'bonus' ? 'bonus' : 'azione';
  if (u.az[tempo] < 1) return tempo === 'bonus' ? 'Hai già usato l’azione bonus.' : 'Hai già usato l’azione.';
  if (tempo === 'azione' && m.liv && u.az.magiaBonus) return 'Dopo un incantesimo bonus puoi lanciare solo un trucchetto.'; if (tempo === 'bonus' && u.az.magiaPiena) return 'In questo turno hai già lanciato un incantesimo con slot.';
  const s = m.liv ? slotPer(u, m.liv) : 0; if (m.liv && !s) return 'Non hai più slot.'; const p = c || (az.x !== undefined ? { x: az.x, y: az.y } : u), e = impedimento(b, u, 'magia', az.id, p); if (e) return e + '.';
  const quanti = m.genere === 'dardi' ? m.numero + s - m.liv : 0, dardi = quanti ? az.bersagli?.map((i) => trova(b, i)) || Array(quanti).fill(c) : null; if (dardi && dardi.length !== quanti) return `I dardi sono ${quanti}: scegli un bersaglio per ciascuno.`;
  for (const v of new Set(dardi || (['attacco', 'ts'].includes(m.genere) ? [c] : []))) { if (!v || v.lato === u.lato || v.lato === 'c' || !vivo(v)) return 'Scegli un nemico.'; const no = v !== p && impedimento(b, u, 'magia', az.id, v); if (no) return `${v.nome}: ${no[0].toLowerCase() + no.slice(1)}.`; } if (['cura', 'armatura'].includes(m.genere) && (!c || c.lato !== 'g' || c.morto || !occupa(c))) return 'Scegli un compagno.';
  if (m.genere === 'cura' && c.pf >= c.pfMax) return 'Non ha ferite.'; if (m.genere === 'armatura' && (!c.senzaArmatura || c.cond.armata)) return 'Non serve a chi porta già un’armatura.'; if (m.forma === 'cubo' && !dist(u, p)) return 'Scegli una direzione.';
  u.az[tempo]--; if (s) { u.slot[s]--; u.az[tempo === 'bonus' ? 'magiaBonus' : 'magiaPiena'] = true; } b.ev.push({ t: 'magia', id: u.id, magia: az.id, x: p.x, y: p.y, area: m.forma ? area(b, u, m, p) : null, a: c?.id, ...(dardi && { bersagli: dardi.map((v) => v.id) }) });
  const piu = m.liv ? s - m.liv : 0, f = !m.liv && u.liv >= 5 ? m.dado?.replace(/^1/, '2') : m.dado?.replace(/^(\d+)/, (n) => (m.genere === 'dardi' ? n : +n + piu * (m.genere === 'sonno' ? 2 : 1)));
  if (m.genere === 'attacco') { attacca(b, u, c, { nome: m.nome.toLowerCase(), bonus: competenza(u) + mod(u.car[u.incCar]), dado: f, tipo: m.tipo, lontano: true, magia: m }); return; }
  if (m.genere === 'dardi') { // si tira tutto prima, poi i danni arrivano insieme, sommati per bersaglio
    const per = new Map(); for (const v of dardi) { const q = per.get(v) || { n: 0, danni: 0 }; q.n++; q.danni += tiraDadi(b.rng, m.dado).tot; per.set(v, q); }
    scrivi(b, `${u.nome} lancia ${m.nome.toLowerCase()}: ${[...per].map(([v, q], i) => `${i && q.n === 1 ? 'uno' : NUMERI[q.n] || q.n}${i ? '' : q.n > 1 ? ' dardi' : ' dardo'} su ${v.nome}: ${q.danni} danni`).join('; ')}.`); for (const [v, q] of per) ferisci(b, v, q.danni, m.tipo, false, u); return; }
  if (m.genere === 'cura') { const n = tiraDadi(b.rng, f).tot + mod(u.car[u.incCar]) + (u.curaPiu || 0); cura(b, c, n); scrivi(b, `${u.nome} lancia ${m.nome.toLowerCase()} su ${c === u ? 'se stessa' : c.nome}: ${n} punti ferita.`); return; }
  if (m.genere === 'armatura') { c.cond.armata = true; c.ca = 13 + mod(c.car.des); scrivi(b, `${c.nome} è avvolto da un’armatura invisibile: Classe Armatura ${c.ca}.`); return; }
  const dentro = m.forma ? new Set(area(b, u, m, p).map((q) => q.join())) : null, presi = m.genere === 'ts' ? [c] : b.unita.filter((v) => occupa(v) && dentro.has(v.x + ',' + v.y) && !(m.forma === 'cubo' && v === u));
  if (m.genere === 'sonno') { let n = tiraDadi(b.rng, f).tot; const tot = n, giu = []; for (const v of presi.filter((v) => v.pf > 0 && !v.nonMorto && v.lato !== 'c').sort((a, d) => a.pf - d.pf)) if (v.pf <= n) { n -= v.pf; v.cond.dorme = 10; giu.push(v.nome); } scrivi(b, `${u.nome} lancia sonno (${tot} punti ferita): ${giu.length ? giu.join(', ') + ' si addormenta' + (giu.length > 1 ? 'no' : '') : 'nessuno si addormenta'}.`); return; }
  const cd = CD(u), base = tiraDadi(b.rng, f).tot; scrivi(b, `${u.nome} lancia ${m.nome.toLowerCase()}.`);
  for (const v of presi) { if (v.lato === 'c') { ferisci(b, v, 1, m.tipo); continue; } const inerme = ['for', 'des'].includes(m.ts) && (v.cond.dorme || v.pf <= 0), su = (v.astuzia && ['int', 'sag', 'car'].includes(m.ts)) || (m.ts === 'des' && v.cond.schiva && vede(b, v, u)), giu = m.ts === 'des' && v.cond.trattenuto, r = d20(b.rng, su && giu ? 0 : su ? 1 : giu ? -1 : 0), t = r.n + bonusTs(v, m.ts) + (m.ts === 'des' && !m.senzaCopertura ? copertura(b, p, v) : 0), ok = !inerme && t >= cd, n = ok ? (m.meta ? Math.floor(base / 2) : 0) : base; b.ev.push({ t: 'd20', id: v.id, n: r.n, tot: t, contro: cd, ok, nome: 'TS ' + NOMI_CAR[m.ts] });
    scrivi(b, `${v.nome}, tiro salvezza su ${NOMI_CAR[m.ts]}: ${inerme ? 'fallito, è inerme' : `${t} contro ${cd}`}. ${n ? n + ' danni.' : 'Niente danni.'}`); if (n) ferisci(b, v, n, m.tipo, false, u);
    if (m.spinge && !ok && !v.via && v.pf > 0) { const dx = Math.sign(v.x - u.x), dy = Math.sign(v.y - u.y), via = [[v.x, v.y]]; for (let i = 0; i < m.spinge; i++) { if (blocca(b, v.x + dx, v.y + dy) || chiE(b, v.x + dx, v.y + dy)) break; v.x += dx; v.y += dy; via.push([v.x, v.y]); } if (via.length > 1) b.ev.push({ t: 'muovi', id: v.id, via }); } }
}

/* ---------- esplorazione ---------- */
function esplora(b, az) {
  const u = az.di ? trova(b, az.di) : b.unita.find((v) => v.lato === 'g' && !v.auto && v.pf > 0 && !v.morto); if (!u || u.lato !== 'g' || u.pf <= 0 || u.morto) return 'Non può agire.';
  if (az.t === 'muovi') {
    const t = raggiungibili({ ...b, unita: b.unita.filter((v) => v === u || v.lato !== 'g' || v.pf <= 0) }, u, 999), k = az.x + ',' + az.y; if (!t[k] || t[k].pieno || !b.visti[k]) return 'Da qui non ci si arriva.';
    const s = percorso(t, k), via = [s[0]];
    for (const [x, y] of s.slice(1)) { u.x = x; u.y = y; via.push([x, y]); aggiornaVista(b); if (scopri(b) || b.incontro) { if (!t[x + ',' + y].pieno) break; } }
    b.ev.push({ t: 'muovi', id: u.id, via }); segui(b, u, via); incontro(b); return;
  }
  if (az.t === 'esci') { if (!b.uscita || dist(u, b.uscita) > 2) return 'L’uscita è lontana.'; b.esito = 'uscita'; return; }
  if (az.t === 'usa') { const o = b.cose.find((q) => q.id === az.cosa && !q.fatto); if (!o) return 'Non c’è più niente da fare.'; if (dist(u, o) > 1) return 'Avvicinati di più.';
    if (o.serve && !b.segni[o.serve]) return o.senza; if (!o.resta) o.fatto = true; b.segni[o.id] = 1; if (o.apre) b.celle = b.celle.map((r, y) => (y === o.y ? r.slice(0, o.x) + "'" + r.slice(o.x + 1) : r)); if (o.testo) scrivi(b, o.testo); if (o.accende) b.luci.push({ x: o.x, y: o.y, r: o.accende }); if (o.pozioni) b.pozioni = (b.pozioni || 0) + o.pozioni; b.ev.push({ t: 'cosa', id: o.id }); if (o.finisce) { b.esito = o.finisce; return; } aggiornaVista(b); scopri(b); incontro(b); return; }
  if (az.t === 'pozione') { const d = az.a ? trova(b, az.a) : u; if (!d || d.lato !== 'g' || d.morto || !occupa(d)) return 'Scegli un compagno.'; if (!(b.pozioni > 0)) return 'Non avete pozioni.'; if (d.pf >= d.pfMax) return 'Non ha ferite.'; b.pozioni--; const n = tiraDadi(b.rng, '2d4+2').tot; cura(b, d, n); scrivi(b, `${d.nome} beve una pozione: ${n} punti ferita.`); return; }
  if (az.t === 'magia' || az.t === 'mani') { u.az = { mov: 0, azione: 1, bonus: 1 }; const c = trova(b, az.a); if (az.t === 'mani') { if (!u.ris?.mani) return 'Non hai più punti da dare.'; if (!c || c.lato !== 'g' || c.morto || !occupa(c)) return 'Scegli un compagno.'; const n = Math.min(u.ris.mani, c.pfMax - c.pf, az.n || 99); if (n < 1) return 'Non ha ferite.'; u.ris.mani -= n; cura(b, c, n); scrivi(b, `${u.nome} impone le mani: ${n} punti ferita.`); return; } if (!['cura', 'armatura'].includes(MAGIE[az.id]?.genere)) return 'Qui non serve.'; return magia(b, u, az, c); }
  return 'Qui non serve.';
}
function incontro(b) { aggiornaVista(b); if (b.incontro) { delete b.incontro; b.ev.push({ t: 'incontro' }); inizia(b); } }
function scopri(b) { const n = b.unita.filter((v) => v.lato === 'n' && vivo(v) && !v.sveglio && b.ora[v.x + ',' + v.y] && b.unita.some((g) => g.lato === 'g' && g.pf > 0 && dist(g, v) <= 7)); if (!n.length) return false; for (const v of b.unita) if (v.lato === 'n' && (n.includes(v) || (v.gruppo && n.some((q) => q.gruppo === v.gruppo)))) v.sveglio = true; b.incontro = true; return true; }
function segui(b, u, via) { // i compagni si dispongono dietro, lungo la strada fatta
  const altri = b.unita.filter((v) => v.lato === 'g' && v !== u && v.pf > 0), posti = [...via].reverse().slice(1).map((p) => p.join()); const t = raggiungibili({ ...b, unita: [u] }, u, 6), ord = [...posti, ...Object.keys(t).sort((a, c) => t[a].c - t[c].c)], usati = new Set([u.x + ',' + u.y, ...b.unita.filter((v) => v !== u && !v.via && (v.lato === 'g' ? v.pf <= 0 : vivo(v))).map((v) => v.x + ',' + v.y)]);
  for (const v of altri) { const k = ord.find((q) => !usati.has(q) && t[q]); if (!k) continue; usati.add(k); const s = percorso(raggiungibili({ ...b, unita: [v] }, v, 999), k); if (s.length > 1) b.ev.push({ t: 'muovi', id: v.id, via: s, insieme: true }); [v.x, v.y] = k.split(',').map(Number); }
}

/* ---------- chi gioca da solo ---------- */
/** La prossima azione di chi è in automatico (nemici e compagni). */
export function decidi(b) {
  const u = attivo(b); if (u.pf <= 0 || u.cond.dorme) return { t: 'fine' }; return (u.tipo ? decidiCreatura : decidiCompagno)(b, u) || { t: 'fine' };
}
/** Gioca di fila tutti i turni automatici dello stesso branco (o di un solo personaggio) e restituisce gli eventi insieme. Una copia sola dello stato: regge centinaia di creature. */
export function automaticoGruppo(prima) {
  const primo = attivo(prima), auto = (u) => u.lato !== 'g' || u.auto; if (!primo || prima.esito || !auto(primo)) return prima;
  const b = structuredClone({ ...prima, ev: [] }), k = primo.branca || primo.id, round = b.round; delete b.errore;
  for (let turno = null, passi = 0; ; ) {
    const u = attivo(b); if (!u || (u.branca || u.id) !== k || b.round !== round || !auto(u)) break; if (u.id !== turno) { turno = u.id; passi = 0; }
    const az = ++passi > 40 ? { t: 'fine' } : decidi(b), fuori = u.lato === 'g' && (az.t === 'muovi' || az.t === 'fine'); if (esegui(b, az)) esegui(b, { t: 'fine' }); if (fuori) aggiornaVista(b);
    controllaFine(b); if (b.esito || b.fase !== 'battaglia') break;
  }
  aggiornaVista(b); return accorcia(b);
}
/** Il passo migliore, con il movimento che resta, per arrivare a `vicino` caselle da p. */
function passoVerso(b, u, p, vicino = 1) {
  if (u.cond.trattenuto || u.az.mov < 1) return null; const t = raggiungibili(b, u, u.az.mov), f = campo(b, p); let m = null;
  for (const k in t) { if (t[k].pieno) continue; const v = k.indexOf(','), x = +k.slice(0, v), y = +k.slice(v + 1), d = dist({ x, y }, p) <= vicino && inVista(b, { x, y }, p) ? 0 : f[y * b.w + x]; if (!m || d < m.d || (d === m.d && t[k].c < m.c)) m = { x, y, d, c: t[k].c }; }
  return m && m.d < 65535 && (m.x !== u.x || m.y !== u.y) ? { t: 'muovi', x: m.x, y: m.y } : null;
}
function decidiCreatura(b, u) {
  if (u.cond.trattenuto && u.az.azione) return { t: 'libera' };
  if (u.cond.rumore) { const r = u.cond.rumore; if (u.az.mov > 0 && dist(u, r) > 1) { const p = passoVerso(b, u, r); if (p) return p; } return { t: 'fine', scorda: true }; }
  const v = []; for (const c of b.unita) if (c.lato !== u.lato && (c.lato !== 'c' || u.lato === 'n') && !c.via && c.pf > 0) v.push([dist(u, c), c]); v.sort((a, c) => a[0] - c[0]);
  let scelto = null, meglio = Infinity; // il più vicino che percepisce; il branco preferisce chi ha già un compagno addosso
  for (const [d, c] of v) { if (d > meglio) break; if (d > 8 && !vede(b, u, c)) continue; const p = d + (c.lato === 'c' ? 0.6 : 0) + (u.ia === 'branco' && !b.unita.some((q) => q !== u && q.lato === u.lato && vivo(q) && dist(q, c) <= 1) ? 0.5 : 0); if (p < meglio) { meglio = p; scelto = c; } }
  if (!scelto) return null; const vicino = v[0][0] <= 1 ? (dist(u, scelto) <= 1 ? scelto : v[0][1]) : null; if (vicino && u.az.azione) return { t: 'attacca', a: vicino.id }; if (!vicino && (u.az.azione || u.az.scatto)) return passoVerso(b, u, scelto) || (u.az.azione && u.az.mov >= u.vel && dist(u, scelto) > 1 ? { t: 'scatto' } : null); return null;
}
function decidiCompagno(b, u) {
  const n = nemici(b, u).filter((c) => vede(b, u, c) || (dist(u, c) <= 1 && inVista(b, u, c))).sort((a, c) => dist(u, a) - dist(u, c)), amici = b.unita.filter((c) => c.lato === 'g' && !c.morto), giu = amici.find((c) => c.pf <= 0 && eroe(c));
  if (giu) {
    if (u.magie?.includes('parola_guaritrice') && slotPer(u, 1) && u.az.bonus && !u.az.magiaPiena && !impedimento(b, u, 'magia', 'parola_guaritrice', giu)) return { t: 'magia', id: 'parola_guaritrice', a: giu.id };
    if (u.az.azione && (u.ris?.mani || b.pozioni > 0)) { if (dist(u, giu) <= 1) return u.ris?.mani ? { t: 'mani', a: giu.id } : { t: 'pozione', a: giu.id }; const t = raggiungibili(b, u, u.az.mov); if (Object.keys(t).some((k) => !t[k].pieno && dist({ x: +k.split(',')[0], y: +k.split(',')[1] }, giu) <= 1)) return passoVerso(b, u, giu); }
  }
  if (giu && !giu.stabile && u.az.azione && dist(u, giu) <= 1 && (giu.morte?.no || 0) >= 1) return { t: 'soccorri', a: giu.id };
  if (u.ris?.vento && u.az.bonus && u.pf <= u.pfMax / 2) return { t: 'vento' };
  const civ = b.unita.filter((c) => c.lato === 'c' && !c.via).sort((a, c) => dist(u, a) - dist(u, c))[0];
  if (civ && u.az.azione && (u.id === 'pizzik' || !n.length)) { if (dist(u, civ) <= 1) return { t: 'usa', a: civ.id }; if (u.az.mov > 0) { const p = passoVerso(b, u, civ); if (p && dist(p, civ) <= 1) return p; if (p && !n.length) return p; } }
  if (!n.length) { const p = b.unita.find((c) => c.lato === 'n' && vivo(c) && b.ora[c.x + ',' + c.y]); return p && u.az.azione ? passoVerso(b, u, p, 5) : null; }
  if (!u.az.azione && !(u.az.attacchi > 0) && u.ris?.impeto && dist(u, n[0]) <= 1) return { t: 'impeto' };
  if (!u.az.azione && !(u.az.attacchi > 0)) { if (u.fuga && u.az.bonus && u.az.mov > 0 && dist(u, n[0]) <= 1) return { t: 'disimpegno' }; if (u.cond.disimpegno && u.az.mov > 0 && dist(u, n[0]) <= 1) { const t = raggiungibili(b, u, u.az.mov), k = Object.keys(t).filter((q) => !t[q].pieno).map((q) => q.split(',').map(Number)).filter(([x, y]) => n.every((c) => dist({ x, y }, c) > 1)).sort((a, c) => t[a.join()].c - t[c.join()].c)[0]; if (k) return { t: 'muovi', x: k[0], y: k[1] }; } return null; }
  if (u.stile === 'mischia') { const w = u.armi.find((i) => ARMI[i].portata); if (dist(u, n[0]) <= 1) return { t: 'attacca', arma: w, a: n[0].id }; const p = passoVerso(b, u, n[0]); if (p && dist(p, n[0]) <= 1) return p; const g = u.armi.find((i) => ARMI[i].gittata), c = n.find((q) => dist(u, q) > 1 && !impedimento(b, u, 'arma', g, q)); if (g && c && (!p || dist(u, c) > 3)) return { t: 'attacca', arma: g, a: c.id }; return p || (g && c ? { t: 'attacca', arma: g, a: c.id } : null); }
  if (dist(u, n[0]) <= 1 && u.az.mov > 0 && !u.cond.fermo) { const t = raggiungibili(b, u, 1), w = u.armi.find((i) => ARMI[i].portata); if (w && u.id !== 'fenwald') return { t: 'attacca', arma: w, a: n[0].id }; void t; }
  if (u.magie?.length) { const id = u.magie.find((i) => !MAGIE[i].liv), forte = u.id === 'fenwald' ? 'dardo_incantato' : 'dardo_tracciante', c = n[0]; if (slotPer(u, 1) > 0 && u.magie.includes(forte) && c.pf >= 8 && u.slot[1] > (u.id === 'hilde' ? 1 : 0) && !u.az.magiaBonus && !impedimento(b, u, 'magia', forte, c)) return { t: 'magia', id: forte, a: c.id }; if (!impedimento(b, u, 'magia', id, c)) return { t: 'magia', id, a: c.id }; }
  const g = u.armi.find((i) => ARMI[i].gittata), c = [...n].sort((a, d) => (b.unita.some((q) => q !== u && q.lato === 'g' && vivo(q) && dist(q, d) <= 1) ? 1 : 0) - (b.unita.some((q) => q !== u && q.lato === 'g' && vivo(q) && dist(q, a) <= 1) ? 1 : 0))[0];
  if (g && !impedimento(b, u, 'arma', g, c)) return { t: 'attacca', arma: g, a: c.id }; return passoVerso(b, u, n[0], 5);
}
