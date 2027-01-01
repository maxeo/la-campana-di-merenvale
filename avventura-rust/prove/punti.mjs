// Una prova per ogni difetto trovato nella revisione: node prove/punti.mjs [9,10,…]
// Col server di prima (MERENVALE_EXE) devono fallire tutte. I file si guastano nel formato che c'è: <posto>.a e .b, o <posto>.json e .prima.
import { readFileSync, writeFileSync, existsSync, readdirSync, chmodSync, cpSync, rmSync } from 'node:fs';
import { createHash } from 'node:crypto';
import http from 'node:http';
import { join } from 'node:path';
import assert from 'node:assert/strict';
import { servizio, aspetta, applica, una } from './servizio.mjs';
const IO = { protagonista: 'sera', seme: 5 }, SOLA = { ...IO, modo: 'senza_ritorno' }, NORMALE = { ...IO, modo: 'normale' };
const cartella = (s, id) => [join(s.salvataggi, 'partite', id), join(s.salvataggi, id)].find(existsSync), copie = (s, id, p = 'auto') => readdirSync(cartella(s, id)).filter((f) => f.startsWith(p + '.')).sort().map((f) => join(cartella(s, id), f));
const muovi = async (f, partita, q) => f.si('mossa', { partita, versione: q.versione, mossa: una(q.vista) });
async function avanti(f, partita, q, n) { for (let i = 0; i < n; i++) { const r = await muovi(f, partita, q); q = r.vista && r.stato ? r : { ...q, ...r }; } return q; }
const passi = (r) => (r.stato || r.partita).passi;

