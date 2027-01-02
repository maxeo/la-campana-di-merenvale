// L’unico punto da cui la pagina parla col gioco. Regole, dadi e salvataggi stanno nel server (avventura-rust/PROTOCOLLO.md): qui ci sono la connessione, la copia della partita da mostrare e i testi dei conti.
import { ARMI, MAGIE, NOMI_CAR, mod, competenza } from './schede.js';
import { APP } from './programma.js';

// Lo stile Duello dà +2 ai danni: nelle partite è un’arma a sé.
ARMI.spada_lunga_duello ??= { ...ARMI.spada_lunga, dado: '1d8+2' };

/**
 * @typedef {{x:number, y:number}} Punto
 * @typedef {Object} Unita  Una creatura sulla mappa. Gli eroi del gruppo non hanno `tipo`; alleati, evocazioni e nemici sì.
 * @property {string} id @property {string} nome @property {'g'|'n'|'c'} lato @property {string} [tipo] @property {string} [branca]
 * @property {number} x @property {number} y @property {number} pf @property {number} pfMax @property {number} ca
 * @property {boolean} [auto] @property {boolean} [via] @property {Object<string,*>} cond @property {{mov:number, azione:number, bonus:number, attacchi:number}} [az]
 * @typedef {Object} StatoBattaglia
 * @property {number} w @property {number} h @property {string[]} celle @property {Unita[]} unita @property {'esplora'|'battaglia'} fase @property {string|null} esito
 * @property {string[]} ordine @property {number} t @property {number} round @property {Object<string,number>} ora @property {Object<string,1>} visti @property {Object[]} cose @property {Object[]} ev @property {string[]} log
 * @typedef {{t:string, [k:string]:*}} Evento
 * @typedef {Object} Quadro  Ciò che la pagina sa dopo ogni chiamata.
 * @property {Object} st  lo stato da salvare, opaco per la pagina salvo i campi dei contratti (id, modo, passi, visioni, guida, tutorial)
 * @property {Object} vista  vedi contratti, punto 4 @property {StatoBattaglia|null} battaglia @property {{id:string, titolo:string, stile:string}|null} mappa
 * @property {{chi:string|null, testo:string}[]|null} scena  mentre si legge una risposta, il testo del nodo da cui viene: serve al palco per sapere chi c’era
 * @property {Evento[]} eventi @property {string|null} errore  se c’è, la mossa è stata rifiutata e nulla è cambiato
 * @typedef {{imp:string, p?:number, righe:string[], arrivo?:number[]}} Stima  imp: perché non è un bersaglio valido, o ''; p: probabilità in percentuale; arrivo: dove finisce chi è spinto
 * @typedef {Object} Anteprima  Tutto ciò che serve per il turno di un’unità, chiesto una volta sola.
 * @property {string} id @property {Object<string,{c:number, da:string|null, pieno?:boolean}>} raggi  caselle raggiungibili col costo e la casella precedente
 * @property {Object<string,string[]>} opportunita  per ogni casella dove si arriva, chi colpisce lungo la strada
 * @property {Object<string,string|null>} chiuse  per ogni azione, il motivo per cui è chiusa oppure null
 * @property {'bonus'|'azione'} [salva]  quanto costa adesso mettere in salvo un civile; manca coi server di prima
 * @property {number} alzarsi  movimento che se ne va per rialzarsi @property {Set<string>} scivola  caselle unte dove si può cadere @property {Object<string,{quanti:number, bonus:boolean, accesa?:boolean}>} magie
 * @property {Fatti} fatti  i numeri fissi da mostrare nella plancia
 * @property {Object<string,Object<string,Stima>>} bersagli  per ogni modo (arma:…, magia:…, mani, pozione, soccorri, spingi, atterra, afferra, aiuto, sveglia, seconda_mano), i bersagli possibili
 * @property {{adesso:number, rincorsa:number, caselle:Object<string,{costo:number, prove:{nome:string, cd:number, probabilita:number}[], opportunita:string[]}>}|null} salto  dove si salta adesso
 * @typedef {{difesa:string[], slot:Object<string,number>, ris:Object<string,number>, colpi:Object<string,{tiro:string, danni:string, slot?:number}>}} Fatti  da dove viene la Classe Armatura, slot e risorse a pieno, e per ogni modo che cosa si tira
 * @typedef {{celle:number[][], imp:string, presi:{id:string, p:number|null}[], protetti:number}} AnteprimaArea
 * @typedef {{nome:string, genere:'m'|'f'|'n', razza:string, classe:string, caratteristiche:Object<string,number>, abilita:string[], magie:string[], ritratto:string|null, background:{id:string, lingue:string[], strumento?:string, strumenti?:string[], abilita?:string[], testo?:string, privilegio?:string|null}, inizio:string|null}} Scelte
 */

