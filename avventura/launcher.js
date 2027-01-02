// La prima schermata del gioco a sé stante: giocare, immagini e audio da scaricare, gli aggiornamenti, che cosa ha fatto il programma. Il lavoro lo fa avventura-rust/app; qui si chiede e si mostra.
import { CREDITI } from './crediti.js';
import { el } from './griglia.js';
import { APP, TELEFONO } from './programma.js';
import * as suoni from './suoni.js';
import * as voce from './voce.js';

const CHIAVE = 'merenvale:launcher', pref = { controlla: true, subito: false, scarica: false }; // scarica: si è detto di scaricare; da lì in poi quello che manca si prende da sé a ogni apertura, finché non si annulla
try { Object.assign(pref, JSON.parse(localStorage.getItem(CHIAVE))); } catch { /* restano quelle di partenza */ }
const ricorda = (x) => { Object.assign(pref, x); try { localStorage.setItem(CHIAVE, JSON.stringify(pref)); } catch { /* vale finché il programma è aperto */ } };
const mega = (b) => Math.max(1, Math.round(b / 1e6)) + ' MB', giorno = (d) => (d ? new Date(d).toLocaleDateString('it', { day: 'numeric', month: 'long', year: 'numeric' }) : ''), pagina = (x) => () => chiedi('apri', x);
const viste = new Set(), LAVORI = ['scarica', 'controllo', 'installa'], NOMI = { immagini: 'Immagini', suoni: 'Musica ed effetti', voci: 'Voci' };
const pronti = (nome) => ora.contenuti.gruppi.find((g) => g.nome === nome)?.stato === 'pronti', giocabile = () => ora.contenuti.gruppi.every((g) => !g.obbligatorio || g.stato === 'pronti'), somma = (l, k) => l.reduce((n, g) => n + g[k], 0), scarica = () => { ricorda({ scarica: true }); return chiedi('scarica'); };
/** c: {avvisa, bottone, apri, sfondo, finita} */
let ctx = null, ora = null, orologio = 0, zitta = 0, avvisato = false, riprende = 0;

/** Chiede al programma e ridisegna. Finché c’è un lavoro in corso richiede da sé, anche mentre si gioca. */
async function chiedi(azione, quale) {
  const prima = ora; try { ora = await APP.invoke('launcher', { azione, quale }); } catch (e) { return ctx.avvisa('Il programma non risponde: ' + e, 'err'); }
  for (const v of viste) v(); clearTimeout(orologio); if (ora.contenuti.lavora || ora.storia?.lavora || LAVORI.includes(ora.gioco.stato)) orologio = setTimeout(() => chiedi('stato'), 500); if (!prima) return;
  for (const r of [...ora.attivita].reverse()) { const p = prima.attivita.find((x) => x.id === r.id); if (r.esito === 'corso' || (p && p.esito !== 'corso')) continue; if (r.id === zitta) { if (ora.gioco.nuova) ctx.avvisa(`C’è la versione ${ora.gioco.nuova.versione} del gioco: la trovi nel launcher.`); } else ctx.avvisa(r.testo, r.esito === 'male' ? 'err' : ''); }
  const arrivato = (nome) => prima.contenuti.gruppi.find((g) => g.nome === nome)?.stato !== ora.contenuti.gruppi.find((g) => g.nome === nome)?.stato;
  if (arrivato('immagini') && document.body.dataset.vista === 'launcher') fondale(); if (arrivato('suoni')) suoni.carica(); if (arrivato('voci')) voce.caricaIndice();
  if (Date.now() < riprende && !ora.contenuti.lavora) { riprende = 0; if (pref.scarica && ora.contenuti.gruppi.some((g) => g.stato !== 'pronti')) chiedi('scarica'); }
}
/** Sul telefono uno scaricamento si ferma quando il gioco va dietro alle altre app: al ritorno riprende da sé, anche se l’errore di rete arriva solo adesso. */
export function tornato() { if (ora) { riprende = Date.now() + 60000; chiedi('stato'); } }
/** Il disegno dietro si vede solo quando le immagini ci sono. */
const fondale = () => { if (giocabile()) ctx.sfondo('piazza'); };
/** Un pezzo di pagina che si aggiorna da sé finché è in pagina. `rifai` dice se il pulsante col fuoco è sparito, e allora il fuoco passa al primo che resta. */
function viva(nodo, rifai) {
  let vista = false; const v = () => { if (vista && !nodo.isConnected) return viste.delete(v); vista ||= nodo.isConnected; const fuoco = nodo.contains(document.activeElement) && document.activeElement; rifai(); if (fuoco && (fuoco.hidden || !fuoco.isConnected)) [...nodo.querySelectorAll('button')].find((b) => b.checkVisibility())?.focus(); };
  viste.add(v); v(); return nodo;
}
const avanzamento = (barra, x, va) => { barra.hidden = !va; if (x.totale) { barra.max = x.totale; barra.value = x.fatti; } else barra.removeAttribute('value'); };

