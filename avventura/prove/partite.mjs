// Uso: node prove/partite.mjs [n] [cartella]. Gioca n partite a caso per ogni protagonista pronto, per ogni classe di personaggio proprio e per ogni modo, e fa le prove mirate di motore e compilatore.
// Senza cartella usa prove/storia-prova. Ogni gruppo di partite gira in un processo suo, al massimo 8.
import assert from 'node:assert/strict';
import { existsSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { execFile, spawnSync } from 'node:child_process';
import { availableParallelism, tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';
import { dirname, join, resolve } from 'node:path';
import * as R from '../regole.js';
import { PERSONAGGI } from '../schede.js';
import { nuovaPartita, vista, mossa, epilogo, allinea, PROTAGONISTI } from '../motore.js';
import { compila, leggiCartella } from '../compila.mjs';
import { RAZZE, CLASSI, proposta, controlla, crea } from '../creazione.js';
const QUI = dirname(fileURLToPath(import.meta.url)), N = +process.argv[2] || 60, CARTELLA = resolve(process.argv[3] || join(QUI, 'storia-prova')), MODI = ['normale', 'senza_ritorno'];
const PRONTE = Object.keys(CLASSI).filter((c) => !['warlock', 'barbaro', 'ranger', 'stregone', 'bardo', 'monaco', 'druido'].includes(c)), NOMI = ['{nome}', '<b>Ugo</b>', 'D’Àngelo', '🦊 Volpe', '$& $1', '{o|a}', '[se via] x', 'Иван'];
/** Le scelte di un personaggio proprio: ogni seme cambia razza, nome e genere. */
function inventa(classe, i) { const s = proposta(classe), r = Object.keys(RAZZE); s.razza = r[i % r.length]; s.nome = NOMI[i % NOMI.length]; s.genere = 'mfn'[i % 3]; const R = RAZZE[s.razza], altre = ['storia', 'natura', 'percezione', 'inganno', 'sopravvivenza', 'arcano']; s.abilita = [...new Set([...s.abilita, ...altre])].filter((a) => !R.comp?.includes(a)).slice(0, CLASSI[classe].quante + 2 + (R.abilitaInPiu || 0)); if (s.magie.length) s.magie = s.magie.slice(0, 3); return s; }
const json = JSON.stringify, copia = (x) => JSON.parse(json(x)), pesca = (r, l) => l[Math.floor(R.caso(r) * l.length)];

/* ---------- un giocatore a caso ---------- */
/** La prossima mossa. mem ricorda che cosa si è già tentato nell'esplorazione. */
function scegliMossa(st, v, r, mem) {
  if (v.tipo === 'battaglia') return v.battaglia.esito ? { t: 'chiudi_battaglia' } : v.battaglia.automatico ? { t: 'automatico', ...(R.caso(r) < 0.6 ? { blocco: true } : {}) } : { t: 'battaglia', az: st.battaglia.fase === 'esplora' ? esplora(st.battaglia, st, r, mem) : lotta(st.battaglia, r, mem) };
  if (v.tipo === 'confronto') { const x = R.caso(r); return x < 0.35 ? { t: 'incalza' } : x < 0.7 ? { t: 'scorri', d: R.caso(r) < 0.6 ? 1 : -1 } : x < 0.97 && v.confronto.prove.length ? { t: 'oppone', oggetto: pesca(r, v.confronto.prove).id } : { t: 'rinuncia' }; }
  if (v.tipo === 'livello') return { t: 'livello', scelta: pesca(r, v.livello.scelte)?.id };
  const l = v.opzioni.filter((o) => !o.chiusa).map((o) => ({ t: 'scegli', i: o.i })); if (v.continua && (!l.length || R.caso(r) < 0.25)) return { t: 'continua' }; return pesca(r, l);
}
function lotta(b, r, mem) {
  if (mem.no > 2) { mem.no = 0; return { t: 'fine' }; } const x = R.caso(r); if (x < 0.75) return R.decidi(structuredClone(b)); if (x < 0.8) return { t: 'fine' }; const u = R.attivo(b);
  return { t: pesca(r, ['muovi', 'attacca', 'magia', 'scatto', 'schiva', 'nascondi', 'mani', 'pozione', 'usa', 'punisci', 'soccorri', 'impeto']), x: Math.floor(R.caso(r) * b.w), y: Math.floor(R.caso(r) * b.h), a: pesca(r, b.unita).id, arma: u.armi && pesca(r, u.armi), id: u.magie?.length ? pesca(r, u.magie) : 'sonno' };
}
function esplora(b, st, r, mem) {
  mem.giri = (mem.giri || 0) + 1; mem.saltati ??= []; mem.limite ??= 5 + Math.floor(R.caso(r) * 60); const u = R.trova(b, st.protagonista);
  if (u.pf < u.pfMax / 2 && b.pozioni > 0 && R.caso(r) < 0.5) return { t: 'pozione', di: u.id, a: u.id };
  const t = R.raggiungibili({ ...b, unita: b.unita.filter((q) => q === u || q.lato !== 'g') }, u, 999), libere = Object.keys(t).filter((k) => !t[k].pieno && b.visti[k]).map((k) => k.split(',').map(Number));
  const verso = (o) => { const [x, y] = [...libere].sort((p, q) => R.dist({ x: p[0], y: p[1] }, o) - R.dist({ x: q[0], y: q[1] }, o) || t[p.join()].c - t[q.join()].c)[0]; return x === u.x && y === u.y ? null : { t: 'muovi', di: u.id, x, y }; };
  if (mem.giri < mem.limite) for (const id of ['porta_scala', 'porta_deposito', 'casse', 'porta_vasca', 'chiave', 'porta_cisterna', 'condotto', 'porta_conca', 'conca']) {
    const o = b.cose.find((c) => c.id === id && !c.fatto); if (!o || mem.saltati.includes(id)) continue; if (R.dist(u, o) <= 1) { mem.saltati.push(id); return { t: 'usa', di: u.id, cosa: id }; } const m = verso(o); if (m && !(mem.prima === json(m))) { mem.prima = json(m); return m; } mem.saltati.push(id);
  }
  return R.dist(u, b.uscita) <= 2 ? { t: 'esci', di: u.id } : verso(b.uscita) || { t: 'esci', di: u.id };
}

/* ---------- controlli a ogni passo ---------- */
function controllaVista(storia, st, v) {
  const t = [v.titolo, ...v.blocchi.flatMap((b) => [b.testo, b.chi ?? '']), ...v.opzioni.flatMap((o) => [o.testo, o.chiusa ?? '', o.costo ?? '']), v.confronto?.testo ?? '', ...(v.epilogo || []).flatMap((e) => [e.titolo, e.testo]), ...st.visioni.map((x) => x.prompt)].map((x) => (st.proprio && typeof x === 'string' ? x.split(st.gruppo[0].nome).join('') : x)); // il nome è testo libero: può contenere di tutto
  assert(t.every((x) => typeof x === 'string'), 'testo mancante'); assert(!t.some((x) => /undefined|NaN|\[object|[{}]/.test(x)), 'testo rotto: ' + t.find((x) => /undefined|NaN|\[object|[{}]/.test(x)));
  assert(!v.opzioni.some((o) => 'peso' in o), 'il peso compare nella vista'); assert(v.opzioni.every((o) => !o.prova || (o.prova.probabilita >= 0 && o.prova.probabilita <= 100)), 'probabilità sbagliata');
  if (!st.finita && v.tipo === 'scena') assert(v.continua || v.opzioni.some((o) => !o.chiusa), `bloccati in «${st.nodo}»`); if (v.tipo === 'confronto') assert(v.confronto.i >= 0 && v.confronto.testo, 'dichiarazione non visibile');
}
function controllaStato(st) {
  for (const p of [...st.gruppo, ...st.temporanei]) assert(Number.isInteger(p.pf) && p.pf <= p.pfMax && (p.pf >= 1 || st.morte) && Object.values(p.slot).every((n) => n >= 0) && Object.values(p.ris).every((n) => n >= 0), `scheda rotta: ${p.id} pf ${p.pf}`);
  assert(st.monete >= 0 && st.pozioni >= 0, 'monete o pozioni negative'); const b = st.battaglia; if (!b) return; assert.equal(b.rng.s, st.rng.s, 'dadi della battaglia staccati da quelli della partita'); assert(b.log.length <= 300, 'registro troppo lungo');
  const posti = new Set(); for (const u of b.unita) if (!u.via && (u.pf > 0 || u.lato === 'g')) { const k = u.x + ',' + u.y; assert(!posti.has(k), 'due creature nella stessa casella: ' + u.nome); posti.add(k); }
}
export function gioca(storia, chi, modo, seme, dati) {
  const proprio = CLASSI[chi] ? inventa(chi, Math.floor(seme / 7919)) : null; let st = nuovaPartita(storia, { protagonista: proprio ? CLASSI[chi].ruolo : chi, modo, seme, id: 'prova', proprio }), gemello = null, mem = {}, mappa = null; const r = { s: seme ^ 0x5bd1e995 }, ricarica = seme % 3 ? -1 : Math.floor(R.caso(r) * 200), inBattaglia = seme % 2 === 0;
  for (let n = 0; ; n++) {
    assert(n < 8000, 'partita senza fine in ' + st.nodo); const v = vista(storia, st); controllaVista(storia, st, v); controllaStato(st); if (n > (dati.mosse || 0)) dati.mosse = n;
    if (st.finita) { assert.equal(v.tipo, 'fine'); assert(v.epilogo.length, 'epilogo vuoto'); dati.epiloghi.add(json(v.epilogo)); dati.percorsi.add(st.percorso.join()); for (const k of st.percorso) dati.nodi.add(k); dati.partite++; dati.morti += st.morte; if (gemello) dati.ricariche++; return st; }
    if (st.battaglia?.id !== mappa) { mappa = st.battaglia?.id; mem = {}; } if (!gemello && ricarica >= 0 && n >= ricarica && (!inBattaglia || st.battaglia)) { gemello = copia(st); dati.inBattaglia += !!st.battaglia; }
    let m = scegliMossa(st, v, r, mem); assert(m, 'nessuna mossa in ' + st.nodo); if (st.guida !== 'no' && R.caso(r) < 0.03) m = { t: 'guida', come: pesca(r, ['auto', 'manuale']), ...(R.caso(r) < 0.5 ? { id: [...st.gruppo, ...st.temporanei].at(-1).id } : {}) }; if (st.tutorial === 'da_fare' && R.caso(r) < 0.2) m = { t: 'tutorial_fatto' };
    dati.spia?.(st, m); const spia = R.caso(r) < 0.05, prima = spia && json(st), q = mossa(storia, st, m); if (spia) { assert.equal(json(st), prima, 'la mossa ha toccato lo stato ricevuto: ' + json(m)); assert.equal(json(mossa(storia, st, m)), json(q), 'stessa mossa, esito diverso: ' + json(m)); }
    if (q.errore) {
      assert(!q.errore.startsWith('Errore interno'), q.errore + ' ' + json(m)); assert(['battaglia', 'incalza', 'scorri', 'guida'].includes(m.t), `mossa offerta e rifiutata: ${json(m)} ${q.errore}`); const { errore, eventi, ...x } = q, { errore: e1, eventi: e2, ...y } = st; for (const k of new Set([...Object.keys(x), ...Object.keys(y)])) if (x[k] !== y[k]) assert.equal(json(x[k]), json(y[k]), 'mossa rifiutata ma stato cambiato: ' + k); mem.no = (mem.no || 0) + 1; dati.rifiutate++;
    } else { mem.no = 0; assert.equal(q.passi, st.passi + 1, 'passi non cresciuti di uno'); if (m.t === 'scegli') dati.opzioni.add(st.nodo + '#' + m.i); if (m.t === 'chiudi_battaglia') { const k = st.battaglia.id + ' ' + st.battaglia.esito; dati.esiti[k] = (dati.esiti[k] || 0) + 1; } }
    if (gemello) { gemello = mossa(storia, gemello, m); if (n % 10 === 0 || q.finita) { const t = json(gemello); assert.equal(t, json(q), 'dopo il ricaricamento il seguito è diverso'); gemello = JSON.parse(t); } } st = q;
  }
}
const vuoti = () => ({ partite: 0, morti: 0, ricariche: 0, inBattaglia: 0, rifiutate: 0, mosse: 0, esiti: {}, nodi: new Set(), opzioni: new Set(), epiloghi: new Set(), percorsi: new Set() });

/* ---------- prove mirate del compilatore ---------- */
const BIBBIA = `variabile via: no, si = no
variabile conto: 0..4 = 0
automatica salve: 0..4 = 0
oggetto sasso: Un sasso | indizio
parlante Tea: img tea | Tea
parlante Hilde: img hilde | Hilde
luogo piazza: La piazza
diario nota: Una nota.
frase chi
  [se via] one
  two
visione acqua: riserva piazza | Drawing of {chi}
tessera brel | peso: 10 | titolo: Brel
  [se via & conto>=1 & salve] Uno.
  Due.
tessera morte | peso: 1 | titolo: Morte
  Tre.`;
const NODI = `== inizio_sera | luogo: piazza
Uno.
-> centro
== inizio_fenwald
-> centro
== inizio_pizzik
-> centro
== centro | luogo: piazza | perla
Testo.
! +sasso
? [eco] Vado. -> tea {via=si, conto+1}
? [colore] Resto. -> resta
-> tea
== tea
@confronto tea
=== confronto tea | chi: Tea | luogo: piazza | pazienza: 2 | vinto: lotta | rinuncia: lotta
sbaglio: Tea: «No.»
# una
Tea: «Ecco.»
  oppone sasso: Io: «No.» -> vinto
== lotta
@battaglia fontana -> vinta: fine | persa: fine
== fine | fine
Fine.`;
const ALTRI = ['campana', 'rete', 'corsia', 'miniera', 'tetti', 'carico', 'commilitone'].map((p) => `\n== inizio_${p}\n-> centro`).join('');
const corri = (nodi, bibbia = BIBBIA) => compila([{ nome: 'bibbia.txt', testo: bibbia }, { nome: '1.txt', testo: nodi }, { nome: '2.txt', testo: '== inizio_kaelos\n-> centro' + ALTRI }]);
const su = (a, b, t = NODI) => { assert(t.includes(a), 'prova scritta male: ' + a); return t.replace(a, () => b); };
/** nome: [storia, bibbia, errore atteso, riga attesa] */
const NEGATIVE = {
  'destinazione inesistente': [su('? [eco] Vado. -> tea', '? [eco] Vado. -> boh'), , /destinazione inesistente: «boh»/, '1.txt:11'],
  'esito di battaglia verso un nodo inesistente': [su('persa: fine', 'persa: boh'), , /destinazione inesistente/, '1.txt:22'],
  'nodo irraggiungibile': [NODI + '\n== isola\nCiao.\n-> fine', , /irraggiungibile: «isola»/, '1.txt:25'],
  'vicolo cieco': [su('-> tea\n== tea', '-> tea\n? [colore] Là. -> muro\n== muro\nFermo.\n== tea'), , /vicolo cieco: da «muro» non si va/, '1.txt:15'],
  'giro da cui non si arriva alla fine': [su('-> tea\n== tea', '-> tea\n? [colore] Là. -> a\n== a\nA.\n-> b\n== b\nB.\n-> a\n== tea'), , /vicolo cieco: da «a» non si arriva mai/, '1.txt:15'],
  'nessun nodo di fine': [su('== fine | fine\nFine.', '== fine\nFine.\n-> centro'), , /nessun nodo «fine»/],
  'variabile non dichiarata in un effetto': [su('conto+1', 'boh+1'), , /variabile non dichiarata: «boh»/, '1.txt:11'],
  'variabile non dichiarata in una condizione': [su('Testo.', '[se boh] Testo.'), , /non dichiarato nella condizione: «boh»/, '1.txt:9'],
  'variabile non dichiarata in un testo': [su('Testo.', 'Testo {v:boh}.'), , /non dichiarato: «\{v:boh\}»/, '1.txt:9'],
  'nome speciale inesistente': [su('Testo.', '[se visto.boh] Testo.'), , /«visto.boh»/, '1.txt:9'],
  'scrivere un nome di sola lettura': [su('conto+1', 'liv+1'), , /si può solo leggere/, '1.txt:11'],
  'scrivere una variabile automatica': [su('conto+1', 'salve+1'), , /la scrive il motore/, '1.txt:11'],
  'parlante non dichiarato': [su('Testo.', 'Bruno: «Ciao.»'), , /parlante non dichiarato: «Bruno»/, '1.txt:9'],
  'battuta senza virgolette': [su('Testo.', 'Tea: ciao.'), , /deve cominciare con «/, '1.txt:9'],
  'oggetto non dichiarato': [su('+sasso', '+boh'), , /oggetto non dichiarato: «boh»/, '1.txt:10'],
  'oggetto opposto non dichiarato': [su('oppone sasso', 'oppone boh'), , /oggetto non dichiarato: «boh»/, '1.txt:20'],
  'luogo non dichiarato': [su('== centro | luogo: piazza', '== centro | luogo: boh'), , /luogo non dichiarato/, '1.txt:8'],
  'diario non dichiarato': [su('conto+1', 'diario boh'), , /diario non dichiarato/, '1.txt:11'],
  'personaggio sconosciuto': [su('conto+1', 'entra boh'), , /personaggio sconosciuto/, '1.txt:11'],
  'valore fuori dai dichiarati': [su('via=si', 'via=forse'), , /«forse» non è un valore di «via»/, '1.txt:11'],
  'valore fuori scala in una condizione': [su('Testo.', '[se conto>=9] Testo.'), , /«9» non è un valore di «conto»/, '1.txt:9'],
  'confronto fra parole con >=': [su('Testo.', '[se via>=1] Testo.'), , /non è un numero/, '1.txt:9'],
  'valore iniziale fuori dai dichiarati': [NODI, su('no, si = no', 'no, si = boh', BIBBIA), /«boh» non è un valore/, 'bibbia.txt:1'],
  'automatica che il motore non scrive': [NODI, BIBBIA + '\nautomatica boh: 0..1 = 0', /il motore non scrive «boh»/],
  'opzione senza peso': [su('? [colore] Resto.', '? Resto.'), , /opzione senza peso/, '1.txt:12'],
  'opzione senza destinazione': [su('Resto. -> resta', 'Resto.'), , /senza destinazione/, '1.txt:12'],
  'prova con un solo esito': [su('? [colore] Resto.', '? [colore] [prova arcano 12] Resto.'), , /prova con un solo esito/, '1.txt:12'],
  'due destinazioni senza prova': [su('-> resta', '-> resta / tea'), , /due destinazioni senza una prova/, '1.txt:12'],
  'abilità sconosciuta': [su('? [colore] Resto. -> resta', '? [colore] [prova cucina 12] Resto. -> resta / tea'), , /abilità sconosciuta/, '1.txt:12'],
  'perla legata a una classe': [su('== centro | luogo: piazza | perla\nTesto.', '== centro\n? [bivio] [se classe=mago] Là. -> p\n? [colore] Altro. -> tea\n== p | perla\nTesto.\n-> tea\n== q | luogo: piazza').replace('-> centro\n== inizio_pizzik', '-> q\n== inizio_pizzik'), , /perla «p» irraggiungibile per sera/, '1.txt:11'],
  'perla legata alla razza': [su('== centro | luogo: piazza | perla\nTesto.', '== centro\n? [bivio] [se razza=nano] Là. -> p\n? [colore] Altro. -> tea\n== p | perla\nTesto.').replace('-> centro\n== inizio_pizzik', '-> centro\n== inizio_pizzik'), , /perla «p» irraggiungibile/, '1.txt:11'],
  'prova che resta in un esito, senza altre uscite': [su('? [eco] Vado. -> tea {via=si, conto+1}\n? [colore] Resto. -> resta\n-> tea', '? [eco] [prova arcano 12] Vado. -> tea / resta {via=si, conto+1}\n? [colore] Resto. -> resta'), , /vicolo cieco: consumate le opzioni/, '1.txt:8'],
  'passaggio dopo uno senza condizione': [su('-> tea\n== tea', '-> tea\n-> fine\n== tea'), , /passaggio irraggiungibile/, '1.txt:14'],
  'giro di soli passaggi': [su('-> tea\n== tea', '-> tea\n? [colore] Là. -> a\n== a\nA.\n[se via] -> fine\n-> b\n== b\n-> a\n== tea'), , /giro senza fine di soli passaggi: a -> b -> a/, '1.txt:15'],
  'uscite chiuse per una classe': [su('? [colore] Resto. -> resta\n-> tea', '[se classe!=mago] -> tea').replace('? [eco] Vado', '? [eco] [se classe!=mago & !via] Vado'), , /nessuna uscita può aprirsi con protagonista: fenwald/, '1.txt:8'],
  'uscite chiuse per un ruolo nuovo': [su('? [colore] Resto. -> resta\n-> tea', '[se protagonista!=tetti] -> tea').replace('? [eco] Vado', '? [eco] [se protagonista!=tetti & !via] Vado'), , /nessuna uscita può aprirsi con protagonista: un personaggio proprio .*\(tetti\)/, '1.txt:8'],
  'perla chiusa a un ruolo nuovo': [su('== centro | luogo: piazza | perla\nTesto.', '== centro\n? [bivio] [se protagonista!=rete] Là. -> p\n? [colore] Altro. -> tea\n== p | perla\nTesto.'), , /perla «p» irraggiungibile per un personaggio proprio .*\(rete\)/, '1.txt:11'],
  'tessera che salta sempre in fondo ma senza chiusura': [NODI, su('  Due.\n', '  [se proprio] salta\n', BIBBIA), /tessera «brel» senza variante di chiusura/, 'bibbia.txt:13'],
  'uscite chiuse per un modo': [su('? [colore] Resto. -> resta\n-> tea', '[se modo=normale] -> tea').replace('? [eco] Vado', '? [eco] [se modo=normale] Vado'), , /nessuna uscita può aprirsi.*modo=senza_ritorno/, '1.txt:8'],
  'uscite chiuse per un genere': [su('? [colore] Resto. -> resta\n-> tea', '[se genere!=n] -> tea').replace('? [eco] Vado', '? [eco] [se genere=f] Vado'), , /nessuna uscita può aprirsi.*genere=n/, '1.txt:8'],
  'mani di chi non le impone': [su('? [colore] Resto.', '? [colore] [costa 5 mani di hilde] Resto.'), , /«hilde» non impone le mani/, '1.txt:12'],
  'razza inesistente': [su('Testo.', '[se razza=orco] Testo.'), , /«orco» non è un valore di «razza»/, '1.txt:9'],
  'magia inesistente': [su('Testo.', '[se ha.magia_boh] Testo.'), , /«ha.magia_boh»/, '1.txt:9'],
  'perla legata a un tiro': [su('== centro | luogo: piazza | perla\nTesto.', '== centro\n? [bivio] [prova arcano 12] Là. -> p / q\n== p | perla\nTesto.\n-> q\n== q | luogo: piazza'), , /perla «p» raggiungibile per sera solo con il successo di una prova/, '1.txt:10'],
  'confronto senza rinuncia': [su(' | rinuncia: lotta', ''), , /confronto senza «rinuncia»/, '1.txt:16'],
  'confronto senza una dichiarazione vincente': [su('  oppone sasso: Io: «No.» -> vinto\n', ''), , /non si può vincere/, '1.txt:16'],
  'confronto inesistente': [su('@confronto tea', '@confronto boh'), , /confronto inesistente/, '1.txt:15'],
  'avanti dopo l’ultima dichiarazione': [su('-> vinto\n', '-> vinto\n# due\nTea: «E poi.»\n  oppone sasso: Io: «Già.» -> avanti\n'), , /non c’è un «avanti»/, '1.txt:21'],
  '{o|a} rotto: graffa aperta': [su('Testo.', 'Stanc{o|a.'), , /graffa spaiata/, '1.txt:9'],
  '{o|a} rotto: quattro forme': [su('Testo.', 'Stanc{o|a|i|e}.'), , /segnaposto rotto/, '1.txt:9'],
  '{o|a} rotto: una forma': [su('Testo.', 'Stanc{o}.'), , /segnaposto rotto/, '1.txt:9'],
  'tessera senza variante di chiusura': [NODI, su('  Due.\n', '', BIBBIA), /tessera «brel» senza variante di chiusura/, 'bibbia.txt:13'],
  'tessera senza peso': [NODI, su(' | peso: 10', '', BIBBIA), /senza peso/, 'bibbia.txt:13'],
  'manca la tessera morte': [NODI, su('tessera morte', 'tessera altro', BIBBIA), /manca «tessera morte»/],
  'frase senza variante di chiusura': [NODI, su('  two\n', '', BIBBIA), /frase «chi» senza variante di chiusura/, 'bibbia.txt:9'],
  'segnaposto senza frase': [NODI, su('of {chi}', 'of {boh}', BIBBIA), /segnaposto senza frase/, 'bibbia.txt:12'],
  'visione non dichiarata': [su('@confronto tea', '@visione boh\n-> fine'), , /visione non dichiarata/, '1.txt:15'],
  'visione senza passaggio': [su('@confronto tea', '@visione acqua'), , /serve un passaggio/, '1.txt:15'],
  'livello senza passaggio': [su('@confronto tea', '@livello 2'), , /serve un passaggio/, '1.txt:15'],
  'memorabile senza evento': [su('piazza | perla', 'piazza | perla | memorabile'), , /senza «evento: id»/, '1.txt:8'],
  'mappa sconosciuta': [su('@battaglia fontana', '@battaglia boh'), , /mappa sconosciuta/, '1.txt:22'],
  'battaglia senza un esito': [su(' | persa: fine', ''), , /senza l’esito «persa/, '1.txt:22'],
  'manca un ingresso': [su('== inizio_pizzik\n-> centro\n', ''), , /manca il nodo d’ingresso «inizio_pizzik»/],
  'nodo doppio': [NODI + '\n== centro\n-> fine', , /«centro» già dichiarato in 1.txt:8/, '1.txt:25'],
  'condizione scritta male': [su('Testo.', '[se (via=si] Testo.'), , /manca una parentesi/, '1.txt:9'],
  'effetto sconosciuto': [su('conto+1', 'balla forte'), , /effetto sconosciuto/, '1.txt:11'],
  'costo scritto male': [su('? [colore] Resto.', '? [colore] [costa] Resto.'), , /costo scritto male/, '1.txt:12'],
  'blocco mai chiuso': [su('Testo.', '[se via]{\nTesto.'), , /mai chiuso/, '1.txt:9'],
  'parentesi di troppo': [su('Testo.', 'Testo.\n}'), , /di troppo/, '1.txt:10'],
  'voce sconosciuta nella testata': [su('piazza | perla', 'piazza | perlla'), , /voce sconosciuta/, '1.txt:8'],
  'manca la bibbia': [null, , /manca il file bibbia/],
};
const AVVISI = {
  'variabile mai letta': [NODI, BIBBIA + '\nvariabile x: 0..1 = 0', /variabile mai usata: «x»/], 'scritta e mai letta': [su('conto+1', 'conto+1, x+1'), BIBBIA + '\nvariabile x: 0..1 = 0', /scritta e mai letta: «x»/],
  'compagno forse assente con un ruolo nuovo': [su('Testo.', '[se protagonista=corsia] Hilde: «Ciao.»'), , /manca \[se presente.hilde\]/],
  'eco mai citata': [su('? [colore] Resto.', '? [eco] Resto.'), , /eco mai citata/], 'compagno forse assente': [su('Testo.', 'Hilde: «Ciao.»'), , /manca \[se presente.hilde\]/], 'una sola opzione': [su('? [colore] Resto. -> resta\n-> tea\n', ''), , /una sola opzione/],
  'possibile vicolo cieco': [su('? [eco] Vado. -> tea {via=si, conto+1}\n? [colore] Resto. -> resta\n-> tea', '? [eco] [se via] Vado. -> tea {via=si, conto+1}\n? [colore] [se conto>=2] Resto. -> tea'), , /possibile vicolo cieco in «centro» con protagonista: sera/],
};

/* ---------- prove mirate del motore ---------- */
const S = compila(leggiCartella(join(QUI, 'storia-prova'))).storia;
const parti = (p = 'sera', modo = 'normale', seme = 7) => nuovaPartita(S, { protagonista: p, modo, seme });
const fai = (st, ...l) => l.reduce((q, m) => { const x = mossa(S, q, m); assert(!x.errore, x.errore + ' ' + json(m)); return x; }, st);
const no = (st, m, motivo) => { const x = mossa(S, st, m); assert.match(x.errore || '', motivo); const { errore, eventi, ...a } = x, { eventi: e, errore: f, ...b } = st; assert.equal(json(a), json(b)); };
/** Una partita ferma in un nodo a scelta, per provare un pezzo solo. */
const metti = (nodo, st = parti(), extra = {}) => ({ ...copia(st), nodo, percorso: [...st.percorso, nodo], risposta: null, dopo: null, ...extra });
const con = (st, ...ids) => ids.reduce((q, id) => { if (!q.gruppo.some((p) => p.id === id)) { const p = PERSONAGGI[id](); q.gruppo.push({ ...p, pieno: copia({ slot: p.slot, ris: p.ris }) }); } return q; }, copia(st));
const finisci = (st) => { let n = 0; while (!st.battaglia.esito && ++n < 3000) { const b = st.battaglia; st = fai(st, vista(S, st).battaglia.automatico ? { t: 'automatico' } : { t: 'battaglia', az: R.decidi(structuredClone(b)) }); } return st; };
const opz = (st, t) => { const o = vista(S, st).opzioni.find((x) => x.testo.includes(t)); assert(o, 'manca l’opzione ' + t); return o; };
/** Un'arena vuota con la scheda data, per provare un'azione. */
function arena(st, unita, cambia = () => {}) { const def = { id: 'fontana', celle: ['############', ...Array(10).fill('#..........#'), '############'], gruppo: [[5, 5], [6, 5], [6, 4], [4, 4]], nemici: unita }; const b = R.nuovaBattaglia(def, [...st.gruppo], { ...st.rng }, { auto: (id) => id !== st.protagonista }), io = st.protagonista; b.t = b.ordine.indexOf(io); Object.assign(R.trova(b, io), { az: { mov: 6, azione: 1, bonus: 1, attacchi: 0, furtivo: true }, reaz: 1 }); cambia(b); return { ...st, nodo: 'rintocco', battaglia: b, rng: { ...b.rng } }; }
const cresci = (p, scelta) => { const st = metti('crescita', parti(p)); return fai(st, { t: 'livello', scelta }); };
const MOTORE = {
  'inizio personale, visione in coda e battuta di Io'() { const st = parti('sera'), v = vista(S, st); assert.equal(st.nodo, 'inizio_sera'); assert.equal(st.passi, 0); assert.equal(st.monete, 6); assert.deepEqual(st.visioni.map((x) => x.evento), ['origine']); assert.match(st.visioni[0].prompt, /silver haired/); assert.deepEqual(v.blocchi.at(-1), { chi: 'Sera', umore: 'stanca', img: 'sera', testo: '«Cerco una donna.»' }); assert.match(parti('pizzik').visioni[0].prompt, /goblin/); },
  'i nodi vuoti si attraversano da soli'() { const st = fai(parti(), { t: 'continua' }); assert.equal(st.nodo, 'piazza_libera'); assert.deepEqual(st.percorso, ['inizio_sera', 'mercato', 'piazza_libera']); assert.equal(st.passi, 1); },
  'accordo col genere, paragrafi e blocchi'() { for (const [p, t] of [['sera', 'entrata'], ['fenwald', 'entrato']]) assert(vista(S, metti('tessa', parti(p))).blocchi[0].testo.includes(t)); const v = vista(S, metti('piazza_libera', parti('fenwald'))); assert.equal(v.blocchi.length, 2); assert.match(v.blocchi[0].testo, /quello che c’è\. I prezzi/); assert.match(vista(S, metti('piazza_libera', parti(), { variabili: { giri: 2 } })).blocchi[0].testo, /spostato\. Guarda/); },
  '«resta»: risposta, opzione consumata, si resta nel nodo'() { const a = fai(parti(), { t: 'continua' }), o = opz(a, 'Belle pere'), b = fai(a, { t: 'scegli', i: o.i }), v = vista(S, b); assert.equal(b.nodo, 'piazza_libera'); assert.equal(v.blocchi[0].chi, 'Tessa'); assert(!v.opzioni.some((x) => x.i === o.i)); assert(v.opzioni.length); no(b, { t: 'scegli', i: o.i }, /non c’è/); },
  'nodo «una»: la strada presa non si ripresenta'() { const a = fai(parti(), { t: 'continua' }), o = opz(a, 'reti'); let b = fai(a, { t: 'scegli', i: o.i }); b = fai(b, { t: 'scegli', i: opz(b, 'La lascio').i }); assert.equal(b.nodo, 'piazza_libera'); assert(!vista(S, b).opzioni.some((x) => x.i === o.i)); },
  'costi: opzione chiusa col motivo, poi pagata'() { const a = metti('piazza_libera', parti(), { monete: 1 }); assert.match(opz(a, 'Compro').chiusa, /monete/); no(a, { t: 'scegli', i: opz(a, 'Compro').i }, /monete/); const b = fai({ ...a, monete: 2 }, { t: 'scegli', i: opz(a, 'Compro').i }); assert.equal(b.monete, 0); assert.equal(b.pozioni, 1); const m = metti('ospizio'), q = fai(m, { t: 'scegli', i: opz(m, 'poso le mani').i }); assert.equal(q.gruppo[0].ris.mani, 0); assert(!vista(S, metti('ospizio', parti('pizzik'))).opzioni.some((x) => x.testo.includes('poso le mani'))); },
  'l’oggetto dato via sparisce'() { const a = metti('piazza_libera', parti(), { oggetti: ['pera'] }), b = fai(a, { t: 'scegli', i: opz(a, 'Regalo').i }); assert.deepEqual(b.oggetti, []); assert.deepEqual(b.diario, ['mercato']); },
  'prova: evento completo, esito coerente, dado deciso dal seme'() { const visti = new Set(); for (let s = 0; s < 40; s++) { const a = metti('dopo', parti('fenwald', 'normale', s), { rng: { s } }), o = opz(a, 'da vicino'), b = fai(a, { t: 'scegli', i: o.i }), e = b.eventi.find((x) => x.t === 'prova'); assert.deepEqual(Object.keys(e).sort(), ['abilita', 'bonus', 'cd', 'chi', 'dadi', 'n', 'nome', 'successo', 't', 'tot', 'vantaggio']); assert.equal(e.tot, e.n + e.bonus); assert.equal(e.successo, e.tot >= 12); assert.equal(b.nodo, e.successo ? 'moneta_ok' : 'moneta_no'); assert.equal(json(fai(copia(a), { t: 'scegli', i: o.i })), json(b)); visti.add(b.nodo); } assert.equal(visti.size, 2); assert.equal(opz(metti('dopo', parti('fenwald')), 'da vicino').prova.probabilita, 60); },
  'prova di un compagno: nascosta se assente, caduto o protagonista'() { const c = 'esaminarla', ha = (st) => vista(S, st).opzioni.some((o) => o.testo.includes(c)); assert(!ha(metti('dopo'))); const st = metti('dopo', con(parti(), 'pizzik')); assert(!ha(st)); st.gruppo.push({ ...parti().gruppo[0], id: 'hilde', nome: 'Hilde' }); assert(ha(st)); const e = fai(st, { t: 'scegli', i: opz(st, c).i }).eventi.find((x) => x.t === 'prova'); assert.equal(e.chi, 'hilde'); assert.equal(e.dadi.length, 2); assert.equal(e.vantaggio, -1); st.gruppo.at(-1).pf = 0; assert(!ha(st)); },
  'variabili: limiti e valori'() { let a = metti('hilde', parti(), { variabili: { ...parti().variabili, fiducia_hilde: 3 } }); a = fai(a, { t: 'scegli', i: 0 }); assert.equal(a.variabili.fiducia_hilde, 3); },
  'riposi'() { const a = metti('dopo_persa'); a.gruppo[0].pf = 1; const b = fai(a, { t: 'continua' }), e = b.eventi.find((x) => x.t === 'riposo'); assert(b.gruppo[0].pf > 1); assert.equal(b.gruppo[0].dvUsati, 1); assert.equal(e.cure[0].n, b.gruppo[0].pf - 1); const c = metti('ospizio', con(parti(), 'fenwald')); c.gruppo[1].slot[1] = 0; const o = opz(c, 'Aiuto'), d = fai(c, { t: 'scegli', i: o.i }); assert.equal(d.gruppo[1].slot[1], 2); assert.equal(d.gruppo[0].ris.mani, 4); },
  'confronto: incalza, sblocca, oppone, vince'() {
    let a = fai(metti('confronto_tea', parti(), { oggetti: ['brocca_riga', 'moneta'] }), { t: 'continua' }); assert.equal(vista(S, a).confronto.tot, 2); no(a, { t: 'scorri', d: -1 }, /prima/); no(a, { t: 'oppone', oggetto: 'pera' }, /Non hai/); no(a, { t: 'scegli', i: 0 }, /non si può/);
    a = fai(a, { t: 'incalza' }); assert.match(vista(S, a).blocchi[0].testo, /Terracotta/); a = fai(a, { t: 'scorri', d: 1 }, { t: 'incalza' }); assert.equal(vista(S, a).confronto.tot, 3); assert.equal(vista(S, a).blocchi.length, 2); a = fai(a, { t: 'oppone', oggetto: 'brocca_riga' }); assert.match(vista(S, a).confronto.testo, /Sotto/); a = fai(a, { t: 'oppone', oggetto: 'moneta' }); assert(vista(S, a).continua); a = fai(a, { t: 'continua' }); assert.equal(a.nodo, 'tea_vinta'); assert.equal(a.variabili.tea, 'smascherata'); },
  'confronto: pazienza finita e rinuncia'() { const a = fai(metti('confronto_tea', parti(), { oggetti: ['moneta'] }), { t: 'continua' }), b = fai(a, { t: 'oppone', oggetto: 'moneta' }); assert.equal(vista(S, b).confronto.pazienza, 1); assert.match(vista(S, b).blocchi[0].testo, /venti letti/); const c = fai(b, { t: 'oppone', oggetto: 'moneta' }); assert.match(vista(S, c).blocchi[0].testo, /Neanche/); assert.equal(fai(c, { t: 'continua' }).nodo, 'tea_persa'); assert.equal(fai(a, { t: 'rinuncia' }).nodo, 'tea_persa'); },
  'livello 2: Sera'() { const v = vista(S, metti('crescita')); assert.equal(v.tipo, 'livello'); assert.deepEqual(v.livello.scelte.map((x) => x.id), ['difesa', 'duello']); no(metti('crescita'), { t: 'livello', scelta: 'boh' }, /Scegli/); no(metti('crescita'), { t: 'continua' }, /Scegli/); const d = cresci('sera', 'difesa').gruppo[0], u = cresci('sera', 'duello'), p = u.gruppo[0]; assert.deepEqual([d.liv, d.pfMax, d.ca, d.slot[1], d.punizione, d.ris.mani], [2, 20, 19, 2, true, 10]); assert.equal(p.ca, 18);
    let danni = []; for (let s = 0; s < 60; s++) { const q = fai({ ...arena(u, [{ tipo: 'melma', x: 6, y: 6 }], (b) => { b.rng.s = s; }), rng: { s } }, { t: 'battaglia', az: { t: 'attacca', arma: p.armi[0], a: 'melma1' } }), e = q.eventi.find((x) => x.t === 'danno'), t = q.eventi.find((x) => x.t === 'd20'); if (e && t.n < 20) danni.push(e.n); } assert(Math.min(...danni) >= 6 && Math.max(...danni) <= 13, danni.join()); },
  'livello 2: compagni compresi, Pizzik senza scelta, Hilde e Fenwald con tre slot'() { const p = metti('crescita', parti('pizzik')); assert.deepEqual(vista(S, p).livello.scelte, []); assert(vista(S, p).continua); const st = metti('crescita', con(parti('pizzik'), 'fenwald')), q = fai(st, { t: 'continua' }); assert.deepEqual(q.gruppo.map((x) => x.liv), q.gruppo.map(() => 2)); assert(q.gruppo[0].azioneScaltra); assert.equal(q.gruppo.find((x) => x.id === 'fenwald').slot[1], 3); const o = opz(metti('piazza_libera', cresci('sera', 'difesa')), 'nana'), h = fai(metti('piazza_libera', cresci('sera', 'difesa')), { t: 'scegli', i: o.i }).gruppo.at(-1); assert.deepEqual([h.id, h.liv, h.slot[1], h.pfMax], ['hilde', 2, 3, 19]); },
  'Portento: un fallimento diventa successo'() { const a = cresci('fenwald', 'divinazione'), p = a.gruppo[0]; assert.equal(p.portento.length, 2); let usato = 0; for (let s = 0; s < 40; s++) { const st = metti('dopo', a, { rng: { s } }); st.gruppo[0].portento = [18, 3]; const q = fai(st, { t: 'scegli', i: opz(st, 'da vicino').i }), e = q.eventi.find((x) => x.t === 'prova'); assert(e.successo); if (e.portento) { usato++; assert.equal(e.portento, 18); assert.deepEqual(q.gruppo[0].portento, [3]); } } assert(usato > 5 && usato < 35); },
  'Plasmare: l’onda tonante gira intorno ai compagni'() { for (const scelta of ['invocazione', 'divinazione']) { let feriti = 0; for (let s = 0; s < 30; s++) { const st = con(cresci('fenwald', scelta), 'sera'); const a = arena({ ...st, rng: { s } }, [{ tipo: 'melma', x: 7, y: 5 }]), q = fai(a, { t: 'battaglia', az: { t: 'magia', id: 'onda_tonante', x: 6, y: 5 } }); const sera = q.battaglia.unita.filter((u) => u.id === 'sera'); feriti += sera.some((u) => u.pf < u.pfMax); assert(!sera.some((u) => u.via)); controllaStato(q); } assert.equal(scelta === 'invocazione' ? feriti : feriti > 5, scelta === 'invocazione' ? 0 : true); } },
  'Azione scaltra: scatto come azione bonus'() { const st = cresci('pizzik'), q = fai(arena(st, [{ tipo: 'melma', x: 10, y: 10 }]), { t: 'battaglia', az: { t: 'scatto' } }), z = R.trova(q.battaglia, 'pizzik').az; assert.deepEqual([z.azione, z.bonus, z.mov], [1, 0, 12]); },
  'battaglia: esito, variabili automatiche e ritorno'() { let ok = 0; for (let s = 0; s < 12; s++) { let a = fai(metti('rintocco', con(parti('sera', 'normale', s), 'pizzik'), { rng: { s } }), { t: 'continua' }); no(a, { t: 'continua' }, /battaglia/); no(a, { t: 'chiudi_battaglia' }, /non è finita/); a = finisci(a); no(a, { t: 'automatico' }, /finita/); const b = a.battaglia, q = fai(a, { t: 'chiudi_battaglia' }); assert.equal(q.battaglia, null); assert.equal(q.nodo, b.esito === 'vinta' ? 'dopo' : 'dopo_persa'); assert.equal(q.variabili.salve, b.segni.salve || 0); const t = b.segni.chi?.tessa; assert.equal(q.variabili['salvata.tessa'], t === 'sera' ? 'io' : t ? 'si' : 'no'); assert(q.gruppo.every((p) => p.pf >= 1)); ok += b.esito === 'vinta'; } assert(ok); },
  'azioni scritte male: rifiutate senza errori interni'() { const a = arena(parti(), [{ tipo: 'melma', x: 6, y: 6 }]), e = arena(parti(), [{ tipo: 'melma', x: 6, y: 6 }], (b) => { b.fase = 'esplora'; b.esplorazione = true; }); for (const st of [a, e]) for (const t of ['muovi', 'attacca', 'magia', 'scatto', 'mani', 'pozione', 'usa', 'libera', 'soccorri', 'esci', 'boh', undefined]) for (const x of [{}, { a: 'boh' }, { a: 'melma1', arma: 'boh', id: 'boh', cosa: 'boh' }, { x: 1.5, y: 2 }, { x: -1, y: 999 }, { n: 'x', a: 'sera' }, { di: 'melma1' }]) { const q = mossa(S, st, { t: 'battaglia', az: { t, ...x } }); assert(!/interno/.test(q.errore || ''), q.errore + json({ t, ...x })); } for (const m of [null, {}, { t: 'boh' }, { t: 'battaglia' }, { t: 'battaglia', az: 3 }, { t: 'guida', come: 'manuale' }]) no(a, m, /./); no(parti(), { t: 'tutorial_fatto' }, /./); no(parti(), { t: 'scegli', i: 99 }, /./); },
  'morte: modo normale e Senza ritorno'() {
    const muore = (id, modo) => { const st = arena(con(parti('sera', modo), 'pizzik'), [{ tipo: 'melma', x: 6, y: 6 }], (b) => { b.esito = 'vinta'; Object.assign(R.trova(b, id), { pf: 0, morto: true }); }); return fai(st, { t: 'chiudi_battaglia' }); };
    let q = muore('pizzik', 'normale'); assert(q.gruppo.find((p) => p.id === 'pizzik').pf >= 1); assert.equal(q.variabili['caduto.pizzik'], 1); assert(!q.morte); q = muore('pizzik', 'senza_ritorno'); assert(!q.gruppo.some((p) => p.id === 'pizzik')); assert(!q.finita); q = muore('sera', 'normale'); assert(!q.finita); q = muore('sera', 'senza_ritorno'); assert(q.morte && q.finita); const v = vista(S, q); assert.equal(v.tipo, 'fine'); assert.deepEqual(v.epilogo.map((x) => x.id), ['morte']); assert.match(v.epilogo[0].titolo, /^Sera/); no(q, { t: 'continua' }, /finita/); },
  'guida: tutorial, tutti, uno solo'() { let a = fai(parti(), { t: 'continua' }); no(a, { t: 'guida', come: 'manuale' }, /da soli/); a = fai(metti('scale', con(parti(), 'pizzik')), { t: 'scegli', i: 0 }); assert.deepEqual([a.guida, a.tutorial], ['auto', 'da_fare']); a = fai(a, { t: 'tutorial_fatto' }, { t: 'continua' }); const auto = (st) => Object.fromEntries(st.battaglia.unita.filter((u) => u.lato === 'g').map((u) => [u.id, u.auto])); assert(auto(a).pizzik); const b = fai(a, { t: 'guida', come: 'manuale', id: 'pizzik' }); assert(!auto(b).pizzik); assert.deepEqual(b.guidaPerId, { pizzik: 'manuale' }); assert(!auto(fai(a, { t: 'guida', come: 'manuale' })).pizzik); no(a, { t: 'guida', come: 'auto', id: 'sera' }, /compagno/); },
  'cisterna: si esce, si rientra e resta com’era'() { let a = fai(metti('giu', parti(), { pozioni: 1 }), { t: 'continua' }); const u = (az) => ({ t: 'battaglia', az }); a = fai(a, u({ t: 'muovi', x: 3, y: 5 }), u({ t: 'usa', cosa: 'porta_deposito' }), u({ t: 'muovi', x: 2, y: 3 }), u({ t: 'esci' }), { t: 'chiudi_battaglia' }); assert.equal(a.nodo, 'scale'); assert(a.mappe.cisterna); a = fai(copia(a), { t: 'scegli', i: 0 }); assert.match(vista(S, a).blocchi[0].testo, /le stesse/); a = fai(a, { t: 'continua' }); assert.equal(a.battaglia.celle[6][3], "'"); assert.equal(a.battaglia.esito, null); assert.equal(a.battaglia.pozioni, 1); },
  'visione: una volta sola, col testo dello stato'() { const a = metti('conca', parti(), { variabili: { ...parti().variabili, salve: 4 } }), v = vista(S, a); assert.equal(v.tipo, 'visione'); assert.deepEqual(v.visione, { evento: 'fontana', riserva: 'conca' }); assert(v.continua && v.blocchi.length); let q = fai(metti('scale', parti(), { variabili: { ...parti().variabili, salve: 4 } }), { t: 'scegli', i: 1 }); assert.match(q.visioni.at(-1).prompt, /grateful crowd/); assert.equal(q.visioni.length, 2); },
  'fine: epilogo in ordine di peso'() { const a = metti('congedo'); const q = fai(a, { t: 'continua' }); assert(q.finita && !q.morte); assert.deepEqual(epilogo(S, q).map((t) => t.id), ['tessa', 'ospizio', 'brel', 'conca', 'compagni']); },
  'protagonista a terra e nessuno che si muove: lo scontro finisce'() { let a = arena(con(parti(), 'pizzik'), [{ tipo: 'melma', x: 9, y: 9 }], (b) => { Object.assign(R.trova(b, 'sera'), { pf: 0, stabile: true }); Object.assign(R.trova(b, 'fenwald'), { pf: 0, stabile: true }); Object.assign(R.trova(b, 'pizzik'), { auto: false, vel: 0 }); R.trova(b, 'melma1').vel = 0; b.t = b.ordine.indexOf('pizzik'); }), n = 0; while (!a.battaglia.esito && ++n < 60) a = fai(a, vista(S, a).battaglia.automatico ? { t: 'automatico' } : { t: 'battaglia', az: { t: 'fine' } }); assert.equal(a.battaglia.esito, 'persa'); assert(n > 18, 'finita troppo presto'); assert.equal(fai(a, { t: 'chiudi_battaglia' }).gruppo[0].pf >= 1, true); },
  'creazione: tutte le classi e le razze danno una scheda completa'() {
    for (const c of PRONTE) for (let i = 0; i < 33; i++) { const s = inventa(c, i); assert.deepEqual(controlla(s), [], c + ' ' + s.razza); const p = crea(s), ufficiale = PERSONAGGI[{ paladino: 'sera', chierico: 'hilde', mago: 'fenwald', ladro: 'pizzik', guerriero: 'renzo' }[c]](); for (const k in ufficiale) assert(k in p || ['astuzia', 'fuga'].includes(k), `${c}: manca ${k}`); assert.equal(p.id, CLASSI[c].ruolo); assert.equal(p.nome, s.nome); assert(p.pf === p.pfMax && p.pf >= 6 && p.ca >= 10); assert.equal(json(p), json(copia(p))); }
    for (const c of PRONTE) { const s = proposta(c); assert.deepEqual(controlla(s), ['Scrivi un nome.']); s.nome = 'Ida'; assert.deepEqual(controlla(s), []); } const n = { ...proposta('chierico'), nome: 'Ada', genere: 'f' }, a = crea(n); assert.deepEqual([a.classe, a.razza, a.pfMax, a.vel, a.car.cos, a.ca], ['Chierica', 'Nana', 11, 5, 15, 18]); },
  'creazione: scelte sbagliate'() {
    const base = { ...proposta('mago'), nome: 'Ida' }, male = (x, m) => { const e = controlla({ ...base, ...x }); assert(e.some((t) => m.test(t)), json(x) + ' ' + e.join()); assert.throws(() => crea({ ...base, ...x })); };
    male({ nome: '   ' }, /nome/); male({ nome: 'x'.repeat(31) }, /30/); male({ nome: 'a\nb' }, /caratteri/); male({ nome: 5 }, /nome/); male({ genere: 'x' }, /genere/); male({ razza: 'constructor' }, /razza/); CLASSI.bardo.pronta = false; try { male({ classe: 'astrologo' }, /Scegli una classe/); } finally { CLASSI.bardo.pronta = true; } male({ classe: '__proto__' }, /classe/); male({ caratteristiche: { ...base.caratteristiche, for: 16 } }, /da 8 a 15/); male({ caratteristiche: { for: 15, des: 15, cos: 15, int: 15, sag: 8, car: 8 } }, /36 punti/); male({ caratteristiche: null }, /da 8 a 15/);
    male({ abilita: ['arcano'] }, /Scegli 4/); male({ abilita: ['arcano', 'arcano', 'storia', 'medicina'] }, /due volte/); male({ abilita: ['atletica', 'natura', 'inganno', 'arcano'] }, /quelle della classe/); male({ abilita: ['boh', 'arcano', 'storia', 'medicina'] }, /non esiste/); male({ razza: 'elfo', abilita: ['percezione', 'arcano', 'storia', 'medicina'] }, /razza/); male({ magie: ['cura_ferite', 'raggio_gelo'] }, /non può preparare/); male({ magie: ['sonno'] }, /trucchetto/); male({ caratteristiche: { for: 15, des: 14, cos: 13, int: 8, sag: 10, car: 12 } }, /Puoi preparare 1/); male({ ritratto: 'javascript:alert(1)' }, /ritratto/); male({ ritratto: '//altro.sito/x.png' }, /ritratto/); assert(controlla(null).length && controlla({}).length);
    assert.throws(() => nuovaPartita(S, { protagonista: 'sera', proprio: base }), /ruolo/); assert.equal(crea({ ...base, nome: '👩‍🚒'.repeat(2) }).nome, '👩‍🚒👩‍🚒'); },
  'personaggio proprio: nome, genere, compagni e capacità'() {
    const mio = (c, x = {}) => nuovaPartita(S, { protagonista: CLASSI[c].ruolo, seme: 3, proprio: { ...proposta(c), nome: '{nome}', ...x } }); const t = (st) => vista(S, metti('tessa', st)).blocchi.at(-1).testo; assert.match(t(mio('mago', { genere: 'f' })), /guarda \{nome\}, che è entrata/); assert.match(t(mio('mago', { genere: 'm' })), /entrato/); assert.match(t(mio('mago', { genere: 'n' })), /arrivando/); assert.match(vista(S, metti('piazza_libera', mio('ladro'))).blocchi.map((b) => b.testo).join(' '), /seggiolino/);
    const io = vista(S, mio('paladino', { nome: 'Ugo', ritratto: '/file/x.png' })).blocchi.at(-1); assert.deepEqual([io.chi, io.img], ['Ugo', '/file/x.png']); assert.equal(vista(S, mio('paladino')).blocchi.at(-1).img, null); const h = (st) => { const m = metti('piazza_libera', st); return fai(m, { t: 'scegli', i: opz(m, 'nana').i }).gruppo.at(-1).id; }; assert.equal(h(mio('chierico')), 'renzo'); assert.equal(h(mio('paladino')), 'hilde'); assert.deepEqual(fai(metti('dopo', mio('guerriero')), { t: 'continua' }).temporanei.map((p) => p.id), ['hilde']);
    const mani = (st) => vista(S, metti('ospizio', st)).opzioni.some((o) => o.testo.includes('poso le mani')); assert(mani(mio('paladino'))); assert(!mani(mio('chierico'))); assert(!mani(parti('fenwald'))); assert.equal(vista(S, mio('mago')).opzioni.length, 3); assert.equal(vista(S, mio('mago', { magie: ['raggio_gelo'] })).opzioni.length, 2); },
  'genere si legge in testi, tessere e frasi'() {
    const bib = su('  Tre.', '  [se genere=f] F.\n  [se genere=m] M.\n  N.', su('  [se via] one\n  two', '  [se genere=f] F\n  [se genere=m] M\n  N', BIBBIA)), X = corri(su('Uno.\n', 'Uno.\n[se genere=f] F.\n[se genere=m] M.\n[se genere=n] N.\n').replace('== inizio_sera | luogo: piazza', '== inizio_sera | luogo: piazza | memorabile | evento: acqua'), bib).storia; assert(X);
    const legge = (st, g) => { assert(vista(X, st).blocchi[0].testo.endsWith(g + '.')); assert(st.visioni[0].prompt.endsWith(' ' + g)); assert.equal(epilogo(X, { ...st, morte: true })[0].testo, g + '.'); };
    legge(nuovaPartita(X, { protagonista: 'sera' }), 'F'); for (const g of 'mfn') legge(nuovaPartita(X, { protagonista: 'sera', proprio: { ...proposta('paladino'), nome: 'Ida', genere: g } }), g.toUpperCase()); assert.deepEqual(PROTAGONISTI.map((p) => parti(p).gruppo[0].genere), ['f', 'm', 'm', 'm']); },
  'mani: del protagonista o di Sera'() {
    const f = metti('ospizio', parti('fenwald')), o = opz(f, 'Chiedo a Sera'), q = fai(f, { t: 'scegli', i: o.i }), sera = (st) => st.gruppo.find((p) => p.id === 'sera'); assert.match(o.costo, /di Sera$/); assert.equal(sera(q).ris.mani, 0); assert(!vista(S, metti('ospizio')).opzioni.some((x) => x.testo.includes('Chiedo a Sera')));
    const g = copia(f); sera(g).ris.mani = 2; assert.match(opz(g, 'Chiedo a Sera').chiusa, /bastano/); no(g, { t: 'scegli', i: o.i }, /bastano/); g.gruppo = g.gruppo.filter((p) => p.id !== 'sera'); assert(!vista(S, g).opzioni.some((x) => x.i === o.i));
    const X = corri(su('conto+1', 'conto+1, mani-2 di sera, mani-1')).storia; assert(X); let a = nuovaPartita(X, { protagonista: 'fenwald' }); a.gruppo.push(sera(f)); a = mossa(X, a, { t: 'scegli', i: 0 }); assert.equal(sera(a).ris.mani, 3); },
  'livello 2: impeto del guerriero e scelta non prevista rifiutata'() {
    const g = metti('crescita', nuovaPartita(S, { protagonista: 'pizzik', proprio: { ...proposta('guerriero'), nome: 'Ida' } })); no(g, { t: 'livello', scelta: 'difesa' }, /non prevede/); no(metti('crescita', parti('pizzik')), { t: 'continua', scelta: 'boh' }, /non prevede/); let q = fai(g, { t: 'livello' }); assert.equal(q.gruppo[0].ris.impeto, 1);
    const a = arena(q, [{ tipo: 'melma', x: 10, y: 10 }]), b = fai(a, { t: 'battaglia', az: { t: 'impeto' } }); assert.equal(R.trova(b.battaglia, 'pizzik').az.azione, 2); no(b, { t: 'battaglia', az: { t: 'impeto' } }, /riposo/); q = metti('dopo_persa', q); q.gruppo[0].ris.impeto = 0; assert.equal(fai(q, { t: 'continua' }).gruppo[0].ris.impeto, 1); },
  'allinea: storia cambiata dopo il salvataggio'() {
    const nuova = (f = () => {}) => { const x = copia(S); x.versione = 'nuova'; f(x); return x; }, st = metti('piazza_libera', parti(), { usate: { piazza_libera: [0, 2], dopo: [0] }, oggetti: ['pera', 'moneta'] }); st.variabili.vecchia = 3; st.variabili.giri = 3; st.variabili['caduto.pizzik'] = 1; assert.equal(allinea(S, st).st, st); assert.equal(allinea(S, st).avviso, null);
    const prima = json(st), N1 = nuova((x) => { x.variabili.fresca = { valori: ['a', 'b'], iniziale: 'b' }; x.variabili.giri.max = 2; delete x.oggetti.pera; }), { st: q, avviso } = allinea(N1, st); assert.equal(json(st), prima); assert(avviso); assert.deepEqual([q.storia, q.variabili.fresca, q.variabili.vecchia, q.variabili.giri, q.variabili['caduto.pizzik']], ['nuova', 'b', undefined, 2, 1]); assert.deepEqual([q.usate, q.oggetti, q.passi, q.monete], [{ dopo: [0] }, ['moneta'], st.passi, st.monete]); assert(vista(N1, q).opzioni.length);
    const N2 = nuova((x) => { delete x.nodi.piazza_libera; }), c = allinea(N2, st); assert.equal(c.st.nodo, 'inizio_sera'); assert.equal(c.st.monete, st.monete); assert.match(c.avviso, /non esiste più/); const tutto = allinea(nuova(), { ...copia(st), nodo: 'boh', percorso: ['boh'] }); assert.equal(tutto.st.nodo, 'inizio_sera');
    const b = fai(metti('rintocco'), { t: 'continua' }); assert.equal(json(allinea(nuova(), b).st.battaglia), json(b.battaglia)); const senza = nuova((x) => { x.nodi.rintocco.speciale = { t: 'battaglia', id: 'altra', esiti: {} }; }), d = allinea(senza, b); assert.equal(d.st.battaglia, null); assert(/scontro/.test(d.avviso) && vista(senza, d.st).continua); assert.equal(allinea(nuova((x) => { delete x.nodi.rintocco; }), b).st.battaglia, null);
    const k = fai(metti('confronto_tea'), { t: 'continua' }, { t: 'scorri', d: 1 }), k1 = nuova((x) => { x.confronti.tea.dichiarazioni.splice(1, 1); }), e = allinea(k1, k).st; assert.equal(vista(k1, e).confronto.i, 0); assert.equal(allinea(nuova(), k).st.confronto.i, 1); const k2 = nuova((x) => { delete x.confronti.tea; x.nodi.confronto_tea.speciale = null; x.nodi.confronto_tea.passaggi = [{ a: 'giu', effetti: [] }]; }); assert.equal(allinea(k2, k).st.confronto, null);
    const r = metti('ospizio', parti(), { risposta: [{ chi: null, testo: 'Sì.' }], dopo: 'aiuto' }); assert.equal(allinea(nuova(), r).st.dopo, 'aiuto'); assert.equal(allinea(nuova((x) => { delete x.nodi.aiuto; }), r).st.dopo, null); const f = fai(metti('congedo', parti('sera', 'senza_ritorno')), { t: 'continua' }); assert(allinea(nuova(), f).st.finita); assert(!allinea(nuova((x) => { delete x.nodi.fine; }), f).st.finita); },
  'personaggio proprio: livello 2 per le cinque classi'() { const liv = (c, scelta) => fai(metti('crescita', nuovaPartita(S, { protagonista: CLASSI[c].ruolo, proprio: { ...proposta(c), nome: 'Ida' } })), { t: 'livello', scelta }).gruppo[0]; for (const [c, s] of [['paladino', 'duello'], ['chierico'], ['mago', 'divinazione'], ['ladro'], ['guerriero']]) { const a = crea({ ...proposta(c), nome: 'Ida' }), p = liv(c, s); assert.equal(p.liv, 2); assert.equal(p.pfMax - a.pfMax, CLASSI[c].dv / 2 + 1 + Math.floor((a.car.cos - 10) / 2) + (c === 'chierico' ? 1 : 0)); assert.equal(p.nome, 'Ida'); if (c !== 'ladro' && c !== 'guerriero') assert.equal(p.slot[1], c === 'paladino' ? 2 : 3); } assert(liv('ladro').azioneScaltra); assert.deepEqual(liv('paladino', 'duello').armi, ['spada_lunga_duello', 'giavellotto']); },
  'centocinquanta creature: branchi, alleati e peso del salvataggio'() {
    let st = metti('rintocco', con(parti('sera', 'normale', 3), 'pizzik', 'renzo')); st.guida = 'auto'; const riga = '#' + '.'.repeat(38) + '#', def = { id: 'fontana', celle: ['#'.repeat(40), ...Array(24).fill(riga), '#'.repeat(40)], gruppo: [[20, 12]], nemici: [{ tipo: 'ratto', n: 80, x: 32, y: 12, gruppo: 'a' }, { tipo: 'annegato', n: 20, x: 35, y: 5, gruppo: 'b' }], alleati: [{ tipo: 'ratto', n: 46, x: 10, y: 12, gruppo: 'amici' }] };
    const b = R.nuovaBattaglia(def, st.gruppo, { ...st.rng }, { auto: (id) => id !== 'sera' }); assert.equal(b.unita.length, 150); st = { ...st, battaglia: b, rng: { ...b.rng } }; const amico = b.unita.find((u) => u.lato === 'g' && u.tipo);
    assert.equal(R.trova(fai(st, { t: 'guida', come: 'manuale', id: amico.id }).battaglia, amico.id).auto, false); const m = fai(st, { t: 'guida', come: 'manuale', branca: amico.branca }); assert.equal(m.battaglia.unita.filter((u) => u.tipo && u.lato === 'g' && !u.auto).length, 46); no(st, { t: 'guida', come: 'auto', branca: 'boh' }, /branco/);
    let massimo = 0, lento = 0, n = 0; while (!st.battaglia.esito && ++n < 400) { const t0 = performance.now(), auto = vista(S, st).battaglia.automatico; st = fai(st, auto ? { t: 'automatico', blocco: true } : { t: 'battaglia', az: R.decidi(structuredClone(st.battaglia)) }); lento = Math.max(lento, performance.now() - t0); massimo = Math.max(massimo, Buffer.byteLength(json(st))); assert(st.battaglia.log.length <= 300); }
    console.log(`     150 unità: ${n} mosse, esito ${st.battaglia.esito}, stato al massimo ${Math.round(massimo / 1024)} KB, mossa più lenta ${Math.round(lento)} ms`); assert(st.battaglia.esito); assert(massimo < 1e6, 'stato troppo grande: ' + massimo); const q = fai({ ...st, guidaPerId: { [amico.id]: 'auto', pizzik: 'auto' } }, { t: 'chiudi_battaglia' }); assert.deepEqual(q.gruppo.map((p) => p.id), ['sera', 'fenwald', 'pizzik', 'renzo']); assert(!q.gruppo.some((p) => p.tipo)); assert.deepEqual(q.guidaPerId, { pizzik: 'auto' }); },
};
function mirate() {
  let falliti = 0; const prova = (n, f) => { const t0 = performance.now(); try { f(); } catch (e) { falliti++; console.log('NO  ', n, '\n    ', String(e.message).slice(0, 500).replace(/\n/g, ' '), (e.stack.split('\n').find((l) => l.includes('partite.mjs') && !l.includes('assert')) || '').trim()); } if (performance.now() - t0 > 3000) console.log(`     ${n}: ${Math.round((performance.now() - t0) / 1000)} s`); };
  prova('la storia minima è sana', () => { const c = corri(NODI); assert.deepEqual(c.errori, []); assert.deepEqual(c.avvisi, []); }); prova('la storia di prova è sana', () => assert(S));
  for (const [n, [nodi, bib, atteso, riga]] of Object.entries(NEGATIVE)) prova('compilatore: ' + n, () => { const c = nodi === null ? compila([{ nome: '1.txt', testo: NODI }]) : corri(nodi, bib); assert.equal(c.storia, null, 'nessun errore'); const e = c.errori.find((x) => atteso.test(x.t)); assert(e, 'errori trovati: ' + c.errori.map((x) => x.q + ' ' + x.t).join('; ')); if (riga) assert.equal(e.q, riga); });
  for (const [n, [nodi, bib, atteso]] of Object.entries(AVVISI)) prova('avviso: ' + n, () => { const c = corri(nodi, bib); assert(c.storia, c.errori.map((x) => x.t).join()); assert(c.avvisi.some((x) => atteso.test(x.t)), c.avvisi.map((x) => x.t).join('; ')); });
  prova('con errori il comando non scrive ed esce con 1', () => { const d = mkdtempSync(join(tmpdir(), 'merenvale-')); try { const lancia = () => spawnSync(process.execPath, [join(QUI, '..', 'compila.mjs'), d, join(d, 'u.json')], { encoding: 'utf8' }); writeFileSync(join(d, 'bibbia.txt'), BIBBIA); writeFileSync(join(d, '1.txt'), su('? [colore] Resto.', '? Resto.')); let q = lancia(); assert.equal(q.status, 1); assert(!existsSync(join(d, 'u.json'))); assert.match(q.stderr, /1\.txt:12: ERRORE/); writeFileSync(join(d, '1.txt'), NODI + '\n== inizio_kaelos\n-> centro' + ALTRI); q = lancia(); assert.equal(q.status, 0, q.stderr); assert(existsSync(join(d, 'u.json'))); } finally { rmSync(d, { recursive: true }); } });
  for (const [n, f] of Object.entries(MOTORE)) prova('motore: ' + n, f); const tot = 3 + Object.keys(NEGATIVE).length + Object.keys(AVVISI).length + Object.keys(MOTORE).length; console.log(`Prove mirate: ${tot - falliti} su ${tot} (${Object.keys(NEGATIVE).length} negative del compilatore, ${Object.keys(AVVISI).length} avvisi, ${Object.keys(MOTORE).length} del motore).`); return falliti;
}

/* ---------- avvio ---------- */
if (process.argv[4] === 'mirate') process.exitCode = mirate() ? 1 : 0;
else if (process.argv[4]) {
  const [p, modo] = process.argv.slice(4), { storia } = compila(leggiCartella(CARTELLA)), dati = vuoti(), errori = [];
  for (let i = 0; i < N; i++) try { gioca(storia, p, modo, i * 7919 + 13, dati); } catch (e) { if (errori.length < 5) errori.push(`seme ${i * 7919 + 13}: ${String(e.message).slice(0, 400)} ${e.code === 'ERR_ASSERTION' ? '' : e.stack.split('\n')[1]}`); else errori.push(''); }
  console.log(json({ ...dati, nodi: [...dati.nodi], opzioni: [...dati.opzioni], epiloghi: [...dati.epiloghi], percorsi: [...dati.percorsi], errori }));
} else {
  const t0 = Date.now(), { storia, errori } = compila(leggiCartella(CARTELLA)); if (!storia) { for (const e of errori) console.log(e.q, e.t); console.log('La storia non si compila.'); process.exit(1); }
  const lavori = [['mirate'], ...[...PROTAGONISTI, ...PRONTE].flatMap((p) => MODI.map((m) => [p, m]))], coda = [...lavori], somma = {}, tutto = vuoti(); let male = 0;
  const lancia = (l) => new Promise((ok) => execFile(process.execPath, [fileURLToPath(import.meta.url), N, CARTELLA, ...l], { timeout: 170000, maxBuffer: 1e9 }, (err, o) => {
    if (l[0] === 'mirate') { console.log(o.trim()); if (err) male++; return ok(); } let x; try { x = JSON.parse(o); } catch { console.log('processo fallito', l.join(' '), String(err).slice(0, 600)); male++; return ok(); }
    const k = (CLASSI[l[0]] ? 'proprio ' : '') + l[0] + ' ' + l[1], s = (somma[k] ??= vuoti()); for (const d of [s, tutto]) { for (const c of ['partite', 'morti', 'ricariche', 'inBattaglia', 'rifiutate']) d[c] += x[c]; d.mosse = Math.max(d.mosse, x.mosse); for (const c of ['nodi', 'opzioni', 'epiloghi', 'percorsi']) for (const v of x[c]) d[c].add(v); for (const e in x.esiti) d.esiti[e] = (d.esiti[e] || 0) + x.esiti[e]; }
    for (const e of x.errori) { male++; if (e) console.log('ERRORE', k, e); } ok();
  }));
  await Promise.all(Array.from({ length: Math.min(8, availableParallelism()) }, async () => { for (let l; (l = coda.shift()); ) await lancia(l); }));
  console.table(Object.fromEntries(Object.entries(somma).map(([k, s]) => [k, { partite: s.partite, 'morti (protagonista)': s.morti, 'epiloghi diversi': s.epiloghi.size, 'percorsi diversi': s.percorsi.size, ricaricate: s.ricariche, 'in battaglia': s.inBattaglia, 'mosse al massimo': s.mosse }])));
  const nodi = Object.keys(storia.nodi), opzioni = nodi.flatMap((k) => storia.nodi[k].opzioni.map((_, i) => k + '#' + i)), mancaN = nodi.filter((k) => !tutto.nodi.has(k)), mancaO = opzioni.filter((k) => !tutto.opzioni.has(k));
  console.log(`Nodi visti ${nodi.length - mancaN.length} su ${nodi.length}${mancaN.length ? ', mai visti: ' + mancaN.join(', ') : ''}. Opzioni scelte ${opzioni.length - mancaO.length} su ${opzioni.length}${mancaO.length ? ', mai scelte: ' + mancaO.join(', ') : ''}.`);
  console.log(`Epiloghi diversi mostrati: ${tutto.epiloghi.size}. Esiti delle battaglie: ${Object.entries(tutto.esiti).map(([k, n]) => k + ' ' + n).join(', ')}. Mosse rifiutate: ${tutto.rifiutate}. Tempo: ${Math.round((Date.now() - t0) / 1000)} s.`);
  console.log(male ? `CI SONO ERRORI: ${male}` : 'tutto a posto'); process.exitCode = male ? 1 : 0;
}
