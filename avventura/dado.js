// Il dado delle prove: un d20 di vetro a piombo lanciato in una conca di bronzo. Per il fato dei viaggi due d10, decine e unità. Il numero arriva già deciso: qui si vede soltanto.
// Il lancio è una simulazione vera; siccome un icosaedro ruotato di una sua simmetria si muove allo stesso modo, prima di partire si gira il dado così che in alto finisca il numero voluto.

/* ---------- geometria (funzioni pure) ---------- */
const FI = (1 + Math.sqrt(5)) / 2, piu = (a, b, k = 1) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k], per = (a, k) => [a[0] * k, a[1] * k, a[2] * k], punto = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const croce = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], lungo = (a) => Math.hypot(a[0], a[1], a[2]), unita = (a) => per(a, 1 / lungo(a)), limita = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x)), dolce = (x) => { x = limita(x); return x * x * (3 - 2 * x); };
/** Quaternioni [x, y, z, w]. */
export const perQ = (a, b) => [a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1], a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0], a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3], a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2]];
const normaQ = (q) => { const l = Math.hypot(...q); return q.map((x) => x / l); }, asseQ = (a, r) => { const s = Math.sin(r / 2); return [a[0] * s, a[1] * s, a[2] * s, Math.cos(r / 2)]; };
export const gira = (q, v) => { const t = per(croce(q, v), 2); return piu(piu(v, t, q[3]), croce(q, t)); };
const traQ = (a, b, k) => { const s = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3] < 0 ? -1 : 1; return normaQ(a.map((x, i) => x + (b[i] * s - x) * k)); };
/** Quaternione della rotazione che porta gli assi x, y, z su a, b, c. */
function daAssi(a, b, c) {
  const m = [[a[0], b[0], c[0]], [a[1], b[1], c[1]], [a[2], b[2], c[2]]], t = m[0][0] + m[1][1] + m[2][2]; if (t > 0) { const s = Math.sqrt(t + 1) * 2; return [(m[2][1] - m[1][2]) / s, (m[0][2] - m[2][0]) / s, (m[1][0] - m[0][1]) / s, s / 4]; }
  const i = m[0][0] > m[1][1] && m[0][0] > m[2][2] ? 0 : m[1][1] > m[2][2] ? 1 : 2, j = (i + 1) % 3, k = (i + 2) % 3, s = Math.sqrt(1 + m[i][i] - m[j][j] - m[k][k]) * 2, q = [0, 0, 0, (m[k][j] - m[j][k]) / s]; q[i] = s / 4; q[j] = (m[j][i] + m[i][j]) / s; q[k] = (m[k][i] + m[i][k]) / s; return q;
}
export const VERTICI = [[0, 1, FI], [0, 1, -FI], [0, -1, FI], [0, -1, -FI], [1, FI, 0], [1, -FI, 0], [-1, FI, 0], [-1, -FI, 0], [FI, 0, 1], [-FI, 0, 1], [FI, 0, -1], [-FI, 0, -1]].map(unita);
/** Chi sta accanto a chi in un d20 vero. */
const VICINI = { 1: [7, 13, 19], 2: [12, 18, 20], 3: [16, 17, 19], 4: [11, 14, 18], 5: [13, 15, 18], 6: [9, 14, 16], 7: [1, 15, 17], 8: [10, 16, 20], 9: [6, 11, 19], 10: [8, 12, 17], 11: [4, 9, 13], 12: [2, 10, 15], 13: [1, 5, 11], 14: [4, 6, 20], 15: [5, 7, 12], 16: [3, 6, 8], 17: [3, 7, 10], 18: [2, 4, 5], 19: [1, 3, 9], 20: [2, 8, 14] };
/** Le 20 facce: la i e la i+10 sono opposte. `su` è il verso in cui si legge il numero, `n` la normale, `v` i vertici. */
export const FACCE = (() => {
  const lato = lungo(piu(VERTICI[0], VERTICI[2], -1)), f = [], accanto = (a, b) => Math.abs(lungo(piu(VERTICI[a], VERTICI[b], -1)) - lato) < 1e-6;
  for (let a = 0; a < 12; a++) for (let b = a + 1; b < 12; b++) for (let c = b + 1; c < 12; c++) if (accanto(a, b) && accanto(b, c) && accanto(a, c)) f.push({ v: [a, b, c], n: unita(piu(piu(VERTICI[a], VERTICI[b]), VERTICI[c])) });
  const meta = []; for (const x of f) if (!meta.some((y) => punto(x.n, y.n) < -0.999)) meta.push(x); const tutte = [...meta, ...meta.map((x) => f.find((y) => punto(x.n, y.n) < -0.999))];
  const lati = tutte.map((x) => tutte.flatMap((y, j) => (x.v.filter((k) => y.v.includes(k)).length === 2 ? [j] : []))), numeri = Array(20).fill(0);
  const metti = (i, n) => { // assegna i numeri rispettando i vicini
    numeri[i] = n; if (lati[i].every((j) => !numeri[j] || VICINI[n].includes(numeri[j]))) { const p = numeri.findIndex((m, j) => !m && lati[j].some((k) => numeri[k])); if (p < 0) return true; const q = lati[p].map((k) => numeri[k]).find(Boolean); for (const m of VICINI[q]) if (!numeri.includes(m) && metti(p, m)) return true; } numeri[i] = 0; return false;
  };
  metti(0, 20); return tutte.map((x, i) => ({ ...x, numero: numeri[i], su: unita(piu(VERTICI[x.v[0]], x.n, -punto(VERTICI[x.v[0]], x.n))), accanto: lati[i] }));
})();
/** Distanza delle facce dal centro (i vertici stanno a 1). */
export const APOTEMA = punto(VERTICI[FACCE[0].v[0]], FACCE[0].n);
export const D20 = { vertici: VERTICI, facce: FACCE, apotema: APOTEMA };
/** Il d10: dieci aquiloni attorno a due punte, dodici vertici anche lui. La faccia i e la i+5 sono opposte e sommano a 9. */
export const D10 = (() => {
  const k = Math.cos(Math.PI / 5), h = (1 - k) / (1 + k), r = Math.sqrt(1 - h * h), giro = Array.from({ length: 10 }, (_, i) => [r * Math.cos((i * Math.PI) / 5), r * Math.sin((i * Math.PI) / 5), i % 2 ? -h : h]), vertici = [...giro, [0, 0, 1], [0, 0, -1]];
  const faccia = (i, punta, numero) => { const v = [punta, (i + 9) % 10, i, (i + 1) % 10], a = vertici[punta], n0 = unita(croce(piu(vertici[v[1]], a, -1), piu(vertici[v[3]], a, -1))), n = punto(n0, a) < 0 ? per(n0, -1) : n0; return { v, n, numero, su: unita(piu(a, n, -punto(a, n))) }; };
  const sopra = [0, 6, 4, 2, 8].map((n, j) => faccia(2 * j + 1, 10, n)), facce = [...sopra, ...sopra.map((f, j) => faccia((2 * j + 6) % 10, 11, 9 - f.numero))]; return { vertici, facce, apotema: punto(vertici[10], facce[0].n) };
})();
const facciaDi = (n, s = D20) => s.facce.find((f) => f.numero === n);
/** La faccia che guarda in alto. */
export const inAlto = (q, s = D20) => s.facce.reduce((a, f) => { const z = gira(q, f.n)[2]; return z > a.z ? { z, numero: f.numero, f } : a; }, { z: -2 });
const assi = (n, su) => daAssi(croce(su, n), su, n), contrario = (q) => [-q[0], -q[1], -q[2], q[3]];
/** Le simmetrie del dado che mettono il numero voluto dove ora sta la faccia `f`: tre per il d20, una per il d10. */
export function simmetrie(f, numero, s = D20) { const g = facciaDi(numero, s), da = contrario(assi(g.n, g.su)); return (s === D20 ? f.v.map((k) => unita(piu(VERTICI[k], f.n, -punto(VERTICI[k], f.n)))) : [f.su]).map((su) => perQ(assi(f.n, su), da)); }
/** Azimut da cui il numero in alto si legge dritto. */
const azimut = (q, numero, s) => { const u = gira(q, facciaDi(numero, s).su); return Math.atan2(-u[0], u[1]); };

/* ---------- la conca e il moto ---------- */
/** Fondo piano, parete a calotta, orlo piatto, e il tavolo su cui poggia. Il raggio del dado è 1. */
export const CONCA = (() => { const fondo = 2.35, orlo = 4.35, alta = 1.9, labbro = 4.85, tavolo = -0.22, c = (orlo * orlo + alta * alta - fondo * fondo) / (2 * alta); return { fondo, orlo, alta, labbro, tavolo, c, s: Math.hypot(fondo, c) }; })();
const G = 95, INERZIA = 0.29, ATTRITO = 0.3, RIMBALZO = 0.42, PASSO = 1 / 480, OGNI = 4, DURATA = 1.8;
export const caso = (seme) => () => { seme = (seme + 0x6d2b79f5) | 0; let t = Math.imul(seme ^ (seme >>> 15), 1 | seme); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };

