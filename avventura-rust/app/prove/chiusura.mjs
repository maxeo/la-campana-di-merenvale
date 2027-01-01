// Chiudere la finestra subito dopo una mossa: il salvataggio lento si aspetta, quello che non riesce si dice, e non si resta mai chiusi dentro. Uso: node prove/chiusura.mjs
import assert from 'node:assert/strict';
import { apri, pausa } from './finestra.mjs';
import { cartella, riempi } from './finto.mjs';

const dati = cartella('chiusura'), ambiente = { MERENVALE_APP_GITHUB: 'http://127.0.0.1:9' }; riempi(dati);
let a;
const partite = async () => (await a.motore({ op: 'elenco' })).partite, salvati = async () => { const r = await a.motore({ op: 'carica', partita: (await partite())[0].id, posto: 'auto' }); assert(r.ok, r.errore); return r.stato.passi; };
/** Riapre, e prima di toccare la partita guarda fin dove è salvata. */
async function riapri() { a = await apri({ dati, ambiente }); await a.clicca('.gioca', 'Gioca'); await a.attendi(`document.querySelector('.voce')`, 'menu'); }
/** Il salvataggio diventa `lento` (di 1,5 s), `rotto` o `fermo`. Le mosse passano; window.mosse dice a che passo è la partita. */
const guasta = (come) => a.js(`(()=>{const vera=window.fetch;window.mosse=0;window.fetch=async(u,d)=>{const op=String(u).includes('ipc.localhost/gioco')&&JSON.parse(JSON.parse(d.body).richiesta).op;if(op==='salva'){window.salvataggi=(window.salvataggi||0)+1;if('${come}'==='fermo')return new Promise(()=>{});if('${come}'==='rotto')return new Response('{"ok":false,"codice":500,"errore":"disco pieno"}',{headers:{'Content-Type':'application/json','Tauri-Response':'ok'}});await new Promise(ok=>setTimeout(ok,1500))}const r=await vera(u,d);if(op==='mossa'){const x=await r.clone().json();if(x.ok)window.mosse=x.partita?.passi??x.stato.passi}return r}})()`);
/** Va avanti fino alle scelte, ne prende una e torna appena il motore ha risposto: il salvataggio è appena partito. */
async function muovi() { for (let i = 0; i < 60 && !await a.js(`!document.body.dataset.passaggio&&!!document.querySelector('.scelte .scelta')`); i++) { await a.tasto(' '); await pausa(120); } await a.js(`(document.querySelector('.scelte .prosegui')||document.querySelector('.scelta:not(.chiusa)')).click()`); const n = await a.attendi('window.mosse', 'la mossa'); await a.attendi('window.salvataggi', 'il salvataggio parte'); return n; }
const entro = async (ms, che) => { const t = Date.now(); await Promise.race([a.uscita, pausa(ms).then(() => { throw new Error('Non si chiude: ' + che); })]); console.log(`ok  ${che}: chiusa in ${Date.now() - t} ms`); }, avviso = () => a.attendi(`[...document.querySelectorAll('.avviso')].some(e=>e.textContent.includes('Chiudi di nuovo'))`, 'l’avviso', 6000);

try {
  await riapri(); await a.clicca('.voce', 'Nuova partita'); await a.clicca('.eroe', 'Sera'); await a.clicca('.nuova button', 'Comincia'); await a.attendi(`document.querySelector('.scena')`, 'prima scena'); await pausa(500);
  await guasta('lento'); let passi = await muovi(); await a.croce(); await entro(4000, 'salvataggio lento'); await riapri(); assert.equal(await salvati(), passi, 'l’ultima mossa è salvata');

  const continua = async () => { await a.clicca('.voce', 'Continua'); await a.attendi(`document.querySelector('.scena')`, 'la scena'); };
  await continua(); await guasta('rotto'); await muovi(); await a.croce(); await avviso(); await pausa(7000); assert.equal(a.p.exitCode, null, 'se non salva non si chiude da sé'); await a.croce(); await entro(2000, 'salvataggio rotto, seconda volta');
  await riapri(); await continua(); await guasta('fermo'); await muovi(); await a.croce(); await avviso(); await a.croce(); await entro(5500, 'salvataggio fermo, seconda volta');
  await riapri(); await continua(); await guasta('fermo'); await muovi(); await a.croce(); await a.croce(); await entro(2000, 'salvataggio fermo, insistendo');
  await riapri(); a.manda('Runtime.evaluate', { expression: 'setTimeout(()=>{for(;;);},0)' }); await pausa(300); await a.croce(); await entro(8000, 'pagina bloccata');
  await riapri(); assert.deepEqual(a.errori, []); await a.croce(); await entro(1500, 'niente da salvare'); console.log('Tutto bene.');
} catch (e) { console.log(e, a?.errori); await a?.uccidi(); console.log('Dati:', dati); process.exit(1); }
process.exit(0);
