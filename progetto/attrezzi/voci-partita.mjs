// Le voci che si possono fare solo in partita: le battute col nome scelto da chi gioca, quelle col suo dio e quelle adattate al suo passato. Lo avvia il server del gioco (merenvale/src/voci.rs), che gli scrive una riga JSON per volta:
//   {"nome", "genere", "classe", "razza", "protagonista", "background", "privilegio", "devoto", "credente", "culto", "divinita", "indole", "fede", "da": scena di adesso, "adattate": {com’è scritta: come si dice}}   le voci che mancano a quel personaggio; conta l’ultima arrivata. Con "anticipo" si sta ancora creando: si comincia quando il nome sta fermo da un po’, e poi si aspetta la partita
// Scrive avventura/voci-partita/<impronta>.ogg, indice.json (per il gioco) e registro.json: voci.mjs non guarda in quella cartella. Finito il lavoro, o chiuso il gioco, spegne la voce ed esce.
// Senza Pocket o ffmpeg esce subito. Niente riascolto: rallenterebbe le prime frasi; una presa di durata strana si rifà una volta.
import fs from 'node:fs'; import os from 'node:os'; import path from 'node:path'; import readline from 'node:readline'; import { spawnSync } from 'node:child_process';
import { impronta } from '../../avventura/voce.js'; import { GENERI } from '../../avventura/creazione.js'; import { valuta } from '../../avventura/motore.js';
import { BLOCCO, GIOCO, LAVORI, PORTA, PRECEDENZA, PROGRAMMA, SR, VOCI, INDICE as FISSE, accendi, attesa, comprimi, detta, dice, epilogo, divisa, leggi, pocket, raggiunte, rifinisci, ritocca, scarti, scena, scrivi, server, spegni, strana, suoneria, tempiParole, vivo, voceDi } from './voci.mjs';

const USCITA = path.join(GIOCO, 'voci-partita'), REGISTRO = path.join(USCITA, 'registro.json'), INDICE = path.join(USCITA, 'indice.json'), MIO = path.join(LAVORI, 'partita-in-corso.json'), DIARIO = path.join(LAVORI, 'voci-partita.log'), PRESA = path.join(USCITA, 'presa.ogg');
const VICINE = 4, RESTA = 15000, SCALDA = 600000, FERMO = 1500, inizio = Date.now(); // fino a quattro passi dalla scena di adesso si fa tutto ciò che manca, più in là solo ciò che è di questa partita

/* ---------- il dio di questa partita, come lo scrive il gioco (storia/src/fede.rs) ---------- */
const legge = (f) => JSON.parse(fs.readFileSync(path.join(GIOCO, '../avventura-rust', f), 'utf8')), DEI = legge('regole/dati/doti.json').divinita, SIMBOLI = legge('storia/dati/fede.json').divinita;
const ARTICOLI = ['Il ', 'Lo ', 'La ', 'I ', 'Gli ', 'Le ', 'L’'], ARTICOLATE = { a: ['al ', 'allo ', 'alla ', 'ai ', 'agli ', 'alle ', 'all’'], di: ['del ', 'dello ', 'della ', 'dei ', 'degli ', 'delle ', 'dell’'], da: ['dal ', 'dallo ', 'dalla ', 'dai ', 'dagli ', 'dalle ', 'dall’'] };
/** Il nome di un dio dentro una frase: `che` è la preposizione, o niente; `inizio`: comincia la frase. */
export function nomeDelDio(id, che, inizio) {
  const d = DEI[id], nome = d?.breve || d?.nome || 'Gli dèi', i = ARTICOLI.findIndex((a) => nome.startsWith(a)), nudo = i < 0 ? nome : nome.slice(ARTICOLI[i].length), [, prima, prep] = / a$/.test(che) ? ['', che.slice(0, -2), 'a'] : ['', '', che];
  const corpo = i >= 0 ? (ARTICOLATE[prep] ? ARTICOLATE[prep][i] + nudo : `${prep} ${ARTICOLI[i].toLowerCase()}${nudo}`) : prep === 'a' && /^[AÀÁ]/.test(nudo) ? 'ad ' + nudo : `${prep} ${nudo}`, tutto = `${prima} ${corpo}`.trim(); return inizio ? tutto[0].toUpperCase() + tutto.slice(1) : tutto;
}
const COL_DIO = /\{(dio(?::[^{}]*)?|simbolo)\}/g;
/** Una battuta col dio e il simbolo di chi gioca; senza sapere la sua fede resta com’è. */
export const colDio = (t, m) => (m.divinita === undefined ? t : t.replace(COL_DIO, (_, x, dove) => (x === 'simbolo' ? SIMBOLI[m.divinita]?.simbolo || 'simbolo' : nomeDelDio(m.divinita, x.slice(4).trim(), /(^|[.!?…«“])\s*$/.test(t.slice(0, dove))))));
/** La storia senza ciò che la fede di chi gioca esclude: chi non è paladino o chierico non cambia mai dio, gli altri possono. */
function suaStoria(c, m) {
  const note = m.devoto === undefined ? [] : ['devoto', 'credente', ...(m.devoto ? [] : ['culto', 'divinita', 'indole', 'fede'])], resta = (x) => valuta(x.se, (n) => (note.includes(n) ? m[n] : undefined)) !== false;
  return { ...c, nodi: Object.fromEntries(Object.entries(c.nodi).map(([k, n]) => [k, { ...n, blocchi: n.blocchi?.filter(resta), opzioni: n.opzioni?.filter(resta).map((o) => ({ ...o, risposta: o.risposta?.filter(resta) })) }])) };
}

