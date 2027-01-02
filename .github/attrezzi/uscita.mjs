// I controlli e l’elenco degli aggiornamenti di una nuova versione. Lo usa .github/workflows/uscita.yml.
//   node .github/attrezzi/uscita.mjs controlla v0.1.0        il tag è la versione del gioco, la chiave non è quella di prova
//   node .github/attrezzi/uscita.mjs elenco v0.1.0 cartella  controlla le firme dei pacchi e le carte del launcher per computer, e scrive lì latest.json
import { createHash, createPublicKey, verify } from 'node:crypto';
import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

/** L’impronta della chiave pubblica di prova, quella con cui il progetto è nato: con lei non si pubblica niente. */
const CHIAVE_DI_PROVA = '0f5896eebd675a072c20b04e6557b2d84637ef16121e2a781874f64c04646a0e';
/** I pacchi per l’aggiornamento: come finisce il nome del file → il sistema, come lo chiama il launcher (avventura-rust/app/src/novita.rs). */
const SISTEMI = {
  '-windows-x64.exe': 'windows-x86_64',
  '-android-arm64.apk': 'android-aarch64',
  // Quando ci saranno: '-linux-x64.AppImage': 'linux-x86_64', '-macos-arm64.app.tar.gz': 'darwin-aarch64'
};
/** I sistemi col launcher separato dal gioco: nella Release servono anche le sue due carte firmate (avventura-rust/launcher/attrezzi/pacco.mjs). */
const COL_LAUNCHER = ['windows-x86_64'];
const APP = fileURLToPath(new URL('../../avventura-rust/app/', import.meta.url)), LAUNCHER = fileURLToPath(new URL('../../avventura-rust/launcher/', import.meta.url)), conf = JSON.parse(readFileSync(path.join(APP, 'tauri.conf.json'), 'utf8')).plugins, chiave = conf.updater.pubkey.trim(), repository = conf.merenvale.repository;
const no = (t) => { console.error((process.env.GITHUB_ACTIONS ? '::error::' : '') + t); process.exit(1); }, da64 = (t) => Buffer.from(t.trim(), 'base64');
const versioneDi = (d) => /^version = "([^"]+)"/m.exec(readFileSync(path.join(d, 'Cargo.toml'), 'utf8'))[1], dopo = (a, b) => { const [x, y] = [a, b].map((v) => v.split('.').map(Number)), i = x.findIndex((n, k) => n !== y[k]); return i >= 0 && x[i] > y[i]; };

