// Prova la geometria e il moto del dado: node prove/dado.mjs
import assert from 'node:assert/strict';
import { FACCE, VERTICI, APOTEMA, CONCA, D10, D20, gira, inAlto, prepara, posa, istante, margine } from '../dado.js';
const vicino = (a, b, e = 1e-9) => Math.abs(a - b) < e, dista = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]), LANCI = Number(process.argv[2]) || 12, t0 = performance.now();

assert.equal(VERTICI.length, 12); assert.equal(FACCE.length, 20); assert.deepEqual(FACCE.map((f) => f.numero).sort((a, b) => a - b), Array.from({ length: 20 }, (_, i) => i + 1));
for (let i = 0; i < 10; i++) { assert(FACCE[i].n.every((x, k) => vicino(x, -FACCE[i + 10].n[k]))); assert.equal(FACCE[i].numero + FACCE[i + 10].numero, 21); }
for (const f of FACCE) assert.equal(f.accanto.length, 3); assert.deepEqual(FACCE.find((f) => f.numero === 20).accanto.map((i) => FACCE[i].numero).sort((a, b) => a - b), [2, 8, 14]);
console.log('ok  icosaedro: 12 vertici, 20 facce, le opposte sommano a 21');

assert.equal(D10.vertici.length, 12); assert.equal(D10.facce.length, 10);
for (let i = 0; i < 5; i++) { assert(D10.facce[i].n.every((x, k) => vicino(x, -D10.facce[i + 5].n[k]))); assert.equal(D10.facce[i].numero + D10.facce[i + 5].numero, 9); }
for (const f of D10.facce) { const d = D10.vertici.map((v) => v[0] * f.n[0] + v[1] * f.n[1] + v[2] * f.n[2]); assert(f.v.every((k) => vicino(d[k], D10.apotema))); assert.equal(d.filter((x) => x > D10.apotema - 1e-9).length, 4); } // facce piane, e il solido sta tutto dietro
assert.deepEqual(D10.facce.map((f) => f.numero).sort(), [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
console.log('ok  d10: 12 vertici, 10 facce piane, le opposte sommano a 9');

/** Il lancio intero: finisce col numero in alto, piatto sul fondo, senza scatti e senza entrare nel bronzo. */
function controlla(l, numeri, animato = true, tavolo = animato, solido = D20) {
  const { vertici: VERTICI, apotema: APOTEMA } = solido;
  let bordo = 9, salto = 0, giro = 0, stretto = 9, fuori = 0;
  l.fili.forEach((f, i) => {
    const u = istante(f, 1), a = inAlto(u.q, solido); assert.equal(a.numero, numeri[i]); assert(a.z > 0.999999, 'piatto: ' + a.z); assert(vicino(u.p[2], APOTEMA, 1e-6)); for (const v of VERTICI) { const w = gira(u.q, v), x = [w[0] + u.p[0], w[1] + u.p[1], w[2] + u.p[2]]; assert(x[2] > -1e-6); if (x[2] < .1) assert(Math.hypot(x[0], x[1]) <= CONCA.fondo + 0.12, 'poggia sul fondo'); }
    if (animato) { const q = inAlto(f[0].q, solido); for (const x of f) bordo = Math.min(bordo, margine(x.p)); assert(margine(f.at(-1).p) === 9, 'finisce dentro'); if (tavolo) { assert(Math.hypot(...f[0].p.slice(0, 2)) > CONCA.labbro + 1, 'aspetta fuori'); assert(vicino(f[0].p[2], CONCA.tavolo + APOTEMA, 1e-9) && q.z > 0.999999, 'poggia sul tavolo'); assert(solido === D20 ? !numeri.includes(q.numero) : numeri[i] !== q.numero, 'il risultato si vede prima'); } }
    const prima = new Set(); for (let k = 1; k < f.length; k++) { salto = Math.max(salto, dista(f[k].p, f[k - 1].p)); const c = Math.abs(f[k].q.reduce((s, x, j) => s + x * f[k - 1].q[j], 0)); giro = Math.max(giro, 2 * Math.acos(Math.min(1, c)));
      if (k > f.length - 12) prima.add(inAlto(f[k].q, solido).numero); for (const v of VERTICI) { const w = gira(f[k].q, v), x = [w[0] + f[k].p[0], w[1] + f[k].p[1], w[2] + f[k].p[2]], r = Math.hypot(x[0], x[1]); fuori = Math.max(fuori, r <= CONCA.fondo ? -x[2] : x[2] < CONCA.alta && Math.hypot(f[k].p[0], f[k].p[1]) < CONCA.orlo ? Math.min(Math.hypot(r, x[2] - CONCA.c) - CONCA.s, r > CONCA.orlo ? CONCA.alta - x[2] : 9) : 0); } }
    if (animato) assert(prima.size === 1, 'il numero cambia all’ultimo');
  });
  for (let i = 0; i < l.fili.length; i++) for (let j = i + 1; j < l.fili.length; j++) for (let k = 0; k <= 400; k++) stretto = Math.min(stretto, dista(istante(l.fili[i], k / 400).p, istante(l.fili[j], k / 400).p));
  if (animato) assert(bordo >= 0.97, 'attraversa il bordo: ' + bordo); assert(stretto >= 1.98, 'dadi sovrapposti: ' + stretto); assert(fuori < 0.12, 'nel bronzo di ' + fuori); assert(salto < 0.4, 'scatto di ' + salto); return { bordo, salto, giro, stretto, fuori };
}
let peggio = { salto: 0, giro: 0, fuori: 0, stretto: 9, bordo: 9 }, fermi = 0, tutti = 0, ms = 0, piuLento = 0; const az = [], giri = [], dure = [], partenze = new Set();
const conta = (numeri, o) => { const t = performance.now(), l = prepara(numeri, o), d = performance.now() - t; ms += d; piuLento = Math.max(piuLento, d); tutti++; if (!l.dura) { fermi++; console.log('senza moto', numeri, JSON.stringify(o)); return l; } az.push(Math.abs(l.az)); giri.push(Math.abs(l.giri)); dure.push(l.dura); const c = controlla(l, numeri, l.dura > 0, l.dura > 0 && !o.da, o.solido); for (const k of ['salto', 'giro', 'fuori']) peggio[k] = Math.max(peggio[k], c[k]); for (const k of ['stretto', 'bordo']) peggio[k] = Math.min(peggio[k], c[k]); return l; };
const media = (l) => (l.reduce((a, b) => a + b, 0) / l.length).toFixed(2), stato = (che) => console.log(`${che}: ${tutti} lanci, ${fermi} senza moto; durata ${media(dure)} s, giri ${(media(giri) / 6.283).toFixed(2)}, sguardo girato ${media(az)} (max ${Math.max(...az).toFixed(2)}) rad; preparazione ${(ms / tutti).toFixed(0)} ms, peggiore ${piuLento.toFixed(0)}; per passo al più ${peggio.salto.toFixed(2)} e ${peggio.giro.toFixed(2)} rad; nel bronzo ${peggio.fuori.toFixed(3)}; distanza minima ${peggio.stretto.toFixed(3)}; dal bordo ${peggio.bordo.toFixed(2)}`);
for (let n = 1; n <= 20; n++) for (let s = 0; s < LANCI; s++) partenze.add(conta([n], { seme: n * 1000 + s }).fili[0][20]?.p.join()); assert.equal(partenze.size, 20 * LANCI, 'ogni lancio è diverso'); stato('ok  un dado');
for (let n = 1; n <= 20; n++) for (let s = 0; s < Math.ceil(LANCI / 3); s++) conta([n, 1 + ((n * 7 + s * 5) % 20)], { seme: n * 77 + s, vale: s % 2 }); stato('ok  due dadi');
const q = [0, 0, 0, 1], M = CONCA.alta + 1.25; for (const [R, z] of [[3, M], [5.2, M], [6.6, M], [6.35, 1.6]]) for (let k = 0; k < 12; k++) { const a = (k / 12) * 6.283, b = a + [0, 0.9, 2.6][k % 3], p = [-Math.cos(a) * R, -Math.sin(a) * R, z]; conta(k % 2 ? [1 + k] : [1 + k, 20 - k], { seme: k, da: [{ p, q }, { p: [p[0] - Math.sin(a) * 2.25, p[1] + Math.cos(a) * 2.25, z], q }], verso: [Math.cos(b), Math.sin(b)] }); } stato('ok  trascinato');
for (let n = 1; n <= 100; n += LANCI < 12 ? 3 : 1) { const l = conta([Math.floor((n % 100) / 10), n % 10], { seme: n * 31, solido: D10 }); assert(l.az > -3.2 && l.az < 3.2); } stato('ok  due d10');
for (const numeri of [[7], [20, 1], [3, 9, 18]]) controlla(posa(numeri), numeri, false); controlla(posa([0, 1], { solido: D10 }), [0, 1], false, false, D10); assert.equal(fermi, 0, 'lanci senza moto');
console.log(`Tutto bene in ${((performance.now() - t0) / 1000).toFixed(1)} s`);
