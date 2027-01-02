// La storia scaricata, da capo a fondo nell'app vera: si cambia una frase e si aggiunge uno scontro, si pacchettizza, il programma già
// compilato la scarica da un GitHub finto e la gioca. Poi ciò che può andare storto. La chiave di firma è temporanea, fatta qui.
// Uso: node prove/storia.mjs [cartella delle schermate]. ARCHIVI=<cartella> dice dove sono gli archivi delle immagini, se non stanno in progetto/lavori/contenuti.
import assert from 'node:assert/strict';
import { execFileSync, execSync } from 'node:child_process';
import { closeSync, copyFileSync, cpSync, mkdirSync, openSync, readdirSync, readFileSync, readSync, writeFileSync, writeSync } from 'node:fs';
import path from 'node:path';
import { apri, pausa } from './finestra.mjs';
import { ARCHIVI, cartella, ELENCO, github, leggi, RADICE } from './finto.mjs';

const dati = cartella('storia-dati'), lavoro = cartella('storia-pacchetti'), uscita = path.join(lavoro, 'uscite'), FOTO = process.argv[2] || path.join(dati, 'schermate');
const G = await github(); G.cartelle.unshift(uscita); mkdirSync(FOTO, { recursive: true });

/* ---------- le immagini già scaricate e un salvataggio della 0.1.0 ---------- */
const immagini = leggi(ELENCO).gruppi.find((g) => g.nome === 'immagini'), D = path.join(dati, 'contenuti/immagini'); mkdirSync(D, { recursive: true });
for (const a of immagini.archivi) copyFileSync(path.join(process.env.ARCHIVI || ARCHIVI, a.nome), path.join(D, a.nome));
writeFileSync(path.join(D, 'elenco.json'), JSON.stringify(immagini));
mkdirSync(path.join(dati, 'salvataggi/partite/s1'), { recursive: true }); copyFileSync(path.join(RADICE, 'avventura-rust/merenvale/tests/salvataggio-0.1.0.auto'), path.join(dati, 'salvataggi/partite/s1/auto.a'));

/* ---------- pacchetti ---------- */
const chiave = (nome) => { const f = path.join(lavoro, nome); execSync(`npx -y @tauri-apps/cli@2.13.1 signer generate --ci -p prova -w "${f}"`, { stdio: 'pipe' }); return f; };
const buona = chiave('chiave'), altra = chiave('chiave-altrui'), pubblica = readFileSync(buona + '.pub', 'utf8').trim();
const ritocca = (f, prima, dopo) => { const t = readFileSync(f, 'utf8'); assert(t.includes(prima), `in ${path.basename(f)} non c’è «${prima}»`); writeFileSync(f, t.replace(prima, dopo)); };
const FRASE = 'Dalla scalinata che scende al porto di Brel si vede tutta la piazza del mercato.', NUOVA = 'Dalla scalinata del porto si vede tutto il mercato di Brel.', SCELTA = 'Guardo dentro la vasca della fontana.';
function aggiunta(d) {
  const testi = path.join(d, '1-inizi.txt');
  ritocca(testi, FRASE, NUOVA);
  ritocca(testi, '? [eco] La chiave del santuario la porto al collo', `? [eco] ${SCELTA} -> agguato_prova\n? [eco] La chiave del santuario la porto al collo`);
  ritocca(testi, '== sera_pellegrino |', '== agguato_prova | luogo: piazza | titolo: Un agguato\nL’acqua si muove.\n@battaglia agguato -> vinta: sera_pellegrino | persa: sera_pellegrino\n\n== sera_pellegrino |');
  const f = path.join(d, 'mappe.json'), mappe = JSON.parse(readFileSync(f)), { titolo, stile, sfondo, celle, gruppo, nemici } = mappe.fontana;
  mappe.agguato = { id: 'agguato', titolo: 'L’agguato', stile, sfondo, celle, gruppo, nemici: nemici.slice(0, 1) };
  writeFileSync(f, JSON.stringify(mappe));
}
/** Una storia fatta con l’attrezzo vero da una copia di avventura/storia ritoccata. */
function esce(numero, { tocca, motore = '0.1.2', con = buona } = {}) {
  const d = path.join(lavoro, 'storia-' + numero); cpSync(path.join(RADICE, 'avventura/storia'), d, { recursive: true });
  tocca?.(d); writeFileSync(path.join(d, 'pacchetto.json'), JSON.stringify({ versione: numero, motore }));
  execFileSync('node', [path.join(RADICE, 'progetto/attrezzi/storia.mjs'), '--cartella', d, '--uscita', path.join(uscita, 'storia')], { env: { ...process.env, TAURI_SIGNING_PRIVATE_KEY: con, TAURI_SIGNING_PRIVATE_KEY_PASSWORD: 'prova' }, stdio: 'pipe' });
  return JSON.parse(JSON.parse(readFileSync(path.join(uscita, 'storia/storia.json'))).dati).gruppo.archivi[0].nome;
}

