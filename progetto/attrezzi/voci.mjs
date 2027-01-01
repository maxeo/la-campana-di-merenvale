// Prepara gli audio della storia con Pocket TTS: legge avventura/capitolo1.json e scrive avventura/voci/<impronta>.ogg, indice.json (per il gioco) e registro.json (per questo attrezzo).
// Uso: node progetto/attrezzi/voci.mjs stato            quanto manca, file orfani e frasi dubbie
//      node progetto/attrezzi/voci.mjs crea [parte…]    fa le frasi mancanti o cambiate, qui (parti: vedi PARTI)
//      node progetto/attrezzi/voci.mjs avvia [parte…]   lo stesso, staccato; rilanciato riprende da dove era
//      node progetto/attrezzi/voci.mjs rifai impronta…  rifà le frasi che suonano male
//      node progetto/attrezzi/voci.mjs controlla [parte…]  riascolta i file non ancora controllati e rifà le frasi dette male (crea lo fa già da solo)
//      node progetto/attrezzi/voci.mjs tempi            rimisura le parole dei file già fatti, senza rifarli
//      node progetto/attrezzi/voci.mjs ferma            finisce la frase in corso e si ferma
import fs from 'node:fs'; import os from 'node:os'; import path from 'node:path'; import { spawn, spawnSync } from 'node:child_process'; import { fileURLToPath } from 'node:url';
import { chiave, dettaProva, dettoCosto, frasi, impronta, parole } from '../../avventura/voce.js'; import { CLASSI, GENERI, RAZZE } from '../../avventura/creazione.js'; import { ABILITA } from '../../avventura/schede.js'; import { FORME, GENERE, PROTAGONISTI, chiave as chiaveDi, valuta } from '../../avventura/motore.js'; import { PERSONAGGI } from '../../avventura/schede.js'; import { colpa, confronta, orecchio, togli } from './ascolto.mjs';

export const QUI = path.dirname(fileURLToPath(import.meta.url)), GIOCO = path.join(QUI, '../../avventura'), VERO = process.env.MERENVALE_VERO || path.join(QUI, '../..'), USCITA = path.join(VERO, 'avventura/voci'), LAVORI = path.join(VERO, 'progetto/lavori/voci'), REGISTRO = path.join(USCITA, 'registro.json'), INDICE = path.join(USCITA, 'indice.json'), BLOCCO = path.join(LAVORI, 'in-corso.json'), FERMA = path.join(LAVORI, 'ferma'), DIARIO = path.join(LAVORI, 'voci.log'), PRECEDENZA = path.join(LAVORI, 'precedenza'), PRESA = path.join(LAVORI, 'ascolto/presa.ogg'), PROVE = 5;
const STORIA = process.env.MERENVALE_STORIA || path.join(GIOCO, 'capitolo1.json'); // per registrare in anticipo i testi di una storia non ancora nel gioco
const MOTORE = process.env.MERENVALE_POCKET || LAVORI; // le prove possono tenere altrove programma e modelli
export const PROGRAMMA = path.join(MOTORE, 'pocket/pocket-tts-4.0.1-x86_64-pc-windows-msvc/pocket-tts.exe'), PORTA = 8391, PROCESSI = '3', SR = 24000, PARTI = ['comuni', 'inizi', 'mercato', 'fontana', 'ospizio', 'cisterna', 'epilogo', 'capitolo2', 'capitolo3', 'viaggio'];

/* ---------- chi parla con quale voce: [voce, semitoni, velocità]; 0 e 1 lasciano la voce com’è. Le licenze sono in progetto/voci.md ---------- */
export const VOCI = {
  Narratore: ['peter_yearsley', 0, 0.97], Fenwald: ['marius', -1, 0.93], Sera: ['estelle', 0, 1], Pizzik: ['stuart_bell', 2, 1.08], Hilde: ['caro_davy', -2, 1.02], Renzo: ['michael', -1, 0.97], Kaelos: ['george', -2, 0.94], Tea: ['vera', 0, 0.98], Tessa: ['jane', -1, 1], Bastiano: ['giovanni', -1, 1.03], Bambina: ['estelle', 3, 1.07],
  Bottonaia: ['fantine', 1, 1.02], Mina: ['lola', 2, 0.94], Pescatore: ['javert', -1, 0.94], Pellegrino: ['paul', -2, 0.92], Buttafuori: ['charles', -2, 0.96], Ricettatore: ['bill_boerst', 1, 1.02], Giusto: ['javert', 1, 0.9], Mercante: ['bill_boerst', -2, 1.02], Garzone: ['paul', 2, 1.04],
  Dino: ['charles', 2, 1.05], Murena: ['mary', -2, 0.98], Bice: ['eponine', 0, 1.04], Alba: ['vera', -2, 0.92], Berto: ['michael', -3, 0.92], Ghigo: ['stuart_bell', 4, 1.04], Livia: ['azelma', 0, 1], Ada: ['eve', -1, 0.98], Ugo: ['javert', -3, 0.9], Nella: ['azelma', 4, 1.06], Ivo: ['marius', 2, 1.02], Remo: ['george', 1, 0.97], Leda: ['mary', 2, 1.02], Voce: ['giovanni', -5, 0.86], Baffo: ['bill_boerst', -4, 0.96],
  Rina: ['mary', 1, 1.05], Elio: ['javert', 3, 0.98], Nuto: ['charles', 0, 1],
  Viandante: ['paul', 0, 1.02], Contadina: ['fantine', -2, 1.02], Pescivendola: ['eponine', -2, 1.02], Figlia: ['lola', -3, 1.03], Esattore: ['stuart_bell', -2, 0.93], Vecchio: ['george', -4, 0.9], Ragazzo: ['michael', 4, 1.06],
};
export const IO = { f: ['anna', 0, 1], m: ['alba', 0, 1], n: ['caro_davy', 2, 1] }; // chi si crea, per genere
export const suoneria = (ruolo) => { const [base, semitoni, velocita] = ruolo.startsWith('io ') ? IO[ruolo[3]] : VOCI[ruolo]; if (!(Math.abs(semitoni) <= 6 && velocita >= 0.6 && velocita <= 1.6)) throw new Error('Ritocco fuori misura: ' + ruolo); return { base, semitoni, velocita }; };
/** Il nome della voce di un ruolo, col ritocco: due ruoli possono partire dalla stessa voce, se il ritocco è diverso. */
export const voceDi = (ruolo) => { const { base, semitoni: s, velocita: v } = suoneria(ruolo); return base + (s === 0 && v === 1 ? '' : `@${s}x${v}`); };
{ const chi = [...PROTAGONISTI.map((p) => PERSONAGGI[p]().nome), ...GENERI.map((g) => 'io ' + g)], tutte = [...Object.keys(VOCI), ...GENERI.map((g) => 'io ' + g)].map(voceDi); if (chi.some((r) => voceDi(r) === voceDi('Narratore'))) throw new Error('Chi si gioca ha la voce di chi racconta.'); if (new Set(tutte).size < tutte.length) console.error('Attenzione: due ruoli hanno la stessa voce.'); }

