window.GUIDA = window.GUIDA || [];
window.GUIDA.push({
  "id": "fede",
  "titolo": "Fede e allineamento",
  "sottotitolo": "Il tuo dio, i suoi precetti e il tuo carattere",
  "passi": [
    {
      "id": "g01", "tipo": "racconto", "titolo": "In che cosa credi", "sfondo": "piazza.jpg",
      "battute": [
        { "id": "g01a", "umore": "sorriso", "testo": "Quando crei il tuo personaggio, fra le caratteristiche e il background c’è il passo «Fede». Lì scegli due cose: il tuo dio e il tuo allineamento." },
        { "id": "g01b", "umore": "pensieroso", "testo": "Per un paladino o un chierico il dio dà i poteri, e può anche toglierli. Per tutti gli altri fa parte del carattere." }
      ]
    },
    {
      "id": "g02", "tipo": "scheda", "genere": "regola", "titolo": "Come si sceglie il dio", "sfondo": "piazza.jpg",
      "battute": [
        { "id": "g02a", "umore": "", "testo": "Gli dèi sono divisi in sette gruppi. Tocca un gruppo e poi un nome: sotto leggi di che cosa si occupa e i suoi tre precetti." }
      ],
      "simboli": [
        { "id": "sole", "nome": "Santa Maren" },
        { "id": "pelor", "nome": "Pelor" },
        { "id": "mystra", "nome": "Mystra" },
        { "id": "n_odino", "nome": "Odino" },
        { "id": "g_zeus", "nome": "Zeus" },
        { "id": "e_osiride", "nome": "Osiride" },
        { "id": "c_dagda", "nome": "Dagda" }
      ],
      "righe": [
        { "nome": "Quanti", "valore": "96 divinità, più Ao nel Pantheon classico e nei Forgotten Realms" },
        { "nome": "I sette gruppi", "valore": "Di queste terre, Pantheon classico, Forgotten Realms e altri, norrene, greche, egizie e celtiche" },
        { "nome": "Paladino e chierico", "valore": "Hanno sempre un dio. Non possono scegliere Ao, che non dà poteri." },
        { "nome": "Druido", "valore": "Può avere un dio o nessuno, ma non Ao" },
        { "nome": "Le altre classi", "valore": "Un dio, «Nessuna divinità» o Ao, che sta sopra gli altri dèi: lo puoi pregare, ma non risponde e non dà poteri" }
      ],
      "consigli": [
        "I precetti sono le tre cose che il tuo dio ti chiede di rispettare. Leggili prima di scegliere.",
        "Se il tuo background parte dal santuario, l’inizio dipende dal dio. Chi segue Santa Maren custodisce il santuario.",
        "Per gli altri dèi c’è un inizio diverso, secondo che il dio sia buono, neutrale o malvagio. Senza un dio, o con Ao, vale quello neutrale."
      ]
    },
    {
      "id": "g03", "tipo": "scheda", "genere": "regola", "titolo": "Chi rischia i poteri", "sfondo": "ospizio.jpg",
      "battute": [
        { "id": "g03a", "umore": "", "testo": "Solo paladini e chierici rispondono al loro dio di quello che fanno. Gli altri non perdono niente." }
      ],
      "righe": [
        { "nome": "Paladino e chierico", "valore": "Una scelta contro i precetti è una colpa, e può costare dei poteri" },
        { "nome": "Le altre classi", "valore": "Nessuna colpa e nessun potere da perdere. In qualche scena la tua fede si fa notare." },
        { "nome": "Nella scheda", "valore": "Paladini e chierici vedono i precetti, come stanno col loro dio e che cosa fare" }
      ],
      "consigli": [
        "Vale anche per le fedi malvagie: il loro dio non punisce la cattiveria, punisce chi non rispetta i suoi precetti.",
        "La storia si può finire anche senza il favore del tuo dio."
      ]
    },
    {
      "id": "g04", "tipo": "bivio", "titolo": "L’avviso su una scelta", "sfondo": "ospizio.jpg",
      "battute": [
        { "id": "g04a", "umore": "preoccupato", "testo": "Se una scelta offende il tuo dio, lo leggi sotto la scelta, prima di toccarla. Dice se la colpa è lieve o grave e che cosa ti succederà." },
        { "id": "g04b", "umore": "", "testo": "Tocca un caso e guarda che cosa cambia." }
      ],
      "scelte": [
        {
          "id": "g04-1", "testo": "Una colpa lieve, mentre sei in grazia.",
          "subito": "Ricevi un’ammonizione. Nell’avviso è un triangolo vuoto.",
          "avanti": [
            "Il paladino non può usare Incanalare divinità. Se non ha ancora quel potere, per ora non perde niente.",
            "Il chierico ha uno slot in meno, del livello più alto che ha. Almeno uno gli resta sempre.",
            "Un’altra colpa, anche lieve, ti fa cadere in disgrazia."
          ],
          "battuta": { "id": "g04-1a", "testo": "È un richiamo. Conviene rimediare prima di farne un’altra." }
        },
        {
          "id": "g04-2", "testo": "Una colpa grave, o un’altra dopo l’ammonizione.",
          "subito": "Cadi in disgrazia e il simbolo si spegne. La colpa grave nell’avviso è un ottagono pieno.",
          "avanti": [
            "Perdi Incanalare divinità, Imposizione delle mani e Punizione divina, se li hai.",
            "Perdi gli incantesimi di dominio o del giuramento.",
            "Ti restano i trucchetti e metà degli slot di ogni livello, arrotondata per eccesso."
          ],
          "battuta": { "id": "g04-2a", "testo": "Qui si sente. Leggi bene l’avviso, prima di toccare la scelta." }
        },
        {
          "id": "g04-3", "testo": "Scelgo lo stesso e la prova va male.",
          "subito": "La colpa vale lo stesso: conta quello che hai voluto fare.",
          "avanti": [
            "I poteri cambiano quando finisce la scena, mai in mezzo a uno scontro.",
            "Se rifai la stessa colpa, conta di nuovo."
          ],
          "battuta": { "id": "g04-3a", "testo": "Il dado decide se ti riesce. Che ci hai provato, il tuo dio lo sa lo stesso." }
        }
      ]
    },
    {
      "id": "g05", "tipo": "scheda", "genere": "regola", "titolo": "Come si rimedia", "sfondo": "carro_cambi.jpg",
      "battute": [
        { "id": "g05a", "umore": "", "testo": "Per rimediare cerca il carro dei cambi. Lo trovi a Brel, a Sottoporto, fra le case di Pietragrigia e a Velhaven." },
        { "id": "g05b", "umore": "pensieroso", "testo": "Nella scheda c’è scritto il prossimo passo. Per tornare in grazia devi rinunciare a qualcosa." }
      ],
      "righe": [
        { "nome": "Dopo un’ammonizione", "valore": "Restituisci il dovuto, rinunci al prossimo riposo lungo e copri il turno di chi hai danneggiato" },
        { "nome": "In disgrazia, primo", "valore": "Ripari al danno con chi l’ha subito" },
        { "nome": "Secondo", "valore": "Cedi un premio, o rinunci al prossimo riposo lungo" },
        { "nome": "Terzo", "valore": "Compi il rito, con una prova di Religione. Se va male puoi riprovare." }
      ],
      "consigli": [
        "Quando rinunci al riposo lungo, quella notte nessuno del gruppo recupera le forze.",
        "Una nuova colpa durante la penitenza la fa ricominciare da capo."
      ]
    },
    {
      "id": "g06", "tipo": "scheda", "genere": "regola", "titolo": "Un nuovo dio", "sfondo": "carro_cambi.jpg",
      "battute": [
        { "id": "g06a", "umore": "preoccupato", "testo": "Se sei in disgrazia puoi anche lasciare il tuo dio e cercarne un altro. È la strada più difficile." },
        { "id": "g06b", "umore": "", "testo": "Appena rinunci ti restano solo i trucchetti e gli incantesimi della tua razza, fino al nuovo voto." }
      ],
      "simboli": [
        { "id": "pelor", "nome": "Pelor" },
        { "id": "nerull", "nome": "Nerull" },
        { "id": "fharlanghn", "nome": "Fharlanghn" },
        { "id": "hextor", "nome": "Hextor" }
      ],
      "righe": [
        { "nome": "1. Il garante", "valore": "Scegli chi risponde di te, fra i fedeli che hai incontrato" },
        { "nome": "2. Il turno", "valore": "Lavori secondo i precetti del nuovo dio" },
        { "nome": "3. La prova", "valore": "Una prova difficile, diversa per ogni dio. Se va male puoi riprovare." },
        { "nome": "4. Il voto", "valore": "Recuperi i poteri e prendi il nuovo simbolo" }
      ],
      "consigli": [
        "Col nuovo dio cominci da ammonito.",
        "Già durante il percorso rispondi ai nuovi precetti. Se ne violi uno, ripeti il turno col garante.",
        "Il vecchio dio ti lascia sul palmo un segno che non va via."
      ]
    },
    {
      "id": "g07", "tipo": "scheda", "genere": "regola", "titolo": "L’allineamento", "sfondo": "tavolata.jpg",
      "battute": [
        { "id": "g07a", "umore": "sorriso", "testo": "L’allineamento che scegli alla creazione è solo il punto di partenza. Poi lo spostano le tue scelte." },
        { "id": "g07b", "umore": "", "testo": "Contano i gesti che dicono chi sei: aiutare a tue spese, mentire, rubare, minacciare, mantenere la parola." }
      ],
      "righe": [
        { "nome": "I nove", "valore": "Legale, neutrale o caotico; buono, neutrale o malvagio" },
        { "nome": "Quando cambia", "valore": "Di solito dopo diverse scelte nella stessa direzione. Compare un avviso e resta nel diario." },
        { "nome": "Nella scheda", "valore": "Il segno pieno è dove sei adesso, il cerchio vuoto dove sei partito" },
        { "nome": "Che cosa cambia", "valore": "Alcune scelte compaiono solo a chi ha preso una certa strada. Le regole non cambiano." }
      ],
      "consigli": [
        "Paladini e chierici, alla creazione, possono distare al massimo un passo dall’allineamento del loro dio. Le altre classi scelgono liberamente.",
        "Una domanda, una battuta o un po’ di prudenza non spostano niente.",
        "L’allineamento non toglie poteri: quelli dipendono dai precetti del tuo dio.",
        "I compagni hanno il loro, che non cambia."
      ]
    }
  ]
});
