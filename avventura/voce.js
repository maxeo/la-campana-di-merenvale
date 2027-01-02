// L’audio del gioco: le voci di chi racconta e di chi parla, l’interruttore generale e il pannello «Audio». Un solo osservatore segue ciò che cambia, un solo ascoltatore ciò che si attiva.
// Suonano sempre gli audio registrati (voci/indice.json, fatto da progetto/attrezzi/voci.mjs, e voci-partita/indice.json, che cresce mentre si gioca); se di una battuta il file non c’è ancora, quella sola la dice la voce del sistema.
// Il gioco chiama avvia() e apre pannello(). suoni.js si aggancia con aggiungiAudio({sezione, cambia, parla, azzera}): stesso pannello, stesso interruttore.
// Attributi facoltativi: data-voce="testo" (da leggere al posto del contenuto; "no" = non leggere), data-voce-chi="Renzo" (chi dice i testi qui dentro), data-voce-scheda (riquadro che spiega il comando col fuoco).

export const TASTI = { accendi: 'a', rileggi: 'r', pausa: 'p', ferma: 'x' };
const CHIAVE = 'merenvale:audio', PEZZO = 180, DOPO_FERMA = 60, SILENZIO = 5000;
const stringe = (n, min, max, d) => (typeof n === 'number' && n >= min && n <= max ? n : d), limita = (n, min, max) => Math.min(max, Math.max(min, n));

/* ---------- preferenze ---------- */
const COSE = { narrazione: 'La narrazione', dialoghi: 'I dialoghi', scelte: 'Le scelte', battaglia: 'La battaglia', interfaccia: 'Pulsanti, finestre e avvisi' }, DI_BASE = ['narrazione', 'dialoghi', 'scelte'];
const VISTA = { contrasto: 'Contrasto alto', spazio: 'Righe e lettere più larghe', calmo: 'Meno movimento' };
/** Rimette in regola ciò che arriva da localStorage: un valore rovinato torna a quello di partenza. Senza «conScelte» è una scelta di quando le risposte tacevano: si accendono una volta sola. */
export function regola(p) {
  const o = p && typeof p === 'object' && !Array.isArray(p) ? p : {}, dentro = (x) => (x && typeof x === 'object' ? x : {}), si = (v, d) => (typeof v === 'boolean' ? v : d);
  return {
    attiva: si(o.attiva, true), quando: o.quando === 'comando' ? 'comando' : 'automatica', voce: typeof o.voce === 'string' ? o.voce : '', rete: si(o.rete, false), evidenzia: si(o.evidenzia, true), avanti: si(o.avanti, true),
    velocita: stringe(o.velocita, 0.5, 2.5, 1), tono: stringe(o.tono, 0.5, 1.5, 1), volume: stringe(o.volume, 0, 1, 1),
    leggi: Object.fromEntries(Object.keys(COSE).map((k) => [k, k === 'scelte' && !o.conScelte ? true : si(dentro(o.leggi)[k], DI_BASE.includes(k))])), conScelte: true, vista: Object.fromEntries(Object.keys(VISTA).map((k) => [k, si(dentro(o.vista)[k], false)])),
    personaggi: Object.fromEntries(Object.entries(dentro(o.personaggi)).filter(([, v]) => v && typeof v === 'object').map(([k, v]) => [k, { voce: typeof v.voce === 'string' ? v.voce : '', tono: stringe(v.tono, 0.7, 1.3, 1), velocita: stringe(v.velocita, 0.7, 1.4, 1) }])),
  };
}
const leggiPreferenze = () => { try { return regola(JSON.parse(localStorage.getItem(CHIAVE))); } catch { return regola(null); } };
let pref = leggiPreferenze();
const ricorda = () => { try { localStorage.setItem(CHIAVE, JSON.stringify(pref)); } catch { /* memoria negata: valgono fino alla chiusura */ } };

