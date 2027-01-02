// Prepara ciò che il launcher installa: il pacco del gioco, e le carte firmate che dicono al launcher che cosa c'è in una Release.
//   node attrezzi/pacco.mjs gioco v0.1.5 <eseguibile del gioco> <cartella>       fa gioco-v0.1.5-<sistema>.zip e gioco-<sistema>.json
//   node attrezzi/pacco.mjs launcher v0.1.5 <installatore del launcher> <cartella>  fa launcher-<sistema>.json per quell'installatore, che si pubblica col nome che ha
// Il pacco del gioco va messo in avventura-rust/launcher/pacco PRIMA di compilare il launcher: l'installatore lo porta con sé.
// Serve TAURI_SIGNING_PRIVATE_KEY (il file della chiave privata, o il suo contenuto) e, se ha una password, TAURI_SIGNING_PRIVATE_KEY_PASSWORD.
// Com'è fatto tutto: progetto/lavori/launcher-computer.md.
import { execSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { crc32, deflateRawSync } from 'node:zlib';

/** Il launcher più vecchio che sa installare questo gioco. Si alza solo se cambia il modo di installarlo o di aprirlo. */
const LAUNCHER = '0.1.0';
const QUI = fileURLToPath(new URL('..', import.meta.url)), APP = path.resolve(QUI, '../app');
const SISTEMA = `${{ win32: 'windows', darwin: 'darwin' }[process.platform] || process.platform}-${{ x64: 'x86_64', arm64: 'aarch64' }[process.arch] || process.arch}`;
const sha = (b) => createHash('sha256').update(b).digest('hex'), versioneDi = (d) => /^version = "([^"]+)"/m.exec(readFileSync(path.join(d, 'Cargo.toml'), 'utf8'))[1];

/** I file del gioco: le stesse «resources» del suo tauri.conf.json, [dove va, file]. */
function risorse() {
  const tutti = (d) => readdirSync(d, { recursive: true, withFileTypes: true }).filter((f) => f.isFile()).map((f) => path.join(f.parentPath, f.name)), l = [];
  for (const [da, a] of Object.entries(JSON.parse(readFileSync(path.join(APP, 'tauri.conf.json'))).bundle.resources)) {
    const p = path.join(APP, da), nome = path.basename(p);
    if (da.endsWith('/')) for (const f of tutti(p)) l.push([a + path.relative(p, f).replaceAll('\\', '/'), f]);
    else if (nome.startsWith('*')) for (const f of readdirSync(path.dirname(p)).filter((x) => x.endsWith(nome.slice(1)))) l.push([a + f, path.join(path.dirname(p), f)]);
    else l.push([a, p]);
  }
  return l;
}
/** Uno zip compresso, senza data: dagli stessi file esce lo stesso pacco. `eseguibile`: quello che su Linux e Mac si deve poter avviare. */
function zip(file, eseguibile) {
  const parti = [], sommario = []; let pos = 0;
  for (const [nome, dati] of file) {
    const n = Buffer.from(nome), corpo = deflateRawSync(dati, { level: 9 }), h = Buffer.alloc(30), s = Buffer.alloc(46);
    h.writeUInt32LE(0x04034b50); h.writeUInt16LE(20, 4); h.writeUInt16LE(0x800, 6); h.writeUInt16LE(8, 8); h.writeUInt16LE(33, 12); h.writeUInt32LE(crc32(dati), 14); h.writeUInt32LE(corpo.length, 18); h.writeUInt32LE(dati.length, 22); h.writeUInt16LE(n.length, 26);
    s.writeUInt32LE(0x02014b50); s.writeUInt16LE(0x314, 4); h.copy(s, 6, 4); s.writeUInt32LE(((0o100000 | (nome === eseguibile ? 0o755 : 0o644)) << 16) >>> 0, 38); s.writeUInt32LE(pos, 42);
    parti.push(h, n, corpo); sommario.push(s, n); pos += 30 + n.length + corpo.length;
  }
  const fine = Buffer.alloc(22), t = Buffer.concat(sommario); fine.writeUInt32LE(0x06054b50); fine.writeUInt16LE(file.length, 8); fine.writeUInt16LE(file.length, 10); fine.writeUInt32LE(t.length, 12); fine.writeUInt32LE(pos, 16);
  return Buffer.concat([...parti, t, fine]);
}
function firma(testo) {
  const chiave = process.env.TAURI_SIGNING_PRIVATE_KEY, d = mkdtempSync(path.join(tmpdir(), 'merenvale-firma-')), f = path.join(d, 'dati.json'), env = { ...process.env, TAURI_SIGNING_PRIVATE_KEY_PASSWORD: process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD || '' };
  if (!chiave) throw Error('Manca TAURI_SIGNING_PRIVATE_KEY: senza firma il launcher non installa niente.');
  if (existsSync(chiave)) delete env.TAURI_SIGNING_PRIVATE_KEY;
  try { writeFileSync(f, testo); execSync(`npx -y @tauri-apps/cli@2.13.1 signer sign ${existsSync(chiave) ? `-f "${path.resolve(chiave)}" ` : ''}"${f}"`, { cwd: d, env, stdio: ['ignore', 'ignore', 'inherit'] }); return readFileSync(f + '.sig', 'utf8').trim(); } finally { rmSync(d, { recursive: true, force: true }); }
}
function carta(cosa, versione, uscita, file, cartella, aperto = 0) {
  const b = readFileSync(file), dati = JSON.stringify({ tipo: 'merenvale-programma', cosa, versione, uscita, sistema: SISTEMA, file: path.basename(file), byte: b.length, sha256: sha(b), aperto, launcher: LAUNCHER });
  writeFileSync(path.join(cartella, `${cosa}-${SISTEMA}.json`), JSON.stringify({ dati, firma: firma(dati) }) + '\n'); console.log(`${cosa} ${versione}: ${path.basename(file)}, ${(b.length / 1e6).toFixed(1)} MB`);
}

