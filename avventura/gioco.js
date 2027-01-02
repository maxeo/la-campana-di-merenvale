// La pagina del gioco: menu, scene, prove, confronto, finestre. Tutti gli esiti arrivano da ponte.js; qui si mostrano e si salvano.
import './casa.js';
import { INSTALLATO, paginaSchermo } from './schermo.js';
import * as ponte from './ponte.js';
import { APP } from './programma.js';
import { Archivio, preferenze, ricorda } from './archivio.js';
import { finisci } from './chiusura.js';
import { Battaglia, el, faccia, barraPf, statoDi, immagine, indirizzo, calmo, volto, iniziale } from './griglia.js';
import * as voce from './voce.js';
import { creaDado, scalda } from './dado.js';
import { conNuvola } from './nuvola.js';
import * as palco from './palco.js';
import { esplora, scenaDi, usaScene } from './esplora.js';
import { usaRegia } from './regia.js';
import * as scorta from './scorta.js';
import * as suoni from './suoni.js';
import { paginaCrea as creazione } from './crea.js';
import { scheda as schedaIntera, schedeDelGruppo } from './scheda.js';
import * as fede from './fede.js';
import * as launcher from './launcher.js';
import * as telefono from './telefono.js';
import { nomeCapitolo, scelteLivello, titoloCapitolo } from './capitolo.js';

const $ = (s) => document.querySelector(s), gioco = $('#gioco'), barra = $('#barra');
const segno = (n) => (n >= 0 ? '+' : '−') + Math.abs(n), bottone = (testo, onclick, classe = '', altro = {}) => el('button', { type: 'button', class: classe, onclick, ...altro }, testo);
/** Il nome di un livello di difficoltà. */
const nomeLivello = (id) => G.storia.difficolta.find((l) => l.id === (id || G.storia.predefinita))?.nome || '';
const nomeModo = { normale: 'Partita normale', senza_ritorno: 'Senza ritorno' };
const EROI = {
  sera: ['Paladina di Santa Maren, custodisce la porta del santuario.', 'Combatte in prima fila con lo scudo e cura con le mani.'],
  fenwald: ['Bibliotecario in pensione, cerca un libro rubato a Cinderwick.', 'Riconosce la magia e lancia incantesimi. Tienilo lontano dalla mischia.'],
  pizzik: ['Gioca coi bussolotti e ha un debito con la gilda di Sottoporto.', 'Si muove di nascosto, scassina serrature e colpisce di sorpresa.'],
  kaelos: ['Garante di carovane, ha un patto da chiudere e nessuno che gli risponda.', 'Colpisce da lontano con la balestra e la magia, e sa trattare. Regge pochi colpi.'],
};
const DIMENSIONI = { piccolo: ['Piccolo', 15], normale: ['Normale', 17], grande: ['Grande', 19], enorme: ['Molto grande', 21.5] };
const G = { storia: null, st: null, v: null, blocco: 0, occupato: false, bloccata: false, sospesa: false, battaglia: null, coda: Promise.resolve(), giro: 0 };

/* ---------- avvisi e finestre ---------- */
function avvisa(testo, tipo = '') { const a = $('#avvisi'), e = el('p', { class: 'avviso ' + tipo }, testo); while (a.childElementCount > 3) a.firstChild.remove(); a.append(e); try { a.hidePopover(); } catch { /* era chiuso */ } a.showPopover(); setTimeout(() => { e.remove(); if (!a.childElementCount) try { a.hidePopover(); } catch { /* già chiuso */ } }, tipo === 'err' ? 7000 : 4200); }
const annuncia = (t) => { $('#annuncio').textContent = t; };
const aperta = () => !!document.querySelector('dialog[open]');
/** Da dove si è arrivati al pannello: con questo, in testa compare «Indietro». */
let torna = null;
/** Apre la finestra dei pannelli. La promessa si chiude con la finestra. */
function apri(titolo, contenuto, { classe = '', fissa = false } = {}) {
  const d = $('#finestra'); if (!d.open) torna = null; const dietro = fissa ? null : torna; d.className = classe; d.replaceChildren(el('div', { class: 'testa' }, dietro && bottone('Indietro', dietro, 'indietro'), el('h2', { id: 'titolo-finestra' }, titolo), !fissa && bottone('Chiudi', () => d.close(), 'piano')), el('div', { class: 'corpo' }, contenuto)); d.oncancel = (e) => { if (fissa) e.preventDefault(); };
  if (!d.open) d.showModal(); d.querySelector('.corpo').scrollTop = 0; return new Promise((ok) => d.addEventListener('close', () => ok(d.returnValue), { once: true }));
}
const chiudiFinestra = () => { if ($('#finestra').open) $('#finestra').close(); };
function conferma(testo, si, pericolo = true) {
  return new Promise((ok) => { const d = $('#conferma'); let r = false; d.replaceChildren(el('p', { id: 'testo-conferma' }, testo), el('div', { class: 'riga' }, bottone('Annulla', () => d.close(), '', { autofocus: true }), bottone(si, () => { r = true; d.close(); }, pericolo ? 'pericolo' : 'pri'))); d.addEventListener('close', () => ok(r), { once: true }); d.showModal(); });
}

/* ---------- archivio ---------- */
const archivio = new Archivio({
  avvisa: ({ fuori, salvata, rifiuto, conflitto }) => { if (conflitto) return inConflitto(conflitto); collegamento(); if (rifiuto) return avvisa('Salvataggio non riuscito: ' + rifiuto, 'err'); if (fuori === false) avvisa(salvata ? 'Il server è tornato: partita salvata.' : 'Il server è tornato.'); },
});
/** L’avviso discreto nella barra: il server tace, oppure non riesce a scrivere il salvataggio. */
function collegamento() { const c = $('#collegamento'); c.hidden = !G.st || (!archivio.fuori && !archivio.rifiuto); c.textContent = archivio.fuori ? 'Il server non risponde: riprovo da solo.' : `Il salvataggio non riesce: le ultime mosse non sono salvate. ${archivio.rifiuto}`; }
const nomeLuogo = (id) => { const l = G.storia.luoghi?.[id]; return (typeof l === 'string' ? l : l?.nome) || id || ''; };
/** In «Senza ritorno» il server non dice com’è andata finché la mossa non è scritta: si resta qui finché ci riesce. */
async function sospesa(q) {
  const giro = G.giro; G.sospesa = true;
  try { while (q.sospesa && giro === G.giro) { await apri('Mossa in sospeso', [el('p', {}, 'Il salvataggio è fallito. In «Senza ritorno» vedrai l’esito della mossa appena il salvataggio riesce.'), el('p', {}, 'Controlla lo spazio libero sul disco, poi riprova.'), el('div', { class: 'riga' }, bottone('Riprova', chiudiFinestra, 'pri', { autofocus: true }))], { classe: 'stretta', fissa: true }); if (giro === G.giro) q = await ponte.riprova(); } return q; }
  finally { if (giro === G.giro) G.sospesa = false; }
}
/** In modo normale si salva dopo ogni mossa, senza farla aspettare. */
const salva = () => (G.st.modo === 'senza_ritorno' ? null : archivio.salvaAuto().then(collegamento));
/** Vero se si può lasciare il programma senza perdere niente. In conflitto qui non c’è altro da salvare. */
const finita = async () => G.bloccata || finisci(archivio, () => G.sospesa);
/** La chiama il programma (app/src/chiusura.rs) quando si chiude la finestra. */
if (APP) globalThis.allaChiusura = async () => { const si = await finita(); if (!si) avvisa('L’ultima mossa non è salvata. Chiudi di nuovo per uscire lo stesso.', 'err'); return si; };
/** La stessa partita è andata avanti altrove: ci si ferma, e si riparte da quella. */
function inConflitto(testo) {
  if (!G.st || G.bloccata) return; G.bloccata = true; const id = G.st.id;
  apri('Partita aperta altrove', [el('p', {}, testo), el('p', {}, 'Da qui non puoi più muovere, per non perdere quello che è successo nell’altra finestra. Chiudi l’altra e ricarica: riprenderai dall’ultimo punto salvato.'), el('div', { class: 'riga' }, bottone('Ricarica la partita', async () => { chiudiFinestra(); await riprendi(id); }, 'pri'), bottone('Menu iniziale', () => { chiudiFinestra(); menuIniziale(); }))], { classe: 'stretta', fissa: true });
}

