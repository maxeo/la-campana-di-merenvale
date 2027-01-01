// Prova del server vero, via WebSocket: node prove/server.mjs [parte]   (prima: cargo build --release -p merenvale)
// CAPITOLO dice quale capitolo usare al posto di avventura/capitolo1.json.
// Parti: partite, finestre, rotti, file, folla, voci, fedi. Ognuna ha il suo processo, la sua porta e una cartella temporanea: i salvataggi veri non si toccano.
import { copyFileSync, mkdirSync, writeFileSync, readFileSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import http from 'node:http';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { canonico, folla } from './comune.mjs';
import { aspetta, servizio, applica, una } from './servizio.mjs';
const qui = (p) => fileURLToPath(new URL(p, import.meta.url)), righe = (n) => readFileSync(qui(`../tracce/${n}.jsonl`), 'utf8').trim().split('\n').map(JSON.parse);
const impronta = ({ eventi, errore, ...x }) => { if (x.battaglia) { const { ev, ...b } = x.battaglia; x.battaglia = b; } return createHash('sha256').update(canonico(x)).digest('hex').slice(0, 16); };
const PARTI = { partite, finestre, rotti, file: archivi, folla: massa, voci, fedi }, SEME = 8293;
const CAPITOLO = process.env.CAPITOLO || qui('../../avventura/capitolo1.json');
const senzaEv = ({ ev, ...b }) => canonico(b);

/** Quando la mossa della traccia non vale più, una che vale adesso, secondo di chi è il turno. */
async function ripiego(f, partita, { vista, stato }) {
  if (vista.tipo === 'confronto') return { t: 'rinuncia' }; if (vista.tipo === 'livello') return { t: 'livello', scelta: vista.livello.scelte[0]?.id };
  const l = vista.battaglia; if (!l) return vista.opzioni?.length || vista.continua ? una(vista) : null;
  return l.esito ? { t: 'chiudi_battaglia' } : l.automatico ? { t: 'automatico' } : stato.battaglia.fase === 'battaglia' ? { t: 'battaglia', az: { t: 'fine' } } : verso(stato.battaglia, await f.si('anteprima', { partita, movimento: true }));
}
/** Esplorando si va verso l'uscita, e se di lì non si passa ci si sposta soltanto. */
function verso({ unita, uscita }, { unita: id, movimento }) {
  const u = unita.find((x) => x.id === id), lontano = ([x, y]) => Math.max(Math.abs(x - uscita.x), Math.abs(y - uscita.y)), qui = lontano([u.x, u.y]); if (qui <= 2) return { t: 'battaglia', az: { t: 'esci', di: id } };
  const [x, y] = movimento.caselle.filter((c) => !c[4] && (c[0] !== u.x || c[1] !== u.y)).sort((a, b) => lontano(a) - lontano(b))[0]; return { t: 'battaglia', az: { t: 'muovi', di: id, x, y } };
}
/** Partite intere: le differenze danno sempre lo stato del server, e chiudere la finestra o il server a metà non perde niente.
 *  Le mosse vengono dalle tracce di motore.js; dove le regole di adesso le rifiutano se ne fa un'altra. Il confronto col vecchio motore sta in storia/tests/tracce.rs. */
async function partite(s) {
  let f = await s.finestra(), passi = 0, altre = 0, riprese = 0, uccisi = 0, confronti = 0, inLotta = 0;
  const l = [0, 5].flatMap((i) => righe('storia-' + i)).filter((t) => t.avvio && !t.avvio.proprio).filter((_, i) => i % 2 === 0);
  for (const t of l) {
    const partita = t.avvio.id, storia = t.storia === 'capitolo1' ? undefined : t.storia, ritorno = t.avvio.modo === 'normale'; let q = await f.si('nuova', { partita, storia, ...t.avvio }), b = q.stato.battaglia, v = q.versione, vista = q.vista;
    const fai = (m) => (m.t === 'battaglia' ? f('agisci', { partita, versione: v, az: m.az }) : m.t === 'automatico' ? f('automatico', { partita, versione: v, blocco: !!m.blocco }) : f('mossa', { partita, versione: v, mossa: m }));
    for (const [i, p] of t.passi.entries()) {
      if (!b && vista.epilogo) break; let r = await fai(p.m); passi++;
      if (r.errore) {
        const x = await f.si('stato', { partita }); assert.equal(x.versione, v, 'un rifiuto non cambia niente'); if (p.err) continue; altre++; const m = await ripiego(f, partita, x); if (m) r = await fai(m);
        if (r.errore) { console.log(`partite: ${partita} si ferma al passo ${i} di ${t.passi.length}, ${x.vista.tipo}, dopo ${JSON.stringify(m || p.m)}: ${r.errore}`); break; }
      }
      if (r.differenze) { assert.equal(r.differenze.versione_base, v); applica(b, r.differenze); } else { b = r.stato.battaglia; vista = r.vista; } v = r.versione; if (b) inLotta++;
      if (i % 9 === 0) { const x = await f.si('stato', { partita }); assert.equal(x.versione, v); if (b) assert.equal(senzaEv(b), senzaEv(x.stato.battaglia), `${partita} ${i}`); else assert.equal(x.stato.battaglia, null); confronti++; }
      if (i % 37 === 11) { // si chiude tutto e si riprende
        const prima = impronta((await f.si('stato', { partita })).stato);
        if (ritorno) await f.si('salva', { partita, posto: 'auto', versione: v }); if (i % 2) { f.chiudi(); f = await s.finestra(); } if (i % 3 === 0) { await s.uccidi(); await s.avvia(); f = await s.finestra(); uccisi++; }
        const x = await f.si('carica', { partita, storia, versione: v }); assert.equal(impronta(x.stato), prima, `ripresa ${partita} ${i}`); assert.ok(!x.avviso); b = x.stato.battaglia; v = x.versione; vista = x.vista; if (b) riprese++;
      }
    }
    await f.si('chiudi', { partita, versione: v });
  }
  console.log(`partite: ${l.length} partite, ${passi} passi (${inLotta} in battaglia, ${altre} mosse cambiate), ${confronti} stati interi uguali alle differenze, ${riprese} riprese a metà battaglia, ${uccisi} volte dopo aver ucciso il server`); assert.ok(riprese > 5 && uccisi > 3 && confronti > 100);
}
async function finestre(s) {
  const a = await s.finestra(), b = await s.finestra(), partita = 'due', io = { protagonista: 'sera', modo: 'senza_ritorno', seme: 5 }; const q = await a.si('nuova', { partita, ...io }); assert.equal((await b('nuova', { partita: 'DUE', ...io })).errore, 'Questa partita esiste già.');
  const x = await b.si('stato', { partita }); assert.equal(x.versione, q.versione); const uno = q.vista.continua ? { t: 'continua' } : { t: 'scegli', i: q.vista.opzioni.find((o) => !o.chiusa).i };
  const [r1, r2] = await Promise.all([a, b].map((f) => f('mossa', { partita, versione: q.versione, mossa: uno }))); assert.equal([r1, r2].filter((r) => r.ok).length, 1, 'una sola finestra deve vincere'); const vince = r1.ok ? r1 : r2, perde = r1.ok ? r2 : r1; assert.equal(perde.codice, 409); assert.match(perde.errore, /altra finestra/); assert.equal((await a('mossa', { partita, versione: q.versione, mossa: { t: 'guida', chi: 'sera' } })).codice, 409); assert.equal((await a('mossa', { partita, mossa: uno })).codice, 409);
  assert.equal((await b.si('stato', { partita })).stato.passi, 1); a.chiudi(); const c = await s.finestra(); assert.equal((await c.si('stato', { partita })).versione, vince.versione, 'chiudere la finestra non chiude la partita');
  // posti e modi
  assert.match((await c('salva', { partita, posto: 3, versione: vince.versione })).errore, /Senza ritorno/); const { versione } = await c.si('nuova', { partita: 'tre', ...io, modo: 'normale' }), tre = { partita: 'tre', versione }; assert.equal((await c.si('elenco')).partite.length, 1); for (const posto of [10, '2']) await c.si('salva', { ...tre, posto }); assert.match((await c('salva', { ...tre, posto: 0 })).errore, /Posto/); assert.match((await c('salva', { ...tre, posto: '../x' })).errore, /Posto/); assert.equal((await c.si('salva', { ...tre, posto: 'nuovo' })).posto, '11'); assert.equal((await c.si('elimina', { ...tre, posto: 11 })).tutta, false);
  const e = (await c.si('elenco')).partite, t = e.find((p) => p.id === 'tre'); assert.equal(e[0].id, 'tre'); assert.deepEqual(t.posti.map((p) => p.posto), ['2', '10']); assert.ok(t.posti.every((p) => p.titolo && p.quando > 1e9)); assert.deepEqual([t.modo, t.protagonista, t.ritratto, t.finita, t.proprio], ['normale', 'sera', 'sera', false, false]);
  for (let i = 0; i < 40; i++) await c.si('nuova', { partita: 'tante' + i, ...io }); assert.equal((await c('stato', { partita: 'tante0' })).codice, 404); await c.si('carica', { partita: 'tante0' }); // le più vecchie si chiudono da sole, ma sono sul disco
  await c.si('nuova', { partita: 'mio', protagonista: 'fenwald', modo: 'senza_ritorno', seme: 1, proprio: { ...(await c.si('proposta', { classe: 'mago' })).scelte, nome: 'Zoë 🦊' } }); const m = (await c.si('elenco')).partite[0]; assert.equal(m.nome, 'Zoë 🦊'); assert.equal(m.proprio, true);
  console.log('finestre: conflitti, posti, elenco ed espulsione: tutto bene');
}
async function rotti(s) {
  const f = await s.finestra(); for (const t of ['ciao', '[]', 'null', '{}', '', '{"id":{}}', '{"op":"elenco"}', '['.repeat(5000), new Uint8Array([1, 2, 3]).buffer]) { const r = await f.grezzo(t); assert.ok(r.errore && r.id === null, String(t)); }
  assert.equal((await f('boh')).errore, 'Operazione sconosciuta.'); await f.si('palestra', { partita: 'p', mappa: 'fontana', gruppo: ['sera', 'fenwald', 'pizzik'], livello: 5, seme: 2 });
  const r = { s: 9 }, caso = () => { r.s = (Math.imul(r.s, 1103515245) + 12345) & 0x7fffffff; return r.s / 0x7fffffff; }, uno = (l) => l[Math.floor(caso() * l.length)];
  const V = [null, true, false, 0, -1, 1e300, 0.5, 2 ** 40, '', 'sera', 'ratto1', 'palla_fuoco', 'spada_corta', '../..', 'con', [], {}, [[1]], { t: 'muovi' }, 'auto', 'p', { magia: 'palla_fuoco', x: 3, y: 3 }, { x: 5, y: 5 }, { x: -1, y: 1e9 }, ['arma:x', 'magia:palla_fuoco', 'mani', 5], { nome: 5 }], C = ['versione', 'az', 'mossa', 'unita', 'area', 'percorso', 'bersagli', 'movimento', 'chiuse', 'posto', 'mappa', 'gruppo', 'classe', 'scelte', 'storia', 'protagonista', 'modo', 'seme', 'proprio', 'blocco', 'livello'];
  let no = 0, interni = 0; const tutto = []; for (let i = 0; i < 6000; i++) { const d = { partita: caso() < 0.8 ? 'p' : uno(V) }; for (let k = 0; k < 4; k++) d[uno(C)] = uno(V); if (caso() < 0.3) { d.az = { t: uno(['muovi', 'attacca', 'magia', 'usa', 'mani', 'scatto', 'fine', 5]), x: uno(V), y: uno(V), a: uno(V), id: uno(V), n: uno(V), arma: uno(V) }; d.versione = (await f('stato', { partita: 'p' })).versione; } const op = uno(['nuova', 'carica', 'stato', 'vista', 'mossa', 'agisci', 'agisci', 'agisci', 'automatico', 'anteprima', 'anteprima', 'salva', 'riprova', 'elimina', 'elenco', 'proposta', 'esamina', 'storia', 'creazione']); tutto.push(f(op, d).then((x) => { if (x.errore) no++; if (/interno/i.test(x.errore || '')) { interni++; console.log(op, JSON.stringify(d), x.errore); } })); if (i % 50 === 0) await Promise.all(tutto.splice(0)); }
  await Promise.all(tutto); assert.equal(interni, 0); await f.si('elenco'); const g = await s.finestra(); const chiusa = new Promise((ok) => (g.w.onclose = ok)); g.w.send('x'.repeat(3e6)); await chiusa; await f.si('elenco');
  console.log(`rotti: 9 messaggi senza senso e 6000 richieste a caso (${no} rifiutate, nessun errore interno); un messaggio da 3 MB chiude solo la sua finestra`);
}
async function archivi(s) {
  const chiedi = (path, headers = {}, method = 'GET') => new Promise((ok, no) => { const r = http.request({ host: '127.0.0.1', port: s.porta, path, method, headers }, (x) => { let t = ''; x.on('data', (c) => (t += c)); x.on('end', () => ok({ c: x.statusCode, t, h: x.headers })); }); r.on('upgrade', (x, k) => { k.destroy(); ok({ c: 101 }); }); r.on('error', no); r.end(); });
  mkdirSync(join(s.salvataggi, 'io'), { recursive: true }); writeFileSync(join(s.salvataggi, 'io', 'auto.json'), '{}'); writeFileSync(join(s.radice, 'a b.js'), '1'); mkdirSync(join(s.radice, 'storia'), { recursive: true }); mkdirSync(join(s.radice, 'voci'), { recursive: true }); for (const f of ['storia/1-inizi.txt', 'compila.mjs', 'voci/registro.json', 'voci/indice.json']) writeFileSync(join(s.radice, f), '1'); writeFileSync(join(s.radice, '..', `fuori-${s.porta}.txt`), 'segreto');
  const ok = await chiedi('/avventura/'); assert.equal(ok.c, 200); assert.equal(ok.t, '<p>ciao'); assert.equal(ok.h['content-type'], 'text/html; charset=utf-8'); assert.equal(ok.h['x-content-type-options'], 'nosniff'); assert.equal(ok.h['cache-control'], 'no-cache'); assert.equal((await chiedi('/avventura')).c, 302); assert.equal((await chiedi('/avventura/a%20b.js')).h['content-type'], 'text/javascript'); assert.equal((await chiedi('/avventura/', {}, 'POST')).c, 405); assert.equal((await chiedi('/avventura/voci/indice.json')).c, 200);
  for (const p of ['salvataggi/io/auto.json', 'SALVATAGGI/io/auto.json', 'prove/../salvataggi/io/auto.json', 'salvat~1/io/auto.json', 'salvataggi./io/auto.json', 'salvataggi%2Fio%2Fauto.json', 'salvataggi%5Cio%5Cauto.json', `../fuori-${s.porta}.txt`, `..%2ffuori-${s.porta}.txt`, `%2e%2e/fuori-${s.porta}.txt`, 'index.html::$DATA', 'C:/Windows/win.ini', '/Windows/win.ini', '%00', '%zz', 'prove', 'nulla.js', 'capitolo1.json', 'CAPITOLO1.json', 'storia/1-inizi.txt', 'STORIA/1-inizi.txt', 'compila.mjs', 'prove/pagina.mjs', 'voci/registro.json', 'VOCI/Registro.json']) assert.equal((await chiedi('/avventura/' + p)).c, 404, p);
  const su = { Connection: 'Upgrade', Upgrade: 'websocket', 'Sec-WebSocket-Version': '13', 'Sec-WebSocket-Key': 'dGhlIHNhbXBsZSBub25jZQ==' }, casa = `127.0.0.1:${s.porta}`; for (const [h, c] of [[{}, 101], [{ Origin: `http://localhost:${s.porta}` }, 101], [{ Host: `localhost:${s.porta}` }, 101], [{ Origin: 'http://127.0.0.1:8190' }, 403], [{ Origin: 'http://male.it' }, 403], [{ Origin: 'null' }, 403], [{ Origin: 'https://127.0.0.1:8190' }, 403], [{ Origin: 'http://127.0.0.1:3000' }, 403], [{ Origin: 'http://127.0.0.1:8190.male.it' }, 403], [{ Host: 'male.it' }, 403], [{ Host: `male.it:${s.porta}` }, 403]]) assert.equal((await chiedi('/gioco', { Host: casa, ...su, ...h })).c, c, JSON.stringify(h)); assert.equal((await chiedi('/avventura/', { Host: 'male.it' })).c, 403); assert.ok((await chiedi('/gioco')).c >= 400); rmSync(join(s.radice, '..', `fuori-${s.porta}.txt`));
  console.log('file: percorsi, salvataggi nascosti, Host e Origin: tutto bene');
}
/** Tempi visti dalla pagina, andata e ritorno. */
async function massa(s) {
  const f = await s.finestra(), T = {}, giro = async (k, op, d) => { const t = performance.now(), r = await f.si(op, d); (T[k] ??= []).push([performance.now() - t, r.peso]); return r; };
  for (const [n, a] of [[132, 12], [456, 36], [948, 44]]) {
    const partita = 'folla' + n; for (const k in T) delete T[k]; let q = await giro('preparazione', 'palestra', { partita, mappa: folla(n, a), gruppo: ['sera', 'fenwald', 'pizzik', 'hilde', 'renzo', 'sera', 'renzo', 'hilde'], livello: 5, seme: 3, pozioni: 3 }), b = q.stato.battaglia, v = q.versione; const io = b.unita[0].id;
    for (let i = 0; i < 260 && !b.esito; i++) {
      const u = b.ordine[b.t]; let r; if (u === io && b.unita[0].pf > 0) {
        const p = await giro('anteprima', 'anteprima', { partita, movimento: true, chiuse: true, bersagli: b.unita[0].armi.map((x) => 'arma:' + x) }), m = p.movimento.caselle.filter((c) => !c[4]).at(-1), az = b.unita[0].az.mov > 0 && m && m[2] ? { t: 'muovi', x: m[0], y: m[1] } : { t: 'fine' }; r = await giro('agisci', 'agisci', { partita, versione: v, az });
      } else r = await giro('blocco automatico', 'automatico', { partita, versione: v }); v = r.versione; applica(b, r.differenze); if (i % 40 === 0) assert.equal(senzaEv(b), senzaEv((await giro('stato intero', 'stato', { partita })).stato.battaglia));
    }
    console.log(`folla da ${b.unita.length}: ` + Object.entries(T).map(([k, l]) => { const t = l.map((x) => x[0]).sort((x, y) => x - y), w = l.map((x) => x[1]).sort((x, y) => x - y); return `${k} ×${t.length} mediana ${t[t.length >> 1].toFixed(1)} peggiore ${t.at(-1).toFixed(1)} ms, ${(w[w.length >> 1] / 1024).toFixed(1)}–${(w.at(-1) / 1024).toFixed(0)} KB`; }).join('; '));
  }
}
/** Alle voci arriva chi si sta creando e poi la partita aperta, anche se la partita è di un dispositivo solo. */
async function voci(s) {
  const detto = join(s.radice, 'voci.txt'), finto = join(s.radice, 'finto.mjs'), righe_ = () => { try { return readFileSync(detto, 'utf8').trim().split('\n').map((r) => JSON.parse(r)); } catch { return []; } };
  writeFileSync(finto, `import fs from 'node:fs'; process.stdin.on('data', (d) => fs.appendFileSync(${JSON.stringify(detto)}, d));`); await s.uccidi(); copyFileSync(CAPITOLO, join(s.radice, 'capitolo1.json')); const p = (s.p = await s.lancia(s.porta, { MERENVALE_VOCI: finto })), f = await s.finestra();
  const arriva = async (si) => { for (let i = 0; i < 60; i++) { const r = righe_().find(si); if (r) return r; await aspetta(100); } assert.fail('alle voci non è arrivato niente: ' + JSON.stringify(righe_())); };
  const { scelte } = await f.si('completa', { scelte: { razza: 'umano', classe: 'stregone', genere: 'm' } }), proprio = { ...scelte, nome: 'Max', caratteristiche: { for: 8, des: 13, cos: 14, int: 10, sag: 12, car: 15 } }; assert.equal((await f('esamina', { scelte: proprio })).errore, undefined); const prima = await arriva((r) => r.anticipo); assert.deepEqual([prima.nome, prima.genere], ['Max', 'm']); assert(prima.da);
  await f.si('nuova', { partita: 'voci1', proprio, protagonista: scelte.inizio, seme: 1, modo: 'normale' }); const poi = await arriva((r) => !r.anticipo); assert.deepEqual([poi.nome, poi.genere], ['Max', 'm']); f.chiudi(); await new Promise((ok) => { p.once('exit', ok); p.kill(); }); console.log('voci: arrivano in anticipo e a partita aperta');
}
/** Una fede dalla creazione alla disgrazia e ritorno, col server ucciso a metà. Alla pagina arriva `vista.fede`, mai ciò che sta dentro il salvataggio. */
async function fedi(s) {
  const colpa = (peso) => ({ testo: 'colpa ' + peso, a: 'a', colpe: [{ culto: 'luce', peso }] }), effetto = (testo, e) => ({ testo, a: 'a', effetti: [e] });
  writeFileSync(join(s.radice, 'prove', 'fede.json'), JSON.stringify({ versione: 'fede', inizio: { fede_buona: 'a', pizzik: 'a' }, variabili: {}, nodi: { a: { luogo: 'x', blocchi: [{ testo: 'Qui si serve {dio}.' }], opzioni: [colpa('lieve'), colpa('grave'), effetto('grazia', { t: 'fede', v: 'grazia' })] } } }));
  await s.uccidi(); copyFileSync(CAPITOLO, join(s.radice, 'capitolo1.json')); await s.avvia(); let f = await s.finestra();
  const { tabelle } = await f.si('creazione'); assert.equal(Object.keys(tabelle.precetti).length, 96); assert.equal(tabelle.precetti.pelor.precetti.length, 3);
  const crea = async (divinita, classe = 'chierico') => { const { scelte } = await f.si('completa', { scelte: { razza: 'umano', classe, genere: 'f', divinita } }); Object.assign(scelte, { nome: 'Ada', caratteristiche: { for: 10, des: 13, cos: 14, int: 8, sag: 15, car: 12 } }); const { esame } = await f.si('esamina', { scelte }); return { scelte, esame }; };
  for (const [dio, inizio] of [['sole', 'sera'], ['pelor', 'fede_buona'], ['helm', 'fede_neutra'], ['hextor', 'fede_malvagia']]) {
    const { scelte, esame } = await crea(dio); assert.deepEqual(esame.errori, []); assert(esame.inizi.includes(inizio) && !esame.inizi.some((x) => x !== inizio && (x === 'sera' || x.startsWith('fede_'))), dio);
    scelte.inizio = inizio; const r = await f.si('nuova', { partita: 'vera' + inizio.replace('_', ''), proprio: scelte, protagonista: inizio, seme: 3, modo: 'normale' }); assert.equal(r.stato.percorso[0], 'inizio_' + inizio); assert.equal(r.vista.fede.divinita, dio); assert.equal(r.vista.fede.stato, 'grazia');
  }
  const { scelte } = await crea('pelor'); let r = await f.si('nuova', { partita: 'fede', storia: 'fede', proprio: scelte, protagonista: 'fede_buona', seme: 3, modo: 'normale' });
  const pulita = () => { assert.equal(r.stato.fede, undefined); assert(!JSON.stringify(r.stato.gruppo).includes('"spento"') && !JSON.stringify(r.vista.gruppo).includes('"spento"')); };
  const va = async (i) => { r = await f.si('mossa', { partita: 'fede', versione: r.versione, mossa: { t: 'scegli', i } }); pulita(); };
  pulita(); assert.equal(r.vista.blocchi[0].testo, 'Qui si serve Pelor.'); assert.deepEqual(r.vista.opzioni.map((o) => o.colpa?.peso), ['lieve', 'grave', undefined]); const slot = JSON.stringify(r.stato.gruppo[0].slot);
  await va(0); assert.equal(r.vista.fede.stato, 'ammonito'); assert(r.eventi.some((e) => e.t === 'fede' && e.testo)); await va(0); assert.equal(r.vista.fede.stato, 'disgrazia'); assert.equal(r.vista.fede.simbolo.stato, 'spento'); assert(r.vista.fede.spenti.length);
  await f.si('salva', { partita: 'fede', versione: r.versione }); f.chiudi(); await s.uccidi(); await s.avvia(); f = await s.finestra(); r = await f.si('carica', { partita: 'fede', storia: 'fede' }); pulita(); assert.equal(r.vista.fede.stato, 'disgrazia');
  await va(2); assert.equal(r.vista.fede.stato, 'grazia'); assert.equal(JSON.stringify(r.stato.gruppo[0].slot), slot); assert.deepEqual(r.vista.fede.spenti, []);
  const ladro = (await crea(null, 'ladro')).scelte; const q = await f.si('nuova', { partita: 'ladro', storia: 'fede', proprio: ladro, protagonista: 'pizzik', seme: 3, modo: 'normale' }); assert.equal(q.vista.fede, undefined); assert(q.vista.opzioni.every((o) => !o.colpa)); f.chiudi(); console.log('fedi: quattro inizi, colpe, disgrazia, server ucciso e ritorno in grazia');
}
const chi = process.argv[2] ? [process.argv[2]] : Object.keys(PARTI); let male = 0;
await Promise.all(chi.map(async (n) => { let s; try { s = await servizio(SEME + Object.keys(PARTI).indexOf(n)); await PARTI[n](s); } catch (e) { male++; console.log(`${n}: NO`, e.stack?.slice(0, 1500)); } finally { await s?.via(); } })); process.exit(male ? 1 : 0);
