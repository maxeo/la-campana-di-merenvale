// Gli aiuti delle prove veloci: gli stessi nomi di pagina.mjs, ma la pagina gira qui dentro, in un browser finto con l’orologio finto (finto/). Il server è quello vero.
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { Browser } from '../finto/browser.mjs';
import { presa } from '../finto/rete.mjs';
import { creaServitore } from '../servitore.mjs';
import { frasi as inFrasi, impronta, parole } from '../../voce.js';
import { campo, eroi } from '../folla.mjs';
import * as R from '../../regole.js';
import { MAPPE } from '../../mappe.js';
import { PERSONAGGI, livello5 } from '../../schede.js';
import { proposta, crea, quanteAbilita } from '../../creazione.js';

/* ---------- il server, la pagina e la storia ---------- */
const QUI = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..'), RADICE = path.resolve(QUI, '..');
/** `MERENVALE_PROVE`: la cartella preparata da veloci.mjs, con la storia compilata e quelle di prova. */
const cartella = process.env.MERENVALE_PROVE, capitolo = path.join(cartella, 'capitolo1.json'), porta = +process.env.PORTA_PROVE;
const storia = leggi('storia-prova'), storiaViaggio = leggi('storia-viaggio'), VERE = ['vera', 'fede', 'palco', 'vedute', 'voci', 'origini', 'inizi', 'capitoli'];
function leggi(n) { return JSON.parse(readFileSync(path.join(QUI, n + '.json'), 'utf8')); }
let browser = null, o = null, campagna = ''; const setTimeoutVero = setTimeout, clearTimeoutVero = clearTimeout;
/** Lo Studio lento risponde quando la prova lo lascia andare (`prova.libera()`): niente tempi. */
let tenuti = []; const attesaStudio = (lento) => (lento ? new Promise((ok) => tenuti.push(ok)) : null);
const { partite, prova, chiudi } = await creaServitore({ porta, cartella, respiro: 0, adesso: () => o.partenza + o.ora, attendi: attesaStudio });
/** La domanda numero n è arrivata allo Studio: il server la fa per conto suo, dopo aver risposto alla pagina. Se non arriva mai, dieci secondi veri e poi un errore. */
const studioChiesto = async (n) => { const d = setTimeoutVero(() => { n = -1; }, 10000); while (n > 0 && prova.passati.length < n) await new Promise(setImmediate); clearTimeoutVero(d); assert(n > 0, 'lo Studio non è stato chiesto'); };
prova.libera = () => { prova.lento = 0; for (const f of tenuti) f(); tenuti = []; };
browser = new Browser({ radice: RADICE, porta, prova }); o = browser.orologio; export const { errori, mancanti } = browser;

/* ----- le richieste delle prove, su una connessione sola ----- */
let linea = null, domande = new Map(), ultima = 0;
const collega = () => (linea ??= new Promise((ok, no) => { let p; const giu = () => { linea = null; for (const d of domande.values()) d.no(new Error('server spento')); domande.clear(); no(new Error('server spento')); }; p = presa(porta, '/gioco', { aperta: () => ok(p), dati: (t) => { const r = JSON.parse(t); if (r.attesa) return; domande.get(r.id)?.ok(r); domande.delete(r.id); }, chiusa: giu }); }));
prova.chiedi = async (op, d = {}) => {
  if (prova.spento) throw new Error('server spento'); const p = await collega(), id = ++ultima; const r = new Promise((ok, no) => domande.set(id, { ok, no }));
  p.manda(JSON.stringify({ ...(campagna && { storia: campagna }), ...d, id, op })); return r;
};
const accendi = prova.accendi, spegni = prova.spegni; prova.accendi = async () => { await accendi(); }; prova.spegni = async () => { const vive = [...browser.rete.vive]; await spegni(); await Promise.all(vive.map((w) => (w.readyState === 3 ? null : new Promise((ok) => { w.chiusa = ok; })))); };

/* ----- la storia e le partite di partenza ----- */
const fatte = new Map(), nomeDi = (s) => (s === storia ? 'storia-prova' : s === storiaViaggio ? 'storia-viaggio' : ''), EROI = ['sera', 'fenwald', 'pizzik', 'kaelos'];
/** Le partite appena cominciate le fa il server, una volta per storia: le prove ne cambiano solo ciò che serve. */
async function prepara(nome) { for (const protagonista of EROI) { const k = nome + '/' + protagonista; if (fatte.has(k)) continue; const r = await prova.chiedi('nuova', { storia: nome || undefined, partita: 'modello' + protagonista, protagonista, modo: 'normale', difficolta: 'equilibrata', seme: 5 }); if (r.errore) throw new Error(r.errore); fatte.set(k, r.stato); await prova.chiedi('elimina', { storia: nome || undefined, partita: r.stato.id, versione: r.versione }); } }
const nuovaPartita = (s, { protagonista, modo = 'normale', seme = 1, id }) => { const q = fatte.get(nomeDi(s) + '/' + protagonista); if (!q) throw new Error('Partita di partenza non preparata: ' + protagonista); return { ...structuredClone(q), id, modo, seme, rng: { s: seme }, passi: 0 }; };

const MISURE = [[1024, 700], [1440, 900], [1920, 1080]];

