import { al, assert, attendi, clicca, finoA, fresca, js, pausa, pronta, riprendi, st, tasto } from './aiuti.mjs';
export default {
  async 'finale|livello, visione, epilogo'() {
    await riprendi('finale1', 'La Conca', fresca('finale1', { nodo: 'conca', percorso: ['conca'], visioni: [{ evento: 'fontana', prompt: 'x', riserva: 'conca' }] })); await attendi(`document.querySelector('.acqua')`, 'visione'); await attendi(`document.querySelector('.acqua.pronta')`, 'immagine pronta', 9000); await tasto('v'); await attendi(`document.querySelector('.quadro')`, 'album'); await pausa(400); await tasto('Escape');
    await finoA('.scelte'); await clicca('.scelta', 'Le prendo'); await finoA('.strade'); await clicca('.oggetto', 'Duello'); await clicca('#conferma button', 'Scelgo'); await finoA('.scelte'); assert.equal(st().gruppo[0].liv, 2); if (await js(`!!document.querySelector('.prosegui')`)) await clicca('.prosegui'); await finoA('.epilogo'); await clicca('.epilogo button', 'Torna al menu'); await attendi(`document.querySelector('.inizio')`, 'menu');
  },
};