/* ---------- l’app ---------- */
let a;
const ambiente = { MERENVALE_APP_GITHUB: G.indirizzo, MERENVALE_APP_CHIAVE_STORIA: pubblica };
const apriLo = async () => { a = await apri({ dati, ambiente, porta: 9347 }); await a.attendi(`document.querySelector('.launcher')`, 'launcher'); };
const stato = async () => (await a.js(`window.__TAURI__.core.invoke('launcher',{azione:'stato'})`)).storia;
const finito = async () => { for (let i = 0; i < 300; i++) { const s = await stato(); if (!s.lavora) return s; await pausa(100); } throw new Error('Il controllo della storia non finisce.'); };
const cerca = async () => { await a.clicca('.carta-launcher button', 'Controlla ora'); await pausa(200); return finito(); };
const versione = async () => (await a.motore({ op: 'storia' })).versione_storia;
const foto = (n) => a.foto(path.join(FOTO, n + '.png'));
const cartelle = () => readdirSync(path.join(dati, 'storia')).filter((f) => /^v\d+$/.test(f)).sort();
const gioca = async () => { await a.js(`(localStorage['merenvale:preferenze']='{"guida":"vista"}',localStorage['merenvale:audio']=JSON.stringify({...JSON.parse(localStorage['merenvale:audio']||'{}'),avanti:false}),0)`); await a.clicca('.gioca', 'Gioca'); await a.attendi(`document.querySelector('.voce')`, 'menu'); };
const passo = (x) => console.log('ok  ' + x);

