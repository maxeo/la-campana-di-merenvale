// Prova chi si vede dopo la fontana, per ogni sorte dei sette: nessun morto in scena, Tessa al molo solo se ci lavora, niente sorrisi nel lutto. Uso: node prove/regia-bambini.mjs
// CAPITOLO indica un’altra storia compilata, al posto di capitolo1.json.
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { REGIA, composizione } from '../regia.js';
import { nuovaPartita, vista, valuta, leggi } from '../motore.js';

const QUI = path.dirname(fileURLToPath(import.meta.url)), storia = JSON.parse(readFileSync(process.env.CAPITOLO || path.resolve(QUI, '../capitolo1.json'), 'utf8'));
const no = new Set(), avvisi = new Set(), vero = (x, t) => { if (!x) no.add(t); }, uguali = (a, b, t) => vero(JSON.stringify(a) === JSON.stringify(b), `${t}: ${JSON.stringify(a)} invece di ${JSON.stringify(b)}`);
const ADULTI = ['tessa', 'cordaio', 'fornaia', 'pescatore'], GENITORI = ADULTI.slice(0, 3), LAVORO = ['sp_banchina', 'sp_presa', 'sp_chiglia', 'sp_taglio', 'sp_firma', 'sp_partenza'];
const gruppo = ['sera', 'hilde', 'renzo', 'fenwald', 'pizzik'].map((id) => ({ id, nome: id[0].toUpperCase() + id.slice(1) }));
const contesto = (v, prima = null) => ({ protagonista: 'sera', io: { nome: 'Sera', img: 'sera' }, prima, classe: 'paladino', var: (n) => v[n], gruppo });

/** Le variabili che il motore scrive per una sorte: `a` quella dei quattro adulti, `b` quella di Nico, Lina e Tito. */
function sorte(a, b) {
  const v = { morti: a.filter((x) => x === 'morta').length, ferite: a.filter((x) => x === 'ferita').length, salve: a.filter((x) => x === 'salva').length, bambini_morti: b.filter((x) => x === 'morto').length };
  ADULTI.forEach((x, i) => { v['sorte.' + x] = a[i]; }); GENITORI.forEach((x, i) => { v['bimbo.' + x] = b[i]; });
  const casa = GENITORI.find((x) => v['bimbo.' + x] === 'morto') || ADULTI.find((x) => v['sorte.' + x] === 'morta') || 'nessuna';
  return { ...v, casa, perdita: v.bambini_morti ? (v['sorte.' + casa] === 'morta' ? 'tutti' : 'bambino') : v.morti ? 'adulto' : 'no', al_molo: v['sorte.tessa'] === 'morta' || v['bimbo.tessa'] === 'morto' ? 'figli' : 'tessa' };
}
const ESITI = []; for (let k = 0; k < 648; k++) { let n = k; const cifra = (l) => { const x = l[n % l.length]; n = Math.floor(n / l.length); return x; }; const a = ADULTI.map(() => cifra(['salva', 'ferita', 'morta'])); ESITI.push(sorte(a, GENITORI.map(() => cifra(['salvo', 'morto'])))); }
const con = (o = {}) => { const [a, b] = [ADULTI.map((x) => o[x] || 'salva'), ['nico', 'lina', 'tito'].map((x) => o[x] || 'salvo')]; return { ...sorte(a, b), ...o.altro }; };

/** Le regole che valgono in ogni scena. `v` sono le variabili, `l` la composizione. */
function regole(nodo, l, v, dove) {
  for (const x of ADULTI) vero(v['sorte.' + x] !== 'morta' || !l.figure.some((f) => f.id === x), `${dove}: si vede ${x}, che è morto/a`);
  vero(!l.figure.some((f) => f.id === 'elio'), `${dove}: al posto di Nico c’è il cestaio`); vero(!l.parla || l.figure.some((f) => f.k === l.parla), `${dove}: chi parla non c’è`);
  if (v.morti + v.bambini_morti && REGIA[nodo]?.lutto) for (const f of l.figure) vero(f.e !== 'sorriso', `${dove}: ${f.id} sorride nel lutto`);
}