/** Il nome di questo dispositivo, scelto a caso la prima volta: ogni dispositivo vede solo le sue partite. */
export const DISPOSITIVO = (() => { const K = 'merenvale:dispositivo'; try { let v = localStorage.getItem(K); if (!/^[a-z0-9]{8,64}$/i.test(v || '')) { v = [...crypto.getRandomValues(new Uint8Array(12))].map((b) => b.toString(16).padStart(2, '0')).join(''); localStorage.setItem(K, v); } return v; } catch { return ''; } })();

/* ---------- connessione ---------- */
const SILENZIO = 10000, RIPROVA = 1000, pausa = (ms) => new Promise((ok) => setTimeout(ok, ms));
/** Il server ha risposto di no; `codice` come in PROTOCOLLO.md. */
export class Rifiuto extends Error { constructor(r) { super(r.errore); this.codice = r.codice; } }
/** La risposta non è arrivata: non si sa se la richiesta è stata eseguita. */
class Caduta extends Error { constructor() { super('Il server non risponde.'); } }
/** `fuori`: il server tace; `avvisa(fuori)` quando cambia. */
export const linea = { fuori: false, avvisa() {} };
const segnala = (fuori) => { if (fuori !== linea.fuori) { linea.fuori = fuori; linea.avvisa(fuori); } };
let aperta = null, n = 0, sentito = 0; const attese = new Map();
/** La WebSocket, riaperta da sola finché il server non torna. Se tace a lungo con una richiesta in corso vale come caduta: quando lavora, il server lo dice. */
function collega() {
  return (aperta ??= new Promise((ok, no) => {
    const w = new WebSocket(`${location.protocol === 'https:' ? 'wss' : 'ws'}://${location.host}/gioco`); sentito = Date.now();
    const guardia = setInterval(() => { if ((attese.size || w.readyState === 0) && Date.now() - sentito > SILENZIO) cade(); }, 1000);
    let finita = false; const cade = () => { if (finita) return; finita = true; clearInterval(guardia); aperta = null; w.close(); const l = [...attese.values()]; attese.clear(); for (const a of l) a.no(new Caduta()); segnala(true); no(new Caduta()); setTimeout(() => collega().catch(() => {}), RIPROVA); };
    w.onopen = () => { segnala(false); ok(w); }; w.onclose = w.onerror = cade;
    w.onmessage = ({ data }) => { sentito = Date.now(); const r = JSON.parse(data), a = attese.get(r.id); if (r.attesa || !a) return; attese.delete(r.id); if (r.ok) a.ok(r); else a.no(new Rifiuto(r)); };
  }));
}
/** Nel gioco a sé stante: una richiesta per volta, nell’ordine in cui arrivano, come le serve la WebSocket. */
let fila = Promise.resolve();
function chiediQui(d) {
  const richiesta = JSON.stringify(d), r = fila.then(() => APP.invoke('gioco', { richiesta })); fila = r.catch(() => {});
  return r.then((x) => { segnala(false); if (x.ok) return x; throw new Rifiuto(x); }, () => { segnala(true); throw new Caduta(); });
}
/** Nel gioco a sé stante: aspetta che non ci siano più richieste in corso, comprese quelle che nascono dalle risposte. */
export async function quiete() { for (let prima; prima !== fila;) { prima = fila; await prima; await pausa(0); } }
/** Una richiesta, una volta sola. */
async function chiedi(op, d = {}) { if (APP) return chiediQui({ ...d, id: ++n, op, dispositivo: DISPOSITIVO }); const w = await collega(); return new Promise((ok, no) => { if (!attese.size) sentito = Date.now(); attese.set(++n, { ok, no }); w.send(JSON.stringify({ ...d, id: n, op, dispositivo: DISPOSITIVO })); }); }
/** Una domanda sola, per chi non gioca ma guarda soltanto (la guida): se il gioco non risponde non insiste. */
export function guarda(op, d = {}) {
  const giu = () => new Error('Il gioco non risponde: avvialo e riprova. Il resto della guida funziona lo stesso.'); if (APP) return chiedi(op, d).catch((e) => { throw e instanceof Caduta ? giu() : e; });
  return new Promise((ok, no) => {
    const w = new WebSocket(`${location.protocol === 'https:' ? 'wss' : 'ws'}://${location.host}/gioco`), basta = (f, x) => { clearTimeout(t); w.onclose = null; w.close(); f(x); }, cade = () => basta(no, giu()), t = setTimeout(cade, 8000);
    w.onopen = () => w.send(JSON.stringify({ ...d, id: 1, op, dispositivo: DISPOSITIVO })); w.onerror = w.onclose = cade; w.onmessage = ({ data }) => { const r = JSON.parse(data); if (r.attesa) return; if (r.errore) basta(no, new Error(r.errore)); else basta(ok, r); };
  });
}
/** Per ciò che si può ripetere senza danni: aspetta che il server torni. */
async function insisti(op, d, volte = Infinity) { for (let i = 1; ; i++) try { return await chiedi(op, d); } catch (e) { if (!(e instanceof Caduta) || i >= volte) throw e; await pausa(RIPROVA); } }

