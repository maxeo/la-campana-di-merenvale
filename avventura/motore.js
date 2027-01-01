// Motore della storia: stato della partita, vista del nodo, mosse ed epilogo. Funzioni pure, niente DOM.
// Le funzioni interne modificano solo la copia creata da mossa(); st.battaglia e st.mappe non si copiano: si sostituiscono intere.
import { PERSONAGGI, ABILITA, NOMI_CAR, ARMI, MAGIE, mod, bonusAbilita, passivo } from './schede.js';
import { MAPPE } from './mappe.js';
import * as R from './regole.js';
import { CLASSI, controlla, crea } from './creazione.js';

export const PROTAGONISTI = ['sera', 'fenwald', 'pizzik', 'kaelos'];
export const GENERE = { sera: 'f', fenwald: 'm', pizzik: 'm', kaelos: 'm' }, FORME = { m: 0, f: 1, n: 2 };
const CHIAVI = { paladina: 'paladino', chierica: 'chierico', nana: 'nano', umana: 'umano' };
/** Classe o razza come si scrivono nelle condizioni: sempre al maschile. */
export const chiave = (p, che) => p.chiavi?.[che] || CHIAVI[p[che].toLowerCase()] || p[che].toLowerCase();
const MASSIMO_GRUPPO = 8;
// Lo stile Duello dà +2 ai danni, ma regole.js non ha un campo per questo: lo si esprime come arma a sé.
ARMI.spada_lunga_duello ??= { ...ARMI.spada_lunga, dado: '1d8+2' };

/* ---------- condizioni ---------- */
const FALSI = new Set([0, false, null, '', 'no', 'nessuno', 'nessuna']);
/** Valuta l'albero di una condizione. Se `leggi` risponde undefined il valore è ignoto, e l'esito può essere undefined (serve al compilatore). */
export function valuta(e, leggi) {
  if (!e) return true;
  if (e.op === 'e' || e.op === 'o') { const ferma = e.op === 'o'; let esito = !ferma; for (const x of e.di) { const v = valuta(x, leggi); if (v === ferma) return ferma; if (v === undefined) esito = undefined; } return esito; }
  if (e.op === 'non') { const v = valuta(e.di, leggi); return v === undefined ? undefined : !v; }
  const v = leggi(e.n); if (v === undefined) return undefined;
  switch (e.op) { case '?': return !FALSI.has(v); case '=': return v === e.v; case '!=': return v !== e.v; case '>=': return v >= e.v; case '<=': return v <= e.v; case '>': return v > e.v; case '<': return v < e.v; }
  throw new Error('operatore sconosciuto: ' + e.op);
}
const tutti = (st) => [...st.gruppo, ...st.temporanei];
const scheda = (st, id) => tutti(st).find((p) => p.id === id);
const io = (st) => scheda(st, st.protagonista);
/** Valore di un nome: prima quelli speciali in sola lettura, poi le variabili. */
export function leggi(storia, st, n) {
  const k = n.indexOf('.'), a = k < 0 ? n : n.slice(0, k), b = k < 0 ? '' : n.slice(k + 1), p = io(st);
  if (!b) switch (a) {
    case 'protagonista': return st.protagonista; case 'classe': case 'razza': return chiave(p, a); case 'proprio': return st.proprio ? 1 : 0; case 'genere': return p.genere; case 'liv': return p.liv;
    case 'monete': return st.monete; case 'pozioni': return st.pozioni; case 'modo': return st.modo; case 'pf': return p.pf;
  } else switch (a) {
    case 'car': return p.car[b]; case 'bonus': return bonusAbilita(p, b); case 'passivo': return passivo(p, b);
    case 'presente': return scheda(st, b)?.pf > 0 ? 1 : 0; case 'visto': return st.percorso.lastIndexOf(b, st.percorso.length - 2) >= 0 && st.percorso.length > 1 ? 1 : 0; case 'ha': return (b.startsWith('magia_') ? p.magie.includes(b.slice(6)) : possiede(st, b)) ? 1 : 0;
  }
  return st.variabili[n] ?? storia.variabili[n]?.iniziale ?? 0;
}
const possiede = (st, id) => (id === 'pozione' ? st.pozioni > 0 : st.oggetti.includes(id));

/* ---------- testi ---------- */
const interpola = (storia, st, t) => t.replace(/\{([^{}]*)\}/g, (_, x) => {
  if (x === 'nome') return io(st).nome; if (x.startsWith('v:')) return String(leggi(storia, st, x.slice(2).trim()));
  const f = x.split('|'); return f[FORME[io(st).genere]] ?? f[0]; // la terza forma, neutra, è facoltativa
});
/** I blocchi visibili adesso. Le righe di narrazione dello stesso paragrafo si uniscono. */
function componi(storia, st, blocchi) {
  const o = []; let ultimo = null;
  for (const b of blocchi || []) {
    if (!valuta(b.se, (n) => leggi(storia, st, n))) continue; const testo = interpola(storia, st, b.testo);
    if (!b.chi && ultimo && !ultimo.chi && ultimo.p === b.p) { o.at(-1).testo += ' ' + testo; continue; }
    const mio = b.chi === 'Io'; o.push({ chi: mio ? io(st).nome : b.chi || null, umore: b.umore || null, img: mio ? (st.proprio ? io(st).ritratto : st.protagonista) : b.img || null, testo }); ultimo = b;
  }
  return o;
}

