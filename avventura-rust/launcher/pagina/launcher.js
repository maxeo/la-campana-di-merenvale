// La pagina del launcher per computer. Il lavoro lo fa il programma (src/direttore.rs): qui si chiede, si mostra e si decide che cosa far partire da sé.
import { CREDITI } from './crediti.js';
import { pieno, racconta } from './racconto.js';

const $ = (s) => document.querySelector(s), APP = window.__TAURI__.core, finestra = (azione) => APP.invoke('finestra', { azione });
const el = (tag, attr = {}, ...figli) => { const e = document.createElement(tag); for (const [k, v] of Object.entries(attr)) if (k.startsWith('on')) e[k] = v; else if (v !== false && v != null) e.setAttribute(k, v === true ? '' : v); e.append(...figli.flat().filter((x) => x || x === 0)); return e; };
const CHIAVE = 'merenvale:launcher-computer', pref = { controlla: true, chiudi: true, subito: false, fermo: false }; // fermo: chi gioca ha fermato lo scaricamento, e finché non lo riprende non riparte da sé
try { Object.assign(pref, JSON.parse(localStorage.getItem(CHIAVE))); } catch { /* restano quelle di partenza */ }
const ricorda = (x) => { Object.assign(pref, x); try { localStorage.setItem(CHIAVE, JSON.stringify(pref)); } catch { /* vale finché il launcher è aperto */ } };
const NOMI = { immagini: 'Immagini', suoni: 'Musica ed effetti', voci: 'Voci' }, mega = (b) => Math.max(1, Math.round(b / 1e6)) + ' MB', giorno = (d) => (d ? new Date(d).toLocaleDateString('it', { day: 'numeric', month: 'long', year: 'numeric' }) : ''), somma = (l, k) => l.reduce((n, g) => n + g[k], 0);
/** Scrive solo se cambia: un lettore di schermo rilegge ogni volta che si tocca. */
const scrivi = (e, t) => { if (e.textContent !== t) e.textContent = t; };

/* ---------- le copertine ---------- */
const NOMI_COPERTINE = ['molo', 'fontana', 'bivacco', 'giardini', 'scogliera'], ferma = matchMedia('(prefers-reduced-motion: reduce)');
let qui = Math.floor(Math.random() * NOMI_COPERTINE.length), giro = 0;
const carica = async (i) => { const box = $('#copertine'), c = box.querySelector(`[data-c="${i}"]`) || box.appendChild(el('img', { 'data-c': i, alt: '', draggable: 'false', src: `copertine/${NOMI_COPERTINE[i]}.avif` })); await c.decode().catch(() => {}); return c; };
/** La prossima si vede solo quando è pronta; a finestra nascosta o col movimento ridotto non cambia niente. */
async function avanti() { if (document.hidden || ferma.matches) return; const i = (qui + 1) % NOMI_COPERTINE.length, c = await carica(i); if (document.hidden || ferma.matches) return; for (const x of $('#copertine').children) x.classList.toggle('si', x === c); qui = i; }
function gira() { clearInterval(giro); if (!document.hidden && !ferma.matches) giro = setInterval(avanti, 14000); }
document.addEventListener('visibilitychange', gira); ferma.addEventListener('change', gira);