/** Un lancio libero: restituisce i fotogrammi, o null se un dado esce, resta di traverso o non si ferma. Tutto in scalari: si prova decine di volte prima di ogni lancio. */
function simula(corpi, solido) {
  const { vertici, apotema } = solido, fili = corpi.map(() => []), { fondo, c: alto, s: raggio, orlo, alta } = CONCA, segna = () => corpi.forEach((b, i) => fili[i].push({ p: [...b.p], q: [...b.q] })); let fermo = 0; const urti = []; // gli urti veri, per il suono: {t, v, p, i}, uno solo per dado ogni 14 ms
  const urta = (k, v, i, p, vetro) => { const t = k * PASSO, u = urti.findLast((x) => x.i === i && x.vetro === vetro); if (u && t - u.t < .014) { if (v > u.v) u.v = v; } else urti.push({ t, v, i, vetro, p: [p[0], p[1], p[2]] }); };
  for (let k = 0; k < 2.9 / PASSO; k++) {
    if (k % OGNI === 0) segna(); let mosso = false;
    for (const { p, q, v, w } of corpi) {
      v[2] -= G * PASSO; let tocchi = 0, giu = 0, gx = 0, gy = 0, gz = 0; const [a, b, c, d] = q, xx = 1 - 2 * (b * b + c * c), xy = 2 * (a * b - c * d), xz = 2 * (a * c + b * d), yx = 2 * (a * b + c * d), yy = 1 - 2 * (a * a + c * c), yz = 2 * (b * c - a * d), zx = 2 * (a * c - b * d), zy = 2 * (b * c + a * d), zz = 1 - 2 * (a * a + b * b);
      for (let i = 0; i < 12; i++) {
        const e = vertici[i], rx = xx * e[0] + xy * e[1] + xz * e[2], ry = yx * e[0] + yy * e[1] + yz * e[2], rz = zx * e[0] + zy * e[1] + zz * e[2], x = p[0] + rx, y = p[1] + ry, z = p[2] + rz; let nx = 0, ny = 0, nz = 1, sotto = z;
        const rr = x * x + y * y;
        if (rr > fondo * fondo) { const l = Math.sqrt(rr + (z - alto) * (z - alto)); sotto = raggio - l; if (rr > orlo * orlo && (z > alta || z - alta > sotto)) sotto = z - alta; else { nx = -x / l; ny = -y / l; nz = (alto - z) / l; } }
        if (sotto > 0) continue; tocchi++; if (sotto < giu) { giu = sotto; gx = nx; gy = ny; gz = nz; }
        const vx = v[0] + w[1] * rz - w[2] * ry, vy = v[1] + w[2] * rx - w[0] * rz, vz = v[2] + w[0] * ry - w[1] * rx, vn = vx * nx + vy * ny + vz * nz; if (vn >= 0) continue; if (vn < -1.5) urta(k, -vn, corpi.findIndex((x) => x.p === p), p, false);
        const ax = ry * nz - rz * ny, ay = rz * nx - rx * nz, az = rx * ny - ry * nx, jn = (-(1 + (vn < -3 ? RIMBALZO : 0)) * vn) / (1 + (ax * ax + ay * ay + az * az) / INERZIA); let jx = nx * jn, jy = ny * jn, jz = nz * jn, tx = vx - nx * vn, ty = vy - ny * vn, tz = vz - nz * vn; const lt = Math.sqrt(tx * tx + ty * ty + tz * tz);
        if (lt > 1e-5) { tx /= -lt; ty /= -lt; tz /= -lt; const bx = ry * tz - rz * ty, by = rz * tx - rx * tz, bz = rx * ty - ry * tx, jt = Math.min(ATTRITO * jn, lt / (1 + (bx * bx + by * by + bz * bz) / INERZIA)); jx += tx * jt; jy += ty * jt; jz += tz * jt; }
        v[0] += jx; v[1] += jy; v[2] += jz; w[0] += (ry * jz - rz * jy) / INERZIA; w[1] += (rz * jx - rx * jz) / INERZIA; w[2] += (rx * jy - ry * jx) / INERZIA;
      }
      p[0] -= gx * giu * 0.35; p[1] -= gy * giu * 0.35; p[2] -= gz * giu * 0.35; const e = punto(v, v) + INERZIA * punto(w, w), freno = 1 - (tocchi ? (e < 14 ? 5 : 0.55) : 0) * PASSO; for (let i = 0; i < 3; i++) { v[i] *= freno; w[i] *= freno; }
      if (e > 0.5 || p[2] > apotema + 0.03) mosso = true;
    }
    for (let i = 0; i < corpi.length; i++) for (let j = i + 1; j < corpi.length; j++) { // due dadi si urtano come sfere che li contengono
      const a = corpi[i], b = corpi[j], s = piu(b.p, a.p, -1), l = lungo(s); if (l >= 2.06) continue; const n = per(s, 1 / l), vn = punto(piu(b.v, a.v, -1), n), f = vn < 0 ? -0.72 * vn : 0; for (let h = 0; h < 3; h++) { a.p[h] += (n[h] * (l - 2.06)) / 2; b.p[h] += (n[h] * (2.06 - l)) / 2; a.v[h] -= n[h] * f; b.v[h] += n[h] * f; } if (f > 0.4) { mosso = true; urta(k, f * 1.4, i, a.p, true); }
    }
    for (const b of corpi) { for (let i = 0; i < 3; i++) b.p[i] += b.v[i] * PASSO; const l = lungo(b.w); if (l > 1e-6) b.q = normaQ(perQ(asseQ(per(b.w, 1 / l), l * PASSO), b.q)); if (k * PASSO > 0.3 && Math.hypot(b.p[0], b.p[1]) > orlo - 0.35) return null; }
    if (mosso) fermo = 0; else if (++fermo > 10) { segna(); return corpi.every((b) => inAlto(b.q, solido).z > 0.995 && Math.hypot(b.p[0], b.p[1]) < fondo - 0.5) ? { fili, urti, dura: (k + 1) * PASSO } : null; }
  }
  return null;
}
const ruotaZ = (q, a) => perQ([0, 0, Math.sin(a / 2), Math.cos(a / 2)], q), giraZ = (p, a) => [p[0] * Math.cos(a) - p[1] * Math.sin(a), p[0] * Math.sin(a) + p[1] * Math.cos(a), p[2]];

/** Dove aspettano i dadi prima del lancio: sul tavolo, accanto alla conca. */
const attesa = (n, lato, r, s) => { const a = -Math.PI / 2 - lato * (1.02 + 0.1 * r()); return Array.from({ length: n }, (_, i) => [Math.cos(a - lato * 0.36 * i) * 6.35, Math.sin(a - lato * 0.36 * i) * 6.35, CONCA.tavolo + s.apotema]); };
/** Dritto su una faccia a caso, girato come capita. */
const poggiato = (r, s) => { const f = s.facce[Math.floor(r() * s.facce.length)]; return ruotaZ(contrario(assi(f.n, f.su)), r() * 6.283); };
/** Il gesto della mano: da fermo `a` alla partenza `b` con velocità `v` in `t` secondi, passando sopra il bordo. */
const gesto = (a, b, v, t, spinta, x) => { const y = x * x, z = y * x, h = 3 * y - 2 * z; return [0, 1, 2].map((i) => a[i] + (b[i] - a[i]) * h + spinta[i] * (z - 2 * y + x) + v[i] * t * (z - y)); };
/** Quanto un dado (visto come sfera) si tiene lontano dal bordo e dal fianco della conca mentre è fuori. */
export const margine = (p) => { const r = Math.hypot(p[0], p[1]); return r < CONCA.orlo ? 9 : p[2] > CONCA.alta ? Math.hypot(Math.max(0, r - CONCA.labbro), p[2] - CONCA.alta) : r - CONCA.labbro; };

/**
 * Prepara un lancio che finisce coi numeri dati. `vale` è il dado da mostrare dritto; `da` (posizioni e versi in mano) e `verso` sono quelli scelti trascinando; `tace` sono altri numeri da non mostrare in partenza.
 * Restituisce { dura, fili: [[{p, q}]], az, giri }: `az` è l’angolo da cui guardare alla fine.
 */
