// Prepara gli archivi che il gioco a sé stante scarica: immagini, suoni, voci. Un archivio fatto non cambia più: i file nuovi o rifatti vanno in archivi nuovi.
// node progetto/attrezzi/contenuti.mjs crea|controlla|ricompatta <gruppo> [uscita]
// `uscita` è la Release dove si caricheranno gli archivi nuovi. MERENVALE_VERO indica la radice coi file; l'uscita è relativa alla cartella di lavoro.
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { createHash } from 'node:crypto';
import { crc32 } from 'node:zlib';

const [azione, gruppo, uscita] = process.argv.slice(2), radice = process.env.MERENVALE_VERO || '.', avventura = path.join(radice, 'avventura');
const elenco = 'avventura/contenuti.json', archivi = 'progetto/lavori/contenuti', blocco = path.join(radice, 'progetto/lavori/voci/in-corso.json');
const sha = (b) => createHash('sha256').update(b).digest('hex');
/** I file di una cartella e di quelle dentro; i JSON e gli stili stanno già nel programma. */
const dentro = (d) => (fs.existsSync(path.join(avventura, d)) ? fs.readdirSync(path.join(avventura, d), { withFileTypes: true }).flatMap((f) => (f.isDirectory() ? dentro(d + f.name + '/') : /\.(json|css)$/.test(f.name) ? [] : [d + f.name])) : []);
const GRUPPI = {
  immagini: { obbligatorio: true, percorsi: ['img/'], file: () => dentro('img/') },
  suoni: { percorsi: ['suoni/'], file: () => dentro('suoni/') },
  // le frasi sono quelle dell'indice: nella cartella ne restano di vecchie. Con loro quelle della guida
  voci: { percorsi: ['voci/', 'guida/voci/'], file: () => ['voci/indice.json', ...Object.keys(JSON.parse(fs.readFileSync(path.join(avventura, 'voci/indice.json'))).file).map((k) => `voci/${k}.ogg`), ...dentro('guida/voci/')], fermo },
};
function verifica(ok, errore) { if (!ok) throw Error(errore); }
function fermo() {
  if (!fs.existsSync(blocco)) return;
  const { pid } = JSON.parse(fs.readFileSync(blocco));
  try { process.kill(pid, 0); } catch (e) { if (e.code === 'ESRCH') return; }
  throw Error('Registrazione in corso, attendi che finisca.');
}
/** Le stesse regole di avventura-rust/contenuti. */
const valido = (f, g) => f.length <= 250 && g.percorsi.some((p) => f.startsWith(p)) && f.split('/').every((p) => /^(?!\.)[\w.-]{1,100}(?<!\.)$/.test(p)) && /\.(avif|webp|png|jpe?g|svg|ogg|opus|json)$/.test(f);

// ZIP32 stored, data fissa 1 gennaio 1980. Nessun campo facoltativo.
export function zip(file) {
  const parti = [], sommario = [];
  let pos = 0;
  for (const [nome, dati] of file) {
    const n = Buffer.from(nome), h = Buffer.alloc(30), s = Buffer.alloc(46);
    h.writeUInt32LE(0x04034b50); h.writeUInt16LE(20, 4); h.writeUInt16LE(33, 12);
    h.writeUInt32LE(crc32(dati), 14); h.writeUInt32LE(dati.length, 18);
    h.writeUInt32LE(dati.length, 22); h.writeUInt16LE(n.length, 26);
    s.writeUInt32LE(0x02014b50); s.writeUInt16LE(20, 4); h.copy(s, 6, 4);
    s.writeUInt32LE(pos, 42); parti.push(h, n, dati); sommario.push(s, n);
    pos += h.length + n.length + dati.length;
  }
  const fine = Buffer.alloc(22), tabella = Buffer.concat(sommario);
  fine.writeUInt32LE(0x06054b50); fine.writeUInt16LE(file.length, 8); fine.writeUInt16LE(file.length, 10);
  fine.writeUInt32LE(tabella.length, 12); fine.writeUInt32LE(pos, 16);
  return Buffer.concat([...parti, tabella, fine]);
}

/** Ricontrolla un archivio già fatto e ne aggiunge le impronte. */
function precedente(a, g, impronte) {
  const errore = 'Archivio non valido: ' + a.nome, b = fs.readFileSync(path.join(archivi, a.nome)), file = new Map();
  verifica(a.nome === `${gruppo}-${a.sha256}.zip` && b.length === a.byte && sha(b) === a.sha256, errore);
  for (let p = 0; b.readUInt32LE(p) === 0x04034b50;) {
    const inizio = p + 30 + b.readUInt16LE(p + 26), fine = inizio + b.readUInt32LE(p + 18);
    const nome = b.toString('utf8', p + 30, inizio), dati = b.subarray(inizio, fine);
    verifica(!file.has(nome) && valido(nome, g), errore);
    file.set(nome, dati); impronte.set(nome, sha(dati)); p = fine;
  }
  verifica(file.size === a.file && zip([...file]).equals(b), errore);
}

