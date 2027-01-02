// L’app vera, comandata da fuori col protocollo DevTools di WebView2: dati in una cartella sua, Studio assente.
// Uso: const a = await apri({ exe, dati, porta }); await a.js('…'); await a.chiudi();
import { execSync, spawn } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const EXE = process.env.MERENVALE_APP || path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../target/release/La campana di Merenvale.exe');
export const pausa = (ms) => new Promise((ok) => setTimeout(ok, ms));
const TASTI = { ' ': ['Space', 32], Enter: ['Enter', 13], Escape: ['Escape', 27], F11: ['F11', 122] };
const ZITTA = `Object.defineProperty(window,'speechSynthesis',{configurable:true,writable:true,value:{speaking:false,pending:false,paused:false,getVoices:()=>[],speak(u){setTimeout(()=>{u.onstart?.({});setTimeout(()=>u.onend?.({}),50)})},cancel(){},pause(){},resume(){},addEventListener(){},removeEventListener(){}}})`;

/** Comanda una pagina già aperta, su questo computer o su un telefono (android.mjs). `muta`: senza la voce del sistema. */
export async function comanda(indirizzo, muta = true) {
  const ws = new WebSocket(indirizzo), attese = new Map(), errori = [], rete = [], volo = new Map(); let n = 0, mossa = 0; await new Promise((ok) => { ws.onopen = ok; });
  const manda = (method, params = {}) => new Promise((ok, no) => { const id = ++n; attese.set(id, { ok, no }); ws.send(JSON.stringify({ id, method, params })); });
  ws.onmessage = ({ data }) => {
    const m = JSON.parse(data); if (m.id) { const a = attese.get(m.id); attese.delete(m.id); return m.error ? a.no(new Error(m.error.message)) : a.ok(m.result); }
    if (m.method === 'Runtime.exceptionThrown') errori.push('eccezione: ' + (m.params.exceptionDetails.exception?.description || m.params.exceptionDetails.text));
    if (m.method === 'Runtime.consoleAPICalled' && ['error', 'warning', 'assert'].includes(m.params.type)) errori.push('console: ' + m.params.args.map((a) => a.value ?? a.description).join(' '));
    if (m.method === 'Log.entryAdded' && m.params.entry.level === 'error') errori.push(`registro: ${m.params.entry.text} ${m.params.entry.url || ''}`);
    if (m.method === 'Network.requestWillBeSent') { rete.push(m.params.request.url); volo.set(m.params.requestId, m.params.request.url); mossa = Date.now(); }
    if (['Network.loadingFinished', 'Network.loadingFailed'].includes(m.method)) { volo.delete(m.params.requestId); mossa = Date.now(); }
  };
  for (const d of ['Runtime', 'Log', 'Page', 'Network']) await manda(d + '.enable'); if (muta) await manda('Page.addScriptToEvaluateOnNewDocument', { source: ZITTA });
  const js = async (e) => { const r = await manda('Runtime.evaluate', { expression: e, awaitPromise: true, returnByValue: true }); if (r.exceptionDetails) throw new Error((r.exceptionDetails.exception?.description || r.exceptionDetails.text) + '\n  in ' + e.slice(0, 160)); return r.result.value; };
  const attendi = async (e, che = e, ms = 20000) => { for (const t = Date.now(); ;) { const v = await js(`(v=>v instanceof Node?true:v)(${e})`).catch(() => null); if (v) return v; if (Date.now() - t > ms) throw new Error(`Non succede: ${che} | ${await js('document.querySelector("#gioco").innerText.slice(0,200)').catch(() => '')}`); await pausa(40); } };
  /** Aspetta che la pagina non stia più caricando niente, da almeno mezzo secondo. */
  const quieta = async (ms = 30000) => { for (const t = Date.now(); volo.size || Date.now() - mossa < 500; await pausa(40)) if (Date.now() - t > ms) throw new Error('La pagina non smette di caricare: ' + [...volo.values()].slice(0, 3)); };
  const topo = (type, x, y) => manda('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1 }), premi = async (x, y) => { await manda('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y }); await topo('mousePressed', x, y); await topo('mouseReleased', x, y); };
  const tasto = async (k) => { const [code, v] = TASTI[k] || [/\d/.test(k) ? 'Digit' + k : 'Key' + k.toUpperCase(), k.toUpperCase().charCodeAt(0)]; for (const type of ['keyDown', 'keyUp']) await manda('Input.dispatchKeyEvent', { type, key: k, code, windowsVirtualKeyCode: v, text: type === 'keyUp' ? undefined : k === 'Enter' ? '\r' : k.length === 1 ? k : undefined }); };
  const clicca = async (sel, testo = '') => { const q = await attendi(`(()=>{if(document.body.dataset.passaggio)return null;const e=[...document.querySelectorAll(${JSON.stringify(sel)})].find(e=>e.textContent.includes(${JSON.stringify(testo)})&&e.checkVisibility()&&!e.disabled);if(!e)return null;e.scrollIntoView({block:'nearest',inline:'nearest'});const r=e.getBoundingClientRect(),x=r.x+r.width/2,y=r.y+r.height/2,s=document.elementFromPoint(x,y);return e===s||e.contains(s)||s?.contains(e)?{x,y}:null})()`, `clic su ${sel} «${testo}»`); await premi(q.x, q.y); await pausa(60); };
  const foto = async (f) => { const r = await manda('Page.captureScreenshot', { format: 'png' }); writeFileSync(f, Buffer.from(r.data, 'base64')); };
  /** Una domanda al motore, dalla pagina e con lo stesso comando che usa lei. */
  const motore = (d) => js(`window.__TAURI__.core.invoke('gioco',{richiesta:${JSON.stringify(JSON.stringify({ id: 'prova', ...d }))}})`);
  return { errori, rete, js, attendi, quieta, tasto, premi, clicca, foto, motore, manda };
}