export function prepara(numeri, { seme = 1, vale = 0, da = null, verso = null, tace = [], prove = 90, solido = D20 } = {}) {
  const r = caso(seme), tra = (a, b) => a + (b - a) * r(), lato = r() < 0.5 ? 1 : -1, fermi = da ? da.map((x) => x.p) : attesa(numeri.length, lato, r, solido), venti = solido === D20, zitti = [...numeri, ...tace], alto = CONCA.alta + 1.25; let meglio = null, buoni = 0;
  for (let k = 0; k < prove * 4 && (k < prove || !meglio) && buoni < (venti ? 14 : 24); k++) {
    let vel = tra(18, 24), dir, p0, dietro; const ang = -Math.PI / 2 - lato * tra(0.5, 0.85), r0 = CONCA.orlo + 0.1;
    if (verso) { // dalla mano, nella direzione del gesto; se mancherebbe la conca la si corregge
      const h = fermi[0], lh = Math.hypot(h[0], h[1]), v = Math.atan2(verso[1], verso[0]) + tra(-0.22, 0.22); dir = [Math.cos(v), Math.sin(v), 0]; vel *= limita(Math.hypot(...verso), 0.8, 1.15); if (lh <= r0) vel *= 0.65; let b = h[0] * dir[1] - h[1] * dir[0]; // già sopra la conca: più piano, o salterebbe fuori
      if (lh > 1.5 && ((k > 50 && !buoni) || punto([h[0], h[1], 0], dir) > 0 || Math.abs(b) > 3)) { b = (b < 0 ? -1 : 1) * Math.min(tra(1.6, 3), lh * 0.7); const c = Math.atan2(-h[1], -h[0]) + Math.asin(b / lh) * -1; dir = [Math.cos(c), Math.sin(c), 0]; b = h[0] * dir[1] - h[1] * dir[0]; }
      const m = -punto([h[0], h[1], 0], dir), s = lh > r0 ? Math.max(1.6, m - Math.sqrt(Math.max(0, r0 * r0 - b * b))) : 1.6; p0 = [h[0] + dir[0] * s, h[1] + dir[1] * s, alto]; const l = Math.hypot(p0[0], p0[1]); if (l > r0) p0 = [(p0[0] * r0) / l, (p0[1] * r0) / l, alto]; const fianco = fermi[1] ? unita(piu([fermi[1][0], fermi[1][1], 0], [h[0], h[1], 0], -1)) : dir, dove = [per(dir, -1), fianco, dir, unita(piu(fianco, dir, -1.01))][k % 4]; dietro = (i) => piu(p0, dove, 2.15 * i);
    } else { const s = tra(0.65, 0.95); p0 = [Math.cos(ang) * r0, Math.sin(ang) * r0, alto]; dir = [-Math.cos(ang) * Math.cos(s) - lato * Math.sin(ang) * Math.sin(s), -Math.sin(ang) * Math.cos(s) + lato * Math.cos(ang) * Math.sin(s), 0]; dietro = (i) => giraZ(p0, -lato * 0.52 * i); }
    const di = [-dir[1], dir[0], 0], T = 0.24, passi = Math.round(T / PASSO / OGNI), mani = [];
    const corpi = numeri.map((_, i) => {
      const p = dietro(i), v = giraZ([dir[0] * vel, dir[1] * vel, tra(-3, 1)], verso ? 0 : -lato * 0.52 * i), w = piu(per(di, vel * tra(0.5, 1)), [tra(-6, 6), tra(-6, 6), tra(-6, 6)]), q0 = da ? da[i].q : poggiato(r, solido), lw = lungo(w), asse = per(w, 1 / lw), a = fermi[i], spinta = [0, 0, (alto - a[2]) * 2.4];
      const gira0 = (x) => normaQ(perQ(asseQ(asse, (lw * T * x * x) / 2), q0)); mani.push(Array.from({ length: passi }, (_, j) => ({ p: gesto(a, p, v, T, spinta, j / passi), q: gira0(j / passi) }))); return { p: [...p], v, w, q: gira0(1) };
    });
    if (mani.some((m) => m.some((x) => margine(x.p) < 1)) || mani.some((m, i) => mani.some((o, j) => j > i && m.some((x, h) => lungo(piu(x.p, o[h].p, -1)) < 2)))) continue;
    const l = simula(corpi, solido); if (!l || l.dura < 1.15 || l.dura > 2.5 || l.fili.some((f) => f.some((x) => margine(x.p) < 0.98))) continue; l.fili.forEach((f, i) => f.unshift(...mani[i])); l.dura += passi * OGNI * PASSO; for (const u of l.urti) u.t = (u.t + passi * OGNI * PASSO) / l.dura; // da qui in poi una frazione del lancio
    // dritta la faccia: prima con le tre simmetrie, poi girando appena il punto di vista; in partenza né sopra né verso chi guarda ci dev’essere il risultato
    const scelte = l.fili.map((f, i) => { const u = f.at(-1), s = simmetrie(inAlto(u.q, solido).f, numeri[i], solido); return s.map((q) => ({ q, a: azimut(perQ(u.q, q), numeri[i], solido) })).filter(({ q }) => { const z = perQ(f[0].q, q); return da || !solido.facce.some((g) => (venti ? zitti.includes(g.numero) : g.numero === numeri[i]) && (gira(z, g.n)[2] > 0.99 || punto(gira(z, g.n), [0, -0.59, 0.81]) > 0.8)); }).sort((x, y) => Math.abs(x.a) - Math.abs(y.a))[0]; }); if (scelte.some((x) => !x)) continue; buoni++; const az = venti ? scelte[vale]?.a ?? 0 : Math.atan2(scelte.reduce((s, x) => s + Math.sin(x.a), 0), scelte.reduce((s, x) => s + Math.cos(x.a), 0)); // due cifre si leggono insieme: si guarda da metà strada
    let giri = 0; const f = l.fili[0]; for (let i = passi; i < f.length; i++) { const a = f[i - 1].p, b = f[i].p; if (Math.hypot(b[0], b[1]) > 0.8) giri += Math.atan2(a[0] * b[1] - a[1] * b[0], a[0] * b[0] + a[1] * b[1]); }
    const voto = Math.abs(l.dura - DURATA - 0.1) * 1.2 + Math.abs(az) * 1.1 + scelte.reduce((t, x) => t + (venti ? Math.max(0, Math.abs(x.a - az) - 0.35) * 0.5 : (1 - Math.cos(x.a - az)) * 9), 0) + Math.max(0, 6.5 - Math.abs(giri)) * 0.35 + r() * 0.25; if (!meglio || voto < meglio.voto) meglio = { voto, l, scelte, az, giri };
  }
  if (!meglio) { const l = posa(numeri, { seme, solido }); l.fili.forEach((f, i) => f.unshift({ p: fermi[i], q: poggiato(r, solido) })); return l; } // non capita: dal tavolo si passa direttamente al risultato
  const { l, scelte, az, giri } = meglio, fili = l.fili.map((f, i) => {
    const u = f.at(-1), alto = gira(u.q, inAlto(u.q, solido).f.n), asse = croce(alto, [0, 0, 1]), s = lungo(asse), fine = perQ(s > 1e-6 ? asseQ(per(asse, 1 / s), Math.asin(limita(s))) : [0, 0, 0, 1], u.q), z = solido.apotema, m = f.length - 1, coda = Math.min(18, m);
    return f.map((x, k) => { const c = dolce((k - m + coda) / coda); return { p: [x.p[0], x.p[1], x.p[2] + (z - u.p[2]) * c], q: perQ(c ? (k === m ? fine : traQ(x.q, perQ(perQ(fine, contrario(u.q)), x.q), c)) : x.q, scelte[i].q) }; }); // l’ultimo soffio appiana i centesimi rimasti
  });
  return { dura: limita(l.dura, 1.7, 2.15), fili, az, giri, urti: l.urti };
}
/** Dadi già fermi, senza lancio. */
export function posa(numeri, { seme = 1, solido = D20 } = {}) {
  const r = caso(seme), n = numeri.length, d = n > 1 ? 1.06 / Math.sin(Math.PI / n) : 0;
  return { dura: 0, az: 0, giri: 0, fili: numeri.map((m, i) => { const g = facciaDi(m, solido), a = Math.PI + (i * 2 * Math.PI) / n, q = ruotaZ(contrario(assi(g.n, g.su)), (r() - 0.5) * 0.3); return [{ p: [Math.cos(a) * d, Math.sin(a) * d, solido.apotema], q }]; }) };
}
/** Posizione e verso di un dado a `k` (da 0 a 1) del lancio. */
export function istante(filo, k) { const x = limita(k) * (filo.length - 1), i = Math.min(filo.length - 1, Math.floor(x)), j = Math.min(filo.length - 1, i + 1), a = filo[i], b = filo[j]; return i === j ? a : { p: piu(a.p, piu(b.p, a.p, -1), x - i), q: traQ(a.q, b.q, x - i) }; }