/* ---------- la pagina ---------- */
const js = (t) => browser.js(t), pausa = (ms) => browser.pausa(ms), misura = async (w, h) => { browser.ridimensiona(w, h); await browser.fermo(); };
/** Aspetta che qualcosa succeda nella pagina. I millisecondi sono dell’orologio finto: non dipendono da quanto è carico il PC. */
async function attendi(t, che = t, ms = 8000) { const v = await browser.finche(t, ms); if (v) return v; throw new Error(`Non succede: ${che} | ${(await js(`document.querySelector('dialog[open]')?.innerText||document.querySelector('#gioco').innerText`)+(await js(`[...document.querySelectorAll('.avviso')].map(e=>' [avviso: '+e.textContent+']').join('')`))).replace(/\s+/g, ' ').slice(0, 300)}`); }
const passa = async (x, y) => { await browser.fermo(); browser.muovi(x, y); await browser.fermo(); }, premi = (x, y) => browser.premi(x, y), tasto = (k, modificatori) => browser.tasto(k, modificatori);
const topo = async (type, x, y, altro = {}) => { await browser.fermo(); if (type === 'mousePressed') browser.giu(x, y, undefined, altro.button === 'right' ? { button: 2 } : {}); else if (type === 'mouseReleased') browser.su(x, y, undefined, altro.button === 'right' ? { button: 2 } : {}); else browser.muovi(x, y, undefined, altro.buttons || 0); await browser.fermo(); };
/** Un clic sull’elemento che contiene il testo; aspetta che si veda, che sia attivo e che niente di modale gli stia davanti. */
async function clicca(sel, testo = '') {
  let e = null; const ok = await browser.finche(() => { if (document.body.dataset.passaggio) return false; e = [...document.querySelectorAll(sel)].find((x) => x.textContent.includes(testo) && x.checkVisibility({ visibilityProperty: true }) && !x.disabled && document._raggiungibile(x)); return !!e; }, 8000);
  if (!ok) { const l = await js(`[...document.querySelectorAll(${JSON.stringify(sel)})].map(e=>e.textContent.slice(0,40)+(e.disabled?' [spento]':e.checkVisibility()?'':' [nascosto]')).slice(0,12).join(' | ')`); throw new Error(`Non succede: clic su ${sel} «${testo}» | ci sono: ${l || 'nessuno'}`); }
  const r = e.getBoundingClientRect(); await browser.premi(r.x + r.width / 2, r.y + r.height / 2, e); await pausa(60);
}
const testo = (sel) => js(`document.querySelector(${JSON.stringify(sel)})?.innerText??null`), st = () => partite.ultima();
const daGlob = (u) => new RegExp(u.replace(/[.+?^${}()|[\]\\]/g, '\\$&').replace(/\*/g, '.*')); let scritti = 0;
/** I comandi di DevTools che le prove usano, rifatti sul browser finto. */
async function manda(m, p = {}) {
  switch (m) {
    case 'Page.reload': browser.prossima = browser.vai(globalThis.location.href, true); return browser.fermo(); case 'Page.navigate': browser.prossima = browser.vai(p.url); return browser.fermo();
    case 'Page.addScriptToEvaluateOnNewDocument': browser.iniziali.set(String(++scritti), p.source); return { identifier: String(scritti) }; case 'Page.removeScriptToEvaluateOnNewDocument': browser.iniziali.delete(p.identifier); return {};
    case 'Input.insertText': return browser.scrivi(p.text); case 'Network.setBlockedURLs': browser.bloccati = p.urls.map(daGlob); return {}; case 'Network.setCacheDisabled': return {};
    case 'Emulation.setEmulatedMedia': { const v = (n) => p.features.find((f) => f.name === n)?.value; browser.ridimensiona(browser.schermo.w, browser.schermo.h, { calmo: v('prefers-reduced-motion') === 'reduce' }); return browser.fermo(); }
    case 'Emulation.setTouchEmulationEnabled': browser.ridimensiona(browser.schermo.w, browser.schermo.h, { dito: p.enabled }); return browser.fermo(); case 'Emulation.setDeviceMetricsOverride': return misura(p.width, p.height);
    case 'Input.dispatchTouchEvent': return browser.tocca(p.type, p.touchPoints); case 'Input.dispatchMouseEvent': if (p.type === 'mouseWheel') return browser.rotella(p.x, p.y, p.deltaY); return topo(p.type, p.x, p.y, p);
    default: throw new Error('Comando non previsto nelle prove veloci: ' + m);
  }
}

/* ---------- un gruppo per volta ---------- */
/** La voce di sistema, zitta: dice subito di aver finito. */
const ZITTA = `Object.defineProperty(window,'speechSynthesis',{configurable:true,writable:true,value:{speaking:false,pending:false,paused:false,getVoices:()=>[],speak(u){setTimeout(()=>{u.onstart?.({});setTimeout(()=>u.onend?.({}),50)})},cancel(){},pause(){},resume(){},addEventListener(){},removeEventListener(){}}})`;
let URL_GIOCO = '';
/** Riporta tutto a una pagina appena aperta, senza salvataggi, sulla storia che il gruppo usa. */
export async function comincia(gruppo) {
  prova.libera(); await browser.lascia(); if (prova.spento) await prova.accendi(); await partite.svuota(); campagna = VERE.includes(gruppo) ? '' : gruppo.startsWith('viaggio') ? 'storia-viaggio' : 'storia-prova'; prova.usa(campagna); Object.assign(prova, { lento: 0, insieme: 0, aperte: 0, inizio: { inizio: 'fenwald', conosce_brel: false } }); prova.chiesti.length = prova.passati.length = 0; prova.visioni.clear();
  browser.partita = null; await prepara(campagna); for (const m of Object.values(browser.memorie)) m.clear(); browser.iniziali.clear(); browser.bloccati = []; browser.voci = null; browser.contiVeri = { aspetto: ['aspetto-motore.js', 'aspetto.js'], suoni: ['dado.js'] }[gruppo] || []; browser.semina(1); browser.ridimensiona(1440, 900, { calmo: false, dito: false }); errori.length = 0;
  await manda('Page.addScriptToEvaluateOnNewDocument', { source: ZITTA }); await manda('Page.addScriptToEvaluateOnNewDocument', { source: SFOGLIA }); if (!['guida', 'essenziale'].includes(gruppo)) await manda('Page.addScriptToEvaluateOnNewDocument', { source: `if(!localStorage['merenvale:preferenze'])localStorage['merenvale:preferenze']='{"guida":"vista"}'` });
  URL_GIOCO = `http://127.0.0.1:${porta}/avventura/${campagna && '?storia=' + campagna}`; await manda('Page.navigate', { url: URL_GIOCO }); await attendi(`document.querySelector('.inizio')`, 'primo caricamento');
}
/** Dopo una prova fallita si riparte da una pagina sana. */
export async function riparti() { prova.libera(); await browser.lascia(); if (prova.spento) await prova.accendi(); browser.bloccati = []; browser.ridimensiona(1440, 900, { calmo: false, dito: false }); browser.memorie.sessione.clear(); await manda('Page.navigate', { url: URL_GIOCO }); await attendi(`document.querySelector('.inizio')`, 'la pagina riparte'); }
export { chiudi };