/** Tutti i modi di giocare che contano per i testi: i tre pronti, poi ogni personaggio che si può creare. La voce è la stessa che sceglie voce.js. */
const RUOLI = Object.keys(JSON.parse(fs.readFileSync(path.join(GIOCO, '../avventura-rust/storia/dati/background.json'), 'utf8')).inizi), creato = (protagonista, classe, razza, g) => ({ protagonista, proprio: 1, nome: null, genere: g, classe, razza, ruolo: 'io ' + g });
const MODI = [...PROTAGONISTI.map((p) => { const x = PERSONAGGI[p](); return { protagonista: p, proprio: 0, nome: x.nome, genere: GENERE[p], classe: chiaveDi(x, 'classe'), razza: chiaveDi(x, 'razza'), ruolo: x.nome }; }), ...RUOLI.flatMap((r) => Object.keys(CLASSI).flatMap((classe) => GENERI.map((g) => creato(r, classe, 'umano', g)))), ...Object.keys(RAZZE).flatMap((razza) => GENERI.map((g) => creato('sera', 'guerriero', razza, g)))];
/** Può valere per questo modo di giocare? Quello che non dipende da chi si gioca resta possibile. */
const puo = (m, se) => valuta(se, (n) => (['protagonista', 'proprio', 'genere', 'classe', 'razza', 'background', 'privilegio'].includes(n) ? m[n] : undefined)) !== false;
/** Le scene a cui quel modo può arrivare partendo da una, dalla più vicina, coi passi che ci vogliono: si segue ogni rimando le cui condizioni non lo escludono. */
export function raggiunte(c, m, da = c.inizio[m.protagonista]) {
  const viste = new Map(), coda = [da]; let passi = 0; const segui = (o) => { if (!o || (o.se && !puo(m, o.se))) return; for (const v of Object.values(o)) if (typeof v === 'string') { if (Object.hasOwn(c.nodi, v)) coda.push(v); else if (o.t === 'confronto' && c.confronti[v]) segui(c.confronti[v]); } else if (v && typeof v === 'object') segui(v); };
  while (coda.length) { for (const id of coda.splice(0)) if (!viste.has(id)) { viste.set(id, passi); segui(c.nodi[id]); } passi++; } return viste;
}
export const SUO = /\{(nome|dio(:[^{}]*)?|simbolo)\}/; // ciò che si sa solo in partita
/** Una battuta divisa fra ciò che si registra prima e ciò che aspetta la partita: [{da, a, suo}], con `da` e `a` numeri di frase. Una frase cortissima da sola suona male: sta con quella accanto. */
export function pezzi(scritto) {
  const f = frasi(scritto, Infinity).map(({ da, a }) => scritto.slice(da, a)), lettere = (t) => t.replace(/\{[^{}]*\}/g, '').length, suo = f.map((t) => SUO.test(t)), l = [];
  f.forEach((t, i) => { if (SUO.test(t) && lettere(t) < 15) { if (i + 1 < f.length) suo[i + 1] = true; else if (i) suo[i - 1] = true; } });
  suo.forEach((s, i) => { if (l.at(-1)?.suo === s) l.at(-1).a = i; else l.push({ da: i, a: i, suo: s }); });
  if (l.length > 1) for (const p of l) if (!p.suo && lettere(f.slice(p.da, p.a + 1).join(' ')) < 15) p.suo = true;
  return l.reduce((o, p) => { if (o.at(-1)?.suo && p.suo) o.at(-1).a = p.a; else o.push({ ...p }); return o; }, []);
}
/** I pezzi dentro il testo finito; un nome che cambia il numero delle frasi («J.») lascia la battuta intera. */
const gia = new Map();
export function divisa(scritto, finito) { const k = scritto + '\n' + finito; if (!gia.has(k)) gia.set(k, dividi(scritto, finito)); return gia.get(k); }
function dividi(scritto, finito) { const f = frasi(finito, Infinity), l = pezzi(scritto); return f.length === frasi(scritto, Infinity).length && l.length ? l.map((p) => ({ testo: finito.slice(f[p.da].da, f[p.a].a), suo: p.suo })) : [{ testo: finito, suo: true }]; }
/** Chi dice una battuta e con che parole, per quel modo: metti(ruolo, testo, com’è scritto nella storia). Il nome scelto da chi gioca si sa solo in partita, come le battute adattate al suo passato. */
export function dice(m, chi, scritto, metti) {
  const testo = m.adattate?.[scritto] ?? scritto; if (!testo || testo.includes('{v:')) return; const t = testo.replace(/\{([^{}]*)\}/g, (tutto, x) => { if (x === 'nome') return m.nome || tutto; if (SUO.test(tutto)) return tutto; const f = x.split('|'); return f[FORME[m.genere]] ?? f[0]; }); // come interpola() del motore
  const ruolo = chi === 'Io' || (chi && !m.proprio && chi === m.nome) ? m.ruolo : VOCI[chi] ? chi : 'Narratore'; if (!SUO.test(t)) metti(ruolo, t, scritto); else for (const p of divisa(t, t)) if (!p.suo) metti(ruolo, p.testo, scritto); // il resto si fa in partita
}
const blocchi = (m, l, di) => { for (const b of l || []) if (puo(m, b.se)) di(b.chi, b.testo); };
/** Tutto ciò che quel modo può sentire in una scena: di(chi, testo). */
export function scena(c, m, id, di) {
  const n = c.nodi[id]; di(null, n.titolo); blocchi(m, n.blocchi, di); for (const o of n.opzioni || []) if (puo(m, o.se)) { di(null, o.testo); blocchi(m, o.risposta, di); }
  const k = n.speciale?.t === 'confronto' && c.confronti[n.speciale.id]; if (k) { blocchi(m, k.sbaglio, di); for (const d of k.dichiarazioni) if (puo(m, d.se)) { blocchi(m, [d.battuta], di); blocchi(m, d.incalza?.blocchi, di); blocchi(m, d.oppone?.blocchi, di); } }
}
/** Il finale lo racconta chi si gioca. */
export function epilogo(c, m, di) { for (const t of c.tessere) if (puo(m, t.se)) { di(null, t.titolo); for (const v of t.varianti) if (puo(m, v.se)) di('Io', v.testo); } }
// Come si scrivono i nomi perché Pocket li dica bene; a schermo non cambia niente.
export const GRAFIE = { Brel: 'Brèl', Hilde: 'Ilde', Fenwald: 'Fènvald', Quillbrand: 'Quìll-brand', Lumenne: 'Lumènne', Merenvale: 'Merenvàle', Pizzik: 'Pìzzic', Kaelos: 'Kàelos', Ardhane: 'Àrdane', Morrowsell: 'Mòrrosel', Cinderwick: 'Cìnderuic', Ranaccia: 'Ranàccia', Pietragrigia: 'Pietra Grigia', Oreva: 'Orèva', Aldera: 'Aldèra' };
// Parole che cambiano accento secondo il senso: si riconoscono dalla frase («sono leggere» è di peso, «sa leggere» no).
const ACCENTI = [[/(?<=(?<!\p{L})(?:sono|erano|sembrano|troppo|più|così|molto|cose|armi|armature) )leggere(?!\p{L})/giu, 'leggère'], [/(?<=(?<!\p{L})(?:le|due|delle|alle|sulle) )ancore(?!\p{L})/giu, 'àncore'], [/(?<!\p{L})sogliol(?=[ae](?!\p{L}))/gu, 'sòlliol'], [/(?<!\p{L})Sogliol(?=[ae](?!\p{L}))/gu, 'Sòlliol']]; // con «sògliole» Pocket sbaglia parola
const CARATTERISTICHE = { for: 'Forza', des: 'Destrezza', cos: 'Costituzione', int: 'Intelligenza', sag: 'Saggezza', car: 'Carisma' };
/** Il costo di una scelta come lo scrive il gioco. */
const testoCosto = (c, k) => (k.cosa === 'monete' ? (k.n === 1 ? '1 moneta' : k.n + ' monete') : k.cosa === 'mani' ? k.n + ' punti di Imposizione delle mani' + (k.di ? ' di ' + PERSONAGGI[k.di]().nome : '') : k.cosa === 'pozione' ? (k.n === 1 ? '1 pozione' : k.n + ' pozioni') : k.cosa === 'pozzo' ? 'la Voce nel pozzo' : c.oggetti[k.cosa].nome);
const NUMERI = ['Uno', 'Due', 'Tre', 'Quattro', 'Cinque', 'Sèi', 'Sette', 'Otto', 'Nove', 'Dieci', 'Undici', 'Dodici'];
export const detta = (testo) => { const t = chiave(testo), n = /^(\d+)\.$/.exec(t); return n ? NUMERI[n[1] - 1] + '.' : ACCENTI.reduce((x, [cerca, scritta]) => x.replace(cerca, scritta), t).replace(new RegExp(`(?<!\\p{L})(${Object.keys(GRAFIE).join('|') || '\\d{99}'})(?!\\p{L})`, 'gu'), (x) => GRAFIE[x]); };

