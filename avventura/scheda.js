// La scheda del personaggio: chi è, i numeri per combattere, che cosa porta, incantesimi, abilità, poteri. Ogni numero e ogni voce che lo compone arriva dal server (`p.foglio`): qui non si calcola niente.
import { STREMO, barraPf, el, faccia, immagine, iniziale, statoDi, volto } from './griglia.js';
import { gruppiPoteri, segnoDivinita } from './poteri.js';
import * as ponte from './ponte.js';
import { cassaFede } from './fede.js';
import { chiPorta, portati } from './capitolo.js';
import { PRESTITI } from './cose-capitoli.js';

const segno = (n) => (n >= 0 ? '+' : '−') + Math.abs(n), metri = (c) => String(c * 1.5).replace('.', ',') + ' m', bottone = (testo, onclick, classe = '', altro = {}) => el('button', { type: 'button', class: classe, onclick, ...altro }, testo);
const FINO = { scena: 'fino alla prossima scena', luogo: 'finché restate in questo luogo', riposo_breve: 'fino al prossimo riposo', riposo_lungo: 'fino al riposo lungo', sempre: 'finché non lo lasci andare' };
const DANNI = { necrotico: 'necrotici', psichico: 'psichici', radioso: 'radiosi' }, TEMPI = { azione: 'Azione', bonus: 'Azione bonus', reazione: 'Reazione' };

/* ---------- icone ---------- */
/** I segni della scheda: il disegno suo in img/scheda/ non c’è ancora, e intanto se ne usa uno del gioco. */
const SEGNI = { ca: 'scudo_fede', iniziativa: 'rapido', velocita: 'movimento', competenza: 'impeto', passiva: 'sveglia', buio: 'luce', scudo_braccio: 'scudo_fede', cotta_maglia: 'armatura_magica', armatura_leggera: 'armatura_magica', pozioni: 'pozione', attacco: 'morso', spada_lunga_duello: 'spada_lunga', pugnale_lanciato: 'lancia' };
const POTERI = {
  'Ispirazione eroica': 'eroismo',
  'Resistenza celestiale': 'favore_divino', 'Discendenza draconica': 'soffio', 'Arma a soffio': 'soffio', 'Sensi acuti': 'sveglia', 'Retaggio fatato': 'sonno', 'Astuzia gnomesca': 'scudo', 'Fuga agile': 'disimpegno', 'Furia dei piccoli': 'furia', Versatile: 'guida', Minaccioso: 'intimorire_infernale', 'Resilienza nanica': 'pozione', 'Robustezza nanica': 'resistenza', 'Passo pesante': 'movimento', 'Armatura troppo pesante': 'movimento', 'Resistenza infernale': 'mani_brucianti', 'Scurovisione': 'luce',
  Ira: 'ira', 'Difesa senza armatura': 'schiva', 'Attacco irruento': 'irruento', Frenesia: 'frenesia', Risacca: 'risacca', 'Percezione del pericolo': 'sveglia', 'Ispirazione bardica': 'ispira', Factotum: 'ispirazione', 'Canto di riposo': 'ispirazione', 'Parole taglienti': 'parole_taglienti', 'Voce altrove': 'voce_altrove', 'Dominio della Vita': 'salvare_morenti', 'Dominio della Fornace': 'fiamma_sacra', 'Recuperare energie': 'vento', 'Azione impetuosa': 'impeto', 'Stile di difesa': 'scudo_fede', 'Stile Difesa': 'scudo_fede', 'Stile Duello': 'spada_lunga', 'Stile Tiro': 'arco_lungo', 'Stile Due armi': 'seconda_mano', 'Attacco furtivo': 'nascondi', 'Azione scaltra': 'scatto', Maestria: 'usa', 'Recupero arcano': 'scritto_illusorio', 'Tradizione dell’Invocazione': 'palla_fuoco', 'Tradizione della Divinazione': 'identificare', 'Imposizione delle mani': 'mani', 'Punizione divina': 'punisci',
  'Arti marziali': 'arti', Ki: 'arti', 'Raffica di colpi': 'raffica', 'Difesa paziente': 'paziente', 'Passo del vento': 'passo_vento', 'Movimento senza armatura': 'scatto', 'Colpo stordente': 'colpo_stordente', 'Tecnica della mano aperta': 'raffica_spinge', 'Fiato condiviso': 'fiato_condiviso', 'Esploratore nato': 'guida', 'Due spade corte': 'seconda_mano', 'Sterminatore di colossi': 'sterminatore', 'Devastatore dell’orda': 'devastatore', 'Passo falso': 'passo_falso', 'Forma selvatica': 'forma_lupo', Polla: 'polla', 'Recupero naturale': 'artificio_druidico',
  'Magia del patto': 'conto_aperto', Incantesimi: 'prestidigitazione', 'Benedizione dell’oscuro': 'benedizione_oscuro', 'Conto aperto': 'conto_aperto', 'Voce nel pozzo': 'creare_distruggere_acqua', 'Deflagrazione agonizzante': 'deflagrazione_occulta', 'Deflagrazione respingente': 'deflagrazione_respingente', 'Armatura delle ombre': 'armatura_magica', 'Vigore immondo': 'vita_falsata', 'Influenza seducente': 'charme_persone', 'Vista dell’occulto': 'individuazione_magico', 'Resilienza draconica': 'soffio', 'Voce di bronzo': 'voce_bronzo', Rimbombo: 'rimbombo', 'Critico migliorato': 'spada_lunga', 'Mani veloci': 'usa', 'Incanalare divinità': 'favore_divino', 'Incantesimi del giuramento': 'santuario', 'Deviare proiettili': 'arti', 'Patto della Lama': 'spada_lunga', 'Patto del Tomo': 'scritto_illusorio', 'Patto della Catena': 'trova_famiglio', 'Fonte di magia': 'fonte', 'Incantesimo rapido': 'rapido', 'Incantesimo potenziato': 'potenziato', 'Incantesimo preciso': 'preciso', 'Incantesimo distante': 'distante',
};
const disegno = ([f, ...altri], poi) => { if (f) immagine(f + '.webp').p.then((i) => (i ? poi(i) : disegno(altri, poi))); };
/** Un disegno quadrato; se manca resta l’iniziale, o niente con `muta`. `file`: quelli da provare, nell’ordine. */
function icona(file, nome, classe = '', muta = false) { const e = el('span', { class: 'sk-ic ' + classe, 'aria-hidden': 'true', hidden: muta }, muta ? '' : iniziale(nome)); disegno([file].flat().filter(Boolean), (i) => { e.textContent = ''; e.hidden = false; e.classList.add('piena'); e.style.backgroundImage = `url("${i.src}")`; }); return e; }
const azione = (k, nome, classe) => icona(SEGNI[k] ? 'azioni/' + SEGNI[k] : ['azioni/' + k, PRESTITI[k] && 'azioni/' + PRESTITI[k]], nome, classe), iconaPotere = (nome, id) => icona([id && (id.includes('/') ? id : 'tratti/' + id), 'azioni/' + (POTERI[nome] || (/^Sangue di drago/.test(nome) ? 'soffio' : 'guida'))], nome);