/* ---------- il disegno: raggi nel vetro e sul bronzo ---------- */
const VS = `#version 300 es
in vec2 a; void main() { gl_Position = vec4(a, 0., 1.); }`;
const FS = `#version 300 es
precision highp float; out vec4 esce;
uniform vec2 uR; uniform vec3 uOcc, uDx, uSu, uAv; uniform float uFoc, uT, uAp; uniform int uN, uVale, uDieci, uTre, uSegni[3]; // uDieci: le coppie di facce opposte, 10 o 5; con un limite costante il compilatore srotola tutto e ci mette secondi
uniform vec3 uP[3]; uniform mat3 uM[3]; uniform vec4 uS[3]; // luce, gelo, ombra, vetro del portento
uniform vec3 uFN[10]; uniform vec4 uFU[20]; uniform vec3 uAnelli[3]; uniform vec3 uCentro; // xy e luce
uniform float uAcqua, uCrepa, uOrlo, uBuio, uMira; uniform vec3 uCrepaA, uCrepaB, uCrepaN; uniform sampler2D uNumeri, uRumore;
#define AP uAp
const float FONDO = ${CONCA.fondo.toFixed(4)}, ORLO = ${CONCA.orlo.toFixed(4)}, ALTA = ${CONCA.alta.toFixed(4)}, LABBRO = ${CONCA.labbro.toFixed(4)}, TAVOLO = ${CONCA.tavolo.toFixed(4)}, CC = ${CONCA.c.toFixed(5)}, SS = ${CONCA.s.toFixed(5)};
const vec3 LUCE = vec3(-.46, .38, .80);
// livelli di dettaglio sempre espliciti: dentro i cicli i gradienti automatici non si possono usare
vec3 N(vec2 p, float l) { return textureLod(uRumore, p, l).rgb; }
float R(vec2 p) { return N(p, 0.).r; }
/** La stanza riflessa: una finestra calda in alto a sinistra, un filo freddo a destra. */
vec3 stanza(vec3 d, float ruvido) {
  vec3 c = mix(vec3(.030, .022, .017), vec3(.15, .10, .062), smoothstep(-.2, 1., d.z)); float k = dot(d, normalize(LUCE));
  c += vec3(1.5, 1.12, .70) * smoothstep(.93 - ruvido * .9, .985 + ruvido * .02, k) * (1. - ruvido * .55); c += vec3(.09, .15, .21) * smoothstep(.45 - ruvido * .3, 1., dot(d, normalize(vec3(.85, .1, .32)))); return c;
}
/** Entrata e uscita di un raggio nel solido; le facce sono indici di uFU. */
bool taglia(vec3 o, vec3 d, out float t0, out float t1, out int f0, out int f1) {
  t0 = -1e5; t1 = 1e5; f0 = 0; f1 = 0;
  for (int i = 0; i < uDieci; i++) { float a = dot(uFN[i], d), b = dot(uFN[i], o); if (abs(a) < 1e-6) a = 1e-6; float p = (-AP - b) / a, q = (AP - b) / a; int g = i + uDieci, h = i; if (a < 0.) { float s = p; p = q; q = s; g = i; h = i + uDieci; } if (p > t0) { t0 = p; f0 = g; } if (q < t1) { t1 = q; f1 = h; } }
  return t0 < t1 && t1 > 0.;
}
/** Da dentro: la faccia da cui il raggio esce e a che distanza. */
int esci(vec3 o, vec3 d, out float t) { int f = 0; t = 9.; for (int i = 0; i < uDieci; i++) { float a = dot(uFN[i], d), b = dot(uFN[i], o), s = a < 0. ? -1. : 1., q = (AP - b * s) / max(abs(a), 1e-5); if (q < t) { t = q; f = a < 0. ? i + uDieci : i; } } return f; }
vec3 normale(int f) { return f < uDieci ? uFN[f] : -uFN[f - uDieci]; }
/** Distanza dallo spigolo più vicino e normale della faccia al di là. */
float spigolo(vec3 x, int f, out vec3 altra) { float m = -1.; altra = vec3(0.); int g = f < uDieci ? f : f - uDieci; if (uDieci < 10) { float d = 9.; for (int i = 0; i < uDieci; i++) if (i != g) { float s = dot(uFN[i], x), c = dot(uFN[i], uFN[g]), q = (AP - abs(s)) / sqrt(max(1. - c * c, 1e-4)); if (q < d) { d = q; altra = uFN[i] * sign(s); } } return d; } for (int i = 0; i < uDieci; i++) if (i != g) { float s = dot(uFN[i], x); if (abs(s) > m) { m = abs(s); altra = uFN[i] * sign(s); } } return (AP - m) / .6667; }
vec2 sulla(vec3 x, int f) { vec3 s = uFU[f].xyz; return vec2(dot(x, cross(s, normale(f))), dot(x, s)); }
/** Il vetro di una faccia: rgb = colore che passa, a = piombo. */
vec4 vetrata(vec3 x, int f, float sf, float tinta, float gelo, out float bordo, out float interno, out vec3 altra) {
  vec2 p = sulla(x, f); bordo = spigolo(x, f, altra); float punta = max(p.y, max(-.5 * p.y + .866 * p.x, -.5 * p.y - .866 * p.x)); if (uDieci < 10) punta = .365 + .13 - bordo; interno = abs(punta - .365); float h = fract(sin(float(f) * 12.99 + 4.) * 43758.5), k = fract(h * 7.31);
  bool angolo = punta > .365; vec3 c = angolo ? mix(vec3(.80, .13, .018), vec3(.95, .26, .025), k) : mix(vec3(.98, .40, .035), vec3(1., .60, .10), h);
  if (tinta > 0.) c = mix(c, angolo ? mix(vec3(.10, .08, .72), vec3(.22, .10, .85), k) : mix(vec3(.05, .28, .95), vec3(.13, .47, 1.), h), tinta);
  float g = dot(c, vec3(.3, .55, .15)); c = mix(c, vec3(.20, .36, .44) * (g * .55 + .10), gelo);
  vec3 r = N(p * .55 + h * 5., 0.).rgb; float macchia = r.r * .6 + N(p * 1.7 + k * 3., 1.2).g * .4; c *= .50 + 1.0 * macchia; c = mix(c, c * c * 1.2, .35 * r.b);
  float w = .036, l = max(1. - smoothstep(w - sf, w + sf, bordo), 1. - smoothstep(.013 - sf, .013 + sf, interno)); return vec4(c, l);
}
/** Quanta ombra fanno i dadi verso la luce: il vetro ne lascia passare un poco, colorata. */
vec3 ombra(vec3 x, out float vicino) {
  vec3 o = vec3(1.); vicino = 1.; vec3 L = normalize(LUCE);
  for (int i = 0; i < uN; i++) { vec3 v = x - uP[i]; float l2 = dot(v, v); if (l2 > 30.) continue; vicino *= 1. - .80 * exp(-max(sqrt(l2) - .72, 0.) * 2.6); float b = dot(v, L), q = l2 - b * b; if (b > 0. || q > 1.) continue; float a, z; int f, g; if (taglia(v * uM[i], L * uM[i], a, z, f, g)) { vec3 c = mix(mix(vec3(.55, .20, .04), vec3(.05, .16, .5), uS[i].w), vec3(.06), max(uS[i].y, uS[i].z)); o *= mix(vec3(1.), c * (.35 + .5 * uS[i].x), smoothstep(0., .75, z - a)); } }
  return o;
}
/** La luce accesa dentro il vetro proietta la vetrata sul bronzo. */
vec3 lanterna(vec3 x, vec3 n) {
  vec3 s = vec3(0.); for (int i = 0; i < uN; i++) { float l = uS[i].x - .3; if (l <= 0.) continue; vec3 v = x - uP[i]; float d2 = dot(v, v), d = sqrt(d2); vec3 u = (v / d) * uM[i]; float m = -1.; int f = 0; for (int k = 0; k < uDieci; k++) { float a = dot(uFN[k], u); if (abs(a) > m) { m = abs(a); f = a > 0. ? k : k + uDieci; } }
    float b, w; vec3 z; vec4 c = vetrata(u * AP / m, f, .02 + .035 * d, uS[i].w, uS[i].y, b, w, z); s += c.rgb * (1. - .9 * c.a) * l * (.35 + .65 * max(dot(-v / d, n), 0.)) * 2.3 / (.42 + d2 * .95); } return s;
}
vec3 bronzo(vec3 x, vec3 n, vec3 rd, bool labbro, vec3 om, float vic) {
  float r = length(x.xy), a = atan(x.y, x.x); vec2 e = x.xy / max(r, 1e-4); vec3 rad = vec3(e, 0.), g = N(x.xy * .19, 0.) , fine = N(vec2(r * 1.9, a * .16), 2.).rgb;
  float solco = 0., oro = 0.; // tornitura, incisioni e verderame
  float c1 = abs(r - FONDO) - .035, c2 = abs(r - 1.15), c3 = abs(r - 1.27); solco = max(1. - smoothstep(0., .035, c1), max(1. - smoothstep(.008, .03, c2), .6 * (1. - smoothstep(.006, .022, c3))));
  if (labbro) { float w = r - (ORLO + .25) - .075 * sin(a * 26.), v = r - (ORLO + .25) + .075 * sin(a * 26.); float i = max(1. - smoothstep(.012, .034, abs(w)), 1. - smoothstep(.012, .034, abs(v))); solco = i; oro = i; }
  else { float b = r - 3.55; float i = max(1. - smoothstep(.01, .032, abs(b - .16)), 1. - smoothstep(.01, .032, abs(b + .16))); float s = fract(a * 9.5493 / 1.) - .5; float t = 1. - smoothstep(.018, .045, abs(abs(s) * .36 + b * .62 - .045)); i = max(i, t * step(abs(b), .15)); solco = max(solco, i * .85); oro = max(oro, i); }
  vec3 m = normalize(n + rad * ((fine.r - .5) * .11) + vec3((g.rg - .5) * .20 + (N(x.xy * .47, 0.).rb - .5) * .16, 0.)); float ruv = .38 + .22 * g.b;
  float anello = 0.; for (int i = 0; i < uTre; i++) { float q = length(x.xy - uCentro.xy) - uAnelli[i].x; float f = uAnelli[i].y; anello += f * (exp(-q * q * 95.) + .28 * exp(-max(-q, 0.) * 2.3) * step(q, 0.)); m = normalize(m + rad * f * .22 * sin(q * 17.) * exp(-q * q * 3.)); }
  vec3 metallo = mix(vec3(.46, .235, .078), vec3(.68, .39, .145), g.r); float verde = smoothstep(.52, .98, g.g * .8 + .34 * solco + .16 * smoothstep(2.3, 3.4, r) * fine.b); metallo = mix(metallo, vec3(.075, .17, .135), verde * .6);
  vec3 L = normalize(LUCE), h = normalize(L - rd), t = normalize(cross(vec3(0., 0., 1.), rad) + 1e-5); float nl = max(dot(m, L), 0.); vec3 rf = reflect(rd, m);
  float ht = dot(h, t), hn = max(dot(h, m), 0.), aniso = sqrt(max(1. - ht * ht, 0.)); float sp = pow(hn, 30.) * .8 + pow(aniso, 70.) * smoothstep(.5, 1., hn) * .75;
  float faro = exp(-dot(x.xy - vec2(-.5, .5), x.xy - vec2(-.5, .5)) * .055) * (1. - uBuio); vec3 c = metallo * (.030 + .15 * nl * om * faro) + metallo * stanza(rf, ruv) * (.25 + .5 * faro) * mix(vec3(.45), vec3(1.), om) + metallo * vec3(1., .82, .58) * sp * 1.15 * om * faro * (1. - verde * .7);
  c *= vic; c *= 1. - .74 * solco; c *= (.90 + .20 * fine.g) * (.80 + .40 * N(vec2(r * 7.3, a * .32), 1.).r) * (.86 + .28 * N(x.xy * 1.3, .5).g); if (uS[uVale].x > .3 || uN > 1) c += (metallo * 1.5 + .06) * lanterna(x, m) * (1. - .5 * solco) * (.4 + .6 * vic);
  c += vec3(1., .58, .17) * (anello * (.55 + .7 * solco) + oro * uOrlo * (labbro ? 1.15 : .45) + oro * anello * 1.3); return c;
}
/** Il primo punto lungo il raggio; w: 0 tavolo, 1 dentro la conca o sull’orlo, 2 fianco esterno. */
vec4 conca(vec3 o, vec3 d, out vec3 n, out bool labbro) {
  labbro = false; n = vec3(0., 0., 1.); vec3 x = o + d * ((ALTA - o.z) / d.z), c = o - vec3(0., 0., CC); float r = o.z > ALTA ? length(x.xy) : 0., b = dot(c, d), q = dot(c, c);
  if (r > LABBRO) { float h = b * b - q + (SS + .24) * (SS + .24); if (h > 0.) { x = o + d * (-b - sqrt(h)); if (x.z < ALTA && x.z > TAVOLO) { n = normalize(x - vec3(0., 0., CC)); return vec4(x, 2.); } } return vec4(o + d * ((TAVOLO - o.z) / d.z), 0.); }
  if (r > ORLO) { labbro = true; float k = (r - ORLO) / (LABBRO - ORLO) * 2. - 1.; n = normalize(vec3(x.xy / r * (k * k * k * .95), 1.)); return vec4(x, 1.); }
  vec3 y = o - d * (o.z / d.z); float l = length(y.xy); if (l < FONDO) { n = normalize(vec3(-y.xy / FONDO * smoothstep(.90, 1., l / FONDO) * .22, 1.)); return vec4(y, 1.); }
  y = o + d * (-b + sqrt(max(b * b - q + SS * SS, 0.))); n = normalize(vec3(0., 0., CC) - y); return vec4(y, 1.);
}
/** Il tavolo: assi di legno scuro, con l’ombra della conca. */
vec3 tavolo(vec3 x, vec3 om, float vic) {
  float r = length(x.xy), asse = x.y / 2.6 + .5, f = fract(asse), v = N(vec2(x.x * .035, x.y * .42) + floor(asse) * .37, 0.).r, w = N(vec2(x.x * .11, x.y * 1.9) + floor(asse) * .61, 1.).g; vec3 L = normalize(LUCE), c = mix(vec3(.040, .024, .014), vec3(.105, .064, .036), v * .65 + w * .35);
  c *= 1. - .75 * (1. - smoothstep(.0, .016, min(f, 1. - f))); float luce = smoothstep(LABBRO - .3, LABBRO + .45, length((x + L * ((ALTA - TAVOLO) / L.z)).xy)); c *= (.20 + .80 * luce * om) * mix(.35, 1., smoothstep(2.6, 5.4, r)) * vic * (1. - .55 * uBuio);
  return c * (.45 + .75 * exp(-r * r * .012)) + vec3(.05, .03, .012) * uOrlo * exp(-max(r - LABBRO, 0.) * 1.6);
}
vec3 sfondo(vec3 o, vec3 d) { vec3 n; bool l; float vic; vec4 x = conca(o, d, n, l); vec3 om = ombra(x.xyz, vic); if (x.w > .5 && x.w < 1.5) return bronzo(x.xyz, n, d, l, om, vic); if (x.w < .5) return tavolo(x.xyz, om, vic); return vec3(.10, .052, .020) * (.12 + .5 * max(dot(n, normalize(LUCE)), 0.)) * vic + vec3(.02, .013, .007) * smoothstep(.0, 1.8, x.z); }
/** Il bronzo visto attraverso il vetro o riflesso: basta una tinta. */
vec3 intorno(vec3 o, vec3 d) { if (d.z > -.03) return stanza(d, .25); vec3 x = o + d * (-o.z / d.z); float r = length(x.xy); return mix(mix(vec3(.17, .088, .034), vec3(.30, .17, .07), R(x.xy * .19)), vec3(.075, .046, .026), smoothstep(4.6, 5.2, r)) * (.45 + .55 * smoothstep(.4, 2.2, r)) + stanza(reflect(d, vec3(0., 0., 1.)), .8) * .12; }
/** Un ramo della crepa: parte da «da» (nel piano della faccia in alto) e corre verso u, assottigliandosi. */
void crepa(vec3 x, vec3 u, vec2 da, float seme, float lunga, float sf, inout vec3 col, inout float luce) {
  vec3 v = x - uCrepaA * da.x - uCrepaB * da.y; float l = dot(v, u), fine = uCrepa * lunga; if (l < 0. || l > fine) return;
  float z = l * 5.5, i = floor(z), largo = dot(v, cross(uCrepaN, u)) + (mix(R(vec2(i * .237 + seme, .3)), R(vec2((i + 1.) * .237 + seme, .3)), z - i) - .5) * .34, vivo = 1. - smoothstep(fine - .12, fine, l), sp = mix(.017, .004, l / fine), linea = (1. - smoothstep(sp, sp + sf * 1.3, abs(largo))) * vivo;
  luce = max(luce, (1. - smoothstep(sp, sp + sf * 1.5, abs(largo - sp * 2.1))) * vivo) * (1. - linea); if (largo > 0.) col *= 1. - .18 * vivo * (1. - smoothstep(0., .12, largo)); col = mix(col, vec3(.004), linea);
}
vec3 vetro(int i, vec3 ro, vec3 rd, float t, int f, float px) {
  vec3 o = (ro - uP[i]) * uM[i], d = rd * uM[i], x = o + d * t, n = normale(f), alt; vec4 s = uS[i]; float bordo, inter, sf = clamp(px * .75 / max(-dot(n, d), .18), .002, .06); vec4 c = vetrata(x, f, sf, s.w, s.y, bordo, inter, alt); c.a = max(c.a, 1. - smoothstep(.05, .17, -dot(n, d))); vec2 p = sulla(x, f);
  vec3 nl = n; float tondo = smoothstep(.05, .0, bordo); nl = normalize(n + alt * tondo * .75); // il piombo è bombato
  vec2 rg = N(p * .42 + float(f) * .37, 0.).gb - .5; vec3 ng = normalize(n + (uFU[f].xyz * rg.x + cross(uFU[f].xyz, n) * rg.y) * .20), w = uM[i] * mix(ng, nl, step(.5, c.a)), L = normalize(LUCE);
  // attraverso
  vec3 q = refract(d, ng, .70); float z; int h = esci(x, q, z); vec3 y = x + q * z, al2; float b2, i2; vec4 dietro = vetrata(y, h, sf + .012, s.w, s.y, b2, i2, al2); vec3 fuoriD = refract(q, -normale(h), 1.42); if (dot(fuoriD, fuoriD) < .1) fuoriD = reflect(q, -normale(h)); vec3 wy = uM[i] * y + uP[i];
  float centro = length(cross(-x, q)), cuore = exp(-centro * centro * 3.6), lume = max(dot(uM[i] * normale(h), -L) * -.5 + .5, 0.);
  float gelo = s.y; vec3 passa = intorno(wy, uM[i] * fuoriD) * 2.1 + vec3(1., .82, .58) * lume * .40 * (1. - .75 * s.y); passa = mix(passa, vec3(.55, .85, 1.) * dot(passa, vec3(.4)), gelo) * (1. - .82 * dietro.a); passa *= mix(vec3(1.), sqrt(max(dietro.rgb, 0.)) * 1.25, .65);
  vec3 acceso = mix(vec3(1., .80, .48), vec3(.62, .80, 1.), s.w) * s.x * (.42 + 1.25 * cuore) * (1. - .42 * dietro.a); vec3 col = c.rgb * (passa + acceso) + c.rgb * c.rgb * s.x * .55; col += vec3(1., .72, .34) * pow(max(s.x - .55, 0.), 1.5) * cuore * .22 * (1. - s.w);
  // numero: vetro chiaro chiuso nel piombo
  vec2 cella = p * 1.26 + .5; float filo = 0.; if (cella.x > .01 && cella.x < .99 && cella.y > .01 && cella.y < .99) { int k = int(uFU[f].w) - 1 + uSegni[i]; vec2 uv = (vec2(float(k % 5), float(k / 5)) + vec2(cella.x, 1. - cella.y)) / vec2(5., 8.); vec2 m = textureGrad(uNumeri, uv, vec2(px * 1.26 / 5., 0.), vec2(0., px * 1.26 / 8. / max(-dot(n, d), .3))).rg; filo = m.g;
    vec3 chiaro = mix(vec3(1., .90, .66), vec3(.80, .90, .92), max(s.y, s.w * .8)); chiaro *= (.62 + .95 * s.x + .25 * cuore * s.x) * (.88 + .24 * rg.x) * (1. - .30 * s.y) * mix(1., .30, uMira * smoothstep(.93, .75, dot(uM[i] * n, vec3(0., 0., 1.)))); col = mix(col, col * .06, m.g); col = mix(col, chiaro, m.r); c.a *= 1. - m.g; }
  // crepa
  float luceCrepa = 0.; if (uCrepa > 0. && i == uVale && dot(x, uCrepaN) > -.6) { crepa(x, uCrepaA, vec2(-.62, .12), 0., 1.75, sf, col, luceCrepa); crepa(x, uCrepaB, vec2(-.05, .10), .3, .95, sf, col, luceCrepa); crepa(x, normalize(uCrepaA * .55 - uCrepaB * .9), vec2(.05, -.06), .6, .8, sf, col, luceCrepa); }
  // piombo e superficie
  float nv = max(dot(-rd, w), 0.), fr = .04 + .96 * pow(1. - nv, 5.); vec3 rf = reflect(rd, w), H = normalize(L - rd); float hh = max(dot(w, H), 0.);
  vec3 piombo = vec3(.020, .019, .020) + vec3(.21, .20, .19) * (max(dot(w, L), 0.) * .28 + stanza(rf, .5) * .75 + pow(hh, 34.) * 1.3); piombo += c.rgb * s.x * .035;
  col = mix(col, piombo, c.a); float lucido = (1. - c.a) * (1. - .5 * filo); col += stanza(rf, .02) * fr * lucido * 1.5 * (1. - .4 * s.y) + vec3(1., .92, .78) * (pow(hh, 190.) * 1.5 + pow(hh, 22.) * .10) * lucido * (1. - .65 * s.y); col += vec3(.75, .92, .95) * luceCrepa * (.35 + .6 * s.x);
  float terra = (ro + rd * t).z; col *= mix(.55, 1., smoothstep(-.05, .55, terra)); return col * mix(1., .20, s.z);
}
vec3 vedi(vec3 ro, vec3 rd) {
  float t = 1e5, u = 0., bt, bu; int k = -1, f = 0, a, b; for (int i = 0; i < uN; i++) { vec3 v = ro - uP[i]; float m = dot(v, rd); if (dot(v, v) - m * m > 1.) continue; if (taglia(v * uM[i], rd * uM[i], bt, bu, a, b) && bt < t && bt > 0.) { t = bt; u = bu; k = i; f = a; } }
  float ta = 1e5, lim = 0.; vec3 y = ro, d = rd, na = vec3(0., 0., 1.); if (uAcqua > 0.) { ta = (uAcqua - ro.z) / rd.z; y = ro + rd * ta; lim = sqrt(max(SS * SS - (uAcqua - CC) * (uAcqua - CC), 0.)); if (length(y.xy) > lim || length((ro + rd * ((ALTA - ro.z) / rd.z)).xy) > ORLO) ta = 1e5; }
  bool bagnato = ta < t; if (bagnato) { vec2 o1 = N(y.xy * .11 + uT * vec2(.013, .009), 0.).rg - .5, o2 = N(y.xy * .23 - uT * vec2(.011, .016), 0.).gb - .5; na = normalize(vec3((o1 + o2 * .6) * .16, 1.)); d = refract(rd, na, .75); }
  vec3 c; if (k >= 0) c = vetro(k, ro, rd, t, f, t / uFoc); else c = sfondo(bagnato ? y : ro, d);
  if (bagnato) { // sotto il velo d’acqua
    float prof = k >= 0 ? min(t - ta, 1.) : uAcqua / max(-d.z, .2); c = c * vec3(.62, .85, 1.1) * exp(-vec3(8.5, 4.9, 3.1) * (prof + .10)) + vec3(.0008, .0036, .0060); vec3 rf = reflect(rd, na), rs = stanza(rf, .0) * .55;
    for (int i = 0; i < uN; i++) { vec3 v = y - uP[i]; float m = dot(v, rf), q = dot(v, v) - m * m; if (m < 0.) rs = mix(vec3(.02, .028, .03), rs, smoothstep(.6, .95, q)); }
    float fr = .02 + .98 * pow(1. - max(dot(-rd, na), 0.), 5.); c = mix(c, rs, clamp(fr * 2.4, 0., 1.)) + vec3(.022, .036, .042) * (1. - smoothstep(0., .05, lim - length(y.xy)));
  }
  return c;
}
void main() {
  vec2 p = (gl_FragCoord.xy - .5 * uR); vec3 rd = normalize(uAv * uFoc + uDx * p.x + uSu * p.y); vec3 c = vedi(uOcc, rd); vec2 q = gl_FragCoord.xy / uR;
  c = max(c, 0.); c = c * (1. + c * .16) / (1. + c * .72); c = pow(c, vec3(1. / 2.2)); q -= .5; c *= 1. - .85 * smoothstep(.18, .80, dot(q, q) * 1.5); esce = vec4(c + (fract(sin(dot(gl_FragCoord.xy, vec2(12.9, 78.2))) * 43758.) - .5) / 255., 1.);
}`;