/* ---------- la battaglia vista da fuori ---------- */
const BAT = `document.querySelector('.battaglia').battaglia`;
const punto = (x, y) => js(`(()=>{const b=${BAT},r=b.tela.getBoundingClientRect(),[p,q]=b.griglia.schermo(${x}+.5,${y}+.5);return{x:r.x+p,y:r.y+q}})()`);
const pronta = (ms = 20000) => attendi(`(()=>{const b=document.querySelector('.battaglia')?.battaglia;return b&&!b.occupata&&!b.ciclo&&(b.mia||b.b.esito||b.tut)})()`, 'tocca al giocatore', ms);
async function casella(x, y) { await js(`${BAT}.griglia.segui(${x},${y},.12)`); await pausa(40); const p = await punto(x, y); await premi(p.x, p.y); }
/** Apre una parte della scheda. */
const parte = (k) => clicca(`.sk-linguette [data-tab=${k}]`);
/** Un personaggio creato dal server, senza passare dalla pagina di creazione. */
const nato = async (classe, razza, nome, altro = {}) => { const d = (await prova.chiedi('proposta', { classe })).scelte, { scelte } = await prova.chiedi('completa', { scelte: { ...d, ...altro, nome, genere: 'f', razza } }), { esame } = await prova.chiedi('esamina', { scelte }); assert.deepEqual(esame.errori, []); const p = esame.scheda; return { ...p, pieno: { slot: { ...p.slot }, ris: { ...p.ris } } }; };
/** Gioca il turno del protagonista: colpisce se può, se no si avvicina. */
async function turno() {
  await pronta(); const s = await js(`(()=>{const b=${BAT};if(b.b.esito)return{esito:b.b.esito};const u=b.u,n=b.b.unita.filter(c=>c.lato==='n'&&c.pf>0&&b.b.ora[c.x+','+c.y]).sort((a,c)=>Math.max(Math.abs(a.x-u.x),Math.abs(a.y-u.y))-Math.max(Math.abs(c.x-u.x),Math.abs(c.y-u.y)));const v=n.find(c=>b.valido(c));if(v&&u.az.azione)return{colpo:[v.x,v.y]};if(n[0]&&u.az.mov>0){let m=null;for(const[k,t]of Object.entries(b.ant.raggi)){if(t.pieno||!t.c)continue;const[x,y]=k.split(',').map(Number),d=Math.max(Math.abs(n[0].x-x),Math.abs(n[0].y-y));if(!m||d<m.d||(d===m.d&&t.c<m.c))m={x,y,d,c:t.c}}const ora=Math.max(Math.abs(n[0].x-u.x),Math.abs(n[0].y-u.y));if(m&&m.d<ora)return{passo:[m.x,m.y]}}return{fine:1}})()`);
  if (s.esito) return s.esito; if (s.colpo) await casella(...s.colpo); else if (s.passo) await casella(...s.passo); else await tasto('f'); await pausa(30); return null;
}
async function combatti(max = 160) { await js(`(document.querySelector('#velocita').value='veloce',document.querySelector('#velocita').dispatchEvent(new Event('change')))`); for (let i = 0; i < max; i++) { const e = await turno(); if (e) return e; } throw new Error('La battaglia non finisce.'); }
const dado = async (scatta) => { await attendi(`document.querySelector('#dado').open`, 'il dado'); await clicca('#dado button', 'Lancia'); await attendi(`document.querySelector('#dado .esito').textContent.trim()&&!document.querySelector('#dado button').disabled`, 'esito del dado'); const conto = await testo('#dado .conto'), e = await testo('#dado .esito'); await clicca('#dado button', 'Continua'); await attendi(`!document.querySelector('#dado').open`, 'il dado si chiude'); return { conto, e }; };
const passato = () => attendi(`!document.body.dataset.passaggio`, 'fine del passaggio di scena'), avanti = async () => { await passato(); await tasto(' '); await pausa(70); };
/** Fa una mossa e aspetta che sia finita: tasti e clic durante una mossa sono ignorati apposta. */
const passi = async () => { await browser.fermo(); return browser.partita?.passi ?? -1; };
async function conMossa(fai) { const p = await passi(); await fai(); for (let i = 0; (await passi()) <= p; i++) { if (i > 100) throw new Error('La mossa non arriva.'); await pausa(40); } await pausa(120); }
const chiudiFinestra = async () => { for (let i = 0; i < 5 && (await js(`document.querySelector('#finestra').open`)); i++) { await tasto('Escape'); await pausa(120); } };
/** Dalla scena: pausa, Opzioni, la pagina, le voci, e di nuovo in gioco. */
const opzione = async (pagina, ...voci) => { await tasto('Escape'); await attendi(`document.querySelector('#finestra').open`, 'menu di gioco'); await clicca('#finestra button', 'Opzioni'); await clicca('#finestra button', pagina); for (const v of voci) await clicca('#finestra label', v); await chiudiFinestra(); };
async function finoA(sel, max = 12) { for (let i = 0; i < max; i++) { await passato(); if (await js(`!!document.querySelector(${JSON.stringify(sel)})`)) return; await avanti(); } await attendi(`!!document.querySelector(${JSON.stringify(sel)})`, sel); }

