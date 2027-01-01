// La storia di prova dei viaggi: i capitoli 2 e 3 veri di storia/, con la loro carta, e in più le partenze di storia-viaggio/. Uso: node prove/viaggio.mjs. Con «prove» in fondo rompe i dati uno per volta e controlla che il compilatore se ne accorga.
// Scrive prove/storia-viaggio.json, che si gioca aprendo la pagina con ?storia=storia-viaggio.
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { compila, leggiCartella } from '../compila.mjs';
const qui = dirname(fileURLToPath(import.meta.url)), PROVE = process.argv.at(-1) === 'prove';
// del primo capitolo resta solo la bibbia
const testi = [...leggiCartella(join(qui, '../storia')).filter((f) => !/^\d/.test(f.nome)), { nome: 'prova.txt', testo: readFileSync(join(qui, 'storia-viaggio/prova.txt'), 'utf8') }];
for (const f of testi) f.testo = f.testo.replaceAll('\r\n', '\n');
const cambia = (nome, a, b) => { const f = testi.find((x) => x.nome === nome), n = f.testo.replace(a, b); if (n === f.testo) throw new Error(`In ${nome} non trovo ${a}`); f.testo = n; };
cambia('bibbia.txt', /^ +\[se visto\.scala\b.*\n/gm, ''); cambia('agganci.txt', /=\+ fine\n[^]*?\n(?==\+)/, '');
/** Come i testi, ma con viaggi.json, viaggi-casuali.json e viaggio.txt cambiati. */
const rompi = ({ dati = () => {}, casuali = () => {}, nodi = (t) => t }) => testi.map((f) => { if (f.nome === 'viaggio.txt') return { ...f, testo: nodi(f.testo) }; const cambio = { 'viaggi.json': dati, 'viaggi-casuali.json': casuali }[f.nome]; if (!cambio) return f; const d = JSON.parse(f.testo); return { ...f, testo: cambio(d) ?? JSON.stringify(d) }; });
const ROTTI = {
  'JSON rotto': [{ dati: () => '{' }, /non è JSON/],
  'scena d’ingresso che non c’è': [{ dati: (d) => { d.incontri[0].ingresso = 'nessuno'; } }, /nessuno/],
  'scena di rientro che non c’è': [{ dati: (d) => { d.incontri[2].rientri = ['nessuno']; } }, /nessuno/],
  'rientro mai raggiunto': [{ dati: (d) => { d.incontri[3].rientri.push('pg_campo'); } }, /non si raggiunge mai/],
  'incontro senza ritorno': [{ dati: (d) => { d.incontri[2].rientri = ['sp_salto']; } }, /riapre la carta prima di un rientro|non si torna più/],
  'tratta sconosciuta': [{ dati: (d) => { d.incontri[2].tratte = ['rupe:tunnel']; } }, /tratta sconosciuta/],
  'luogo sconosciuto': [{ dati: (d) => { d.tratte.molo.a = 'atlantide'; } }, /luoghi sconosciuti/],
  'rischio fuori misura': [{ dati: (d) => { d.tratte.molo.varianti.moli.rischio = 9; } }, /rischio/],
  'terreno inventato': [{ dati: (d) => { d.tratte.molo.varianti.moli.terreno = 'luna'; } }, /terreno/],
  'ore sbagliate': [{ dati: (d) => { d.tratte.molo.varianti.moli.ore = 0; } }, /ore non valide/],
  'in mare senza ore': [{ dati: (d) => { d.tratte.brocche.varianti.bassa.terreno = 'mare'; } }, /le ore vanno scritte/],
  'di notte con un punto fisso': [{ dati: (d) => { d.incontri.at(-1).dove = 0.5; } }, /niente «dove»/],
  'momento inventato': [{ dati: (d) => { d.incontri.at(-1).quando = 'alba'; } }, /giorno o notte/],
  'voce scritta male': [{ dati: (d) => { d.incontri[0].obligato = true; } }, /voce sconosciuta/],
  'condizione sconosciuta': [{ dati: (d) => { d.incontri[0].se = 'pippo=1'; } }, /pippo/],
  'incontro ripetuto': [{ dati: (d) => { d.incontri[1].id = 'guado'; } }, /ripetuto/],
  'meta senza strada': [{ dati: (d) => { delete d.tratte.rupe; d.incontri = d.incontri.slice(0, 2); } }, /nessuna strada porta/],
  'strada che può chiudersi': [{ dati: (d) => { d.tratte.molo.se = 'visto.sp_latte'; } }, /può essere chiusa/],
  'meta verso una scena che non c’è': [{ nodi: (t) => t.replace('@meta sottoporto -> sp_banchina', '@meta sottoporto -> nessuna') }, /nessuna/],
  'meta sconosciuta': [{ nodi: (t) => t.replace('@meta sottoporto', '@meta atlantide') }, /luogo di viaggio sconosciuto/],
  'carta senza mete': [{ nodi: (t) => t.replace(/(== vg_mattino[^]*?@viaggio[^\n]*\n)[^]*?\n\n/, '$1\n') }, /senza nessuna/],
  'campo senza un testo': [{ casuali: (d) => { delete d.campo.riposo; } }, /campo, riposo: |manca il testo/],
  'campo tolto': [{ casuali: (d) => { delete d.campo; } }, /manca il testo/],
  'campo vuoto': [{ casuali: (d) => { d.campo.cena = []; } }, /manca il testo/],
  'momento del campo inventato': [{ casuali: (d) => { d.campo.pranzo = ['Si mangia.']; } }, /voce sconosciuta: «pranzo»/],
  'battuta del campo scritta male': [{ casuali: (d) => { d.campo.veglia.push('Io: ho sonno'); } }, /deve cominciare con «/],
  'segnaposto rotto al campo': [{ casuali: (d) => { d.campo.cena.push('Mangia {nom}.'); } }, /segnaposto rotto/],
  'direttiva scritta male': [{ nodi: (t) => t.replace('@viaggio brel | capitolo 2', '@viaggio brel, capitolo 2') }, /si scrive «@viaggio/],
};
if (PROVE) { let no = 0; for (const [nome, [cambio, atteso]] of Object.entries(ROTTI)) try { const c = compila(rompi(cambio)); assert.equal(c.storia, null, 'nessun errore'); assert(c.errori.some((e) => atteso.test(e.t)), JSON.stringify(c.errori.slice(0, 3))); console.log('ok  ' + nome); } catch (e) { no++; console.log(`NO  ${nome}: ${e.message}`); } process.exit(no ? 1 : 0); }
const { storia, errori, avvisi, conti } = compila(testi);
for (const { q, t } of avvisi) if (/^(viaggi|viaggio|prova)\./.test(q)) console.log(`${q}: avviso: ${t}`); for (const { q, t } of errori) console.error(`${q}: ERRORE: ${t}`);
if (!storia) process.exit(1); writeFileSync(join(qui, 'storia-viaggio.json'), JSON.stringify(storia)); console.log(`Scritta la storia dei viaggi: ${conti.nodi} nodi, ${storia.viaggi.incontri.length} incontri. Avvisi: ${avvisi.length}.`);
