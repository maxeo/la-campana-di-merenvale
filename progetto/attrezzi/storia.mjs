// Prepara la storia che il gioco a sé stante scarica: la compila, la fa controllare al motore, la prova, la mette in un archivio e ne firma l'elenco.
// node progetto/attrezzi/storia.mjs [--cartella avventura/storia] [--uscita progetto/lavori/contenuti/storia] [--senza-prove]
// Serve TAURI_SIGNING_PRIVATE_KEY (il file della chiave privata, o il suo contenuto) e, se ha una password, TAURI_SIGNING_PRIVATE_KEY_PASSWORD.
// In `uscita` restano storia-<impronta>.zip e storia.json, da caricare nella Release «storia» in quest'ordine.
// Il numero della storia sta in avventura/storia/pacchetto.json: il gioco prende solo un numero più alto di quello che ha. «motore» è il programma più vecchio che la gioca.
import { execSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { zip } from './contenuti.mjs';

const RADICE = fileURLToPath(new URL('../../', import.meta.url)), di = (...p) => path.join(RADICE, ...p);
const arg = (nome, altrimenti) => { const i = process.argv.indexOf('--' + nome); return i < 0 ? altrimenti : path.resolve(process.argv[i + 1]); };
const cartella = arg('cartella', di('avventura/storia')), uscita = arg('uscita', di('progetto/lavori/contenuti/storia'));
const vera = cartella === di('avventura/storia'), lavoro = mkdtempSync(path.join(tmpdir(), 'merenvale-storia-'));
const esegui = (comando, dove = RADICE, env = process.env) => execSync(comando, { cwd: dove, env, stdio: 'inherit' });

try {
  const chiave = process.env.TAURI_SIGNING_PRIVATE_KEY;
  if (!chiave) throw Error('Manca TAURI_SIGNING_PRIVATE_KEY: senza firma il gioco non prende la storia.');
  // 1. si compila; la storia vera aggiorna anche quella che sta dentro il programma e che serve il browser di casa
  const compilata = vera ? di('avventura/capitolo1.json') : path.join(lavoro, 'capitolo1.json');
  esegui(`node "${di('avventura/compila.mjs')}" "${cartella}" "${compilata}"`);
  // 2. il motore deve saper fare tutto ciò che la storia chiede
  const motore = di('avventura-rust/Cargo.toml');
  esegui(`cargo run -q --manifest-path "${motore}" -p storia --example controlla-storia -- "${compilata}"`);
  const testi = readFileSync(compilata), storia = JSON.parse(testi);
  const mio = /^version = "(.+)"/m.exec(readFileSync(motore, 'utf8'))?.[1];
  if (mio !== storia.motore) console.log(`Attenzione: la storia dice di bastarle il gioco ${storia.motore}, ma è controllata col motore ${mio}.`);
  // 3. le prove della storia e dei salvataggi, sulla storia appena compilata
  if (vera && !process.argv.includes('--senza-prove')) {
    esegui(`cargo test -q --release --manifest-path "${motore}" -p storia --test pacchetto --test capitolo --test incontri --test scontri --test viaggio`);
    esegui(`cargo test -q --release --manifest-path "${motore}" -p merenvale --test salvataggi`);
  }
  // 4. l'archivio, fatto come quelli di immagini e suoni
  const file = [['storia/capitolo1.json', testi], ['storia/viaggio-carta.json', readFileSync(di('avventura/viaggio-carta.json'))]];
  const b = zip(file), sha256 = createHash('sha256').update(b).digest('hex'), nome = `storia-${sha256}.zip`;
  const elenco = path.join(uscita, 'storia.json'), prima = existsSync(elenco) ? JSON.parse(JSON.parse(readFileSync(elenco)).dati) : null;
  if (prima && (prima.versione > storia.pacchetto || (prima.versione === storia.pacchetto && prima.gruppo.archivi[0].nome !== nome)))
    throw Error(`In ${uscita} c’è già la storia numero ${prima.versione}: alza «versione» in pacchetto.json.`);
  const dati = JSON.stringify({ tipo: 'merenvale-storia', versione: storia.pacchetto, motore: storia.motore, gruppo: { nome: 'storia', percorsi: ['storia/'], archivi: [{ nome, byte: b.length, sha256, file: file.length, uscita: 'storia' }] } });
  // 5. la firma, con la stessa chiave degli aggiornamenti
  const daFirmare = path.join(lavoro, 'dati.json'), env = { ...process.env, TAURI_SIGNING_PRIVATE_KEY_PASSWORD: process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD || '' };
  writeFileSync(daFirmare, dati);
  if (existsSync(chiave)) delete env.TAURI_SIGNING_PRIVATE_KEY;
  esegui(`npx -y @tauri-apps/cli@2.13.1 signer sign ${existsSync(chiave) ? `-f "${path.resolve(chiave)}" ` : ''}"${daFirmare}"`, lavoro, env);
  mkdirSync(uscita, { recursive: true });
  writeFileSync(path.join(uscita, nome), b);
  writeFileSync(elenco + '.tmp', JSON.stringify({ dati, firma: readFileSync(daFirmare + '.sig', 'utf8').trim() }) + '\n'); renameSync(elenco + '.tmp', elenco);
  console.log(`\nStoria numero ${storia.pacchetto} (versione ${storia.versione}) pronta in ${uscita}:\n  ${nome}\n  storia.json`);
} catch (e) {
  console.error(e.status === undefined ? e.message : 'La storia non è pronta: vedi sopra.');
  process.exitCode = 1;
} finally {
  rmSync(lavoro, { recursive: true, force: true });
}