/** I numeri del d20, poi le unità e le decine dei d10, in un foglio solo: rosso il segno, verde il piombo che lo contorna. */
function foglioNumeri() {
  const L = 256, t = document.createElement('canvas'), g = t.getContext('2d'); t.width = L * 5; t.height = L * 8; g.fillStyle = '#000'; g.fillRect(0, 0, t.width, t.height); g.textAlign = 'center'; g.textBaseline = 'alphabetic'; g.lineJoin = 'round';
  for (let k = 1; k <= 40; k++) { const n = k <= 20 ? k : k <= 30 ? k - 21 : (k - 31 || '0') + '0', x = ((k - 1) % 5) * L + L / 2, y = Math.floor((k - 1) / 5) * L + L / 2, due = n > 9 || n === '00'; g.font = `700 ${due ? 128 : 150}px Cambria, "Palatino Linotype", "Times New Roman", serif`; const m = g.measureText(n), b = y + (m.actualBoundingBoxAscent - m.actualBoundingBoxDescent) / 2 + (due ? 6 : 0), segno = (che) => { che === 'f' ? g.fillText(n, x, b) : g.strokeText(n, x, b); if (n === 6 || n === 9) { g.beginPath(); g.rect(x - 30, b + 15, 60, 9); che === 'f' ? g.fill() : g.stroke(); } }; g.globalCompositeOperation = 'source-over'; g.strokeStyle = g.fillStyle = '#0f0'; g.lineWidth = 17; segno('s'); segno('f'); g.globalCompositeOperation = 'lighter'; g.fillStyle = '#f00'; segno('f'); }
  return t;
}
/** Rumore morbido che si ripete, tre canali. */
function foglioRumore() {
  const N = 256, d = new Uint8Array(N * N * 4), r = caso(11); for (let c = 0; c < 3; c++) { const v = new Float32Array(N * N); for (const [m, p] of [[8, 0.42], [16, 0.27], [32, 0.17], [64, 0.09], [128, 0.05]]) { const g = Float32Array.from({ length: m * m }, r); for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) { const a = (x * m) / N, b = (y * m) / N, i = Math.floor(a), j = Math.floor(b), u = dolce(a - i), w = dolce(b - j), q = (k, l) => g[(l % m) * m + (k % m)]; v[y * N + x] += p * ((q(i, j) * (1 - u) + q(i + 1, j) * u) * (1 - w) + (q(i, j + 1) * (1 - u) + q(i + 1, j + 1) * u) * w); } } for (let i = 0; i < N * N; i++) d[i * 4 + c] = 255 * limita((v[i] - 0.5) * 1.7 + 0.5); }
  for (let i = 3; i < d.length; i += 4) d[i] = 255; return d;
}
const UNIFORMI = ['uR', 'uOcc', 'uDx', 'uSu', 'uAv', 'uFoc', 'uT', 'uN', 'uVale', 'uP', 'uM', 'uS', 'uFN', 'uFU', 'uAnelli', 'uCentro', 'uAcqua', 'uCrepa', 'uOrlo', 'uCrepaA', 'uCrepaB', 'uCrepaN', 'uNumeri', 'uRumore', 'uDieci', 'uTre', 'uBuio', 'uMira', 'uAp', 'uSegni'];
let motore = null, senzaGL = false;
/** Una tela e un contesto soli, riusati da tutte le prove. Senza WebGL si disegna in 2D. */
function accendi() {
  if (motore) return motore; const tela = document.createElement('canvas'), gl = senzaGL ? null : tela.getContext('webgl2', { alpha: false, antialias: false, powerPreference: 'high-performance' }); if (!gl) return (motore = { tela, g: tela.getContext('2d') });
  const pezzo = (tipo, testo) => { const s = gl.createShader(tipo); gl.shaderSource(s, testo); gl.compileShader(s); return s; }, prog = gl.createProgram(), pezzi = [pezzo(gl.VERTEX_SHADER, VS), pezzo(gl.FRAGMENT_SHADER, FS)]; for (const s of pezzi) gl.attachShader(prog, s); gl.bindAttribLocation(prog, 0, 'a'); gl.linkProgram(prog); const parallelo = gl.getExtension('KHR_parallel_shader_compile');
  const m = { tela, gl, prog, u: null, pronto: () => !parallelo || gl.getProgramParameter(prog, parallelo.COMPLETION_STATUS_KHR) };
  m.avvia = () => { // solo quando serve: chiedere l’esito prima fermerebbe la pagina
    if (m.u) return; if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) throw new Error('Il disegno del dado non parte: ' + pezzi.map((s) => gl.getShaderInfoLog(s)).join(' ') + gl.getProgramInfoLog(prog)); gl.useProgram(prog); m.u = Object.fromEntries(UNIFORMI.map((n) => [n, gl.getUniformLocation(prog, n)]));
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0); const an = gl.getExtension('EXT_texture_filter_anisotropic');
    [[() => gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, foglioNumeri()), gl.CLAMP_TO_EDGE, 'uNumeri'], [() => gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 256, 256, 0, gl.RGBA, gl.UNSIGNED_BYTE, foglioRumore()), gl.REPEAT, 'uRumore']].forEach(([carica, bordo, nome], i) => { gl.activeTexture(gl.TEXTURE0 + i); gl.bindTexture(gl.TEXTURE_2D, gl.createTexture()); carica(); gl.generateMipmap(gl.TEXTURE_2D); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, bordo); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, bordo); if (an) gl.texParameterf(gl.TEXTURE_2D, an.TEXTURE_MAX_ANISOTROPY_EXT, 4); gl.uniform1i(m.u[nome], i); });
    gl.uniform1i(m.u.uTre, 3);
  };
  tela.addEventListener('webglcontextlost', () => { if (motore === m) motore = null; m.perso?.(); }, { once: true }); return (motore = m);
}
const matrice = (q) => [...gira(q, [1, 0, 0]), ...gira(q, [0, 1, 0]), ...gira(q, [0, 0, 1])];
/** Le facce del solido, solo quando cambia. */
function carica(m, solido) { if (m.solido === solido) return; m.solido = solido; const { gl, u } = m, f = solido.facce, n = f.length / 2; gl.uniform1i(u.uDieci, n); gl.uniform1f(u.uAp, solido.apotema); gl.uniform3fv(u.uFN, f.slice(0, n).flatMap((x) => x.n)); gl.uniform4fv(u.uFU, f.flatMap((x) => [...x.su, x.numero + (solido === D10 ? 1 : 0)])); }
function disegnaGL(m, s) {
  const { gl, u, tela } = m, { cam, solido = D20 } = s; carica(m, solido); gl.uniform1iv(u.uSegni, s.dadi.map((_, i) => (solido === D20 ? 0 : i ? 20 : 30))); gl.viewport(0, 0, tela.width, tela.height); gl.uniform2f(u.uR, tela.width, tela.height); gl.uniform3fv(u.uOcc, cam.occhio); gl.uniform3fv(u.uDx, cam.dx); gl.uniform3fv(u.uSu, cam.su); gl.uniform3fv(u.uAv, cam.av); gl.uniform1f(u.uFoc, cam.foc * tela.height); gl.uniform1f(u.uT, s.t); gl.uniform1i(u.uN, s.dadi.length); gl.uniform1i(u.uVale, s.vale);
  gl.uniform3fv(u.uP, s.dadi.flatMap((d) => d.p)); gl.uniformMatrix3fv(u.uM, false, s.dadi.flatMap((d) => matrice(d.q))); gl.uniform4fv(u.uS, s.dadi.flatMap((d) => d.s)); gl.uniform3fv(u.uAnelli, s.anelli.flat()); gl.uniform3fv(u.uCentro, s.centro); gl.uniform1f(u.uAcqua, s.acqua); gl.uniform1f(u.uCrepa, s.crepa); gl.uniform1f(u.uOrlo, s.orlo); gl.uniform1f(u.uBuio, s.buio); gl.uniform1f(u.uMira, s.mira);
  const f = facciaDi(s.dadi[s.vale].n, solido); gl.uniform3fv(u.uCrepaN, f.n); gl.uniform3fv(u.uCrepaA, unita(piu(croce(f.su, f.n), f.su, 0.55))); gl.uniform3fv(u.uCrepaB, unita(piu(f.su, croce(f.su, f.n), -0.55))); gl.drawArrays(gl.TRIANGLES, 0, 3);
}
/** Riserva senza WebGL: le stesse forme, piatte. */
function disegna2D(m, s) {
  const { g, tela } = m, { cam, solido = D20 } = s, W = tela.width, H = tela.height, F = cam.foc * H, vedi = (p) => { const v = piu(p, cam.occhio, -1), z = punto(v, cam.av); return [W / 2 + (punto(v, cam.dx) / z) * F, H / 2 - (punto(v, cam.su) / z) * F]; }, giro = (r, z) => { g.beginPath(); for (let i = 0; i <= 72; i++) g.lineTo(...vedi([Math.cos((i / 72) * 2 * Math.PI) * r, Math.sin((i / 72) * 2 * Math.PI) * r, z])); g.closePath(); };
  g.setTransform(1, 0, 0, 1, 0, 0); g.fillStyle = '#2b211a'; g.fillRect(0, 0, W, H); for (const [r, z, c] of [[CONCA.fondo + 0.5, CONCA.tavolo, '#1a110b'], [CONCA.labbro, CONCA.alta, '#a0713a'], [CONCA.orlo, CONCA.alta, '#4a2f19'], [CONCA.fondo, 0, '#6d4825']]) { giro(r, z); g.fillStyle = c; g.fill(); } if (s.acqua > 0) { giro(CONCA.fondo + s.acqua, s.acqua); g.fillStyle = '#10262ae0'; g.fill(); }
  for (const a of s.anelli) if (a[1] > 0.02) { giro(a[0], 0.02); g.strokeStyle = `rgba(255,200,110,${a[1]})`; g.lineWidth = H / 90; g.stroke(); }
  for (const d of [...s.dadi].sort((a, b) => b.p[1] - a.p[1])) for (const f of solido.facce) {
    const n = gira(d.q, f.n), c = piu(d.p, n, solido.apotema); if (punto(n, piu(cam.occhio, c, -1)) <= 0) continue; const v = f.v.map((k) => vedi(piu(d.p, gira(d.q, solido.vertici[k])))), l = 24 + 26 * Math.max(0, punto(n, unita([-0.46, 0.38, 0.8]))) + 14 * d.s[0]; g.beginPath(); v.forEach((p) => g.lineTo(...p)); g.closePath(); g.fillStyle = `hsl(${d.s[3] ? 215 : 34} ${80 - 70 * d.s[1]}% ${l * (1 - 0.7 * d.s[2])}%)`; g.fill(); g.strokeStyle = '#15110e'; g.lineWidth = H / 110; g.lineJoin = 'round'; g.stroke();
    const su = gira(d.q, f.su), dx = croce(su, n), o = vedi(c), a = vedi(piu(c, dx, 0.1)), b = vedi(piu(c, su, -0.1)); g.save(); g.setTransform((a[0] - o[0]) / 10, (a[1] - o[1]) / 10, (b[0] - o[0]) / 10, (b[1] - o[1]) / 10, o[0], o[1]); g.font = '700 42px Cambria, serif'; g.textAlign = 'center'; g.textBaseline = 'middle'; g.lineWidth = 6; const t = f.numero + (solido === D10 && d === s.dadi[0] ? '0' : f.numero === 6 || f.numero === 9 ? '.' : ''); g.strokeText(t, 0, 3); g.fillStyle = '#fff2d0'; g.fillText(t, 0, 3); g.restore();
  }
}