/* ---------- partita ---------- */
/** `campagna`: il nome della storia di prova, o undefined per quella vera. `io`: la partita aperta e la versione che si ha davanti. */
let campagna, io = null, st = null, resto = null, T = null;
const k = (x, y) => x + ',' + y, meno = (t) => (t ? t.replace(/\.$/, '') : '');

/** @returns {Quadro} */
const quadro = (eventi = [], errore = null) => ({ st, vista: resto.vista, battaglia: st.battaglia, mappa: resto.mappa, scena: resto.scena, eventi, errore });
const MOBILI = ['x', 'y', 'pf', 'ca', 'cond', 'az', 'reaz', 'ini', 'spareggio', 'morte', 'auto', 'sveglio', 'stabile', 'morto', 'via', 'ferita', 'salva', 'punisci', 'caduto', 'slot', 'ris', 'temp', 'spente'];
/** Chi è trasformato si mostra con la bestia: `cond.forma` porta i suoi numeri, `vera` ricorda quelli da rimettere. */
const vesti = (u) => { const f = u.cond?.forma; if (!f || u.vera) return u; const { attacco, armi, magie, vel, car, ritratto, img } = u; return { ...u, vera: { attacco, armi, magie, vel, car, ritratto, img }, attacco: f.attacco, armi: [], magie: [], vel: f.vel, car: { ...car, ...f.car }, ritratto: undefined, img: f.img }; };
const spoglia = (u) => { if (!u.vera) return u; const { vera, ...v } = u; return Object.assign(v, vera); };
/** La battaglia dopo le differenze. Quella di prima resta com’era: serve alle animazioni. */
function applica(b, d, ev) {
  const per = new Map(d.unita.map((u) => [u.id, u])), unita = b.unita.map((u) => { const q = per.get(u.id); if (!q) return u; const v = { ...spoglia(u) }; for (const c of MOBILI) delete v[c]; return vesti(Object.assign(v, q)); }); unita.push(...(d.nuove || []));
  const ora = { ...b.ora }, visti = { ...b.visti }; for (const [c, l] of Object.entries(d.ora)) if (l) ora[c] = l; else delete ora[c]; for (const c of d.visti) visti[c] = 1;
  const r = { ...b, unita, ora, visti, ev }; if (d.registro) { const log = [...b.log, ...d.registro.piu]; r.log = log.slice(log.length - d.registro.lunghezza); } for (const c of d.tolti || []) delete r[c]; return Object.assign(r, d.campi);
}
/** Fa sua una risposta del server: le differenze, oppure la partita intera. */
function prendi(r, eventi = r.eventi || []) {
  if (r.differenze) { st = { ...st, ...r.partita, eventi, battaglia: applica(st.battaglia, r.differenze, eventi) }; resto = { ...resto, vista: { ...resto.vista, battaglia: r.turno } }; }
  else { st = r.stato.battaglia ? { ...r.stato, battaglia: { ...r.stato.battaglia, unita: r.stato.battaglia.unita.map(vesti) } } : r.stato; resto = { vista: r.vista, mappa: r.mappa, scena: r.scena }; }
  io.versione = r.versione; return quadro(eventi);
}
/** La partita com’è adesso nel server o, se nel frattempo l’ha chiusa, dal salvataggio automatico. */
async function recupera() { try { return await insisti('stato', { partita: io.id }); } catch (e) { if (e.codice !== 404) throw e; return insisti('carica', { partita: io.id, storia: campagna }); } }

