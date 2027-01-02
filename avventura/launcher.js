// La prima schermata del gioco a sé stante: le copertine, «Gioca» e a che punto sono file e aggiornamenti. Il resto sta in «Dettagli». Il lavoro lo fa avventura-rust/app; qui si chiede e si mostra.
import { CREDITI } from './crediti.js';
import { calmo, el } from './griglia.js';
import { APP, TELEFONO } from './programma.js';
import { aggiornamento, giocabile as siGioca, lavora as alLavoro, LAVORI, mega, momento, NOMI, quanto, riprovabile } from './launcher-stato.js';
import { racconto } from './launcher-racconto.js';
import * as suoni from './suoni.js';
import { orizzontale } from './telefono.js';
import * as voce from './voce.js';

const CHIAVE = 'merenvale:launcher', pref = { controlla: true, subito: false, scarica: false }; // scarica: si è detto di scaricare; da lì in poi quello che manca si prende da sé a ogni apertura, finché non si annulla
try { Object.assign(pref, JSON.parse(localStorage.getItem(CHIAVE))); } catch { /* restano quelle di partenza */ }
const ricorda = (x) => { Object.assign(pref, x); try { localStorage.setItem(CHIAVE, JSON.stringify(pref)); } catch { /* vale finché il programma è aperto */ } };
const giorno = (d) => (d ? new Date(d).toLocaleDateString('it', { day: 'numeric', month: 'long', year: 'numeric' }) : ''), pagina = (x) => () => chiedi('apri', x);
const viste = new Set();
const giocabile = () => siGioca(ora), scarica = () => { ricorda({ scarica: true }); return chiedi('scarica'); };
/** c: {avvisa, bottone, apri, finita} */
let ctx = null, ora = null, orologio = 0, zitta = 0, avvisato = false, riprende = 0; const cronaca = racconto();

/** Sul telefono, nel launcher, lo dice già la riga vicino alla barra: un avviso coprirebbe il titolo. */
const raccontato = () => TELEFONO && document.body.dataset.vista === 'launcher' && cronaca.attivo(Date.now());
/** Chiede al programma e ridisegna. Finché c’è un lavoro in corso richiede da sé, anche mentre si gioca. */
async function chiedi(azione, quale) {
  const prima = ora; try { ora = await APP.invoke('launcher', { azione, quale }); } catch (e) { return ctx.avvisa('Il programma non risponde: ' + e, 'err'); }
  cronaca.vede(ora, Date.now()); for (const v of viste) v(); clearTimeout(orologio); if (alLavoro(ora)) orologio = setTimeout(() => chiedi('stato'), 500); if (!prima) return;
  for (const r of [...ora.attivita].reverse()) { const p = prima.attivita.find((x) => x.id === r.id); if (r.esito === 'corso' || (p && p.esito !== 'corso')) continue; if (r.id === zitta) { if (ora.gioco.nuova) ctx.avvisa(`C’è la versione ${ora.gioco.nuova.versione} del gioco: la trovi nel launcher.`); } else if (r.esito !== 'bene' || !raccontato()) ctx.avvisa(r.testo, r.esito === 'male' ? 'err' : ''); }
  const arrivato = (nome) => prima.contenuti.gruppi.find((g) => g.nome === nome)?.stato !== ora.contenuti.gruppi.find((g) => g.nome === nome)?.stato;
  if (arrivato('suoni')) suoni.carica(); if (arrivato('voci')) voce.caricaIndice();
  if (Date.now() < riprende && !ora.contenuti.lavora) { riprende = 0; if (pref.scarica && ora.contenuti.gruppi.some((g) => g.stato !== 'pronti')) chiedi('scarica'); }
}
/** Sul telefono uno scaricamento si ferma quando il gioco va dietro alle altre app: al ritorno riprende da sé, anche se l’errore di rete arriva solo adesso. */
export function tornato() { if (ora) { riprende = Date.now() + 60000; chiedi('stato'); } }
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
      r.detto.textContent = g.corso ? `${g.corso === 'verifica' ? 'controllo ' : ''}${quanto(g)}` : g.stato === 'pronti' ? `${mega(g.totale)} ✓` : lavora ? `in coda, ${manca}` : g.stato === 'vecchi' ? `ci sono novità, ${manca}` : manca;
    }
    // la storia si controlla insieme alle versioni e si scarica da sé: qui si vede soltanto
    const s = ora.storia; avanzamento(storia.barra, s, s.lavora && s.totale > 0); storia.errore.textContent = s.detto; storia.errore.hidden = !s.detto;
    storia.detto.textContent = s.lavora ? 'controllo…' : s.pronta ? 'nuova: entra alla prossima apertura' : '✓';
    si.textContent = mancano.some((g) => g.errore) ? 'Riprova' : mancano.some((g) => g.mancano < g.totale) ? 'Riprendi' : 'Scarica tutto'; si.hidden = !mancano.length || (lavora && !riprovabile(ora)); ferma.hidden = !lavora; guarda.hidden = lavora || gruppi.every((g) => g.stato === 'assenti');
  });
}
/* ---------- le copertine ---------- */
/** Stanno nel programma, perché si vedono prima di ogni scaricamento. Il numero è il punto che resta quando la finestra taglia i lati. */
const COPERTINE = [['molo', 82], ['fontana', 92], ['bivacco', 90], ['giardini', 94], ['scogliera', 82]], RESTA = 13000;
/** Una dietro l’altra in ordine sparso, la prima a caso: prima di rivedere la stessa passano tutte le altre. Ferme quando la pagina non si vede. */
function copertine() {
  const giro = COPERTINE.map((c) => [Math.random(), c]).sort((a, b) => a[0] - b[0]).map(([, c]) => c), strati = [0, 1].map(() => el('img', { alt: '', draggable: 'false' })), nodo = el('div', { class: 'copertine', 'aria-hidden': 'true' }, strati); let n = 0, attesa = 0;
  const cambia = async () => {
    const [nome, x] = giro[n++ % giro.length], [su, giu] = strati; su.style.objectPosition = `${x}% 8%`; su.src = new URL(`copertine/${nome}.avif`, import.meta.url).href;
    try { await su.decode(); } catch { /* resta quella di prima, e si passa alla successiva */ return aspetta(); }
    nodo.classList.toggle('secca', calmo()); su.classList.add('su'); giu.classList.remove('su'); strati.reverse(); aspetta();
  }, aspetta = () => { clearTimeout(attesa); if (!document.hidden && nodo.isConnected) attesa = setTimeout(cambia, RESTA); };
  const vista = () => { if (nodo.isConnected) aspetta(); else document.removeEventListener('visibilitychange', vista); }; document.addEventListener('visibilitychange', vista); cambia(); return nodo;
}

