// Tutto per davvero, con programmi di prova e un GitHub finto: la 0.1 installata con una partita, il passaggio al launcher dal suo aggiornamento, le voci che arrivano
// mentre si gioca, una versione che non si apre, il launcher che aggiorna sé stesso, il gioco aperto da solo, la disinstallazione.
// Nome e identificativo sono di prova («Merenvale di prova», it.merenvale.prova): il gioco vero non si tocca. Uso: node prove/passaggio.mjs <cartella di compila.mjs> <cartella degli archivi> [schermate]
import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { comanda, pausa } from '../../app/prove/finestra.mjs';
import { ELENCO, github, leggi, MB } from '../../app/prove/finto.mjs';

const [, , D, ARCHIVI, F] = process.argv, FOTO = F || path.join(D, 'schermate'), NOME = 'Merenvale di prova', ID = 'it.merenvale.prova', DOVE = path.join(path.resolve(D), 'installato'), EXE = path.join(DOVE, NOME + '.exe'); mkdirSync(FOTO, { recursive: true });
const LOCALI = path.join(process.env.LOCALAPPDATA, ID), DATI = path.join(process.env.APPDATA, ID), CHIAVE = `HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\${NOME}`, DEPOSITO = leggi(new URL('../../app/tauri.conf.json', import.meta.url)).plugins.merenvale.repository;
const ps = (c) => execFileSync('powershell', ['-NoProfile', '-Command', c], { encoding: 'utf8' }).trim(), versione = () => ps(`(Get-Item '${EXE}').VersionInfo.ProductVersion`);
/** I programmi di prova aperti adesso, riconosciuti dalla cartella e mai dal nome. */
const miei = () => ps(`Get-Process | ? { $_.Path -and ($_.Path -like '${DOVE}\\*' -or $_.Path -like '${LOCALI}\\*') } | % { "$($_.Id) $($_.Path)" }`).split(/\r?\n/).filter(Boolean).map((r) => ({ pid: +r.split(' ')[0], via: r.slice(r.indexOf(' ') + 1) }));
const uccidi = async () => { for (const p of miei()) try { process.kill(p.pid); } catch { /* già chiuso */ } for (let i = 0; i < 50 && miei().length; i++) await pausa(100); await pausa(500); };
const foto = (d) => Object.fromEntries((existsSync(d) ? readdirSync(d, { recursive: true, withFileTypes: true }) : []).filter((f) => f.isFile() && !/\.(lock|blocco)$/.test(f.name)).map((f) => path.join(f.parentPath, f.name)).sort().map((f) => [path.relative(d, f), createHash('sha256').update(readFileSync(f)).digest('hex')]));
const aspetta = async (fai, che, ms = 30000) => { for (const t = Date.now(); ;) { const v = await fai(); if (v) return v; if (Date.now() - t > ms) throw new Error('Non succede: ' + che); await pausa(100); } };
if (existsSync(LOCALI) || existsSync(DATI) || ps(`Test-Path '${CHIAVE}'`) === 'True') { console.log('Ci sono i resti di una prova di prima: guarda', LOCALI, DATI, DOVE); process.exit(1); }