const [cosa, tag, file, cartella, versione] = process.argv.slice(2);
if (!['gioco', 'launcher'].includes(cosa) || !/^v\d+\.\d+\.\d+$/.test(tag || '') || !cartella) { console.error('Uso: pacco.mjs gioco|launcher <tag> <file> <cartella>'); process.exit(1); }
const uscita = tag.slice(1); mkdirSync(cartella, { recursive: true });
if (cosa === 'gioco') {
  // un nome diverso da quello del launcher: il suo installatore chiude i programmi che si chiamano come lui
  const eseguibile = process.platform === 'win32' ? 'Merenvale.exe' : 'merenvale', accanto = path.join(path.dirname(file), 'WebView2Loader.dll') /* c’è solo se si compila con la toolchain gnu */, file2 = [[eseguibile, file], ...(existsSync(accanto) ? [['WebView2Loader.dll', accanto]] : []), ...risorse()].map(([n, f]) => [n, readFileSync(f)]);
  file2.push(['pacco.json', Buffer.from(JSON.stringify({ versione: uscita, eseguibile, file: file2.map(([n, b]) => [n, b.length, sha(b)]) }))]);
  for (const f of readdirSync(cartella)) if (/^gioco-/.test(f)) rmSync(path.join(cartella, f));
  const z = path.join(cartella, `gioco-${tag}-${SISTEMA}.zip`); writeFileSync(z, zip(file2, eseguibile)); carta('gioco', uscita, uscita, z, cartella, file2.reduce((n, [, b]) => n + b.length, 0));
} else {
  const qui = path.join(cartella, path.basename(file)); if (path.resolve(file) !== path.resolve(qui)) copyFileSync(file, qui);
  if (!statSync(qui).size) throw Error('L’installatore è vuoto.');
  carta('launcher', versione || versioneDi(QUI), uscita, qui, cartella);
}
