// Prove dei suoni senza browser: file, fonti e licenze, livelli, attacchi e code senza scatti, giri continui, e quali suoni nascono dagli eventi. Serve ffmpeg. Uso: node prove/suoni.mjs
import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import * as S from '../suoni.js';
import { ARMI, CREATURE, MAGIE } from '../schede.js';
import { prepara } from '../dado.js';

const QUI = path.dirname(fileURLToPath(import.meta.url)), CASA = path.join(QUI, '../suoni'), D = JSON.parse(readFileSync(path.join(CASA, 'suoni.json'), 'utf8')), t0 = Date.now(); let no = 0;
async function prova(nome, f) { try { const r = await f(); console.log('ok  ' + nome + (r ? ': ' + r : '')); } catch (e) { no++; console.log('NO  ' + nome + '\n    ' + e.message.split('\n').slice(0, 12).join('\n    ')); } }
const SR = 48000, dec = (x) => 20 * Math.log10(x + 1e-9);
const campioni = (f, canali = 1) => new Promise((ok, ko) => execFile('ffmpeg', ['-v', 'error', '-threads', '1', '-i', path.join(CASA, f), '-ac', String(canali), '-ar', String(SR), '-f', 'f32le', '-'], { encoding: 'buffer', maxBuffer: 1e8, windowsHide: true }, (e, o) => (e ? ko(e) : ok(new Float32Array(o.buffer, o.byteOffset, o.length >> 2)))));
const lufs = (f) => new Promise((ok, ko) => execFile('ffmpeg', ['-hide_banner', '-nostats', '-threads', '1', '-i', path.join(CASA, f), '-af', 'ebur128=peak=true', '-f', 'null', '-'], { windowsHide: true, maxBuffer: 1e8 }, (e, _, t) => { if (e) return ko(e); const s = t.slice(t.lastIndexOf('Summary')); ok({ i: +/I:\s+(-?[\d.]+)/.exec(s)[1], picco: +/Peak:\s+(-?[\d.]+)/.exec(s)[1] }); }));
async function tutti(l, f) { const o = [], coda = [...l.entries()]; await Promise.all([0, 1, 2].map(async () => { for (let x; (x = coda.shift()); ) o[x[0]] = await f(x[1]); })); return o; }
const effetti = Object.entries(D.effetti), fEffetti = effetti.flatMap(([n, x]) => x.file.map((f) => ({ n, f, x }))), fondi = Object.entries(D.fondi).map(([n, x]) => ({ n, f: x.file, x })), musica = Object.entries(D.musica).filter(([, x]) => x?.file).map(([n, x]) => ({ n, f: x.file, x })), voci = [...fEffetti, ...fondi, ...musica];