/* ---------- mosse ---------- */
const viaggi = () => import('./viaggio.js'); // la carta si scarica al primo viaggio
const prendi = (q) => { ricordaDetto(q); G.q = q; G.st = q.st; G.v = q.vista; fede.segui(G.v.fede, scheda(G.st.protagonista)); };
/** Una mossa alla volta: il motore decide, si salva, e solo dopo si mostra. Restituisce vero se la mossa è passata. */
function fai(m) { const p = G.coda.then(() => esegui(m)); G.coda = p.catch(() => {}); return p; }
async function esegui(m) {
  if (G.bloccata || !G.st) return false; const giro = G.giro, prima = G.st; G.occupato = true;
  try {
    let q; try { q = await ponte.mossa(m); if (q.sospesa && giro === G.giro) q = await sospesa(q); } catch (e) { if (giro !== G.giro) return false; if (e.codice === 409) inConflitto(e.message); else avvisa('La mossa non è riuscita: ' + e.message, 'err'); return false; }
    if (giro !== G.giro) return false; if (q.errore) { avvisa(q.errore, 'err'); return false; } if (q.avviso) avvisa(q.avviso, 'err'); const st = q.st; G.scelta = m.t === 'scegli' ? G.v.opzioni?.find((o) => o.i === m.i)?.testo : null; prendi(q); G.posto = 'auto'; salva();
    for (const e of q.eventi) if (e.t === 'visione') chiediVisione(e.evento);
    const suBattaglia = ['battaglia', 'automatico', 'chiudi_battaglia'].includes(m.t);
    if (!prima.battaglia || !st.battaglia) for (const e of q.eventi) if (e.t === 'prova') await mostraProva(e); else if (e.t === 'cammino') await (await viaggi()).cammina(e, annuncia, q.vista.viaggio);
    if (giro !== G.giro) return false; if (!['magia', 'smetti', 'bacca', 'equipaggia', 'difficolta'].includes(m.t)) fede.chiudiAvviso(); notizie(q.eventi);
    if (st.battaglia && G.battaglia) { disegnaBarra(); await G.battaglia.aggiorna(q.battaglia, q.eventi, suBattaglia); } else await (['magia', 'smetti', 'bacca', 'equipaggia', 'difficolta'].includes(m.t) ? disegna(false, G.blocco) : disegna(true)); // un incantesimo non cambia la scena: si resta dove si leggeva
    return giro === G.giro;
  } finally { if (giro === G.giro) G.occupato = false; }
}
const gioca = (m) => { if (!G.occupato && !G.bloccata) return fai(m); };
/** Un incantesimo lanciato fuori dagli scontri, in una riga. */
function detto(e) { const m = ponte.magia(e.id), nome = (id) => scheda(id)?.nome || id, su = e.a !== e.di && ponte.rivolta(m) === 'amici' ? ` su ${nome(e.a)}` : ''; return `${nome(e.di)} lancia ${m.nome}${su}${e.n === undefined ? '' : m.genere === 'cura' ? `: +${e.n} pf` : m.genere === 'temporanei' ? `: ${e.n} pf temporanei` : `: ${e.n} bacche`}.`; }
function notizie(ev) {
  fede.avvisa(ev, G.v.fede, () => pannelli.gruppo(G.st.protagonista));
  for (const e of ev) {
    document.dispatchEvent(new CustomEvent('gioco:notizia', { detail: { e } }));
    if (e.t === 'oggetto') avvisa('Hai trovato: ' + (G.storia.oggetti[e.id]?.nome || G.v?.oggetti?.find((o) => o.id === e.id)?.nome || 'qualcosa di nuovo')); else if (e.t === 'incantesimo') avvisa(detto(e)); else if (e.t === 'diario') avvisa('Nuova pagina nel taccuino.'); else if (e.t === 'allineamento') avvisa(`Il tuo allineamento è cambiato: ${e.nome}.`); else if (e.t === 'equipaggiato') avvisa(`${scheda(e.chi)?.nome || e.chi} porta: ${e.nome}.`); else if (e.t === 'livello') avvisa('Siete al livello ' + e.liv + '.');
    else if (e.t === 'riposo') avvisa(`Riposo ${e.tipo}${e.cure.length ? ': ' + e.cure.map((c) => `${scheda(c.id)?.nome || c.id} +${c.n} pf`).join(', ') : '.'}`); else if (e.t === 'razioni') avvisa(`${e.n === 1 ? 'Comprata 1 razione' : `Comprate ${e.n} razioni`} per ${e.costo === 1 ? '1 moneta' : e.costo + ' monete'}.`); else if (e.t === 'pasto') pasto(e); else if (e.t === 'veglia' && e.stanchi.length) avvisa(`Una notte in piedi: ${nomi(e.stanchi)} più allo stremo.`); else if (e.t === 'crolla') avvisa(e.morto ? `${nomi([e.chi])} non ce la fa più.` : `${nomi([e.chi])} crolla: resta in piedi a stento.`, 'err'); else if (e.t === 'marcia') avvisa(e.stanchi.length ? `Marcia forzata: allo stremo ${e.stanchi.map((i) => scheda(i)?.nome || i).join(', ')}.` : 'Marcia forzata: reggete tutti.'); else if (e.t === 'opposta' && !e.ok) avvisa('Questa prova non smentisce la dichiarazione. Perdi un punto di pazienza.');
  }
}
const scheda = (id) => G.v.gruppo.find((p) => p.id === id), nomi = (l) => l.map((i) => scheda(i)?.nome || G.pronti.find((p) => p.id === i)?.nome || i).join(', ');
/** Si dice solo chi ha saltato la cena: se hanno mangiato tutti non c’è niente da sapere. */
function pasto(e) { const giu = e.digiuni.filter((d) => !d.regge).map((d) => d.id), su = e.digiuni.filter((d) => d.regge).map((d) => d.id); if (giu.length) avvisa(`La fame si fa sentire: ${nomi(giu)} più allo stremo.`); if (su.length) avvisa(`${e.meta ? 'Mezza cena' : 'Senza cena'}: ${nomi(su)} ${su.length > 1 ? 'resistono' : 'resiste'}.`); }

/* ---------- visioni ---------- */
const chiediVisione = (evento) => { const v = G.st.visioni.find((q) => q.evento === evento); if (v) archivio.chiediVisione(G.st.id, evento, v.prompt); };
/** Riempie un riquadro con la visione se è pronta, altrimenti con la riserva; continua a guardare finché resta sulla pagina. */
async function riempiVisione(riquadro, evento, riserva, nota) {
  const id = G.st.id; immagine(riserva + '.jpg').p.then((i) => { if (i && !riquadro.classList.contains('pronta')) riquadro.style.backgroundImage = `url("./img/${riserva}.jpg")`; });
  for (let n = 0; n < 200; n++) {
    const { stato, url } = await archivio.visione(id, evento); if (n && !riquadro.isConnected) return;
    if (url && (await immagine(url).p)) { riquadro.style.backgroundImage = `url("${url}")`; riquadro.classList.add('pronta'); if (nota) nota.textContent = ''; return; }
    if (stato === 'assente' && !n && !APP) chiediVisione(evento); // il server non l’ha mai ricevuta (era spento, o la partita viene da un altro salvataggio)
    else if (stato !== 'attesa' && !url) { if (nota) nota.textContent = ''; return; } if (nota) nota.textContent = 'L’immagine sta ancora affiorando.'; await new Promise((ok) => setTimeout(ok, n < 5 ? 2000 : 5000)); if (!riquadro.isConnected) return;
  }
}

/* ---------- sfondo e barra ---------- */
const { sfondo } = palco;
function disegnaBarra() {
  const v = G.v; barra.hidden = !G.st; if (!G.st) return; $('#titolo').textContent = v.titolo || nomeLuogo(v.luogo); collegamento(); document.title = `${v.titolo ? v.titolo + ' · ' : ''}La campana di Merenvale`;
  $('#gruppetto').replaceChildren(...(v.tipo === 'battaglia' ? [] : v.gruppo.map((p) => conNuvola(el('button', { type: 'button', 'aria-label': `Scheda di ${p.nome}, ${p.pf} punti ferita su ${p.pfMax}`, onclick: () => pannelli.gruppo(p.id) }, faccia(volto(p), p.nome, 'mini'), barraPf(p.pf, p.pfMax)), () => biglietto(p)))));
}

/** Il suggerimento su un volto del gruppo: chi è e come sta. */
function biglietto(p) {
  const st = statoDi(p, G.q?.battaglia), slot = Object.entries(ponte.slotDi({ ...p, ...p.pieno })).filter(([, n]) => n > 0), ora = ponte.slotDi(p);
  return [el('div', { class: 'biglietto' }, faccia(volto(p), p.nome), el('div', {}, el('strong', {}, p.intero || p.nome), el('span', {}, `${ponte.razzaDi(p)}, ${p.classe}, livello ${p.liv}`))),
    el('div', { class: 'vita' }, el('span', {}, 'Punti ferita'), el('b', {}, `${p.pf} su ${p.pfMax}`), barraPf(p.pf, p.pfMax)),
    el('div', { class: 'voci' }, el('span', {}, 'Classe armatura ', el('b', {}, p.ca)), slot.map(([k, n]) => el('span', {}, `Magie di livello ${k} `, el('i', { class: 'pallini' }, Array.from({ length: n }, (_, i) => el('i', { class: i < (ora[k] || 0) ? 'pieno' : '' })))))), st.length > 0 && el('p', { class: 'mali' }, st.join(', '))].filter(Boolean);
}