/* ---------- i conti in parole ---------- */
const CAR = ['Forza', 'Destrezza', 'Costituzione', 'Intelligenza', 'Saggezza', 'Carisma'], piccolo = (t) => (CAR.includes(t) ? t : t[0].toLowerCase() + t.slice(1));
/** «13 armatura magica + 2 Destrezza» */
const somma = (l) => l.map((v, i) => `${i ? (String(v.n)[0] === '-' ? ' − ' : ' + ') : ''}${String(v.n).replace(/^-/, i ? '' : '−')} ${piccolo(v.nome)}`).join('');
/** «+2 Destrezza, +2 competenza» */
const aggiunte = (l) => l.map((v) => `${segno(v.n)} ${piccolo(v.nome)}`).join(', ') || 'nessun bonus';
const pallini = (ora, tot, classe = '') => el('span', { class: 'sk-pallini ' + classe, 'aria-hidden': 'true' }, Array.from({ length: tot }, (_, i) => el('i', { class: i < ora ? 'pieno' : '' })));
const titolo = (t, ...altro) => el('div', { class: 'sk-titolo' }, el('h4', {}, t), altro);
const cassa = (classe, ...dentro) => el('section', { class: 'sk-cassa ' + classe }, dentro);

/** Una fila di linguette: frecce, Inizio e Fine come in ogni programma. `voci`: [chiave, contenuto]. */
export function linguette(voci, attiva, cambia, attr) {
  const l = voci.map(([k, t]) => bottone(t, () => { segna(k); cambia(k); }, '', { role: 'tab', 'data-tab': k })), segna = (k) => l.forEach((b) => { const si = b.dataset.tab === k; b.className = si ? 'on' : ''; b.setAttribute('aria-selected', String(si)); b.tabIndex = si ? 0 : -1; }); segna(attiva);
  return el('div', { role: 'tablist', ...attr, onkeydown: (e) => { const i = l.indexOf(document.activeElement), n = { ArrowRight: i + 1, ArrowLeft: i - 1, Home: 0, End: l.length - 1 }[e.key]; if (i < 0 || n === undefined) return; e.preventDefault(); e.stopPropagation(); const b = l[(n + l.length) % l.length]; b.focus(); b.click(); } }, l);
}

