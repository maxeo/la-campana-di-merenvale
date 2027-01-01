// Ricava da riferimento/ i dati in JSON che la libreria `regole` include nel programma: node prove/dati.mjs
import { writeFileSync } from 'node:fs';
import { ARMI, MAGIE, CREATURE, PERSONAGGI, ABILITA, livello5 } from '../riferimento/schede.js';
import { RAZZE, CLASSI } from '../riferimento/creazione.js';
import '../riferimento/motore.js'; // aggiunge ad ARMI la spada dello stile Duello
import { MAPPE } from '../riferimento/mappe.js';
const scrivi = (nome, v, dove = 'regole') => writeFileSync(new URL(`../${dove}/dati/${nome}.json`, import.meta.url), JSON.stringify(v, null, 1) + '\n');
scrivi('armi', ARMI); scrivi('magie', MAGIE); scrivi('creature', CREATURE); scrivi('mappe', MAPPE); scrivi('abilita', ABILITA);
scrivi('personaggi', Object.fromEntries(Object.entries(PERSONAGGI).map(([k, f]) => [k, f()])));
scrivi('livello5', Object.fromEntries(Object.entries(PERSONAGGI).map(([k, f]) => [k, livello5(f())]))); // solo per la prova di schede::livello5
scrivi('razze', RAZZE, 'storia'); scrivi('classi', CLASSI, 'storia');
// I caratteri che non si vedono (formato, spazi, segni che si appoggiano), per il controllo del nome: intervalli [da, a].
const vuoti = []; for (let c = 0; c <= 0x10ffff; c++) if ((c < 0xd800 || c > 0xdfff) && /[\p{Cf}\p{Z}\p{M}]/u.test(String.fromCodePoint(c))) { const u = vuoti.at(-1); if (u?.[1] === c - 1) u[1] = c; else vuoti.push([c, c]); }
writeFileSync(new URL('../storia/dati/invisibili.json', import.meta.url), JSON.stringify(vuoti));