/* ---------- lo stato ---------- */
let ora = null, orologio = 0, spinto = false;
const gruppi = () => ora.contenuti?.gruppi || [], mancano = () => gruppi().filter((g) => g.stato !== 'pronti'), giocabile = () => !!ora.gioco && gruppi().every((g) => !g.obbligatorio || g.stato === 'pronti'), lavora = () => !!ora.contenuti?.lavora, /* si è fermato con un errore mentre gli altri vanno avanti */ fermi = () => gruppi().some((g) => g.errore && !g.corso);
async function chiedi(azione, altro = {}) {
  try { ora = await APP.invoke('launcher', { azione, ...altro }); } catch (e) { scrivi($('#titolo'), 'Il launcher non risponde. Chiudilo e riaprilo.'); scrivi($('#sotto'), String(e)); return; }
  disegna(); clearTimeout(orologio);
  // mentre si lavora si guarda spesso; a gioco aperto ogni tanto, per accorgersi quando si chiude
  const occupato = ora.lavoro || lavora() || ora.storia?.lavora || ora.cercato === 'corso'; orologio = setTimeout(() => chiedi('stato'), occupato ? 250 : ora.aperto ? 2000 : 5000);
  if (!ora.lavoro) daSe();
}
/** Ciò che parte da solo: una volta cerca le versioni nuove, scarica quello che manca, e se si vuole apre il gioco. */
let cercato = false, apri = pref.subito, ultimo = '';
function daSe() {
  if (!cercato) { cercato = true; if (pref.controlla) chiedi('cerca'); }
  // un errore non si riprova da solo all’infinito: si riparte quando cambia il gioco installato, o si preme
  const chiave = `${ora.gioco} ${ora.aperto}`;
  if (!pref.fermo && !ora.aperto && !lavora() && mancano().length && ultimo !== chiave) { ultimo = chiave; chiedi('scarica'); }
  if (apri && ora.cercato !== 'corso') { apri = false; if (giocabile() && (!ora.nuova || ora.nuova.guasta) && !ora.male && !ora.aperto) gioca(); }
}
const gioca = (quale) => chiedi('gioca', { quale, chiudi: pref.chiudi, resto: !pref.fermo }), scarica = () => { ricorda({ fermo: false }); ultimo = ''; return chiedi('scarica'); }, smetti = () => { if (lavora()) ricorda({ fermo: true }); return chiedi('annulla'); };

