// Il gioco per Android su un emulatore, con un GitHub finto su questo computer. Vuole un APK di prova (`tauri android build --debug`), e cancella dall’emulatore il gioco con le sue partite: su un telefono vero si rifiuta di partire.
// Uso: node prove/android.mjs <parte> <emulator-5554> <apk> [cartella delle schermate] [apk 0.2.0, con accanto .sig]
// Le parti, in quest’ordine: scarica (da zero: interrotto, ripreso, giocando), gioca (senza rete: indietro, partita nuova, uno scontro), sospeso (ucciso a metà scontro, ripreso, di traverso), aggiorna (dal launcher fino all’installatore di Android).
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { comanda, pausa } from './finestra.mjs';
import { cartella, ELENCO, github, leggi, MB } from './finto.mjs';
import { giocatore } from './gioca.mjs';

const [, , PARTE, SERIALE, APK, DOVE, NUOVO] = process.argv, ID = 'it.merenvale.gioco', ADB = process.env.ADB || path.join(process.env.ANDROID_HOME || '', 'platform-tools/adb');
if (!/^emulator-\d+$/.test(SERIALE || '') || !APK) { console.log('Serve un emulatore, per esempio emulator-5554, e l’APK.'); process.exit(1); }
const FOTO = DOVE || cartella('android'), G = await github(), PORTA = new URL(G.indirizzo).port, CONF = process.env.MERENVALE_DEPOSITO || leggi(new URL('../tauri.conf.json', import.meta.url)).plugins.merenvale.repository; mkdirSync(FOTO, { recursive: true });
const adb = (...x) => execFileSync(ADB, ['-s', SERIALE, ...x], { maxBuffer: 64 * MB, stdio: ['ignore', 'pipe', 'pipe'] }), sh = (c) => adb('shell', c).toString().trim(), prova = (c) => { try { return sh(c); } catch { return ''; } }, pid = () => prova(`pidof ${ID}`), dentro = (c) => prova(`run-as ${ID} sh -c '${c}'`);
const foto = (n) => writeFileSync(path.join(FOTO, n + '.png'), adb('exec-out', 'screencap', '-p')), indietro = async () => { sh('input keyevent 4'); await pausa(450); }, davanti = () => sh('dumpsys activity activities').split('\n').find((r) => /(top|m)ResumedActivity/i.test(r)) || '';
const rete = (si) => { for (const x of ['wifi', 'data']) sh(`svc ${x} ${si ? 'enable' : 'disable'}`); };
/** Il launcher sta di traverso, il gioco segue il telefono: qui il telefono è in piedi. */
const diTraverso = (si) => a.attendi(si ? 'innerWidth>innerHeight' : 'innerWidth<innerHeight', si ? 'il launcher di traverso' : 'il gioco in piedi');
let a = null; const { pronta, turno, avanti } = giocatore(() => a);
/** Apre il gioco, o lo riporta davanti, e si attacca alla sua pagina. */
async function apri(dove = '.launcher') {
  adb('reverse', `tcp:${PORTA}`, `tcp:${PORTA}`); sh(`am start -W -n ${ID}/.MainActivity --es MERENVALE_APP_GITHUB ${G.indirizzo}`); let url;
  for (let i = 0; i < 100 && !url; i++) { await pausa(200); const p = pid(); if (!p) continue; const q = adb('forward', 'tcp:0', `localabstract:webview_devtools_remote_${p}`).toString().trim(); url = await fetch(`http://127.0.0.1:${q}/json`).then((r) => r.json()).then((l) => l.find((x) => x.url.includes('merenvale'))?.webSocketDebuggerUrl).catch(() => null); if (!url) adb('forward', '--remove', 'tcp:' + q); }
  assert(url, 'la pagina non si apre'); a = await comanda(url, false); if (dove) await a.attendi(`document.querySelector('${dove}')`, dove);
}
const ferma = async () => { sh(`am force-stop ${ID}`); await pausa(300); }, avviso = (x, ms) => a.attendi(`[...document.querySelectorAll('.avviso')].some(e=>e.textContent.includes(${JSON.stringify(x)}))`, 'avviso ' + x, ms), pulita = (q) => assert.deepEqual(a.errori, [], q + ': errori in pagina');
const partite = async () => (await a.motore({ op: 'elenco' })).partite, stato = async () => (await a.motore({ op: 'stato', partita: (await partite())[0].id })).stato, richiesti = () => G.richieste.filter((r) => /\.zip$/.test(r.url)), vista = () => a.js(`document.body.dataset.vista`), aperta = () => a.js(`document.querySelector('#finestra').open&&document.querySelector('#titolo-finestra').textContent`);
/** Il gioco e il processo della pagina, che Android tiene a parte: il più grande fra quelli delle WebView. */
const memoria = () => { const l = sh('dumpsys meminfo').split('Total PSS by process')[1].split('Total PSS by OOM')[0], n = (r) => Math.max(0, ...[...l.matchAll(r)].map((m) => +m[1].replaceAll(',', ''))) / 1000; return n(new RegExp(`([\\d,]+)K: ${ID}`, 'g')) + n(/([\d,]+)K: \S*webview:sandboxed/g); };