const G = await github(); G.cartelle = [path.join(D, 'uscite'), ARCHIVI];
const ambiente = { ...process.env, MERENVALE_APP_GITHUB: G.indirizzo, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: '--remote-debugging-port=0 --mute-audio' }, FINESTRE = { gioco: path.join(LOCALI, 'EBWebView'), launcher: path.join(LOCALI, 'launcher/finestra/EBWebView') };
const esce = (v, body) => { G.versioni = [{ tag_name: 'v' + v, published_at: '2027-01-10T10:00:00Z', body }, ...(Array.isArray(G.versioni) ? G.versioni : [])]; const s = path.join(D, `setup-${v}.exe`); if (existsSync(s)) writeFileSync(path.join(D, 'uscite', 'v' + v, 'latest.json'), JSON.stringify({ version: v, platforms: { 'windows-x86_64': { signature: readFileSync(s + '.sig', 'utf8').trim(), url: `${G.indirizzo}/${DEPOSITO}/releases/download/v${v}/setup-${v}.exe` } } })); };
const avvia = (exe = EXE, ...arg) => { const p = spawn(exe, arg, { stdio: 'ignore', env: ambiente }); return { p, uscita: new Promise((ok) => p.once('exit', ok)) }; };
/** Si attacca alla finestra di uno dei due programmi. `scorda` prima di aprirlo, per non leggere la porta di prima. */
const scorda = (chi) => rmSync(path.join(FINESTRE[chi], 'DevToolsActivePort'), { force: true }), attacca = async (chi) => { const url = await aspetta(async () => { try { const porta = readFileSync(path.join(FINESTRE[chi], 'DevToolsActivePort'), 'utf8').split('\n')[0]; return (await (await fetch(`http://127.0.0.1:${porta}/json`)).json()).find((x) => x.type === 'page' && /merenvale|tauri/.test(x.url))?.webSocketDebuggerUrl; } catch { return null; } }, 'la finestra: ' + chi); return comanda(url); };
const apri = async (chi, exe, ...arg) => { scorda(chi); const x = avvia(exe, ...arg); return { ...x, ...await attacca(chi) }; };
const dice = (a, t, ms) => a.attendi(`document.querySelector('.stato').textContent.includes(${JSON.stringify(t)})`, t, ms), pronto = (a, t, ms) => a.attendi(`document.querySelector('#via').textContent===${JSON.stringify(t)}&&!document.querySelector('#via').disabled`, t, ms), scatta = (a, n) => a.foto(path.join(FOTO, n + '.png'));
const chiudi = async (pid) => ps(`(Get-Process -Id ${pid}).CloseMainWindow()`);
let codice = 0, a;
try {
  /* ---------- la 0.1 installata, con immagini, suoni e una partita ---------- */
  execFileSync(path.join(D, 'vecchio-0.1.3.exe'), ['/S', '/NS', `/D=${DOVE}`], { windowsVerbatimArguments: true }); assert(existsSync(EXE) && existsSync(path.join(DOVE, 'avventura')));
  for (const g of leggi(ELENCO).gruppi.filter((x) => x.nome !== 'voci')) { const d = path.join(LOCALI, 'contenuti', g.nome); mkdirSync(d, { recursive: true }); for (const x of g.archivi) copyFileSync(path.join(ARCHIVI, x.nome), path.join(d, x.nome)); writeFileSync(path.join(d, 'elenco.json'), JSON.stringify(g)); }
  esce('0.1.90', 'Il launcher è un programma a parte.'); await G.accendi(); a = await apri('gioco');
  const partita = 'provapassaggio', bene = (r) => { assert(r.ok, JSON.stringify(r)); return r; }; await a.attendi(`document.querySelector('.launcher')`, 'il launcher di prima');
  const n = bene(await a.motore({ op: 'nuova', partita, protagonista: 'sera', modo: 'normale', seme: 7 })), m = bene(await a.motore({ op: 'mossa', partita, versione: n.versione, mossa: { t: 'scegli', i: n.vista.opzioni.find((o) => !o.chiusa).i } })); bene(await a.motore({ op: 'salva', partita, versione: m.versione, posto: 'auto' }));
  const partite = foto(path.join(DATI, 'salvataggi')), contenuti = foto(path.join(LOCALI, 'contenuti')); assert(Object.keys(partite).length);
  const premi = (t) => a.attendi(`(()=>{const b=[...document.querySelectorAll('button')].find(b=>b.textContent.includes(${JSON.stringify(t)})&&b.checkVisibility()&&!b.disabled);b?.click();return !!b})()`, t); await premi('Scarica la 0.1.90'); await premi('Installa e riapri'); await Promise.race([a.uscita, pausa(20000).then(() => { throw new Error('La 0.1 non si chiude.'); })]);
  await aspetta(() => existsSync(path.join(LOCALI, 'gioco/attuale.json')), 'il launcher nuovo si riapre e prepara il gioco', 60000); await uccidi();
  assert.equal(versione(), '0.1.90'); assert(!existsSync(path.join(DOVE, 'avventura')), 'la pagina vecchia non resta'); assert.deepEqual(foto(path.join(DATI, 'salvataggi')), partite); for (const [f, x] of Object.entries(contenuti)) assert.equal(foto(path.join(LOCALI, 'contenuti'))[f], x, f); console.log('ok  dalla 0.1 al launcher: partite e file al loro posto');

  /* ---------- si gioca mentre arrivano le voci ---------- */
  G.passo = 12 * MB; a = await apri('launcher'); await pronto(a, 'Gioca'); await a.attendi(`document.querySelector('#riga').textContent.startsWith('Ultima partita: Sera')`, 'l’ultima partita'); await a.attendi(`+document.querySelector('#barra').getAttribute('aria-valuenow')>=24`, 'le voci arrivano'); await pausa(700); await scatta(a, 'vero-voci');
  const secondo = avvia(); assert.equal(await Promise.race([secondo.uscita, pausa(8000).then(() => 'aperto')]), 0, 'un launcher per volta');
  const errori = a.errori, prima = G.richieste.length; scorda('gioco'); await a.js(`(document.querySelector('#via').click(),0)`); await Promise.race([a.uscita, pausa(30000).then(() => { throw new Error('Il launcher non si chiude.'); })]); assert.deepEqual(errori, []);
  a = await attacca('gioco'); await a.attendi(`[...document.querySelectorAll('.voce')].some(b=>b.textContent.includes('Continua'))`, 'il menu del gioco, con la partita'); assert.equal(await a.js(`[...document.querySelectorAll('.voce')].some(b=>b.textContent==='Launcher')`), false, 'un launcher solo'); assert.equal(await a.js(`!!document.querySelector('.launcher')`), false); await aspetta(() => G.richieste.slice(prima).some((r) => r.url.includes('/voci-') && r.da > MB), 'il gioco riprende le voci da dov’erano'); await scatta(a, 'vero-gioco'); assert.deepEqual(a.errori, []);
  // riaperto il launcher mentre si gioca: sta fermo e riporta al gioco
  const q = miei().find((x) => x.via.endsWith('Merenvale.exe')); let l = await apri('launcher'); await pronto(l, 'Torna al gioco'); await pausa(300); await scatta(l, 'vero-aperto'); await chiudi(l.p.pid); await l.uscita; await chiudi(q.pid); await aspetta(() => !miei().length, 'tutto chiuso'); assert.deepEqual(foto(path.join(DATI, 'salvataggi')), partite); console.log('ok  si gioca mentre arrivano le voci');

  /* ---------- una versione che non si apre ---------- */
  G.passo = 400 * MB; G.cartelle = [path.join(D, 'uscite')]; esce('0.1.91', 'Questa non si apre.'); a = await apri('launcher'); await pronto(a, 'Aggiorna'); await pausa(300); await scatta(a, 'vero-nuova'); await a.js(`(document.querySelector('#via').click(),0)`); await aspetta(() => leggi(path.join(LOCALI, 'gioco/attuale.json')).versione === '0.1.91', 'aggiornato'); await a.attendi(`document.querySelector('#v-opzioni').textContent.includes('Gioco 0.1.91')`, 'la 0.1.91 in Opzioni'); await pronto(a, 'Gioca');
  await a.js(`(document.querySelector('#via').click(),0)`); await dice(a, 'La versione 0.1.91 non si è aperta: ho rimesso la 0.1.90'); await pausa(300); await scatta(a, 'vero-indietro'); assert.equal(leggi(path.join(LOCALI, 'gioco/attuale.json')).versione, '0.1.90'); console.log('ok  ritorno alla versione di prima');

  /* ---------- il launcher aggiorna sé stesso ---------- */
  esce('0.1.92', 'Anche il launcher è nuovo.'); await a.js(`(document.querySelector('#s-novita').click(),0)`); await a.clicca('#v-novita button', 'Controlla ora'); await a.attendi(`document.querySelector('#v-novita h2').textContent.includes('0.1.92')`, 'la 0.1.92'); await pronto(a, 'Aggiorna'); await a.js(`(document.querySelector('#via').click(),0)`); await Promise.race([a.uscita, pausa(30000).then(() => { throw new Error('Il launcher non si chiude per aggiornarsi.'); })]);
  await aspetta(() => leggi(path.join(LOCALI, 'gioco/attuale.json')).versione === '0.1.92', 'il gioco arrivato col launcher nuovo', 60000); await uccidi(); assert.equal(versione(), '0.1.92'); assert.deepEqual(foto(path.join(DATI, 'salvataggi')), partite); console.log('ok  launcher aggiornato, e il gioco con lui');

  /* ---------- il gioco aperto senza launcher ---------- */
  a = await apri('gioco', path.join(LOCALI, 'gioco/0.1.92/Merenvale.exe')); await a.attendi(`[...document.querySelectorAll('.voce')].some(b=>b.textContent.includes('Continua'))||document.querySelector('.launcher')`, 'il gioco da solo'); const s = await a.js(`window.__TAURI__.core.invoke('launcher',{azione:'stato'})`); assert.equal(s.gioco.installabile, false, 'non aggiorna sé stesso'); await chiudi(a.p.pid); await a.uscita; console.log('ok  il gioco si apre anche da solo');

  /* ---------- via tutto ---------- */
  execFileSync(path.join(DOVE, 'uninstall.exe'), ['/S']); await aspetta(() => !existsSync(EXE) && ps(`Test-Path '${CHIAVE}'`) === 'False' && !existsSync(path.join(LOCALI, 'gioco')), 'disinstallato'); assert(existsSync(path.join(LOCALI, 'contenuti/immagini/elenco.json'))); assert.deepEqual(foto(path.join(DATI, 'salvataggi')), partite, 'le partite restano'); console.log('ok  disinstallato, partite e file restano'); console.log('Tutto bene. Schermate:', FOTO);
} catch (e) { console.log(e, a?.errori, G.richieste.slice(-5).map((r) => [r.url.slice(-70), r.da])); await a?.foto(path.join(FOTO, 'errore.png')).catch(() => {}); codice = 1; }
await uccidi(); if (existsSync(path.join(DOVE, 'uninstall.exe'))) { execFileSync(path.join(DOVE, 'uninstall.exe'), ['/S']); await pausa(4000); }
for (const d of [LOCALI, DATI, DATI + '.launcher', DOVE]) for (let i = 0; i < 20 && existsSync(d); i++) try { rmSync(d, { recursive: true, force: true }); } catch { await pausa(500); }
process.exit(codice);