/* ---------- la barra in basso ---------- */
/** Una corsa sola su tutto ciò che si sta scaricando, anche più cose insieme, e non torna mai indietro finché il lavoro è quello. */
let corsa = { chi: '', cento: 0 };
function percento() {
  let chi = '', fatti = 0, totale = 0;
  if (['scarica', 'installa', 'launcher', 'verifica', 'prepara'].includes(ora.lavoro)) [chi, fatti, totale] = [ora.lavoro === 'installa' ? 'scarica' : ora.lavoro, ora.fatti, ora.totale];
  else if (lavora()) { const v = gruppi().filter((g) => g.corso === 'verifica'); [chi, fatti, totale] = v.length ? ['verifica di ' + v[0].nome, v[0].fatti, v[0].totale] : ['contenuti', pieno(), 100]; }
  if (!chi) { corsa = { chi: '', cento: 0 }; return null; }
  if (corsa.chi !== chi) corsa = { chi, cento: 0 };
  corsa.cento = Math.max(corsa.cento, totale ? Math.min(100, fatti / totale * 100) : 0); return corsa.cento;
}
const TITOLI = { prepara: 'Preparo il gioco', installa: 'Scompatto il gioco nuovo', launcher: 'Installo il launcher nuovo', verifica: 'Controllo i file', apre: 'Apro il gioco' };
/** [titolo, riga sotto, è un guaio] */
function momento() {
  const servono = mancano().filter((g) => g.obbligatorio), poi = mancano().filter((g) => !g.obbligatorio), attivi = gruppi().filter((g) => g.corso === 'scarica'), errori = gruppi().filter((g) => g.errore), n = ora.nuova;
  const senza = poi.length ? `Puoi già giocare: per ora ${[poi.some((g) => g.nome === 'suoni' && g.stato === 'assenti') && 'niente musica', poi.some((g) => g.nome === 'voci' && g.stato === 'assenti') && 'legge la voce del dispositivo'].filter(Boolean).join(', e ') || 'si usano i file di prima'}.` : '';
  if (ora.lavoro === 'scarica') return [`Scarico la versione ${n?.versione || 'nuova'}: ${mega(Math.min(ora.fatti, n?.byte || ora.fatti))} di ${mega(n?.byte || ora.totale)}`, 'Le partite restano.'];
  if (ora.lavoro === 'launcher') return [TITOLI.launcher, 'Si chiude e si riapre da sé.'];
  if (ora.lavoro === 'installa') return [TITOLI.installa, 'Ancora un momento.'];
  if (ora.lavoro) return [TITOLI[ora.lavoro], ''];
  if (ora.detto) return [ora.detto, n ? `C’è la versione ${n.versione}.` : '', ora.male];
  if (ora.aperto) return ['Il gioco è aperto', 'Quello che manca lo scarica lui mentre giochi.'.repeat(mancano().length ? 1 : 0)];
  if (!ora.gioco) return ora.cercato === 'corso' ? ['Cerco il gioco…', ''] : n ? [`Il gioco è pronto da scaricare: ${mega(n.byte)}`, ''] : ['Il gioco non c’è ancora', ora.perche || 'Serve Internet per scaricarlo.', true];
  if (attivi.length) { const chi = attivi.map((g) => ({ immagini: 'le immagini', suoni: 'la musica', voci: 'le voci' })[g.nome] || g.nome).join(' e '); return [`Scarico ${chi}: ${mega(somma(attivi, 'fatti'))} di ${mega(somma(attivi, 'totale'))}`, servono.length ? 'Poi si può giocare, mentre arrivano musica e voci.' : errori.length ? `${NOMI[errori[0].nome]}: ${errori[0].errore}` : senza]; }
  if (lavora()) return [gruppi().some((g) => g.corso === 'verifica') ? TITOLI.verifica : 'Preparo i file', ''];
  if (n?.guasta) return [`La versione ${n.versione} qui non si era aperta`, 'Puoi riprovarla, o giocare con quella che hai.'];
  if (n) return [`È uscita la versione ${n.versione}`, `Da scaricare: ${mega(n.byte)}. Le partite restano.`];
  if (servono.length) return [`Servono le immagini: ${mega(somma(servono, 'mancano'))}`, servono.find((g) => g.errore)?.errore || (poi.length ? `Poi musica e voci, ${mega(somma(poi, 'mancano'))}, mentre giochi.` : ''), !!servono.find((g) => g.errore)];
  if (poi.length) return [`Mancano ${poi.map((g) => ({ suoni: 'musica ed effetti', voci: 'le voci' })[g.nome] || g.nome).join(' e ')}: ${mega(somma(poi, 'mancano'))}`, errori[0]?.errore || senza];
  if (ora.cercato === 'male') return ['Il gioco è pronto', ora.perche];
  return [ora.cercato === 'bene' ? 'Tutto aggiornato' : 'Il gioco è pronto', `Versione ${ora.gioco}`];
}
function basso() {
  racconta(ora, frase); const c = percento(), barra = $('#barra'), [titolo, sotto, male] = momento(); barra.hidden = c === null; if (c !== null) { barra.firstElementChild.style.width = c + '%'; barra.setAttribute('aria-valuenow', Math.floor(c)); }
  scrivi($('#cento'), c === null ? '' : Math.floor(c) + '%'); scrivi($('#titolo'), titolo); scrivi($('#sotto'), sotto); $('.stato').classList.toggle('male', !!male);
  const via = $('#via'), altro = $('#altro'), n = !ora.aperto && ora.nuova, scaricando = ora.lavoro === 'scarica', era = via.disabled;
  const [testo, fai, si] = n && !n.guasta && !ora.lavoro ? ['Aggiorna', () => chiedi('aggiorna'), true] : ora.aperto ? ['Torna al gioco', () => gioca(), !ora.lavoro] : ['Gioca', () => gioca(), giocabile() && (!ora.lavoro || ora.lavoro === 'scarica') && !(lavora() && gruppi().some((g) => g.corso === 'verifica'))];
  scrivi(via, testo); via.onclick = fai; via.disabled = !si; if (era && si && document.activeElement === document.body) via.focus({ preventScroll: true, focusVisible: false });
  const [t2, fai2] = scaricando || lavora() ? ['Ferma', smetti] : n && !ora.lavoro && giocabile() ? n.guasta ? ['Riprova ad aggiornare', () => chiedi('aggiorna')] : ['Gioca senza aggiornare', () => gioca()] : !ora.lavoro && !ora.aperto && ora.gioco && mancano().length ? [gruppi().some((g) => g.errore) ? 'Riprova' : 'Scarica', scarica] : !ora.gioco && !ora.lavoro && ora.cercato !== 'corso' && !n ? ['Riprova', () => chiedi('cerca')] : ['', null];
  const fuoco = document.activeElement === altro; scrivi(altro, t2); altro.onclick = fai2; altro.hidden = !t2; if (fuoco && altro.hidden) via.focus();
}
let detta = { testo: '' };
/** La frase di prima si spegne, poi si accende quella nuova. */
function frase(t) { if (t.testo === detta.testo) return; detta = t; const r = $('#racconto'); r.style.opacity = 0; setTimeout(() => { r.textContent = detta.testo; r.classList.toggle('male', !!detta.errore); r.style.opacity = 1; }, r.textContent && !ferma.matches ? 600 : 0); }

