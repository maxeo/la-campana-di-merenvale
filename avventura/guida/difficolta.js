window.GUIDA = window.GUIDA || [];
window.GUIDA.push({
  "id": "difficolta",
  "titolo": "La difficoltà",
  "sottotitolo": "Quattro livelli, da scegliere e da cambiare",
  "passi": [
    {
      "id": "d01", "tipo": "racconto", "titolo": "Quanto dev’essere difficile?", "sfondo": "tetti.jpg",
      "battute": [
        { "id": "d01a", "umore": "sorriso", "testo": "Quando cominci una partita scegli fra quattro livelli. Se non tocchi niente, resta Equilibrata." },
        { "id": "d01b", "umore": "", "testo": "Lì scegli anche fra «Normale» e «Senza ritorno». La difficoltà ti dice quanto sarà dura. Qui decidi se puoi tornare sui tuoi passi e rifare una scelta." }
      ]
    },
    {
      "id": "d02", "tipo": "bivio", "titolo": "I quattro livelli", "sfondo": "tetti.jpg",
      "battute": [
        { "id": "d02a", "umore": "", "testo": "Tocca un livello e guarda che cosa cambia." }
      ],
      "scelte": [
        {
          "id": "d02-1", "testo": "Racconto",
          "subito": "Per chi vuole seguire la storia più che combattere.",
          "avanti": [
            "I nemici hanno meno punti ferita e −2 ai tiri per colpire, rispetto ai loro numeri di base.",
            "A ogni scontro il gruppo comincia con 4 punti ferita temporanei.",
            "Fuori dagli scontri la CD delle prove scende di 2.",
            "In viaggio capita meno spesso qualcosa. Lo stremo si ferma al livello 3, la CD per la cena saltata parte da 5 e una notte in piedi costa sempre un livello."
          ],
          "battuta": { "id": "d02-1a", "testo": "Per godersi la storia senza stare troppo in pensiero." }
        },
        {
          "id": "d02-2", "testo": "Equilibrata",
          "chi": "di partenza",
          "subito": "Storia e scontri alla pari. Consigliata.",
          "avanti": [
            "Negli scontri e nelle prove valgono i numeri pensati per giocare: in qualche scontro i nemici sono un po’ più robusti e precisi.",
            "In viaggio lo stremo arriva fino al livello 6.",
            "La CD per la cena saltata parte da 10. Dalla seconda notte in piedi di fila si prendono due livelli."
          ],
          "battuta": { "id": "d02-2a", "testo": "Se è la prima volta, parti da qui." }
        },
        {
          "id": "d02-3", "testo": "Tattica",
          "subito": "Per chi ama combattere e ragionare a ogni turno.",
          "avanti": [
            "Rispetto a Equilibrata i nemici hanno più punti ferita e, di solito, colpiscono più spesso e fanno un po’ più male.",
            "Chi ragiona, o caccia in branco, sceglie il bersaglio. Gli arcieri cercano di tenersi lontani.",
            "In certi scontri ci sono nemici in più.",
            "Le prove restano uguali. In viaggio capita più spesso qualcosa."
          ],
          "battuta": { "id": "d02-3a", "testo": "Guarda dove ti metti e non lasciare indietro nessuno. I nemici se ne accorgono." }
        },
        {
          "id": "d02-4", "testo": "Implacabile",
          "subito": "Per chi vuole scontri duri: ogni errore costa.",
          "avanti": [
            "Di solito i nemici colpiscono ancora più spesso. Gli umanoidi provano più di frequente ad atterrarti, afferrarti o spingerti.",
            "In certi scontri arrivano rinforzi.",
            "Fuori dagli scontri la CD delle prove sale di 1.",
            "In viaggio capita ancora più spesso qualcosa."
          ],
          "battuta": { "id": "d02-4a", "testo": "Lo dice il nome. Prima di partire, controlla la borsa del pane." }
        }
      ]
    },
    {
      "id": "d03", "tipo": "scheda", "genere": "regola", "titolo": "Cambiare a partita iniziata", "sfondo": "tetti.jpg",
      "battute": [
        { "id": "d03a", "umore": "pensieroso", "testo": "Ci hai ripensato? Apri il menu di pausa e tocca «Difficoltà». Il cambio vale subito. Se stai combattendo, vale da fine scontro." }
      ],
      "righe": [
        { "nome": "Dove", "valore": "Menu di pausa, «Difficoltà»" },
        { "nome": "Scontro già cominciato", "valore": "Finisce com’è: il livello nuovo vale dopo" },
        { "nome": "Senza ritorno", "valore": "Il livello si sceglie all’inizio e non cambia più" }
      ],
      "consigli": [
        "I numeri di nemici e prove che leggi in questa guida sono quelli di Equilibrata.",
        "A Tattica e Implacabile alcuni scontri hanno più nemici di quelli che racconto."
      ]
    }
  ]
});
