// Le figure, le icone e le presentazioni della creazione. Qui non si decide niente: se un disegno manca resta una lettera, mai un’immagine rotta.
import { calmo, el, iniziale, immagine } from './griglia.js';

/** Come si presenta ogni razza: chi sei, che cosa succede a Brel, per chi va bene. */
export const PRESENTAZIONI = {
  umano: { chi: 'Hai orecchie tonde e puoi avere qualunque statura o colore di pelle. Conosci anche un’altra lingua e al mercato può capitarti di fare da interprete.', qui: 'Al mercato di Brel il tuo aspetto non attira sguardi particolari.', per: 'Per chi vuole sapere più cose, o avere una seconda occasione quando un tiro va male.' },
  elfo: { chi: 'Hai una figura snella e lunghe orecchie a punta. Mentre gli altri dormono, ti basta trascorrere parte della notte in trance per riposare.', qui: 'Al mercato una bambina vuole toccarti le orecchie per capire se sono vere.', per: 'Per chi vuole muoversi con destrezza e cogliere i dettagli.' },
  nano: { chi: 'Hai una corporatura tozza e robusta. Dai segni sulla pietra sai riconoscere la mano di chi l’ha lavorata.', qui: 'A Brel può capitarti che Hilde ti dia del parente in nanico e subito dopo ti chieda di sollevare un sacco.', per: 'Per chi vuole reggere i colpi e tenere il passo in armatura.' },
  halfling: { chi: 'Arrivi appena alla cintura di molti umani. In mezzo alla folla ti conviene cercare un rialzo per vedere dove vai.', qui: 'Bastiano ti avvicina una cassetta della frutta per farti arrivare al banco.', per: 'Per chi vuole muoversi con destrezza e fare amicizia facilmente.' },
  gnomo: { chi: 'Hai il naso lungo e gli occhi vivaci in un viso minuto. Sai costruire piccoli congegni e puoi lavorarci anche con poca luce.', qui: 'Alla locanda basta che ti avvicini al banco perché Bastiano ti accosti una cassetta col piede.', per: 'Per chi vuole resistere alla magia che agisce sulla mente.' },
  mezzelfo: { chi: 'Hai tratti umani e la punta delle orecchie appena accennata. Quando cala la sera riesci ancora a distinguere i volti di chi ti viene incontro.', qui: 'Al mercato anche quella piccola punta basta a incuriosire una bambina.', per: 'Per chi vuole saperci fare con la gente e scegliere più abilità.' },
  mezzorco: { chi: 'Hai spalle larghe e piccole zanne che sporgono dal labbro inferiore. A volte per intimidire qualcuno ti basta un’occhiata.', qui: 'A Brel c’è chi vorrebbe chiederti delle zanne e chi, come Bastiano, ti chiama a gran voce al banco.', per: 'Per chi vuole fare leva sulla forza e intimidire gli avversari.' },
  tiefling: { chi: 'Hai le corna ricurve e una pelle che fra gli umani non si vede. Quando passi accanto a una candela, la fiamma si piega verso di te.', qui: 'A Brel qualcuno si scusa perché ti ha guardato le corna prima ancora di salutarti.', per: 'Per chi vuole unire il carisma alla resistenza al fuoco.' },
  dragonide: { chi: 'Superi in altezza molti umani e hai il muso coperto di scaglie. Nelle mattine fredde ti esce fumo dalle narici a ogni respiro.', qui: 'Kaelos ti invita a sederti con lui e ti dice che sulla costa vede pochi altri dragonidi.', per: 'Per chi vuole contare sulla forza e soffiare come il tuo drago.' },
  aasimar: { chi: 'Hai occhi che brillano appena e superi molti umani di statura. Quando entri in una stanza buia, porti con te un po’ di luce.', qui: 'Al mercato di Brel chi ti parla da vicino può notare il bagliore dei tuoi occhi.', per: 'Per chi vuole resistere ai danni radiosi e necrotici.' },
  goblin: { chi: 'Hai un corpo minuto e nervoso, la pelle verde e grandi orecchie a punta. Quando ascolti, le orecchie si muovono e a volte qualcuno se ne accorge.', qui: 'A Brel c’è chi nasconde il borsellino appena ti vede e chi mette via i cucchiai.', per: 'Per chi vuole sganciarsi in fretta o nascondersi in combattimento.' },
};
/** Il disegno di ogni potere, per nome; stanno tutti in img/azioni. */
const POTERI = {
  'Resistenza celestiale': 'favore_divino', 'Discendenza draconica': 'soffio', 'Arma a soffio': 'soffio', 'Sensi acuti': 'sveglia', 'Retaggio fatato': 'sonno', 'Astuzia gnomesca': 'scudo', 'Fuga agile': 'disimpegno', 'Furia dei piccoli': 'pugno', Versatile: 'guida', Minaccioso: 'intimorire_infernale', 'Resilienza nanica': 'pozione', 'Robustezza nanica': 'resistenza', 'Passo pesante': 'movimento', 'Resistenza infernale': 'mani_brucianti', 'Scurovisione': 'luce',
  Ira: 'ira', 'Difesa senza armatura': 'armatura_magica', 'Ispirazione bardica': 'ispirazione', 'Dominio della Vita': 'salvare_morenti', 'Recuperare energie': 'vento', 'Stile di difesa': 'scudo_fede', 'Attacco furtivo': 'pugnale', Maestria: 'usa', 'Recupero arcano': 'scritto_illusorio', 'Arti marziali': 'arti_marziali', 'Imposizione delle mani': 'mani', 'Esploratore nato': 'guida', 'Due spade corte': 'seconda_mano', 'Magia del patto': 'conto_aperto', Incantesimi: 'prestidigitazione',
  'Benedizione dell’oscuro': 'benedizione_oscuro', 'Conto aperto': 'conto_aperto', 'Voce nel pozzo': 'creare_distruggere_acqua', 'Resilienza draconica': 'scudo_fede', 'Voce di bronzo': 'voce_bronzo', Rimbombo: 'rimbombo',
};
const ELEMENTI = { freddo: 'raggio_gelo', fulmine: 'stretta_folgorante', acido: 'fiotto_acido', fuoco: 'mani_brucianti', veleno: 'spruzzo_velenoso' };
/** L’elemento di un drago, letto dal primo dei suoi poteri. */
export const elemento = (d) => /danni da (\p{L}+)/u.exec(d[0]?.testo || '')?.[1] || '';
export const iconaPotere = (v, cl) => icona(v.privilegio ? 'privilegi/' + v.id : [v.id && `tratti/${v.id}`, disegnoDi(v)].filter(Boolean), v.nome, cl);
/** I tratti che riusano un’icona delle azioni, per id. */
const TRATTI = { umano_versatile: 'guida', viste_tante: 'resistenza', ispirazione_eroica: 'eroismo', presenza_ultraterrena: 'taumaturgia', lume: 'luce', magia_elfi_alti: 'raggio_gelo', voce_bosco: 'artificio_druidico', luci_drow: 'luci_danzanti', inganno_foglie: 'illusione_minore', amici_piccoli: 'parlare_animali', mani_bottega: 'riparare', scarica_adrenalina: 'scatto', fiato_abissale: 'spruzzo_velenoso', mano_ctonia: 'tocco_gelido', fuoco_infernale: 'dardo_fuoco', fiamma_vespro: 'fiamma_sacra' };
const disegnoDi = (v) => { const d = TRATTI[v.id] || POTERI[v.nome] || (/^Sangue di drago/.test(v.nome) && ELEMENTI[elemento([v])]); return d && 'azioni/' + d; };
const STRUMENTI = { arnesi_scasso: 'usa', borsa_erborista: 'bacca', cartografo: 'guida', ciaramella: 'ispira', corno: 'ispira', flauto: 'ispira', tamburo: 'ispira', dadi: 'prestidigitazione', mazzo_di_carte: 'prestidigitazione', gioielliere: 'identificare', fabbro: 'resistenza', muratore: 'muratore', navigatore: 'guida', pittore: 'spruzzo_colorato', scorte_calligrafo: 'scritto_illusorio', tessitore: 'mano_magica', utensili_cuoco: 'purificare_cibo_bevande', vasaio: 'riparare' };
/** Gli strumenti per tipo, nell’ordine in cui si vedono; quelli che non sono in nessuno vanno in «Altri». */
const TIPI_STRUMENTI = [['Da artigiano', ['cartografo', 'fabbro', 'gioielliere', 'muratore', 'pittore', 'scorte_calligrafo', 'tessitore', 'utensili_cuoco', 'vasaio']], ['Per la musica', ['ciaramella', 'corno', 'flauto', 'tamburo']], ['Da gioco', ['dadi', 'mazzo_di_carte']]];
export const strumentiPerTipo = (tutti) => { const noti = TIPI_STRUMENTI.flatMap(([, l]) => l); return [...TIPI_STRUMENTI, ['Altri', tutti.filter((k) => !noti.includes(k))]].map(([t, l]) => [t, l.filter((k) => tutti.includes(k))]).filter(([, l]) => l.length); };
export const iconaStrumento = (k, nome, cl) => icona('azioni/' + (STRUMENTI[k] || 'usa'), nome, cl);

