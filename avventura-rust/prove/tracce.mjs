// Gioca partite con riferimento/regole.js e salva le tracce che Rust deve ripetere:
//   node prove/tracce.mjs            tutte le parti, in processi separati
//   node prove/tracce.mjs fontane 0  una fetta sola → tracce/fontane-0.jsonl
// Una riga per partita: come comincia e i passi, ognuno con mossa, rifiuto, impronta dello stato ed eventi.
import { mkdirSync, writeFileSync } from 'node:fs';
import { execFile } from 'node:child_process';
import * as R from '../riferimento/regole.js';
import { ARMI, MAGIE } from '../riferimento/schede.js';
import { comincia, passo, impronta, pesca, mappaProva, folla, EROI_FOLLA, TUTTE } from './comune.mjs';

const conta = {}, segna = (k) => { conta[k] = (conta[k] || 0) + 1; };
class Partita {
  constructor(t) { this.t = { pozioni: 0, ...t, passi: [] }; this.b = comincia(this.t); this.h = this.t.h = impronta(this.b); this.t.ev = this.b.ev; }
  fai(p) {
    if (p.k === 'd') p.az = R.decidi(this.b);
    let q; try { q = passo(this.b, p); } catch (e) { segna('eccezione JS: ' + e.message.slice(0, 70)); return false; }
    if (q.errore) p.err = q.errore; const { errore, ...b } = q; this.b = b; p.h = q.errore ? this.h : impronta(b); this.h = p.h; p.ev = b.ev; this.t.passi.push(p);
    segna(q.errore ? 'rifiutate' : 'accettate'); if (p.k === 'a' && p.az.t === 'magia' && !q.errore) segna('magia ' + p.az.id); if (p.k !== 'd' && !q.errore) segna('passo ' + p.k + (p.az ? ' ' + p.az.t : '')); return !q.errore;
  }
}
const GRUPPI = [['sera', 'fenwald', 'pizzik', 'hilde'], ['fenwald', 'sera', 'pizzik', 'hilde'], ['pizzik', 'sera', 'fenwald', 'renzo']];
const AZIONI = ['muovi', 'muovi', 'attacca', 'attacca', 'magia', 'magia', 'scatto', 'schiva', 'disimpegno', 'nascondi', 'mani', 'vento', 'pozione', 'usa', 'punisci', 'impeto', 'soccorri', 'libera', 'fine', 'esci', 'boh'];
/** Un bersaglio per dardo; ogni tanto uno di troppo, uno a caso o niente di sensato. */
function dardi(b, u, m, r, l) { const s = R.slotPer(u, m.liv) || m.liv, n = m.numero + s - m.liv + (R.caso(r) < 0.1 ? 1 : 0); segna('dardi divisi'); return Array.from({ length: n }, () => (R.caso(r) < 0.04 ? pesca(r, [null, 'nessuno', b.unita[0].id, pesca(r, b.unita).id]) : pesca(r, l).id)); }
function aCaso(b, r, magie) {
  const u = R.attivo(b), k = magie && R.caso(r) < 0.6 ? 'magia' : pesca(r, AZIONI), vicino = R.caso(r) < 0.6; let x = Math.floor(R.caso(r) * (b.w + 2)) - 1, y = Math.floor(R.caso(r) * (b.h + 2)) - 1;
  if (vicino) { x = u.x + Math.floor(R.caso(r) * 9) - 4; y = u.y + Math.floor(R.caso(r) * 9) - 4; }
  if (R.caso(r) < 0.5) { // metà delle volte un bersaglio sensato, o quasi tutte le mosse sarebbero rifiutate
    const vivi = b.unita.filter((v) => v !== u && !v.via && v.pf > 0);
    if (k === 'attacca') { const l = vivi.filter((v) => v.lato === 'n').flatMap((v) => (u.armi || ['']).filter((w) => !R.impedimento(b, u, 'arma', w, v)).map((arma) => ({ t: k, a: v.id, arma }))); if (l.length) return pesca(r, l); }
    if (k === 'magia' && u.magie?.length) { const id = pesca(r, u.magie), m = MAGIE[id], l = (['cura', 'armatura'].includes(m.genere) ? b.unita.filter((v) => v.lato === 'g') : vivi.filter((v) => v.lato === 'n')).filter((v) => !R.impedimento(b, u, 'magia', id, v)); if (l.length) { const v = pesca(r, l); return m.forma && R.caso(r) < 0.7 ? { t: k, id, x: v.x, y: v.y } : m.genere === 'dardi' && R.caso(r) < 0.7 ? { t: k, id, bersagli: dardi(b, u, m, r, l) } : { t: k, id, a: v.id }; } }
  }
  const nemici = b.unita.filter((v) => v.lato !== u.lato && v.pf > 0), a = pesca(r, R.caso(r) < 0.6 && nemici.length ? nemici : b.unita).id;
  return { t: k, x, y, a: R.caso(r) < 0.75 ? a : R.caso(r) < 0.1 ? 'nessuno' : undefined, di: R.caso(r) < 0.05 ? a : undefined, arma: pesca(r, R.caso(r) < 0.9 && u.armi || Object.keys(ARMI)), id: pesca(r, R.caso(r) < 0.95 && u.magie?.length ? u.magie : TUTTE), cosa: pesca(r, b.cose)?.id, n: R.caso(r) < 0.3 ? Math.floor(R.caso(r) * 6) : undefined };
}
/** Fino alla fine dello scontro. caso: probabilità che la squadra faccia mosse a caso. */
function combatti(g, r, { caso = 0, magie = false, evoca = 0, limite = 400 } = {}) {
  for (let i = 0; i < limite && !g.b.esito && g.b.fase === 'battaglia'; i++) {
    const u = R.attivo(g.b);
    if (evoca && R.caso(r) < evoca) g.fai({ k: 'e', o: pesca(r, [{ tipo: 'lupo', n: 3, di: 'fenwald' }, { tipo: 'ratto', n: 2, x: 6, y: 6, lato: 'n' }, { tipo: 'annegato', di: 'sera', auto: false }, { tipo: 'melma', x: 9, y: 3, gruppo: 'mie', solo: true }]) });
    if (u.lato === 'g' && R.caso(r) < caso) { for (let k = 0; k < 4; k++) if (g.fai({ k: 'a', az: aCaso(g.b, r, magie) })) break; }
    else if (R.caso(r) < 0.15 && (u.lato !== 'g' || u.auto)) g.fai({ k: 'b' });
    else if (!g.fai({ k: 'd' })) g.fai({ k: 'a', az: { t: 'fine' } });
  }
}
function esplora(g, r, caso) {
  const ordine = ['porta_deposito', 'casse', 'porta_scala', 'porta_vasca', 'chiave', 'porta_cisterna', 'condotto', 'porta_conca', 'conca'];
  for (const id of ordine) for (let i = 0; i < 12; i++) {
    if (g.b.esito) return; if (g.b.fase === 'battaglia') { combatti(g, r, { caso }); if (g.b.fase === 'battaglia' && !g.b.esito) return; i--; continue; }
    const b = g.b, o = b.cose.find((c) => c.id === id), chi = b.unita.find((u) => u.lato === 'g' && u.pf > 0); if (!chi) return;
    if (R.caso(r) < 0.3) { // una mossa qualsiasi, anche assurda
      const visti = Object.keys(b.visti), [x, y] = pesca(r, visti).split(',').map(Number), t = pesca(r, ['muovi', 'muovi', 'usa', 'mani', 'magia', 'pozione', 'esci', 'scatto']), a = pesca(r, b.unita).id;
      if (t !== 'esci' || R.caso(r) < 0.2) g.fai({ k: 'a', az: { t, x: R.caso(r) < 0.9 ? x : x + 30, y, a: R.caso(r) < 0.8 ? a : undefined, di: R.caso(r) < 0.7 ? a : undefined, id: pesca(r, TUTTE), cosa: pesca(r, b.cose).id, n: R.caso(r) < 0.5 ? 2 : undefined } }); if (g.b !== b) { i--; if (R.caso(r) < 0.1) i++; continue; }
    }
    if (R.dist(chi, o) <= 1) { g.fai({ k: 'a', az: { t: 'usa', di: chi.id, cosa: id } }); break; }
    const t = R.raggiungibili({ ...b, unita: b.unita.filter((v) => v === chi || v.lato !== 'g' || v.pf <= 0) }, chi, 999), k = Object.keys(t).filter((q) => !t[q].pieno && b.visti[q]).map((q) => q.split(',').map(Number)).sort((p, q) => R.dist({ x: p[0], y: p[1] }, o) - R.dist({ x: q[0], y: q[1] }, o) || t[p.join()].c - t[q.join()].c)[0];
    if (!g.fai({ k: 'a', az: { t: 'muovi', di: chi.id, x: k[0], y: k[1] } })) break;
  }
}
const PARTI = {
  fontane: function* (mia) { // 80 tutte automatiche, 60 con mosse a caso, 60 al livello 5
    for (let i = 0; i < 200; i++) { if (!mia(i)) continue; const gruppo = GRUPPI[i % 3].map((n) => (i >= 140 ? n + '5' : n)), g = new Partita({ mappa: 'fontana', gruppo, seme: i * 104729 + 1, pozioni: i % 3 }); combatti(g, { s: i + 1 }, { caso: i < 80 ? 0 : 0.85 }); yield g; }
  },
  cisterne: function* (mia) { // una su tre, se esce, rientra con un'altra squadra
    for (let i = 0; i < 200; i++) { if (!mia(i)) continue;
      const r = { s: i * 7 + 5 }, g = new Partita({ mappa: 'cisterna', gruppo: GRUPPI[i % 3].map((n) => (i % 4 === 3 ? n + '5' : n)), seme: i * 7919 + 3, pozioni: 2 }); esplora(g, r, i % 2 ? 0.4 : 0);
      if (g.b.esito === 'uscita' || g.b.esito === 'conca') for (let k = 0; k < 2; k++) { g.fai({ k: 'r', mappa: 'cisterna', gruppo: GRUPPI[(i + k + 1) % 3], seme: i * 31 + k, pozioni: 1 }); esplora(g, r, 0.2); if (g.b.esito !== 'uscita' && g.b.esito !== 'conca') break; }
      yield g;
    }
  },
  magie: function* (mia) { for (let i = 0; i < 72; i++) { if (!mia(i)) continue; const g = new Partita({ mappa: mappaProva(i), gruppo: ['fenwald5*', 'hilde5*', 'sera5', 'pizzik5', 'renzo5'], seme: i * 65537 + 11, pozioni: 3 }); combatti(g, { s: i + 9 }, { caso: 0.9, magie: true, limite: 130 }); yield g; } },
  evocazioni: function* (mia) { for (let i = 0; i < 60; i++) { if (!mia(i)) continue; const g = new Partita({ mappa: mappaProva(i + 500), gruppo: ['sera', 'fenwald', 'pizzik', 'hilde', 'renzo'].map((n) => (i % 2 ? n + '5' : n)), seme: i * 4099 + 2, pozioni: 1, tutti: i % 3 === 0 }); combatti(g, { s: i + 77 }, { caso: 0.3, evoca: 0.05, limite: 160 }); yield g; } },
  // evocati, nemici arrivati e alleati della mappa dello stesso tipo, con più rientri: nessun id si deve ripetere
  rientri: function* (mia) { for (let i = 0; i < 40; i++) { if (!mia(i)) continue; const mappa = mappaProva(i * 2 + 701), gruppo = ['sera', 'fenwald', 'hilde'], g = new Partita({ mappa, gruppo, seme: i * 577 + 5, pozioni: 2 }), lupo = (o) => g.fai({ k: 'e', o: { tipo: 'lupo', x: 4, y: 6, ...o } }); for (let k = 0; k < 3; k++) { lupo({ n: 1 + (i + k) % 3 }); lupo({ lato: 'n', x: 9, y: 6 }); combatti(g, { s: i + k }, { caso: 0.3, limite: 60 }); g.fai({ k: 'r', mappa, gruppo, seme: i + k, pozioni: 1 }); } const l = g.b.unita.map((u) => u.id); if (new Set(l).size !== l.length) throw new Error('id ripetuti'); segna('rientri con id saltati ' + (g.b.unita.filter((u) => u.tipo === 'lupo').some((u, n) => u.id !== 'lupo' + (n + 1)) ? 'sì' : 'no')); yield g; } },
  folla: function* (mia) { for (let i = 0; i < 4; i++) { if (!mia(i)) continue; const g = new Partita({ mappa: { ...folla(132, 12), ...(i === 3 ? { buio: true, lume: 6, luci: [{ x: 20, y: 20, r: 8 }] } : {}) }, gruppo: EROI_FOLLA, seme: i + 3, tutti: true }); g.fai({ k: 'e', o: { tipo: 'lupo', n: 5, di: 'fenwald' } }); for (let k = 0; k < 90 && !g.b.esito; k++) if (i === 2) g.fai({ k: 'd' }); else g.fai({ k: 'b' }); yield g; } },
};
const FETTE = { fontane: 5, cisterne: 6, magie: 6, evocazioni: 5, rientri: 2, folla: 4 };
const [, io, parte, f] = process.argv, fetta = +f || 0;
if (parte) {
  const t0 = performance.now(), righe = []; let passi = 0; for (const g of PARTI[parte]((i) => i % FETTE[parte] === fetta)) { righe.push(JSON.stringify(g.t)); passi += g.t.passi.length; segna('esito ' + g.b.esito); }
  mkdirSync(new URL('../tracce/', import.meta.url), { recursive: true }); writeFileSync(new URL(`../tracce/${parte}-${fetta}.jsonl`, import.meta.url), righe.join('\n') + '\n');
  console.log(JSON.stringify({ partite: righe.length, passi, secondi: Math.round((performance.now() - t0) / 1000), ...conta }));
} else { // al massimo 4 processi insieme
  const coda = Object.entries(FETTE).flatMap(([p, n]) => Array.from({ length: n }, (_, i) => [p, i])).sort(([a], [b]) => (b === 'folla') - (a === 'folla')), tutto = {};
  await Promise.all(Array.from({ length: 4 }, async () => { for (let l; (l = coda.shift()); ) await new Promise((ok) => execFile(process.execPath, [io, ...l.map(String)], { maxBuffer: 1e8 }, (e, o, err) => { if (e) { console.log(l.join(' '), err); process.exitCode = 1; } else { const q = (tutto[l[0]] ??= {}); for (const [k, v] of Object.entries(JSON.parse(o))) q[k] = k === 'secondi' ? Math.max(q[k] || 0, v) : (q[k] || 0) + v; } ok(); })); }));
  console.log(JSON.stringify(tutto, null, 1));
}
