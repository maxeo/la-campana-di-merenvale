// Collega la riga discreta accanto alla barra col modulo in comune col telefono (avventura/launcher-racconto.js, copiato qui da build.rs).
import { racconto } from './launcher-racconto.js';
const cronaca = racconto(), muta = { testo: '', errore: false }; let orologio = 0;
/** La pagina la chiama a ogni stato nuovo. `scrivi` riceve {testo, errore} e mostra la frase in dissolvenza; i messaggi hanno i loro tempi, anche quando il programma ha finito. */
export function racconta(stato, scrivi) {
  if (!stato.contenuti) return scrivi(muta); cronaca.vede(stato, Date.now()); clearInterval(orologio);
  const gira = () => { const t = Date.now(); if (!cronaca.attivo(t)) clearInterval(orologio); scrivi(cronaca.riga(t) || muta); }; orologio = setInterval(gira, 250); gira();
}
/** Quanto è piena la barra degli scaricamenti, da 0 a 100. */
export const pieno = () => (cronaca.barra()?.parte || 0) * 100;