/* ---------- le viste ---------- */
// Il punto in cui si è, per questa scheda del browser: ricaricando la pagina si torna qui, non al menu.
const QUI = 'merenvale:qui';
function segnaQui() { try { sessionStorage.setItem(QUI, JSON.stringify({ id: G.st.id, posto: G.posto, passi: G.st.passi, blocco: G.blocco })); } catch { /* si ripartirà dal menu */ } }
function leggiQui() { try { return JSON.parse(sessionStorage.getItem(QUI)); } catch { return null; } }
function scordaQui() { try { sessionStorage.removeItem(QUI); } catch { /* niente da togliere */ } }
const suPalco = (v) => v.tipo === 'scena' || v.tipo === 'confronto'; // qui figure e fondale li mette palco.js
/** Disegna la vista di adesso. */
async function disegna(animata, blocco = 0) {
  const v = G.v; G.blocco = blocco; G.finePagina = null; document.body.dataset.vista = v.tipo; if (G.battaglia && v.tipo !== 'battaglia') { G.battaglia.chiudi(); G.battaglia = null; } if (animata && !blocco && v.capitolo) { await titoloCapitolo(v.capitolo); if (G.v !== v) return; } if (suPalco(v)) return palco.cambia(G.q, () => { if (G.v === v) { disegnaBarra(); pagina(); } }, animata); disegnaBarra(); palco.svuota(); sfondo(v.luogo);
  if (v.tipo === 'viaggio') { segnaQui(); await (await viaggi()).mostra(gioco, G.q, { gioca, annuncia, conferma, valida: () => G.v === v }); if (G.v === v && v.viaggio.fase === 'dado') tiraIlFato(v); return; }
  if (v.tipo === 'battaglia') {
    segnaQui(); G.battaglia = new Battaglia(gioco, { mossa: fai, avvisa: (t) => avvisa(t, 'err'), annuncia, apri, chiudi: chiudiFinestra, inPausa: aperta, guida: () => G.st.guida, protagonista: G.st.protagonista, mappa: G.q.mappa, preferenze, ricorda, tutorial: () => G.st.tutorial, scegliGuida });
    await G.battaglia.aggiorna(G.q.battaglia, G.q.eventi, animata); return;
  }
  pagina();
}
/** Mezzo busto; senza immagine resta l’iniziale. */
function busto(img, nome) {
  const e = el('div', { class: 'busto', 'aria-hidden': 'true' }, el('span', {}, iniziale(nome))); if (!img) return e; immagine(indirizzo(img)).p.then((i) => { if (!i) return; e.textContent = ''; const alto = i.height > i.width * 1.1; e.style.backgroundColor = '#efe4cf'; e.style.backgroundImage = `url("${i.src}")`; e.style.backgroundSize = alto ? '150% auto' : 'auto 100%'; e.style.backgroundPosition = alto ? '50% 3%' : '50% 0';
    /* l’aspetto disegnato dice dove sta il viso */ if (i.viso) { const [x, y, r] = i.viso, k = .4 / r, h = k * i.height / i.width, dove = (c, q, m) => (c * q - m) / (q - 1) * 100 + '%'; e.style.backgroundSize = k * 100 + '% auto'; e.style.backgroundPosition = dove(x, k, .5) + ' ' + dove(y, h, .48); } }); return e;
}
/** Col nome sopra, le virgolette intorno a tutta la battuta non servono. */
const senzaVirgolette = (t) => /^«[^«»]*»$/.test(t) ? t.slice(1, -1) : t;
/** Un blocco del testo. Il nome di chi parla sta sopra, una volta sola finché parla lui: se cambia solo il tono si scrive solo quello. `prima` è il blocco che lo precede nella pagina. */
function blocco(b, k, prima) {
  const nome = !prima || (prima.chi || null) !== (b.chi || null), tono = b.chi && b.umore && (nome || prima.umore !== b.umore) ? el('em', {}, b.umore) : null;
  return el('div', { class: 'blocco ' + (b.chi ? 'battuta' : 'narrazione'), 'data-k': k, 'data-voce-chi': b.chi || '' }, (nome || tono) && el('div', { class: 'chi', 'data-voce': b.chi && nome ? null : 'no' }, nome && el('strong', {}, b.chi || 'Narratore'), tono), el('p', {}, b.chi ? senzaVirgolette(b.testo) : b.testo));
}
const blocchiDi = (l, da = 0) => l.map((b, i) => blocco(b, da + i, l[i - 1])), testoDi = (v, da, a) => el('div', { class: 'testo', 'aria-live': 'polite' }, blocchiDi((v.blocchi || []).slice(da, a), da));
const scegliAlla = (v) => v.tipo === 'scena' && v.opzioni.length > 0, piazzaDi = (v) => scegliAlla(v) && !v.continua && G.vera && scenaDi(v);
/**
 * Le pagine di una vista, [{da, a}]: in ognuna tanti blocchi quanti ne stanno nel riquadro, senza scorrere. L’ultima divide il posto con le scelte.
 * Si misura il testo vero nel riquadro vero; a parità di pagine il testo si distribuisce, così l’ultima non resta quasi vuota. Dove cambia il fondale si volta pagina.
 */
const stretto = () => innerWidth <= 700 || innerHeight <= 500; // telefono: se la battuta e le scelte non stanno insieme, le scelte hanno una pagina loro
function impagina(v) {
  const n = v.blocchi?.length || 0, chiave = [innerWidth, innerHeight, getComputedStyle(document.documentElement).fontSize].join(); if (G.pagine?.v === v && G.pagine.chiave === chiave) return G.pagine.l; if (!n || (n < 2 && !(stretto() && scegliAlla(v)))) { const l = [{ da: 0, a: n }]; G.pagine = { v, chiave, l }; return l; }
  const testo = testoDi(v, 0, n), zona = palco.scorrevole(testo, null), avanti = el('div', { class: 'avanti' }, bottone('Continua', null, 'pri')), carta = el('section', { class: 'carta' }, zona, avanti); const q = gioco.getBoundingClientRect(), sonda = el('div', { 'aria-hidden': 'true', 'data-voce': 'no', style: `position:fixed;visibility:hidden;pointer-events:none;left:${q.left}px;top:${q.top}px;width:${q.width}px;height:${q.height}px` }, el('div', { class: 'scena' }, el('div', { class: 'palco' }), carta)); document.body.append(sonda);
  const scorre = zona.querySelector('.scorre'), dentro = (e) => e.clientHeight - 8, r = [...testo.children].map((e) => e.getBoundingClientRect()), testa = testo.querySelector('.chi').offsetHeight + 4, alto = (da, a) => r[a - 1].bottom - r[da].top + (testo.children[da].querySelector('.chi strong') ? 0 : testa), posto = suPalco(v) ? dentro(scorre) : innerHeight * .3, fondali = suPalco(v) ? palco.fondali(G.q) : [], unito = (da, a) => fondali.slice(da, a).every((f) => f === fondali[da]);
  let fine = n; if (piazzaDi(v)) fine = n - 1; else if (scegliAlla(v)) { avanti.remove(); const l = opzioni(v); scorre.append(l); const resta = dentro(scorre) - l.offsetHeight - parseFloat(getComputedStyle(l).marginTop); if (stretto() && alto(n - 1, n) > resta) fine = n; else fine = n - 1; while (fine < n && fine > 0 && alto(fine - 1, n) <= resta && unito(fine - 1, n)) fine--; }
  const dividi = (max) => { const l = []; for (let k = 0; k < fine; k++) { const p = l.at(-1); if (p && alto(p.da, k + 1) <= max && unito(p.da, k + 1)) p.a = k + 1; else l.push({ da: k, a: k + 1 }); } return l; };
  let l = dividi(posto); for (let max = 40; max < posto; max += 8) { const x = dividi(max); if (x.length === l.length) { l = x; break; } } if (fine < n || (scegliAlla(v) && !piazzaDi(v))) l.push({ da: fine, a: n }); sonda.remove(); G.pagine = { v, chiave, l }; return l;
}
/** Una pagina di scena, poi ciò che si può fare. `G.blocco` è il primo blocco della pagina: dopo F5 o cambiando finestra si ritrova la pagina che lo contiene. */
const paginaDi = (l) => { const k = l.findIndex((p) => G.blocco < p.a); return k < 0 ? l.length - 1 : k; };
function pagina() {
  const v = G.v, n = v.blocchi?.length || 0, oltre = n > 0 ? G.blocco >= n : v.tipo !== 'scena';
  if (oltre) G.fine = n; if (oltre && v.tipo === 'livello') { segnaQui(); return paginaLivello(); } if (oltre && v.tipo === 'fine') { segnaQui(); return paginaFine(); }
  const conf = oltre && v.tipo === 'confronto', pagine = impagina(v), quale = paginaDi(pagine), { da, a } = pagine[quale], ultimo = quale === pagine.length - 1; if (!conf) G.blocco = da; G.fine = conf ? n : a; segnaQui();
  const carta = el('section', { class: 'carta' + (conf ? ' dichiarazione' : '') }), testo = conf ? el('div', { class: 'testo', 'aria-live': 'polite' }, blocco(v.confronto, n)) : testoDi(v, da, a), b = conf ? v.confronto : v.blocchi?.[da];
  if (conf) carta.append(testaConfronto(v.confronto));
  const sceglie = ultimo && scegliAlla(v), piazza = sceglie && piazzaDi(v);
  if (piazza) return gioco.replaceChildren(esplora(piazza, v, { io: scheda(G.st.protagonista), compagni: v.gruppo.filter((p) => p.id !== G.st.protagonista), visti: G.st.percorso || [], variabili: G.st.variabili, testo, voce: lembi(quale > 0 || G.detto.length > 0), scegli: (i) => gioca({ t: 'scegli', i }), avvisa: (t) => avvisa(t, 'err'), colpa: (o) => fede.avvisoColpa(o.colpa), nota: (o) => (o.prova || o.costo) && el('span', { class: 'prezzo' }, o.prova && etichettaProva(o.prova), o.costo && el('span', { class: 'costo' }, 'Costa ' + o.costo)) }));
  carta.append(palco.scorrevole(testo, sceglie ? opzioni(v) : null));
  if (conf) carta.append(comandiConfronto(v.confronto)); else if (!sceglie) carta.append(el('div', { class: 'avanti' }, quale > 0 && bottone(['Indietro ', el('kbd', {}, '←')], indietro, 'piano'), pagine.length > 1 && el('span', { class: 'conta' }, `${quale + 1} di ${pagine.length}`), bottone(['Continua ', el('kbd', {}, 'Spazio')], avanza, 'pri')));
  const figura = b?.chi && !suPalco(v) ? el('figure', { class: 'parla' + (b.chi === scheda(G.st.protagonista)?.nome ? ' io' : '') }, busto(b.img, b.chi)) : el('div', { class: 'vuoto' }); let visione = null;
  if (v.tipo === 'visione') { const nota = el('p', { class: 'nota' }), r = el('div', { class: 'acqua', role: 'img', 'aria-label': 'Una visione nell’acqua' }); visione = G.acqua?.evento === v.visione.evento ? G.acqua.e : el('div', { class: 'visione' }, r, nota); if (G.acqua?.evento !== v.visione.evento) { G.acqua = { evento: v.visione.evento, e: visione }; riempiVisione(r, v.visione.evento, v.visione.riserva, nota); } }
  gioco.replaceChildren(el('div', { class: 'scena' + (sceglie ? ' sceglie' : '') }, el('div', { class: 'palco' }, visione, figura, lembi((sceglie || conf) && (conf ? n > 0 : quale > 0 || G.detto.length > 0), !conf)), carta)); inScena(conf ? n : voce.leggeDaSola() ? da : a - 1); if (v.opzioni?.some((o) => o.prova)) setTimeout(scalda, 300);
}
/** Letto tutto il testo, le scelte sono ancora da mostrare: sul telefono possono avere una pagina loro. */
const restaScelta = () => { const n = G.v?.blocchi?.length || 0; return n > 0 && G.blocco < n && G.fine >= n && scegliAlla(G.v) && !gioco.querySelector('.scelte'); };
/** Sul palco chi c’è al blocco `k`: seguendo la voce, quello che si sente; se no l’ultimo della pagina. */
function inScena(k) { clearTimeout(G.attesaScena); G.scena = k; if (suPalco(G.v)) palco.mostra(G.q, Math.max(0, k)); if (G.v.blocchi && k < G.fine - 1) G.attesaScena = setTimeout(() => suTesto(null), 2500); }
function suTesto(nodo) {
  const v = G.v, e = nodo?.closest('.blocco'); if (!v || !suPalco(v)) return; if (e) { clearTimeout(G.attesaScena); G.attesaScena = 0; if (+e.dataset.k !== G.scena) { G.scena = +e.dataset.k; palco.mostra(G.q, G.scena); } return; }
  clearTimeout(G.attesaScena); G.attesaScena = setTimeout(() => { if (G.v === v && !voce.inPausa() && G.scena < G.fine - 1) inScena(G.fine - 1); }, nodo === null ? 700 : 0);
}
/** Le scene già lette, dall’ultima scheda aperta: `[{titolo, blocchi, scelta}]`. Servono a rileggere prima di scegliere. */
function ricordaDetto(q) {
  const v = G.v; if (!v || G.st?.id !== q.st.id) { G.detto = []; G.scelta = null; return; } if (v === q.vista || JSON.stringify(v.blocchi) === JSON.stringify(q.vista.blocchi)) return;
  if (v.blocchi?.length || G.scelta) G.detto = [...G.detto, { titolo: v.titolo, blocchi: v.blocchi || [], scelta: G.scelta }].slice(-12); G.scelta = null;
}
/** Torna alla pagina prima; dalla prima pagina di una scena apre ciò che è stato detto nelle scene precedenti. */
function indietro() {
  const v = G.v, n = v?.blocchi?.length || 0; if (!v || G.occupato || v.tipo === 'battaglia' || !n && !G.detto.length) return; const l = impagina(v), quale = G.blocco >= n && v.tipo !== 'scena' ? l.length : paginaDi(l);
  if (quale > 0 && n) { G.blocco = l[quale - 1].da; return pagina(); } if (!G.detto.length) return;
  const tutto = el('div', { class: 'gia-detto' }, G.detto.map((d, i) => el('section', {}, d.titolo && d.titolo !== G.detto[i - 1]?.titolo && el('h3', {}, d.titolo), blocchiDi(d.blocchi), d.scelta && el('p', { class: 'scelto-prima' }, d.scelta)))); apri('Quello che è stato detto', tutto, { classe: 'media' }); tutto.lastElementChild.scrollIntoView({ block: 'end' });
}
/** Sopra il riquadro, accanto alle voci: quando si deve scegliere si può ancora tornare a rileggere. */
const lembi = (torna, freccia = true) => el('div', { class: 'lembi' }, torna && el('div', { class: 'lembo' }, bottone(['Indietro ', freccia && el('kbd', {}, '←')], indietro)), voce.comandiScena());
function avanza() {
  const v = G.v; if (!v || G.occupato || G.bloccata || v.tipo === 'battaglia' || v.tipo === 'viaggio') return; const n = v.blocchi?.length || 0;
  if (G.fine < n || restaScelta()) { G.blocco = G.fine; return pagina(); }
  if (['confronto', 'livello', 'fine'].includes(v.tipo)) { if (G.blocco < n) { G.blocco = n; pagina(); } else if (v.tipo === 'livello' && v.continua) gioca({ t: 'continua' }); return; }
  if (v.continua && !v.opzioni.length) gioca({ t: 'continua' });
}
/** Vantaggio e svantaggio si vedono prima di scegliere: due dadi, e quale dei due vale. */
function versoProva(v, pesa) { const e = el('i', { class: 'verso ' + (v > 0 ? 'su' : 'giu'), title: v > 0 ? 'Vantaggio: tiri due dadi e vale il più alto.' : 'Svantaggio: tiri due dadi e vale il più basso.' }); e.innerHTML = `<svg viewBox="0 0 30 16" aria-hidden="true">${[0, 14].map((x) => `<path d="M${x + 8} 1l6 3.5v7L${x + 8} 15l-6-3.5v-7z"/><path class="faccia-dado" d="M${x + 8} 4.6l3.6 6h-7.2z"/>`).join('')}</svg>`; e.append(v > 0 ? 'Vantaggio' : pesa ? 'Svantaggio: la voce del sale' : 'Svantaggio'); return e; }
function etichettaProva(p) { const mio = p.chi === G.st.protagonista; return el('span', { class: 'prova' }, el('b', {}, p.nome), ` CD ${p.cd}`, el('i', {}, segno(p.bonus)), p.vantaggio !== 0 && versoProva(p.vantaggio, p.pesa), el('i', {}, p.probabilita + '%'), !mio && el('i', {}, 'tira ' + (scheda(p.chi)?.nome || p.chi))); }
function opzioni(v) {
  const l = v.opzioni.map((o, k) => el('li', {}, el('button', { type: 'button', class: 'scelta' + (o.chiusa ? ' chiusa' : ''), 'data-detti': [...(o.prova ? voce.dettaProva(o.prova, o.prova.chi !== G.st.protagonista && (scheda(o.prova.chi)?.nome || o.prova.chi)) : []), o.costo && voce.dettoCosto(o.costo), o.chiusa, fede.dettaColpa(o.colpa)].filter(Boolean).join('|') || null, 'aria-disabled': o.chiusa ? 'true' : null, onclick: () => (o.chiusa ? avvisa(o.chiusa, 'err') : gioca({ t: 'scegli', i: o.i })) }, el('kbd', {}, k < 9 ? k + 1 : '·'), el('span', { class: 'cosa' }, o.testo), (o.prova || o.costo) && el('span', { class: 'prezzo' }, o.prova && etichettaProva(o.prova), o.costo && el('span', { class: 'costo' }, 'Costa ' + o.costo)), o.chiusa && el('small', {}, o.chiusa), fede.avvisoColpa(o.colpa))));
  if (v.continua) l.push(el('li', {}, el('button', { type: 'button', class: 'scelta prosegui', onclick: () => gioca({ t: 'continua' }) }, el('kbd', {}, l.length < 9 ? l.length + 1 : '·'), el('span', { class: 'cosa' }, 'Continua'))));
  return el('ol', { class: 'scelte' + (l.length > 4 ? ' due' : ''), style: `--righe:${Math.ceil(l.length / 2)}`, 'aria-label': 'Che cosa fai' }, l);
}