/** Mette nel server uno stato già pronto e lo riprende dal menu. */
/** Ricarica la pagina ripartendo dal menu; una ricarica semplice torna al punto in cui si era. */
async function daCapo() { await pausa(120); await js(`(sessionStorage.removeItem('merenvale:qui'),Storage.prototype.setItem=()=>{},0)`); await manda('Page.reload'); } // la pagina che se ne va non deve riscrivere dov’era
async function riprendi(id, titolo, stato) { await partite.metti(id, stato, { titolo }); await daCapo(); await attendi(`document.querySelector('.voce.pri')?.textContent.includes('Continua')`, 'menu'); await clicca('.voce', 'Continua'); }
const fresca = (id, altro = {}) => ({ ...nuovaPartita(storia, { protagonista: 'sera', modo: 'normale', seme: 5, id }), ...altro });
/* ---------- i viaggi ---------- */
/** A Brel in tre con la carta aperta, il mattino del giorno 2. `altro` cambia il viaggio, `stato` la partita. */
const aBrel = (id, altro = {}, nodo = 'vg_mattino', visti = [], stato = {}) => { const s = nuovaPartita(storiaViaggio, { protagonista: 'sera', modo: 'normale', seme: 5, id }); return { ...s, monete: 20, nodo, percorso: ['vg_inizio', ...visti, nodo], guida: 'no', tutorial: null, viaggio: { luogo: 'brel', giorno: 2, minuti: 0, consumati: [], carta: { nodo, corsa: null }, ...altro }, ...stato }; };
const brocche = (v) => v.viaggio.mete.find((m) => m.verso === 'pietragrigia').strade.find((s) => /Brocche/.test(s.nome)).via;
/** Prende la via delle Brocche: l’elenco scorre ancora mentre si clicca, quindi si controlla. */
const perBrocche = async () => { await js(`[...document.querySelectorAll('.via')].find(e=>/Brocche/.test(e.querySelector('b').textContent)).querySelector('input').click()`); await pausa(60); assert(await js(`/Brocche/.test(document.querySelector('.via:has(:checked) b').textContent)`)); };
/** Legge fino in fondo il testo del campo, senza saltare ciò che viene dopo. */
const fineCampo = async () => { for (let i = 0; i < 12 && st().viaggio.carta?.corsa?.sospeso === '+'; i++) { await passato(); await tasto(' '); await pausa(400); } };
const FATTI = ['cinghia', 'lumi'], PRIMA = ['sp_via']; // niente guado: resta solo il fato
/** Dopo cena si può leggere un testo del campo: poi il viaggio va avanti da solo. */
const legge_campo = (v) => (v.tipo === 'scena' && v.nodo.startsWith('vg_') && v.continua ? { t: 'continua' } : null);
/** Prova i semi finché le mosse portano dove si vuole. `mosse(vista)` dice la prossima, `buono(vista)` se si è arrivati, `no(vista)` se il seme non va. Restituisce lo stato salvato in quel punto. */
async function seme(id, base, mosse, buono, no = () => false) {
  for (let s = 1; s < 400; s++) { await partite.metti(id, { ...base, seme: s }); let q = await prova.chiedi('carica', { partita: id, posto: 'auto' }); if (!q.vista) throw new Error(JSON.stringify(q).slice(0, 300)); for (let k = 0; k < 14; k++) { if (buono(q.vista)) { await prova.chiedi('salva', { partita: id, versione: q.versione, posto: 'auto' }); await prova.chiedi('chiudi', { partita: id, versione: q.versione }); return partite.get(id); } const m = !no(q.vista) && mosse(q.vista); if (!m) break; const r = await prova.chiedi('mossa', { partita: id, versione: q.versione, mossa: m }); if (r.errore) throw new Error(r.errore); q = r; } } throw new Error('Nessun seme va bene.');
}
const suCarta = async (id, altro = {}, nodo = 'vg_mattino', visti = [], stato = {}) => { await riprendi(id, id, aBrel(id, altro, nodo, visti, stato)); await attendi(`document.querySelector('.pannello-viaggio')`, 'la carta'); await pausa(250); };
/** Sceglie una risposta col suo numero: sul telefono l’elenco si assesta ancora mentre appare. */
const rispondi = async (t) => { const n = await js(`[...document.querySelectorAll('.scelta')].findIndex(e=>e.textContent.includes(${JSON.stringify(t)}))+1`); assert(n, 'manca la risposta ' + t); await conMossa(() => tasto(String(n))); };
/* ---------- la plancia ---------- */
const eroina = (classe, razza, nome, ritratto) => { const s = { ...proposta(classe), nome, genere: 'f', razza, ritratto: null }; s.abilita = s.abilita.filter((a) => a !== 'percezione' || razza !== 'elfo').slice(0, quanteAbilita(s).tot); const p = { ...crea(s), ritratto }; p.pieno = { slot: { ...p.slot }, ris: { ...p.ris } }; return p; }, scontro = async (id, p, altro = {}) => { const def = { id: 'campo', titolo: 'Prato', stile: 'piazza', celle: campo(4, 1).celle, gruppo: [[40, 30], [41, 31]], nemici: [{ tipo: 'annegato', n: 2, gruppo: 'x', x: 45, y: 30 }] }, g = [p, PERSONAGGI.renzo()], s = fresca(id, { nodo: 'rintocco', percorso: ['rintocco'], gruppo: g, guida: 'auto', tutorial: 'fatto' }); s.protagonista = p.id; s.battaglia = R.nuovaBattaglia(def, g, { s: 9 }, { auto: (i) => i !== p.id, pozioni: 2 }); s.rng = { ...s.battaglia.rng }; Object.assign(s, altro); await riprendi(id, 'Prato', s); await attendi(`document.querySelector('.battaglia')`, 'battaglia'); await js(`(document.querySelector('#velocita').value='veloce',document.querySelector('#velocita').dispatchEvent(new Event('change')))`); await pronta(); };
const sezioni = () => js(`[...document.querySelectorAll('.sezione h3')].map(e=>e.textContent)`), passaSu = async (k) => { const p = await js(`(()=>{const e=document.querySelector('.comandi [data-chiave="${k}"]');e.scrollIntoView({block:'nearest'});const r=e.getBoundingClientRect();return{x:r.x+r.width/2,y:r.y+r.height/2}})()`); await passa(p.x, p.y); await pausa(80); };

