// La pagina parla col server di gioco vero: qui ci sono WebSocket e richieste HTTP, con il conto di ciò che è in viaggio. Finché una risposta manca l’orologio finto sta fermo.
import net from 'node:net';
import http from 'node:http';
import { createHash, randomBytes } from 'node:crypto';
import { EventTarget, Event, MessageEvent } from './dom.mjs';

/** Una connessione WebSocket ridotta all’osso: solo testo, solo verso questo computer. */
export function presa(porta, via, { aperta, dati, chiusa }) {
  const s = net.connect({ port: porta, host: '127.0.0.1', noDelay: true }), k = randomBytes(16).toString('base64'); let b = Buffer.alloc(0), su = false, pezzi = [], finita = false; const fine = () => { if (!finita) { finita = true; s.destroy(); chiusa(su); } };
  s.on('connect', () => s.write(`GET ${via} HTTP/1.1\r\nHost: 127.0.0.1:${porta}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: ${k}\r\nSec-WebSocket-Version: 13\r\nOrigin: http://127.0.0.1:${porta}\r\n\r\n`)); s.on('error', fine); s.on('close', fine);
  const scrivi = (tipo, corpo) => { const n = corpo.length, t = Buffer.alloc(n < 126 ? 6 : n < 65536 ? 8 : 14); t[0] = 128 | tipo; if (n < 126) t[1] = 128 | n; else if (n < 65536) { t[1] = 254; t.writeUInt16BE(n, 2); } else { t[1] = 255; t.writeBigUInt64BE(BigInt(n), 2); } s.write(Buffer.concat([t, corpo])); }; // maschera a zero: il contenuto resta com’è
  s.on('data', (d) => {
    b = b.length ? Buffer.concat([b, d]) : d; if (!su) { const i = b.indexOf('\r\n\r\n'); if (i < 0) return; const t = b.subarray(0, i).toString(); if (!/^HTTP\/1\.1 101/.test(t) || !t.includes(createHash('sha1').update(k + '258EAFA5-E914-47DA-95CA-C5AB0DC85B11').digest('base64'))) return fine(); su = true; b = b.subarray(i + 4); aperta(); }
    for (;;) { if (b.length < 2) return; let n = b[1] & 127, da = 2; if (n === 126) { if (b.length < 4) return; n = b.readUInt16BE(2); da = 4; } else if (n === 127) { if (b.length < 10) return; n = Number(b.readBigUInt64BE(2)); da = 10; } if (b.length < da + n) return; const op = b[0] & 15, ultimo = b[0] & 128, corpo = b.subarray(da, da + n); b = b.subarray(da + n); if (op === 8) return fine(); if (op === 9) { scrivi(10, corpo); continue; } if (op > 2) continue; pezzi.push(corpo); if (ultimo) { const t = Buffer.concat(pezzi).toString(); pezzi = []; dati(t); if (finita) return; } }
  });
  return { manda: (t) => scrivi(1, Buffer.from(t)), chiudi() { if (!finita) { finita = true; s.destroy(); } } };
}