/* ---------- effetti ---------- */
const limita = (n, a, b) => Math.min(b, Math.max(a, n));
function assegna(storia, st, n, v) { const d = storia.variabili[n]; st.variabili[n] = d?.max !== undefined ? limita(v, d.min, d.max) : v; }
/** Scrive una variabile automatica adattandola ai valori dichiarati nella bibbia. */
function automatica(storia, st, n, v) {
  const d = storia.variabili[n]; if (!d?.valori || d.valori.includes(v)) return assegna(storia, st, n, d?.max !== undefined && typeof v !== 'number' ? (FALSI.has(v) ? 0 : 1) : v);
  if (v === st.protagonista && d.valori.includes('io')) return assegna(storia, st, n, 'io'); assegna(storia, st, n, d.valori.find((x) => FALSI.has(x) === FALSI.has(v)) ?? d.iniziale);
}
function applica(storia, st, effetti) {
  for (const e of effetti || []) {
    if (!valuta(e.se, (n) => leggi(storia, st, n))) continue;
    switch (e.t) {
      case 'poni': assegna(storia, st, e.n, e.v); break;
      case 'somma': assegna(storia, st, e.n, leggi(storia, st, e.n) + e.d); break;
      case 'monete': case 'pozioni': st[e.t] = Math.max(0, e.v ?? st[e.t] + e.d); break;
      case 'oggetto': if (e.id === 'pozione') st.pozioni = Math.max(0, st.pozioni + e.d); else if (e.d < 0) st.oggetti = st.oggetti.filter((o) => o !== e.id); else if (!st.oggetti.includes(e.id)) { st.oggetti.push(e.id); st.eventi.push({ t: 'oggetto', id: e.id }); } break;
      case 'pf': for (const p of e.di === 'tutti' ? tutti(st) : [scheda(st, e.di || st.protagonista)]) if (p) p.pf = limita(p.pf + e.d, 1, p.pfMax); break; // fuori dalla battaglia non si muore
      case 'mani': { const p = scheda(st, e.di || st.protagonista); if (p?.pieno.ris.mani) p.ris.mani = limita(p.ris.mani + e.d, 0, p.pieno.ris.mani); break; }
      case 'riposo': riposa(st, e.tipo); break;
      case 'entra': entra(st, e.id, e.temporaneo); break;
      case 'esce': { const id = sostituto(st, e.id); if (id !== st.protagonista) { st.gruppo = st.gruppo.filter((p) => p.id !== id); st.temporanei = st.temporanei.filter((p) => p.id !== id); } break; }
      case 'diario': if (!st.diario.includes(e.id)) { st.diario.push(e.id); st.eventi.push({ t: 'diario', id: e.id }); } break;
      case 'guida': if (st.guida === 'no') { st.guida = 'auto'; st.tutorial = 'da_fare'; } break;
      default: throw new Error('effetto sconosciuto: ' + e.t);
    }
  }
}
/** Un protagonista chierico viaggia con Renzo al posto di Hilde; un guerriero con Hilde al posto di Renzo. */
const sostituto = (st, id) => { const c = st.proprio && chiave(io(st), 'classe'); return id === 'hilde' && c === 'chierico' ? 'renzo' : id === 'renzo' && c === 'guerriero' ? 'hilde' : id; };
/** Scheda pronta a giocare: `pieno` ricorda slot e risorse da ridare coi riposi. */
const recluta = (p) => ({ ...p, pieno: { slot: { ...p.slot }, ris: { ...p.ris } } });
function entra(st, id0, temporaneo) {
  const id = sostituto(st, id0);
  if (scheda(st, id) || tutti(st).length >= MASSIMO_GRUPPO || (st.modo === 'senza_ritorno' && !FALSI.has(st.variabili['caduto.' + id] ?? 0))) return;
  const p = recluta(PERSONAGGI[id]()); if (io(st)?.liv >= 2) sali(p, null); (temporaneo ? st.temporanei : st.gruppo).push(p);
}