/** Le frasi che mancano, nell’ordine in cui possono servire: Map impronta → {ruolo, voce, testo, detta}. */
export function mancanti(c, d, fatta) {
  const m = { ...d, proprio: 1, ruolo: 'io ' + d.genere }, l = new Map(), poi = new Map(), metti = (vicina) => (ruolo, testo, scritto) => {
    const sua = scritto.includes('{nome}') || scritto.search(COL_DIO) >= 0 || !!m.adattate?.[scritto]; if ((!vicina && !sua) || !/[\p{L}\d]/u.test(detta(testo))) return;
    const voce = voceDi(ruolo), manca = (t) => !fatta(impronta(voce, t), detta(t)); if (!manca(testo)) return; // l’intera battuta c’è già
    for (const p of sua && !m.adattate?.[scritto] ? divisa(scritto, testo) : [{ testo }]) { const k = impronta(voce, p.testo); if (!l.has(k) && manca(p.testo)) (vicina ? l : poi).set(k, { ruolo, voce, testo: p.testo, detta: detta(p.testo) }); }
  }, di = (vicina) => (chi, testo) => { const t = testo && testo.search(COL_DIO) >= 0 ? colDio(testo, m) : testo; if (t === testo) { if (!(testo && testo.search(COL_DIO) >= 0)) dice(m, chi, testo, metti(vicina)); } else dice(m, chi, t, (ruolo, x) => metti(vicina)(ruolo, x, testo)); }; c = suaStoria(c, m);
  for (const [id, passi] of raggiunte(c, m, d.da)) scena(c, m, id, di(passi <= VICINE)); epilogo(c, m, di(false));
  if (!d.anticipo) for (const x of c.viaggi?.incontri || []) for (const id of raggiunte(c, m, x.ingresso).keys()) scena(c, m, id, di(false)); // gli incontri li apre la carta: per ultimi, e non mentre si sta ancora creando
  if (!d.anticipo) for (const x of Object.values(c.viaggi?.casuali || {})) for (const v of [...x.chi, ...x.cosa, ...x.esito]) di(false)(null, v.testo); return new Map([...l, ...poi]);
}