/** Tutti i testi fissi, una volta sola per voce: Map impronta → {parte, per, ruolo, voce, testo, detta}. Prima ciò che serve ai personaggi pronti, poi ciò che serve solo a quelli creati; dentro, nell’ordine delle parti. */
export function testi() {
  const c = JSON.parse(fs.readFileSync(STORIA, 'utf8')), dove = {}, trovati = new Map();
  for (const f of fs.readdirSync(path.join(GIOCO, 'storia'), { recursive: true }).filter((x) => x.endsWith('.txt'))) for (const m of fs.readFileSync(path.join(GIOCO, 'storia', f), 'utf8').matchAll(/^== *(\w+)/gm)) dove[m[1]] = PARTI.find((p) => f.includes(p));
  const metti = (parte, per, ruolo, testo) => { if (!/[\p{L}\d]/u.test(chiave(testo))) return; const voce = voceDi(ruolo), k = impronta(voce, testo); if (!trovati.has(k)) trovati.set(k, { parte, per, ruolo, voce, testo, detta: detta(testo) }); };
  const narra = (testo, parte = 'comuni') => metti(parte, 'pronti', 'Narratore', testo); for (const x of [...NUMERI.map((_, i) => String(i + 1)), 'Continua', 'Quello che resta', 'Qui finisce la strada', 'A Brel la fontana fa rumore di campana. In paese non ci sono campane.']) narra(x);
  { // ciò che sta a destra di una scelta: prova, bonus, probabilità, chi tira, costo, perché non si può
    const scelte = Object.values(c.nodi).flatMap((n) => n.opzioni || []), x20 = Array.from({ length: 21 }, (_, i) => i / 20), dice = (p, tira) => dettaProva({ nome: '', cd: 0, bonus: 0, probabilita: 0, vantaggio: 0, ...p }, tira);
    for (const p of scelte.map((o) => o.prova).filter(Boolean)) narra(dice({ nome: (ABILITA[p.abilita] || [CARATTERISTICHE[p.abilita]])[0], cd: p.cd })[0]);
    for (let b = -2; b <= 9; b++) narra(dice({ bonus: b })[1]); for (const v of new Set([...x20, ...x20.map((x) => 1 - (1 - x) ** 2), ...x20.map((x) => x * x)].map((x) => Math.round(100 * x)))) narra(dice({ probabilita: v }).at(-1));
    narra('Con vantaggio.'); narra('Con svantaggio.'); for (const n of ['Sera', 'Fenwald', 'Pizzik', 'Hilde', 'Renzo', 'Kaelos']) narra(`Tira ${n}.`);
    for (const k of scelte.map((o) => o.costo).filter(Boolean)) narra(dettoCosto(testoCosto(c, k))); for (const t of ['Non hai abbastanza monete.', 'L’hai già usata: torna con un riposo lungo.', 'Non bastano i punti di Imposizione delle mani.', 'Non avete pozioni.', ...scelte.filter((o) => c.oggetti[o.costo?.cosa]).map((o) => `Ti serve: ${c.oggetti[o.costo.cosa].nome}.`)]) narra(t);
  }
  for (const n of ['Sera', 'Fenwald', 'Pizzik', 'Hilde', 'Renzo', 'Kaelos', 'Tessa', 'Tea', 'Bastiano']) metti('comuni', 'pronti', n, `Questa è la voce di ${n}.`); for (const g of GENERI) metti('comuni', 'creati', 'io ' + g, 'Questa è la voce di chi giochi.');
  for (const m of MODI) {
    const di = (parte) => (chi, testo) => dice(m, chi, testo, (ruolo, t) => metti(parte, m.proprio ? 'creati' : 'pronti', ruolo, t));
    for (const id of raggiunte(c, m).keys()) scena(c, m, id, di(dove[id] || 'epilogo')); epilogo(c, m, di('epilogo'));
    if (c.viaggi) for (const id of Object.keys(c.nodi)) if (dove[id] === 'viaggio') scena(c, m, id, di('viaggio')); // gli incontri li apre la carta
    for (const t of Object.values(c.viaggi?.casuali || {})) for (const x of [...t.chi, ...t.cosa, ...t.esito]) di('viaggio')(null, x.testo);
    for (const l of Object.values(c.viaggi?.campo || {})) for (const b of l) di('viaggio')(b.chi, b.testo);
  }
  return new Map([...trovati].sort(([, a], [, b]) => (a.per === 'creati') - (b.per === 'creati') || PARTI.indexOf(a.parte) - PARTI.indexOf(b.parte)));
}