/* ---------- riposi e livello 2 ---------- */
function riposa(st, tipo) {
  const cure = [];
  for (const p of tutti(st)) {
    const M = structuredClone(p.pieno), prima = p.pf; p.dvUsati ??= 0;
    if (tipo === 'lungo') { p.pf = p.pfMax; p.slot = M.slot; p.ris = M.ris; p.dvUsati = Math.max(0, p.dvUsati - Math.max(1, Math.floor(p.liv / 2))); if (p.tradizione === 'divinazione') p.portento = dadiPortento(st); }
    else {
      while (p.pf < p.pfMax && p.dvUsati < p.liv) { p.dvUsati++; p.pf = Math.min(p.pfMax, p.pf + Math.max(0, R.dado(st.rng, p.dv) + mod(p.car.cos))); }
      for (const k of ['vento', 'furia', 'impeto']) if (M.ris[k]) p.ris[k] = M.ris[k];
      if (p.ris.recupero && p.slot[1] < M.slot[1]) { p.ris.recupero = 0; p.slot[1]++; }
    }
    if (p.pf > prima) cure.push({ id: p.id, n: p.pf - prima });
  }
  st.eventi.push({ t: 'riposo', tipo, cure });
}
const dadiPortento = (st) => [R.dado(st.rng, 20), R.dado(st.rng, 20)];
/** Punti ferita di un livello: media del dado vita + Costituzione, più 1 per chi ha la robustezza nanica. */
const crescita = (p) => Math.max(1, p.dv / 2 + 1 + mod(p.car.cos)) + (chiave(p, 'razza') === 'nano' ? 1 : 0);
const SCELTE = {
  paladino: [{ id: 'difesa', nome: 'Stile Difesa', testo: 'Finché porti l’armatura hai +1 alla Classe Armatura.' }, { id: 'duello', nome: 'Stile Duello', testo: 'Con un’arma da mischia in una sola mano fai 2 danni in più.' }],
  mago: [{ id: 'invocazione', nome: 'Tradizione dell’Invocazione', testo: 'Plasmare incantesimi: quando lanci un’invocazione ad area, due compagni presi in mezzo non subiscono niente.' }, { id: 'divinazione', nome: 'Tradizione della Divinazione', testo: 'Portento: tiri due d20 e li tieni da parte. Quando una prova tua o di un compagno sta per fallire, uno dei due prende il posto del dado, se basta a riuscire.' }],
};
const NOVITA = {
  paladino: ['Punizione divina: quando colpisci in mischia puoi spendere uno slot per 2d8 danni radiosi in più, 3d8 contro i non morti.', 'Due slot di primo livello.', 'Imposizione delle mani: 10 punti al giorno.'],
  mago: ['Un terzo slot di primo livello.'],
  ladro: ['Azione scaltra: ti disimpegni, ti nascondi o scatti con un’azione bonus.'],
  chierico: ['Un terzo slot di primo livello.'],
  guerriero: ['Azione impetuosa: una volta per riposo, un’azione in più nello stesso turno.'],
  warlock: [], // le novità del warlock stanno in Rust
};
const scelteDi = (p) => SCELTE[chiave(p, 'classe')] || [];
/** Porta una scheda al livello 2. I compagni prendono la prima scelta della loro classe. */
function sali(p, scelta, st) {
  const c = chiave(p, 'classe'), s = scelta || SCELTE[c]?.[0].id, n = crescita(p); p.liv = 2; p.pfMax += n; p.pf += n; p.tratti = [...p.tratti, ...NOVITA[c]];
  if (c === 'paladino') { p.slot = { 1: 2 }; p.pieno.slot = { 1: 2 }; p.punizione = true; p.ris.mani += 5; p.pieno.ris.mani += 5; p.stileCombattimento = s; if (s === 'difesa') p.ca++; else p.armi = p.armi.map((a) => (a === 'spada_lunga' ? 'spada_lunga_duello' : a)); }
  if (c === 'mago' || c === 'chierico') { p.slot[1]++; p.pieno.slot[1]++; }
  if (c === 'mago') { p.tradizione = s; if (s === 'divinazione' && st) p.portento = dadiPortento(st); }
  if (c === 'ladro') p.azioneScaltra = true;
  if (c === 'guerriero') { p.ris.impeto = 1; p.pieno.ris.impeto = 1; }
  const x = SCELTE[c]?.find((y) => y.id === s); if (x) p.tratti.push(`${x.nome}: ${x.testo}`);
}
function passaLivello(st, scelta) { for (const p of tutti(st)) if (p.liv < 2) sali(p, p.id === st.protagonista ? scelta : null, st); st.eventi.push({ t: 'livello', liv: 2, scelta: scelta || null }); }