/* ---------- la testata ---------- */
/** Gli incantesimi che durano ancora su chi si guarda o lanciati da lui, e le bacche del gruppo. */
function incantiAttivi(id, q) {
  const g = q.magie; if (!g) return null; const nome = (i) => q.gruppo.find((p) => p.id === i)?.nome || i, l = g.attive.filter((a) => a.di === id || a.su.includes(id)), feriti = g.bacche ? q.gruppo.filter((p) => p.pf < p.pfMax) : []; if (!l.length && !g.bacche) return null;
  return el('ul', { class: 'incanti', 'aria-label': 'Incantesimi attivi' }, l.map((a) => el('li', {}, azione(a.id, ponte.magia(a.id).nome), el('span', {}, el('b', {}, ponte.magia(a.id).nome), ` di ${nome(a.di)}${a.su.some((x) => x !== a.di) ? ' su ' + a.su.map(nome).join(', ') : ''}, ${FINO[a.fino]}${a.conc ? ' (concentrazione)' : ''}`), bottone('Lascia finire', () => q.muovi({ t: 'smetti', id: a.id }, id), 'piano', { 'aria-label': 'Lascia finire: ' + ponte.magia(a.id).nome }))),
    g.bacche > 0 && el('li', {}, azione('bacca', 'Bacche'), el('span', {}, el('b', {}, `${g.bacche} ${g.bacche === 1 ? 'bacca benefica' : 'bacche benefiche'}`), ': ognuna ridà 1 punto ferita'), feriti.map((p) => bottone(`A ${p.nome}`, () => q.muovi({ t: 'bacca', a: p.id }, id), 'piano'))));
}
/** La fede è di chi gioca: i compagni non ce l’hanno. */
const suaFede = (p, q) => (q.fede && p.id === q.io ? q.fede : null);
function testata(p, q) {
  const F = p.foglio, gruppo = (k) => p.poteri?.find((g) => g.gruppo === k)?.nome, sotto = gruppo('sottoclasse'), bg = gruppo('background'), dio = gruppo('divinita'), stati = statoDi(p, q.battaglia), dv = F.dadi_vita;
  return el('header', { class: 'scheda-testa' }, q.busto(volto(p), p.nome),
    el('div', { class: 'sk-chi' }, el('h3', {}, p.intero || p.nome), el('p', { class: 'sk-razza' }, `${gruppo('razza') || p.razza} · ${p.classe}, livello ${p.liv}`), (sotto || dio || bg || p.allineamento) && el('p', { class: 'mut' }, sotto && el('span', {}, sotto), p.allineamento && el('span', {}, 'Allineamento: ' + p.allineamento.nome), dio && el('span', { class: 'sk-dio' }, segnoDivinita(p.divinita, suaFede(p, q)?.simbolo.stato === 'spento' ? 'senza-luce' : ''), 'Divinità: ' + dio), bg && el('span', {}, 'Background: ' + bg))),
    el('div', { class: 'sk-vita' }, el('p', {}, el('b', {}, `${p.pf}/${p.pfMax}`), ' punti ferita', p.temp > 0 && el('span', { class: 'sk-temp' }, `+${p.temp} temporanei`)), barraPf(p.pf, p.pfMax), el('p', { class: 'sk-dadi', title: 'In un riposo breve li tiri per riprendere punti ferita. Tornano col riposo lungo.' }, 'Dadi vita: ', el('b', {}, `${dv.restano} su ${dv.tot}`), ` (d${dv.facce})`), suaFede(p, q)?.riposo_ceduto && el('p', { class: 'riposo-ceduto' }, 'Hai rinunciato al prossimo riposo lungo: quella notte nessuno recupera le forze.')),
    stati.length > 0 && el('ul', { class: 'sk-stati', 'aria-label': 'Condizioni' }, stati.map((t) => el('li', {}, t))), p.ris?.sfinito > 0 && el('p', { class: 'sk-stremo' }, el('b', {}, `Allo stremo, livello ${p.ris.sfinito}: `), `${STREMO.slice(0, p.ris.sfinito).join(', ')}. Una notte di sonno dopo aver mangiato ne toglie uno.`), incantiAttivi(p.id, q));
}
function numeri(p) {
  const F = p.foglio, uno = (k, nome, valore, sotto, aiuto) => el('li', { class: 'n-' + k, title: aiuto }, azione(k, nome), el('span', { class: 'sk-nome' }, nome), ' ', el('b', {}, valore), ' ', el('small', {}, sotto));
  return el('ul', { class: 'sk-numeri', 'aria-label': 'Numeri per combattere' }, uno('ca', 'Classe Armatura', String(F.ca.tot), somma(F.ca.voci), 'Chi ti attacca deve arrivare almeno a questo numero.'), uno('iniziativa', 'Iniziativa', segno(F.iniziativa.tot), aggiunte(F.iniziativa.voci), 'Si aggiunge al d20 che decide chi agisce prima.'),
    uno('velocita', 'Velocità', metri(F.velocita.tot), F.velocita.in_piu ? F.velocita.in_piu < 0 ? (p.ris?.sfinito > 1 ? 'meno del solito: allo stremo' : 'meno del solito') : `${metri(F.velocita.in_piu)} in più dalla magia` : `${F.velocita.tot} caselle a turno`, 'Quanto ti muovi in un turno. Lo scatto la raddoppia.'), uno('competenza', 'Competenza', segno(F.competenza), 'in ciò che sai fare', 'Si aggiunge ai tiri con le armi, agli incantesimi e alle prove che conosci.'),
    uno('passiva', 'Percezione passiva', String(F.passiva.tot), somma(F.passiva.voci), 'Quello che noti senza cercare: chi si nasconde deve superarla.'), uno('buio', 'Scurovisione', F.scuro ? metri(F.scuro) : 'No', F.scuro ? 'anche senza luce' : 'ti serve una luce', null));
}

