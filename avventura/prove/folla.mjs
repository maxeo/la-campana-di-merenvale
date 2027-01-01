// Scontri affollati: node prove/folla.mjs. 8 eroi, alleati evocati e branchi su una mappa 80×60.
import assert from 'node:assert/strict';
import { PERSONAGGI, livello5 } from '../schede.js';
import * as R from '../regole.js';
const W = 80, H = 60, r = { s: 4 }, celle = Array.from({ length: H }, (_, y) => Array.from({ length: W }, (_, x) => (!x || !y || x === W - 1 || y === H - 1 ? '#' : R.caso(r) < 0.05 ? 'O' : R.caso(r) < 0.05 ? '%' : '.')).join(''));
export const campo = (nemici, alleati) => ({ id: 'campo', titolo: 'Campo aperto', stile: 'piazza', celle, gruppo: [[40, 30]], nemici: [0, 1, 2, 3].map((i) => ({ tipo: ['lupo', 'annegato', 'ratto', 'lupo'][i], n: Math.round(nemici / 4), gruppo: 'b' + i, x: [12, 68, 14, 66][i], y: [10, 12, 48, 50][i] })), alleati: [{ tipo: 'lupo', n: alleati, gruppo: 'amici', x: 40, y: 34 }] });
export const eroi = () => ['sera', 'fenwald', 'pizzik', 'hilde', 'renzo', 'sera', 'renzo', 'hilde'].map((k, i) => { const p = livello5(PERSONAGGI[k]()); return i > 4 ? { ...p, id: p.id + i, nome: p.nome + ' ' + i } : p; });
if (process.argv[1].endsWith('folla.mjs')) for (const [nem, all] of (process.argv[2] ? [process.argv.slice(2).map(Number)] : [[48, 6], [132, 12], [300, 20], [960, 40]])) {
  const t0 = performance.now(); let b = R.nuovaBattaglia(campo(nem, all), eroi(), { s: 3 }, { auto: () => true }), g = 0, max = 0, chi = '', dim = 0; const t1 = performance.now(), partiti = b.unita.length, tempi = [];
  assert.equal(partiti, 8 + nem + all); R.evoca(b, { tipo: 'lupo', n: 5, di: 'fenwald' }); assert.equal(b.unita.length, partiti + 5); assert.equal(R.trova(b, 'lupo' + 1).lato, 'n');
  while (!b.esito && performance.now() - t1 < 12000) { const a = performance.now(), u = R.attivo(b), q = R.automaticoGruppo(b), ms = performance.now() - a; assert(q !== b, 'fermo su ' + u.nome); b = q; g++; tempi.push(ms); if (ms > max) { max = ms; chi = `${u.nome} (${b.ev.filter((e) => e.t === 'turno').length} turni)`; }
    dim = Math.max(dim, JSON.stringify(b).length); const pos = new Set(); for (const v of b.unita) if (!v.via && (v.pf > 0 || R.eroe(v))) { const k = v.x + ',' + v.y; assert(!pos.has(k), 'due sulla stessa casella ' + v.nome); pos.add(k); assert(!R.blocca(b, v.x, v.y)); } }
  console.log(`${partiti + 5} creature: preparazione ${Math.round(t1 - t0)} ms, ${g} blocchi, ${b.round} round, blocco medio ${Math.round(tempi.reduce((a, c) => a + c, 0) / g)} ms, peggiore ${Math.round(max)} ms ${chi}, stato ${Math.round(dim / 1024)} KB, esito ${b.esito}`);
}