/* ---------- la schermata ---------- */
/** La guida è un’altra pagina nella stessa finestra, e da lì si torna con #launcher. Quello che si sta scaricando va avanti. */
async function apriGuida() { await ctx.finita(); orizzontale(false); location.href = 'guida/'; }
const scrivi = (nodo, t) => { if (nodo.textContent !== t) nodo.textContent = t; };
/** La riga dei messaggi: una frase per volta, in dissolvenza. Va avanti da sé, perché cambia anche quando non arriva niente di nuovo; alla fine svanisce con la barra. Torna una funzione che la aggiorna e dice se è ancora in vista. */
function racconta(nodo, passo) {
  let orologio = 0, vista = false, scritto = '', via = false;
  const scrive = (r) => { passo.textContent = r.testo; passo.classList.toggle('stato', r.errore); passo.classList.add('su'); };
  const sparita = () => { via = vista = false; scritto = passo.textContent = ''; passo.classList.remove('su'); nodo.classList.remove('svanisce'); for (const v of viste) v(); };
  return function aggiorna() {
    const t = Date.now(), r = cronaca.riga(t), va = cronaca.attivo(t); if (via && !va) return true; clearTimeout(orologio); if (vista && !nodo.isConnected) return false;
    if (va) { if (via) nodo.classList.remove('svanisce'); via = false; vista ||= nodo.isConnected; orologio = setTimeout(aggiorna, 250); }
    else if (vista) { via = true; nodo.classList.add('svanisce'); orologio = setTimeout(sparita, calmo() ? 0 : 900); }
    if (r && r.testo !== scritto) { const prima = scritto; scritto = r.testo; passo.classList.remove('su'); if (prima && !calmo()) setTimeout(() => { if (scritto === r.testo) scrive(r); }, 350); else scrive(r); }
    passo.hidden = !va && !via; return va || via;
  };
}
/** La striscia in basso. I numeri che corrono stanno fuori dagli annunci: il lettore di schermo dice solo quando cambia ciò che succede. Sul telefono, se è tutto a posto, resta solo «Gioca». */
function striscia(gioca) {
  const vai = ctx.bottone('Gioca', () => giocabile() && gioca(), 'pri gioca'), fai = ctx.bottone('', scarica, 'scarica'), nuova = ctx.bottone('', () => ({ installa: installaOra, scarica: () => chiedi('aggiorna_scarica'), pagina: pagina(ora.gioco.nuova?.versione) })[aggiornamento(ora).fa](), 'aggiorna');
  const che = el('strong', { role: 'status' }), numeri = el('span', { class: 'quanti' }), poi = el('p', { role: 'status' }), passo = el('p', { class: 'passo', 'aria-hidden': 'true' }), barra = el('progress', { 'aria-label': 'Scaricamento' }), detto = el('div', { class: 'momento' }, el('div', {}, che, numeri), poi), nodo = el('div', { class: 'basso' }, barra, passo, detto, fai, nuova, vai); const righe = racconta(nodo, passo);
  return viva(nodo, () => {
    const m = momento(ora, TELEFONO), a = aggiornamento(ora), era = vai.disabled, vivo = righe(), vuota = !!m.niente && TELEFONO && !vivo, b = vivo && (!m.corso || m.corso.corso === 'scarica') && cronaca.barra(); nodo.classList.toggle('sgombra', vuota); nodo.classList.toggle('finita', !!m.niente); detto.hidden = vuota;
    scrivi(che, m.che); scrivi(numeri, b && m.corso ? quanto(b) : m.corso?.totale ? quanto(m.corso) : ''); scrivi(poi, m.poi); if (b) avanzamento(barra, { fatti: b.parte, totale: 1 }, true); else avanzamento(barra, m.corso || {}, !!m.corso); scrivi(fai, m.fai || ''); fai.hidden = !m.fai;
    scrivi(nuova, a?.testo || ''); nuova.hidden = !a;
    vai.disabled = !giocabile(); if (era && !vai.disabled && document.activeElement === document.body) vai.focus({ preventScroll: true });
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

const guida = () => { const b = ctx.bottone('Guida', apriGuida, 'apri-guida'); return viva(b, () => { b.disabled = !giocabile(); }); }, RIGHE = '<svg viewBox="0 0 20 20" aria-hidden="true"><path d="M3 5.5h14M3 10h14M3 14.5h14"/></svg>';
const carta = (t, c, liv) => el('section', { class: 'carta-launcher' }, el(liv, {}, t), c), spunte = () => el('div', { class: 'scelte-launcher' }, spunta('controlla', 'Controlla gli aggiornamenti all’avvio'), spunta('subito', 'Vai subito al gioco'));
/** Tutte le informazioni: sul computer sono in vista, sul telefono stanno nella pagina dei dettagli. */
const carte = (liv) => el('div', { class: 'carte' }, carta('Immagini e audio', contenuti(), liv), carta('Aggiornamenti', gioco(), liv), carta('Attività', attivita(), liv), carta('Progetto', progetto(), liv), spunte());
/** Sul telefono, la pagina con tutto il resto. Sta sopra alla schermata principale, che intanto va avanti; si torna col pulsante e con «indietro». */
function dettagli() {
  const casa = document.querySelector('.launcher'), titolo = el('h2', { tabindex: -1 }, 'Dettagli'); for (const x of casa.children) x.inert = true;
  casa.append(el('section', { class: 'dettagli', 'aria-label': 'Dettagli' }, el('div', { class: 'testa-dettagli' }, ctx.bottone('Indietro', indietro, 'torna'), el('div', {}, titolo, el('span', {}, `Versione ${ora.gioco.versione}`)), guida()), carte('h3')));
  for (const v of viste) v(); titolo.focus({ preventScroll: true });
}
/** Dalla pagina dei dettagli torna alla schermata principale. Falso se non era aperta. */
export function indietro() {
  const d = document.querySelector('.launcher>.dettagli'); if (!d) return false; const casa = d.parentElement; d.remove(); for (const x of casa.children) x.inert = false; casa.querySelector('.apri-dettagli').focus({ preventScroll: true }); return true;
}
/** Mostra il launcher. La promessa si chiude quando si sceglie di giocare. */
export function mostra() {
  return new Promise((ok) => {
    document.body.dataset.vista = 'launcher'; orizzontale(true); const altro = ctx.bottone('', dettagli, 'apri-dettagli'); altro.innerHTML = RIGHE; altro.setAttribute('aria-label', 'Dettagli');
    document.querySelector('#gioco').replaceChildren(el('div', { class: 'launcher' + (TELEFONO ? ' telefono' : ''), 'data-voce': 'no' }, copertine(), el('header', {}, el('h1', {}, 'La campana di Merenvale'), !TELEFONO && el('p', {}, `Versione ${ora.gioco.versione}`)), el('nav', { 'aria-label': 'Altro' }, TELEFONO ? altro : guida()), !TELEFONO && carte('h2'), striscia(() => { orizzontale(false); ok(); })));
    for (const v of viste) v(); [...document.querySelectorAll('.gioca, .scarica')].find((b) => !b.disabled && !b.hidden)?.focus({ preventScroll: true });
  });
}
/** All’apertura del programma. Torna quando si può giocare. `saltalo`: la pagina si è solo ricaricata a metà partita. */
export async function avvia(c, saltalo) {
  ctx = c; addEventListener('keydown', (e) => { if (e.key === 'Escape' && !document.querySelector('dialog[open]') && indietro()) e.preventDefault(); }); document.head.append(el('link', { rel: 'stylesheet', href: new URL('launcher.css', import.meta.url).href })); await chiedi('stato'); if (!ora) return;
  voce.aggiungiAudio({ sezione: () => el('fieldset', {}, el('legend', {}, 'File scaricati'), contenuti()) });
  const torna = location.hash === '#launcher'; if (torna) history.replaceState(history.state, '', location.pathname + location.search);
  if (pref.scarica && !ora.contenuti.lavora && ora.contenuti.gruppi.some((g) => g.stato !== 'pronti')) { if (!TELEFONO) ctx.avvisa('Scarico quello che manca.'); await chiedi('scarica'); }
  if (pref.controlla && ora.gioco.stato === 'mai') { await chiedi('controlla'); zitta = ora.attivita[0].id; }
  if (torna || !giocabile() || !(saltalo || pref.subito)) await mostra(); else orizzontale(false);
}
