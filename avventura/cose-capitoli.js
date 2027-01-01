// Gli scontri dei capitoli 2 e 3 sulla plancia: colori dei luoghi, cose disegnate sulla mappa, disegni in prestito finché mancano i loro, come si racconta la fine.
export const STILI_NUOVI = {
  strada: { ciottoli: true, chiaro: '#c9b98d', terra: '#b7a679', terra2: '#a3936a', inchiostro: '#231c12', acqua: '#6f8d92', muro: '#5d6b41', muro2: '#435030', griglia: 'rgba(40,30,16,.18)' },
  vicolo: { ciottoli: true, chiaro: '#a9a18d', mattone: '#8d6a55', terra: '#978f7c', terra2: '#857d6c', inchiostro: '#231c18', acqua: '#6f8d92', muro: '#6f5140', muro2: '#573d31', griglia: 'rgba(30,22,16,.2)' },
  miniera: { chiaro: '#b5aaa0', terra: '#a2978e', terra2: '#91867e', inchiostro: '#1f1a19', acqua: '#5b7f8c', muro: '#46403f', muro2: '#2c2827', griglia: 'rgba(24,18,16,.24)' },
};
/** Il disegno di un’altra azione, al posto di quello che manca ancora: vedi IMMAGINI_DA_FARE.md. */
export const PRESTITI = {
  spada_lunga_duello: 'spada_lunga', balestra_pesante: 'balestra', spada_corta_1: 'spada_corta', arco_corto_1: 'arco_corto', martello_leggero_1: 'mazza', martello_leggero_1_lanciato: 'mazza', pg_spada: 'spada_corta', pg_arco: 'arco_corto', pg_martello: 'mazza', sp_mantello: 'nascondi', ritirata: 'esci',
  raggio_rovente: 'mani_brucianti', frantumare: 'onda_tonante', blocca_persone: 'comando', arma_spirituale: 'favore_divino', preghiera_guarigione: 'cura_ferite', passo_velato: 'passo_vento', sfocatura: 'camuffare_se_stesso', cecita_sordita: 'spruzzo_colorato', invisibilita: 'nascondi', bagliore_lunare: 'luce', passare_senza_tracce: 'passo_veloce', arma_consacrata: 'favore_divino', scacciare_sacrileghi: 'taumaturgia',
};
export const ZONE_NUOVE = { bagliore_lunare: ['rgba(214,232,255,.45)', 'rgba(255,255,255,.8)'] };
export const EFFETTI_NUOVI = { blocca_persone: 'Paralizzato', cecita_sordita: 'Accecato', invisibilita: 'Invisibile', sfocatura: 'Sfocato', arma_consacrata: 'Arma consacrata', scacciare_sacrileghi: 'In fuga dal sacro' };
/** Come finisce uno scontro, oltre a vincere e perdere: [titolo, testo]. */
export const FINI = { fuga: ['Vi ritirate', 'Portate via chi è a terra.'], sbarra: ['La grata è giù', 'Di qui non passa più nessuno.'], appello: ['I picconi si fermano', 'Aspettano il prossimo nome.'], ruota: ['Siete alla ruota', 'Da qui si ferma l’acqua.'] };
/** Che cosa succede a usare una cosa, detto prima. */
export function promessa(c, abilita) {
  const p = c.prova && `Prova di ${abilita?.[c.prova.abilita]?.nome || abilita?.[c.prova.abilita]?.[0] || 'Atletica'}, CD ${c.prova.cd}. `;
  return (p || '') + ({ travolge: `Travolge chi sta nella fascia davanti, anche i compagni: ${c.dado} danni, metà con un tiro salvezza su Destrezza CD ${c.cd}.`, fine: 'Se riesce, lo scontro finisce.', rumore: 'Il rumore attira i nemici fin qui.' }[c.effetto] || 'È accanto a te.');
}
/** Disegna una cosa in un riquadro 64×64 centrato sull’origine. Falso se non la conosce. */
export function disegnaCosa(c, g) {
  const tondo = (x, y, r, f) => { g.beginPath(); g.arc(x, y, r, 0, 7); g.fillStyle = f; g.fill(); g.stroke(); }, riga = (...p) => { g.beginPath(); p.forEach(([x, y], i) => (i ? g.lineTo(x, y) : g.moveTo(x, y))); g.stroke(); }, scatola = (x, y, w, h, f) => { g.fillStyle = f; g.fillRect(x, y, w, h); g.strokeRect(x, y, w, h); };
  if (c.id === 'botti') { for (const [x, y] of [[-11, 9], [11, 9], [0, -9]]) { tondo(x, y, 12, '#9a6330'); tondo(x, y, 7, '#b98046'); } g.lineWidth = 3; g.strokeStyle = '#d9c08a'; riga([-22, 2], [0, -22], [22, 2]); }
  else if (c.id === 'gusci') { scatola(-14, -10, 28, 26, '#8f8a80'); for (const [x, y] of [[-8, -12], [3, -15], [10, -9]]) { g.beginPath(); g.ellipse(x, y, 8, 5, .4, 0, 7); g.fillStyle = '#e8e2d2'; g.fill(); g.stroke(); } }
  else if (c.id === 'sbarra') { scatola(-20, 12, 40, 9, '#5d5650'); g.lineWidth = 7; riga([0, 14], [13, -16]); g.lineWidth = 3.5; g.strokeStyle = '#b9b2a6'; riga([0, 14], [13, -16]); g.strokeStyle = '#2a1d12'; g.lineWidth = 2.4; tondo(13, -17, 6, '#b03a26'); }
  else if (c.id === 'turni') { scatola(-20, -20, 40, 38, '#8a6137'); scatola(-15, -15, 30, 28, '#efe2c0'); g.lineWidth = 2; for (const y of [-8, -1, 6]) riga([-10, y], [10, y]); }
  else if (c.id === 'ruota') { tondo(0, 0, 22, 'rgba(0,0,0,.25)'); g.lineWidth = 6; g.beginPath(); g.arc(0, 0, 19, 0, 7); g.stroke(); g.lineWidth = 3; g.strokeStyle = '#9c8f7c'; g.stroke(); for (let k = 0; k < 6; k++) riga([0, 0], [Math.cos(k * Math.PI / 3) * 18, Math.sin(k * Math.PI / 3) * 18]); g.strokeStyle = '#2a1d12'; g.lineWidth = 2.4; tondo(0, 0, 6, '#b98434'); }
  else return false; return true;
}