async function lavora() {
  const nota = (t) => { try { fs.appendFileSync(DIARIO, `${((Date.now() - inizio) / 1000).toFixed(1)} s: ${t}\n`); } catch { /* il diario non serve per giocare */ } };
  let chiesta = null, quando = 0, coda = new Map(), chiuso = false, fino = Date.now() + RESTA, sveglia = () => {};
  const allunga = (d) => { fino = Math.max(fino, Date.now() + (d?.anticipo ? SCALDA : RESTA)); };
  readline.createInterface({ input: process.stdin }).on('line', (r) => { try { const d = JSON.parse(r); if (d.nome && GENERI.includes(d.genere)) { chiesta = d; quando = Date.now() + (d.anticipo ? FERMO : 0); allunga(d); } } catch { /* riga rotta */ } sveglia(); }).on('close', () => { chiuso = true; spegni(); sveglia(); }); // chiuso il gioco non si finisce la frase in corso
  if (!fs.existsSync(PROGRAMMA) || spawnSync('ffmpeg', ['-version'], { windowsHide: true }).status !== 0) return;
  os.setPriority(os.constants.priority.PRIORITY_LOW); fs.mkdirSync(USCITA, { recursive: true }); fs.mkdirSync(LAVORI, { recursive: true });
  // un solo lavoro per volta, anche con due server di gioco aperti
  for (let b; (b = leggi(MIO, null)) && b.pid !== process.pid && vivo(b.pid); ) { if (chiuso) return; await attesa(1000); }
  const vecchio = leggi(MIO, null)?.server, segna = () => scrivi(MIO, { pid: process.pid, server: server?.pid }); if (vecchio && vivo(vecchio)) spawnSync('taskkill', ['/F', '/PID', String(vecchio), '/FI', 'IMAGENAME eq pocket-tts.exe'], { windowsHide: true });
  segna(); scrivi(PRECEDENZA, process.pid); fs.writeFileSync(DIARIO, '');
  const reg = leggi(REGISTRO, {}), c_e = new Set(fs.readdirSync(USCITA)), indice = { v: 1, lavoro: false, file: {}, parole: {} }, aggiungi = (k) => { indice.file[k] = reg[k].inizi; indice.parole[k] = scarti(reg[k].parole); }; for (const k of Object.keys(reg)) if (c_e.has(k + '.ogg')) aggiungi(k);
  const salva = (lavoro) => { indice.lavoro = lavoro; scrivi(INDICE, indice); }, risponde = async () => { try { await fetch(`http://localhost:${PORTA}/`); return true; } catch { return false; } };
  /** La voce accesa: quella di voci.mjs, se sta lavorando e ce l’ha già, altrimenti la nostra. */
  const pronta = async () => { for (let i = 0; i < 20 && !chiuso; i++) { if (await risponde()) return true; const b = leggi(BLOCCO, null); if (b?.server && vivo(b.pid) && vivo(b.server)) { await attesa(500); continue; } try { await accendi(); segna(); return true; } catch { spegni(); await attesa(500); } } return false; };
  const fai = async (k, x) => {
    const t0 = Date.now(); let r = null; for (let i = 0; i < 2 && (!r || strana(r, x.detta)); i++) r = rifinisci(ritocca(await pocket(x.detta, suoneria(x.ruolo).base), x.ruolo), x.testo) || r; if (!r) return nota(`${k} vuota`);
    comprimi(r.pcm, PRESA); fs.renameSync(PRESA, path.join(USCITA, k + '.ogg')); reg[k] = { detta: x.detta, ruolo: x.ruolo, voce: x.voce, s: Math.round((r.pcm.length / SR) * 100) / 100, inizi: r.inizi, parole: tempiParole(Float32Array.from(r.pcm, (v) => v / 32768), x.testo, r.inizi) };
    aggiungi(k); scrivi(REGISTRO, reg); nota(`${k} ${x.ruolo}, ${reg[k].s} s di voce in ${((Date.now() - t0) / 1000).toFixed(1)} s, dopo ne mancano ${coda.size}`);
  };
  try {
    salva(true); if (!(await pronta())) return; nota('voce accesa'); let guasti = 0;
    while (!chiuso) {
      if (chiesta && Date.now() >= quando) {
        const d = chiesta, fisse = leggi(FISSE, {}).file || {}; chiesta = null; coda = mancanti(leggi(path.join(GIOCO, 'capitolo1.json'), null), d, (k, come) => Object.hasOwn(fisse, k) || (Object.hasOwn(indice.file, k) && reg[k].detta === come)); nota(`richiesta: ${coda.size} frasi`); allunga(d);
      }
      const [prossima] = coda; if (!prossima) { if (indice.lavoro) salva(false); if (Date.now() > fino) break; await new Promise((ok) => { sveglia = ok; setTimeout(ok, Math.max(50, (chiesta ? quando : fino) - Date.now() + 50)); }); continue; }
      coda.delete(prossima[0]); try { await fai(...prossima); guasti = 0; salva(coda.size > 0); allunga(); } catch (e) { nota(`${prossima[0]}: ${e.message}`); if (chiuso || ++guasti > 4) break; if (guasti === 1) coda = new Map([prossima, ...coda]); if (!(await pronta())) break; }
    }
  } finally { spegni(); try { salva(false); } catch { /* il disco non risponde */ } for (const f of [PRECEDENZA, MIO, PRESA]) fs.rmSync(f, { force: true }); nota('finito'); }
}
if (process.argv[1] && path.basename(process.argv[1]) === 'voci-partita.mjs') { await lavora(); process.exit(0); }