/** Il primo disegno che c’è; subito, se è già caricato. */
const primo = ([f, ...altri], poi) => { if (!f) return; const v = immagine(f + '.webp'); if (v.img) poi(v.img, f); else v.p.then((i) => (i ? poi(i, f) : primo(altri, poi))); };
/** Una tessera quadrata col disegno; finché manca si vede l’iniziale. `file`: uno, o più da provare nell’ordine. */
export function icona(file, nome, classe = '') { const e = el('span', { class: 'ico ' + classe, 'aria-hidden': 'true' }, iniziale(nome)); primo([file].flat(), (i) => { e.textContent = ''; e.style.backgroundImage = `url("${i.src}")`; }); return e; }

// Dove sta il viso nelle figure: centro in frazioni della larghezza e dell’altezza, raggio in frazioni della larghezza.
/** Dov’è il viso, [x, y, raggio] in parti della larghezza e dell’altezza. Le figure intere hanno stature diverse: si cerca il cranio, e corna, code e orecchie non devono spostarlo. */
const visi = new WeakMap();
function visoDi(i) {
  if (i.height < i.width * 1.5) return [.5, .2, .3]; if (visi.has(i)) return visi.get(i);
  const A = 180, l = Math.max(1, Math.round(A * i.width / i.height)), g = el('canvas', { width: l, height: A }).getContext('2d', { willReadFrequently: true }); g.drawImage(i, 0, 0, l, A); const d = g.getImageData(0, 0, l, A).data, pieno = (x, y) => d[(y * l + x) * 4 + 3] > 128;
  let cima = 0; while (cima < A - 1 && !Array.from({ length: l }, (_, x) => pieno(x, cima)).some(Boolean)) cima++; const x = []; for (let y = cima; y < Math.min(A, cima + 12); y++) for (let k = 0; k < l; k++) if (pieno(k, y)) x.push(k);
  const cx = x.length ? (Math.min(...x) + Math.max(...x) + 1) / 2 : l / 2, r = .045 + .045 * (1 - cima / A); let cranio = cima; while (cranio < A - 1 && !pieno(Math.floor(cx), cranio)) cranio++;
  const v = [cx / l, cranio / A + r * .8, r * i.height / i.width]; visi.set(i, v); return v;
}
/** Un tondo col viso della figura. `file`: i disegni da provare, nell’ordine. */
export function medaglione(file, nome, classe = '') {
  const e = el('span', { class: 'medaglione ' + classe, 'aria-hidden': 'true' }, iniziale(nome));
  primo(file, (i) => { const [cx, cy, r] = visoDi(i), k = 1 / (2 * r), a = i.height / i.width, pos = (c, s) => ((.5 - c * s) / (1 - s)) * 100; e.textContent = ''; e.style.background = `url("${i.src}") ${pos(cx, k)}% ${pos(cy, k * a)}% / ${k * 100}% auto no-repeat, var(--fondo-viso)`; }); return e;
}
/** Una miniatura larga, per i background. */
export function miniatura(file, nome) { const e = el('span', { class: 'miniatura', 'aria-hidden': 'true' }, iniziale(nome)); primo([file], (i) => { e.textContent = ''; e.style.backgroundImage = `url("${i.src}")`; }); return e; }