/* ----- confronto ----- */
function testaConfronto(c) { const max = c.pazienzaMax || c.pazienza; return el('div', { class: 'testa-confronto' }, el('span', {}, `Dichiarazione ${c.i + 1} di ${c.tot}`), el('span', { class: 'pazienza', title: 'Ogni prova sbagliata toglie un po’ di pazienza' }, 'Pazienza ', el('b', { 'aria-hidden': 'true' }, '●'.repeat(c.pazienza) + '○'.repeat(max - c.pazienza)), el('span', { class: 'nascosto' }, `${c.pazienza} su ${max}`))); }
function azioniConfronto(c) { return [['Prima', '←', () => gioca({ t: 'scorri', d: -1 }), c.i <= 0], ['Incalza', 'I', () => gioca({ t: 'incalza' }), c.incalza === false], ['Opponi una prova', 'O', opponi, !c.prove.length], ['Dopo', '→', () => gioca({ t: 'scorri', d: 1 }), c.i >= c.tot - 1], ['Lascio perdere', 'L', lascia, false]]; }
const comandiConfronto = (c) => el('div', { class: 'comandi-confronto' }, azioniConfronto(c).map(([t, k, f, no], i) => bottone([t + ' ', el('kbd', {}, k)], f, i === 1 || i === 2 ? 'pri' : i === 4 ? 'piano' : '', { disabled: no })));
function opponi() { apri('Quale prova opponi?', [el('p', { class: 'cita' }, `${G.v.confronto.chi}: ${G.v.confronto.testo}`), el('div', { class: 'prove' }, G.v.confronto.prove.map((o) => bottone([el('strong', {}, o.nome), o.testo && el('span', {}, o.testo)], () => { chiudiFinestra(); gioca({ t: 'oppone', oggetto: o.id }); }, 'oggetto')))], { classe: 'media' }); }
async function lascia() { if (await conferma('Lasci perdere questo confronto? La storia va avanti lo stesso, per un’altra strada.', 'Lascio perdere', false)) gioca({ t: 'rinuncia' }); }

