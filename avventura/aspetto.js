// L’aspetto del personaggio: scelte, colori permessi, indirizzo e pannello. Che cosa si può scegliere sta in img/aspetto/catalogo.json, i pezzi in indice.json, i segni in segni/indice.json; il disegno in aspetto-motore.js.
// Un aspetto è un oggetto piatto, {v:1, id: valore…}, con le sole voci diverse dalla partenza: parole, colori «#rrggbb», numeri da -100 a 100 e `segni: [{id, posto?, lato?, c1?, c2?}]`.
import { attorno, dentro, distanza, nomeColore, oklch, daOklch, punto, riporta, trova } from './aspetto-colori.js';
import { EMBLEMI, GRANDEZZE } from './aspetto-emblemi.js';
import { CARTELLA, coloriDi, componi, memoria, petto, prepara } from './aspetto-motore.js';
export { EMBLEMI, GRANDEZZE };
const dati = (f) => fetch(CARTELLA + f).then((r) => { if (!r.ok) throw new Error('Mancano le immagini dell’aspetto.'); return r.json(); }), [C, I, S, N] = await Promise.all([dati('catalogo.json'), dati('indice.json'), dati('segni/indice.json').catch(() => ({})), dati('neutro.json').catch(() => null)]); // senza catalogo il modulo non si carica, e chi lo importa ne fa a meno
const VOCI = Object.fromEntries(C.voci.map((v) => [v.id, v])), ha = Object.hasOwn, ESADECIMALE = /^#[0-9a-f]{6}$/, stretto = (v, a, b) => Math.max(a, Math.min(b, v));
/** Sotto questa distanza (OKLab) una stoffa sembrerebbe pelle. */
export const VICINO = .085;

/* ---------- chi è ---------- */
/** La divinità di chi non ne ha; le altre sono quelle che hanno un simbolo in img/aspetto/divinita/. */
const DIVINITA = 'sole', divinitaDi = (c) => (/^[a-z_]+$/.test(c.divinita || '') ? c.divinita : DIVINITA);
/** Lo stile dell’emblema sul tabarro; chi non l’ha scelto, o ne ha uno che non si conosce, ha il primo. */
const emblemaDi = (c) => (EMBLEMI.some(([k]) => k === c.emblema) ? c.emblema : EMBLEMI[0][0]), grandezzaDi = (c) => (Number.isFinite(c.grandezza) ? stretto(Math.round(c.grandezza), GRANDEZZE.da, GRANDEZZE.a) : GRANDEZZE.normale);
/** 'm', 'f' o 'n'. Il corpo neutro non ha disegni suoi: usa il corpo e la testa detti in neutro.json, portati a metà strada fra le due figure. */
const corpoDi = (c) => { const k = c.genere === 'm' || c.genere === 'f' ? c.genere : c.corpo || 'n'; return k === 'm' || (k === 'n' && N) ? k : 'f'; }, disegnoDi = (c) => (corpoDi(c) === 'n' ? N.corpo : corpoDi(c)), testaDi = (c) => (corpoDi(c) === 'n' ? N.testa : corpoDi(c)), razzaDi = (c) => (ha(C.pelli, c.razza) || c.razza === 'dragonide' ? c.razza : 'umano'), vale = (x, c) => (!x.razze || x.razze === 'tutte' || x.razze.includes(razzaDi(c))) && !x.tranne?.includes(razzaDi(c)) && (!x.corpi || x.corpi.includes(corpoDi(c)));
/** La base disegnata per questa razza; se non c’è ancora, quella umana dello stesso corpo. */
const baseDi = (c) => { const k = `${razzaDi(c)}-${disegnoDi(c)}`; return I.basi[k] ? k : `umano-${disegnoDi(c)}`; };
/** Sul corpo neutro questi si scelgono sempre fra i pezzi: quelli della figura sarebbero di un uomo o di una donna. */
const LINEAMENTI = ['naso', 'bocca', 'sguardo', 'ciglia'];
/** Le voci che questo personaggio può cambiare. */
const vociDi = (c) => C.voci.filter((v) => vale(v, c) && (!v.pezzo || v.pezzo === 'capelli' || opzioni(v, c).length > 1));
/** Le scelte di una voce: quelle del catalogo e i pezzi disegnati, [[id, {nome, …}]]. */
function opzioni(v, c) {
  if (v.id === 'abito') return [['classe', { nome: c.classe && abitoC(c.classe, c) ? 'Della classe' : 'Suggerito' }], ['comune', { nome: 'Comune' }], ...[...new Set(Object.keys(I.abiti).map((k) => k.split('-')[0]))].filter((k) => abitoC(k, c)).map((k) => [k, { nome: v.nomi?.[k] || k[0].toUpperCase() + k.slice(1) }])];
  const l = Object.entries(v.voci || {}).filter(([k, x]) => vale(x, c) && !(corpoDi(c) === 'n' && LINEAMENTI.includes(v.pezzo) && /^propri[aoe]$/.test(k))); if (v.pezzo) l.push(...Object.entries(I.pezzi[v.pezzo] || {}).filter(([, x]) => vale(x, c)).sort(([, a], [, b]) => (a.ordine ?? 50) - (b.ordine ?? 50))); return l;
}
const abitoC = (k, c) => !!(I.abiti[`${k}-${baseDi(c)}`] || I.abiti[`${k}-${disegnoDi(c)}`]);
/** I segni permessi, [[id, dati]]. */
const segniDi = (c) => Object.entries(S).filter(([k, d]) => vale(d, c) && !C.segni.esclusi.includes(k) && !C.segni.famiglie_escluse.includes(d.famiglia) && !(razzaDi(c) === 'dragonide' && d.spazio !== 'figura')); // il dragonide non ha ancora punti suoi per i pezzi del viso umano