/* ---------- nodi ---------- */
const nodoDi = (storia, st) => { const n = storia.nodi[st.nodo]; if (!n) throw new Error(`il nodo «${st.nodo}» non esiste in questa versione della storia`); return n; };
const vero = (storia, st, e) => valuta(e, (n) => leggi(storia, st, n));
const passaggio = (storia, st, n) => n.passaggi.find((p) => vero(storia, st, p.se)) || null;
/** Il blocco speciale ancora da mostrare, o null. */
function speciale(storia, st, n) { const s = n.speciale; return s && vero(storia, st, s.se) && !(s.t === 'livello' && io(st).liv >= s.liv) ? s : null; }
/** Chi spende i punti di Imposizione delle mani: il protagonista, oppure il compagno indicato, se c’è e sa farlo. */
const chiPaga = (st, c) => { const p = c.di === st.protagonista ? null : scheda(st, c.di || st.protagonista); return p?.pf > 0 && p.pieno.ris.mani ? p : null; };
const offerte = (storia, st, n) => n.opzioni.map((o, i) => ({ o, i })).filter(({ o, i }) => !st.usate[st.nodo]?.includes(i) && vero(storia, st, o.se) && (o.costo?.cosa !== 'mani' || chiPaga(st, o.costo)) && (!o.prova?.di || (o.prova.di !== st.protagonista && scheda(st, o.prova.di)?.pf > 0)));
function mancanza(storia, st, c) {
  if (!c) return null;
  if (c.cosa === 'monete') return st.monete >= c.n ? null : 'Non hai abbastanza monete.';
  if (c.cosa === 'mani') { return chiPaga(st, c)?.ris.mani >= c.n ? null : 'Non bastano i punti di Imposizione delle mani.'; }
  if (c.cosa === 'pozione') return st.pozioni >= c.n ? null : 'Non avete pozioni.';
  return possiede(st, c.cosa) ? null : `Ti serve: ${storia.oggetti[c.cosa].nome}.`;
}
const testoCosto = (storia, c) => !c ? null : c.cosa === 'monete' ? (c.n === 1 ? '1 moneta' : c.n + ' monete') : c.cosa === 'mani' ? c.n + ' punti di Imposizione delle mani' + (c.di ? ' di ' + PERSONAGGI[c.di]().nome : '') : c.cosa === 'pozione' ? (c.n === 1 ? '1 pozione' : c.n + ' pozioni') : storia.oggetti[c.cosa].nome;
function datiProva(st, p) {
  const s = scheda(st, p.di || st.protagonista), pura = NOMI_CAR[p.abilita], bonus = pura ? mod(s.car[p.abilita]) : bonusAbilita(s, p.abilita), x = limita((21 + bonus - p.cd) / 20, 0, 1), v = p.vantaggio || 0;
  return { abilita: p.abilita, nome: pura || ABILITA[p.abilita][0], cd: p.cd, bonus, chi: s.id, vantaggio: v, probabilita: Math.round(100 * (v > 0 ? 1 - (1 - x) ** 2 : v < 0 ? x * x : x)) };
}
function ricorda(storia, st, evento) {
  if (st.visioni.some((v) => v.evento === evento)) return; const d = storia.visioni[evento];
  const prompt = d.prompt.replace(/\{([^{}]*)\}/g, (_, f) => storia.frasi[f].find((r) => vero(storia, st, r.se)).testo);
  st.visioni.push({ evento, prompt, riserva: d.riserva }); st.eventi.push({ t: 'visione', evento });
}
/** Entra in un nodo; attraversa da solo quelli senza niente da mostrare. */
function vai(storia, st, id) {
  for (let giri = 0; giri < 100; giri++) {
    st.nodo = id; const n = nodoDi(storia, st); st.percorso.push(id); st.risposta = null; st.dopo = null; st.confronto = null;
    applica(storia, st, n.effetti); if (n.evento) ricorda(storia, st, n.evento);
    if (n.fine) { st.finita = true; return; }
    const s = speciale(storia, st, n); if (s?.t === 'visione') ricorda(storia, st, s.evento);
    if (s?.t === 'visione' || s?.t === 'livello' || componi(storia, st, n.blocchi).length || (!s && offerte(storia, st, n).length)) return;
    if (s) return avvia(storia, st, s);
    const p = passaggio(storia, st, n); if (!p) return; applica(storia, st, p.effetti); id = p.a;
  }
  throw new Error('giro senza fine di nodi vuoti da ' + id);
}
function avvia(storia, st, s) {
  if (s.t === 'confronto') { const c = storia.confronti[s.id]; st.confronto = { id: s.id, i: 0, pazienza: c.pazienza, sbloccate: [], sbagli: 0 }; sblocca(storia, st); st.confronto.i = Math.max(0, c.dichiarazioni.findIndex((d) => st.confronto.sbloccate.includes(d.id))); return; }
  const def = MAPPE[s.id], vecchia = st.mappe[s.id], opz = { auto: (id) => id !== st.protagonista && comandoAuto(st, id), pozioni: st.pozioni };
  const b = vecchia ? R.rientra(vecchia, def, tutti(st), { ...st.rng }, opz) : R.nuovaBattaglia(def, tutti(st), { ...st.rng }, opz);
  st.battaglia = b; st.rng = { ...b.rng }; st.eventi.push({ t: 'battaglia', id: s.id }, ...b.ev);
}
function prosegui(storia, st) { const p = passaggio(storia, st, nodoDi(storia, st)); if (!p) return 'Da qui non si prosegue.'; applica(storia, st, p.effetti); vai(storia, st, p.a); }
function scegli(storia, st, i) {
  const n = nodoDi(storia, st); if (speciale(storia, st, n)) return 'Adesso non c’è niente da scegliere.';
  const o = offerte(storia, st, n).find((x) => x.i === i)?.o; if (!o) return 'Questa scelta non c’è.'; const chiusa = mancanza(storia, st, o.costo); if (chiusa) return chiusa;
  if (o.costo) applica(storia, st, [o.costo.cosa === 'monete' ? { t: 'monete', d: -o.costo.n } : o.costo.cosa === 'mani' ? { t: 'mani', d: -o.costo.n, di: o.costo.di } : { t: 'oggetto', id: o.costo.cosa, d: -o.costo.n }]);
  let a = o.a; if (o.prova) a = tira(st, o.prova) ? o.a : o.no;
  if (a === 'resta' || n.una) (st.usate[st.nodo] ??= []).push(i);
  applica(storia, st, o.effetti); rispondi(storia, st, o.risposta, a === 'resta' ? null : a);
}
/** Mostra una risposta e poi va a destinazione (null: si resta). */
function rispondi(storia, st, blocchi, a) { const r = componi(storia, st, blocchi); st.risposta = r.length ? r : null; if (!a) return; if (r.length) st.dopo = a; else vai(storia, st, a); }
function tira(st, p) {
  const { probabilita, ...d } = datiProva(st, p), r = R.d20(st.rng, d.vantaggio), e = { t: 'prova', ...d, dadi: r.v, n: r.n, tot: r.n + d.bonus, successo: r.n + d.bonus >= d.cd };
  if (!e.successo) for (const m of tutti(st)) { const k = (m.portento || []).filter((x) => x + d.bonus >= d.cd).sort((x, y) => x - y)[0]; if (k) { m.portento.splice(m.portento.indexOf(k), 1); Object.assign(e, { portento: k, n: k, tot: k + d.bonus, successo: true }); break; } }
  st.eventi.push(e); return e.successo;
}

