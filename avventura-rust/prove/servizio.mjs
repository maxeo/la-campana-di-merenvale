// Un server vero per le prove: processo, porta e cartella temporanea suoi. I salvataggi veri non si toccano mai.
// MERENVALE_EXE prova un altro eseguibile.
import { spawn } from 'node:child_process';
import { mkdtempSync, mkdirSync, copyFileSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';
const qui = (p) => fileURLToPath(new URL(p, import.meta.url)), EXE = process.env.MERENVALE_EXE || qui('../target/release/merenvale.exe');
export const aspetta = (ms) => new Promise((ok) => setTimeout(ok, ms));

export async function servizio(porta, altro = {}) {
  const radice = mkdtempSync(join(tmpdir(), 'merenvale-')), s = { radice, porta, salvataggi: join(radice, 'salvataggi') };
  mkdirSync(join(radice, 'prove')); copyFileSync(qui('../tracce/capitolo1.json'), join(radice, 'capitolo1.json')); copyFileSync(qui('../tracce/storia-prova.json'), join(radice, 'prove', 'storia-prova.json')); writeFileSync(join(radice, 'index.html'), '<p>ciao');
  // lo studio finto o nessuno: mai quello vero sulla 8190
  s.lancia = async (p = porta, poi = {}) => { const c = spawn(EXE, [radice], { env: { ...process.env, MERENVALE_PORTA: p, MERENVALE_SALVATAGGI: s.salvataggi, MERENVALE_STUDIO: 9, MERENVALE_VOCI: 'no', ...altro, ...poi }, stdio: ['ignore', 'pipe', 'pipe'] }); c.detto = ''; c.stderr.on('data', (t) => (c.detto += t)); await new Promise((ok, no) => { c.stdout.once('data', ok); c.once('exit', () => no(new Error('il server non parte: ' + c.detto))); }); return c; };
  s.avvia = async () => { s.p = await s.lancia(); };
  s.uccidi = () => new Promise((ok) => { if (!s.p || s.p.exitCode !== null || s.p.signalCode) return ok(); s.p.once('exit', ok); try { s.p.kill('SIGKILL'); } catch { /* sta già morendo */ } });
  s.finestra = () => finestra(porta); s.via = async () => { await s.uccidi(); await aspetta(50); rmSync(radice, { recursive: true, force: true }); }; await s.avvia(); return s;
}
export async function finestra(porta) {
  const w = new WebSocket(`ws://127.0.0.1:${porta}/gioco`), attese = new Map(), sciolti = []; let n = 0; w.binaryType = 'arraybuffer';
  await new Promise((ok, no) => { w.onopen = ok; w.onerror = () => no(new Error('WebSocket rifiutata')); });
  w.onmessage = (e) => { const r = JSON.parse(e.data), a = attese.get(r.id); if (r.attesa) { f.attese++; return; } r.peso = e.data.length; if (a) { attese.delete(r.id); a(r); } else sciolti.shift()?.(r); };
  w.onclose = () => { for (const a of attese.values()) a({ errore: 'finestra caduta', caduta: true }); };
  const f = (op, d = {}) => new Promise((ok) => { if (w.readyState > 1) return ok({ errore: 'finestra caduta', caduta: true }); attese.set(++n, ok); w.send(JSON.stringify({ ...d, id: n, op })); });
  f.attese = 0; f.grezzo = (t) => new Promise((ok) => { sciolti.push(ok); w.send(t); }); f.w = w; f.chiudi = () => w.close(); f.si = async (op, d) => { const r = await f(op, d); assert.ok(r.ok, `${op}: ${r.errore}`); return r; }; return f;
}
/** Le differenze sulla copia della pagina, come dice PROTOCOLLO.md. */
const MOBILI = ['x', 'y', 'pf', 'ca', 'cond', 'az', 'reaz', 'ini', 'spareggio', 'morte', 'auto', 'sveglio', 'stabile', 'morto', 'via', 'ferita', 'salva', 'punisci', 'caduto', 'slot', 'ris'];
export function applica(b, d) {
  const per = new Map(b.unita.map((u) => [u.id, u])); for (const n of d.unita) { const u = per.get(n.id); for (const k of MOBILI) delete u[k]; Object.assign(u, n); } b.unita.push(...(d.nuove || []));
  for (const [k, l] of Object.entries(d.ora)) if (l) b.ora[k] = l; else delete b.ora[k]; for (const k of d.visti) b.visti[k] = 1;
  if (d.registro) { b.log.push(...d.registro.piu); b.log = b.log.slice(b.log.length - d.registro.lunghezza); } for (const k of d.tolti || []) delete b[k]; Object.assign(b, d.campi);
}
/** Una mossa qualunque che la scena accetta. */
export const una = (v) => (v.continua ? { t: 'continua' } : { t: 'scegli', i: v.opzioni.find((o) => !o.chiusa).i });