/* ---------- la storia compilata, in tutti gli esiti ---------- */
const nodi = Object.keys(REGIA).filter((id) => storia.nodi[id] && (REGIA[id].lutto || [...(REGIA[id].figure || []), ...(REGIA[id].espressioni || [])].some((x) => ADULTI.includes(x.id)) || /"chi":"(Tessa|Pescatore)"/.test(JSON.stringify(storia.nodi[id])))), base = nuovaPartita(storia, { protagonista: 'sera', seme: 3, id: 'rb' }); let scene = 0;
base.gruppo = [base.gruppo[0], ...gruppo.slice(1).map((p) => ({ ...base.gruppo[0], ...p }))];
const risponde = Object.fromEntries(nodi.map((n) => [n, (storia.nodi[n].opzioni || []).filter((o) => o.risposta?.some((b) => (b.chi && b.chi !== 'Io') || [...(REGIA[n].figure || []), ...(REGIA[n].espressioni || [])].some((x) => x.quando && b.testo.includes(x.quando))))]));
for (const nodo of nodi) ESITI.forEach((v, k) => {
  const altro = { da_tessa: ['nessuno', 'io', 'altri'][k % 3], sp_pegno: ['copia', 'voce', 'privato'][k % 3], persa_fontana: k % 2, moneta_sa: k % 4 ? 'leggenda' : 'no', scommessa: ['primo', 'ultimo'][k % 2] }, variabili = { ...base.variabili, ...v, ...altro }, st = { ...base, nodo, percorso: ['rintocco', nodo], variabili };
  const blocchi = vista(storia, st).blocchi, legge = (n) => leggi(storia, st, n), c = contesto(variabili);
  // ogni risposta segue il testo del nodo, come sul palco; quelle che non muovono nessuno si saltano
  const risposte = risponde[nodo].filter((o) => valuta(o.se, legge)).map((o) => o.risposta.filter((b) => valuta(b.se, legge)));
  for (const coda of [[], ...risposte]) for (let i = coda.length ? blocchi.length + 1 : 1; i <= blocchi.length + coda.length; i++) {
    const letti = [...blocchi, ...coda].slice(0, i), l = composizione(nodo, letti, c); scene++; regole(nodo, l, v, nodo);
    if (LAVORO.includes(nodo) && v.al_molo === 'figli' && l.figure.some((f) => f.id === 'tessa')) { if (letti.some((b) => b.chi === 'Tessa')) avvisi.add(nodo); else no.add(`${nodo}: Tessa al lavoro, ma ci sono i figli`); }
  }
});

