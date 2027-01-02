// I selettori CSS che servono alla pagina: si traducono una volta in funzioni. Uno scritto male o non previsto è un errore, non un «non trovato».
const memoria = new Map();
/** Gli attributi nominati in qualche selettore: da questi, e dagli antenati, dipende l’esito dei rami `fermo`. */
export const attributi = new Set(['id', 'class']);
/** Da un selettore alla lista dei suoi rami: [{prova(e, ambito), peso, chiave, fermo}]. `fermo`: guarda solo l’elemento e i suoi antenati, non i fratelli, i figli o dove sta il mouse. */
export function compila(testo) { let r = memoria.get(testo); if (!r) memoria.set(testo, (r = leggi(testo))); return r; }
export const combacia = (e, testo, ambito = null) => compila(testo).some((r) => r.prova(e, ambito));

const NOME = /^(?:[\w-]|[^\x00-\x7f]|\\.)+/;
function leggi(testo) {
  let i = 0; const s = testo.trim(), errore = () => { throw new SyntaxError(`Selettore non valido: ${testo}`); }, nome = () => { const m = NOME.exec(s.slice(i)); if (!m) errore(); i += m[0].length; return m[0].replace(/\\(.)/g, '$1'); }, spazi = () => { while (/\s/.test(s[i])) i++; };
  const dentro = () => { let g = 1, da = ++i, v = null; for (; i < s.length; i++) { const c = s[i]; if (v) { if (c === v) v = null; } else if (c === '"' || c === "'") v = c; else if (c === '(') g++; else if (c === ')' && !--g) return s.slice(da, i++); } errore(); };
  const rami = []; do { spazi(); rami.push(ramo()); spazi(); } while (s[i] === ',' && ++i); if (i < s.length || !s) errore(); return rami;

  function ramo() {
    const pezzi = []; let lega = ' '; if (/[>+~]/.test(s[i])) { lega = s[i++]; spazi(); pezzi.push({ lega: null, prova: (e, a) => e === a, peso: 0, ambito: true, fermo: false }); }
    for (;;) { const c = composto(); pezzi.push({ ...c, lega: pezzi.length ? lega : null }); const da = i; spazi(); if (i >= s.length || s[i] === ',' ) break; if (/[>+~]/.test(s[i])) { lega = s[i++]; spazi(); } else if (i > da) lega = ' '; else errore(); }
    const ultimo = pezzi.at(-1), peso = pezzi.reduce((t, p) => t + p.peso, 0);
    const prova = (e, a) => ultimo.prova(e, a) && sale(e, pezzi.length - 1, a); return { prova, peso, chiave: ultimo.chiave, finto: ultimo.finto, fermo: pezzi.every((p) => p.fermo && !/[+~]/.test(p.lega || '')), relativo: pezzi[0].ambito };
    function sale(e, k, a) {
      if (!k) return true; const p = pezzi[k - 1], l = pezzi[k].lega;
      if (l === '>') { const g = e.parentElement; return !!g && p.prova(g, a) && sale(g, k - 1, a); } if (l === '+') { const g = e.previousElementSibling; return !!g && p.prova(g, a) && sale(g, k - 1, a); }
      if (l === '~') { for (let g = e.previousElementSibling; g; g = g.previousElementSibling) if (p.prova(g, a) && sale(g, k - 1, a)) return true; return false; }
      for (let g = e.parentElement; g; g = g.parentElement) if (p.prova(g, a) && sale(g, k - 1, a)) return true; return false;
    }
  }
  function composto() {
    const l = []; let peso = 0, chiave = null, finto = null, fermo = true; const da = i;
    for (; i < s.length;) {
      const c = s[i]; if (c === '*') { i++; l.push(() => true); }
      else if (c === '#') { i++; const n = nome(); peso += 1e6; chiave = '#' + n; l.push((e) => e.id === n); }
      else if (c === '.') { i++; const n = nome(); peso += 1e3; if (chiave?.[0] !== '#') chiave = '.' + n; l.push((e) => e.classList.contains(n)); }
      else if (c === '[') { const m = /^\[\s*([\w-]+)\s*(?:([~|^$*]?=)\s*(?:"([^"]*)"|'([^']*)'|([^\s\]]+))\s*(i)?\s*)?\]/.exec(s.slice(i)); if (!m) errore(); i += m[0].length; peso += 1e3; attributi.add(m[1]); const n = m[1], v = m[3] ?? m[4] ?? m[5] ?? '', o = m[2]; l.push(!o ? (e) => e.hasAttribute(n) : (e) => { const x = e.getAttribute(n); if (x === null) return false; return o === '=' ? x === v : o === '^=' ? !!v && x.startsWith(v) : o === '$=' ? !!v && x.endsWith(v) : o === '*=' ? !!v && x.includes(v) : o === '~=' ? x.split(/\s+/).includes(v) : x === v || x.startsWith(v + '-'); }); }
      else if (c === ':') { i++; if (s[i] === ':') { i++; finto = nome(); if (s[i] === '(') dentro(); continue; } const n = nome(), a = s[i] === '(' ? dentro() : null; if (['before', 'after'].includes(n)) { finto = n; continue; } const [f, q] = pseudo(n, a); if (n !== 'root' && !(['not', 'is', 'where', 'matches'].includes(n) && compila(a).every((r) => r.fermo))) fermo = false; peso += q; l.push(f); }
      else if (i === da && NOME.test(s.slice(i))) { const n = nome(); peso += 1; chiave ??= n.toUpperCase(); const su = n.toUpperCase(); l.push((e) => e.tagName.toUpperCase() === su); }
      else break;
    }
    if (i === da) errore(); return { prova: l.length === 1 ? l[0] : (e, a) => l.every((f) => f(e, a)), peso, chiave, finto, fermo };
  }
  function pseudo(n, a) {
    const K = 1e3, massimo = (r) => Math.max(...r.map((x) => x.peso)), fra = (e, tipo) => (e.parentNode?.children || [e]).filter((x) => !tipo || x.tagName === e.tagName);
    const ennesimo = (t) => { const [v, di] = t.split(/\s+of\s+/), m = v === 'odd' ? [2, 1] : v === 'even' ? [2, 0] : /n/.test(v) ? (([, x, y]) => [x === '' || x === '+' ? 1 : x === '-' ? -1 : +x, +(y || '').replace(/\s/g, '')])(/^\s*([+-]?\d*)n\s*([+-]\s*\d+)?\s*$/.exec(v)) : [0, +v], f = di && compila(di); return [(k) => (m[0] ? (k - m[1]) / m[0] >= 0 && Number.isInteger((k - m[1]) / m[0]) : k === m[1]), f && ((e) => f.some((r) => r.prova(e)))]; };
    switch (n) {
      case 'not': { const r = compila(a); return [(e, x) => !r.some((q) => q.prova(e, x)), massimo(r)]; }
      case 'is': case 'matches': { const r = compila(a); return [(e, x) => r.some((q) => q.prova(e, x)), massimo(r)]; }
      case 'where': { const r = compila(a); return [(e, x) => r.some((q) => q.prova(e, x)), 0]; }
      case 'has': { const r = compila(a); return [(e) => r.some((q) => { const accanto = q.relativo && /^[+~]/.test(a.trim()) ? e.parentElement : e; return !!accanto && accanto._cerca((x) => x !== e && q.prova(x, e) && (q.relativo || dentroA(x, e))); }), massimo(r)]; }
      case 'scope': return [(e, x) => e === x, K]; case 'root': return [(e) => e === e.ownerDocument.documentElement, K]; case 'empty': return [(e) => !e.childNodes.some((x) => x.nodeType !== 8), K];
      case 'first-child': return [(e) => !e.previousElementSibling, K]; case 'last-child': return [(e) => !e.nextElementSibling, K]; case 'only-child': return [(e) => !e.nextElementSibling && !e.previousElementSibling, K];
      case 'first-of-type': return [(e) => fra(e, 1)[0] === e, K]; case 'last-of-type': return [(e) => fra(e, 1).at(-1) === e, K]; case 'only-of-type': return [(e) => fra(e, 1).length === 1, K];
      case 'nth-child': case 'nth-last-child': { const [v, f] = ennesimo(a); return [(e) => { const l = f ? fra(e).filter(f) : fra(e), k = l.indexOf(e); return k >= 0 && v(n === 'nth-child' ? k + 1 : l.length - k); }, K]; }
      case 'nth-of-type': case 'nth-last-of-type': { const [v] = ennesimo(a); return [(e) => { const l = fra(e, 1), k = l.indexOf(e); return v(n === 'nth-of-type' ? k + 1 : l.length - k); }, K]; }
      case 'checked': return [(e) => !!e.checked || (e.tagName === 'OPTION' && e.selected), K]; case 'disabled': return [(e) => e._spento, K]; case 'enabled': return [(e) => 'disabled' in e && !e._spento, K];
      case 'focus': return [(e) => e.ownerDocument._fuoco === e, K]; case 'focus-within': return [(e) => e.contains(e.ownerDocument._fuoco), K]; case 'focus-visible': return [(e) => e.ownerDocument._fuoco === e && e.ownerDocument._fuocoVisto, K];
      case 'hover': return [(e) => e.ownerDocument._sopra?.has(e), K]; case 'active': case 'visited': case 'fullscreen': case 'indeterminate': return [() => false, K]; case 'link': case 'any-link': return [(e) => e.tagName === 'A' && e.hasAttribute('href'), K];
      case 'popover-open': return [(e) => !!e._popover, K]; case 'modal': return [(e) => !!e._modale, K]; case 'open': return [(e) => !!e.open, K]; case 'placeholder-shown': return [(e) => !!e.placeholder && !e.value, K]; case 'lang': return [(e) => (e.closest('[lang]')?.lang || '').startsWith(a), K];
      default: throw new SyntaxError(`Selettore non previsto dal DOM finto: :${n} in ${testo}`);
    }
  }
}
const dentroA = (x, e) => { for (let p = x.parentElement; p; p = p.parentElement) if (p === e) return true; return false; };
