// Uso: node prove/simula.mjs [n]. Prova regole.js: scontri automatici, azioni a caso, esplorazione.
// Ogni scenario gira in un processo suo; `node prove/simula.mjs n fontana sera auto` ne lancia uno solo.
import { PERSONAGGI, MAGIE, ARMI, livello5 } from '../schede.js';
import { MAPPE } from '../mappe.js';
import * as R from '../regole.js';
const N = +process.argv[2] || 300, errori = new Map(), segna = (k, d = '') => { const e = errori.get(k) || { n: 0, d }; e.n++; errori.set(k, e); };
export const GRUPPI = { sera: ['sera', 'fenwald', 'pizzik', 'hilde'], fenwald: ['fenwald', 'sera', 'pizzik', 'hilde'], pizzik: ['pizzik', 'sera', 'fenwald', 'renzo'], kaelos: ['kaelos', 'sera', 'fenwald', 'pizzik'] };
const squadra = (k, l5) => GRUPPI[k].map((i) => (l5 ? livello5(PERSONAGGI[i]()) : PERSONAGGI[i]()));
function controlla(b, az, dove) {
  const S = (m) => segna(m, dove + ' ' + JSON.stringify(az) + ' ' + b.log.slice(-2).join(' | '));
  const pos = new Set();
  for (const u of b.unita) {
    if (!Number.isFinite(u.pf) || u.pf < 0 || u.pf > u.pfMax) S('pf fuori scala');
    if (u.via) continue; if (R.blocca(b, u.x, u.y)) S('dentro un muro');
    if (u.pf > 0 || u.lato === 'g') { const k = u.x + ',' + u.y; if (pos.has(k)) S('due creature sulla stessa casella'); pos.add(k); }
    for (const s in u.slot || {}) if (u.slot[s] < 0) S('slot negativi'); if (u.az && (u.az.mov < 0 || u.az.azione < 0 || u.az.bonus < 0)) S('risorse del turno negative');
  }
  if (b.log.slice(-12).some((l) => /NaN|undefined|null/.test(l))) S('testo rotto'); const j = JSON.stringify(b); if (j !== JSON.stringify(JSON.parse(j))) S('non serializzabile');
  if (b.fase === 'battaglia' && !b.esito && !R.attivo(b)) S('nessuno di turno');
}
const pesca = (r, l) => l[Math.floor(R.caso(r) * l.length)];
function aCaso(b, r) {
  const u = R.attivo(b), t = ['muovi', 'attacca', 'magia', 'scatto', 'schiva', 'disimpegno', 'nascondi', 'mani', 'vento', 'pozione', 'usa', 'punisci', 'soccorri', 'libera', 'fine'], k = pesca(r, t), a = pesca(r, b.unita).id;
  const x = Math.floor(R.caso(r) * b.w), y = Math.floor(R.caso(r) * b.h);
  return { t: k, x, y, a: R.caso(r) < 0.8 ? a : undefined, arma: pesca(r, u.armi || Object.keys(ARMI)), id: pesca(r, u.magie?.length ? u.magie : Object.keys(MAGIE)), cosa: pesca(r, b.cose)?.id };
}
export function combatti(b, r, folle) {
  let g = 0, stesso = 0, testo = null; // testo: lo stato già scritto in JSON, valido finché b non cambia
  while (!b.esito && b.fase === 'battaglia') {
    if (++g > 3000) { segna('scontro infinito', b.log.slice(-4).join(' | ')); break; }
    const u = R.attivo(b), rnd = folle && u.lato === 'g', az = rnd ? (R.caso(r) < 0.15 ? { t: 'fine' } : aCaso(b, r)) : R.decidi(b); let q;
    const prima = (testo ??= JSON.stringify(b)); try { q = R.agisci(b, az); } catch (e) { segna('eccezione ' + e.message, JSON.stringify(az) + e.stack.split('\n')[1]); q = R.agisci(b, { t: 'fine' }); }
    if (JSON.stringify(b) !== prima) segna('agisci ha toccato lo stato ricevuto', JSON.stringify(az));
    if (q.errore) { if (!rnd) { segna('scelta automatica rifiutata: ' + q.errore, u.nome + JSON.stringify(az)); q = R.agisci(b, { t: 'fine' }); } else { const { ev, errore, ...x } = q, { ev: e2, ...y } = b; delete y.errore; if (JSON.stringify(x) !== JSON.stringify(y)) segna('azione rifiutata ma stato cambiato', JSON.stringify(az)); continue; } }
    if (!rnd && az.t !== 'fine') { if (++stesso > 40) { segna('turno senza fine', u.nome + JSON.stringify(az)); q = R.agisci(b, { t: 'fine' }); } } else stesso = 0;
    b = q; testo = null; controlla(b, az, u.nome);
  }
  return b;
}
export function esplora(b, r, dici) {
  const io = b.unita[0].id, ordine = ['porta_deposito', 'casse', 'porta_scala', 'porta_vasca', 'chiave', 'porta_cisterna', 'condotto', 'porta_conca', 'conca'];
  for (const id of ordine) for (let i = 0; i < 12; i++) {
    if (b.esito) return b; if (b.fase === 'battaglia') { b = combatti(b, r); i--; continue; }
    const o = b.cose.find((c) => c.id === id), chi = b.unita.find((u) => u.lato === 'g' && u.pf > 0); if (!chi) return b; if (R.dist(chi, o) <= 1) { const q = R.agisci(b, { t: 'usa', di: chi.id, cosa: id }); if (dici) console.log(id, q.errore || 'ok', q.fase); if (q.errore) segna('esplora: ' + q.errore, id); b = q; controlla(b, id, 'esplora'); break; }
    const t = R.raggiungibili({ ...b, unita: b.unita.filter((v) => v === chi || v.lato !== 'g') }, chi, 999), k = Object.keys(t).filter((q) => !t[q].pieno && b.visti[q]).map((q) => q.split(',').map(Number)).sort((p, q) => R.dist({ x: p[0], y: p[1] }, o) - R.dist({ x: q[0], y: q[1] }, o) || t[p.join()].c - t[q.join()].c)[0];
    const q = R.agisci(b, { t: 'muovi', di: chi.id, x: k[0], y: k[1] }); if (q.errore) { segna('esplora: ' + q.errore, id + k); break; } b = q; controlla(b, id, 'esplora');
    if (i === 11) segna('esplora: non arrivo a ' + id);
  }
  return b;
}
const MODI = { auto: [0, 0], caso: [0, 1], livello5: [1, 1] };
function scenario(dove, k, modo) {
  const r0 = { s: 99 }, [l5, folle] = MODI[modo], q = { vinte: 0, perse: 0, round: 0, salvate: 0, aTerra: 0, morti: 0 };
  for (let i = 0; i < (folle ? Math.ceil(N / 6) : N); i++) {
    let b = R.nuovaBattaglia(MAPPE[dove], squadra(k, l5), { s: i * 104729 + 1 }); b.pozioni = dove === 'fontana' ? 0 : 2; controlla(b, 0, 'inizio');
    b = dove === 'fontana' ? combatti(b, r0, folle) : esplora(b, r0);
    q.vinte += dove === 'fontana' ? b.esito === 'vinta' : !!b.segni.conca; q.perse += b.esito === 'persa'; q.round += b.round; q.salvate += b.segni.salve || 0;
    q.aTerra += b.unita.filter((u) => u.lato === 'g' && u.pf <= 0).length; q.morti += b.unita.filter((u) => u.morto).length;
  }
  for (const c in q) q[c] = +(q[c] / (folle ? Math.ceil(N / 6) : N)).toFixed(2); return q;
}
if (process.argv[3] === 'traccia') { const b = R.nuovaBattaglia(MAPPE.cisterna, squadra('sera'), { s: 5 }); b.pozioni = 2; const f = esplora(b, { s: 1 }, 1); console.log(f.fase, f.esito, f.segni, f.log.length, [...errori]); }
else if (process.argv[3]) console.log(JSON.stringify({ q: scenario(...process.argv.slice(3)), e: [...errori] }));
else {
  const { execFile } = await import('node:child_process'), lavori = [];
  for (const k in GRUPPI) { for (const m in MODI) lavori.push(['fontana', k, m]); lavori.push(['cisterna', k, 'auto']); }
  const conta = {}, tutti = new Map(), coda = [...lavori];
  await Promise.all(Array.from({ length: 10 }, async () => { for (let l; (l = coda.shift()); ) await new Promise((ok) => execFile(process.execPath, [process.argv[1], N, ...l], { timeout: 100000, maxBuffer: 1e8 }, (err, o) => { try { const x = JSON.parse(o); conta[l.join(' ')] = x.q; for (const [m, e] of x.e) { const t = tutti.get(m) || { n: 0, d: e.d }; t.n += e.n; tutti.set(m, t); } } catch { tutti.set('processo fallito ' + l.join(' '), { n: 1, d: String(err) }); } ok(); })); }));
  console.table(conta); for (const [k, e] of tutti) console.log(e.n, k, '::', e.d.slice(0, 400)); console.log(tutti.size ? 'CI SONO ERRORI' : 'tutto a posto'); process.exitCode = tutti.size ? 1 : 0;
}