/* ---------- le scene coi bambini, simulate ---------- */
const N = (testo) => ({ testo }), P = (chi, testo) => ({ chi, testo, img: null }), chi = (nodo, blocchi, v, gente = []) => { const l = composizione(nodo, blocchi, { ...contesto(v), gruppo: gente }); regole(nodo, l, v, nodo); return Object.fromEntries(l.figure.filter((f) => f.id !== 'io').map((f) => [f.id, f.e])); }, io = (nodo, blocchi, v) => composizione(nodo, blocchi, contesto(v)).figure[0].e;
const nico = con({ nico: 'morto' }), tessa = con({ tessa: 'morta' }), tutti = con({ tessa: 'morta', nico: 'morto' }), lina = con({ lina: 'morto' }), tito = con({ tito: 'morto' }), salvi = con();
// le due direzioni: l’adulto senza il bambino, il bambino senza l’adulto
const ago = N('Tessa ha l’ago in mano. Uno dei figli le porge il filo.'); uguali(chi('famiglie', [ago], nico), { tessa: 'triste' }, 'famiglie, senza Nico'); uguali(chi('famiglie', [N('I quattro figli di Tessa si sono seduti insieme. Nico tiene il rocchetto della madre.')], tessa), {}, 'famiglie, senza Tessa');
uguali(chi('famiglie', [N('Nico sbuca da sotto un banco e si butta contro il grembiule di Tessa.')], salvi), { tessa: 'sorriso' }, 'famiglie, si ritrovano');
uguali(chi('famiglie', [N('Il cordaio fa un nodo in fondo alla gomena.')], lina), { cordaio: 'neutro' }, 'famiglie, senza Lina'); uguali(chi('famiglie', [N('La fornaia taglia il pane per i nipoti.')], tito), { fornaia: 'neutro' }, 'famiglie, senza Tito');
// la veglia
const sera = gruppo.slice(1, 3), apre = N('Per la veglia Bastiano ha lasciato in piazza pochi tavoli.'); uguali(chi('ultima_sera', [apre], nico, sera), { hilde: 'triste', renzo: 'triste' }, 'veglia'); uguali(io('ultima_sera', [apre], nico), 'triste', 'veglia, io');
uguali(chi('ultima_sera', [N('La tavolata.')], salvi, sera), { hilde: 'sorriso', renzo: 'sorriso' }, 'cena, tutti salvi'); uguali(chi('ultima_sera', [N('La tavolata.')], tessa, sera), { hilde: 'neutro', renzo: 'neutro' }, 'cena, manca un adulto');
uguali(chi('ultima_sera', [apre, N('Appena Bastiano rovescia il tavolo, Tessa mette la mano fra lo straccio e il disegno.'), P('Bastiano', '«Dal tuo carro si vedeva la vasca?»')], nico), { tessa: 'triste', bastiano: 'triste' }, 'veglia, il tavolo');
// il funerale
const scoglio = N('Alle dieci sulla scogliera tira vento. Bastiano aspetta che siano saliti tutti.'); uguali(chi('sp_funerale', [scoglio, N('Tessa tiene nel palmo il gesso di Nico.')], nico), { tessa: 'triste' }, 'funerale di Nico'); uguali(chi('sp_funerale', [scoglio, N('Il maggiore dei tre fratelli tiene in mano l’ago di Tessa.')], tutti), {}, 'funerale di Tessa e Nico');
uguali(chi('sp_funerale', [scoglio, N('Il cordaio ha in mano lo spago.')], lina), { cordaio: 'neutro' }, 'funerale di Lina'); uguali(chi('sp_funerale', [scoglio, N('La fornaia ha acceso il forno stanotte.')], tito), { fornaia: 'neutro' }, 'funerale di Tito');
// il molo
const barca = N('La barca è in secca su due tronchi.'); for (const [v, che, lavora, nega] of [[salvi, 'tutti salvi', true, true], [nico, 'senza Nico', false, true], [tessa, 'senza Tessa', false, false], [tutti, 'senza tutti e due', false, false], [lina, 'senza Lina', true, true]]) {
  for (const n of LAVORO) { const t = n === 'sp_partenza' ? 'Il figlio maggiore di Tessa passa con la lanterna.' : 'Qualcuno sul molo grida. «Giù!»'; uguali('tessa' in chi(n, [N(t)], v), lavora, `${n}, ${che}: Tessa al lavoro`); } uguali(chi('sp_negata', [barca], v), nega ? { tessa: 'triste' } : {}, `sp_negata, ${che}`);
}
uguali(chi('sp_tardi', [N('Si vede Bice appesa per un piede sopra il porto.')], nico), { bice: 'preoccupato' }, 'sp_tardi');
// la vecchia della scogliera ha il disegno della fornaia; il pescatore ferito è all’ospizio; un morto che parla per sbaglio non torna in vita
const cesto = N('Una vecchia col cesto del pane mette una scarpa su quell’orma.'); for (const [v, x] of [[salvi, { fornaia: 'neutro' }], [tito, {}], [con({ fornaia: 'morta' }), {}]]) uguali(chi('sp_sentiero', [cesto], v), x, 'sp_sentiero');
for (const s of ['ferita', 'morta']) uguali(chi('leggenda', [P('Bottonaia', 'Quella moneta viene da Merenvale.')], con({ pescatore: s })), { bottonaia: 'neutro' }, 'leggenda, pescatore ' + s); uguali(composizione('famiglie', [P('Tessa', '…')], contesto(tessa)).parla, null, 'Tessa morta non parla');
uguali(chi('pg_campo', [N('Il fuoco è acceso.'), P('Hilde', '«Alla fontana ho contato prima quelli dietro i carri.»')], nico, sera).hilde, 'triste', 'pg_campo, Hilde');
// Elio il cestaio resta, anche se Nico (id elio) è morto
uguali(composizione('inizio_fede_neutra', [P('Elio', '…')], contesto({ ...nico, 'sorte.elio': 'morta' })).figure.some((f) => f.id === 'elio'), true, 'il cestaio');

/* ---------- i salvataggi di prima ---------- */
const figure = (n, v) => composizione(n, [N(Object.values(REGIA[n].figure || []).map((x) => x.quando || '').join(' ')), ...(REGIA[n].espressioni || []).map((x) => N(x.quando || ''))], contesto(v)).figure; for (const n in REGIA) if (n !== 'mercato') uguali(figure(n, {}), figure(n, salvi), n + ': salvataggio senza le variabili nuove');
uguali(chi('sp_presa', [N('')], { ...nico, al_molo: 'tessa' }), {}, 'al_molo rimasto al valore di partenza');

console.log(`${ESITI.length} esiti, ${nodi.length} nodi, ${scene} composizioni`); if (avvisi.size) console.log('La storia fa ancora parlare Tessa al lavoro con Nico morto: ' + [...avvisi].join(', '));
if (no.size) { console.log(`${no.size} errori:\n  ` + [...no].join('\n  ')); process.exit(1); } console.log('Tutto bene');