/* ---------- panoramica ---------- */
/** La griglia degli allineamenti: da sinistra legale, neutrale, caotico; dall’alto buono, neutrale, malvagio. Il segno pieno è adesso, il cerchio vuoto la partenza. */
function allineamento(p) {
  const a = p.allineamento, da = a?.partenza; if (!a) return null; const altrove = da && da.id !== a.id, caselle = ['buono', '', 'malvagio'].flatMap((y) => ['legale', '', 'caotico'].map((x) => (x && y ? `${x}_${y}` : x ? x + '_neutrale' : y ? 'neutrale_' + y : 'neutrale')));
  return cassa('sk-animo', titolo('Allineamento'), el('div', { class: 'sk-nove', role: 'img', 'aria-label': `Griglia degli allineamenti. Adesso: ${a.nome}.${altrove ? ` Partenza: ${da.nome}.` : ''}` }, caselle.map((k) => el('i', { class: [k === a.id && 'qui', altrove && k === da.id && 'da'].filter(Boolean).join(' ') }))),
    el('div', {}, el('b', {}, a.nome), el('p', {}, a.frase), da && el('p', { class: 'mut' }, altrove ? [el('i', { class: 'sk-da', 'aria-hidden': 'true' }), 'Partenza: ' + da.nome] : 'È quello di partenza. Cambia con le tue scelte.')));
}
const caratteristiche = (p) => el('ul', { class: 'sk-car', 'aria-label': 'Caratteristiche' }, p.foglio.caratteristiche.map((c) => el('li', { class: c.sa ? 'sa' : '' }, icona(`caratteristiche/${c.id}`, c.nome, '', true), el('span', { class: 'sk-nome' }, c.nome), ' ', el('b', {}, segno(c.mod)), ' ', el('small', {}, `punteggio ${c.valore}`), ' ', el('span', { class: 'sk-ts', title: `Tiro salvezza: ${aggiunte(c.voci)}` }, el('i', { class: 'sk-comp' + (c.sa ? ' si' : ''), 'aria-hidden': 'true' }), 'Salvezza ', el('b', {}, segno(c.ts)), c.sa && el('span', { class: 'nascosto' }, ', competente')))));
function arma(w) {
  const dove = w.gittata ? `da lontano, ${w.gittata.map((c) => String(c * 1.5).replace('.', ',')).join('/')} m` : `da vicino, ${metri(w.portata)}`, spiega = [w.bonus_voci.length && `${segno(w.bonus)} per colpire = ${aggiunte(w.bonus_voci)}`, w.danno_voci.length > 1 && `${w.danno} danni = ${somma(w.danno_voci)}`, w.una_mano && `${w.una_mano} danni con una mano sola, mentre tieni qualcuno`, w.in_piu && `${w.in_piu} in più a ogni colpo, finché dura l’incantesimo`, w.gittata && `Oltre ${metri(w.gittata[0])} tiri con svantaggio`].filter(Boolean);
  return el('li', {}, el('details', { class: 'sk-arma' }, el('summary', {}, azione(w.id, w.nome), el('span', { class: 'sk-cosa' }, el('b', {}, w.nome + (w.quante > 1 ? ` ×${w.quante}` : '')), ' ', el('small', {}, [dove, ...w.proprieta].join(' · '))), ' ', el('span', { class: 'sk-colpo' }, el('b', {}, segno(w.bonus)), ' ', el('small', {}, 'per colpire')), ' ', el('span', { class: 'sk-danno' }, el('b', {}, w.danno), ' ', el('small', {}, `${w.tipo}${w.in_piu ? ' +' + w.in_piu : ''}`))), el('ul', { class: 'sk-conto' }, spiega.map((t) => el('li', {}, t)))));
}
const armi = (p) => cassa('sk-armi', titolo('Attacchi', p.foglio.per_azione > 1 && el('span', { class: 'mut' }, `${p.foglio.per_azione} attacchi per azione`)), el('ul', {}, p.foglio.attacchi.map(arma)));
function equipaggiamento(p, q) {
  const b = q.borsa, F = p.foglio; if (!F.indossa.length && !b) return null;
  return cassa('sk-equip', titolo('Addosso'), F.forma && el('p', { class: 'mut' }, 'Finché resti in forma di bestia non li usi.'), F.indossa.length ? el('ul', { class: 'sk-cose' }, F.indossa.map((c) => el('li', {}, azione(c.id, c.nome, 'd-' + c.id), el('span', {}, el('b', {}, c.nome), ' ', el('small', {}, `Classe Armatura ${c.ca}`))))) : el('p', { class: 'mut' }, 'Nessuna armatura.'), b && portati(p, b.oggetti).length > 0 && el('ul', { class: 'sk-cose' }, portati(p, b.oggetti).map((o) => el('li', {}, azione(o.id, o.nome), el('span', {}, el('b', {}, o.nome))))),
    b && [titolo('Borsa del gruppo'), el('ul', { class: 'sk-cose' }, el('li', {}, el('span', { class: 'sk-ic sk-moneta', 'aria-hidden': 'true' }), el('span', {}, el('b', {}, String(b.monete)), b.monete === 1 ? ' moneta' : ' monete')), b.razioni >= 0 && el('li', {}, el('span', { class: 'sk-ic sk-razioni', 'aria-hidden': 'true' }), el('span', {}, el('b', {}, String(b.razioni)), b.razioni === 1 ? ' razione' : ' razioni')), el('li', {}, azione('pozioni', 'Pozioni'), el('span', {}, el('b', {}, String(b.pozioni)), b.pozioni === 1 ? ' pozione di guarigione' : ' pozioni di guarigione'))), b.oggetti.length > 0 && el('ul', { class: 'sk-oggetti' }, b.oggetti.map((o) => el('li', {}, o.testo ? el('details', { open: !!o.porta && !o.porta.chi }, el('summary', {}, o.nome, o.porta?.chi && el('small', {}, ` (${q.gruppo.find((x) => x.id === o.porta.chi)?.nome || o.porta.chi})`)), el('p', {}, o.testo), o.porta && chiPorta(o, q, p.id)) : o.nome)))]);
}
const slot = (F) => el('ul', { class: 'sk-slot', 'aria-label': 'Slot' }, F.slot.map((s) => el('li', { class: s.restano ? '' : 'finiti', title: s.patto ? 'Slot del patto: tornano con ogni riposo.' : 'Tornano col riposo lungo.' }, el('span', {}, `${s.liv}° livello`), ' ', pallini(s.restano, s.tot), el('small', {}, ` ${s.restano} su ${s.tot}`))));
/** Attacco, CD e slot: le tre cose che servono prima di lanciare. */
const forza = (F) => el('div', { class: 'sk-forza' }, el('p', {}, el('b', {}, segno(F.incanti.bonus)), ' ', el('small', {}, 'per colpire')), el('p', {}, el('b', {}, String(F.incanti.cd)), ' ', el('small', {}, 'CD per resistere')), el('p', {}, el('b', {}, F.incanti.car), ' ', el('small', {}, 'la tua caratteristica')), F.slot.length > 0 && slot(F));
const segni = (m) => [m.conc && el('i', { class: 'sk-segno', title: 'Concentrazione: ne tieni uno alla volta' }, el('span', { 'aria-hidden': 'true' }, 'C'), el('span', { class: 'nascosto' }, 'concentrazione')), m.rituale && el('i', { class: 'sk-segno r', title: 'Rituale: fuori dagli scontri chi sa farlo lo lancia senza slot' }, el('span', { 'aria-hidden': 'true' }, 'R'), el('span', { class: 'nascosto' }, 'rituale'))];
/** Gli incantesimi in breve: un tocco porta alla loro linguetta. */
function incantiInBreve(p, vai) {
  const F = p.foglio; if (!F.incanti?.note.length) return null; const l = F.incanti.note.map((n) => ponte.magia(n.id));
  return cassa('sk-breve', titolo('Incantesimi', el('span', { class: 'mut' }, `${segno(F.incanti.bonus)} per colpire · CD ${F.incanti.cd}`)), F.slot.length > 0 && slot(F), el('ul', { class: 'sk-chip' }, l.map((m, i) => { const id = F.incanti.note[i].id, dentro = [azione(id, m.nome), el('span', {}, m.nome), segni(m)]; return el('li', {}, vai ? bottone(dentro, () => vai(id), 'piano') : el('span', { class: 'sk-fermo' }, dentro)); })));
}

