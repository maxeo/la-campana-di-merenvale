// Creazione del personaggio proprio: quinta edizione, livello 1. Funzioni pure, niente DOM.
import { ABILITA, CAR, MAGIE, mod } from './schede.js';

/** Razze. bonus: quelli veri; scuro, vel, resiste, comp, fuga, astuzia, ris: tratti che regole.js applica davvero. In `narrati` ci sono quelli che restano racconto. */
const razza = (m, f, n, o) => ({ nome: m, nomi: { m, f, n }, vel: 6, scuro: 0, tratti: [], narrati: [], ...o });
const SCURO = 'Scurovisione 18 m.', LENTO = 'Velocità 7,5 metri.';
export const RAZZE = {
  umano: razza('Umano', 'Umana', 'Umano', { bonus: { for: 1, des: 1, cos: 1, int: 1, sag: 1, car: 1 }, narrati: ['Una lingua in più.'] }),
  elfo: razza('Elfo', 'Elfa', 'Elfo', { bonus: { des: 2, int: 1 }, scuro: 12, comp: ['percezione'], tratti: ['Sensi acuti: competenza in Percezione.', SCURO], narrati: ['Trance: riposi in quattro ore, senza dormire.', 'Retaggio fatato: difficile da ammaliare.'] }),
  nano: razza('Nano', 'Nana', 'Nano', { bonus: { cos: 2, sag: 1 }, vel: 5, scuro: 12, resiste: ['veleno'], robusto: true, passoPesante: true, tratti: ['Resilienza nanica: metà danni dal veleno.', 'Robustezza nanica: 1 punto ferita in più per livello.', LENTO + ' L’armatura pesante non ti rallenta.', SCURO], narrati: ['Esperto minatore: conosci la pietra e chi l’ha lavorata.'] }),
  halfling: razza('Halfling', 'Halfling', 'Halfling', { bonus: { des: 2, car: 1 }, vel: 5, tratti: [LENTO], narrati: ['Fortuna: la sorte ti ha in simpatia.', 'Coraggio: ti spaventi meno degli altri.'] }),
  gnomo: razza('Gnomo', 'Gnoma', 'Gnomo', { bonus: { int: 2, cos: 1 }, vel: 5, scuro: 12, astuzia: true, tratti: ['Astuzia gnomesca: vantaggio ai tiri salvezza su Intelligenza, Saggezza e Carisma contro la magia.', LENTO, SCURO], narrati: ['Inventore: costruisci piccoli congegni.'] }),
  mezzelfo: razza('Mezzelfo', 'Mezzelfa', 'Mezzelfo', { bonus: { car: 2 }, aScelta: 2, abilitaInPiu: 2, scuro: 12, tratti: ['Versatile: due abilità in più.', SCURO], narrati: ['Retaggio fatato: difficile da ammaliare.'] }),
  mezzorco: razza('Mezzorco', 'Mezzorca', 'Mezzorco', { bonus: { for: 2, cos: 1 }, scuro: 12, comp: ['intimidire'], tratti: ['Minaccioso: competenza in Intimidire.', SCURO], narrati: ['Tenacia: non sai arrenderti.'] }),
  tiefling: razza('Tiefling', 'Tiefling', 'Tiefling', { bonus: { car: 2, int: 1 }, scuro: 12, resiste: ['fuoco'], tratti: ['Resistenza infernale: metà danni dal fuoco.', SCURO], narrati: ['Retaggio infernale: le candele si piegano verso di te.'] }),
  dragonide: razza('Dragonide', 'Dragonide', 'Dragonide', { bonus: { for: 2, car: 1 }, resiste: ['fuoco'], tratti: ['Discendenza draconica del fuoco: metà danni dal fuoco.'], narrati: ['Il respiro ti fuma, quando fa freddo.'] }),
  aasimar: razza('Aasimar', 'Aasimar', 'Aasimar', { bonus: { car: 2, sag: 1 }, scuro: 12, resiste: ['radioso', 'necrotico'], tratti: ['Resistenza celestiale: metà danni radiosi e necrotici.', SCURO], narrati: ['Portatore di luce: qualcosa in te illumina le stanze.'] }),
  goblin: razza('Goblin', 'Goblin', 'Goblin', { bonus: { des: 2, cos: 1 }, scuro: 12, fuga: true, ris: { furia: 1 }, tratti: ['Fuga agile: ti disimpegni o ti nascondi con un’azione bonus.', 'Furia dei piccoli: una volta per riposo, 1 danno in più contro chi è più grande.', SCURO] }),
};
/** Classi. quante: abilità dall'elenco della classe; altre due, libere, vengono dal passato del personaggio. */
export const CLASSI = {
  paladino: { nome: 'Paladino', nomi: { m: 'Paladino', f: 'Paladina', n: 'Paladino' }, ruolo: 'sera', dv: 10, ts: ['sag', 'car'], quante: 2, abilita: ['atletica', 'intimidire', 'intuizione', 'medicina', 'persuasione', 'religione'], priorita: ['for', 'car', 'cos', 'sag', 'des', 'int'], armatura: 'pesante', armi: ['spada_lunga', 'giavellotto'], stile: 'mischia',
    tratti: ['Imposizione delle mani: 5 punti ferita al giorno da distribuire col tocco. Con 5 punti cura anche una malattia.', 'Percezione del divino: senti il sacro e il profano intorno a te.'] },
  chierico: { nome: 'Chierico', nomi: { m: 'Chierico', f: 'Chierica', n: 'Chierico' }, ruolo: 'sera', dv: 8, ts: ['sag', 'car'], quante: 2, abilita: ['intuizione', 'medicina', 'persuasione', 'religione', 'storia'], priorita: ['sag', 'for', 'cos', 'car', 'des', 'int'], armatura: 'pesante', armi: ['mazza'], stile: 'cura', incCar: 'sag', trucchetti: ['fiamma_sacra'], incantesimi: ['parola_guaritrice', 'dardo_tracciante'], sempre: ['cura_ferite'],
    tratti: ['Dominio della Vita: gli incantesimi di cura di primo livello ridanno 3 punti ferita in più, e Cura ferite è sempre preparato.'] },
  mago: { nome: 'Mago', nomi: { m: 'Mago', f: 'Maga', n: 'Mago' }, ruolo: 'fenwald', dv: 6, ts: ['int', 'sag'], quante: 2, abilita: ['arcano', 'indagare', 'intuizione', 'medicina', 'religione', 'storia'], priorita: ['int', 'des', 'cos', 'sag', 'car', 'for'], armatura: 'nessuna', armi: ['pugnale'], stile: 'distanza', incCar: 'int', trucchetti: ['raggio_gelo'], incantesimi: ['dardo_incantato', 'onda_tonante', 'sonno', 'armatura_magica'], sempre: [],
    tratti: ['Recupero arcano: una volta al giorno, con un riposo breve, riprendi uno slot.'] },
  ladro: { nome: 'Ladro', nomi: { m: 'Ladro', f: 'Ladra', n: 'Ladro' }, ruolo: 'pizzik', dv: 8, ts: ['des', 'int'], quante: 4, abilita: ['acrobazia', 'atletica', 'furtivita', 'indagare', 'inganno', 'intimidire', 'intrattenere', 'intuizione', 'percezione', 'persuasione', 'rapidita'], priorita: ['des', 'cos', 'car', 'int', 'sag', 'for'], armatura: 'leggera', armi: ['spada_corta', 'arco_corto'], stile: 'distanza',
    tratti: ['Attacco furtivo: 1d6 in più una volta per turno, con vantaggio o con un alleato accanto al bersaglio.'] },
  guerriero: { nome: 'Guerriero', nomi: { m: 'Guerriero', f: 'Guerriera', n: 'Guerriero' }, ruolo: 'pizzik', dv: 10, ts: ['for', 'cos'], quante: 2, abilita: ['acrobazia', 'atletica', 'intimidire', 'intuizione', 'percezione', 'sopravvivenza', 'storia'], priorita: ['for', 'cos', 'des', 'sag', 'car', 'int'], armatura: 'due_mani', armi: ['spada_due_mani', 'balestra'], stile: 'mischia',
    tratti: ['Recuperare energie: una volta per riposo, azione bonus, ridai a te stesso 1d10 + livello punti ferita.', 'Stile di difesa: +1 alla Classe Armatura.'] },
  warlock: { nome: 'Warlock', nomi: { m: 'Warlock', f: 'Warlock', n: 'Warlock' }, ruolo: 'pizzik', dv: 8, ts: ['sag', 'car'], quante: 2, abilita: ['arcano', 'indagare', 'inganno', 'intimidire', 'natura', 'religione', 'storia'], priorita: ['car', 'des', 'cos', 'sag', 'int', 'for'], armatura: 'leggera', armi: ['pugnale', 'balestra'], stile: 'distanza', incCar: 'car', trucchetti: ['deflagrazione_occulta', 'illusione_minore'], incantesimi: ['intimorire_infernale', 'comprensione_linguaggi'], sempre: [],
    tratti: ['Magia del patto: hai pochi slot, ma tornano tutti con ogni riposo, anche breve.'] },
  barbaro: { nome: 'Barbaro', nomi: { m: 'Barbaro', f: 'Barbara', n: 'Barbaro' }, ruolo: 'pizzik', dv: 12, ts: ['for', 'cos'], quante: 2, abilita: ['atletica', 'intimidire', 'natura', 'percezione', 'sopravvivenza'], priorita: ['for', 'cos', 'des', 'sag', 'car', 'int'], armatura: 'nessuna', armi: ['ascia_bipenne', 'giavellotto'], stile: 'mischia',
    tratti: ['Ira: con l’azione bonus, due volte per riposo lungo. Per un minuto fai 2 danni in più in mischia con la Forza, dimezzi i danni delle armi e hai vantaggio alle prove e ai tiri salvezza su Forza. Finisce prima se in un turno non attacchi e nessuno ti ferisce.', 'Difesa senza armatura: la tua Classe Armatura è 10 più Destrezza e Costituzione.'] },
  ranger: { nome: 'Ranger', nomi: { m: 'Ranger', f: 'Ranger', n: 'Ranger' }, ruolo: 'pizzik', dv: 10, ts: ['for', 'des'], quante: 3, abilita: ['atletica', 'furtivita', 'indagare', 'intuizione', 'natura', 'percezione', 'sopravvivenza'], priorita: ['des', 'sag', 'cos', 'for', 'int', 'car'], armatura: 'leggera', armi: ['spada_corta', 'spada_corta', 'arco_lungo'], stile: 'distanza', trucchetti: [], incantesimi: ['marchio_cacciatore', 'cura_ferite'], sempre: [],
    tratti: ['Esploratore nato: la costa è il tuo terreno. Nelle prove di Natura e Sopravvivenza, se le conosci, il bonus di competenza vale doppio.', 'Due spade corte: dopo un attacco con la prima puoi colpire con l’altra usando l’azione bonus.'] },
  stregone: { nome: 'Stregone', nomi: { m: 'Stregone', f: 'Stregona', n: 'Stregone' }, ruolo: 'fenwald', dv: 6, ts: ['cos', 'car'], quante: 2, abilita: ['arcano', 'inganno', 'intimidire', 'intuizione', 'persuasione', 'religione'], priorita: ['car', 'cos', 'des', 'sag', 'int', 'for'], armatura: 'nessuna', armi: ['pugnale', 'balestra'], stile: 'distanza', incCar: 'car', trucchetti: ['dardo_fuoco', 'stretta_folgorante', 'luce', 'prestidigitazione'], incantesimi: ['mani_brucianti', 'scudo'], sempre: [],
    tratti: [] },
  bardo: { nome: 'Bardo', nomi: { m: 'Bardo', f: 'Barda', n: 'Bardo' }, ruolo: 'pizzik', dv: 8, ts: ['des', 'car'], quante: 3, abilita: ['acrobazia', 'arcano', 'atletica', 'furtivita', 'indagare', 'inganno', 'intimidire', 'intrattenere', 'intuizione', 'medicina', 'natura', 'percezione', 'persuasione', 'rapidita', 'religione', 'sopravvivenza', 'storia'], priorita: ['car', 'des', 'cos', 'sag', 'int', 'for'], armatura: 'leggera', armi: ['stocco', 'pugnale'], stile: 'distanza', incCar: 'car', trucchetti: ['beffa_crudele', 'mano_magica'], incantesimi: ['cura_ferite', 'sonno', 'risata_incontenibile', 'charme_persone'], sempre: [],
    tratti: ['Ispirazione bardica: con l’azione bonus dai a un compagno entro 18 metri un d6. Lo aggiunge a un attacco, a una prova o a un tiro salvezza, e si tira solo quando può cambiare l’esito. Puoi farlo tante volte quanto il tuo Carisma; tornano con un riposo lungo.'] },
  druido: { nome: 'Druido', nomi: { m: 'Druido', f: 'Druida', n: 'Druido' }, ruolo: 'sera', dv: 8, ts: ['int', 'sag'], quante: 2, abilita: ['arcano', 'intuizione', 'medicina', 'natura', 'percezione', 'religione', 'sopravvivenza'], priorita: ['sag', 'cos', 'des', 'int', 'car', 'for'], armatura: 'leggera_scudo', armi: ['scimitarra'], stile: 'mischia', incCar: 'sag', trucchetti: ['produrre_fiamma', 'guida'], incantesimi: ['cura_ferite', 'intralciare', 'luminescenza', 'onda_tonante', 'parola_guaritrice', 'bacche_benefiche'], sempre: [],
    tratti: [] },
  monaco: { nome: 'Monaco', nomi: { m: 'Monaco', f: 'Monaca', n: 'Monaco' }, ruolo: 'sera', dv: 8, ts: ['for', 'des'], quante: 2, abilita: ['acrobazia', 'atletica', 'furtivita', 'intuizione', 'religione', 'storia'], priorita: ['des', 'sag', 'cos', 'for', 'int', 'car'], armatura: 'nessuna', armi: ['spada_corta', 'arti_marziali', 'dardo'], stile: 'mischia',
    tratti: ['Arti marziali: pugni e calci usano la Destrezza. Dopo un attacco in mischia puoi darne un altro con l’azione bonus.', 'Difesa senza armatura: la tua Classe Armatura è 10 più Destrezza e Saggezza.'] },
};
export const SERIE = [15, 14, 13, 12, 10, 8], PUNTI = 27, COSTO = { 8: 0, 9: 1, 10: 2, 11: 3, 12: 4, 13: 5, 14: 7, 15: 9 };
export const GENERI = ['m', 'f', 'n'];
const ha = (o, k) => typeof k === 'string' && Object.hasOwn(o, k);
const lettere = (t) => [...t].length;