/** Apre una storia. @param {string|null} nome  null per il capitolo vero, altrimenti prove/nome.json @returns {Promise<{versione:string, luoghi:Object, oggetti:Object, difficolta:{id:string, nome:string, testo:string}[], predefinita:string}>} */
export async function apri(nome) { campagna = nome || undefined; const r = await insisti('storia', { storia: campagna }, 3); await creazione(); return { versione: r.versione_storia, luoghi: r.luoghi, oggetti: r.oggetti, scene: r.scene, regia: r.regia, difficolta: r.difficolta, predefinita: r.difficolta_predefinita }; }
/** @param {{protagonista:string, modo:'normale'|'senza_ritorno', difficolta:string, seme:number, id:string, proprio?:Scelte|null}} o @returns {Promise<Quadro>} */
export async function nuova({ id, ...o }) { const r = await chiedi('nuova', { ...o, partita: id, storia: campagna }); io = { id }; return prendi(r, r.stato.eventi); }
/** Riprende un salvataggio. Se la partita è ancora aperta nel server e ha passi non salvati, dal posto automatico si riparte da quelli. @returns {Promise<Quadro>} */
export async function carica(id, posto = 'auto') {
  let r = null, versione; try { const s = await chiedi('stato', { partita: id }); versione = s.versione; if (posto === 'auto' && !s.salvata) r = s; } catch (e) { if (e.codice !== 404) throw e; }
  r ??= await chiedi('carica', { partita: id, posto, versione, storia: campagna }); io = { id }; const q = prendi(r, []); return r.avviso ? { ...q, avviso: r.avviso } : q;
}
/**
 * Una mossa. Se cade la connessione prima si guarda se era stata giocata, e solo se no si rimanda.
 * @param {{t:string}} m @returns {Promise<Quadro|{sospesa:string}>} `sospesa`: in «Senza ritorno» il server non riesce a salvarla; l’esito arriva da `riprova`. Lancia un Rifiuto 409 se la partita è andata avanti altrove. Vuoto se intanto si è passati a un’altra partita.
 */
export async function mossa(m) {
  const mia = io, { passi } = st; let persa = false;
  for (;;) try {
    const r = await chiedi('mossa', { partita: mia.id, versione: mia.versione, mossa: m }); if (io !== mia) return {}; if (r.differenze && r.differenze.versione_base !== io.versione) throw new Caduta(); return prendi(r);
  } catch (e) {
    if (io !== mia) return {}; if (e.codice === 503) return { sospesa: e.message }; if (e.codice === 400) return quadro([], e.message); if (e.codice === 409 && !persa) throw e; if (e.codice && persa && e.codice !== 404) throw e; persa = true;
    let r; try { r = await recupera(); } catch (x) { if (x.codice === 503) return { sospesa: x.message }; throw x; }
    if (io !== mia) return {}; if (r.stato.passi === passi) { io.versione = r.versione; continue; } // non era arrivata
    if (r.stato.passi === passi + 1) return prendi(r, r.stato.eventi); if (r.stato.passi > passi) throw new Rifiuto({ errore: 'Questa partita è aperta in un’altra finestra.', codice: 409 });
    return { ...prendi(r, []), avviso: 'Il server si era fermato: riparti dall’ultimo salvataggio.' };
  }
}
/** Ritenta il salvataggio di una mossa in sospeso e ne dà l’esito. @returns {Promise<Quadro|{sospesa:string}>} */
export async function riprova() {
  const { passi } = st; try { return prendi(await insisti('riprova', { partita: io.id, versione: io.versione })); }
  catch (e) { if (e.codice === 503) return { sospesa: e.message }; if (e.codice !== 404 && e.codice !== 409) throw e; const r = await recupera(); return prendi(r, r.stato.passi > passi ? r.stato.eventi : []); }
}
/* ---------- salvataggi ---------- */
/** @returns {Promise<Object[]>} */
export async function elenco() { return (await chiedi('elenco', { storia: campagna })).partite; }
export async function salva(posto) { await chiedi('salva', { partita: io.id, versione: io.versione, posto: String(posto) }); }
/** Un posto, o tutta la partita. */
export async function elimina(id, posto) { let versione; try { ({ versione } = await chiedi('stato', { partita: id })); } catch (e) { if (e.codice === 503 && io?.id === id) versione = io.versione; else if (e.codice !== 404) throw e; } await chiedi('elimina', { partita: id, posto, versione, storia: campagna }); }

