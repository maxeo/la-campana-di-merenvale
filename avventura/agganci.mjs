// Le righe «=+ nodo» e «~ …» di storia/agganci.txt: attaccano il motore a scene già scritte senza toccarne il testo.

/** Una riga «~»: cambia il nodo n già compilato. Se non trova che cosa cambiare è un errore: la scena è cambiata. */
export function ritocca(n, t, q, { E, destinazione, titolo }) {
  const verso = (o, a) => o.prova && o.a === a; let m, fatti = 0;
  if ((m = /^epilogo (\d+)\s*\|\s*(.+)$/.exec(t))) { n.epilogo = { n: +m[1], tessere: m[2].split(',').map((x) => x.trim()) }; return; }
  if ((m = /^capitolo (\d+)\s*\|\s*(.+)$/.exec(t))) { n.capitolo = { n: +m[1], titolo: titolo(m[2], q) }; return; }
  if ((m = /^togli prove -> (\S+)$/.exec(t))) { const l = n.opzioni.filter((o) => !verso(o, m[1])); fatti = n.opzioni.length - l.length; n.opzioni = l; }
  else if ((m = /^togli effetti se (\S+)$/.exec(t))) { const l = n.effetti.filter((e) => !JSON.stringify(e.se || 0).includes(`"n":"${m[1]}"`)); fatti = n.effetti.length - l.length; n.effetti = l; }
  else if ((m = /^devia (fallimenti )?(\S+) -> (\S+)$/.exec(t))) {
    destinazione(q, m[3]);
    for (const o of n.opzioni) { if (o.no === m[2]) { o.no = m[3]; fatti++; } if (!m[1] && o.a === m[2]) { o.a = m[3]; fatti++; } }
    if (!m[1]) for (const p of n.passaggi) if (p.a === m[2]) { p.a = m[3]; fatti++; }
    fatti ||= +(n.opzioni.some((o) => o.a === m[3] || o.no === m[3]) || n.passaggi.some((p) => p.a === m[3])); // la scena ci porta già da sola
  } else if ((m = /^salvezza (\S+)$/.exec(t))) { for (const o of n.opzioni) if (o.prova?.abilita === m[1]) { o.prova.salvezza = true; fatti++; } }
  else return E(q, `ritocco sconosciuto: «~ ${t}»`);
  if (!fatti) E(q, `«~ ${t}» non trova niente: la scena è cambiata`);
}
/** Unisce al nodo vero ciò che si è aggiunto: le battute in testa, «in fondo» o «dopo «inizio di una battuta»»; il resto in coda. */
export function innesta(n, piu, E) {
  let posto = 0; if (piu.dove === 'in fondo') posto = n.blocchi.length; else if (piu.dove) { const inizio = piu.dove.slice(6, -1), l = n.blocchi.filter((b) => b.testo.replace(/^«/, '').startsWith(inizio)); if (l.length !== 1) return E(piu.q, `«${inizio}» apre ${l.length} battute della scena: ne serve una`); posto = n.blocchi.indexOf(l[0]) + 1; }
  n.blocchi.splice(posto, 0, ...piu.blocchi); n.effetti.push(...piu.effetti); n.opzioni.push(...piu.opzioni);
  if (piu.passaggi.length) { if (n.passaggi.some((p) => !p.se)) E(piu.q, 'il nodo ha già un passaggio che vale sempre'); n.passaggi.push(...piu.passaggi); }
  if (piu.speciale) { if (n.speciale) E(piu.q, 'il nodo ha già un blocco @'); n.speciale = piu.speciale; }
}