/* ---------- colori ---------- */
const nota = new Map(), unaVolta = (k, f) => { if (!nota.has(k)) nota.set(k, f()); return nota.get(k); };
/** Le zone OKLCH permesse per una parte: 'pelle' dipende da razza e sottorazza, il resto vale per tutti. */
export const spettro = (quale, c) => (quale !== 'pelle' ? C.spettri[quale] : unaVolta('s' + razzaDi(c) + c.sottorazza, () => { if (razzaDi(c) === 'dragonide') return attorno(...(C.squame[c.sottorazza] || C.squame.rosso)); const p = C.permessi.pelle[razzaDi(c)]; return [...new Set(ha(p, c.sottorazza) ? p[c.sottorazza] : Object.values(p).flat())].flatMap((z) => C.spettri[z]); }));
/** I colori pronti di una parte: {id: [nome, colore]}. Per la pelle sono quelli della sottorazza. */
export function pronti(quale, c) {
  if (quale === 'pelle' && razzaDi(c) === 'dragonide') { const [a, b] = C.squame[c.sottorazza] || C.squame.rosso; return { chiara: ['Squame chiare', a], scura: ['Squame scure', b] }; }
  if (quale === 'pelle') { const di = C.pelli[razzaDi(c)], l = ha(di, c.sottorazza) ? di[c.sottorazza] : [...new Set(Object.values(di).flat())]; return Object.fromEntries(l.map((k) => [k, C.pronti.pelle[k]])); }
  return Object.fromEntries(Object.entries(C.pronti[quale]).filter(([k]) => !C.solo[quale]?.[k] || C.solo[quale][k].includes(razzaDi(c))));
}
/** Le pelli pronte di una sottorazza. */
export const pelli = (c) => pronti('pelle', c);
const tuttiPronti = (v, c) => (v.pronti === 'pelle' && razzaDi(c) !== 'dragonide' ? C.pronti.pelle : v.pronti === 'pelle' ? pronti('pelle', c) : C.pronti[v.pronti]);
/** Una stoffa che non si confonde con la pelle: se è troppo vicina cambia di luce quanto basta. */
function lontana(t, pelle) { if (distanza(t, pelle) >= VICINO) return t; const o = oklch(t), z = C.spettri.stoffe; for (let d = .02; d < .7; d += .02) for (const l of oklch(pelle).l > o.l ? [o.l - d, o.l + d] : [o.l + d, o.l - d]) { if (l < z[0].l[0] || l > z[0].l[1]) continue; const q = riporta(daOklch(l, o.c, o.h), z); if (distanza(q, pelle) >= VICINO) return q; } return t; }

/* ---------- scelte ---------- */
const partenza = (c) => ({ ...C.partenza[razzaDi(c)], ...(C.partenza[c.sottorazza] || {}), ...(corpoDi(c) === 'n' && N.partenza[razzaDi(c)]) });
function prima(v, c) {
  if (v.id === 'sopra' || v.id === 'sotto') return null; // resta quello dell’abito finché non si sceglie
  const p = partenza(c)[v.id], q = p && typeof p === 'object' ? p[corpoDi(c)] : p;
  if (v.tipo === 'tinta') return q ?? (v.id === 'pelle' ? Object.values(pelli(c))[0][1] : v.nessuna ? null : v.base); if (v.tipo === 'cursore') return 0; if (v.tipo === 'segni') return []; if (v.id === 'abito') return 'classe'; const l = opzioni(v, c).map(([k]) => k); return [q, v.base].find((k) => l.includes(k)) ?? l[0];
}
const PARTI = { v: 1 };
/** Tutte le voci di un aspetto, in regola per questa razza: ciò che non si conosce si lascia perdere, un colore fuori dallo spettro va al più vicino permesso, una stoffa uguale alla pelle cambia. */
export function inRegola(aspetto, c) {
  const a = aspetto && typeof aspetto === 'object' ? aspetto : {}, r = {};
  for (const v of C.voci) {
    if (!vale(v, c)) continue; const x = a[v.id], poi = prima(v, c);
    if (v.tipo === 'tinta') { const t = typeof x === 'string' && ESADECIMALE.test(x) ? x : poi; r[v.id] = t && riporta(t, spettro(v.spettro, c)); } else if (v.tipo === 'cursore') r[v.id] = Number.isFinite(x) ? stretto(Math.round(x), v.da ?? -100, 100) : 0; else if (v.tipo === 'segni') r[v.id] = segniInRegola(x, c, v.massimo); else r[v.id] = opzioni(v, c).some(([k]) => k === x) ? x : poi;
  }
  for (const k of ['sopra', 'sotto']) if (r[k]) r[k] = lontana(r[k], r.pelle); return r;
}
function segniInRegola(l, c, massimo) {
  if (!Array.isArray(l)) return []; const buoni = Object.fromEntries(segniDi(c)), t = spettro('tutti', c), fatti = [];
  for (const s of l) { const d = s && ha(buoni, s.id) ? buoni[s.id] : null; if (!d || fatti.length >= massimo || fatti.some((x) => x.id === s.id)) continue; const q = { id: s.id }; if (d.posto === 'libero') q.posto = d.posti.includes(s.posto) ? s.posto : d.posti[0]; if (laterale(d, q)) q.lato = s.lato === 'd' ? 'd' : 's'; for (const [n, k] of ['c1', 'c2'].entries()) if (d.colori?.[n] && ESADECIMALE.test(s[k] || '')) q[k] = riporta(s[k], t); fatti.push(q); } return fatti;
}
const laterale = (d, s) => d.specchio || s.posto === 'guancia';
/** L’aspetto da cui si parte. */
export const predefinito = (razza, genere, sottorazza, corpo) => sfoltisci({}, { razza, genere, sottorazza, corpo });
/** Solo ciò che cambia rispetto alla partenza: è ciò che si salva. */
export function sfoltisci(a, c) { const r = inRegola(a, c), p = inRegola({}, c), q = { ...PARTI }; for (const k of Object.keys(r)) if (JSON.stringify(r[k]) !== JSON.stringify(p[k])) q[k] = r[k]; return q; }