/* ---------- anteprime ---------- */
const perStato = new WeakMap();
/** Una risposta sola per stato della battaglia e domanda. */
function ricordata(chiave, d, f) { const b = st.battaglia; let m = perStato.get(b); if (!m) perStato.set(b, (m = new Map())); if (!m.has(chiave)) m.set(chiave, domanda(d).then((r) => f(r, b))); return m.get(chiave); }
/** Se il server ha chiuso la partita la si riapre, purché sia allo stesso punto. */
async function domanda(d) { try { return await insisti('anteprima', { ...d, partita: io.id }); } catch (e) { if (e.codice !== 404) throw e; const r = await recupera(); if (r.stato.passi !== st.passi) throw e; io.versione = r.versione; return insisti('anteprima', { ...d, partita: io.id }); } }
const segno = (n) => (n >= 0 ? '+' : '−') + Math.abs(n);
/** I conti di un bersaglio, in parole. @returns {Stima} */
function stima(s, modo) {
  const m = modo.t === 'magia' ? MAGIE[modo.id] : null; if (s.impedimento) return { imp: meno(s.impedimento), righe: [] }; if ((s.probabilita ?? null) === null) return { imp: '', righe: [] };
  if (m?.genere === 'dardi') return { imp: '', p: 100, righe: ['Colpisce sempre.'] };
  if (s.salvezza) return { imp: '', p: s.probabilita, righe: [s.inerme ? 'È inerme: non può evitarlo.' : `Tiro salvezza su ${s.salvezza}: ${segno(s.bonus)} contro ${s.contro}`] };
  if (s.resiste) return { imp: '', p: s.probabilita, righe: [`Atletica ${segno(s.bonus)} contro ${s.resiste[0]} ${segno(s.resiste[1])}`], arrivo: s.arrivo };
  const V = s.vantaggio, righe = [`d20 ${segno(s.bonus)} contro Classe Armatura ${s.contro}${s.copertura ? ` +${s.copertura}` : ''}`];
  if (s.copertura) righe.push(`Copertura: +${s.copertura}`); if (V.favore.length || V.contro.length) righe.push((V.v > 0 ? 'Vantaggio' : V.v < 0 ? 'Svantaggio' : 'Vantaggio e svantaggio si annullano') + ': ' + [...V.favore, ...V.contro].join(', '));
  return { imp: '', p: s.probabilita, righe };
}
export const magia = (id) => MAGIE[id];
/** Patroni, draghi, suppliche e doni, come stanno nelle regole. */
export const DOTI = {};
const gratis = (u, id) => (DOTI.suppliche || []).some((s) => s.gratis === id && u.suppliche?.includes(s.id));
/** A chi è rivolto un incantesimo: 'amici', 'nemici', 'se', oppure null se non si sceglie una creatura. */
export const rivolta = (m) => m.chi || (m.forma ? null : ['cura', 'armatura'].includes(m.genere) ? 'amici' : ['attacco', 'ts', 'dardi'].includes(m.genere) ? 'nemici' : null);
/** Gli incantesimi che si comandano dalla mappa. Gli altri si lanciano dalla scheda; muovendosi liberamente restano quelli che servono ancora dopo. */
export const suMappa = (id, esplora) => { const m = MAGIE[id]; return m.genere !== 'scena' && (!esplora || (!!m.fuori && !(m.durata > 0 && m.durata < 100) && m.genere !== 'acqua' && m.genere !== 'reazione' && (rivolta(m) !== 'nemici' || id === 'produrre_fiamma'))); };
/** Effetti degli incantesimi addosso a qualcuno. */
export const effettiSu = (b, u) => (b?.effetti || []).filter((e) => e.su?.includes(u.id) && e.id !== 'polla'); // la polla segna solo chi ha già bevuto
/** Fermo nella rete, fra i rampicanti o nella presa di qualcuno. */
export const fermo = (b, u) => (u.cond?.trattenuto ? 'nella rete' : effettiSu(b, u).some((e) => e.id === 'intralciare') ? 'fra i rampicanti' : u.cond?.afferrato ? `nella presa di ${b.unita.find((q) => q.id === u.cond.afferrato).nome}` : '');
/** I colpi che ha chiunque oltre alle sue armi: a mani nude, o lanciando ciò che si può lanciare. */
export const altriColpi = (u) => (u.attacco ? [] : Object.keys(ARMI).filter((i) => (i === 'pugno' && !u.armi?.some((w) => w.startsWith('arti_marziali'))) || u.armi?.includes(ARMI[i].base)));
/** L’azione che corrisponde a un modo e a un bersaglio. */
export const azione = (modo, c) => (modo.t === 'arma' ? { t: 'attacca', arma: modo.id, a: c.id } : modo.t === 'magia' ? { t: 'magia', id: modo.id, ...(c.cosa ? { cosa: c.cosa } : c.id ? { a: c.id } : { x: c.x, y: c.y }) } : { t: modo.t, a: c.id, ...(modo.id && { id: modo.id }) });
export const chiaveModo = (m) => m.t + (m.id ? ':' + m.id : '');

