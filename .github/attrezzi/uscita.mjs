// I controlli e l’elenco degli aggiornamenti di una nuova versione. Lo usa .github/workflows/uscita.yml.
//   node .github/attrezzi/uscita.mjs controlla v0.1.0        il tag è la versione del gioco, la chiave non è quella di prova
//   node .github/attrezzi/uscita.mjs elenco v0.1.0 cartella  controlla le firme dei pacchi nella cartella e scrive lì latest.json
import { createHash, createPublicKey, verify } from 'node:crypto';
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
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
const APP = fileURLToPath(new URL('../../avventura-rust/app/', import.meta.url)), conf = JSON.parse(readFileSync(path.join(APP, 'tauri.conf.json'), 'utf8')).plugins, chiave = conf.updater.pubkey.trim(), repository = conf.merenvale.repository;
const no = (t) => { console.error((process.env.GITHUB_ACTIONS ? '::error::' : '') + t); process.exit(1); }, da64 = (t) => Buffer.from(t.trim(), 'base64');

function controlla(tag) {
  const versione = /^version = "([^"]+)"/m.exec(readFileSync(path.join(APP, 'Cargo.toml'), 'utf8'))[1];
  if (tag !== 'v' + versione) no(`Il tag è ${tag}, ma la versione in avventura-rust/app/Cargo.toml è ${versione}.`);
  if (process.env.GITHUB_REPOSITORY && process.env.GITHUB_REPOSITORY !== repository) no(`Il launcher cerca gli aggiornamenti in ${repository}, non in ${process.env.GITHUB_REPOSITORY}: cambia «merenvale.repository» in avventura-rust/app/tauri.conf.json.`);
  if (createHash('sha256').update(chiave).digest('hex') === CHIAVE_DI_PROVA) no('In avventura-rust/app/tauri.conf.json, plugins.updater.pubkey, c’è ancora la chiave di prova. Mettici quella vera: come si fa è in CONTRIBUIRE.md, «Pubblicare una versione».');
  return versione;
}
/** La firma minisign come la controlla il launcher: il file, il commento e la versione scritta nel commento. */
function firmato(file, firma, versione) {
  const k = da64(da64(chiave).toString().split('\n')[1]), [, riga, commento, tutto] = da64(firma).toString().split('\n'), s = da64(riga), c = commento.replace(/^trusted comment: /, '').replace(/\r$/, '');
  const pubblica = createPublicKey({ key: Buffer.concat([Buffer.from('302a300506032b6570032100', 'hex'), k.subarray(10)]), format: 'der', type: 'spki' });
  if (!k.subarray(2, 10).equals(s.subarray(2, 10))) no(`${path.basename(file)}: firmato con una chiave che non è quella di tauri.conf.json. Controlla il segreto TAURI_SIGNING_PRIVATE_KEY.`);
  if (s.toString('latin1', 0, 2) !== 'ED' || !verify(null, createHash('blake2b512').update(readFileSync(file)).digest(), pubblica, s.subarray(10)) || !verify(null, Buffer.concat([s.subarray(10), Buffer.from(c)]), pubblica, da64(tutto))) no(`${path.basename(file)}: la firma non è buona.`);
  if (!c.split('\t').includes('version:' + versione)) no(`${path.basename(file)}: la firma non è per la versione ${versione}.`);
}
function elenco(tag, cartella) {
  const versione = controlla(tag), platforms = {};
  for (const f of readdirSync(cartella)) {
    const fine = Object.keys(SISTEMI).find((x) => f.endsWith(x)); if (!fine) continue;
    if (!/^[A-Za-z0-9][\w.-]*$/.test(f)) no(`${f}: nel nome solo lettere, cifre, punti e trattini.`);
    const signature = readFileSync(path.join(cartella, f + '.sig'), 'utf8').trim(); firmato(path.join(cartella, f), signature, versione);
    platforms[SISTEMI[fine]] = { signature, url: `https://github.com/${repository}/releases/download/${tag}/${f}` };
  }
  if (!Object.keys(platforms).length) no('Nessun pacco da pubblicare.');
  writeFileSync(path.join(cartella, 'latest.json'), JSON.stringify({ version: versione, platforms }, null, 2) + '\n'); console.log('latest.json: ' + Object.keys(platforms).join(', '));
}
const [cosa, tag, cartella] = process.argv.slice(2);
if (cosa === 'controlla' && tag) console.log('Si può pubblicare la ' + controlla(tag)); else if (cosa === 'elenco' && cartella) elenco(tag, cartella); else no('Uso: uscita.mjs controlla <tag> | elenco <tag> <cartella>');
