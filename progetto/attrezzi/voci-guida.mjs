// Registra le battute di Tessa nella guida: node progetto/attrezzi/voci-guida.mjs. Fa solo quelle che mancano o sono cambiate.
import fs from 'node:fs'; import os from 'node:os'; import path from 'node:path';
import { GIOCO, PORTA, SR, accendi, campioni, comprimi, detta, leggi, pocket, rifinisci, ritocca, scrivi, spegni, strana, suoneria, tempiParole } from './voci.mjs';
const GUIDA = path.join(GIOCO, 'guida'), USCITA = path.join(GUIDA, 'voci'), REGISTRO = path.join(USCITA, 'registro.json'), battute = new Map();
os.setPriority(os.constants.priority.PRIORITY_LOW); fs.mkdirSync(USCITA, { recursive: true });
const finestra = {}; for (const f of ['fontana.js', 'viaggiare.js', 'difficolta.js', 'fede.js']) new Function('window', fs.readFileSync(path.join(GUIDA, f), 'utf8'))(finestra);
const cerca = (x) => { if (!x || typeof x !== 'object') return; if (typeof x.id === 'string' && typeof x.testo === 'string') battute.set(x.id, x.testo.replace(/\*/g, '')); Object.values(x).forEach(cerca); }; cerca(finestra.GUIDA);
const reg = leggi(REGISTRO, {}), da = [...battute].filter(([id, t]) => reg[id] !== t || !fs.existsSync(path.join(USCITA, id + '.ogg'))); console.log(`${da.length} battute da fare su ${battute.size}`);
const accesa = await fetch(`http://localhost:${PORTA}/`).then(() => true, () => false); if (!accesa && da.length) await accendi();
for (const [i, [id, testo]] of da.entries()) try {
  const d = detta(testo); let r = null; for (let k = 0; k < 3 && (!r || strana(r, d)); k++) r = rifinisci(ritocca(await pocket(d, suoneria('Tessa').base), 'Tessa'), testo) || r;
  const f = path.join(USCITA, id + '.ogg'); comprimi(r.pcm, f); reg[id] = testo; scrivi(REGISTRO, reg); console.log(`${i + 1}/${da.length} ${id} ${(r.pcm.length / SR).toFixed(1)} s${strana(r, d) ? ' DUBBIA' : ''}`);
} catch (e) { console.log(id, e.message); }
// i tempi delle parole, per accenderle mentre si sentono: si misurano sui file, senza rifarli
const tempi = {}; for (const [id, testo] of battute) { const f = path.join(USCITA, id + '.ogg'); if (!fs.existsSync(f)) continue; const x = campioni(f); tempi[id] = tempiParole(x, testo, rifinisci(x, testo).inizi); }
fs.writeFileSync(path.join(GUIDA, 'tempi.js'), `// Quando si sente ogni parola di Tessa, in millesimi. Lo scrive progetto/attrezzi/voci-guida.mjs.\nwindow.GUIDA_TEMPI = ${JSON.stringify(tempi).replace(/\],/g, '],\n')};\n`); console.log(`tempi di ${Object.keys(tempi).length} battute`);
if (!accesa && da.length) spegni(); process.exit(0);