/* ----- livello ed epilogo ----- */
function paginaLivello() {
  const l = G.v.livello, p = scheda(l.chi); gioco.replaceChildren(el('div', { class: 'foglio' }, el('h2', {}, `${p?.nome || ''} passa al livello ${l.liv || 2}`), el('ul', { class: 'novita' }, l.novita.map((t) => el('li', {}, t))),
    l.gruppi?.length ? scelteLivello(l, { bottone, avvisa, conferma, gioca }) : l.quante !== undefined ? piuScelte(l) : l.scelte.length ? [el('h3', {}, 'Scegli la tua strada'), el('div', { class: 'strade' }, l.scelte.map((s) => bottone([el('strong', {}, s.nome), el('span', {}, s.testo)], async () => { if (await conferma(`${s.nome}: è una scelta che resta. Confermi?`, 'Scelgo questa', false)) gioca({ t: 'livello', scelta: s.id }); }, 'oggetto')))] : el('div', { class: 'riga' }, bottone('Continua', () => gioca({ t: 'continua' }), 'pri'))));
}
/** Le classi che a ogni livello scelgono più cose: poteri e incantesimi nuovi, ognuno col suo conto. */
function piuScelte(l) {
  const presi = { scelte: [], incantesimi: [] }, m = l.incantesimi, gruppo = (che, titolo, max, voci) => {
    const conto = el('legend', {}), caselle = voci.map(([id, nome, testo]) => el('label', {}, el('input', { type: 'checkbox', value: id, 'data-k': id, onchange: (e) => { presi[che] = e.target.checked ? [...presi[che], id] : presi[che].filter((x) => x !== id); disegna(); } }), el('span', {}, el('b', {}, nome), ' ', testo)));
    const disegna = () => { conto.textContent = `${titolo}: ${presi[che].length} di ${max}`; for (const c of caselle) { const i = c.firstChild; i.disabled = !i.checked && presi[che].length >= max; c.className = i.disabled ? 'no' : ''; } }; disegna(); return max > 0 && el('fieldset', {}, conto, el('div', { class: 'spunte larghe' }, caselle));
  };
  const manca = () => (presi.scelte.length < l.quante ? l.manca || `Scegli ancora ${l.quante - presi.scelte.length === 1 ? 'una supplica' : l.quante - presi.scelte.length + ' suppliche'}.` : presi.incantesimi.length < m.quanti ? 'Scegli ancora un incantesimo.' : '');
  return [gruppo('scelte', l.titolo || 'Suppliche occulte', l.quante, l.scelte.map((s) => [s.id, s.nome + '.', s.testo])), gruppo('incantesimi', 'Incantesimi nuovi', m.quanti, m.elenco.map((id) => [id, ponte.magia(id).nome + '.', ponte.magia(id).testo])),
    el('div', { class: 'riga' }, bottone('Confermo', async () => { if (manca()) return avvisa(manca(), 'err'); if (await conferma('Queste scelte restano. Confermi?', 'Confermo', false)) gioca({ t: 'livello', ...presi }); }, 'pri'))];
}
function paginaFine() {
  const v = G.v; gioco.replaceChildren(el('div', { class: 'foglio epilogo' + (v.morte ? ' morte' : ''), tabindex: '0' }, voce.comandiScena(), v.finito && !v.morte && el('p', { class: 'fine-capitolo' }, `Fine del ${nomeCapitolo(v.finito).toLowerCase()}`), el('h2', {}, v.morte ? 'Qui finisce la strada' : 'Quello che resta'), (v.epilogo || []).map((t) => el('article', {}, t.titolo && el('h3', {}, t.titolo), el('p', { 'data-voce-chi': 'Io' }, t.testo))), el('div', { class: 'riga' }, G.st.visioni.length > 0 && bottone('Guarda le visioni', () => pannelli.visioni()), bottone('Torna al menu iniziale', menuIniziale, v.continua ? '' : 'pri'), v.continua && bottone('Continua', () => gioca({ t: 'continua' }), 'pri'))));
}

/* ---------- il dado ---------- */
/**
 * La finestra del dado: si lancia, si può saltare alla fine, poi si continua. `testa` sta in alto, `prima` è la riga da leggere prima del lancio,
 * `opzioni` va a creaDado e `poi(dado, conto, esito)` racconta il risultato.
 */
function lancio({ testa, prima, tasto: detto, opzioni, poi }) {
  return new Promise((ok) => {
    const d = $('#dado'), conca = el('div', { class: 'conca' }), conto = el('p', { class: 'conto', 'aria-live': 'assertive' }, prima), esito = el('p', { class: 'esito' }, ' '); let fase = 0, dado = null, uscito = 0;
    const vai = async () => { // lancia, poi salta alla fine, poi continua
      if (fase === 2) { setTimeout(() => d.close(), Math.max(0, uscito + 350 - performance.now())); fase = 3; return; } if (fase === 1) return dado.salta(); if (fase) return; fase = 1; tasto.textContent = 'Salta'; conca.classList.add('lanciato'); await dado.lancia();
      poi(dado, conto, esito); fase = 2; uscito = performance.now(); tasto.textContent = 'Continua'; tasto.focus();
    };
    const tasto = bottone(detto, vai, 'pri grande', { autofocus: true });
    d.replaceChildren(testa, conca, conto, esito, tasto);
    conca.onpointerdown = () => { if (fase === 1) vai(); }; conca.onclick = () => { if (!fase) vai(); }; d.oncancel = (x) => { x.preventDefault(); vai(); }; d.onkeydown = (x) => { if (x.repeat && (x.key === ' ' || x.key === 'Enter')) x.preventDefault(); else if (x.key === ' ' && x.target.tagName !== 'BUTTON') { x.preventDefault(); vai(); } }; d.addEventListener('close', () => { dado.chiudi(); ok(); }, { once: true });
    dado = conca.dado = creaDado(conca, { ...opzioni, fermo: calmo(), lanciato: vai }); d.showModal();
  });
}
/** Il giocatore lancia, anche per i compagni. Il numero è già nello stato salvato. */
function mostraProva(e) {
  const chi = scheda(e.chi), nome = chi?.nome || e.chi, mio = e.chi === G.st.protagonista;
  return lancio({
    testa: el('div', { class: 'chi-tira' }, faccia(chi ? volto(chi) : e.chi, nome), el('div', {}, el('h2', { id: 'titolo-dado' }, e.salvezza ? e.nome : 'Prova di ' + e.nome), el('p', {}, mio ? 'Tocca a te.' : `Tiri tu per ${nome}.`, e.vantaggio > 0 ? ' Vantaggio: vale il dado più alto.' : e.vantaggio < 0 ? (e.pesa ? ' La voce del sale ti dà svantaggio: vale il dado più basso.' : ' Svantaggio: vale il dado più basso.') : ''))),
    prima: `Serve ${e.cd} o più, con ${segno(e.bonus)} al dado.`, tasto: 'Lancia il dado', opzioni: { dadi: e.dadi, vale: e.dadi.indexOf(e.n), portento: e.portento || null },
    poi(dado, conto, esito) {
      conto.textContent = `${e.portento ? 'Portento: ' : ''}${e.n} ${segno(e.bonus).replace(/^(.)/, '$1 ')}${e.guida && !e.portento ? ` + ${e.guida} (Guida di ${scheda(e.guidaDi)?.nome || e.guidaDi})` : ''}${e.ispirazione && !e.portento ? ` + ${e.ispirazione} (Ispirazione di ${scheda(e.ispirazioneDi)?.nome || e.ispirazioneDi})` : ''}${e.fortuna && !e.portento ? ' (un 1 ritirato: Fortuna)' : ''}${e.eroica && !e.portento ? ` (ritirato un ${e.eroica}: Ispirazione eroica)` : ''} = ${e.tot} contro ${e.cd}`; esito.textContent = e.successo ? 'Riuscita' : 'Fallita'; esito.className = 'esito ' + (e.successo ? 'si' : 'no'); dado.esito(e.successo);
    },
  });
}
/** In viaggio qualcosa vi ferma: due d10, decine e unità. Il numero è già salvato; che cosa vuol dire lo dirà solo la scena. */
async function tiraIlFato(v) {
  const { n, quando, notte } = v.viaggio.dado, raro = n === 1 || n === 100;
  await lancio({
    testa: el('div', { class: 'chi-tira fato' }, el('div', {}, el('h2', { id: 'titolo-dado' }, 'Il fato'), el('p', {}, `${quando[0].toUpperCase()}${quando.slice(1)}, ${notte ? 'al campo' : 'lungo la strada'}, qualcosa vi ferma.`))),
    prima: 'Due dadi: le decine e le unità.', tasto: 'Lancia i dadi', opzioni: { dadi: [Math.floor((n % 100) / 10), n % 10], cento: true },
    poi(dado, conto, esito) { conto.textContent = 'È uscito'; esito.textContent = n; esito.className = 'esito numero' + (raro ? (n === 1 ? ' uno' : ' cento') : ''); dado.esito(raro ? n === 100 : null); },
  });
  if (G.v === v) fai({ t: 'fato' });
}