/* ---------- confronto ---------- */
function sblocca(storia, st) { const c = st.confronto; for (const d of storia.confronti[c.id].dichiarazioni) if (!c.sbloccate.includes(d.id) && vero(storia, st, d.se)) c.sbloccate.push(d.id); }
function contesta(storia, st, m) {
  const c = st.confronto, C = storia.confronti[c.id], D = C.dichiarazioni, d = D[c.i], salta = (v) => { for (let i = c.i + v; i >= 0 && i < D.length; i += v) if (c.sbloccate.includes(D[i].id)) { c.i = i; return true; } return false; };
  switch (m.t) {
    case 'scorri': if (m.d !== 1 && m.d !== -1) return 'Mossa sconosciuta.'; if (!salta(m.d)) return m.d > 0 ? 'È l’ultima dichiarazione.' : 'È la prima dichiarazione.'; st.risposta = null; return;
    case 'incalza': if (!d.incalza) return 'Non c’è altro da chiedere su questo.'; applica(storia, st, d.incalza.effetti); sblocca(storia, st); rispondi(storia, st, d.incalza.blocchi, null); return;
    case 'rinuncia': vai(storia, st, C.rinuncia); return;
    case 'oppone': {
      if (!possiede(st, m.oggetto)) return 'Non hai questa prova.'; const o = d.oppone;
      if (o?.oggetto === m.oggetto) { applica(storia, st, o.effetti); sblocca(storia, st); st.eventi.push({ t: 'opposta', ok: true, oggetto: m.oggetto }); if (o.a === 'avanti') salta(1); rispondi(storia, st, o.blocchi, o.a === 'vinto' ? C.vinto : null); return; }
      c.pazienza--; st.eventi.push({ t: 'opposta', ok: false, oggetto: m.oggetto, pazienza: c.pazienza }); rispondi(storia, st, C.sbaglio.length ? [C.sbaglio[c.sbagli++ % C.sbaglio.length]] : [{ chi: null, testo: 'Non c’entra niente, e si vede.' }], c.pazienza <= 0 ? C.rinuncia : null); return;
    }
  }
  return 'Adesso non si può.';
}