const slotPer = (u, liv) => [1, 2, 3, 4, 5, 6, 7, 8, 9].find((s) => s >= liv && slotDi(u)[s] > 0);
/** Gli slot di adesso, compresi quelli del patto del warlock, che stanno fra le risorse. */
export const slotDi = (u) => (u.patto ? { ...u.slot, [u.patto]: (u.slot?.[u.patto] || 0) + (u.ris?.patto || 0) } : u.slot || {});
/** Il soffio del dragonide e la polla del druido: si comandano come incantesimi ad area. */
/** «Nana delle colline»: la razza col nome della sottorazza, se c’è. */
export const razzaDi = (p) => { const n = T?.sottorazze?.[p.chiavi?.razza]?.[p.sottorazza]?.nomi; return n?.[p.genere] || n?.n || p.razza; };
export const soffioDi = (u) => u.cond?.forma ? [] : [...(u.drago && u.ris?.soffio !== undefined ? ['soffio_' + u.drago] : []), ...(u.sottoclasse === 'sorgenti' && u.ris?.forma !== undefined ? ['polla'] : []), ...(u.ris?.incanalare !== undefined ? ['arma_consacrata', 'scacciare_sacrileghi'] : [])];

const classeDi = (u) => T.classi[u.chiavi?.classe] || Object.values(T.classi).find((c) => Object.values(c.nomi).includes(u.classe));
/** Da dove viene la Classe Armatura, con le regole di creazione.js; ciò che avanza (stile, livello) si dice a parte. */
function difesa_di(u) {
  if (u.tipo || u.vera) return ['Difesa naturale']; const des = mod(u.car.des), con = (n, t) => `${t} ${n}${des ? ` ${segno(des)} Destrezza` : ''}`, tipo = classeDi(u)?.armatura;
  const altra = classeDi(u) === T.classi.barbaro ? 'cos' : classeDi(u) === T.classi.monaco ? 'sag' : '', piu = altra ? mod(u.car[altra]) : 0, [voci, tot] = u.cond.armata ? [[con(13, 'Armatura magica')], 13 + des] : u.sottoclasse === 'draconica' ? [[con(13, 'Pelle di drago')], 13 + des] : piu ? [[`${con(10, 'Senza armatura')} ${segno(piu)} ${NOMI_CAR[altra]}`], 10 + des + piu] : u.senzaArmatura || tipo === 'nessuna' ? [[con(10, 'Senza armatura')], 10 + des] : tipo === 'pesante' ? [['Cotta di maglia 16', 'Scudo +2'], 18] : tipo === 'due_mani' ? [['Cotta di maglia 16', 'Stile di difesa +1'], 17] : tipo === 'leggera_scudo' ? [[con(11, 'Armatura leggera'), 'Scudo +2'], 13 + des] : tipo === 'leggera' ? [[con(11, 'Armatura leggera')], 11 + des] : [[], u.ca];
  let ca = u.ca; for (const [id, n] of [['scudo_fede', 2], ['scudo', 5]]) if (effettiSu(st.battaglia, u).some((e) => e.id === id)) { ca -= n; voci.push(`${MAGIE[id].nome} +${n}`); }
  if (u.ris?.ruggine) { ca += u.ris.ruggine; voci.push(`Corrosa −${u.ris.ruggine}`); }
  if (u.stirpe?.ca && !u.cond?.forma) { ca -= u.stirpe.ca; voci.push(`Turni di guardia +${u.stirpe.ca}`); }
  if (ca !== tot) voci.push(`${u.stileCombattimento === 'difesa' && ca === tot + 1 ? 'Stile Difesa' : 'Altro'} ${segno(ca - tot)}`); return voci;
}
/** Che cosa si tira con ogni arma e incantesimo. I numeri delle armi, `armi`, li dà il server: sono quelli della scheda e del tiro. */
function fatti(u, armi) {
  const pieno = u.pieno || st.gruppo.find((p) => p.id === u.id)?.pieno || {}, massimo = (ora, max) => Object.fromEntries(Object.keys({ ...max, ...ora }).map((q) => [q, Math.max(ora?.[q] || 0, max?.[q] || 0)])), colpi = {}, piu = (n) => (n ? segno(n) : '');
  if (u.attacco) colpi['arma:attacco'] = { tiro: `${segno(u.attacco.col)} a colpire`, danni: `${u.attacco.dado.replace(/^0d1\+/, '')}${u.attacco.piu ? ` + ${u.attacco.piu} ${u.attacco.tipoPiu}` : ''} ${u.attacco.tipo}` };
  else for (const w of armi) colpi['arma:' + w.id] = { tiro: `${segno(w.bonus)} a colpire`, danni: `${w.danno} ${w.tipo}${w.in_piu ? ` + ${w.in_piu}` : ''}` };
  const lanciata = (i, s) => {
    if (i === 'mano_luce') return { slot: s, tiro: '', danni: `ridà 1d8+${u.liv} punti ferita` };
    const m = MAGIE[i], su = m.liv ? s - m.liv : 0, car = mod(u.car[u.incCar]), dado = m.genere === 'temporanei' ? m.dado.replace(/\d+$/, (n) => +n + su * 5) : !m.liv && u.liv >= 5 && !m.raggi ? m.dado?.replace(/^1d/, '2d') : m.dado?.replace(/^(\d+)/, (n) => (m.genere === 'dardi' ? n : +n + su * (['sonno', 'colori'].includes(m.genere) ? 2 : 1)));
    return { slot: s, tiro: m.genere === 'attacco' ? `${segno(competenza(u) + car)} a colpire` : m.ts ? `Salvezza su ${NOMI_CAR[m.ts]}, CD ${8 + competenza(u) + (m.soffio ? mod(u.car.cos) : car)}` : m.genere === 'dardi' ? 'Colpisce sempre' : '', danni: !dado ? '' : m.genere === 'cura' ? `ridà ${dado}${piu(car + (u.curaPiu || 0) + (u.curaPiu >= 3 ? su : 0))} punti ferita` : m.genere === 'sonno' || m.genere === 'colori' ? `${dado} punti ferita di creature` : m.genere === 'temporanei' ? `${dado} punti ferita temporanei` : m.raggi ? `${u.liv >= 5 ? '2 × ' : ''}${dado}${u.suppliche?.includes('deflagrazione_agonizzante') ? piu(car) : ''} ${m.tipo}` : m.genere === 'dardi' ? `${m.numero + su} × ${dado} ${m.tipo}` : `${dado} ${m.tipo}${m.meta ? ', metà se resiste' : ''}` };
  };
  for (const i of [...(u.magie || []), ...soffioDi(u)]) colpi['magia:' + i] = lanciata(i, MAGIE[i].liv ? (gratis(u, i) ? MAGIE[i].liv : slotPer(u, MAGIE[i].liv) || MAGIE[i].liv) : 0);
  return { lanciata, difesa: difesa_di(u), slot: massimo(slotDi(u), slotDi({ ...u, ...pieno })), ris: massimo(u.ris, pieno.ris), colpi };
}

