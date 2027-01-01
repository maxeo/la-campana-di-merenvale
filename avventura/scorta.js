// I file tenuti in anticipo: pochi prima di cominciare, con una barra; gli altri mentre si gioca, solo se il gioco arriva dalla rete. Li conserva il browser, che poi chiede al server soltanto se sono cambiati.
import { el } from './griglia.js';
import { APP } from './programma.js';

const PRIMA = ['img/elenco.json', 'img/piazza.jpg', 'suoni/suoni.json'], ATTESA = 8000, SUBITO = 350, INSIEME = 2;
const modello = document.querySelector('.attesa');
/** La campana che dondola mentre si aspetta: il disegno sta in index.html, così si vede prima di ogni altra cosa. */
export const campana = () => modello?.cloneNode(true) ?? el('p', { class: 'attesa' }, 'Un momento…');
const pausa = (ms) => new Promise((ok) => setTimeout(ok, ms)), qui = ['127.0.0.1', 'localhost'].includes(location.hostname);
const scarica = (f, priority) => fetch('./' + f, { priority }).then((r) => (r.ok ? r.blob() : null)).catch(() => null);

/** Il necessario per cominciare. La barra si vede solo se ci vuole tempo, e dopo un po’ si entra comunque. */
export async function iniziale(dove) {
  const barra = el('progress', { max: PRIMA.length, value: 0, 'aria-label': 'Caricamento' }), mostra = setTimeout(() => dove.replaceChildren(el('div', { class: 'inizio carica' }, campana(), el('h1', {}, 'La campana di Merenvale'), barra)), SUBITO);
  await Promise.race([Promise.all(PRIMA.map((f) => scarica(f, 'high').then(() => { barra.value++; }))), pausa(ATTESA)]); clearTimeout(mostra);
}
/** Tutto ciò che può servire più avanti, un poco per volta: luoghi, figure, suoni di fondo, musica. */
export async function resto() {
  if (APP || qui || navigator.connection?.saveData) return; await pausa(4000); const leggi = (f) => fetch('./' + f).then((r) => (r.ok ? r.json() : null)).catch(() => null), [disegni, suoni] = await Promise.all([leggi('img/elenco.json'), leggi('suoni/suoni.json')]);
  const ci = new Set(disegni || []), coda = [...ci].filter((f) => !(f.endsWith('.avif') && ci.has(`sagome/${f}`))).sort((a, b) => b.endsWith('.jpg') - a.endsWith('.jpg')).map((f) => 'img/' + f); // prima i luoghi: sono i più grandi e si vedono subito
  coda.push(...[...Object.values(suoni?.fondi || {}), ...Object.values(suoni?.musica || {})].map((x) => x?.file).filter(Boolean).map((f) => 'suoni/' + f));
  await Promise.all(Array.from({ length: INSIEME }, async () => { while (coda.length) { await scarica(coda.shift(), 'low'); await pausa(30); } }));
}