/* ---------- registro e indice ---------- */
export const leggi = (f, d) => { try { return JSON.parse(fs.readFileSync(f, 'utf8')); } catch { return d; } };
export function scrivi(f, o) { fs.writeFileSync(f + '.nuovo', JSON.stringify(o)); for (let i = 0; ; i++) try { return fs.renameSync(f + '.nuovo', f); } catch (e) { if (i > 20) throw e; Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 100); } } // il server può averlo aperto
export const scarti = (l) => l.map((v, i) => v - (l[i - 1] || 0));
function salva(reg, t) { scrivi(REGISTRO, reg); let pronte = [...t].filter(([k, x]) => fatta(reg, k, x)).map(([k]) => k); if (process.env.MERENVALE_STORIA) pronte = [...new Set([...Object.keys(leggi(INDICE, { file: {} }).file).filter((k) => reg[k]), ...pronte])]; /* in anticipo: le voci di adesso restano */ scrivi(INDICE, { v: 1, voci: Object.fromEntries(Object.keys(VOCI).map((r) => [r, voceDi(r)])), io: Object.fromEntries(GENERI.map((g) => [g, voceDi('io ' + g)])), file: Object.fromEntries(pronte.map((k) => [k, reg[k].inizi])), parole: Object.fromEntries(pronte.filter((k) => reg[k].parole).map((k) => [k, scarti(reg[k].parole)])) }); }
const fatta = (reg, k, x) => reg[k]?.detta === x.detta && fs.existsSync(path.join(USCITA, k + '.ogg'));