export async function apri({ exe = EXE, dati, porta = 9333, ambiente = {}, muta = true }) {
  // il programma è uno solo per volta: se chi usa il computer lo ha aperto, la prova comanderebbe il suo
  if (execSync('tasklist /fo csv /nh', { encoding: 'utf8' }).includes('"La campana di Merenvale.exe"')) throw new Error('Il gioco è già aperto su questo computer: chiudilo e riprova.');
  const p = spawn(exe, [], { stdio: 'ignore', env: { ...process.env, MERENVALE_APP_DATI: dati, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${porta}${muta ? ' --mute-audio' : ''}`, ...ambiente } });
  const uscita = new Promise((ok) => p.once('exit', ok)); let pagina;
  for (let i = 0; i < 150 && !pagina; i++) { if (p.exitCode !== null) throw new Error('L’app è uscita con codice ' + p.exitCode); pagina = await fetch(`http://127.0.0.1:${porta}/json`).then((r) => r.json()).then((l) => l.find((x) => x.type === 'page' && x.url.includes('merenvale'))).catch(() => null); if (!pagina) await pausa(100); }
  if (!pagina) { p.kill(); throw new Error('La finestra non si apre.'); }
  const c = await comanda(pagina.webSocketDebuggerUrl, muta);
  /** Il pulsante che chiude la finestra, senza aspettare che si chiuda davvero. */
  const croce = () => new Promise((ok) => spawn('powershell', ['-NoProfile', '-Command', `(Get-Process -Id ${p.pid}).CloseMainWindow()`], { stdio: 'ignore' }).once('exit', ok));
  /** Chiude la finestra come farebbe chi gioca; `uccidi` ferma il programma di colpo. */
  const chiudi = async () => { await croce(); await Promise.race([uscita, pausa(15000).then(() => { throw new Error('La finestra non si chiude.'); })]); };
  return { ...c, p, pid: p.pid, croce, chiudi, uscita, uccidi: async () => { p.kill(); await uscita; } };
}
