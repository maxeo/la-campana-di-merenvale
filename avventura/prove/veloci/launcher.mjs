// Il launcher del gioco per telefono e per computer, col programma finto: `stato` è ciò che risponde il comando `launcher`.
import { readdirSync, readFileSync } from 'node:fs';
import { assert, attendi, clicca, js, manda, pausa, riparti, tasto } from './aiuti.mjs';
const PESI = { immagini: 76e6, suoni: 14e6, voci: 314e6 }, gruppo = (nome, stato = 'pronti', x = {}) => ({ nome, obbligatorio: nome === 'immagini', stato, corso: '', fatti: 0, totale: PESI[nome], mancano: stato === 'pronti' ? 0 : PESI[nome], errore: null, ...x });
const gioco = (x = {}) => ({ versione: '0.1.3', deposito: 'github.com/prova/prova', stato: 'aggiornato', detto: 'Hai la versione più nuova.', installabile: true, rifiutato: false, fatti: 0, totale: 0, nuova: null, pubblicate: [], ...x });
const stato = (gruppi, lavora = false, g = gioco()) => ({ contenuti: { lavora, gruppi }, gioco: g, storia: { numero: 1, pronta: null, lavora: false, fatti: 0, totale: 0, detto: '' }, attivita: [{ id: 1, ora: 0, testo: 'Prova.', esito: 'bene' }] });
const TUTTO = [gruppo('immagini'), gruppo('suoni'), gruppo('voci')], RETE = 'Non riesco a scaricare. Controlla la connessione e riprova.';
/** Apre la pagina come dentro il programma. `chieste` raccoglie le azioni, `versi` le richieste di orientamento. */
async function con(s, telefono, prova) {
  const { identifier } = await manda('Page.addScriptToEvaluateOnNewDocument', { source: `window.STATO=${JSON.stringify(s)};window.chieste=[];window.versi=[];window.SchermoTelefono={orizzontale:(x)=>versi.push(x)};${telefono ? `Object.defineProperty(navigator,'userAgent',{configurable:true,value:'Android'});` : ''}window.__TAURI__={core:{invoke:async(c,d)=>{if(c!=='launcher')throw new Error('qui non si gioca');chieste.push(d.azione);return JSON.parse(JSON.stringify(window.STATO))}}}` });
  try { await js(`localStorage.removeItem('merenvale:launcher')`); await manda('Page.reload'); await attendi(`document.querySelector('.launcher .gioca')`, 'il launcher'); await prova(); } finally { await manda('Page.removeScriptToEvaluateOnNewDocument', { identifier }); await js(`Object.defineProperty(navigator,'userAgent',{configurable:true,value:'prova'}),0`); await riparti(); }
}
const cambia = async (s) => { await js(`(window.STATO=${JSON.stringify(s)},0)`); await pausa(600); };
const vede = () => js(`(()=>{const v=(q)=>{const e=document.querySelector(q);return e&&e.checkVisibility()?e.textContent:''};return{che:v('.momento strong'),numeri:v('.quanti'),poi:v('.momento p'),fai:v('.basso .scarica'),nuova:v('.basso .aggiorna'),gioca:!document.querySelector('.gioca').disabled}})()`);
export default {
  async 'launcher|telefono: scarica, arrivano le voci, tutto pronto'() {
    await con(stato([gruppo('immagini', 'assenti'), gruppo('suoni', 'assenti'), gruppo('voci', 'assenti')]), true, async () => {
      assert.deepEqual(await vede(), { che: 'Servono le immagini: 76 MB', numeri: '', poi: 'L’audio, 328 MB, si scarica dopo, mentre giochi.', fai: 'Scarica', nuova: '', gioca: false }); assert.equal(await js(`document.querySelectorAll('.carta-launcher').length`), 0, 'sul telefono niente schede');
      await js(`(window.STATO=${JSON.stringify(stato([gruppo('immagini', 'assenti', { corso: 'scarica', fatti: 32e6, mancano: 44e6 }), gruppo('suoni', 'assenti'), gruppo('voci', 'assenti')], true))},0)`); await clicca('.scarica'); assert((await js('chieste')).includes('scarica'));
      assert.deepEqual(await vede(), { che: 'Scarico le immagini', numeri: '32 MB di 404 MB', poi: 'Per giocare bastano le immagini, 76 MB.', fai: '', nuova: '', gioca: false }); assert.equal(await js(`!!document.querySelector('.quanti').closest('[role=status],[aria-live]')`), false, 'i numeri non si annunciano');
      await cambia(stato([TUTTO[0], gruppo('suoni', 'assenti', { corso: 'scarica', fatti: 4e6, mancano: 10e6 }), gruppo('voci', 'assenti', { corso: 'scarica', fatti: 116e6, mancano: 198e6 })], true)); assert.deepEqual(await vede(), { che: 'Scarico musica e voci', numeri: '196 MB di 404 MB', poi: 'Puoi già giocare: per ora niente musica, e legge la voce del dispositivo.', fai: '', nuova: '', gioca: true }); assert.equal(await js(`document.querySelectorAll('.launcher progress').length`), 1, 'una barra sola');
      await cambia(stato([TUTTO[0], gruppo('suoni', 'assenti', { errore: RETE }), gruppo('voci', 'assenti', { corso: 'scarica', fatti: 116e6, mancano: 198e6 })], true)); assert.deepEqual(await vede(), { che: 'Scarico le voci', numeri: '196 MB di 404 MB', poi: 'Musica ed effetti: ' + RETE, fai: 'Riprova', nuova: '', gioca: true });
      await cambia(stato([TUTTO[0], TUTTO[1], gruppo('voci', 'assenti', { corso: 'scarica', fatti: 120e6, mancano: 194e6 })], true)); assert.deepEqual(await vede(), { che: 'Scarico le voci', numeri: '210 MB di 404 MB', poi: 'Puoi già giocare: per ora legge la voce del dispositivo.', fai: '', nuova: '', gioca: true });
      assert.match(await js(`document.querySelector('.passo').textContent`), /\w/, 'racconta'); assert.equal(await js(`document.querySelectorAll('.avviso').length`), 0, 'niente avvisi sopra al titolo'); const piena = () => js(`+document.querySelector('.basso progress').value`), quasi = await piena(), fatto = stato(TUTTO); fatto.attivita.unshift({ id: 2, ora: 0, testo: 'Voci: tutto scaricato.', esito: 'bene' }); await cambia(fatto); assert.equal(await js(`document.querySelectorAll('.avviso').length`), 0, 'lo dice già la riga'); assert.equal((await vede()).gioca, true); assert(await piena() > quasi); await pausa(25000); assert.equal(await js(`document.querySelector('.passo').checkVisibility()||document.querySelector('.basso progress').checkVisibility()`), false, 'finito, svanisce'); assert.deepEqual(await vede(), { che: '', numeri: '', poi: '', fai: '', nuova: '', gioca: true }); assert.deepEqual(await js('versi'), [true]); await clicca('.gioca'); await pausa(50); assert.deepEqual(await js('versi'), [true, false], 'nel gioco lo schermo è libero');
    });
  },
  async 'launcher|telefono: errori, versione nuova, pagina dei dettagli'() {
    const V = { stato: 'nuova', detto: 'C’è la versione 0.1.4.', nuova: { versione: '0.1.4', data: '', note: '' } };
    await con(stato([gruppo('immagini', 'assenti', { errore: RETE }), gruppo('suoni', 'assenti'), gruppo('voci', 'assenti')]), true, async () => {
      let v = await vede(); assert.equal(v.poi, RETE); assert.equal(v.fai, 'Riprova'); assert.equal(v.gioca, false);
      await js(`(window.STATO=${JSON.stringify(stato(TUTTO, false, gioco(V)))},0)`); await clicca('.scarica'); v = await vede(); assert.deepEqual([v.che, v.nuova, v.gioca], ['C’è la versione 0.1.4', 'Aggiorna alla 0.1.4', true]); await clicca('.aggiorna'); assert.equal((await js('chieste')).at(-1), 'aggiorna_scarica');
      await clicca('.apri-dettagli'); assert.deepEqual(await js(`[...document.querySelectorAll('.carta-launcher>:first-child')].map(e=>e.textContent)`), ['Immagini e audio', 'Aggiornamenti', 'Attività', 'Progetto']); await clicca('.dettagli button', 'Controlla i file'); assert.equal((await js('chieste')).at(-1), 'verifica');
      assert.equal(await js('tastoIndietro()'), true); assert.equal(await js(`!!document.querySelector('.dettagli')||document.querySelector('.basso').inert`), false, 'indietro chiude la pagina'); assert.equal(await js('tastoIndietro()'), false, 'poi il gioco va dietro'); await clicca('.apri-dettagli'); await clicca('.torna'); await clicca('.apri-dettagli'); await tasto('Escape'); assert.equal(await js(`!!document.querySelector('.dettagli')`), false);
    });
  },
  async 'launcher|le copertine cambiano e si fermano'() {
    await con(stato(TUTTO), true, async () => {
      const su = () => js(`document.querySelector('.copertine img.su')?.src.split('/').pop()||''`), viste = []; await attendi(`document.querySelector('.copertine img.su')`, 'la prima'); for (let i = 0; i < 6; i++) { viste.push(await su()); await pausa(13100); } assert.equal(new Set(viste.slice(0, 5)).size, 5, 'tutte e cinque: ' + viste); assert(viste.every((x, i) => x !== viste[i - 1]), 'mai due volte di fila');
      await js(`(Object.defineProperty(document,'hidden',{configurable:true,value:true}),document.dispatchEvent(new Event('visibilitychange')),0)`); const ferma = await su(); await pausa(40000); assert.equal(await su(), ferma, 'ferma se non si vede'); await js(`(delete document.hidden,document.dispatchEvent(new Event('visibilitychange')),0)`); await pausa(13100); assert.notEqual(await su(), ferma, 'riparte');
    });
  },
  async 'launcher|computer: le schede restano in vista'() {
    await con(stato(TUTTO, false, gioco({ stato: 'fermo', detto: 'Non c’è rete: per ora non so se ci sono versioni nuove.' })), false, async () => { const v = await vede(); assert.equal(v.che, 'Tutto pronto'); assert.match(v.poi, /^Non c’è rete.*Puoi giocare lo stesso\.$/); assert.equal(v.gioca, true); assert.equal(await js(`document.querySelectorAll('.carta-launcher').length`), 4); assert.equal(await js(`document.querySelector('.launcher header p').textContent`), 'Versione 0.1.3'); });
  },
  /** Il foglio del launcher resta caricato anche in partita: una sua classe sciolta non deve chiamarsi come una del gioco («passo» rendeva invisibili le figure). */
  async 'launcher|le sue regole non toccano il gioco'() {
    const qui = new URL('../../', import.meta.url), leggi = (f) => readFileSync(new URL(f, qui), 'utf8'), nomi = new Set(), file = readdirSync(qui).filter((f) => /\.(js|css)$/.test(f) && !f.startsWith('launcher')).map((f) => [f, leggi(f)]);
    for (const m of leggi('launcher.css').replace(/\/\*[\s\S]*?\*\//g, '').matchAll(/([^{}]+)\{/g)) for (const s of m[1].split(',')) { const c = s.trim().match(/^\.([\w-]+)/); if (c) nomi.add(c[1]); }
    const doppi = [...nomi].flatMap((c) => { const k = `(?<![\\w-])${c}(?![\\w-])`, js = new RegExp(`class: ?['"\`(][^,}\\n]{0,80}${k}|(className|classList)[^;\\n]{0,40}['"\` ]${k}['"\` ]`), css = new RegExp(`\\.${k}`); return file.filter(([f, t]) => (f.endsWith('.css') ? css : js).test(t)).map(([f]) => `.${c} in ${f}`); });
    assert(nomi.size > 10); assert.deepEqual(doppi, []);
  },
};