/** L’illustrazione di un background, in cornice. */
export function quadro(file, nome, nuova) { const e = el('div', { class: 'quadro-crea' + (nuova ? ' entra' : ''), 'aria-hidden': 'true' }, el('span', { class: 'capolettera' }, iniziale(nome))); primo([file], (i) => { e.classList.add('pieno'); e.replaceChildren(el('img', { src: i.src, alt: '', draggable: 'false' })); }); return e; }

/** La vetrata dietro le figure: un arco a sesto acuto col rosone all’altezza dei visi. Un solo disegno, il colore lo dà il CSS. */
const VETRATA = (() => {
  const raggi = 16, cx = 200, cy = 205, p = (g, r) => [cx + r * Math.sin(g), cy - r * Math.cos(g)].map((n) => n.toFixed(1)).join(' '), pezzi = [];
  for (let i = 0; i < raggi; i++) { const a = (i / raggi) * 2 * Math.PI, b = ((i + 1) / raggi) * 2 * Math.PI, m = (a + b) / 2; pezzi.push(`<path class="v${i % 3}" d="M${p(a, 92)}L${p(a, 158)}L${p(m, 186)}L${p(b, 158)}L${p(b, 92)}A92 92 0 0 0 ${p(a, 92)}"/>`, `<path class="v${(i + 1) % 3}" d="M${p(a, 158)}L${p(m, 186)}L${p(m, 620)}L${p(a - Math.PI / raggi, 620)}L${p(a - Math.PI / raggi, 186)}Z"/>`); }
  return `<svg viewBox="0 0 400 640" preserveAspectRatio="none"><defs><radialGradient id="sole-crea"><stop offset="0" class="s0"/><stop offset="1" class="s1"/></radialGradient><linearGradient id="ombra-crea" x1="0" x2="0" y1="0" y2="1"><stop offset=".45" stop-color="#0d0a08" stop-opacity="0"/><stop offset="1" stop-color="#0d0a08" stop-opacity=".82"/></linearGradient><clipPath id="arco-crea"><path d="M12 640V250C12 130 100 50 200 8C300 50 388 130 388 250V640Z"/></clipPath></defs><g clip-path="url(#arco-crea)"><rect width="400" height="640" class="v3"/><g class="piombo">${pezzi.join('')}<circle cx="200" cy="205" r="92" fill="url(#sole-crea)"/></g><rect width="400" height="640" fill="url(#ombra-crea)"/></g><path class="cornice-arco" d="M12 640V250C12 130 100 50 200 8C300 50 388 130 388 250V640"/></svg>`;
})();
const TINTE = { aasimar: 45, dragonide: 12, elfo: 140, gnomo: 280, goblin: 95, halfling: 32, mezzelfo: 170, mezzorco: 75, nano: 210, tiefling: 345, umano: 220, barbaro: 8, bardo: 310, chierico: 48, druido: 120, guerriero: 215, ladro: 255, mago: 225, monaco: 185, paladino: 40, ranger: 105, stregone: 350, warlock: 285 };
/**
 * La scena dove il personaggio prende forma: un posto solo per tutti i passi. `mostra` cambia le figure solo quando la chiave è nuova. Se la nuova non è già pronta la vecchia si dissolve subito e la vetrata pulsa; `resta` tiene la vecchia finché serve.
 * `chi`: di chi è la figura; se è lo stesso di prima è un ritocco, e cambia di colpo: tante dissolvenze insieme la farebbero trasparente.
 * `figure`: percorsi in img/ senza estensione, o promesse di un elemento già disegnato; quelle che mancano si saltano.
 */