const PUNTI = {
  async 1(s) { // un solo padrone della cartella
    let altro = null; try { altro = await s.lancia(s.porta + 40); } catch (e) { assert.match(e.message, /altro server/); } altro?.kill('SIGKILL'); assert.equal(altro, null, 'due server sulla stessa cartella');
    await s.uccidi(); await s.avvia(); // e dopo un arresto brusco la cartella è libera
  },
  async 2(s) { // «Senza ritorno» non torna mai indietro, né in memoria né dopo un riavvio
    let f = await s.finestra(), q = await avanti(f, 'uno', await f.si('nuova', { partita: 'uno', ...SOLA }), 3); const n = passi(q); assert.equal(n, 3);
    writeFileSync(copie(s, 'uno')[0], 'rotto'); q = await f.si('carica', { partita: 'uno', versione: q.versione }); assert.equal(passi(q), n, 'in memoria');
    writeFileSync(copie(s, 'uno')[0], 'rotto'); await s.uccidi(); await s.avvia(); f = await s.finestra(); assert.equal(passi(await f.si('carica', { partita: 'uno' })), n, 'dopo il riavvio');
  },
  async 3(s) { // finché la mossa non è sul disco non se ne sa niente
    const f = await s.finestra(), g = await s.finestra(), q = await f.si('nuova', { partita: 'uno', ...SOLA }), m = { partita: 'uno', versione: q.versione, mossa: una(q.vista) }; for (const c of copie(s, 'uno')) chmodSync(c, 0o444);
    const r = await f('mossa', m); assert.ok(!r.ok, 'esito dato senza salvare'); assert.equal(r.codice, 503); assert.deepEqual(Object.keys(r).sort(), ['codice', 'errore', 'id', 'peso']); assert.match(r.errore, /in sospeso/);
    for (const [op, d] of [['stato'], ['carica', { versione: q.versione }], ['anteprima'], ['chiudi', { versione: q.versione }], ['riprova', { versione: q.versione }], ['mossa', { ...m, mossa: { t: 'scegli', i: 1 } }]]) for (const w of [f, g]) assert.equal((await w(op, { partita: 'uno', ...d })).codice, 503, op);
    for (const c of copie(s, 'uno')) chmodSync(c, 0o666); const ok = await f.si('riprova', { partita: 'uno', versione: q.versione }); assert.equal(passi(ok), 1); assert.ok(ok.eventi && ok.vista);
    const { id, peso, ...a } = ok, { id: i2, peso: p2, ...b } = await g.si('mossa', m); assert.deepEqual(a, b, 'la stessa richiesta dà lo stesso esito'); assert.equal((await g('riprova', { partita: 'uno', versione: 1 })).codice, 409); await avanti(f, 'uno', ok, 1);
    for (const c of copie(s, 'uno')) chmodSync(c, 0o444); await f('mossa', { ...m, versione: (await f.si('elenco')) && 0 }); for (const c of copie(s, 'uno')) chmodSync(c, 0o666);
  },
  async 4(s) { // una mossa accettata non sparisce perché un'altra finestra chiude o ricarica nello stesso istante
    const f = await s.finestra(), g = await s.finestra(); let vince = 0;
    for (let i = 0; i < 24; i++) { const partita = 'gara' + i, q = await f.si('nuova', { partita, ...NORMALE }); await f.si('salva', { partita, versione: q.versione }); const d = { partita, versione: q.versione }, op = i % 2 ? 'chiudi' : 'carica', prima = i % 4 < 2, mossa = () => f('mossa', { ...d, mossa: una(q.vista) }), altra = () => g(op, d); const [x, y] = prima ? [mossa(), altra()] : [altra(), mossa()].reverse(), r = await x, c = await y;
      assert.equal(!!r.ok + !!c.ok, 1, `${op}: mossa ${r.ok || r.errore}, ${op} ${c.ok || c.errore}`); if (r.ok) { vince++; assert.equal(passi(await f.si('stato', { partita })), 1); } }
    return `la mossa ha vinto ${vince} volte su 24`;
  },
  async 5(s) { // chi ha davanti una versione vecchia non può né salvare né ricaricare né chiudere
    const f = await s.finestra(), g = await s.finestra(), q = await f.si('nuova', { partita: 'uno', ...NORMALE }); await f.si('salva', { partita: 'uno', versione: q.versione }); const r = await muovi(f, 'uno', q);
    for (const op of ['salva', 'carica', 'chiudi', 'elimina']) for (const versione of [q.versione, undefined]) assert.equal((await g(op, { partita: 'uno', versione })).codice, 409, `${op} ${versione}`);
    assert.equal(passi(await f.si('stato', { partita: 'uno' })), 1); await f.si('salva', { partita: 'uno', versione: r.versione }); await f.si('chiudi', { partita: 'uno', versione: r.versione }); assert.equal((await f('stato', { partita: 'uno' })).codice, 404); assert.equal(passi(await g.si('carica', { partita: 'uno' })), 1);
  },
  async 6(s) { // le storie di prova stanno per conto loro
    const f = await s.finestra(), storia = 'storia-prova', q = await avanti(f, 'uno', await f.si('nuova', { partita: 'uno', ...SOLA }), 2); assert.ok(!(await f('carica', { partita: 'uno', storia, versione: q.versione })).ok, 'aperta'); await f.si('chiudi', { partita: 'uno', versione: (await f.si('stato', { partita: 'uno' })).versione }); assert.ok(!(await f('carica', { partita: 'uno', storia })).ok, 'chiusa');
    const x = await f.si('carica', { partita: 'uno' }); assert.equal(passi(x), 2); assert.ok(!x.avviso); await f.si('nuova', { partita: 'prova', ...SOLA, storia }); assert.deepEqual((await f.si('elenco')).partite.map((p) => p.id), ['uno']); assert.deepEqual((await f.si('elenco', { storia })).partite.map((p) => p.id), ['prova']); assert.ok(existsSync(join(s.salvataggi, 'prove', storia, 'prova')));
    assert.ok(!(await f('elimina', { partita: 'prova' })).ok); assert.ok(!(await f('elenco', { storia: '../partite' })).ok);
  },
  async 7(s) { // una partita aperta non si sostituisce
    const f = await s.finestra(), g = await s.finestra(), q = await avanti(f, 'uno', await f.si('nuova', { partita: 'uno', ...NORMALE }), 2); assert.match((await g('palestra', { partita: 'UNO', mappa: 'fontana', gruppo: ['sera'] })).errore || '', /esiste già/); assert.ok(!(await g('nuova', { partita: 'uno', ...NORMALE })).ok); assert.equal((await f.si('stato', { partita: 'uno' })).versione, q.versione);
    for (let i = 0; i < 20; i++) { const partita = 'due' + i, l = await Promise.all([f('nuova', { partita, ...NORMALE }), g('nuova', { partita, ...SOLA }), f('palestra', { partita, mappa: 'fontana', gruppo: ['sera'] })]); assert.equal(l.filter((r) => r.ok).length, 1); await f.si('chiudi', { partita, versione: l.find((r) => r.ok).versione }); }
  },
  async 8(s) { // a memoria piena non resta niente a metà
    const f = await s.finestra(), v = []; for (let i = 0; i < 32; i++) v.push((await f.si('nuova', { partita: 'n' + i, ...NORMALE })).versione); assert.match((await f('nuova', { partita: 'troppa', ...SOLA })).errore, /troppe/i); assert.deepEqual((await f.si('elenco')).partite, []); assert.equal(cartella(s, 'troppa'), undefined);
    await f.si('salva', { partita: 'n7', versione: v[7] }); await f.si('nuova', { partita: 'troppa', ...SOLA }); assert.equal((await f('stato', { partita: 'n7' })).codice, 404, 'si chiude quella salvata'); await f.si('stato', { partita: 'n0' }); // e una nuova che non si riesce a scrivere non lascia tracce
    await f.si('chiudi', { partita: 'n0', versione: v[0] }); const l = await Promise.all(Array.from({ length: 12 }, (_, i) => f('nuova', { partita: 'x' + i, ...NORMALE }))); assert.equal(l.filter((r) => r.ok).length, 2);
  },
  async 9(s) { // l'elenco di tante partite non ferma le altre
    const f = await s.finestra(), g = await s.finestra(); let q = await f.si('nuova', { partita: 'uno', ...SOLA }); const da = cartella(s, 'uno'); for (let i = 0; i < 600; i++) cpSync(da, join(da, '..', 'copia' + i), { recursive: true });
    let finito = false, fatte = 0; const e = g.si('elenco').then((r) => { finito = true; return r; }); await aspetta(20); while (!finito) { if (q.vista.tipo !== 'scena' || !(q.vista.continua || q.vista.opzioni.length)) break; q = await muovi(f, 'uno', q); if (!finito) fatte++; } assert.equal((await e).partite.length, 601); assert.ok(fatte >= 3, `solo ${fatte} mosse durante l’elenco`); return `${fatte} mosse salvate durante un elenco di 601 partite`;
  },
  async 10(s) { // JSON buono ma stato inservibile: vale l'altra copia
    let f = await s.finestra(); const q = await avanti(f, 'uno', await f.si('nuova', { partita: 'uno', ...NORMALE }), 1); await f.si('salva', { partita: 'uno', versione: q.versione }); await f.si('salva', { partita: 'uno', versione: q.versione }); await f.si('chiudi', { partita: 'uno', versione: q.versione });
    const [c] = copie(s, 'uno'), t = readFileSync(c, 'utf8'); for (const stato of [{}, { ...JSON.parse(t.slice(t.indexOf('{'))).stato, storia: undefined }, null, 5]) { const corpo = JSON.stringify({ ...JSON.parse(t.slice(t.indexOf('{'))), n: 99, stato }); writeFileSync(c, c.endsWith('.a') ? createHash('sha256').update(corpo).digest('hex') + '\n' + corpo : corpo); const x = await f.si('carica', { partita: 'uno' }); assert.equal(passi(x), 1); await f.si('chiudi', { partita: 'uno', versione: x.versione }); }
  },
  async 11(s) { // interrotto in qualunque momento della scrittura
    let f = await s.finestra(), q = await avanti(f, 'uno', await f.si('nuova', { partita: 'uno', ...SOLA }), 2); await s.uccidi(); const [a, b] = copie(s, 'uno'), intera = readFileSync(a); // la prima copia è a metà, o non c'è
    for (const come of [() => rmSync(a), () => writeFileSync(a, intera.subarray(0, 900)), () => writeFileSync(a, '')]) { come(); await s.avvia(); f = await s.finestra(); assert.deepEqual((await f.si('elenco')).partite.map((p) => p.id), ['uno'], 'sparita dall’elenco'); assert.equal(passi(await f.si('carica', { partita: 'uno' })), 2); await s.uccidi(); }
    await s.avvia(); f = await s.finestra(); q = await f.si('carica', { partita: 'uno' }); let sicuri = 2, colpi = 0;
    for (let i = 0; i < 25; i++) { let vivo = true; const p = s.p; setTimeout(() => { try { p.kill('SIGKILL'); } catch { /* sta già morendo */ } }, 5 + i * 1.7); while (vivo) { const r = await f('mossa', { partita: 'uno', versione: q.versione, mossa: una(q.vista) }); if (r.ok) { q = r; sicuri = passi(r); } else { assert.ok(r.caduta, r.errore); vivo = false; } if (q.vista.tipo !== 'scena' || sicuri > 400) break; } await s.uccidi(); colpi++; await s.avvia(); f = await s.finestra(); q = await f.si('carica', { partita: 'uno' }); assert.ok(passi(q) >= sicuri && passi(q) <= sicuri + 1, `${sicuri} confermati, ${passi(q)} sul disco`); sicuri = passi(q); if (q.vista.tipo !== 'scena') break; }
    return `${colpi} arresti bruschi, ${sicuri} passi confermati e tutti presenti`;
  },
  async 12(s) { // due unità con lo stesso id
    const f = await s.finestra(), { MAPPE } = await import('../riferimento/mappe.js'), mappa = structuredClone(MAPPE.fontana); mappa.civili[0].id = 'sera'; assert.match((await f('palestra', { partita: 'p', mappa, gruppo: ['sera'] })).errore || '', /Ci sono due/); await f.si('palestra', { partita: 'p', mappa: 'fontana', gruppo: ['sera', 'sera'] });
  },
  async 13(s) { // una mossa rifiutata non cancella gli eventi di prima
    const f = await s.finestra(); let q = await f.si('palestra', { partita: 'p', mappa: 'fontana', gruppo: ['sera'], seme: 3 }), r = await f.si('agisci', { partita: 'p', versione: q.versione, az: { t: 'fine' } }); while (!r.eventi.length) r = await f.si('automatico', { partita: 'p', versione: r.versione, blocco: false });
    const prima = (await f.si('stato', { partita: 'p' })).stato; assert.deepEqual(prima.eventi, r.eventi); assert.ok(!(await f('agisci', { partita: 'p', versione: r.versione, az: { t: 'boh' } })).ok); assert.ok(!(await f('mossa', { partita: 'p', versione: r.versione, mossa: { t: 'boh' } })).ok); assert.deepEqual((await f.si('stato', { partita: 'p' })).stato, prima);
  },
  async 14(s) { // le differenze dicono su che cosa vanno messe; persa una risposta, si recupera
    let f = await s.finestra(), q = await f.si('palestra', { partita: 'p', mappa: 'fontana', gruppo: ['sera', 'fenwald'], seme: 3, automatici: true }), v = q.versione; const b = q.stato.battaglia;
    for (let i = 0; i < 12; i++) { const r = await f.si('automatico', { partita: 'p', versione: v, blocco: false }); if (!r.differenze) break; assert.equal(r.differenze.versione_base, v); applica(b, r.differenze); v = r.versione; }
    f.w.send(JSON.stringify({ id: 999, op: 'automatico', partita: 'p', versione: v, blocco: false })); f.chiudi(); await aspetta(100); f = await s.finestra(); assert.equal((await f('automatico', { partita: 'p', versione: v })).codice, 409); const x = await f.si('stato', { partita: 'p' }); assert.ok(x.versione > v); assert.equal(passi(x), 13); await f.si('automatico', { partita: 'p', versione: x.versione });
  },
  async studio() { // ritratti, visioni e immagini passano dallo studio; le attese lunghe si dicono
    const viste = [], P = http.createServer((r, x) => { let t = ''; r.on('data', (c) => (t += c)); r.on('end', () => { viste.push([r.method, r.url, r.headers.host, r.headers['x-studio'], t]); if (r.method === 'POST' && r.headers['x-studio'] !== '1') { x.writeHead(403, { 'Content-Type': 'application/json' }); return x.end('{"errore":"Richiesta rifiutata"}'); } if (r.url.startsWith('/file/')) { x.writeHead(200, { 'Content-Type': 'image/png', 'Cache-Control': 'max-age=86400' }); return x.end(Buffer.alloc(300000, 7)); } x.writeHead(200, { 'Content-Type': 'application/json', 'Cache-Control': 'no-store' }); x.end('{"stato":"à"}'); }); }); await new Promise((ok) => P.listen(0, '127.0.0.1', ok)); const porta = P.address().port;
    const s = await servizio(8379, { MERENVALE_STUDIO: porta, MERENVALE_ATTESA_MS: 2 }), via = `http://127.0.0.1:${s.porta}`;
    try {
      assert.deepEqual(await (await fetch(via + '/salute')).json(), { ok: true, gioco: 'merenvale' }); const i = await fetch(via + '/file/a%20b.png?x=1'); assert.equal(i.headers.get('content-type'), 'image/png'); assert.equal(i.headers.get('cache-control'), 'max-age=86400'); assert.equal((await i.arrayBuffer()).byteLength, 300000); assert.deepEqual(viste.at(-1).slice(0, 3), ['GET', '/file/a%20b.png?x=1', `127.0.0.1:${porta}`]);
      assert.deepEqual(await (await fetch(via + '/api/avventura/visione?partita=a&evento=b')).json(), { stato: 'à' }); const c = await fetch(via + '/api/avventura/ritratto', { method: 'POST', headers: { 'X-Studio': '1' }, body: '{"testo":"è"}' }); assert.equal(c.status, 200); assert.equal(viste.at(-1)[4], '{"testo":"è"}'); assert.equal((await fetch(via + '/api/avventura/ritratto', { method: 'POST', body: '{}' })).status, 403); assert.equal((await fetch(via + '/api/stato')).status, 200);
      const n = viste.length; for (const [m, p] of [['POST', '/api/avventura/salva'], ['POST', '/api/avventura/elimina'], ['GET', '/api/avventura/partite'], ['GET', '/api/esporta'], ['POST', '/api/stato'], ['GET', '/mondo']]) assert.ok((await fetch(via + p, { method: m, headers: { 'X-Studio': '1' } })).status >= 404, p); assert.equal(viste.length, n);
      const f = await s.finestra(); let q = await f.si('nuova', { partita: 'uno', ...SOLA }); assert.equal((await f.si('elimina', { partita: 'uno', versione: q.versione })).tutta, true); await aspetta(200); assert.deepEqual(viste.at(-1).slice(1), ['/api/avventura/elimina', `127.0.0.1:${porta}`, '1', '{"partita":"uno"}']); assert.equal((await f('carica', { partita: 'uno' })).ok, undefined); assert.equal(cartella(s, 'uno'), undefined);
      q = await f.si('nuova', { partita: 'due', ...NORMALE }); await f.si('salva', { partita: 'due', versione: q.versione, posto: 1 }); await f.si('salva', { partita: 'due', versione: q.versione, posto: 2 }); assert.equal((await f.si('elimina', { partita: 'due', posto: 1, versione: q.versione })).tutta, false); assert.deepEqual((await f.si('elenco')).partite[0].posti.map((p) => p.posto), ['2']);
      const { folla } = await import('./comune.mjs'); f.attese = 0; await f.si('palestra', { partita: 'p', mappa: folla(948, 44), gruppo: ['sera'], automatici: true }); assert.ok(f.attese > 0, 'nessun avviso di attesa');
      P.closeAllConnections(); await new Promise((ok) => P.close(ok)); const g = await fetch(via + '/file/a.png'); assert.equal(g.status, 502); assert.match((await g.json()).errore, /spento/); await f.si('elimina', { partita: 'due', versione: q.versione });
    } finally { await s.via(); P.close(); }
  },
};
let male = 0; const chi = process.argv[2] ? process.argv[2].split(',') : Object.keys(PUNTI);
for (let i = 0; i < chi.length; i += 4) await Promise.all(chi.slice(i, i + 4).map(async (n) => { let s; try { if (n !== 'studio') s = await servizio(8340 + +n); console.log('ok ', n, (await PUNTI[n](s)) || ''); } catch (e) { male++; console.log('NO ', n, e.message.split('\n').slice(0, 3).join(' ').slice(0, 260)); if (process.env.TUTTO) console.log(e.stack); } finally { try { await s?.via(); } catch { /* file protetti dalla prova 3 */ } } }));
process.exit(male ? 1 : 0);
