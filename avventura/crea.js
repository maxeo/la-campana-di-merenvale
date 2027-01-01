// La creazione del personaggio, un passo alla volta. Che cosa si può scegliere, che cosa manca e la scheda che ne viene li dice il server.
import * as ponte from './ponte.js';
import { el, faccia, immagine, iniziale } from './griglia.js';
import { APP } from './programma.js';
import { linguette } from './scheda.js';
import { TIPI_PRIVILEGIO, datiDivinita, doveServe, elencoPoteri, gruppiPoteri, potere, precetti, segnoDivinita, tipoPrivilegio } from './poteri.js';
import * as F from './crea-figure.js';

const PERSONALIZZATO = 'personalizzato', MASSIMO = 1000;
const GENERI = [['f', 'Femminile'], ['m', 'Maschile'], ['n', 'Neutro']];
const segno = (n) => (n >= 0 ? '+' : '−') + Math.abs(n), metri = (c) => String(c * 1.5).replace('.', ','), copia = (x) => structuredClone(x);
const PASSI = [['razza', 'Razza'], ['classe', 'Classe'], ['caratteristiche', 'Caratteristiche'], ['fede', 'Fede'], ['background', 'Background'], ['abilita', 'Abilità'], ['magie', 'Incantesimi'], ['aspetto', 'Aspetto'], ['riepilogo', 'Riepilogo']];
/** Il pannello dell’aspetto; null se manca. */
let A = null; const conAspetto = import('./aspetto.js').then((m) => { document.head.append(el('link', { rel: 'stylesheet', href: 'aspetto.css' })); return (A = m); }, () => null);
/** I personaggi disegnati nello Studio che hanno un ritratto. */
async function ritrattiStudio() { if (APP) return []; try { const r = await fetch('/api/stato', { signal: AbortSignal.timeout(6000) }), j = await r.json(), im = new Map((j.immagini || []).map((i) => [i.id, i.file])); return (j.personaggi || []).filter((p) => im.get(p.scelta)).map((p) => ({ nome: p.nome, neutro: !!p.neutro, razza: p.razza || '', classe: p.classe || '', genere: /^donna/i.test(p.aspetto || '') ? 'f' : /^uomo/i.test(p.aspetto || '') ? 'm' : null, file: '/file/' + im.get(p.scelta) })); } catch { return []; } }
let inCorso = null; // il disegno chiesto e non ancora finito, {testo, chi, id: promessa}: rientrando nella creazione si continua a seguirlo
const FASI = { scrivo: 'Sto scrivendo la descrizione…', attesa: 'In coda…', disegno: 'Disegno…' };

/**
 * Disegna la creazione dentro `gioco`.
 * @param {{gioco:Element, vivo:()=>boolean, bottone:Function, busto:Function, avvisa:Function, apri:Function, schedaIntera:Function, archivio:Object, indietro:()=>void, comincia:(vicenda:string|null, scelte:Object)=>void}} q  `vivo`: falso quando si è usciti dalla pagina
 */