/* ---------- incantesimi ---------- */
const durata = (d) => (d <= 1 ? '1 round' : d < 10 ? d + ' round' : d < 600 ? (d === 10 ? '1 minuto' : d / 10 + ' minuti') : d === 600 ? '1 ora' : d / 600 + ' ore');
function effetto(m, n) {
  const v = n.volte > 1 ? n.volte + ' × ' : ''; if (!n.dado) return ''; if (m.genere === 'cura') return `ridà ${n.dado} punti ferita`; if (m.genere === 'temporanei') return `${n.dado} punti ferita temporanei`; if (['sonno', 'colori'].includes(m.genere)) return `${n.dado} punti ferita di creature`; return `${v}${n.dado} danni ${DANNI[n.tipo] || 'da ' + n.tipo}${m.meta ? ', metà se resiste' : ''}`;
}
/** Come si lancia da qui, fuori dagli scontri. */
function lancia(p, id, m, q) {
  const v = q.magie?.pronte.find((x) => x.di === p.id && x.id === id); if (!v) return null; const mossa = { t: 'magia', id, di: p.id }, slot = v.slot && !v.chiusa && el('select', { 'aria-label': 'Slot per ' + m.nome }, v.slot.map((l) => el('option', { value: l }, `Slot di ${l}° livello`))), nome = (a) => q.gruppo.find((x) => x.id === a)?.nome || a;
  const uno = (t, altro, no) => bottone(t, () => (no ? q.avvisa(no, 'err') : q.muovi({ ...mossa, ...(slot && !altro.rituale && { slot: +slot.value }), ...altro }, p.id)), no ? '' : 'pri', { 'aria-disabled': no ? 'true' : null, 'aria-label': `${t}: ${m.nome}` });
  return el('div', { class: 'lancia' }, slot, v.su && !v.chiusa ? v.su.map((a) => uno(a === p.id ? 'Su di sé' : 'Su ' + nome(a), { a })) : uno('Lancia', {}, v.chiusa), v.rituale && uno('Come rituale', { rituale: true, ...(v.su && { a: v.su[0] || p.id }) }), v.chiusa && el('p', { class: 'mut' }, v.chiusa));
}
function spiega(p, n, q) {
  const m = ponte.magia(n.id), dove = m.gittata === 1 ? 'Con un tocco' : m.gittata ? 'Fino a ' + metri(m.gittata) : m.chi === 'se' ? 'Su di te' : m.forma ? 'Parte da te' : '', conto = [n.bonus !== undefined && `${segno(n.bonus)} per colpire`, n.cd !== undefined && `Tiro salvezza su ${n.ts}, CD ${n.cd}`, effetto(m, n)].filter(Boolean);
  return [el('div', { class: 'sk-cima' }, azione(n.id, m.nome), el('div', {}, el('h4', {}, m.nome), el('p', { class: 'mut' }, m.liv ? `Incantesimo di ${m.liv}° livello` : n.id === 'mano_luce' ? 'Potere della tua stirpe' : 'Trucchetto: si lancia quanto si vuole'))), el('ul', { class: 'sk-targhe' }, [TEMPI[m.tempo], dove, m.durata && durata(m.durata), m.conc && 'Concentrazione', m.rituale && 'Rituale'].filter(Boolean).map((t) => el('li', {}, t))),
    conto.length > 0 && el('p', { class: 'sk-tiro' }, conto.map((t, i) => [i > 0 && ' · ', el('b', {}, t)])), el('p', {}, m.testo), m.limite && el('p', { class: 'mut' }, m.limite), lancia(p, n.id, m, q)];
}
const scelte = { tab: 'panoramica', magia: {} };
function incantesimi(p, q) {
  const F = p.foglio.incanti, livelli = Map.groupBy(F.note, (n) => (n.id === 'mano_luce' ? -1 : ponte.magia(n.id).liv)), riquadro = el('section', { class: 'sk-spiega', 'aria-live': 'polite', 'aria-label': 'Che cosa fa' }), tasti = new Map();
  const mostra = (id) => { const n = F.note.find((x) => x.id === id), t = tasti.get(id), stretta = t.parentElement.offsetParent !== null && getComputedStyle(riquadro).getPropertyValue('--sotto').trim() === '1'; scelte.magia[p.id] = id; for (const [k, b] of tasti) b.setAttribute('aria-pressed', String(k === id)); riquadro.replaceChildren(...spiega(p, n, q).filter(Boolean)); if (stretta) t.parentElement.after(riquadro); else corpo.append(riquadro); };
  const gruppo = ([liv, l]) => { const s = p.foglio.slot.find((x) => x.liv === liv); return el('section', { class: 'sk-livello' }, titolo(liv < 0 ? 'Dalla tua stirpe' : liv ? `${liv}° livello` : 'Trucchetti', liv < 0 ? el('span', { class: 'mut' }, 'una volta per riposo lungo') : liv ? s && el('span', { class: 'mut' }, `${s.restano} slot su ${s.tot}`) : el('span', { class: 'mut' }, 'senza slot')), el('ul', {}, l.map((n) => {
    const m = ponte.magia(n.id), b = bottone([azione(n.id, m.nome), el('span', {}, el('b', {}, m.nome), ' ', el('small', {}, n.bonus !== undefined ? `${segno(n.bonus)} per colpire` : n.cd !== undefined ? `${n.ts}, CD ${n.cd}` : TEMPI[m.tempo])), segni(m)], () => mostra(n.id), 'sk-magia', { 'aria-pressed': 'false', 'data-magia': n.id }); tasti.set(n.id, b); return el('li', {}, b); }))); };
  const corpo = el('div', { class: 'sk-libro' }, el('div', { class: 'sk-elenco' }, [...livelli].sort((a, b) => a[0] - b[0]).map(gruppo)), riquadro), nodo = el('div', { class: 'sk-incanti' }, forza(p.foglio), F.ferma && el('p', { class: 'sk-nota' }, `In forma di ${p.foglio.forma.toLowerCase()} non puoi lanciarli.`), corpo);
  nodo.mostra = mostra; mostra(tasti.has(scelte.magia[p.id]) ? scelte.magia[p.id] : F.note[0].id); return nodo;
}

