// I suggerimenti al passaggio del mouse, al posto di quelli del browser: chi ha un `title` lo mostra qui. Un contenuto più ricco si dà con conNuvola(elemento, () => nodi).
import { el } from './griglia.js';
const ricche = new WeakMap(), ATTESA = 350; let foglio = null, sopra = null, timer = 0, guardia = 0, ultimo = 0;

/** Dà a un elemento un suggerimento disegnato. */
export function conNuvola(e, fai) { ricche.set(e, fai); return e; }
const cerca = (t) => { for (let e = t?.closest?.('*'); e; e = e.parentElement) if (ricche.has(e) || e.title) return e; return null; };

function nascondi() {
  clearTimeout(timer); clearInterval(guardia); if (sopra?.dataset.titolo) { sopra.title ||= sopra.dataset.titolo; delete sopra.dataset.titolo; } if (foglio?.matches(':popover-open')) { foglio.hidePopover(); ultimo = Date.now(); } sopra = null;
}
function mostra() {
  const e = sopra; if (!e?.isConnected) return nascondi(); if (!foglio) document.body.append((foglio = el('div', { class: 'nuvola', popover: 'manual', 'data-voce': 'no', 'aria-hidden': 'true' })));
  const fai = ricche.get(e), dentro = fai ? fai() : (e.dataset.titolo || '').split('\n').filter(Boolean).map((r) => el('p', {}, r)); foglio.replaceChildren(...[dentro].flat()); foglio.classList.toggle('ricca', !!fai); foglio.showPopover();
  const r = e.getBoundingClientRect(), w = foglio.offsetWidth, h = foglio.offsetHeight, W = document.documentElement.clientWidth, H = innerHeight, giu = r.bottom + 10 + h <= H || r.top < H - r.bottom, x = Math.max(8, Math.min(W - w - 8, r.left + r.width / 2 - w / 2));
  foglio.classList.toggle('sopra', !giu); foglio.style.left = x + 'px'; foglio.style.top = Math.max(8, giu ? Math.min(r.bottom + 10, H - h - 8) : r.top - h - 10) + 'px'; foglio.style.setProperty('--punta', Math.max(14, Math.min(w - 14, r.left + r.width / 2 - x)) + 'px');
  guardia = setInterval(() => { if (!e.isConnected || !e.checkVisibility()) nascondi(); }, 200);
}
function entra(t, subito) {
  const e = cerca(t); if (e === sopra) return; if (sopra && !e && sopra.contains(t)) return; nascondi(); if (!e) return; sopra = e; if (e.title) { e.dataset.titolo = e.title; e.removeAttribute('title'); } // così non compare anche quello del browser
  timer = setTimeout(mostra, subito || Date.now() - ultimo < 300 ? 0 : ATTESA); // passando da uno all’altro non si aspetta di nuovo
}
document.addEventListener('pointerover', (e) => { if (e.pointerType === 'mouse' && !e.buttons) entra(e.target); });
document.documentElement.addEventListener('pointerleave', nascondi);
document.addEventListener('focusin', (e) => { if (e.target.matches?.(':focus-visible') && cerca(e.target) === e.target) entra(e.target, true); });
document.addEventListener('focusout', nascondi);
for (const t of ['pointerdown', 'wheel', 'keydown']) document.addEventListener(t, nascondi, { capture: true, passive: true });