/* ---------- battaglia ---------- */
const comandoAuto = (st, id) => st.guida === 'no' || (st.guidaPerId[id] ?? st.guida) !== 'manuale';
/** Vero se tocca a chi gioca da solo, o a chi non può agire. */
const daSolo = (b) => { const u = R.attivo(b); return !!u && !b.esito && (u.lato !== 'g' || !!u.auto || u.pf <= 0 || !!u.cond.dorme); };
/** Ciò che regole.js dà per scontato e che un'azione scritta male potrebbe rompere. */
function difetto(b, az) {
  if (!az || typeof az.t !== 'string') return 'Azione sconosciuta.'; const lotta = b.fase === 'battaglia', u = lotta ? R.attivo(b) : az.di ? R.trova(b, az.di) : b.unita.find((v) => v.lato === 'g' && !v.auto);
  if (!u || u.lato !== 'g' || u.auto) return 'Questo personaggio gioca da solo.'; if (!lotta && u.pf <= 0) return 'Non può agire.';
  for (const k of ['x', 'y']) if (az[k] !== undefined && (!Number.isInteger(az[k]) || az[k] < 0 || az[k] >= (k === 'x' ? b.w : b.h))) return 'Punto fuori dalla mappa.';
  if (az.n !== undefined && !(Number.isInteger(az.n) && az.n > 0)) return 'Quantità non valida.';
  return '';
}
function esegui(b, az) {
  const u = R.attivo(b);
  if (u && az.t === 'scatto' && u.azioneScaltra && u.az.bonus > 0) return R.agisci({ ...b, unita: b.unita.map((v) => (v === u ? { ...v, az: { ...v.az, azione: v.az.azione + 1, bonus: v.az.bonus - 1 } } : v)) }, az);
  if (u && az.t === 'magia' && u.tradizione === 'invocazione' && ['onda_tonante', 'palla_fuoco'].includes(az.id) && u.magie.includes(az.id)) return plasma(b, u, az);
  return R.agisci(b, az);
}
/** Plasmare incantesimi: per la durata del lancio i compagni protetti non sono sulla mappa. */
function plasma(b, u, az) {
  const m = MAGIE[az.id], p = az.a ? R.trova(b, az.a) : az.x !== undefined && az.y !== undefined ? az : null, s = R.slotPer(u, m.liv); if (!p || !s) return R.agisci(b, az);
  const dentro = new Set(R.area(b, u, m, p).map((q) => q.join())), salvi = b.unita.filter((v) => v.lato === 'g' && v.pf > 0 && !v.via && !(m.forma === 'cubo' && v === u) && dentro.has(v.x + ',' + v.y)).sort((a, c) => a.pf - c.pf).slice(0, 1 + s).map((v) => v.id);
  if (!salvi.length) return R.agisci(b, az); const c = R.agisci({ ...b, unita: b.unita.map((v) => (salvi.includes(v.id) ? { ...v, via: true } : v)) }, az); if (c.errore) return { ...b, ev: [], errore: c.errore };
  const calma = b.fase === 'battaglia' && c.fase === 'esplora'; // la fine dello scontro ha saltato chi non era sulla mappa
  for (const v of c.unita) if (salvi.includes(v.id)) { delete v.via; if (calma) { v.cond = v.cond.armata ? { armata: true } : {}; delete v.az; } }
  for (const e of c.ev) if (e.t === 'muovi') { const v = R.trova(c, e.id); while (e.via.length > 1 && c.unita.some((q) => salvi.includes(q.id) && q.x === v.x && q.y === v.y)) { e.via.pop(); [v.x, v.y] = e.via.at(-1); } } // chi è spinto si ferma prima dei protetti
  const t = `L’incantesimo gira intorno a ${salvi.map((i) => R.trova(c, i).nome).join(' e ')}.`; c.log.push(t); c.ev.push({ t: 'testo', testo: t }); return R.aggiornaVista(c);
}
const RIGHE_REGISTRO = 300;
const eroe = (u) => u.lato === 'g' && !u.tipo; // alleati ed evocazioni hanno un tipo di creatura: non tornano nel gruppo
/** az null: gioca chi è in automatico; con blocco, tutto il branco di fila. */
function combatti(st, az, blocco) {
  const auto = az === null; let b = { ...st.battaglia, rng: { ...st.rng } }, q; if (b.esito) return 'La battaglia è finita.';
  if (auto) {
    if (!daSolo(b)) return 'Adesso tocca a te.';
    const u = R.attivo(b); q = blocco && (u.lato !== 'g' || u.auto) ? R.automaticoGruppo(b) : R.agisci(b, R.decidi(b)); if (q.errore) q = R.agisci(b, { t: 'fine' });
  } else { if (daSolo(b)) return 'Adesso gioca da solo.'; const e = difetto(b, az); if (e) return e; q = esegui(b, az); }
  if (q.errore) return q.errore;
  if (st.modo === 'senza_ritorno') { if (R.trova(q, st.protagonista).morto) q.esito = 'persa'; }
  else if (q.fase === 'esplora') for (const u of q.unita) if (eroe(u) && u.morto) { Object.assign(u, { morto: false, morte: null, stabile: false, pf: 1, caduto: true }); R.aggiornaVista(q); } // in modo normale nessuno resta a terra
  stallo(q, st.protagonista); const tolte = q.tolte || 0, troppe = q.log.length - RIGHE_REGISTRO; if (troppe > 0) { q.log = q.log.slice(troppe); q.logTolte = (q.logTolte || 0) + troppe + tolte; }
  st.battaglia = q; st.rng = { ...q.rng }; st.eventi = q.ev;
}
/** Con il protagonista a terra, se per dieci round nessuno si muove e nessuno si fa male, lo scontro finisce lì: altrimenti la partita resterebbe bloccata. */
function stallo(b, id) {
  if (b.fase !== 'battaglia' || b.esito || R.trova(b, id).pf > 0) { delete b.stallo; return; } const firma = b.unita.map((u) => [u.x, u.y, u.pf, u.via ? 1 : 0, u.morte?.ok, u.morte?.no].join()).join(';');
  if (b.stallo?.firma !== firma) b.stallo = { firma, round: b.round }; else if (b.round - b.stallo.round >= 10) { b.esito = 'persa'; const t = 'Nessuno si muove più. Dopo un po’ qualcuno viene a cercarvi.'; b.log.push(t); b.ev.push({ t: 'testo', testo: t }); }
}
function chiudi(storia, st) {
  const b = st.battaglia, def = MAPPE[b.id]; if (!b.esito) return 'La battaglia non è finita.';
  for (const u of b.unita) if (eroe(u)) {
    const p = scheda(st, u.id); if (!p) continue; p.slot = structuredClone(u.slot); p.ris = structuredClone(u.ris); p.pf = u.pf > 0 ? u.pf : 1;
    if ((u.morto || u.caduto) && u.id !== st.protagonista) automatica(storia, st, 'caduto.' + u.id, 1);
    if (u.morto && st.modo === 'senza_ritorno') { if (u.id === st.protagonista) { p.pf = 0; st.morte = st.finita = true; } else { st.gruppo = st.gruppo.filter((x) => x !== p); st.temporanei = st.temporanei.filter((x) => x !== p); } }
  }
  st.pozioni = b.pozioni || 0; const { salve = 0, ferite = 0, chi = {}, ...segni } = b.segni;
  if (def.civili) { automatica(storia, st, 'salve', salve); automatica(storia, st, 'ferite', ferite); for (const c of def.civili) automatica(storia, st, 'salvata.' + c.id, chi[c.id] || 'no'); }
  for (const k in segni) automatica(storia, st, 'segno.' + k, 1);
  if (b.esplorazione && b.esito !== 'persa') st.mappe = { ...st.mappe, [b.id]: { ...b, ev: [] } };
  for (const k in st.guidaPerId) if (!PERSONAGGI[k]) delete st.guidaPerId[k]; // le scelte sugli alleati finiscono con loro
  st.battaglia = null; st.eventi.push({ t: 'fine_battaglia', esito: b.esito }); if (st.morte) { st.eventi.push({ t: 'morte' }); return; }
  vai(storia, st, nodoDi(storia, st).speciale.esiti[b.esito]);
}