await prova('ogni file c’è, nessuno avanza, peso sotto 25 MB', () => {
  const manca = voci.filter((v) => !existsSync(path.join(CASA, v.f))).map((v) => v.f); assert.deepEqual(manca, []); const usati = new Set(voci.map((v) => v.f)), trovati = ['effetti', 'ambiente', 'musica'].flatMap((c) => readdirSync(path.join(CASA, c)).map((f) => `${c}/${f}`));
  assert.deepEqual(trovati.filter((f) => !usati.has(f)), []); const peso = voci.reduce((s, v) => s + statSync(path.join(CASA, v.f)).size, 0); assert(peso < 25e6); return `${voci.length} file, ${(peso / 1e6).toFixed(1)} MB`;
});
await prova('fonte, autore e licenza di ogni file; solo CC0, pubblico dominio, CC-BY o nostri', () => {
  for (const v of voci) for (const k of v.x.fonti || [null]) { const f = k ? D.fonti[k] : v.x; assert(f?.autore && f.licenza && f.titolo, v.f + ': fonte incompleta'); assert.match(f.licenza, /^(CC0|Pubblico dominio|CC-BY-\d\.\d|Fatto da noi)$/, v.f); if (f.licenza !== 'Fatto da noi') assert.match(f.pagina || '', /^https:/, v.f); }
  return Object.values(D.fonti).map((f) => f.licenza).reduce((m, l) => m.set(l, (m.get(l) || 0) + 1), new Map()).entries().toArray().map(([l, n]) => `${l} ×${n}`).join(', ');
});
await prova('ogni luogo ha il suo ambiente e ogni ambiente ha i suoi suoni', () => {
  const luoghi = [...new Set(readFileSync(path.join(QUI, '../regia.js'), 'utf8').matchAll(/fondale: '(\w+)'/g).map((m) => m[1])), ...Object.keys(JSON.parse(readFileSync(path.join(QUI, '../capitolo1.json'), 'utf8')).luoghi || {})];
  for (const l of luoghi) assert(D.ambienti[S.ambienteDi(D, l, 'scena')], 'senza ambiente: ' + l); for (const v of ['inizio', 'fine', 'battaglia']) for (const l of ['piazza', 'cisterna']) assert(D.ambienti[S.ambienteDi(D, l, v)]); for (const l of ['', 'piazza']) assert.equal(S.ambienteDi(D, l, 'nuova'), 'titolo', 'scegliendo il personaggio resta il brano del menu');
  for (const [n, a] of Object.entries(D.ambienti)) { for (const f of Object.keys(a.fondi)) assert(D.fondi[f], n + ': ' + f); for (const [s, da, a2] of a.sparsi) assert(D.effetti[s] && a2 > da * 1.8, `${n}: ${s} manca o torna a intervalli troppo regolari`); assert(a.musica === null || a.musica in D.musica, n); }
});
await prova('gli eventi di battaglia chiamano suoni che esistono', () => {
  const C = (e, da, altro) => S.daBattaglia({ e, da, ...altro }, mira, 'cisterna'), nomi = new Set(); let mira = new Map(); const dopo = (e, da, a) => { mira = new Map(); const g = C(e, da), d = C({ t: 'danno', id: 'x', n: 5 }); [...g, ...d].forEach((s) => nomi.add(s.nome)); assert.equal([...g, ...d].map((s) => s.nome).join(' '), a); };
  dopo({ t: 'attacco', da: 's', a: 'x', tipo: 'taglio' }, { armi: ['spada_lunga'] }, 'fendente colpo_taglio'); dopo({ t: 'attacco', a: 'x', tipo: 'perforante', lontano: true }, { armi: ['spada_corta', 'arco_corto'] }, 'arco colpo_punta'); dopo({ t: 'attacco', a: 'x', tipo: 'perforante', lontano: true }, { armi: ['spada_due_mani', 'balestra'] }, 'balestra colpo_punta');
  dopo({ t: 'attacco', a: 'x', tipo: 'contundente' }, { armi: ['mazza'] }, 'fendente colpo_botta'); dopo({ t: 'attacco', a: 'x', tipo: 'perforante' }, { tipo: 'ratto' }, 'morso'); dopo({ t: 'attacco', a: 'x', tipo: 'contundente' }, { tipo: 'melma' }, 'melma'); dopo({ t: 'attacco', a: 'x', tipo: 'freddo', lontano: true }, {}, 'colpo_magia');
  for (const m of Object.keys(MAGIE)) { const s = C({ t: 'magia', magia: m }); if (MAGIE[m].genere === 'cura') assert.equal(s.length, 0); else assert(D.effetti[s[0].nome], m); } for (const a of [...Object.values(ARMI).map((x) => x.tipo), ...Object.values(CREATURE).map((x) => x.attacco.tipo)]) assert(D.effetti[S.attacco({ tipo: a }).colpo], a);
  for (const t of ['cade', 'rete', 'salva', 'incontro', 'calma', 'cosa', 'cura']) for (const s of C({ t, id: 'x' })) nomi.add(s.nome); assert.deepEqual(C({ t: 'cura', id: 'x', n: 4 }, null, { dopo: { t: 'testo', testo: 'Sera beve una pozione: 4 punti ferita.' } }).map((s) => s.nome), ['pozione', 'cura']);
  const p = C({ t: 'muovi', id: 'x', via: Array(40).fill([0, 0]) }); assert(p.length <= 6 && p.at(-1).fra > p[0].fra); p.forEach((s) => nomi.add(s.nome)); for (const e of [{ t: 'oggetto' }, { t: 'diario' }, { t: 'livello' }, { t: 'riposo' }, { t: 'opposta', ok: false }]) nomi.add(S.daNotizia(e)); assert.equal(S.daNotizia({ t: 'danno' }), null);
  for (const n of [...nomi, 'fine_turno', 'turno_mio', 'scelta', 'no', 'apri', 'chiudi', 'dado_urto', 'dado_tocco', 'dado_vetro', 'prova_riuscita', 'prova_fallita', 'prova_venti', 'prova_uno']) assert(D.effetti[n], 'manca ' + n);
});
await prova('gli urti del dado vengono dalla simulazione', () => {
  let n = 0, forti = 0; const N = 8; for (let s = 0; s < N; s++) { const l = prepara(s % 2 ? [7] : [4, 15], { seme: 90 + s }); assert(l.urti.length > 6); let p = 0; for (const u of l.urti) { assert(u.t >= p && u.t <= 1.001 && u.v > .4, 'urto fuori posto'); p = u.t; const x = S.daUrto({ forza: u.v / 17, vetro: u.vetro }); assert(D.effetti[x.nome] && x.forza > 0 && x.forza <= 1); if (x.nome === 'dado_urto') forti++; n++; } assert(l.urti[0].t * l.dura > .25, 'un urto prima di arrivare nella conca'); }
  assert(S.daUrto({ forza: .9 }).scuro > S.daUrto({ forza: .2 }).scuro); return `${(n / N).toFixed(0)} urti a lancio, ${(forti / N).toFixed(0)} forti`;
});
await prova('preferenze rovinate tornano a posto', () => { assert.deepEqual(S.regola(null), S.VOLUMI); assert.deepEqual(S.regola({ effetti: 3, ambiente: 'x', musica: .2 }), { ...S.VOLUMI, musica: .2 }); });
await prova('effetti: livello uniforme, nessun taglio, inizio e fine senza scatti', async () => {
  const mali = [], forze = []; await tutti(fEffetti, async ({ f, n }) => {
    const x = await campioni(f); let picco = 0, e = 0, k = 0; const m = .06 * SR; let s = 0; for (let i = 0; i < x.length; i++) { picco = Math.max(picco, Math.abs(x[i])); s += x[i] ** 2 - (i >= m ? x[i - m] ** 2 : 0); e = Math.max(e, s); if (Math.abs(x[i]) > .98) k++; }
    const r = dec(Math.sqrt(e / Math.min(m, x.length))); forze.push(r); const ini = Math.abs(x[0]), fine = Math.max(...x.slice(-24).map(Math.abs)); if (dec(picco) > -1 || k) mali.push(`${f} picco ${dec(picco).toFixed(1)}`); if (r < -27 || r > -9) mali.push(`${f} forza ${r.toFixed(1)}`); if (ini > .03 || fine > .012) mali.push(`${f} scatto ${ini.toFixed(3)} ${fine.toFixed(3)}`); if (x.length > 9 * SR) mali.push(f + ' troppo lungo');
  }); assert.deepEqual(mali, []); forze.sort((a, b) => a - b); return `il tratto più forte va da ${forze[0].toFixed(1)} a ${forze.at(-1).toFixed(1)} dB`;
});
await prova('fondi: −26 LUFS, senza buchi, e il giro incrociato non si sente', async () => {
  const mali = [], r = await tutti(fondi, async ({ f, n }) => {
    const [l, x] = [await lufs(f), await campioni(f)]; if (Math.abs(l.i + 26) > 1.2 || l.picco > -1.5) mali.push(`${n} ${l.i} LUFS, picco ${l.picco}`); const w = SR, giro = (.85 * x.length) | 0, inc = 2.5 * SR, y = new Float32Array(giro + 30 * SR - inc); y.set(x.subarray(x.length - giro)); for (let i = 0; i < 30 * SR; i++) { const q = Math.min(1, i / inc), p = giro - inc + i; y[p] = i < inc ? y[p] * Math.cos((q * Math.PI) / 2) + x[i] * Math.sin((q * Math.PI) / 2) : x[i]; }
    const e = []; for (let i = 0; i + w < y.length; i += w / 2) { let s = 0; for (let k = i; k < i + w; k++) s += y[k] ** 2; e.push(dec(Math.sqrt(s / w))); } const g = Math.round((giro - inc) / (w / 2)), qui = e.slice(g, g + 5), altri = [...e.slice(0, g), ...e.slice(g + 5)]; if (Math.min(...qui) < Math.min(...altri) - 2 || Math.max(...qui) > Math.max(...altri) + 2) mali.push(`${n}: il giro si sente (${qui.map((v) => v.toFixed(0))} contro ${Math.min(...altri).toFixed(0)}…${Math.max(...altri).toFixed(0)})`); if (Math.min(...e) < -58) mali.push(n + ': un buco');
    let salto = 0, medio = 0; for (let i = 1; i < y.length; i++) { const d = Math.abs(y[i] - y[i - 1]); medio += d; if (d > salto) salto = d; } if (salto > .25) mali.push(`${n}: scatto ${salto.toFixed(2)}`); return `${n} ${l.i}`;
  }); assert.deepEqual(mali, []); return r.join(', ');
});
await prova('fondi: niente che torni a tempo (fontana, gente, aria)', async () => {
  const r = await tutti(fondi.filter((x) => ['folla', 'tavolata', 'fontana', 'aria', 'stanza'].includes(x.n)), async ({ f, n }) => { // somiglianza fra il fondo e sé stesso spostato di 1–12 s, sopra 1,5 kHz e su tutta la gamma; lo sfregamento della vecchia fontana dava 0,4
    const x = await campioni(f), P = SR / 100, m = Math.floor(x.length / P); let peggio = 0, dove = 0;
    for (const alto of [false, true]) {
      const e = new Float64Array(m); let q = 0; for (let i = 0; i < m; i++) { let s = 0; for (let k = i * P; k < (i + 1) * P; k++) { q += .18 * (x[k] - q); s += Math.abs(alto ? x[k] - q : x[k]); } e[i] = Math.log(s / P + 1e-6); }
      const w = 150, l = new Float64Array(m - 2 * w); let s = 0; for (let i = 0; i < 2 * w; i++) s += e[i]; for (let i = w; i < m - w; i++) { l[i - w] = e[i] - s / (2 * w); s += e[i + w] - e[i - w]; } let v = 0; for (const y of l) v += y * y; v /= l.length;
      for (let g = 100; g <= 1200; g++) { let c = 0; for (let i = 0; i + g < l.length; i++) c += l[i] * l[i + g]; c /= (l.length - g) * v; if (c > peggio) { peggio = c; dove = g / 100; } }
    } assert(peggio < .22, `${n}: si ripete ogni ${dove} s (${peggio.toFixed(2)})`); return `${n} ${peggio.toFixed(2)}`;
  }); return r.join(', ');
});
await prova('dettagli sparsi: intervalli molto diversi e distanze diverse; passi e urti con molte varianti', () => {
  for (const [n, a] of Object.entries(D.ambienti)) for (const s of a.sparsi) assert(s[4] === undefined || (s[4] > 0 && s[4] <= 1), `${n}: ${s[0]}`); for (const n of ['passo', 'dado_urto', 'dado_tocco']) assert(D.effetti[n].file.length >= 6, n);
  for (let n = 1; n <= 12; n++) { let u, prima = -1; const viste = new Set(); for (let k = 0; k < 400; k++) { let i; [i, u] = S.variante(n, u); assert(i >= 0 && i < n && (n === 1 || i !== prima), `variante ${i} di ${n}`); viste.add(prima = i); } assert.equal(viste.size, n); }
  const l = Array.from({ length: 200 }, () => S.distanza(.7)); assert(l.every((x) => x.forza > .3 && x.forza <= 1 && x.scuro > 1500)); assert(Math.max(...l.map((x) => x.forza)) / Math.min(...l.map((x) => x.forza)) > 1.6); assert.equal(S.distanza(0).scuro, undefined);
});
if (musica.length) await prova('musica: livello e picco', async () => { const mali = []; const r = await tutti(musica, async ({ f, n }) => { const l = await lufs(f); if (l.picco > -.5 || Math.abs(l.i + 21) > 1) mali.push(`${n} ${l.i} LUFS, picco ${l.picco}`); return `${n} ${l.i}`; }); assert.deepEqual(mali, []); return r.join(', '); }); else console.log('--  musica: i brani non ci sono ancora');
console.log(`${no ? no + ' prove fallite' : 'Tutto bene'} in ${((Date.now() - t0) / 1000).toFixed(1)} s`); process.exit(no ? 1 : 0);
