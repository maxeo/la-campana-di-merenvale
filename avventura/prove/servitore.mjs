// Per le prove della pagina: il server di gioco vero (avventura-rust) su una cartella temporanea, con uno Studio finto per visioni e ritratti. Uso: node prove/servitore.mjs
import http from 'node:http';
import { spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { chmodSync, cpSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { readFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';
import path from 'node:path';
const { setTimeout, WebSocket, Date } = globalThis; // quelli veri: nelle prove veloci la pagina ne ha di finti
const RADICE = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..'), EXE = process.env.MERENVALE_EXE || path.resolve(RADICE, '../avventura-rust/target/release/merenvale.exe'), aspetta = (ms) => new Promise((ok) => setTimeout(ok, ms));
const FINTI = [['uno', 'Nadira Sol', 'Tiefling', 'Mago', 'Donna adulta', 'hilde.avif'], ['due', 'Bruno <b>Tasso</b>', 'Nano', 'Guerriero', 'Uomo adulto', 'renzo.avif'], ['tre', 'Neutro – Elfa', 'Elfo', '', 'Donna adulta', 'sera.avif'], ['quattro', 'Ilaria Vento', 'Elfo', 'Mago', 'Donna adulta', 'tessa.avif'], ['cinque', 'Dario Vento', 'Elfo', 'Mago', 'Uomo adulto', 'bastiano.avif'], ['sei', 'Gemma Lama', 'Elfo', 'Ladro', 'Donna adulta', 'tea.avif']];
class Rifiuto extends Error { constructor(t, codice = 400) { super(t); this.codice = codice; } }

/** Lo Studio finto: solo ciò che il server di gioco gli chiede. */
function studio(prova, adesso, attendi) {
  const ritratti = new Map();
  const POST = {
    visione(d) { const k = d.partita + '/' + d.evento; if (!d.prompt) throw new Rifiuto('Manca il testo.'); if (!prova.visioni.has(k)) prova.visioni.set(k, adesso() + 1500); return { stato: 'attesa' }; },
    ritratto(d) { const t = String(d.testo || '').trim(); if (t.length < 3 || t.length > 600) throw new Rifiuto('La descrizione va da 3 a 600 caratteri.'); if (!['m', 'f', 'n'].includes(d.genere) || !d.razza || !d.classe) throw new Rifiuto('Mancano genere, razza o classe.'); const i = 'rit' + (ritratti.size + 1); ritratti.set(i, { ...d, testo: t, da: adesso() }); prova.chiesti.push(d); return { id: i }; },
    /** L’inizio di chi si scrive il passato: `prova.inizio` è la risposta, null uno Studio rotto; `prova.lento` quanto ci mette, `prova.insieme` quante domande si sono accavallate. */
    async inizio(d) { prova.passati.push(d); prova.insieme = Math.max(prova.insieme, ++prova.aperte); await attendi(prova.lento); prova.aperte--; if (!prova.inizio) throw new Rifiuto('Il modello non risponde.', 503); return prova.inizio; },
    elimina: () => ({ ok: true }),
  };
  const fase = (r) => { const t = adesso() - r.da; return t < 900 ? 'scrivo' : t < 1900 ? 'attesa' : /guasto/.test(r.testo) ? 'errore' : t < 3200 ? 'disegno' : 'pronto'; };
  const GET = {
    ritratto(q) { const r = ritratti.get(q.id); if (!r) throw new Rifiuto('Ritratto non trovato.', 404); const stato = fase(r); return { stato, file: stato === 'pronto' ? `/file/${q.id}.png` : null, descrizione: r.testo, gemma: true, errore: stato === 'errore' ? 'il disegno si è fermato.' : null }; },
    ritratti: () => ({ ritratti: [...ritratti].filter(([, r]) => fase(r) === 'pronto').reverse().map(([id, r]) => ({ id, file: `/file/${id}.png`, descrizione: r.testo, quando: r.da / 1000, genere: r.genere, razza: r.razza, classe: r.classe })) }),
    visione(q) { const t = prova.visioni.get(q.partita + '/' + q.evento); return !t ? { stato: 'assente', file: null } : adesso() < t ? { stato: 'attesa', file: null } : { stato: 'pronta', file: 'visione.png' }; },
  };
  prova.visione = (u) => GET.visione(Object.fromEntries(new URL(u).searchParams));
  return http.createServer(async (req, res) => {
    const u = new URL(req.url, 'http://127.0.0.1'), manda = (codice, tipo, corpo) => { res.writeHead(codice, { 'Content-Type': tipo, 'Cache-Control': 'no-cache', 'Content-Length': Buffer.byteLength(corpo) }); res.end(corpo); }, json = (o, codice = 200) => manda(codice, 'application/json', JSON.stringify(o));
    try {
      if (u.pathname.startsWith('/file/')) { const f = FINTI.find(([i]) => u.pathname === `/file/${i}.png`)?.[5] || (u.pathname.startsWith('/file/rit') ? 'hilde.avif' : 'conca.jpg'); return manda(200, f.endsWith('.avif') ? 'image/avif' : 'image/jpeg', await readFile(path.join(RADICE, 'img', f))); }
      if (u.pathname === '/api/stato') return json({ personaggi: FINTI.map(([i, nome, razza, classe, aspetto]) => ({ id: i, nome, razza, classe, aspetto, scelta: 'im' + i, neutro: i === 'tre' })), immagini: FINTI.map(([i]) => ({ id: 'im' + i, file: i + '.png' })) });
      const nome = u.pathname.replace('/api/avventura/', ''); if (req.method === 'GET') return GET[nome] ? json(GET[nome](Object.fromEntries(u.searchParams))) : json({ errore: 'Non trovato.' }, 404);
      if (req.headers['x-studio'] !== '1') return json({ errore: 'Accesso negato.' }, 403); let t = ''; for await (const c of req) t += c; return POST[nome] ? json(await POST[nome](JSON.parse(t))) : json({ errore: 'Non trovato.' }, 404);
    } catch (e) { if (e instanceof Rifiuto) json({ errore: e.message }, e.codice); else json({ errore: String(e) }, 500); }
  });
}

/**
 * `campagna`: la storia di prova che la pagina apre ('' per quella vera); `capitolo`: file da usare al posto di capitolo1.json.
 * `partite`: get(id) → stato del posto automatico, valori() → [{quando, stato}], metti(id, stato) lo scrive come se fosse stato salvato; `prova.spegni()` uccide il server, `prova.accendi()` lo riavvia; `prova.blocca(id, si)` impedisce di scrivere il posto automatico, come un disco pieno.
 * `cartella`: ciò che il server deve servire, se non è tutta avventura/; `prova.usa(campagna)` passa a un’altra storia senza riavviare.
 * `adesso` e `attendi`: l’orologio dello Studio finto; `respiro`: quanto si aspetta prima di scrivere una partita. Servono alle prove veloci, che hanno un orologio loro.
 */
export async function creaServitore({ porta = 8195, campagna = '', capitolo, cartella, adesso = Date.now, attendi = aspetta, respiro = 20 } = {}) {
  const casa = mkdtempSync(path.join(tmpdir(), 'merenvale-')), salvataggi = path.join(casa, 'salvataggi'), prova = { spento: true, visioni: new Map(), chiesti: [], passati: [], lento: 0, aperte: 0, insieme: 0, inizio: { inizio: 'fenwald', conosce_brel: false } };
  let base; prova.usa = (c) => { campagna = c; base = c ? path.join(salvataggi, 'prove', c) : path.join(salvataggi, 'partite'); }; prova.usa(campagna);
  let radice = cartella || RADICE; if (capitolo) { radice = path.join(casa, 'avventura'); cpSync(RADICE, radice, { recursive: true, filter: (f) => !/[\\/](salvataggi|storia)$/.test(f) }); cpSync(capitolo, path.join(radice, 'capitolo1.json')); }
  const S = studio(prova, adesso, attendi); await new Promise((ok) => S.listen(0, '127.0.0.1', ok)); let p = null;
  prova.accendi = async () => { p = spawn(EXE, [radice], { env: { ...process.env, MERENVALE_PORTA: porta, MERENVALE_SALVATAGGI: salvataggi, MERENVALE_FRETTA: '1', MERENVALE_STUDIO: S.address().port, MERENVALE_VOCI: process.env.MERENVALE_VOCI || 'no' }, stdio: ['ignore', 'pipe', 'inherit'] }); const q = p; await new Promise((ok, no) => { q.stdout.once('data', ok); q.once('exit', () => no(new Error('Il server di gioco non parte: cargo build --release -p merenvale'))); }); prova.spento = false; };
  prova.spegni = () => new Promise((ok) => { prova.spento = true; if (!p || p.exitCode !== null || p.signalCode) return ok(); p.once('exit', ok); try { p.kill('SIGKILL'); } catch { /* sta già morendo */ } });
  /** Una richiesta al server, come da un’altra finestra. */
  prova.chiedi = (op, d = {}) => new Promise((ok, no) => { const w = new WebSocket(`ws://127.0.0.1:${porta}/gioco`); w.onerror = () => no(new Error('server spento')); w.onopen = () => w.send(JSON.stringify({ ...(campagna && { storia: campagna }), ...d, id: 1, op })); w.onmessage = ({ data }) => { const r = JSON.parse(data); if (!r.attesa) { ok(r); w.close(); } }; });
  const letti = new Map(), testo = (f) => { const k = quando(f), v = letti.get(f); if (v?.k === k) return v.t; const t = readFileSync(f, 'utf8'); letti.set(f, { k, t: createHash('sha256').update(t.slice(65)).digest('hex') === t.slice(0, 64) ? t : '' }); return letti.get(f).t; }; // le prove guardano i salvataggi di continuo: si rileggono solo se sono cambiati
  const quando = (f) => { const s = statSync(f, { throwIfNoEntry: false }); return s ? s.mtimeMs + '/' + s.size : ''; }, copie = (id) => ['a', 'b'].map((c) => path.join(base, id.toLowerCase(), 'auto.' + c)).map((f) => ({ f, q: parseFloat(quando(f)) || 0 })).filter((x) => x.q).sort((x, y) => y.q - x.q);
  /** La copia scritta per ultima, se è intera; se no l’altra. */
  const leggi = (id) => { for (const { f } of copie(id)) try { return JSON.parse(testo(f).slice(65)); } catch { /* a metà scrittura */ } return null; };
  const partite = {
    get: (id) => leggi(id)?.stato, ids: () => (existsSync(base) ? readdirSync(base).filter((i) => !i.startsWith('.')) : []), valori: () => partite.ids().map(leggi).filter(Boolean),
    /** Lo stato della partita salvata più di recente. */
    ultima() { let m = null, q = 0; for (const id of partite.ids()) { const c = copie(id)[0]; if (c && c.q > q) { q = c.q; m = id; } } return m && leggi(m)?.stato; },
    async chiudi(id) { const r = await prova.chiedi('stato', { partita: id }); if (r.ok) await prova.chiedi('chiudi', { partita: id, versione: r.versione }); },
    async metti(id, stato, { titolo = '', luogo = 'Prova' } = {}) { await partite.chiudi(id); mkdirSync(path.join(base, id.toLowerCase()), { recursive: true }); await aspetta(respiro); const ora = Date.now() / 1000, corpo = JSON.stringify({ n: (leggi(id)?.n || 0) + 1, quando: ora, creata: ora, titolo, luogo, ...(campagna && { campagna }), stato }); for (const c of ['a', 'b']) writeFileSync(path.join(base, id.toLowerCase(), 'auto.' + c), createHash('sha256').update(corpo).digest('hex') + '\n' + corpo); },
    /** Come un arresto a metà scrittura. */
    rovina(id) { writeFileSync(path.join(base, id.toLowerCase(), 'auto.a'), 'a metà'); },
    async svuota() { for (const id of partite.ids()) { await partite.chiudi(id); await prova.chiedi('elimina', { partita: id }); } },
  };
  prova.blocca = (id, si) => { for (const c of ['a', 'b']) chmodSync(path.join(base, id.toLowerCase(), 'auto.' + c), si ? 0o444 : 0o666); };
  await prova.accendi();
  return { partite, prova, async chiudi() { await prova.spegni(); S.closeAllConnections(); S.close(); await aspetta(100); rmSync(casa, { recursive: true, force: true }); } };
}
if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) { await creaServitore({ campagna: 'storia-prova' }); console.log('http://127.0.0.1:8195/avventura/?storia=storia-prova'); }