/** I bersagli dei poteri di bardo e monaco. La Mano Aperta ha una raffica per ogni tecnica. */
const modiArte = (u) => [...(u.ris?.ispirazione !== undefined ? [{ t: 'ispira' }] : []), ...(u.sottoclasse === 'richiami' ? [{ t: 'voce_altrove' }] : []), ...(u.chiavi?.classe === 'monaco' ? [{ t: 'arti' }] : []), ...(u.ris?.ki === undefined ? [] : u.sottoclasse === 'mano_aperta' ? ['atterra', 'spinge', 'distoglie'].map((id) => ({ t: 'raffica', id })) : [{ t: 'raffica' }])];
/** Tutto ciò che la pagina deve sapere per il turno di un’unità. @param {string} id @returns {Promise<Anteprima>} */
export async function anteprima(id) {
  await creazione(); const u = st.battaglia.unita.find((q) => q.id === id), esplora = st.battaglia.fase === 'esplora';
  const modi = [...(u.attacco ? [{ t: 'arma', id: 'attacco' }] : [...(u.armi || []), ...altriColpi(u)].map((i) => ({ t: 'arma', id: i }))), ...(u.magie || []).filter((i) => suMappa(i, esplora) && (rivolta(MAGIE[i]) || MAGIE[i].genere === 'mano') && !MAGIE[i].forma && MAGIE[i].genere !== 'reazione').map((i) => ({ t: 'magia', id: i })), ...(u.ris?.mani !== undefined ? [{ t: 'mani' }] : []), ...(u.cond?.frenesia ? [{ t: 'frenesia' }] : []), ...(esplora ? [] : modiArte(u)), { t: 'pozione' }, ...(esplora ? [] : ['soccorri', 'spingi', 'atterra', 'afferra', 'aiuto', 'sveglia', 'seconda_mano'].map((t) => ({ t })))].filter((m) => !esplora || m.t !== 'arma');
  return ricordata('unita ' + id, { unita: id, movimento: true, chiuse: true, colpi: true, salto: !esplora, bersagli: modi.map(chiaveModo) }, (r) => {
    const { caselle } = r.movimento, raggi = {}, opportunita = {}, attraverso = {}; for (const [x, y, c, da, pieno] of caselle) raggi[k(x, y)] = { c, da: da < 0 ? null : k(...caselle[da]), ...(pieno && { pieno: true }) }; for (const [i, chi] of r.movimento.opportunita) opportunita[k(...caselle[i])] = chi; for (const [i, chi] of r.movimento.attraverso || []) attraverso[k(...caselle[i])] = chi;
    return { id, raggi: !esplora && fermo(st.battaglia, u) ? {} : raggi, opportunita, attraverso, alzarsi: r.movimento.alzarsi || 0, scivola: new Set((r.movimento.scivola || []).map((i) => k(...caselle[i]))), chiuse: r.chiuse, salva: r.salva, salto: r.salto && { ...r.salto, caselle: Object.fromEntries(r.salto.caselle.map((c) => [k(c.x, c.y), { prove: [], opportunita: [], ...c }])) }, magie: r.magie || {}, bersagli: Object.fromEntries(modi.map((m) => [chiaveModo(m), Object.fromEntries(r.bersagli[chiaveModo(m)].map((s) => [s.cosa ? 'cosa:' + s.cosa : s.id, stima(s, m)]))])), fatti: fatti(u, r.colpi) };
  });
}
/** Che cosa copre una magia lanciata in un punto e chi prende, fra quelli che la squadra vede. @returns {Promise<AnteprimaArea>} */
export async function area(idUnita, magia, x, y, slot) { return ricordata(['area', idUnita, magia, x, y, slot].join(' '), { unita: idUnita, area: { magia, x, y, ...(slot && { slot }) } }, ({ area: a }) => ({ celle: a.caselle, imp: a.impedimento ? meno(a.impedimento) : a.caselle.length ? '' : 'Scegli una direzione', presi: a.presi.map((q) => ({ id: q.id, p: q.probabilita ?? null, imp: meno(q.impedimento) })), protetti: a.impedimento ? 0 : a.protetti })); }

