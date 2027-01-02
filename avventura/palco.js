// Il palcoscenico: figure ritagliate che entrano di lato, stanno in scena fra un blocco e l’altro e ne escono. Sta fuori da #gioco, che si ridisegna a ogni blocco.
import { el, immagine, indirizzo, calmo, volto, iniziale } from './griglia.js';
import { composizione, ALTEZZE, RAZZE, BESTIE, CHI } from './regia.js';
import { OMBRE, RIPIEGHI } from './regia-capitoli.js';

/* ---------- ritaglio ---------- */
/** Il riquadro della figura: estremi, asse del corpo, e se il disegno la taglia in basso o di lato. */
function misura(pieno, w, h) {
  let x0 = w, x1 = 0, y0 = h, y1 = 0, tot = 0, sotto = 0, sx = 0, dx = 0; const colonne = new Int32Array(w);
  for (let i = 0; i < w * h; i++) if (pieno(i)) { const x = i % w, y = (i / w) | 0; tot++; colonne[x]++; if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; if (y > y1) y1 = y; if (y === h - 3) sotto++; if (x === 2) sx++; if (x === w - 3) dx++; }
  let m = 0, asse = x0; while (asse < x1 && (m += colonne[asse]) < tot / 2) asse++; return { x0, y0, x1, y1, asse, tagliata: sotto > (x1 - x0) * .18, lati: [sx > h * .02, dx > h * .02] };
}
/**
 * Toglie il fondo chiaro unito partendo dai bordi e sfuma il contorno di un pixel. `d` sono i pixel RGBA, modificati sul posto.
 * Restituisce il riquadro della figura {x0, y0, x1, y1, asse, tagliata, lati}, oppure null se il fondo non è unito o la zona tolta è assurda.
 */