const PARTI = {
  async scarica() {
    try { adb('uninstall', ID); } catch { /* non c’era */ } rete(true); adb('install', '-r', APK); await G.accendi(); G.passo = 12 * MB; await apri(); await pausa(1500); pulita('primo avvio'); foto('1-primo-avvio');
    assert.equal(await a.js(`document.querySelector('.gioca').disabled`), true); await diTraverso(true); await a.clicca('.scarica'); await a.attendi(`parseInt(document.querySelector('.quanti').textContent)>45`, 'a metà', 30000); foto('2-a-meta'); await ferma(); const [n, byte] = dentro('cat files/../contenuti/immagini/*.part | wc -c').split(/\s+/).concat('').map(Number).slice(0, 1).concat(richiesti().length); assert(n > 2 * MB, 'il pezzo già preso resta');
    await apri(); await a.attendi(`!document.querySelector('.gioca').disabled`, 'le immagini ci sono', 30000); assert.equal(richiesti()[byte].da, n, 'riparte da dov’era'); G.passo = 3 * MB; console.log(`ok  interrotto a ${Math.round(n / MB)} MB del secondo archivio e ripreso`);
    await a.clicca('.gioca'); await a.attendi(`document.querySelector('.voce')`, 'menu'); await pausa(900); foto('3-menu-mentre-scarica'); await diTraverso(false);
    // dietro alle altre app Android lo congela e il collegamento cade: al ritorno riprende da sé
    sh('input keyevent 3'); await pausa(1000); sh(`am freeze --sticky ${ID}`); await G.spegni(); await G.accendi(); const gia = G.mandati, volte = richiesti().length; await pausa(6000); assert.equal(G.mandati, gia, 'congelato non scarica'); sh(`am unfreeze --sticky ${ID}`); await apri('.voce'); for (let i = 0; i < 40 && richiesti().length === volte; i++) await pausa(250); assert(richiesti().length > volte && richiesti().at(-1).da > MB, 'riprende da dov’era'); console.log('ok  congelato dietro alle altre app e ripreso da sé');
    G.passo = 70 * MB; await a.clicca('.voce', 'Launcher'); await diTraverso(true); await a.clicca('.apri-dettagli'); await a.attendi(`[...document.querySelectorAll('.scarichi li span')].every(e=>e.textContent.includes('✓'))`, 'tutto scaricato', 60000); foto('4-tutto'); await indietro(); assert.equal(await a.js(`!!document.querySelector('.dettagli')`), false, 'indietro chiude i dettagli'); foto('4-pronto'); pulita('scaricato'); const tutto = leggi(ELENCO).gruppi.flatMap((g) => g.archivi).reduce((t, x) => t + x.byte, 0); assert(G.mandati < tutto + 5 * MB, 'niente riscaricato'); console.log(`ok  ${Math.round(tutto / MB)} MB scaricati, memoria ${Math.round(memoria())} MB`);
  },
  async gioca() {
    await ferma(); rete(false); await apri(); assert.equal(prova('ping -c 1 -W 2 1.1.1.1 && echo si').includes('si'), false, 'la rete è staccata'); await a.js(`(localStorage['merenvale:preferenze']='{"guida":"vista","velocita":"veloce"}',0)`); await a.clicca('.gioca', 'Gioca'); await a.attendi(`document.querySelector('.voce')`, 'menu'); await pausa(600); foto('5-menu');
    // indietro: dalle pagine prima della partita si torna al menu; dal menu il gioco va dietro, acceso
    await a.clicca('.voce', 'Opzioni'); await a.clicca('#finestra button', 'Testo'); await indietro(); assert.equal(await aperta(), 'Opzioni'); await indietro(); assert.equal(await aperta(), false); await a.clicca('.voce', 'Nuova partita'); await indietro(); await a.attendi(`document.body.dataset.vista==='inizio'&&document.querySelector('.voce')`, 'menu'); const p = pid(); await indietro(); await pausa(500); assert(!davanti().includes(ID), 'dietro alle altre app'); assert.equal(pid(), p); await apri('.voce'); console.log('ok  indietro prima della partita');

    await a.clicca('.voce', 'Nuova partita'); await pausa(300); foto('6-nuova'); await a.clicca('.eroe', 'Sera'); await a.clicca('.nuova button', 'Comincia'); await a.attendi(`document.querySelector('.scena')`, 'prima scena'); await pausa(2500); foto('7-scena');
    await indietro(); assert.equal(await aperta(), 'Pausa'); foto('8-pausa'); await a.clicca('#finestra button', 'Opzioni'); await indietro(); assert.equal(await aperta(), 'Pausa'); await indietro(); assert.equal(await aperta(), false); assert.equal(await vista(), 'scena');
    await avanti(() => a.js(`!!document.querySelector('.battaglia')`)); await pronta(); await pausa(800); foto('9-fontana'); for (let i = 0; i < 4; i++) assert.equal(await turno(), null, 'lo scontro non deve ancora finire'); pulita('scontro'); console.log('ok  partita nuova e uno scontro, senza rete');
  },
  async sospeso() {
    rete(false); await ferma(); await apri(); await a.clicca('.gioca', 'Gioca'); await a.clicca('.voce', 'Continua'); await a.attendi(`document.querySelector('.battaglia')`, 'lo scontro'); await pronta(); await pausa(1500);
    // col telefono a dormire niente suona; ucciso dal sistema, si riparte dalla stessa mossa
    const suona = () => a.js(`Promise.all([import('/avventura/suoni.js'),import('/avventura/voce.js')]).then(([s,v])=>[s.stato().acceso,v.inPausa()])`); console.log('    audio davanti:', await suona()); sh('input keyevent 3'); await pausa(1500); const zitto = await suona(); console.log('    audio dietro:', zitto); assert.notEqual(zitto[0], 'running'); const s = await stato(); assert.deepEqual([s.battaglia.fase, s.battaglia.esito || null], ['battaglia', null], 'a metà scontro'); await apri('.battaglia'); await pausa(600); console.log('    audio di nuovo davanti:', await suona()); pulita('sospeso');
    sh('input keyevent 3'); await pausa(1200); sh(`am kill ${ID}`); await pausa(800); assert.equal(pid(), '', 'Android lo ha chiuso'); await apri(); await a.clicca('.gioca', 'Gioca'); await a.clicca('.voce', 'Continua'); await a.attendi(`document.querySelector('.battaglia')`, 'lo scontro'); await pronta(); const r = await stato(); assert.deepEqual([r.passi, r.nodo, r.battaglia.round, r.battaglia.t, r.battaglia.unita.map((u) => [u.id, u.x, u.y, u.pf])], [s.passi, s.nodo, s.battaglia.round, s.battaglia.t, s.battaglia.unita.map((u) => [u.id, u.x, u.y, u.pf])]); await pausa(600); foto('10-ripresa'); console.log(`ok  scontro sospeso, ucciso e ripreso alla mossa ${r.passi}`);

    // indietro nello scontro apre la pausa, e non perde niente; di traverso
    await indietro(); assert.equal(await aperta(), 'Pausa'); await indietro(); assert.equal((await stato()).passi, r.passi);
    sh('settings put system accelerometer_rotation 0; settings put system user_rotation 1'); await pausa(2000); foto('11-di-traverso'); sh('settings put system user_rotation 0'); await pausa(1200);
    let esito = null; for (let i = 0; i < 200 && !esito; i++) esito = await turno(); assert(esito, 'lo scontro finisce'); await pausa(500); foto('12-esito'); pulita('partita'); const fuori = a.rete.filter((u) => !/^(http:\/\/(merenvale|ipc)\.localhost\/|data:|blob:)/.test(u)); assert.deepEqual(fuori, []); console.log(`ok  scontro finito (${esito}) senza rete, memoria ${Math.round(memoria())} MB`); rete(true);
  },
  async aggiorna() {
    const D = cartella('uscite'); mkdirSync(path.join(D, 'v0.2.0')); copyFileSync(NUOVO, path.join(D, 'v0.2.0/gioco.apk')); G.cartelle.unshift(D); G.versioni = [{ tag_name: 'v0.2.0', published_at: '2027-01-10T10:00:00Z', body: 'Prova.' }]; const arch = { 'arm64-v8a': 'aarch64', x86_64: 'x86_64' }[sh('getprop ro.product.cpu.abi')];
    const pubblica = (signature) => writeFileSync(path.join(D, 'v0.2.0/latest.json'), JSON.stringify({ version: '0.2.0', platforms: { [`android-${arch}`]: { signature, url: `${G.indirizzo}/${CONF}/releases/download/v0.2.0/gioco.apk` } } })), firma = readFileSync(NUOVO + '.sig', 'utf8').trim(), dice = (t) => a.attendi(`document.querySelector('.launcher').textContent.includes(${JSON.stringify(t)})`, t, 30000), versione = () => /versionName=(\S+)/.exec(sh(`dumpsys package ${ID}`))[1];
    await ferma(); rete(true); await G.accendi(); G.passo = 60 * MB; await apri(); const prima = await partite(); assert(prima.length, 'c’è una partita da ritrovare'); pubblica(firma.slice(0, 120) + 'AAAA' + firma.slice(124)); await a.clicca('.aggiorna', 'Aggiorna alla 0.2.0'); await dice('non ha la firma giusta'); console.log('ok  firma sbagliata, buttato');
    pubblica(firma); await a.clicca('.aggiorna', 'Aggiorna alla 0.2.0'); await dice('La versione 0.2.0 è pronta'); foto('13-aggiornamento-pronto'); assert.equal(versione(), '0.1.0'); await a.clicca('.aggiorna', 'Installa'); await pausa(2500); foto('14-installatore'); console.log('    davanti:', davanti()); pulita('aggiornamento'); console.log('ok  installatore di Android aperto');
  },
};
try { if (!PARTI[PARTE]) throw new Error('Parti: ' + Object.keys(PARTI).join(', ')); await PARTI[PARTE](); console.log('Tutto bene. Schermate:', FOTO); process.exit(0); } catch (e) { console.log(e, a?.errori); try { foto('errore'); rete(true); } catch { /* emulatore spento */ } console.log('Schermate:', FOTO); process.exit(1); }