/* ---------- il testo da pronunciare ---------- */
// Come si scrivono i nomi perché una voce italiana li dica bene.
const PRONUNCIA = { Fenwald: 'Fènvald', Quillbrand: 'Quìlbrand', Pizzik: 'Pìzzik', Kaelos: 'Kàelos', Ardhane: 'Àrdane', Morrowsell: 'Mòrrosel', Hilde: 'Ilde', Brel: 'Brèl', Merenvale: 'Merenvàle', Halfling: 'Àlfling', Tiefling: 'Tìfling', Oreva: 'Orèva', Aldera: 'Aldèra' };
const NOMI = new RegExp(`\\b(${Object.keys(PRONUNCIA).join('|')})\\b`, 'gi'), ORDINALI = ['', 'primo', 'secondo', 'terzo', 'quarto', 'quinto', 'sesto', 'settimo', 'ottavo', 'nono'];
/** Toglie i segni che le voci leggono male e scioglie le abbreviazioni del gioco; una citazione “…” dentro la battuta si stacca con una virgola; con `nomi` scrive i nomi come si dicono. */
export function pulisci(t, nomi = true) {
  return String(t).replace(/([\p{L}\p{N}])\s+“/gu, '$1, “').replace(/([\p{L}\p{N}])”(?=\s+\p{L})/gu, '$1”,').replace(/[«»“”„"●○◎⚠⚔★]/g, (c) => (c === '★' ? ' con la stella' : '')).replace(/\p{Extended_Pictographic}|\uFE0F/gu, '').replace(/[’‘]/g, "'").replace(/…/g, '...').replace(/\s[–—]\s?|—/g, ', ').replace(/\s*·\s*/g, ', ')
    .replace(/(\d*)d(\d+)\b/g, (_, n, f) => (n > 1 ? `${n} dadi da ${f}` : `1 dado da ${f}`)).replace(/\s*×\s*(\d+)/g, ' in $1,').replace(/(\d)×/g, '$1').replace(/(\d+)\s*\/\s*(\d+)/g, '$1 su $2')
    .replace(/(^|[^\p{L}])[−-]\s?(?=\d)/gu, (m, p) => (/\d/.test(p) ? m : p + ' meno ')).replace(/\s*\+\s*(?=\d)/g, ' più ').replace(/\s=\s/g, ' uguale ').replace(/(\d)\s?%/g, '$1 per cento').replace(/\b([1-9])°/g, (_, n) => ORDINALI[n])
    .replace(/\bpf\b/g, 'punti ferita').replace(/\bCA\b/g, 'Classe Armatura').replace(/\bCD\b/g, 'difficoltà').replace(/\bTS\b/g, 'tiro salvezza').replace(/(\d)\s?m\b/g, '$1 metri').replace(/\s*\(([^)]*)\)/g, ', $1,')
    .replace(NOMI, (n) => (nomi ? PRONUNCIA[n[0].toUpperCase() + n.slice(1).toLowerCase()] : n)).replace(/,\s*(?=[,.;:!?])/g, '').replace(/\s+/g, ' ').replace(/^[\s,]+|\s+$/g, '');
}
/** Divide in frasi, e le frasi lunghe alle pause: Chrome si ferma a metà dei testi lunghi. Restituisce [{da, a}] sul testo originale. */
export function frasi(testo, massimo = PEZZO) {
  const l = [], metti = (da, a) => { while (da < a && /\s/.test(testo[da])) da++; while (a > da && /\s/.test(testo[a - 1])) a--; if (a > da && /[\p{L}\p{N}]/u.test(testo.slice(da, a))) l.push({ da, a }); };
  const spezza = (da, a) => {
    while (a - da > massimo) {
      const p = testo.slice(da, da + massimo); let t = Math.max(...[...p.matchAll(/[;:,–—]["»”]?\s/g)].map((m) => m.index + m[0].length), 0);
      if (t < massimo * 0.3) t = p.lastIndexOf(' ') + 1 || massimo; metti(da, da + t); da += t;
    }
    metti(da, a);
  };
  let da = 0; for (const m of testo.matchAll(/[.!?…]+["»”)]*(?=\s|$)|\n+/g)) { if (m[0] === '.' && /(^|[\s«“])\p{Lu}$/u.test(testo.slice(Math.max(0, m.index - 2), m.index))) continue; /* «R. Calvani» */ const a = m.index + m[0].length; spezza(da, a); da = a; } spezza(da, testo.length); return l;
}
const UNITA = ['zero', 'uno', 'due', 'tre', 'quattro', 'cinque', 'sei', 'sette', 'otto', 'nove', 'dieci', 'undici', 'dodici', 'tredici', 'quattordici', 'quindici', 'sedici', 'diciassette', 'diciotto', 'diciannove'], DECINE = ['', '', 'venti', 'trenta', 'quaranta', 'cinquanta', 'sessanta', 'settanta', 'ottanta', 'novanta'];
/** Un numero da 0 a 100 in lettere. */
export const inLettere = (n) => { if (n === 100) return 'cento'; if (n < 20) return UNITA[n]; const u = n % 10, d = DECINE[(n - u) / 10]; return !u ? d : (u === 1 || u === 8 ? d.slice(0, -1) : d) + (u === 3 ? 'tré' : UNITA[u]); };
const grande = (t) => t[0].toUpperCase() + t.slice(1);
/** Come si dice a voce ciò che sta a destra di una scelta: frasi corte, uguali a quelle registrate da voci.mjs. `tira`: chi fa la prova, se non è chi si gioca. */
export const dettaProva = (p, tira) => [`${p.salvezza ? p.nome : `Prova di ${p.nome}`}, difficoltà ${inLettere(p.cd)}.`, `${p.bonus < 0 ? 'Meno' : 'Più'} ${inLettere(Math.abs(p.bonus))}.`, p.vantaggio > 0 && 'Con vantaggio.', p.vantaggio < 0 && 'Con svantaggio.', `${grande(inLettere(p.probabilita))} per cento.`, tira && `Tira ${tira}.`].filter(Boolean);
export const dettoCosto = (c) => `Costa ${c.replace(/^\d+(?= (\S+))/, (n) => (n === '1' ? 'una' : inLettere(+n)))}.`;
const chiusa = (t) => (/[.!?…:;,]["»”)]*$/.test(t) ? t : t + '.');
/** Il testo che distingue un audio preparato: pulito, coi nomi come sono scritti e il punto in fondo. */
export const chiave = (t) => chiusa(pulisci(t, false));
/** Il nome del file: 53 bit ricavati da voce e testo. */
export function impronta(voce, testo) {
  let a = 0xdeadbeef, b = 0x41c6ce57; for (const x of `${voce}|${chiave(testo)}`) { const n = x.codePointAt(0); a = Math.imul(a ^ n, 2654435761); b = Math.imul(b ^ n, 1597334677); }
  a = Math.imul(a ^ (a >>> 16), 2246822507) ^ Math.imul(b ^ (b >>> 13), 3266489909); b = Math.imul(b ^ (b >>> 16), 2246822507) ^ Math.imul(a ^ (a >>> 13), 3266489909); return (4294967296 * (2097151 & b) + (a >>> 0)).toString(36).padStart(11, '0');
}
/** Una riga del registro in breve: chi, che cosa, com’è andata; i conti restano scritti. */
export const breve = (t) => t.replace(/\s*\([^)]*\)/g, '').replace(/: \d+ contro \d+\. (?=\S)/, ': ');

/** Le parole di un testo, [{da, a}]: le stesse per il generatore, che ne misura i tempi, e per il gioco. */
export const parole = (t) => [...t.matchAll(/[\p{L}\p{N}’']+/gu)].filter((m) => /[\p{L}\p{N}]/u.test(m[0])).map((m) => ({ da: m.index, a: m.index + m[0].length }));

/* ---------- le voci ---------- */
// Dalla bibbia della storia. Differenze piccole: due voci devono bastare a distinguere chi parla, non a fare le vocine.
export const PERSONAGGI = {
  Narratore: ['f', 1, 1], io: ['n', 1.04, 1.02], Sera: ['f', 1.06, 0.96], Fenwald: ['m', 1.12, 0.93], Pizzik: ['m', 1.2, 1.12], Hilde: ['f', 0.86, 1.05], Renzo: ['m', 0.88, 0.96], Kaelos: ['m', 0.86, 0.94], Tessa: ['f', 0.96, 1.08], Tea: ['f', 0.92, 0.9], Bastiano: ['m', 1, 1.03],
  Mina: ['f', 1.18, 0.95], Bambina: ['f', 1.2, 1.06], Bottonaia: ['f', 1.02, 1.04], Pellegrino: ['m', 0.96, 0.9], Buttafuori: ['m', 0.84, 0.98], Pescatore: ['m', 0.92, 0.88], Ricettatore: ['m', 1.06, 1.08], Giusto: ['m', 0.98, 0.92], Mercante: ['m', 0.96, 1.04], Garzone: ['m', 1.14, 1.04],
  Dino: ['m', 1.1, 1.04], Murena: ['f', 0.86, 0.97], Bice: ['f', 1, 1.05], Alba: ['f', 0.9, 0.92], Berto: ['m', 0.86, 0.92], Ghigo: ['m', 1.18, 1.04], Livia: ['f', 1.04, 1], Ada: ['f', 0.94, 0.98], Ugo: ['m', 0.9, 0.88], Nella: ['f', 1.22, 1.06], Ivo: ['m', 1.08, 1.02], Remo: ['m', 0.94, 0.97], Leda: ['f', 1.1, 1.02], Voce: ['n', 0.8, 0.86], Baffo: ['m', 0.82, 0.96],
  Rina: ['f', 0.98, 1.04], Elio: ['m', 0.88, 0.9], Nuto: ['m', 1.04, 1.03], Viandante: ['m', 0.95, 1.02], Contadina: ['f', 0.95, 1.03], Pescivendola: ['f', 1.02, 1.05], Figlia: ['f', 0.9, 1.02], Esattore: ['m', 1.04, 0.92], Vecchio: ['m', 0.9, 0.9], Ragazzo: ['m', 1.2, 1.06],
};
const PRINCIPALI = ['Narratore', 'io', 'Sera', 'Fenwald', 'Pizzik', 'Hilde', 'Renzo', 'Kaelos', 'Tessa', 'Tea', 'Bastiano'];
const FEMMINE = /elsa|isabella|fabiola|fiamma|imelda|irma|palmira|pierina|alice|federica|paola|lucia|carla|bianca|google italiano/i, MASCHI = /cosimo|diego|giuseppe|benigno|calimero|cataldo|gianni|lisandro|rinaldo|luca|giorgio|riccardo|adriano/i;
export const genereVoce = (v) => (MASCHI.test(v.name) ? 'm' : FEMMINE.test(v.name) ? 'f' : null);
export const italiane = (voci) => voci.filter((v) => /^it([-_]|$)/i.test(v.lang)).sort((a, b) => !!b.localService - !!a.localService);
/** Il nome da mostrare: dice se la voce manda il testo in rete. */
export const nomeVoce = (v) => v.name.replace(/^Microsoft\s+/, '').replace(/\s+-\s+Italian.*$/i, '').replace(/\s*Multilingual/i, '').replace(/\s*Online \(Natural\)/i, ' naturale') + (v.localService ? '' : ' (in rete)');
/** A ciascuno la sua voce: quella scelta dal giocatore o, a turno, una del suo genere; quelle in rete solo se permesse, o se non c’è altro. Restituisce {nome: {voce, tono, velocita}}. */
export function assegna(voci, p = regola(null), genereIo = 'n') {
  const tutte = italiane(voci), qui = tutte.filter((v) => v.localService), usabili = p.rete || !qui.length ? tutte : qui, trova = (uri) => (uri && tutte.find((v) => v.voiceURI === uri)) || null, giri = { m: 0, f: 0 }, o = {};
  const narratore = trova(p.personaggi.Narratore?.voce) || trova(p.voce) || usabili.find((v) => genereVoce(v) === 'f') || usabili[0] || null;
  for (const [nome, [g0, tono, ritmo]] of Object.entries(PERSONAGGI)) {
    const g = nome === 'io' ? genereIo : g0, mio = p.personaggi[nome] || { voce: '', tono: 1, velocita: 1 }; let voce = narratore, t = nome === 'io' ? { f: 1.1, m: 0.95 }[g] ?? tono : tono;
    if (nome !== 'Narratore' && narratore) {
      const pari = usabili.filter((v) => genereVoce(v) === g), altre = pari.filter((v) => v !== narratore), l = altre.length ? altre : pari;
      if (l.length) voce = l[giri[g]++ % l.length]; else if (g !== 'n' && genereVoce(narratore)) t *= g === 'm' ? 0.85 : 1.12; // nessuna voce di quel genere: basta un’ombra di differenza
    }
    o[nome] = { voce: trova(mio.voce) || voce, tono: limita(t, 0.8, 1.22) * mio.tono, velocita: ritmo * mio.velocita };
  }
  return o;
}

/* ---------- la coda ---------- */
/** Pronuncia una frase alla volta. Ogni voce della coda: {testo, chi, tipo, nodo, da, a}; con l’audio preparato anche {audio, tempi, riserva()}; `parole` [{da, a, t}] segue la voce parola per parola. La pausa ferma e riprende dalla stessa frase, perché quella del browser a volte non riparte. */
export class Lettore {
  constructor({ sintesi, Frase, voce, segno = () => {}, guasto = () => {}, cambia = () => {}, precarica = () => {}, letta = () => {} }) { Object.assign(this, { sintesi, Frase, voce, segno, guasto, cambia, precarica, letta }); this.coda = []; this.ora = null; this.inPausa = false; this.giro = 0; this.vuote = 0; this.fermata = 0; }
  get parla() { return !!this.ora || this.coda.length > 0; }
  aggiungi(voci) { this.coda.push(...voci); if (!this.ora && !this.inPausa) this.#prossima(); this.cambia(); }
  /** Toglie dalla coda ciò che non serve più; se riguarda la frase in corso, la interrompe. */
  togli(se) { this.coda = this.coda.filter((v) => !se(v)); if (this.ora && se(this.ora)) { this.#zitto(); if (!this.inPausa) this.#prossima(); } this.cambia(); }
  ferma() { this.coda = []; this.inPausa = false; this.#zitto(); this.cambia(); }
  pausa() { if (this.inPausa || !this.parla) return; this.inPausa = true; if (this.ora) { if (this.ora.audio) this.ora.punto = this.sintesi.punto; this.coda.unshift(this.ora); } this.#zitto(true); this.cambia(); }
  riprendi() { if (!this.inPausa) return; this.inPausa = false; this.#prossima(); this.cambia(); }
  #zitto(tieni) { clearInterval(this.passo); this.giro++; clearTimeout(this.guardia); clearTimeout(this.partenza); const era = this.ora; this.ora = this.frase = null; if (!tieni) this.segno(null); if (era || this.sintesi.speaking || this.sintesi.pending) { this.fermata = Date.now(); try { this.sintesi.cancel(); } catch { /* sintesi assente */ } } }
  #prossima() {
    clearInterval(this.passo); const v = (this.ora = this.coda.shift() || null); if (!v) { this.segno(null); return this.cambia(); } const giro = ++this.giro, come = this.voce(v.chi, !!v.audio), u = (this.frase = v.audio ? { audio: v.audio, punto: v.punto } : new this.Frase(v.testo)); // il riferimento serve: Chrome perde gli eventi delle frasi buttate via
    if (come.voce) u.voice = come.voce; u.lang = come.voce?.lang || 'it-IT'; u.pitch = come.tono; u.rate = come.velocita; u.volume = come.volume;
    const avanti = () => { if (giro !== this.giro) return; clearTimeout(this.guardia); this.#prossima(); this.letta(v); }, ripiega = () => { if (giro !== this.giro) return; this.#zitto(); this.coda.unshift(...v.riserva().map((x) => ({ ...x, riga: v.riga, primo: v.primo }))); this.#prossima(); }, muta = () => { if (giro !== this.giro) return; if (v.audio) return ripiega(); if (++this.vuote >= 2) { this.ferma(); this.vuote = 0; return this.guasto('muta'); } const q = this.ora; this.#zitto(); if (q) this.coda.unshift(q); this.#prossima(); };
    u.onstart = () => { if (giro !== this.giro) return; this.vuote = 0; if (!v.audio) stima(); else if (!v.parole) this.segno(v); this.precarica(this.coda[0]); clearTimeout(this.guardia); this.guardia = setTimeout(() => { if (giro !== this.giro) return; this.#zitto(); this.#prossima(); }, SILENZIO + (v.testo.length * 180) / come.velocita); }; // la fine non è mai arrivata: si passa oltre
    let qui = -1; const p = v.parole || [], accendi = (k) => { if (giro !== this.giro || k === qui || !p[k]) return; qui = k; this.segno({ ...v, ...(v.tempi?.findLast((x) => x.da <= p[k].da) || {}) }, p[k]); };
    u.ontempo = (s) => accendi(Math.max(0, p.findLastIndex((x) => x.t <= s * 1000 + 15)));
    // la voce del sistema dice a che parola è; finché non lo fa, si va a stima
    const quante = p.length ? parole(v.testo) : [], stima = () => { this.segno(v); if (!p.length) return; const t0 = Date.now(); accendi(0); this.passo = setInterval(() => { const n = ((Date.now() - t0) / 1000) * 14 * come.velocita; accendi(p.findLastIndex((x) => x.da - p[0].da <= n)); }, 60); };
    u.onboundary = (e) => { if (giro !== this.giro || (e.name && e.name !== 'word') || !quante.length) return; clearInterval(this.passo); const n = quante.findLastIndex((x) => x.da <= e.charIndex + 1); accendi(quante.length === p.length ? n : Math.round((Math.max(0, n) * (p.length - 1)) / Math.max(1, quante.length - 1))); };
    u.onend = avanti; u.onerror = (e) => { if (giro !== this.giro || e.error === 'interrupted' || e.error === 'canceled') return; if (e.error === 'not-allowed') { this.ferma(); return this.guasto('gesto'); } muta(); };
    this.guardia = setTimeout(muta, SILENZIO); const via = () => { if (giro !== this.giro) return; try { if (this.sintesi.paused) this.sintesi.resume(); this.sintesi.speak(u); } catch { muta(); } }, resta = DOPO_FERMA - (Date.now() - this.fermata); // subito dopo una fermata la frase può perdersi
    if (resta > 0) this.partenza = setTimeout(via, resta); else via();
  }
}

/** La sintesi del sistema e gli audio preparati dietro gli stessi comandi. I file si scaricano interi: così vanno bene con qualsiasi server e la ripresa parte dal punto giusto. */
export function mista(s, dove) {
  let ora = null; const pronti = new Map(), via = (p) => p.then((u) => URL.revokeObjectURL(u), () => {});
  const prendi = (f) => { let p = pronti.get(f); pronti.delete(f); if (!p) { p = fetch(dove(f)).then((r) => { if (!r.ok) throw new Error(f); return r.blob(); }).then((b) => URL.createObjectURL(new Blob([b], { type: 'audio/ogg' }))); p.catch(() => pronti.delete(f)); } pronti.set(f, p); if (pronti.size > 8) { const [k, v] = pronti.entries().next().value; pronti.delete(k); via(v); } return p; };
  return {
    prendi, get speaking() { return !!ora || !!s?.speaking; }, get pending() { return !!s?.pending; }, get paused() { return !!s?.paused; }, get punto() { return ora?.currentTime || 0; }, resume() { s?.resume(); },
    cancel() { if (ora) { ora.pause(); ora = null; } s?.cancel(); }, ritocca({ velocita, volume }) { if (ora) { ora.defaultPlaybackRate = ora.playbackRate = velocita; ora.volume = volume; } },
    speak(u) {
      if (!u.audio) return s.speak(u); const a = (ora = new Audio()), mio = (f) => (x) => { if (ora === a) f(x); }, rotto = mio((e) => { ora = null; u.onerror({ error: e?.name === 'NotAllowedError' ? 'not-allowed' : 'audio' }); });
      prendi(u.audio).then(mio((url) => { a.src = url; a.defaultPlaybackRate = a.playbackRate = u.rate; a.volume = u.volume; if (u.punto) a.currentTime = u.punto; a.addEventListener('playing', mio(() => u.onstart()), { once: true }); const batti = mio(() => { u.ontempo(a.currentTime); requestAnimationFrame(batti); }); a.addEventListener('playing', batti, { once: true }); a.onended = mio(() => { ora = null; u.onend(); }); a.onerror = rotto; a.play().catch(rotto); }), rotto);
    },
  };
}

/* ---------- dalla pagina al testo ---------- */
const ATTIVI = 'button,a[href],label,summary,select,input,textarea,[role=button],[role=tab],[role=switch],[role=application]', BLOCCHI = 'p,div,ul,ol,li,dl,dt,dd,h1,h2,h3,h4,h5,h6,section,article,aside,header,nav,main,form,fieldset,legend,figure,details,table,button,label,canvas,select,input,textarea', VIVE = '[aria-live]:not([aria-live=off]),[role=status],[role=alert],[role=log]';
const STORIA = ['scena', 'confronto', 'visione', 'livello', 'fine'], minuscola = (t) => t.replace(/\s+/g, ' ').trim();
const muto = (e) => e.closest('[data-voce="no"],[aria-hidden="true"],[hidden]') !== null, propria = (e) => { const t = e.dataset?.voce; return t && t !== 'no' ? t : null; };
/** Il testo visibile a pezzi: ogni elemento che spicca (titolo, spiegazione, prezzo) fa un pezzo a sé. I tasti <kbd> non si leggono. */
export function pezzi(e) {
  const l = []; let t = ''; const chiudi = () => { t = minuscola(t); if (/[\p{L}\p{N}]/u.test(t)) l.push(t); t = ''; };
  const visita = (n) => { for (const f of n.childNodes) { if (f.nodeType === 3) t += f.data; else if (f.nodeType === 1 && !f.hidden && f.getAttribute('aria-hidden') !== 'true' && !/^(KBD|SVG|INPUT|OUTPUT|SELECT|TEXTAREA|SCRIPT)$/i.test(f.tagName)) { if (propria(f)) { chiudi(); t = propria(f); chiudi(); } else if (f.dataset?.voce !== 'no') { const unito = /^(U|A|SUP|SUB|MARK)$/.test(f.tagName); if (!unito) chiudi(); visita(f); if (!unito) chiudi(); } } } };
  visita(e); chiudi(); return l;
}
/** Mette in fila i pezzi: punto dopo una frase, virgola fra le cose brevi («Arcano, difficoltà 12, più 5»). */
const unisci = (l) => l.reduce((o, t) => { const u = o.at(-1); if (o.length && t.length <= 18 && u.length <= 60 && !/[.!?…:;][»”]?$/.test(u)) o[o.length - 1] = `${u}, ${t}`; else o.push(t); return o; }, []).map(chiusa);
const etichetta = (e) => { const da = e.getAttribute('aria-labelledby'); return e.getAttribute('aria-label') || (da && da.split(/\s+/).map((i) => document.getElementById(i)?.textContent || '').join(' ').trim()) || ''; };
/** I pezzi di un comando col titolo davanti: un’etichetta che gli sta sopra («Consigliato») va in fondo. */
const daTitolo = (e) => { const l = pezzi(e), t = minuscola(e.querySelector('strong')?.textContent || ''), i = l.indexOf(t); return i > 0 ? [...l.slice(i), ...l.slice(0, i)] : l; };
const gruppo = (e) => minuscola(e.closest('fieldset')?.querySelector('legend')?.textContent || '');
/** Che cosa dire di un comando: [titolo, spiegazione…, stato]. */
export function descrivi(e) {
  const q = (a) => e.getAttribute(a), campo = /^(INPUT|SELECT|TEXTAREA)$/.test(e.tagName), cornice = campo ? e.closest('label') || e.labels?.[0] : null; let l = propria(e) || (cornice && propria(cornice)); l = l ? [l] : etichetta(e) ? [etichetta(e)] : daTitolo(cornice || e); const nudo = !l.length;
  if (e.tagName === 'SELECT') l.push(e.selectedOptions[0]?.textContent || ''); else if (campo && /^(radio|checkbox)$/.test(e.type)) l.push(e.type === 'radio' ? (e.checked ? 'scelto' : 'non scelto') : e.checked ? 'segnato' : 'non segnato'); else if (e.type === 'range') l.push(cornice?.querySelector('output')?.textContent || String(e.value).replace('.', ',')); else if (campo) l.push(e.value || e.placeholder || 'vuoto');
  const titolo = (e.title || e.dataset.titolo || cornice?.title || cornice?.dataset.titolo || '').trim(); if (titolo && (nudo || !etichetta(e)) && !l.some((t) => t.includes(titolo) || titolo.includes(t + '.'))) l.push(...titolo.split('\n').filter((r) => !l.some((t) => r.startsWith(t))));
  if (q('role') === 'switch') l.push(q('aria-checked') === 'true' ? 'acceso' : 'spento'); else if (q('aria-pressed') === 'true' || q('aria-selected') === 'true') l.push('scelto'); if (q('aria-expanded')) l.push(q('aria-expanded') === 'true' ? 'aperto' : 'chiuso');
  if (e.disabled || q('aria-disabled') === 'true') l.push('non disponibile'); return l.map(minuscola).filter(Boolean);
}
const simbolico = (e) => e.tagName === 'BUTTON' && !!etichetta(e) && !/[\p{L}\p{N}]/u.test(e.textContent), conStato = (e) => ['role', 'aria-pressed', 'aria-selected', 'aria-expanded'].some((a) => (a === 'role' ? e.getAttribute(a) === 'switch' : e.hasAttribute(a)));
/** Un «+» o un «−» accanto a un valore: conta il valore nuovo, non il pulsante. */
const valore = (e) => { const p = e.parentElement; if (!p) return []; const c = p.cloneNode(true); c.querySelectorAll('button').forEach((b) => b.remove()); return pezzi(c); };

/** I testi di una zona, nell’ordine in cui si vedono: [{nodo, testo, chi, tipo}]. Le scelte escono numerate, con lo stesso numero del tasto. Nella piazza da esplorare no: lì sono pedine sulla mappa, non frasi. */
export function raccogli(radice, { storia = false, scelte = storia } = {}) {
  const l = [], opzioni = [], altri = []; let ultimo = null;
  const visita = (e, chi) => {
    if (e.dataset?.voce === 'no' || e.hidden || e.getAttribute('aria-hidden') === 'true') return chi; if (e.dataset?.voceChi !== undefined) chi = e.dataset.voceChi || null;
    if (e.matches(ATTIVI)) { if (e.tagName === 'BUTTON' && !e.disabled && !e.closest('.esplora')) (e.closest('ol') || e.querySelector('strong') ? opzioni : altri).push(e); return chi; }
    if (propria(e)) { l.push({ nodo: e, testo: propria(e), chi, tipo: chi ? 'dialoghi' : 'narrazione' }); return chi; }
    if (!e.querySelector(BLOCCHI)) {
      if (e.tagName === 'SPAN' && [...e.parentElement.children].some((f) => f.tagName === 'BUTTON')) return chi; const testo = e.textContent, primo = e.firstElementChild; if (!/[\p{L}\p{N}]/u.test(testo) || (e.tagName !== 'P' && /^[\s\d]+$/.test(testo))) return chi;
      if (storia && primo?.tagName === 'STRONG' && testo.startsWith(primo.textContent) && [...e.children].slice(1).every((f) => f.tagName === 'EM')) { const nome = primo.textContent.trim(); if (nome !== ultimo) l.push({ nodo: e, testo: pezzi(e).filter((t) => t !== 'tra sé').join(', '), tipo: 'dialoghi' }); return (ultimo = nome); } // chi parla sta sopra la sua battuta
      const intero = e.childElementCount === 0 ? testo : null; l.push({ nodo: e, testo: intero ?? unisci(pezzi(e)).join(' '), intero: intero !== null, chi: e.tagName === 'P' ? chi : null, tipo: chi && e.tagName === 'P' ? 'dialoghi' : 'narrazione', titolo: /^H\d$/.test(e.tagName) }); return chi;
    }
    let qui = chi; for (const f of e.children) qui = visita(f, qui); return chi;
  };
  visita(radice, null);
  if (scelte) { opzioni.forEach((e, i) => { const d = descrivi(e), detti = e.dataset.detti?.split('|'); l.push({ nodo: e, testo: `${i + 1}: ${detti ? [chiusa(d[0]), ...detti].join(' ') : unisci(d).join(' ')}`, parti: [String(i + 1), d[0], ...(detti || [unisci(d.slice(1)).join(' ')])], tipo: 'scelte' }); }); if (!opzioni.length && altri.length > 2) l.push({ nodo: altri[0].parentElement, testo: `Puoi scegliere: ${altri.map((e) => pezzi(e)[0]).join(', ')}.`, tipo: 'scelte' }); }
  return l;
}

/* ---------- il lavoro sulla pagina ---------- */
let ctx = null, indice = null, lettore = null, voci = [], assegnate = null, inAttesa = [], indiceDal = 0, parlava = false, osservatore = null, giroComando = 0, freccia = 0, mossa = 0, ultimo = ''; const detti = new Map(), pannelli = new Set(), interruttori = new Set(), altri = new Set();
const sintesi = () => (typeof window !== 'undefined' && window.SpeechSynthesisUtterance ? window.speechSynthesis : null) || null, vista = () => document.body.dataset.vista || '', finestraAperta = () => [...document.querySelectorAll('dialog[open]')].at(-1) || null;
const MANCA = 'Su questo computer non c’è una voce italiana: le battute senza registrazione restano mute. In Windows si aggiunge da Impostazioni, Data/ora e lingua, Voce.';
function caricaVoci() { try { voci = sintesi()?.getVoices() || []; } catch { voci = []; } assegnate = null; for (const f of pannelli) f(); }
const ci = () => italiane(voci).length > 0;
/** Gli audio pronti; se l’elenco manca o è rovinato restano le voci del sistema. */
export async function caricaIndice() { indiceDal = Date.now(); try { const r = await fetch(new URL('voci/indice.json', import.meta.url), { cache: 'no-cache' }), x = r.ok ? await r.json() : null; if (x) indice = x.voci && x.io && x.file ? x : null; } catch { /* nessun audio preparato */ } for (const f of pannelli) f(); }
/** Le battute col nome di chi gioca, e quelle adattate al suo passato, le registra il server mentre si gioca (voci-partita/, fatte da progetto/attrezzi/voci-partita.mjs): finché ci lavora si guarda ogni poco se ce ne sono altre. */
let nuove = null, attesaNuove = 0, daQuando = 0;
async function guardaNuove() {
  clearTimeout(attesaNuove); if (!STORIA.includes(vista())) { daQuando = 0; return; } if (!pref.attiva || !ctx.io?.().proprio) return; daQuando ||= Date.now(); let x = null;
  try { const r = await fetch(new URL('voci-partita/indice.json', import.meta.url), { cache: 'no-cache' }); x = r.ok ? await r.json() : null; } catch { /* il server non risponde: si riprova alla prossima scena */ }
  if (x?.file) { const altre = Object.keys(x.file).length !== Object.keys(nuove?.file || {}).length; nuove = x; if (altre) rimetti(); } clearTimeout(attesaNuove); if (x && (x.lavoro || Date.now() - daQuando < 20000)) attesaNuove = setTimeout(guardaNuove, 2000); // appena si comincia il lavoro può non essere ancora partito
}
/** Ciò che è in coda per la voce del sistema e adesso ha la sua registrazione: di un paragrafo già cominciato si cambia ciò che resta da leggere. */
function rimetti() {
  if (!lettore || lettore.inPausa) return; const cambia = (l) => { const quante = new Map(), fatte = new Set(); for (const v of l) if (v.fonte) quante.set(v.fonte, (quante.get(v.fonte) || 0) + 1); return l.flatMap((v) => { const x = v.fonte; if (!x) return [v]; if (fatte.has(x)) return []; let n = inFrasi(x, v.tipo); if (quante.get(x) !== v.quante || lettore.ora?.fonte === x) { const i = v.da === undefined ? -1 : n.findIndex((q) => q.da === v.da); if (i < 0) return [v]; n = n.slice(i); } fatte.add(x); return n.map((n) => ({ ...n, riga: v.riga, primo: v.primo })); }); };
  lettore.coda = cambia(lettore.coda); inAttesa = cambia(inAttesa);
}
function ruoloDi(chi) { const io = ctx?.io?.() || {}; return { genere: io.genere || 'n', nome: !chi ? 'Narratore' : chi === 'Io' || chi === 'io' || (io.proprio && chi === io.nome) ? 'io' : Object.hasOwn(PERSONAGGI, chi) ? chi : 'Narratore' }; }
/** L’audio preparato di un testo: {audio, inizi}, o null. */
function audioDi(chi, testo) { const { nome, genere } = ruoloDi(chi), v = nome === 'io' ? indice.io[genere] : indice.voci[nome], k = v && impronta(v, testo); const f = (q) => { const i = q && [indice, nuove].find((x) => x?.file && Object.hasOwn(x.file, q)); return i ? { audio: q, inizi: i.file[q], quando: i.parole?.[q] } : null; }; return f(k) || (nome === 'io' && indice.voci[chi] ? f(impronta(indice.voci[chi], testo)) : null); } // un personaggio creato può chiamarsi come un compagno
function voceDi(chi, audio) {
  const { nome, genere: chiave } = ruoloDi(chi); if (audio) return { velocita: limita(pref.velocita * (pref.personaggi[nome]?.velocita || 1), 0.3, 4), volume: pref.volume };
  if (assegnate?.chiave !== chiave) assegnate = { chiave, l: assegna(voci, pref, chiave) }; const v = assegnate.l[nome]; return { voce: v.voce, tono: limita(v.tono * pref.tono, 0.1, 2), velocita: limita(v.velocita * pref.velocita, 0.3, 4), volume: pref.volume };
}
/** Accende sul testo la frase che si sente e, più forte, la parola di adesso: due segni sopra la pagina, che non cambia. */
let accesa = null;
function evidenzia(v, parola) {
  if (typeof CSS === 'undefined' || !CSS.highlights) return; if (!v?.nodo?.isConnected || !pref.evidenzia) { CSS.highlights.delete('voce'); CSS.highlights.delete('voce-parola'); accesa = null; return; } const t = v.a !== undefined && v.nodo.firstChild, dentro = t && t.nodeType === 3 && v.a <= t.length, segna = (nome, p, forza) => { const r = document.createRange(); if (p) { r.setStart(t, p.da); r.setEnd(t, p.a); } else r.selectNodeContents(v.nodo); const h = new Highlight(r); h.priority = forza; CSS.highlights.set(nome, h); };
  if (accesa?.nodo !== v.nodo || accesa.da !== v.da) { accesa = { nodo: v.nodo, da: v.da }; segna('voce', dentro ? v : null, 0); if (!v.nodo.closest(ATTIVI)) v.nodo.scrollIntoView({ block: 'nearest' }); } if (dentro && parola) segna('voce-parola', parola, 1); else CSS.highlights.delete('voce-parola');
}
const paroleDi = (testo, da, a) => parole(testo.slice(da, a)).map((p) => ({ da: p.da + da, a: p.a + da }));
/** Frasi e parole di una registrazione col loro istante, in millesimi. Senza i tempi misurati, le parole si stimano dalle lettere. */
function conTempi(testo, da, a, pezzo, f) {
  const tempi = f.inizi.length === pezzo.length ? pezzo.map((p, n) => ({ ...p, t: f.inizi[n] })) : [{ da, a, t: 0 }], l = paroleDi(testo, da, a), q = f.quando; let s = 0; return { tempi, parole: l.map((p, n) => { if (q?.length === l.length) return { ...p, t: (s += q[n]) }; const k = tempi.findLast((x) => x.da <= p.da) || tempi[0]; return { ...p, t: k.t + (p.da - k.da) * 64 }; }) };
}
/** Da un testo alle frasi per la coda; con `intero` ogni frase sa dove sta, per l’evidenziazione. Un paragrafo può unire più righe della storia: si prende ogni volta il pezzo più lungo che ha il suo audio. */
function inFrasi(x, segno) {
  const { testo, chi, nodo, intero, tipo, parti } = x; if (parti && indice && audioDi(chi, parti[1])) return parti.filter(Boolean).flatMap((p) => inFrasi({ ...x, parti: null, testo: p }, segno));
  const base = { chi, nodo, tipo: segno, cosa: tipo }, dispositivo = (da, a) => frasi(testo.slice(da, a), limita(PEZZO * pref.velocita, 80, 260)).map((f) => ({ ...base, testo: pulisci(testo.slice(da + f.da, da + f.a)), ...(intero ? { da: da + f.da, a: da + f.a, parole: paroleDi(testo, da + f.da, da + f.a) } : {}) })).filter((v) => /[\p{L}\p{N}]/u.test(v.testo));
  if (!indice || x.riserva) return dispositivo(0, testo.length); const l = frasi(testo, Infinity), o = []; let libero = 0;
  for (let i = 0; i < l.length; i++) for (let j = l.length - 1; j >= i; j--) {
    const da = l[i].da, a = l[j].a, f = audioDi(chi, testo.slice(da, a)); if (!f) continue; o.push(...dispositivo(libero, da)); const pezzo = l.slice(i, j + 1);
    o.push({ ...base, testo: pulisci(testo.slice(da, a)), audio: f.audio, riserva: () => (ci() ? dispositivo(da, a) : []), ...(intero ? { da, a, ...conTempi(testo, da, a, pezzo, f) } : {}) }); libero = a; i = j; break;
  }
  const fine = dispositivo(libero, testo.length); if ((fine.length || o.some((v) => !v.audio)) && STORIA.includes(vista()) && Date.now() - indiceDal > 60000) caricaIndice(); // forse nel frattempo è stato registrato
  o.push(...fine); if (o.some((v) => !v.audio)) for (const v of o) Object.assign(v, { fonte: x, quante: o.length }); return o;
}
const vuole = (v) => pref.leggi[v.tipo] !== false;
/** Mette in coda. Senza una voce italiana di riserva restano le registrazioni; `subito`: anche se l’elenco delle voci non è ancora arrivato. Il browser tace fino al primo gesto: fino ad allora si aspetta. */
function accoda(l, subito = false) {
  if (!lettore || !pref.attiva) return; if (l.some(delTesto)) lasciaSeguito(); if (!ci()) caricaVoci(); const si = ci() || (subito && !voci.length && sintesi()) ? l : l.filter((v) => v.audio); if (sveglio()) { if (si.length) lettore.aggiungi(si); } else inAttesa.push(...si);
}
const sveglio = () => navigator.userActivation?.hasBeenActive ?? true;
function primoGesto() { if (inAttesa.length && sveglio()) { const l = inAttesa; inAttesa = []; if (pref.attiva) lettore.aggiungi(l); } }
const manda = (l, segno) => accoda(l.flatMap((v) => inFrasi(v, segno)), true);

/* ----- letta una battuta, si passa da soli alla prossima ----- */
const RESPIRO = 550; let finita = null, seguito = null; // finita: il testo letto fino in fondo; seguito: il passaggio che sta per arrivare
const delTesto = (v) => (v?.tipo === 'schermo' && v.nodo?.closest?.('.testo')) || null;
function lasciaSeguito() { finita = null; if (!seguito) return; clearTimeout(seguito.fra); seguito = null; aggiornaComandi(); }
function letta(v) {
  const e = delTesto(v); if (e) finita = [lettore.ora, ...lettore.coda].some(delTesto) ? null : e; if (!finita || lettore.parla || !pref.avanti || pref.quando !== 'automatica' || !ctx.ancora?.()) return;
  clearTimeout(seguito?.fra); seguito = { e: finita, ferma: false }; seguito.fra = setTimeout(prosegui, RESPIRO); aggiornaComandi();
}
function prosegui() {
  const s = seguito; if (!s || s.ferma) return; if (!s.e.isConnected || lettore.parla || !pref.attiva || !ctx.ancora()) return lasciaSeguito();
  if (finestraAperta() || String(getSelection())) { s.fra = setTimeout(prosegui, RESPIRO); return; } lasciaSeguito(); ctx.avanti(); // con una finestra aperta, o mentre si copia, aspetta
}

/** Ciò che c’è sullo schermo adesso: la finestra aperta, o la pagina. `tutto` è la richiesta del giocatore. */
function schermo(tutto) {
  const d = finestraAperta(); if (d) return finestra(d, tutto); const v = vista(); if (v === 'battaglia') return [{ testo: document.querySelector('header h1')?.textContent || 'Battaglia', tipo: 'battaglia' }, ...(tutto ? [...ctx.radice.querySelectorAll('[role=log] > *')].slice(-3).map((e) => ({ nodo: e, testo: breve((e.querySelector('summary') || e).textContent), tipo: 'battaglia' })) : [])];
  const storia = STORIA.includes(v), l = raccogli(ctx.radice, { storia, scelte: storia || v === 'inizio' }); if (storia) return l.map((x) => (x.tipo === 'scelte' || (x.nodo.closest('.testo,.epilogo') && !x.nodo.matches('.chi')) ? x : { ...x, tipo: 'interfaccia' })); if (v === 'inizio' || !v) return l.filter((x) => x.tipo !== 'scelte').map((x) => ({ ...x, tipo: 'interfaccia' })).concat(comandiIniziali(l));
  if (tutto) return l.map((x) => ({ ...x, tipo: 'interfaccia' })); const t = l.find((x) => x.titolo || x.nodo.tagName === 'LEGEND'); return t ? [{ ...t, tipo: 'interfaccia' }] : [];
}
const comandiIniziali = (l) => { const s = l.filter((x) => x.tipo === 'scelte' && x.nodo.tagName === 'BUTTON').map((x) => pezzi(x.nodo)[0]); return s.length ? [{ testo: `Puoi scegliere: ${s.join(', ')}.`, tipo: 'interfaccia' }] : []; };
/** Una finestra: il titolo e le prime righe; per intero solo a richiesta. */
function finestra(d, tutto) {
  const nome = etichetta(d), l = raccogli(d, { scelte: tutto || d.querySelectorAll('button strong').length > 1 }).map((x) => ({ ...x, tipo: 'interfaccia' })).filter((x) => minuscola(x.testo) !== minuscola(nome)), o = nome ? [{ testo: chiusa(nome), tipo: 'interfaccia' }] : []; let spazio = 300;
  for (const x of l) { const scelta = x.nodo.closest('button'); if (!tutto && !scelta && (spazio <= 0 || !/^(P|DIV)$/.test(x.nodo.tagName) || x.nodo.closest('dl,li,article,figure'))) continue; if (!scelta) spazio -= x.testo.length; o.push(x); } return o;
}

/* ----- schermate e avvisi ----- */
let attesaSchermo = 0, attesaFinestra = 0, zitta = false;
/** La stessa scena si ridivide perché è cambiata la finestra: se la voce era in pausa o aveva finito, non ricomincia. */
export function stessaScena() { zitta = !!lettore && (lettore.inPausa || !lettore.parla); }
function schermataNuova() { clearTimeout(attesaSchermo); attesaSchermo = setTimeout(() => {
  aggiornaComandi(); guardaNuove(); if (!pref.attiva) return; const l = schermo(false).filter(vuole); if (l.length === 1 && /^Un momento/.test(l[0].testo)) return; const tace = zitta; zitta = false; giroComando++; inAttesa = []; if (lettore.inPausa) lettore.ferma(); else taglia(); if (tace || finestraAperta()) return; if (pref.quando === 'automatica' || !STORIA.includes(vista())) manda(l, 'schermo');
}, 60); }
/** Del comando appena dato resta il titolo; di quello che si leggeva prima, niente. */
const taglia = () => lettore.togli((v) => v.tipo === 'schermo' || v.tipo === 'finestra' || (v.tipo === 'comando' && !v.primo));
function finestraNuova(d) { clearTimeout(attesaFinestra); attesaFinestra = setTimeout(() => { if (!pref.attiva || !d.open || !pref.leggi.interfaccia) return; giroComando++; taglia(); const l = finestra(d, false); if (l[0] && Date.now() - mossa < 1500 && chiusa(ultimo) === l[0].testo) l.shift(); manda(l, 'finestra'); }, 40); } // il titolo l’ha appena detto il pulsante
const IMPORTA = /non respira più|cade a terra|non si rialza|fuori pericolo|critico/i;
/** Un fatto mentre si legge altro. Della battaglia restano in attesa due fatti al più, e chi cade ha la precedenza. */
function fatto(testo, tipo, nodo) {
  testo = minuscola(testo); if (!/[\p{L}\p{N}]/u.test(testo) || !pref.leggi[tipo === 'battaglia' ? 'battaglia' : 'interfaccia']) return; const ora = Date.now(); for (const [k, t] of detti) if (ora - t > 3000) detti.delete(k); if (detti.has(testo)) return; detti.set(testo, ora);
  if (tipo === 'annuncio') lettore.togli((v) => v.tipo === 'annuncio' && (v !== lettore.ora || ora - mossa < 600)); // il cursore corre: conta l’ultima casella
  if (tipo === 'battaglia') { const id = {}, attesa = new Set(lettore.coda.filter((v) => v.tipo === 'battaglia').map((v) => v.riga)); let troppe = attesa.size - 1; for (const pesa of [false, true]) for (const r of attesa) if (troppe > 0 && r.importa === pesa) { attesa.delete(r); troppe--; lettore.togli((v) => v.riga === r && v !== lettore.ora); } id.importa = IMPORTA.test(testo); return manda1(breve(testo), tipo, nodo, id); }
  manda1(testo, tipo, nodo);
}
const manda1 = (testo, segno, nodo, riga) => {
  let l = inFrasi({ testo, nodo, tipo: segno }, segno); if (segno !== 'battaglia') l = l.filter((v) => { const k = 'frase ' + v.testo.replace(/[.\s]+$/, ''), gia = detti.has(k); detti.set(k, Date.now()); return !gia; }); // lo stesso messaggio può arrivare da due parti
  for (const v of l) v.riga = riga; accoda(l);
};
/** Un riquadro sopra la mappa (tutorial, fine dello scontro) è un messaggio; le altre sezioni della plancia si ridisegnano a ogni mossa e tacciono. */
const suMappa = (e) => e.tagName === 'SECTION' && !e.hidden && [...e.parentElement.children].some((f) => f.tagName === 'CANVAS');
function cambiato(lista) {
  if (!pref.leggi.interfaccia && !pref.leggi.battaglia) { if (lista.some((m) => m.target === ctx.radice && m.type === 'childList')) schermataNuova(); return; }
  const righe = [], vive = new Map(); let pagina = false;
  for (const m of lista) {
    const e = m.target.nodeType === 1 ? m.target : m.target.parentElement; if (!e?.isConnected || e.closest('[data-voce="no"]')) continue;
    if (m.type === 'attributes') { if (e.tagName === 'DIALOG') { if (e.open) finestraNuova(e); else if (m.attributeName === 'open') lettore.togli((v) => v.tipo === 'finestra' || v.tipo === 'esito'); } else if (m.attributeName === 'hidden' && !e.hidden && !muto(e)) { if (e.matches(VIVE)) vive.set(e, 'avviso'); else if (suMappa(e)) vive.set(e, 'sezione'); } continue; }
    if (e === ctx.radice) { pagina = true; continue; } if (e.tagName === 'DIALOG' && m.type === 'childList') { if (e.open && m.addedNodes.length) finestraNuova(e); continue; } if (muto(e)) continue;
    const viva = e.closest(VIVE); if (viva?.getAttribute('role') === 'log') { if (viva === e) righe.push(...[...m.addedNodes].filter((n) => n.nodeType === 1)); }
    else if (viva && [...m.addedNodes].some((n) => n.nodeType === 1)) { for (const n of m.addedNodes) if (n.nodeType === 1) vive.set(n, 'avviso'); } // un avviso nuovo in un contenitore che ne tiene più d’uno
    else if (viva && (m.addedNodes.length || m.type === 'characterData')) vive.set(viva, viva.id === 'annuncio' ? 'annuncio' : e.closest('dialog') ? 'esito' : 'avviso'); else if (e.tagName === 'P' && e.closest('dialog[open]')) vive.set(e, 'esito'); else if (suMappa(e)) vive.set(e, 'sezione');
  }
  if (pagina) schermataNuova(); if (righe.length <= 6) for (const n of righe) fatto((n.querySelector('summary') || n).textContent, 'battaglia', n); // tante insieme: è un salvataggio che si riapre
  for (const [n, tipo] of vive) if (n.isConnected) { if (tipo === 'sezione') for (const x of raccogli(n)) fatto(x.testo, 'avviso', x.nodo); else fatto(unisci(pezzi(n)).join(' '), tipo, n); }
}

/* ----- comandi del giocatore ----- */
const comandoDi = (t) => { const e = t?.closest?.(ATTIVI); if (!e || e.closest('[data-voce="no"]')) return null; return e.tagName === 'LABEL' ? e.control || null : e; };
function leggiComando(l, primoBreve = true) { l = unisci(l); const voci = l.flatMap((testo, i) => inFrasi({ testo, tipo: 'interfaccia' }, 'comando').map((v, k) => ({ ...v, primo: primoBreve && !i && !k }))); lettore.ferma(); accoda(voci); }
/** Il riquadro che spiega il comando di cui porta il nome: [nome, spiegazioni…]. */
const scheda = (nome) => { const s = document.querySelector('[data-voce-scheda]'), l = s ? pezzi(s) : []; return l.length && (nome === undefined || nome.startsWith(l[0])) ? l : []; };
/** Lo stesso comando dopo che la pagina si è ridisegnata. */
const ritrova = (e, nome) => (e.isConnected ? e : [...document.querySelectorAll(e.tagName)].find((x) => (etichetta(x) || pezzi(x)[0]) === nome) || null);
function attiva(e) {
  if (!pref.leggi.interfaccia) return; if (e.getAttribute('role') === 'application') { lettore.togli((v) => v.tipo !== 'battaglia'); return; } const giro = ++giroComando, nome = etichetta(e) || pezzi(e)[0], accanto = simbolico(e) && valore(e).length > 0; ultimo = nome || '';
  if (!accanto && !conStato(e)) { const l = descrivi(e), g = e.type === 'radio' ? gruppo(e) : ''; leggiComando(/\p{L}$/u.test(g) && g.length < 30 && l[0].length < 20 ? [`${g}: ${l[0]}`, ...l.slice(1)] : l); if (e.type === 'radio') spiega(e, giro); return; }
  const dice = () => { const x = ritrova(e, nome); return !x ? [] : accanto ? valore(x) : descrivi(x); }, prima = dice().join(), fino = Date.now() + 700; lettore.ferma(); // lo stato nuovo arriva dopo che il gioco ha risposto
  const guarda = () => { if (giro !== giroComando || !pref.attiva) return; const l = dice(); if (l.join() !== prima || Date.now() > fino) { if (l.length) leggiComando([...l, ...scheda(l[0]).slice(1)]); } else setTimeout(guarda, 40); }; setTimeout(guarda, 20);
}
/** La spiegazione che sta sotto un gruppo di scelte (i tratti della razza, il riassunto della classe) cambia con la scelta: si legge dopo, quando la pagina si è ridisegnata. */
function spiega(e, giro) {
  if (e.closest('fieldset')?.nextElementSibling?.tagName !== 'P') return; const fino = Date.now() + 600, guarda = () => {
    if (giro !== giroComando || !pref.attiva) return; if (e.isConnected && Date.now() < fino) return void setTimeout(guarda, 40);
    const p = (e.isConnected ? e : [...document.getElementsByName(e.name)].find((x) => x.value === e.value))?.closest('fieldset')?.nextElementSibling; if (p?.tagName === 'P') accoda(inFrasi({ testo: p.textContent, nodo: p, intero: p.childElementCount === 0, tipo: 'interfaccia' }, 'comando'));
  }; setTimeout(guarda, 40);
}
function suClic(e) { if (!pref.attiva) return; mossa = Date.now(); detti.clear(); if (e.target.closest?.('label') && !e.target.closest('input,select,textarea,button') && e.target.closest('label').control) return; const c = comandoDi(e.target); if (!c || /^(text|search)$/.test(c.type) || c.type === 'range') return; clearTimeout(attesaFuoco); attiva(c); } // il clic su un’etichetta ne genera un altro sul suo campo
let attesaFuoco = 0;
function suFuoco(e) { if (!pref.attiva || !pref.leggi.interfaccia || Date.now() - freccia > 400) return; const c = comandoDi(e.target); clearTimeout(attesaFuoco); if (c) attesaFuoco = setTimeout(() => { if (c.isConnected) { const l = descrivi(c); giroComando++; leggiComando([...l, ...scheda(l[0]).slice(1)], false); } }, 50); } // solo Tab e frecce: il fuoco dato dal programma non si legge
function suCambio(e) { if (pref.attiva && pref.leggi.interfaccia && !e.target.closest('[data-voce="no"]') && (e.target.tagName === 'SELECT' || e.target.type === 'range')) leggiComando(descrivi(e.target)); }
function suTasto(e) {
  mossa = Date.now(); detti.clear(); if (e.key === 'Tab' || e.key.startsWith('Arrow')) freccia = mossa; if (e.ctrlKey || e.altKey || e.metaKey || e.repeat) return; const t = e.target; if (/^(SELECT|TEXTAREA)$/.test(t.tagName) || (t.tagName === 'INPUT' && !/^(radio|checkbox|range)$/.test(t.type)) || t.isContentEditable) return;
  const k = e.key.toLowerCase(); if (k === TASTI.accendi) { e.preventDefault(); accendi(!pref.attiva); return void ctx.avvisa?.(pref.attiva ? 'Audio acceso.' : 'Audio spento.'); } if (!pref.attiva) return;
  if (k === TASTI.rileggi) { e.preventDefault(); rileggi(); } else if (k === TASTI.pausa) { e.preventDefault(); pausa(); } else if (k === TASTI.ferma) { e.preventDefault(); ferma(); }
  else if (/^\d$/.test(k) && vista() === 'battaglia' && !finestraAperta()) setTimeout(() => { const l = scheda(); if (l.length && pref.attiva && pref.leggi.interfaccia) leggiComando(l); }, 30); // in battaglia i numeri scelgono l’azione senza un clic
}

/* ----- da una parola in poi ----- */
const LEGGIBILI = '.testo p,.epilogo :is(h2,h3,p)', DI_PAROLA = /[\p{L}\p{N}’']/u; let premuto = null;
/** La parola sotto il puntatore: {p, nodo, k}, con `k` la sua prima lettera. Fra le righe e nei margini non c’è niente. */
function parolaA(e) {
  const p = e.target.closest?.(LEGGIBILI); if (!p) return null; const c = document.caretPositionFromPoint?.(e.clientX, e.clientY), r0 = c ? null : document.caretRangeFromPoint?.(e.clientX, e.clientY), nodo = c ? c.offsetNode : r0?.startContainer, qui = c ? c.offset : r0?.startOffset; if (nodo?.nodeType !== 3 || !p.contains(nodo)) return null;
  const t = nodo.data; let k = qui, a = qui; while (k > 0 && DI_PAROLA.test(t[k - 1])) k--; while (a < t.length && DI_PAROLA.test(t[a])) a++; if (k === a) return null;
  const r = document.createRange(); r.setStart(nodo, k); r.setEnd(nodo, a); return [...r.getClientRects()].some((q) => e.clientX >= q.left - 3 && e.clientX <= q.right + 3 && e.clientY >= q.top - 2 && e.clientY <= q.bottom + 2) ? { p, nodo, k } : null;
}
/** Riparte da lì e va fino in fondo a ciò che c’è sullo schermo, qualunque cosa stesse facendo la voce. */
function leggiDa({ p, nodo, k }) {
  const l = schermo(true), i = l.findIndex((x) => x.nodo === p); if (i < 0 || !l[i].intero || p.firstChild !== nodo) return; giroComando++; const x = l[i], pezzi = inFrasi(x, 'schermo'), n = pezzi.findIndex((v) => v.a > k); if (n < 0) return;
  clearTimeout(attesaSchermo); ferma(); const v = { ...pezzi[n] }, resto = [...pezzi.slice(n + 1), ...l.slice(i + 1).filter(vuole).flatMap((y) => inFrasi(y, 'schermo'))];
  if (k > v.da) { const fine = v.a; if (v.audio) { v.riserva = () => inFrasi({ ...x, testo: x.testo.slice(k, fine), riserva: true }, 'schermo').map((y) => ({ ...y, da: y.da + k, a: y.a + k })); v.punto = (v.parole.find((y) => y.a > k)?.t || 0) / 1000; } else { v.testo = pulisci(x.testo.slice(k, fine)); v.da = k; v.parole = paroleDi(x.testo, k, fine); } }
  evidenzia({ ...v, ...(v.tempi?.findLast((y) => y.da <= k) || {}) }, v.parole?.find((y) => y.a > k)); accoda([v, ...resto], true); // la parola si accende subito
}
/** Sul testo della scena un clic non fa avanzare (gioco.js): sceglie da dove ascoltare. Trascinare serve a selezionare. */
function suParola(e) { if (!pref.attiva || !lettore || e.button || !e.target.closest?.(LEGGIBILI) || (premuto && Math.hypot(e.clientX - premuto.x, e.clientY - premuto.y) > 6) || String(getSelection())) return; const q = parolaA(e); if (q) leggiDa(q); }
function suPassaggio(e) { const p = e.target.closest?.(LEGGIBILI); if (!p) return; const c = pref.attiva && !e.buttons && parolaA(e) ? 'pointer' : 'auto'; if (p.style.cursor !== c) p.style.cursor = c; }

/* ---------- l’interfaccia del modulo ---------- */
export const ferma = () => { lasciaSeguito(); inAttesa = []; lettore?.ferma(); };
export function pausa() { if (seguito && !lettore.parla) { seguito.ferma = !seguito.ferma; clearTimeout(seguito.fra); if (!seguito.ferma) seguito.fra = setTimeout(prosegui, RESPIRO); return aggiornaComandi(); } if (lettore?.inPausa) lettore.riprendi(); else lettore?.pausa(); }
export function rileggi() { if (!lettore || !pref.attiva) return; giroComando++; lettore.ferma(); manda(schermo(true).filter(vuole), finestraAperta() ? 'finestra' : 'schermo'); }
export const audioAcceso = () => pref.attiva;
/** Le voci partono da sole appena compare una pagina di storia. */
export const leggeDaSola = () => pref.attiva && pref.quando === 'automatica' && (pref.leggi.dialoghi || pref.leggi.narrazione);
export const inPausa = () => !!lettore?.inPausa;
/** Il gioco sul telefono va dietro alle altre app, o torna: le voci si fermano e riprendono, se non le aveva già fermate chi gioca. */
let messaDaParte = false;
export function daParte(si) { const ferma = inPausa() || !!seguito?.ferma; if (si) { messaDaParte = !ferma && !!(lettore?.parla || seguito); if (messaDaParte) pausa(); } else if (messaDaParte) { messaDaParte = false; if (ferma) pausa(); } }
/** Un’altra parte dell’audio (effetti, ambiente, musica): sezione() dà il pezzo di pannello, cambia(acceso) segue l’interruttore generale, parla(si) dice quando c’è una voce, azzera() rimette i valori di partenza. */
export function aggiungiAudio(x) { altri.add(x); x.cambia?.(pref.attiva); x.parla?.(!!lettore?.ora); }
function osserva() { osservatore?.disconnect(); if (pref.attiva) osservatore?.observe(document.body, { subtree: true, childList: true, characterData: true, attributes: true, attributeFilter: ['open', 'hidden'] }); }
/** L’interruttore generale: voci, effetti, ambiente e musica. */
export function accendi(si) {
  pref.attiva = si; ricorda(); giroComando++; inAttesa = []; clearTimeout(attesaSchermo); clearTimeout(attesaFinestra); osserva(); lettore?.ferma(); aggiornaComandi(); for (const f of pannelli) f(); for (const x of altri) x.cambia?.(si); if (!si || !lettore) return;
  caricaVoci(); if (pref.leggi.interfaccia) manda([{ testo: 'Audio acceso.', tipo: 'interfaccia' }], 'avviso'); if (!finestraAperta() && pref.quando === 'automatica') manda(schermo(false).filter(vuole), 'schermo');
}

function el(tag, attr = {}, ...figli) { const e = document.createElement(tag); for (const [k, v] of Object.entries(attr)) { if (v === null || v === undefined || v === false) continue; if (k.startsWith('on')) e.addEventListener(k.slice(2), v); else e.setAttribute(k, v === true ? '' : v); } e.append(...figli.flat(9).filter((f) => f !== null && f !== undefined && f !== false)); return e; }
const bottone = (testo, onclick, altro = {}) => el('button', { type: 'button', onclick, ...altro }, testo);
function interruttore() { const b = bottone('', () => accendi(!pref.attiva), { class: 'voce-interruttore', role: 'switch', 'data-voce': 'no' }); b.aggiorna = () => { b.setAttribute('aria-checked', String(pref.attiva)); b.replaceChildren(el('strong', {}, 'Audio'), el('span', {}, pref.attiva ? 'Acceso' : 'Spento', ' ', el('kbd', {}, TASTI.accendi.toUpperCase()))); }; b.aggiorna(); interruttori.add(new WeakRef(b)); return b; }
/** Accanto al testo della scena, sempre nello stesso angolo: pausa e riascolto. L’elemento è uno solo e passa da una pagina all’altra (gioco.js). */
let pausaScena = null, comandi = null;
function creaComandi() {
  pausaScena = bottone([el('i', { 'aria-hidden': 'true' }), el('span', {}, 'Pausa'), el('kbd', {}, TASTI.pausa.toUpperCase())], pausa, { class: 'voce-pausa' }); comandi = el('div', { class: 'voce-comandi', role: 'group', 'aria-label': 'Voci', 'data-voce': 'no' }, pausaScena, bottone([el('i', { class: 'da-capo', 'aria-hidden': 'true' }, '↺'), el('span', {}, 'Riascolta'), el('kbd', {}, TASTI.rileggi.toUpperCase())], rileggi));
  comandi.addEventListener('mousedown', (e) => e.preventDefault()); // col mouse il fuoco resta dov’era: Spazio continua la scena
}
export const comandiScena = () => comandi;
function aggiornaComandi() {
  const parla = !!lettore?.ora; if (parla !== parlava) { parlava = parla; for (const x of altri) x.parla?.(parla); }
  for (const r of interruttori) { const b = r.deref(); if (b) b.aggiorna(); else interruttori.delete(r); } if (!comandi) return; comandi.hidden = !pref.attiva || !lettore; const ferma = !!lettore?.inPausa || !!seguito?.ferma, s = pausaScena.children[1], t = ferma ? 'Riprendi' : 'Pausa'; if (s.textContent !== t) s.textContent = t; pausaScena.classList.toggle('ferma', ferma); pausaScena.disabled = !lettore?.parla && !seguito;
}

/* ----- la regolazione veloce, dalla barra in alto ----- */
let suoniPronti = {}, veloce = null, tastoAudio = null, inghiotti = false;
/** Quali parti dei suoni esistono: senza file niente cursore. */
async function guardaSuoni() { try { const r = await fetch(new URL('suoni/suoni.json', import.meta.url), { cache: 'no-cache' }), d = r.ok ? await r.json() : {}, pieno = (o) => Object.values(o || {}).some(Boolean); suoniPronti = { effetti: pieno(d.effetti), ambiente: pieno(d.fondi), musica: pieno(d.musica) }; } catch { suoniPronti = {}; } }
const salva = () => { assegnate = null; ricorda(); aggiornaComandi(); if (lettore?.ora?.audio) lettore.sintesi.ritocca(voceDi(lettore.ora.chi, true)); }, cento = (v) => Math.round(v * 100) + '%';
const cursore = (nome, min, max, v, mostra, cambia) => { const o = el('output', {}, mostra(v)); return el('label', { class: 'voce-cursore' }, el('span', {}, nome), el('input', { type: 'range', min, max, step: 0.05, value: v, oninput: (e) => { const n = Number(e.target.value); o.textContent = mostra(n); cambia(n); } }), o); };
function chiudiVeloce(torna) { if (!veloce) return; veloce.remove(); veloce = null; tastoAudio.setAttribute('aria-expanded', 'false'); if (torna) tastoAudio.focus({ preventScroll: true }); }
function posaVeloce() { if (!veloce) return; const r = tastoAudio.getBoundingClientRect(); veloce.style.top = r.bottom + 6 + 'px'; veloce.style.right = Math.max(8, document.documentElement.clientWidth - r.right) + 'px'; }
async function apriVeloce() {
  if (veloce) return chiudiVeloce(true); tastoAudio.setAttribute('aria-expanded', 'true'); const p = (veloce = el('div', { id: 'audio-veloce', role: 'dialog', 'aria-label': 'Audio', 'data-voce': 'no', popover: 'manual' })); await guardaSuoni(); if (veloce !== p) return; const v = ctx.suoni?.volumi?.() || {};
  p.append(interruttore(), cursore('Dialoghi', 0, 1, pref.volume, cento, (n) => { pref.volume = n; salva(); }), ...[['ambiente', 'Ambiente'], ['musica', 'Musica'], ['effetti', 'Effetti']].filter(([k]) => suoniPronti[k] && k in v).map(([k, nome]) => cursore(nome, 0, 1, v[k], cento, (n) => ctx.suoni.volume(k, n))), bottone('Altre opzioni', () => { chiudiVeloce(); pannello(); }, { class: 'voce-altre' }));
  p.addEventListener('keydown', (e) => { if (e.key !== 'Escape') e.stopPropagation(); }); tastoAudio.after(p); posaVeloce(); p.showPopover(); p.querySelector('button').focus({ preventScroll: true });
}
/** Esc e il clic fuori lo chiudono, e quel clic non fa altro; un pulsante premuto fuori fa anche il suo lavoro. */
function creaVeloce(barra) {
  tastoAudio = bottone('Audio', apriVeloce, { 'aria-haspopup': 'dialog', 'aria-expanded': 'false', 'data-voce': 'no' }); barra.insertBefore(tastoAudio, barra.lastElementChild); const dentro = (e) => veloce.contains(e.target) || tastoAudio.contains(e.target);
  window.addEventListener('keydown', (e) => { if (veloce && e.key === 'Escape') { e.preventDefault(); e.stopImmediatePropagation(); chiudiVeloce(true); } }, true); window.addEventListener('pointerdown', (e) => { inghiotti = false; if (veloce && !dentro(e)) { inghiotti = !e.target.closest?.('button,a,input,select,label'); chiudiVeloce(); } }, true);
  window.addEventListener('click', (e) => { if (inghiotti) { inghiotti = false; e.preventDefault(); e.stopImmediatePropagation(); } }, true); document.addEventListener('focusin', (e) => { if (veloce && !dentro(e)) chiudiVeloce(); }); window.addEventListener('resize', posaVeloce);
}
function applicaVista() { for (const k of Object.keys(VISTA)) document.documentElement.toggleAttribute('data-' + k, pref.vista[k]); }

/** Le opzioni della vista, per la finestra delle opzioni del gioco. */
export const opzioniVista = () => el('fieldset', { class: 'voce-vista' }, el('legend', {}, 'Vista'), Object.entries(VISTA).map(([k, t]) => el('label', {}, el('input', { type: 'checkbox', checked: pref.vista[k], onchange: (e) => { pref.vista[k] = e.target.checked; ricorda(); applicaVista(); } }), t)));
/** Il contenuto del pannello «Audio». */
function opzioni() {
  const numero = (v) => String(Math.round(v * 100) / 100).replace('.', ',') + '×', IO = 'Il tuo personaggio', stato = el('p', { class: 'stato', role: 'status', hidden: true });
  const spunta = (testo, su, cambia) => el('label', {}, el('input', { type: 'checkbox', checked: su, onchange: (e) => { cambia(e.target.checked); salva(); } }), testo), radio = (k, t) => el('label', {}, el('input', { type: 'radio', name: 'voce-quando', value: k, checked: pref.quando === k, onchange: () => { pref.quando = k; salva(); } }), t);
  const prova = (chi, nome) => bottone('Prova', () => { if (!lettore) return; giroComando++; lettore.ferma(); accoda(inFrasi({ testo: chi === 'Narratore' ? 'A Brel la fontana fa rumore di campana. In paese non ci sono campane.' : `Questa è la voce di ${nome}.`, chi }, 'prova')); }, { 'data-voce': 'no', 'aria-label': `Prova la voce di ${nome}` });
  const scelte = [], scegliVoce = (chi, ora, cambia) => { const s = el('select', { 'aria-label': chi === 'Narratore' ? 'Voce di riserva di chi racconta' : `Voce di riserva di ${chi === 'io' ? IO.toLowerCase() : chi}`, onchange: () => { cambia(s.value); salva(); for (const f of scelte) f(); } }); scelte.push(() => { const io = ctx.io?.() || {}, auto = assegna(voci, { ...pref, voce: chi === 'Narratore' ? '' : pref.voce, personaggi: { ...pref.personaggi, [chi]: undefined } }, io.genere || 'n')[chi].voce, l = italiane(voci); s.replaceChildren(el('option', { value: '' }, 'La più adatta' + (auto ? `: ${nomeVoce(auto)}` : '')), ...l.map((v) => el('option', { value: v.voiceURI }, nomeVoce(v)))); s.value = l.some((v) => v.voiceURI === ora()) ? ora() : ''; }); return s; };
  const mio = (k) => (pref.personaggi[k] ??= { voce: '', tono: 1, velocita: 1 }), nomi = PRINCIPALI.slice(1).map((k) => [k, k === 'io' ? IO : k, pref.personaggi[k] || { voce: '', tono: 1, velocita: 1 }]);
  const corpo = el('div', { class: 'voce-opzioni' }, interruttore(), el('fieldset', {}, el('legend', {}, 'Voci'), el('div', { class: 'voce-riga' }, cursore('Volume', 0, 1, pref.volume, cento, (v) => { pref.volume = v; salva(); }), prova('Narratore', 'chi racconta')), cursore('Velocità', 0.5, 2.5, pref.velocita, numero, (v) => { pref.velocita = v; salva(); })), [...altri].map((x) => { const s = x.sezione?.(); s?.querySelectorAll('[data-suoni]').forEach((c) => { if (!suoniPronti[c.dataset.suoni]) c.closest('label').hidden = true; }); return s; }),
    el('fieldset', {}, el('legend', {}, 'Che cosa ascoltare'), Object.entries(COSE).map(([k, t]) => spunta(t, pref.leggi[k], (v) => { pref.leggi[k] = v; }))), el('fieldset', {}, el('legend', {}, 'Nelle scene'), radio('automatica', 'Le voci partono da sole'), radio('comando', `Solo quando premo ${TASTI.rileggi.toUpperCase()}`), spunta('Finita una battuta, passa da sola alla prossima', pref.avanti, (v) => { pref.avanti = v; if (!v) lasciaSeguito(); }), spunta('Evidenzia la frase che si sente', pref.evidenzia, (v) => { pref.evidenzia = v; if (!v) evidenzia(null); })),
    el('details', {}, el('summary', {}, 'I personaggi'), nomi.map(([k, n, p]) => el('fieldset', { class: 'voce-personaggio' }, el('legend', {}, n), el('div', { class: 'voce-riga' }, cursore('Velocità', 0.7, 1.4, p.velocita, cento, (v) => { mio(k).velocita = v; salva(); }), prova(k, k === 'io' ? 'chi giochi' : n))))),
    el('details', {}, el('summary', {}, 'Voce di riserva'), el('p', { class: 'mut' }, 'Dice solo le frasi che non sono registrate, per esempio quelle col nome che hai scelto tu.'), stato, el('fieldset', {}, el('legend', {}, 'Chi racconta'), el('div', { class: 'voce-riga' }, scegliVoce('Narratore', () => pref.voce, (v) => { pref.voce = v; })), cursore('Tono', 0.5, 1.5, pref.tono, numero, (v) => { pref.tono = v; salva(); }), spunta('Usa anche le voci in rete: suonano meglio, ma i testi passano da internet', pref.rete, (v) => { pref.rete = v; for (const f of scelte) f(); })),
      nomi.map(([k, n, p]) => el('fieldset', { class: 'voce-personaggio' }, el('legend', {}, n), el('div', { class: 'voce-riga' }, scegliVoce(k, () => pref.personaggi[k]?.voce || '', (v) => { mio(k).voce = v; })), cursore('Tono', 0.7, 1.3, p.tono, cento, (v) => { mio(k).tono = v; salva(); })))),
    el('dl', { class: 'tasti' }, [['accendi', 'accende e spegne tutto l’audio'], ['rileggi', 'fa riascoltare la scena'], ['pausa', 'mette in pausa le voci e le riprende'], ['ferma', 'ferma le voci']].map(([k, t]) => [el('dt', {}, TASTI[k].toUpperCase()), el('dd', {}, t)])),
    bottone('Rimetti tutto come all’inizio', () => { pref = { ...regola(null), attiva: pref.attiva, vista: pref.vista }; salva(); for (const x of altri) x.azzera?.(); pannelli.delete(rifai); corpo.replaceWith(opzioni()); }));
  const rifai = () => { if (corpo.isConnected || !corpo.vista) { for (const f of scelte) f(); stato.hidden = ci(); stato.textContent = ci() ? '' : MANCA; } else pannelli.delete(rifai); }; rifai(); setTimeout(() => { corpo.vista = true; }); pannelli.add(rifai); return corpo;
}
/** Apre il pannello «Audio». */
export const pannello = async () => { caricaVoci(); await guardaSuoni(); return ctx.apri('Audio', opzioni(), { classe: 'media' }); };

/** Da chiamare una volta. ctx: {apri(titolo, contenuto, {classe}), avvisa(testo, tipo), io() → {nome, genere, proprio}, ancora() → c’è un’altra battuta in questa scena, avanti() la mostra, suTesto(nodo) dice quale testo si sente (null: più nessuno), suoni: {volumi(), volume(quale, v)}, radice, barra}. */
export function avvia(c) {
  ctx = { radice: document.querySelector('#gioco'), barra: document.querySelector('#barra nav'), ...c }; caricaIndice(); document.head.append(el('link', { rel: 'stylesheet', href: new URL('voce.css', import.meta.url).href })); applicaVista(); creaComandi(); if (ctx.barra) creaVeloce(ctx.barra); const s = sintesi();
  if (s || typeof Audio !== 'undefined') {
    const m = mista(s, (f) => new URL(`${indice && !Object.hasOwn(indice.file, f) ? 'voci-partita' : 'voci'}/${f}.ogg`, import.meta.url)); lettore = new Lettore({ sintesi: m, Frase: window.SpeechSynthesisUtterance, precarica: (v) => { if (v?.audio) m.prendi(v.audio).catch(() => {}); }, voce: voceDi, segno: (v, p) => { evidenzia(v, p); ctx.suTesto?.(delTesto(v) ? v.nodo : null); }, cambia: aggiornaComandi, letta }); caricaVoci(); s?.addEventListener?.('voiceschanged', caricaVoci);
    osservatore = new MutationObserver(cambiato); osserva(); window.addEventListener('pagehide', ferma); for (const e of ['pointerup', 'click', 'keydown']) document.addEventListener(e, primoGesto, true); window.addEventListener('pointerdown', (e) => { premuto = { x: e.clientX, y: e.clientY }; }, true); window.addEventListener('click', suParola, true); document.addEventListener('pointermove', suPassaggio, { passive: true }); document.addEventListener('click', suClic, true); document.addEventListener('focusin', suFuoco); document.addEventListener('change', suCambio);
  }
  document.addEventListener('keydown', suTasto, true); aggiornaComandi();
}
