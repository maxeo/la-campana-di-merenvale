// Una partita nell’app vera: nuova, scelte, fontana, salvataggio, chiusura, ripresa. Uso: node prove/partita.mjs [cartella delle schermate]
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { apri, pausa, EXE } from './finestra.mjs';
import { riempi } from './finto.mjs';

const dati = mkdtempSync(path.join(tmpdir(), 'merenvale-app-')), FOTO = process.argv[2] || path.join(dati, 'schermate'), BAT = `document.querySelector('.battaglia').battaglia`; mkdirSync(FOTO, { recursive: true }); riempi(dati); // lo scaricamento lo prova contenuti.mjs
const ambiente = { MERENVALE_APP_GITHUB: 'http://127.0.0.1:9' }, gioca = () => a.clicca('.gioca', 'Gioca'); // nessun GitHub: le prove non escono in rete
const foto = (a, n) => a.foto(path.join(FOTO, n + '.png'));
let a;
async function controlla(quando) { assert.deepEqual(a.errori, [], quando + ': errori in pagina'); const fuori = a.rete.filter((u) => !/^(http:\/\/(merenvale|ipc)\.localhost\/|data:|blob:)/.test(u)); assert.deepEqual(fuori, [], quando + ': richieste fuori dall’app'); assert(!a.rete.some((u) => /\/api\/|\/file\//.test(u)), quando + ': richieste allo Studio'); }

/* ---------- la battaglia ---------- */
const pronta = () => a.attendi(`(()=>{const b=document.querySelector('.battaglia')?.battaglia;return b&&!b.occupata&&!b.ciclo&&(b.mia||b.b.esito||b.tut)})()`, 'tocca al giocatore', 40000);
async function casella(x, y) { await a.js(`${BAT}.griglia.segui(${x},${y},.12)`); await pausa(40); const p = await a.js(`(()=>{const b=${BAT},r=b.tela.getBoundingClientRect(),[p,q]=b.griglia.schermo(${x}+.5,${y}+.5);return{x:r.x+p,y:r.y+q}})()`); await a.premi(p.x, p.y); }
async function turno() {
  await pronta(); const s = await a.js(`(()=>{const b=${BAT};if(b.b.esito)return{esito:b.b.esito};const u=b.u,lontano=(c,x,y)=>Math.max(Math.abs(c.x-x),Math.abs(c.y-y)),n=b.b.unita.filter(c=>c.lato==='n'&&c.pf>0&&b.b.ora[c.x+','+c.y]).sort((p,q)=>lontano(p,u.x,u.y)-lontano(q,u.x,u.y)),v=n.find(c=>b.valido(c));if(v&&u.az.azione)return{va:[v.x,v.y]};if(n[0]&&u.az.mov>0){const m=Object.entries(b.ant.raggi).filter(([,t])=>!t.pieno&&t.c).map(([k,t])=>{const[x,y]=k.split(',').map(Number);return{x,y,c:t.c,d:lontano(n[0],x,y)}}).sort((p,q)=>p.d-q.d||p.c-q.c)[0];if(m&&m.d<lontano(n[0],u.x,u.y))return{va:[m.x,m.y]}}return{}})()`);
  if (s.esito) return s.esito; if (s.va) await casella(...s.va); else await a.tasto('f'); await pausa(40); return null;
}
/** Avanza la storia finché `basta` è vero. */
async function avanti(basta, max = 200) {
  for (let i = 0; i < max; i++) {
    if (await basta()) return;
    const dove = await a.js(`document.body.dataset.passaggio?'passa':document.querySelector('#dado').open?'dado':document.querySelector('#conferma').open?'conferma':document.querySelector('#finestra').open?'finestra':document.querySelector('.battaglia')?'battaglia':document.querySelector('.comandi-confronto')?'confronto':document.querySelector('.scelte')?'scelte':'scena'`);
    if (dove === 'passa') await pausa(60); else if (dove === 'battaglia') return;
    else if (dove === 'dado') { await a.clicca('#dado button', 'Lancia'); await a.attendi(`document.querySelector('#dado .esito').textContent.trim()&&!document.querySelector('#dado button').disabled`, 'esito del dado'); await a.clicca('#dado button', 'Continua'); await a.attendi(`!document.querySelector('#dado').open`, 'il dado si chiude'); }
    else if (dove === 'conferma') await a.clicca('#conferma button:last-child'); else if (dove === 'finestra') await a.tasto('Escape'); else if (dove === 'confronto') await a.tasto('l');
    else if (dove === 'scelte') await a.js(`(document.querySelector('.scelte .prosegui')||document.querySelector('.scelta:not(.chiusa)'))?.click()`); else await a.tasto(' ');
    await pausa(120);
  }
  throw new Error('La storia non arriva dove deve.');
}
const partite = async () => (await a.motore({ op: 'elenco' })).partite, stato = async () => a.motore({ op: 'stato', partita: (await partite())[0].id });

/* ---------- porte e memoria ---------- */
const ps = (c) => execFileSync('powershell', ['-NoProfile', '-Command', c], { encoding: 'utf8' }).trim();
const FAMIGLIA = (pid) => `$t=Get-CimInstance Win32_Process;$l=@(${pid});do{$n=$l.Count;$l=@($l+($t|?{$l -contains $_.ParentProcessId}).ProcessId|sort -Unique)}while($l.Count -ne $n);`;
const porte = (pid) => ps(`${FAMIGLIA(pid)}(Get-NetTCPConnection -State Listen -EA SilentlyContinue|?{$l -contains $_.OwningProcess}).LocalPort`), memoria = (pid) => ps(`${FAMIGLIA(pid)}$g=Get-Process -Id $l -EA SilentlyContinue;'{0} processi, {1:n0} MB privati' -f $g.Count,(($g|measure PrivateMemorySize64 -Sum).Sum/1MB)`);

try {
  let t = Date.now(); a = await apri({ dati, ambiente }); await a.attendi(`document.querySelector('.gioca')`, 'launcher'); console.log(`primo avvio fino al launcher: ${Date.now() - t} ms`); await gioca(); await a.attendi(`document.querySelector('.voce')`, 'menu');
  assert(existsSync(path.join(dati, 'salvataggi', 'partite')), 'la cartella dei salvataggi'); await foto(a, '1-menu');
  const risposte = await a.js(`Promise.all(['capitolo1.json','storia/bibbia.txt','prove/storia-prova.json','voci/registro.json','salvataggi/','..%2fLa%20campana%20di%20Merenvale.exe'].map(f=>fetch('/avventura/'+f).then(r=>r.status)))`); assert.deepEqual(risposte, risposte.map(() => 404)); a.errori.length = 0;
  assert.match(await a.js(`window.__TAURI__.core.invoke('plugin:window|close').then(()=>'si',e=>String(e))`), /not allowed|not found/i, 'solo i nostri comandi'); a.errori.length = 0;
  // mentre WebView2 rifiuta una finestra nuova, le richieste in volo possono saltare il nostro protocollo e fallire: il gioco finestre non ne apre, e qui si prova a pagina ferma
  await a.quieta(); await controlla('menu'); await a.js(`void(location.href='https://example.com/')`); await pausa(500); assert.match(await a.js('location.href'), /merenvale\.localhost/, 'non si esce dal gioco'); assert.equal(await a.js(`window.open('https://example.com/')`), null); await pausa(300); assert.deepEqual(a.errori, [], 'i rifiuti non fanno cadere altro');
  a.rete.length = 0;

  // il ritratto su descrizione non c’è
  await a.clicca('.voce', 'Nuova partita'); await a.clicca('.proprio'); await a.clicca('.nuova button', 'Avanti'); await a.attendi(`document.querySelector('.creazione')`, 'creazione'); await a.clicca('label:has([name=razza][value=nano])'); await pausa(500); await foto(a, '2-creazione');
  assert(!await a.js(`document.querySelector('[data-k=disegna]')`)); await controlla('creazione');
  await a.js(`(localStorage['merenvale:preferenze']='{"guida":"vista"}',localStorage['merenvale:audio']=JSON.stringify({...JSON.parse(localStorage['merenvale:audio']||'{}'),avanti:false}),0)`); await a.manda('Page.reload'); await gioca(); await a.attendi(`document.querySelector('.voce')`, 'menu');

  await a.clicca('.voce', 'Nuova partita'); await a.clicca('.eroe', 'Sera'); await a.clicca('.nuova button', 'Comincia'); await a.attendi(`document.querySelector('.scena')`, 'prima scena'); await pausa(1200); await foto(a, '3-scena');
  await avanti(() => a.js(`!!document.querySelector('.battaglia')`)); await pronta(); await pausa(800); await foto(a, '4-fontana'); let s = await stato(); assert.equal(s.stato.battaglia.id, 'fontana');
  await a.js(`(document.querySelector('#velocita').value='veloce',document.querySelector('#velocita').dispatchEvent(new Event('change')))`); let esito = null; for (let i = 0; i < 200 && !esito; i++) esito = await turno(); assert(esito, 'lo scontro finisce'); console.log('fontana:', esito); await pausa(500); await foto(a, '5-esito');
  await a.clicca('.fine-scontro button', 'Continua'); await a.attendi(`!document.querySelector('.battaglia')`, 'lo scontro si chiude');
  await avanti(() => a.js(`!document.body.dataset.passaggio&&!!document.querySelector('.scelte .scelta')`)); await a.tasto('s'); await a.clicca('#finestra button', 'Nuovo salvataggio'); await a.attendi(`document.querySelector('.avviso')?.textContent.includes('salvata')`, 'salvata'); await foto(a, '6-salvataggi'); await a.tasto('Escape');
  s = await stato(); await controlla('partita'); console.log('memoria in gioco:', memoria(a.pid));

  await a.tasto('F11'); await pausa(700); const intero = await a.js('[innerWidth,innerHeight,screen.width,screen.height]'); assert.deepEqual(intero.slice(0, 2), intero.slice(2), 'F11'); await a.chiudi();
  assert.equal(readdirSync(path.join(dati, 'salvataggi', 'partite')).length, 1);

  t = Date.now(); a = await apri({ dati, ambiente }); await a.attendi(`document.querySelector('.gioca')`, 'launcher'); console.log(`secondo avvio fino al launcher: ${Date.now() - t} ms`); await gioca(); await a.attendi(`document.querySelector('.voce.pri')?.textContent.includes('Continua')`, 'Continua'); const poi = await a.js('[innerWidth,innerHeight,screen.width,screen.height]'); assert(poi[0] < poi[2] && poi[1] < poi[3], 'chiusa a schermo intero si riapre in finestra: ' + poi);
  await a.clicca('.voce', 'Continua'); await a.attendi(`document.querySelector('.scena')`, 'la scena'); await pausa(1200); await foto(a, '7-ripresa'); const r = await stato(); assert.deepEqual([r.stato.nodo, r.stato.passi, r.stato.gruppo], [s.stato.nodo, s.stato.passi, s.stato.gruppo]); await controlla('ripresa');
  // ucciso di colpo: il salvataggio resta buono
  await a.uccidi(); await pausa(1500); a = await apri({ dati, ambiente }); await gioca(); await a.attendi(`document.querySelector('.voce.pri')?.textContent.includes('Continua')`, 'Continua'); assert.equal((await partite()).length, 1);
  // un secondo avvio non apre niente
  const due = ps(`$env:MERENVALE_APP_DATI='${dati}';$env:MERENVALE_APP_GITHUB='http://127.0.0.1:9';$p=Start-Process '${process.env.MERENVALE_APP || EXE}' -PassThru;$p.WaitForExit(8000)`); assert.equal(due, 'True', 'il secondo programma esce'); await a.chiudi(); a = null;

  // senza il debug non ci sono porte in ascolto
  const senza = ps(`$env:MERENVALE_APP_DATI='${dati}';$env:MERENVALE_APP_GITHUB='http://127.0.0.1:9';$p=Start-Process '${process.env.MERENVALE_APP || EXE}' -PassThru;sleep 5;$p.Id`).split(/\s+/).pop(); assert.equal(porte(senza), '', 'nessuna porta in ascolto'); console.log('porte in ascolto: nessuna; memoria nel launcher:', memoria(senza)); ps(`(Get-Process -Id ${senza}).CloseMainWindow()`);
  console.log('Tutto bene. Dati:', dati, 'Schermate:', FOTO);
} catch (e) { console.log(e, a?.errori); if (a) { await foto(a, 'errore').catch(() => {}); await a.uccidi(); } console.log('Dati:', dati, 'Schermate:', FOTO); process.exit(1); }
process.exit(0);
