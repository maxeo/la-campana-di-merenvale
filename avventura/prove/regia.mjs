// Prova la regia contro la storia: nodi, pezzi di testo, figure, espressioni, fondali. Uso: node prove/regia.mjs
// CAPITOLO indica un’altra storia compilata, al posto di capitolo1.json.
// Con --elenco riscrive img/elenco.json, l’elenco dei disegni che la pagina può chiedere: va rifatto quando si aggiungono immagini.
import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { REGIA, ESPRESSIONI, COMPAGNI, CHI, ALTEZZE, BESTIE, composizione } from '../regia.js';
import { RIPIEGHI, OMBRE } from '../regia-capitoli.js';
import { nuovaPartita, mossa, vista, PROTAGONISTI } from '../motore.js';

const QUI = path.dirname(fileURLToPath(import.meta.url)), IMG = path.resolve(QUI, '../img'), ELENCO = path.join(IMG, 'elenco.json'), storia = JSON.parse(readFileSync(process.env.CAPITOLO || path.resolve(QUI, '../capitolo1.json'), 'utf8')), no = [], vero = (x, t) => { if (!x) no.push(t); };
const ci = [...readdirSync(IMG).filter((x) => /\.(avif|jpg)$/.test(x)), ...(existsSync(path.join(IMG, 'sagome')) ? readdirSync(path.join(IMG, 'sagome')).filter((x) => x.endsWith('.avif')).map((x) => 'sagome/' + x) : [])].sort();
if (process.argv.includes('--elenco')) writeFileSync(ELENCO, JSON.stringify(ci) + '\n');
vero(existsSync(ELENCO) && readFileSync(ELENCO, 'utf8') === JSON.stringify(ci) + '\n', 'img/elenco.json non è aggiornato: node prove/regia.mjs --elenco');
const FONDALI = ['piazza', 'ospizio', 'corridoio', 'cisterna', 'conca', 'sera', 'piazza_alba', 'fontana_vicina', 'banco_bottoni', 'banco_oste', 'magazzino', 'tetti', 'osteria', 'mulattiere', 'scala_porto', 'piazza_dopo', 'ospizio_letto', 'riva', 'tavolata', ...Object.keys(RIPIEGHI)];
for (const [f, r] of Object.entries(RIPIEGHI)) vero(ci.includes(r + '.jpg'), `${f}: il ripiego «${r}» non c’è`); for (const [f, o] of Object.entries(OMBRE)) vero(ALTEZZE[f] && ci.includes(`sagome/${o}.avif`), `${f}: l’ombra «${o}» non c’è`);

/* ---------- nodi e pezzi di testo ---------- */
const frasi = (n) => { const l = [], c = n.speciale?.t === 'confronto' ? storia.confronti[n.speciale.id] : null, metti = (b) => { for (const x of b || []) l.push(x.testo); }; metti(n.blocchi); for (const o of n.opzioni || []) metti(o.risposta); if (c) { metti(c.sbaglio); for (const d of c.dichiarazioni) { metti([d.battuta]); metti(d.incalza?.blocchi); metti(d.oppone?.blocchi); } } return l; };
const fondali = new Set(), figure = new Set(), espressioni = new Set(); let pezzi = 0;
// regia.js arriva intero al browser: le scene riservate non ci stanno, e il fondale lo dice il loro luogo
const riservati = [...readFileSync(path.resolve(QUI, '../storia/7-segreto.txt'), 'utf8').matchAll(/^== (\S+)/gm)].map((m) => m[1]);
for (const id of riservati) { vero(!REGIA[id], `${id}: in regia.js si vedrebbe prima del tempo`); vero(FONDALI.includes(storia.nodi[id]?.luogo), `${id}: il luogo non è un fondale`); }
for (const id in storia.nodi) vero(REGIA[id] || riservati.includes(id), `${id}: manca la regia`);
for (const [id, r] of Object.entries(REGIA)) {
  const n = storia.nodi[id]; if (!n) { no.push(`${id}: nodo sconosciuto`); continue; } const testi = frasi(n), trova = (q, che) => { if (!q) return; pezzi++; vero(testi.some((t) => t.includes(q)), `${id}: ${che} «${q}» non si trova`); };
  vero(r.fondale, `${id}: manca il fondale`); if (typeof r.fondale === 'string') fondali.add(r.fondale); for (const p of r.poi || []) { fondali.add(p.fondale); trova(p.quando, 'il cambio di fondale'); vero(p.quando, `${id}: cambio di fondale senza momento`); }
  for (const x of r.figure || []) { if (x.id !== 'compagni') { figure.add(x.id); vero(ALTEZZE[x.id], `${id}: figura sconosciuta «${x.id}»`); } vero(!x.lato || ['sinistra', 'destra'].includes(x.lato), `${id}: lato «${x.lato}»`); trova(x.quando, x.id + ' entra a'); trova(x.via, x.id + ' esce a'); }
  for (const x of r.espressioni || []) { vero(x.id === 'io' || ALTEZZE[x.id], `${id}: espressione di «${x.id}»`); vero(x.e === 'neutro' || ESPRESSIONI.includes(x.e), `${id}: espressione «${x.e}» sconosciuta`); trova(x.quando, `${x.id} ${x.e} a`); if (x.id !== 'io' && x.e !== 'neutro') espressioni.add(`${x.id}-${x.e}`); }
}
for (const p in storia.parlanti) vero(CHI[p], `chi parla «${p}» non ha una figura`);