/* ---------- pannelli ---------- */
async function scegliGuida() {
  let r = null; await apri('D’ora in poi', [el('p', {}, 'Come vuoi giocare i compagni? Puoi cambiare idea quando vuoi, per ciascuno, con l’interruttore accanto al suo nome.'), el('div', { class: 'strade' }, [['manuale', 'Li guido io', 'Decidi tu ogni loro turno, anche per chi si unisce per poco.'], ['auto', 'Fanno da soli', 'Tu muovi solo il tuo personaggio.'], [null, 'Lascia com’è', 'Tieni gli interruttori come sono adesso.']].map(([k, t, d]) => bottone([el('strong', {}, t), el('span', {}, d)], () => { r = k; chiudiFinestra(); }, 'oggetto')))], { classe: 'media' }); return r;
}
/** Che cosa serve alla scheda oltre al personaggio. In battaglia non si lancia da qui. */
const intorno = () => ({ busto, avvisa, muovi: dallaScheda, fede: G.v.fede, io: G.st.protagonista, gruppo: G.v.gruppo, battaglia: G.q?.battaglia, magie: G.v.battaglia ? null : G.v.magie, borsa: { razioni: G.v.razioni, monete: G.v.monete ?? 0, pozioni: G.q?.battaglia?.pozioni ?? G.v.pozioni ?? 0, oggetti: G.v.oggetti || [] } });
/** Una mossa dalla scheda, che resta aperta e si aggiorna. */
const dallaScheda = async (m, id) => { if (await gioca(m)) pannelli.gruppo(id, true); };
const CONTROLLI = [['Spazio o clic', 'vai avanti, oppure salta un’animazione'], ['1-9', 'scegli una risposta o un’azione'], ['G, T, V, S', 'gruppo, taccuino, visioni, salvataggi'], ['Esc', 'annulla il bersaglio, chiudi, oppure apri il menu'], ['← → I O L', 'nel confronto: scorri, incalza, opponi, lascia perdere'], ['Frecce e Invio', 'in battaglia, con la mappa selezionata: cursore e conferma'], ['Tab, Q, E', 'in battaglia: scorri i bersagli dal più vicino'], ['?', 'in battaglia: come si legge la plancia, e la guida del turno'], ['F, C, + e −', 'fine turno, centra, ingrandisci e rimpicciolisci'], ['N, M', 'salta il turno dei nemici, salta fino a te'], ['A', 'accende e spegne l’audio'], ['R, P, X', 'le voci: riascolta, pausa, ferma'], ...(APP ? [['F11', 'schermo intero']] : [])];
function scegliDa(nome, titolo, voci, valore, cambia) { return el('fieldset', { class: 'scegli-da' }, el('legend', {}, titolo), Object.entries(voci).map(([k, t]) => el('label', {}, el('input', { type: 'radio', name: nome, value: k, checked: k === valore, onchange: () => cambia(k) }), el('span', {}, t)))); }
const applicaTesto = () => { document.documentElement.style.fontSize = (DIMENSIONI[preferenze.testo] || DIMENSIONI.normale)[1] + 'px'; dispatchEvent(new Event('resize')); };
const opzioniTesto = () => [scegliDa('testo', 'Dimensione del testo', Object.fromEntries(Object.entries(DIMENSIONI).map(([k, [t]]) => [k, t])), preferenze.testo, (k) => { preferenze.testo = k; ricorda(); applicaTesto(); }), voce.opzioniVista()];
const opzioniBattaglia = () => [scegliDa('vel', 'Turni automatici in battaglia', { lenta: 'Lenti', normale: 'Normali', veloce: 'Veloci' }, preferenze.velocita, (k) => { preferenze.velocita = k; ricorda(); const s = $('#velocita'); if (s) s.value = k; }), scegliDa('vista', 'Comandi in battaglia', { auto: 'Prima pochi, poi tutti', essenziale: 'Solo l’essenziale', completa: 'Sempre tutti' }, preferenze.vista || 'auto', (k) => { preferenze.vista = k === 'auto' ? undefined : k; ricorda(); G.battaglia?.rinfresca(); }), scegliDa('icone', 'Pulsanti dei comandi', { nomi: 'Icona e nome', sole: 'Solo icone' }, preferenze.soleIcone ? 'sole' : 'nomi', (k) => { preferenze.soleIcone = k === 'sole'; ricorda(); G.battaglia?.rinfresca(); })];
const tastiera = () => el('dl', { class: 'tasti' }, CONTROLLI.map(([k, t]) => [el('dt', {}, k), el('dd', {}, t)]));
/** Una voce dei menu: nome e una riga di spiegazione. */
const due = (t, d) => [el('strong', {}, t), ' ', el('small', {}, d)];
const quando = (ms) => (ms ? new Date(ms).toLocaleString('it-IT', { day: 'numeric', month: 'long', hour: '2-digit', minute: '2-digit' }) : '');
const pannelli = {
  async gruppo(id, fuoco = false) { const nodo = schedeDelGruppo(await ponte.schede(), id, intorno()), chiusa = apri('Il gruppo', nodo, { classe: 'larga' }); if (fuoco) nodo.fuoco(); return chiusa; },
  taccuino() { const v = G.v; return apri('Taccuino', el('div', { class: 'colonne' }, el('div', {}, el('h3', {}, 'Appunti'), v.diario.length ? [...v.diario].reverse().map((d) => el('p', { class: 'appunto' }, typeof d === 'string' ? d : d.testo)) : el('p', { class: 'mut' }, 'Ancora nessun appunto.'), v.cronaca?.length > 0 && [el('h3', {}, 'Diario dei viaggi'), [...v.cronaca].reverse().map((c) => el('p', { class: 'appunto giornata' }, el('b', {}, `Giorno ${c.giorno}, ${c.quando}`), el('small', {}, c.strada), el('span', {}, [c.frase, c.fatto].filter(Boolean).join(' '))))]), el('div', {}, el('h3', {}, 'Prove e oggetti'), v.oggetti.length ? v.oggetti.map((o) => el('p', { class: 'cosa-trovata' }, el('b', {}, o.nome), o.indizio && el('small', {}, 'indizio'), o.testo && el('span', {}, o.testo))) : el('p', { class: 'mut' }, 'Le tasche sono vuote.'), el('p', {}, `Monete: ${v.monete} · Pozioni: ${G.q.battaglia ? G.q.battaglia.pozioni : v.pozioni}${v.razioni === null || v.razioni === undefined ? '' : ` · Razioni: ${v.razioni}`}`))), { classe: 'larga' }); },
  visioni() {
    const l = G.st.visioni; if (!l.length) return apri('Album delle visioni', el('p', { class: 'mut' }, 'Nessuna visione, per ora. Quando l’acqua mostrerà qualcosa, resterà qui.'), { classe: 'media' });
    const p = apri('Album delle visioni', el('div', { class: 'album' }, l.map((v, i) => { const nota = el('figcaption', {}), r = el('div', { class: 'quadro', role: 'img', 'aria-label': `Visione ${i + 1}` }); setTimeout(() => riempiVisione(r, v.evento, v.riserva, nota)); return el('figure', {}, r, nota); })), { classe: 'larga' }); return p;
  },
  async salvataggi() {
    const corpo = el('div', { class: 'posti' }, el('p', { class: 'mut' }, 'Leggo i salvataggi…')), id = G.st.id, sola = G.st.modo === 'senza_ritorno', io = scheda(G.st.protagonista), altre = el('div', { class: 'partite' });
    const attesa = apri('Salvataggi', [el('section', { class: 'mia-partita' }, el('div', { class: 'di-chi' }, faccia(volto(io), io.nome), el('div', {}, el('h3', {}, io.nome), el('p', { class: 'mut' }, sola ? 'Partita «Senza ritorno»: si salva da sola dopo ogni mossa, sempre nello stesso salvataggio. Puoi chiudere quando vuoi: riprenderai da qui.' : 'La partita si salva già da sola dopo ogni mossa. Qui tieni i punti a cui vuoi poter tornare.'), el('p', { class: 'mut' }, `Difficoltà: ${nomeLivello(G.st.difficolta)}`))), !sola && corpo), altre], { classe: 'larga' });
    const elenco = async () => {
      const l = await archivio.partite(), p = l.find((q) => q.id === id), miei = (p?.posti || []).filter((q) => q.posto !== 'auto').sort((x, y) => y.ms - x.ms), resto = l.filter((q) => q.id !== id); if (!altre.isConnected) return;
      const vai = async (q, posto) => { if (await conferma(`Passi alla partita di ${nomeEroe(resto.find((x) => x.id === q))}? ${archivio.scritta ? 'Questa è già salvata: la ritrovi qui.' : 'Le ultime mosse di questa non sono ancora salvate.'}`, 'Passa', false)) { chiudiFinestra(); riprendi(q, posto); } };
      altre.replaceChildren(...(resto.length ? [el('h3', {}, 'Le altre partite'), ...resto.map((q) => cartaPartita(q, vai, elenco))] : [])); if (sola) return;
      const opera = async (f, ok) => { try { await f(); avvisa(ok); } catch (e) { avvisa('Non riuscito: ' + e.message, 'err'); } await elenco(); };
      corpo.replaceChildren(archivio.fuori && el('p', { class: 'stato' }, 'Il server non risponde: per ora non si può salvare.') || '', bottone('Nuovo salvataggio', () => opera(() => archivio.salva('nuovo'), 'Partita salvata.'), 'pri', { disabled: archivio.fuori }), ...miei.map((q) => { const n = q.posto, nome = `«${q.titolo || 'Senza titolo'}», ${quando(q.ms)}`;
        return el('div', { class: 'posto' }, el('div', {}, el('strong', {}, q.titolo || 'Senza titolo'), el('span', {}, [q.luogo, quando(q.ms)].filter(Boolean).join(' · '))),
          bottone('Carica', async () => { if (await conferma(`Torni a ${nome}? La partita ripartirà da lì.`, 'Carica', false)) { chiudiFinestra(); riprendi(id, n); } }), bottone('Sovrascrivi', async () => { if (await conferma(`Sovrascrivi ${nome}? Al suo posto ci sarà la partita di adesso.`, 'Sovrascrivi')) opera(() => archivio.salva(n), 'Salvataggio sovrascritto.'); }, '', { disabled: archivio.fuori }), bottone('Elimina', async () => { if (await conferma(`Elimini ${nome}?`, 'Elimina')) opera(() => archivio.elimina(id, n), 'Salvataggio eliminato.'); }, 'piano')); }));
    }; elenco(); return attesa;
  },
  /** I quattro livelli, durante la partita. In «Senza ritorno» si guardano soltanto. */
  difficolta() {
    const ferma = G.st.modo === 'senza_ritorno', nota = el('p', { class: 'nota-livello', role: 'status' }), detto = (t) => { nota.textContent = t; };
    detto(ferma ? 'In «Senza ritorno» la difficoltà si sceglie all’inizio e non cambia: ogni scelta vale fino alla fine.' : 'Il cambio vale subito. Uno scontro già cominciato finisce com’è.');
    const scelte = livelli(G.st.difficolta, async (k) => {
      if (await gioca({ t: 'difficolta', livello: k })) { const e = G.q.eventi.find((x) => x.t === 'difficolta'); return detto(`Adesso: ${nomeLivello(k)}. ${e?.dopo ? 'Questo scontro finisce com’è cominciato: vale dal prossimo.' : 'Vale da subito.'}`); }
      const vera = scelte.querySelector(`[value="${G.st?.difficolta}"]`); if (vera) vera.checked = true; detto('Adesso non si può: aspetta che finisca la mossa in corso.');
    }, ferma);
    return apri('Difficoltà', [scelte, nota], { classe: 'larga' });
  },
  /** Le opzioni, ognuna nella sua pagina. Si aprono dalla pausa e dal menu iniziale. */
  opzioni() {
    const qui = () => pannelli.opzioni(), va = (t, d, vai, classe = '') => bottone(due(t, d), () => { torna = qui; vai(); }, classe);
    torna = G.st ? () => pannelli.menu() : null;
    return apri('Opzioni', el('div', { class: 'menu-pausa' }, va('Audio', 'Voci, musica, effetti', voce.pannello), va('Testo e vista', 'Grandezza, contrasto', () => apri('Testo e vista', opzioniTesto(), { classe: 'media' })), va('Battaglia', 'Velocità e comandi', () => apri('Battaglia', opzioniBattaglia(), { classe: 'media' })),
      !INSTALLATO && va('Schermo', 'Intero, o come app', () => pannelli.schermo(), 'dal-telefono'), va('Tastiera', 'I tasti rapidi', () => apri('Tastiera', tastiera(), { classe: 'media' }), 'da-tastiera')), { classe: 'stretta' });
  },
  /** Senza la barra del browser: subito, a schermo intero, oppure installando il gioco. */
  schermo() { return apri('Schermo', paginaSchermo(avvisa, bottone, chiudiFinestra), { classe: 'stretta' }); },
  /** Il menu di pausa: prima «Riprendi» e «Salva», poi le voci, ognuna nella sua pagina. */
  menu() {
    torna = null; const sola = G.st.modo === 'senza_ritorno', va = (t, d, k, classe = '') => bottone(due(t, d), () => { torna = () => pannelli.menu(); pannelli[k](); }, classe);
    const stato = archivio.scritta ? 'La partita è già salvata.' : 'Le ultime mosse non sono ancora salvate.';
    const salvaOra = bottone(due('Salva la partita', archivio.fuori ? 'Il server non risponde: per ora non si può.' : archivio.scritta ? 'Tieni questo punto, per poterci tornare.' : stato), async () => {
      salvaOra.disabled = true;
      try { await archivio.salva('nuovo'); salvaOra.replaceChildren(...due('Partita salvata ✓', 'La trovi in «Salvataggi».')); salvaOra.classList.add('fatto'); annuncia('Partita salvata.'); } catch (e) { salvaOra.disabled = false; avvisa('Non riuscito: ' + e.message, 'err'); }
    }, 'pri salva', { disabled: archivio.fuori });
    return apri('Pausa', el('div', { class: 'menu-pausa' }, bottone(el('strong', {}, 'Riprendi'), chiudiFinestra, 'largo', { autofocus: true }), sola ? el('p', { class: 'mut largo' }, `Partita «Senza ritorno»: si salva da sola dopo ogni mossa. ${stato}`) : salvaOra,
      va('Salvataggi', 'Carica o elimina', 'salvataggi'), va('Difficoltà:', nomeLivello(G.st.difficolta), 'difficolta'), va('Gruppo', 'Le schede', 'gruppo', 'dal-telefono'), va('Taccuino', 'Appunti e oggetti', 'taccuino', 'dal-telefono'), va('Visioni', 'L’album', 'visioni', 'dal-telefono'), va('Opzioni', 'Testo, audio, battaglia', 'opzioni', 'opzioni'),
      bottone('Torna al menu iniziale', () => { chiudiFinestra(); menuIniziale(); }, 'largo piano')), { classe: 'stretta' });
  },
};
barra.addEventListener('click', (e) => { const p = e.target.closest('[data-apri]')?.dataset.apri; if (p && !G.bloccata && !G.sospesa) pannelli[p](); });

