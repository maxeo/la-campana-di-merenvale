// Gli stili veri della pagina (quali regole valgono per ogni elemento, con le media query) e un’impaginazione semplificata: righe di testo di larghezza fissa e riquadri plausibili.
// Basta a sapere che cosa si vede, dove cade un clic e quante battute stanno in una pagina. I pixel veri li guarda vera.mjs.
import { attributi, compila } from './selettori.mjs';
import { dichiarazioni } from './dom.mjs';

const BROWSER = `head,script,style,title,noscript,link,meta,template,datalist{display:none} html,body,div,p,h1,h2,h3,h4,h5,h6,section,main,header,footer,nav,ul,ol,dl,dt,dd,li,figure,figcaption,fieldset,legend,form,details,summary,dialog,blockquote,article,aside,hr,pre,address,optgroup{display:block} button,input,select,textarea,img,canvas,video,progress,meter{display:inline-block} table{display:table} tr{display:table-row} td,th{display:table-cell} [hidden]{display:none} dialog:not([open]){display:none} [popover]:not(:popover-open){display:none} dialog,[popover]{position:fixed} pre,textarea{white-space:pre-wrap} details:not([open])>:not(summary){display:none} svg,svg *{pointer-events:auto}`;
const EREDI = new Set(['visibility', 'text-transform', 'white-space', 'cursor', 'pointer-events', 'color', 'font-size', 'font-weight', 'font-family', 'line-height', 'text-align']), INIZIALI = { display: 'inline', visibility: 'visible', 'text-transform': 'none', position: 'static', 'pointer-events': 'auto', overflow: 'visible', 'overflow-x': 'visible', 'overflow-y': 'visible', opacity: '1', 'font-size': '16px', 'margin-top': '0px', 'white-space': 'normal', cursor: 'auto', 'background-image': 'none', float: 'none' };
export const niente = Object.freeze({ x: 0, y: 0, left: 0, top: 0, right: 0, bottom: 0, width: 0, height: 0 });
/** Un DOMRect: se ne fanno a migliaia, quindi tiene solo i quattro numeri. */
class Riquadro { constructor(x, y, w, h) { this.x = x; this.y = y; this.width = w; this.height = h; } get left() { return this.x; } get top() { return this.y; } get right() { return this.x + this.width; } get bottom() { return this.y + this.height; } toJSON() { return { x: this.x, y: this.y, width: this.width, height: this.height, left: this.left, top: this.top, right: this.right, bottom: this.bottom }; } }
const rett = (x, y, w, h) => new Riquadro(x, y, w, h);
/** Una misura scritta nello stile dell’elemento, in pixel; null se non c’è. */
const pixel = (stile, p, dentro) => { const v = stile?.get(p), m = v && /^(-?[\d.]+)(px|rem|%)$/.exec(v); return m ? +m[1] * (m[2] === 'rem' ? 16 : m[2] === '%' ? (p === 'height' || p === 'top' ? dentro.height : dentro.width) / 100 : 1) : null; };

