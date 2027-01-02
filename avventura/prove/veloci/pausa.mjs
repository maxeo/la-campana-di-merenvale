import { assert, attendi, clicca, finoA, fresca, js, misura, pausa, riprendi, tasto } from './aiuti.mjs';
export default {
  async 'pausa|ogni voce ha la sua pagina, si torna indietro e si salva'() {
    await riprendi('pausa1', 'Mercato', fresca('pausa1')); await finoA('.scelte');
    for (const [w, h, nome] of [[360, 640, 'piccolo'], [390, 780, 'telefono'], [780, 360, 'sdraiato'], [1440, 900, 'computer']]) {
      await misura(w, h); await tasto('Escape'); await attendi(`document.querySelector('.menu-pausa .salva')`, 'menu'); await pausa(200); 
      for (const v of w < 1000 ? ['Salvataggi', 'Gruppo', 'Taccuino', 'Visioni', 'Difficoltà', 'Opzioni'] : ['Salvataggi', 'Difficoltà', 'Opzioni']) { await clicca('.menu-pausa button', v); await attendi(`document.querySelector('#finestra .indietro')`, v); if (v === 'Opzioni') for (const x of ['Audio', 'Testo', 'Battaglia', w < 1000 ? 'Schermo' : 'Tastiera']) { await clicca('.menu-pausa button', x); await attendi(`!document.querySelector('.menu-pausa')&&document.querySelector('#finestra .indietro')`, x); await clicca('#finestra .indietro', 'Indietro'); await attendi(`document.querySelector('#titolo-finestra').textContent==='Opzioni'`, 'di nuovo le opzioni'); }
        await clicca('#finestra .indietro', 'Indietro'); await attendi(`document.querySelector('.menu-pausa .salva')`, 'di nuovo il menu'); }
      await tasto('Escape');
    }
    await tasto('Escape'); await clicca('.menu-pausa .salva', 'Salva'); await attendi(`document.querySelector('.salva').textContent.includes('Partita salvata')`, 'salvata'); assert(await js(`document.querySelector('.salva').disabled`), 'un salvataggio per volta'); 
    await clicca('#finestra button', 'Riprendi'); assert(!(await js(`document.querySelector('#finestra').open`))); await tasto('s'); await attendi(`document.querySelectorAll('.posto').length===1`, 'nell’elenco'); assert(!(await js(`!!document.querySelector('#finestra .indietro')`)), 'fuori dal menu niente «Indietro»'); await tasto('Escape');
  },
};
