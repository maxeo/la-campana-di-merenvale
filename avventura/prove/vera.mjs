// L’unica prova nel browser vero (Edge o Chrome senza finestra, pilotato con DevTools). Guarda ciò che le prove veloci non vedono: caricamento, misure, testi che escono, visi coperti, punti della tela, immagini che mancano.
// Uso: node prove/vera.mjs, prima di pubblicare. Dura meno di un minuto. Serve cargo build --release -p merenvale. Schermate in progetto/lavori/schermate/vera-*.png. MERENVALE_BROWSER indica un altro programma.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import net from 'node:net';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';
import { creaServitore } from './servitore.mjs';

const QUI = path.dirname(fileURLToPath(import.meta.url)), FOTO = path.resolve(QUI, '../../progetto/lavori/schermate'), inizio = performance.now(), pausa = (ms) => new Promise((ok) => setTimeout(ok, ms));
const programma = [process.env.MERENVALE_BROWSER, 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe', 'C:/Program Files/Microsoft/Edge/Application/msedge.exe', 'C:/Program Files/Google/Chrome/Application/chrome.exe', '/usr/bin/google-chrome', '/usr/bin/chromium'].find((f) => f && existsSync(f)); if (!programma) throw new Error('Serve Edge o Chrome.');
mkdirSync(FOTO, { recursive: true });
const porta = await new Promise((ok) => { const s = net.createServer().listen(0, '127.0.0.1', () => { const p = s.address().port; s.close(() => ok(p)); }); });
const { partite, prova, chiudi } = await creaServitore({ porta }), profilo = mkdtempSync(path.join(tmpdir(), 'merenvale-vera-'));
const browser = spawn(programma, ['--headless=new', '--remote-debugging-port=0', `--user-data-dir=${profilo}`, '--no-first-run', '--no-default-browser-check', '--hide-scrollbars', '--mute-audio', '--disable-extensions', 'about:blank'], { stdio: 'ignore' }), uscito = new Promise((ok) => browser.once('exit', ok));

/* ---------- il browser ---------- */
let ws, n = 0; const attese = new Map(), errori = [];
const manda = (method, params = {}) => new Promise((ok, no) => { const id = ++n; attese.set(id, { ok, no, method }); ws.send(JSON.stringify({ id, method, params })); });
async function collega() {
  const f = path.join(profilo, 'DevToolsActivePort'); for (let i = 0; i < 300 && !existsSync(f); i++) await pausa(100); const p = readFileSync(f, 'utf8').split('\n')[0].trim(), pagina = (await (await fetch(`http://127.0.0.1:${p}/json`)).json()).find((x) => x.type === 'page');
  ws = new WebSocket(pagina.webSocketDebuggerUrl); await new Promise((ok, no) => { ws.onopen = ok; ws.onerror = no; });
  ws.onmessage = ({ data }) => {
    const m = JSON.parse(data); if (m.id) { const a = attese.get(m.id); attese.delete(m.id); return m.error ? a.no(new Error(a.method + ': ' + m.error.message)) : a.ok(m.result); }
    if (m.method === 'Runtime.exceptionThrown') errori.push('eccezione: ' + (m.params.exceptionDetails.exception?.description || m.params.exceptionDetails.text)); if (m.method === 'Runtime.consoleAPICalled' && ['error', 'warning', 'assert'].includes(m.params.type)) errori.push('console: ' + m.params.args.map((a) => a.value ?? a.description).join(' '));
    if (m.method === 'Log.entryAdded' && m.params.entry.level === 'error' && !/\/voci(-partita)?\//.test(m.params.entry.url || '')) errori.push(`registro: ${m.params.entry.text} ${m.params.entry.url || ''}`); // le registrazioni non stanno nel repository
  };
  for (const d of ['Runtime', 'Log', 'Page']) await manda(d + '.enable');
}
async function js(t) { const r = await manda('Runtime.evaluate', { expression: t, awaitPromise: true, returnByValue: true }); if (r.exceptionDetails) throw new Error((r.exceptionDetails.exception?.description || r.exceptionDetails.text) + '\n  in ' + t.slice(0, 160)); return r.result.value; }
/** L’attesa è lunga perché scatta solo se qualcosa non va: un PC carico non fa fallire la prova. */
async function attendi(t, che, ms = 30000) { const da = performance.now(); for (;;) { if (await js(`!!(${t})`).catch(() => false)) return; if (performance.now() - da > ms) { await foto('errore').catch(() => {}); throw new Error(`Non succede: ${che} | ${await js(`document.body.innerText.slice(0,300)`).catch(() => '')}`); } await pausa(40); } }
const schermo = async (w, h, dito = false) => { await manda('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: dito }); await manda('Emulation.setTouchEmulationEnabled', { enabled: dito }); await pausa(350); };
const foto = async (nome) => { const r = await manda('Page.captureScreenshot', { format: 'png' }); writeFileSync(path.join(FOTO, `vera-${nome}.png`), Buffer.from(r.data, 'base64')); };
const premi = async (x, y) => { for (const [type, buttons] of [['mouseMoved', 0], ['mousePressed', 1], ['mouseReleased', 0]]) await manda('Input.dispatchMouseEvent', { type, x, y, buttons, button: type === 'mouseMoved' ? 'none' : 'left', clickCount: type === 'mouseMoved' ? 0 : 1 }); await pausa(60); };
const TASTI = { ' ': ['Space', 32], Escape: ['Escape', 27] }, tasto = async (k) => { const [code, v] = TASTI[k] || ['Key' + k.toUpperCase(), k.toUpperCase().charCodeAt(0)], c = { key: k, code, windowsVirtualKeyCode: v }; await manda('Input.dispatchKeyEvent', { type: 'keyDown', text: k.length === 1 ? k : undefined, ...c }); await manda('Input.dispatchKeyEvent', { type: 'keyUp', ...c }); };
/** Clic vero in mezzo all’elemento; fallisce se qualcos’altro lo copre. */
const clicca = async (sel, testo = '') => { const t = `(()=>{if(document.body.dataset.passaggio)return null;const e=[...document.querySelectorAll(${JSON.stringify(sel)})].find(e=>e.textContent.includes(${JSON.stringify(testo)})&&e.checkVisibility()&&!e.disabled);if(!e)return null;e.scrollIntoView({block:'nearest',inline:'nearest'});const r=e.getBoundingClientRect(),x=r.x+r.width/2,y=r.y+r.height/2,s=document.elementFromPoint(x,y);return e.contains(s)||s?.contains(e)?{x,y}:null})()`; await attendi(t, `clic su ${sel} «${testo}»`); const p = await js(t); await premi(p.x, p.y); };

/* ---------- che cosa si guarda ---------- */
/** La voce di Windows esce dagli altoparlanti anche col browser muto. */
const ZITTA = `Object.defineProperty(window,'speechSynthesis',{configurable:true,writable:true,value:{speaking:false,pending:false,paused:false,getVoices:()=>[],speak(u){setTimeout(()=>{u.onstart?.({});setTimeout(()=>u.onend?.({}),50)})},cancel(){},pause(){},resume(){},addEventListener(){},removeEventListener(){}}})`;
/** Testi tagliati, o fuori dal loro posto. */
const DIFETTI = `(()=>{const l=[];for(const e of document.querySelectorAll('button,p,h1,h2,h3,strong,b,span,small,label,li,legend')){if(!e.checkVisibility()||!e.textContent.trim()||e.closest('.nascosto,.spiega-magia,.d20,.faccia,.busto'))continue;const r=e.getBoundingClientRect();if(!r.width)continue;const c=getComputedStyle(e);if(e.scrollWidth>e.clientWidth+2&&e.clientWidth&&c.overflow!=='visible'&&c.textOverflow!=='ellipsis')l.push('tagliato: '+e.textContent.slice(0,50));let a=e.parentElement,scorre=false;while(a){const o=getComputedStyle(a);if(/auto|scroll|hidden/.test(o.overflow+o.overflowX+o.overflowY)&&a!==document.body)scorre=true;a=a.parentElement}if(r.right>innerWidth+2&&!e.closest('.ordine,.volti,.sezioni'))l.push('oltre il bordo destro: '+e.textContent.slice(0,50));if(!scorre&&(r.right>innerWidth+1||r.bottom>innerHeight+1||r.left<-1||r.top<-1))l.push('fuori: '+e.className+' '+e.textContent.slice(0,50));if(e.tagName==='BUTTON'&&c.overflow==='visible'&&e.scrollWidth>e.clientWidth+3)l.push('straborda: '+e.textContent.slice(0,50))}if(document.documentElement.scrollWidth>innerWidth)l.push('pagina larga');return [...new Set(l)]})()`;
/** Sul telefono: niente esce, niente scorre di lato, i pulsanti si toccano col dito, i testi si leggono. */
const GUARDA = `(()=>{const l=[],d=[...document.querySelectorAll('dialog[open],#audio-veloce:popover-open')].at(-1),radice=d||document.body,W=innerWidth,H=innerHeight,nome=e=>(e.tagName.toLowerCase()+'.'+(e.className?.baseVal??e.className)+' '+(e.getAttribute('aria-label')||e.textContent).trim().slice(0,30)),scorre=(e,q)=>{const s=getComputedStyle(e);return /auto|scroll/.test(q==='x'?s.overflowX:s.overflowY)&&(q==='x'?e.scrollWidth>e.clientWidth+2:e.scrollHeight>e.clientHeight+2)};
  for(const e of radice.querySelectorAll('button,select,summary,input,textarea,label,p,h1,h2,h3,li,legend,strong,b,small,canvas,figure')){if(!e.checkVisibility({visibilityProperty:true,opacityProperty:true})||e.closest('.nascosto,svg,[aria-hidden=true],.faccia,#palcoscenico,#sfondo,.d20'))continue;let r=e.getBoundingClientRect();if(r.width<3||r.height<3)continue;let sx=false,sy=false,c=r;for(let a=e.parentElement;a;a=a.parentElement){const s=getComputedStyle(a);if(/auto|scroll/.test(s.overflowX))sx=true;if(/auto|scroll/.test(s.overflowY))sy=true;}
    if(!sx&&(r.left<-1||r.right>W+1))l.push('esce di lato: '+nome(e));if(!sy&&(r.top<-1||r.bottom>H+1))l.push('esce in alto o in basso: '+nome(e));
    if(e.matches('button,select,summary,input[type=text],input[type=search]')&&!e.closest('.pedina,.campo .tondo')&&!e.disabled&&(r.width<43.5||r.height<43.5))l.push('piccolo '+Math.round(r.width)+'×'+Math.round(r.height)+': '+nome(e));
    if(e.matches('p,h1,h2,h3,li,strong,b,small,button')&&parseFloat(getComputedStyle(e).fontSize)<11.5&&e.textContent.trim())l.push('testo piccolo: '+nome(e))}
  for(const e of radice.querySelectorAll('*')){if(!e.checkVisibility()||!scorre(e,'y'))continue;for(let a=e.parentElement;a&&a!==document.body;a=a.parentElement)if(scorre(a,'y')){l.push('doppio scorrimento: '+nome(e).slice(0,60)+' dentro '+nome(a).slice(0,40));break}}
  for(const e of radice.querySelectorAll('.corpo,.foglio,.passo-crea,.nuova,.inizio'))if(e.checkVisibility()&&e.scrollWidth>e.clientWidth+2)l.push('scorre di lato: '+nome(e).slice(0,50));
  if(document.documentElement.scrollWidth>W)l.push('pagina larga');const x=d?.querySelector('.testa button');if(x){const r=x.getBoundingClientRect(),t=document.elementFromPoint(r.x+r.width/2,r.y+r.height/2);if(!x.contains(t))l.push('chiusura coperta o fuori')}return[...new Set(l)].slice(0,14)})()`;
/** Le figure stanno nel palco, e il palco sopra il testo. */
const PALCO = `(()=>{const p=document.querySelector('#palcoscenico').getBoundingClientRect(),c=document.querySelector('.carta').getBoundingClientRect(),o=[];if(p.bottom>c.top+4)o.push('il palco copre il testo');if(p.height<70)o.push('palco alto '+p.height);const l=[...document.querySelectorAll('.figura')];if(!l.length)o.push('palco vuoto');for(const e of l){const r=e.getBoundingClientRect();if(r.bottom<p.bottom-8)o.push(e.dataset.id+' sospeso');if(r.top>p.bottom-30)o.push(e.dataset.id+' non si vede');if(r.right<c.left+20||r.left>c.right-20)o.push(e.dataset.id+' fuori')}return o})()`;
/** Il centro del viso di ogni figura, da sinistra. */
const VISI = `[...document.querySelectorAll('.figura')].filter(e=>e.dataset.id!=='mulo').map(e=>[e.dataset.id,parseFloat(e.style.getPropertyValue('--x'))+parseFloat(e.style.transformOrigin)]).sort((a,b)=>a[1]-b[1])`;
const ROTTE = `[...document.images].filter(i=>i.complete&&!i.naturalWidth&&i.getAttribute('src')).map(i=>i.src)`, BAT = `document.querySelector('.battaglia').battaglia`, TELEFONI = [[390, 844], [844, 390]];
const difetti = [], male = (dove, l) => difetti.push(...l.map((x) => `${dove}: ${x}`));
async function guarda(nome, palco = false) {
  for (const [w, h] of [[1440, 900], [1024, 700]]) { await schermo(w, h); male(`${nome} ${w}×${h}`, [...(await js(DIFETTI)), ...(palco ? await js(PALCO) : []), ...(await js(ROTTE))]); await foto(`${nome}-${w}`); }
  for (const [w, h] of TELEFONI) { await schermo(w, h, true); male(`${nome} ${w}×${h}`, [...(await js(GUARDA)), ...(palco ? await js(PALCO) : [])]); await foto(`${nome}-${w}`); } await schermo(1440, 900);
}
const fermi = async () => { await attendi(`!document.body.dataset.passaggio`, 'fine del passaggio'); await attendi(`!document.querySelector('#palcoscenico').getAnimations({subtree:true}).some(a=>a.playState==='running'&&a.effect.getTiming().iterations!==Infinity)`, 'il palco si ferma'); };
const finoA = async (sel, massimo = 25) => { for (let i = 0; i < massimo && !(await js(`!!document.querySelector(${JSON.stringify(sel)})`)); i++) { await attendi(`!document.body.dataset.passaggio`, 'fine del passaggio'); await tasto(' '); await pausa(120); } await attendi(`document.querySelector(${JSON.stringify(sel)})`, sel); };
/** Apre una partita già pronta: lo stato di partenza lo fa il server. */
async function apri(storia, nodo, { protagonista = 'sera', compagni = [], ...altro } = {}) {
  const id = 'v' + nodo.replace(/\W|_/g, '') + protagonista; prova.usa(storia); const nuova = async (p) => { const r = await prova.chiedi('nuova', { partita: 'm' + p, protagonista: p, modo: 'normale', difficolta: 'equilibrata', seme: 5 }); assert(r.ok, r.errore); await prova.chiedi('elimina', { partita: r.stato.id, versione: r.versione }); return r.stato; };
  const s = await nuova(protagonista), gruppo = [s.gruppo[0]]; for (const c of compagni) gruppo.push((await nuova(c)).gruppo[0]); await partite.metti(id, { ...s, id, nodo, percorso: [nodo], gruppo, tutorial: 'fatto', ...altro }, { titolo: nodo });
  await js(`sessionStorage.removeItem('merenvale:qui')`); await manda('Page.navigate', { url: `http://127.0.0.1:${porta}/avventura/${storia && '?storia=' + storia}` }); await attendi(`document.querySelector('.voce.pri')?.textContent.includes('Continua')`, 'menu'); await clicca('.voce', 'Continua'); await attendi(`document.querySelector('.scena,.battaglia')`, nodo);
}

/* ---------- le prove ---------- */
const PROVE = {
  async 'la pagina si carica e comincia una partita'() {
    await schermo(1440, 900); await manda('Page.navigate', { url: `http://127.0.0.1:${porta}/avventura/` }); await attendi(`document.querySelector('.inizio')`, 'menu'); await attendi(`document.fonts.status==='loaded'`, 'caratteri'); await guarda('menu');
    await clicca('.voce', 'Nuova partita'); await attendi(`document.querySelector('.nuova')`, 'chi sei'); await guarda('chi-sei'); await clicca('.eroe', 'Fenwald'); await clicca('.nuova button', 'Comincia'); await attendi(`document.querySelector('.scena .testo')`, 'prima scena'); await fermi(); await guarda('scena', true);
    await finoA('.scelte'); await fermi(); await guarda('scelte', true); const prima = await js(`document.querySelector('.testo').innerText`); await js(`document.querySelector('.scelta:not(.chiusa)').scrollIntoView()`); await clicca('.scelta:not(.chiusa)'); await attendi(`!document.querySelector('#dado').open&&document.querySelector('.testo')?.innerText!==${JSON.stringify(prima)}||document.querySelector('#dado').open`, 'la scelta porta avanti');
  },
  async 'i visi non si coprono, sul palco più pieno'() {
    await apri('', 'fe_stoppini', { protagonista: 'fenwald', compagni: ['pizzik', 'kaelos'] }); const l = [];
    for (const [w, h] of [[390, 844], [360, 620], [844, 390], [1440, 900]]) { await schermo(w, h, w < 1000); await fermi(); const v = await js(VISI); assert(v.length > 2, `${w}: figure ${JSON.stringify(v)}`); for (let i = 1; i < v.length; i++) if (v[i][1] - v[i - 1][1] <= Math.min(w * .17, 110)) male(`visi ${w}×${h}`, [`${v[i - 1][0]} e ${v[i][0]} a ${Math.round(v[i][1] - v[i - 1][1])} punti`]); male(`palco ${w}×${h}`, await js(PALCO)); await foto(`visi-${w}`); l.push(v.length); } return l.join(', ') + ' figure';
  },
  async 'un turno di battaglia sulla tela'() {
    await apri('storia-prova', 'rintocco', { compagni: ['fenwald', 'pizzik'], guida: 'no' }); await finoA('.battaglia'); const pronta = () => attendi(`(()=>{const b=${BAT};return!b.occupata&&!b.ciclo&&(b.mia||b.b.esito)})()`, 'tocca a chi gioca'); await pronta();
    const punti = () => js(`(()=>{const t=${BAT}.tela,c=document.createElement('canvas');c.width=320;c.height=200;const g=c.getContext('2d');g.drawImage(t,0,0,320,200);return[...g.getImageData(0,0,320,200).data]})()`), tinte = (p) => { const s = new Set(); for (let i = 0; i < p.length; i += 4) if (p[i + 3] > 200) s.add((p[i] >> 4) + ',' + (p[i + 1] >> 4) + ',' + (p[i + 2] >> 4)); return s.size; };
    const prima = await punti(); assert(tinte(prima) > 25, 'la mappa è disegnata: ' + tinte(prima) + ' tinte'); await guarda('battaglia'); await pronta();
    // Prima un passo verso il nemico più vicino: segnalino e caselle azzurre si spostano, la tela deve cambiare. Poi un colpo, se c’è chi si può colpire.
    const dove = () => js(`(()=>{const u=${BAT}.u;return JSON.stringify([u.x,u.y,u.az.mov,u.az.azione,${BAT}.b.round])})()`), nemici = `b.b.unita.filter(c=>c.lato==='n'&&c.pf>0&&b.b.ora[c.x+','+c.y])`;
    const tocca = async ([x, y], cosa) => { const era = await dove(); await js(`${BAT}.griglia.segui(${x},${y},.12)`); await pausa(150); const p = await js(`(()=>{const b=${BAT},r=b.tela.getBoundingClientRect(),[p,q]=b.griglia.schermo(${x}+.5,${y}+.5);return{x:r.x+p,y:r.y+q}})()`); await premi(p.x, p.y); await attendi(`(()=>{const b=${BAT},u=b.u;return!u||JSON.stringify([u.x,u.y,u.az.mov,u.az.azione,b.b.round])!==${JSON.stringify(era)}})()`, cosa); await pronta(); };
    const passo = await js(`(()=>{const b=${BAT},n=${nemici};let m=null;for(const[k,t]of Object.entries(b.ant.raggi)){if(t.pieno||!t.c)continue;const[x,y]=k.split(',').map(Number),d=Math.min(...n.map(c=>Math.max(Math.abs(c.x-x),Math.abs(c.y-y))));if(!m||d<m.d||(d===m.d&&t.c<m.c))m={x,y,d,c:t.c}}return m&&[m.x,m.y]})()`); assert(passo, 'c’è una casella dove andare');
    await tocca(passo, 'il clic sulla casella muove'); assert.deepEqual(await js(`[${BAT}.u.x,${BAT}.u.y]`), passo, 'arriva dove si è premuto'); await pausa(200); const dopo = await punti(), mossi = dopo.filter((x, i) => Math.abs(x - prima[i]) > 24).length; assert(mossi > 300, 'la tela cambia: ' + mossi + ' valori');
    const colpo = await js(`(()=>{const b=${BAT},c=!b.b.esito&&b.u.az.azione&&${nemici}.find(c=>b.valido(c));return c?[c.x,c.y]:null})()`); if (colpo) await tocca(colpo, 'il clic sul nemico colpisce');
    await foto('battaglia-dopo'); const giro = await js(`${BAT}.b.round`); await tasto('f'); await attendi(`${BAT}.b.round>${giro}||${BAT}.b.esito||document.querySelector('.fine-scontro')`, 'gli altri giocano e si torna a chi gioca', 45000); return `passo in ${passo}${colpo ? ', colpo su ' + colpo : ''}, ${mossi} valori cambiati`;
  },
  async 'il ritratto è disegnato, e il simbolo si spegne'() {
    const r = await js(`import('./aspetto.js').then(async(A)=>{const via='/aspetto/umano-f.paladino.0.divinita_pelor',punti=async(u)=>{const q=A.leggi(u),c=await A.disegna(q.aspetto,{...q.chi,altezza:900});return c.getContext('2d').getImageData(0,0,c.width,c.height).data},a=await punti(via),b=await punti(via+'.simbolo_spento');let n=0,grigi=0,pieni=0;for(let i=0;i<a.length;i+=4){if(a[i+3]>200)pieni++;if(Math.abs(a[i]-b[i])+Math.abs(a[i+1]-b[i+1])+Math.abs(a[i+2]-b[i+2])>24){n++;if(Math.max(b[i],b[i+1],b[i+2])-Math.min(b[i],b[i+1],b[i+2])<40)grigi++}}return{n,quota:grigi/n,parte:n/(a.length/4),pieni:pieni/(a.length/4)}})`);
    assert(r.pieni > .1 && r.n > 200 && r.quota > .7 && r.parte < .08, JSON.stringify(r));
  },
};
let no = 0; try {
  await collega(); await manda('Page.addScriptToEvaluateOnNewDocument', { source: ZITTA }); await manda('Page.addScriptToEvaluateOnNewDocument', { source: `if(location.protocol==='http:'){localStorage['merenvale:audio']??=JSON.stringify({avanti:false});localStorage['merenvale:preferenze']??='{"guida":"vista"}'}` }); // le pagine le sfoglia la prova, non la voce
  for (const [nome, f] of Object.entries(PROVE)) { const t = performance.now(), e0 = errori.length, d0 = difetti.length; let e = null, nota; try { nota = await f(); } catch (x) { e = x.message; await foto('errore').catch(() => {}); } const tutti = [e, ...difetti.slice(d0), ...errori.slice(e0)].filter(Boolean); no += tutti.length > 0; console.log(`${tutti.length ? 'NO ' : 'ok '} ${nome} (${((performance.now() - t) / 1000).toFixed(1)} s)${nota ? ': ' + nota : ''}${tutti.map((x) => '\n     ' + x).join('')}`); }
} catch (e) { no++; console.log('NO  ' + e.stack); } finally { await manda('Browser.close').catch(() => {}); await Promise.race([uscito, pausa(4000)]); if (browser.exitCode === null) browser.kill(); await chiudi(); rmSync(profilo, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 }); }
console.log(`${no ? 'Qualcosa non va' : 'Tutto bene'} in ${((performance.now() - inizio) / 1000).toFixed(0)} s. Schermate: ${path.join(FOTO, 'vera-*.png')}`); process.exit(no ? 1 : 0);