/* ---------- indirizzo: un aspetto scritto come il file di un ritratto ---------- */
const nudo = (x) => x.replace('#', ''), oppure = (k) => (/^[a-z][a-z-]{0,23}$/.test(k || '') ? k : '0');
/** «/aspetto/umano-m.guerriero.0.pelle_eec3a8…»: si salva al posto del file del ritratto, e icone e scene lo disegnano da qui. */
export function indirizzo(aspetto, c) {
  const a = sfoltisci(aspetto, c), l = [`${razzaDi(c)}-${corpoDi(c)}`, oppure(c.classe), oppure(c.sottorazza)]; for (const v of C.voci) if (ha(a, v.id)) { if (v.tipo === 'segni') for (const s of a.segni) l.push(['segni', s.id, s.posto || 0, s.lato || 0, nudo(s.c1 || '0'), nudo(s.c2 || '0')].join('_')); else l.push(v.id + '_' + (a[v.id] === null ? 0 : nudo(String(a[v.id])))); } if (c.classe === 'paladino' && emblemaDi(c) !== EMBLEMI[0][0]) l.push('emblema_' + emblemaDi(c)); if (c.classe === 'paladino' && grandezzaDi(c) !== GRANDEZZE.normale) l.push('grandezza_' + grandezzaDi(c)); if (divinitaDi(c) !== DIVINITA) l.push('divinita_' + divinitaDi(c)); return '/aspetto/' + l.join('.');
}
/** Da un indirizzo alle scelte: {aspetto, chi}; null se non è uno dei nostri. */
export function leggi(url) {
  const [base, classe, sottorazza, ...resto] = String(url || '').startsWith('/aspetto/') ? url.slice(9).split('.') : [], m = /^([a-z]+)-([mfn])$/.exec(base || ''); if (!m || sottorazza === undefined) return null; const vero = (k) => (k === '0' ? undefined : k), chi = { razza: m[1], genere: m[2], classe: vero(classe), sottorazza: vero(sottorazza) }, a = { ...PARTI }, col = (x) => (/^[0-9a-f]{6}$/.test(x || '') ? '#' + x : undefined);
  for (const x of resto) { const [k, ...q] = x.split('_'); if (k === 'divinita') { chi.divinita = q.join('_'); continue; } if (k === 'emblema') { chi.emblema = q.join('_'); continue; } if (k === 'grandezza') { chi.grandezza = parseInt(q[0], 10); continue; } if (k === 'simbolo') { chi.spento = true; continue; } /* il dio tace: fede.js */ const v = ha(VOCI, k) && VOCI[k]; if (!v) continue; if (v.tipo === 'segni') (a.segni ||= []).push({ id: q[0], posto: vero(q[1]), lato: vero(q[2]), c1: col(q[3]), c2: col(q[4]) }); else a[k] = v.tipo === 'tinta' ? col(q[0]) ?? null : v.tipo === 'cursore' ? Number(q[0]) : q[0]; } return { chi, aspetto: a };
}

/* ---------- disegno ---------- */
/** Dalle scelte ai valori che servono al motore. */
const valori = (aspetto, c) => valoriDi(inRegola(aspetto, c), c);
function valoriDi(a, c) {
  const forma = {}, fisica = {}, somma = (o, f, k = 1) => { for (const [n, q] of Object.entries(f || {})) o[n] = (o[n] || 0) + q * k; }, scelta = (id) => a[id] && VOCI[id].voci?.[a[id]], rughe = a.rughe && a.rughe !== 'secondo-eta' ? scelta('rughe') : scelta('eta');
  for (const v of C.voci) if (ha(a, v.id)) { if (v.tipo === 'cursore') { somma(forma, v.forma, a[v.id]); somma(fisica, v.corpo, a[v.id]); } else if (v.tipo === 'scelta') somma(forma, v.voci?.[a[v.id]]?.forma); }
  const segni = [...(rughe?.segno && S[rughe.segno] ? [{ id: rughe.segno }] : []), ...a.segni].map((s) => { const d = S[s.id], di = coloriDi(d, a.pelle); return { ...s, d, colori: [s.c1 || di[0], s.c2 || di[1]].filter(Boolean) }; });
  const con = ['naso', 'bocca', 'sguardo', 'ciglia', 'capelli'].filter((k) => a[k]).map((k) => [k, a[k]]); if (a.barba) con.push(['barbe', a.barba]);
  const senzaPosto = (s) => (s.posto === 'treccia' || s.posto === 'capelli' ? !I.pezzi.capelli?.[a.capelli] : s.posto === 'barba' && !I.pezzi.barbe?.[a.barba]);
  const altra = VOCI.corna.voci[a.corna]?.testa, neutro = corpoDi(c) === 'n' && N.figure[razzaDi(c)]; if (neutro) somma(forma, neutro.forma); return { base: baseDi(c), testa: (altra || neutro) && `${altra || razzaDi(c)}-${testaDi(c)}`, fasce: neutro?.fasce, proporzioni: baseDi(c).startsWith(razzaDi(c)) ? C.proporzioni[razzaDi(c)] : null, corpo: disegnoDi(c), pezzi: Object.fromEntries(con), abito: a.abito === 'classe' ? c.classe : a.abito === 'comune' ? null : a.abito, divinita: divinitaDi(c), emblema: emblemaDi(c), grandezza: grandezzaDi(c), spento: !!c.spento, pelle: a.pelle, occhi: a.occhi, destro: a['occhio-destro'], sclera: a.sclera === 'colorata' ? a['sclera-tinta'] : neutro && a.pupille === 'assenti' && I.basi[`${razzaDi(c)}-${testaDi(c)}`]?.pieni ? a.occhi : null, /* occhi di un colore solo, come nelle altre due figure */ pupille: a.pupille, labbra: a.labbra, tinta: a.tinta || '#35333c', tintaBarba: a['barba-tinta'] || a.tinta, seconda: a.seconda === 'nessuna' ? null : a.seconda, secondaTinta: a['seconda-tinta'], grigi: a.grigi === 'assenti' ? null : a.grigi, corna: a['corna-tinta'], togli: !!rughe?.togli, sopra: a.sopra, sotto: a.sotto, stoffe: ['sopra', 'sotto'].map((k) => a[k] || lontana(partenza(c)[k], a.pelle)), /* l’abito comune è disegnato senza un colore suo */ forma, fisica, segni: segni.filter((s) => !senzaPosto(s)) };
}
/**
 * Disegna un personaggio. Promessa di un canvas (con `viso`: centro e raggio del viso, da 0 a 1); si interrompe solo se mancano le immagini di base.
 * @param {object} aspetto
 * @param {{razza:string, genere:'m'|'f'|'n', corpo?:'m'|'f'|'n', sottorazza?:string, classe?:string, divinita?:string, emblema?:string, grandezza?:number, taglio?:'figura'|'busto'|'viso'|'tratti', altezza?:number, stretto?:boolean, rapporto?:number}} o  `rapporto`: altezza del busto rispetto alla larghezza; `corpo` conta solo col genere neutro; `stretto`: la tela è alta quanto la figura, anche per le razze basse, che di solito restano più basse degli altri
 */