/* ---------- schede ---------- */
/** Una scheda coi numeri del server, pronta da mostrare. */
const calcola = (p) => ({ ...p, competenza: p.foglio.competenza, passiva: p.foglio.passiva.tot, caratteristiche: p.foglio.caratteristiche, abilita: p.foglio.abilita });
/** I poteri e i numeri di ognuno; se il server ha perso la partita la riapre prima. */
async function domandaPoteri() { try { return await insisti('poteri', { partita: io.id }); } catch (e) { if (e.codice !== 404) throw e; io.versione = (await recupera()).versione; return insisti('poteri', { partita: io.id }); } }
/** Le schede del gruppo; in battaglia con ferite, risorse e condizioni di adesso. */
export async function schede() { const b = st.battaglia; const { poteri, fogli } = await domandaPoteri(); return resto.vista.gruppo.map((p) => { const u = b?.unita.find((q) => q.id === p.id); return calcola({ ...p, ...u, poteri: poteri[p.id], foglio: fogli[p.id] }); }); }

/* ---------- creazione del personaggio ---------- */
let eroi = null;
/** Le tabelle per la schermata di creazione. @returns {Promise<{razze:Object, classi:Object, serie:number[], punti:number, costo:Object<number,number>, abilita:Object, caratteristiche:Object, magie:Object}>} */
export async function creazione() { if (!T) { const r = await insisti('creazione'); eroi = r.pronti; Object.assign(MAGIE, r.tabelle.magie, r.tabelle.soffi); Object.assign(DOTI, r.tabelle.doti); Object.assign(ARMI, r.tabelle.armi); T = { ...r.tabelle, caratteristiche: NOMI_CAR, magie: MAGIE }; } return T; }
/** I personaggi pronti. */
export async function pronti() { await creazione(); return eroi; }
/** Scelte già complete per una classe. @param {string} classe @returns {Promise<Scelte>} */
export async function proposta(classe) { return (await insisti('proposta', { classe })).scelte; }
/** Che cosa manca, quanto si può scegliere e la scheda che ne verrebbe (null se ci sono errori oltre al nome mancante). @param {Scelte} s @returns {Promise<{errori:string[], abilita:{tot:number, classe:number}, incantesimi:number, finali:Object<string,number>, scheda:Object|null}>} */
export async function esamina(scelte) { const { esame } = await insisti('esamina', { scelte }); return { ...esame, scheda: esame.scheda && calcola({ ...esame.scheda, poteri: esame.poteri, foglio: esame.foglio }) }; }
/** Le stesse scelte rimesse in regola dopo un cambio. @param {Scelte} scelte @returns {Promise<Scelte>} */
export async function completa(scelte) { return (await insisti('completa', { scelte })).scelte; }
/** Avvisa il server che il personaggio è quasi pronto; se non riesce non cambia niente. @param {Scelte} scelte */
export function prepara(scelte) { chiedi('prepara', { scelte }).catch(() => {}); }
