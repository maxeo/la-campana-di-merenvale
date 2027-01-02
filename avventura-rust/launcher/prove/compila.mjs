// Compila ciò che serve a passaggio.mjs, con nome, identificativo e chiave di prova: il gioco com'era nella 0.1 col suo installatore, il gioco nuovo, e due versioni del launcher.
// Uso: node prove/compila.mjs <cartella>. Un passo alla volta; quelli già fatti non si ripetono.
import { execSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const QUI = fileURLToPath(new URL('..', import.meta.url)), APP = path.resolve(QUI, '../app'), D = path.resolve(process.argv[2]), CHIAVE = path.join(D, 'chiave'), NOME = 'Merenvale di prova'; mkdirSync(D, { recursive: true });
const esegui = (c, cwd = QUI, env = {}) => execSync(c, { cwd, env: { ...process.env, ...env }, stdio: 'inherit' }), TAURI = 'npx -y @tauri-apps/cli@2.13.1';
if (!existsSync(CHIAVE)) execSync(`${TAURI} signer generate --ci -p prova -w "${CHIAVE}"`, { stdio: 'ignore' });
const pubkey = readFileSync(CHIAVE + '.pub', 'utf8').trim(), plugins = JSON.parse(readFileSync(path.join(APP, 'tauri.conf.json'))).plugins; plugins.updater.pubkey = pubkey;
const firma = { TAURI_SIGNING_PRIVATE_KEY: CHIAVE, TAURI_SIGNING_PRIVATE_KEY_PASSWORD: 'prova' };
/** Solo per le prove: si compila in fretta e il programma è lento. Quella da pubblicare resta ottimizzata. */
const SVELTA = { CARGO_PROFILE_RELEASE_LTO: 'off', CARGO_PROFILE_RELEASE_OPT_LEVEL: '0', CARGO_PROFILE_RELEASE_CODEGEN_UNITS: '16', CARGO_INCREMENTAL: '1', CARGO_BUILD_JOBS: '8' };
/** Il linker di gnu conta al massimo 65535 simboli esportati, e il gioco non ottimizzato ne ha di più: non servono. */
const GNU = /gnu/.test(process.env.RUSTUP_TOOLCHAIN || '') ? { RUSTFLAGS: '-C link-arg=-Wl,--exclude-all-symbols' } : {};
function tauri(dove, version, altro) {
  const conf = path.join(D, 'conf.json'); writeFileSync(conf, JSON.stringify({ productName: NOME, mainBinaryName: NOME, identifier: 'it.merenvale.prova', version, plugins })); esegui(`${TAURI} build ${altro} --config "${conf}"`, dove, { ...SVELTA, ...(dove === APP ? GNU : {}) });
}
const installatore = (dove, v, file) => { const d = path.join(dove, 'target/release/bundle/nsis'), f = readdirSync(d).find((x) => x.includes(`_${v}_`) && x.endsWith('.exe')); copyFileSync(path.join(d, f), file); esegui(`${TAURI} signer sign -f "${CHIAVE}" -p prova --app-version ${v} "${file}"`, D); };
const PASSI = ['vecchio-0.1.3.exe', 'gioco.exe', 'setup-0.1.90.exe', 'setup-0.1.92.exe'], passo = (f, fai) => { if (!existsSync(path.join(D, f))) { const t = Date.now(); console.log(`— ${PASSI.indexOf(f) + 1} di ${PASSI.length}: ${f}`); fai(path.join(D, f)); console.log(`— ${f} fatto in ${Math.round((Date.now() - t) / 1000)} s`); } };

passo('vecchio-0.1.3.exe', (f) => { tauri(APP, '0.1.3', '--bundles nsis'); installatore(APP, '0.1.3', f); });
passo('gioco.exe', (f) => { tauri(APP, '0.1.90', '--no-bundle'); const r = path.join(APP, 'target/release'); copyFileSync(path.join(r, 'WebView2Loader.dll'), path.join(D, 'WebView2Loader.dll')); copyFileSync(path.join(r, NOME + '.exe'), f); });
for (const v of ['0.1.90', '0.1.92']) passo(`setup-${v}.exe`, (f) => {
  rmSync(path.join(QUI, 'pacco'), { recursive: true, force: true }); esegui(`node attrezzi/pacco.mjs gioco v${v} "${path.join(D, 'gioco.exe')}" pacco`, QUI, firma);
  tauri(QUI, v, '--bundles nsis'); installatore(QUI, v, f);
});
// le Release finte
for (const v of ['0.1.90', '0.1.91', '0.1.92']) {
  const u = path.join(D, 'uscite', 'v' + v); mkdirSync(u, { recursive: true });
  // la 0.1.91 non si apre: al posto del gioco c'è un programma che finisce subito
  esegui(`node attrezzi/pacco.mjs gioco v${v} "${v === '0.1.91' ? path.join(process.env.SystemRoot, 'System32/where.exe') : path.join(D, 'gioco.exe')}" "${u}"`, QUI, firma);
  if (v !== '0.1.91') esegui(`node attrezzi/pacco.mjs launcher v${v} "${path.join(D, `setup-${v}.exe`)}" "${u}" ${v}`, QUI, firma);
}
rmSync(path.join(QUI, 'pacco'), { recursive: true, force: true }); console.log('Pronto:', D);