export async function disegna(aspetto, { taglio = 'figura', altezza = 900, stretto = false, rapporto = 1, ...c }) {
  const t = dipingi(valori(aspetto, c), taglio, altezza, stretto, rapporto); if (altezza >= 300) figure = Promise.allSettled([figure, t]); return t;
}
let figure = null; // le figure grandi in corso: le miniature aspettano che abbiano finito
async function dipingi(v, taglio, altezza, stretto, rapporto = 1) {
  let volte = 0; while (altezza * 2 ** volte < 300) volte++; let t = componi(await prepara(I, v), v, taglio, altezza * 2 ** volte, stretto, rapporto, altezza); const { viso } = t;
  while (volte--) { const m = Object.assign(document.createElement('canvas'), { width: Math.max(1, Math.round(t.width / 2)), height: Math.max(1, Math.round(t.height / 2)) }); m.getContext('2d', { willReadFrequently: true }).drawImage(t, 0, 0, m.width, m.height); t = m; } // le immagini piccole si rimpiccioliscono a metà per volta: i contorni restano puliti
  t.viso = viso; return t;
}
/** L’emblema com’è sul petto di questo personaggio: una tela quadrata, coi colori del suo tabarro. */
export async function anteprimaEmblema(aspetto, c, lato) { const v = valori({ ...aspetto, abito: 'classe' }, c); return petto(await prepara(I, v), v, Math.round(lato * densa())); }
/** L’immagine di un indirizzo «/aspetto/…» per chi vuole un file: {src, viso}. */
export async function file(url) { const q = leggi(url); if (!q) throw new Error('Aspetto non valido.'); const c = await disegna(q.aspetto, { ...q.chi, altezza: 900 }), b = await new Promise((ok) => c.toBlob(ok)); if (!b) throw new Error('Immagine non riuscita.'); return { src: URL.createObjectURL(b), viso: c.viso }; }

/* ---------- miniature ---------- */
/** Le miniature già fatte, per ciò che vi si vede: tornare a una scelta già vista non ridisegna niente. */
const fatte = memoria(24), densa = () => Math.min(2, devicePixelRatio || 1);
/** Il lavoro per una miniatura di `a`, già in regola, con una scelta `nuovo`: i valori per il motore, senza quelli che in quel taglio non si vedono, e la chiave. */
function lavoro(a, nuovo, c, { taglio, altezza }) {
  const v = valoriDi({ ...a, ...nuovo, ...(nuovo.segni && { segni: segniInRegola(nuovo.segni, c, VOCI.segni.massimo) }) }, c), soloViso = taglio === 'tratti'; if (soloViso) v.abito = null; altezza *= densa(); return { v, taglio, altezza, chiave: taglio + altezza + JSON.stringify(v, (k, x) => (k === 'd' || soloViso && (k === 'sopra' || k === 'sotto') ? undefined : x)) };
}
const fai = async (l) => fatte.prendi(l.chiave) || fatte.metti(l.chiave, await dipingi(l.v, l.taglio, l.altezza, true));
/** Come si vede una voce nella sua miniatura; niente se la scelta non cambia il disegno. */
const comeVoce = (v, l) => (v.pezzo || l.some(([, x]) => x.forma) || v.id === 'abito' || ['eta', 'rughe', 'seconda', 'grigi', 'pupille'].includes(v.id)) && { taglio: v.id === 'abito' ? 'figura' : v.pezzo === 'capelli' || v.gruppo === 'razza' ? 'busto' : ['sguardo', 'ciglia', 'naso', 'bocca'].includes(v.pezzo) || v.id === 'pupille' ? 'tratti' : 'viso', altezza: v.id === 'abito' ? 120 : 76 };
const comeSegno = (d) => ({ taglio: d.spazio === 'figura' ? 'figura' : d.posti.includes('collo') && d.posti.length === 1 || d.posti[0] === 'testa' ? 'busto' : 'viso', altezza: d.spazio === 'figura' ? 110 : 76 }), conSegno = (a, k, massimo) => ({ segni: [...a.segni.filter((s) => s.id !== k).slice(0, massimo - 1), { id: k }] });
const visibili = (a, c, avanzata) => vociDi(c).filter((v) => (avanzata || v.livello !== 'avanzata') && (!v.se || Object.entries(v.se).every(([k, l]) => l.includes(a[k])))), segniVisti = (c, avanzata) => segniDi(c).filter(([, d]) => avanzata || d.livello === 'semplice'), famiglie = (l) => Object.entries(C.segni.gruppi).filter(([k]) => l.some(([, d]) => d.gruppo === k));
let tocco = 0, scaldata = 0; for (const e of ['pointerdown', 'pointermove', 'keydown', 'wheel', 'touchmove']) addEventListener(e, () => { tocco = performance.now(); }, { capture: true, passive: true });
const pausa = (ms) => new Promise((ok) => setTimeout(ok, ms)), libero = () => new Promise((ok) => (window.requestIdleCallback ? requestIdleCallback(ok) : setTimeout(ok, 60))), aFigureFatte = async () => { for (let f; f !== figure;) await (f = figure); };
/** Prepara a tempo perso i disegni e le miniature di tutte le linguette. Si ferma finché l’utente tocca qualcosa, e del tutto con `fermati` o quando si riparte. */
export async function scalda(aspetto, c, avanzata = false) {
  const mia = ++scaldata, a = inRegola(aspetto, c); if (navigator.connection?.saveData) return;
  const quiete = async () => { do { await libero(); while (mia === scaldata && performance.now() - tocco < 700) await pausa(150); await aFigureFatte(); } while (mia === scaldata && performance.now() - tocco < 700); return mia === scaldata; };
  for (const g of C.gruppi) for (const v of visibili(a, c, avanzata).filter((x) => x.gruppo === g.id)) {
    let l; if (v.tipo === 'segni') { const s = segniVisti(c, avanzata), f = famiglie(s)[0]?.[0]; l = s.filter(([, d]) => d.gruppo === f).map(([k, d]) => [conSegno(a, k, v.massimo), comeSegno(d)]); } else if (v.tipo === 'scelta' || v.pezzo) { const o = opzioni(v, c), come = comeVoce(v, o); l = come ? o.map(([k]) => [{ [v.id]: k }, come]) : []; } else continue;
    for (const [nuovo, come] of l) { if (!await quiete()) return; await fai(lavoro(a, nuovo, c, come)).catch(() => {}); }
  }
}
export const fermati = () => { scaldata++; };