/* ---------- partita ---------- */
/** proprio: le scelte di creazione.js, oppure null per giocare un personaggio pronto. */
export function nuovaPartita(storia, { protagonista, modo = 'normale', seme = 1, id = '', proprio = null }) {
  if (!PROTAGONISTI.includes(protagonista)) throw new Error('Protagonista sconosciuto: ' + protagonista); if (!['normale', 'senza_ritorno'].includes(modo)) throw new Error('Modo sconosciuto: ' + modo);
  if (proprio) { const e = controlla(proprio); if (e.length) throw new Error(e.join(' ')); if (CLASSI[proprio.classe].ruolo !== protagonista) throw new Error(`La classe ${proprio.classe} non ha il ruolo «${protagonista}».`); }
  const eroe = recluta(proprio ? crea(proprio) : { ...PERSONAGGI[protagonista](), genere: GENERE[protagonista] });
  const st = { v: 1, storia: storia.versione, id, passi: 0, protagonista, proprio: !!proprio, modo, seme, rng: { s: seme | 0 }, nodo: null, percorso: [], variabili: {}, oggetti: [], monete: 0, pozioni: 0, gruppo: [eroe], temporanei: [], guida: 'no', guidaPerId: {}, tutorial: null, diario: [], risposta: null, dopo: null, usate: {}, battaglia: null, confronto: null, mappe: {}, visioni: [], finita: false, morte: false, eventi: [] };
  for (const n in storia.variabili) st.variabili[n] = storia.variabili[n].iniziale;
  vai(storia, st, storia.inizio[protagonista]); return st;
}
/** Adatta un salvataggio alla storia di adesso; si chiama al caricamento. Non tocca st e non ripete gli effetti dei nodi. avviso è null se non è cambiato niente. */
export function allinea(storia, st0) {
  if (st0.storia === storia.versione) return { st: st0, avviso: null };
  const st = structuredClone(st0), detto = ['La storia è stata aggiornata dopo questo salvataggio.']; st.storia = storia.versione; st.eventi = []; delete st.errore;
  // Quelle scritte dal motore restano anche se la bibbia non le dichiara: dicono, per esempio, chi è caduto.
  for (const n in st.variabili) if (!storia.variabili[n] && !/^(salve|ferite)$|^(salvata|segno|caduto)\./.test(n)) delete st.variabili[n];
  for (const [n, d] of Object.entries(storia.variabili)) { const v = st.variabili[n]; if (d.valori ? !d.valori.includes(v) : typeof v !== 'number') st.variabili[n] = d.iniziale; else if (!d.valori) st.variabili[n] = limita(v, d.min, d.max); }
  const persi = st.oggetti.filter((o) => !storia.oggetti[o]); if (persi.length) { st.oggetti = st.oggetti.filter((o) => storia.oggetti[o]); detto.push('Qualche oggetto non esiste più.'); } st.diario = st.diario.filter((d) => storia.diario[d]);
  const daCapo = () => { st.battaglia = st.confronto = st.risposta = st.dopo = null; };
  if (!storia.nodi[st.nodo]) { while (st.percorso.length && !storia.nodi[st.percorso.at(-1)]) st.percorso.pop(); if (!st.percorso.length) st.percorso.push(storia.inizio[st.protagonista]); st.nodo = st.percorso.at(-1); daCapo(); detto.push('La scena in cui eri non esiste più: riparti dall’ultima che c’è ancora.'); }
  const n = storia.nodi[st.nodo], s = n.speciale; delete st.usate[st.nodo];
  if (st.battaglia && !(MAPPE[st.battaglia.id] && s?.t === 'battaglia' && s.id === st.battaglia.id)) { daCapo(); detto.push('Lo scontro in corso non esiste più: la scena ricomincia, con le forze di prima.'); }
  if (st.confronto) {
    const c = st.confronto, D = storia.confronti[c.id]?.dichiarazioni;
    if (!D || s?.t !== 'confronto' || s.id !== c.id) { daCapo(); detto.push('Il confronto in corso non esiste più: la scena ricomincia.'); }
    else { c.sbloccate = c.sbloccate.filter((id) => D.some((d) => d.id === id)); sblocca(storia, st); if (!c.sbloccate.includes(D[c.i]?.id)) c.i = Math.max(0, D.findIndex((d) => c.sbloccate.includes(d.id))); }
  }
  if (st.dopo && !storia.nodi[st.dopo]) { if (st.confronto) st.dopo = storia.confronti[st.confronto.id].rinuncia; else { st.risposta = st.dopo = null; detto.push('La strada che avevi preso non esiste più: scegli di nuovo.'); } }
  st.finita = st.morte || !!n.fine; return { st, avviso: detto.join(' ') };
}
/** Una mossa: restituisce lo stato nuovo, oppure lo stesso stato con `errore`. */
export function mossa(storia, st, m) {
  const { battaglia, mappe, eventi, errore, ...resto } = st, q = { ...structuredClone(resto), battaglia, mappe, eventi: [] }; let e;
  try { e = muovi(storia, q, m); } catch (x) { e = 'Errore interno: ' + x.message; }
  if (e) return { ...st, eventi: [], errore: e }; q.passi++; return q;
}
function muovi(storia, st, m) {
  if (!m || typeof m.t !== 'string') return 'Mossa sconosciuta.'; if (st.finita) return 'La partita è finita.';
  if (m.t === 'tutorial_fatto') { if (st.tutorial !== 'da_fare') return 'Non c’è nessuna spiegazione da chiudere.'; st.tutorial = 'fatto'; return; }
  if (m.t === 'guida') {
    if (st.guida === 'no') return 'Per ora i compagni fanno da soli.'; if (!['auto', 'manuale'].includes(m.come)) return 'Scelta sconosciuta.';
    const alleati = (st.battaglia?.unita || []).filter((u) => u.lato === 'g' && u.id !== st.protagonista);
    if (m.branca !== undefined) { const l = alleati.filter((u) => u.branca === m.branca); if (!l.length) return 'Questo branco non c’è.'; for (const u of l) st.guidaPerId[u.id] = m.come; }
    else if (m.id !== undefined) { if (m.id === st.protagonista || !(scheda(st, m.id) || alleati.some((u) => u.id === m.id))) return 'Non è un compagno.'; st.guidaPerId[m.id] = m.come; }
    else { st.guida = m.come; st.guidaPerId = {}; }
    if (st.battaglia) st.battaglia = { ...st.battaglia, ev: [], unita: st.battaglia.unita.map((u) => (u.lato === 'g' && u.id !== st.protagonista ? { ...u, auto: comandoAuto(st, u.id) } : u)) }; return;
  }
  if (st.battaglia) switch (m.t) { case 'battaglia': return combatti(st, m.az ?? {}); case 'automatico': return combatti(st, null, m.blocco === true); case 'chiudi_battaglia': return chiudi(storia, st); default: return 'C’è una battaglia in corso.'; }
  if (st.dopo) { if (m.t !== 'continua') return 'Prima finisci di ascoltare.'; vai(storia, st, st.dopo); return; }
  if (st.confronto) return contesta(storia, st, m);
  const s = speciale(storia, st, nodoDi(storia, st)), scelte = s?.t === 'livello' ? scelteDi(io(st)) : [];
  if (m.t === 'scegli') return scegli(storia, st, m.i);
  if (s?.t === 'livello' && (m.t === 'livello' || m.t === 'continua')) { if (!scelte.length && m.scelta != null) return 'La tua classe qui non prevede scelte.'; const x = scelte.find((c) => c.id === m.scelta); if (scelte.length && !x) return 'Scegli come crescere.'; passaLivello(st, x?.id); return prosegui(storia, st); }
  if (m.t === 'continua') { if (s && s.t !== 'visione') { avvia(storia, st, s); return; } return prosegui(storia, st); }
  return 'Adesso non si può.';
}

