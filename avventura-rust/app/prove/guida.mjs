// La guida dentro l’app: il pulsante nel launcher, tutti i passi con le loro figure, la partita letta dal motore, il ritorno. Uso: node prove/guida.mjs [cartella delle schermate]
import assert from 'node:assert/strict';
import { mkdirSync, rmSync } from 'node:fs';
import path from 'node:path';
import { apri, pausa } from './finestra.mjs';
import { cartella, riempi } from './finto.mjs';

const dati = cartella('guida'), FOTO = process.argv[2] || path.join(dati, 'schermate'), ambiente = { MERENVALE_APP_GITHUB: 'http://127.0.0.1:9' }; mkdirSync(FOTO, { recursive: true });
let a; const foto = (n) => a.foto(path.join(FOTO, n + '.png')), bene = (r) => { assert(r.ok, JSON.stringify(r)); return r; }, spenta = () => a.js(`document.querySelector('.apri-guida').disabled`), launcher = () => a.attendi(`document.querySelector('.launcher')&&!location.hash`, 'launcher');
const entra = async () => { await launcher(); await a.clicca('.apri-guida', 'Guida'); await a.attendi(`location.pathname==='/avventura/guida/'&&document.querySelector('#avviso')?.open`, 'la guida'); };
function controlla(quando) { assert.deepEqual(a.errori, [], quando + ': errori in pagina'); assert.deepEqual(a.rete.filter((u) => !/^(http:\/\/(merenvale|ipc)\.localhost\/|data:|blob:)/.test(u)), [], quando + ': richieste fuori dall’app'); }

try {
  a = await apri({ dati, ambiente }); await launcher(); assert.equal(await spenta(), true, 'senza immagini è spenta'); await a.chiudi(); console.log('ok  spenta senza immagini');
  rmSync(path.join(dati, 'contenuti'), { recursive: true, force: true }); riempi(dati); a = await apri({ dati, ambiente }); await launcher(); assert.equal(await spenta(), false); await foto('launcher');
  // la partita che la guida deve trovare è di questo dispositivo, come quelle che crea la pagina
  const dispositivo = await a.js(`localStorage.getItem('merenvale:dispositivo')`), partita = 'provaguida', n = bene(await a.motore({ op: 'nuova', partita, protagonista: 'sera', modo: 'normale', seme: 7, dispositivo })); bene(await a.motore({ op: 'salva', partita, versione: n.versione, posto: 'auto', dispositivo }));

  await entra(); await pausa(400); await foto('apertura'); await a.clicca('#avviso button', 'Torna al launcher'); await launcher(); console.log('ok  andata e ritorno dall’apertura');
  await a.js(`localStorage['merenvale:launcher']=JSON.stringify({...JSON.parse(localStorage['merenvale:launcher']||'{}'),subito:true})`); // chi va subito al gioco, dalla guida torna comunque al launcher
  await entra(); await a.js(`(()=>{const c=document.querySelector('#avviso input');if(c.checked)c.click()})()`); await a.clicca('#avviso button', 'Comincia'); await a.attendi(`document.body.dataset.iniziata===''`, 'cominciata'); await a.tasto(' ');
  const passi = await a.js(`GUIDA.map(c=>c.passi.length)`); let figure = new Set();
  for (let c = 0; c < passi.length; c++) { let da = 0; for (const i of passi.slice(0, c)) da += i; await a.clicca('nav button', 'Indice'); await a.js(`document.querySelectorAll('#finestra .passi button')[${da}].click()`); for (let p = 0; p < passi[c]; p++) { await a.js(`(()=>{const r=document.querySelector('#percorso input');r.value=${p};r.dispatchEvent(new Event('input',{bubbles:true}));r.dispatchEvent(new Event('change',{bubbles:true}))})()`); for (const f of await a.js(`Promise.all([...document.images].filter(i=>i.src).map(i=>i.decode().then(()=>i.naturalWidth?i.src.split('/img/')[1]:'VUOTA '+i.src,()=>i.isConnected?'ROTTA '+i.src:''))).then(l=>l.filter(Boolean))`)) { assert(!/^(VUOTA|ROTTA)/.test(f), `capitolo ${c + 1}, passo ${p + 1}: ${f}`); figure.add(f); } } }
  await a.quieta(); controlla('i passi'); console.log(`ok  ${passi.reduce((x, y) => x + y)} passi, ${figure.size} figure diverse, tutte presenti`); await foto('passo');

  await a.clicca('nav button', 'La mia partita'); await a.clicca('#finestra .partita button'); await a.attendi(`document.querySelector('[data-apri=partita]').classList.contains('acceso')`, 'la partita letta'); assert.match(await a.js(`document.querySelector('#finestra').textContent`), /Sera/); await foto('partita'); await a.tasto('Escape'); console.log('ok  partita letta dal motore');
  await a.manda('Emulation.setDeviceMetricsOverride', { width: 360, height: 740, deviceScaleFactor: 2, mobile: true }); await pausa(300); assert(await a.js(`document.documentElement.scrollWidth<=360&&[...document.querySelectorAll('nav button')].every(b=>b.getBoundingClientRect().right<=360)`), 'sta in 360'); await foto('passo-360'); await a.manda('Emulation.clearDeviceMetricsOverride');
  await a.clicca('nav button', 'Launcher'); await launcher(); controlla('il ritorno'); await entra(); await a.chiudi(); console.log('ok  ritorno, e chiusura dalla guida\nTutto bene.');
} catch (e) { console.log(e, a?.errori); await foto('errore').catch(() => {}); await a?.uccidi(); console.log('Dati:', dati, 'Schermate:', FOTO); process.exit(1); }
process.exit(0);