export function ritaglia(d, w, h) {
  const N = w * h, campioni = []; for (let x = 0; x < w; x += 4) campioni.push(x + w * 2); for (let y = 0; y < h * .8; y += 4) campioni.push(y * w + 2, y * w + w - 3);
  const mediana = (c) => { const l = campioni.map((i) => d[i * 4 + c]).sort((a, b) => a - b); return l[l.length >> 1]; }, F = [mediana(0), mediana(1), mediana(2)];
  const lontano = (i) => { const a = d[i * 4] - F[0], b = d[i * 4 + 1] - F[1], c = d[i * 4 + 2] - F[2]; return a * a + b * b + c * c; };
  if (F[0] + F[1] + F[2] < 480 || campioni.filter((i) => lontano(i) < 900).length < campioni.length * .7) return null; // fondo scuro o disegnato: non è un ritaglio
  const via = new Uint8Array(N), pila = new Int32Array(N); let n = 0, tolti = 0; // 1 = fondo
  const metti = (i, t) => { if (!via[i] && lontano(i) < t) { via[i] = 1; pila[n++] = i; } }, allaga = (t) => { while (n) { const i = pila[--n], x = i % w; tolti++; if (x) metti(i - 1, t); if (x < w - 1) metti(i + 1, t); if (i >= w) metti(i - w, t); if (i < N - w) metti(i + w, t); } };
  for (let x = 0; x < w; x++) { metti(x, 784); } for (let y = 0; y < h; y++) { metti(y * w, 784); metti(y * w + w - 1, 784); } allaga(784);
  // Fondo rimasto chiuso dentro il contorno (fra un braccio e un bastone, nelle maglie di una rete): solo se è proprio quel colore e liscio come il fondo.
  // Una stoffa color crema ci somiglia: in mezzo al busto non si toglie mai.
  const visto = new Uint8Array(N), pezzo = new Int32Array(N);
  for (let s = 0; s < N; s++) {
    if (via[s] || visto[s] || lontano(s) > 60) continue; let k = 0; pezzo[k++] = s; visto[s] = 1; const m = [0, 0, 0]; let X = 0, Y = 0, varia = 0;
    for (let q = 0; q < k; q++) { const i = pezzo[q], x = i % w; X += x; Y += (i / w) | 0; for (let c = 0; c < 3; c++) m[c] += d[i * 4 + c]; for (const j of [x ? i - 1 : i, x < w - 1 ? i + 1 : i, i >= w ? i - w : i, i < N - w ? i + w : i]) if (!visto[j] && !via[j] && lontano(j) < 144) { visto[j] = 1; pezzo[k++] = j; } }
    if (k < (Math.abs(X / k / w - .5) > .2 ? 24 : N * .00025)) continue; for (let c = 0; c < 3; c++) m[c] /= k; for (let q = 0; q < k; q++) for (let c = 0; c < 3; c++) varia += (d[pezzo[q] * 4 + c] - m[c]) ** 2;
    const scarto = m.reduce((t, v, c) => t + (v - F[c]) ** 2, 0), busto = Math.abs(X / k / w - .5) < .1 && Y / k / h < .62; if (scarto > 18 || varia / k > 14 || busto) continue; for (let q = 0; q < k; q++) via[pezzo[q]] = 1; tolti += k;
  }
  // macchie staccate dalla figura
  visto.fill(0); const isole = []; for (let s = 0; s < N; s++) { if (via[s] || visto[s]) continue; let k = 0; pezzo[k++] = s; visto[s] = 1; for (let q = 0; q < k; q++) { const i = pezzo[q], x = i % w; for (const j of [x ? i - 1 : i, x < w - 1 ? i + 1 : i, i >= w ? i - w : i, i < N - w ? i + w : i]) if (!visto[j] && !via[j]) { visto[j] = 1; pezzo[k++] = j; } } isole.push(pezzo.slice(0, k)); }
  const grande = Math.max(0, ...isole.map((l) => l.length)); for (const l of isole) if (l.length < grande * .01) { for (const i of l) via[i] = 1; tolti += l.length; }
  if (tolti < N * .12 || tolti > N * .93) return null;
  const m = misura((i) => !via[i], w, h); if (N - tolti < (m.x1 - m.x0 + 1) * (m.y1 - m.y0 + 1) * .22) return null; // resta un ricamo: il fondo si è mangiato la figura
  // contorno: dove il colore è un misto di fondo e di tratto scuro, si toglie la parte di fondo
  const scuro = Math.sqrt((F[0] - 25) ** 2 + (F[1] - 20) ** 2 + (F[2] - 18) ** 2);
  for (let i = 0; i < N; i++) {
    if (via[i]) { d[i * 4 + 3] = 0; continue; } const x = i % w, y = (i / w) | 0; let bordo = false; for (let b = -2; b <= 2 && !bordo; b++) for (let a = -2; a <= 2; a++) { const p = x + a, q = y + b; if (Math.abs(a) + Math.abs(b) < 3 && p >= 0 && q >= 0 && p < w && q < h && via[q * w + p]) { bordo = true; break; } }
    if (!bordo) continue; const k = Math.min(1, Math.sqrt(lontano(i)) / (scuro * .8)); d[i * 4 + 3] = Math.round(k * 255); if (k < 1 && k > .05) for (let c = 0; c < 3; c++) d[i * 4 + c] = Math.max(0, Math.min(255, (d[i * 4 + c] - (1 - k) * F[c]) / k));
  }
  return m;
}
const LATO_MASSIMO = 1024, pronte = new Map();
/** L’immagine ritagliata, una volta sola per file: {url, w, h, x0, y0, x1, y1, asse, tagliata, lati}. Senza ritaglio resta {url, w, h, intera: true}, da incorniciare; null se il file non c’è. */
function prepara(file) {
  if (!pronte.has(file)) pronte.set(file, (async () => {
    const i = await immagine(file).p; if (!i) { pronte.delete(file); return null; } const k = Math.min(1, LATO_MASSIMO / Math.max(i.naturalWidth, i.naturalHeight)), w = Math.round(i.naturalWidth * k), h = Math.round(i.naturalHeight * k), grezza = { url: i.src, w, h, intera: true };
    try {
      const t = document.createElement('canvas'); t.width = w; t.height = h; const g = t.getContext('2d', { willReadFrequently: true }); g.drawImage(i, 0, 0, w, h); const q = g.getImageData(0, 0, w, h); let vuoti = 0; for (let k = 3; k < q.data.length; k += 4) if (q.data[k] < 16) vuoti++;
      if (vuoti > w * h * .1) return { url: i.src, w, h, ...misura((k) => q.data[k * 4 + 3] > 60, w, h) }; // sagoma già trasparente
      const r = ritaglia(q.data, w, h); if (!r) return grezza;
      g.putImageData(q, 0, 0); const b = await new Promise((ok) => t.toBlob(ok)); if (!b) return grezza; const url = URL.createObjectURL(b), v = new Image(); v.src = url; await v.decode(); return { url, w, h, ...r };
    } catch { return grezza; }
  })());
  return pronte.get(file);
}
/** I disegni che ci sono davvero (img/elenco.json, scritto da prove/regia.mjs): così non si chiede mai un file che manca. */
let elenco = null; const disegni = fetch('./img/elenco.json').then((r) => (r.ok ? r.json() : [])).catch(() => []).then((l) => { elenco = new Set(l); });

