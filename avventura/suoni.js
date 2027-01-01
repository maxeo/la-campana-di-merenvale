// Suoni del gioco: effetti, ambiente e musica. Ascolta ciò che succede nella pagina e nessuno lo aspetta: se manca un file, o il browser non sa suonare, il gioco va avanti in silenzio.
// I dati (file, volumi, licenze, quali suoni in quale luogo) stanno in suoni/suoni.json.
// Eventi ascoltati sul documento: `gioco:evento` {e, da, a, ambiente} dalla battaglia, `gioco:notizia` {e} dalla storia, `dado:urto`, `dado:esito`. Il resto si vede dalla pagina: fondale, vista, finestre, pulsanti. L’interruttore generale e il pannello «Audio» sono di voce.js.
import { RIPIEGHI } from './regia-capitoli.js';

/** Volumi di partenza, e quanto valgono davvero: a metà cursore effetti, ambiente e musica sono già in equilibrio fra loro. */
export const VOLUMI = { effetti: .5, ambiente: .5, musica: .5 }, PESO = { effetti: 1.6, ambiente: .4, musica: .2 }, NOMI = { effetti: 'Effetti', ambiente: 'Ambiente', musica: 'Musica' };
const CHIAVE = 'merenvale:volumi', VECCHIA = 'merenvale:suoni', limita = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v)), caso = (a, b) => a + Math.random() * (b - a);
const INCROCIO = 2.5, PASSAGGIO = 1.8, VOCI = 28, BASSO = { effetti: .8, ambiente: .5, musica: .45 }, BASSO_GRIDA = .6, BASSO_BATTAGLIA = .57; // BASSO: quanto resta mentre qualcuno parla; le frasi dei venditori, che si capiscono, scendono ancora un poco, il brano della battaglia un poco meno

/* ---------- preferenze ---------- */
/** Rimette in regola ciò che arriva da localStorage. */
export function regola(p) { const o = {}; for (const [k, v] of Object.entries(VOLUMI)) o[k] = typeof p?.[k] === 'number' && p[k] >= 0 && p[k] <= 1 ? p[k] : v; return o; }
let spento = false, pref = regola(null); try { const p = JSON.parse(localStorage.getItem(CHIAVE)), v = !p && JSON.parse(localStorage.getItem(VECCHIA)); pref = regola(v ? Object.fromEntries(Object.entries(v).map(([k, n]) => [k, typeof n === 'number' ? Math.min(1, Math.round(n / PESO[k] * 100) / 100) : n])) : p); } catch { /* valgono quelle di partenza */ }
const ricorda = () => { try { localStorage.setItem(CHIAVE, JSON.stringify(pref)); } catch { /* valgono fino alla chiusura */ } };
const forza = (k) => (pref[k] * PESO[k]) ** 1.6;
/** I volumi di adesso, da 0 a 1: {effetti, ambiente, musica}. */
export const volumi = () => ({ effetti: pref.effetti, ambiente: pref.ambiente, musica: pref.musica });
/** Cambia un volume e lo ricorda. */
export function volume(quale, v) { if (!(quale in VOLUMI) || !Number.isFinite(v)) return; pref[quale] = limita(v); ricorda(); regolaBus(); }
/** Spegne o riaccende tutti i suoni di questo modulo; senza argomento dice se sono spenti. */
export function muto(si) { if (si !== undefined && spento !== !!si) { spento = !!si; respira(); } return spento; }