/* ---------- abilità e poteri ---------- */
const abilita = (p) => el('div', { class: 'sk-abilita' }, el('p', { class: 'sk-legenda' }, el('span', {}, el('i', { class: 'sk-comp si' }), 'competente'), p.foglio.abilita.some((a) => a.maestria) && el('span', {}, el('i', { class: 'sk-comp due' }), 'maestria: la competenza vale doppio')), el('div', { class: 'sk-gruppi' }, p.foglio.caratteristiche.map((c) => { const l = p.foglio.abilita.filter((a) => a.car === c.id); return l.length > 0 && cassa('', titolo(c.nome, el('b', { class: 'sk-mod' }, segno(c.mod))), el('ul', {}, l.map((a) => el('li', { class: a.sa ? 'sa' : '', title: `${segno(a.bonus)} = ${aggiunte(a.voci)}` }, icona(`abilita/${a.id}`, a.nome, '', true), el('i', { class: 'sk-comp' + (a.maestria ? ' due' : a.sa ? ' si' : ''), 'aria-hidden': 'true' }), el('span', {}, a.nome, a.maestria && el('em', {}, ' maestria')), a.sa && !a.maestria && el('span', { class: 'nascosto' }, ', competente'), ' ', el('b', {}, segno(a.bonus)))))); })));
function poteri(p, fede) {
  const l = gruppiPoteri(p), id = new Map((p.poteri || []).flatMap((g) => g.poteri.map((v) => [v.nome, v.privilegio ? 'privilegi/' + v.id : v.id]))); for (const s of l) { s.classList.add('sk-cassa'); for (const v of s.querySelectorAll('.potere')) { const nome = v.querySelector('b').textContent; if (!v.querySelector('.sk-ic,.ico')) v.prepend(iconaPotere(nome, id.get(nome))); } } if (fede?.simbolo.stato === 'spento') for (const s of l) s.querySelector('.ico.divina')?.classList.add('senza-luce'); return el('div', { class: 'sk-poteri' }, l);
}

