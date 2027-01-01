// Confronta quello che si sente in un audio (ascolta.py) con il testo dato alla voce: parole ripetute, in più, saltate o diverse. Lo usa voci.mjs.
import { spawn } from 'node:child_process'; import path from 'node:path'; import readline from 'node:readline'; import { fileURLToPath } from 'node:url';

const PYTHON = process.env.MERENVALE_PYTHON || 'python', SCRITTO = path.join(path.dirname(fileURLToPath(import.meta.url)), 'ascolta.py');
/** Accende l’ascolto e lo tiene acceso: senti(file) → {testo, parole: [[parola, da, a]…], s}. */
export async function orecchio() {
  const p = spawn(PYTHON, ['-X', 'utf8', SCRITTO], { stdio: ['pipe', 'pipe', 'ignore'], windowsHide: true }), coda = []; let morto = null; const fine = (e) => { morto ??= e; for (const c of coda.splice(0)) c.no(morto); };
  p.on('error', fine); p.on('exit', () => fine(new Error('l’ascolto si è chiuso'))); p.stdin.on('error', fine); readline.createInterface({ input: p.stdout }).on('line', (l) => { const c = coda.shift(), r = JSON.parse(l); if (!c) return; if (r.errore) c.no(new Error('ascolto: ' + r.errore)); else c.si(r); });
  const chiedi = (testo) => new Promise((si, no) => { if (morto) return no(morto); const t = setTimeout(() => { fine(new Error('l’ascolto non risponde')); p.kill(); }, 180000); coda.push({ si: (r) => { clearTimeout(t); si(r); }, no: (e) => { clearTimeout(t); no(e); } }); if (testo) p.stdin.write(testo + '\n'); });
  await chiedi(''); return { pid: p.pid, senti: (f) => chiedi(path.resolve(f)), spegni: () => { p.kill(); } };
}

/* ---------- parole confrontabili: come suonano, non come si scrivono ---------- */
const UNITA = 'zero uno due tre quattro cinque sei sette otto nove dieci undici dodici tredici quattordici quindici sedici diciassette diciotto diciannove'.split(' '), DECINE = '_ _ venti trenta quaranta cinquanta sessanta settanta ottanta novanta'.split(' ');
const lettere = (n) => (n < 20 ? UNITA[n] : n < 100 ? ((d, u) => (u === 1 || u === 8 ? d.slice(0, -1) : d) + (u ? UNITA[u] : ''))(DECINE[Math.floor(n / 10)], n % 10) : n < 1000 ? (n < 200 ? '' : UNITA[Math.floor(n / 100)]) + 'cento' + (n % 100 ? lettere(n % 100) : '') : n < 1e6 ? (n < 2000 ? 'mille' : lettere(Math.floor(n / 1000)) + 'mila') + (n % 1000 ? lettere(n % 1000) : '') : String(n));
const spezza = (t) => t.replace(/%/g, ' per cento').replace(/\d+/g, (n) => lettere(+n)).split(/[^\p{L}\p{M}]+/u).filter(Boolean);
const suona = (p) => p.replace(/sopravv/i, 'soprav').normalize('NFD').replace(/\p{M}/gu, '').toLowerCase().replace(/c(?=h|[^eih]|$)|q|ck/g, 'k').replace(/h|\P{L}/gu, '').replace(/w/g, 'v').replace(/[yj]/g, 'i').replace(/x/g, 'ks'), unite = (s) => s.replace(/(.)\1+/g, '$1');
const passi = (a, b) => { let r = Array.from({ length: b.length + 1 }, (_, i) => i); for (let i = 1; i <= a.length; i++) { const n = [i]; for (let j = 1; j <= b.length; j++) n[j] = Math.min(r[j] + 1, n[j - 1] + 1, r[j - 1] + (a[i - 1] !== b[j - 1])); r = n; } return r[b.length]; };
const simili = (a, b) => 1 - passi(a, b) / (Math.max(a.length, b.length) || 1);