/* ---------- dalla battaglia ai suoni (funzioni pure) ---------- */
const COLPI = { taglio: 'colpo_taglio', perforante: 'colpo_punta', contundente: 'colpo_botta' }, GITTATE = { arco_corto: 'arco', balestra: 'balestra' }, DENTI = ['ratto', 'lupo'];
/** Che suono fa un attacco: il gesto e, se va a segno, il colpo. */
export function attacco(e, da) {
  if (da?.tipo === 'melma') return { gesto: null, colpo: 'melma' }; if (DENTI.includes(da?.tipo)) return { gesto: null, colpo: 'morso' };
  const colpo = COLPI[e.tipo]; if (!colpo) return { gesto: null, colpo: 'colpo_magia' }; // il suono dell’incantesimo è già partito
  const arma = e.lontano && (da?.armi || []).find((a) => a in GITTATE); return { gesto: arma ? GITTATE[arma] : 'fendente', colpo };
}
/** Un evento di battaglia → [{nome, forza, fra}]. `mira` ricorda, per bersaglio, il colpo in arrivo. */
export function daBattaglia({ e, da, dopo, passo = 120 }, mira, ambiente = '') {
  const u = (nome, forza = 1, fra = 0) => ({ nome, forza, fra });
  switch (e.t) {
    case 'attacco': { const s = attacco(e, da); mira.set(e.a, s.colpo); return s.gesto ? [u(s.gesto)] : []; }
    case 'danno': { const c = mira.get(e.id) || 'colpo_magia'; return [u(c, limita(.55 + e.n / 22, .55, 1))]; }
    case 'magia': { mira.clear(); return ['cura_ferite', 'parola_guaritrice'].includes(e.magia) ? [] : [u(e.magia)]; }
    case 'cura': return dopo?.t === 'testo' && /beve una pozione/.test(dopo.testo) ? [u('pozione'), u('cura', .6, 900)] : [u('cura')];
    case 'cade': return [u('caduta', 1, 120)];
    case 'muovi': { if (e.come === 'spinta') return [u('caduta', .4)]; if (e.come === 'salto') return [u('passo', .8), u('passo', 1, 300 + 90 * (e.via.length - 1))]; const n = Math.min(6, Math.ceil((e.via.length - 1) / 2)), acqua = /cisterna|conca/.test(ambiente); return Array.from({ length: Math.max(0, n) }, (_, i) => u(acqua && i % 2 ? 'passo_acqua' : 'passo', caso(.62, 1), Math.max(0, i * 2 * passo + caso(-.16, .16) * passo))); }
    case 'rete': return [u('rete')]; case 'salva': return [u('salvo')]; case 'incontro': return [u('iniziativa')]; case 'calma': return [u('calma')]; case 'cosa': return [u('cosa')];
    default: return [];
  }
}
/** Quale variante suonare fra `n`: metà riposa, così nessuna torna subito. Restituisce [indice, quelle che ora riposano]. */
export function variante(n, usate = []) { const libere = []; for (let j = 0; j < n; j++) if (!usate.includes(j)) libere.push(j); const i = libere[Math.floor(Math.random() * libere.length)] ?? 0, riposa = Math.floor(n / 2); return [i, riposa ? [...usate, i].slice(-riposa) : []]; }
/** Un dettaglio sparso, ogni volta a una distanza diversa: `quanto` (0…1) dice fin dove può allontanarsi. Lontano è più piano e più scuro. */
export function distanza(quanto) { if (!quanto) return { forza: caso(.55, 1) }; const d = Math.random() * quanto; return { forza: (1 - .75 * d) * caso(.85, 1), scuro: 6500 * (1 - d) ** 1.3 + 900 }; }
/** Un urto del dado: forza da 0 a 1, contro il bronzo o contro un altro dado. */
export const daUrto = ({ forza, vetro }) => ({ nome: vetro ? 'dado_vetro' : forza > .33 ? 'dado_urto' : 'dado_tocco', forza: .12 + .88 * limita(forza) ** .8, scuro: 1700 + 7500 * limita(forza) });
/** L’ambiente per il fondale e la vista di adesso. */
export function ambienteDi(dati, luogo, vista) { if (vista === 'inizio' || vista === 'nuova') return 'titolo'; if (vista === 'fine') return 'fine'; if (vista === 'battaglia') return /cisterna|conca|corridoio/.test(luogo) ? 'scontro_cisterna' : 'scontro'; return dati.fondali[luogo] || dati.fondali[RIPIEGHI[luogo]] || null; }
const NOTIZIE = { oggetto: 'oggetto', diario: 'pagina', allineamento: 'pagina', livello: 'livello', riposo: 'riposo' };
export const daNotizia = (e) => (e.t === 'fede' ? (e.simbolo === 'spento' || e.prima === 'grazia' ? 'smentita' : 'cura') : NOTIZIE[e.t]) || (e.t === 'opposta' && !e.ok ? 'smentita' : null);

