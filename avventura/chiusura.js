// Solo nel gioco a sé stante: prima che il programma si chiuda, o che il telefono lo sospenda, l’ultima mossa deve finire sul disco.
import * as ponte from './ponte.js';

/**
 * Aspetta i salvataggi in corso e ritenta quello che non è riuscito, ma non oltre `limite` millisecondi.
 * `ferma` dice se c’è una mossa che il motore non riesce a scrivere. Vero se non si perde niente.
 */
export function finisci(archivio, ferma = () => false, limite = 4000) {
  const prova = async () => { await ponte.quiete(); if (!archivio.scritta) await archivio.salvaAuto(); return archivio.scritta && !ferma(); };
  return Promise.race([prova().catch(() => false), new Promise((ok) => setTimeout(ok, limite, false))]);
}