/** I punti in cui si sente altro: [{tipo: ripetuta | in più | saltata | diversa, testo, audio, simile, tagli}]; `tagli` sono i pezzi che si possono togliere, [da, a] in millesimi. I nomi propri, che l’ascolto scrive a modo suo, devono solo somigliare. */
export function confronta(detta, r) {
  const nomi = new Set([...detta.matchAll(/(?<=[\p{L},;»”’'] +|[’'-])\p{Lu}[\p{L}\p{M}]+/gu)].map(([p]) => suona(p))), a = spezza(detta).map((p) => ({ p, k: suona(p), nome: /^\p{Lu}/u.test(p) && nomi.has(suona(p)) })), b = r.parole.flatMap(([p, da, al]) => spezza(p).map((q) => ({ p: q, k: suona(q), da, al }))), L = Array.from({ length: a.length + 1 }, () => new Uint16Array(b.length + 1)), punti = [];
  for (let x = a.length - 1; x >= 0; x--) for (let y = b.length - 1; y >= 0; y--) L[x][y] = a[x].k === b[y].k ? L[x + 1][y + 1] + 1 : Math.max(L[x + 1][y], L[x][y + 1]);
  const attacca = (l) => suona(l.map((v) => v.k).join('')), dice = (l) => l.map((v) => v.p).join(' ');
  const guarda = (a1, a2, b1, b2) => {
    if (a1 === a2 && b1 === b2) return; const at = a.slice(a1, a2), se = b.slice(b1, b2), n = b2 - b1, ka = attacca(at), kb = attacca(se); if (ka === kb || (unite(ka) === unite(kb) && (at.length !== n || at.some((v, i) => unite(v.k) !== unite(se[i].k))))) return;
    const punto = (tipo, ...pezzi) => punti.push({ tipo, testo: dice(at), audio: dice(se), simile: Math.round(simili(ka, kb) * 100) / 100, tagli: pezzi.map(([i, j]) => [i ? b[i].da : 0, b[j]?.da ?? Infinity]) });
    if (!at.length) { const giro = (d) => d >= 0 && d + n <= b.length && attacca(b.slice(d, d + n)) === kb, doppi = [b1 - n, b2].filter(giro); return punto(doppi.length ? 'ripetuta' : 'in più', [b1, b2], ...doppi.map((d) => [d, d + n])); }
    if (!se.length) return punto('saltata'); if (at.length === 1 && n === 1 && ka.slice(0, -1) === kb && /^[aeiou]/.test(a[a2]?.k || '')) return; /* di Ilde, d’Ilde */ const poi = a[a2]?.k[0]; if (at.length === 1 && n === 1 && poi && (ka === kb + poi || kb === ka + poi)) return; /* al largo, a largo */ if (at.some((v) => v.nome) && simili(ka, kb) >= 0.4) return; punto('diversa');
  };
  let x = 0, y = 0, da = [0, 0]; while (x < a.length && y < b.length) if (a[x].k === b[y].k) { guarda(da[0], x, da[1], y); x++; y++; da = [x, y]; } else if (L[x + 1][y] >= L[x][y + 1]) x++; else y++;
  guarda(da[0], a.length, da[1], b.length); return punti;
}
/** Quanto pesa l’errore: una parola in più o ripetuta si nota più di una detta un po’ male. */
export const colpa = (punti) => punti.reduce((s, p) => s + (p.tipo === 'diversa' ? 0.3 + 2 * (1 - p.simile) : (p.tipo === 'saltata' ? 2 : 3) + spezza(p.testo + ' ' + p.audio).length), 0);
/** Toglie da x (campioni, SR al secondo) il pezzo [da, a], solo se ai due lati c’è una pausa chiara: si taglia a metà delle pause. Senza pause risponde null. */
export function togli(x, SR, [da, a]) {
  const n = SR / 100, e = Array.from({ length: Math.floor(x.length / n) }, (_, j) => { let s = 0; for (let h = j * n; h < j * n + n; h++) s += x[h] * x[h]; return Math.sqrt(s / n); }), soglia = e.reduce((p, q) => Math.max(p, q), 0) * 0.03, pause = []; let i = -1;
  for (let j = 0; j <= e.length; j++) if (j < e.length && e[j] <= soglia) { if (i < 0) i = j; } else if (i >= 0) { if (j - i >= 6) pause.push([i * 10, j * 10]); i = -1; }
  const vicina = (t) => { const p = pause.map(([p, q]) => [Math.max(p - t, t - q, 0), (p + q) / 2]).sort((p, q) => p[0] - q[0])[0]; return p && p[0] <= 120 ? Math.round((p[1] * SR) / 1000) : null; }, p = da ? vicina(da) : 0, q = a === Infinity ? x.length : vicina(a); if (p === null || q === null || q - p < SR * 0.15) return null;
  const o = new Float32Array(x.length - q + p), f = SR / 200; o.set(x.subarray(0, p)); o.set(x.subarray(q), p); for (let h = 0; h < f; h++) { if (p - 1 - h >= 0) o[p - 1 - h] *= h / f; if (p + h < o.length) o[p + h] *= h / f; } return o;
}
