/* La guida animata. I contenuti stanno nei file dei capitoli (fontana.js), che si aggiungono a window.GUIDA; qui c’è solo come si mostrano. */
import { BORDO, terreno } from '../pianta.js';
import { guarda as chiedi } from '../ponte.js';
import { APP } from '../programma.js';
import * as telefono from '../telefono.js';
(() => {
  const $ = (s) => document.querySelector(s), IMG = '../img/', CHIAVE = 'merenvale:guida', capitoli = window.GUIDA || [];
  const calmo = matchMedia('(prefers-reduced-motion: reduce)'), stretto = matchMedia('(max-width: 52rem)');
  /** Un elemento: el('p', {class: 'x', onclick: f}, 'testo', altro, …). */
  const el = (nome, a = {}, ...figli) => { const e = document.createElement(nome); for (const [k, v] of Object.entries(a)) if (v === true) e.setAttribute(k, ''); else if (typeof v === 'function') e[k] = v; else if (v !== false && v != null) e.setAttribute(k, v); e.append(...figli.flat(Infinity).filter((f) => f != null && f !== false)); return e; };
  const svg = (testo) => { const t = document.createElement('template'); t.innerHTML = testo.trim(); return t.content.firstChild; };
  const pulito = (t) => String(t).replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);

  /* ---------- che cosa si ricorda ---------- */
  const memoria = { accesa: true, voce: '', velocita: 2, registrata: 1, viste: {}, punto: null };
  try { Object.assign(memoria, JSON.parse(localStorage.getItem(CHIAVE))); } catch { /* senza memoria valgono le scelte di partenza */ }
  const ricorda = () => { try { localStorage.setItem(CHIAVE, JSON.stringify(memoria)); } catch { /* vale per questa visita */ } };

  const ICONE = {
    via: 'M4 2.5v11l9-5.5z', pausa: 'M4 3h3v10H4zM9 3h3v10H9z', voce: 'M2 6h3l4-3v10L5 10H2zM11 5l1-1a5.6 5.6 0 0 1 0 8l-1-1a4.2 4.2 0 0 0 0-6z', muta: 'M2 6h3l4-3v10L5 10H2zM10.6 6.6l1-1 1.4 1.4 1.4-1.4 1 1L14 8l1.4 1.4-1 1L13 9l-1.4 1.4-1-1L12 8z',
    racconto: 'M2 3h12v8H8l-3 3v-3H2z', bivio: 'M7 15V9L3.5 5.5V8H2V3h5v1.5H4.6L8 7.9l3.4-3.4H9V3h5v5h-1.5V5.5L9 9v6z', nemico: 'M8 1a5.6 5.6 0 0 0-5.6 5.6c0 2 1 3.4 2.3 4.3V14h6.6v-3.1c1.3-.9 2.3-2.3 2.3-4.3A5.6 5.6 0 0 0 8 1zM5.9 8.5a1.4 1.4 0 1 1 0-2.8 1.4 1.4 0 0 1 0 2.8zm4.2 0a1.4 1.4 0 1 1 0-2.8 1.4 1.4 0 0 1 0 2.8z',
    prova: 'M8 1l6 3.5v7L8 15l-6-3.5v-7zM8 3.6L5.2 9h5.6zM3.6 6v4.2l1-1.8zm8.8 0l-1 2.4 1 1.8zM5 10.6l3 2.3 3-2.3z', perdibile: 'M4 1h8v2l-3 5 3 5v2H4v-2l3-5-3-5zm2 2l2 3.3L10 3z', segreto: 'M8 1a4 4 0 0 0-1.2 7.8V15h2.4v-1.5h2v-2h-2V8.8A4 4 0 0 0 8 1zm0 2.3a1.7 1.7 0 1 1 0 3.4 1.7 1.7 0 0 1 0-3.4z',
    regola: 'M3 1h10v14H3zm2 3v1.6h6V4zm0 3.2v1.6h6V7.2zm0 3.2V12h4v-1.6z',
  };
  const icona = (k) => svg(`<svg viewBox="0 0 16 16" aria-hidden="true"><path fill-rule="evenodd" d="${ICONE[k]}"/></svg>`);
  const GENERI = { nemico: 'Nemico', prova: 'Prova', perdibile: 'Da non perdere', segreto: 'Segreto', regola: 'Come funziona' }, genere = (p) => (p.tipo === 'scheda' ? p.genere : p.tipo), etichetta = (p) => GENERI[p.genere] || { racconto: 'Racconto', bivio: 'Bivio' }[p.tipo];

  /** Dove comincia ogni parola: le stesse parole di voce.js, su cui sono misurati i tempi. */
  const paroleDi = (t) => [...t.matchAll(/[\p{L}\p{N}’']+/gu)].filter((m) => /[\p{L}\p{N}]/u.test(m[0])).map((m) => m.index);

  /* ---------- la voce ---------- */
  // Una cosa sola alla volta: chi parla fa tacere chi stava parlando. Prima la registrazione, se c’è; se no la voce del computer.
  const Voce = (() => {
    const synth = window.speechSynthesis, mancano = new Set(); let audio = null, smetti = null, giro = 0;
    synth?.getVoices(); // in Chrome l’elenco arriva dopo la prima richiesta
    const voci = () => { const t = synth?.getVoices() || [], it = t.filter((v) => /^it([-_]|$)/i.test(v.lang)); return (it.length ? it : [...t]).sort((a, b) => b.localService - a.localService || a.name.localeCompare(b.name)); };
    const scelta = () => { const l = voci(); return l.find((v) => v.voiceURI === memoria.voce) || l[0]; };
    const taci = () => { giro++; smetti?.(); smetti = null; audio?.pause(); audio = null; synth?.cancel(); };
    /** Vero se è arrivata in fondo, falso se interrotta, null se il file non c’è. */
    const registrata = (id, segna, da) => new Promise((ok) => {
      if (!id || mancano.has(id)) return ok(null); const a = audio = new Audio(`voci/${id}.ogg`); a.playbackRate = memoria.registrata; smetti = () => ok(false); const t = window.GUIDA_TEMPI?.[id];
      if (t) { if (da) a.currentTime = t[da] / 1000; const guarda = () => { if (audio !== a || a.ended) return; if (!a.paused) segna(t.findLastIndex((x) => x <= a.currentTime * 1000 + 60)); requestAnimationFrame(guarda); }; guarda(); }
      a.onended = () => ok(true); a.onerror = () => { mancano.add(id); ok(null); }; a.play().then(() => { io.registrate = true; }, (e) => { if (e.name === 'NotAllowedError') ok(null); });
    });
    const sistema = (intero, segna, da) => new Promise((ok) => {
      if (!synth || !voci().length) return ok(false); const l = paroleDi(intero), via = da ? l[da] : 0, testo = intero.slice(via), u = new SpeechSynthesisUtterance(testo.replace(/[«»*]/g, ' ')), v = scelta(); u.voice = v; u.lang = v.lang; u.rate = memoria.velocita;
      const rete = setTimeout(() => ok(false), 4000 + testo.length * 90 / memoria.velocita), fine = (r) => { clearTimeout(rete); ok(r); }; // se la voce non segnala la fine si va avanti lo stesso
      smetti = () => fine(false); u.onboundary = (e) => { if (e.name !== 'sentence') segna(l.findLastIndex((x) => x <= via + e.charIndex)); }; u.onend = () => fine(true); u.onerror = () => fine(false); synth.speak(u);
    });
    /** Vero se ha letto fino in fondo, falso se è stata interrotta o se non c’è nessuna voce. */
    /** `segna(k)`: si sente la parola k. `da`: la parola da cui cominciare. */
    const di = async (id, testo, segna = () => {}, da = 0) => { taci(); const mio = giro, solo = (k) => { if (mio === giro) segna(k); }; let r = await registrata(id, solo, da); if (mio !== giro) return false; r ??= await sistema(testo, solo, da); if (mio === giro) segna(-1); return r; };
    addEventListener('pagehide', taci);
    const io = { di, taci, voci, scelta, registrate: false }; return io;
  })();

  /* ---------- dove si è ---------- */
  const S = { c: 0, p: 0, b: 0, scelta: null, gira: false, turno: 0, iniziata: false, partita: null, fondo: null, figure: new Map() };
  const cap = () => capitoli[S.c], passo = () => cap().passi[S.p], battute = () => (passo()?.battute || []), pausa = (ms) => new Promise((ok) => setTimeout(ok, ms));
  const tutteLeScelte = (c) => c.passi.flatMap((p) => p.scelte || []);
  const avvisi = $('#avvisi'); let sveglia = 0;
  const avvisa = (t) => { avvisi.textContent = t; if (avvisi.matches(':popover-open')) avvisi.hidePopover(); avvisi.showPopover(); clearTimeout(sveglia); sveglia = setTimeout(() => avvisi.hidePopover(), 6500); };

  /* ---------- fondale e figure ---------- */
  function fondale(file) {
    if (!file || file === S.fondo) return; S.fondo = file; const [a, b] = document.querySelectorAll('#sfondo i'), nuovo = a.classList.contains('su') ? b : a, vecchio = nuovo === a ? b : a, i = new Image();
    i.onload = () => { if (S.fondo !== file) return; nuovo.style.backgroundImage = `url("${IMG}${file}")`; nuovo.className = `su ${S.p % 2 ? 'b' : 'a'}`; vecchio.classList.remove('su'); }; i.src = IMG + file;
  }
  /** La sagoma ritagliata; se non c’è, il disegno intero. */
  const disegno = (file) => el('img', { alt: '', draggable: 'false', src: `${IMG}sagome/${file.replace(/\.\w+$/, '')}.avif`, onload() { this.parentElement?.classList.toggle('intera', /^(cane|gatto|mulo)/.test(file)); }, onerror() { this.onerror = null; this.src = IMG + file; } });
  const MISURE = { cane: 0.42, gatto: 0.3, mulo: 0.8, bambina: 0.8, mina: 0.85, 'topo-gigante': 0.6 }, chiE = (img) => img.replace(/\.\w+$/, '').replace(/-(arrabbiato|pensieroso|preoccupato|sorpreso|sorriso|triste)$/, '');
  function figura(dentro, f, da) {
    const e = el('div', { class: `figura fuori ${f.dove || ''}`, style: `--da:${da};--k:${MISURE[chiE(f.img)] || 1}` }, el('div', { class: 'viva' }, disegno(f.img)));
    dentro.append(e); requestAnimationFrame(() => requestAnimationFrame(() => e.classList.remove('fuori'))); return e;
  }
  const esce = (e) => { e.classList.add('fuori'); setTimeout(() => e.remove(), 600); };
  function figure(lista) {
    const chiave = (f) => `${f.img}|${f.dove}`, vuole = new Map(lista.filter((f) => !/^tessa/.test(f.img)).map((f) => [chiave(f), f]));
    for (const [k, e] of S.figure) if (!vuole.has(k)) { esce(e); S.figure.delete(k); }
    for (const [k, f] of vuole) if (!S.figure.has(k)) S.figure.set(k, figura($('#figure'), f, f.dove === 'sinistra' ? '-12%' : '12%'));
  }
  function tessa(umore) {
    const file = umore ? `tessa-${umore}.avif` : 'tessa.avif', casa = $('#tessa'); if (casa.dataset.file === file) return; casa.dataset.file = file; $('.chi img').src = `${IMG}sagome/${file}`;
    const vecchia = casa.querySelector('.figura:not(.fuori)'), nuova = figura(casa, { img: file }, vecchia ? '0' : '-14%'); if (vecchia) nuova.querySelector('img').decode().catch(() => {}).then(() => esce(vecchia));
  }

  /* ---------- la partita sulla guida ---------- */
  const combacia = (segno) => { const v = S.partita?.variabili, voci = Object.entries(segno || {}); return !!v && voci.length > 0 && voci.every(([k, x]) => k in v && [x].flat().some((y) => String(y) === String(v[k]))); };
  const visto = (p) => !!S.partita && (p.nodi || []).some((n) => S.partita.percorso.includes(n));
  const presa = (p, s) => visto(p) && combacia(s.segno);
  /** Prima, dentro o dopo il capitolo: una cosa è persa solo quando il capitolo è alle spalle. */
  const quando = (c) => { const nodi = new Set(c.passi.flatMap((p) => p.nodi || [])), via = S.partita?.percorso || []; return !via.some((n) => nodi.has(n)) ? 'prima' : nodi.has(via.at(-1)) ? 'dentro' : 'dopo'; };
  const haTappe = (c) => c.passi.some((p) => p.nodi?.length);
  const perso = (c, p) => !!p.perso && quando(c) === 'dopo' && combacia(p.perso);

  /* ---------- la carta ---------- */
  const annuncia = (t) => { $('#annuncio').textContent = t; };
  function scrivi(b, subito) {
    const parole = b.testo.split(/\s+/), passoMs = Math.min(75, 3200 / parole.length); $('#testo').replaceChildren(...parole.flatMap((t, i) => [el('span', { style: `--n:${i}` }, t), ' '])); $('#testo').style.setProperty('--passo', passoMs + 'ms'); $('#testo').classList.toggle('tutto', !!subito); $('#testo').scrollTop = 0; segnaParola.qui = null;
    // ogni pezzo di testo sa qual è la sua prima parola detta e in che frase sta
    let k = 0, frase = 0; for (const s of $('#testo').children) { s.k = k; s.frase = frase; k += paroleDi(s.textContent).length; if (/[.!?…][»”"*)]*$/.test(s.textContent)) frase++; }
    tessa(b.umore); annuncia(b.testo);
  }
  /** Accende la frase che si sente e, più forte, la parola di adesso. */
  function segnaParola(k) {
    const l = [...$('#testo').children], qui = k < 0 ? null : l.findLast((s) => s.k <= k && paroleDi(s.textContent).length); if (qui === segnaParola.qui) return; segnaParola.qui = qui;
    for (const s of l) { s.classList.toggle('frase', !!qui && s.frase === qui.frase); s.classList.toggle('parola', s === qui); } qui?.scrollIntoView({ block: 'nearest' });
  }
  /** Tessa dice una battuta; poi, se si è in riproduzione, si va avanti. */
  async function recita(b, poi, subito, da = 0) {
    const mio = ++S.turno; S.detta = [b, poi]; $('#avanti').classList.remove('attende'); scrivi(b, subito); comandi(); Voce.taci();
    const letta = memoria.accesa && b.id ? await Voce.di(b.id, b.testo, segnaParola, da) : false; if (mio !== S.turno) return;
    await pausa(letta ? 450 : 1300 + b.testo.length * 45); if (mio !== S.turno || !S.gira) return; poi?.(mio);
  }
  /** Un clic su una parola, e Tessa riparte da lì. */
  $('#testo').addEventListener('click', (e) => { const s = e.target.closest('span'); if (s && memoria.accesa && S.detta && !String(getSelection())) recita(...S.detta, true, s.k); });
  async function dopoBattuta(mio) {
    if (S.b < battute().length - 1) return vaiBattuta(S.b + 1);
    const p = passo(); if (p.tipo === 'bivio') return; // qui decide chi guarda
    if (p.tipo === 'scheda') { const t = Math.min(14000, 2500 + [...(p.righe || []).flatMap((r) => [r.nome, r.valore]), ...(p.consigli || [])].join(' ').length * 38), a = $('#avanti'); a.style.setProperty('--attesa', t + 'ms'); a.classList.add('attende'); await pausa(t); if (mio !== S.turno || !S.gira) return; }
    vai(S.p + 1);
  }
  const vaiBattuta = (b) => { S.b = b; recita(battute()[b], dopoBattuta); };

  /* ---------- i passi ---------- */
  function vai(p, { c = S.c, b = 0 } = {}) {
    S.c = c; S.p = Math.max(0, Math.min(p, cap().passi.length)); S.scelta = null; memoria.punto = { capitolo: cap().id, passo: passo()?.id }; ricorda();
    const x = passo(), t = $('#tavolo'); document.body.dataset.tipo = x ? x.tipo : 'fine'; $('#capitolo').textContent = `Guida · ${cap().titolo}`; $('#titolo').textContent = x ? x.titolo : 'Fine del percorso';
    if (x) { fondale(x.sfondo); figure(x.figure || []); mappina(); }
    $('nav [data-apri=mappa]').hidden = !cap().mappa?.length; // le parti sulle regole non hanno una piazza da mostrare
    t.hidden = x?.tipo === 'racconto'; t.replaceChildren(); if (!t.hidden) { t.append(...(x ? (x.tipo === 'bivio' ? bivio(x) : [scheda(x)]) : [fine()])); t.style.animation = 'none'; t.offsetWidth; t.style.animation = ''; }
    const q = $('#passato'); q.hidden = !S.partita || !x?.nodi?.length; if (!q.hidden) { const si = visto(x); q.textContent = si ? 'Ci sei passato' : 'Non ci sei passato'; q.classList.toggle('no', !si); }
    if (!x) { S.gira = false; return recita({ id: '', umore: 'sorriso', testo: cap().sottotitolo ? `${cap().titolo}: per questa parte è tutto.` : 'Per questa parte è tutto.' }); }
    const l = battute(); S.b = Math.min(b, Math.max(0, l.length - 1)); if (l.length) vaiBattuta(S.b); else { S.turno++; Voce.taci(); $('#testo').replaceChildren(); comandi(); if (S.gira) dopoBattuta(S.turno); }
  }
  const avanti = () => { if (!passo()) return; if (!S.scelta && S.b < battute().length - 1) vaiBattuta(S.b + 1); else vai(S.p + 1); };
  const indietro = () => { if (S.scelta) return chiudiScelta(); if (passo() && S.b > 0) return vaiBattuta(S.b - 1); if (S.p > 0) vai(S.p - 1, { b: 99 }); };
  function alterna() {
    if (S.gira) { S.gira = false; S.turno++; Voce.taci(); $('#testo').classList.add('tutto'); $('#avanti').classList.remove('attende'); return comandi(); }
    S.gira = true; if (!passo()) return vai(0); if (S.scelta) return S.scelta.battuta ? recita(S.scelta.battuta, null, true) : comandi(); if (battute().length) recita(battute()[S.b], dopoBattuta, true); else dopoBattuta(++S.turno); comandi();
  }
  function comandi() {
    const n = cap().passi.length, x = passo(), l = battute(); $('#via path').setAttribute('d', S.gira ? ICONE.pausa : ICONE.via); $('#via span').textContent = S.gira ? 'Pausa' : x ? 'Riproduci' : 'Ricomincia';
    $('#indietro').disabled = !S.p && !S.b && !S.scelta; $('#avanti').disabled = !x; $('#conta').textContent = l.length > 1 && !S.scelta ? `${S.b + 1} di ${l.length}` : ''; $('#numero').textContent = x ? `${S.p + 1} di ${n}` : `${n} di ${n}`; percorso();
  }

  /* ---------- il filo del percorso ---------- */
  const barra = $('#percorso input'), FORME = { racconto: 'M-4 0A4 4 0 1 0 4 0A4 4 0 1 0-4 0z', bivio: 'M0-6.5L6.5 0L0 6.5L-6.5 0z', scheda: 'M-4.8-4.8H4.8V4.8H-4.8z' };
  const ascissa = (i) => { const n = cap().passi.length, w = $('#percorso').clientWidth; return 8 + (w - 16) * (n > 1 ? Math.min(i, n - 1) / (n - 1) : 0); };
  function percorso() {
    const c = cap(), h = $('#percorso').clientHeight / 2, qui = ascissa(S.p), s = $('#percorso svg'), fitti = $('#percorso').clientWidth / c.passi.length < 15 ? 0.7 : 1; let ago = s.querySelector('.ago');
    s.replaceChildren(svg(`<svg><path class="filo" d="M8 ${h}H${ascissa(1e9)}"/><path class="filo fatto" d="M8 ${h}H${qui}"/>${c.passi.map((p, i) => `<path class="nodo${i <= S.p ? ' fatto' : ''}${visto(p) ? ' mio' : ''}${perso(c, p) ? ' perso' : ''}" transform="translate(${ascissa(i)} ${h}) scale(${fitti})" d="${FORME[p.tipo]}"/>`).join('')}</svg>`));
    ago ||= svg(`<svg><g class="ago"><path d="M0-19L3.4 11Q0 17-3.4 11zM-1 7v4h2V7z" fill-rule="evenodd"/></g></svg>`).firstChild; s.append(ago); ago.style.transform = `translate(${qui}px,${h}px) rotate(18deg)`;
    barra.max = c.passi.length - 1; barra.value = S.p; barra.setAttribute('aria-valuetext', passo() ? `${S.p + 1} di ${c.passi.length}: ${passo().titolo}` : 'Fine');
  }
  const cartellino = (i) => { const o = $('#cartellino'), p = cap().passi[i]; o.hidden = !p; if (p) { o.textContent = p.titolo; o.style.setProperty('--x', `${Math.max(60, Math.min($('#percorso').clientWidth - 60, ascissa(i)))}px`); } };
  barra.oninput = () => { cartellino(+barra.value); vai(+barra.value); };
  $('#percorso').onpointermove = (e) => { const r = $('#percorso').getBoundingClientRect(); cartellino(Math.round((e.clientX - r.left - 8) / (r.width - 16) * (cap().passi.length - 1))); };
  $('#percorso').onpointerleave = barra.onblur = () => { $('#cartellino').hidden = true; };

  /* ---------- i bivi ---------- */
  const FILO = 'M46 0C46 26 190 4 190 26S30 24 30 54';
  const quante = (p) => `${p.scelte.filter((s) => memoria.viste[s.id]).length} di ${p.scelte.length} guardate`;
  function bivio(p) {
    const bottoni = p.scelte.map((s) => { const mia = presa(p, s); return el('button', { type: 'button', class: `scelta${memoria.viste[s.id] ? ' vista' : ''}`, 'data-scelta': s.id, 'aria-expanded': 'false', onclick: () => (S.scelta === s ? chiudiScelta() : apriScelta(p, s)) }, spunta(s), el('span', {}, s.testo), s.chi && el('small', {}, s.chi[0].toUpperCase() + s.chi.slice(1)), mia && el('small', { class: 'tua' }, 'La tua scelta')); });
    return [el('div', { class: 'testa-bivio testa-libera' }, el('p', {}, 'Che cosa succede se…'), el('span', { id: 'guardate' }, quante(p)), el('button', { type: 'button', class: 'pri', onclick: () => vai(S.p + 1) }, 'Prosegui')), el('div', { class: 'bivio' }, el('div', { class: 'scelte', role: 'group', 'aria-label': 'Scelte' }, bottoni), el('div', { class: 'esito vuoto foglio' }, 'Tocca una scelta: qui vedi che cosa succede subito e che cosa cambia più avanti.'))];
  }
  const spunta = (s) => svg(`<svg viewBox="0 0 16 16" role="img" aria-label="${memoria.viste[s.id] ? 'Già guardata' : 'Da guardare'}"><circle cx="8" cy="8" r="6.5"/>${memoria.viste[s.id] ? '<path d="M4.8 8.2l2.3 2.3 4.2-4.8"/>' : ''}</svg>`);
  function apriScelta(p, s) {
    S.scelta = s; memoria.viste[s.id] = 1; ricorda(); $('#guardate').textContent = quante(p); let mio;
    for (const b of document.querySelectorAll('.scelta')) { const si = b.dataset.scelta === s.id; b.setAttribute('aria-expanded', si); if (si) { mio = b; b.classList.add('vista'); b.querySelector('svg').replaceWith(spunta(s)); } }
    const dopo = [s.avanti || []].flat(), esito = el('div', { class: 'esito foglio', role: 'region', 'aria-label': 'Che cosa succede', tabindex: '0' }, s.subito && el('div', { class: 'subito' }, el('h3', {}, 'Subito'), el('p', {}, s.subito)));
    if (dopo.length) esito.append(svg(`<svg class="cuce" viewBox="0 0 400 54" preserveAspectRatio="xMinYMid meet" aria-hidden="true"><mask id="cucito" maskUnits="userSpaceOnUse" x="0" y="-8" width="400" height="70"><path class="scopre" pathLength="1" d="${FILO}"/></mask><path class="punti" mask="url(#cucito)" d="${FILO}"/><path class="spillo" style="offset-path:path('${FILO}')" fill-rule="evenodd" d="M-24-2.6L6 0L-24 2.6Q-29 0-24-2.6zM-23-1V1H-17V-1z"/></svg>`), el('div', { class: 'dopo' }, el('h3', {}, 'Più avanti'), el('ul', {}, dopo.map((t, i) => el('li', { style: `--n:${i}` }, t)))));
    $('.esito').remove(); if (stretto.matches) mio.after(esito); else $('.bivio').append(esito); mio.scrollIntoView({ block: stretto.matches ? 'start' : 'nearest', behavior: calmo.matches ? 'auto' : 'smooth' });
    if (s.battuta) recita(s.battuta, null); else { S.turno++; Voce.taci(); comandi(); } annuncia([s.subito && `Subito: ${s.subito}`, dopo.length && `Più avanti: ${dopo.join(' ')}`, s.battuta?.testo].filter(Boolean).join(' '));
  }
  function chiudiScelta() { const p = passo(), id = S.scelta.id, b = Math.max(0, battute().length - 1); S.scelta = null; S.turno++; Voce.taci(); $('#tavolo').replaceChildren(...bivio(p)); S.b = b; if (battute()[b]) scrivi(battute()[b], true); comandi(); $(`[data-scelta="${id}"]`).focus({ preventScroll: true }); }
  stretto.addEventListener('change', () => { if (S.scelta) chiudiScelta(); });

  /* ---------- le schede ---------- */
  function scheda(p) {
    const f = !p.pianta && (p.figure || []).find((x) => !/^tessa/.test(x.img)), c = cap(), via = perso(c, p), salvo = !via && p.perso && S.partita && quando(c) === 'dopo';
    const righe = p.righe?.length ? el('dl', { class: 'valori' }, p.righe.map((r) => el('div', {}, el('dt', {}, r.nome), el('dd', {}, String(r.valore))))) : null, consigli = p.consigli?.length ? el('div', { class: 'consigli' }, el('h3', {}, p.genere === 'nemico' ? 'Come batterlo' : 'Consigli'), el('ul', {}, p.consigli.map((t) => el('li', {}, t)))) : null;
    if (!righe !== !consigli) (righe || consigli).classList.add('sola');
    const simboli = p.simboli && el('ul', { class: 'simboli' }, p.simboli.map((s) => el('li', {}, el('img', { src: `${IMG}aspetto/divinita/${s.id}-medaglia.webp`, alt: '' }), s.nome)));
    return el('article', { class: `scheda foglio ${p.genere}${p.pianta ? ' larga' : ''}` }, el('div', { class: 'fascia' }, icona(p.genere), el('div', {}, el('span', {}, GENERI[p.genere]), el('h2', {}, p.titolo)), (via || salvo) && el('strong', { class: 'timbro' }, via ? 'Perso' : 'Non l’hai perso')),
      el('div', { class: `dentro${f ? ' figurina' : p.pianta ? ' conpianta' : ''}`, tabindex: '0', role: 'region', 'aria-label': p.titolo }, p.pianta && piantaBattaglia(p.pianta), f && el('div', { class: 'ritratto' }, disegno(f.img)), simboli, righe, consigli));
  }
  function fine() {
    const c = cap(), l = tutteLeScelte(c), n = l.filter((s) => memoria.viste[s.id]).length, manca = c.passi.findIndex((p) => p.scelte?.some((s) => !memoria.viste[s.id])), prossimo = capitoli[S.c + 1];
    return el('div', { class: 'foglio finale' }, el('h2', {}, c.titolo), l.length > 0 && el('p', {}, n === l.length ? `Hai guardato tutte le ${n} scelte.` : `Hai guardato ${n} scelte su ${l.length}.`), el('div', { class: 'riga' }, prossimo && el('button', { type: 'button', class: 'pri', onclick: () => { S.gira = true; vai(0, { c: S.c + 1 }); } }, `Prosegui: ${prossimo.titolo}`), manca >= 0 && el('button', { type: 'button', class: prossimo ? '' : 'pri', onclick: () => vai(manca) }, 'Vai al primo bivio da finire'), haTappe(c) && el('button', { type: 'button', onclick: () => apri('partita') }, 'Confronta con la tua partita'), el('button', { type: 'button', onclick: () => apri('indice') }, 'Indice')));
  }

  /* ---------- la mappa e le piante ---------- */
  const VUOTA = Array(14).fill('.'.repeat(24)), pianta = (c) => c.passi.find((p) => p.pianta)?.pianta.celle || VUOTA;
  const quadro = (celle, sopra, che = 'aria-hidden="true"') => svg(`<svg class="piantina" viewBox="${-BORDO} ${-BORDO} ${celle[0].length + 2 * BORDO} ${celle.length + 2 * BORDO}" ${che}>${terreno(celle)}${sopra}</svg>`);
  const posto = (perCento, lungo) => (BORDO + perCento / 100 * lungo) / (lungo + 2 * BORDO) * 100;
  function mappina() {
    const c = cap(), m = c.mappa, b = $('#mappina'), celle = pianta(c), qui = passo().luogo; b.hidden = !m?.length; if (b.hidden) return;
    b.replaceChildren(quadro(celle, m.map((l) => { const x = l.x / 100 * celle[0].length, y = l.y / 100 * celle.length, io = l.id === qui; return `${io ? `<circle class="alone" cx="${x}" cy="${y}" r="1.7"/>` : ''}<circle class="punto${io ? ' qui' : ''}" cx="${x}" cy="${y}" r="${io ? 1 : 0.6}"/>`; }).join(''))); b.setAttribute('aria-label', `Apri la mappa. Sei qui: ${m.find((l) => l.id === qui)?.nome || 'fuori dalla mappa'}`);
  }

  /** Un compagno per famiglia: strade che non si toccano mai, lontane dai nemici. Restituisce [[[x, y], …], …], oppure null se non ci si riesce. */
  function strade(celle, da, a, nemici) {
    const W = celle[0].length, H = celle.length, k = (x, y) => y * W + x, fermi = new Set([...da, ...a].map((s) => k(s.x, s.y))), PASSI = [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]];
    for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) if (/[#+OFBT%~]/.test(celle[y][x]) || nemici.some((n) => Math.max(Math.abs(n.x - x), Math.abs(n.y - y)) <= 1)) fermi.add(k(x, y));
    const cerca = (p, q, prese) => { // si ferma accanto alla famiglia; in diagonale non taglia le strade già fatte
      const prima = new Map([[k(p.x, p.y), null]]), fila = [[p.x, p.y]]; for (const [x, y] of fila) { if (Math.max(Math.abs(q.x - x), Math.abs(q.y - y)) === 1) { const l = []; for (let c = [x, y]; c; c = prima.get(k(...c))) l.unshift(c); return l; } for (const [i, j] of PASSI) { const X = x + i, Y = y + j, z = k(X, Y); if (X < 0 || Y < 0 || X >= W || Y >= H || prima.has(z) || fermi.has(z) || prese.has(z) || (i && j && [k(X, y), k(x, Y)].some((d) => prese.has(d) || fermi.has(d)))) continue; prima.set(z, [x, y]); fila.push([X, Y]); } } return null; };
    let meglio = null; const prova = (liberi, mete, prese, fatte, tot) => { if (meglio && tot >= meglio.tot) return; if (!mete.length || !liberi.length) { meglio = { tot, fatte }; return; } for (const q of mete) for (const p of liberi) { const l = cerca(p, q, prese); if (l) prova(liberi.filter((x) => x !== p), mete.filter((x) => x !== q), new Set([...prese, ...l.map((c) => k(...c))]), [...fatte, l], tot + l.length); } };
    prova(da, a, new Set(), [], 0); return meglio?.fatte || null;
  }
  const SEGNI = { gruppo: ['Il tuo gruppo', '<circle r=".42"/>'], civile: ['Da portare in salvo', '<path d="M0-.5L.5 0L0 .5L-.5 0z"/>'], nemico: ['Nemico', '<path d="M0-.55L.16-.2L.52-.17L.25.1L.33.46L0 .27L-.33.46L-.25.1L-.52-.17L-.16-.2z"/>'], cosa: ['Si può usare', '<rect x="-.4" y="-.4" width=".8" height=".8" rx=".1"/>'] };
  function piantaBattaglia({ celle, segni }) {
    const tipo = (t) => segni.filter((s) => s.tipo === t), vie = strade(celle, tipo('gruppo'), tipo('civile'), tipo('nemico')) || [], DURA = 1.5;
    // il nome sta dove non copre segni, arrivi e altri nomi; se può, nemmeno le orme
    const occupa = [...segni.map((s) => [s.x, s.y]), ...vie.map((l) => l.at(-1))].map(([x, y]) => [x - 0.1, y - 0.1, x + 1.1, y + 1.1]), orme = vie.flat().map(([x, y]) => [x + 0.3, y + 0.3, x + 0.7, y + 0.7]), urta = (r, l) => l.some((o) => r[0] < o[2] && r[2] > o[0] && r[1] < o[3] && r[3] > o[1]);
    const nomi = segni.filter((s) => s.nome).map((s) => {
      const w = s.nome.length * 0.5, x = s.x + 0.5, prove = [[s.x + 1.12, s.y, 'start'], [x - w / 2, s.y + 1.12, 'middle'], [x - w / 2, s.y - 1.05, 'middle'], [s.x - w - 0.12, s.y, 'end']].map(([a, b, come]) => [a, b, a + w, b + 0.95, come]), r = prove.find((q) => !urta(q, [...occupa, ...orme])) || prove.find((q) => !urta(q, occupa)) || prove[0]; occupa.push(r);
      return `<text text-anchor="${r[4]}" x="${r[4] === 'start' ? r[0] : r[4] === 'end' ? r[2] : x}" y="${r[1] + 0.8}">${pulito(s.nome)}</text>`; }).join('');
    const segno = (s) => `<g class="segno ${s.tipo}" transform="translate(${s.x + 0.5} ${s.y + 0.5})">${SEGNI[s.tipo][1]}</g>`, corse = vie.map((l, i) => { const p = l.map(([x, y]) => [x + 0.5, y + 0.5]), t = (j) => (0.8 + i * DURA + j / Math.max(1, p.length - 1) * (DURA - 0.3)).toFixed(2); return `${p.slice(0, -1).map(([x, y], j) => `<circle class="orma" cx="${x}" cy="${y}" r=".13" style="animation-delay:${t(j)}s"/>`).join('')}<circle class="corre" r=".42" style="offset-path:path('M${p.map((q) => q.join(' ')).join('L')}');animation-delay:${t(0)}s"/>`; }).join('');
    const disegna = () => quadro(celle, segni.filter((s) => s.tipo !== 'gruppo').map(segno).join('') + tipo('gruppo').map((s) => (vie.some((l) => l[0][0] === s.x && l[0][1] === s.y) ? segno(s).replace('segno gruppo', 'segno gruppo partito') : segno(s))).join('') + corse + `<g class="nomi">${nomi}</g>`, `role="img" aria-label="Pianta: ${pulito(segni.filter((s) => s.nome).map((s) => s.nome).join(', '))}"`);
    const casa = el('div', { class: 'pianta' }, disegna()), presenti = [...new Set(segni.map((s) => s.tipo))];
    casa.append(el('p', { class: 'legenda' }, presenti.map((t) => el('span', {}, svg(`<svg viewBox="-.6 -.6 1.2 1.2" aria-hidden="true"><g class="segno ${t}">${SEGNI[t][1]}</g></svg>`), SEGNI[t][0])), vie.length > 0 && !calmo.matches && el('button', { type: 'button', onclick: () => casa.firstChild.replaceWith(disegna()) }, 'Rivedi le mosse'))); return casa;
  }

  /* ---------- le finestre ---------- */
  const finestra = $('#finestra'); let giravaPrima = false;
  function apri(quale) {
    if (quale === 'partita' && !location.protocol.startsWith('http')) return avvisa('Per vedere la tua partita avvia il gioco e apri la guida da lì. Tutto il resto funziona anche così.');
    if (!finestra.open) { giravaPrima = S.gira; if (S.gira) alterna(); } riempi(...FINESTRE[quale]()); if (!finestra.open) finestra.showModal(); if (quale === 'partita') elencoPartite();
  }
  const riempi = (titolo, corpo, stretta) => { finestra.classList.toggle('stretta', !!stretta); finestra.replaceChildren(el('div', { class: 'testa' }, el('h2', { id: 'titolo-finestra' }, titolo), el('button', { type: 'button', onclick: () => finestra.close() }, 'Chiudi')), el('div', { class: 'corpo' }, corpo)); };
  finestra.addEventListener('close', () => { if (giravaPrima && !S.gira) alterna(); giravaPrima = false; });
  finestra.addEventListener('click', (e) => { if (e.target === finestra) finestra.close(); });
  /** Va a un passo da una finestra, e se si era in riproduzione continua da lì. */
  const salta = (p, c = S.c) => { S.gira = giravaPrima; giravaPrima = false; finestra.close(); vai(p, { c }); };
  const FINESTRE = {
    indice: () => ['Indice', capitoli.flatMap((c, k) => [el('h3', {}, c.titolo), c.sottotitolo && el('p', { class: 'nota' }, c.sottotitolo), el('ol', { class: 'passi' }, c.passi.map((p, i) => { const v = perso(c, p), n = (p.scelte || []).filter((s) => memoria.viste[s.id]).length; return el('li', {}, el('button', { type: 'button', class: v ? 'perso' : visto(p) ? 'mio' : '', 'aria-current': k === S.c && i === S.p && 'step', onclick: () => salta(i, k) }, icona(genere(p)), el('b', {}, p.titolo), el('small', {}, [etichetta(p), p.scelte && `${n} di ${p.scelte.length}`, v ? 'perso' : visto(p) && 'ci sei passato'].filter(Boolean).join(' · ')))); }))])],
    mappa: () => {
      const luoghi = (cap().mappa || []).map((l, k) => { const i = cap().passi.findIndex((p) => p.luogo === l.id), qui = l.id === passo()?.luogo; return (altro) => el('button', { type: 'button', disabled: i < 0, 'aria-label': qui ? `${l.nome}, sei qui` : l.nome, onclick: () => salta(i), ...altro, class: `${altro.class || ''}${qui ? ' qui' : ''}` }, el('b', {}, altro.class ? k + 1 : `${k + 1}. `), el('span', {}, l.nome)); });
      return ['Mappa', [el('div', { class: 'mappa-grande' }, quadro(pianta(cap()), ''), luoghi.map((f, k) => { const l = cap().mappa[k]; return f({ class: 'luogo', style: `left:${posto(l.x, pianta(cap())[0].length)}%;top:${posto(l.y, pianta(cap()).length)}%` }); })), el('div', { class: 'luoghi' }, luoghi.map((f) => f({})))]];
    },
    voce: () => {
      const l = Voce.voci(), nota = l.length ? (l.some((x) => !x.localService) ? 'Le voci «via Internet» mandano il testo a chi le fornisce.' : '') : 'Questo browser non ha una voce sua: la guida si può comunque leggere.', velocita = (k) => el('select', { onchange() { memoria[k] = +this.value; ricorda(); } }, [0.75, 1, 1.25, 1.5, 1.75, 2, 2.5, 3].map((x) => el('option', { value: x, selected: x === memoria[k] }, `${String(x).replace('.', ',')}×`)));
      return ['Voce', el('div', { class: 'voce-scelte' }, spuntaVoce(), l.length > 0 && el('label', {}, 'Voce del computer', el('select', { onchange() { memoria.voce = this.value; ricorda(); } }, l.map((v) => el('option', { value: v.voiceURI, selected: v === Voce.scelta() }, v.name.replace(/^Microsoft /, '').replace(/ - .*$/, '') + (v.localService ? '' : ' (via Internet)'))))), l.length > 0 && el('label', {}, 'Velocità', velocita('velocita')), Voce.registrate && el('label', {}, 'Velocità della voce registrata', velocita('registrata')), l.length > 0 && el('div', {}, el('button', { type: 'button', onclick: () => Voce.di('', cap().passi[0].battute[0].testo) }, 'Prova la voce')), nota && el('p', { class: 'nota' }, nota)), true];
    },
    partita: () => ['La mia partita', el('p', { class: 'nota' }, 'Un momento…')],
  };
  finestra.addEventListener('close', () => { if (!S.gira) Voce.taci(); });
  const spuntaVoce = () => el('label', { class: 'spunta' }, el('input', { type: 'checkbox', checked: memoria.accesa, onchange() { memoria.accesa = this.checked; ricorda(); spiaVoce(); if (!memoria.accesa) Voce.taci(); } }), 'Leggi ad alta voce');
  const spiaVoce = () => { document.body.toggleAttribute('data-voce', memoria.accesa); if (!memoria.accesa) segnaParola(-1); $('[data-apri=voce] path').setAttribute('d', memoria.accesa ? ICONE.voce : ICONE.muta); $('[data-apri=voce]').setAttribute('aria-label', memoria.accesa ? 'Voce: accesa' : 'Voce: spenta'); };

  /* ---------- la mia partita ---------- */
  // al gioco si chiedono solo cose che leggono: `elenco` e `leggi`
  const giorno = (s) => new Date(s * 1000).toLocaleString('it-IT', { day: 'numeric', month: 'long', hour: '2-digit', minute: '2-digit' });
  async function elencoPartite() {
    let l; try { l = (await chiedi('elenco')).partite; } catch (e) { finestra.close(); return avvisa(e.message); } if (!finestra.open) return;
    riempi('La mia partita', [S.partita && resoconto(), el('h3', {}, S.partita ? 'Guarda un’altra partita' : 'Scegli un salvataggio'), el('p', { class: 'nota' }, l.length ? 'La guida segna la strada fatta, le scelte prese e ciò che si è perso. Vede l’ultimo salvataggio, non i passi fatti dopo; la partita non viene toccata.' : 'Non c’è ancora nessun salvataggio.'),
      l.map((p) => el('div', { class: 'partita' }, el('b', {}, p.nome), el('div', { class: 'riga' }, [...p.posti].sort((a, b) => b.quando - a.quando).map((q) => el('button', { type: 'button', onclick: () => leggi(p, q) }, q.titolo || 'Senza titolo', el('small', {}, `${q.posto === 'auto' ? 'Automatico' : `Posto ${q.posto}`} · ${giorno(q.quando)}`))))))].filter(Boolean));
  }
  async function leggi(p, q) {
    try { S.partita = await chiedi('leggi', { partita: p.id, posto: q.posto }); } catch (e) { return avvisa(e.message); }
    ridisegna(); await elencoPartite(); finestra.querySelector('.corpo').scrollTop = 0; finestra.querySelector('.testa button').focus();
  }
  function ridisegna() { $('[data-apri=partita]').classList.toggle('acceso', !!S.partita); vai(S.p, { b: S.b }); }
  function resoconto() {
    const c = cap(), dove = quando(c), fatti = c.passi.filter((p) => p.nodi?.length), prese = c.passi.flatMap((p, i) => (p.scelte || []).filter((s) => presa(p, s)).map((s) => [i, p, s.testo])), persi = c.passi.flatMap((p, i) => (perso(c, p) ? [[i, p, 'Perso']] : [])), g = S.partita;
    const elenco = (l, classe) => el('ul', { class: 'elenco' }, l.map(([i, p, t]) => el('li', {}, el('button', { type: 'button', onclick: () => salta(i) }, t === 'Perso' ? p.titolo : t, el('small', { class: classe }, t === 'Perso' ? 'Perso' : p.titolo)))));
    return el('div', {}, el('h3', {}, [g.nome, g.classe].filter(Boolean).join(', ')), !haTappe(c) ? el('p', { class: 'nota' }, 'In questa parte della guida non ci sono tappe da confrontare.') : dove === 'prima' ? el('p', {}, `Questa partita non è ancora arrivata a «${c.titolo}».`) : [el('p', {}, `Sei passato da ${fatti.filter(visto).length} tappe su ${fatti.length} di «${c.titolo}».`), prese.length > 0 && [el('h3', {}, 'Le tue scelte'), elenco(prese, 'bene')], el('h3', {}, 'Che cosa hai perso'), dove === 'dentro' ? el('p', { class: 'nota' }, 'Sei ancora qui: non è detto che sia perso niente.') : persi.length ? elenco(persi, 'male') : el('p', { class: 'nota' }, 'Niente.')].flat(), el('div', { class: 'riga' }, el('button', { type: 'button', onclick: () => { S.partita = null; ridisegna(); elencoPartite(); } }, 'Togli i segni dalla guida')));
  }

  /* ---------- comandi ---------- */
  $('#via').onclick = alterna; $('#avanti').onclick = avanti; $('#indietro').onclick = indietro; for (const b of document.querySelectorAll('[data-apri]')) b.onclick = () => apri(b.dataset.apri);
  addEventListener('keydown', (e) => {
    if (document.querySelector('dialog[open]') || e.ctrlKey || e.altKey || e.metaKey || !S.iniziata) return; const su = e.target.closest?.('button,input,select');
    if (e.key === ' ' && su?.tagName !== 'BUTTON') { e.preventDefault(); if (!e.repeat) alterna(); } else if (e.key === 'ArrowRight' && su?.tagName !== 'INPUT') { e.preventDefault(); avanti(); } else if (e.key === 'ArrowLeft' && su?.tagName !== 'INPUT') { e.preventDefault(); indietro(); } else if (e.key === 'Escape') { if (S.scelta) chiudiScelta(); else if (S.gira) alterna(); }
  });
  new ResizeObserver(() => { if (S.iniziata) percorso(); }).observe($('#percorso'));

  /* ---------- si comincia ---------- */
  const torna = () => { Voce.taci(); location.href = '../#launcher'; }, esci = (...testo) => APP && el('button', { type: 'button', onclick: torna }, testo); if (APP) $('nav').append(esci(svg('<svg viewBox="0 0 16 16"><path d="M8 1.5L1 8h2v6h4v-4h2v4h4V8h2z"/></svg>'), el('span', {}, globalThis.MERENVALE_SEPARATO ? 'Al gioco' : 'Launcher')));
  spiaVoce(); const avviso = $('#avviso');
  if (!capitoli.length) { avvisa('Mancano i testi della guida.'); return; }
  const c = Math.max(0, capitoli.findIndex((x) => x.id === memoria.punto?.capitolo)), p = capitoli[c].passi.findIndex((x) => x.id === memoria.punto?.passo), comincia = (i, k) => { S.iniziata = S.gira = true; document.body.dataset.iniziata = ''; avviso.close(); vai(i, { c: k }); $('#via').focus({ preventScroll: true, focusVisible: false }); };
  document.body.dataset.tipo = 'racconto'; $('#titolo').textContent = 'La campana di Merenvale'; $('#capitolo').textContent = 'Guida'; fondale(capitoli[c].passi[Math.max(0, p)].sfondo);
  avviso.append(el('img', { src: `${IMG}sagome/tessa-sorriso.avif`, alt: '' }), el('div', {}, el('h2', { id: 'titolo-avviso' }, 'La guida di Tessa'), el('p', {}, 'Qui si racconta tutto: le scelte e dove portano, i nemici, le prove, i segreti.'), el('p', {}, el('strong', {}, 'Se non hai ancora finito il primo capitolo, gioca prima.')), spuntaVoce(), el('div', { class: 'riga' }, p > 0 && el('button', { type: 'button', class: 'pri', onclick: () => comincia(p, c) }, 'Riprendi'), el('button', { type: 'button', class: p > 0 ? '' : 'pri', onclick: () => comincia(0, 0) }, p > 0 ? 'Dall’inizio' : 'Comincia'), esci('Torna al launcher'))));
  telefono.avvia({ indietro() { if (S.scelta) chiudiScelta(); else torna(); return true; }, daParte(si) { if (si && S.gira) alterna(); } });
  avviso.addEventListener('cancel', (e) => { e.preventDefault(); if (!e.isTrusted) torna(); /* il tasto indietro del telefono */ }); avviso.showModal(); avviso.querySelector('.riga button').focus();
})();
