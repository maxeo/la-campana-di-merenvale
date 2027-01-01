// Ciò che serve a generare e ripetere le tracce: impronta dello stato, squadre, mappe di prova.
import { createHash } from 'node:crypto';
import { PERSONAGGI, MAGIE, livello5 } from '../riferimento/schede.js';
import { MAPPE } from '../riferimento/mappe.js';
import * as R from '../riferimento/regole.js';

/** JSON con le chiavi in ordine: lo stesso testo che produce Rust. */
export const canonico = (v) => v === null || typeof v !== 'object' ? JSON.stringify(v) ?? 'null' : Array.isArray(v) ? '[' + v.map(canonico).join(',') + ']' : '{' + Object.keys(v).filter((k) => v[k] !== undefined).sort().map((k) => JSON.stringify(k) + ':' + canonico(v[k])).join(',') + '}';
export const impronta = (b) => { const { ev, errore, ...x } = b; return createHash('sha256').update(canonico(x)).digest('hex').slice(0, 16); };
/** Un caso a parte dai dadi della battaglia. */
export const pesca = (r, l) => l[Math.floor(R.caso(r) * l.length)];

export const TUTTE = Object.keys(MAGIE);
/** 'sera', 'sera5' (livello 5) o 'fenwald5*' (livello 5 con ogni incantesimo e pochi slot bassi, per arrivare a spendere quelli di quarto). */
export const scheda = (n) => { const m = /^([a-z]+)(5?)(\*?)$/.exec(n), p = m[2] ? livello5(PERSONAGGI[m[1]]()) : PERSONAGGI[m[1]](); return m[3] ? { ...p, magie: TUTTE, slot: { 1: 1, 3: 1, 4: 2 } } : p; };
/** Le schede di una squadra; i doppioni prendono un numero. */
export const squadra = (l) => l.map((n, i) => { const p = scheda(n); return l.findIndex((q) => q.match(/^[a-z]+/)[0] === p.id) < i ? { ...p, id: p.id + i, nome: p.nome + ' ' + i } : p; });

const recinto = (w, h, s, colonne = 0.05, ingombri = 0.05) => { const r = { s }; return Array.from({ length: h }, (_, y) => Array.from({ length: w }, (_, x) => (!x || !y || x === w - 1 || y === h - 1 ? '#' : R.caso(r) < colonne ? 'O' : R.caso(r) < ingombri ? '%' : '.')).join('')); };
/** La stessa mappa di avventura/prove/folla.mjs. */
const CELLE_FOLLA = (() => { const r = { s: 4 }; return Array.from({ length: 60 }, (_, y) => Array.from({ length: 80 }, (_, x) => (!x || !y || x === 79 || y === 59 ? '#' : R.caso(r) < 0.05 ? 'O' : R.caso(r) < 0.05 ? '%' : '.')).join('')); })();
export const folla = (nemici, alleati) => ({ id: 'campo', celle: CELLE_FOLLA, gruppo: [[40, 30]], nemici: [0, 1, 2, 3].map((i) => ({ tipo: ['lupo', 'annegato', 'ratto', 'lupo'][i], n: Math.round(nemici / 4), gruppo: 'b' + i, x: [12, 68, 14, 66][i], y: [10, 12, 48, 50][i] })), alleati: [{ tipo: 'lupo', n: alleati, gruppo: 'amici', x: 40, y: 34 }] });
export const EROI_FOLLA = ['sera5', 'fenwald5', 'pizzik5', 'hilde5', 'renzo5', 'sera5', 'renzo5', 'hilde5'];
export const mappaProva = (s) => {
  const r = { s: s * 31 + 7 }, celle = recinto(18, 13, s * 17 + 3, 0.04, 0.1);
  const vuota = (x, y) => { celle[y] = celle[y].slice(0, x) + '.' + celle[y].slice(x + 1); return { x, y }; }, dove = () => vuota(1 + Math.floor(R.caso(r) * 16), 1 + Math.floor(R.caso(r) * 11));
  return {
    id: 'prova' + s, celle, buio: s % 3 === 0, lume: s % 3 === 0 && s % 2 ? 3 : undefined, luci: [{ ...dove(), r: 3 }], gruppo: [[3, 6], [3, 5], [3, 7], [2, 6], [2, 5]],
    nemici: [{ tipo: 'ratto', n: 3, ...dove(), gruppo: 'a' }, { tipo: 'annegato', ...dove() }, { tipo: 'melma', ...dove(), solo: true }, { tipo: 'lupo', n: 2, ...dove(), gruppo: 'dorme', sveglio: s % 2 === 0 }],
    alleati: s % 2 ? [{ tipo: 'lupo', n: 2, x: 4, y: 6, gruppo: 'amici', auto: s % 4 === 1 }] : [],
    civili: [{ id: 'cic', nome: 'un passante', ...dove() }],
    arrivi: [{ tipo: 'ratto', round: 2, n: 4, ...dove(), gruppo: 'rinforzi' }, { tipo: 'melma', round: 3, ...dove(), testo: 'Qualcosa sale dal pozzo.' }],
    cose: [{ id: 'gong', x: 9, y: 6, effetto: 'rumore', testo: 'Il gong suona.' }, { id: 'baule', x: 4, y: 7, testo: 'Vuoto.' }], rete: s % 2 === 0,
  };
};
export const definizione = (m) => typeof m === 'string' ? MAPPE[m] : m;
/** Rifà un passo di una traccia. Restituisce lo stato nuovo. */
export function passo(b, p) {
  if (p.k === 'a') return R.agisci(b, p.az);
  if (p.k === 'd') return R.agisci(b, R.decidi(b));
  if (p.k === 'b') return R.automaticoGruppo(b);
  if (p.k === 'e') { const q = structuredClone({ ...b, ev: [] }); delete q.errore; R.evoca(q, p.o); return q; }
  if (p.k === 'r') return R.rientra(b, definizione(p.mappa), squadra(p.gruppo), { s: p.seme }, { pozioni: p.pozioni });
}
export const comincia = (t) => R.nuovaBattaglia(definizione(t.mappa), squadra(t.gruppo), { s: t.seme }, { pozioni: t.pozioni, ...(t.tutti ? { auto: () => true } : {}) });