export function creaScena() {
  const vetro = el('span', { class: 'vetrata' }), palco = el('div', { class: 'palco-scena', 'aria-hidden': 'true' }, vetro); vetro.innerHTML = VETRATA; let ora = null, visto = null, giro = 0, tarda = 0;
  const via = (l) => { for (const v of l) { if (v.classList.contains('via')) continue; v.classList.add('via'); if (calmo()) v.remove(); else setTimeout(() => v.remove(), 260); } }, libera = () => { via(palco.querySelectorAll('.strato')); palco.classList.add('attende'); };
  return { palco, /** Sta per arrivare un’altra figura: quella di prima, anche se era ancora in arrivo, non serve più. */ aspetta(chi) { if (chi === visto && !palco.classList.contains('attende')) return; giro++; ora = visto = null; clearTimeout(tarda); libera(); }, /** 'viso' avvicina la figura, 'figura' la rimette intera. */ inquadra(quale) { palco.classList.toggle('vicino', quale === 'viso'); }, async mostra(chiave, tinta, figure, nome, classe = '', chi = chiave, resta = false) {
    if (chiave === ora) return; ora = chiave; const mio = ++giro; palco.style.setProperty('--tinta', TINTE[tinta] ?? 40); clearTimeout(tarda); if (chi !== visto && !resta) tarda = setTimeout(() => mio === giro && libera(), 70);
    const l = (await Promise.all(figure.map((f) => (typeof f === 'string' ? immagine(f + '.webp').p.then((i) => i && el('img', { src: i.src, alt: '', draggable: 'false' })) : f).catch(() => null)))).filter(Boolean); if (mio !== giro) return; clearTimeout(tarda); palco.classList.remove('attende');
    const ritocco = chi === visto, vecchi = palco.querySelectorAll('.strato'), nuovo = el('div', { class: `strato ${ritocco ? '' : 'entra '}${classe}`, 'data-figure': l.length }, l.length ? l.map((x, n) => { if (!n) palco.style.setProperty('--viso', `${visoDi(x)[1] * 100}%`); x.style.translate = `${Math.max(-9, Math.min(9, (.5 - visoDi(x)[0]) * 100))}% 0`; return el('span', { class: 'sta' }, x); }) : el('span', { class: 'capolettera' }, iniziale(nome)));
    visto = chi; palco.append(nuovo); if (ritocco) for (const v of vecchi) v.remove(); else via(vecchi);
  } };
}
