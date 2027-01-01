// Fra un capitolo e l’altro: il titolo in scena, le scelte del 3° livello, e chi porta gli oggetti magici trovati. Le regole stanno nel server: qui si mostra e si chiede.
import { el, calmo } from './griglia.js';
import * as ponte from './ponte.js';

const ORDINE = ['', 'primo', 'secondo', 'terzo', 'quarto', 'quinto'], RESTA = 3400;
export const nomeCapitolo = (n) => 'Capitolo ' + (ORDINE[n] || n);

/** Il titolo a tutta pagina. Va via da solo, o al primo clic o tasto, che non arriva alla scena sotto. */
export function titoloCapitolo(c) {
  return new Promise((ok) => {
    const e = el('div', { class: 'titolo-capitolo' + (calmo() ? ' fermo' : ''), role: 'status' }, el('p', {}, nomeCapitolo(c.n)), el('h2', {}, c.titolo), el('span', { class: 'fregio', 'aria-hidden': 'true' })); let finito = false;
    const via = (x) => { x?.preventDefault?.(); x?.stopPropagation?.(); if (finito) return; finito = true; clearTimeout(t); removeEventListener('keydown', tasto, true); e.classList.add('via'); setTimeout(() => e.remove(), calmo() ? 0 : 450); ok(); };
    const tasto = (x) => { if (!['Shift', 'Control', 'Alt', 'Meta', 'Tab'].includes(x.key)) via(x); }, t = setTimeout(via, RESTA); addEventListener('keydown', tasto, true); e.onclick = via; document.body.append(e);
  });
}

/* ---------- 3° livello ---------- */
/**
 * Le scelte a gruppi: `[{id, titolo, manca, quanti, voci: [{id, nome, testo, tratti?, liv?, serve?}], se?: [gruppo, voce]}]`. Un gruppo con `se` si vede solo dopo quella scelta.
 * `serve`: la voce vale solo se è fra le abilità appena scelte.
 * @returns {Element[]}
 */
export function scelteLivello(l, { bottone, avvisa, conferma, gioca }) {
  const presi = new Map(l.gruppi.map((g) => [g, []])), corpo = el('div', { class: 'gruppi-livello' });
  const presa = (id) => l.gruppi.filter((g) => g.id === id && vale(g)).flatMap((g) => presi.get(g)), vale = (g) => !g.se || l.gruppi.some((q) => q.id === g.se[0] && !q.se && presi.get(q).includes(g.se[1])), libera = (g, v) => !v.serve || presa('abilita').includes(v.id);
  const nodi = l.gruppi.map((g) => {
    const conto = el('legend', {}), uno = g.quanti === 1, voci = g.voci.map((v) => { const i = el('input', { type: uno ? 'radio' : 'checkbox', name: 'livello-' + g.id + (g.se?.[1] || ''), value: v.id, onchange: () => { presi.set(g, uno ? [v.id] : i.checked ? [...presi.get(g), v.id] : presi.get(g).filter((x) => x !== v.id)); aggiorna(); } }); return { v, i, e: el('label', {}, i, el('span', {}, el('b', {}, v.nome), v.liv > 0 && el('small', {}, ` ${v.liv}° livello`), v.testo && el('span', { class: 'spiega' }, v.testo), v.tratti?.map((t) => el('span', { class: 'spiega tratto' }, t)))) }; });
    return { g, conto, voci, e: el('fieldset', { 'data-gruppo': g.id }, conto, el('div', { class: 'spunte larghe' + (voci.every((v) => !v.v.testo) ? ' strette' : '') }, voci.map((v) => v.e))) };
  });
  function aggiorna() {
    for (const n of nodi) {
      n.e.hidden = !vale(n.g); if (n.e.hidden) presi.set(n.g, []); else presi.set(n.g, presi.get(n.g).filter((id) => libera(n.g, n.g.voci.find((v) => v.id === id)))); const l = presi.get(n.g);
      n.conto.textContent = n.g.quanti > 1 ? `${n.g.titolo}: ${l.length} di ${n.g.quanti}` : n.g.titolo;
      for (const { v, i, e } of n.voci) { i.checked = l.includes(v.id); e.hidden = !libera(n.g, v); i.disabled = !i.checked && n.g.quanti > 1 && l.length >= n.g.quanti; e.className = i.disabled ? 'no' : ''; }
    }
  }
  aggiorna(); corpo.append(...nodi.map((n) => n.e)); const manca = () => nodi.find((n) => vale(n.g) && presi.get(n.g).length < n.g.quanti);
  return [corpo, el('div', { class: 'riga' }, bottone('Confermo', async () => {
    const m = manca(); if (m) { avvisa(m.g.manca, 'err'); m.e.scrollIntoView({ block: 'nearest', behavior: calmo() ? 'auto' : 'smooth' }); return; }
    if (await conferma('Queste scelte restano. Confermi?', 'Confermo', false)) gioca({ t: 'livello', ...Object.fromEntries(l.gruppi.filter(vale).map((g) => [g.id, presi.get(g)])) });
  }, 'pri'))];
}

/* ---------- oggetti da portare ---------- */
/** Sotto un oggetto della borsa: chi lo porta e a chi darlo. `q`: ciò che serve alla scheda; in battaglia non si passano. */
export function chiPorta(o, q, id) {
  const nome = (x) => q.gruppo.find((p) => p.id === x)?.nome || x, { chi, possono } = o.porta, fermi = !!q.battaglia || !q.muovi, dai = (x, t) => el('button', { type: 'button', class: 'piano', 'aria-pressed': String(chi === x), disabled: chi === x, onclick: () => q.muovi({ t: 'equipaggia', oggetto: o.id, chi: x }, id) }, t);
  return el('div', { class: 'chi-porta' }, el('p', {}, chi ? ['Lo porta ', el('b', {}, nome(chi)), '.'] : 'È nella borsa: per usarlo deve portarlo qualcuno.'), !fermi && el('div', {}, possono.map((x) => dai(x, 'A ' + nome(x))), chi && dai(null, 'Nella borsa')), fermi && q.battaglia && el('p', { class: 'mut' }, 'Durante uno scontro non si passa.'));
}
/** Ciò che questo personaggio porta addosso fra gli oggetti trovati. */
export const portati = (p, l) => l.filter((o) => o.porta?.chi === p.id);
