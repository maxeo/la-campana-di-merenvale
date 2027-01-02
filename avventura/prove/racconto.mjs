// I messaggi e la barra del launcher, a orologio finto. Uso: node prove/racconto.mjs
import assert from 'node:assert/strict';
import { CODA, MINIMO, racconto } from '../launcher-racconto.js';
const PESI = { immagini: 76, suoni: 14, voci: 314 }, RETE = 'Non riesco a scaricare.';
/** x: numero = byte arrivati, 'ok' pronto, '' fermo, 'no' errore; il quarto: si lavora anche se per un attimo nessuno corre. */
const stato = (...x) => { const sospeso = x[3]; const gruppi = Object.keys(PESI).map((nome, i) => { const v = x[i], n = typeof v === 'number'; return { nome, obbligatorio: !i, totale: PESI[nome], stato: v === 'ok' ? 'pronti' : 'assenti', corso: n ? 'scarica' : '', fatti: n ? v : 0, mancano: v === 'ok' ? 0 : n ? PESI[nome] - v : PESI[nome], errore: v === 'no' ? RETE : null }; }); return { contenuti: { gruppi, lavora: !!sospeso || gruppi.some((g) => g.corso) } }; };
/** Fa scorrere il tempo a passi di 100 ms; `copione`: [millisecondo, stato]. */
function corri(copione, fino) {
  const r = racconto(), righe = []; let parte = 0, i = 0;
  for (let t = 0; t <= fino; t += 100) { while (copione[i]?.[0] <= t) r.vede(copione[i++][1], t); const m = r.riga(t), b = r.barra(); if (m?.testo !== righe.at(-1)?.testo) righe.push({ testo: m?.testo, da: t, errore: m?.errore }); if (b) { assert(b.parte >= parte && b.parte <= 1, 'la barra non torna indietro'); parte = b.parte; } }
  for (const [n, m] of righe.entries()) if (n + 1 < righe.length && m.testo && !righe[n + 1].errore) assert(righe[n + 1].da - m.da >= MINIMO, `«${m.testo}» resta poco`);
  return { r, righe, testi: righe.map((m) => m.testo).filter(Boolean), parte };
}

// il giro intero, con calma
let x = corri([[0, stato(0, '', '')], [5000, stato(76, '', '')], [8000, stato('ok', '', '', true)], [8100, stato('ok', 0, 0)], [20000, stato('ok', 14, 60)], [23000, stato('ok', 'ok', 60)], [40000, stato('ok', 'ok', 290)], [50000, stato('ok', 'ok', 314)], [56000, stato('ok', 'ok', 'ok')]], 80000);
assert.deepEqual(x.testi, ['Avvio scaricamento immagini', 'Immagini scaricate', 'Preparo le immagini', 'Immagini pronte', 'Avvio scaricamento musica', 'Avvio scaricamento voci', 'Musica scaricata', 'Preparo la musica', 'Musica pronta', 'Restano le voci', 'Finalizzazione voci', 'Voci scaricate', 'Preparo le voci', 'Voci pronte']);
assert(x.parte > 0.9999); assert.equal(x.righe.at(-1).testo, undefined, 'alla fine sparisce'); assert(x.righe.at(-1).da >= 56000 + CODA); assert.equal(x.r.attivo(80000), false);

// tutto in un lampo: si saltano i superati, e si è presto alla fine
x = corri([[0, stato(0, '', '')], [500, stato('ok', 0, 0)], [1000, stato('ok', 'ok', 'ok')]], 40000); assert(!x.testi.includes('Musica scaricata') && x.testi.includes('Preparo la musica') && x.testi.at(-1) === 'Voci pronte', x.testi.join()); assert(x.righe.at(-1).da < 1000 + 7 * MINIMO + CODA);

// mentre si preparano i file la barra non è piena
const r = racconto(); r.vede(stato('ok', 14, 314), 0); assert(r.barra().parte < 0.98); assert.deepEqual([r.barra().fatti, r.barra().totale], [328, 328]); r.vede(stato('ok', 'ok', 'ok'), 100); assert(r.barra().parte > 0.9999);

// un errore passa davanti subito, e l’altra continua; poi si riprova
x = corri([[0, stato('ok', 0, 0)], [300, stato('ok', 'no', 10)], [6000, stato('ok', 3, 100)], [12000, stato('ok', 'ok', 120)], [20000, stato('ok', 'ok', 'ok')]], 50000); const e = x.righe.find((m) => m.errore); assert.deepEqual([e.testo, e.da], ['Musica: scaricamento fermo', 300]); assert(x.testi.filter((m) => m === 'Avvio scaricamento musica').length === 2 && x.testi.at(-1) === 'Voci pronte');

// annullato e ripreso: la barra riparte da dov’era; se non c’è niente da fare si tace
x = corri([[0, stato('ok', 5, 100)], [3000, stato('ok', '', '')]], 20000); assert.equal(x.testi.at(-1), 'Scaricamento fermato');
x = corri([[0, stato('ok', 'ok', 'ok')]], 5000); assert.deepEqual(x.testi, []); assert.equal(x.r.barra(), null);
// già a metà si «riprende»; un primo scaricamento è un avvio anche se il primo sguardo arriva tardi
const meta = stato('ok', 'ok', ''); meta.contenuti.gruppi[2].mancano = 200; assert.equal(corri([[0, meta], [100, stato('ok', 'ok', 120)]], 1000).testi[0], 'Riprendo scaricamento voci'); assert.equal(corri([[0, stato('ok', 'ok', '')], [100, stato('ok', 'ok', 9)]], 1000).testi[0], 'Avvio scaricamento voci');
console.log('ok  i messaggi e la barra del launcher');