/* ---------- il motore ---------- */
let dati = null, ctx = null, bus = {}, parla = false, ambiente = null, scena = null, brano = null, orologio = 0, turno = null, addio = 0, avviato = false;
const campioni = new Map(), recenti = new Map(), vive = new Set(), ultimi = [], mira = new Map(), ultimeVarianti = new Map(), uscenti = new Set();
const via = (f) => new URL('suoni/' + f, import.meta.url).href, desto = () => !!ctx && !spento && !document.hidden;
/** Il campione decodificato, o null. I fondi pesano: se ne tengono sei. */
function campione(f) {
  let c = campioni.get(f); if (c) { campioni.delete(f); campioni.set(f, c); return c; }
  c = { b: null }; c.p = fetch(via(f), { priority: 'low' }).then((r) => { if (!r.ok) throw new Error(f); return r.arrayBuffer(); }).then((a) => ctx.decodeAudioData(a)).then((b) => (c.b = b)).catch(() => { if (campioni.get(f) === c) campioni.delete(f); return null; }); campioni.set(f, c); // uno non riuscito si richiede la volta dopo
  if (f.startsWith('ambiente/')) { const l = [...campioni.keys()].filter((k) => k.startsWith('ambiente/')); if (l.length > 6) campioni.delete(l[0]); } return c;
}
function regolaBus() { if (!ctx) return; for (const k of Object.keys(VOLUMI)) { bus[k].gain.setTargetAtTime(forza(k), ctx.currentTime, .05); bus['sotto_' + k].gain.setTargetAtTime(!parla ? 1 : k === 'musica' && brano?.m.sempre ? BASSO_BATTAGLIA : BASSO[k], ctx.currentTime, parla ? .12 : .6); } bus.grida.gain.setTargetAtTime(parla ? BASSO_GRIDA : 1, ctx.currentTime, parla ? .12 : .6); }
/** Il primo gesto accende l’audio: prima i browser non lo permettono. */
function accendi() {
  if (ctx || spento || navigator.userActivation?.hasBeenActive === false) return; const C = window.AudioContext || window.webkitAudioContext; if (!C) return; try { ctx = new C({ latencyHint: 'interactive' }); } catch { ctx = null; return; }
  const fine = ctx.createDynamicsCompressor(); fine.threshold.value = -10; fine.knee.value = 8; fine.ratio.value = 6; fine.attack.value = .004; fine.release.value = .2; fine.connect(ctx.destination);
  const veglia = ctx.createConstantSource(); veglia.offset.value = 0; veglia.start(); // muta: senza niente che suona, Chrome lascia fermi i volumi dei canali
  for (const k of Object.keys(VOLUMI)) { const g = (bus[k] = ctx.createGain()), s = (bus['sotto_' + k] = ctx.createGain()); g.gain.value = forza(k); g.connect(s).connect(fine); } bus.grida = ctx.createGain(); bus.grida.connect(bus.ambiente); for (const k of [...Object.keys(VOLUMI), 'grida']) veglia.connect(bus[k]); parla && regolaBus();
  ctx.resume().catch(() => {}); if (dati) prepara(); respira();
}
/** Gli effetti si caricano a poco a poco, nei momenti liberi. */
function prepara() { const l = Object.values(dati.effetti).filter((x) => x.bus !== 'ambiente').flatMap((x) => x.file); let i = 0; const avanti = () => { if (i < l.length) campione(l[i++]).p.then(() => setTimeout(avanti, 15)); }; for (let k = 0; k < 3; k++) avanti(); }
/** Fermo quando la pagina è nascosta o tutto è muto; riprende da dove era. */
function respira() {
  if (!spento && !ctx && navigator.userActivation?.hasBeenActive && avviato) return accendi(); if (!ctx) return; clearTimeout(addio);
  if (desto()) { ctx.resume().catch(() => {}); orologio ||= setInterval(battito, 250); cambiaScena(); return; }
  clearInterval(orologio); orologio = 0; addio = setTimeout(() => { if (!desto()) ctx.suspend().catch(() => {}); }, 30);
}

/**
 * Suona un effetto. Lo stesso suono non parte due volte troppo vicino né oltre il suo numero massimo: con mille creature si sente una mischia, non un muro.
 * Restituisce vero se partirà. Un suono non ancora caricato si salta: in ritardo sarebbe peggio.
 */