/* ---------- a caso ---------- */
const uno = (l) => l[Math.floor(Math.random() * l.length)], campana = () => (Math.random() + Math.random() + Math.random()) / 1.5 - 1;
/** Un colore a caso: uno dei pronti, appena spostato, sempre dentro lo spettro. */
function tintaACaso(v, c) { const o = oklch(uno(Object.values(pronti(v.pronti, c)))[1]); return riporta(daOklch(stretto(o.l + campana() * .05, .05, .97), Math.max(0, o.c + campana() * .012), (o.h + campana() * 6 + 360) % 360), spettro(v.spettro, c)); }
/** Cambia a caso le voci di certi gruppi. Le cose strane (effetti, ustioni, occhi insoliti) escono di rado. */
export function aCaso(aspetto, c, gruppi = C.gruppi.map((g) => g.id)) {
  const a = inRegola(aspetto, c), n = { ...a };
  for (const v of vociDi(c)) {
    if (!gruppi.includes(v.gruppo) || v.fermo) continue; const raro = (corpoDi(c) === 'n' ? N.raro[v.id] : v.raro?.[corpoDi(c)]) ?? v.raro ?? 1;
    if (v.tipo === 'segni') { n.segni = []; const l = segniDi(c), comuni = l.filter(([, d]) => d.livello === 'semplice' && d.gruppo !== 'pittura' && d.gruppo !== 'benda'); for (const p of comuni.length ? [.38, .14] : []) if (Math.random() < p) n.segni.push(segnoACaso(...uno(comuni))); if (Math.random() < .05) n.segni.push(segnoACaso(...uno(l))); } else if (v.tipo === 'cursore') n[v.id] = Math.random() < (v.raro ?? .45) ? Math.round(campana() * 55) : 0;
    else if (v.tipo === 'tinta') n[v.id] = v.nessuna && Math.random() > (v.raro ?? .06) ? null : tintaACaso(v, c); else { const l = opzioni(v, c).map(([k]) => k), p = prima(v, c); n[v.id] = Math.random() > raro ? (l.includes('calva') ? 'calva' : l.includes('nessuna') ? 'nessuna' : p) : uno(l.filter((k) => raro === 1 || (k !== p || v.pezzo) && k !== 'calva' && k !== 'nessuna') || l) ?? p; }
  }
  return inRegola(n, c);
}
const segnoACaso = (id, d) => ({ id, posto: d.posto === 'libero' ? uno(d.posti) : undefined, lato: Math.random() < .5 ? 'd' : 's' });
/** Un personaggio simile: cambia qualche voce dei gruppi liberi. */
function simile(a, c, gruppi) { const nuovo = aCaso(a, c, gruppi), n = { ...a }, l = vociDi(c).filter((v) => gruppi.includes(v.gruppo) && !v.fermo && JSON.stringify(nuovo[v.id]) !== JSON.stringify(a[v.id])).sort(() => Math.random() - .5); for (const v of l.slice(0, 3 + Math.floor(Math.random() * 3))) n[v.id] = nuovo[v.id]; return inRegola(n, c); }

/* ---------- pannello ---------- */
const el = (t, attr = {}, ...figli) => { const e = document.createElement(t); for (const [k, v] of Object.entries(attr)) if (k.startsWith('on')) e[k] = v; else if (v === true) e.setAttribute(k, ''); else if (v !== false && v != null) e.setAttribute(k, v); e.append(...figli.flat(9).filter((x) => x != null && x !== false)); return e; };
let quanti = 0; const usati = {}, minuscolo = (t) => t[0].toLowerCase() + t.slice(1);
/**
 * I comandi e l’anteprima. `cambia({aspetto})` a ogni modifica.
 * @param {{anteprima?:boolean, inquadra?:(quale:'viso'|'figura')=>void, descrivi?:()=>void}} o  senza `anteprima` la figura la mostra chi monta, e `inquadra` gli dice che cosa si sta cambiando; `descrivi` aggiunge il tasto «Descrivilo a parole»
 * @returns {{smonta:()=>void, aggiorna:(nuovo:object)=>void}} `aggiorna` cambia razza, genere, corpo, sottorazza, classe, divinità o aspetto senza rimontare
 */