function esegui() {
  const g = GRUPPI[gruppo];
  verifica(['crea', 'controlla', 'ricompatta'].includes(azione) && g, `Usa crea, controlla o ricompatta, e uno fra ${Object.keys(GRUPPI).join(', ')}.`);
  g.fermo?.();
  const tutto = fs.existsSync(elenco) ? JSON.parse(fs.readFileSync(elenco)) : { versione: 2, gruppi: [] };
  verifica(tutto.versione === 2, 'Versione sconosciuta.');
  const vecchio = tutto.gruppi.find((x) => x.nome === gruppo)?.archivi || [], dove = uscita || vecchio.at(-1)?.uscita || gruppo + '-001';
  verifica(/^[a-z0-9][a-z0-9.-]*$/.test(dove), 'Nome della Release non valido.');
  const nuovo = azione === 'ricompatta' ? [] : [...vecchio], impronte = new Map(), cambiati = [], nomi = g.file().sort();
  for (const a of nuovo) precedente(a, g, impronte);
  let peso = 0;
  for (const nome of nomi) {
    const f = path.join(avventura, nome);
    verifica(valido(nome, g), 'Nome non valido: ' + nome);
    verifica(fs.existsSync(f), 'Manca il file ' + nome);
    const dati = fs.readFileSync(f), hash = sha(dati);
    verifica(dati.length && dati.length <= 64 * 1024 * 1024, 'Dimensione non valida: ' + nome);
    if (hash !== impronte.get(nome)) { cambiati.push({ nome, hash }); peso += dati.length + 76 + 2 * nome.length; }
  }
  g.fermo?.();
  if (azione === 'controlla') {
    verifica(nuovo.length && !cambiati.length, `Elenco da aggiornare: ${cambiati.length} file nuovi o cambiati.`);
    return console.log(`${gruppo}: verificati ${nomi.length} file.`);
  }
  fs.mkdirSync(archivi, { recursive: true });
  function salva(file) {
    const b = zip(file), sha256 = sha(b), nome = `${gruppo}-${sha256}.zip`, f = path.join(archivi, nome);
    if (fs.existsSync(f)) verifica(sha(fs.readFileSync(f)) === sha256, 'Archivio corrotto: ' + nome);
    else { fs.writeFileSync(f + '.tmp', b); fs.renameSync(f + '.tmp', f); }
    // se esce identico a uno di prima resta nella sua Release, ma torna in fondo
    const prima = nuovo.findIndex((a) => a.nome === nome), noto = vecchio.find((a) => a.nome === nome);
    if (prima >= 0) nuovo.splice(prima, 1);
    nuovo.push(noto || { nome, byte: b.length, sha256, file: file.length, uscita: dove });
  }
  const soglia = peso / Math.max(1, Math.ceil(peso / 75000000));
  let pezzi = [], byte = 0;
  for (const { nome, hash } of cambiati) {
    const dati = fs.readFileSync(path.join(avventura, nome));
    verifica(sha(dati) === hash, 'File cambiato durante il lavoro: ' + nome);
    pezzi.push([nome, dati]); byte += dati.length + 76 + 2 * nome.length;
    if (byte >= soglia || pezzi.length === 60000) { salva(pezzi); pezzi = []; byte = 0; }
  }
  if (pezzi.length) salva(pezzi);
  g.fermo?.();
  const { obbligatorio = false, percorsi } = g, gruppi = [...tutto.gruppi.filter((x) => x.nome !== gruppo), { nome: gruppo, obbligatorio, percorsi, archivi: nuovo }], ordine = Object.keys(GRUPPI);
  gruppi.sort((a, b) => ordine.indexOf(a.nome) - ordine.indexOf(b.nome));
  fs.writeFileSync(elenco + '.tmp', JSON.stringify({ versione: 2, gruppi }, null, 2) + '\n'); fs.renameSync(elenco + '.tmp', elenco);
  console.log(`${gruppo}: ${cambiati.length} file nuovi o cambiati, ${nuovo.length} archivi, ${Math.round(nuovo.reduce((n, a) => n + a.byte, 0) / 1e6)} MB.`);
}
// `storia.mjs` ne usa lo zip: si esegue solo se lanciato
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) try { esegui(); } catch (e) { console.error(e.message); process.exitCode = 1; }
