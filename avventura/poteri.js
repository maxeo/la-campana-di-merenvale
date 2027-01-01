// I poteri come li legge chi gioca, uguali nella creazione e nella scheda. Quali sono e a che gruppo appartengono lo dice il server.
import { el } from './griglia.js';

const TIPI = { azione: 'Azione', bonus: 'Azione bonus', reazione: 'Reazione', passivo: 'Sempre attivo', fuori: 'Fuori dal combattimento', libero: 'Nel tuo turno, senza spendere azioni' };
const GRUPPI = { classe: 'Dalla classe', sottoclasse: 'Dalla sottoclasse', suppliche: 'Suppliche occulte', divinita: 'La tua divinità', razza: 'Dalla razza', background: 'Dal background' };
/** Di che genere è un privilegio del background. */
export const TIPI_PRIVILEGIO = { occhio: 'Noti di più', parola: 'Ti ascoltano', mestiere: 'Sai come si fa' };
const RICARICA = { breve: 'riposo breve', lungo: 'riposo lungo' };

/** Quanti usi restano: pallini, o un numero se sono tanti. `p`: la scheda, se c’è. */
function usi(v, p) {
  const max = p?.pieno?.ris?.[v.risorsa] ?? p?.ris?.[v.risorsa], quando = RICARICA[v.ricarica];
  if (!v.risorsa || !p) return (v.usi || quando) && el('span', { class: 'usi' }, v.usi || `Torna col ${quando}`);
  if (max === undefined) return null; const ora = p.ris?.[v.risorsa] ?? 0;
  return [max <= 6 && v.risorsa !== 'mani' && el('span', { class: 'pallini', 'aria-hidden': 'true' }, Array.from({ length: max }, (_, i) => el('i', { class: i < ora ? 'pieno' : '' }))), el('span', { class: 'usi' }, `${ora} ${v.risorsa === 'mani' ? 'punti ' : ''}su ${max}${quando ? ', ' + quando : ''}`)];
}
/** Un potere. I privilegi del background dicono di che genere sono e dove servono. */
export const potere = (v, p = null, segno = null) => el('li', { class: 'potere' + (v.privilegio ? ' privilegio' : '') + (v.spento ? ' senza-luce' : '') }, segno, el('div', { class: 'cap' }, el('b', {}, v.nome), v.privilegio ? tipoPrivilegio(v.privilegio) : v.tipo && el('span', { class: 'tipo t-' + v.tipo }, TIPI[v.tipo] || v.tipo), v.spento ? el('span', { class: 'fuori-uso' }, v.spento.in_parte ? 'Funziona a metà' : 'Spento') : usi(v, p)), v.testo && el('p', {}, v.testo), v.spento && el('p', { class: 'perche' }, v.spento.perche), v.privilegio && doveServe(v.dove));
export const tipoPrivilegio = (t) => el('span', { class: 'tipo t-' + t }, TIPI_PRIVILEGIO[t] || t);
export const doveServe = (l) => l?.length > 0 && el('div', { class: 'dove-serve' }, el('b', {}, 'Dove serve'), el('ul', {}, l.map((x) => el('li', {}, x))));
export const elencoPoteri = (l, p = null) => el('ul', { class: 'poteri' }, l.map((v) => potere(v, p)));
/** Il disegno di una divinità: a colori, o inciso per il medaglione. Solo qui si decide dove sta il file. */
export const disegnoDivinita = (id, medaglia = false) => `./img/aspetto/divinita/${id}${medaglia ? '-medaglia' : ''}.webp`;
/** Il simbolo di una divinità, quello che sta sull’abito. */
export const segnoDivinita = (id, classe = '') => el('span', { class: 'ico divina ' + classe, 'aria-hidden': 'true', style: `background-image:url("${disegnoDivinita(id)}")` });
/** Ciò che i manuali dicono di una divinità: sono informazioni, non cambiano nessuna regola. */
export const datiDivinita = (d) => el('dl', { class: 'dati-dio' }, [['Pantheon', d.pantheon], ['Allineamento', d.allineamento], ['Domini', d.domini?.join(', ')], ['Arma', d.arma]].filter(([, v]) => v).map(([k, v]) => el('div', {}, el('dt', {}, k), el('dd', {}, v))));
/** I tre precetti di una divinità, dovunque si leggano. */
export const precetti = (l, titolo = 'Che cosa ti chiede') => l?.length > 0 && el('div', { class: 'sk-precetti' }, el('h5', {}, titolo), el('ul', { class: 'precetti' }, l.map((t) => el('li', {}, t))));
/** I gruppi di una scheda, nell’ordine del server. `lista`: come si disegnano i poteri di un gruppo. */
export const gruppiPoteri = (p, lista = elencoPoteri) => (p.poteri || []).filter((g) => g.poteri.length || ['background', 'divinita'].includes(g.gruppo)).map((g) => el('section', { class: 'gruppo-poteri', 'data-gruppo': g.gruppo }, el('h4', {}, [GRUPPI[g.gruppo] || g.gruppo, g.nome].filter(Boolean).join(': ')), g.poteri.length > 0 && lista(g.poteri, p), g.gruppo === 'divinita' && el('ul', { class: 'poteri tessere' }, potere({ nome: g.fede, testo: g.testo }, p, segnoDivinita(g.id, 'sk-ic'))), g.gruppo === 'divinita' && datiDivinita(g), precetti(g.precetti),
  g.strumenti?.length > 0 && el('p', {}, el('b', {}, 'Strumenti: '), g.strumenti.join(', ')), g.lingue?.length > 0 && el('p', {}, el('b', {}, 'Lingue: '), g.lingue.join(', ')), g.gruppo === 'background' && g.testo && el('details', { class: 'passato' }, el('summary', {}, 'Il tuo passato'), el('p', {}, g.testo))));
