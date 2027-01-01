// node prove/differenza.mjs target/differenze/fontane-0_3_12.json: rifà la traccia in JS fino a quel passo e mostra i campi diversi.
import { readFileSync } from 'node:fs';
import { comincia, passo } from './comune.mjs';
import { nuovaPartita, mossa, vista, allinea } from '../riferimento/motore.js';
const [, file, riga, fino] = /([a-z]+-\d+)_(\d+)_(-?\d+)\.json$/.exec(process.argv[2]), t = JSON.parse(readFileSync(new URL(`../tracce/${file}.jsonl`, import.meta.url), 'utf8').split('\n')[riga]);
const storia = (n) => JSON.parse(readFileSync(new URL(`../tracce/${n}.json`, import.meta.url), 'utf8')), con = (s, st) => ({ st, vista: vista(s, st) });
let b; if (file.startsWith('storia')) { const s = storia(t.storia); let st = t.st || nuovaPartita(s, t.avvio); for (let i = 0; i <= +fino; i++) if (!t.passi[i].err) st = mossa(s, st, t.passi[i].m); b = con(s, st); } else if (file.startsWith('allinea')) { const s = storia('ridotta-' + file.at(-1)); b = con(s, allinea(s, t.st).st); }
else { b = comincia(t); for (let i = 0; i <= +fino; i++) { const { errore, ...q } = passo(b, t.passi[i]); b = q; } }
console.log('mossa', JSON.stringify(t.passi?.[fino]?.az || t.passi?.[fino]?.m)); let n = 0;
const confronta = (a, c, dove) => { if (JSON.stringify(a) === JSON.stringify(c) || n > 30) return; if (a && c && typeof a === 'object' && typeof c === 'object') { for (const k of new Set([...Object.keys(a), ...Object.keys(c)])) confronta(a[k], c[k], dove + '.' + k); return; } n++; console.log(dove, '| JS', JSON.stringify(a), '| Rust', JSON.stringify(c)); };
confronta(JSON.parse(JSON.stringify(b)), JSON.parse(readFileSync(process.argv[2], 'utf8')), '');
