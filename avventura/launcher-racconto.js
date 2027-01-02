// La riga discreta che racconta gli scaricamenti, e quanto è piena la barra. Niente pagina e niente orologio suo: `t` sono millisecondi, `ora` la risposta del comando `launcher`.
// Gli archivi non si scompattano, si leggono così come sono: dopo lo scaricamento si controllano le impronte e si aprono, ed è il «Preparo…».
const COSE = { immagini: ['immagini', 'Immagini', 'le immagini', 'scaricate', 'pronte'], suoni: ['musica', 'Musica', 'la musica', 'scaricata', 'pronta'], voci: ['voci', 'Voci', 'le voci', 'scaricate', 'pronte'] };
/** Quanto resta almeno un messaggio, quanto restano l’ultimo e la barra alla fine, e la parte di barra tenuta per preparare i file. */
export const MINIMO = 2200, CODA = 3500, FINALE = 0.03;
const somma = (l, f) => l.reduce((n, x) => n + f(x), 0);

/**
 * vede(ora, t): uno stato nuovo. riga(t): {testo, errore} oppure null. barra(): {fatti, totale, parte} oppure null. attivo(t): c’è ancora qualcosa da far vedere.
 */
export function racconto() {
  let prima = null, giro = null, coda = [], adesso = null, finito = 0;
  /** `tieni`: resta in coda anche quando lo stesso gruppo è già più avanti. Gli altri messaggi superati si saltano. */
  const di = (gruppo, testo, tieni = false) => { coda = coda.filter((m) => m.gruppo !== gruppo || m.tieni); coda.push({ gruppo, testo, tieni }); };
  const subito = (testo, t) => { coda = []; adesso = { testo, errore: true, da: t }; };
  const avanza = (t) => { while (coda.length && (!adesso || t - adesso.da >= MINIMO)) adesso = { ...coda.shift(), da: adesso ? Math.max(adesso.da + MINIMO, adesso.fino || 0) : t }; };
  const arrivato = (g) => g.corso === 'scarica' && g.totale > 0 && g.fatti >= g.totale;
  function vede(ora, t) {
    avanza(t); if (adesso && !coda.length && t - adesso.da >= MINIMO) adesso.fino = t; // chi arriva adesso comincia adesso, non nel passato
    const { gruppi, lavora } = ora.contenuti, scarica = gruppi.some((g) => g.corso === 'scarica');
    if (scarica && !giro?.va) { giro = { va: true, nomi: gruppi.filter((g) => g.stato !== 'pronti').map((g) => g.nome), fatti: 0, parte: 0, passi: {}, finale: false }; finito = 0; coda = []; adesso = null; }
    if (giro?.va) {
      const miei = gruppi.filter((g) => giro.nomi.includes(g.nome)), intero = (g) => { giro.pesi ??= {}; return (giro.pesi[g.nome] ??= g.totale); }, totale = somma(miei, intero);
      for (const g of miei) {
        const [nome, Nome, cosa, scaricata, pronta] = COSE[g.nome] || [g.nome, g.nome, g.nome, 'scaricati', 'pronti'], p = (giro.passi[g.nome] ??= {}), era = prima?.contenuti.gruppi.find((x) => x.nome === g.nome);
        if (g.corso === 'scarica' && !p.va) { Object.assign(p, { va: true, da: t, arrivata: false }); di(g.nome, `${era?.mancano < era?.totale ? 'Riprendo' : 'Avvio'} scaricamento ${nome}`); }
        const fine = g.stato === 'pronti' && !p.pronta; if (!p.arrivata && p.va && (arrivato(g) || fine)) { p.arrivata = true; di(g.nome, `${Nome} ${scaricata}`); coda.push({ gruppo: g.nome, testo: `Preparo ${cosa}`, tieni: true }); }
        if (fine) { p.pronta = true; p.va = false; if (era?.stato !== 'pronti') di(g.nome, `${Nome} ${pronta}`, true); }
        if (g.errore && !g.corso && p.errore !== g.errore) subito(`${Nome}: scaricamento fermo`, t); p.errore = g.errore; if (!g.corso) p.va = false;
      }
      const vanno = miei.filter((g) => g.corso), v = vanno[0]; if (vanno.length === 1 && v.nome === 'voci' && !arrivato(v)) {
        if (!giro.sole && miei.length > 1 && Object.values(giro.passi).some((p) => p.pronta)) { giro.sole = true; di('sole', 'Restano le voci'); }
        if (!giro.finale && v.fatti >= v.totale * 0.9 && t - giro.passi.voci.da > 6000) { giro.finale = true; di('voci', 'Finalizzazione voci'); }
      }
      const fatti = somma(miei, (g) => (g.stato === 'pronti' ? intero(g) : Math.min(intero(g), g.corso ? g.fatti : g.totale - g.mancano))), pronti = somma(miei, (g) => (g.stato === 'pronti' ? intero(g) : 0));
      giro.totale = totale; giro.fatti = Math.max(giro.fatti, fatti); giro.parte = Math.max(giro.parte, totale ? (1 - FINALE) * fatti / totale + FINALE * pronti / totale : 0);
      if (!lavora) { giro.va = false; finito = t; if (gruppi.some((g) => g.stato !== 'pronti' && !g.errore) && !gruppi.some((g) => g.errore)) { coda = []; di('tutto', 'Scaricamento fermato'); } }
    }
    prima = ora; avanza(t);
  }
  const attivo = (t) => { avanza(t); return !!giro && (giro.va || coda.length > 0 || t < Math.max(finito, adesso?.da || 0) + CODA); };
  return { vede, attivo, riga: (t) => (attivo(t) && adesso ? { testo: adesso.testo, errore: !!adesso.errore } : null), barra: () => giro && { fatti: giro.fatti, totale: giro.totale, parte: giro.parte } };
}