export function suona(nome, { forza = 1, fra = 0, pan = 0, scuro = 0, volume: v = 1, ritmo: k = 1 } = {}) {
  const x = dati?.effetti && Object.hasOwn(dati.effetti, nome) ? dati.effetti[nome] : null; if (!x || !desto()) return false; const quando = ctx.currentTime + fra / 1000, chiave = x.gruppo || nome, prima = (recenti.get(chiave) || []).filter((r) => r.fine > ctx.currentTime);
  recenti.set(chiave, prima); if (vive.size >= VOCI || prima.filter((r) => r.nome === nome).length >= (x.max || 3) || prima.length >= 2 * (x.max || 3) || prima.some((r) => Math.abs(r.da - quando) < (x.ogni || 40) / 1000)) return false;
  const [i, usate] = variante(x.file.length, ultimeVarianti.get(nome)), c = campione(x.file[i]); if (!c.b) return false; ultimeVarianti.set(nome, usate);
  const s = ctx.createBufferSource(), g = ctx.createGain(), ritmo = k * (1 + caso(-1, 1) * (x.tono ?? .03)); s.buffer = c.b; s.playbackRate.value = ritmo; g.gain.value = x.volume * forza * v * caso(.9, 1); let u = s; const nodi = [s, g];
  if (scuro) { const f = ctx.createBiquadFilter(); f.type = 'lowpass'; f.frequency.value = scuro; f.Q.value = .4; u = u.connect(f); nodi.push(f); } u = u.connect(g); if (pan) { const p = ctx.createStereoPanner(); p.pan.value = limita(pan, -1, 1); u = u.connect(p); nodi.push(p); } u.connect(bus[x.grida ? 'grida' : x.bus || 'effetti']);
  prima.push({ nome, da: quando, fine: quando + c.b.duration / ritmo }); vive.add(s); s.onended = () => { vive.delete(s); for (const n of nodi) n.disconnect(); }; s.start(quando); ultimi.push(nome); if (ultimi.length > 300) ultimi.splice(0, 100); return true;
}

/* ----- ambiente ----- */
const curva = (su) => Float32Array.from({ length: 33 }, (_, i) => Math.sin(((su ? i : 32 - i) / 32) * Math.PI / 2)), SALE = curva(true), SCENDE = curva(false);
/** Un fondo che non finisce mai: pezzi presi da punti diversi e incrociati, così il giro non si riconosce. */
class Fondo {
  constructor(f, [vol, scuro], uscita) { this.c = campione(f); this.g = ctx.createGain(); this.g.gain.value = vol; this.fine = 0; this.pezzi = new Set(); if (scuro) { this.f = ctx.createBiquadFilter(); this.f.type = 'lowpass'; this.f.frequency.value = scuro; this.f.Q.value = .3; this.g.connect(this.f).connect(uscita); } else this.g.connect(uscita); }
  passo() {
    const b = this.c.b; if (!b || this.chiuso) return; const ora = ctx.currentTime; if (this.fine && ora < this.fine - INCROCIO - .6) return; const da = Math.max(ora + .02, this.fine ? this.fine - INCROCIO : 0), taglio = caso(0, b.duration * .45), dura = b.duration - taglio - .05, s = ctx.createBufferSource(), g = ctx.createGain(); s.buffer = b; s.connect(g).connect(this.g);
    g.gain.value = 0; g.gain.setValueCurveAtTime(SALE, da, INCROCIO); g.gain.setValueCurveAtTime(SCENDE, da + dura - INCROCIO, INCROCIO); s.start(da, taglio); s.stop(da + dura); this.pezzi.add(s); s.onended = () => { this.pezzi.delete(s); s.disconnect(); g.disconnect(); }; this.fine = da + dura;
  }
  chiudi() { this.chiuso = true; for (const s of this.pezzi) s.stop(); this.g.disconnect(); this.f?.disconnect(); }
}
function togliScena(x) { x.g.gain.cancelScheduledValues(ctx.currentTime); x.g.gain.setTargetAtTime(0, ctx.currentTime, PASSAGGIO / 3); x.via = ctx.currentTime + PASSAGGIO * 2; uscenti.add(x); while (uscenti.size > 2) chiudiScena([...uscenti][0]); }
function chiudiScena(x) { uscenti.delete(x); for (const f of x.fondi) f.chiudi(); x.g.disconnect(); }
/** Guarda dove siamo e passa in dissolvenza all’ambiente giusto. */
function cambiaScena() {
  if (!dati) return; ambiente = ambienteDi(dati, document.querySelector('#sfondo')?.dataset.luogo || '', document.body.dataset.vista || ''); if (!desto() || scena?.nome === ambiente) return; if (scena) togliScena(scena); scena = null; const a = ambiente && dati.ambienti[ambiente]; if (!a) return cambiaMusica(null);
  const g = ctx.createGain(); g.gain.value = 0; g.gain.setTargetAtTime(1, ctx.currentTime + .1, PASSAGGIO / 2.5); g.connect(bus.ambiente); scena = { nome: ambiente, g, fondi: Object.entries(a.fondi).filter(([n]) => dati.fondi[n]).map(([n, x]) => new Fondo(dati.fondi[n].file, x, g)), sparsi: a.sparsi.map(([nome, da, fino, vol, lontano = 0]) => ({ nome, da, fino, vol, lontano, quando: ctx.currentTime + caso(da * .3, fino) })) };
  for (const s of a.sparsi) for (const f of dati.effetti[s[0]]?.file || []) campione(f); cambiaMusica(a.musica); if (parla) regolaBus();
}