/** Quante abilità scegliere in tutto, e quante almeno dall'elenco della classe. */
export const quanteAbilita = ({ razza: r, classe: c }) => ({ tot: CLASSI[c].quante + 2 + (RAZZE[r].abilitaInPiu || 0), classe: CLASSI[c].quante });
/** Le due caratteristiche a scelta del mezzelfo: quelle indicate, o le più utili alla classe. */
const aScelta = (s) => (RAZZE[s.razza].aScelta ? s.bonus || CLASSI[s.classe].priorita.filter((k) => !RAZZE[s.razza].bonus[k]).slice(0, RAZZE[s.razza].aScelta) : []);
/** Caratteristiche con i bonus della razza. */
export function caratteristiche(s) { const o = {}; for (const k of CAR) o[k] = s.caratteristiche[k] + (RAZZE[s.razza].bonus[k] || 0) + (aScelta(s).includes(k) ? 1 : 0); return o; }
/** Quanti incantesimi di primo livello si preparano, oltre a quelli che la classe ha sempre. */
export const quantiIncantesimi = (s) => (CLASSI[s.classe].incCar ? Math.max(1, mod(caratteristiche(s)[CLASSI[s.classe].incCar]) + 1) : 0);

/** Scelte già complete per una classe: resta da scrivere il nome. */
export function proposta(classe) {
  const c = ha(CLASSI, classe) ? CLASSI[classe] : null; if (!c) throw new Error('Classe non disponibile: ' + classe);
  const s = { nome: '', genere: 'n', razza: { paladino: 'mezzelfo', chierico: 'nano', mago: 'gnomo', ladro: 'halfling', guerriero: 'umano' }[classe], classe, caratteristiche: Object.fromEntries(c.priorita.map((k, i) => [k, SERIE[i]])), abilita: [], magie: [], ritratto: null };
  const prime = { paladino: ['persuasione', 'religione', 'atletica', 'intuizione', 'percezione', 'storia'], chierico: ['medicina', 'religione', 'intuizione', 'natura'], mago: ['arcano', 'storia', 'indagare', 'medicina'], ladro: ['furtivita', 'rapidita', 'inganno', 'percezione', 'indagare', 'acrobazia'], guerriero: ['atletica', 'percezione', 'intimidire', 'sopravvivenza'] }[classe];
  s.abilita = prime.slice(0, quanteAbilita(s).tot); if (c.incCar) s.magie = [...c.trucchetti, ...c.incantesimi.slice(0, quantiIncantesimi(s))]; return s;
}