/* ---------- ciò che la pagina mostra ---------- */
export function vista(storia, st) {
  const n = nodoDi(storia, st), prima = (k) => { for (let i = st.percorso.length - 1; i >= 0; i--) { const v = storia.nodi[st.percorso[i]]?.[k]; if (v) return v; } return null; }, luogo = prima('luogo');
  const cosa = (id) => ({ id, ...storia.oggetti[id] });
  const v = { tipo: 'scena', nodo: st.nodo, titolo: n.titolo || storia.luoghi[luogo] || '', luogo, blocchi: [], opzioni: [], continua: false, gruppo: tutti(st), oggetti: st.oggetti.map(cosa), monete: st.monete, pozioni: st.pozioni, diario: st.diario.map((id) => ({ id, testo: interpola(storia, st, storia.diario[id]) })) };
  if (st.finita) return { ...v, tipo: 'fine', morte: st.morte, blocchi: st.morte ? [] : componi(storia, st, n.blocchi), epilogo: epilogo(storia, st) };
  if (st.battaglia) { const b = st.battaglia, d = MAPPE[b.id]; return { ...v, tipo: 'battaglia', titolo: d.titolo, luogo: d.sfondo, battaglia: { id: b.id, esito: b.esito, turno: R.attivo(b)?.id || null, automatico: daSolo(b) } }; }
  const c = st.confronto, C = c && storia.confronti[c.id]; if (C?.luogo) v.luogo = C.luogo;
  if (st.dopo) return { ...v, blocchi: st.risposta, continua: true };
  if (c) {
    const visibili = C.dichiarazioni.filter((d) => c.sbloccate.includes(d.id)), d = C.dichiarazioni[c.i], [b] = componi(storia, st, [{ ...d.battuta, se: null }]);
    return { ...v, tipo: 'confronto', blocchi: st.risposta || [], confronto: { i: visibili.indexOf(d), tot: visibili.length, chi: b.chi, umore: b.umore, img: b.img, testo: b.testo, pazienza: c.pazienza, pazienzaMax: C.pazienza, incalza: !!d.incalza, prove: v.oggetti } };
  }
  const s = speciale(storia, st, n); v.blocchi = st.risposta || componi(storia, st, n.blocchi);
  if (s?.t === 'visione') return { ...v, tipo: 'visione', continua: true, visione: { evento: s.evento, riserva: storia.visioni[s.evento].riserva } };
  if (s?.t === 'livello') { const scelte = scelteDi(io(st)); return { ...v, tipo: 'livello', continua: !scelte.length, livello: { chi: st.protagonista, liv: s.liv, novita: [`${crescita(io(st))} punti ferita in più.`, ...NOVITA[chiave(io(st), 'classe')]], scelte } }; }
  if (s) return { ...v, continua: true };
  v.opzioni = offerte(storia, st, n).map(({ o, i }) => ({ i, testo: interpola(storia, st, o.testo), prova: o.prova ? datiProva(st, o.prova) : null, costo: testoCosto(storia, o.costo), chiusa: mancanza(storia, st, o.costo) }));
  v.continua = !!passaggio(storia, st, n); return v;
}
/** Le tessere dell'epilogo, dalla più importante. Se il protagonista è morto resta solo la sua. */
export function epilogo(storia, st) {
  return storia.tessere.filter((t) => (t.id === 'morte') === st.morte).sort((a, b) => b.peso - a.peso).map((t) => ({ id: t.id, titolo: interpola(storia, st, t.titolo), testo: interpola(storia, st, t.varianti.find((r) => vero(storia, st, r.se)).testo) }));
}
