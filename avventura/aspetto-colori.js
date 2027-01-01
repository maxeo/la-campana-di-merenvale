// I colori dell’aspetto: OKLCH, spettri permessi e nomi. Uno spettro è un elenco di zone {h:[da,a], c:[da,a], l:[da,a]}: tinta in gradi, croma e luminosità; il croma può cambiare con la luce, a gradini [[l, da, a], …].
export const rgb = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16));
const esa = (v) => '#' + v.map((x) => Math.round(Math.max(0, Math.min(255, x))).toString(16).padStart(2, '0')).join(''), piatto = (v) => ((v /= 255) > .04045 ? ((v + .055) / 1.055) ** 2.4 : v / 12.92), curvo = (v) => 255 * (v > .0031308 ? 1.055 * v ** (1 / 2.4) - .055 : 12.92 * v);
/** Da «#rrggbb» a [L, a, b] di OKLab. */
export function oklab(h) { const [r, g, b] = rgb(h).map(piatto), l = Math.cbrt(.4122214708 * r + .5363325363 * g + .0514459929 * b), m = Math.cbrt(.2119034982 * r + .6806995451 * g + .1073969566 * b), s = Math.cbrt(.0883024619 * r + .2817188376 * g + .6299787005 * b); return [.2104542553 * l + .793617785 * m - .0040720468 * s, 1.9779984951 * l - 2.428592205 * m + .4505937099 * s, .0259040371 * l + .7827717662 * m - .808675766 * s]; }
const lineare = (L, a, b) => { const l = (L + .3963377774 * a + .2158037573 * b) ** 3, m = (L - .1055613458 * a - .0638541728 * b) ** 3, s = (L - .0894841775 * a - 1.291485548 * b) ** 3; return [4.0767416621 * l - 3.3077115913 * m + .2309699292 * s, -1.2684380046 * l + 2.6097574011 * m - .3413193965 * s, -.0041960863 * l - .7034186147 * m + 1.707614701 * s]; };
export const oklch = (h) => { const [L, a, b] = oklab(h); return { l: L, c: Math.hypot(a, b), h: (Math.atan2(b, a) * 180 / Math.PI + 360) % 360 }; };
/** Da OKLCH a «#rrggbb»; se lo schermo non ce la fa si abbassa il croma, non la tinta. */
export function daOklch(l, c, h) { const t = h * Math.PI / 180; let q; for (let k = 0; k < 24; k++, c *= .92) { q = lineare(l, c * Math.cos(t), c * Math.sin(t)); if (q.every((v) => v > -.0005 && v < 1.0005)) break; } return esa(q.map((v) => curvo(Math.max(0, v)))); }
export const distanza = (a, b) => { const p = oklab(a), q = oklab(b); return Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]); };

const giro = (d) => ((d % 360) + 360) % 360, ampia = (z) => (z.h[1] - z.h[0] >= 360 ? 360 : giro(z.h[1] - z.h[0]) || 360), stretto = (v, [a, b]) => Math.max(a, Math.min(b, v));
/** I limiti del croma di una zona a una certa luce. */
function croma({ c }, l) { if (!Array.isArray(c[0])) return c; const n = Math.max(1, c.findIndex((q) => q[0] >= l)), [a, b] = l > c.at(-1)[0] ? [c.at(-1), c.at(-1)] : [c[n - 1], c[n]], t = b[0] > a[0] ? stretto((l - a[0]) / (b[0] - a[0]), [0, 1]) : 0; return [a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]; }
/** Il colore più vicino dentro una zona. */
function inZona(o, z) { const da = giro(o.h - z.h[0]), w = ampia(z), h = da <= w ? o.h : da - w < 360 - da ? z.h[1] : z.h[0]; const l = stretto(o.l, z.l); return { l, c: stretto(o.c, croma(z, l)), h: giro(h) }; }
const scarto = (o, p) => { const t = (o.h - p.h) * Math.PI / 180; return Math.hypot(o.l - p.l, Math.sqrt(Math.max(0, o.c * o.c + p.c * p.c - 2 * o.c * p.c * Math.cos(t)))); };
/** Vero se il colore sta nello spettro, con la tolleranza dell’arrotondamento. */
export const dentro = (hex, spettro) => { const o = oklch(hex); return spettro.some((z) => scarto(o, inZona(o, z)) < .012); };
/** Il colore stesso se è permesso, se no il più vicino che lo è. */
export function riporta(hex, spettro) { if (dentro(hex, spettro)) return hex; const o = oklch(hex), p = spettro.map((z) => inZona(o, z)).sort((a, b) => scarto(o, a) - scarto(o, b))[0]; return daOklch(p.l, p.c, p.h); }
/** Un punto del campo: x lungo le zone messe in fila, y dal chiaro allo scuro, forza dal croma più basso al più alto. */
export function punto(spettro, x, y, forza) { const larghe = spettro.map((z) => Math.max(40, ampia(z))), tot = larghe.reduce((a, b) => a + b, 0); let p = Math.max(0, Math.min(.99999, x)) * tot, i = 0; while (p >= larghe[i]) p -= larghe[i++]; const z = spettro[i], u = p / larghe[i]; const l = z.l[1] + (z.l[0] - z.l[1]) * Math.max(0, Math.min(1, y)), [c0, c1] = croma(z, l); return daOklch(l, c0 + (c1 - c0) * Math.max(0, Math.min(1, forza)), giro(z.h[0] + u * ampia(z))); }
/** Dove cade un colore nel campo: {x, y, forza}. */
export function trova(spettro, hex) {
  const o = oklch(hex), larghe = spettro.map((z) => Math.max(40, ampia(z))), tot = larghe.reduce((a, b) => a + b, 0); let meglio = 0, d = 9; spettro.forEach((z, i) => { const s = scarto(o, inZona(o, z)); if (s < d) { d = s; meglio = i; } });
  const z = spettro[meglio], p = inZona(o, z), prima = larghe.slice(0, meglio).reduce((a, b) => a + b, 0), q = (v, [a, b]) => (b > a ? (v - a) / (b - a) : 0); return { x: (prima + Math.min(1, giro(p.h - z.h[0]) / ampia(z)) * larghe[meglio]) / tot, y: 1 - q(p.l, z.l), forza: q(p.c, croma(z, p.l)) };
}
/** Come si chiama un colore: il più vicino fra quelli pronti, con «più chiaro» o «più scuro». */
export function nomeColore(hex, pronti) { let nome = '', d = 9, l = 0; for (const [n, t] of Object.values(pronti)) { const q = distanza(hex, t); if (q < d) { d = q; nome = n; l = oklab(t)[0]; } } const s = oklab(hex)[0] - l; return d < .02 ? nome : nome + (s > .06 ? ', più chiaro' : s < -.06 ? ', più scuro' : ', di un altro tono'); }
/** La zona attorno a due colori vicini, per le squame dei draghi. */
export function attorno(...l) { const o = l.map(oklch), c = o.map((x) => x.c), grigio = Math.max(...c) < .03, L = o.map((x) => x.l), H = o.map((x) => x.h), giri = Math.max(...H) - Math.min(...H) > 180 ? H.map((h) => (h > 180 ? h - 360 : h)) : H; return [{ h: grigio ? [0, 360] : [giro(Math.min(...giri) - 10), giro(Math.max(...giri) + 10)], c: grigio ? [0, .035] : [Math.max(.01, Math.min(...c) - .025), Math.max(...c) + .03], l: [Math.max(.2, Math.min(...L) - .05), Math.min(.97, Math.max(...L) + .06)] }]; }