function contenuti() {
  const { bottone } = ctx, righe = ora.contenuti.gruppi.map((g) => ({ nome: g.nome, detto: el('span', {}), errore: el('p', { class: 'stato' }), barra: el('progress', { 'aria-label': NOMI[g.nome] }) }));
  const storia = { detto: el('span', {}), errore: el('p', { class: 'stato' }), barra: el('progress', { 'aria-label': 'Storia' }) };
  const si = bottone('', scarica, 'pri'), ferma = bottone('Annulla', () => { ricorda({ scarica: false }); chiedi('annulla'); }), guarda = bottone('Controlla i file', () => chiedi('verifica'));
  return viva(el('div', { class: 'scarichi', 'data-voce': 'no' }, el('ul', {}, righe.map((r) => el('li', {}, el('div', {}, el('strong', {}, NOMI[r.nome]), r.detto), r.barra, r.errore)), el('li', {}, el('div', {}, el('strong', {}, 'Storia'), storia.detto), storia.barra, storia.errore)), el('div', { class: 'riga' }, si, ferma, guarda)), () => {
    const { lavora, gruppi } = ora.contenuti, mancano = gruppi.filter((g) => g.stato !== 'pronti');
    for (const r of righe) {
      const g = gruppi.find((x) => x.nome === r.nome), manca = mega(g.mancano); avanzamento(r.barra, g, !!g.corso); r.errore.textContent = g.errore || ''; r.errore.hidden = !g.errore;
      r.detto.textContent = g.corso ? `${g.corso === 'verifica' ? 'controllo ' : ''}${mega(g.fatti)} di ${mega(g.totale)}` : g.stato === 'pronti' ? `${mega(g.totale)} ✓` : lavora ? `in coda, ${manca}` : g.stato === 'vecchi' ? `ci sono novità, ${manca}` : manca;
    }
    // la storia si controlla insieme alle versioni e si scarica da sé: qui si vede soltanto
    const s = ora.storia; avanzamento(storia.barra, s, s.lavora && s.totale > 0); storia.errore.textContent = s.detto; storia.errore.hidden = !s.detto;
    storia.detto.textContent = s.lavora ? 'controllo…' : s.pronta ? 'nuova: entra alla prossima apertura' : '✓';
    si.textContent = mancano.some((g) => g.errore) ? 'Riprova' : mancano.some((g) => g.mancano < g.totale) ? 'Riprendi' : 'Scarica tutto'; si.hidden = lavora || !mancano.length; ferma.hidden = !lavora; guarda.hidden = lavora || gruppi.every((g) => g.stato === 'assenti');
  });
}
/** La guida è un’altra pagina nella stessa finestra, e da lì si torna con #launcher. Quello che si sta scaricando va avanti. */
async function apriGuida() { await ctx.finita(); location.href = 'guida/'; }
/** Il pulsante grande e, sotto, perché non si può ancora giocare o che cosa manca ancora. */
function inizio(gioca) {
  const vai = ctx.bottone('', () => (giocabile() ? gioca() : scarica()), 'pri gioca'), guida = ctx.bottone('Guida', apriGuida, 'apri-guida'), detto = el('p', { role: 'status' });
  return viva(el('div', { class: 'parti' }, vai, guida, detto), () => {
    const { lavora, gruppi } = ora.contenuti, servono = gruppi.filter((g) => g.obbligatorio && g.stato !== 'pronti'), poi = gruppi.filter((g) => !g.obbligatorio && g.stato !== 'pronti'), si = !servono.length, era = vai.disabled;
    vai.textContent = si || lavora ? 'Gioca' : 'Scarica e gioca'; vai.disabled = !si && lavora; guida.disabled = !si; if (era && !vai.disabled && document.activeElement === document.body) vai.focus({ preventScroll: true });
    const nuove = servono.some((g) => g.stato === 'vecchi') ? ' nuove' : '', errore = servono.find((g) => g.errore)?.errore, corso = servono.find((g) => g.corso === 'scarica');
    const t = !si ? (corso ? `Servono le immagini${nuove}: ${mega(corso.fatti)} di ${mega(corso.totale)}. Poi si può giocare.` : `Servono le immagini${nuove}: ${mega(somma(servono, 'mancano'))}. ${errore || (poi.length ? `L’audio, ${mega(somma(poi, 'mancano'))}, si scarica dopo, mentre giochi.` : '')}`)
      : !poi.length ? '' : poi.every((g) => g.stato === 'vecchi') ? 'C’è audio nuovo da scaricare: per ora si usa quello di prima.'
        : `${poi.length > 1 ? 'Musica, effetti e voci' : poi[0].nome === 'voci' ? 'Le voci' : 'Musica ed effetti'} ${lavora ? 'si stanno ancora scaricando' : 'mancano ancora'}: per ora ${[!pronti('suoni') && 'niente musica', !pronti('voci') && 'legge la voce del dispositivo'].filter(Boolean).join(', e ')}.`;
    if (detto.textContent !== t) detto.textContent = t;
  });
}
/** Il programma si chiude: prima si finisce di salvare. Se non riesce lo si dice, e la volta dopo si va avanti lo stesso. */
async function installaOra() { if (!await ctx.finita() && !avvisato) { avvisato = true; return ctx.avvisa('L’ultima mossa non è salvata. Premi di nuovo per installare lo stesso.', 'err'); } return chiedi('aggiorna_installa'); }
const note = (p) => el('p', { class: 'note' }, p.note.trim() || 'Nessuna nota.');
function gioco() {
  const { bottone } = ctx, detto = el('p', {}), barra = el('progress', { 'aria-label': 'Aggiornamento' }), novita = el('div', { class: 'novita-uscita' }), cerca = bottone('Controlla ora', () => chiedi('controlla')), prendi = bottone('', () => chiedi('aggiorna_scarica'), 'pri'), ferma = bottone('Annulla', () => chiedi('aggiorna_annulla')), installa = bottone(TELEFONO ? 'Installa' : 'Installa e riapri', installaOra, 'pri'), apri = bottone('Apri la pagina della versione', () => pagina(ora.gioco.nuova.versione)()); let mostrata = '';
  return viva(el('div', { class: 'scarichi' }, detto, novita, barra, el('div', { class: 'riga' }, prendi, installa, ferma, apri, cerca)), () => {
    const g = ora.gioco, n = g.nuova, s = g.stato; detto.className = ['fermo', 'nuova', 'pronto'].includes(s) && g.detto && (s !== 'nuova' || g.detto !== `C’è la versione ${n?.versione}.`) ? 'stato' : '';
    detto.textContent = s === 'scarica' ? (g.totale ? `Scarico la versione ${n.versione}: ${mega(g.fatti)} di ${mega(g.totale)}.` : `Scarico la versione ${n.versione}.`) : s === 'installa' ? (TELEFONO ? 'Apro l’installatore di Android.' : 'Installo la versione nuova: il gioco si chiude e si riapre da sé.') : s === 'pronto' && !g.detto ? `La versione ${n.versione} è pronta. ${TELEFONO ? 'Android ti chiede conferma, la prima volta anche il permesso, e chiude il gioco: alla fine riaprilo tu' : 'Per installarla il gioco si chiude e si riapre'}; i salvataggi restano.` : s === 'controllo' ? 'Cerco versioni nuove…' : s === 'mai' ? 'Non ho ancora cercato versioni nuove.' : g.detto || `C’è la versione ${n?.versione}.`;
    if (mostrata !== (n?.versione || '')) { mostrata = n?.versione || ''; novita.replaceChildren(...(n ? [el('h3', {}, `Novità della ${n.versione}`, el('small', {}, giorno(n.data))), note(n)] : [])); }
    avanzamento(barra, g, s === 'scarica' || s === 'installa'); prendi.textContent = `Scarica la ${n?.versione}`; prendi.hidden = s !== 'nuova' || !g.installabile; installa.hidden = s !== 'pronto'; ferma.hidden = s !== 'scarica'; apri.hidden = !n || (g.installabile && !g.rifiutato); cerca.hidden = LAVORI.includes(s) || s === 'pronto';
  });
}
const SEGNI = { corso: ['…', 'in corso'], bene: ['✓', 'riuscito'], fermo: ['–', 'non fatto'], male: ['!', 'non riuscito'] };
function attivita() {
  const l = el('ol', { class: 'attivita' }); let prima = '';
  return viva(l, () => { const x = JSON.stringify(ora.attivita); if (x === prima) return; prima = x; l.replaceChildren(...(ora.attivita.length ? ora.attivita.map((r) => el('li', { class: r.esito }, el('time', {}, new Date(r.ora).toLocaleTimeString('it', { hour: '2-digit', minute: '2-digit' })), el('i', { 'aria-label': SEGNI[r.esito][1], role: 'img' }, SEGNI[r.esito][0]), el('span', {}, r.testo))) : [el('li', { class: 'vuota' }, 'Ancora niente da quando il gioco è aperto.')])); });
}
function progetto() {
  const { bottone } = ctx, l = el('div', { class: 'versioni' }); let prima = '';
  return viva(el('div', {}, el('p', {}, 'Il codice e le versioni stanno su GitHub: ', el('span', { class: 'indirizzo' }, ora.gioco.deposito)), l, el('div', { class: 'riga' }, bottone('Apri il progetto', pagina('progetto')), bottone('Tutte le versioni', pagina('versioni')), bottone('Crediti', crediti))), () => {
    const x = JSON.stringify(ora.gioco.pubblicate); if (x === prima) return; prima = x; l.replaceChildren(...ora.gioco.pubblicate.map((p) => el('details', {}, el('summary', {}, `Versione ${p.versione}`, el('small', {}, p.versione === ora.gioco.versione ? 'quella che hai' : giorno(p.data))), note(p))));
  });
}
const crediti = () => ctx.apri('Crediti', el('div', { class: 'crediti' }, CREDITI.map(([titolo, righe]) => [el('h3', {}, titolo), righe.map((r) => (Array.isArray(r) ? el('p', {}, el('strong', {}, r[0]), ' ', r[1]) : el('p', {}, r)))])));
const spunta = (k, testo) => el('label', {}, el('input', { type: 'checkbox', checked: pref[k], onchange: (e) => ricorda({ [k]: e.target.checked }) }), testo);