/* ---------- menu iniziale ---------- */
const nomeEroe = (p) => p.nome || preferenze.nomi[p.id]?.nome || (p.proprio ? 'Il tuo personaggio' : G.pronti.find((q) => q.id === p.protagonista)?.intero || '');
const voltoEroe = (p) => (p.ritratto !== undefined ? p.ritratto : preferenze.nomi[p.id] ? preferenze.nomi[p.id].ritratto : p.proprio ? null : p.protagonista);
function lascia_partita() { G.giro++; fede.chiudiAvviso(); fede.segui(null); palco.svuota(); G.battaglia?.chiudi(); Object.assign(G, { q: null, st: null, v: null, battaglia: null, occupato: false, bloccata: false, sospesa: false, acqua: null, coda: Promise.resolve() }); barra.hidden = true; document.title = 'La campana di Merenvale'; }
async function menuIniziale() {
  lascia_partita(); scordaQui(); const giro = G.giro; document.body.dataset.vista = 'inizio'; sfondo('piazza'); gioco.replaceChildren(scorta.campana()); const l = await archivio.partite(); if (giro !== G.giro) return; const ultima = l.find((p) => !p.finita), a = ultima?.posti.reduce((x, y) => (y.ms > x.ms ? y : x));
  gioco.replaceChildren(el('div', { class: 'inizio' }, el('p', { class: 'sopra' }, 'Un’avventura da giocare in solitaria'), el('h1', {}, 'La campana di Merenvale'), el('p', { class: 'motto' }, 'A Brel la fontana fa rumore di campana. In paese non ci sono campane.'),
    el('div', { class: 'voci' }, ultima && bottone([el('strong', {}, 'Continua'), el('span', {}, `${nomeEroe(ultima)}, ${a.titolo || a.luogo || ''}`), el('small', {}, `${nomeModo[ultima.modo] || ''} · ${nomeLivello(ultima.difficolta)} · ${quando(a.ms)}`)], () => riprendi(ultima.id, a.posto), 'voce pri', { autofocus: true }), bottone(el('strong', {}, 'Nuova partita'), () => paginaNuova(), 'voce' + (ultima ? '' : ' pri')), bottone(el('strong', {}, 'Carica'), () => elencoPartite(), 'voce', { disabled: !l.length }), bottone(el('strong', {}, 'Opzioni e comandi'), () => pannelli.opzioni(), 'voce'), !INSTALLATO && bottone(el('strong', {}, 'Installa il gioco'), () => { torna = null; pannelli.schermo(); }, 'voce dal-telefono'), bottone(el('strong', {}, 'Audio'), voce.pannello, 'voce'), APP && !globalThis.MERENVALE_SEPARATO /* su computer il launcher è un altro programma */ && bottone(el('strong', {}, 'Launcher'), () => launcher.mostra().then(menuIniziale), 'voce')),
    archivio.fuori && el('p', { class: 'stato' }, 'Il server non risponde: le partite si vedranno quando torna.')));
}
/** Il segno nell’angolo di una scheda: cerchietto vuoto, oppure spunta piena con «Scelto». Lo stato vero sta nel pulsante di scelta. */
const segnoScelta = () => el('span', { class: 'scelto', 'aria-hidden': 'true' }, el('i', {}), el('b', {}, 'Scelto'));
const MODI = [['normale', 'Normale', ['Puoi salvare quando vuoi e ricaricare un salvataggio precedente.', 'Se tutto il gruppo cade, vi risvegliate feriti e potete continuare.']], ['senza_ritorno', 'Senza ritorno', ['Ogni mossa aggiorna lo stesso salvataggio. Non puoi rifare scelte o tiri.', 'Se muore un compagno, lo perdi. Se muori tu, la partita finisce.']]];
/** Le schede dei livelli di difficoltà: i nomi e i testi arrivano dal server. */
const livelli = (scelto, cambia, ferma = false) => el('fieldset', { class: 'modi gradi', disabled: ferma }, el('legend', {}, 'Quanto dev’essere difficile?'), G.storia.difficolta.map((l) => el('label', { class: 'modo' }, el('input', { type: 'radio', name: 'difficolta', value: l.id, checked: l.id === scelto, onchange: () => cambia(l.id) }), el('span', {}, segnoScelta(), el('strong', {}, l.nome), el('span', {}, l.testo)))));
function paginaNuova(chi = null, modo = 'normale', livello = G.storia.predefinita) {
  G.giro++; document.body.dataset.vista = 'nuova'; const vai = el('button', { type: 'submit', class: 'pri grande', disabled: true }), breve = el('p', { class: 'in-breve', role: 'status' }), nota = el('p', { class: 'nota-livello', role: 'status' }), scritta = () => { nota.textContent = modo === 'senza_ritorno' ? 'In «Senza ritorno» resta questa fino alla fine.' : 'Puoi cambiarla quando vuoi, dal menu di pausa.'; vai.disabled = !chi; vai.textContent = !chi || chi === 'proprio' ? 'Avanti' : 'Comincia'; breve.replaceChildren(!chi ? 'Scegli chi vuoi essere' : chi === 'proprio' ? 'Personaggio tuo' : G.pronti.find((p) => p.id === chi).intero, chi ? el('span', {}, ` · ${MODI.find(([k]) => k === modo)[1]} · ${nomeLivello(livello)}`) : ''); }, radio = (v) => el('input', { type: 'radio', name: 'eroe', value: v, checked: v === chi, onchange: () => { chi = v; scritta(); } }); scritta();
  const eroi = el('fieldset', {}, el('legend', {}, 'Chi sei?'), el('label', { class: 'eroe proprio' }, radio('proprio'), el('span', {}, segnoScelta(), el('span', { class: 'segno', 'aria-hidden': 'true' }, '+'), el('span', {}, el('strong', {}, 'Crea il tuo personaggio'), el('span', { class: 'invito' }, 'Razza, classe, passato, nome e ritratto li decidi tu, un passo alla volta. Il resto è già pronto, e puoi cambiarlo.')))), el('p', { class: 'sotto-titolo' }, 'Oppure gioca un personaggio pronto'),
    el('div', { class: 'pronti' }, G.pronti.map((p) => el('label', { class: 'eroe' }, radio(p.id), el('span', { class: 'carta-eroe' }, segnoScelta(), busto(p.id, p.nome), el('span', { class: 'detto' }, el('strong', {}, p.intero), el('em', {}, `${p.classe}, ${p.razza.toLowerCase()}`), ...EROI[p.id].map((r) => el('span', {}, r))))))));
  const modi = el('fieldset', { class: 'modi' }, el('legend', {}, 'Come vuoi giocare?'), MODI.map(([k, t, d]) => el('label', { class: 'modo' }, el('input', { type: 'radio', name: 'modo', value: k, checked: k === modo, onchange: () => { modo = k; scritta(); } }), el('span', {}, segnoScelta(), el('strong', {}, t), ...d.map((r) => el('span', {}, r))))));
  gioco.replaceChildren(el('form', { class: 'nuova', onsubmit: (e) => { e.preventDefault(); if (chi === 'proprio') paginaCrea(modo, livello); else avvia(chi, modo, livello); } }, eroi, el('div', { class: 'come' }, modi, el('div', {}, livelli(livello, (k) => { livello = k; scritta(); }), nota)), el('div', { class: 'riga' }, breve, bottone('Indietro', menuIniziale), vai))); gioco.querySelector('[name=eroe]:checked, [name=eroe]').focus({ preventScroll: true });
}
const avvia = (...a) => comincia(...a).catch((e) => { avvisa('Non riesco a cominciare: ' + e.message, 'err'); menuIniziale(); });