export function monta(contenitore, { aspetto, cambia = () => {}, anteprima = true, inquadra = () => {}, descrivi, ...chi }) {
  const id = 'asp' + ++quanti; let c = chi, a = inRegola(aspetto, c), vivo = true, giro = 0, gruppo = 'viso', avanzata = false, famiglia = null, varianti = null, passati = [], futuri = [], prova = 0; const chiusi = new Set(), aperti = new Set();
  const voce = el('p', { class: 'nascosto', role: 'status' }), guasto = el('p', { class: 'mut', role: 'status', hidden: true }), scena = el('div', { class: 'asp-figura' }), corpo = el('div', { class: 'asp-corpo' }), testata = el('div', { class: 'asp-testata' }), piede = el('div', { class: 'asp-piede' });
  const vista = () => C.gruppi.find((g) => g.id === gruppo).vista, elenco = () => visibili(a, c, avanzata), gruppi = () => { const l = new Set(elenco().map((v) => v.gruppo)); return C.gruppi.filter((g) => l.has(g.id)); }, liberi = () => C.gruppi.map((g) => g.id).filter((g) => !chiusi.has(g));
  const detto = (v) => { const x = a[v.id]; return v.tipo === 'tinta' ? (x ? minuscolo(nomeColore(x, tuttiPronti(v, c))) : minuscolo(v.nessuna || '')) : v.tipo === 'cursore' ? (x ? (x < 0 ? v.estremi[0] : v.estremi[1]) + ' ' + Math.abs(x) : 'di partenza') : minuscolo(opzioni(v, c).find(([k]) => k === x)?.[1].nome || ''); };
  const racconta = () => ['pelle', 'capelli', 'tinta', 'barba', 'occhi', 'sopra', 'sotto'].map((k) => VOCI[k]).filter((v) => ha(a, v.id) && vale(v, c)).map((v) => `${v.nome}: ${detto(v)}`).join('; ') + (a.segni.length ? '; segni: ' + a.segni.map((s) => minuscolo(S[s.id].nome)).join(', ') : '') + '.';
  async function mostra() { if (!anteprima) return; const mio = ++giro; try { const viso = vista() === 'viso', q = scena.getBoundingClientRect(), rapporto = viso && q.width ? stretto(q.height / q.width, 1, 1.7) : 1, t = await disegna(a, { ...c, taglio: viso ? 'busto' : 'figura', altezza: viso ? Math.round(640 * rapporto) : 900, stretto: true, rapporto }); if (!vivo || mio !== giro) return; t.setAttribute('role', 'img'); t.setAttribute('aria-label', 'Il tuo personaggio. ' + racconta()); scena.replaceChildren(t); guasto.hidden = true; } catch (e) { if (vivo && mio === giro) { guasto.textContent = e.message; guasto.hidden = false; } } }
  /** Cambia l’aspetto: si rimette in regola, si ridisegna e si avvisa. `mossa`: 'inizio' ricorda com’era prima, 'durante' no (un trascinamento è un passo solo). */
  function metti(nuovo, testo, { durante = false, rifai = true } = {}) {
    const prima = a, n = inRegola({ ...a, ...nuovo }, c); if (JSON.stringify(n) === JSON.stringify(a)) return; if (!durante) { passati.push(prima); if (passati.length > 60) passati.shift(); futuri = []; } a = n; if (!durante || rifai) varianti = null;
    if (testo) { const stoffe = ['sopra', 'sotto'].filter((k) => !(k in nuovo) && a[k] !== prima[k]), corretto = ['sopra', 'sotto'].some((k) => k in nuovo && a[k] !== nuovo[k]); voce.textContent = testo + (stoffe.length ? '. Il vestito cambia colore, per non confondersi con la pelle.' : corretto ? '. Un po’ diverso, per non confondersi con la pelle.' : ''); } if (rifai) riempi(); else fermati(); mostra(); avvisa();
  }
  const avvisa = () => cambia({ aspetto: sfoltisci(a, c) });
  function torna(da, verso, testo) { if (!da.length) return; verso.push(a); a = inRegola(da.pop(), c); varianti = null; voce.textContent = testo; riempi(); mostra(); avvisa(); }

  /* Le miniature: il clic lascia al loro posto quelle di prima (`data-vecchia`); fatta la figura si sostituiscono, subito quelle già disegnate e poi le altre, cominciando da quelle in vista. */
  let coda = []; const ultime = new Map();
  const posa = (s, chi, t) => { const q = Object.assign(document.createElement('canvas'), { width: t.width, height: t.height }); q.getContext('2d').drawImage(t, 0, 0); ultime.set(chi, q); s.replaceChildren(q); delete s.dataset.vecchia; };
  const miniatura = (chi, nuovo, come) => {
    const s = el('span', { class: 'asp-mini', 'aria-hidden': 'true', 'data-vecchia': true }), prima = ultime.get(chi), x = { s, chi, a, nuovo, come };
    if (prima) s.append(prima); else { x.l = lavoro(a, nuovo, c, come); const t = fatte.prendi(x.l.chiave); if (t) { posa(s, chi, t); return s; } } coda.push(x); return s;
  };
  async function miniature() {
    const mia = ++prova, vive = () => vivo && mia === prova; let l = coda, da = 0; coda = []; fermati(); const respira = async () => { if (performance.now() - da > 10) { await aFigureFatte(); await pausa(0); da = performance.now(); } return vive(); };
    await pausa(0); const restano = []; for (const x of l) { if (!await respira()) return; x.l ||= lavoro(x.a, x.nuovo, c, x.come); const t = fatte.prendi(x.l.chiave); if (t) posa(x.s, x.chi, t); else restano.push(x); }
    if (restano.length) { const q = corpo.getBoundingClientRect(), si = restano.map(({ s }) => { const r = s.getBoundingClientRect(); return r.bottom > Math.max(0, q.top) && r.top < Math.min(innerHeight, q.bottom); }); l = [...restano.filter((_, i) => si[i]), ...restano.filter((_, i) => !si[i])]; } else l = [];
    for (const [i, { s, chi, l: x }] of l.entries()) {
      if (!await respira()) return; for (const p of l.slice(i + 1, i + 4)) prepara(I, p.l.v).catch(() => {}); // i disegni delle prossime si caricano intanto
      try { const t = await fai(x); if (!vive()) return; posa(s, chi, t); } catch { delete s.dataset.vecchia; }
    }
    if (vive()) scalda(a, c, avanzata);
  }

  /** Una fila di scelte a pulsante, con la miniatura quando si vede la differenza. */
  function scelte(v) {
    const l = opzioni(v, c), come = comeVoce(v, l);
    return el('fieldset', { class: come ? 'asp-pezzi' : 'asp-forme' }, el('legend', {}, v.nome), el('div', {}, l.map(([k, x]) => el('label', {}, el('input', { type: 'radio', name: `${id}-${v.id}`, value: k, 'data-k': `${v.id}-${k}`, checked: a[v.id] === k, onchange: () => metti({ [v.id]: k }, `${v.nome}: ${x.nome}`) }), el('span', {}, come && miniatura(`${v.id}-${k}`, { [v.id]: k }, come), el('b', {}, x.nome))))));
  }
  function cursore(v) {
    const n = el('output', {}, detto(v)); let prima = null; const r = el('input', { type: 'range', min: v.da ?? -100, max: 100, step: 5, value: a[v.id], 'data-k': v.id, 'aria-label': v.nome, 'aria-valuetext': detto(v) });
    r.oninput = () => { if (!prima) { prima = a; passati.push(a); futuri = []; } metti({ [v.id]: Number(r.value) }, null, { durante: true, rifai: false }); n.textContent = detto(v); r.setAttribute('aria-valuetext', detto(v)); tasti(); }; r.onchange = () => { prima = null; }; return el('div', { class: 'asp-cursore' }, el('label', {}, el('span', {}, v.nome), n, r));
  }
  /** Il colore: i pronti col nome, gli ultimi usati e, aperto, il campo libero che mostra solo i colori permessi. */
  function colore({ chiave, nome, valore, zone, nomi, tutti, nessuna, scegli }) {
    const dico = (t) => (t ? nomeColore(t, tutti) : nessuna), testo = el('b', {}, dico(valore)), ultimi = (usati[nomi] ||= []), fila = Object.entries(typeof nomi === 'string' ? pronti(nomi, c) : nomi).filter(([, [, t]]) => dentro(t, zone)), usa = (t, extra) => scegli(t, `${nome}: ${dico(t)}`, extra), ricorda = (t) => { if (!t || fila.some(([, [, x]]) => x === t)) return; const l = usati[nomi]; l.splice(0, l.length, t, ...l.filter((x) => distanza(x, t) > .03)); /* spostarsi di poco non riempie la fila */ l.length = Math.min(l.length, 6); };
    const bolla = (t, n, k) => el('label', { title: n }, el('input', { type: 'radio', name: `${id}-${chiave}`, value: t || '', 'data-k': `${chiave}-${k}`, 'aria-label': `${nome}: ${n}`, checked: valore === t, onchange: () => usa(t) }), el('span', t ? { style: `--t:${t}` } : { class: 'asp-niente' }));
    const f = el('fieldset', { class: 'asp-tinte' }, el('legend', {}, nome + ': ', testo), el('div', {}, nessuna && bolla(null, nessuna, 'nessuna'), fila.map(([k, [n, t]]) => bolla(t, n, k)), ultimi.filter((t) => dentro(t, zone)).map((t, i) => bolla(t, dico(t) + ', usato da poco', 'usato' + i)), !fila.some(([, [, t]]) => t === valore) && valore && !ultimi.includes(valore) && bolla(valore, dico(valore), 'tuo'), el('button', { type: 'button', class: 'asp-apri', 'aria-expanded': String(aperti.has(chiave)), 'data-k': `${chiave}-apri`, onclick: () => { aperti.has(chiave) ? aperti.delete(chiave) : aperti.add(chiave); riempi(); } }, 'Altri colori')));
    if (!aperti.has(chiave)) return f;
    let p = trova(zone, valore || fila[0]?.[1][1] || '#808080'), fermo = null; const W = 84, H = 40, t = el('canvas', { width: W, height: H }), g = t.getContext('2d'), mira = el('i'), campo = el('div', { class: 'asp-campo', role: 'slider', tabindex: 0, 'data-k': `${chiave}-campo`, 'aria-label': `${nome}, tinta e luce. Frecce a destra e a sinistra per la tinta, in alto e in basso per la luce.`, 'aria-valuemin': 0, 'aria-valuemax': 100 }, t, mira), forza = el('input', { type: 'range', min: 0, max: 100, step: 2, value: Math.round(p.forza * 100), 'data-k': `${chiave}-forza`, 'aria-label': `${nome}, intensità` });
    const dipingi = () => { const q = g.createImageData(W, H); for (let y = 0, i = 0; y < H; y++) for (let x = 0; x < W; x++, i += 4) { const h = punto(zone, (x + .5) / W, y / (H - 1), p.forza), n = parseInt(h.slice(1), 16); q.data[i] = n >> 16; q.data[i + 1] = n >> 8 & 255; q.data[i + 2] = n & 255; q.data[i + 3] = 255; } g.putImageData(q, 0, 0); }, segna = () => { mira.style.left = p.x * 100 + '%'; mira.style.top = p.y * 100 + '%'; const h = punto(zone, p.x, p.y, p.forza); mira.style.background = h; testo.textContent = dico(h); campo.setAttribute('aria-valuenow', Math.round(p.x * 100)); campo.setAttribute('aria-valuetext', dico(h)); forza.setAttribute('aria-valuetext', `${Math.round(p.forza * 100)} su 100, ${dico(h)}`); return h; };
    const muovi = () => { const h = segna(); if (!fermo) { fermo = true; passati.push(a); futuri = []; } usa(h, { durante: true, rifai: false }); tasti(); }, lascia = () => { if (!fermo) return; fermo = null; ricorda(punto(zone, p.x, p.y, p.forza)); riempi(); }, da = (e) => { const r = campo.getBoundingClientRect(); p.x = stretto((e.clientX - r.left) / r.width, 0, .999); p.y = stretto((e.clientY - r.top) / r.height, 0, 1); muovi(); };
    campo.onpointerdown = (e) => { e.preventDefault(); campo.focus({ preventScroll: true }); campo.setPointerCapture(e.pointerId); da(e); }; campo.onpointermove = (e) => { if (campo.hasPointerCapture(e.pointerId)) da(e); }; campo.onpointerup = campo.onpointercancel = lascia;
    campo.onkeydown = (e) => { const d = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key]; if (!d) return; e.preventDefault(); e.stopPropagation(); const s = e.shiftKey ? .1 : .02, era = punto(zone, p.x, p.y, p.forza); for (let i = 0; i < 25 && punto(zone, p.x, p.y, p.forza) === era; i++) { p.x = stretto(p.x + d[0] * s, 0, .999); p.y = stretto(p.y + d[1] * s * 1.5, 0, 1); } muovi(); }; campo.onkeyup = (e) => { if (e.key.startsWith('Arrow')) lascia(); };
    forza.oninput = () => { p.forza = forza.value / 100; dipingi(); muovi(); }; forza.onchange = lascia; dipingi(); segna(); testo.textContent = dico(valore); f.append(el('div', { class: 'asp-libero' }, campo, el('label', {}, el('span', {}, 'Intensità'), forza))); return f;
  }
  const tinta = (v) => colore({ chiave: v.id, nome: v.nome, valore: a[v.id], zone: spettro(v.spettro, c), nomi: v.pronti, tutti: tuttiPronti(v, c), nessuna: v.nessuna, scegli: (t, testo, extra) => metti({ [v.id]: t }, testo, extra) });
  /** I segni: quelli messi, coi loro posti e colori, e quelli da aggiungere. */
  function segni(v) {
    const l = segniVisti(c, avanzata), fam = famiglie(l); if (!fam.some(([k]) => k === famiglia)) famiglia = fam[0]?.[0]; const cambiaSegno = (k, n, testo, extra) => metti({ segni: a.segni.map((s) => (s.id === k ? { ...s, ...n } : s)) }, testo, extra), togli = (k) => metti({ segni: a.segni.filter((s) => s.id !== k) }, `Tolto: ${S[k].nome}`);
    const messi = a.segni.map((s) => { const d = S[s.id], di = coloriDi(d, a.pelle), radio = (che, titolo, voci) => el('fieldset', { class: 'asp-forme' }, el('legend', {}, titolo), el('div', {}, voci.map(([k, n]) => el('label', {}, el('input', { type: 'radio', name: `${id}-${s.id}-${che}`, value: k, 'data-k': `${s.id}-${che}-${k}`, checked: s[che] === k, onchange: () => cambiaSegno(s.id, { [che]: k }, `${titolo}: ${n}`) }), el('span', {}, n))))); return el('section', { class: 'asp-segno' }, el('h4', {}, d.nome, el('button', { type: 'button', 'data-k': `${s.id}-togli`, 'aria-label': `Togli: ${d.nome}`, onclick: () => togli(s.id) }, 'Togli')), s.posto && d.posti.length > 1 && radio('posto', 'Dove', d.posti.map((k) => [k, C.segni.posti[k]])), s.lato && radio('lato', 'Lato', [['s', 'Sinistra'], ['d', 'Destra']]), avanzata && (d.colori || []).map((_, n) => colore({ chiave: `${s.id}-c${n + 1}`, nome: n ? 'Secondo colore' : 'Colore', valore: s['c' + (n + 1)] || di[n], zone: spettro('tutti', c), nomi: 'luce', tutti: { ...C.pronti.capelli, ...C.pronti.stoffe, ...C.pronti.luce }, scegli: (t, testo, extra) => cambiaSegno(s.id, { ['c' + (n + 1)]: t }, testo, extra) }))); });
    return [messi.length > 0 && el('div', { class: 'asp-messi' }, messi), el('fieldset', { class: 'asp-forme' }, el('legend', {}, 'Aggiungi'), el('div', {}, fam.map(([k, n]) => el('label', {}, el('input', { type: 'radio', name: `${id}-famiglia`, value: k, 'data-k': 'famiglia-' + k, checked: k === famiglia, onchange: () => { famiglia = k; riempi(); } }), el('span', {}, n))))), el('div', { class: 'asp-pezzi', role: 'group', 'aria-label': C.segni.gruppi[famiglia] }, el('div', {}, l.filter(([, d]) => d.gruppo === famiglia).map(([k, d]) => { const c_ = a.segni.some((s) => s.id === k); return el('label', {}, el('input', { type: 'checkbox', 'data-k': 'segno-' + k, checked: c_, disabled: !c_ && a.segni.length >= v.massimo, onchange: () => (c_ ? togli(k) : metti({ segni: [...a.segni, { id: k }] }, `Aggiunto: ${d.nome}`)) }), el('span', {}, miniatura('segno-' + k, conSegno(a, k, v.massimo), comeSegno(d)), el('b', {}, d.nome.replace(/^[^:]+: /, '').replace(/^./, (x) => x.toUpperCase())))); }))), a.segni.length >= v.massimo && el('p', { class: 'mut' }, `Più di ${v.massimo} non ci stanno: per aggiungerne uno, togline un altro.`)];
  }

  function tasti() { const b = (k, testo, fai, fermo) => el('button', { type: 'button', 'data-k': k, disabled: !!fermo, onclick: fai }, testo), fuoco = piede.contains(document.activeElement) ? document.activeElement.dataset.k : null; piede.replaceChildren(b('caso', 'A caso', () => metti(aCaso(a, c, liberi()), 'Aspetto a caso. ')), b('varianti', 'Varianti', faiVarianti), b('annulla', 'Annulla', () => torna(passati, futuri, 'Annullato.'), !passati.length), b('ripristina', 'Ripristina', () => torna(futuri, passati, 'Ripristinato.'), !futuri.length), b('ricomincia', 'Ricomincia', () => metti(inRegola({}, c), 'Aspetto di partenza.')), descrivi && b('parole', 'Descrivilo a parole', () => descrivi())); if (fuoco) piede.querySelector(`[data-k="${fuoco}"]:not(:disabled)`)?.focus({ preventScroll: true }); }
  function faiVarianti() { if (!varianti) for (let i = 0; i < 6; i++) ultime.delete('variante-' + i); varianti = Array.from({ length: 6 }, () => simile(a, c, liberi())); voce.textContent = 'Sei varianti simili: scegline una, o torna indietro.'; riempi(); corpo.querySelector('button')?.focus({ preventScroll: true }); }
  function riempi() {
    const attivo = radice.contains(document.activeElement) ? document.activeElement.dataset.k : null, alto = corpo.scrollTop, gg = gruppi(); if (!gg.some((g) => g.id === gruppo)) gruppo = gg[0].id; const G = gg.find((g) => g.id === gruppo), chiuso = chiusi.has(gruppo);
    testata.replaceChildren(el('div', { class: 'asp-gruppi', role: 'tablist', 'aria-label': 'Che cosa cambiare', onkeydown: (e) => { const d = { ArrowRight: 1, ArrowLeft: -1 }[e.key]; if (!d) return; e.preventDefault(); const l = gruppi(), n = l[(l.findIndex((g) => g.id === gruppo) + d + l.length) % l.length].id; apriGruppo(n); testata.querySelector(`[data-k="gruppo-${n}"]`)?.focus(); } }, gg.map((g) => el('button', { type: 'button', role: 'tab', id: `${id}-t-${g.id}`, 'aria-controls': `${id}-p`, 'aria-selected': String(g.id === gruppo), tabindex: g.id === gruppo ? 0 : -1, 'data-k': 'gruppo-' + g.id, onclick: () => apriGruppo(g.id) }, g.nome, chiusi.has(g.id) && el('span', { class: 'asp-chiuso' }, ' (bloccato)')))), el('label', { class: 'asp-avanzata' }, el('input', { type: 'checkbox', role: 'switch', 'data-k': 'avanzata', checked: avanzata, onchange: (e) => { avanzata = e.target.checked; riempi(); } }), el('span', {}, 'Opzioni avanzate')));
    corpo.id = `${id}-p`; corpo.setAttribute('role', 'tabpanel'); corpo.setAttribute('aria-labelledby', `${id}-t-${gruppo}`); coda = [];
    if (varianti) corpo.replaceChildren(el('h3', {}, 'Varianti'), el('div', { class: 'asp-varianti' }, varianti.map((x, i) => el('button', { type: 'button', 'data-k': 'variante-' + i, 'aria-label': `Variante ${i + 1}`, onclick: () => metti(x, `Scelta la variante ${i + 1}`) }, miniatura('variante-' + i, x, { taglio: 'busto', altezza: 150 })))), el('div', { class: 'riga' }, el('button', { type: 'button', 'data-k': 'altre', onclick: faiVarianti }, 'Altre sei'), el('button', { type: 'button', 'data-k': 'indietro', onclick: () => { varianti = null; riempi(); } }, 'Torna ai comandi')));
    else corpo.replaceChildren(...[elenco().filter((v) => v.gruppo === gruppo).map((v) => (v.tipo === 'tinta' ? tinta(v) : v.tipo === 'cursore' ? cursore(v) : v.tipo === 'segni' ? segni(v) : scelte(v))), el('div', { class: 'riga asp-gruppo' }, el('button', { type: 'button', 'data-k': 'caso-gruppo', disabled: chiuso, onclick: () => metti(aCaso(a, c, [gruppo]), `${G.nome}: a caso`) }, `A caso, solo ${minuscolo(G.nome)}`), el('label', { class: 'asp-lucchetto', title: '«A caso» e «Varianti» non lo toccano' }, el('input', { type: 'checkbox', 'data-k': 'blocca', checked: chiuso, onchange: (e) => { e.target.checked ? chiusi.add(gruppo) : chiusi.delete(gruppo); riempi(); } }), el('span', {}, 'Tieni così')))].flat(3).filter(Boolean));
    tasti(); if (attivo) radice.querySelector(`[data-k="${CSS.escape(attivo)}"]:not(:disabled)`)?.focus({ preventScroll: true }); corpo.scrollTop = alto; miniature();
  }
  function apriGruppo(k) { const prima = vista(); gruppo = k; varianti = null; corpo.scrollTop = 0; riempi(); if (vista() !== prima) { mostra(); inquadra(vista()); } }
  const radice = el('div', { class: 'aspetto' + (anteprima ? '' : ' senza-figura') }, anteprima && el('div', { class: 'asp-vista' }, scena, guasto), el('div', { class: 'asp-comandi' }, testata, corpo, piede), voce); contenitore.append(radice); riempi(); mostra(); inquadra(vista());
  return { smonta() { vivo = false; fermati(); radice.remove(); }, aggiorna({ aspetto: n, cambia: _, anteprima: __, ...altro }) { c = { ...c, ...altro }; a = inRegola(n || a, c); passati = []; futuri = []; varianti = null; riempi(); mostra(); } };
}
