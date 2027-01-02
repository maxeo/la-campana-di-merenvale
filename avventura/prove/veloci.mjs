// Le prove della pagina senza browser: lo stesso codice, in Node, con un browser finto e un orologio che salta avanti (finto/); le risposte vengono dal server di gioco vero.
// Uso: node prove/veloci.mjs [gruppo ...]; SOLO=parola per una prova sola; PROCESSI=n per cambiare quanti processi lavorano insieme. Serve cargo build --release -p merenvale.
import { fork } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import net from 'node:net';
import { availableParallelism, tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const QUI = path.dirname(fileURLToPath(import.meta.url)), IO = fileURLToPath(import.meta.url);
const GRUPPI = readdirSync(path.join(QUI, 'veloci')).filter((f) => f !== 'aiuti.mjs').map((f) => f.replace('.mjs', ''));
/** Gruppi di prove lunghe e indipendenti: ognuna può andare in un processo suo. */
const PARTI = { capitoli: 6, fede: 3, inizi: 8, aspetto: 3, creazione: 3, palco: 3, personaggio: 3, incantesimi: 3, plancia: 2, origini: 2, schede: 2 };
if (process.send) await figlio(); else await padre();

/** Distribuisce i gruppi fra pochi processi, ognuno col suo server e la sua cartella di salvataggi. */
async function padre() {
  const inizio = performance.now(), chiesti = process.argv.slice(2), ignoti = chiesti.filter((g) => !GRUPPI.includes(g)); if (ignoti.length) { console.log(`Gruppi: ${GRUPPI.join(', ')}`); process.exit(2); }
  const casa = mkdtempSync(path.join(tmpdir(), 'merenvale-veloci-')), esiti = new Map(), tempi = new Map();
  try {
    const { compila, leggiCartella } = await import('../compila.mjs'), { storia, errori } = compila(leggiCartella(path.join(QUI, '../storia')), { svelta: true }); if (!storia) { console.log('La storia non si compila:\n' + errori.map((e) => `${e.q}: ${e.t}`).join('\n')); process.exitCode = 1; return; }
    writeFileSync(path.join(casa, 'capitolo1.json'), JSON.stringify(storia)); mkdirSync(path.join(casa, 'prove')); for (const f of ['storia-prova.json', 'storia-viaggio.json']) cpSync(path.join(QUI, f), path.join(casa, 'prove', f));
    const coda = (chiesti.length ? [...new Set(chiesti)] : GRUPPI).sort((a, b) => peso(b) - peso(a)).flatMap((gruppo) => Array.from({ length: PARTI[gruppo] || 1 }, (_, parte) => ({ gruppo, parte, parti: PARTI[gruppo] || 1 }))), quanti = Math.min(coda.length, +process.env.PROCESSI || Math.max(2, Math.min(6, availableParallelism() - 2))), porte = await libere(quanti);
    await Promise.all(porte.map((porta) => new Promise((ok) => {
      const p = fork(IO, [], { execArgv: ['--experimental-vm-modules', '--no-warnings', ...(process.env.PROFILO ? ['--cpu-prof', '--cpu-prof-dir=' + process.env.PROFILO] : [])], env: { ...process.env, PORTA_PROVE: porta, MERENVALE_PROVE: casa }, stdio: ['ignore', 'pipe', 'pipe', 'ipc'] }); let ora = null, righe = ''; for (const s of [p.stdout, p.stderr]) s.on('data', (d) => { righe += d; });
      p.on('message', (m) => { if (m.esito) { esiti.set(ora.gruppo, [...(esiti.get(ora.gruppo) || []), ...m.esito]); tempi.set(ora.gruppo, (tempi.get(ora.gruppo) || 0) + m.ms); ora = null; } if (m.pronto || m.esito) { ora = coda.shift() || null; p.send(ora || {}); } });
      p.on('exit', (c) => { if (ora || c) { esiti.set(ora?.gruppo || 'processo ' + porta, [{ nome: 'il processo si è fermato', errore: `uscita ${c}\n${righe}` }]); } ok(); });
    })));
  } finally { rmSync(casa, { recursive: true, force: true, maxRetries: 5 }); }
  let prove = 0, no = 0; for (const [g, l] of [...esiti].sort(([a], [b]) => a.localeCompare(b))) { const rotte = l.filter((x) => x.errore); prove += l.length; no += rotte.length; console.log(`${rotte.length ? 'NO ' : 'ok '} ${g.padEnd(13)} ${String(l.length - rotte.length).padStart(2)}/${l.length}  ${((tempi.get(g) || 0) / 1000).toFixed(1)} s`); if (process.env.TUTTE) for (const x of l) if (!x.errore) console.log(`      ok ${x.nome} (${x.ms} ms)${x.nota ? ': ' + x.nota : ''}`); for (const x of rotte) console.log(`      NO ${x.nome}\n         ${x.errore.replaceAll('\n', '\n         ')}`); }
  console.log(`${no ? `${no} prove fallite su ${prove}` : `Tutto bene: ${prove} prove`} in ${((performance.now() - inizio) / 1000).toFixed(1)} s`); if (no || !prove) process.exitCode = 1;
}
/** I gruppi lunghi per primi, così i processi finiscono insieme. */
function peso(g) { return ['inizi', 'palco', 'capitoli', 'voci', 'creazione', 'personaggio', 'aspetto', 'origini', 'viaggio2', 'fede'].indexOf(g) + 1 && 20 - ['inizi', 'palco', 'capitoli', 'voci', 'creazione', 'personaggio', 'aspetto', 'origini', 'viaggio2', 'fede'].indexOf(g); }
async function libere(n) { const l = await Promise.all(Array.from({ length: n }, () => new Promise((ok) => { const s = net.createServer().listen(0, '127.0.0.1', () => ok(s)); }))), p = l.map((s) => s.address().port); await Promise.all(l.map((s) => new Promise((ok) => s.close(ok)))); return p; }

async function figlio() {
  const manda = process.send.bind(process), vero = globalThis.performance, A = await import('./veloci/aiuti.mjs'), pulisci = (e) => `${String(e.message).replace(/(\n.*){12}[\s\S]*/, (t) => t.split('\n').slice(0, 12).join('\n'))}\n${(e.stack || '').split('\n').filter((l) => /veloci[\\/](?!aiuti)/.test(l)).slice(0, 2).map((l) => l.trim()).join('\n')}`.trim();
  process.on('message', async ({ gruppo, parte, parti }) => {
    if (!gruppo) { await A.chiudi(); process.exit(0); } const l = [], t0 = vero.now(); try {
      const prove = (await import(`./veloci/${gruppo}.mjs`)).default; await A.comincia(gruppo);
      for (const [i, [nome, f]] of Object.entries(prove).entries()) { if (i % parti !== parte) continue; if (process.env.SOLO && !nome.includes(process.env.SOLO)) continue; const t = vero.now(), e0 = A.errori.length, x = { nome: nome.split('|').at(-1) }; try { const nota = await f(); if (A.errori.length > e0) throw new Error(A.errori.slice(e0).join('\n')); if (nota) x.nota = nota; } catch (e) { x.errore = pulisci(e) + (A.errori.length > e0 ? '\n' + A.errori.slice(e0, e0 + 3).join('\n') : ''); await A.riparti().catch((q) => { x.errore += '\nLa pagina non riparte: ' + q.message; }); } x.ms = Math.round(vero.now() - t); l.push(x); }
    } catch (e) { l.push({ nome: 'preparazione', errore: e.stack }); } manda({ esito: l, ms: vero.now() - t0 });
  }); manda({ pronto: true });
}
