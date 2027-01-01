// Un GitHub finto su questo computer: le versioni, gli archivi dei contenuti, gli aggiornamenti. E le cartelle di prova già piene.
import { execFileSync } from 'node:child_process';
import { createReadStream, existsSync, linkSync, mkdirSync, mkdtempSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import http from 'node:http';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { pausa } from './finestra.mjs';

export const RADICE = fileURLToPath(new URL('../../../', import.meta.url)), ARCHIVI = path.join(RADICE, 'progetto/lavori/contenuti'), ELENCO = path.join(RADICE, 'avventura/contenuti.json'), MB = 1e6;
export const leggi = (f) => JSON.parse(readFileSync(f)), cartella = (nome) => mkdtempSync(path.join(tmpdir(), `merenvale-${nome}-`));
const porta = () => new Promise((ok) => { const s = http.createServer().listen(0, '127.0.0.1', () => { const { port } = s.address(); s.close(() => ok(port)); }); });

/** g.passo: byte al secondo. g.versioni: l’elenco delle Release, oppure un codice di errore. g.cartelle: dove si cercano i file. */
export async function github() {
  const PORTA = await porta(); let server = null;
  const g = {
    passo: 400 * MB, versioni: 404, cartelle: [ARCHIVI], richieste: [], mandati: 0, indirizzo: `http://127.0.0.1:${PORTA}`,
    spegni: () => new Promise((ok) => { if (!server) return ok(); server.closeAllConnections(); server.close(ok); server = null; }),
    accendi: () => new Promise((ok) => { server = http.createServer(async (q, r) => {
      if (/^\/repos\/[\w-]+\/[\w.-]+\/releases\?/.test(q.url)) { g.richieste.push({ url: q.url, da: 0, testate: q.headers }); return typeof g.versioni === 'number' ? r.writeHead(g.versioni, g.versioni === 403 ? { 'x-ratelimit-remaining': '0' } : {}).end('{"message":"no"}') : r.writeHead(200).end(JSON.stringify(g.versioni)); }
      const m = /^\/[\w-]+\/[\w.-]+\/releases\/download\/([\w.-]+)\/([\w.-]+)$/.exec(q.url), f = m && g.cartelle.flatMap((d) => [path.join(d, m[1], m[2]), path.join(d, m[2])]).find(existsSync), da = +(/bytes=(\d+)-/.exec(q.headers.range || '')?.[1] || 0); g.richieste.push({ url: q.url, da, testate: q.headers }); if (!f) return r.writeHead(404).end();
      const n = statSync(f).size; if (da >= n && da) return r.writeHead(416).end(); r.writeHead(da ? 206 : 200, { 'Content-Length': n - da, ...(da && { 'Content-Range': `bytes ${da}-${n - 1}/${n}` }) });
      try { for await (const b of createReadStream(f, { start: da, highWaterMark: 262144 })) { if (r.destroyed) return; g.mandati += b.length; if (!r.write(b)) await new Promise((ok) => { const via = () => { r.off('drain', via).off('close', via); ok(); }; r.on('drain', via).on('close', via); }); await pausa(b.length / g.passo * 1000); } r.end(); } catch { /* l’app se n’è andata */ }
    }).listen(PORTA, '127.0.0.1', ok); }),
  }; return g;
}
/** Mette nei dati di prova i contenuti di `elenco`, come se fossero già stati scaricati. */
export function riempi(dati, elenco = ELENCO, archivi = ARCHIVI) {
  for (const g of leggi(elenco).gruppi) { const d = path.join(dati, 'contenuti', g.nome); mkdirSync(d, { recursive: true }); for (const a of g.archivi) linkSync(path.join(archivi, a.nome), path.join(d, a.nome)); writeFileSync(path.join(d, 'elenco.json'), JSON.stringify(g)); }
}
/** Un elenco dei contenuti fatto con l’attrezzo vero in una cartella a parte. `file`: percorso in avventura/ → contenuto. `da`: l’elenco a cui si aggiunge. */
export function elencoFinto(file, { da, gruppi = ['immagini'], uscita } = {}) {
  const d = cartella('contenuti'), archivi = path.join(d, 'progetto/lavori/contenuti'); mkdirSync(archivi, { recursive: true }); mkdirSync(path.join(d, 'avventura'));
  if (da) { writeFileSync(path.join(d, 'avventura/contenuti.json'), readFileSync(da)); for (const g of leggi(da).gruppi) for (const a of g.archivi) linkSync(path.join(ARCHIVI, a.nome), path.join(archivi, a.nome)); }
  for (const [f, b] of Object.entries(file)) { mkdirSync(path.dirname(path.join(d, 'avventura', f)), { recursive: true }); writeFileSync(path.join(d, 'avventura', f), b); }
  for (const g of gruppi) execFileSync('node', [path.join(RADICE, 'progetto/attrezzi/contenuti.mjs'), 'crea', g, ...(uscita ? [uscita] : [])], { cwd: d, env: { ...process.env, MERENVALE_VERO: '' } });
  return { elenco: path.join(d, 'avventura/contenuti.json'), archivi };
}