/* ---------- la scheda ---------- */
/**
 * @param {Object} p  da ponte.schede() o ponte.esamina(): la scheda con `foglio` e `poteri`
 * @param {{compatta?:boolean, busto?:(img:string|null, nome:string)=>Element, gruppo?:Object[], battaglia?:Object, magie?:Object, borsa?:{monete:number, pozioni:number, oggetti:Object[]}, muovi?:Function, avvisa?:Function}} q  `compatta`: solo numeri, caratteristiche, attacchi e incantesimi, da mettere dentro un’altra pagina. `magie`: ciò che è attivo e ciò che si può lanciare adesso, fuori dagli scontri.
 */
export function scheda(p, q = {}) {
  q = { gruppo: [], busto: () => null, ...q }; if (q.compatta) return el('article', { class: 'scheda compatta' }, numeri(p), caratteristiche(p), armi(p), equipaggiamento(p, q), incantiInBreve(p));
  const F = p.foglio, pagine = new Map(), corpo = el('div', { class: 'sk-pagine' });
  const libro = F.incanti?.note.length > 0 && incantesimi(p, q), sua = suaFede(p, q), cassa1 = sua && cassaFede(sua), inGrazia = sua?.stato === 'grazia', apri = (k) => { for (const [n, e] of pagine) e.hidden = n !== k; corpo.scrollTop = 0; if (k === 'incantesimi') libro.mostra(scelte.magia[p.id]); }, vai = (id) => { scelte.magia[p.id] = id; barra.querySelector('[data-tab=incantesimi]').click(); barra.querySelector('[data-tab=incantesimi]').focus({ preventScroll: true }); };
  pagine.set('panoramica', el('div', { class: 'sk-panoramica' }, !inGrazia && cassa1, caratteristiche(p), el('div', { class: 'sk-due' }, el('div', {}, armi(p), incantiInBreve(p, vai)), p.allineamento || inGrazia ? el('div', {}, equipaggiamento(p, q), inGrazia && cassa1, allineamento(p)) : equipaggiamento(p, q)))); if (libro) pagine.set('incantesimi', libro); pagine.set('abilita', abilita(p)); pagine.set('poteri', poteri(p, sua));
  const NOMI = { panoramica: 'Panoramica', incantesimi: 'Incantesimi', abilita: 'Abilità', poteri: 'Poteri' }, ora = pagine.has(scelte.tab) ? scelte.tab : 'panoramica'; for (const [k, e] of pagine) { e.setAttribute('role', 'tabpanel'); e.setAttribute('aria-label', NOMI[k]); }
  const barra = linguette([...pagine.keys()].map((k) => [k, NOMI[k]]), ora, (k) => { scelte.tab = k; apri(k); }, { class: 'sk-linguette', 'aria-label': 'Parti della scheda' }); corpo.append(...pagine.values()); for (const [k, e] of pagine) e.hidden = k !== ora;
  return el('article', { class: 'scheda' }, testata(p, q), el('div', { class: 'sk-corpo' }, numeri(p), barra, corpo));
}
/** Tutto il gruppo: in cima si sceglie chi guardare, e la parte aperta resta la stessa. `l`: le schede. */
export function schedeDelGruppo(l, id, q) {
  const dove = el('div', {}), primo = l.find((p) => p.id === id) || l[0], mostra = (p) => { dove.replaceChildren(scheda(p, q)); const m = p.foglio.incanti && dove.querySelector('.sk-incanti:not([hidden])'); if (m) m.mostra(scelte.magia[p.id]); };
  const nodo = el('div', { class: 'sk-gruppo' }, l.length > 1 && linguette(l.map((p) => [p.id, [faccia(volto(p), p.nome, 'mini'), p.nome]]), primo.id, (k) => mostra(l.find((p) => p.id === k)), { class: 'linguette', 'aria-label': 'Chi guardare' }), dove); mostra(primo);
  /** Dopo una mossa si torna dov’era il fuoco, sull’incantesimo aperto. */
  nodo.fuoco = () => (nodo.querySelector('.sk-incanti:not([hidden]) [aria-pressed=true]') || nodo.querySelector('.sk-linguette [aria-selected=true]'))?.focus({ preventScroll: true });
  return nodo;
}