/* ---------- creazione del personaggio ---------- */
async function paginaCrea(modo, livello) {
  const giro = ++G.giro; document.body.dataset.vista = 'nuova';
  await creazione({ gioco, vivo: () => giro === G.giro, bottone, busto, avvisa, apri, schedaIntera: (p) => schedaIntera(p, { busto }), archivio, indietro: () => paginaNuova('proprio', modo, livello), comincia: (inizio, scelte) => avvia(inizio, modo, livello, scelte) });
}
async function comincia(protagonista, modo, difficolta, proprio = null) {
  lascia_partita(); gioco.replaceChildren(scorta.campana()); const caso = crypto.getRandomValues(new Uint32Array(3)), id = 'p' + Date.now().toString(36) + caso[0].toString(36);
  const q = await ponte.nuova({ protagonista, modo, difficolta, seme: caso[1] | 0, id, proprio }); await entra(q, true); if (G.q === q) for (const e of q.eventi) if (e.t === 'visione') chiediVisione(e.evento);
}
async function entra(q, nuova, posto = 'auto', qui = null) { G.giro++; G.entrata = Date.now(); prendi(q); G.posto = posto; const io = scheda(q.st.protagonista) || {}; preferenze.nomi[q.st.id] = { nome: io.intero || io.nome || preferenze.nomi[q.st.id]?.nome, ritratto: q.st.proprio ? io.ritratto || null : q.st.protagonista }; ricorda(); if (nuova) { G.occupato = true; await salva(); if (G.q !== q) return; G.occupato = false; } await disegna(nuova, qui?.passi === q.st.passi ? Math.min(qui.blocco, q.vista.blocchi?.length || 0) : 0); }
async function riprendi(id, posto = 'auto', qui = null) {
  lascia_partita(); const giro = G.giro;
  try {
    const q = await archivio.carica(id, posto), { st } = q; if (giro !== G.giro) return;
    if (q.avviso) avvisa(q.avviso); else if (st.storia !== G.storia.versione) avvisa('La storia è stata aggiornata da quando hai salvato: qualche dettaglio può cambiare.'); await entra(q, false, posto, qui);
    for (const v of st.visioni) archivio.visione(st.id, v.evento).then((r) => { if (r.stato === 'assente' && !archivio.fuori && G.st?.id === st.id) archivio.chiediVisione(st.id, v.evento, v.prompt); });
  } catch (e) {
    if (giro !== G.giro) return;
    avvisa('Non riesco a caricare: ' + e.message, 'err'); menuIniziale();
  }
}
/** Una partita nell’elenco: chi è, com’è messa e i suoi salvataggi. */
const cartaPartita = (q, vai, riempi) => { const n = nomeEroe(q); return el('section', { class: 'partita' }, faccia(voltoEroe(q), n), el('div', {}, el('h3', {}, n), el('p', { class: 'mut' }, [nomeModo[q.modo], nomeLivello(q.difficolta), q.finita && 'finita'].filter(Boolean).join(' · ')), el('ul', {}, [...q.posti].sort((x, y) => (x.posto === 'auto' ? -1 : y.posto === 'auto' ? 1 : y.ms - x.ms)).map((s) => el('li', {}, bottone([el('b', {}, s.posto === 'auto' ? 'Automatico' : 'Salvato'), el('span', {}, s.titolo || s.luogo || ''), el('small', {}, quando(s.ms))], () => vai(q.id, s.posto)))))), el('div', { class: 'atti' }, q.posti.length > 0 && bottone('Carica', () => vai(q.id, [...q.posti].sort((x, y) => y.ms - x.ms)[0].posto), 'pri'), bottone('Elimina', async () => { if (!(await conferma(`Elimini la partita di ${n} con tutti i suoi salvataggi?`, 'Elimina'))) return; try { await archivio.elimina(q.id); delete preferenze.nomi[q.id]; ricorda(); avvisa('Partita eliminata.'); } catch (e) { avvisa('Non riuscito: ' + e.message, 'err'); } riempi(); }, 'piano'))); };
async function elencoPartite() {
  const corpo = el('div', { class: 'partite' }), p = apri('Carica una partita', corpo, { classe: 'larga' });
  const riempi = async () => {
    const l = await archivio.partite(); if (!corpo.isConnected) return; const vai = (id, posto) => { chiudiFinestra(); riprendi(id, posto); };
    corpo.replaceChildren(...(l.length ? l.map((q) => cartaPartita(q, vai, riempi)) : [el('p', { class: 'mut' }, 'Nessuna partita salvata.')]));
  }; riempi(); await p; if (!G.st && document.body.dataset.vista === 'inizio') { const l = await archivio.partite(); if (!G.st && document.body.dataset.vista === 'inizio' && !l.length) menuIniziale(); }
}

/* ---------- tastiera e clic ---------- */
document.addEventListener('keydown', (e) => {
  if (e.ctrlKey || e.altKey || e.metaKey || aperta() || !G.st || G.bloccata || G.sospesa) return; const su = e.target, scrive = /^(INPUT|SELECT|TEXTAREA)$/.test(su.tagName), k = e.key.toLowerCase(); if (scrive && k !== 'escape') return;
  if ((k === ' ' || k === 'enter') && su.closest?.('button')) return; // il pulsante fa da sé
  if (k === 'escape' && fede.chiudiAvviso()) return e.preventDefault(); if (G.battaglia?.tasto(e)) return e.preventDefault(); if (k === 'escape') { e.preventDefault(); return void pannelli.menu(); }
  const p = { g: 'gruppo', t: 'taccuino', v: 'visioni', s: 'salvataggi' }[k]; if (p) { e.preventDefault(); return void pannelli[p](); } if (G.v.tipo === 'battaglia' || G.v.tipo === 'viaggio' || G.occupato) return;
  if (k === ' ' || k === 'enter') { e.preventDefault(); return avanza(); }
  if (G.v.tipo === 'confronto' && G.blocco >= (G.v.blocchi?.length || 0)) { const i = { arrowleft: 0, i: 1, o: 2, arrowright: 3, l: 4 }[k] ?? (/^[1-5]$/.test(k) ? k - 1 : -1), a = azioniConfronto(G.v.confronto)[i]; if (a && !a[3]) { e.preventDefault(); a[2](); } return; }
  if (k === 'arrowleft') { e.preventDefault(); return indietro(); }
  if (/^[1-9]$/.test(k)) { const b = gioco.querySelectorAll('.scelta, .strade .oggetto')[k - 1]; if (b) { e.preventDefault(); b.click(); } }
});
gioco.addEventListener('click', (e) => { if (Date.now() - G.entrata < 600) return; if (G.v && G.v.tipo !== 'battaglia' && !e.target.closest('button, a, .scelte, .foglio, .comandi-confronto, .testo p') && !String(getSelection())) avanza(); });

// Cambiando la finestra il testo si ridivide; se la pagina aperta resta uguale non si tocca, così la voce non ricomincia.
let attesaMisura = 0; const rimisura = () => { clearTimeout(attesaMisura); attesaMisura = setTimeout(ridividi, 60); }; addEventListener('resize', rimisura);
function ridividi() {
  const v = G.v, n = v?.blocchi?.length || 0; if (!n || v.tipo === 'battaglia' || (G.blocco >= n && v.tipo !== 'scena')) return; if (document.body.dataset.passaggio) return rimisura(); if (!gioco.querySelector('.scena .testo')) return;
  const p = G.pagine?.v === v && G.pagine.l, allaFine = !!gioco.querySelector('.scelte'), l = impagina(v); if (JSON.stringify(p) === JSON.stringify(l) ) return; if (G.segno?.v !== v || G.segno.dopo !== G.blocco) G.segno = { v, prima: G.blocco }; G.blocco = allaFine ? n : G.segno.prima; voce.stessaScena(); pagina(); G.segno.dopo = G.blocco; // il punto resta quello scelto da chi legge, anche dopo più misure
}

/* ---------- sul telefono ---------- */
telefono.avvia({
  // in partita vale Esc: lascia stare ciò che si stava scegliendo, oppure apre la pausa; «Riprendi» è di nuovo il tasto indietro
  indietro() {
    if (G.st) { document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true })); return true; }
    const b = document.body.dataset.vista === 'nuova' && [...gioco.querySelectorAll('button')].find((x) => x.textContent === 'Indietro'); if (b) b.click(); return !!b || launcher.indietro();
  },
  daParte(si) { voce.daParte(si); if (si) finita(); else launcher.tornato(); },
});

/* ---------- avvio ---------- */
applicaTesto(); suoni.avvia(voce.aggiungiAudio);
voce.avvia({ apri, avvisa, suoni, avanti: avanza, ancora: () => !!G.v && G.v.tipo !== 'battaglia' && (G.fine < (G.v.blocchi?.length || 0) || restaScelta()), suTesto, io: () => { const p = G.v && scheda(G.st.protagonista); return p ? { nome: p.nome, genere: p.genere, proprio: !!G.st.proprio } : {}; } });
(async () => {
  if (APP) await launcher.avvia({ apri, avvisa, bottone, finita }, !!leggiQui()?.id);
  await scorta.iniziale(gioco); const nome = new URLSearchParams(location.search).get('storia'); G.vera = !nome;
  try { G.storia = await ponte.apri(nome && /^[\w-]+$/.test(nome) ? nome : null); G.pronti = await ponte.pronti(); usaScene(G.storia.scene); usaRegia(G.storia.regia); }
  catch (e) { document.body.dataset.vista = 'inizio'; gioco.replaceChildren(el('div', { class: 'inizio' }, el('h1', {}, 'La campana di Merenvale'), el('p', { class: 'stato' }, APP ? 'Non riesco ad aprire la storia. ' + e.message : 'Non riesco ad aprire la storia. Controlla che lo Studio sia acceso e riprova.'), bottone('Riprova', () => location.reload(), 'pri'))); return; }
  const qui = leggiQui(); if (qui?.id) await riprendi(qui.id, qui.posto, qui); else await menuIniziale(); scorta.resto();
})();