/* ---------- le schede ---------- */
const SEGNI = { corso: ['…', 'in corso'], bene: ['✓', 'riuscito'], fermo: ['–', 'non fatto'], male: ['!', 'non riuscito'] };
/** Ridisegna una parte solo quando cambiano i dati da cui viene: così non si perde il punto in cui si legge o il fuoco. */
const viste = new Map(), parte = (nodo, dati, fai) => { const x = JSON.stringify(dati); if (viste.get(nodo) !== x) { viste.set(nodo, x); nodo.replaceChildren(...[fai()].flat().filter(Boolean)); } };
const bottone = (testo, fai) => el('button', { class: 'lieve', onclick: fai }, testo), novita = el('div'), versioni = el('div'), file = el('ul'), comandi = el('div', { class: 'riga' }), attivita = el('ol', { class: 'attivita' }), dettagli = el('div');
$('#v-novita').append(novita, versioni); $('#v-file').append(el('h2', {}, 'File del gioco'), file, comandi, el('h3', {}, 'Attività'), attivita);
const spunta = (k, testo) => el('li', {}, el('label', {}, testo, el('input', { type: 'checkbox', checked: pref[k], onchange: (e) => ricorda({ [k]: e.target.checked }) })));
$('#v-opzioni').append(el('h2', {}, 'Opzioni'), el('ul', {}, spunta('controlla', 'Cerca aggiornamenti all’avvio'), spunta('chiudi', 'Chiudi il launcher quando parte il gioco'), spunta('subito', 'Apri subito il gioco se è tutto pronto')), dettagli);
const note = (p) => el('p', { class: 'note' }, p.note.trim() || 'Nessuna nota.');
function schede() {
  const p = ora.pubblicate || [], n = p[0];
  parte(novita, [n, ora.perche, ora.cercato], () => (n ? [el('h2', {}, `Novità della ${n.versione}`), el('small', {}, giorno(n.data)), note(n)] : [el('h2', {}, 'Novità'), el('p', {}, ora.cercato === 'corso' ? 'Cerco le novità…' : ora.perche || (ora.cercato === 'mai' ? 'Non ho ancora cercato versioni nuove.' : 'Non ci sono ancora versioni pubblicate.'))]));
  parte(versioni, [p.slice(1), ora.gioco, ora.cercato === 'corso'], () => [p.length > 1 && el('h3', {}, 'Versioni di prima'), ...p.slice(1).map((v) => el('details', {}, el('summary', {}, `Versione ${v.versione}`, el('small', {}, v.versione === ora.gioco ? 'quella che hai' : giorno(v.data))), note(v))), el('div', { class: 'riga' }, ora.cercato !== 'corso' && bottone('Controlla ora', () => chiedi('cerca')), bottone('Tutte le versioni', () => chiedi('apri', { quale: 'versioni' })))]);
  const righe = [['Programma', ora.lavoro === 'scarica' ? `${mega(ora.fatti)} di ${mega(ora.totale)}` : ora.lavoro === 'installa' || ora.lavoro === 'prepara' ? 'scompatto…' : ora.lavoro === 'verifica' ? 'controllo…' : !ora.gioco ? 'manca' : ora.nuova ? `nuova, ${mega(ora.nuova.byte)}` : `${ora.gioco} ✓`, '', ['scarica', 'installa', 'prepara', 'verifica'].includes(ora.lavoro) && ora.totale ? ora.fatti / ora.totale : null]];
  const s = ora.storia; if (s) righe.push(['Storia', s.lavora ? 'controllo…' : s.pronta ? 'nuova ✓' : '✓', s.detto, null]);
  for (const g of gruppi()) righe.push([NOMI[g.nome] || g.nome, g.corso ? `${g.corso === 'verifica' ? 'controllo ' : ''}${mega(g.fatti)} di ${mega(g.totale)}` : g.stato === 'pronti' ? `${mega(g.totale)} ✓` : (lavora() && !g.errore ? 'in coda, ' : g.stato === 'vecchi' ? 'ci sono novità, ' : '') + mega(g.mancano), g.errore, g.corso ? g.fatti / (g.totale || 1) : null]);
  parte(file, righe, () => righe.map(([nome, detto, errore, c]) => el('li', {}, el('div', {}, nome, el('span', {}, detto)), c !== null && el('div', { class: 'filo', role: 'progressbar', 'aria-label': nome, 'aria-valuenow': Math.floor(c * 100) }, Object.assign(el('i'), { style: `width:${c * 100}%` })), errore && el('p', {}, errore))));
  parte(comandi, [lavora(), fermi(), ora.lavoro, ora.aperto, !!ora.gioco, mancano().length], () => [(lavora() || ora.lavoro === 'scarica') && bottone('Ferma', smetti), lavora() && fermi() && bottone('Riprova', scarica), !lavora() && !ora.lavoro && !ora.aperto && ora.gioco && mancano().length > 0 && bottone('Scarica quello che manca', scarica), !lavora() && !ora.lavoro && !ora.aperto && ora.gioco && bottone('Controlla i file', () => chiedi('verifica'))]);
  parte(attivita, ora.attivita, () => (ora.attivita.length ? ora.attivita.map((r) => el('li', { class: r.esito }, el('time', {}, new Date(r.ora).toLocaleTimeString('it', { hour: '2-digit', minute: '2-digit' })), el('i', { 'aria-label': SEGNI[r.esito][1], role: 'img' }, SEGNI[r.esito][0]), el('span', {}, r.testo))) : el('li', {}, el('span'), el('span'), el('span', {}, 'Ancora niente.'))));
  parte(dettagli, [ora.launcher, ora.gioco, ora.deposito], () => [el('h3', {}, 'Informazioni'), el('p', { class: 'piccolo' }, `Launcher ${ora.launcher}${ora.gioco ? ` · Gioco ${ora.gioco}` : ''}`), el('p', { class: 'piccolo note' }, `Il codice sta su ${ora.deposito}`), el('div', { class: 'riga' }, bottone('Apri il progetto', () => chiedi('apri', { quale: 'progetto' })), bottone('Crediti', () => $('#crediti').showModal()))]);
}
function disegna() {
  scrivi($('#riga'), ora.partita ? `Ultima partita: ${ora.partita}.` : 'Benvenuto a Brel. Fra poco si comincia.'); $('#guida').disabled = !giocabile() || !!ora.lavoro && ora.lavoro !== 'scarica'; $('#s-novita').classList.toggle('novita', !!ora.nuova); basso(); schede();
}
const linguette = [...document.querySelectorAll('[role=tab]')];
function vista(v) { document.body.dataset.vista = v; for (const b of linguette) { const si = b.dataset.v === v; b.setAttribute('aria-selected', si); b.tabIndex = si ? 0 : -1; $('#v-' + b.dataset.v).hidden = !si; } }
for (const [i, b] of linguette.entries()) { b.onclick = () => vista(b.dataset.v); b.onkeydown = (e) => { const j = { ArrowRight: i + 1, ArrowLeft: i - 1, Home: 0, End: -1 }[e.key]; if (j === undefined) return; e.preventDefault(); const x = linguette.at(j % linguette.length); x.focus(); vista(x.dataset.v); }; }
addEventListener('keydown', (e) => { if (e.key === 'Escape' && !$('#crediti').open && document.body.dataset.vista !== 'gioca') { vista('gioca'); $('#s-gioca').focus(); } });
// è un programma, non una pagina: niente menu del browser, niente ricarica
addEventListener('contextmenu', (e) => { if (!getSelection().toString()) e.preventDefault(); });
$('#crediti').append(el('header', {}, el('h2', { id: 't-crediti' }, 'Crediti'), bottone('Chiudi', () => $('#crediti').close())), ...CREDITI.flatMap(([titolo, righe]) => [el('h3', {}, titolo), ...righe.map((r) => (Array.isArray(r) ? el('p', {}, el('strong', {}, r[0]), ' ', r[1]) : el('p', {}, r)))]));
$('#riduci').onclick = () => finestra('riduci'); $('#chiudi').onclick = () => finestra('chiudi'); $('#guida').onclick = () => gioca('guida');

carica(qui).then((c) => { c.classList.add('prima', 'si'); requestAnimationFrame(() => requestAnimationFrame(() => c.classList.remove('prima'))); gira(); }); await chiedi('stato'); await finestra('mostra');