/** Il primo scontro, alla fontana, col personaggio dato; tocca a lui. */
const fontana = async (id, eroe, tocca = {}, compagno = 'renzo') => { const g = [eroe, PERSONAGGI[compagno]()], s = fresca(id, { nodo: 'rintocco', percorso: ['rintocco'], gruppo: g, guida: 'no', tutorial: 'no' }); s.protagonista = eroe.id; s.battaglia = R.nuovaBattaglia(MAPPE.fontana, g, { s: 9 }, { auto: (i) => i !== eroe.id, pozioni: 2 }); const b = s.battaglia; b.ordine = [eroe.id, ...b.ordine.filter((i) => i !== eroe.id)]; const primo = b.unita.find((u) => u.id === b.ordine[1] && u.az) || b.unita.find((u) => u.az), io = b.unita.find((u) => u.id === eroe.id); b.t = 0; io.az = { ...primo.az, mov: io.vel }; Object.assign(io, tocca); s.rng = { ...b.rng }; await riprendi(id, 'Fontana', s); await attendi(`document.querySelector('.battaglia')`, 'battaglia'); await js(`(document.querySelector('#velocita').value='veloce',document.querySelector('#velocita').dispatchEvent(new Event('change')))`); await pronta(); };
const riga = () => testo('.guida-modo'), chiavi = () => js(`[...document.querySelectorAll('.azioni .azione,.equip .azione')].map(e=>e.dataset.chiave)`), preferite = () => js(`JSON.parse(localStorage['merenvale:preferenze']||'{}')`);

/* ---------- gli incantesimi ---------- */
const sul = (k) => attendi(`document.querySelector('.p-${k}')`, 'passo ' + k), al = async (nome, k) => { await clicca('.creazione nav button', nome); await sul(k); }, segna = async (n, v) => { const c = (n, v) => clicca(`label:has([name=${n}][value="${v}"])`), altrove = n === 'genere' && !await js(`!!document.querySelector('.p-razza')`); if (altrove) await al('Razza', 'razza'); if (n === 'razza' && await js(`!document.querySelector('[name=genere]:checked')`)) await c('genere', 'f'); await c(n, v); if (altrove) await al('Riepilogo', 'riepilogo'); }, avantiCrea = async (k) => { if (k === 'background') for (const q of ['classe', 'caratteristiche']) if (await js(`!!document.querySelector('.p-${q}')`)) { await clicca('.creazione footer button', 'Avanti'); await sul(q === 'classe' ? 'caratteristiche' : 'fede'); } await clicca('.creazione footer button', 'Avanti'); if (k === 'riepilogo') { await attendi(`document.querySelector('.p-aspetto,.p-riepilogo')`, 'oltre'); if (await js(`!!document.querySelector('.p-aspetto')`)) await clicca('.creazione footer button', 'Avanti'); } await sul(k); }, scriviNome = async (t) => { await js(`document.querySelector('.campo-nome input').focus()`); await manda('Input.insertText', { text: t }); }, motivo = () => js(`(e=>e.hidden?'':e.textContent)(document.querySelector('.motivo'))`);
/** Dal menu alla creazione, fino al passo delle caratteristiche. */
const apriCrea = async () => { await clicca('.voce', 'Nuova partita'); await clicca('.proprio'); await clicca('.nuova button', 'Avanti'); await attendi(`document.querySelector('.creazione')`, 'creazione'); };
const creaDaPagina = async (classe, razza, nome) => { await apriCrea(); await segna('razza', razza); await avantiCrea('classe'); await segna('classe', classe); await avantiCrea('background'); await al('Riepilogo', 'riepilogo'); await segna('genere', 'f'); await scriviNome(nome); };
const CON_MAGIE = `document.querySelector('.creazione nav').textContent.includes('Incantesimi')`;
const legge = async (r) => assert.match(await js(`document.querySelector('.passo-crea').textContent`), r);
const legge2 = async (r) => assert.match(await js(`document.querySelector('.foglio').textContent`), r);
/** Lascia segnati solo questi incantesimi, con i clic. */
const soli = async (...gruppi) => { const tutti = gruppi.flat(); for (let i = 0; i < 20; i++) { const k = await js(`(l=>[...document.querySelectorAll('.spunte-crea')].flatMap(s=>[...s.querySelectorAll('input:checked:not(:disabled)')]).map(e=>e.dataset.k.slice(1)).find(k=>!l.includes(k)&&document.querySelector('.spunte-crea label:has([data-k=v'+k+'])')?.dataset.magia))(${JSON.stringify(tutti)})`); if (!k) break; await clicca(`label:has([data-k=v${k}])`); await attendi(`!document.querySelector('[data-k=v${k}]').checked`, 'tolto ' + k); } for (const k of tutti) if (!(await js(`document.querySelector('[data-k=v${k}]').checked`))) { await clicca(`label:has([data-k=v${k}])`); await attendi(`document.querySelector('[data-k=v${k}]').checked`, 'scelto ' + k); } };
const comincia1 = async () => { await al('Riepilogo', 'riepilogo'); await clicca('.creazione footer button', 'Comincia'); await attendi(`document.querySelector('.scena')`, 'prima scena'); await pausa(200); return st().gruppo[0]; };

