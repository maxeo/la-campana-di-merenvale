window.GUIDA = window.GUIDA || [];
window.GUIDA.push({
  "id": "viaggiare",
  "titolo": "Viaggiare",
  "sottotitolo": "La carta, la strada, il campo e le razioni",
  "passi": [
    {
      "id": "v01", "tipo": "racconto", "titolo": "La carta", "sfondo": "mulattiere.jpg",
      "battute": [
        { "id": "v01a", "umore": "sorriso", "testo": "Dal secondo capitolo, ogni tanto ti si apre la carta. Scegli dove andare e per che strada. Se ce n’è una sola, la trovi già scelta." },
        { "id": "v01b", "umore": "", "testo": "La carta la puoi trascinare e ingrandire. Quando hai deciso, tocca «Parti». Mentre il gruppo cammina, un clic salta l’animazione." }
      ]
    },
    {
      "id": "v02", "tipo": "scheda", "genere": "regola", "titolo": "Prima di partire", "sfondo": "mulattiere.jpg",
      "battute": [
        { "id": "v02a", "umore": "pensieroso", "testo": "Tu prima di partire guarda bene che strada fai. Quella più corta mica è sempre la più tranquilla." }
      ],
      "righe": [
        { "nome": "Tempo e distanza", "valore": "Quanto si cammina, quanti chilometri e quando si arriva" },
        { "nome": "Notti", "valore": "Quante sono, e se in locanda o all’aperto" },
        { "nome": "Razioni", "valore": "Quante ne servono e quante ne avete" },
        { "nome": "Rischio", "valore": "Strada sicura, tranquilla, con qualche rischio o malfamata" }
      ],
      "consigli": [
        "Se c’è una scadenza e arrivereste tardi, la carta vi avvisa.",
        "Quando fra le mete c’è il posto in cui siete, compare «Resta a…»."
      ]
    },
    {
      "id": "v03", "tipo": "scheda", "genere": "regola", "titolo": "Una giornata di cammino", "sfondo": "mulattiere.jpg",
      "battute": [
        { "id": "v03a", "umore": "", "testo": "Di solito camminate otto ore al giorno. Se con un’ora in più arrivate a destinazione o trovate un paese dove dormire, tirate avanti fino a lì." },
        { "id": "v03b", "umore": "preoccupato", "testo": "Puoi forzare la marcia e camminare dieci ore. La carta te lo propone solo se così arrivate un giorno prima." }
      ],
      "righe": [
        { "nome": "Marcia normale", "valore": "8 ore al giorno" },
        { "nome": "Marcia forzata", "valore": "10 ore al giorno" },
        { "nome": "Le ore in più", "valore": "Ognuno fa un tiro salvezza su Costituzione: CD 11 per la nona ora, CD 12 per la decima. Chi fallisce va allo stremo di un livello." },
        { "nome": "In un paese", "valore": "Si mangia e si dorme in locanda, senza spendere monete né razioni. Di notte non succede niente." }
      ],
      "consigli": [
        "Se siete in un paese e mancano due ore o meno alla sera, e la strada da fare è ancora lunga, vi fermate lì.",
        "Di sola marcia forzata non si muore.",
        "Chi forza il passo non cerca da mangiare."
      ]
    },
    {
      "id": "v04", "tipo": "scheda", "genere": "regola", "titolo": "Le razioni", "sfondo": "tavolata.jpg",
      "battute": [
        { "id": "v04a", "umore": "", "testo": "Una razione è la cena di una persona. La prima volta che si apre la carta ne avete per tre giorni." },
        { "id": "v04b", "umore": "pensieroso", "testo": "Si comprano in paese, prima di partire. Per strada chi se la cava meglio in Sopravvivenza cerca qualcosa da mettere in pentola." }
      ],
      "righe": [
        { "nome": "In partenza", "valore": "3 razioni a testa" },
        { "nome": "Prezzo", "valore": "1 moneta a razione. Un privilegio del background fa spendere meno." },
        { "nome": "Quante", "valore": "Da 1 a 5 giorni alla volta, per tutto il gruppo" },
        { "nome": "Cibo trovato", "valore": "Vale solo per la cena di quella sera" }
      ],
      "consigli": [
        "Quante ne restano lo vedi sulla carta, nella scheda e nel taccuino."
      ]
    },
    {
      "id": "v05", "tipo": "bivio", "titolo": "La sera al campo", "sfondo": "campo_notte.jpg",
      "battute": [
        { "id": "v05a", "umore": "", "testo": "Se vi prende la sera fuori paese, montate il campo. A te tocca decidere chi cena e poi se vi fermate a dormire o camminate anche di notte." }
      ],
      "scelte": [
        {
          "id": "v05-1", "testo": "Mangiate tutti e dormite.",
          "subito": "Consumate una razione a testa. La notte vale come riposo lungo.",
          "avanti": ["Chi era allo stremo migliora di un livello."],
          "battuta": { "id": "v05-1a", "testo": "Pancia piena e coperta tirata su. Così si cammina bene anche domani." }
        },
        {
          "id": "v05-2", "testo": "Dividete: mezza razione a testa.",
          "subito": "Consumate la metà. La prima sera nessuno deve tirare.",
          "avanti": [
            "Con mezza razione, dormendo al campo, non si recupera dallo stremo.",
            "La sera dopo, se si mangia ancora a metà, arriva il tiro salvezza su Costituzione."
          ],
          "battuta": { "id": "v05-2a", "testo": "Una volta si può. Alla seconda lo stomaco si fa sentire." }
        },
        {
          "id": "v05-3", "testo": "Qualcuno salta la cena.",
          "subito": "Chi non mangia fa un tiro salvezza su Costituzione, CD 10. In Racconto è CD 5.",
          "avanti": [
            "Chi fallisce va allo stremo di un livello.",
            "Per ogni altra cena saltata di fila la CD sale di 5.",
            "Finché non fa un pasto intero, o non dorme in un paese, non recupera."
          ],
          "battuta": { "id": "v05-3a", "testo": "Se il pane non basta, guarda chi si regge appena in piedi. A quello la cena gliela darei." }
        },
        {
          "id": "v05-4", "testo": "Proseguite senza dormire.",
          "subito": "Ognuno va allo stremo di un livello, senza tiro. Gli elfi no.",
          "avanti": [
            "Dalla seconda notte di fila i livelli sono due. In Racconto resta uno.",
            "Si cammina ancora fino a otto ore, poi si aspetta l’alba.",
            "Non è un riposo: non recuperate niente."
          ],
          "battuta": { "id": "v05-4a", "testo": "Si arriva prima. Ma ci si arriva con le gambe molli." }
        }
      ]
    },
    {
      "id": "v06", "tipo": "scheda", "genere": "regola", "titolo": "Allo stremo", "sfondo": "campo_notte.jpg",
      "battute": [
        { "id": "v06a", "umore": "preoccupato", "testo": "La fame, le notti in piedi e la marcia forzata vi portano allo stremo. I livelli si sommano. Se hai mangiato a sufficienza, col riposo lungo ne togli uno." }
      ],
      "righe": [
        { "nome": "Livello 1", "valore": "Svantaggio alle prove" },
        { "nome": "Livello 2", "valore": "Velocità dimezzata" },
        { "nome": "Livello 3", "valore": "Svantaggio ai tiri per colpire e ai tiri salvezza" },
        { "nome": "Livello 4", "valore": "Punti ferita massimi dimezzati" },
        { "nome": "Livello 5", "valore": "Velocità zero" },
        { "nome": "Livello 6", "valore": "Si crolla: resta 1 punto ferita, al livello 5. In «Senza ritorno» si muore." }
      ],
      "consigli": [
        "In Racconto il viaggio non porta oltre il livello 3.",
        "Prima che qualcuno rischi di crollare o morire, il gioco chiede conferma.",
        "In «Senza ritorno», se muore un compagno lo perdi. Se muori tu, la partita finisce."
      ]
    },
    {
      "id": "v07", "tipo": "racconto", "titolo": "Qualcosa vi ferma", "sfondo": "mulattiere.jpg",
      "battute": [
        { "id": "v07a", "umore": "sorriso", "testo": "Se vi capita qualcosa per strada o di notte al campo, tiri due dadi da dieci. Uno per le decine, l’altro per le unità. Viene fuori un numero da 1 a 100." },
        { "id": "v07b", "umore": "pensieroso", "testo": "E adesso che vi capita? Dipende anche dalla strada, dall’ora e dalla difficoltà. Lo scopri appena hai tirato. Se esce 1 o 100, quel che vi succede capita una volta sola e lascia il segno." },
        { "id": "v07c", "umore": "", "testo": "Se vi svegliano una volta, giratevi dall’altra parte e riprendete sonno. Il riposo lungo vale lo stesso. Se vi svegliano un’altra volta, vale solo come riposo breve." }
      ]
    },
    {
      "id": "v08", "tipo": "scheda", "genere": "regola", "titolo": "Il diario e la via di casa", "sfondo": "riva.jpg",
      "battute": [
        { "id": "v08a", "umore": "", "testo": "Nel taccuino c’è il diario dei viaggi. E se ci ripensi per strada, puoi tornare indietro." }
      ],
      "righe": [
        { "nome": "Diario dei viaggi", "valore": "Giorno, ora, strada e che cosa è successo, con il numero uscito" },
        { "nome": "Tornare indietro", "valore": "Quando siete fermi sulla carta, lungo la strada, tocca «Torna a…». Sotto c’è scritto quanto ci vuole." }
      ],
      "consigli": [
        "Si rifà la stessa strada, e può ancora capitare qualcosa.",
        "Se quello che è successo vi ha fatto cambiare strada, non si torna indietro."
      ]
    }
  ]
});
