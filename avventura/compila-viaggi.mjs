// I viaggi della storia: legge viaggi.json, le righe «@viaggio» e «@meta» dei testi, e controlla che nessuna strada resti senza uscita. Lo usa compila.mjs.
//
// Nei testi, in fondo a un nodo senza opzioni:
//   @viaggio brel | capitolo 2 | giorno 2        la carta si apre da Brel; il calendario non è mai prima del giorno 2. Con «| scadenza 21» la carta avvisa chi arriverebbe dopo il giorno 21
//   [se !visto.sp_latte] @meta santa_maren -> sp_latte {effetti}        una destinazione aperta e la scena in cui si arriva; la meta uguale al punto di partenza vuol dire restare
//
// Chilometri e ore li calcola questo file: linea d’aria per 1,7, poi il passo del terreno per otto ore di cammino al giorno. `km` e `ore` si scrivono solo dove il conto non vale: una rupe, una barca, un quartiere, una strada che gira al largo.
// Oltre le otto ore si dorme, nel paese se c’è una locanda e se no all’aperto. Per ogni ora di strada o di campo il motore tira; quando esce un incontro tira il d100, e il numero dice a quale fascia tocca. Probabilità e fasce stanno in regole/dati/difficolta.json, sotto «viaggi».
//
// viaggi.json (tempi in ore, punti nelle unità della carta; rischio: 0 senza incontri, 1 sicura, 2 normale, 3 pericolosa):
//   luoghi    { id: { nome, punto: [x, y], locanda?, se? } }        se: finché non vale, di lì non si passa e il nome non si dice
//   tratte    { id: { da, a, salita?, se?, punti?, luogo?, varianti: { id: { nome, motivo?, terreno, rischio, tratti?, fasce?, km?, ore?, ore_ritorno?, se?, punti? } } }        salita: al ritorno si scende, e si va un po’ più svelti; luogo: lo sfondo degli eventi brevi }
//             tratti: [{ fino: da 0 a 1, rischio }] per i pezzi di strada con un rischio diverso. fasce: [{ se?, per: [pericolo, ostacolo, stranezza, aiuto] }], moltiplicatori con cui la storia sposta il dado su questa strada
//   incontri  [ { id, fascia, ripetibile?, nota, tratte: ['tratta' o 'tratta:variante'], capitoli?, quando?: 'notte' (se no di giorno), se?, peso?, obbligato?, dove?: da 0 a 1, ingresso, effetti?, rientri: [nodo o { nodo, verso?, ore? }], ore?: numero o [{ se?, ore }], atteso?: finché la scena d’ingresso non è scritta l’incontro non c’è } ]
//             fascia: nefasto (il numero 1), pericolo, ostacolo, stranezza, aiuto, meraviglioso (il 100). nota: la riga che ne resta nel diario di viaggio. Gli obbligati capitano a un punto fisso (`dove`), non passano dal dado e non hanno fascia.
//             oppure { terreni: [...] } al posto di tratte. Ogni incontro capita una volta sola in tutta la partita, se non è ripetibile. Quando la storia arriva a un rientro si torna sulla carta; con `verso` si cambia strada fino a quel luogo, e poi si entra in `nodo`.
//
// viaggi-casuali.json: gli eventi brevi, composti a caso, e le frasi del diario.
//   per ogni fascia { chi: [pezzi], cosa: [pezzi], esito: [pezzi] }: il motore ne pesca uno per parte e li mette in fila. Un pezzo è un testo oppure { testo, terreni?, quando?: 'giorno' | 'notte', effetti?, ore? }. Gli esiti di nefasto e meraviglioso lasciano sempre un segno: effetti o ore.
//   diario: [ testo con {n}, oppure { testo, terreni?, quando?, solo?: 1 o 100 } ]
//   campo: i testi della sera, della veglia e del risveglio, uno per ogni voce di CAMPO: { cena: [righe] }. Una riga è narrazione oppure «Io: «…»», come nelle scene. Se ne legge al massimo uno per notte, mai due volte di fila lo stesso, e non hanno effetti.
export const FILE = 'viaggi.json', CASUALI = 'viaggi-casuali.json';
export const FASCE = ['nefasto', 'pericolo', 'ostacolo', 'stranezza', 'aiuto', 'meraviglioso'];
/** Quando si legge ogni testo del campo. */
const CAMPO = { cena: 'mangiano tutti', mezza_razione: 'mezza razione a testa', digiuno_regge: 'qualcuno salta la cena e regge', digiuno_cede: 'qualcuno salta la cena e non regge', veglia: 'si prosegue senza dormire', seconda_veglia: 'dalla seconda notte di fila senza dormire', riposo: 'dopo una notte interrotta una volta', riposo_rotto: 'dopo una notte interrotta più volte' };
/** Chilometri in un giorno di otto ore. In mare le ore si scrivono. */
const PASSO = { città: 28, costa: 28, pianura: 28, bosco: 22, collina: 22, sentiero: 22, montagna: 15, palude: 15, fango: 15, mare: 0 }, TERRENI = Object.keys(PASSO), KM = 0.22, STRADA = 1.7, DISCESA = 0.85, ID = /^[\p{L}\d_]+$/u;