/** Un nemico su cui il comando scelto vale, e il compagno più vicino. */
const adatto1 = () => js(`(()=>{const b=${BAT},u=b.b.unita.find(c=>c.lato==='n'&&c.pf>0&&b.valido(c));return u&&[u.x,u.y]})()`), compagno1 = () => js(`(()=>{const b=${BAT},u=b.b.unita.find(c=>c.lato==='g'&&c.id!==b.u.id&&b.valido(c));return u&&[u.x,u.y,u.id]})()`);
/** Si va accanto a un nemico, con più turni se serve. */
const accosta = async () => { for (let i = 0; i < 8 && !st().battaglia.esito && !(await js(`(()=>{const b=${BAT},u=b.u;return b.b.unita.some(c=>c.lato==='n'&&c.pf>0&&Math.max(Math.abs(c.x-u.x),Math.abs(c.y-u.y))<=1)})()`)); i++) { const m = await js(`(()=>{const b=${BAT},u=b.u,n=b.b.unita.filter(c=>c.lato==='n'&&c.pf>0),d=(x,y)=>Math.min(...n.map(c=>Math.max(Math.abs(c.x-x),Math.abs(c.y-y)))),l=Object.entries(b.ant.raggi).filter(([,t])=>!t.pieno&&t.c).map(([k])=>k.split(',').map(Number)).sort((p,q)=>d(...p)-d(...q))[0];return l&&u.az.mov>0&&d(...l)<d(u.x,u.y)?l:null})()`); await conMossa(() => (m ? casella(...m) : tasto('f'))); await pronta(); } };
const turnoNuovo = async () => { await conMossa(() => tasto('f')); await pronta(); };
/** Dal livello 1 al 2 e poi l’epilogo: `scegli` segna ciò che serve e conferma. */
const cresce1 = async (id, g, scegli) => { await riprendi(id, 'Crescita', fresca(id, { nodo: 'crescita', percorso: ['crescita'], protagonista: g.id, proprio: true, gruppo: [g, PERSONAGGI.hilde()] })); await scegli(); await finoA('.scelte'); const d = st().gruppo[0]; if (await js(`!!document.querySelector('.prosegui')`)) await clicca('.prosegui'); else await clicca('.scelta'); await finoA('.epilogo'); return d; };
const conferma1 = async (...l) => { for (const k of l) await clicca(`label:has([data-k=${k}])`); await clicca('.foglio button', 'Confermo'); await clicca('#conferma button', 'Confermo'); };

