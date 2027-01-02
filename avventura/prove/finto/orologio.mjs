// L’orologio finto delle prove veloci: uno solo per timer, fotogrammi, animazioni, audio, Date e performance.now. Non aspetta mai: salta al prossimo evento.
const DataVera = globalThis.Date, immediato = globalThis.setImmediate;
/** Venti fotogrammi al secondo: le animazioni vanno a tempo, non a fotogrammi, e qui nessuno le guarda. */
export const FOTOGRAMMA = 50;

export class Orologio {
  constructor(partenza = DataVera.now()) { this.partenza = partenza; this.ora = 0; this.coda = []; this.n = 0; this.vivi = new Map(); this.inVolo = 0; this.svegliati = null; this.errore = (e) => { throw e; }; }
  /** `ogni`: si ripete; `fondo`: non tiene sveglio chi aspetta (battiti, guardie). */
  metti(fn, ms = 0, ogni = null, arg = []) { const e = { id: ++this.n, quando: this.ora + Math.max(0, +ms || 0), fn, ogni, arg }; this.vivi.set(e.id, e); this.#infila(e); return e.id; }
  #infila(e) { const c = this.coda; let a = 0, b = c.length; while (a < b) { const m = (a + b) >> 1; if (c[m].quando < e.quando || (c[m].quando === e.quando && c[m].id < e.id)) a = m + 1; else b = m; } c.splice(a, 0, e); }
  togli(id) { const e = this.vivi.get(id); if (!e) return; this.vivi.delete(id); e.via = true; }
  /** Il prossimo istante in cui succede qualcosa, o Infinity. */
  get prossimo() { while (this.coda.length && this.coda[0].via) this.coda.shift(); return this.coda[0]?.quando ?? Infinity; }
  /** Fa succedere una cosa sola. */
  scatta() { const e = this.coda.shift(); this.ora = Math.max(this.ora, e.quando); if (e.ogni !== null && !e.via) { e.quando = this.ora + Math.max(1, e.ogni); e.id2 = e.id; this.#infila(e); } else this.vivi.delete(e.id); try { e.fn(...e.arg); } catch (x) { this.errore(x); } }
  /** Aspetta che promesse e richieste al server abbiano finito. È l’unica attesa vera, e dura quanto il server ci mette. */
  async quieto() { do { await new Promise((ok) => immediato(ok)); while (this.inVolo > 0) await new Promise((ok) => { this.svegliati = ok; }); } while (this.sporco && !(this.sporco = false)); }
  parte() { this.inVolo++; }
  arriva() { this.inVolo--; this.sporco = true; const f = this.svegliati; this.svegliati = null; f?.(); }
  /** Va avanti di `ms`, un evento per volta. */
  async avanza(ms) { const fine = this.ora + ms; await this.quieto(); while (this.prossimo <= fine) { this.scatta(); await this.quieto(); } this.ora = fine; }
  svuota() { this.coda = []; this.vivi.clear(); }

  /* ---------- ciò che vede la pagina ---------- */
  data() { const o = this; return class Date extends DataVera { constructor(...a) { if (a.length) super(...a); else super(o.partenza + Math.floor(o.ora)); } static now() { return o.partenza + Math.floor(o.ora); } }; }
  /** Il prossimo fotogramma. Tutte le richieste di un fotogramma hanno lo stesso istante. */
  fotogramma(fn) { const q = (Math.floor(this.ora / FOTOGRAMMA + 1e-6) + 1) * FOTOGRAMMA; return this.metti(() => fn(q), q - this.ora); }
}