/** Elenco degli errori nelle scelte; vuoto se si può creare. */
export function controlla(s) {
  const e = []; if (!s || typeof s !== 'object') return ['Mancano le scelte.'];
  const nome = typeof s.nome === 'string' ? s.nome.trim() : ''; if (!nome) e.push('Scrivi un nome.'); else if (lettere(nome) > 30) e.push('Il nome può avere al massimo 30 caratteri.'); else if (/[\p{Cc}\u2028\u2029]/u.test(nome)) e.push('Il nome contiene caratteri che non si possono scrivere.'); else if (!/[^\p{Cf}\p{Z}\p{M}]/u.test(nome)) e.push('Scrivi un nome che si possa leggere.');
  if (!GENERI.includes(s.genere)) e.push('Scegli il genere.'); if (!ha(RAZZE, s.razza)) e.push('Scegli una razza.'); if (!ha(CLASSI, s.classe)) e.push('Scegli una classe.');
  if (s.ritratto != null && !(typeof s.ritratto === 'string' && s.ritratto.length <= 300 && /^\/(?!\/)[^\s"'<>\\]*$/.test(s.ritratto))) e.push('Il ritratto non è valido.');
  const k = s.caratteristiche, valide = k && typeof k === 'object' && CAR.every((c) => Number.isInteger(k[c]) && k[c] >= 8 && k[c] <= 15);
  if (!valide) e.push('Ogni caratteristica va da 8 a 15.'); else { const spesi = CAR.reduce((a, c) => a + COSTO[k[c]], 0); if (spesi > PUNTI) e.push(`Hai speso ${spesi} punti su ${PUNTI}.`); }
  if (!ha(RAZZE, s.razza) || !ha(CLASSI, s.classe)) return e; const R = RAZZE[s.razza], C = CLASSI[s.classe];
  if (s.bonus != null) { if (!R.aScelta) e.push('Questa razza non ha bonus a scelta.'); else if (!Array.isArray(s.bonus) || s.bonus.length !== R.aScelta || new Set(s.bonus).size !== R.aScelta || s.bonus.some((c) => !CAR.includes(c) || R.bonus[c])) { e.push('Scegli due caratteristiche diverse, oltre al Carisma.'); return e; } }
  const a = Array.isArray(s.abilita) ? s.abilita : [], q = quanteAbilita(s);
  if (a.some((x) => !ha(ABILITA, x))) e.push('C’è un’abilità che non esiste.'); else if (new Set(a).size !== a.length) e.push('Un’abilità è scelta due volte.');
  else { const gia = a.find((x) => R.comp?.includes(x)); if (gia) e.push(`${ABILITA[gia][0]} ce l’hai già per la tua razza: scegline un’altra.`); if (a.length !== q.tot) e.push(`Scegli ${q.tot} abilità: ora sono ${a.length}.`); else if (a.filter((x) => C.abilita.includes(x)).length < q.classe) e.push(`Almeno ${q.classe} abilità vanno prese fra quelle della classe.`); }
  if (s.maestria != null && (s.classe !== 'ladro' || !Array.isArray(s.maestria) || s.maestria.length !== 2 || new Set(s.maestria).size !== 2 || s.maestria.some((x) => !a.includes(x) && !R.comp?.includes(x)))) e.push('La maestria vale per due abilità che possiedi, e solo per chi è ladro.');
  const m = Array.isArray(s.magie) ? s.magie : []; if (!C.incCar) { if (m.length) e.push('Questa classe non lancia incantesimi.'); }
  else if (m.some((x) => ![...C.trucchetti, ...C.incantesimi, ...C.sempre].includes(x))) e.push('C’è un incantesimo che questa classe non può preparare.'); else if (new Set(m).size !== m.length) e.push('Un incantesimo è scelto due volte.');
  else { if (!m.some((x) => !MAGIE[x].liv)) e.push('Scegli almeno un trucchetto.'); if (valide) { const n = m.filter((x) => MAGIE[x].liv && !C.sempre.includes(x)).length, max = quantiIncantesimi(s); if (n > max) e.push(`Puoi preparare ${max} incantesimi di primo livello: ora sono ${n}.`); } }
  return e;
}

/** La scheda completa, come in PERSONAGGI. L'id è il ruolo che il personaggio ha nella storia. */
export function crea(s) {
  const errori = controlla(s); if (errori.length) throw new Error(errori.join(' ')); const R = RAZZE[s.razza], C = CLASSI[s.classe], car = caratteristiche(s), des = mod(car.des), pesante = ['pesante', 'due_mani'].includes(C.armatura), nome = s.nome.trim();
  const pfMax = Math.max(1, C.dv + mod(car.cos)) + (R.robusto ? 1 : 0), comp = [...new Set([...s.abilita, ...(R.comp || [])])], lento = pesante && car.for < 13 && !R.passoPesante; // la cotta di maglia chiede Forza 13
  const ris = { ...(R.ris || {}), ...{ paladino: { mani: 5, senso: Math.max(1, 1 + mod(car.car)) }, mago: { recupero: 1 }, guerriero: { vento: 1 } }[s.classe] };
  return {
    liv: 1, scuro: R.scuro, maestria: s.classe === 'ladro' ? [...(s.maestria || [...new Set(['furtivita', 'rapidita', ...comp])].filter((x) => comp.includes(x)).slice(0, 2))] : [], slot: C.incCar ? { 1: 2 } : {}, magie: C.incCar ? [...new Set([...s.magie, ...C.sempre])].sort((a, b) => MAGIE[a].liv - MAGIE[b].liv) : [], ris,
    tratti: [...C.tratti, ...R.tratti, ...(lento ? ['L’armatura pesa troppo per la tua Forza: ti muovi di 3 metri in meno.'] : []), ...R.narrati], pf: pfMax, cond: {},
    id: C.ruolo, nome, intero: nome, classe: C.nomi[s.genere], razza: R.nomi[s.genere], chiavi: { classe: s.classe, razza: s.razza }, genere: s.genere, ritratto: s.ritratto || null, car, pfMax,
    ca: { pesante: 18, due_mani: 17, leggera: 11 + des, nessuna: 10 + des }[C.armatura], vel: R.vel - (lento ? 2 : 0), comp, ts: [...C.ts], armi: [...C.armi], dv: C.dv, stile: C.stile,
    ...(C.armatura === 'nessuna' ? { senzaArmatura: true } : {}), ...(C.incCar ? { incCar: C.incCar } : {}), ...(s.classe === 'chierico' ? { curaPiu: 3 } : {}), ...(s.classe === 'ladro' ? { furtivo: 1 } : {}), ...(R.fuga ? { fuga: true } : {}), ...(R.astuzia ? { astuzia: true } : {}), ...(R.robusto ? { robusto: true } : {}), ...(R.resiste ? { resiste: [...R.resiste] } : {}),
  };
}
