// Schede di personaggi e creature, armi e incantesimi. Quinta edizione (SRD 5.1); aasimar, goblin e il dominio di Hilde sono adattamenti nostri.
// Distanze in caselle da 1,5 m.
export const CAR = ['for', 'des', 'cos', 'int', 'sag', 'car'];
export const NOMI_CAR = { for: 'Forza', des: 'Destrezza', cos: 'Costituzione', int: 'Intelligenza', sag: 'Saggezza', car: 'Carisma' };
export const ABILITA = {
  acrobazia: ['Acrobazia', 'des'], arcano: ['Arcano', 'int'], atletica: ['Atletica', 'for'], furtivita: ['Furtività', 'des'], indagare: ['Indagare', 'int'],
  inganno: ['Inganno', 'car'], intimidire: ['Intimidire', 'car'], intuizione: ['Intuizione', 'sag'], medicina: ['Medicina', 'sag'], natura: ['Natura', 'int'],
  percezione: ['Percezione', 'sag'], persuasione: ['Persuasione', 'car'], rapidita: ['Rapidità di mano', 'des'], religione: ['Religione', 'int'], storia: ['Storia', 'int'],
  sopravvivenza: ['Sopravvivenza', 'sag'], intrattenere: ['Intrattenere', 'car'],
};
// portata: caselle in mischia; gittata: [normale, massima]
export const ARMI = {
  spada_lunga: { nome: 'Spada lunga', dado: '1d8', car: 'for', tipo: 'taglio', portata: 1 },
  spada_due_mani: { nome: 'Spada lunga a due mani', dado: '1d10', car: 'for', tipo: 'taglio', portata: 1 },
  giavellotto: { nome: 'Giavellotto', dado: '1d6', car: 'for', tipo: 'perforante', gittata: [6, 24] },
  spada_corta: { nome: 'Spada corta', dado: '1d6', car: 'des', tipo: 'perforante', portata: 1, agile: true },
  arco_corto: { nome: 'Arco corto', dado: '1d6', car: 'des', tipo: 'perforante', gittata: [16, 64], agile: true },
  pugnale: { nome: 'Pugnale', dado: '1d4', car: 'des', tipo: 'perforante', portata: 1, agile: true },
  mazza: { nome: 'Mazza', dado: '1d6', car: 'for', tipo: 'contundente', portata: 1 },
  balestra: { nome: 'Balestra leggera', dado: '1d8', car: 'des', tipo: 'perforante', gittata: [16, 64] },
  // capitoli 2 e 3
  balestra_pesante: { nome: 'Balestra pesante', dado: '1d10', car: 'des', tipo: 'perforante', gittata: [20, 80], dueMani: true, ricarica: true },
  spada_corta_1: { nome: 'Spada corta +1', dado: '1d6', car: 'des', tipo: 'perforante', portata: 1, agile: true, leggera: true, metallo: true, magica: 1 },
  arco_corto_1: { nome: 'Arco corto +1', dado: '1d6', car: 'des', tipo: 'perforante', gittata: [16, 64], agile: true, dueMani: true, magica: 1 },
  martello_leggero_1: { nome: 'Martello leggero +1', dado: '1d4', car: 'for', tipo: 'contundente', portata: 1, leggera: true, metallo: true, magica: 1 },
  martello_leggero_1_lanciato: { nome: 'Martello leggero +1 lanciato', dado: '1d4', car: 'for', tipo: 'contundente', gittata: [4, 12], base: 'martello_leggero_1', metallo: true, magica: 1 },
};
// tempo: azione o bonus; genere: attacco, ts, dardi, cura, sonno, armatura
export const MAGIE = {
  raggio_gelo: { nome: 'Raggio di gelo', liv: 0, tempo: 'azione', genere: 'attacco', gittata: 12, dado: '1d8', tipo: 'freddo', rallenta: true, testo: 'Attacco a distanza. Danni da freddo e il bersaglio si muove di 3 metri in meno fino al tuo prossimo turno.' },
  fiamma_sacra: { nome: 'Fiamma sacra', liv: 0, tempo: 'azione', genere: 'ts', ts: 'des', gittata: 12, dado: '1d8', tipo: 'radioso', senzaCopertura: true, testo: 'Il bersaglio evita i danni radiosi con un tiro salvezza su Destrezza. Ignora la copertura.' },
  dardo_incantato: { nome: 'Dardo incantato', liv: 1, tempo: 'azione', genere: 'dardi', gittata: 24, dado: '1d4+1', numero: 3, tipo: 'forza', testo: 'Tre dardi che colpiscono sempre: 1d4+1 ciascuno.' },
  onda_tonante: { nome: 'Onda tonante', liv: 1, tempo: 'azione', genere: 'area', forma: 'cubo', lato: 3, ts: 'cos', dado: '2d8', meta: true, spinge: 2, tipo: 'tuono', testo: 'Un cubo di 4,5 metri davanti a te. Chi fallisce su Costituzione subisce 2d8 e viene spinto di 3 metri. Colpisce anche gli amici.' },
  sonno: { nome: 'Sonno', liv: 1, tempo: 'azione', genere: 'sonno', forma: 'sfera', raggio: 4, gittata: 18, dado: '5d8', testo: 'Addormenta creature fino a 5d8 punti ferita, dalla più debole. Non funziona sui non morti. Colpisce anche gli amici.' },
  armatura_magica: { nome: 'Armatura magica', liv: 1, tempo: 'azione', genere: 'armatura', gittata: 1, testo: 'La Classe Armatura di chi non porta armatura diventa 13 + Destrezza.' },
  cura_ferite: { nome: 'Cura ferite', liv: 1, tempo: 'azione', genere: 'cura', gittata: 1, dado: '1d8', testo: 'Con un tocco ridai 1d8 + Saggezza punti ferita.' },
  parola_guaritrice: { nome: 'Parola guaritrice', liv: 1, tempo: 'bonus', genere: 'cura', gittata: 12, dado: '1d4', testo: 'Azione bonus, a distanza: ridai 1d4 + Saggezza punti ferita.' },
  dardo_tracciante: { nome: 'Dardo tracciante', liv: 1, tempo: 'azione', genere: 'attacco', gittata: 24, dado: '4d6', tipo: 'radioso', segna: true, testo: 'Attacco a distanza: 4d6 radiosi. Il prossimo attacco contro il bersaglio ha vantaggio.' },
  palla_fuoco: { nome: 'Palla di fuoco', liv: 3, tempo: 'azione', genere: 'area', forma: 'sfera', raggio: 4, gittata: 30, ts: 'des', dado: '8d6', meta: true, tipo: 'fuoco', testo: 'Una sfera di 6 metri di raggio: 8d6 da fuoco, metà con un tiro salvezza su Destrezza. Colpisce anche gli amici.' },
};
const pg = (o) => ({ liv: 1, scuro: 0, maestria: [], slot: {}, magie: [], ris: {}, tratti: [], pf: o.pfMax, cond: {}, ...o });
export const PERSONAGGI = {
  sera: () => pg({ id: 'sera', nome: 'Sera', intero: 'Sera Lumenne', classe: 'Paladina', razza: 'Aasimar', car: { for: 16, des: 10, cos: 14, int: 8, sag: 12, car: 16 }, pfMax: 12, ca: 18, vel: 6, scuro: 12,
    comp: ['atletica', 'intuizione', 'persuasione', 'religione'], ts: ['sag', 'car'], armi: ['spada_lunga', 'giavellotto'], ris: { mani: 5, senso: 4, luce: 1 }, dv: 10, stile: 'mischia',
    tratti: ['Imposizione delle mani: 5 punti ferita al giorno da distribuire col tocco. Con 5 punti cura anche una malattia.', 'Percezione del divino: senti il sacro e il profano intorno a te.', 'Mani guaritrici degli aasimar: una volta al giorno ridai 1 punto ferita.', 'Scurovisione 18 m.'] }),
  fenwald: () => pg({ id: 'fenwald', nome: 'Fenwald', intero: 'Fenwald Quillbrand', classe: 'Mago', razza: 'Gnomo', car: { for: 8, des: 14, cos: 14, int: 16, sag: 12, car: 10 }, pfMax: 8, ca: 12, senzaArmatura: true, vel: 5, scuro: 12,
    comp: ['arcano', 'storia', 'indagare', 'medicina'], ts: ['int', 'sag'], armi: ['pugnale'], magie: ['raggio_gelo', 'dardo_incantato', 'onda_tonante', 'sonno', 'armatura_magica'], incCar: 'int', slot: { 1: 2 }, ris: { recupero: 1 }, dv: 6, stile: 'distanza', astuzia: true,
    tratti: ['Recupero arcano: una volta al giorno, con un riposo breve, riprende uno slot.', 'Astuzia gnomesca: vantaggio ai tiri salvezza su Intelligenza, Saggezza e Carisma contro la magia.', 'Scurovisione 18 m.'] }),
  pizzik: () => pg({ id: 'pizzik', nome: 'Pizzik', intero: 'Pizzik Morrowsell', classe: 'Ladro', razza: 'Goblin', car: { for: 8, des: 16, cos: 14, int: 12, sag: 10, car: 14 }, pfMax: 10, ca: 14, vel: 6, scuro: 12,
    comp: ['furtivita', 'rapidita', 'acrobazia', 'inganno', 'indagare', 'percezione'], maestria: ['furtivita', 'rapidita'], ts: ['des', 'int'], armi: ['spada_corta', 'arco_corto'], furtivo: 1, fuga: true, ris: { furia: 1 }, dv: 8, stile: 'distanza',
    tratti: ['Attacco furtivo: 1d6 in più una volta per turno, con vantaggio o con un alleato accanto al bersaglio.', 'Fuga agile: ti disimpegni o ti nascondi con un’azione bonus.', 'Furia dei piccoli: una volta per riposo, 1 danno in più contro chi è più grande.', 'Scurovisione 18 m.'] }),
  // Le regole del warlock stanno solo in Rust: qui, per il compilatore e le prove, combatte con le armi.
  kaelos: () => pg({ id: 'kaelos', nome: 'Kaelos', intero: 'Kaelos Ardhane', classe: 'Warlock', razza: 'Dragonide', car: { for: 13, des: 16, cos: 12, int: 8, sag: 10, car: 16 }, pfMax: 9, ca: 14, vel: 6,
    comp: ['inganno', 'indagare', 'intuizione', 'persuasione'], ts: ['sag', 'car'], armi: ['balestra', 'pugnale'], incCar: 'car', dv: 8, stile: 'distanza', tratti: ['Resistenza ai danni da fulmine.'] }),
  hilde: () => pg({ id: 'hilde', nome: 'Hilde', intero: 'Hilde Brunagor', classe: 'Chierica', razza: 'Nana', car: { for: 14, des: 10, cos: 14, int: 10, sag: 16, car: 12 }, pfMax: 11, ca: 18, vel: 5, scuro: 12,
    comp: ['medicina', 'intuizione', 'religione', 'natura'], ts: ['sag', 'car'], armi: ['mazza'], magie: ['fiamma_sacra', 'cura_ferite', 'parola_guaritrice', 'dardo_tracciante'], incCar: 'sag', slot: { 1: 2 }, dv: 8, stile: 'cura', curaPiu: 2,
    tratti: ['Dominio della Fornace: le tue cure ridanno 2 punti ferita in più.', 'Resilienza nanica: vantaggio contro il veleno.', 'Scurovisione 18 m.'] }),
  renzo: () => pg({ id: 'renzo', nome: 'Renzo', intero: 'Renzo Calvani', classe: 'Guerriero', razza: 'Umano', car: { for: 16, des: 13, cos: 15, int: 10, sag: 12, car: 14 }, pfMax: 12, ca: 17, vel: 6,
    comp: ['atletica', 'intimidire', 'percezione', 'sopravvivenza'], ts: ['for', 'cos'], armi: ['spada_due_mani', 'balestra'], ris: { vento: 1 }, dv: 10, stile: 'mischia',
    tratti: ['Recuperare energie: una volta per riposo, azione bonus, ridai a te stesso 1d10+1 punti ferita.', 'Stile di difesa: +1 alla Classe Armatura.'] }),
};
/** Le stesse schede al livello 5, per la Palestra. */
export function livello5(p) {
  const extra = { sera: { pfMax: 44, attacchi: 2, slot: { 1: 4, 2: 2 }, punizione: true, ris: { mani: 25, senso: 4, luce: 1 } }, fenwald: { pfMax: 32, slot: { 1: 4, 2: 3, 3: 2 }, magie: [...p.magie, 'palla_fuoco'] },
    pizzik: { pfMax: 38, furtivo: 3, schivata: true, azioneScaltra: true }, hilde: { pfMax: 43, slot: { 1: 4, 2: 3, 3: 2 } }, renzo: { pfMax: 44, attacchi: 2, ris: { ...p.ris, impeto: 1 } }, kaelos: { pfMax: 33 } }[p.id];
  const forte = { sera: 'car', fenwald: 'int', pizzik: 'des', hilde: 'sag', renzo: 'for', kaelos: 'car' }[p.id];
  const q = { ...p, ...extra, liv: 5, car: { ...p.car, [forte]: p.car[forte] + 2 } };
  if (p.id === 'pizzik') q.ca++;
  return { ...q, pf: q.pfMax };
}
export const CREATURE = {
  annegato: { nome: 'Annegato', gs: '1/4', car: { for: 13, des: 6, cos: 16, int: 3, sag: 6, car: 5 }, pfMax: 22, ca: 8, vel: 4, scuro: 12, ts: ['sag'], nonMorto: true, tenacia: true, grande: true, ia: 'annegato', img: 'annegato', attacco: { nome: 'Schianto', col: 3, dado: '1d6+1', tipo: 'contundente', portata: 1 } },
  ratto: { nome: 'Topo gigante', gs: '1/8', car: { for: 7, des: 15, cos: 11, int: 2, sag: 10, car: 4 }, pfMax: 7, ca: 12, vel: 6, scuro: 12, ts: [], branco: true, ia: 'branco', img: 'topo-gigante', attacco: { nome: 'Morso', col: 4, dado: '1d4+2', tipo: 'perforante', portata: 1 } },
  lupo: { nome: 'Lupo', gs: '1/4', car: { for: 12, des: 15, cos: 12, int: 3, sag: 12, car: 6 }, pfMax: 11, ca: 13, vel: 8, ts: [], branco: true, ia: 'branco', img: 'lupo', attacco: { nome: 'Morso', col: 4, dado: '2d4+2', tipo: 'perforante', portata: 1 } },
  melma: { nome: 'Melma grigia', gs: '1/2', car: { for: 12, des: 6, cos: 16, int: 1, sag: 6, car: 2 }, pfMax: 22, ca: 8, vel: 2, scuro: 12, ts: [], resiste: ['acido', 'freddo', 'fuoco'], ia: 'lenta', img: 'melma-grigia', attacco: { nome: 'Pseudopodo', col: 3, dado: '1d6+1', piu: '2d6', tipoPiu: 'acido', tipo: 'contundente', portata: 1 } },
  // capitoli 2 e 3
  malvivente: { nome: 'Malvivente', gs: '1/2', car: { for: 15, des: 11, cos: 14, int: 10, sag: 10, car: 11 }, pfMax: 32, ca: 11, vel: 6, ts: [], comp: ['intimidire'], branco: true, ia: 'branco', img: 'malvivente', attacchi: 2, attacco: { nome: 'Mazza', col: 4, dado: '1d6+2', tipo: 'contundente', portata: 1 }, tiro: { arma: 'balestra_pesante', col: 2, dado: '1d10', tipo: 'perforante' }, natura: 'umanoide', capisce: true },
  bandito: { nome: 'Bandito', gs: '1/8', car: { for: 11, des: 12, cos: 12, int: 10, sag: 10, car: 10 }, pfMax: 11, ca: 12, vel: 6, ts: [], ia: 'altra', img: 'bandito', attacco: { nome: 'Scimitarra', col: 3, dado: '1d6+1', tipo: 'taglio', portata: 1 }, tiro: { arma: 'balestra', col: 3, dado: '1d8+1', tipo: 'perforante' }, natura: 'umanoide', capisce: true },
  balestriere: { nome: 'Bandito con la balestra', gs: '1/8', car: { for: 11, des: 12, cos: 12, int: 10, sag: 10, car: 10 }, pfMax: 11, ca: 12, vel: 6, ts: [], ia: 'arciere', img: 'balestriere', attacco: { nome: 'Scimitarra', col: 3, dado: '1d6+1', tipo: 'taglio', portata: 1 }, tiro: { arma: 'balestra', col: 3, dado: '1d8+1', tipo: 'perforante' }, natura: 'umanoide', capisce: true },
  scheletro: { nome: 'Scheletro', gs: '1/4', car: { for: 10, des: 14, cos: 15, int: 6, sag: 8, car: 5 }, pfMax: 13, ca: 13, vel: 6, scuro: 12, ts: [], nonMorto: true, ia: 'altra', img: 'scheletro', attacco: { nome: 'Spada corta', col: 4, dado: '1d6+2', tipo: 'perforante', portata: 1 }, tiro: { arma: 'arco_corto', col: 4, dado: '1d6+2', tipo: 'perforante' }, natura: 'non_morto', capisce: true, immune: ['veleno'], vulnerabile: ['contundente'], immuneCond: ['avvelenato', 'indebolimento'] },
  minatore: { nome: 'Minatore scheletro', gs: '1/4', car: { for: 10, des: 14, cos: 15, int: 6, sag: 8, car: 5 }, pfMax: 13, ca: 13, vel: 6, scuro: 12, ts: [], nonMorto: true, ia: 'altra', img: 'minatore-scheletro', attacco: { nome: 'Piccone', col: 4, dado: '1d6+2', tipo: 'perforante', portata: 1 }, natura: 'non_morto', capisce: true, immune: ['veleno'], vulnerabile: ['contundente'], immuneCond: ['avvelenato', 'indebolimento'] },
  armatura: { nome: 'Armatura animata', gs: '1', car: { for: 14, des: 11, cos: 13, int: 1, sag: 3, car: 1 }, pfMax: 33, ca: 18, vel: 5, ts: [], ia: 'altra', img: 'armatura-animata', attacchi: 2, attacco: { nome: 'Schianto', col: 4, dado: '1d6+2', tipo: 'contundente', portata: 1 }, natura: 'costrutto', cieca: 12, immune: ['veleno', 'psichico'], immuneCond: ['accecato', 'affascinato', 'assordato', 'indebolimento', 'avvelenato', 'paralizzato', 'pietrificato', 'spaventato'] },
};
export const mod = (n) => Math.floor((n - 10) / 2);
export const competenza = (p) => 2 + Math.floor(((p.liv || 1) - 1) / 4);
export function bonusAbilita(p, a) { const [, c] = ABILITA[a]; return mod(p.car[c]) + (p.maestria?.includes(a) ? 2 : p.comp?.includes(a) ? 1 : 0) * competenza(p) + (p.liv >= 2 && p.chiavi?.classe === 'bardo' && !p.maestria?.includes(a) && !p.comp?.includes(a) ? Math.floor(competenza(p) / 2) : 0); }
export const passivo = (p, a) => 10 + bonusAbilita(p, a);
export const bonusTs = (p, c) => mod(p.car[c]) + (p.ts?.includes(c) ? competenza(p) : 0);