function controlla(tag) {
  const versione = versioneDi(APP), launcher = versioneDi(LAUNCHER);
  if (tag !== 'v' + versione) no(`Il tag è ${tag}, ma la versione in avventura-rust/app/Cargo.toml è ${versione}.`);
  if (!/^\d+\.\d+\.\d+$/.test(launcher) || dopo(launcher, versione)) no(`Il launcher è alla ${launcher}: in avventura-rust/launcher/Cargo.toml va il numero della Release in cui è cambiato l’ultima volta, al massimo ${versione}.`);
  if (process.env.GITHUB_REPOSITORY && process.env.GITHUB_REPOSITORY !== repository) no(`Il launcher cerca gli aggiornamenti in ${repository}, non in ${process.env.GITHUB_REPOSITORY}: cambia «merenvale.repository» in avventura-rust/app/tauri.conf.json.`);
  if (createHash('sha256').update(chiave).digest('hex') === CHIAVE_DI_PROVA) no('In avventura-rust/app/tauri.conf.json, plugins.updater.pubkey, c’è ancora la chiave di prova. Mettici quella vera: come si fa è in CONTRIBUIRE.md, «Pubblicare una versione».');
  return versione;
}
/** La firma minisign come la controlla il launcher: i dati, il commento e, se c’è, la versione scritta nel commento. */
function firmato(file, dati, firma, versione) {
  const k = da64(da64(chiave).toString().split('\n')[1]), [, riga, commento, tutto] = da64(firma).toString().split('\n'), s = da64(riga), c = commento.replace(/^trusted comment: /, '').replace(/\r$/, '');
  const pubblica = createPublicKey({ key: Buffer.concat([Buffer.from('302a300506032b6570032100', 'hex'), k.subarray(10)]), format: 'der', type: 'spki' });
  if (!k.subarray(2, 10).equals(s.subarray(2, 10))) no(`${path.basename(file)}: firmato con una chiave che non è quella di tauri.conf.json. Controlla il segreto TAURI_SIGNING_PRIVATE_KEY.`);
  if (s.toString('latin1', 0, 2) !== 'ED' || !verify(null, createHash('blake2b512').update(dati).digest(), pubblica, s.subarray(10)) || !verify(null, Buffer.concat([s.subarray(10), Buffer.from(c)]), pubblica, da64(tutto))) no(`${path.basename(file)}: la firma non è buona.`);
  if (versione && !c.split('\t').includes('version:' + versione)) no(`${path.basename(file)}: la firma non è per la versione ${versione}.`);
}
/** Una carta del launcher: firma buona, per questa Release, e il file che nomina è proprio quello che si pubblica. */
function carta(cosa, sistema, versione, uscita, cartella) {
  const nome = `${cosa}-${sistema}.json`, f = path.join(cartella, nome); if (!existsSync(f)) no(`Manca ${nome}: senza, il launcher per computer non trova questa versione.`);
  const { dati, firma } = JSON.parse(readFileSync(f, 'utf8')); firmato(f, Buffer.from(dati), firma);
  const d = JSON.parse(dati), atteso = { tipo: 'merenvale-programma', cosa, versione, uscita, sistema }; for (const [k, v] of Object.entries(atteso)) if (d[k] !== v) no(`${nome}: «${k}» è ${d[k]}, non ${v}.`);
  if (!/^[A-Za-z0-9][\w.-]*$/.test(d.file) || !existsSync(path.join(cartella, d.file))) no(`${nome}: manca il file ${d.file}.`);
  const b = readFileSync(path.join(cartella, d.file)); if (b.length !== d.byte || createHash('sha256').update(b).digest('hex') !== d.sha256) no(`${nome}: ${d.file} non è quello firmato.`);
  return d;
}
function elenco(tag, cartella) {
  const versione = controlla(tag), platforms = {};
  for (const f of readdirSync(cartella)) {
    const fine = Object.keys(SISTEMI).find((x) => f.endsWith(x)); if (!fine) continue;
    if (!/^[A-Za-z0-9][\w.-]*$/.test(f)) no(`${f}: nel nome solo lettere, cifre, punti e trattini.`);
    const signature = readFileSync(path.join(cartella, f + '.sig'), 'utf8').trim(); firmato(f, readFileSync(path.join(cartella, f)), signature, versione);
    const sistema = SISTEMI[fine];
    if (COL_LAUNCHER.includes(sistema)) {
      carta('gioco', sistema, versione, versione, cartella);
      if (carta('launcher', sistema, versioneDi(LAUNCHER), versione, cartella).file !== f) no(`launcher-${sistema}.json non nomina ${f}, che è quello di latest.json.`);
    }
    platforms[sistema] = { signature, url: `https://github.com/${repository}/releases/download/${tag}/${f}` };
  }
  if (!Object.keys(platforms).length) no('Nessun pacco da pubblicare.');
  for (const s of COL_LAUNCHER) if (!platforms[s]) no(`Manca l’installatore per ${s}.`);
  writeFileSync(path.join(cartella, 'latest.json'), JSON.stringify({ version: versione, platforms }, null, 2) + '\n'); console.log('latest.json: ' + Object.keys(platforms).join(', '));
}
const [cosa, tag, cartella] = process.argv.slice(2);
if (cosa === 'controlla' && tag) console.log('Si può pubblicare la ' + controlla(tag)); else if (cosa === 'elenco' && cartella) elenco(tag, cartella); else no('Uso: uscita.mjs controlla <tag> | elenco <tag> <cartella>');