/* ---------- il suono ---------- */
export const attesa = (ms) => new Promise((ok) => setTimeout(ok, ms));
/** Quando comincia ogni parola, in millesimi. Dentro la frase le lettere si contano solo sul suono, senza le pause; poi si torna al calo di volume più vicino, piuttosto prima che dopo. */
export function tempiParole(x, testo, inizi) {
  const n = SR / 100, e = Array.from({ length: Math.floor(x.length / n) }, (_, j) => { let s = 0; for (let h = j * n; h < j * n + n; h++) s += x[h] * x[h]; return Math.sqrt(s / n); }), soglia = Math.max(...e) * 0.03, peso = (s) => [...s].reduce((o, l) => o + (/\p{L}/u.test(l) ? 1 : /\d/.test(l) ? 4 : l === ' ' ? 0.3 : 0), 0), liscia = (h) => ((e[h - 1] ?? 0) + e[h] + (e[h + 1] ?? 0)) / 3, f = frasi(testo, Infinity), o = [];
  for (const p of parole(testo)) {
    const i = Math.max(0, f.findLastIndex((v) => v.da <= p.da)), q = f[i], prima = testo.slice(q.da, p.da); if (!/[\p{L}\p{N}]/u.test(prima)) { o.push(inizi[i]); continue; }
    const da = Math.round(inizi[i] / 10), fine = Math.min(e.length, inizi[i + 1] ? Math.round(inizi[i + 1] / 10) : e.length); let tot = 0; for (let j = da; j < fine; j++) if (e[j] > soglia) tot++; const meta = (tot * peso(prima)) / (peso(testo.slice(q.da, q.a)) || 1); let j = da, s = 0; while (j < fine && s < meta) if (e[j++] > soglia) s++;
    const pausa = /[,;:.…—–]["»”)]*\s+["«“(]*$/.test(prima); let meglio = j, costo = Infinity; for (let h = Math.max(da, j - (pausa ? 60 : 30)); h < Math.min(fine, j + (pausa ? 45 : 2)); h++) { const v = liscia(h) / (soglia * 33) + Math.abs(h - j + 11) * (pausa ? 0.002 : 0.008); if (v < costo) { costo = v; meglio = h; } }
    while (meglio + 1 < fine && e[meglio] <= soglia && e[meglio + 1] <= soglia) meglio++; o.push(Math.round(Math.max((o.at(-1) ?? 0) + 40, meglio * 10 - 50)));
  } return o;
}
/** Altezza e velocità di un ruolo. Si fa prima di misurare: gli istanti di frasi e parole nascono già giusti. */
export function ritocca(x, ruolo) { const { semitoni, velocita } = suoneria(ruolo), altezza = 2 ** (semitoni / 12); if (!semitoni && velocita === 1) return x; const p = spawnSync('ffmpeg', ['-v', 'error', '-threads', '1', '-f', 'f32le', '-ar', SR, '-ac', '1', '-i', 'pipe:0', '-af', `asetrate=${Math.round(SR * altezza)},aresample=${SR},atempo=${velocita / altezza}`, '-f', 'f32le', 'pipe:1'], { input: Buffer.from(x.buffer, x.byteOffset, x.byteLength), maxBuffer: 1 << 28, windowsHide: true }); if (p.status) throw new Error('ritocco: ' + p.stderr); return new Float32Array(new Uint8Array(p.stdout).buffer); }
/** Toglie i vuoti ai lati, porta il volume a −20 dB e trova dove comincia ogni frase: la pausa più vicina al punto previsto dalle lettere. */
export function rifinisci(x, testo) {
  const n = SR / 100, e = Array.from({ length: Math.floor(x.length / n) }, (_, i) => { let s = 0; for (let k = i * n; k < i * n + n; k++) s += x[k] * x[k]; return Math.sqrt(s / n); }), soglia = Math.max(0.003, Math.max(...e) * 0.015), da = e.findIndex((v) => v > soglia), a = e.findLastIndex((v) => v > soglia); if (da < 0) return null;
  const y = x.slice(Math.max(0, da * n - SR * 0.04), Math.min(x.length, (a + 1) * n + SR * 0.12)); let s = 0, m = 0, max = 0; for (const v of y) { if (Math.abs(v) > 0.005) { s += v * v; m++; } max = Math.max(max, Math.abs(v)); }
  const forza = Math.min(0.1 / Math.sqrt(s / m), 0.89 / max), voce = y.length / SR, buchi = []; let inizio = -1, lungo = 0; for (let i = da; i <= a; i++) if (e[i] <= soglia) { if (inizio < 0) inizio = i; } else if (inizio >= 0) { lungo = Math.max(lungo, i - inizio); if (i - inizio >= 7) buchi.push((i - da + 2) / 100); inizio = -1; }
  const pezzi = frasi(testo, Infinity).map(({ da: p, a: q }) => q - p + 6), tot = pezzi.reduce((p, q) => p + q, 0), inizi = [0]; let conta = 0;
  for (const p of pezzi.slice(0, -1)) { conta += p; const atteso = (conta / tot) * voce, b = buchi.filter((v) => v * 1000 > inizi.at(-1) + 200).sort((p, q) => Math.abs(p - atteso) - Math.abs(q - atteso))[0]; inizi.push(Math.round(1000 * (b !== undefined && Math.abs(b - atteso) < 1.2 ? b : Math.max(atteso, inizi.at(-1) / 1000 + 0.2)))); }
  const o = new Int16Array(y.length + Math.round(SR * 0.18)); y.forEach((v, i) => { o[i] = Math.max(-1, Math.min(1, v * forza)) * 32767; }); return { pcm: o, voce, lungo: lungo / 100, inizi };
}
export async function pocket(testo, voce) {
  const f = new FormData(); f.set('text', testo); f.set('voice_url', voce); const r = await fetch(`http://localhost:${PORTA}/tts`, { method: 'POST', body: f, signal: AbortSignal.timeout(240000) }); if (!r.ok) throw new Error(`${r.status} ${(await r.text()).slice(0, 200)}`);
  const b = Buffer.from(await r.arrayBuffer()), i = b.indexOf('data') + 8, n = (b.length - i) >> 1; return Float32Array.from({ length: n }, (_, k) => b.readInt16LE(i + k * 2) / 32768);
}
export const campioni = (f) => { const p = spawnSync('ffmpeg', ['-v', 'error', '-threads', '1', '-i', f, '-ar', SR, '-ac', '1', '-f', 'f32le', 'pipe:1'], { maxBuffer: 1 << 28, windowsHide: true }); if (p.status) throw new Error('ffmpeg: ' + p.stderr); return new Float32Array(new Uint8Array(p.stdout).buffer); };
/** Durata credibile per quel testo, e nessun buco in mezzo. */
export const strana = (r, t) => !r || r.voce < t.length / 24 || r.voce > t.length / 8.5 + 1.2 || r.lungo > 1.3;
export function comprimi(pcm, f) { const p = spawnSync('ffmpeg', ['-v', 'error', '-y', '-threads', '1', '-f', 's16le', '-ar', SR, '-ac', '1', '-i', 'pipe:0', '-c:a', 'libopus', '-b:a', '32k', f], { input: Buffer.from(pcm.buffer), windowsHide: true }); if (p.status) throw new Error('ffmpeg: ' + p.stderr); }

export let server = null;
export async function accendi() {
  const e = { ...process.env, HF_HOME: path.join(MOTORE, 'modelli/hf'), RAYON_NUM_THREADS: PROCESSI }; delete e.HF_TOKEN; server = spawn(PROGRAMMA, ['serve', '--language', 'italian', '--quantize', '--port', PORTA], { env: e, stdio: 'ignore', windowsHide: true }); os.setPriority(server.pid, os.constants.priority.PRIORITY_LOW);
  let uscito = false; const s = server; s.on('exit', () => { uscito = true; if (server === s) server = null; }); for (let i = 0; i < 240; i++) { if (uscito) throw new Error('Pocket si è chiuso subito: porta ' + PORTA + ' occupata?'); try { await fetch(`http://localhost:${PORTA}/`); return; } catch { await attesa(500); } } throw new Error('Pocket non risponde');
}
export function spegni() { server?.kill(); server = null; }

/* ---------- il riascolto ---------- */
let udito = null, sordo = 0, ascoltato = 0;
/** Che cosa non torna in un file; null se l’ascolto non va: la frase resta da controllare. */
async function riascolta(f, detta) { const t0 = Date.now(); while (sordo < 3) try { udito ??= await orecchio(); return confronta(detta, await udito.senti(f)); } catch (e) { console.log(`Riascolto: ${e.message}`); udito?.spegni(); udito = null; sordo++; } finally { ascoltato += Date.now() - t0; } return null; }
/** Fa una frase e la ripete finché chi riascolta sente il testo giusto; tiene la presa migliore. `prima` è l’audio che c’è già, da superare. Se tre prese suonano uguali, rifarla non serve: si smette, e resta scritto. */
async function registra(x, prima) {
  let meglio = null, prove = 0; const giri = new Map(), firma = (l) => l.map((p) => p.testo + '→' + p.audio).join('|'), prova = async (r, tolto) => { let punti = null; if (r) { comprimi(r.pcm, PRESA); punti = await riascolta(PRESA, x.detta); } const v = { r, punti, tolto, strano: strana(r, x.detta) }; v.colpa = (r ? 0 : 99) + (v.strano ? 5 : 0) + colpa(punti || []); if (!meglio || v.colpa < meglio.colpa) meglio = v; return v; };
  const vaglia = async (v) => { if (v.punti?.length !== 1 || v.strano) return; for (const pezzo of v.punti[0].tagli) { const y = togli(Float32Array.from(v.r.pcm, (c) => c / 32768), SR, pezzo), r = y && rifinisci(y, x.testo); if (r && !(await prova(r, v.punti[0].audio)).colpa) return; } };
  if (prima) { meglio = { ...prima, vecchia: true, colpa: (prima.strano ? 5 : 0) + colpa(prima.punti) }; giri.set(firma(prima.punti), 1); await vaglia(prima); }
  while ((!meglio || meglio.colpa) && prove < PROVE) {
    prove++; const v = await prova(rifinisci(ritocca(await pocket(x.detta, suoneria(x.ruolo).base), x.ruolo), x.testo)); if (!v.colpa) break; await vaglia(v); if (!meglio.colpa) break;
    if (v.punti?.length && !v.strano) { const s = firma(v.punti), n = (giri.get(s) || 0) + 1; giri.set(s, n); if (n === 3 && v.colpa <= meglio.colpa && v.punti.every((p) => p.tipo === 'diversa')) { meglio = v; v.sempre = true; break; } }
  } if (!meglio.r) throw new Error('audio vuoto'); return { ...meglio, prove };
}
/** Mette al suo posto il file scelto e lo segna nel registro. */
function deposita(reg, k, x, v, t0) {
  if (!v.vecchia) { comprimi(v.r.pcm, PRESA); for (let i = 0; ; i++) try { fs.renameSync(PRESA, path.join(USCITA, k + '.ogg')); break; } catch (e) { if (i > 50) throw e; Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 100); } // chi gioca può averlo aperto
    reg[k] = { detta: x.detta, ruolo: x.ruolo, voce: x.voce, s: Math.round(v.r.pcm.length / SR * 100) / 100, lavoro: Math.round((Date.now() - t0) / 10) / 100, inizi: v.r.inizi, parole: tempiParole(Float32Array.from(v.r.pcm, (c) => c / 32768), x.testo, v.r.inizi) }; }
  const r = reg[k]; delete r.dubbia; delete r.sempre; if (v.punti) r.sente = v.punti.map((p) => [p.tipo, p.testo, p.audio]); if (v.tolto) r.tolto = v.tolto; if (v.sempre) r.sempre = true; else if (v.strano || v.punti?.length) r.dubbia = true;
}
const inParole = (l) => (l || []).map(([tipo, testo, audio]) => (tipo === 'diversa' ? `«${testo}» suona «${audio}»` : `${tipo} «${audio || testo}»`)).join(', ');

