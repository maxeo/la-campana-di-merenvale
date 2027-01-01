// La fede di paladini e chierici: l’avviso su una scelta che offende il dio, l’avviso grande quando cambia qualcosa, lo stato nella scheda. Le regole e i testi arrivano dal server (`vista.fede`, `opzioni[].colpa`): con un server di prima non c’è niente e non si vede niente.
import { el, suFede } from './griglia.js';
import { precetti, segnoDivinita } from './poteri.js';

const disegno = (classe, dentro) => { const s = el('span', { class: classe, 'aria-hidden': 'true' }); s.innerHTML = `<svg viewBox="0 0 24 24">${dentro}</svg>`; return s; };
/** Due forme diverse, oltre al colore: triangolo vuoto per la colpa lieve, ottagono pieno per quella grave. */
const PESI = { lieve: '<path class="bordo" d="M12 3.2 21.6 20H2.4z"/><path class="segno" d="M12 9.4v5M12 17.1v.2"/>', grave: '<path class="pieno" d="M8 2h8l6 6v8l-6 6H8l-6-6V8z"/><path class="segno" d="m8.4 8.4 7.2 7.2M15.6 8.4l-7.2 7.2"/>' };
/** Sotto il testo della scelta: quanto è grave, davanti a chi, e che cosa succede. */
export const avvisoColpa = (c) => c && el('span', { class: 'colpa ' + (c.peso === 'grave' ? 'grave' : 'lieve') }, disegno('segno-colpa', PESI[c.peso] || PESI.lieve), el('span', {}, el('b', {}, c.testo + '.'), ' ', c.poi));
/** Lo stesso, per la voce. */
export const dettaColpa = (c) => (c ? `${c.testo}. ${c.poi}` : null);

/* ---------- l’avviso grande ---------- */
const spento = (stato) => stato === 'disgrazia' || stato === 'rinuncia', qui = () => document.querySelector('.avviso-fede');
/** Fuori dalle scene l’avviso occupa una riga sua, e ciò che sta sotto si rimisura. */
const rimisura = () => dispatchEvent(new Event('resize'));
/** Toglie l’avviso. Vero se c’era. */
export function chiudiAvviso() { const a = qui(); if (!a) return false; const dentro = a.contains(document.activeElement); a.remove(); rimisura(); if (dentro) document.activeElement?.blur?.(); return true; }
/** Che cosa è successo alla fede in una mossa. Resta finché lo si chiude o si fa un’altra mossa; non ruba il fuoco. `scheda`: apre la scheda. */
export function avvisa(eventi, fede, scheda) {
  const l = eventi.filter((e) => e.t === 'fede' || e.t === 'riposo_ceduto'), f = l.filter((e) => e.t === 'fede').at(-1), r = l.find((e) => e.t === 'riposo_ceduto'); if (!l.length || !fede) return; chiudiAvviso();
  const giu = f ? f.simbolo === 'spento' : fede.simbolo.stato === 'spento';
  document.body.append(el('aside', { class: 'avviso-fede ' + (f ? f.stato : 'riposo'), role: 'status', 'aria-label': 'La tua fede' }, segnoDivinita(f?.dio || fede.divinita, giu ? 'senza-luce' : ''),
    el('div', { class: 'detto-fede' }, f && [el('h2', {}, f.titolo), el('p', {}, f.testo), f.stato !== 'grazia' && fede.spenti?.length > 0 && el('p', {}, el('b', {}, 'Poteri spenti: '), fede.spenti.map((x) => x.nome).join(', ') + '.')], r && [el('h2', {}, 'Riposo perduto'), el('p', {}, r.testo)], f && f.stato !== 'grazia' && el('button', { type: 'button', class: 'apri-fede', onclick: () => { chiudiAvviso(); scheda(); } }, 'Come rimediare')),
    el('button', { type: 'button', class: 'chiudi-fede', onclick: chiudiAvviso }, 'Chiudi ', el('kbd', {}, 'Esc')))); rimisura();
}

/* ---------- il ritratto ---------- */
/** Il simbolo sull’abito segue la partita: il dio di adesso, spento se lo è. Vale solo per i ritratti disegnati dal gioco. */
export function segui(fede, io) {
  const da = io?.ritratto; if (!fede || !/^\/aspetto\/[^.]+\.(paladino|chierico)\./.test(da || '')) return suFede(null);
  const pezzi = da.split('.').filter((x) => !x.startsWith('divinita_') && x !== 'simbolo_spento'); if (fede.divinita !== 'sole') pezzi.push('divinita_' + fede.divinita); if (fede.simbolo?.stato === 'spento') pezzi.push('simbolo_spento'); suFede({ da, a: pezzi.join('.') });
}

/* ---------- nella scheda ---------- */
/** Il motivo si scrive una volta sola quando è lo stesso per tutti. */
const poteriSpenti = (l) => { const motivi = Map.groupBy(l, (x) => x.perche); return el('div', { class: 'sk-spenti' }, el('h5', {}, 'Poteri spenti'), [...motivi].map(([perche, x]) => [el('ul', {}, x.map((v) => el('li', {}, v.nome))), el('p', { class: 'mut' }, perche)])); };
/** In grazia una riga che si apre; negli altri stati come si rimedia, passo per passo. */
export function cassaFede(f) {
  const giu = spento(f.stato), suoi = f.stato === 'rinuncia' ? f.nuovo && precetti(f.nuovo.precetti, `Che cosa ti chiede ${f.nuovo.nome}`) : precetti(f.precetti), segno = segnoDivinita(f.divinita, giu ? 'senza-luce' : '');
  if (f.stato === 'grazia') return el('section', { class: 'sk-cassa sk-fede grazia' }, el('details', {}, el('summary', {}, segno, el('span', {}, el('b', {}, f.titolo), ' ', el('small', {}, f.testo))), suoi));
  const ora = f.passi.findIndex((p) => !p.fatto);
  return el('section', { class: 'sk-cassa sk-fede ' + f.stato }, el('div', { class: 'sk-stato-fede' }, segno, el('div', {}, el('h4', {}, f.titolo), el('p', {}, f.testo), el('small', {}, `${f.nome}. Simbolo: ${f.simbolo.parola}, ${f.simbolo.stato}.`))),
    el('div', { class: 'sk-rimedio' }, el('h5', {}, f.stato === 'rinuncia' ? 'Verso il nuovo voto' : 'Come rimediare'), el('ol', {}, f.passi.map((p, i) => el('li', { class: p.fatto ? 'fatto' : i === ora ? 'ora' : '' }, el('i', { 'aria-hidden': 'true' }, p.fatto ? '✓' : String(i + 1)), el('span', {}, p.fatto ? el('span', { class: 'nascosto' }, 'Fatto: ') : i === ora && el('b', {}, 'Prossimo passo'), p.testo)))), f.dove && el('p', { class: 'sk-dove' }, el('b', {}, 'Dove: '), f.dove), f.riposo_ceduto && el('p', { class: 'sk-dove' }, el('b', {}, 'Riposo: '), 'hai rinunciato al prossimo riposo lungo.'), f.altra_strada && el('p', { class: 'sk-altra' }, el('b', {}, 'Un’altra strada: '), f.altra_strada)),
    el('div', { class: 'sk-lato' }, f.spenti.length > 0 && poteriSpenti(f.spenti), suoi));
}