/* ---------- la scena ---------- */
const BUIO = ['sera', 'riva', 'tavolata', 'cisterna', 'conca', 'nove', 'banchi', 'tavolo', 'ponte', 'rotaie', 'paratoia', 'camino', 'collina', 'campo_notte', 'pozzo_stelle']; // qui anche le figure prendono meno luce
const TAGLIO = .45, VITA = .52, VISO = .1, ENTRA = 350, ESCE = 180, FONDALE = 300; // il riquadro del testo copre le figure fin qui: 0.45 dell’altezza di un adulto. Le figure della creazione sono intere: se ne mostra la parte sopra la VITA, come gli altri. VISO è mezza testa, orecchie comprese
/** Dove stanno i centri, in frazioni della larghezza del riquadro del testo: a sinistra il protagonista, a destra gli altri nell’ordine in cui sono entrati. */
const POSTI = [[], [.8], [.62, .87], [.47, .68, .89]], SINISTRA = [[], [.36], [.3, .46]];
const TELEFONO = matchMedia('(max-width:700px),(max-height:500px)'); // come in palco.css
const S = { palco: null, figure: new Map(), guardata: null, occhio: null, giro: 0, visita: null, testo: null, passaggio: null, subito: false };
const pausa = (ms) => new Promise((ok) => setTimeout(ok, ms)), carta = () => document.querySelector('.scena .carta');
function monta() {
  if (S.palco) return; S.palco = el('div', { id: 'palcoscenico', 'aria-hidden': 'true' }); document.querySelector('#gioco').before(S.palco);
  S.occhio = new ResizeObserver(() => disponi()); addEventListener('resize', () => disponi());
}
/** Il file di un disegno: la sagoma già trasparente se c’è, se no l’immagine intera (il fondo si toglie qui), oppure un ritratto dello Studio. */
const trova = (n) => (!n ? null : /^\/(file|aspetto)\//.test(n) ? indirizzo(n) : [`sagome/${n}.avif`, `${n}.avif`].find((x) => elenco.has(x)) || null);
/** Che cosa mostra una figura: `file` è l’espressione, se c’è; `base` dà le misure, perché le espressioni hanno la stessa inquadratura. Un ritratto del giocatore può avere `espressioni`: {sorriso: '/file/…', …}. */
function aspetto(f, eroe) { const n = f.id === 'io' ? volto(eroe) : f.img || f.id; if (f.id !== 'io' && OMBRE[n] && !trova(n)) return { base: trova(OMBRE[n]), file: null, ombra: true }; return { base: trova(n), file: f.e === 'neutro' || !n ? null : trova(/^\/(file|aspetto)\//.test(n) ? eroe.espressioni?.[f.e] : `${n}-${f.e}`) }; }
const statura = (f, eroe) => (f.id !== 'io' ? ALTEZZE[f.id] || 1 : eroe.ritratto === undefined && ALTEZZE[eroe.id] ? ALTEZZE[eroe.id] : RAZZE[eroe.chiavi?.razza || String(eroe.razza || '').toLowerCase()] || 1);
/** Che cosa ci vuole per la vista di adesso, col blocco aperto (oltre l’ultimo, in un confronto, c’è la dichiarazione). */
function piano({ vista: v, st, scena }, blocco) {
  const eroe = v.gruppo.find((p) => p.id === st.protagonista) || {}, letti = v.blocchi.slice(0, blocco + 1), conf = v.tipo === 'confronto' && blocco >= v.blocchi.length ? [v.confronto] : [], visita = visitaDi(st);
  // Finché si legge una risposta il nodo è ancora quello di prima: sul palco c’è chi c’era alla fine del suo testo.
  if (S.visita !== visita || !S.testo) { S.visita = visita; S.testo = scena || v.blocchi; }
  const base = scena ? S.testo : [], c = { protagonista: st.protagonista, io: { nome: eroe.nome, img: st.proprio ? eroe.ritratto : st.protagonista }, prima: st.percorso.at(-2), classe: eroe.chiavi?.classe || { sera: 'paladino', fenwald: 'mago', pizzik: 'ladro', kaelos: 'warlock' }[st.protagonista], var: (n) => st.variabili[n], gruppo: v.gruppo.filter((p) => p.pf > 0) };
  const l = composizione(v.nodo, [...base, ...letti, ...conf], c); return { l, eroe, v, base, c, fondale: (!v.strada && veduta(l.fondale)) || veduta(v.luogo) || v.luogo };
}
/** Il fondale, se c’è; se no quello che ne fa le veci. */
const veduta = (l) => [l, RIPIEGHI[l]].find((x) => x && elenco.has(x + '.jpg'));
/** Il fondale di ogni blocco: dove cambia, il testo volta pagina. */
export const fondali = (q) => q.vista.blocchi.map((_, k) => piano(q, k).fondale);
const visitaDi = (st) => `${st.id}/${st.percorso.length}`;
/** Aggiorna palco e fondale dopo un cambio di blocco nella stessa scena. `q` è il quadro del ponte. */
export async function mostra(q, blocco) {
  if (S.passaggio || S.cambio === S.giro) return; monta(); const giro = ++S.giro; // mentre si prepara una scena nuova la voce di quella vecchia non deve fermarla
  await disegni; if (giro !== S.giro) return;
  const p = piano(q, blocco); sfondo(p.fondale); applica(p.l, p.eroe); prenota(p);
}
/**
 * Porta in scena una vista nuova. `disegna` rifà titolo e riquadro. Se si cambia scena: il testo sfuma e chi non serve esce, cambia il fondale, entra chi arriva, compare il testo nuovo.
 * La cornice del riquadro resta: senza, le figure si vedrebbero tagliate di netto a mezz’aria.
 * Spazio o un clic nel frattempo portano subito alla fine. Nella stessa scena, senza animazioni o riprendendo una partita si va dritti.
 */
export async function cambia(q, disegna, animata) {
  monta(); const giro = (S.cambio = ++S.giro), stessa = S.visita === visitaDi(q.st), ancora = () => giro === S.giro; await disegni; if (!ancora()) return; const p = piano(q, 0), serve = p.l.figure.flatMap((f) => { const a = aspetto(f, p.eroe); return [a.base, a.file]; }).filter(Boolean);
  if (stessa || !animata || calmo()) { S.cambio = null; S.subito = !animata; disegna(); return; }
  await Promise.race([Promise.all([immagine(p.fondale + '.jpg').p.then((i) => i?.decode().catch(() => {})), ...serve.map(prepara)]), pausa(1500)]); if (!ancora()) return;
  let salta; const saltato = new Promise((ok) => { salta = ok; }), aspetta = (ms) => (S.passaggio.svelto ? null : Promise.race([pausa(ms), saltato])), fine = () => { S.passaggio.svelto = true; for (const a of document.getAnimations()) if (a.effect?.target?.closest?.('#palcoscenico,#sfondo,.scena')) try { a.finish(); } catch { /* animazione senza fine */ } salta(); };
  const suTasto = (e) => { if (!/^( |Enter|[1-9])$/.test(e.key) || document.querySelector('dialog[open]')) return; e.preventDefault(); e.stopPropagation(); if (!e.repeat) fine(); }, suClic = (e) => { if (!e.target.closest?.('#gioco')) return; e.preventDefault(); e.stopPropagation(); fine(); };
  S.passaggio = { svelto: false }; S.cambio = null; document.body.dataset.passaggio = '1'; addEventListener('keydown', suTasto, true); addEventListener('click', suClic, true);
  try {
    const vecchia = carta(), piazza = !!vecchia?.closest('.esplora'), sfuma = (c, da, a, ms) => { if (!S.passaggio.svelto) for (const e of c?.children || []) e.animate([{ opacity: da }, { opacity: a }], { duration: ms, easing: 'ease-out', fill: 'both' }); };
    if (vecchia) sfuma(vecchia, 1, 0, ESCE); else { disegna(); sfuma(carta(), 0, 0, 1); } // dal menu o da uno scontro non c’è un riquadro da togliere
    const restano = new Set(p.l.figure.map((f) => f.k)); for (const x of S.figure.values()) if (!restano.has(x.k)) esci(x); else x.e.classList.remove('luce', 'ombra'); if (S.figure.size || vecchia) await aspetta(ESCE); if (!ancora()) return;
    if (sfondo(p.fondale, p.v.nodo === 'mercato' ? -1 : 1)) await aspetta(FONDALE); if (!ancora()) return;
    if (piazza) { disegna(); sfuma(carta(), 0, 0, 1); } // la piazza ha un riquadro più basso: le figure si misurano su quello nuovo
    const arriva = p.l.figure.some((f) => !S.figure.has(f.k)); applica(p.l, p.eroe); if (arriva) await aspetta(ENTRA * .5); if (!ancora()) return;
    if (vecchia && !piazza) disegna(); for (const e of carta()?.children || []) for (const a of e.getAnimations()) a.cancel(); sfuma(carta(), 0, 1, 180); disponi(); await aspetta(180); prenota(p);
  } finally { if (ancora()) { S.passaggio = null; delete document.body.dataset.passaggio; } removeEventListener('keydown', suTasto, true); removeEventListener('click', suClic, true); }
}

/* ---------- il fondale ---------- */
let sopraStrato = 0;
/** Cambia lo sfondo con una dissolvenza sola, scivolando appena nel verso in cui si va. Restituisce falso se è già quello. */
export function sfondo(luogo, verso = 0) {
  if (RIPIEGHI[luogo]) { if (!elenco) { disegni.then(() => sfondo(luogo, verso)); return true; } luogo = veduta(luogo); }
  const s = document.querySelector('#sfondo'), nome = luogo || ''; if (s.dataset.luogo === nome) return false; s.dataset.luogo = nome; const strati = s.children, metti = (u) => {
    if (s.dataset.luogo !== nome) return; const giu = strati[sopraStrato]; sopraStrato ^= 1; const su = strati[sopraStrato]; for (const x of strati) for (const a of x.getAnimations()) a.cancel(); su.style.backgroundImage = u; su.style.zIndex = 1; giu.style.zIndex = 0; su.classList.add('su'); const via = () => { if (strati[sopraStrato] === su) giu.classList.remove('su'); };
    if (calmo() || S.passaggio?.svelto) return via(); su.animate([{ opacity: 0, transform: `translateX(${verso * 2.5}%) scale(1.05)` }, { opacity: 1, transform: `translateX(${verso * .4}%) scale(1.05)`, offset: .8 }, { opacity: 1, transform: 'none' }], { duration: FONDALE, easing: 'cubic-bezier(.6,0,.4,1)' }).finished.then(via, () => {});
  };
  if (!luogo) { metti('none'); return true; } const v = immagine(luogo + '.jpg', true); if (v.img) metti(`url("./img/${luogo}.jpg")`); else v.p.then((i) => metti(i ? `url("./img/${luogo}.jpg")` : 'none'));
  S.palco && (S.palco.dataset.luce = BUIO.includes(luogo) ? 'buio' : 'giorno'); return true;
}

/* ---------- le figure ---------- */
/** Prepara in anticipo chi entrerà nei blocchi seguenti, così non arriva in ritardo. */
function prenota({ v, base, c, eroe }) { for (const f of composizione(v.nodo, [...base, ...v.blocchi], c).figure) { const a = aspetto(f, eroe); for (const x of [a.base, a.file]) if (x) prepara(x); } }
function applica(l, eroe) {
  const vive = new Set(); let n = 0;
  for (const f of l.figure) {
    const a = aspetto(f, eroe); if (!a.base && !CHI[f.nome] && f.id !== 'io' && f.k !== l.parla) continue; vive.add(f.k); let x = S.figure.get(f.k);
    if (!x) { x = { k: f.k, e: el('div', { class: 'figura', 'data-id': f.k }, el('div', { class: 'passo' })), misure: null, file: undefined, nuova: true, subito: S.subito }; S.figure.set(f.k, x); }
    x.uscita?.cancel(); x.uscita = null; x.via = false; x.f = f; x.statura = statura(f, eroe); x.e.classList.toggle('luce', l.parla === f.k); x.e.classList.toggle('ombra', !!l.parla && l.parla !== f.k);
    x.e.classList.toggle('prestata', !!a.ombra); x.ordine = n++; x.base = a.base; vesti(x, a);
  }
  for (const x of S.figure.values()) if (!vive.has(x.k) && !x.via) esci(x);
  disponi(); S.subito = false;
}
/** Dà a una figura il suo disegno: la prima volta entra in scena, poi cambia espressione con una dissolvenza sul posto. */
async function vesti(x, { base, file }) {
  const vuole = file || base || ''; if (x.vuole === vuole) return; x.vuole = vuole; const m = base && (await prepara(base)), v = file ? await prepara(file) : m; if (x.vuole !== vuole || S.figure.get(x.k) !== x) return;
  const passo = x.e.firstChild, mostrata = v && m && !v.intera && Math.abs(v.w / v.h - m.w / m.h) < .02 ? v : m; x.misure = m && !m.intera ? m : null; x.e.dataset.aspetto = (mostrata === v && file) || base || ''; x.e.classList.toggle('riquadro', !x.misure);
  if (!x.misure) passo.replaceChildren(m ? el('div', { class: 'cornice', style: `background-image:url("${m.url}")` }) : el('div', { class: 'cornice faccia' }, iniziale(x.f.nome)));
  else {
    const [sx, dx] = mostrata.lati, sfuma = sx || dx ? `mask-image:linear-gradient(90deg,${sx ? '#0000,#000 14%' : '#000'},${dx ? '#000 86%,#0000' : '#000'})` : null; // un lato tagliato dal disegno sfuma
    const i = el('img', { src: mostrata.url, alt: '', draggable: 'false', class: x.f.copia ? 'specchio' : null, style: sfuma }), prima = [...passo.children]; passo.append(i);
    if (prima.length && !calmo()) { i.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 240, easing: 'ease-out' }).finished.catch(() => {}).then(() => { for (const p of prima) p.remove(); }); passo.animate([{ translate: '0 0' }, { translate: '0 -5px' }, { translate: '0 0' }], { duration: 300, easing: 'ease-in-out' }); } else for (const p of prima) p.remove();
  }
  if (x.nuova && !x.via) { x.nuova = false; S.palco.append(x.e); disponi(); if (!x.subito && !calmo() && !S.passaggio?.svelto) { cammina(x, ENTRA); x.e.animate([{ translate: `${fuori(x)}px 0` }, { translate: '0 0' }], { duration: ENTRA, easing: 'cubic-bezier(.2,.7,.3,1)' }); } }
}
function esci(x) {
  if (x.via) return; x.via = true; const via = () => { x.e.remove(); if (S.figure.get(x.k) === x) S.figure.delete(x.k); }; if (x.nuova || calmo() || S.passaggio?.svelto) return via();
  cammina(x, ESCE); x.uscita = x.e.animate([{ translate: '0 0' }, { translate: `${fuori(x)}px 0` }], { duration: ESCE, easing: 'ease-in', fill: 'forwards' }); x.uscita.finished.then(via, () => {});
}
/** Quanto manca a essere fuori scena, dal proprio lato. */
const fuori = (x) => (x.f.lato === 'sinistra' ? -x.posto - x.largo - 40 : S.palco.clientWidth - x.posto + 40);
/** Un accenno di passo. */
const cammina = (x, ms) => x.e.firstChild.animate([{ transform: 'none' }, { transform: 'translateY(-7px) rotate(.7deg)' }, { transform: 'none' }, { transform: 'translateY(-6px) rotate(-.7deg)' }, { transform: 'none' }], { duration: ms, easing: 'linear' });
/** Misure e posti di tutte le figure. Il riquadro del testo è sempre alto uguale, quindi cambiano solo con la finestra. */
function disponi() {
  const c = carta(); if (!c || !S.palco) return; if (S.guardata !== c) { S.occhio.disconnect(); S.occhio.observe(c); S.guardata = c; }
  const r = c.getBoundingClientRect(), su = document.querySelector('#gioco').getBoundingClientRect().top, spazio = r.top - su; if (!r.width) return;
  S.palco.style.top = su + 'px'; S.palco.style.height = spazio + 3 + 'px'; S.palco.classList.toggle('fermo', calmo());
  const visibile = spazio * .94, intera = visibile / (1.04 - TAGLIO), vive = [...S.figure.values()].filter((x) => !x.via && !x.nuova).sort((a, b) => a.ordine - b.ordine), grandi = vive.filter((x) => !BESTIE.includes(x.f.id));
  const destra = grandi.filter((x) => x.k !== 'io' && x.f.lato !== 'sinistra'), sinistra = grandi.filter((x) => x.k !== 'io' && x.f.lato === 'sinistra'), centro = (x) => (x.k === 'io' ? .13 : x.f.id === 'mulo' ? .56 : BESTIE.includes(x.f.id) ? (x.f.lato === 'sinistra' ? .3 : destra.length > 2 ? .33 : .45) : destra.includes(x) ? POSTI[destra.length][destra.indexOf(x)] : SINISTRA[sinistra.length][sinistra.indexOf(x)]);
  // una bestiola si mette per ultima, nello spazio rimasto fra chi sta a sinistra e chi sta a destra; se non basta, nel mezzo
  const minuta = (x) => BESTIE.includes(x.f.id) && x.f.id !== 'mulo', libero = [-Infinity, Infinity]; vive.sort((x, y) => minuta(x) - minuta(y));
  const misura = (x, H) => {
    const m = x.misure, bestia = BESTIE.includes(x.f.id), piccola = minuta(x); let w, h, sotto, asse, sx, dx;
    if (m) {
      // una mezza figura arriva solo fino alla vita: si ingrandisce quanto basta perché il taglio resti dietro il riquadro
      const busto = /\/aspetto\//.test(x.base || ''), alto = piccola ? x.statura * H : m.tagliata || busto ? Math.max((x.statura - TAGLIO) * H * 1.06, x.statura * H * .5) : x.statura * H, s = alto / ((m.y1 - m.y0 + 1) * (busto ? VITA : 1)); w = m.w * s; h = m.h * s; sotto = piccola ? (m.y1 + 1) * s - h - 5 : (x.statura - TAGLIO) * H + m.y0 * s - h; [asse, sx, dx] = x.f.copia ? [m.w - m.asse, m.w - m.x1, m.w - m.x0] : [m.asse, m.x0, m.x1]; asse *= s; sx *= s; dx *= s;
    } else { h = Math.min(visibile * .8, H * .5); w = h * 5 / 6; sotto = 0; asse = w / 2; sx = 0; dx = w; }
    return { w, h, sotto, asse, sx, dx, bestia, piccola };
  };
  // sul telefono nessuno copre il viso di un altro: da sinistra a destra ci si scosta e, se non basta, si rimpiccioliscono tutti insieme
  const fila = grandi.map((x) => ({ x, c: centro(x) * r.width })).sort((a, b) => a.c - b.c), orlo = Math.min(8, r.width * .01), assi = new Map(); let H = intera;
  for (let k = 1; TELEFONO.matches && fila.length > 1; k -= .04) {
    H = intera * k; const viso = H * VISO, l = fila.map(({ x, c }) => ({ x, c, ...misura(x, H) })), passo = (a, b) => viso + Math.max(b.asse - b.sx, a.dx - a.asse), massimi = [];
    for (let i = l.length - 1; i >= 0; i--) massimi[i] = Math.min(r.width - orlo - l[i].dx + l[i].asse, i + 1 < l.length ? massimi[i + 1] - passo(l[i], l[i + 1]) : Infinity);
    const primo = orlo + l[0].asse - l[0].sx; if (massimi[0] < primo && k > .66) continue;
    l.forEach((f, i) => assi.set(f.x, Math.max(i ? assi.get(l[i - 1].x) + passo(l[i - 1], f) : primo, Math.min(massimi[i], f.c)))); break;
  }
  for (const x of vive) {
    const { w, h, sotto, asse, sx, dx, bestia, piccola } = misura(x, H), st = x.f.id !== 'io' && !bestia && !x.e.classList.contains('luce') ? .97 : 1;
    x.largo = dx; let meta = assi.get(x) ?? centro(x) * r.width; if (piccola && x.f.lato !== 'sinistra') { const da = libero[0] + asse - sx, al = libero[1] - dx + asse; meta = da > al ? (da + al) / 2 : Math.max(da, Math.min(al, meta)); }
    const a = r.left + orlo - sx, b = r.right - orlo - dx, posto = Math.max(a, Math.min(Math.max(a, b), r.left + meta - asse)), q = x.e.style; if (grandi.includes(x)) { if (destra.includes(x)) libero[1] = Math.min(libero[1], posto + sx - r.left); else libero[0] = Math.max(libero[0], posto + dx - r.left); }
    q.width = w + 'px'; q.height = h + 'px'; q.bottom = sotto + 'px'; q.transformOrigin = `${asse}px ${h + sotto}px`; q.setProperty('--k', st); q.zIndex = piccola ? 6 : x.e.classList.contains('luce') ? 5 : x.f.id === 'mulo' ? 1 : x.k === 'io' ? 4 : 2;
    const prima = x.posto === undefined; if (prima) x.e.classList.add('subito'); x.posto = posto; q.setProperty('--x', posto + 'px'); if (prima) { x.e.offsetWidth; x.e.classList.remove('subito'); } // il primo posto si prende senza scivolarci
  }
}
/** Chiude il palco: fuori dalle scene, o cambiando partita. */
export function svuota() { S.giro++; S.visita = S.testo = S.passaggio = null; delete document.body.dataset.passaggio; for (const x of S.figure.values()) x.e.remove(); S.figure.clear(); }

/* ---------- il riquadro del testo ---------- */
/** La parte che scorre: testo e scelte. Sotto, quando non ci sta tutto, un pulsante dice quanto manca. */
export function scorrevole(testo, scelte) {
  const zona = el('div', { class: 'scorre' }, testo, scelte), altro = el('button', { type: 'button', class: 'altro-sotto', tabindex: '-1', 'aria-hidden': 'true', hidden: true, onclick: () => scorri(zona, zona.clientHeight * .8) });
  const guarda = () => {
    const resta = zona.scrollHeight - zona.clientHeight - zona.scrollTop > 6, orlo = zona.getBoundingClientRect().bottom - 14, n = resta ? [...zona.querySelectorAll('.scelta')].filter((e) => e.getBoundingClientRect().bottom > orlo + 10).length : 0;
    zona.classList.toggle('resta', resta); altro.hidden = !resta; const t = n > 1 ? `altre ${n} scelte ↓` : n ? 'un’altra scelta ↓' : 'continua sotto ↓'; if (altro.textContent !== t) altro.textContent = t;
  };
  zona.addEventListener('scroll', guarda, { passive: true }); new ResizeObserver(guarda).observe(zona); if (scelte) new ResizeObserver(guarda).observe(scelte); return el('div', { class: 'zona' }, zona, altro);
}
const scorri = (z, y) => z.scrollBy({ top: y, behavior: calmo() ? 'auto' : 'smooth' });
// Rotella e tasti scorrono il riquadro anche senza averci cliccato dentro.
const daScorrere = () => (document.querySelector('dialog[open]') ? null : document.querySelector('.scena .scorre'));
addEventListener('wheel', (e) => { const z = daScorrere(); if (z && e.target.closest?.('#gioco') && !z.contains(e.target)) z.scrollTop += e.deltaMode ? e.deltaY * 24 : e.deltaY; }, { passive: true });
addEventListener('keydown', (e) => {
  if (e.ctrlKey || e.altKey || e.metaKey || /^(INPUT|SELECT|TEXTAREA)$/.test(e.target.tagName)) return; const z = daScorrere(); if (!z) return; const y = { ArrowDown: 60, ArrowUp: -60, PageDown: z.clientHeight * .85, PageUp: -z.clientHeight * .85 }[e.key]; if (!y) return; e.preventDefault(); scorri(z, y);
});