/* ---------- i comandi ---------- */
export const vivo = (pid) => { try { process.kill(pid, 0); return true; } catch { return false; } }, minuti = (s) => (s > 5400 ? `${(s / 3600).toFixed(1)} ore` : `${Math.max(1, Math.round(s / 60))} minuti`);
function stato() {
  const t = testi(), reg = leggi(REGISTRO, {}), o = Object.fromEntries(['pronti', 'creati'].flatMap((q) => PARTI.map((p) => [`${p}, ${q}`, { frasi: 0, fatte: 0, 'minuti pronti': 0 }]))); let lettere = 0, mancano = 0, suono = 0, lavoro = 0;
  for (const [k, x] of t) { const r = o[`${x.parte}, ${x.per}`], si = fatta(reg, k, x); r.frasi++; if (si) { r.fatte++; r['minuti pronti'] += reg[k].s / 60; lettere += x.detta.length; suono += reg[k].s; lavoro += reg[k].lavoro; } else mancano += x.detta.length; } for (const r of Object.values(o)) r['minuti pronti'] = Math.round(r['minuti pronti'] * 10) / 10; console.table(o);
  const file = fs.existsSync(USCITA) ? fs.readdirSync(USCITA).filter((f) => f.endsWith('.ogg')) : [], peso = file.reduce((s, f) => s + fs.statSync(path.join(USCITA, f)).size, 0), orfani = file.filter((f) => !t.has(f.slice(0, -4))), dubbie = [...t].filter(([k, x]) => fatta(reg, k, x) && reg[k].dubbia), b = leggi(BLOCCO, null), n = [...t].filter(([k, x]) => fatta(reg, k, x)).length;
  console.log(`Fatte ${n} su ${t.size} (${Math.round((100 * n) / t.size)}% delle frasi, ${Math.round((100 * lettere) / (lettere + mancano))}% del testo). Audio ${minuti(suono)}, ${(peso / 1048576).toFixed(1)} MB; alla fine circa ${((peso / 1048576) * (lettere + mancano) / (lettere || 1)).toFixed(0)} MB.`); if (mancano && lettere) console.log(`Mancano circa ${minuti((lavoro / lettere) * mancano)} di lavoro al ritmo tenuto finora.`);
  console.log(b && vivo(b.pid) ? `In corso (processo ${b.pid}). Diario: ${DIARIO}` : 'Fermo.'); const scritte = (l) => l.map(([k, x]) => `  ${k} ${x.ruolo}: ${x.testo}${reg[k].sente?.length ? ` [${inParole(reg[k].sente)}]` : ''}`).join('\n'), pronte = [...t].filter(([k, x]) => fatta(reg, k, x)), sempre = pronte.filter(([k]) => reg[k].sempre);
  console.log(`Riascoltate ${pronte.filter(([k]) => reg[k].sente).length} su ${n}.`); if (dubbie.length) console.log(`Dubbie, da sentire a orecchio (${dubbie.length}):\n` + scritte(dubbie)); if (sempre.length) console.log(`Sentite sempre allo stesso modo: o è chi riascolta, o serve una grafia (${sempre.length}):\n` + scritte(sempre)); if (orfani.length) console.log(`Orfani, non più usati (${orfani.length}): ` + orfani.join(' '));
}
/** Dimentica alcune frasi e le rifà; il caso cambia a ogni giro. */
async function rifai(quali) {
  const b = leggi(BLOCCO, null); if (b && vivo(b.pid)) return void console.log('Prima ferma il processo al lavoro.'); const reg = leggi(REGISTRO, {}), t = testi(), no = quali.filter((k) => !t.has(k)); if (no.length || !quali.length) return void console.log('Impronte non valide: ' + no.join(' ')); for (const k of quali) delete reg[k]; scrivi(REGISTRO, reg); await crea([], quali);
}
/** Rimisura le parole dei file già fatti: non rifà nessun audio. */
function tempi() {
  const b = leggi(BLOCCO, null); if (b && vivo(b.pid)) return void console.log('Prima ferma il processo al lavoro.'); const reg = leggi(REGISTRO, {}), t = testi(); let n = 0;
  for (const [k, x] of t) if (fatta(reg, k, x)) { const p = spawnSync('ffmpeg', ['-v', 'error', '-threads', '1', '-i', path.join(USCITA, k + '.ogg'), '-ar', SR, '-ac', '1', '-f', 'f32le', 'pipe:1'], { maxBuffer: 1 << 28, windowsHide: true }); if (p.status) { console.log(k + ': ' + p.stderr); continue; } reg[k].parole = tempiParole(new Float32Array(new Uint8Array(p.stdout).buffer), x.testo, reg[k].inizi); n++; } salva(reg, t); console.log(`Misurate le parole di ${n} file.`);
}
/** Chi sta giocando aspetta le sue frasi (voci-partita.mjs): finché ne ha, questo lavoro si ferma fra una frase e l’altra e gli lascia la voce accesa. */
const cede = async () => { for (let p; (p = leggi(PRECEDENZA, 0)) && p !== process.pid && vivo(p); ) await attesa(1000); };
async function crea(scelte, quali, controllo) {
  const b = leggi(BLOCCO, null); if (b && b.pid !== process.pid && vivo(b.pid)) return void console.log(`C’è già un processo al lavoro (${b.pid}).`); fs.mkdirSync(USCITA, { recursive: true }); fs.rmSync(FERMA, { force: true }); os.setPriority(os.constants.priority.PRIORITY_LOW); const segna = () => fs.writeFileSync(BLOCCO, JSON.stringify({ pid: process.pid, server: server?.pid })); if (b?.server && vivo(b.server)) spawnSync('taskkill', ['/F', '/PID', String(b.server), '/FI', 'IMAGENAME eq pocket-tts.exe'], { windowsHide: true }); segna();
  const chiudi = () => { spegni(); udito?.spegni(); udito = null; fs.rmSync(BLOCCO, { force: true }); }; process.on('SIGINT', () => { chiudi(); process.exit(1); });
  try {
    const edizione = () => fs.statSync(STORIA).mtimeMs, questa = edizione(), t = testi(), reg = leggi(REGISTRO, {}); salva(reg, t); const da = [...t].filter(([k, x]) => (quali ? quali.includes(k) : !scelte.length || scelte.includes(x.parte)) && (controllo ? fatta(reg, k, x) && !reg[k].sente : !fatta(reg, k, x))), vecchie = controllo && new Map(); console.log(`${new Date().toLocaleString('it')}: ${da.length} frasi da ${controllo ? 'riascoltare' : 'fare'}`); if (!da.length) return;
    if (controllo) { // prima si ascolta tutto, poi si accende la voce solo per le frasi dette male
      for (const [i, [k, x]] of da.entries()) { if (fs.existsSync(FERMA)) { salva(reg, t); return void console.log('Fermato su richiesta.'); } const f = path.join(USCITA, k + '.ogg'), punti = await riascolta(f, x.detta); if (!punti) throw new Error('il riascolto non funziona');
        if (punti.length || reg[k].dubbia) vecchie.set(k, { r: { pcm: Int16Array.from(campioni(f), (c) => c * 32767), inizi: reg[k].inizi }, punti, strano: !!reg[k].dubbia }); else reg[k].sente = []; if (i % 25 === 24) { salva(reg, t); console.log(`riascoltate ${i + 1}/${da.length}, da rifare ${vecchie.size}`); } }
      salva(reg, t); const male = da.filter(([k]) => vecchie.has(k)); console.log(`Riascoltate ${da.length} in ${minuti(ascoltato / 1000)}: ${male.length} da rifare.`); da.splice(0, da.length, ...male); if (!da.length) return; }
    const tot = da.reduce((s, [, x]) => s + x.detta.length, 0);
    let fatto = 0, guasti = 0; const inizio = Date.now(); await cede(); await accendi(); segna();
    for (let i = 0; i < da.length; i++) {
      await cede();
      if (fs.existsSync(FERMA)) { return void console.log('Fermato su richiesta.'); } if (edizione() !== questa) { console.log('La storia è cambiata: riparto dai testi nuovi.'); break; } const [k, x] = da[i], t0 = Date.now(), prima = vecchie?.get(k), a0 = ascoltato; let v = null;
      try { v = await registra(x, prima); deposita(reg, k, x, v, t0); guasti = 0; } catch (e) { console.log(`${k}: ${e.message}`); if (++guasti > 8) throw new Error('troppi guasti di fila'); spegni(); await attesa(3000 * guasti); await cede(); await accendi(); segna(); i--; continue; }
      salva(reg, t); fatto += x.detta.length;
      console.log(`${i + 1}/${da.length} ${x.parte} (${x.per}) ${x.ruolo} ${reg[k].s}s in ${((Date.now() - t0) / 1000).toFixed(2)}s, riascolto ${((ascoltato - a0) / 1000).toFixed(2)}s${v.prove > 1 ? `, ${v.prove} prove` : ''}${v.tolto ? `, tolto «${v.tolto}»` : ''}${v.vecchia ? ', resta quella di prima' : ''}${reg[k].dubbia ? ' DUBBIA' : ''}${reg[k].sente?.length ? ': ' + inParole(reg[k].sente) : ''}; mancano ${minuti(((Date.now() - inizio) / 1000 / fatto) * (tot - fatto))}`);
    }
  } finally { chiudi(); }
  await attesa(2000); return crea(scelte, quali, controllo); // la storia può essere cambiata nel frattempo
}
if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [cosa = 'stato', ...parti] = process.argv.slice(2), no = parti.filter((p) => !PARTI.includes(p)); if (no.length && cosa !== 'rifai') { console.log(`Parti: ${PARTI.join(', ')}`); process.exit(2); }
  if (cosa === 'crea') await crea(parti); else if (cosa === 'controlla') await crea(parti, null, true); else if (cosa === 'rifai') await rifai(parti); else if (cosa === 'tempi') tempi(); else if (cosa === 'stato') stato(); else if (cosa === 'ferma') { fs.writeFileSync(FERMA, ''); console.log('Si ferma dopo la frase in corso.'); }
  else if (cosa === 'avvia') { const l = fs.openSync(DIARIO, 'a'), p = spawn(process.execPath, [fileURLToPath(import.meta.url), 'crea', ...parti], { detached: true, stdio: ['ignore', l, l], windowsHide: true }); p.unref(); console.log(`Avviato (processo ${p.pid}). Diario: ${DIARIO}`); } else console.log('Comandi: stato, crea, avvia, controlla, rifai, tempi, ferma');
}