/** Mostra il launcher. La promessa si chiude quando si sceglie di giocare. */
export function mostra() {
  const carta = (titolo, c, classe = '') => el('section', { class: 'carta-launcher ' + classe }, el('h2', {}, titolo), c);
  return new Promise((ok) => {
    document.body.dataset.vista = 'launcher'; fondale();
    document.querySelector('#gioco').replaceChildren(el('div', { class: 'launcher', 'data-voce': 'no' }, el('header', {}, el('div', {}, el('h1', {}, 'La campana di Merenvale'), el('p', {}, `Versione ${ora.gioco.versione}`)), inizio(ok)), el('div', { class: 'carte' }, carta('Immagini e audio', contenuti()), carta('Aggiornamenti', gioco()), carta('Attività', attivita(), 'ultime'), carta('Progetto', progetto())), el('footer', {}, spunta('controlla', 'Controlla gli aggiornamenti all’avvio'), spunta('subito', 'Vai subito al gioco'))));
    for (const v of viste) v(); document.querySelector('.gioca').focus({ preventScroll: true });
  });
}
/** All’apertura del programma. Torna quando si può giocare. `saltalo`: la pagina si è solo ricaricata a metà partita. */
export async function avvia(c, saltalo) {
  ctx = c; document.head.append(el('link', { rel: 'stylesheet', href: new URL('launcher.css', import.meta.url).href })); await chiedi('stato'); if (!ora) return;
  voce.aggiungiAudio({ sezione: () => el('fieldset', {}, el('legend', {}, 'File scaricati'), contenuti()) });
  const torna = location.hash === '#launcher'; if (torna) history.replaceState(history.state, '', location.pathname + location.search);
  if (pref.scarica && !ora.contenuti.lavora && ora.contenuti.gruppi.some((g) => g.stato !== 'pronti')) { ctx.avvisa('Scarico quello che manca.'); await chiedi('scarica'); }
  if (pref.controlla && ora.gioco.stato === 'mai') { await chiedi('controlla'); zitta = ora.attivita[0].id; }
  if (torna || !giocabile() || !(saltalo || pref.subito)) await mostra();
}