export async function paginaCrea({ gioco, vivo, bottone, busto, avvisa, apri, schedaIntera, archivio, indietro, comincia }) {
  const T = await ponte.creazione(); if (!vivo()) return; const O = T.origini, P = T.poteri;
  let s = { nome: '', genere: null, razza: null, classe: null, ritratto: null, background: null, inizio: null }, E = null, passo = 'razza', giro = 0, consigliati = {}, altriVolti = false;
  let volti = APP ? [] : null, disegnati = [], origine = null, tolto = '', scelte = 0; // origine del ritratto: 'adatto', 'altro' o 'mio'
  const nomeDi = (o) => (s.genere && o.nomi?.[s.genere]) || o.nome, nomeAb = (a) => T.abilita[a][0], proprio = () => s.background?.id === PERSONALIZZATO, C = () => T.classi[s.classe], R = () => T.razze[s.razza];
  const passi = () => PASSI.filter(([k]) => (k !== 'magie' || !s.classe || C().incCar) && (k !== 'aspetto' || A) && (k !== 'fede' || T.doti.pantheon || T.allineamenti)), posizione = () => passi().findIndex(([k]) => k === passo);
  const corpo = el('div', { class: 'passo-crea' }), barra = el('ol', {}), avanti = el('button', { type: 'button', class: 'pri grande' }), motivo = el('p', { class: 'motivo', id: 'motivo-crea', role: 'status' }), riassunto = el('p', { class: 'mut riassunto' });
  const nome = el('input', { type: 'text', maxlength: '60', autocomplete: 'off', spellcheck: 'false', placeholder: 'Come ti chiami?', oninput: () => { s.nome = nome.value; esamina(false); } });

  /* ----- che cosa manca ----- */
  /** Gli errori del passo; quelli che nessun passo riconosce si vedono nel riepilogo. */
  function manca(k) {
    if (k === 'razza' && !(s.genere && s.razza)) return [s.genere ? 'Scegli una razza.' : s.razza ? 'Scegli il genere.' : 'Scegli genere e razza.']; if (k === 'classe' && !s.classe) return ['Scegli una classe.']; if (!E) return k === 'razza' || k === 'classe' ? [] : ['Scegli prima razza e classe.'];
    const e = E.errori, b = E.background || [], di = { razza: (x) => /drago|sottorazza|stirpe/i.test(x), classe: (x) => /patrono|origine/i.test(x), fede: (x) => /divinità|allineamento/i.test(x), background: (x) => b.includes(x), abilita: (x) => !b.includes(x) && /abilità|maestria|razza: scegline/i.test(x), magie: (x) => /trucchett|incantesim/i.test(x), caratteristiche: (x) => /caratteristic|punti su/i.test(x) };
    if (k === 'aspetto') return []; return k === 'riepilogo' ? e : e.filter(di[k]);
  }
  /** Il primo passo, fino a quello dato, in cui manca qualcosa. */
  const fermo = (fino) => passi().slice(0, fino).find(([k]) => manca(k).length);

  /* ----- scelte ----- */
  let lavoro = Promise.resolve(), scrittura = 0; // ciò che si aspetta dal server prima di cambiare passo, e il testo ancora da controllare
  const esamina = (tutto) => (lavoro = chiediEsame(tutto)), sistema = () => (lavoro = rimetti()), cambia = (che, k) => (lavoro = cambiaScelta(che, k));
  async function pronto() { if (scrittura) { clearTimeout(scrittura); scrittura = 0; esamina(false); } for (let l; l !== lavoro; ) await (l = lavoro); }
  /** Chiede al server com’è messa la scheda; `tutto`: ridisegna anche il passo. */
  async function chiediEsame(tutto = true) {
    accorda(); const mio = ++giro; if (s.razza && s.classe) { const chi = { ...s, genere: s.genere || 'n' }, [e, solito] = await Promise.all([ponte.esamina(chi), s.bonusMio && ponte.esamina({ ...chi, bonus: null })]); if (mio !== giro || !vivo()) return; E = e; consigliati.bonus = (solito || e).bonus; } else E = null;
    if (tutto) disegna(); else piede();
  }
  /** Dopo un cambio di razza, classe, background o caratteristiche il server rimette in regola il resto. */
  async function rimetti() { const mio = ++giro; if (s.razza && s.classe) { const n = await ponte.completa(s); if (mio !== giro || !vivo()) return; s = n; } await esamina(); }
  async function cambiaScelta(che, k) {
    s[che] = k; if (che === 'divinita') fedeMia = k; if (che === 'classe') { s.divinita = divinitaPer(k); pantheon = null; } const t = stirpe(); for (const q of ['drago', 'sottorazza']) if (q !== t?.che) delete s[q]; else if (!Object.hasOwn(t.voci, s[q] || '')) s[q] = t.solita; if (s.genere === 'n') s.corpo ||= 'n'; else delete s.corpo; if (!['genere', 'corpo'].includes(che) && !s.bonusMio) s.bonus = null; tolto = ''; disegnaScena(); /* la figura cambia al clic, senza aspettare il server */ if (che === 'classe') { const mio = ++giro, n = await ponte.proposta(k); if (mio !== giro || !vivo()) return; consigliati = { valori: { ...n.caratteristiche } }; s = { ...n, nome: s.nome, genere: s.genere, ...(s.corpo && { corpo: s.corpo }), razza: s.razza, ritratto: s.ritratto, bonus: null, magie: [], divinita: divinitaPer(k), ...(s.drago && { drago: s.drago }), ...(s.sottorazza && { sottorazza: s.sottorazza }), ...(s.allineamento && { allineamento: s.allineamento }), ...(s.bgMio && { background: s.background, inizio: s.inizio, bgMio: true }) }; }
    rivediRitratto(); await sistema();
  }
  function rivediRitratto() { if (s.ritratto && origine === 'adatto' && !adatto(tutti().find((p) => p.file === s.ritratto))) { s.ritratto = null; origine = null; tolto = 'Il ritratto di prima non era più adatto e l’ho tolto: scegline un altro.'; } }
  const passato = { abilita: [], strumenti: [], lingue: [], testo: '', privilegio: null }; // ciò che si è scritto resta anche provando un altro background
  async function cambiaBackground(id) {
    if (proprio()) Object.assign(passato, copia(s.background)); const vecchie = proprio() ? s.background.abilita : O.background[s.background?.id]?.abilita || []; s.abilita = s.abilita.filter((a) => !vecchie.includes(a));
    s.bgMio = true; s.inizio = null; s.background = id === PERSONALIZZATO ? { ...copia(passato), id } : { id, lingue: [] }; await sistema();
  }
  /** Una riga che si spunta. */
  const spunta = (k, t, si, no, cambia, altro = {}, classe = '') => el('label', { class: [si && 'si', no && 'no', classe].filter(Boolean).join(' '), ...altro }, el('input', { type: 'checkbox', 'data-k': 'v' + k, checked: si, disabled: !!no, onchange: (e) => cambia(e.target.checked) }), el('span', {}, t));
  const messa = (l, k, su) => (su ? [...l, k] : l.filter((x) => x !== k));
  /** Scelta unica: a sinistra l’elenco, a destra che cosa vuol dire. `detto`: ciò che la voce legge dopo la scelta. */
  const elenco = (gruppo, titolo, voci, valore, scegli, detto) => el('div', { class: 'pan fila-scelte' }, el('fieldset', {}, el('legend', {}, titolo), voci.map(([k, t, sotto, figura]) => el('label', { class: 'voce-elenco' }, el('input', { type: 'radio', name: gruppo, value: k, 'data-k': gruppo + k, checked: k === valore, onchange: () => scegli(k) }), el('span', {}, figura, el('span', { class: 'nome-voce' }, t, sotto && el('small', {}, sotto)))))), el('p', { class: 'nascosto' }, detto || ''));
  /** Una scelta dentro un passo, tutta in vista: la stirpe, il drago, il patrono, l’origine. Regge due voci come dieci. */
  const scelta = (che, titolo, voci) => { const l = Object.entries(voci), tante = l.length > 4; return el('fieldset', { class: 'scelta-crea' + (tante ? ' tante' : l.length > 2 ? ' tre' : '') }, el('legend', {}, titolo), l.map(([k, x]) => el('label', {}, el('input', { type: 'radio', name: che, value: k, 'data-k': che + k, checked: s[che] === k, onchange: () => cambia(che, k) }), el('span', {}, che === 'drago' || che === 'sottorazza' ? segnoStirpe(stirpe(), k) : F.iconaPotere(x.poteri[0]), el('span', { class: 'nome-voce' }, el('b', {}, tante ? x.nome : nomeDi(x)), el('small', {}, tante ? F.elemento(poteriDi(x)) : x.chi || x.testo || '')))))); };

  /* ----- la divinità: chierici e paladini ne hanno sempre una, gli altri se vogliono ----- */
  const DEI = T.doti.divinita || {}, devoto = (classe) => ['chierico', 'paladino'].includes(classe), ammessa = (classe, k) => Object.hasOwn(DEI, k || '') && !((devoto(classe) || classe === 'druido') && DEI[k].senza_poteri);
  let fedeMia = null, pantheon = null; // la divinità scelta a mano, che resta anche cambiando classe; la linguetta aperta
  const divinitaPer = (classe) => (ammessa(classe, fedeMia) ? fedeMia : devoto(classe) && DEI.sole ? 'sole' : undefined); // un server di prima può non conoscerne nessuna
  /** Fra te e il tuo dio c’è al massimo un passo, su uno solo dei due assi. */
  const lati = (a) => a.split(/[ _]/).reduce(([x, y], p) => [x + (p === 'legale') - (p === 'caotico'), y + (p === 'buono') - (p === 'malvagio')], [0, 0]), lontano = (id) => { const suo = devoto(s.classe) && DEI[s.divinita]?.allineamento; if (!suo) return false; const [a, b] = [lati(id), lati(suo)]; return Math.abs(a[0] - b[0]) + Math.abs(a[1] - b[1]) > 1; };
  /** Il paladino o il chierico che sceglie un dio troppo lontano prende il suo allineamento. */
  const accorda = () => { if (T.allineamenti && lontano(s.allineamento || 'neutrale')) s.allineamento = DEI[s.divinita].allineamento.replace(' ', '_'); };
  /** Un pantheon alla volta: le linguette, i simboli di quello aperto e a parte che cosa si sa della divinità scelta, o di quella indicata col mouse. Cambiare linguetta non cambia la scelta. Chi può farne a meno ha sempre per prima la tessera «Nessuna divinità». */
  function sceltaDivinita() {
    const gruppoDi = (x) => x.gruppo || 'terre', voci = Object.entries(DEI).filter(([k]) => ammessa(s.classe, k)).sort(([a, x], [b, y]) => (b === 'sole') - (a === 'sole') || (x.breve || x.nome).localeCompare(y.breve || y.nome, 'it'));
    const gruppi = (T.doti.pantheon || [{ id: 'terre', nome: 'Di queste terre' }]).filter((g) => voci.some(([, x]) => gruppoDi(x) === g.id)), cerca = (id) => gruppi.find((g) => g.id === id), aperto = cerca(pantheon) || cerca(DEI[s.divinita] && gruppoDi(DEI[s.divinita])) || gruppi[0];
    const dei = el('div', { class: 'dei' }), detto = el('aside', { class: 'pan dio-scelto' }), nessuna = { nome: 'Nessuna divinità', fede: '', testo: 'Non preghi nessuno in particolare.' }, senza = () => el('span', { class: 'ico divina nessuna', 'aria-hidden': 'true' }, '–'), mostra = (k) => { const x = DEI[k]; detto.replaceChildren(...(x ? [segnoDivinita(k), el('p', {}, el('b', {}, x.nome), ' ', el('span', { class: 'fede' }, x.fede)), el('p', {}, x.testo), T.precetti?.[k] && precetti(T.precetti[k].precetti), T.precetti?.[k] && devoto(s.classe) && el('p', { class: 'vincolo' }, 'I tuoi poteri dipendono dalla tua divinità: se violi i precetti puoi perderli. Un avviso ti dice prima quali scelte li violano.'), datiDivinita({ ...x, pantheon: cerca(gruppoDi(x))?.nome })].filter(Boolean) : [senza(), el('p', {}, el('b', {}, nessuna.nome)), el('p', {}, nessuna.testo)])); };
    const apri = (id) => { const g = cerca(id); if (gruppi.length > 1) { dei.setAttribute('role', 'tabpanel'); dei.setAttribute('aria-label', g.nome); }
      dei.replaceChildren(...[...(devoto(s.classe) ? [] : [['', nessuna]]), ...voci.filter(([, x]) => gruppoDi(x) === id)].map(([k, x]) => el('label', { 'data-voce': [x.nome, x.fede, x.testo].filter(Boolean).join('. '), onpointerenter: (e) => e.pointerType === 'mouse' && mostra(k), onpointerleave: () => mostra(s.divinita) }, el('input', { type: 'radio', name: 'divinita', value: k, 'data-k': 'divinita' + k, 'aria-label': x.nome, 'aria-description': [x.fede, x.testo].filter(Boolean).join('. '), checked: (s.divinita || '') === k, onchange: () => cambia('divinita', k || null) }), el('span', {}, k ? segnoDivinita(k) : senza(), el('b', {}, x.breve || x.nome))))); };
    // su un telefono la fila delle linguette scorre: quella aperta si porta in vista
    const centra = () => requestAnimationFrame(() => { const b = fila && fila.querySelector('[aria-selected=true]'); if (b) fila.scrollLeft = b.offsetLeft - (fila.clientWidth - b.offsetWidth) / 2; }); centra();
    const fila = gruppi.length > 1 && linguette(gruppi.map((g) => [g.id, g.nome]), aperto.id, (id) => { pantheon = id; apri(id); centra(); }, { class: 'pantheon', 'aria-label': 'Pantheon' }); apri(aperto.id); mostra(s.divinita); new ResizeObserver(() => detto.style.setProperty('--alta', detto.offsetHeight + 'px')).observe(detto); // sul telefono sporge solo la cima: fede.css
    return [el('fieldset', { class: 'scelta-fede' }, el('legend', {}, devoto(s.classe) ? 'La tua divinità' : 'A chi ti rivolgi'), fila, dei), detto];
  }
  /* ----- l’emblema sul tabarro: solo il paladino ne sceglie lo stile e la dimensione, che restano anche cambiando divinità o classe ----- */
  let emblema = null, grandezza = null, giroEmblemi = 0; const conEmblema = (classe) => (classe === 'paladino' ? { ...(emblema && { emblema }), ...(grandezza && { grandezza }) } : {}), petti = new Map(); // null: quelli di partenza; `petti`: l’ultima anteprima di ogni stile, {chi, c}
  function sceltaEmblema() {
    const mio = emblema || A.EMBLEMI[0][0], posti = A.EMBLEMI.map(([k]) => [k, el('span', { class: 'petto', 'aria-hidden': 'true' }, petti.get(k)?.c)]); disegnaPetti(posti);
    const { da, a, normale } = A.GRANDEZZE, quanto = el('output', {}), cursore = el('input', { type: 'range', min: da, max: a, step: 5, value: grandezza || normale, 'data-k': 'grandezza-emblema', 'aria-label': 'Dimensione dell’emblema' }), dico = () => { quanto.textContent = cursore.value + '%'; cursore.setAttribute('aria-valuetext', `${cursore.value} per cento`); }; dico();
    cursore.oninput = () => { grandezza = Number(cursore.value) === normale ? null : Number(cursore.value); dico(); disegnaScena(); };
    return el('fieldset', { class: 'scelta-emblema' }, el('legend', {}, 'Emblema sul tabarro'), el('div', { class: 'emblemi' }, A.EMBLEMI.map(([k, t], i) => el('label', {}, el('input', { type: 'radio', name: 'emblema', value: k, 'data-k': 'emblema' + k, checked: k === mio, onchange: () => { emblema = k; disegnaScena(); } }), el('span', {}, posti[i][1], el('b', {}, t))))), el('label', { class: 'grandezza-emblema' }, el('span', {}, 'Dimensione'), cursore, quanto));
  }
  /** Le anteprime, una alla volta e dopo la figura grande; smette se si cambia passo o divinità. Finché una non è pronta resta quella di prima. */
  async function disegnaPetti(posti) {
    const mio = ++giroEmblemi, a = { ...aspettoDi(corpoMio()) }, { emblema: _, grandezza: __, ...c } = chiSei(), chi = JSON.stringify([c, a.sopra, a.sotto]), vale = () => vivo() && mio === giroEmblemi && passo === 'fede' && c.divinita === chiSei().divinita;
    for (const [k, posto] of posti) { if (petti.get(k)?.chi === chi) continue; do await new Promise((ok) => setTimeout(ok, 20)); while (vale() && figura); if (!vale()) return; const t = await A.anteprimaEmblema(a, { ...c, emblema: k }, 112).catch(() => null); if (!vale()) return; if (t) { petti.set(k, { chi, c: t }); posto.replaceChildren(t); } }
  }
  /** Gli incantesimi di primo livello della classe, con quelli che aggiunge il patrono. */
  const primi = () => [...new Set([...(s.patrono ? T.doti.patroni[s.patrono].incantesimi.filter((m) => T.magie[m].liv === 1) : []), ...C().incantesimi])];
  const vuoto = (t) => el('div', { class: 'pan dice' }, el('p', { class: 'mut' }, t));

  /* ----- pezzi comuni ai passi ----- */
  /** Da chi discendi: i draghi del dragonide e le sottorazze delle altre razze si scelgono e si vedono allo stesso modo. */
  const stirpe = () => { const drago = s.razza === 'dragonide', mie = P.sottorazze?.[s.razza], voci = mie || (drago ? P.draghi : {}), l = Object.keys(voci); return l.length ? { che: mie ? 'sottorazza' : 'drago', titolo: drago ? 'Il drago da cui discendi' : 'La tua stirpe', voci, solita: drago ? 'rosso' : l[0] } : null; };
  /** I dati di razza e sottorazza insieme: velocità, vista, competenze e incantesimi non dicono da quale delle due arrivano. */
  const dalSangue = () => { const r = R() || {}, x = T.sottorazze?.[s.razza]?.[s.sottorazza] || {}, u = (k) => [...(r[k] || []), ...(x[k] || [])]; return { vel: r.vel + (x.vel || 0), buio: Math.max(r.scuro || 0, x.scuro || 0), comp: u('comp'), magie: [...u('trucchetti'), ...Object.keys(x.stirpe?.propri || {})] }; };
  const poteriDi = (x) => x?.poteri || [], vede = (v) => /^Scurovisione/.test(v.nome);
  /** Le figure di una razza: tutte e due finché il genere non c’entra. */
  const coppia = (k) => [`razze/${k}-m`, `razze/${k}-f`], tondoRazza = (k) => F.medaglione((s.genere ? corpoMio() === 'm' : Object.keys(T.razze).indexOf(k) % 2) ? coppia(k) : coppia(k).reverse(), T.razze[k].nome), tondoClasse = (k) => F.medaglione([`classi/${k}`], T.classi[k].nome);
  /** Poteri come tessere, ognuna col suo disegno. */
  const tessere = (l, p = null) => el('ul', { class: 'poteri tessere' }, l.map((v) => potere(v, p, F.iconaPotere(v))));
  /** Dati brevi: disegno, che cos’è, quanto vale. */
  const dati = (l) => el('ul', { class: 'dati-crea' }, l.filter(Boolean).map(([segnale, che, vale]) => el('li', {}, segnale, el('span', {}, el('small', {}, che + ' '), el('b', {}, vale)))));
  const icoCar = (k) => F.icona('caratteristiche/' + k, T.caratteristiche[k]), icoAb = (a) => F.icona('abilita/' + a, nomeAb(a)), conIcona = (ico, t, sotto) => [ico, el('span', { class: 'detto-spunta' }, t, sotto && el('small', {}, sotto))], tacche = (n, di) => el('span', { class: 'pallini', 'aria-hidden': 'true' }, Array.from({ length: di }, (_, i) => el('i', { class: i < n ? 'pieno' : '' })));

  /* ----- i passi ----- */
  const V = {
    razza() {
      const r = R(), t = r && stirpe(), mia = t && t.voci[s[t.che]], d = r && F.PRESENTAZIONI[s.razza], tutti1 = r ? [t?.che === 'drago' ? [] : P.razze[s.razza], poteriDi(mia)] : [[], []], { vel, buio } = dalSangue(), [base, sue] = tutti1.map((l) => l.filter((v) => !vede(v)));
      return [elenco('razza', 'Razza', Object.entries(T.razze).map(([k, x]) => [k, nomeDi(x), null, tondoRazza(k)]), s.razza, (k) => cambia('razza', k), r && [d?.chi, ...[...base, ...sue].map((v) => `${v.nome}. ${v.testo}`)].filter(Boolean).join(' ')),
        r ? el('div', { class: 'pan dice' }, el('h2', {}, nomeDi(r)), d && el('p', {}, d.chi), d && el('p', { class: 'per-chi' }, d.per), t && scelta(t.che, t.titolo, t.voci), dati([[F.icona('azioni/movimento', 'Velocità'), 'Velocità', `${metri(vel)} metri a turno`], [F.icona('azioni/luce', 'Scurovisione'), 'Scurovisione', buio ? `Al buio fino a ${metri(buio)} metri` : 'Non ce l’hai: ti serve la luce'], [F.icona('azioni/guida', 'Caratteristiche'), 'Caratteristiche', r.unoInPiu ? '+2 a una, +1 ad altre due' : '+2 a una, +1 a un’altra']]),
          el('h3', {}, 'Che cosa ti dà'), base.length > 0 && tessere(base), sue.length > 0 && el('div', { class: 'di-stirpe' }, el('h4', {}, s.razza === 'dragonide' ? `Drago ${mia.nome.toLowerCase()}` : nomeDi(mia)), tessere(sue)),
          d && el('p', { class: 'inizio-crea' }, d.qui), el('p', { class: 'mut' }, 'I punti alle caratteristiche li scegli dopo la classe, così sai quali ti servono.')) : vuoto('Scegli una razza per vedere che cosa ti dà.')];
    },
    classe() {
      const c = C(), i = c && P.classi[s.classe], pronte = Object.entries(P.classi), a = i?.avanti, patrono = c && s.patrono && P.patroni[s.patrono], origine = c && s.origine && P.origini[s.origine], gradi = ['facile', 'media', 'difficile'];
      return [elenco('classe', 'Classe', pronte.map(([k, x]) => [k, nomeDi(T.classi[k]), x.difficolta && [el('span', { class: 'parola' }, 'Difficoltà '), x.difficolta], tondoClasse(k)]), s.classe, (k) => cambia('classe', k), i && `${i.in_breve || ''} ${i.per_chi || ''}`),
        c ? el('div', { class: 'pan dice' }, el('h2', {}, nomeDi(c)), i.in_breve && el('p', {}, i.in_breve), i.per_chi && el('p', { class: 'per-chi' }, i.per_chi),
          dati([[icoCar(c.priorita[0]), 'Conta soprattutto', T.caratteristiche[c.priorita[0]]], [F.icona('azioni/vita_falsata', 'Dado vita'), 'Dado vita', `d${c.dv}`], i.difficolta && [el('span', { class: 'ico gradi' }, tacche(gradi.indexOf(i.difficolta) + 1, 3)), 'Difficoltà', i.difficolta]]),
          patrono && scelta('patrono', 'Il tuo patrono', P.patroni), origine && scelta('origine', 'L’origine della tua magia', P.origini),
          el('h3', {}, 'Che cosa sai fare adesso'), tessere([...i.poteri, ...(patrono || origine || { poteri: [] }).poteri, ...(c.incCar ? [{ nome: 'Incantesimi', tipo: 'azione', testo: `Conosci ${c.quantiTrucchetti} trucchetti, che lanci quante volte vuoi, e gli incantesimi di primo livello che scegli fra poco.` }] : [])]),
          a && (a.novita.length || a.scelte.length) > 0 && el('section', { class: 'dopo' }, el('h3', {}, `Più avanti, al livello ${a.liv}`), a.novita.length > 0 && elencoPoteri(a.novita), a.scelte.length > 0 && [el('p', {}, a.quante > 1 ? `Ne sceglierai ${['', 'una', 'due', 'tre'][a.quante]}:` : a.scelte.length > 1 ? 'Sceglierai una di queste strade:' : 'Avrai anche:'), elencoPoteri(a.scelte)])) : vuoto('Scegli una classe per vedere i suoi poteri.')];
    },
    fede() {
      const [dei, detto] = DEI[s.divinita] || (T.doti.pantheon && !devoto(s.classe)) ? sceltaDivinita() : [];
      return [el('div', { class: 'pan dice' + (detto ? '' : ' largo') }, el('h2', {}, 'Fede'), dei && el('p', {}, devoto(s.classe) ? 'I tuoi poteri vengono dalla divinità che scegli qui, e ne porti il simbolo addosso.' : 'Puoi pregare chi vuoi, o nessuno: fa parte del tuo carattere.'), dei, A && dei && s.classe === 'paladino' && sceltaEmblema(), allineamento()), detto].filter(Boolean);
    },
    background() {
      const id = s.background.id, b = O.background[id], consigliato = E?.consigliato, sotto = (k, x) => [x.abilita.map(nomeAb).join(', ') || 'Lo scrivi tu', k === consigliato && 'consigliato'].filter(Boolean).join(' · ');
      return [elenco('background', 'Background', Object.entries(O.background).sort(([a], [b]) => (a === PERSONALIZZATO) - (b === PERSONALIZZATO)).map(([k, x]) => [k, x.nome, sotto(k, x), F.miniatura('background/' + k, x.nome)]), id, cambiaBackground, b.in_breve), proprio() ? delPassato() : el('div', { class: 'pan dice' }, F.quadro('background/' + id, b.nome), el('h2', {}, b.nome), el('p', {}, b.in_breve),
        el('h3', {}, 'Che cosa ti dà'), dati([...b.abilita.map((a) => [icoAb(a), 'Abilità', nomeAb(a)]), ...b.strumenti.map((x) => [F.iconaStrumento(x, O.strumenti[x]), 'Strumenti', O.strumenti[x]]), b.strumento_fra && [F.iconaStrumento(s.background.strumento || b.strumento_fra[0], 'Strumenti'), 'Strumenti', O.strumenti[s.background.strumento || b.strumento_fra[0]]], [el('span', { class: 'ico moneta', 'aria-hidden': 'true' }), 'Monete', String(b.monete)]]), b.privilegio && tessere([{ ...b.privilegio, id, privilegio: b.privilegio.tipo }]),
        b.strumento_fra && scegliUno('strumento', 'Sai usare', b.strumento_fra.map((x) => [x, O.strumenti[x]]), s.background.strumento, (v) => { s.background.strumento = v; esamina(); }), lingue(),
        el('div', { class: 'carattere' }, el('section', {}, el('h3', {}, 'Un’idea di carattere'), el('ul', { class: 'idee' }, b.tratti.map((x) => el('li', {}, x)))), el('section', {}, el('h3', {}, 'Un difetto'), el('ul', { class: 'idee' }, b.difetti.map((x) => el('li', {}, x))))))];
    },
    caratteristiche() {
      const c = C(), somma = Object.values(s.caratteristiche).reduce((a, v) => a + T.costo[v], 0), resto = T.punti - somma, passi = [9, 10, 11, 12, 13, 14, 15].map((x) => [x, T.costo[x] - T.costo[x - 1]]), tacche = (n) => Array.from({ length: n }, () => el('i', {})); const uguali = (a, b) => Object.keys(b).every((k) => a[k] === b[k]), gia = uguali(s.caratteristiche, consigliati.valori) && uguali(E.bonus, consigliati.bonus);
      const bonus = E.bonus, quali = Object.keys(bonus), dai = (quale, k) => { const b = { ...bonus }, altro = quali.find((q) => q !== quale && b[q] === k); if (altro) b[altro] = b[quale]; b[quale] = k; s.bonus = b; s.bonusMio = true; sistema(); }, metti = (k, d) => { s.caratteristiche[k] += d; sistema(); };
      return [el('div', { class: 'pan largo' }, el('h2', {}, 'Caratteristiche'), el('p', { class: 'mut' }, 'Parti dai valori consigliati per la tua classe. Togli punti con «−» e mettili dove preferisci con «+».'),
        el('div', { class: 'punti-crea' + (resto ? ' avanza' : '') }, el('p', {}, el('b', {}, String(resto)), ` ${resto === 1 ? 'punto' : 'punti'} da spendere su ${T.punti}`), el('span', { class: 'tacche', 'aria-hidden': 'true' }, Array.from({ length: T.punti }, (_, i) => el('i', { class: i < somma ? 'spesa' : '' }))),
          !gia && el('button', { type: 'button', class: 'consigliati', 'data-k': 'consigliati', onclick: async () => { Object.assign(s, { caratteristiche: { ...consigliati.valori }, bonus: null, bonusMio: false }); await sistema(); corpo.querySelector('.base button:not(:disabled)')?.focus(); } }, el('span', { 'aria-hidden': 'true' }, '↺'), 'Usa i valori consigliati')),
        el('div', { class: 'valori-crea' }, el('div', { class: 'capo', 'aria-hidden': 'true' }, ['Caratteristica', 'Valore', 'Punti spesi', 'Razza', 'Totale', 'Modificatore'].map((t) => el('span', {}, t))), Object.entries(T.caratteristiche).map(([k, n]) => {
          const v = s.caratteristiche[k], f = E.finali[k], prima = c.priorita[0] === k; return el('div', { role: 'group', 'aria-label': n, class: prima ? 'prima' : '' }, icoCar(k), el('b', { class: 'nome-car' }, n, prima && el('i', { class: 'stella', role: 'img', 'aria-label': 'la più importante per la tua classe', title: 'La più importante per la tua classe' }, ' ★')), el('span', { class: 'serve' }, c.aiuti?.[k] || ''),
            el('span', { class: 'base' }, bottone('−', () => metti(k, -1), '', { 'data-k': '-' + k, disabled: v <= 8, 'aria-label': `Abbassa ${n}` }), el('span', { class: 'valore' }, el('span', { class: 'nascosto' }, n + ' '), String(v)), bottone(el('span', {}, '+', v < 15 && el('span', { class: 'costo-piu', 'aria-hidden': 'true' }, tacche(T.costo[v + 1] - T.costo[v]))), () => metti(k, 1), '', { title: v < 15 ? `Costa ${T.costo[v + 1] - T.costo[v]} ${T.costo[v + 1] - T.costo[v] === 1 ? 'punto' : 'punti'}` : 'Più di 15 non si può', 'data-k': '+' + k, disabled: v >= 15 || somma + T.costo[v + 1] - T.costo[v] > T.punti, 'aria-label': `Alza ${n}` })),
            el('span', { class: 'costo' }, el('span', { class: 'gradini', 'aria-hidden': 'true' }, passi.map(([x, n]) => el('span', { class: [x <= v && 'spesa', x === v + 1 && 'prossima', n > 1 && 'doppia'].filter(Boolean).join(' '), title: `${x}: ${n} ${n === 1 ? 'punto' : 'punti'}` }, tacche(n)))), String(T.costo[v]), el('small', {}, T.costo[v] === 1 ? ' punto' : ' punti')), el('span', { class: 'piuma' }, quali.map((q) => { const t = q === 'piu2' ? '+2' : '+1'; return el('label', { class: 'piu' }, el('input', { type: 'radio', name: q, value: k, 'data-k': q + k, checked: bonus[q] === k, 'aria-label': `${t} a ${n}`, onchange: () => dai(q, k) }), el('span', { 'aria-hidden': 'true' }, t)); })), el('b', { class: 'totale', 'data-totale': k }, el('span', {}, String(f)), el('span', { class: 'nascosto' }, ', '), el('span', { class: 'mod' }, segno(Math.floor((f - 10) / 2)))));
        })))];
    },
    abilita() {
      const c = C(), razza = dalSangue().comp, bg = proprio() ? s.background.abilita : O.background[s.background.id].abilita, fisse = [...new Set([...bg, ...razza])], mie = s.abilita.filter((a) => !fisse.includes(a)), tot = E.abilita.tot - s.abilita.filter((a) => fisse.includes(a)).length, elencoC = c.abilita.filter((a) => !fisse.includes(a)), altre = Object.keys(T.abilita).filter((a) => !c.abilita.includes(a) && !fisse.includes(a));
      const dentro = mie.filter((a) => elencoC.includes(a)).length, fuori = mie.length - dentro, libere = tot - E.abilita.classe, pieno = mie.length >= tot, conto = new Map((E.scheda?.abilita || []).map((a) => [a.id, a.bonus])), bonus = (a) => conto.has(a) && el('b', { class: 'bonus-ab' }, segno(conto.get(a))), dove = (a) => T.caratteristiche[T.abilita[a][1]], testa = (ico, t) => el('h3', { class: 'testa-gruppo' }, ico, t);
      const riga = (a, no) => { const si = mie.includes(a); return spunta(a, [conIcona(icoAb(a), nomeAb(a), dove(a)), bonus(a)], si, !si && no, (su) => { s.abilita = messa(s.abilita, a, su); if (s.maestria && !su) s.maestria = null; esamina(); }); }, m = P.classi[s.classe].maestria, possiede = [...new Set([...fisse, ...mie])], esperto = s.maestria || E.scheda?.maestria || [];
      return [el('div', { class: 'pan largo' }, el('h2', {}, `Abilità: ${mie.length} di ${tot} `, tacche(mie.length, tot)), el('p', { class: 'mut' }, `Almeno ${E.abilita.classe} vanno prese dalla classe${libere > 0 ? `, ${libere === 1 ? 'una può essere' : `${libere} possono essere`} qualsiasi` : ''}.`),
        el('div', { class: 'gruppi-abilita' }, el('section', {}, testa(F.miniatura('background/' + s.background.id, O.background[s.background.id].nome), 'Le conosci già'), el('div', { class: 'spunte-crea' }, fisse.map((a) => spunta('gia' + a, [conIcona(icoAb(a), nomeAb(a), bg.includes(a) ? 'dal background' : 'dalla razza'), bonus(a)], true, true, () => {})))),
          el('section', {}, testa(tondoClasse(s.classe), 'Dalla classe'), el('div', { class: 'spunte-crea' }, elencoC.map((a) => riga(a, pieno)))), altre.length > 0 && el('section', {}, testa(null, 'Tutte le altre'), el('div', { class: 'spunte-crea' }, altre.map((a) => riga(a, pieno || fuori >= libere)))),
          m && el('section', {}, testa(F.icona('azioni/usa', 'Maestria'), `Maestria: ${esperto.length} di ${m}`), el('p', { class: 'mut' }, 'In queste abilità la competenza vale doppio.'), el('div', { class: 'spunte-crea' }, possiede.map((a) => spunta('esperto' + a, conIcona(icoAb(a), nomeAb(a)), esperto.includes(a), !esperto.includes(a) && esperto.length >= m, (su) => { s.maestria = messa(esperto, a, su); esamina(); }))))))];
    },
    magie() {
      const c = C(), sue = dalSangue().magie, liv1 = primi(), fissi = [...new Set([...c.sempre, ...sue.filter((m) => liv1.includes(m))])], tutte = [...c.trucchetti, ...c.sempre, ...liv1], conto = (l, sempre = []) => s.magie.filter((m) => l.includes(m) && !sempre.includes(m)).length; if (!tutte.includes(magiaVista)) magiaVista = s.magie.find((m) => tutte.includes(m)) || tutte[0];
      const guarda = (k) => { if (k === magiaVista) return; magiaVista = k; corpo.querySelector('.scheda-magia')?.replaceWith(schedaMagia(k)); for (const x of corpo.querySelectorAll('[data-magia]')) x.classList.toggle('vista', x.dataset.magia === k); };
      const righe = (l, max, sempre = []) => {
        const pieno = conto(l, sempre) >= max, voce = (k) => { const m = T.magie[k], fisso = sempre.includes(k), si = fisso || s.magie.includes(k); return spunta(k, [F.icona('azioni/' + k, m.nome), el('span', { class: 'detto-spunta' }, m.nome, el('small', { class: fisso || m.limite ? '' : 'spiega-magia' }, sue.includes(k) ? 'dalla tua razza' : fisso ? 'sempre pronto' : m.limite ? 'poco utile per ora' : m.testo))], si, fisso || (!si && pieno), (su) => { magiaVista = k; s.magie = messa(s.magie, k, su); esamina(); }, { 'data-magia': k, onpointerenter: () => guarda(k), onfocusin: () => guarda(k) }, k === magiaVista && 'vista'); };
        return [false, true].map((f) => { const q = l.filter((k) => (T.magie[k].uso === 'fuori') === f); return q.length > 0 && [f && el('p', { class: 'mut sotto' }, 'Utili fuori dalla battaglia'), el('div', { class: 'spunte-crea magie' }, q.map(voce))]; });
      };
      return [el('div', { class: 'pan' }, el('h2', {}, 'Incantesimi'), el('h3', {}, `Trucchetti: scelti ${conto(c.trucchetti, sue)} di ${c.quantiTrucchetti} `, tacche(conto(c.trucchetti, sue), c.quantiTrucchetti)), el('p', { class: 'mut' }, 'Si lanciano quante volte vuoi.'), righe(c.trucchetti, c.quantiTrucchetti, sue),
        el('h3', {}, `Incantesimi di 1° livello: scelti ${conto(liv1, fissi)} di ${E.incantesimi} `, tacche(conto(liv1, fissi), E.incantesimi)), el('p', { class: 'mut' }, s.patrono ? 'Ognuno consuma uno slot del patto: ne hai uno solo, ma torna con ogni riposo.' : 'Ognuno consuma uno slot.'), righe([...new Set([...c.sempre, ...liv1])], E.incantesimi, fissi)), schedaMagia(magiaVista)];
    },
    aspetto() { return [postoAspetto()]; },
    riepilogo() {
      const p = E.scheda, b = O.background[s.background.id], offerti = E.inizi || b.inizi; disegnaVolti();
      const inizi = proprio() ? el('p', { class: 'inizio-crea' }, 'L’inizio della storia dipenderà dal tuo personaggio.') : offerti.length > 1 ? el('fieldset', { class: 'inizi' }, el('legend', {}, 'Da dove comincia la tua storia'), offerti.map((i) => el('label', { class: 'voce-elenco' }, el('input', { type: 'radio', name: 'inizio', value: i, 'data-k': 'inizio' + i, checked: s.inizio === i, onchange: () => { s.inizio = i; esamina(); } }), el('span', {}, O.inizi[i])))) : el('div', {}, el('h3', {}, 'Da dove comincia la tua storia'), el('p', { class: 'inizio-crea' }, O.inizi[offerti[0]]));
      return [el('div', { class: 'pan chi-sei' }, el('h2', {}, 'Chi sei'), el('label', { class: 'campo-nome' }, 'Nome', nome), el('p', { class: 'mut genere-detto' }, `Genere: ${GENERI.find(([k]) => k === s.genere)?.[1].toLowerCase() || 'da scegliere'}`), Object.keys(DEI).length > 0 && el('p', { class: 'mut genere-detto' }, `Fede: ${DEI[s.divinita]?.nome || 'nessuna'}`), E.allineamento && el('p', { class: 'mut genere-detto' }, `Allineamento: ${E.allineamento.nome.toLowerCase()}`), ritratto, inizi),
        el('div', { class: 'pan' }, el('div', { class: 'testa-riepilogo' }, voltoMio(), el('div', {}, el('h2', {}, [nomeDi(R()), nomeDi(C()).toLowerCase(), b.nome[0].toLowerCase() + b.nome.slice(1)].join(', ')), p && bottone('Scheda completa', () => { const n = s.nome.trim() || 'Senza nome'; apri('La tua scheda', schedaIntera({ ...p, nome: n, intero: n, allineamento: E.allineamento }), { classe: 'larga' }); }))),
          p && dati([[F.icona('azioni/vita_falsata', 'Punti ferita'), 'Punti ferita', String(p.pfMax)], [F.icona('azioni/scudo_fede', 'Classe Armatura'), 'Classe Armatura', String(p.ca)], [F.icona('azioni/movimento', 'Velocità'), 'Velocità', `${metri(p.vel)}\u00a0m`]]),
          p && el('div', { class: 'caratteristiche' }, p.caratteristiche.map((x) => el('div', {}, icoCar(x.id), el('span', {}, x.nome), el('b', {}, segno(x.mod)), el('small', {}, String(x.valore))))), p && gruppiPoteri(p, tessere))];
    },
  };
  /* ----- la scheda di un incantesimo ----- */
  let magiaVista = null;
  function schedaMagia(k) {
    const m = T.magie[k], TEMPI = { azione: 'Azione', bonus: 'Azione bonus', reazione: 'Reazione' }, righe = [['Costo', TEMPI[m.tempo] || m.tempo], m.gittata && ['Distanza', m.gittata === 1 ? 'Accanto a te' : `Fino a ${metri(m.gittata)} metri`], m.dado && m.tipo && ['Danni', `${m.numero > 1 ? m.numero + ' × ' : ''}${m.dado}, ${m.tipo}`], m.dado && m.genere === 'cura' && ['Cura', m.dado], m.ts && ['Si evita con', T.caratteristiche[m.ts]], m.conc && ['Durata', 'Finché ti concentri'], m.rituale && ['Rituale', 'Anche senza slot']].filter(Boolean);
    return el('aside', { class: 'pan scheda-magia', 'data-voce': 'no' }, F.icona('azioni/' + k, m.nome, 'enorme'), el('h2', {}, m.nome), el('p', { class: 'mut' }, m.liv ? `Incantesimo di ${m.liv}° livello` : 'Trucchetto'), el('dl', {}, righe.map(([a, b]) => el('div', {}, el('dt', {}, a), el('dd', {}, b)))), el('p', {}, m.testo), m.limite && el('p', { class: 'limite' }, m.limite));
  }

  /* ----- l’aspetto: il pannello e il disegno sono di aspetto.js; se manca, il passo non c’è e si vedono le illustrazioni ----- */
  let aspetto = null, montato = null; const stirpeMia = () => s.sottorazza || s.drago || null, corpoMio = () => (s.genere === 'n' ? s.corpo || 'n' : s.genere), fedele = (classe, d) => (devoto(classe) && ammessa(classe, d) ? d : undefined), illustrato = (g) => (g === 'n' ? 'f' : g);
  const chiSei = (corpo = corpoMio()) => ({ razza: s.razza, genere: corpo, sottorazza: stirpeMia(), classe: s.classe, divinita: fedele(s.classe, s.divinita || 'sole'), ...conEmblema(s.classe) }), aspettoDi = (corpo) => aspetto || A.predefinito(s.razza, corpo, stirpeMia());
  function smonta() { montato?.pezzo.then((x) => x?.smonta?.()); montato = null; }
  function postoAspetto() {
    const chi = [s.razza, stirpeMia(), corpoMio(), s.classe, s.divinita, ...Object.values(conEmblema(s.classe))].join(); if (montato?.chi === chi) return montato.posto; smonta(); const posto = el('div', { class: 'largo posto-aspetto' });
    const pezzo = Promise.resolve(A.monta(posto, { ...chiSei(), anteprima: false, inquadra: quadro.inquadra, descrivi: () => { disegno.hidden = false; vai('riepilogo'); testo.focus(); }, aspetto: aspettoDi(corpoMio()), cambia: (c) => { if (c.aspetto) { aspetto = c.aspetto; piede(); } } })).catch((e) => { console.error(e); return null; }); montato = { chi, posto, pezzo }; return posto;
  }
  /** Una figura disegnata da aspetto.js, in una tela sua: chi la chiede può tenersela. Niente se ne mancano i disegni. */
  const disegnata = async (corpo, taglio, altezza) => (taglio === 'figura' ? intera(aspettoDi(corpo), chiSei(corpo)) : A.disegna(aspettoDi(corpo), { ...chiSei(corpo), taglio, altezza })).then((c) => { const q = el('canvas', { width: c.width, height: c.height }); q.getContext('2d').drawImage(c, 0, 0); return q; }).catch(() => null);
  /** Le figure intere già disegnate, le ultime 16: tornare a una scelta, o farne una preparata in anticipo, non costa niente. */
  const intere = new Map(), mancate = new Set(), nomeIntera = (a, chi) => JSON.stringify([a, chi]);
  function intera(a, chi) { const k = nomeIntera(a, chi), c = intere.get(k) || A.disegna(a, { ...chi, taglio: 'figura', altezza: 900 }); intere.delete(k); intere.set(k, c); c.catch(() => { intere.delete(k); mancate.add(k); }); if (intere.size > 16) intere.delete(intere.keys().next().value); return c; }
  /** Prepara in anticipo le figure che si possono scegliere da qui, una per volta e solo quando la pagina non ha altro da fare; prima quella indicata col mouse o da tastiera. */
  let indicata = null, prepara = 0; const quandoLibero = (f) => (window.requestIdleCallback ? requestIdleCallback(f, { timeout: 1500 }) : setTimeout(f, 200));
  function conScelta(che, k) {
    const p = { razza: s.razza, classe: s.classe, genere: s.genere, corpo: s.corpo, divinita: che === 'classe' && k !== s.classe ? divinitaPer(k) : s.divinita || 'sole', stirpe: stirpeMia(), [che]: k }; if (che === 'drago' || che === 'sottorazza') p.stirpe = k;
    if (che === 'razza' && k !== s.razza) p.stirpe = k === 'dragonide' ? 'rosso' : Object.keys(P.sottorazze?.[k] || {})[0] || null;
    const corpo = !p.genere ? GENERI[provvisorio][0] : p.genere === 'n' ? p.corpo || 'n' : p.genere; return [aspetto || A.predefinito(p.razza, corpo, p.stirpe), { razza: p.razza, genere: corpo, sottorazza: p.stirpe, classe: p.classe, divinita: fedele(p.classe, p.divinita), ...conEmblema(p.classe) }];
  }
  function anticipa() {
    clearTimeout(prepara); if (!A || !s.razza || !['razza', 'classe'].includes(passo)) return;
    prepara = setTimeout(() => quandoLibero(() => {
      if (!vivo() || document.hidden) return; if (figura) return anticipa();
      const altri = (l, k) => { const i = l.indexOf(k); return [...l.slice(i + 1), ...l.slice(0, Math.max(i, 0))]; }, voci = passo === 'razza' ? [...altri(GENERI.map(([k]) => k), s.genere || GENERI[provvisorio][0]).map((k) => ['genere', k]), ...(s.genere ? altri(Object.keys(T.razze), s.razza).map((k) => ['razza', k]) : [])] : altri(Object.keys(T.classi), s.classe).map((k) => ['classe', k]);
      const manca = [indicata, ...voci].filter(Boolean).map(([che, k]) => conScelta(che, k)).find((x) => { const k = nomeIntera(...x); return !intere.has(k) && !mancate.has(k); }); if (manca) intera(...manca).catch(() => {}).finally(anticipa);
    }), indicata ? 0 : 150);
  }
  const indica = (e) => { const i = e.target.closest?.('label')?.querySelector('input[type=radio]'); if (!i || !['razza', 'classe', 'genere', 'corpo', 'sottorazza', 'drago', 'divinita'].includes(i.name) || indicata?.join() === [i.name, i.value].join()) return; indicata = [i.name, i.value]; anticipa(); };
  /** L’illustrazione della classe accanto alla figura, finché per quel corpo non c’è l’abito. */
  const senzaAbito = async () => { if (!s.classe || !A.disponibili) return null; const d = await A.disponibili(chiSei()).catch(() => null); if (d?.abiti.includes(s.classe)) return null; const i = await immagine(`classi/${s.classe}.webp`).p; return i && el('img', { src: i.src, alt: '' }); };
  /** Il viso di chi gioca: il ritratto scelto, se c’è, o quello della figura. */
  function voltoMio() { if (s.ritratto) return faccia(s.ritratto, s.nome, 'medaglione'); if (A && origine === 'iniziale') return faccia(null, s.nome, 'medaglione'); const e = tondoRazza(s.razza); if (A) mioViso(e); return e; }
  /** Il viso della figura al posto di quello della razza. L’ultimo resta pronto: la pagina si ridisegna spesso e non deve lampeggiare. */
  let ultimoViso = null;
  function mioViso(e) {
    if (!s.razza) return e; const chi = JSON.stringify([chiSei(), aspettoDi(corpoMio())]), metti = (c) => { const q = el('canvas', { width: c.width, height: c.height }); q.getContext('2d').drawImage(c, 0, 0); e.textContent = ''; e.style.background = ''; e.append(q); };
    if (ultimoViso?.chi === chi) metti(ultimoViso.c); else disegnata(corpoMio(), 'viso', 200).then((c) => { if (c) { ultimoViso = { chi, c }; metti(c); } }); return e;
  }

  /* ----- la scena: il personaggio prende forma a ogni scelta, sempre nello stesso posto ----- */
  const quadro = F.creaScena(), fatte = el('div', { class: 'fatte', 'aria-hidden': 'true' }), genere = el('fieldset', { class: 'genere-crea' }), scena = el('div', { class: 'scena-crea' }, quadro.palco, genere, fatte), visti = new Set(); let segni = new Set();
  function disegnaGenere() {
    const firma = [s.genere, s.corpo].join(); if (genere.dataset.firma === firma) return; genere.dataset.firma = firma;
    const c = document.activeElement?.closest?.('.genere-crea') && document.activeElement.dataset.k, uno = (che, k, t, si) => el('label', {}, el('input', { type: 'radio', name: che, value: k, 'data-k': che + k, checked: si, onchange: () => cambia(che, k) }), el('span', {}, t));
    genere.replaceChildren(el('legend', {}, s.genere ? 'Genere' : 'Seleziona il genere'), el('div', { class: 'segmenti' }, GENERI.map(([k, t]) => uno('genere', k, t, s.genere === k))), el('div', { class: 'segmenti corpi', role: 'group', 'aria-label': 'Corpo', hidden: s.genere !== 'n' }, uno('corpo', 'f', 'Corpo femminile', corpoMio() === 'f'), uno('corpo', 'n', 'Corpo neutro', corpoMio() === 'n'), uno('corpo', 'm', 'Corpo maschile', corpoMio() === 'm'))); if (c) genere.querySelector(`[data-k="${c}"]`)?.focus({ preventScroll: true });
  }
  let provvisorio = Math.floor(Math.random() * GENERI.length), prossimo = 0; // finché il genere non è scelto se ne vede uno a caso, poi gli altri a turno
  let figura = false, ancora = false; // si disegna una figura alla volta: trascinando un cursore, finita una si passa all’ultima posizione
  function disegnaScena(daSolo = false) {
    for (const [k] of passi().slice(0, posizione() + 1)) visti.add(k); scena.dataset.passo = passo; genere.hidden = passo !== 'razza'; if (!genere.hidden) disegnaGenere(); const corpi = [s.genere ? corpoMio() : GENERI[provvisorio][0]], chi = [passo === 'riepilogo' && s.ritratto, s.razza, stirpeMia(), ...corpi, s.classe, fedele(s.classe, s.divinita || 'sole'), ...Object.values(conEmblema(s.classe)), !s.genere && 'grigia'].join(); // scelto proprio il genere che si vede in grigio, la figura va rimessa a colori
    if (!s.razza) quadro.mostra('', '', [], '?'); else if (passo === 'riepilogo' && s.ritratto) quadro.mostra(chi, s.razza, [immagine(s.ritratto).p.then((i) => i && el('img', { src: i.src, alt: '' }))], s.nome || nomeDi(R()), 'con-ritratto');
    else if (A && figura) { ancora = true; quadro.aspetta(chi); } else if (A) { figura = true; quadro.mostra(chi + JSON.stringify(aspetto), s.razza, [...corpi.map((g) => disegnata(g, 'figura', 900).then((c) => c || immagine(`razze/${s.razza}-${illustrato(g)}.webp`).p.then((i) => i && el('img', { src: i.src, alt: '' })))), ...(s.genere ? [senzaAbito()] : [])], nomeDi(R()), !s.genere ? 'da-scegliere' : s.classe ? 'con-classe' : '', chi, !s.genere && daSolo).finally(() => requestAnimationFrame(() => { figura = false; if (ancora && vivo()) { ancora = false; disegnaScena(); } else anticipa(); })); } else quadro.mostra(chi, s.razza, [...corpi.map((g) => `razze/${s.razza}-${illustrato(g)}`), ...(s.classe && s.genere ? [`classi/${s.classe}`] : [])], nomeDi(R()), s.classe && s.genere ? 'con-classe' : '');
    clearTimeout(prossimo); if (s.razza && !s.genere) prossimo = setTimeout(() => { if (!vivo() || s.genere) return; if (!document.hidden) provvisorio = (provvisorio + 1) % GENERI.length; disegnaScena(true); }, 3500);
    // sotto la figura, il segno di ogni scelta già fatta
    const v = (k) => visti.has(k), t = s.razza && stirpe(), voci = t?.voci[s[t.che]], bg = v('background') && s.background?.id, ab = v('abilita') && E ? [...new Set([...dalSangue().comp, ...(proprio() ? s.background.abilita : O.background[bg].abilita), ...s.abilita])] : bg ? (proprio() ? s.background.abilita : O.background[bg].abilita) : [], ma = v('magie') && s.classe && C().incCar ? [...new Set([...(C().sempre || []), ...s.magie])] : [];
    const file = [[voci && ['s' + s.razza + s[t.che], segnoStirpe(t, s[t.che]), nomeDi(voci)], v('classe') && s.classe && ['c' + s.classe, tondoClasse(s.classe), nomeDi(C())], v('fede') && DEI[s.divinita] && ['d' + s.divinita, segnoDivinita(s.divinita), DEI[s.divinita].nome], bg && ['b' + bg, F.miniatura('background/' + bg, O.background[bg].nome), O.background[bg].nome]], ab.map((a) => ['a' + a, icoAb(a), nomeAb(a)]), ma.map((m) => ['m' + m, F.icona('azioni/' + m, T.magie[m].nome), T.magie[m].nome])].map((l) => l.filter(Boolean)), prima = segni; segni = new Set(file.flat().map(([k]) => k));
    fatte.replaceChildren(...(passo === 'razza' ? [] : file.filter((l) => l.length).map((l, i) => el('div', { class: i ? 'piccole' : '' }, l.map(([k, e, n]) => { e.title = n; if (!prima.has(k)) e.classList.add('nuovo'); return e; })))));
  }
  const segnoStirpe = (t, k) => (s.razza === 'dragonide' ? el('i', { class: 'gemma', 'data-drago': k }) : F.icona([`sottorazze/${s.razza}-${k}`, ...poteriDi(t.voci[k]).slice(0, 1).map((v) => `tratti/${v.id}`)], t.voci[k].nome));
  /* ----- pezzi del background ----- */
  const scegliUno = (k, t, voci, valore, cambia) => el('label', { class: 'scegli-uno' }, el('b', {}, t), el('select', { 'data-k': k, onchange: (e) => cambia(e.target.value || null) }, voci.map(([v, n]) => el('option', { value: v, selected: v === (valore || '') }, n))));
  /** Le lingue già note e quelle da scegliere. */
  function lingue() {
    const note = (E.lingue || []).filter((l) => !s.background.lingue.includes(l)), libere = Object.keys(O.lingue).filter((l) => !note.includes(l) && !O.segrete.includes(l));
    return [el('p', {}, el('b', {}, 'Lingue: '), note.map((l) => O.lingue[l]).join(', ')), s.background.lingue.map((l, i) => scegliUno('lingua' + i, 'Lingua a scelta', libere.filter((x) => x === l || !s.background.lingue.includes(x)).map((x) => [x, O.lingue[x]]), l, (v) => { s.background.lingue[i] = v; esamina(); }))];
  }
  /** Il passato scritto da chi gioca. */
  /** Da dove parte l’allineamento: nove caselle, dove c’è posto con la loro frase. Un server di prima non ne sa niente e non si mostra. */
  function allineamento() {
    const l = T.allineamenti, mio = l?.find((x) => x.id === (s.allineamento || 'neutrale')); if (!mio) return null; const frase = el('p', { class: 'frase-allineamento', 'aria-live': 'polite' }, mio.frase);
    return el('div', { class: 'allineamento-crea' }, el('fieldset', { class: 'scelta-crea nove' }, el('legend', {}, 'Allineamento'), el('p', { class: 'mut' }, 'È solo da dove parti: cambierà con le tue scelte.', DEI[s.divinita]?.allineamento && ` ${DEI[s.divinita].breve || DEI[s.divinita].nome}: ${DEI[s.divinita].allineamento}.${devoto(s.classe) ? ' Puoi distare al massimo un passo.' : ''}`), l.map((x) => el('label', {}, el('input', { type: 'radio', name: 'allineamento', value: x.id, 'data-k': 'allineamento' + x.id, checked: x === mio, disabled: lontano(x.id), onchange: () => { s.allineamento = x.id; frase.textContent = x.frase; esamina(false); } }), el('span', {}, el('span', { class: 'nome-voce' }, el('b', {}, x.nome), el('small', {}, x.frase)))))), frase);
  }
  function delPassato() {
    const b = s.background, conta = el('small', { class: 'conta-testo' }), scrivi = () => { conta.textContent = `${testo.value.length} di ${MASSIMO}`; };
    const testo = el('textarea', { rows: '5', maxlength: MASSIMO, 'data-k': 'passato', placeholder: 'Da dove vieni? Che cosa facevi prima? Che cosa ti è andato storto?', oninput: () => { b.testo = testo.value; scrivi(); clearTimeout(scrittura); scrittura = setTimeout(() => { scrittura = 0; esamina(false); }, 250); } }); testo.value = b.testo || ''; scrivi();
    const razza = dalSangue().comp, note = (E.lingue || []).filter((l) => !b.lingue.includes(l)), libere = Object.keys(O.lingue).filter((l) => !note.includes(l) && !O.segrete.includes(l)), scelti = b.strumenti.length + b.lingue.length, max = E.lingueOStrumenti;
    const cambiaAb = (a, su) => { b.abilita = messa(b.abilita, a, su); s.abilita = su ? s.abilita : s.abilita.filter((x) => x !== a); sistema(); }, voce = (che, k, t) => spunta(che + k, t, b[che].includes(k), !b[che].includes(k) && (scelti >= max || (che === 'strumenti' && b.strumenti.length >= 2)), (su) => { b[che] = messa(b[che], k, su); esamina(); });
    return el('div', { class: 'pan dice del-passato' }, el('h2', {}, 'Il tuo passato'), el('p', { class: 'mut' }, 'Conta davvero: da qui dipende come comincia la tua storia.'),
      el('div', { class: 'racconto' }, el('label', { class: 'campo-passato' }, el('span', {}, 'Raccontalo con parole tue ', conta), testo), F.quadro('background/' + PERSONALIZZATO, 'Il tuo passato')),
      el('h3', {}, `Due abilità: ${b.abilita.length} di 2`), el('div', { class: 'spunte-crea quattro' }, Object.keys(T.abilita).filter((a) => !razza.includes(a)).map((a) => spunta('bg' + a, conIcona(icoAb(a), nomeAb(a)), b.abilita.includes(a), !b.abilita.includes(a) && b.abilita.length >= 2, (su) => cambiaAb(a, su)))),
      privilegi(b),
      el('h3', {}, `Strumenti e lingue: ${scelti} di ${max}`), el('p', { class: 'mut' }, 'Gli strumenti possono essere al massimo due.'), el('div', { class: 'gruppi-strumenti' }, F.strumentiPerTipo(Object.keys(O.strumenti)).map(([t, l]) => el('section', {}, el('h4', {}, t), el('div', { class: 'spunte-crea quattro' }, l.map((k) => voce('strumenti', k, conIcona(F.iconaStrumento(k, O.strumenti[k]), O.strumenti[k]))))))),
      el('h4', {}, 'Lingue'), el('p', { class: 'mut' }, `Sai già: ${note.map((l) => O.lingue[l]).join(', ')}.`), el('div', { class: 'spunte-crea quattro' }, libere.map((k) => voce('lingue', k, O.lingue[k]))));
  }
  const tuttiPrivilegi = [...Object.entries(O.background).filter(([, x]) => x.privilegio).map(([k, x]) => [k, x.privilegio]), ...Object.entries(O.privilegi_liberi)];
  /** Il privilegio di chi si scrive il passato: in alto quello scelto, sotto tutti gli altri per genere. Le spiegazioni stanno tutte nello stesso posto e se ne vede una: così, toccando un’altra scheda, niente si sposta. */
  function privilegi(b) {
    const spiega = new Map();
    const mostra = () => { for (const [k, e] of spiega) e.classList.toggle('vista', k === (b.privilegio || '')); }, voce = (k, ...dentro) => el('label', {}, el('input', { type: 'radio', name: 'privilegio', value: k, 'data-k': 'privilegio' + k, checked: k === (b.privilegio || ''), onchange: () => { b.privilegio = k || null; mostra(); esamina(false); } }), el('span', {}, dentro));
    spiega.set('', el('div', {}, el('span', { class: 'ico', 'aria-hidden': 'true' }, '–'), el('div', { class: 'cap' }, el('b', {}, 'Nessun privilegio')), el('p', {}, 'Un privilegio è una cosa che il tuo passato ti ha insegnato e che nella storia ti apre qualche strada in più. Toccane uno per leggere che cosa fa.')));
    for (const [k, x] of tuttiPrivilegi) spiega.set(k, el('div', {}, F.iconaPotere({ ...x, id: k, privilegio: x.tipo }), el('div', { class: 'cap' }, el('b', {}, x.nome), tipoPrivilegio(x.tipo)), el('p', {}, x.testo), doveServe(x.dove))); mostra();
    return el('fieldset', { class: 'scelta-crea privilegi' }, el('legend', {}, 'Un privilegio'), voce('', el('b', {}, 'Nessuno')), el('div', { class: 'spiega-privilegio', 'aria-live': 'polite' }, [...spiega.values()]),
      Object.entries(TIPI_PRIVILEGIO).map(([t, n]) => el('div', { class: 'tipo-privilegio', role: 'group', 'aria-label': n }, el('h4', {}, n), tuttiPrivilegi.filter(([, x]) => x.tipo === t).map(([k, x]) => voce(k, F.iconaPotere({ ...x, id: k, privilegio: t }), el('b', { class: 'nome-voce' }, x.nome))))));
  }

  /* ----- disegno ----- */
  function vai(k) { if (passo === 'aspetto' && k !== passo) { smonta(); quadro.inquadra('figura'); } if (passo === 'background' && k !== passo && proprio()) ponte.prepara(s); passo = k; pantheon = null; if (k === 'background') for (const [p] of tuttiPrivilegi) immagine(`privilegi/${p}.webp`); corpo.scrollTop = 0; disegna(false); if (A && s.razza && s.genere && passi()[posizione() + 1]?.[0] === 'aspetto') A.scalda(aspettoDi(corpoMio()), chiSei()); if (k === 'riepilogo') esamina(); corpo.querySelector('input:checked, input, select, textarea')?.focus({ preventScroll: true }); if (k === 'riepilogo' && !s.nome) nome.focus({ preventScroll: true }); }
  function disegna(tieni = true) {
    const c = corpo.contains(document.activeElement) ? document.activeElement : null, k = c?.dataset.k, alto = [corpo, ...corpo.children].map((e) => e.scrollTop), punto = c === nome ? [nome.selectionStart, nome.selectionEnd] : null; corpo.className = 'passo-crea p-' + passo; corpo.replaceChildren(...V[passo]());
    if (tieni) { [corpo, ...corpo.children].forEach((e, i) => { e.scrollTop = alto[i] || 0; }); if (punto) { nome.focus({ preventScroll: true }); nome.setSelectionRange(...punto); } else if (k) corpo.querySelector(`[data-k="${CSS.escape(k)}"]`)?.focus({ preventScroll: true }); } piede();
  }
  function piede() {
    const l = passi(), i = posizione(), ultimo = i === l.length - 1, no = manca(passo);
    const firma = l.map(([k], j) => [k, j === i, !manca(k).length, !fermo(j)]).join(); if (firma !== barra.dataset.firma) barra.replaceChildren(...l.map(([k, t], j) => { const f = fermo(j); return el('li', {}, el('button', { type: 'button', class: j === i ? 'on' : !manca(k).length && !f ? 'fatto' : '', 'aria-current': j === i ? 'step' : null, 'aria-disabled': f ? 'true' : null, 'aria-label': `${j + 1}. ${t}`, onclick: async () => { await pronto(); if (!vivo()) return; const f = fermo(passi().findIndex(([x]) => x === k)); if (f) avvisa(manca(f[0])[0], 'err'); else vai(k); } }, el('b', {}, j !== i && !manca(k).length && !f ? '✓' : String(j + 1)), el('span', {}, t))); })); barra.dataset.firma = firma; // se niente è cambiato i bottoni restano gli stessi: rifarli a metà di un clic lo perderebbe
    const fila = barra.parentElement, qui = barra.children[i]; if (fila) fila.scrollLeft = qui.offsetLeft - (fila.clientWidth - qui.offsetWidth) / 2; // su un telefono i passi possono non starci tutti
    avanti.textContent = ultimo ? 'Comincia' : 'Avanti'; if (no.length) avanti.setAttribute('aria-disabled', 'true'); else avanti.removeAttribute('aria-disabled'); motivo.textContent = no[0] || ''; motivo.hidden = !no.length;
    riassunto.textContent = [s.razza && nomeDi(R()), s.classe && nomeDi(C()), s.background && O.background[s.background.id]?.nome, s.nome.trim()].filter(Boolean).join(' · ') || 'Ancora tutto da decidere'; disegnaScena(); avanti.onclick = async () => {
      await pronto(); if (!vivo()) return;
      const e = manca(passo); if (e.length) { avvisa(e[0], 'err'); if (passo === 'razza' && !s.genere) genere.querySelector('input')?.focus(); else if (passo === 'riepilogo' && /nome/i.test(e[0])) nome.focus(); return; }
      if (!ultimo) return vai(l[i + 1][0]); if (fermo(l.length)) return; const { bonusMio, bgMio, ...scelte } = copia(s); smonta(); comincia(s.inizio, { ...scelte, ...(A && { aspetto: copia(aspettoDi(corpoMio())), ritratto: s.ritratto || (origine === 'iniziale' ? null : A.indirizzo(aspettoDi(corpoMio()), chiSei())) }) });
    };
  }

  /* ----- ritratto: solo quelli adatti a genere, razza e classe, gli altri a richiesta ----- */
  const fila = el('div', { class: 'volti' }), resto = el('div', { class: 'volti altri', hidden: true }), nota = el('p', { class: 'mut nota-ritratto', role: 'status' }), ritratto = el('fieldset', { class: 'ritratto' });
  const tutti = () => [...disegnati, ...(volti || [])], stessaClasse = (p) => p.classe === s.classe, adatto = (p) => !!p && p.razza === s.razza && (!s.genere || s.genere === 'n' || p.genere === s.genere) && (stessaClasse(p) || p.neutro);
  /** Cambia solo l’immagine: genere, razza, classe e nome restano quelli scelti. */
  function scegliVolto(p, da) { scelte++; s.ritratto = p?.file || null; origine = p ? (p.mio ? 'mio' : da) : da || null; tolto = ''; if (passo === 'riepilogo') disegna(); }
  const volta = (p, da) => bottone(faccia(p.file, p.nome), () => scegliVolto(p, da), '', { 'data-k': p.file, 'aria-pressed': String(s.ritratto === p.file), title: p.nome, 'aria-label': `Ritratto: ${p.nome}` });
  function disegnaVolti() {
    const alto = [fila.scrollLeft, resto.scrollLeft], l = tutti(), buoni = l.filter(adatto).sort((a, b) => !!b.mio - !!a.mio || stessaClasse(b) - stessaClasse(a)), fuori = l.filter((p) => !adatto(p)), scelto = fuori.find((p) => p.file === s.ritratto && !altriVolti);
    fila.replaceChildren(...[...(A && s.razza ? [bottone(el('span', { class: 'faccia mia' }, mioViso(tondoRazza(s.razza))), () => scegliVolto(null), '', { 'data-k': 'figura', 'aria-pressed': String(!s.ritratto && origine !== 'iniziale'), title: 'La figura che hai personalizzato', 'aria-label': 'Ritratto: la figura che hai personalizzato' })] : []), bottone(el('span', { class: 'faccia', style: 'background:#5a4470' }, iniziale(s.nome)), () => scegliVolto(null, 'iniziale'), '', { 'data-k': 'volto', 'aria-pressed': String(!s.ritratto && (!A || origine === 'iniziale')), title: 'Solo l’iniziale del nome', 'aria-label': 'Nessun ritratto, solo l’iniziale' }), !APP && bottone([el('span', { 'aria-hidden': 'true' }, '✎'), A ? 'Descrivilo a parole' : 'Disegna il mio'], () => { disegno.hidden = !disegno.hidden; disegnaVolti(); if (!disegno.hidden) testo.focus(); }, 'disegna-mio', { 'data-k': 'disegna', 'aria-expanded': String(!disegno.hidden) }), ...[scelto, ...buoni].filter(Boolean).map((p) => volta(p, p === scelto ? 'altro' : 'adatto'))].filter(Boolean));
    nota.textContent = tolto || (volti === null ? 'Cerco i ritratti dello Studio…' : buoni.length || APP ? '' : `Nessun ritratto pronto per questa combinazione: disegnane uno${fuori.length ? ' o guarda gli altri' : ''}.`);
    mostra.hidden = !fuori.length; mostra.textContent = altriVolti ? 'Nascondi gli altri' : `Mostra anche gli altri (${fuori.length})`; mostra.setAttribute('aria-expanded', String(altriVolti)); resto.hidden = !altriVolti || !fuori.length; resto.replaceChildren(...(altriVolti ? fuori.map((p) => volta(p, 'altro')) : [])); [fila.scrollLeft, resto.scrollLeft] = alto;
  }
  const mostra = bottone('', () => { altriVolti = !altriVolti; disegnaVolti(); }, 'piano', { 'data-k': 'altri', hidden: true });
  const testo = el('textarea', { rows: '3', maxlength: '600', placeholder: 'Per esempio: sulla cinquantina, capelli grigi raccolti in una treccia, una cicatrice sul mento, mantello verde da viaggio', 'data-k': 'testo' }), fase = el('p', { class: 'mut fase', role: 'status' }), via = bottone('Disegna', () => disegnaMio(), 'pri', { 'data-k': 'via' }), disegno = el('div', { class: 'disegno', hidden: true }, el('label', {}, 'Descrivi il tuo aspetto', testo), el('div', { class: 'riga' }, via, fase));
  /** Chiede il disegno e lo segue; il resto della pagina resta libero. `ripreso`: chiesto prima di uscire dalla pagina; quando è pronto non si sceglie da solo. */
  async function disegnaMio(ripreso = null) {
    const t = testo.value.trim(); if (via.disabled) return; if (t.length < 3) { avvisa('Scrivi almeno due parole su come ti vedi.', 'err'); return testo.focus(); } if (!ripreso && !s.genere) { avvisa('Scegli prima il genere.', 'err'); return corpo.querySelector('[name=genere]')?.focus(); }
    const chi = ripreso?.chi || { genere: s.genere, razza: s.razza, classe: s.classe }, prima = scelte; inCorso = ripreso || { testo: t, chi, id: archivio.chiediRitratto({ testo: t, ...chi }) }; via.disabled = true; fase.textContent = FASI.scrivo;
    try {
      const id = await inCorso.id; let persi = 0;
      for (;;) {
        await new Promise((ok) => setTimeout(ok, 1200)); if (!vivo()) return; let r; try { r = await archivio.ritratto(id); persi = 0; } catch (e) { if (++persi < 5) continue; throw e; } if (!vivo()) return;
        if (r.stato === 'errore') throw new Error(r.errore || 'il disegno non è riuscito.'); if (r.stato !== 'pronto') { fase.textContent = FASI[r.stato] || FASI.attesa; continue; }
        inCorso = null; const p = { id, file: r.file, nome: r.descrizione || t, mio: true, ...chi }; disegnati = [p, ...disegnati.filter((q) => q.id !== id)]; fase.textContent = 'Pronto. Puoi correggere il testo e rifarlo.'; via.textContent = 'Disegna di nuovo'; if (!ripreso && scelte === prima) scegliVolto(p, 'mio'); else { disegnaVolti(); avvisa('Il ritratto è pronto. Puoi sceglierlo dall’elenco.'); } return;
      }
    } catch (e) { if (vivo()) { inCorso = null; fase.textContent = ''; avvisa('Ritratto non riuscito: ' + e.message, 'err'); } } finally { via.disabled = false; }
  }
  ritratto.append(el('legend', {}, 'Ritratto'), fila, nota, disegno, mostra, resto);

  gioco.replaceChildren(el('div', { class: 'creazione', onpointerover: indica, onfocusin: indica }, el('nav', { 'aria-label': 'Passi della creazione' }, barra), scena, corpo, el('footer', {}, bottone('Indietro', () => { const i = posizione(); if (i > 0) vai(passi()[i - 1][0]); else { smonta(); indietro(); } }), el('div', { class: 'detto-crea' }, riassunto, motivo), avanti))); avanti.setAttribute('aria-describedby', 'motivo-crea');
  if (inCorso) { testo.value = inCorso.testo; disegno.hidden = false; disegnaMio(inCorso); }
  disegna(false); corpo.querySelector('input')?.focus({ preventScroll: true }); conAspetto.then((m) => { if (m && vivo()) piede(); });
  const chiaveDi = (tab, t) => { const n = String(t || '').trim().toLowerCase(); return Object.hasOwn(tab, n) ? n : Object.keys(tab).find((k) => [tab[k].nome, ...Object.values(tab[k].nomi || {})].some((x) => x.toLowerCase() === n)) || null; }, chiavi = (p) => ({ ...p, razza: chiaveDi(T.razze, p.razza), classe: chiaveDi(T.classi, p.classe) });
  archivio.ritratti().then((l) => { const gia = new Set(disegnati.map((p) => p.id)); disegnati.push(...l.filter((p) => !gia.has(p.id)).map((p) => chiavi({ id: p.id, file: p.file, nome: p.descrizione || 'Ritratto disegnato', genere: p.genere, razza: p.razza, classe: p.classe, neutro: !p.classe, mio: true }))); if (vivo()) disegnaVolti(); });
  ritrattiStudio().then((l) => { volti = l.map((p) => chiavi({ ...p, neutro: p.neutro || !p.classe })); if (vivo()) disegnaVolti(); });
}