/** Un personaggio col ruolo dato gioca il capitolo vero dalla pagina fino all’epilogo; al mercato passa da Kaelos, alla cisterna guarda e risale. */
/** Gioca una partita col suo inizio; con `tutta` fino all’epilogo, se no fino a che il gruppo è insieme e ha vinto alla fontana: da lì la storia è la stessa per tutti. */
const interaPartita = async (ruolo, background, classe, tutta) => {
  const id = 'intera' + ruolo, d = (await prova.chiedi('proposta', { classe })).scelte, { scelte } = await prova.chiedi('completa', { scelte: { ...d, nome: 'Nives', genere: 'n', corpo: 'n', background: { id: background, lingue: [] }, inizio: null } }); assert.equal(scelte.inizio, ruolo);
  const r = await prova.chiedi('nuova', { partita: id, protagonista: ruolo, modo: 'normale', seme: 11, proprio: scelte }); assert(r.ok, r.errore); await riprendi(id, 'Inizio', r.stato); await attendi(`document.querySelector('.scena')`, 'prima scena');
  const io = () => browser.partita, visti = new Set(), t0 = Date.now(); let caso = 7, alla = null; assert.equal(io().nodo, 'inizio_' + ruolo); assert.equal(io().gruppo[0].nome, 'Nives');
  for (let k = 0; ; k++) {
    assert(k < 900 && Date.now() - t0 < 240000, `non finisce: ${io().nodo}`); const dove = await js(`document.querySelector('#dado').open?'dado':document.querySelector('#conferma').open?'conferma':document.querySelector('#finestra').open?'finestra':document.querySelector('.battaglia')?'battaglia':document.querySelector('.epilogo')?'fine':document.querySelector('.foglio input:not(:disabled)')?'segni':document.querySelector('.strade')?'livello':document.querySelector('.comandi-confronto')?'confronto':document.querySelector('.scelte')?'scelte':'scena'`), s = io(); visti.add(s.nodo);
    if (dove === 'fine') break; if (dove === 'dado') await dado(); else if (dove === 'finestra') await tasto('Escape'); else if (dove === 'conferma') await clicca('#conferma button:last-child');
    else if (dove === 'battaglia') {
      if (s.battaglia?.id === 'fontana') { alla ??= s.battaglia.unita.filter((u) => u.lato === 'g').map((u) => u.id).sort(); await combatti(80); } else if (!s.battaglia) { await pausa(100); continue; } else { await pronta(); await js(`${BAT}.ctx.mossa({t:'battaglia',az:{t:'esci',di:${BAT}.u.id}})`); await attendi(`!document.querySelector('.battaglia')||${BAT}.b.esito`, 'risale'); }
      if (await js(`!!document.querySelector('.battaglia')`)) { await clicca('.fine-scontro button', 'Continua'); await attendi(`!document.querySelector('.battaglia')`, 'lo scontro si chiude'); if (!tutta && alla) break; }
    } else if (dove === 'segni') { await js(`(()=>{for(const f of document.querySelectorAll('.foglio .spunte'))for(const i of f.querySelectorAll('input'))if(!i.disabled&&!i.checked)i.click()})()`); await clicca('.foglio button', 'Confermo'); await clicca('#conferma button', 'Confermo'); }
    else if (dove === 'livello') { if (await js(`!!document.querySelector('.strade .oggetto')`)) await clicca('.strade .oggetto'); else await avanti(); }
    else if (dove === 'confronto') { await tasto('l'); await pausa(200); }
    else if (dove === 'scelte') {
      const l = await js(`[...document.querySelectorAll('.scelta:not(.chiusa)')].map(e=>e.ariaLabel||e.textContent)`); if (!l.length) { await pausa(100); continue; } if (s.nodo === 'incontro_kaelos') assert(!l.some((x) => /clausole piccole|città sprofondata/.test(x)), 'Kaelos non si può invitare');
      const da = l.findIndex((x) => /dragonide rilegge/.test(x)); caso = (caso * 1103515245 + 12345) % 2147483648; await js(`document.querySelectorAll('.scelta:not(.chiusa)')[${da >= 0 && !visti.has('incontro_kaelos') ? da : (caso >> 8) % l.length}]?.click()`); await pausa(120);
    } else await avanti();
  }
  if (tutta) assert(visti.has('incontro_kaelos'), 'Kaelos si incontra'); assert.deepEqual(alla, [ruolo, 'fenwald', 'pizzik', 'sera'].sort(), 'il gruppo alla fontana'); if (!tutta) return `${visti.size} scene`; assert.equal(io().gruppo[0].liv, 2); assert(!io().gruppo.some((p) => p.id === 'kaelos')); const fine = await testo('.epilogo'); assert(/La tua storia/.test(fine) && !/duecento monete/.test(fine), 'il finale di un altro'); return `${visti.size} scene, ${Math.round((Date.now() - t0) / 1000)} s`;
};

/* ---------- le voci ---------- */
const SFOGLIA = `if(location.protocol==='http:'&&!localStorage['prova:avanti'])localStorage['merenvale:audio']=JSON.stringify({...JSON.parse(localStorage['merenvale:audio']||'{}'),avanti:false})`; // le pagine le sfoglia la prova, non la voce
const TUTTO = `localStorage['prova:senza']='1';localStorage['merenvale:audio']='{"leggi":{"scelte":true,"interfaccia":true,"battaglia":true}}'`; // si ascolta ogni cosa, e solo con la voce di riserva
/** Una voce di riserva finta: niente suono, ogni frase dura window.voceMs; in window.dette restano la voce e il testo. Le registrazioni partono mute e restano in window.suoni; con «prova:senza» il gioco non ne trova. */
const SINTESI = `(()=>{if(localStorage['prova:senza']){const f=window.fetch;window.fetch=(u,o)=>/indice\\.json$/.test(String(u))?Promise.resolve(new Response('',{status:404})):f(u,o)};window.suoni=[];const A=window.Audio;window.Audio=function(){const a=new A();a.muted=true;a.addEventListener('playing',()=>suoni.push({da:a.currentTime,velocita:a.playbackRate,volume:a.volume,a}));return a};window.dette=[];window.voceMs=10;let ora=null,t;const V=['Microsoft Cosimo - Italian (Italy)','Microsoft Elsa - Italian (Italy)','Microsoft Diego Online (Natural) - Italian (Italy)'].map((name,i)=>({name,voiceURI:name,lang:'it-IT',localService:i<2})),S={speaking:false,pending:false,paused:false,getVoices:()=>V,addEventListener(){},resume(){},speak(u){ora=window.ultima=u;S.speaking=true;dette.push({voce:u.voice.name.split(' ')[1],tono:u.pitch,testo:u.text});t=setTimeout(()=>{u.onstart();t=setTimeout(()=>{S.speaking=false;ora=null;u.onend()},voceMs)},1)},cancel(){clearTimeout(t);const u=ora;ora=null;S.speaking=false;if(u)setTimeout(()=>u.onerror({error:'interrupted'}))}};Object.defineProperty(window,'speechSynthesis',{value:S});window.SpeechSynthesisUtterance=class{constructor(x){this.text=x}}})()`;
/** Le battute di una scena come le sente Sera. */
const battute = (id) => vera().nodi[id].blocchi.filter((b) => !b.se || b.se.op === 'non').map((b) => ({ ...b, testo: b.testo.replaceAll('{nome}', 'Sera') }));
/** Registrazioni finte per i testi di queste scene, con la forma di voci/indice.json: {indice, durate: {impronta: secondi}}. Di un testo col nome ci sono quello di Sera e, a una a una, le frasi senza nome. */
const vociFinte = (c, nodi) => {
  const voci = { Narratore: 'narra@0x1', Sera: 'sera', Fenwald: 'fenwald@-1x1', Bastiano: 'oste@-1x1', Alba: 'madre@-2x1' }, io = { m: 'lui', f: 'lei', n: 'chi@2x1' }, file = {}, quando = {}, durate = {};
  const registra = (voce, t) => { const k = impronta(voce, t), ms = (x) => Math.round(x.da * 65); file[k] = inFrasi(t, Infinity).map(ms); quando[k] = parole(t).map(ms).map((v, j, l) => v - (l[j - 1] || 0)); durate[k] = Math.max(1, t.length * .065); };
  for (const n of nodi.map((id) => c.nodi[id])) for (const { chi, testo } of [{ testo: n.titolo }, ...n.opzioni.map((_, j) => ({ testo: String(j + 1) })), ...n.blocchi, ...n.opzioni]) {
    const di = chi === 'Io' ? [voci.Sera, ...Object.values(io)] : [voci[chi] || voci.Narratore]; for (const v of di) { registra(v, testo.replaceAll('{nome}', 'Sera')); if (testo.includes('{nome}')) for (const f of inFrasi(testo, Infinity).map(({ da, a }) => testo.slice(da, a))) if (!f.includes('{nome}')) registra(v, f); }
  }
  return { indice: JSON.stringify({ v: 1, voci, io, file, parole: quando }), durate };
};
/** Va alla prima pagina che comincia con una battuta lunga di chi si gioca, e dice quale. */
const alRicordo = async () => { const lunghe = battute('inizio_sera').filter((b) => b.chi === 'Io' && inFrasi(b.testo, Infinity).length > 2).map((b) => b.testo); for (let k = 0; k < 8; k++) { const t = await js(`document.querySelector('.testo p').textContent`); if (lunghe.some((x) => x.includes(t))) return t; await avanti(); } throw new Error('nessuna pagina comincia con una battuta lunga'); };
const dette = async (ms = 600) => { await pausa(ms); return js('dette.splice(0)'); }, frasi = async (ms) => (await dette(ms)).map((d) => d.testo), contiene = (l, ...t) => { let i = -1; for (const x of t) { const j = l.findIndex((f, k) => k > i && f.includes(x)); assert(j > i, `si sente «${x}» in: ${l.join(' | ')}`); i = j; } };