/** Le classi e le funzioni di rete per una pagina. `c`: {orologio, porta, spento(), file(via) → {ok, leggi}, blocca(url)}. */
export function rete(c) {
  const { orologio: o } = c, vive = new Set();
  class WebSocket extends EventTarget {
    static CONNECTING = 0; static OPEN = 1; static CLOSING = 2; static CLOSED = 3;
    constructor(u) {
      super(); this.url = String(u); this.readyState = 0; this.attese = new Set(); vive.add(this); if (c.spento()) { o.metti(() => this.#giu(), 2); return; } let parte = true; o.parte(); const arrivata = () => { if (parte) { parte = false; o.arriva(); } };
      this.p = presa(c.porta, new URL(u).pathname, { aperta: () => { if (this.morta) return arrivata(); this.readyState = 1; this.dispatchEvent(new Event('open')); arrivata(); }, dati: (t) => { if (this.morta) return; const r = JSON.parse(t); c.ricevuto(t, r); this.dispatchEvent(new MessageEvent('message', { data: t })); if (!r.attesa && this.attese.delete(r.id)) o.arriva(); }, chiusa: () => { this.#giu(); arrivata(); } });
    }
    #giu() { if (this.readyState === 3) return; const era = this.readyState; this.readyState = 3; vive.delete(this); this.#libera(); if (this.morta) return; if (era === 0) this.dispatchEvent(new Event('error')); this.dispatchEvent(new Event('close')); this.chiusa?.(); }
    #libera() { for (const _ of this.attese) o.arriva(); this.attese.clear(); }
    send(t) { if (this.readyState === 0) throw new Error('InvalidStateError: connessione non ancora aperta'); if (this.readyState !== 1) return; const { id } = JSON.parse(t); this.attese.add(id); o.parte(); this.p.manda(t); }
    close() { if (this.readyState > 1) return; const era = this.readyState; this.readyState = 2; this.#libera(); if (era === 1) this.p?.chiudi(); vive.delete(this); o.metti(() => { if (this.readyState === 3 || this.morta) return; this.readyState = 3; this.dispatchEvent(new Event('close')); }, 1); }
    muori() { this.morta = true; this.#libera(); vive.delete(this); this.p?.chiudi(); this.readyState = 3; }
  }
  const filo = new http.Agent({ keepAlive: true }); // aprire una connessione per ogni richiesta costa più della risposta
  const caduta = () => Object.assign(new TypeError('Failed to fetch')), risposta = (status, tipo, corpo) => { const testo = () => (typeof corpo === 'string' ? corpo : corpo.toString('utf8')); return { ok: status >= 200 && status < 300, status, headers: new Headers({ 'content-type': tipo }), text: async () => testo(), json: async () => JSON.parse(testo()), blob: async () => new globalThis.Blob([c.segno(corpo)], { type: tipo }), arrayBuffer: async () => Object.assign(new ArrayBuffer(8), { _testo: c.segno(corpo) }), clone() { return this; } }; };
  async function fetch(u, { method = 'GET', headers = {}, body, signal } = {}) {
    const url = new URL(String(u?.url ?? u), globalThis.location.href); c.presa(url.href); if (signal?.aborted) throw signal.reason; if (url.protocol === 'data:') return risposta(200, 'text/plain', decodeURIComponent(url.href.split(',').slice(1).join(','))); if (url.protocol === 'blob:') return risposta(200, '', c.blob(url.href)); if (url.origin !== globalThis.location.origin || c.spento() || c.blocca(url.href)) { c.nota?.(url.href, 'rete'); throw caduta(); }
    if (!/^\/(api|file)\//.test(url.pathname)) { const f = c.file(decodeURIComponent(url.pathname)); if (!f) { c.nota?.(url.href, 404); return risposta(404, 'text/plain', ''); } return risposta(200, f.tipo, f.corpo); }
    if (url.pathname === '/api/avventura/visione' && method === 'GET') return risposta(200, 'application/json', JSON.stringify(c.visione(url.href))); // si chiede a ogni scena, e il server la passerebbe allo Studio finto così com’è
    o.parte(); let via = false; return new Promise((ok, no) => { const fine = (f, x) => { if (via) return; via = true; f(x); o.arriva(); }, q = http.request({ host: '127.0.0.1', port: c.porta, path: url.pathname + url.search, method, headers: { ...headers, ...(body && { 'Content-Length': Buffer.byteLength(body) }) }, agent: filo }, async (r) => { const l = []; try { for await (const x of r) l.push(x); } catch { return fine(no, caduta()); } if (r.statusCode >= 400) c.nota?.(url.href, r.statusCode); fine(ok, risposta(r.statusCode, r.headers['content-type'] || '', Buffer.concat(l))); }); q.on('error', () => fine(no, caduta())); signal?.addEventListener('abort', () => { q.destroy(); fine(no, signal.reason); }); q.end(body); });
  }
  return { WebSocket, fetch, vive };
}
