// Solo nel gioco per telefono: il tasto «indietro», il gioco messo da parte e ripreso, la voce del dispositivo.
import { TELEFONO } from './programma.js';

/* ---------- la voce del dispositivo ---------- */
// La WebView di Android non ha speechSynthesis: parla il programma (Voce.kt), con gli stessi nomi che la pagina usa nel browser.
const PARLA = TELEFONO && !('speechSynthesis' in globalThis) ? globalThis.VoceTelefono : null;
if (PARLA) {
  const dette = new Map(), s = new EventTarget(); let n = 0, l = null;
  globalThis.SpeechSynthesisUtterance = class { constructor(text) { Object.assign(this, { text, lang: 'it-IT', voice: null, rate: 1, pitch: 1, volume: 1 }); } };
  globalThis.speechSynthesis = Object.assign(s, {
    pending: false, paused: false, pause() {}, resume() {},
    getVoices: () => (l ??= JSON.parse(PARLA.voci()).filter((v) => /^it\b/i.test(v.lang)).sort((a, b) => a.name.localeCompare(b.name)).map((v, i) => ({ name: `Voce ${i + 1}`, voiceURI: v.name, lang: v.lang, localService: true }))),
    speak(u) { const id = String(++n); dette.set(id, u); PARLA.parla(id, u.text, u.voice?.voiceURI || '', u.lang, u.rate, u.pitch, u.volume); }, cancel() { dette.clear(); PARLA.taci(); },
  });
  Object.defineProperty(s, 'speaking', { get: () => dette.size > 0 });
  /** La chiama Voce.kt: l’elenco delle voci è pronto, o a che punto è una frase. */
  globalThis.voceTelefono = (che, id, charIndex) => {
    if (che === 'voci') { l = null; s.dispatchEvent(new Event('voiceschanged')); return; } const u = dette.get(id); if (!u) return; if (che === 'end' || che === 'error') dette.delete(id);
    u['on' + che]?.({ charIndex, name: 'word', error: 'synthesis-failed' });
  };
}

/* ---------- il verso dello schermo ---------- */
/** Il launcher sta solo di traverso, in tutti e due i versi; il gioco segue il telefono (MainActivity.kt). */
export const orizzontale = (si) => globalThis.SchermoTelefono?.orizzontale(si);

/* ---------- indietro, e da parte ---------- */
/** «Indietro» su ciò che sta davanti alla pagina: fa come Esc, o torna al pannello da cui si era arrivati. Vero se c’era qualcosa. */
function chiudiDavanti() {
  if (document.querySelector('#audio-veloce')) { dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', cancelable: true })); return true; }
  const d = [...document.querySelectorAll('dialog[open]')].at(-1); if (!d) return false; const b = d.querySelector('.testa .indietro');
  if (b) b.click(); else if (d.dispatchEvent(new Event('cancel', { cancelable: true }))) d.close(); return true;
}
/**
 * `indietro`: la pagina torna indietro di un passo; falso se non c’è dove tornare, e allora il gioco va dietro alle altre app (MainActivity.kt).
 * `daParte(si)`: il gioco non si vede più, oppure è tornato. Il telefono può chiuderlo in qualunque momento senza dirlo.
 */
export function avvia({ indietro, daParte }) {
  if (!TELEFONO) return; globalThis.tastoIndietro = () => chiudiDavanti() || indietro(); document.addEventListener('visibilitychange', () => daParte(document.hidden));
}