/* ---------- lettura dei fogli ---------- */
const fogli = new Map(), INDICI = new Map();
/** Un foglio diventa una lista di regole {rami, dich, media[]}; si legge una volta sola. */
function leggi(nome, testo, trova) {
  if (fogli.has(nome)) return fogli.get(nome); const regole = []; fogli.set(nome, regole); blocco(testo.replace(/\/\*[\s\S]*?\*\//g, ''), []); return regole;
  function blocco(t, media) {
    for (let i = 0; i < t.length; ) {
      const a = t.slice(i).search(/[{;]/); if (a < 0) break; const testa = t.slice(i, i + a).trim(); if (t[i + a] === ';') { const m = /^@import\s+(?:url\()?['"]?([^'")]+)/.exec(testa); if (m) regole.push(...leggi(m[1], trova(m[1]), trova)); i += a + 1; continue; }
      let g = 1, j = i + a + 1, v = null; const da = j; for (; j < t.length && g; j++) { const c = t[j]; if (v) { if (c === v) v = null; } else if (c === '"' || c === "'") v = c; else if (c === '{') g++; else if (c === '}') g--; } const dentro = t.slice(da, j - 1); i = j;
      if (testa[0] !== '@') { const dich = dichiarazioni(dentro); if (dich.length) regole.push({ rami: compila(testa).filter((r) => !r.finto), dich, media }); } else if (testa.startsWith('@media')) blocco(dentro, [...media, testa.slice(6).trim()]); else if (testa.startsWith('@container')) blocco(dentro, [...media, testa.replace(/^@container\s+[\w-]*\s*/, '')]); else if (/^@(supports|layer)/.test(testa)) blocco(dentro, media);
    }
  }
}
/** Una media query, con ciò che la prova ha deciso dello schermo. */
export function vale(q, s) {
  return q.split(',').some((parte) => { let no = false; const p = parte.trim().replace(/^not\s+/, () => ((no = true), '')).replace(/^(only\s+)?(screen|all)(\s+and\s+|$)/, ''); const r = !p || p.split(/\s+and\s+/).every((c) => { const m = /^\(\s*([\w-]+)\s*(?::\s*([^)]+?))?\s*\)$/.exec(c.trim()); if (!m) throw new Error('Media query non prevista: ' + q); const [, k, v] = m, n = parseFloat(v) * (/r?em$/.test(v) ? 16 : 1);
    switch (k) { case 'max-width': return s.w <= n; case 'min-width': return s.w >= n; case 'max-height': return s.h <= n; case 'min-height': return s.h >= n; case 'prefers-reduced-motion': return v === (s.calmo ? 'reduce' : 'no-preference'); case 'pointer': case 'any-pointer': return v === (s.dito ? 'coarse' : 'fine'); case 'hover': case 'any-hover': return v === (s.dito ? 'none' : 'hover'); case 'orientation': return v === (s.w > s.h ? 'landscape' : 'portrait'); case 'display-mode': return v === 'browser'; case 'prefers-color-scheme': return v === 'dark'; case 'forced-colors': return v === 'none'; default: throw new Error('Media query non prevista: ' + q); } }); return r !== no; });
}

/* ---------- misure finte ---------- */
const CARATTERE = 8.5, RIGA = 26;
/** I riquadri che contano, con misure vicine a quelle vere. [selettore, (schermo, genitore) => [x, y, w, h]] */
const MISURE = [
  ['#barra', (s) => [0, 0, s.w, 52]], ['#gioco', (s, g, d) => { const y = d.getElementById('barra')?.hidden === false ? 52 : 0; return [0, y, s.w, s.h - y]; }], ['#sfondo', (s) => [0, 0, s.w, s.h]],
  ['.scena', (s, g) => { const w = Math.min(1248, g.width - 38); return [g.x + (g.width - w) / 2, g.y, w, g.height]; }], ['.palco', (s, g) => [g.x, g.y, g.width, g.height * .6 - 13]], ['.carta', (s, g) => [g.x, g.y + g.height * .6 - 13, g.width, g.height * .4]], ['.carta>.zona', (s, g) => [g.x + 20, g.y + 12, g.width - 40, Math.max(20, g.height - 24 - 44)]], ['.zona>.scorre', (s, g) => [g.x, g.y, g.width, g.height]],
  ['.creazione>nav', (s, g) => [g.x, g.y, g.width, 56]], ['.creazione>.scena-crea', (s, g) => (s.w <= 700 ? [g.x, g.y + 56, g.width, 200] : [g.x, g.y + 56, g.width * .4, s.h - 180])], ['.creazione>.passo-crea', (s, g) => (s.w <= 700 ? [g.x, g.y + 256, g.width, s.h - 380] : [g.x + g.width * .4, g.y + 56, g.width * .6, s.h - 180])], ['.creazione>footer', (s, g) => [g.x, g.y + s.h - 124, g.width, 72]],
  ['.mappa>.campo', (s, g) => [g.x, g.y, g.width, 480]], ['.battaglia', (s, g) => [g.x, g.y, g.width, g.height]], ['.campo:has(>canvas)', (s, g) => (s.w <= 700 ? [g.x, g.y + 44, g.width, Math.max(60, g.height - 44 - 190)] : s.h <= 500 ? [g.x, g.y + 44, g.width * .55, g.height - 44] : [g.x, g.y + 60, g.width - Math.max(272, Math.min(368, s.w * .24)), g.height - 60 - Math.max(219, Math.min(298, s.h * .305))])], ['.campo>canvas', (s, g) => [g.x, g.y, g.width, g.height]],
  ['.battaglia>.fianco', (s, g) => { if (s.w <= 700 || s.h <= 500) return [g.x, g.y, g.width, g.height]; const w = Math.max(272, Math.min(368, s.w * .24)), h = Math.max(219, Math.min(298, s.h * .305)); return [g.right - w, g.y + 60, w, g.height - 60 - h]; }], ['.battaglia>.comandi', (s, g) => { if (s.w > 700 && s.h <= 500) return [g.x + g.width * .55, g.y + 44, g.width * .45, g.height - 44]; const h = Math.max(219, Math.min(298, s.h * .305)); return [g.x, g.bottom - h, g.width, h]; }],
  ['.fianco>.elenco', (s, g) => [g.x + 10, g.y + 90, g.width - 20, g.height * .45]], ['.registro', (s, g) => [g.x + 10, g.y + 90 + g.height * .5, g.width - 20, Math.max(60, g.height * .5 - 100)]],
  ['dialog', (s) => { const w = Math.min(900, s.w - 20), h = s.h * .86; return [(s.w - w) / 2, s.h * .07, w, h]; }], ['.tavolo', (s, g) => [g.x, g.y + 60, g.width, 380]],
].map(([q, f]) => [compila(q)[0], f]), PER_CHIAVE = Map.groupBy(MISURE, ([r]) => r.chiave);
const misuraFinta = (e, s, dentro, doc) => { const prova = (k) => PER_CHIAVE.get(k)?.find(([r]) => r.prova(e, null)); let m = e.id && prova('#' + e.id); if (!m && e.hasAttribute('class')) for (const c of e.classList) if ((m = prova('.' + c))) break; m ||= (e.tagName === 'DIALOG' || e.tagName === 'CANVAS') && prova(e.tagName); return m ? m[1](s, dentro, doc) : null; };

export class Impaginazione {
  constructor(doc, schermo, trova) { this.doc = doc; this.schermo = schermo; this.trova = trova; this.niente = niente; this.mosse = 0; this.epoca = 0; this.#usa('browser', () => leggi('browser', BROWSER, trova), -1e12); }
  /** Elementi con gli stessi attributi e gli stessi antenati hanno la stessa firma: le regole ferme si cercano una volta per firma. */
  #firma(e) { const v = this.doc.versione; if (e._fv === v && e._f) return e._f; const g = e.parentElement, su = g ? this.#firma(g) : null; if (e._f && e._fs === su && e._fa === e._mutato && e._fe === this.epoca && e._f.s === this.schermo.n) { e._fv = v; return e._f; } e._fs = su; e._fa = e._mutato; e._fe = this.epoca; let k = (su ? su.n : 0) + '|' + e.tagName; for (const [a, x] of e._attr) if (attributi.has(a)) k += '|' + a + '=' + x; let f = this.firme.get(k); if (!f) this.firme.set(k, (f = { n: this.firme.size + 1, s: -1, m: new Map(), v: new Map() })); if (f.s !== this.schermo.n) { f.s = this.schermo.n; f.m.clear(); f.v.clear(); } e._fv = v; return (e._f = f); }
  /** C’è qualche regola che dipende anche da fratelli, figli, fuoco o mouse? */
  #incerto(e, p) { const m = this.mobili.get(p); if (!m) return false; if (m.has('*') || m.has(e.tagName.toUpperCase()) || (e.id && m.has('#' + e.id))) return true; for (const c of e.classList) if (m.has('.' + c)) return true; return false; }
  #migliore(regole, e, p, meglio) { const m = regole.get(p); if (!m) return meglio; const guarda = (c) => { const l = m.get(c); if (l) for (const x of l) if ((!meglio || x.n > meglio.n) && x.ramo.prova(e, null) && this.#media(x.media)) meglio = x; }; guarda('*'); guarda(e.tagName.toUpperCase()); if (e.id) guarda('#' + e.id); for (const c of e.classList) guarda('.' + c); return meglio; }
  foglio(nome) { this.#usa(nome, () => leggi(nome, this.trova(nome.split('?')[0].split('/').at(-1)), this.trova), 0); this.doc.versione++; }
  /** Aggiunge un foglio. La stessa fila di fogli ha sempre le stesse regole: le ricariche ritrovano l’indice, e le firme, già fatti. */
  #usa(nome, regole, base) { this.epoca++; const fila = (this.fila || '') + '|' + nome; let i = INDICI.get(fila); if (!i) INDICI.set(fila, (i = this.#aggiungi(regole(), base))); this.fila = fila; this.regole = i.regole; this.mobili = i.mobili; this.firme = i.firme; this.n = i.n; }
  /** Le regole divise per proprietà e per parola chiave, così se ne provano poche. */
  #aggiungi(l, base) {
    const nuovi = new Set(), mia = (dove, k, copia) => { let m = dove.get(k); if (!m || !nuovi.has(m)) { nuovi.add((m = copia(m))); dove.set(k, m); } return m; }, r1 = { regole: new Map(this.regole), mobili: new Map(this.mobili), firme: new Map(), n: this.n || 0 };
    for (const r of l) { r1.n++; for (let [k, v] of r.dich) { let forte = 0; if (/!\s*important$/.test(v)) { v = v.replace(/\s*!\s*important$/, ''); forte = 1e13; } for (const p of k === 'overflow' ? ['overflow', 'overflow-x', 'overflow-y'] : k === 'margin' ? ['margin-top'] : k === 'background' ? ['background', 'background-image'] : k === 'border' || k === 'border-style' ? [k, 'border-top-style'] : [k]) { const val = p === 'border-top-style' ? /\b(solid|dashed|dotted|double|none)\b/.exec(v)?.[1] || 'none' : k === 'margin' ? v.split(/\s+/)[0] : k === 'overflow' && p !== 'overflow' ? v.split(/\s+/)[p === 'overflow-y' ? 1 : 0] || v : v; for (const ramo of r.rami) { const m = mia(ramo.fermo ? r1.regole : r1.mobili, p, (x) => new Map(x)); mia(m, ramo.chiave || '*', (x) => [...(x || [])]).push({ ramo, v: val, n: base + forte + ramo.peso * 1e3 + r1.n / 1e3, media: r.media }); } } } }
    return r1;
  }
  #media(l) { const s = this.schermo; return l.every((q) => { const k = `${q}|${s.w}|${s.h}|${s.calmo}|${s.dito}`; let v = (this.mq ??= new Map()).get(k); if (v === undefined) this.mq.set(k, (v = vale(q, s))); return v; }); }
  /** Il valore di una proprietà per un elemento. */
  valore(e, p) {
    const f = this.#firma(e), inLinea = e._stile?.m.get(p); let r; if (inLinea === undefined && (r = f.v.get(p)) !== undefined) return r; const v = this.doc.versione; if (e._cv !== v || e._cs !== this.schermo.n) { e._cv = v; e._cs = this.schermo.n; e._cc = new Map(); } r = e._cc.get(p); if (r !== undefined) return r; let meglio = f.m.get(p); if (meglio === undefined) f.m.set(p, (meglio = this.#migliore(this.regole, e, p, null))); const fisso = inLinea === undefined && !this.#incerto(e, p); meglio = this.#migliore(this.mobili, e, p, meglio);
    r = inLinea !== undefined && !(meglio?.n >= 1e13) ? inLinea.replace(/\s*!\s*important$/, '') : meglio?.v; if (r === 'inherit' || ((r === undefined || r === 'unset') && (EREDI.has(p) || p.startsWith('--')))) r = e.parentElement ? this.valore(e.parentElement, p) : INIZIALI[p] ?? ''; else if (fisso && !r?.includes('var(')) { if (r === undefined || r === 'initial' || r === 'revert') r = INIZIALI[p] ?? ''; f.v.set(p, r); return r; } if (r === undefined || r === 'initial' || r === 'revert') r = INIZIALI[p] ?? ''; if (r.includes('var(')) r = r.replace(/var\(\s*(--[\w-]+)\s*(?:,([^()]*(?:\([^()]*\)[^()]*)*))?\)/g, (_, k, poi) => this.valore(e, k) || (poi || '').trim()); e._cc.set(p, r); return r;
  }
  calcolato(e) { const s = this; return new Proxy({ getPropertyValue: (p) => s.valore(e, p) }, { get: (t, k) => (typeof k === 'symbol' || k in t ? t[k] : ['width', 'height'].includes(k) ? s.riquadro(e)[k] + 'px' : s.valore(e, k.startsWith('--') ? k : k.replace(/[A-Z]/g, (c) => '-' + c.toLowerCase()))) }); }
  disegnato(e) { for (let p = e; p?.nodeType === 1; p = p.parentElement) if (this.valore(p, 'display') === 'none') return false; return e.isConnected; }
  visibile(e, o) { return this.disegnato(e) && !(o?.visibilityProperty && this.valore(e, 'visibility') !== 'visible') && !(o?.opacityProperty && +this.valore(e, 'opacity') === 0); }
  /** Il testo come si legge sullo schermo: salta ciò che non si vede, va a capo fra i blocchi. */
  testo(e) {
    if (!this.disegnato(e)) return e.textContent; let t = '', capo = 0; const a = (n) => { capo = Math.max(capo, n); }, scrivi = (s) => { if (!s) return; if (capo && t) t += '\n'.repeat(capo); capo = 0; t += s; };
    const visita = (n, flesso) => { for (const f of n.childNodes) { if (f.nodeType === 3) { const pre = /^pre/.test(this.valore(n, 'white-space')); let s = pre ? f.data : f.data.replace(/[ \t\n\r]+/g, ' '); if (!pre && (capo || !t || /\s$/.test(t))) s = s.replace(/^ /, ''); if (this.valore(n, 'visibility') !== 'visible') continue; const g = this.valore(n, 'text-transform'); if (g === 'uppercase') s = s.toUpperCase(); else if (g === 'lowercase') s = s.toLowerCase(); scrivi(s); continue; } if (f.nodeType !== 1) continue; const d = this.valore(f, 'display'); if (d === 'none' || /^(SELECT|TEXTAREA|INPUT|CANVAS|IMG|svg|PROGRESS)$/.test(f.tagName)) continue; if (f.tagName === 'BR') { t = t.replace(/ $/, '') + '\n'; continue; } const blocco = flesso || !/^(inline|inline-block|inline-flex|inline-grid|contents)$/.test(d) || /^(absolute|fixed)$/.test(this.valore(f, 'position')), n2 = f.tagName === 'P' ? 2 : 1; if (blocco) { t = capo ? t : t.replace(/ $/, ''); a(n2); } visita(f, /flex|grid/.test(d)); if (blocco) { t = capo ? t : t.replace(/ $/, ''); a(n2); } } };
    visita(e, /flex|grid/.test(this.valore(e, 'display'))); return t.replace(/ +\n/g, '\n').trim();
  }

  /* ---------- riquadri ---------- */
  #fai() { const s = this.schermo, v = this.doc.versione + '|' + this.doc.ritocchi + '|' + s.n; if (this.fatta === v) return; this.fatta = v; const stili = s.n + '|' + this.epoca; if (this.stili !== stili) { this.stili = stili; this.daCapo = ++this.doc.passo; } const h = this.doc.documentElement; if (h) this.#posa(h, 0, 0, s.w, rett(0, 0, s.w, s.h), this.daCapo); }
  /** Mette un elemento in (x, y) largo w; restituisce quanto è alto. Ciò che sta in un riquadro di misura nota si fa solo se qualcuno lo chiede; ciò che non è cambiato dal `passo` chiesto resta dov’è. */
  #posa(e, x, y, w, dentro, passo, subito = false) {
    if (e._passo > passo) passo = e._passo; const era = e._posa; if (!subito && !e._sporco && era && era.passo >= passo && era.x === x && era.y === y && era.w === w && era.dx === dentro.x && era.dy === dentro.y && era.dw === dentro.width && era.dh === dentro.height) return era.alto;
    const alto = this.#metti(e, x, y, w, dentro, passo, subito); if (!subito) e._posa = { passo, x, y, w, dx: dentro.x, dy: dentro.y, dw: dentro.width, dh: dentro.height, alto }; e._sporco = false; return alto;
  }
  #metti(e, x, y, w, dentro, passo, subito) {
    e._rimanda = null; const d = this.valore(e, 'display'); if (d === 'none') { e._r = niente; e._alto = 0; return 0; } const suo = e._stile?.m.size ? e._stile.m : null, px = (p) => pixel(suo, p, dentro);
    let alto = null, fisso = misuraFinta(e, this.schermo, dentro, this.doc); if (!fisso && suo?.size && /^(fixed|absolute)$/.test(this.valore(e, 'position'))) { const l = px('left'), t = px('top'), a = px('width'), b = px('height'), base = this.valore(e, 'position') === 'fixed' ? { x: 0, y: 0 } : dentro; if (l !== null || t !== null || a !== null) fisso = [base.x + (l ?? 0), base.y + (t ?? 0), a ?? (/pedina|passante/.test(e.className || e.firstElementChild?.className) ? 48 : Math.min(w, 320)), b]; }
    if (fisso) { [x, y, w, alto] = fisso; if (!subito && alto !== null) { e._r = rett(x, y, w, alto); e._rimanda = { passo, dentro }; e._alto = alto; return alto; } } else { const a = px('width'); if (a !== null) w = Math.min(a, w || a); alto = px('height'); } e._r = rett(x, y, w, alto ?? 0);
    if (e._svg) { e._r = rett(x, y, w, alto ?? 40); e._alto = 40; return alto ?? 40; } const quanti = !/grid/.test(d) ? 1 : (this.valore(e, 'grid-template-columns').match(/repeat\((\d+)/)?.[1] | 0) || (this.valore(e, 'grid-template-columns').replace(/\([^()]*(\([^()]*\)[^()]*)*\)/g, '').split(/\s+/).filter(Boolean).length || 1), flesso = /flex/.test(d) ? !/column/.test(this.valore(e, 'flex-direction') + this.valore(e, 'flex-flow')) : /grid/.test(d) && quanti > 1, perRiga = Math.max(1, Math.floor(w / CARATTERE));
    let giu = y, n = 0, fila = []; const righe = () => { if (n) { giu += Math.ceil(n / perRiga) * RIGA; n = 0; } };
    const dentroRiga = (q) => { for (const f of q.childNodes) { if (f.nodeType === 3) { f._da = n; f._riga = { x, y: giu, perRiga }; n += f.data.length; } else if (f.nodeType === 1) { if (this.valore(f, 'display') === 'none') { f._r = niente; continue; } const da = n; if (/^(IMG|CANVAS|INPUT|SELECT|svg|PROGRESS)$/.test(f.tagName)) n += 3; dentroRiga(f); if (f.tagName === 'BUTTON') n += 2; const r0 = Math.floor(da / perRiga), r1 = Math.floor(Math.max(da, n - 1) / perRiga); f._r = r0 === r1 ? rett(x + (da % perRiga) * CARATTERE, giu + r0 * RIGA, Math.max(4, (n - da) * CARATTERE), RIGA) : rett(x, giu + r0 * RIGA, w, (r1 - r0 + 1) * RIGA); } } };
    for (const f of e.childNodes) {
      if (f.nodeType === 3) { if (!flesso || f.data.trim()) { f._da = n; f._riga = { x, y: giu, perRiga }; n += f.data.trim() ? f.data.length : 0; } continue; } if (f.nodeType !== 1) continue; const df = this.valore(f, 'display'); if (df === 'none') { f._r = niente; continue; } if (df === 'contents') { righe(); giu += this.#posa(f, x, giu, w, e._r, passo); continue; }
      if (/^(absolute|fixed)$/.test(this.valore(f, 'position'))) { righe(); this.#posa(f, x, y, w, d === 'contents' ? dentro : e._r, passo); continue; } if (flesso) { fila.push(f); continue; } if (/^inline/.test(df) && !/grid|flex/.test(d)) { const falso = { childNodes: [f] }; dentroRiga(falso); continue; } righe(); giu += this.#posa(f, x, giu, w, e._r, passo);
    }
    if (fila.length) { const colonne = /grid/.test(d) ? quanti : Math.max(1, Math.min(fila.length, Math.floor(w / 44))), lw = w / colonne; for (let k = 0; k < fila.length; k += colonne) { let h = 0; fila.slice(k, k + colonne).forEach((f, i) => { h = Math.max(h, this.#posa(f, x + i * lw, giu, lw, e._r, passo)); }); giu += h; } } righe();
    let h = giu - y; if (/^(BUTTON|INPUT|SELECT|LABEL)$/.test(e.tagName)) h = Math.max(h, 30); else if (/^(CANVAS|IMG|svg)$/.test(e.tagName)) h = Math.max(h, 40); e._alto = h; e._r = rett(x, y, w, alto ?? h); return alto ?? h;
  }
  /** Completa i riquadri rimandati che contengono l’elemento. */
  #apri(e, anche) { const via = []; for (let p = anche ? e : e.parentElement; p; p = p.parentElement) via.push(p); for (let k = via.length - 1; k >= 0; k--) { const p = via[k]; if (!p._r || p._r === niente) return false; if (p._rimanda) { const { passo, dentro } = p._rimanda; this.#posa(p, p._r.x, p._r.y, p._r.width, dentro, passo, true); } } return true; }
  riquadro(e) { if (!e.isConnected) return niente; this.#fai(); return this.#apri(e) && e._r || niente; }
  contenuto(e) { this.#fai(); return this.#apri(e, true) && e._alto || 0; }
  portaInVista() { this.mosse++; }
  /** L’elemento più in alto in quel punto. */
  sotto(x, y) {
    this.#fai(); const c = (r) => r && x >= r.left && x < r.right && y >= r.top && y < r.bottom, scendi = (e) => { if (!e._r || this.valore(e, 'display') === 'none') return null; if (e._rimanda && c(e._r)) this.#apri(e, true); const l = e.children; for (let k = l.length - 1; k >= 0; k--) { if (this.doc._sopraTutto.includes(l[k])) continue; const r = scendi(l[k]); if (r) return r; } return c(e._r) && this.valore(e, 'pointer-events') !== 'none' && this.valore(e, 'visibility') === 'visible' ? e : null; };
    for (const p of [...this.doc._sopraTutto].reverse()) { const r = scendi(p); if (r) return r; if (p._modale) return p; } return scendi(this.doc.documentElement) || this.doc.body;
  }
  #testi(e, l = []) { for (const f of e.childNodes) if (f.nodeType === 3) l.push(f); else if (f.nodeType === 1 && this.valore(f, 'display') !== 'none') this.#testi(f, l); return l; }
  lettera(x, y) { const e = this.sotto(x, y); for (const t of this.#testi(e)) { const q = t._riga; if (!q) continue; const k = Math.floor((y - q.y) / RIGA) * q.perRiga + Math.floor((x - q.x) / CARATTERE) - t._da; if (x >= q.x && x < q.x + q.perRiga * CARATTERE && k >= 0 && k < t.data.length) return { offsetNode: t, offset: k }; } return e ? { offsetNode: e, offset: 0 } : null; }
  /** I riquadri di un pezzo di testo. */
  pezzi(r) { this.#fai(); this.#apri(r.startContainer); const t = r.startContainer, q = t._riga; if (t.nodeType !== 3 || t !== r.endContainer) return [this.riquadro(t.nodeType === 1 ? t : t.parentElement)]; if (!q) return []; const l = []; for (let k = t._da + r.startOffset, fine = t._da + r.endOffset; k < fine; ) { const a = Math.min(fine, (Math.floor(k / q.perRiga) + 1) * q.perRiga); l.push(rett(q.x + (k % q.perRiga) * CARATTERE, q.y + Math.floor(k / q.perRiga) * RIGA, (a - k) * CARATTERE, RIGA)); k = a; } return l; }
}
