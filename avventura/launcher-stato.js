// Che cosa succede nel launcher, senza niente della pagina: `ora` è la risposta del comando `launcher` (avventura-rust/app/src/lib.rs). L’aspetto sta in launcher.js.
export const mega = (b) => Math.max(1, Math.round(b / 1e6)) + ' MB', quanto = (x) => `${mega(x.fatti)} di ${mega(x.totale)}`;
export const NOMI = { immagini: 'Immagini', suoni: 'Musica ed effetti', voci: 'Voci' };
/** Ciò che l’aggiornamento del programma sta facendo. */
export const LAVORI = ['scarica', 'controllo', 'installa'];
const somma = (l, k) => l.reduce((n, g) => n + g[k], 0);
/** C’è un lavoro in corso: lo stato va richiesto ancora. */
export const lavora = (ora) => ora.contenuti.lavora || !!ora.storia?.lavora || LAVORI.includes(ora.gioco.stato);
export const giocabile = (ora) => ora.contenuti.gruppi.every((g) => !g.obbligatorio || g.stato === 'pronti');
/** Musica e voci si scaricano insieme: se una si è fermata la si può riprovare anche mentre l’altra va avanti. */
export const riprovabile = (ora) => giocabile(ora) && ora.contenuti.gruppi.some((g) => g.errore && !g.corso);
/** Il pulsante della versione nuova: {testo, fa}, con `fa` installa, scarica o pagina. Null se non c’è niente da fare. */
export function aggiornamento({ gioco: g }) {
  const n = g.nuova?.versione; if (!n || !['nuova', 'pronto'].includes(g.stato)) return null;
  return g.stato === 'pronto' ? { testo: `Installa la ${n}`, fa: 'installa' } : g.installabile && !g.rifiutato ? { testo: `Aggiorna alla ${n}`, fa: 'scarica' } : { testo: `Apri la pagina della ${n}`, fa: 'pagina' };
}
/** Che cosa dire sopra a «Gioca»: {che, poi, corso, fai}. `corso` è ciò che avanza, `fai` il pulsante per scaricare i file, `niente`: è tutto a posto. */
export function momento(ora, telefono) {
  const { storia, gioco: g, contenuti: { lavora, gruppi } } = ora, n = g.nuova?.versione, mancano = gruppi.filter((x) => x.stato !== 'pronti'), servono = mancano.filter((x) => x.obbligatorio), audio = mancano.filter((x) => !x.obbligatorio), vanno = gruppi.filter((x) => x.corso), corso = vanno.length ? { corso: vanno[0].corso, fatti: somma(vanno, 'fatti'), totale: somma(vanno, 'totale') } : null, guasto = mancano.find((x) => x.errore), errore = guasto?.errore;
  const fai = !mancano.length || (lavora && !riprovabile(ora)) ? '' : errore ? 'Riprova' : mancano.some((x) => x.mancano < x.totale) ? 'Riprendi' : 'Scarica', nuove = servono.some((x) => x.stato === 'vecchi') ? ' nuove' : '';
  const senza = [['suoni', 'niente musica'], ['voci', 'legge la voce del dispositivo']].filter(([k]) => audio.some((x) => x.nome === k && x.stato === 'assenti')).map(([, t]) => t).join(', e '), intanto = `Puoi già giocare: per ora ${senza || 'si usa l’audio di prima'}.`;
  if (g.stato === 'installa') return { che: 'Installo la versione nuova', poi: '', corso: {} };
  if (servono.length && corso?.corso !== 'verifica') return lavora ? { che: `Scarico le immagini${nuove}`, poi: audio.length ? `Per giocare bastano le immagini, ${mega(somma(servono, 'totale'))}.` : 'Poi si può giocare.', corso } : { che: `Servono le immagini${nuove}: ${mega(somma(servono, 'mancano'))}`, poi: errore || (audio.length ? `L’audio, ${mega(somma(audio, 'mancano'))}, si scarica dopo, mentre giochi.` : 'Poi si può giocare.'), fai };
  if (g.stato === 'scarica') return { che: `Scarico la versione ${n}`, poi: '', corso: g };
  if (corso?.corso === 'verifica') return { che: 'Controllo i file', poi: servono.length ? 'Per giocare servono le immagini.' : '', corso };
  if (audio.length) return lavora ? { che: vanno.length === 1 ? (vanno[0].nome === 'voci' ? 'Scarico le voci' : 'Scarico musica ed effetti') : 'Scarico musica e voci', poi: errore ? `${NOMI[guasto.nome]}: ${errore}` : intanto, corso, fai } : { che: `${audio.every((x) => x.stato === 'vecchi') ? 'C’è audio nuovo' : audio.length > 1 ? 'Mancano musica, effetti e voci' : audio[0].nome === 'voci' ? 'Mancano le voci' : 'Mancano musica ed effetti'}: ${mega(somma(audio, 'mancano'))}`, poi: errore ? errore + ' Intanto puoi giocare.' : intanto, fai };
  if (g.stato === 'pronto') return { che: `La versione ${n} è pronta`, poi: g.detto || `${telefono ? 'Android ti chiede conferma' : 'Il gioco si chiude e si riapre'}. Le partite restano.` };
  if (n) return { che: `C’è la versione ${n}`, poi: g.detto && g.detto !== `C’è la versione ${n}.` ? g.detto : 'Le partite restano.' };
  return { niente: true, che: 'Tutto pronto', poi: storia.pronta ? 'C’è una storia nuova: entra alla prossima apertura.' : g.stato === 'controllo' ? 'Cerco versioni nuove…' : g.stato === 'fermo' ? g.detto + ' Puoi giocare lo stesso.' : g.stato === 'aggiornato' ? g.detto : '' };
}