/* ----- musica: l’introduzione una volta sola, poi il giro; dopo due giri un silenzio, poi si riprende dal giro. In battaglia (`sempre`) gira finché dura ----- */
const GIRI = 2, CALA = 6; // CALA: secondi in cui il brano si spegne prima del silenzio
function cambiaMusica(nome) {
  if (brano?.nome === nome) return; if (brano) smetti(brano); brano = null; const m = nome && dati.musica?.[nome]; if (!m?.file) return; // non tutti i luoghi hanno un brano
  const b = (brano = { nome, m, b: null, s: null, g: null, sentito: false, quando: ctx.currentTime + (m.sempre ? .6 : nome === 'titolo' ? .1 : caso(.6, 1.6)) }); // un brano aperto pesa fino a 60 MB: si tiene solo quello di adesso
  fetch(via(m.file), { priority: 'low' }).then((r) => { if (!r.ok) throw new Error(m.file); return r.arrayBuffer(); }).then((a) => brano === b && ctx.decodeAudioData(a)).then((x) => { b.b = x || null; }).catch(() => { /* senza brano: silenzio */ });
}
function smetti(b) { b.b = null; if (!b.s) return; const ora = ctx.currentTime; b.g.gain.cancelScheduledValues(ora); b.g.gain.setTargetAtTime(0, ora, .7); b.s.stop(ora + 4); b.s = null; }
function avviaBrano() {
  const b = brano, ora = ctx.currentTime, s = ctx.createBufferSource(), g = ctx.createGain(), [da, a] = b.m.giro || [0, b.b.duration], inizio = b.sentito ? da : 0; s.buffer = b.b; s.loop = true; s.loopStart = da; s.loopEnd = a; s.connect(g).connect(bus.musica);
  g.gain.setValueAtTime(0, ora); g.gain.setTargetAtTime(b.m.volume ?? 1, ora, b.sentito ? 1.2 : .3); s.start(ora, inizio); b.sentito = true; b.s = s; b.g = g;
  if (!b.m.sempre) { const fine = ora + a - inizio + (GIRI - 1) * (a - da); g.gain.setTargetAtTime(0, Math.max(ora, fine - CALA), CALA / 5); s.stop(fine); }
  s.onended = () => { s.disconnect(); g.disconnect(); if (b.s === s) { b.s = null; b.quando = ctx.currentTime + caso(45, 100); } };
}
/** Quattro volte al secondo: allunga i fondi, sparge i dettagli, chiude le scene passate, fa ripartire la musica. Il tempo è quello dell’audio: fermo l’audio, si ferma tutto. */
function battito() {
  if (!desto()) return; const ora = ctx.currentTime; for (const x of [...uscenti]) if (ora > x.via) chiudiScena(x); if (brano?.b && !brano.s && ora > brano.quando) avviaBrano(); if (!scena) return; for (const f of scena.fondi) f.passo();
  for (const s of scena.sparsi) if (ora > s.quando) { s.quando = ora + s.da + (s.fino - s.da) * Math.random() ** 1.4; suona(s.nome, { volume: s.vol, pan: caso(-.8, .8), ...distanza(s.lontano) }); }
}

