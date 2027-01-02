import { al, apriCrea, assert, attendi, avantiCrea, clicca, fontana, interaPartita, js, pausa, scriviNome, segna, st, testo } from './aiuti.mjs';
const INTERE = ['commilitone', 'carico']; // una partita senza magie e una con
export default {
  async 'inizi|ogni background col suo inizio nuovo per primo'() {
    await apriCrea(); await segna('razza', 'mezzelfo'); await avantiCrea('classe'); await segna('classe', 'druido'); await avantiCrea('background');
    for (const [k, attesi] of Object.entries({ campanaro: ['campana', 'fede_neutra', 'fenwald'], gente_rete: ['rete', 'pizzik'], mani_corsia: ['corsia', 'fede_neutra'], minatore_pietragrigia: ['miniera', 'pizzik'], imbiancatetti: ['tetti', 'pizzik'], garante_carovane: ['carico', 'pizzik'], soldato: ['commilitone', 'fede_neutra', 'pizzik'] })) {
      await al('Background', 'background'); await segna('background', k); await al('Riepilogo', 'riepilogo'); await attendi(`document.querySelectorAll('[name=inizio]').length===${attesi.length}`, 'inizi di ' + k); assert.deepEqual(await js(`[...document.querySelectorAll('[name=inizio]')].map(e=>e.value)`), attesi, k); assert.equal(await js(`document.querySelector('[name=inizio]:checked')?.value`), attesi[0], k);
      assert(await js(`[...document.querySelectorAll('.inizi label span')].every(e=>e.textContent.length>30)`), k + ': ogni inizio ha il suo testo');
    }
 await segna('inizio', 'pizzik'); await segna('genere', 'f'); await scriviNome('Mirta'); assert.equal(await js(`document.querySelector('[name=inizio]:checked').value`), 'pizzik', 'quello scelto resta'); await segna('inizio', 'commilitone'); await attendi(`document.querySelector('.motivo').hidden`, 'pronta');
    await clicca('.creazione footer button', 'Comincia'); await attendi(`document.querySelector('.scena')`, 'prima scena'); await pausa(200); assert.deepEqual([st().nodo, st().protagonista, st().gruppo[0].background.id], ['inizio_commilitone', 'commilitone', 'soldato']);
  },
  ...Object.fromEntries([['inizi', 'commilitone', 'soldato', 'guerriero'], ['inizi2', 'campana', 'campanaro', 'bardo'], ['inizi2', 'rete', 'gente_rete', 'ranger'], ['inizi3', 'corsia', 'mani_corsia', 'chierico'], ['inizi3', 'miniera', 'minatore_pietragrigia', 'barbaro'], ['inizi4', 'tetti', 'imbiancatetti', 'ladro'], ['inizi4', 'carico', 'garante_carovane', 'mago']].map(([g, ruolo, bg, classe]) => [`${g}|${ruolo}: ${classe}, dal primo nodo ${INTERE.includes(ruolo) ? 'all’epilogo' : 'alla fontana'}`, () => interaPartita(ruolo, bg, classe, INTERE.includes(ruolo))])),
};
