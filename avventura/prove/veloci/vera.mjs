import { PERSONAGGI, assert, attendi, avanti, capitolo, clicca, combatti, dado, js, nuovaPartita, partite, pausa, readFileSync, riprendi, scontro, seme, storia, tasto, testo, vera } from './aiuti.mjs';
export default {
  async 'vera|la storia vera'() {
    const vera = JSON.parse(readFileSync(capitolo, 'utf8')), stato = (id, nodo, altro = {}) => ({ ...nuovaPartita(vera, { protagonista: 'sera', modo: 'normale', seme: 7, id }), nodo, percorso: [nodo], ...altro });
    // la pagina col testo più lungo e quella con più risposte
    const nodi = Object.entries(vera.nodi), peso = (n) => Math.max(0, ...n.blocchi.map((b, i) => (i === n.blocchi.length - 1 && n.opzioni.length ? 400 : 0) + b.testo.length)), lungo = [...nodi].sort((a, b) => peso(b[1]) - peso(a[1]))[0][0], scelte = [...nodi].sort((a, b) => b[1].opzioni.length - a[1].opzioni.length)[0][0];
    for (const [i, nodo] of [scelte, lungo].entries()) { await riprendi('vera' + i, 'Prova', stato('vera' + i, nodo, { gruppo: [PERSONAGGI.sera(), PERSONAGGI.fenwald(), PERSONAGGI.hilde(), PERSONAGGI.pizzik()] })); await attendi(`document.querySelector('.scena')`, nodo); for (let k = 0; k < 15 && !(await js(`!!document.querySelector('.scelte,.battaglia,.comandi-confronto,.strade')`)); k++) await avanti(); }
    // un salvataggio di un’altra versione: avviso, e niente scritture finché non si muove
    const vecchio = { ...nuovaPartita(vera, { protagonista: 'sera', modo: 'senza_ritorno', seme: 7, id: 'vecchia' }), storia: 'altra', nodo: 'nodo_sparito' }; await riprendi('vecchia', 'Vecchia', vecchio); await attendi(`document.querySelector('#avvisi').textContent.includes('aggiornata')`, 'avviso di allinea'); assert.equal(partite.get('vecchia').nodo, 'nodo_sparito', 'non deve salvare subito');
    // una partita vera, giocata a caso
    const visti = new Set(), t0 = Date.now(); let scontri = 0, prove = 0; while (Date.now() - t0 < 22000) {
      const dove = await js(`document.querySelector('#dado').open?'dado':document.querySelector('#conferma').open?'conferma':document.querySelector('#finestra').open?'finestra':document.querySelector('.battaglia')?'battaglia':document.querySelector('.epilogo')?'fine':document.querySelector('.strade')?'livello':document.querySelector('.comandi-confronto')?'confronto':document.querySelector('.scelte')?'scelte':'scena'`), ora = partite.get('vecchia'); visti.add(ora.nodo);
      if (dove === 'fine') break; if (dove === 'dado') { await dado(); prove++; } else if (dove === 'finestra') await tasto('Escape'); else if (dove === 'conferma') await clicca('#conferma button:last-child');
      else if (dove === 'battaglia') { scontri++; await combatti(60); await clicca('.fine-scontro button', 'Continua'); await attendi(`!document.querySelector('.battaglia')`, 'fine dello scontro'); } else if (dove === 'livello') await clicca('.strade .oggetto');
      else if (dove === 'confronto') { await tasto(Math.random() < .6 ? 'i' : 'l'); await pausa(200); } else if (dove === 'scelte') { const i = Math.random(); await js(`(()=>{const l=[...document.querySelectorAll('.scelta:not(.chiusa)')];l[Math.floor(${i}*l.length)]?.click();return !!l.length})()`) || await attendi(`!document.querySelector('.scelte')||document.querySelector('.scelta:not(.chiusa)')`, 'una risposta aperta'); await pausa(150); } else await avanti();
    } assert(visti.size > 5, 'scene viste: ' + visti.size); return `scene visitate ${visti.size}, scontri ${scontri}, prove col dado ${prove}`;
  },
};
