// Uso: node avventura/compila.mjs [cartella] [uscita]. Trasforma i testi della storia in JSON e ne controlla la tenuta.
// Le quadre di un’opzione: [peso] [animo bene] [se …] [prova …] [costa …]. [animo …] dice che cosa racconta la scelta di chi la fa: legge, caos, bene o male, col peso da 1 a 3 (senza numero 1), anche due insieme: [animo caos 2, bene] oppure [animo caos 2] [animo bene].
// Sposta l’allineamento del protagonista una volta sola per scelta e non si vede. Le condizioni lo leggono con allineamento=legale_buono, allineamento.legge>=4 (il caos è sotto zero) e allineamento.bene<0 (da -10 a 10).
// Le fedi. Condizioni: devoto (paladino o chierico), credente, culto=legge, divinita=pelor, indole=buona|neutra|malvagia, fede=grazia|ammonito|disgrazia|rinuncia (solo i devoti).
// [colpa legge lieve] e [colpa dio:hextor grave] segnano la scelta che offende un culto o un dio: contano solo per il suo devoto. Un {ira_fatto=…} nella stessa scelta si scrive solo se la colpa vale.
// Effetti: ! fede grazia, ! fede ammonito, ! rinuncia, ! nuovo dio pelor. Nei testi {dio}, {dio:a} (anche di, da, per, davanti a) e {simbolo}.
import { readFileSync, writeFileSync, readdirSync, existsSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { join, dirname, resolve } from 'node:path';
import { PERSONAGGI, ABILITA, CAR, MAGIE, bonusAbilita, passivo } from './schede.js';
import { RAZZE, CLASSI, GENERI } from './creazione.js';
import { ritocca, innesta } from './agganci.mjs';
import { valuta, chiave, GENERE, PROTAGONISTI as PRONTI_ID } from './motore.js';
import { conViaggi, FILE as VIAGGI, CASUALI } from './compila-viaggi.mjs';
/** I ruoli che ha solo chi si crea il personaggio: nessun personaggio pronto. */
const FUORI = ['pacchetto', 'motore', 'rinominati', 'scene', 'regia'];
const NUOVI = ['campana', 'rete', 'corsia', 'miniera', 'tetti', 'carico', 'commilitone', 'fede_buona', 'fede_neutra', 'fede_malvagia'], PROTAGONISTI = [...PRONTI_ID, ...NUOVI];

const PESI = ['colore', 'eco', 'bivio', 'svolta'], MODI = ['normale', 'senza_ritorno'], COSTI = ['monete', 'mani', 'pozione', 'pozzo'], DOTI = ['creditore', 'immondo'];
const SOLA_LETTURA = ['protagonista', 'classe', 'razza', 'liv', 'monete', 'pozioni', 'razioni', 'modo', 'pf', 'proprio', 'genere', 'background', 'privilegio', 'allineamento', 'devoto', 'credente', 'culto', 'divinita', 'pantheon', 'indole', 'fede'], NUMERI = ['liv', 'monete', 'pozioni', 'razioni', 'pf'];
const ALLINEAMENTI = ['legale_buono', 'neutrale_buono', 'caotico_buono', 'legale_neutrale', 'neutrale', 'caotico_neutrale', 'legale_malvagio', 'neutrale_malvagio', 'caotico_malvagio'];
/** Le direzioni di [animo …]: l’asse e il verso. */
const ANIMO = { legge: ['legge', 1], caos: ['legge', -1], bene: ['bene', 1], male: ['bene', -1] };
const DIVINITA = JSON.parse(readFileSync(new URL('../avventura-rust/regole/dati/doti.json', import.meta.url), 'utf8')).divinita, CULTI = ['luce', 'guerra', 'legge', 'natura', 'viaggio', 'sapere', 'fortuna', 'mestieri', 'morte', 'tenebra'];
const INDOLI = ['buona', 'neutra', 'malvagia'], FEDE = ['no', 'grazia', 'ammonito', 'disgrazia', 'rinuncia'], DEVOTI = ['paladino', 'chierico'], PREPOSIZIONI = ['a', 'di', 'da', 'per', 'davanti a'];
const DIO = /^(?:dio(?::[^{}|]*)?|simbolo)$/, NOMINA_DIO = /\{(?:dio(?::[^{}]*)?|simbolo)\}/;
const CLASSI_PRONTE = Object.keys(CLASSI);
const ORIGINI = JSON.parse(readFileSync(new URL('../avventura-rust/storia/dati/background.json', import.meta.url), 'utf8')), VICENDE = ['sera', 'fenwald', 'pizzik', ...NUOVI];
/** Chi può essere il protagonista: i tre pronti, e ogni classe con ogni razza. p è la vicenda: chi si crea ha quella del suo background. */
const PRONTI = PRONTI_ID.map((p) => { const s = PERSONAGGI[p](); return { chi: p, p, proprio: 0, genere: GENERE[p], classe: chiave(s, 'classe'), razza: chiave(s, 'razza') }; });
const PROPRI = CLASSI_PRONTE.flatMap((classe) => VICENDE.map((p) => ({ chi: `un personaggio proprio ${classe} (${p})`, p, proprio: 1, classe }))), PERSONE = [...PRONTI, ...PROPRI], OGNUNO = [...PRONTI, ...PROPRI.flatMap((x) => Object.keys(RAZZE).map((razza) => ({ ...x, chi: `${x.chi} ${razza}`, razza })))];
const CON_BAMBINI = ['tessa', 'cordaio', 'fornaia'];
const ID = /^[\p{L}\d_]+$/u, FALSI = [0, 'no', 'nessuno', 'nessuna'];
const numero = (t) => (/^-?\d+$/.test(t) ? +t : t), piano = (t) => t.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();

/** I dati che non sono testo: se la cartella non ne ha di suoi, valgono quelli di storia/. */
export const DATI = { 'mappe.json': {}, 'creature.json': {}, 'scene.json': {}, 'regia.json': {}, 'rinominati.json': {}, 'pacchetto.json': {} };
const ESPRESSIONI = ['neutro', 'sorriso', 'preoccupato', 'arrabbiato', 'sorpreso', 'triste', 'pensieroso'];
function dato(testi, nome, E) {
  const f = testi.find((x) => x.nome === nome), qui = new URL('storia/' + nome, import.meta.url);
  try { return JSON.parse((f ? f.testo : readFileSync(qui, 'utf8')).replace(/^\uFEFF/, '')); } catch (e) { E(nome, 'JSON illeggibile: ' + e.message); return {}; }
}

/** testi: [{nome, testo}], fra cui bibbia.txt. Restituisce {storia, errori, avvisi, conti}; storia è null se ci sono errori. `svelta` salta i controlli sul grafo, lunghi: serve alle prove della pagina, la storia è la stessa. */
export function compila(testi, { svelta = false } = {}) {
  const errori = [], avvisi = [], E = (q, t) => errori.push({ q, t }), A = (q, t) => avvisi.push({ q, t });
  const S = { v: 1, versione: '', inizio: {}, variabili: {}, oggetti: {}, parlanti: {}, luoghi: {}, diario: {}, tessere: [], visioni: {}, frasi: {}, confronti: {}, nodi: {} };
  const MAPPE = dato(testi, 'mappe.json', E), CREATURE = dato(testi, 'creature.json', E), CIVILI = Object.values(MAPPE).flatMap((m) => (m.civili || []).map((c) => c.id)), SEGNI = ['rete', ...Object.values(MAPPE).flatMap((m) => (m.cose || []).map((c) => c.id))];
  const dove = new Map(), letti = new Map(), scritti = new Map(), daVerificare = [];
  const aggiungi = (m, k, v) => { if (!m.has(k)) m.set(k, []); m.get(k).push(v); };
  let contesto = 'bibbia'; // nodo, confronto o tessera a cui appartiene la riga: serve per sapere dove si legge e si scrive un nome

  /* ---------- condizioni ed effetti ---------- */
  /** Valori ammessi per un nome: {valori} o {min,max}; null se il nome non esiste. */
  function dominio(n) {
    if (S.variabili[n]) return S.variabili[n]; const [a, ...r] = n.split('.'), b = r.join('.'), si = { min: 0, max: 1 }, no = { min: -Infinity, max: Infinity };
    if (!b) return a === 'protagonista' ? { valori: PROTAGONISTI } : a === 'classe' ? { valori: CLASSI_PRONTE } : a === 'razza' ? { valori: Object.keys(RAZZE) } : a === 'proprio' ? si : a === 'genere' ? { valori: GENERI } : a === 'modo' ? { valori: MODI } : a === 'allineamento' ? { valori: ALLINEAMENTI } : a === 'background' ? { valori: ['nessuno', ...Object.keys(ORIGINI.background)] } : a === 'privilegio' ? { valori: ['nessuno', ...Object.keys(ORIGINI.background).filter((x) => ORIGINI.background[x].privilegio), ...Object.keys(ORIGINI.privilegi_liberi)] } : ['devoto', 'credente'].includes(a) ? si : a === 'culto' ? { valori: ['nessuno', ...CULTI] } : a === 'divinita' ? { valori: ['nessuna', ...Object.keys(DIVINITA)] } : a === 'pantheon' ? { valori: ['nessuno', ...new Set(Object.values(DIVINITA).map((x) => x.gruppo || 'terre'))] } : a === 'indole' ? { valori: INDOLI } : a === 'fede' ? { valori: FEDE } : NUMERI.includes(a) ? { min: 0, max: Infinity } : ['salve', 'ferite'].includes(a) ? { min: 0, max: Infinity } : null;
    switch (a) {
      case 'allineamento': return ['legge', 'bene'].includes(b) ? { min: -10, max: 10 } : null; case 'car': return CAR.includes(b) ? no : null; case 'bonus': case 'passivo': return ABILITA[b] ? no : null; case 'presente': case 'caduto': return PERSONAGGI[b] ? si : null;
      case 'visto': return S.nodi[b] ? si : null; case 'ha': if (b.startsWith('dote_')) return DOTI.includes(b.slice(5)) ? si : null; if (b.startsWith('magia_')) return MAGIE[b.slice(6)] ? si : null; return b === 'pozione' || S.oggetti[b] ? si : null; case 'salvata': return CIVILI.includes(b) ? { valori: ['no', ...Object.keys(PERSONAGGI), ...NUOVI] } : null; case 'sorte': return CIVILI.includes(b) ? { valori: ['salva', 'ferita', 'morta'] } : null; case 'bimbo': return CON_BAMBINI.includes(b) ? { valori: ['salvo', 'morto'] } : null; case 'segno': return SEGNI.includes(b) ? si : null; case 'strumento': return ORIGINI.strumenti[b] ? si : null; case 'lingua': return ORIGINI.lingue[b] ? si : null;
    }
    return null;
  }
  function controllaValore(q, n, v, d) {
    if (d.valori ? !d.valori.includes(v) : typeof v !== 'number' || v < d.min || v > d.max) E(q, `«${v}» non è un valore di «${n}»: ammessi ${d.valori ? d.valori.join(', ') : Number.isFinite(d.max) ? `da ${d.min} a ${d.max}` : 'solo numeri'}`);
  }
  function condizione(t, q) {
    const pezzi = t.match(/>=|<=|!=|[=<>!&|()]|[\p{L}\d_.\-]+|\S/gu) || []; let i = 0;
    const errore = (m) => { throw new Error(m); };
    const o = () => { const l = [e()]; while (pezzi[i] === '|') { i++; l.push(e()); } return l.length > 1 ? { op: 'o', di: l } : l[0]; };
    const e = () => { const l = [atomo()]; while (pezzi[i] === '&') { i++; l.push(atomo()); } return l.length > 1 ? { op: 'e', di: l } : l[0]; };
    const atomo = () => {
      const p = pezzi[i++]; if (p === undefined) errore('finisce a metà'); if (p === '!') return { op: 'non', di: atomo() };
      if (p === '(') { const x = o(); if (pezzi[i++] !== ')') errore('manca una parentesi chiusa'); return x; }
      if (!/^[\p{L}_][\p{L}\d_.]*$/u.test(p)) errore(`non capisco «${p}»`);
      if (!['=', '!=', '>=', '<=', '>', '<'].includes(pezzi[i])) return nome({ op: '?', n: p });
      const op = pezzi[i++], v = pezzi[i++]; if (v === undefined || !/^[\p{L}\d_\-]+$/u.test(v)) errore(`manca il valore dopo «${op}»`); return nome({ op, n: p, v: numero(v) });
    };
    const nome = (x) => {
      aggiungi(letti, x.n, { q, contesto });
      daVerificare.push(() => {
        const d = dominio(x.n); if (!d) return E(q, `nome non dichiarato nella condizione: «${x.n}»`);
        if (x.op === '?') { if (d.valori && !d.valori.some((v) => FALSI.includes(v))) A(q, `«${x.n}» da solo è sempre vero: nessuno dei suoi valori vale come «no»`); return; }
        if (!['=', '!='].includes(x.op) && d.valori) return E(q, `«${x.n}» non è un numero: si può confrontare solo con = e !=`); controllaValore(q, x.n, x.v, d);
      }); return x;
    };
    try { const x = o(); if (i < pezzi.length) errore(`«${pezzi[i]}» di troppo`); return x; } catch (x) { E(q, `condizione sbagliata [se ${t}]: ${x.message}`); return null; }
  }
  const unisci = (...l) => { l = l.filter(Boolean); return l.length > 1 ? { op: 'e', di: l } : l[0] || null; };
  const curatore = (q, id) => { if (PERSONAGGI[id] && !PERSONAGGI[id]().ris.mani) E(q, `«${id}» non impone le mani`); return personaggio(q, id); };
  const personaggio = (q, id) => { if (!PERSONAGGI[id]) E(q, `personaggio sconosciuto: «${id}»`); return id; };
  const oggetto = (q, id) => { if (id !== 'pozione') daVerificare.push(() => S.oggetti[id] || E(q, `oggetto non dichiarato: «${id}»`)); return id; };
  function effetti(t, q, se = null) {
    const l = [];
    for (const x of t.split(',').map((y) => y.trim())) {
      let m, e; const segno = (s, n) => (s === '-' ? -n : +n);
      if (!x) { E(q, 'effetto vuoto'); continue; }
      if ((m = /^riposo (breve|lungo)$/.exec(x))) e = { t: 'riposo', tipo: m[1] };
      else if ((m = /^entra (\S+)( temporaneo)?$/.exec(x))) e = { t: 'entra', id: personaggio(q, m[1]), ...(m[2] ? { temporaneo: true } : {}) };
      else if ((m = /^esce (\S+)$/.exec(x))) e = { t: 'esce', id: personaggio(q, m[1]) };
      else if ((m = /^diario (\S+)$/.exec(x))) { const id = m[1]; e = { t: 'diario', id }; daVerificare.push(() => S.diario[id] || E(q, `testo del diario non dichiarato: «${id}»`)); }
      else if (x === 'rinuncia') e = { t: 'rinuncia' };
      else if ((m = /^fede(?:\s+(.*))?$/.exec(x))) { if (!['grazia', 'ammonito'].includes(m[1])) { E(q, `«! ${x}»: si scrive «! fede grazia» o «! fede ammonito»; in disgrazia si cade solo con le colpe`); continue; } e = { t: 'fede', v: m[1] }; }
      else if ((m = /^nuovo dio(?:\s+(.*))?$/.exec(x))) { const d = DIVINITA[m[1]]; if (!d || d.senza_poteri) { E(q, `«! ${x}»: ${d ? `${m[1]} non dà poteri` : 'divinità sconosciuta'}; si scrive «! nuovo dio pelor»`); continue; } e = { t: 'nuovo_dio', id: m[1] }; }
      else if (x === 'guida attiva') e = { t: 'guida' };
      else if (x === 'monete/2') { e = { t: 'dimezza' }; aggiungi(scritti, 'monete', { q, contesto }); } // si perde metà, arrotondata per difetto
      else if ((m = /^peso (\S+)$/.exec(x)) && CAR.includes(m[1])) e = { t: 'peso', n: m[1] }; // svantaggio alle prove di quella caratteristica fino al riposo lungo
      else if ((m = /^([+-])\s*([\p{L}\d_]+)$/u.exec(x))) { e = { t: 'oggetto', id: oggetto(q, m[2]), d: segno(m[1], 1) }; aggiungi(scritti, 'ha.' + m[2], { q, contesto, d: e.d }); }
      else if ((m = /^pf\s*([+-])\s*(\d+)(?: di (\S+))?$/.exec(x))) e = { t: 'pf', d: segno(m[1], m[2]), ...(m[3] ? { di: m[3] === 'tutti' ? 'tutti' : personaggio(q, m[3]) } : {}) };
      else if ((m = /^mani\s*([+-])\s*(\d+)(?: di (\S+))?$/.exec(x))) e = { t: 'mani', d: segno(m[1], m[2]), ...(m[3] ? { di: curatore(q, m[3]) } : {}) };
      else if ((m = /^razioni\s*([+-])\s*(\d+)$/.exec(x))) e = { t: 'razioni', d: segno(m[1], m[2]) }; // il cibo dei viaggi
      else if ((m = /^(monete|pozioni)\s*([+=-])\s*(\d+)$/.exec(x))) { e = m[2] === '=' ? { t: m[1], v: +m[3] } : { t: m[1], d: segno(m[2], m[3]) }; aggiungi(scritti, m[1], { q, contesto }); }
      else if ((m = /^([\p{L}_][\p{L}\d_.]*)\s*(=|\+|-)\s*(-?[\p{L}\d_]+)$/u.exec(x))) {
        const [, n, op, v0] = m, v = numero(v0); e = op === '=' ? { t: 'poni', n, v } : { t: 'somma', n, d: segno(op, v) };
        if (op !== '=' && !(typeof v === 'number' && v >= 0)) { E(q, `dopo «${n}${op}» serve un numero`); continue; } aggiungi(scritti, n, { q, contesto });
        daVerificare.push(() => {
          const d = S.variabili[n]; if (!d) return E(q, SOLA_LETTURA.includes(n) || n.includes('.') ? `«${n}» si può solo leggere` : `variabile non dichiarata: «${n}»`); if (d.automatica) return E(q, `«${n}» la scrive il motore: qui si può solo leggere`);
          if (op === '=') controllaValore(q, n, v, d); else if (d.valori) E(q, `«${n}» non è un numero: usa ${n}=valore`);
        });
      } else { E(q, `effetto sconosciuto: «${x}»`); continue; }
      l.push(se ? { ...e, se } : e);
    }
    return l;
  }

  /* ---------- testi ---------- */
  function testo(t, q) {
    const senza = t.replace(/\{([^{}]*)\}/g, (_, x) => {
      if (x === 'nome') return ''; if (/^v:/.test(x)) { const n = x.slice(2).trim(); aggiungi(letti, n, { q, contesto }); daVerificare.push(() => dominio(n) || E(q, `nome non dichiarato: «{${x}}»`)); return ''; }
      if (/^(dio|simbolo)\b/.test(x) && !x.includes('|')) { if (!DIO.test(x) || (x.startsWith('dio:') && !PREPOSIZIONI.includes(x.slice(4)))) E(q, `segnaposto rotto «{${x}}»: si scrive {dio}, ${PREPOSIZIONI.map((y) => `{dio:${y}}`).join(', ')} o {simbolo}`); return ''; }
      const p = x.split('|'); if (p.length < 2 || p.length > 3 || !p.some(Boolean)) E(q, `segnaposto rotto «{${x}}»: si scrive {nome}, {maschile|femminile}, {maschile|femminile|neutro} o {v:variabile}`); return '';
    });
    if (/[{}]/.test(senza)) E(q, 'parentesi graffa spaiata: si scrive {nome}, {maschile|femminile} o {v:variabile}');
    if ((t.match(/«/g) || []).length !== (t.match(/»/g) || []).length) A(q, 'virgolette « » spaiate'); return t.trim();
  }
  /** Battuta o narrazione. */
  /** «[adatta]» davanti a una battuta: per chi si scrive il passato, il modello la può riscrivere. */
  function blocco(t, q, p, se = null) { const m = /^\[adatta\]\s*(.*)$/.exec(t); return m ? Object.assign(bloccoFisso(m[1], q, p, se), { adatta: true }) : bloccoFisso(t, q, p, se); }
  function bloccoFisso(t, q, p, se = null) {
    const m = /^(\p{Lu}[^:«»()\[\]]{0,40}?)\s*(?:\(([^)]*)\))?:\s*(.*)$/u.exec(t); let b = { chi: null, testo: t };
    if (m) {
      const [, chi, umore, resto] = m, noto = chi === 'Io' || S.parlanti[chi], frase = resto.startsWith('«');
      if (noto && !frase) E(q, `la battuta di ${chi} deve cominciare con «`);
      else if (!noto && frase && (umore !== undefined || chi.split(/\s+/).every((x) => /^\p{Lu}/u.test(x)))) E(q, `parlante non dichiarato: «${chi}»`);
      else if (!noto && frase) A(q, `«${chi}» non è fra i parlanti: la riga resta narrazione`);
      if (noto) b = { chi, ...(umore ? { umore: umore.trim() } : {}), ...(noto.img ? { img: noto.img } : {}), testo: resto };
    }
    b.testo = testo(b.testo, q); if (!b.testo) E(q, 'testo vuoto'); b.p = p; if (se) b.se = se; Object.defineProperty(b, 'q', { value: q }); return b;
  }
  /** Stacca le parentesi quadre iniziali: [[contenuto], resto]. */
  function quadre(t) { const l = []; let m; while ((m = /^\[([^\]]*)\]\s*/.exec(t))) { l.push(m[1].trim()); t = t.slice(m[0].length); } return [l, t]; }
  function conSe(t, q) { const m = /^\[se\s+([^\]]*)\]\s*(.*)$/.exec(t); if (m) return [condizione(m[1], q), m[2]]; if (/^\[(?!adatta\])/.test(t)) E(q, 'parentesi quadra non riconosciuta a inizio riga: qui è ammesso solo [se …]'); return [null, t]; }
  /** Stacca gli effetti {…} in coda, senza confonderli con {o|a} o {nome}. */
  function coda(t, q) { const m = /^(.*?)\s*(?:^|\s)\{([^{}|]*)\}$/.exec(t); return m && m[2] !== 'nome' && !/^v:/.test(m[2]) && !DIO.test(m[2]) ? [m[1].trim(), effetti(m[2], q)] : [t, []]; }
  function freccia(t, q) { // "testo -> a / b {effetti}"
    const i = t.lastIndexOf('->'); if (i < 0) return null; const [resto, eff] = coda(' ' + t.slice(i + 2).trim(), q), a = resto.trim().split(/\s*\/\s*/);
    if (a.some((x) => !ID.test(x))) E(q, `destinazione scritta male: «${resto.trim()}»`); return { testo: t.slice(0, i).trim(), a, effetti: eff };
  }
  const coppie = (l, q) => { const o = {}; for (const x of l) { const i = x.indexOf(':'); if (i < 0) o[x.trim()] = true; else o[x.slice(0, i).trim()] = x.slice(i + 1).trim(); } return o; };
  const destinazione = (q, a) => { if (a !== 'resta') daVerificare.push(() => S.nodi[a] || E(q, `destinazione inesistente: «${a}»`)); return a; };
  const unico = (tipo, id, q) => { const k = tipo + ' ' + id; if (dove.has(k)) E(q, `${tipo} «${id}» già dichiarato in ${dove.get(k)}`); else dove.set(k, q); };
  const righe = (f) => f.testo.replace(/^\uFEFF/, '').split(/\r?\n/).map((r, i) => ({ q: `${f.nome}:${i + 1}`, t: r.trim(), rientro: /^[ \t]*/.exec(r)[0].replace(/\t/g, '  ').length })).filter((r) => !r.t.startsWith('//'));
  const luogo = (q, id) => { if (!S.luoghi[id]) E(q, `luogo non dichiarato: «${id}»`); return id; };

  const V = conViaggi({ S, E, A, condizione, effetti, destinazione, daVerificare, testo, blocco });

  /* ---------- bibbia ---------- */
  function bibbia(f) {
    let lista = null, finita = () => {};
    const chiudi = () => { finita(); finita = () => {}; lista = null; };
    const apri = (l, cosa, q) => { lista = l; finita = () => { if (!l.length || l.at(-1).se) E(q, `${cosa} senza variante di chiusura: l’ultima riga non deve avere condizioni`); else if (l.slice(0, -1).some((r) => !r.se)) A(q, `${cosa}: le righe dopo quella senza condizione non si vedranno mai`); }; };
    for (const { q, t, rientro } of righe(f)) {
      if (!t) continue; let m;
      if (rientro >= 2) { if (!lista) { E(q, 'riga rientrata fuori da una tessera o da una frase'); continue; } const [se, r] = conSe(t, q); if (r === 'salta' && contesto === 'tessera') { lista.push({ ...(se ? { se } : {}), testo: '' }); continue; } /* a chi vale, questa tessera non si mostra */ lista.push({ ...(se ? { se } : {}), testo: lista.inglese ? r : testo(r, q) }); if (!r) E(q, 'testo vuoto'); continue; }
      chiudi(); contesto = 'bibbia';
      if ((m = /^(variabile|automatica)\s+(\S+?)\s*:\s*(.+?)\s*=\s*(\S+)$/.exec(t))) {
        const [, tipo, n, v, ini] = m, iniziale = numero(ini), r = /^(-?\d+)\.\.(-?\d+)$/.exec(v), d = r ? { min: +r[1], max: +r[2] } : { valori: v.split(',').map((x) => numero(x.trim())) }; unico('variabile', n, q);
        if (tipo === 'automatica') { d.automatica = true; if (!['salve', 'ferite', 'morti', 'bambini_morti'].includes(n) && !(/^(salvata|sorte|bimbo|segno|caduto)\./.test(n) && dominio(n))) E(q, `il motore non scrive «${n}»: le automatiche sono salve, ferite, morti, bambini_morti, salvata.civile, sorte.civile, bimbo.civile, segno.cosa, caduto.personaggio`); }
        else if (SOLA_LETTURA.includes(n) || !ID.test(n)) E(q, `nome di variabile non ammesso: «${n}»`);
        S.variabili[n] = { ...d, iniziale }; controllaValore(q, n, iniziale, d); dove.set('riga ' + n, q);
      } else if ((m = /^oggetto\s+([\p{L}\d_]+)\s*:\s*(.+)$/u.exec(t))) { const [nome, ...r] = m[2].split('|').map((x) => x.trim()); unico('oggetto', m[1], q); S.oggetti[m[1]] = { nome, indizio: r.includes('indizio'), ...(r.includes('riservato') ? { riservato: true } : {}), testo: r.filter((x) => !['indizio', 'riservato'].includes(x)).join(' ') }; }
      else if ((m = /^parlante\s+([^:]+?)\s*:\s*(.*)$/.exec(t))) { const o = { img: null, testo: '' }; for (const x of m[2].split('|').map((y) => y.trim())) { const i = /^img\s+(\S+)$/.exec(x); if (i) o.img = i[1]; else o.testo = x; } unico('parlante', m[1], q); S.parlanti[m[1]] = o; }
      else if ((m = /^luogo\s+([\p{L}\d_]+)\s*:\s*(.+)$/u.exec(t))) { unico('luogo', m[1], q); S.luoghi[m[1]] = m[2]; }
      else if ((m = /^diario\s+([\p{L}\d_]+)\s*:\s*(.+)$/u.exec(t))) { unico('diario', m[1], q); S.diario[m[1]] = testo(m[2], q); }
      else if ((m = /^visione\s+([\p{L}\d_]+)\s*:\s*riserva\s+(\S+)\s*\|\s*(.+)$/u.exec(t))) {
        const [, id, riserva, prompt] = m; unico('visione', id, q); S.visioni[id] = { riserva, prompt }; daVerificare.push(() => luogo(q, riserva)); if (/[{}]/.test(prompt.replace(/\{[^{}]*\}/g, ''))) E(q, 'parentesi graffa spaiata nel prompt');
        for (const [, x] of prompt.matchAll(/\{([^{}]*)\}/g)) daVerificare.push(() => S.frasi[x] || E(q, `segnaposto senza frase: «{${x}}»`));
      } else if ((m = /^frase\s+([\p{L}\d_]+)\s*:?$/u.exec(t))) { unico('frase', m[1], q); const l = (S.frasi[m[1]] = []); l.inglese = true; contesto = 'frase'; apri(l, `frase «${m[1]}»`, q); }
      else if ((m = /^tessera\s+([\p{L}\d_]+)\s*(?:\|(.*))?$/u.exec(t))) {
        const o = coppie((m[2] || '').split('|').filter((x) => x.trim()), q), varianti = []; unico('tessera', m[1], q); if (!/^\d+$/.test(o.peso || '')) E(q, `tessera «${m[1]}» senza peso`); if (!o.titolo) A(q, `tessera «${m[1]}» senza titolo`);
        for (const k in o) if (!['peso', 'titolo'].includes(k)) E(q, `voce sconosciuta nella tessera: «${k}»`); S.tessere.push({ id: m[1], peso: +o.peso || 0, titolo: typeof o.titolo === 'string' ? testo(o.titolo, q) : m[1][0].toUpperCase() + m[1].slice(1).replace(/_/g, ' '), varianti }); contesto = 'tessera'; apri(varianti, `tessera «${m[1]}»`, q);
      } else E(q, `riga della bibbia non riconosciuta: «${t.slice(0, 60)}»`);
    }
    chiudi();
  }

  /* ---------- nodi ---------- */
  function storia(f) {
    let n = null, c = null, d = null, opz = null, rientroOpz = 0, bersaglio = null, p = 0, pila = [];
    const se = () => unisci(...pila.map((x) => x.se)); let aperto = null; // nodo già scritto che un aggancio ha riaperto
    const chiudiBlocchi = () => { for (const x of pila) E(x.q, 'blocco [se …]{ mai chiuso'); pila = []; if (aperto) { innesta(aperto, n, E); aperto = null; } };
    for (const { q, t, rientro } of righe(f)) {
      if (!t) { p++; continue; } let m;
      if ((m = /^===\s*confronto\s+([\p{L}\d_]+)\s*\|?(.*)$/u.exec(t))) {
        chiudiBlocchi(); n = opz = d = bersaglio = null; const o = coppie(m[2].split('|').filter((x) => x.trim()), q); unico('confronto', m[1], q); contesto = 'confronto ' + m[1];
        c = S.confronti[m[1]] = { chi: o.chi || null, luogo: o.luogo || null, pazienza: +o.pazienza || 0, vinto: o.vinto, rinuncia: o.rinuncia, sbaglio: [], dichiarazioni: [] }; Object.defineProperty(c, 'q', { value: q });
        if (!(c.pazienza > 0)) E(q, 'confronto senza pazienza'); if (!o.vinto) E(q, 'confronto senza «vinto»'); else destinazione(q, o.vinto); if (!o.rinuncia) E(q, 'confronto senza «rinuncia»'); else destinazione(q, o.rinuncia); if (o.luogo) luogo(q, o.luogo);
        if (o.chi && !S.parlanti[o.chi]) E(q, `parlante non dichiarato: «${o.chi}»`); for (const k in o) if (!['chi', 'luogo', 'pazienza', 'vinto', 'rinuncia'].includes(k)) E(q, `voce sconosciuta nel confronto: «${k}»`); continue;
      }
      if ((m = /^=\+\s*([\p{L}\d_]+)(?:\s*\|\s*(in fondo|dopo «[^»]+»))?$/u.exec(t))) {
        chiudiBlocchi(); c = d = opz = bersaglio = null; n = null; contesto = m[1]; if (!S.nodi[m[1]]) { E(q, `nodo da riaprire inesistente: «${m[1]}»`); continue; }
        aperto = S.nodi[m[1]]; n = { blocchi: [], effetti: [], opzioni: [], passaggi: [], speciale: null, q, dove: m[2] }; continue;
      }
      if (/^~/.test(t)) { if (aperto) ritocca(aperto, t.slice(1).trim(), q, { E, destinazione, titolo: testo }); else E(q, '«~» vale solo dopo «=+ nodo»'); continue; }
      if (/^==/.test(t)) {
        m = /^==\s*([\p{L}\d_]+)\s*(?:\|(.*))?$/u.exec(t); chiudiBlocchi(); c = d = opz = bersaglio = null; if (!m) { E(q, 'testata di nodo scritta male'); n = null; continue; }
        const o = coppie((m[2] || '').split('|').filter((x) => x.trim()), q); if (m[1] === 'resta') E(q, '«resta» è una parola riservata'); unico('nodo', m[1], q); contesto = m[1];
        n = S.nodi[m[1]] = { titolo: typeof o.titolo === 'string' ? testo(o.titolo, q) : null, luogo: o.luogo || null, blocchi: [], effetti: [], opzioni: [], passaggi: [], speciale: null }; Object.defineProperty(n, 'q', { value: q });
        for (const k in o) { if (['perla', 'memorabile', 'fine', 'una'].includes(k) && o[k] === true) n[k] = true; else if (k === 'evento' && typeof o[k] === 'string') n.evento = o[k]; else if (!(['luogo', 'titolo', 'musica'].includes(k) && typeof o[k] === 'string')) E(q, `voce sconosciuta nella testata: «${k}»`); }
        if (o.luogo) luogo(q, o.luogo); if (n.memorabile && !n.evento) E(q, 'nodo memorabile senza «evento: id»'); if (n.evento && !n.memorabile) E(q, '«evento» vale solo in un nodo memorabile'); if (n.evento && !S.visioni[n.evento]) E(q, `visione non dichiarata: «${n.evento}»`); continue;
      }
      if (!n && !c) { E(q, 'testo fuori da un nodo'); continue; }
      if ((m = /^\[se\s+([^\]]*)\]\s*\{$/.exec(t))) { if (rientro < rientroOpz + 2) opz = null; pila.push({ se: condizione(m[1], q), q }); continue; }
      if (/^\}\s*altrimenti\s*\{$/.test(t)) { const x = pila.at(-1); if (!x || x.altro) E(q, '«}altrimenti{» senza un [se …]{ aperto'); else { x.se = x.se && { op: 'non', di: x.se }; x.altro = true; } continue; }
      if (t === '}') { if (!pila.pop()) E(q, 'parentesi } di troppo'); continue; }
      if (c) { // confronto
        if (/^#/.test(t)) { m = /^#\s*([\p{L}\d_]+)\s*(.*)$/u.exec(t); if (!m) { E(q, 'dichiarazione scritta male'); continue; } const [s] = m[2] ? conSe(m[2], q) : [null]; if (c.dichiarazioni.some((x) => x.id === m[1])) E(q, `dichiarazione «${m[1]}» ripetuta`); d = { id: m[1], se: unisci(se(), s), battuta: null, incalza: null, oppone: null }; Object.defineProperty(d, 'q', { value: q }); c.dichiarazioni.push(d); bersaglio = null; continue; }
        if ((m = /^sbaglio:\s*(.*)$/.exec(t))) { if (d) E(q, '«sbaglio:» va subito sotto la testata del confronto'); const [s, r] = conSe(m[1], q); c.sbaglio.push(blocco(r, q, p, unisci(se(), s))); continue; }
        if (!d) { E(q, 'riga del confronto prima della prima dichiarazione'); continue; }
        if ((m = /^incalza:\s*(.*)$/.exec(t))) { if (d.incalza) E(q, '«incalza» ripetuto'); const [r, eff] = coda(m[1], q); d.incalza = { blocchi: [], effetti: eff }; bersaglio = d.incalza; if (r) { const [s, x] = conSe(r, q); bersaglio.blocchi.push(blocco(x, q, p, s)); } else if (!eff.length) E(q, '«incalza» vuoto'); continue; }
        if ((m = /^oppone\s+([\p{L}\d_]+):\s*(.*)$/u.exec(t))) {
          if (d.oppone) E(q, 'una dichiarazione ha una sola prova giusta: «oppone» ripetuto'); const g = freccia(m[2], q); if (!g || !['avanti', 'vinto'].includes(g.a.join())) { E(q, '«oppone» deve finire con «-> avanti» o «-> vinto»'); continue; }
          d.oppone = { oggetto: oggetto(q, m[1]), blocchi: [], a: g.a[0], effetti: g.effetti }; aggiungi(letti, 'ha.' + m[1], { q, contesto }); bersaglio = d.oppone; if (g.testo) { const [s, x] = conSe(g.testo, q); bersaglio.blocchi.push(blocco(x, q, p, s)); } continue;
        }
        const [s, r] = conSe(t, q); if (bersaglio) { const [x, eff] = coda(r, q); bersaglio.effetti.push(...eff); if (x) bersaglio.blocchi.push(blocco(x, q, p, unisci(se(), s))); } else if (d.battuta) E(q, 'una dichiarazione è una riga sola'); else { d.se = unisci(d.se, s); d.battuta = blocco(r, q, p); } continue;
      }
      if (opz && rientro >= rientroOpz + 2 && !/^[?!@]|^->/.test(t)) { const [s, r] = conSe(t, q); opz.risposta.push(blocco(r, q, p, unisci(...pila.slice(opz.livello).map((x) => x.se), s))); continue; }
      opz = null;
      if (/^\?/.test(t)) { opzione(t.slice(1).trim(), q, rientro); continue; }
      const [s0, r] = conSe(t, q), s = unisci(se(), s0);
      if (/^!/.test(r)) { n.effetti.push(...effetti(r.slice(1).trim(), q, s)); continue; }
      if (/^\?/.test(r)) { E(q, 'la condizione di un’opzione va dopo il peso: ? [peso] [se …] testo'); continue; }
      if (/^->/.test(r)) { const g = freccia(r, q); if (g.a.length > 1) E(q, 'un passaggio ha una sola destinazione'); if (g.a[0] === 'resta') E(q, 'un passaggio non può restare dov’è'); if (n.passaggi.length && !n.passaggi.at(-1).se) E(q, 'passaggio irraggiungibile: quello prima non ha condizioni e vale sempre'); n.passaggi.push({ ...(s ? { se: s } : {}), a: destinazione(q, g.a[0]), effetti: g.effetti }); continue; }
      if (/^@/.test(r)) { speciale(r, q, s); continue; }
      n.blocchi.push(blocco(r, q, p, s));
    }
    chiudiBlocchi();
    function opzione(t, q, rientro) {
      const [l, resto] = quadre(t), g = freccia(resto, q), o = { peso: null, testo: '', a: null, risposta: [], effetti: g?.effetti || [] }; let s = null, prova = null, m;
      for (const x of l) {
        if (PESI.includes(x)) { if (o.peso) E(q, 'opzione con due pesi'); o.peso = x; } else if ((m = /^se\s+(.*)$/.exec(x))) s = unisci(s, condizione(m[1], q));
        else if (/^(prova|salvezza)\b/.test(x)) {
          m = /^(?:prova|salvezza)\s+(\S+)\s+(\d+)(?:\s+di\s+(\S+))?(?:\s+con\s+(vantaggio|svantaggio))?$/.exec(x); if (!m) { E(q, `prova scritta male: [${x}]`); continue; } const ab = piano(m[1]); if (!ABILITA[ab] && !CAR.includes(ab)) E(q, `abilità sconosciuta: «${m[1]}»`);
          prova = { abilita: ab, cd: +m[2], ...(m[3] ? { di: personaggio(q, m[3]) } : {}), vantaggio: m[4] === 'vantaggio' ? 1 : m[4] ? -1 : 0, ...(/^s/.test(x) ? { salvezza: true } : {}) }; if (prova.salvezza && !CAR.includes(ab)) E(q, 'un tiro salvezza è su una caratteristica');
        } else if (/^costa\b/.test(x)) {
          m = /^costa\s+(?:(\d+)\s+)?([\p{L}\d_]+)(?:\s+di\s+(\S+))?$/u.exec(x); if (!m || (m[3] && m[2] !== 'mani')) { E(q, `costo scritto male: [${x}]`); continue; } const cosa = { moneta: 'monete', pozioni: 'pozione' }[m[2]] || m[2]; if (!COSTI.includes(cosa)) { oggetto(q, cosa); aggiungi(letti, 'ha.' + cosa, { q, contesto }); if (+m[1] > 1) E(q, 'di un oggetto se ne può spendere uno solo'); }
          o.costo = { n: +(m[1] || 1), cosa, ...(m[3] ? { di: curatore(q, m[3]) } : {}) }; if (o.effetti.some((e) => (e.d < 0 && (e.t === cosa || e.id === cosa)))) A(q, `il costo toglie già «${cosa}»: negli effetti si toglie una seconda volta`);
        } else if (/^animo\b/.test(x)) {
          o.animo ||= {};
          for (const y of x.slice(5).split(',')) { m = /^\s*(\S+)(?:\s+([1-3]))?\s*$/.exec(y); const [asse, verso] = (m && ANIMO[m[1]]) || []; if (!asse) E(q, `animo scritto male: [${x}]. Si scrive legge, caos, bene o male, col peso da 1 a 3`); else if (o.animo[asse]) E(q, `[${x}] tocca due volte lo stesso asse: legge e caos, come bene e male, si escludono`); else o.animo[asse] = verso * (m[2] || 1); }
        } else if (/^colpa\b/.test(x)) {
          const COME = 'Si scrive [colpa legge lieve], [colpa luce grave] o [colpa dio:hextor grave]'; m = /^colpa\s+(dio:)?(\S+)\s+(\S+)$/.exec(x); if (!m) { E(q, `colpa scritta male: [${x}]. ${COME}`); continue; }
          if (!['lieve', 'grave'].includes(m[3])) E(q, `[${x}]: una colpa è lieve o grave, non «${m[3]}»`);
          if (m[1] ? !DIVINITA[m[2]] || DIVINITA[m[2]].senza_poteri : !CULTI.includes(m[2])) E(q, `[${x}]: ${m[1] ? 'divinità sconosciuta' : 'culto sconosciuto'} «${m[2]}». ${m[1] ? COME : `I culti sono ${CULTI.join(', ')}`}`);
          const k = m[1] ? 'dio' : 'culto'; if (o.colpe?.some((y) => y[k] === m[2])) E(q, `[${x}]: la scelta ha già una colpa per «${m[2]}»`); (o.colpe ||= []).push({ [k]: m[2], peso: m[3] });
        } else E(q, `parentesi quadra sconosciuta: [${x}]`);
      }
      if (!o.colpe && o.effetti.some((e) => e.n === 'ira_fatto' && e.v !== 'no')) E(q, '«ira_fatto» ricorda una colpa: nella scelta manca [colpa …]');
      s = unisci(se(), s); if (s) o.se = s; if (!o.peso) E(q, 'opzione senza peso: serve [colore], [eco], [bivio] o [svolta]');
      if (!g) E(q, 'opzione senza destinazione: manca «->»'); else {
        if (prova && g.a.length !== 2) E(q, 'prova con un solo esito: si scrive -> successo / fallimento'); if (!prova && g.a.length > 1) E(q, 'due destinazioni senza una prova'); if (g.a.length > 2) E(q, 'troppe destinazioni');
        o.a = destinazione(q, g.a[0]); if (prova) { o.prova = prova; o.no = destinazione(q, g.a[1] || g.a[0]); }
      }
      o.testo = testo(g ? g.testo : resto, q); if (!o.testo) E(q, 'opzione senza testo'); Object.defineProperties(o, { q: { value: q }, livello: { value: pila.length } }); n.opzioni.push(o); opz = o; rientroOpz = rientro;
    }
    function speciale(r, q, s) {
      if (/^@(viaggio|meta)\b/.test(r)) return V.riga(r, q, s, n, freccia);
      if (n.speciale) { E(q, 'un nodo può avere un solo blocco @'); return; } let m, x = null;
      if ((m = /^@battaglia\s+(\S+)\s*->\s*(.*)$/.exec(r))) {
        const def = MAPPE[m[1]], esiti = coppie(m[2].split('|'), q); if (!def) { E(q, `mappa sconosciuta: «${m[1]}»`); return; } x = { t: 'battaglia', id: m[1], esiti };
        const possibili = def.esplora ? ['persa', ...(def.uscita ? ['uscita'] : []), ...def.cose.filter((o) => o.finisce).map((o) => o.finisce)] : ['vinta', 'persa', ...(def.campo?.fuga ? ['fuga'] : []), ...(def.cose || []).filter((o) => o.finisce).map((o) => o.finisce)];
        for (const k of possibili) if (typeof esiti[k] !== 'string') E(q, `battaglia senza l’esito «${k}: nodo»`); for (const k in esiti) { if (typeof esiti[k] !== 'string') E(q, `esito scritto male: «${k}»`); else if (!possibili.includes(k)) { if (k === 'vinta') { destinazione(q, esiti[k]); A(q, 'un’esplorazione non finisce mai con «vinta»: questa strada non si apre'); delete esiti[k]; } else E(q, `la mappa «${m[1]}» non ha l’esito «${k}»`); } else destinazione(q, esiti[k]); }
      } else if ((m = /^@confronto\s+(\S+)$/.exec(r))) { x = { t: 'confronto', id: m[1] }; daVerificare.push(() => S.confronti[x.id] || E(q, `confronto inesistente: «${x.id}»`)); }
      else if ((m = /^@visione\s+(\S+)$/.exec(r))) { x = { t: 'visione', evento: m[1] }; if (!S.visioni[m[1]]) E(q, `visione non dichiarata: «${m[1]}»`); }
      else if ((m = /^@livello\s+(\d+)$/.exec(r))) { x = { t: 'livello', liv: +m[1] }; if (![2, 3].includes(x.liv)) E(q, 'per ora esistono solo i livelli 2 e 3'); }
      else { E(q, `blocco sconosciuto: «${r}»`); return; }
      if (s) x.se = s; Object.defineProperty(x, 'q', { value: q }); n.speciale = x;
    }
  }

  const b = testi.find((f) => f.nome === 'bibbia.txt'); if (!b) { E('bibbia.txt', 'manca il file bibbia.txt'); return { storia: null, errori, avvisi, conti: conta() }; } bibbia(b); V.leggi(testi.find((f) => f.nome === VIAGGI), (id) => testi.some((f) => new RegExp(`^==\\s*${id}(?![\\p{L}\\d_])`, 'mu').test(f.testo))); V.leggiCasuali(testi.find((f) => f.nome === CASUALI));
  const ultimo = (f) => +(f.nome === 'agganci.txt'); for (const f of testi.filter((x) => x !== b && ![VIAGGI, CASUALI].includes(x.nome) && !(x.nome in DATI)).sort((x, y) => ultimo(x) - ultimo(y) || (x.nome < y.nome ? -1 : 1))) storia(f);
  for (const f of daVerificare) f();
  for (const c of Object.values(S.confronti)) {
    if (!c.dichiarazioni.some((d) => d.oppone?.a === 'vinto')) E(c.q, 'confronto che non si può vincere: nessuna dichiarazione porta a «-> vinto»'); if (!c.sbaglio.length) A(c.q, 'confronto senza righe «sbaglio:»: si userà una frase generica');
    for (const d of c.dichiarazioni) if (!d.battuta) E(d.q, `dichiarazione «${d.id}» senza testo`); if (c.dichiarazioni.at(-1)?.oppone?.a === 'avanti') E(c.dichiarazioni.at(-1).q, 'dopo l’ultima dichiarazione non c’è un «avanti»: usa -> vinto'); if (c.dichiarazioni.length && c.dichiarazioni.every((d) => d.se)) E(c.q, 'confronto senza una dichiarazione visibile da subito');
  }
  for (const p of PROTAGONISTI) { S.inizio[p] = 'inizio_' + p; if (!S.nodi['inizio_' + p]) E('storia', `manca il nodo d’ingresso «inizio_${p}»`); }
  if (S.nodi.inizio_segreto) S.inizio.segreto = 'inizio_segreto';
  if (!S.tessere.some((t) => t.id === 'morte') && Object.values(S.nodi).some((n) => n.speciale?.t === 'battaglia')) E('bibbia.txt', 'manca «tessera morte»: serve a chi muore in «Senza ritorno»');
  for (const [k, n] of Object.entries(S.nodi)) {
    const s = n.speciale; if (n.fine && (n.opzioni.length || n.passaggi.length || s)) E(n.q, `il nodo di fine «${k}» non può avere opzioni, passaggi o blocchi @`);
    if (['visione', 'livello'].includes(s?.t)) { if (!n.passaggi.some((p) => !p.se)) E(s.q, `dopo @${s.t} serve un passaggio «-> nodo» senza condizione`); if (n.opzioni.length) E(s.q, `un nodo con @${s.t} non può avere opzioni`); }
    if (['battaglia', 'confronto'].includes(s?.t) && !s.se && (n.opzioni.length || n.passaggi.length)) E(s.q, `dopo @${s.t} si va dove dicono i suoi esiti: opzioni e passaggi non si vedrebbero mai`);
  }
  accessori();
  if (!errori.length && !svelta) grafo();
  const conti = conta(); if (errori.length) return { storia: null, errori, avvisi, conti };
  // i segni [animo …] e [colpa …] non cambiano la storia: le partite cominciate non devono ricominciare la scena
  S.versione = createHash('sha256').update(JSON.stringify(S, function (k, v) { return k === 'animo' || k === 'colpe' || (this === S && FUORI.includes(k)) ? undefined : v; })).digest('hex').slice(0, 12); return { storia: S, errori, avvisi, conti };

  /* ---------- ciò che accompagna i testi: mappe, creature, scene, regia, nomi cambiati, numero del pacchetto ---------- */
  function accessori() {
    Object.assign(S, { mappe: MAPPE, creature: CREATURE });
    for (const [id, m] of Object.entries(MAPPE)) {
      if (m.id !== id) E('mappe.json', `la mappa «${id}» ha un id diverso: «${m.id}»`);
      for (const n of [...(m.nemici || []), ...(m.alleati || []), ...(m.arrivi || []), ...Object.values(m.livelli || {}).flatMap((l) => [...(l.in_piu || []), ...(l.rinforzi || [])])]) if (!CREATURE[n.tipo]) E('mappe.json', `mappa «${id}»: creatura sconosciuta «${n.tipo}»`);
    }
    const p = dato(testi, 'pacchetto.json', E);
    if (!Number.isInteger(p.versione) || p.versione < 1 || !/^\d+\.\d+\.\d+$/.test(p.motore || '')) E('pacchetto.json', 'servono «versione» (un numero intero da 1) e «motore» (per esempio "0.1.2")');
    Object.assign(S, { pacchetto: p.versione, motore: p.motore });
    const rinominati = dato(testi, 'rinominati.json', E).nodi || {};
    for (const [da, a] of Object.entries(rinominati)) { if (S.nodi[da]) E('rinominati.json', `«${da}» esiste ancora: non va fra i rinominati`); if (a && !S.nodi[a] && !(a in rinominati)) E('rinominati.json', `«${da}» porta a «${a}», che non esiste`); }
    S.rinominati = rinominati;
    // le pedine dicono dove portano; qui si scrive quale scelta del nodo è (quella che la pagina conosce)
    S.scene = dato(testi, 'scene.json', () => {});
    if (testi.some((x) => x.nome === 'scene.json') || S.nodi.mercato) for (const [nodo, s] of Object.entries(S.scene)) {
      const n = S.nodi[nodo]; if (!n) { E('scene.json', `scena di un nodo che non esiste: «${nodo}»`); continue; }
      const indice = (a) => { const i = n.opzioni.findIndex((o) => o.a === a); if (i < 0) E('scene.json', `«${nodo}»: nessuna scelta porta a «${a}»`); return i; };
      for (const q of s.pedine || []) q.i = indice(q.a);
      for (const q of s.folla || []) if (q.se !== undefined) q.se = indice(q.se);
    } else S.scene = {};
    const r = dato(testi, 'regia.json', E);
    for (const [nodo, x] of Object.entries(r.nodi || {})) {
      if (!S.nodi[nodo]) E('regia.json', `regia di un nodo che non esiste: «${nodo}»`);
      for (const k in x) if (!['fondale', 'figure', 'espressioni'].includes(k)) E('regia.json', `«${nodo}»: voce sconosciuta «${k}»`);
      for (const y of x.espressioni || []) if (!ESPRESSIONI.includes(y.e)) E('regia.json', `«${nodo}»: espressione sconosciuta «${y.e}»`);
    }
    S.regia = r;
  }

  /* ---------- controlli sul grafo ---------- */
  function grafo() {
    const N = S.nodi, nomi = Object.keys(N), archi = {};
    for (const k of nomi) {
      const n = N[k], l = (archi[k] = []), s = n.speciale;
      if (s?.t === 'battaglia') for (const x in s.esiti) l.push({ a: s.esiti[x], se: s.se }); if (s?.t === 'confronto') { const c = S.confronti[s.id]; l.push({ a: c.vinto, se: s.se }, { a: c.rinuncia, se: s.se }); }
      for (const o of n.opzioni) { const g = { se: o.se, di: o.prova?.di || o.costo?.di, o }; if (o.a !== 'resta') l.push({ ...g, a: o.a, esito: o.prova ? 'successo' : null }); if (o.no && o.no !== 'resta') l.push({ ...g, a: o.no, esito: 'fallimento' }); }
      for (const p of n.passaggi) { l.push({ a: p.a, se: p.se, passaggio: true }); if (!p.se) break; }
      l.push(...V.archi(n));
    }
    /** Lettura parziale: conosce il protagonista e chi è presente, il resto è ignoto. */
    const noto = (ctx) => { const P = ctx.proprio ? null : PERSONAGGI[ctx.p](), C = CLASSI[ctx.classe], lancia = [...(C.trucchetti || []), ...(C.incantesimi || []), ...(C.sempre || [])]; return (n) => {
      if (n in ctx) return ctx[n]; const [a, b] = n.split('.'); if (n === 'protagonista') return ctx.p; if (n === 'devoto') return +DEVOTI.includes(ctx.classe); if (DEVOTI.includes(ctx.classe)) { if (n === 'credente') return 1; } else if (n === 'fede') return 'no'; else if (/^fede_/.test(ctx.p)) { if (n === 'indole') return ctx.p.slice(5); if (n === 'credente' && ctx.p !== 'fede_neutra') return 1; }
      if (a === 'presente') return b === ctx.p ? 1 : undefined; if (a === 'ha' && b.startsWith('dote_') && ctx.classe !== 'warlock') return 0; if (a === 'ha' && b.startsWith('magia_') && !lancia.includes(b.slice(6))) return 0;
      if (!ctx.proprio) { if (n === 'background' || n === 'privilegio') return 'nessuno'; if (a === 'strumento') return 0; }
      if (P) switch (a) { case 'car': return P.car[b]; case 'bonus': return bonusAbilita(P, b); case 'passivo': return passivo(P, b); } }; };
    const aperto = (g, ctx, L) => valuta(g.se, L) !== false && !(g.di && (g.di === ctx.p || L('presente.' + g.di) === 0)) && !(ctx.senza && g.esito === ctx.senza) && !(g.o?.costo?.cosa === 'mani' && !g.o.costo.di && ctx.classe !== 'paladino');
    const gia = new Map(), raggiunti = (ctx) => { const k = JSON.stringify(ctx); if (!gia.has(k)) gia.set(k, cammina(ctx, [S.inizio[ctx.p], ...(ctx.proprio && S.inizio.segreto ? [S.inizio.segreto] : [])])); return gia.get(k); };
    const cammina = (ctx, da) => { const L = noto(ctx), v = new Set(da), coda = [...v]; while (coda.length) for (const g of archi[coda.pop()]) if (!v.has(g.a) && aperto(g, ctx, L)) { v.add(g.a); coda.push(g.a); } return v; };
    const bene = new Set(nomi.filter((k) => N[k].fine)); if (!bene.size) E('storia', 'nessun nodo «fine»');
    for (let cambia = true; cambia; ) { cambia = false; for (const k of nomi) if (!bene.has(k) && archi[k].some((g) => bene.has(g.a))) { bene.add(k); cambia = true; } }
    for (const k of nomi) {
      const n = N[k]; if (!OGNUNO.some((x) => raggiunti(x).has(k))) E(n.q, `nodo irraggiungibile: «${k}»`);
      if (!n.fine && !archi[k].length) E(n.q, `vicolo cieco: da «${k}» non si va da nessuna parte`); else if (bene.size && !bene.has(k)) E(n.q, `vicolo cieco: da «${k}» non si arriva mai alla fine`); else if (!n.fine) senzaUscita(k);
      if (n.perla) { const manca = OGNUNO.find((x) => !raggiunti(x).has(k)); if (manca) E(n.q, `perla «${k}» irraggiungibile per ${manca.chi}: uno snodo obbligato non può dipendere da chi si sceglie`); else for (const senza of ['successo', 'fallimento']) { const x = OGNUNO.find((y) => !raggiunti({ ...y, senza }).has(k)); if (x) E(n.q, `perla «${k}» raggiungibile per ${x.chi} solo con il ${senza} di una prova`); } }
      for (const [chi, classe] of [['hilde', 'chierico'], ['renzo', 'guerriero']]) { const x = PROPRI.find((y) => y.classe === classe), L = noto(x), c = n.effetti.find((e) => e.t === 'entra' && e.id === chi && valuta(e.se, L) !== false); if (c && raggiunti(x).has(k)) A(n.q, `«entra ${chi}» in «${k}»: per un personaggio proprio ${classe} entrerà ${chi === 'hilde' ? 'renzo' : 'hilde'}`); }
      if (n.opzioni.length === 1 && !n.passaggi.length) A(n.q, `«${k}» ha una sola opzione`);
      for (const b of [...n.blocchi, ...n.opzioni.flatMap((o) => o.risposta.map((r) => Object.defineProperty({ ...r, se: unisci(o.se, r.se), di: o.prova?.di || o.costo?.di }, 'q', { value: r.q })))]) if (k !== 'incontro_' + piano(b.chi || '') && ![...n.effetti.filter((e) => !e.se), ...n.opzioni.flatMap((o) => o.effetti || [])].some((e) => e.t === 'entra' && piano(b.chi || '') === e.id)) presenza(b, (ctx) => raggiunti(ctx).has(k));
    }
    /** {dio} e {simbolo} non devono arrivare a chi non ha un dio. */
    const SENZA_DIO = { credente: 0, culto: 'nessuno', divinita: 'nessuna', indole: 'neutra' }, infedeli = PERSONE.filter((x) => !DEVOTI.includes(x.classe) && !['fede_buona', 'fede_malvagia'].includes(x.p));
    for (const k of nomi) for (const [t, q, se] of [[N[k].titolo, N[k].q], ...N[k].blocchi.map((b) => [b.testo, b.q, b.se]), ...N[k].opzioni.flatMap((o) => [[o.testo, o.q, o.se], ...o.risposta.map((r) => [r.testo, r.q, unisci(o.se, r.se)])])]) {
      const chi = NOMINA_DIO.test(t || '') && infedeli.find((x) => { const c = { ...x, ...SENZA_DIO }; return raggiunti(x).has(k) && valuta(se, noto(c)) !== false; }); if (chi) E(q, `il dio può mancare: ${chi.chi} leggerebbe questa riga senza averne uno. Serve [se credente], [se devoto] o una condizione sul culto`);
    }
    for (const [id, c] of Object.entries(S.confronti)) if (!nomi.some((k) => N[k].speciale?.id === id && N[k].speciale.t === 'confronto')) A(c.q, `confronto mai usato: «${id}»`);
    /** Le battute di un compagno vanno protette: potrebbe mancare, o essere il protagonista. */
    function presenza(b, passa) {
      const id = b.chi && b.chi !== 'Io' && Object.keys(PERSONAGGI).find((x) => x === piano(b.chi)); if (!id) return; const vista = (ctx) => { const L = noto(ctx); return valuta(b.se, L) !== false && !(b.di && (b.di === ctx.p || L('presente.' + b.di) === 0)) && passa(ctx); };
      if (PERSONE.some((x) => x.p !== id && vista({ ...x, ['presente.' + id]: 0 }))) A(b.q, `${b.chi} potrebbe mancare o essere a terra: manca [se presente.${id}]`);
      if (PERSONE.some((x) => x.p === id && vista(x))) A(b.q, `${b.chi} parlerebbe anche quando è il protagonista: usa «Io» o aggiungi protagonista!=${id}`);
    }
    function atomi(x, l = []) { if (Array.isArray(x)) for (const y of x) atomi(y, l); else if (x?.di) atomi(x.di, l); else if (x) l.push(x); return l; }
    /** Chi può essere il protagonista, distinto anche per razza, modo e genere quando le condizioni li nominano. */
    function fissi(cond) { const nomi = new Set(atomi(cond).map((a) => a.n)); let l = nomi.has('razza') ? OGNUNO : PERSONE; for (const [n, v] of [['modo', MODI], ['genere', GENERI]]) if (nomi.has(n)) l = l.flatMap((x) => (n in x ? [x] : v.map((y) => ({ ...x, [n]: y, chi: `${x.chi}, ${n}=${y}` })))); return l; }
    /** Prova f(leggi, valori) su tutte le combinazioni dei nomi ancora ignoti; si ferma se f è vera. Restituisce true, false, oppure null se sono troppe. */
    function esiste(cond, ctx, f) {
      const a = atomi(cond), L = noto(ctx), liberi = [...new Set(a.map((x) => x.n))].filter((x) => L(x) === undefined), valori = liberi.map((x) => { const d = dominio(x); if (['culto', 'divinita'].includes(x)) { const detti = new Set(a.filter((y) => y.n === x).map((y) => y.v)), altro = d.valori.find((v) => !detti.has(v)); return [...detti, ...(altro ? [altro] : [])]; } if (d.valori) return d.valori; if (d.max - d.min < 12) return Array.from({ length: d.max - d.min + 1 }, (_, i) => d.min + i); return [...new Set(a.filter((y) => y.n === x).flatMap((y) => (y.op === '?' ? [0, 1] : [y.v - 1, y.v, y.v + 1])))].filter((v) => v >= d.min && v <= d.max); });
      const tot = valori.reduce((n, v) => n * v.length, 1); if (tot > 20000) return null;
      for (let i = 0; i < tot; i++) { let r = i; const c = {}; liberi.forEach((x, j) => { c[x] = valori[j][r % valori[j].length]; r = Math.floor(r / valori[j].length); }); if (f((x) => L(x) ?? c[x], c)) return true; } return false;
    }
    /** Nessuna uscita aperta: errore se è certo o dipende da ciò che è fisso dall'inizio, avviso se dipende da come si gioca. */
    function senzaUscita(k) {
      const n = N[k], s = n.speciale; if (s && !s.se && s.t !== 'viaggio') return;
      const usc = [...archi[k].filter((g) => !g.strada).filter((g) => !g.o || (g.o.a !== 'resta' && g.o.no !== 'resta')), ...(s && !archi[k].some((g) => !g.o && !g.passaggio) ? [{ se: s.se }] : [])]; // un'opzione che può restare si consuma: non è un'uscita sicura
      if (!usc.length) return E(n.q, `vicolo cieco: consumate le opzioni che restano in «${k}», non rimane nessuna mossa`);
      const di = (g) => unisci(g.se, g.di && { op: '?', n: 'presente.' + g.di }, g.di && { op: '!=', n: 'protagonista', v: g.di }, g.o?.costo?.cosa === 'mani' && !g.o.costo.di && { op: '=', n: 'classe', v: 'paladino' });
      const tutte = usc.map(di), sicure = usc.filter((g) => !g.o || (!g.o.costo && !(n.una && torna(g.a, k)))).map(di); if (sicure.some((u) => !u)) return; let forse = '';
      for (const p of fissi(tutte)) {
        if (!raggiunti(p).has(k)) continue; const L = noto(p); let apre = tutte.some((u) => !u) ? true : esiste(tutte, p, (l) => tutte.some((u) => valuta(u, l)));
        if (apre === null) apre = tutte.some((u) => valuta(u, L) !== false); if (!apre) return E(n.q, `vicolo cieco: in «${k}» nessuna uscita può aprirsi con protagonista: ${p.chi}`);
        if (!forse) esiste(sicure, p, (l, c) => { if (sicure.some((u) => valuta(u, l))) return false; forse = [`protagonista: ${p.chi}`, ...Object.entries(c).map(([x, v]) => `${x}=${v}`)].join(', '); return true; });
      }
      if (forse) A(n.q, `possibile vicolo cieco in «${k}» con ${forse}${n.una ? ' (le opzioni si consumano: serve un passaggio)' : ''}`);
    }
    function torna(da, a) { return PERSONE.some((x) => cammina(x, [da]).has(a)); }
    /** Giri di nodi con soli passaggi: se si possono percorrere e niente cambia lungo la strada, non si esce più. */
    function giri() {
      const solo = (k) => !N[k].fine && !N[k].speciale && !N[k].opzioni.length, detti = new Set();
      const segui = (k, via, cond, mosso) => {
        for (let i = 0; i < N[k].passaggi.length; i++) {
          const p = N[k].passaggi[i], c = [...cond, p.se, ...N[k].passaggi.slice(0, i).map((x) => ({ op: 'non', di: x.se }))].filter(Boolean), m = mosso || N[k].effetti.length > 0 || p.effetti.length > 0;
          if (p.a === via[0]) { const nomi = atomi(c).map((a) => a.n); if (c.length && (m || nomi.some((x) => x.startsWith('visto.')))) continue; if (detti.has(via[0])) continue; const e = !c.length || fissi(c).some((x) => raggiunti(x).has(via[0]) && esiste(c, x, (l) => c.every((y) => valuta(y, l))) !== false); if (e) { via.forEach((x) => detti.add(x)); E(N[via[0]].q, `giro senza fine di soli passaggi: ${[...via, via[0]].join(' -> ')}`); } }
          else if (solo(p.a) && !via.includes(p.a)) segui(p.a, [...via, p.a], c, m);
          if (!p.se) break;
        }
      };
      for (const k of nomi) if (solo(k) && !detti.has(k)) segui(k, [k], [], false);
    }
    giri(); V.controlla(archi);
    for (const n in S.variabili) { const d = S.variabili[n], q = dove.get('riga ' + n), l = letti.has(n), s = scritti.has(n); if (d.automatica) { if (!l) A(q, `variabile automatica mai letta: «${n}»`); } else if (!l && !s) A(q, `variabile mai usata: «${n}»`); else if (!l) A(q, `variabile scritta e mai letta: «${n}»`); else if (!s) A(q, `variabile letta e mai scritta: «${n}»`); }
    for (const o in S.oggetti) { if (!scritti.get('ha.' + o)?.some((x) => x.d > 0)) A(dove.get('oggetto ' + o), `oggetto mai consegnato: «${o}»`); else if (!letti.has('ha.' + o)) A(dove.get('oggetto ' + o), `oggetto che non serve mai: «${o}»`); }
    // Un'eco va ripresa: ciò che scrive, o il nodo a cui porta, deve essere letto da un nodo che viene dopo.
    for (const k of nomi) for (const o of N[k].opzioni) if (o.peso === 'eco') {
      const mete = [o.a, o.no].filter(Boolean).map((a) => (a === 'resta' ? k : a)), dopo = new Set(PERSONE.flatMap((x) => [...cammina(x, mete)])), nomiEco = [...o.effetti.map((e) => (e.t === 'oggetto' ? 'ha.' + e.id : e.n || e.t)), ...mete.filter((a) => a !== k).map((a) => 'visto.' + a)];
      const ripresa = (x) => x.contesto === 'tessera' || x.contesto === 'frase' || dopo.has(x.contesto) || (x.contesto.startsWith('confronto ') && nomi.some((y) => dopo.has(y) && N[y].speciale?.t === 'confronto' && 'confronto ' + N[y].speciale.id === x.contesto));
      if (!nomiEco.some((x) => letti.get(x)?.some(ripresa))) A(o.q, 'eco mai citata più avanti');
    }
  }
  function conta() {
    const pesi = Object.fromEntries(PESI.map((p) => [p, 0])); let parole = 0; const somma = (t) => { parole += (t || '').split(/\s+/).filter((x) => /[\p{L}\d]/u.test(x)).length; }, blk = (l) => l.forEach((b) => somma(b?.testo));
    for (const n of Object.values(S.nodi)) { blk(n.blocchi); for (const o of n.opzioni) { if (o.peso) pesi[o.peso]++; somma(o.testo); blk(o.risposta); } }
    for (const c of Object.values(S.confronti)) { blk(c.sbaglio); for (const d of c.dichiarazioni) blk([d.battuta, ...(d.incalza?.blocchi || []), ...(d.oppone?.blocchi || [])]); }
    for (const t of S.tessere) blk(t.varianti); Object.values(S.diario).forEach(somma); return { nodi: Object.keys(S.nodi).length, confronti: Object.keys(S.confronti).length, parole, opzioni: pesi };
  }
}
const testiDi = (cartella) => readdirSync(cartella).filter((f) => f.endsWith('.txt') || f === VIAGGI || f === CASUALI || f in DATI).map((nome) => ({ nome, testo: readFileSync(join(cartella, nome), 'utf8') }));
/** I testi della cartella e dei capitoli dopo il primo, in capitolo2, capitolo3…: la loro 00-bibbia.txt si aggiunge a quella comune. */
export function leggiCartella(cartella) {
  const l = testiDi(cartella), b = l.find((f) => f.nome === 'bibbia.txt');
  for (let i = 2; existsSync(join(cartella, 'capitolo' + i)); i++) for (const f of testiDi(join(cartella, 'capitolo' + i))) { if (f.nome === '00-bibbia.txt' && b) b.testo += '\n' + f.testo; else l.push({ ...f, nome: `c${i}-${f.nome}` }); }
  return l;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const qui = dirname(fileURLToPath(import.meta.url)), cartella = resolve(process.argv[2] || join(qui, 'storia')), uscita = resolve(process.argv[3] || join(qui, 'capitolo1.json')); let testi = [];
  try { testi = leggiCartella(cartella); } catch { console.error('Non trovo la cartella ' + cartella); process.exit(1); }
  const { storia, errori, avvisi, conti } = compila(testi);
  for (const { q, t } of avvisi) console.log(`${q}: avviso: ${t}`); for (const { q, t } of errori) console.error(`${q}: ERRORE: ${t}`);
  const tot = Object.values(conti.opzioni).reduce((a, b) => a + b, 0); console.log(`Nodi ${conti.nodi}, confronti ${conti.confronti}, parole ${conti.parole}, opzioni ${tot}: ${Object.entries(conti.opzioni).map(([k, n]) => `${k} ${n} (${tot ? Math.round((100 * n) / tot) : 0}%)`).join(', ')}.`);
  if (storia) { writeFileSync(uscita, JSON.stringify(storia)); console.log(`Scritto ${uscita}, versione ${storia.versione}. Avvisi: ${avvisi.length}.`); } else { console.error(`Errori: ${errori.length}. JSON non scritto.`); process.exit(1); }
}