/* ---------- i suoni ---------- */
const SUONI = `import('./suoni.js')`;
/** Aspetta che lo stato dei suoni (s) risponda alla condizione; `intanto` si ripete finché non succede. */
const suoni = async (se, che, ms = 8000, intanto = '') => { const t = Date.now(); for (;;) { const s = await js(`${SUONI}.then(m=>{const s=m.stato();return (${se})?null:{...s,ultimi:s.ultimi.slice(-8)}})`); if (!s) return; if (Date.now() - t > ms) throw new Error(`${che}: ${JSON.stringify(s)}`); if (intanto) await js(`void(${intanto})`); await pausa(120); } };

/* ---------- il palco ---------- */
let capVero = null; const vera = () => (capVero ??= JSON.parse(readFileSync(capitolo || path.join(QUI, '../capitolo1.json'), 'utf8'))), disegno = (n) => existsSync(path.join(QUI, '../img', n + '.avif')) || existsSync(path.join(QUI, '../img/sagome', n + '.avif'));
/** Una scena della storia vera, col protagonista e i compagni dati. */
const palco = (nodo, variabili = {}, protagonista = 'sera', compagni = []) => ({ apri: async (id) => { const s = nuovaPartita(vera(), { protagonista, modo: 'normale', seme: 7, id }); await riprendi(id, nodo, { ...s, nodo, percorso: ['mercato', nodo], gruppo: [s.gruppo[0], ...compagni.map((c) => PERSONAGGI[c]())], variabili: { ...s.variabili, ...variabili }, monete: 9 }); await attendi(`document.querySelector('.scena')`, nodo); } });
/** Aspetta che in scena ci siano proprio queste figure, in ordine alfabetico, senza contare chi sta uscendo. */
const figure = (chi) => attendi(`[...document.querySelectorAll('.figura')].map(e=>e.dataset.id).sort().join()===${JSON.stringify(chi)}`, 'sul palco: ' + chi + ', non ' , 6000).catch(async (e) => { throw new Error(e.message + ' | c’è: ' + (await js(`[...document.querySelectorAll('.figura')].map(e=>e.dataset.id).sort().join()`))); });
const fermi = async () => { await pausa(60); await passato(); await attendi(`!document.querySelector('#palcoscenico').getAnimations({subtree:true}).some(a=>a.playState==='running')`, 'il palco si ferma'); await pausa(60); };
export { battute, vociFinte, assert, readFileSync, existsSync, path, parole, campo, eroi, R, MAPPE, PERSONAGGI, livello5, crea, BAT, MISURE, CON_MAGIE, FATTI, PRIMA, QUI, SINTESI, SUONI, TUTTO, aBrel, accosta, adatto1, al, alRicordo, apriCrea, attendi, avanti, avantiCrea, brocche, browser, capitolo, casella, chiavi, chiudiFinestra, clicca, combatti, comincia1, compagno1, conMossa, conferma1, contiene, creaDaPagina, cresce1, daCapo, dado, dette, eroina, fermi, figure, fineCampo, finoA, fontana, frasi, fresca, interaPartita, js, legge, legge2, legge_campo, manda, misura, motivo, nato, nuovaPartita, vera, disegno, opzione, palco, parte, partite, passa, passaSu, passato, passi, pausa, perBrocche, porta, preferite, premi, pronta, prova, punto, riga, riprendi, rispondi, scontro, scriviNome, segna, seme, sezioni, soli, st, storia, studioChiesto, suCarta, sul, suoni, tasto, testo, topo, turno, turnoNuovo };