try {
  // 1. senza storie pubblicate si gioca quella del programma
  await G.accendi(); await apriLo(); let s = await finito(); assert.deepEqual([s.numero, s.pronta, s.detto], [1, null, '']); const base = await versione(); await a.chiudi(); passo('nessuna storia pubblicata');

  // 2. esce una storia nuova: arriva, ma entra alla prossima apertura
  esce(2, { tocca: aggiunta }); await apriLo(); s = await finito(); assert.deepEqual([s.numero, s.pronta], [1, 2], s.detto); assert.equal(await versione(), base, 'a programma aperto non cambia');
  await a.attendi(`document.querySelector('.scarichi').textContent.includes('entra alla prossima apertura')`, 'la riga della storia'); await pausa(400); await foto('1-storia-arrivata'); await a.chiudi(); passo('scaricata, non ancora usata');

  // 3. riaperto: la frase nuova, la scelta nuova, lo scontro nuovo
  await apriLo(); s = await finito(); assert.deepEqual([s.numero, s.pronta], [2, null], s.detto); const due = await versione(); assert.notEqual(due, base); await gioca();
  await a.clicca('.voce', 'Nuova partita'); await a.clicca('.eroe', 'Sera'); await a.clicca('.nuova button', 'Comincia'); await a.attendi(`document.querySelector('.scena')`, 'prima scena');
  await a.attendi(`document.querySelector('.scena').textContent.includes('tutto il mercato')`, 'la frase cambiata'); await pausa(600); await foto('2-frase-cambiata');
  for (let i = 0; i < 60 && !await a.js(`[...document.querySelectorAll('.scelta')].some(e=>e.textContent.includes(${JSON.stringify(SCELTA)}))`); i++) { await a.tasto(' '); await pausa(250); }
  await a.clicca('.scelta', SCELTA); for (let i = 0; i < 60 && !await a.js(`!!document.querySelector('.battaglia')`); i++) { await a.tasto(' '); await pausa(250); }
  await a.attendi(`(b=>b&&!b.occupata&&!b.ciclo)(document.querySelector('.battaglia')?.battaglia)`, 'lo scontro nuovo', 40000); await pausa(800); await foto('3-scontro-nuovo');
  const mia = (await a.motore({ op: 'elenco' })).partite.find((p) => p.id !== 's1').id; let p = await a.motore({ op: 'stato', partita: mia }); assert.equal(p.stato.battaglia.id, 'agguato');
  assert.deepEqual(a.errori, []); passo('frase e scontro nuovi, giocati senza ricompilare');

  // 4. il salvataggio della 0.1.0 si apre
  p = await a.motore({ op: 'carica', partita: 's1', posto: 'auto', dispositivo: 'pc' }); assert.equal(p.ok, true, p.errore); assert.match(p.avviso, /La storia è stata aggiornata/); assert(p.stato.battaglia, 'lo scontro continua'); assert.equal(readdirSync(path.join(dati, 'salvataggi/partite/s1/prima')).length, 1); await a.chiudi(); passo('salvataggio della 0.1.0');

  // 5. il nodo dello scontro viene tolto: il salvataggio riparte dall'ultimo che c'è
  esce(3); await apriLo(); assert.equal((await finito()).pronta, 3); await a.chiudi(); await apriLo(); assert.equal((await finito()).numero, 3); assert.equal(await versione(), base, 'stessi testi di partenza, stessa versione');
  const salvata = (await a.motore({ op: 'elenco' })).partite.find((x) => x.id === mia); assert(salvata, 'la partita c’è');
  p = await a.motore({ op: 'carica', partita: mia, posto: 'auto', dispositivo: salvata.dispositivo }); if (p.codice === 409) p = await a.motore({ op: 'carica', partita: mia, posto: 'auto' }); assert.equal(p.ok, true, p.errore); assert.match(p.avviso, /non esiste più/); assert(!p.stato.battaglia); passo('salvataggio su un nodo tolto');

  // 6. pacchetto rotto: lo si rifiuta e resta quello di prima
  const zip = esce(4, { tocca: aggiunta }), f = path.join(uscita, 'storia', zip), h = openSync(f, 'r+'), byte = Buffer.alloc(1); readSync(h, byte, 0, 1, 500); writeSync(h, Buffer.from([byte[0] ^ 1]), 0, 1, 500); closeSync(h);
  s = await cerca(); assert.equal(s.pronta, null); assert.match(s.detto, /rovinata.*Resta la storia/); await a.attendi(`document.querySelector('.scarichi').textContent.includes('rovinata')`, 'detto nel launcher'); await pausa(300); await foto('4-pacchetto-rotto'); assert.deepEqual(cartelle(), ['v2', 'v3']); passo('pacchetto rotto');

  // 7. firma di un altro
  esce(5, { tocca: aggiunta, con: altra }); s = await cerca(); assert.equal(s.pronta, null); assert.match(s.detto, /firma della storia non è la nostra/); assert.deepEqual(cartelle(), ['v2', 'v3']); passo('firma sbagliata');

  // 8. storia per un programma che non c'è ancora
  const prima = G.richieste.filter((r) => /storia-\w+\.zip/.test(r.url)).length; esce(6, { motore: '9.0.0' }); s = await cerca(); assert.equal(s.pronta, null); assert.match(s.detto, /vuole il gioco 9\.0\.0: aggiorna il gioco/); assert.equal(G.richieste.filter((r) => /storia-\w+\.zip/.test(r.url)).length, prima, 'non la scarica nemmeno'); await pausa(300); await foto('5-gioco-troppo-vecchio'); await a.chiudi(); passo('motore troppo vecchio');

  // 9. senza rete si resta con quella che si ha
  await G.spegni(); await apriLo(); s = await finito(); assert.equal(s.numero, 3); assert.match(s.detto, /Non c’è rete/); assert.equal(await a.js(`document.querySelector('.gioca').disabled`), false); await a.chiudi(); passo('senza rete');

  // 10. la storia sul disco si rovina: si torna a quella di prima; senza più niente, a quella del programma
  const guasta = (n) => { const d = path.join(dati, 'storia', n), z = readdirSync(d).find((x) => x.endsWith('.zip')), k = openSync(path.join(d, z), 'r+'); writeSync(k, Buffer.from('rotto'), 0, 5, 500); closeSync(k); };
  guasta('v3'); await apriLo(); assert.equal((await finito()).numero, 2); assert.equal(await versione(), due); await a.chiudi(); assert.deepEqual(cartelle(), ['v2']);
  guasta('v2'); await apriLo(); assert.equal((await finito()).numero, 1); assert.equal(await versione(), base); await gioca(); await a.chiudi(); assert.deepEqual(cartelle(), []); passo('storia rovinata sul disco');
  console.log('Tutto bene. Dati:', dati, 'Schermate:', FOTO);
} catch (e) { console.log(e, a?.errori, G.richieste.slice(-4).map((r) => r.url.slice(-60))); await foto('errore').catch(() => {}); await a?.uccidi(); console.log('Dati:', dati, 'Schermate:', FOTO); process.exit(1); }
process.exit(0);