/** `c`: gli attrezzi di compila.mjs. Scrive in c.S.viaggi, che resta senza valore se non c’è viaggi.json: le altre storie non cambiano. */
export function conViaggi({ S, E, A, condizione, effetti, destinazione, daVerificare, testo, blocco }) {
  const ore = (n, q) => { if (!(typeof n === 'number' && n > 0 && n <= 400)) E(q, `ore non valide: «${n}»`); return Math.round(n * 60); };
  const chiavi = (o, buone, q) => { for (const k in o) if (!buone.includes(k)) E(q, `voce sconosciuta: «${k}»`); };
  const punto = (p) => Array.isArray(p) && p.length === 2 && p.every(Number.isFinite), se = (x, q) => (x === undefined ? {} : { se: condizione(String(x), q) });

  const momento = (x, q) => { if (x && !['giorno', 'notte'].includes(x)) E(q, '«quando» è giorno o notte'); return x ? { notte: x === 'notte' } : {}; }, terreni = (l, q) => { for (const t of l || []) if (!TERRENI.includes(t)) E(q, `terreno sconosciuto: «${t}»`); return l?.length ? { terreni: l } : {}; };
  const quattro = (l, q) => { if (!(Array.isArray(l) && l.length === 4 && l.every((x) => Number.isFinite(x) && x > 0 && x <= 4))) E(q, 'servono quattro moltiplicatori, fra 0 e 4: pericolo, ostacolo, stranezza, aiuto'); return l; };

  /** Gli eventi brevi e le frasi del diario. Un evento è intero in «chi», oppure in tre pezzi: «chi», «cosa» ed «esito». */
  function leggiCasuali(f) {
    if (!S.viaggi) return; if (!f) return E(CASUALI, 'manca: servono gli eventi brevi e le frasi del diario'); let d; try { d = JSON.parse(f.testo); } catch (e) { return E(CASUALI, `non è JSON: ${e.message}`); } const V = S.viaggi; V.casuali = {}; V.frasi = []; chiavi(d, [...FASCE, 'diario', 'campo'], CASUALI);
    const pezzo = (x, q, buone) => { const o = typeof x === 'string' ? { testo: x } : x; chiavi(o, buone, q); if (!o.testo) E(q, 'manca il testo'); return o; };
    for (const fascia of FASCE) {
      const t = d[fascia]; if (!t) continue; chiavi(t, ['chi', 'cosa', 'esito'], `${CASUALI}: ${fascia}`); const o = (V.casuali[fascia] = {});
      for (const parte of ['chi', 'cosa', 'esito']) { const l = t[parte] || [], intero = !t.cosa?.length && !t.esito?.length; if (!l.length && (parte === 'chi' || !intero)) E(`${CASUALI}: ${fascia}`, `manca «${parte}»`); o[parte] = l.map((x, i) => { const q = `${CASUALI}: ${fascia}, ${parte} ${i + 1}`, p = pezzo(x, q, ['testo', 'terreni', 'quando', 'effetti', 'ore']); if (parte === (intero ? 'chi' : 'esito') && ['nefasto', 'meraviglioso'].includes(fascia) && !p.effetti && !p.ore) E(q, 'questo esito deve lasciare un segno: effetti o ore'); return { testo: testo(p.testo, q), ...terreni(p.terreni, q), ...momento(p.quando, q), ...(p.effetti ? { effetti: effetti(p.effetti, q) } : {}), ...(p.ore ? { minuti: ore(p.ore, q) } : {}) }; }); if (l.length && !o[parte].some((p) => !p.terreni && p.notte === undefined)) A(`${CASUALI}: ${fascia}`, `«${parte}» non ha niente che vada bene dappertutto`); }
    }
    V.campo = {}; chiavi(d.campo || {}, Object.keys(CAMPO), `${CASUALI}: campo`);
    for (const [k, quando] of Object.entries(CAMPO)) { const q = `${CASUALI}: campo, ${k}`, l = d.campo?.[k]; if (!(Array.isArray(l) && l.length && l.every((r) => typeof r === 'string' && r.trim()))) { E(q, `manca il testo, un elenco di righe: si legge quando ${quando}`); continue; } V.campo[k] = l.map((r, i) => blocco(r.trim(), q, i + 1)); }
    V.frasi = (d.diario || []).map((x, i) => { const q = `${CASUALI}: diario ${i + 1}`, p = pezzo(x, q, ['testo', 'terreni', 'quando', 'solo']); if (p.testo?.split('{n}').length !== 2) E(q, 'nella frase ci vuole {n}, una volta sola'); if (p.solo !== undefined && ![1, 100].includes(p.solo)) E(q, '«solo» è 1 o 100'); return { testo: p.testo, ...terreni(p.terreni, q), ...momento(p.quando, q), ...(p.solo ? { solo: p.solo } : {}) }; });
  }
  /** `scritta`: se c’è una scena con quel nome. */
  function leggi(f, scritta = () => true) {
    if (!f) return; let d; try { d = JSON.parse(f.testo); } catch (e) { return E(FILE, `non è JSON: ${e.message}`); }
    const V = (S.viaggi = { giornata: ore(8, FILE), luoghi: {}, tratte: {}, incontri: [] }); chiavi(d, ['luoghi', 'tratte', 'incontri'], FILE);
    for (const [id, l] of Object.entries(d.luoghi || {})) { const q = `${FILE}: luogo ${id}`; chiavi(l, ['nome', 'punto', 'locanda', 'se'], q); if (!ID.test(id)) E(q, 'nome non ammesso'); if (!l.nome) E(q, 'manca il nome'); if (!punto(l.punto)) E(q, 'il punto si scrive [x, y]'); V.luoghi[id] = { nome: l.nome, punto: l.punto, ...(l.locanda ? { locanda: true } : {}), ...se(l.se, q) }; }
    for (const [id, t] of Object.entries(d.tratte || {})) {
      const q = `${FILE}: tratta ${id}`, capi = [t.da, t.a].map((x) => V.luoghi[x]); chiavi(t, ['da', 'a', 'salita', 'se', 'punti', 'varianti', 'luogo'], q); if (t.luogo) daVerificare.push(() => S.luoghi[t.luogo] || E(q, `luogo sconosciuto: «${t.luogo}»`)); if (!ID.test(id)) E(q, 'nome non ammesso'); if (!capi[0] || !capi[1] || t.da === t.a) { E(q, `luoghi sconosciuti o uguali: «${t.da}» e «${t.a}»`); continue; } if (!Object.keys(t.varianti || {}).length) E(q, 'serve almeno una variante');
      const linea = (p, q) => { if (p && !(Array.isArray(p) && p.every(punto))) { E(q, 'i punti si scrivono [[x, y], …]'); return [capi[0].punto, capi[1].punto]; } return [capi[0].punto, ...(p || []), capi[1].punto]; }, varianti = {};
      for (const [v, x] of Object.entries(t.varianti || {})) {
        const r = `${q}, variante ${v}`; chiavi(x, ['nome', 'motivo', 'ore', 'ore_ritorno', 'km', 'terreno', 'rischio', 'tratti', 'fasce', 'se', 'punti'], r); if (!ID.test(v)) E(r, 'nome non ammesso'); if (!x.nome) E(r, 'manca il nome'); if (!TERRENI.includes(x.terreno)) E(r, `terreno sconosciuto: «${x.terreno}». Ammessi ${TERRENI.join(', ')}`); const rischio = (n) => { if (!(Number.isInteger(n) && n >= 0 && n <= 3)) E(r, 'il rischio va da 0 a 3'); return n; }; rischio(x.rischio); let prima = 0; const tratti = (x.tratti || []).map((p) => { chiavi(p, ['fino', 'rischio'], r); if (!(p.fino > prima && p.fino <= 1)) E(r, 'i tratti vanno in ordine, con «fino» fra 0 e 1'); prima = p.fino; return [p.fino, rischio(p.rischio)]; }), spinte = (x.fasce || []).map((p) => { chiavi(p, ['se', 'per'], r); return { ...se(p.se, r), per: quattro(p.per, r) }; });
        const punti = linea(x.punti ?? t.punti, r), aria = Math.hypot(capi[0].punto[0] - capi[1].punto[0], capi[0].punto[1] - capi[1].punto[1]) * KM, km = x.km ?? Math.max(1, Math.round(aria * STRADA)); if (!(km > 0)) E(r, `chilometri non validi: «${x.km}»`);
        const passo = PASSO[x.terreno]; if (x.ore === undefined && passo === 0) E(r, 'in mare le ore vanno scritte'); const min = x.ore === undefined ? Math.round((km / (passo || 28)) * 480) : ore(x.ore, r);
        varianti[v] = { nome: x.nome, motivo: x.motivo || '', minuti: min, ritorno: x.ore_ritorno === undefined ? Math.round(min * (t.salita ? DISCESA : 1)) : ore(x.ore_ritorno, r), km, terreno: x.terreno, rischio: x.rischio, ...(tratti.length ? { tratti } : {}), ...(spinte.length ? { fasce: spinte } : {}), ...se(x.se, r), punti };
      }
      V.tratte[id] = { da: t.da, a: t.a, ...(t.luogo ? { luogo: t.luogo } : {}), ...se(t.se, q), varianti };
    }
    const visti = new Set();
    for (const i of d.incontri || []) {
      if (i.atteso && !scritta(i.ingresso)) { A(`${FILE}: incontro ${i.id}`, `la scena «${i.ingresso}» non è ancora scritta: per ora non capita`); continue; }
      const q = `${FILE}: incontro ${i.id}`; chiavi(i, ['id', 'fascia', 'ripetibile', 'nota', 'tratte', 'terreni', 'capitoli', 'quando', 'se', 'peso', 'obbligato', 'dove', 'ingresso', 'effetti', 'rientri', 'ore', 'atteso'], q); if (!ID.test(i.id || '') || visti.has(i.id)) E(q, 'nome mancante, non ammesso o ripetuto'); visti.add(i.id);
      if (!i.tratte?.length === !i.terreni?.length) E(q, 'servono le tratte oppure i terreni'); for (const t of i.tratte || []) { const [a, b] = t.split(':'); if (!V.tratte[a] || (b && !V.tratte[a].varianti[b])) E(q, `tratta sconosciuta: «${t}»`); } terreni(i.terreni, q); momento(i.quando, q); if (!i.obbligato && !FASCE.includes(i.fascia)) E(q, `serve la fascia: ${FASCE.join(', ')}`); if (!i.obbligato && !i.nota) E(q, 'manca la nota per il diario di viaggio'); if (i.obbligato && (i.fascia || i.ripetibile || i.peso)) E(q, 'un incontro obbligato non passa dal dado: niente fascia, peso o ripetibile'); if (!i.obbligato && i.dove) E(q, 'solo gli incontri obbligati hanno un punto fisso: niente «dove»');
       if (i.quando === 'notte' && i.dove) E(q, 'di notte ci si ferma dove capita: niente «dove»'); if (i.peso !== undefined && !(Number.isInteger(i.peso) && i.peso > 0)) E(q, 'il peso è un numero da 1 in su'); if (i.dove !== undefined && !(i.dove > 0 && i.dove < 1)) E(q, '«dove» sta fra 0 e 1, estremi esclusi'); if (!i.ingresso) E(q, 'manca la scena d’ingresso'); if (!i.rientri?.length) E(q, 'manca la scena di rientro');
      const rientri = (i.rientri || []).map((r) => { const o = typeof r === 'string' ? { nodo: r } : r; chiavi(o, ['nodo', 'verso', 'ore'], q); if (o.verso && !V.luoghi[o.verso]) E(q, `luogo sconosciuto: «${o.verso}»`); if (o.ore && !o.verso) E(q, 'le ore del rientro valgono solo con «verso»'); if (o.nodo === i.ingresso) E(q, 'il rientro è la scena d’ingresso'); return { nodo: destinazione(q, o.nodo), ...(o.verso ? { verso: o.verso } : {}), ...(o.ore ? { minuti: ore(o.ore, q) } : {}) }; });
      const costi = i.ore === undefined ? [] : Array.isArray(i.ore) ? i.ore : [{ ore: i.ore }];
      V.incontri.push({ id: i.id, ...(i.fascia ? { fascia: i.fascia } : {}), ...(i.ripetibile ? { ripetibile: true } : {}), ...(i.nota ? { nota: testo(i.nota, q) } : {}), tratte: i.tratte || [], terreni: i.terreni || [], capitoli: i.capitoli || [], ...(i.quando === 'notte' ? { notte: true } : {}), ...se(i.se, q), peso: i.peso ?? 1, obbligato: !!i.obbligato, ...(i.dove ? { dove: i.dove } : {}), ingresso: destinazione(q, i.ingresso), effetti: i.effetti ? effetti(i.effetti, q) : [], rientri, costi: costi.map((x) => ({ ...se(x.se, q), minuti: ore(x.ore, q) })) });
    }
  }

  /** Una riga «@viaggio …» o «@meta …» del nodo n. */
  function riga(r, q, s, n, freccia) {
    let m;
    if ((m = /^@meta\s+([\p{L}\d_]+)\s*(->.*)$/u.exec(r))) {
      if (n.speciale?.t !== 'viaggio') return E(q, '«@meta» va dopo «@viaggio»'); const g = freccia(m[2], q); if (g.a.length !== 1 || g.a[0] === 'resta') return E(q, 'una meta porta a una sola scena'); if (n.speciale.mete.some((x) => x.a === m[1])) E(q, `meta ripetuta: «${m[1]}»`);
      n.speciale.mete.push({ a: m[1], nodo: destinazione(q, g.a[0]), ...(s ? { se: s } : {}), effetti: g.effetti }); daVerificare.push(() => { if (S.viaggi && !S.viaggi.luoghi[m[1]]) E(q, `luogo di viaggio sconosciuto: «${m[1]}»`); }); return;
    }
    if (!(m = /^@viaggio\s+([\p{L}\d_]+)((?:\s*\|\s*(?:capitolo|giorno|scadenza)\s+\d+)*)$/u.exec(r))) return E(q, 'si scrive «@viaggio luogo | capitolo 2 | giorno 2» e «@meta luogo -> scena»'); if (n.speciale) return E(q, 'un nodo può avere un solo blocco @');
    const v = (k) => +(new RegExp(`${k}\\s+(\\d+)`).exec(m[2])?.[1] ?? 0); n.speciale = { t: 'viaggio', da: m[1], capitolo: v('capitolo') || 1, giorno: v('giorno'), ...(v('scadenza') ? { scadenza: v('scadenza') } : {}), mete: [], ...(s ? { se: s } : {}) }; Object.defineProperty(n.speciale, 'q', { value: q });
    daVerificare.push(() => { if (!S.viaggi) E(q, `«@viaggio» senza ${FILE}`); else if (!S.viaggi.luoghi[m[1]]) E(q, `luogo di viaggio sconosciuto: «${m[1]}»`); if (!n.speciale.mete.length) E(q, '«@viaggio» senza nessuna «@meta»'); if (n.opzioni.length || (!s && n.passaggi.length)) E(q, 'dopo «@viaggio» si va dove dice la carta: niente opzioni o passaggi'); });
  }

  /** I luoghi a cui si arriva da `da`. `certe`: solo per strade senza condizioni. */
  function vicini(da, certe = false) { const V = S.viaggi, v = new Set([da]), coda = [da]; while (coda.length) { const x = coda.pop(); for (const t of Object.values(V.tratte)) { if (certe && (t.se || Object.values(t.varianti).every((y) => y.se))) continue; const y = t.da === x ? t.a : t.a === x ? t.da : null; if (y && !v.has(y)) { v.add(y); if (!(certe && V.luoghi[y].se)) coda.push(y); } } } return v; }
  const attorno = (s) => { const l = vicini(s.da), V = S.viaggi; return V.incontri.filter((i) => (!i.capitoli.length || i.capitoli.includes(s.capitolo)) && Object.entries(V.tratte).some(([k, t]) => l.has(t.da) && Object.entries(t.varianti).some(([v, x]) => (i.tratte.length ? i.tratte.includes(k) || i.tratte.includes(k + ':' + v) : i.terreni.includes(x.terreno))))); };
  /** Dove si può andare da un nodo con la carta: le mete e gli incontri lungo la strada. `strada`: non è un’uscita su cui contare. */
  const archi = (n) => { const s = n.speciale; if (s?.t !== 'viaggio' || !S.viaggi) return []; const e = (...l) => { l = l.filter(Boolean); return l.length > 1 ? { op: 'e', di: l } : l[0]; }; return [...s.mete.map((m) => ({ a: m.nodo, se: e(s.se, m.se) })), ...attorno(s).flatMap((i) => [{ a: i.ingresso, se: e(s.se, i.se), strada: true }, ...i.rientri.filter((r) => r.verso).map((r) => ({ a: r.nodo, se: e(s.se, i.se), strada: true }))])]; };

  /** I controlli che hanno bisogno di tutta la storia. `mappa`: per ogni nodo, dove porta. */
  function controlla(mappa) {
    const V = S.viaggi, carte = Object.values(S.nodi).filter((n) => n.speciale?.t === 'viaggio'); if (!V) return; if (!carte.length) return A(FILE, 'nessun nodo apre la carta: manca «@viaggio»');
    for (const { speciale: s } of carte) { const tutti = vicini(s.da), certi = vicini(s.da, true); for (const m of s.mete) if (!tutti.has(m.a)) E(s.q, `nessuna strada porta da «${s.da}» a «${m.a}»`); else if (!certi.has(m.a) && !m.se) E(s.q, `la strada da «${s.da}» a «${m.a}» può essere chiusa: metti la stessa condizione sulla meta`); if (s.mete.every((m) => m.se)) A(s.q, 'tutte le mete hanno una condizione: se non ne vale nessuna non si riparte'); }
    for (const i of V.incontri) {
      const q = `${FILE}: incontro ${i.id}`, fuori = new Set(i.rientri.map((r) => r.nodo)), dentro = new Set([i.ingresso]), coda = [i.ingresso], toccati = new Set(); if (!carte.some((n) => attorno(n.speciale).includes(i))) A(q, 'non può capitare da nessuna carta aperta');
      while (coda.length) for (const g of mappa[coda.pop()]) if (fuori.has(g.a)) toccati.add(g.a); else if (!dentro.has(g.a)) { dentro.add(g.a); coda.push(g.a); }
      const bene = new Set([...dentro].filter((k) => S.nodi[k].fine)); for (let cambia = true; cambia; ) { cambia = false; for (const k of dentro) if (!bene.has(k) && mappa[k].some((g) => fuori.has(g.a) || bene.has(g.a))) { bene.add(k); cambia = true; } }
      for (const k of dentro) if (S.nodi[k].speciale?.t === 'viaggio') { E(q, `«${k}» riapre la carta prima di un rientro`); break; } else if (!bene.has(k)) { E(q, `da «${k}» non si torna più sulla strada`); break; }
      for (const r of i.rientri) { if (!toccati.has(r.nodo)) E(q, `il rientro «${r.nodo}» non si raggiunge mai da «${i.ingresso}»`); if (r.verso) for (const [k, t] of Object.entries(V.tratte)) if (i.tratte.some((x) => x.split(':')[0] === k) && !vicini(t.da, true).has(r.verso)) E(q, `da «${t.da}» nessuna strada sicura porta a «${r.verso}»`); }
    }
  }
  return { leggi, leggiCasuali, riga, archi, controlla };
}
