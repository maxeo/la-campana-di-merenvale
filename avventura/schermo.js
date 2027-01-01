// Il gioco senza la barra del browser: a schermo intero, oppure installato sul telefono (app/manifest.json).
import { el } from './griglia.js';
import { SICURO, passaggio } from './casa.js';
import { APP } from './programma.js';

/** Vero se la pagina è stata aperta dall’icona, installata, o è il gioco a sé stante. */
export const INSTALLATO = !!APP || ['standalone', 'fullscreen'].some((m) => matchMedia(`(display-mode: ${m})`).matches) || navigator.standalone === true;
const pieno = () => !!document.fullscreenElement, ANDROID = /Android/i.test(navigator.userAgent), IPHONE = /iPhone|iPad/i.test(navigator.userAgent);
let proposta = null; addEventListener('beforeinstallprompt', (e) => { e.preventDefault(); proposta = e; });

/** @param {(testo: string, tipo?: string) => void} avvisa */
export function paginaSchermo(avvisa, bottone, chiudi) {
  // la pagina a schermo intero coprirebbe la finestra: per questo prima si chiude
  const intero = document.fullscreenEnabled && bottone(pieno() ? 'Esci dallo schermo intero' : 'Schermo intero', async () => { chiudi(); try { await (pieno() ? document.exitFullscreen() : document.documentElement.requestFullscreen({ navigationUI: 'hide' })); } catch { avvisa('Questo browser non lo permette.', 'err'); } });
  const installa = () => {
    if (SICURO && location.origin !== SICURO) return el('p', {}, 'Si installa dall’indirizzo sicuro di casa. Le tue partite vengono con te.', el('br'), el('a', { class: 'passa', href: passaggio() }, 'Vai all’indirizzo sicuro'));
    if (proposta) return bottone('Installa', async () => { const p = proposta; proposta = null; chiudi(); await p.prompt(); }, 'pri');
    return el('p', {}, 'Nel menu di Chrome, i tre puntini in alto, tocca «Installa app» o «Aggiungi a schermata Home». Se l’hai già installato, aprilo dalla sua icona.');
  };
  return [ANDROID && [el('h3', {}, 'Installa il gioco'), el('p', { class: 'mut' }, 'Ha la sua icona e si apre sempre a tutto schermo, senza la barra in alto. Funziona in casa, con il computer acceso.'), installa()],
    IPHONE && [el('h3', {}, 'Installa il gioco'), el('p', {}, 'In Safari tocca «Condividi», poi «Aggiungi alla schermata Home». Da lì si apre senza barra.')],
    intero && [el('h3', {}, 'Solo per adesso'), el('p', { class: 'mut' }, pieno() ? 'Fa tornare la barra in alto.' : 'Nasconde la barra finché non chiudi la pagina.'), intero],
    !intero && !ANDROID && !IPHONE && el('p', {}, 'Questo browser non permette lo schermo intero.')];
}
