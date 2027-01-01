// Salvataggi, ritratti e visioni lato pagina. Le partite stanno solo nel server: qui si tiene il conto di che cosa è già scritto.
import * as ponte from './ponte.js';
import { APP } from './programma.js';
const BASE = '/api/avventura/';

const leggi = (k) => { try { return JSON.parse(localStorage.getItem(k)); } catch { return null; } };
const scrivi = (k, v) => { try { localStorage.setItem(k, JSON.stringify(v)); return true; } catch { return false; } };

/** Ritratti e visioni, che il server chiede allo Studio. */
async function chiama(via, dati, scadenza = 8000) {
  if (APP) throw new Error('Lo Studio non c’è.'); // chi chiama usa le riserve
  const r = await fetch(BASE + via, {
    signal: AbortSignal.timeout(scadenza), cache: 'no-store',
    ...(dati ? { method: 'POST', headers: { 'Content-Type': 'application/json', 'X-Studio': '1' }, body: JSON.stringify(dati) } : {}),
  });
  const j = await r.json().catch(() => null); if (!r.ok || !j) throw new Error(j?.errore || 'Lo Studio non risponde.'); return j;
}

export class Archivio {
  /** avvisa({fuori, salvata} | {rifiuto} | {conflitto}). `scritta`: l’ultima mossa è nel salvataggio automatico; `rifiuto`: perché non ci è finita. */
  constructor({ avvisa = () => {} } = {}) {
    Object.assign(this, { avvisa, scritta: true, rifiuto: null });
    ponte.linea.avvisa = async (fuori) => { if (!fuori && !this.scritta) await this.salvaAuto(); this.avvisa({ fuori, salvata: this.scritta }); };
  }
  get fuori() { return ponte.linea.fuori; }
  /** Scrive la partita di adesso nel posto automatico. In «Senza ritorno» non serve: lo fa il server prima di rispondere. */
  async salvaAuto() {
    this.scritta = false;
    try { await ponte.salva('auto'); this.scritta = true; this.rifiuto = null; }
    catch (e) { if (e.codice === 409) this.avvisa({ conflitto: e.message }); else if (e.codice && e.codice !== 404) { const nuovo = this.rifiuto !== e.message; this.rifiuto = e.message; if (nuovo) this.avvisa({ rifiuto: e.message }); } }
  }
  /** Tutte le partite, la più recente per prima; nessuna se il server tace. */
  async partite() {
    let l; try { l = await ponte.elenco(); } catch { return []; }
    return l.map((p) => { const posti = p.posti.map((q) => ({ ...q, ms: q.quando * 1000 })); return { ...p, posti, ultima: Math.max(...posti.map((q) => q.ms)) }; });
  }
  async carica(partita, posto = 'auto') { const q = await ponte.carica(partita, posto); this.scritta = true; this.rifiuto = null; return q; }
  salva(posto) { return ponte.salva(posto); }
  elimina(partita, posto) { return ponte.elimina(partita, posto); }

  /* ---------- ritratti su descrizione ---------- */
  /** {testo, genere, razza, classe} → id del disegno, che va avanti da solo. */
  async chiediRitratto(d) { return (await chiama('ritratto', d)).id; }
  ritratto(id) { return chiama('ritratto?id=' + encodeURIComponent(id)); }
  /** Quelli già disegnati, dal più nuovo; nessuno se il server tace. */
  async ritratti() { try { return (await chiama('ritratti')).ritratti || []; } catch { return []; } }

  chiediVisione(partita, evento, prompt) { return chiama('visione', { partita, evento, prompt }).catch(() => ({ stato: 'assente' })); }
  /** {stato, url}; «assente» anche quando il server tace: la pagina mostra la riserva. */
  async visione(partita, evento) {
    try { const j = await chiama(`visione?partita=${encodeURIComponent(partita)}&evento=${encodeURIComponent(evento)}`, null, 3000); return { stato: j.stato, url: j.stato === 'pronta' && j.file ? '/file/' + j.file : null }; }
    catch { return { stato: 'assente', url: null }; }
  }
}

/* ---------- preferenze di questo computer ---------- */
const PREF = 'merenvale:preferenze';
export const preferenze = { testo: 'normale', velocita: 'normale', nomi: {}, ...leggi(PREF) }; // nomi: chi si gioca in ogni partita, per l’elenco
export const ricorda = () => scrivi(PREF, preferenze);
