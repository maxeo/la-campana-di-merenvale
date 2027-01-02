import { al, apriCrea, assert, attendi, avantiCrea, clicca, comincia1, crea, daCapo, finoA, fresca, js, legge, misura, parte, partite, passato, pausa, riprendi, rispondi, scriviNome, segna, tasto, testo } from './aiuti.mjs';
export default {
  async 'allineamento|si sceglie con la fede e si ritrova nella scheda'() {
    await apriCrea(); await segna('razza', 'halfling'); await avantiCrea('classe'); await segna('classe', 'ladro'); await avantiCrea('caratteristiche'); await avantiCrea('fede');
    const scelto = () => js(`document.querySelector('[name=allineamento]:checked').value`), nove = `[...document.querySelectorAll('.nove label')]`; assert.equal(await js(nove + '.length'), 9); assert.equal(await scelto(), 'neutrale'); await legge(/cambierà con le tue scelte/);
    await segna('allineamento', 'caotico_buono'); await attendi(`document.querySelector('.frase-allineamento').textContent.includes('chi ha meno')`, 'la frase'); await misura(1440, 900); await pausa(150);
    await al('Classe', 'classe'); await segna('classe', 'bardo'); await avantiCrea('caratteristiche'); await avantiCrea('fede'); assert.equal(await scelto(), 'caotico_buono', 'resta cambiando classe'); await al('Background', 'background'); await segna('background', 'personalizzato'); await attendi(`document.querySelector('.del-passato')`, 'passato'); assert.equal(await js(nove + '.length'), 0, 'non sta più col background'); await segna('background', 'accolito'); await attendi(`!document.querySelector('.del-passato')`, 'accolito');
    await al('Riepilogo', 'riepilogo'); await segna('genere', 'f'); await scriviNome('Ada'); await legge(/Allineamento: caotico buono/); await clicca('.testa-riepilogo button', 'Scheda completa'); await attendi(`document.querySelector('.sk-animo')`, 'la griglia'); assert.match(await testo('.sk-chi'), /Allineamento: Caotico buono/); await clicca('#finestra .testa button', 'Chiudi').catch(() => tasto('Escape')); const io = await comincia1(); assert.equal(io.allineamento_iniziale, 'caotico_buono');
  },
  async 'allineamento|al massimo a un passo dal proprio dio'() {
    await partite.svuota(); await daCapo(); await apriCrea(); await segna('razza', 'umano'); await avantiCrea('classe'); await segna('classe', 'paladino'); await avantiCrea('caratteristiche'); await avantiCrea('fede');
    const stato = () => js(`[...document.querySelectorAll('[name=allineamento]')].filter(e=>!e.disabled).map(e=>(e.checked?'*':'')+e.value).join(' ')`), prega = async (d, atteso) => { await segna('divinita', d); await attendi(`document.querySelector('[name=divinita]:checked')?.value==='${d}'`, d); await pausa(250); assert.equal(await stato(), atteso, d); };
    await segna('allineamento', 'caotico_buono'); await pausa(200); await prega('drusco', 'legale_neutrale *legale_malvagio neutrale_malvagio'); await legge(/Drusco: legale malvagio\. Puoi distare al massimo un passo/);
    await segna('allineamento', 'legale_neutrale'); await pausa(200); await prega('fucina', 'legale_buono neutrale_buono *legale_neutrale'); await prega('malora', 'caotico_neutrale neutrale_malvagio *caotico_malvagio');
    // il limite vale solo per paladini e chierici
    await al('Classe', 'classe'); await segna('classe', 'ladro'); await al('Fede', 'fede'); await segna('allineamento', 'caotico_malvagio'); await pausa(200); await prega('fucina', 'legale_buono neutrale_buono caotico_buono legale_neutrale neutrale caotico_neutrale legale_malvagio neutrale_malvagio *caotico_malvagio'); assert(!(await testo('.allineamento-crea')).includes('al massimo'), 'nessun limite');
  },
  async 'allineamento|una scelta lo cambia: avviso, taccuino e scheda'() {
    const s = fresca('allin1', { nodo: 'mercato', percorso: ['mercato'], oggetti: ['pera'], allineamento: { legge: 3, bene: 3, id: 'legale_neutrale', contate: [] } });
    await riprendi('allin1', 'Mercato', s); await finoA('.scelta'); await tasto('g'); await attendi(`document.querySelector('.sk-animo')`, 'la scheda prima'); assert.match(await js(`document.querySelector('.sk-nove').getAttribute('aria-label')`), /Adesso: Legale neutrale\. Partenza: Legale buono\./); await tasto('Escape'); await attendi(`!document.querySelector('dialog[open]')`, 'la scheda chiusa');
    assert(!(await js(`document.body.innerText.includes('animo')`))); await js(`(window.visti=[],new MutationObserver(()=>{const t=document.body.textContent;if(t.includes('Il tuo allineamento è cambiato: Legale buono.'))visti.push(1)}).observe(document.body,{childList:true,subtree:true,characterData:true}),0)`); await rispondi('Regalo la pera'); await attendi('visti.length>0', 'l’avviso'); await pausa(400); 
    await tasto('g'); await attendi(`document.querySelector('.sk-animo')`, 'la scheda'); assert.match(await testo('.sk-chi'), /Allineamento: Legale buono/); assert.match(await testo('.sk-animo'), /È quello di partenza/); await js(`document.querySelector('.sk-animo').scrollIntoView({block:'center'})`); await tasto('Escape');
    await clicca('button', 'Taccuino'); await attendi(`document.querySelector('.appunto')`, 'taccuino'); assert.match(await testo('#finestra'), /Dopo le tue ultime scelte il tuo allineamento è Legale buono\./); await tasto('Escape');
  },
  async 'allineamento|la griglia dice dove si è e da dove si parte'() {
    await riprendi('allin2', 'Mercato', fresca('allin2', { nodo: 'mercato', percorso: ['mercato'], allineamento: { legge: -5, bene: 1, id: 'caotico_neutrale', contate: [] } })); await finoA('.scelta'); await tasto('g'); await attendi(`document.querySelector('.sk-animo')`, 'la scheda');
    assert.equal(await js(`[...document.querySelectorAll('.sk-nove i')].map(e=>e.className||'-').join(' ')`), 'da - - - - qui - - -'); await tasto('Escape');
  },
};