/* ---------- partite a caso: la composizione regge in ogni scena ---------- */
const caso = (s) => () => ((s = (s * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff), visti = new Set(), mostrate = new Set(), mercati = []; let scene = 0;
for (let seme = 1; seme <= 24; seme++) {
  const a = caso(seme * 77), chi = PROTAGONISTI[seme % PROTAGONISTI.length]; let st = nuovaPartita(storia, { protagonista: chi, seme, id: 'r' + seme }), nodo = null, prima = null;
  for (let k = 0; k < 260 && !st.finita; k++) {
    if (st.battaglia) { st = { ...st, battaglia: { ...st.battaglia, esito: storia.nodi[st.nodo].speciale.id === 'fontana' ? (seme % 4 ? 'vinta' : 'persa') : ['conca', 'uscita', 'persa'][seme % 3] } }; st = mossa(storia, st, { t: 'chiudi_battaglia' }); continue; }
    const v = vista(storia, st); visti.add(st.nodo);
    if (['scena', 'confronto'].includes(v.tipo)) {
      const base = st.risposta ? vista(storia, { ...st, risposta: null, dopo: null, confronto: null }).blocchi : [], io = v.gruppo.find((p) => p.id === chi), c = { protagonista: chi, io: { nome: io.nome, img: chi }, prima: st.percorso.at(-2), classe: { sera: 'paladino', fenwald: 'mago', pizzik: 'ladro', kaelos: 'warlock' }[chi], var: (x) => st.variabili[x], gruppo: v.gruppo.filter((p) => p.pf > 0) }, tutti = [...base, ...v.blocchi, ...(v.confronto ? [v.confronto] : [])];
      for (let i = base.length; i < tutti.length; i++) {
        const l = composizione(st.nodo, tutti.slice(0, i + 1), c), dove = `${st.nodo}, blocco ${i}`; scene++; fondali.add(l.fondale); vero(l.figure[0]?.id === 'io', `${dove}: manca il protagonista`); vero(!l.parla || l.figure.some((f) => f.k === l.parla), `${dove}: chi parla non c’è`); vero(l.figure.filter((f) => !BESTIE.includes(f.id)).length <= 4 && l.figure.length <= 5, `${dove}: troppi sul palco`); vero(!l.figure.some((f) => f.id === chi), `${dove}: il protagonista c’è due volte`); vero(new Set(l.figure.map((f) => f.k)).size === l.figure.length, `${dove}: figura doppia`);
        for (const f of l.figure) { mostrate.add(f.id); if (f.id === 'io' && f.e !== 'neutro') espressioni.add(`${chi}-${f.e}`); }
        if (st.nodo === 'mercato' && prima && nodo !== 'mercato' && i === base.length) { mercati.push(l.fondale); vero(l.fondale !== prima, `mercato: torna da ${st.percorso.at(-2)} e il fondale resta ${l.fondale}`); } prima = l.fondale; nodo = st.nodo;
      }
    }
    const m = v.tipo === 'livello' ? { t: v.livello.scelte.length ? 'livello' : 'continua', scelta: v.livello.scelte[0]?.id } : v.tipo === 'confronto' ? (a() < .5 ? { t: 'incalza' } : a() < .8 ? { t: 'scorri', d: 1 } : { t: 'rinuncia' }) : v.opzioni.length ? { t: 'scegli', i: v.opzioni.filter((o) => !o.chiusa)[Math.floor(a() * v.opzioni.filter((o) => !o.chiusa).length)].i } : { t: 'continua' };
    const q = mossa(storia, st, m); if (!q.errore) st = q;
  }
}
for (const f of fondali) vero(FONDALI.includes(f), `fondale sconosciuto «${f}»`); vero(new Set(mercati).size >= 3, 'il mercato cambia poche vedute');
const c1 = (x) => ci.includes(`sagome/${x}.avif`) || ci.includes(x + '.avif'), manca = (l) => l.sort().join(', ') || 'nessuno';
console.log(`${Object.keys(REGIA).length} nodi, ${pezzi} pezzi di testo, ${scene} composizioni in ${visti.size} nodi; vedute del mercato: ${[...new Set(mercati)].join(', ')}`);
console.log('Fondali che mancano: ' + manca([...fondali].filter((f) => !ci.includes(f + '.jpg')))); console.log('Figure che mancano: ' + manca([...figure, ...Object.values(CHI)].filter((f, i, l) => l.indexOf(f) === i && !c1(f)))); const vuote = [...espressioni].filter((x) => !c1(x)); console.log(`Espressioni usate: ${espressioni.size}, che mancano: ${manca(vuote)}`);
if (no.length) { console.log(`${no.length} errori:\n  ` + [...new Set(no)].join('\n  ')); process.exit(1); } console.log('Tutto bene');