/* ---------- la prova ---------- */
/**
 * Mette il dado nel contenitore. dadi: i numeri usciti; vale: quale conta (-1 nessuno); portento: numero messo al posto del tiro; fermo: senza movimento.
 * Per i suoni manda dal contenitore `dado:urto` {forza, posizione, vetro, fra} e `dado:esito` {numero, riuscita}.
 * `cento`: due d10, `dadi` è [decine, unità]; contano insieme e l’esito può essere null, cioè un numero qualunque.
 * lancia() si risolve quando il dado è fermo, esito(riuscita) accende o spegne il vetro, salta() va alla fine, chiudi() lascia libera la tela.
 */
export function creaDado(contenitore, { dadi, vale = 0, portento = null, fermo = false, lanciato = null, cento = false, seme = Math.floor(Math.random() * 1e9) }) {
  const solido = cento ? D10 : D20, nati = [...dadi], conta = portento ? nati.length : Math.max(0, vale), POSA = portento ? 0.75 : 0; let m, lancio = prepara(nati, { seme, solido, vale: Math.min(conta, nati.length - 1), tace: portento ? [portento] : [] }), fase = 'mano', t0 = 0, tE = 0, riuscita = null, quieto = false, chiuso = false, giro = 0, scala = 2, medie = 0, quadri = [], fine = null, mano = null, ultimo = 0;
  let suonati = 0; const suUrto = (forza, posizione, vetro, fra) => contenitore.dispatchEvent(new CustomEvent('dado:urto', { bubbles: true, detail: { forza, posizione, vetro, fra } }));
  /** Annuncia gli urti dei prossimi 60 ms: così il suono cade nell’istante giusto anche se i fotogrammi vanno piano. */
  const annuncia = () => { const l = lancio.urti || []; for (; suonati < l.length && l[suonati].t * lancio.dura < tempi.volo + 0.06; suonati++) { const u = l[suonati], fra = (u.t * lancio.dura - tempi.volo) * 1000; if (fra > -60) suUrto(Math.min(1, u.v / 17), u.p, u.vetro, Math.max(0, fra)); } };
  const lento = 1, tempi = { volo: lancio.dura, esito: 0 };
  const guarda = (k) => { // k: quanto lo sguardo si è avvicinato
    const f = lancio.fili, ul = f.map((x) => x.at(-1).p), n = ul.length, tutti = portento ? [...ul, luogo()] : ul, me = tutti[conta], c = tutti.reduce((a, b) => piu(a, b), [0, 0, 0]).map((x) => x / tutti.length), z = piu(per(c, tutti.length > 1 ? (cento ? 1 : 0.8) : 0), me, tutti.length > 1 ? (cento ? 0 : 0.2) : 1), largo = Math.max(...tutti.map((p) => Math.hypot(p[0] - z[0], p[1] - z[1]))); const az = lancio.az * k, el = 0.94 + 0.42 * k, lontano = 18.6 * Math.max(1, 1.62 / ((contenitore.clientWidth || 2) / (contenitore.clientHeight || 1))), D = lontano + ((tutti.length > 1 ? 8.7 + largo * 1.2 : 6.7) - lontano) * k, mira = [z[0] * k, z[1] * k - 0.35 * (1 - k), 0.15 + 0.55 * k];
    const av = [Math.sin(az) * -Math.cos(el), Math.cos(az) * Math.cos(el), -Math.sin(el)], dx = [Math.cos(az), Math.sin(az), 0]; return { occhio: piu(mira, av, -D), av, dx, su: croce(dx, av), foc: 1.86 };
  };
  /** Il dado del portento si posa dove gli altri lasciano più spazio. */
  function luogo() { const p = lancio.fili.map((f) => f.at(-1).p); let meglio = [0, 0], d = -1; for (let r = 0; r <= 1.8; r += 0.3) for (let a = 0; a < 6.28; a += 0.2) { const x = [Math.cos(a) * r, Math.sin(a) * r], q = Math.min(...p.map((y) => Math.hypot(y[0] - x[0], y[1] - x[1]))); if (q > d) { d = q; meglio = x; } } return [...meglio, APOTEMA]; }
  /** Tutto ciò che si vede a `v` secondi dal lancio e `e` dall’esito. */
  function scena(v, e) {
    const k = fase === 'mano' ? 0 : lancio.dura ? v / lancio.dura : 1, vicino = fase === 'mano' ? 0 : dolce((v + e - lancio.dura * 0.5) / (lancio.dura * 0.5 + 0.35)), tiro = lancio.fili.map((f, i) => ({ ...istante(f, k), n: nati[i], s: [0.36, 0, 0, cento && i ? 1 : 0] })), giu = portento ? dolce((v - lancio.dura) / POSA) : 0;
    if (mano && fase === 'mano') tiro.forEach((d) => { d.p = piu(d.p, mano.sposta); d.q = perQ(mano.q, d.q); });
    if (portento && v > lancio.dura) { const f = facciaDi(portento), q = ruotaZ(contrario(assi(f.n, f.su)), lancio.az), p = luogo(); tiro.push({ p: [p[0], p[1], p[2] + 4.2 * (1 - giu) ** 2], q: ruotaZ(q, 1.7 * (1 - giu)), n: portento, s: [0.36, 0, 0, 1] }); }
    const s = { t: v + e, solido, vale: Math.min(conta, tiro.length - 1), dadi: tiro, cam: guarda(vicino), anelli: [[0, 0, 0], [0, 0, 0], [0, 0, 0]], centro: [0, 0, 0], acqua: 0, crepa: 0, orlo: 0, buio: 0, mira: vicino };
    if (portento) tiro.forEach((d, i) => { if (i < nati.length) { d.s[0] = 0.36 - 0.3 * giu; d.s[2] = 0.85 * giu; } });
    if (quieto) tiro.forEach((d) => { d.s[0] = 0.36 + 0.3 * dolce(e / 0.45); });
    if (cento && riuscita !== null) { // 1 e 100: due luci che non si confondono con le altre
      const a = dolce(e / 0.45); s.centro = [0, 1, 2].map((i) => (tiro[0].p[i] + tiro[1].p[i]) / 2); s.buio = 0.8 * a;
      if (riuscita) { for (const d of tiro) d.s[0] = 0.36 + 0.8 * a + 0.55 * Math.exp(-((e - 0.34) ** 2) * 14); for (let i = 0; i < 3; i++) { const q = e - 0.12 - i * 0.34; if (q > 0) s.anelli[i] = [0.7 + 6.2 * (1 - Math.exp(-q * 1.9)), 1.2 * Math.exp(-q * 2.1) * dolce(q * 9) * dolce((2.1 - q) / 0.5), 0]; } s.orlo = dolce((e - 0.55) / 0.6); }
      else { for (const d of tiro) { d.s[0] = 0.36 - 0.3 * a; d.s[1] = 0.95 * dolce((e - 0.08) / 0.6); } s.acqua = 0.3 * dolce((e - 0.15) / 1.35); s.crepa = limita((e - 0.05) / 0.32) ** 0.6; }
    } else if (riuscita !== null) {
      const d = tiro[conta], g = tiro[conta].n, a = dolce(e / 0.45); s.centro = [d.p[0], d.p[1], 0]; tiro.forEach((x, i) => { if (i !== conta) { x.s[0] = 0.36 - 0.32 * (portento ? 1 : a); x.s[2] = 0.85 * (portento ? 1 : a); } });
      if (riuscita) { const pieno = g === 20; d.s[0] = 0.36 + (pieno ? 0.80 : 0.62) * a + (pieno ? 0.55 : 0.4) * Math.exp(-((e - 0.34) ** 2) * 14); for (let i = 0; i < (pieno ? 3 : 1); i++) { const q = e - 0.12 - i * 0.34; if (q > 0) s.anelli[i] = [0.7 + 6.2 * (1 - Math.exp(-q * 1.9)), 1.05 * Math.exp(-q * 2.1) * dolce(q * 9) * dolce((2.1 - q) / 0.5) * (pieno ? 1.15 : 1), 0]; } s.orlo = (pieno ? 1 : 0.42) * dolce((e - 0.55) / 0.6); }
      else { d.s[0] = 0.36 - 0.33 * a - (e < 0.4 && e > 0 ? 0.08 * Math.max(0, Math.sin(e * 46)) : 0); d.s[1] = 0.95 * dolce((e - 0.08) / 0.6); s.acqua = 0.36 * dolce((e - 0.15) / 1.35); }
      s.buio = (riuscita ? 0.8 : 0.62) * a; if (g === 1) s.crepa = limita((e - 0.05) / 0.32) ** 0.6;
    }
    return s;
  }
  const DOPO = () => (quieto ? 0.7 : riuscita === null ? 0 : riuscita && (cento || nati.concat(portento || [])[conta] === 20) ? 2.9 : riuscita ? 2.3 : 1.9);
  function dipingi(v, e, s = scala) {
    const c = contenitore, W = c.clientWidth, H = c.clientHeight; if (!W || !H) return; const w = Math.round(W * s), h = Math.round(H * s); if (m.tela.width !== w || m.tela.height !== h) { m.tela.width = w; m.tela.height = h; } const x = scena(v, e); if (!m.gl) return disegna2D(m, x); try { m.avvia(); } catch { senzaGL = true; motore = null; m.tela.remove(); monta(); return dipingi(v, e, s); } disegnaGL(m, x);
  }
  const bello = () => Math.max(2, Math.min(3, window.devicePixelRatio || 1)); // da fermo si disegna fitto e il browser rimpicciolisce: niente scalette
  function monta() { m = accendi(); m.perso = () => { if (!chiuso) { m.tela.remove(); monta(); if (!giro) dipingi(...adesso(), bello()); } }; m.tela.setAttribute('aria-hidden', 'true'); contenitore.prepend(m.tela); }
  function adesso() { return fase === 'mano' ? [0, 0] : fase === 'volo' ? [tempi.volo, 0] : [lancio.dura + POSA, tempi.esito]; }
  /** Un fotogramma; quando non si muove più niente si ferma. */
  function passo(ora) {
    giro = 0; if (chiuso) return; if (!contenitore.isConnected) return; if (m.gl && !m.u && !m.pronto()) { ultimo = 0; giro = requestAnimationFrame(passo); return; } const dt = ultimo ? ora - ultimo : 0; ultimo = ora; if (dt) quadri.push(dt);
    if (dt && dt < 400) { medie = medie ? medie * 0.8 + dt * 0.2 : Math.min(dt, 20); if (medie > 27 && scala > 0.75) { scala = Math.max(0.75, scala * 0.75); medie = 17; } } // il computer è carico: meno punti, stesso ritmo
    let vivo = false; if (fase === 'volo') { if (!t0) t0 = ora; tempi.volo = ((ora - t0) / 1000) * lento; vivo = true; annuncia(); if (tempi.volo >= lancio.dura + POSA) arriva(); } if (fase === 'fermo') { const detto = quieto || riuscita !== null; if (detto && !fermo) { if (!tE) tE = ora; tempi.esito = (ora - tE) / 1000; } vivo = detto ? tempi.esito < DOPO() : !!fine; }
    dipingi(...adesso(), vivo ? scala : bello()); if (vivo) giro = requestAnimationFrame(passo); else ultimo = 0;
  }
  const muovi = () => { if (!giro && !chiuso) giro = requestAnimationFrame(passo); };
  function arriva() { fase = 'fermo'; const f = fine; fine = null; f?.(); }
  monta(); muovi(); const vista = new ResizeObserver(muovi); vista.observe(contenitore);
  // trascinare e lasciare: il dado parte dalla mano, nella direzione del gesto
  const terra = (x, y, z) => { const r = m.tela.getBoundingClientRect(), c = guarda(0), d = piu(piu(per(c.av, c.foc * r.height), c.dx, x - r.x - r.width / 2), c.su, -(y - r.y - r.height / 2)); return piu(c.occhio, d, (z - c.occhio[2]) / d[2]); };
  const BASSO = CONCA.tavolo + solido.apotema, ALTO = CONCA.alta + 1.25;
  /** Il dado sotto il puntatore, con lo scarto in pixel dal suo centro. */
  const sotto = (x) => { const r = m.tela.getBoundingClientRect(), c = guarda(0); for (const f of lancio.fili) { const p = f[0].p, v = piu(p, c.occhio, -1), z = punto(v, c.av), F = c.foc * r.height, a = r.x + r.width / 2 + (punto(v, c.dx) / z) * F - x.clientX, b = r.y + r.height / 2 - (punto(v, c.su) / z) * F - x.clientY; if (Math.hypot(a, b) < (F / z) * 1.12) return { p, scarto: [a, b] }; } return null; };
  const giu = (x) => { if (fase !== 'mano' || fermo || x.button) return; const s = sotto(x); if (!s) return; contenitore.setPointerCapture(x.pointerId); mano = { ...s, sposta: [0, 0, 0], q: [0, 0, 0, 1], orme: [[x.timeStamp, s.p]] }; contenitore.style.cursor = ''; contenitore.classList.add('preso'); };
  const segue = (x) => {
    if (fase !== 'mano') return; if (!mano) { contenitore.style.cursor = !fermo && sotto(x) ? '' : 'pointer'; return; }
    const a = x.clientX + mano.scarto[0], b = x.clientY + mano.scarto[1], t = terra(a, b, BASSO), z = BASSO + (ALTO - BASSO) * dolce(Math.hypot(t[0] - mano.p[0], t[1] - mano.p[1]) / 0.6), u = terra(a, b, z), r = Math.hypot(u[0], u[1]), q = r > 7 ? [(u[0] * 7) / r, (u[1] * 7) / r, z] : u, s = piu(q, mano.p, -1), d = piu(s, mano.sposta, -1), l = Math.hypot(d[0], d[1]); // sollevato appena si muove, così passa sopra il bordo
    if (l > 1e-3) mano.q = perQ(asseQ([-d[1] / l, d[0] / l, 0], l * 0.6), mano.q); mano.sposta = s; mano.orme.push([x.timeStamp, q]); muovi();
  };
  const lascia = (x) => { if (!mano || fase !== 'mano') return; contenitore.classList.remove('preso'); const o = mano.orme, z = o.at(-1), a = o.find((y) => z[0] - y[0] < 110) || z, d = piu(z[1], a[1], -1), l = Math.hypot(d[0], d[1]), mosso = Math.hypot(...piu(z[1], o[0][1], -1)) > 0.25; if (x.type === 'pointercancel') { mano = null; muovi(); return; } if (mosso && l < 0.3) mano.verso = per(unita([z[1][0], z[1][1] - 0.01, 0]), -1).slice(0, 2); else if (mosso) { mano.verso = [(d[0] / l) * limita(l / 2.5, 0.8, 1.15), (d[1] / l) * limita(l / 2.5, 0.8, 1.15)]; } else mano = null; lanciato?.(); };
  contenitore.addEventListener('pointerdown', giu); contenitore.addEventListener('pointermove', segue); contenitore.addEventListener('pointerup', lascia); contenitore.addEventListener('pointercancel', lascia);
  return {
    lancia() {
      if (fase !== 'mano') return Promise.resolve(); if (mano?.verso) { const l = prepara(nati, { seme: seme + 1, solido, vale: Math.min(conta, nati.length - 1), da: lancio.fili.map((f) => ({ p: piu(f[0].p, mano.sposta), q: perQ(mano.q, f[0].q) })), verso: mano.verso }); if (l.dura) lancio = l; } mano = null; const p = new Promise((ok) => { fine = ok; }); contenitore.style.cursor = ''; fase = 'volo'; t0 = 0; if (fermo) arriva(); muovi(); return p;
    },
    salta() { if (fase === 'volo') { arriva(); muovi(); } },
    esito(ok) { quieto = cento && ok === null; riuscita = quieto ? null : !!ok; contenitore.dispatchEvent(new CustomEvent('dado:esito', { bubbles: true, detail: { numero: cento ? (riuscita ? 20 : 1) : portento || nati[conta], riuscita, quieto } })); tE = 0; if (fermo) tempi.esito = 9; muovi(); },
    chiudi() { if (chiuso) return; chiuso = true; cancelAnimationFrame(giro); giro = 0; vista.disconnect(); m.perso = null; m.tela.remove(); m.tela.width = m.tela.height = 1; fine?.(); fine = null; },
    get stato() { return { fase, gira: !!giro, scala, quadri, dura: lancio.dura, giri: lancio.giri, az: lancio.az, webgl: !!m.gl }; },
    /** Per le prove: disegna un istante preciso. */
    mostra(v, e = 0, ok = null) { cancelAnimationFrame(giro); giro = 0; riuscita = ok; fase = v || e ? 'fermo' : 'mano'; dipingi(v, e, bello()); m.gl?.finish(); },
  };
}
// Il disegno si prepara nei momenti liberi, così il primo lancio non aspetta.
/** Prepara tutto: programma, numeri, superfici e un primo disegno piccolo che nessuno vede. Si può richiamare: se è già pronto non fa niente. */
export function scalda() {
  try {
    const m = accendi(); if (!m.gl || m.caldo || m.tela.isConnected) return; if (!m.u && !m.pronto()) { clearTimeout(m.riprova); m.riprova = setTimeout(scalda, 120); return; } m.avvia(); m.tela.width = m.tela.height = 64; const r = Math.SQRT1_2, zero = [0, 0, 0];
    disegnaGL(m, { t: 0, vale: 0, dadi: [{ p: [0, 0, APOTEMA], q: [0, 0, 0, 1], n: 20, s: [0.36, 0, 0, 0] }], cam: { occhio: [0, -13, 13], dx: [1, 0, 0], su: [0, r, r], av: [0, r, -r], foc: 1.86 }, anelli: [zero, zero, zero], centro: zero, acqua: 0, crepa: 0, orlo: 0, buio: 0, mira: 0 }); m.gl.flush(); m.caldo = true; setTimeout(() => prepara([20]), 50); // anche i conti del lancio, la prima volta, sono lenti
  } catch { /* si riprova al primo dado */ }
}
if (typeof window !== 'undefined') (window.requestIdleCallback || ((f) => setTimeout(f, 1500)))(scalda, { timeout: 5000 });