/* ---------- ciò che si ascolta ---------- */
function suEvento({ detail: d }) {
  if (!desto()) return; const { e, da } = d; if (e.t === 'turno') { const mio = da?.lato === 'g' && !da.auto; if (turno && !mio) suona('fine_turno'); else if (mio && !turno) suona('turno_mio'); turno = mio; return; }
  for (const x of daBattaglia(d, mira, ambiente || '')) suona(x.nome, x); if (mira.size > 400) mira.clear();
}
let lancio = { ora: -9 }; // ogni lancio ha un suo carattere: un poco più grave o acuto, più chiaro o scuro
const suUrto = ({ detail: d }) => { const u = daUrto(d), ora = ctx?.currentTime ?? 0; if (ora - lancio.ora > 1.2) lancio = { ritmo: caso(.94, 1.06), luce: caso(.75, 1.1) }; lancio.ora = ora; suona(u.nome, { forza: u.forza, scuro: u.scuro * lancio.luce, ritmo: lancio.ritmo, fra: d.fra || 0, pan: limita((d.posizione?.[0] || 0) / 8, -.6, .6) }); };
const suEsito = ({ detail: d }) => d.quieto || suona(d.numero === 20 ? 'prova_venti' : d.numero === 1 ? 'prova_uno' : d.riuscita ? 'prova_riuscita' : 'prova_fallita');
/** Pochi e lievi: le scelte, le finestre, e un no quando un pulsante è chiuso. */
function suClic(e) { const b = e.target.closest?.('button, summary, input[type=radio], input[type=checkbox]'); if (!b) return; if (b.closest('#dado')) return; suona(b.getAttribute('aria-disabled') === 'true' ? 'no' : 'scelta'); }
function guardaPagina() {
  const o = new MutationObserver((l) => { let luogo = false; for (const m of l) if (m.attributeName === 'open') { const d = m.target; if (d.id === 'finestra' || d.id === 'conferma') suona(d.open ? 'apri' : 'chiudi'); } else luogo = true; if (luogo) { if (document.body.dataset.vista !== 'battaglia') { turno = null; mira.clear(); } cambiaScena(); } });
  o.observe(document.body, { attributes: true, attributeFilter: ['data-vista'] }); const s = document.querySelector('#sfondo'); if (s) o.observe(s, { attributes: true, attributeFilter: ['data-luogo'] }); for (const d of document.querySelectorAll('dialog')) o.observe(d, { attributes: true, attributeFilter: ['open'] });
}
/** I tre volumi, per il pannello «Audio». Effetti e ambiente si fanno sentire mentre si regolano. */
function sezione() {
  const f = document.createElement('fieldset'), titolo = document.createElement('legend'); titolo.textContent = 'Suoni'; f.append(titolo); const cento = (v) => Math.round(v * 100) + '%';
  for (const [k, nome] of Object.entries(NOMI)) {
    const r = document.createElement('label'), s = document.createElement('span'), i = document.createElement('input'), o = document.createElement('output'); r.className = 'voce-cursore'; s.textContent = nome; Object.assign(i, { type: 'range', min: 0, max: 1, step: .05, value: pref[k] }); i.dataset.suoni = k; o.textContent = cento(pref[k]);
    i.addEventListener('input', () => { volume(k, Number(i.value)); o.textContent = cento(pref[k]); }); if (k === 'effetti') i.addEventListener('change', () => suona('oggetto')); r.append(s, i, o); f.append(r);
  } return f;
}
/** Da chiamare una volta, a pagina pronta. `aggancia` è aggiungiAudio di voce.js. */
export async function avvia(aggancia) {
  if (avviato) return; avviato = true; aggancia?.({ sezione, cambia: (acceso) => muto(!acceso), parla: (si) => { if (parla !== si) { parla = si; regolaBus(); } }, azzera: () => { for (const [k, v] of Object.entries(VOLUMI)) volume(k, v); } }); for (const t of ['pointerdown', 'pointerup', 'keydown']) document.addEventListener(t, accendi, { capture: true, passive: true });
  document.addEventListener('gioco:evento', suEvento); document.addEventListener('gioco:notizia', ({ detail: d }) => { const n = daNotizia(d.e); if (n) suona(n); }); document.addEventListener('dado:urto', suUrto); document.addEventListener('dado:esito', suEsito); document.addEventListener('click', suClic, true); document.addEventListener('visibilitychange', respira); guardaPagina(); await carica();
}
/** I dati dei suoni. Nel gioco a sé stante possono arrivare dopo, a partita aperta; fino ad allora l’elenco è vuoto, e un file può cambiare. */
export async function carica() {
  try { const r = await fetch(via('suoni.json'), { cache: 'no-cache' }); if (r.ok) { const d = await r.json(); dati = d.effetti ? d : null; } } catch { /* senza dati: silenzio */ } campioni.clear(); if (dati && ctx) { prepara(); respira(); }
}
/** Per le prove e per chi guarda da fuori. */
export const stato = () => ({ acceso: ctx?.state || null, ambiente, scena: scena?.nome || null, fondi: scena?.fondi.filter((f) => f.pezzi.size).length || 0, uscenti: uscenti.size, vive: vive.size, parla, musica: brano?.nome || null, suona: !!brano?.s && desto(), campioni: [...campioni.values()].filter((c) => c.b).length, ultimi: [...ultimi], bus: Object.fromEntries(Object.entries(bus).map(([k, g]) => [k, g.gain.value])) });
