window.GUIDA = window.GUIDA || [];
window.GUIDA.push({
  "id": "fontana",
  "titolo": "La fontana",
  "sottotitolo": "La piazza di Brel raccontata da Tessa Ago",
  "mappa": [
    {
      "id": "vasca",
      "nome": "La fontana",
      "x": 48,
      "y": 46
    },
    {
      "id": "figli",
      "nome": "I miei figli",
      "x": 40,
      "y": 68
    },
    {
      "id": "cordaio",
      "nome": "Il cordaio",
      "x": 65,
      "y": 32
    },
    {
      "id": "fornaia",
      "nome": "La fornaia",
      "x": 73,
      "y": 61
    },
    {
      "id": "vecchio",
      "nome": "Il pescatore",
      "x": 52,
      "y": 82
    },
    {
      "id": "banco",
      "nome": "Le pentole",
      "x": 23,
      "y": 18
    },
    {
      "id": "letto",
      "nome": "L’ospizio",
      "x": 87,
      "y": 88
    }
  ],
  "passi": [
    {
      "id": "f01",
      "tipo": "racconto",
      "titolo": "Le dieci e sette",
      "luogo": "vasca",
      "sfondo": "piazza.jpg",
      "nodi": [
        "rintocco"
      ],
      "battute": [
        {
          "id": "f01a",
          "umore": "pensieroso",
          "testo": "Ti ricordi da che parte guardavi quando s’è rotto il bicchiere? Io guardavo l’ago con cui cucio le reti. Lo tenevo fra due dita, ma appena allentavo la presa la punta si girava verso il mare."
        },
        {
          "id": "f01b",
          "umore": "preoccupato",
          "testo": "Poi s’è sentita la campana. L’acqua s’è fatta grigia e una mano ha preso il bordo da sotto. Se eri Fenwald, hai avuto il tempo di segnare l’ora. Le dieci e sette. La matita tremava."
        }
      ],
      "figure": [
        {
          "img": "bastiano.avif",
          "dove": "destra"
        }
      ]
    },
    {
      "id": "f02",
      "tipo": "bivio",
      "titolo": "La prima cosa che hai fatto",
      "luogo": "vasca",
      "sfondo": "piazza.jpg",
      "nodi": [
        "rintocco"
      ],
      "battute": [
        {
          "id": "f02a",
          "umore": "",
          "testo": "Un ladro può cercare la via di fuga. Poi, come tutti, sceglie fra tre gesti. Alla cisterna rivedi il tuo."
        }
      ],
      "scelte": [
        {
          "id": "f02-1",
          "testo": "Grido di allontanarsi.",
          "subito": "Metà della piazza obbedisce. Gli altri si girano.",
          "avanti": [
            "Le due persone più vicine alla vasca sono già fuori, ma gli annegati vengono verso di te.",
            "Alla conca della cisterna il tuo grido copre tutte le voci."
          ],
          "battuta": {
            "id": "f02-1a",
            "testo": "Metà della piazza si gira. Anch’io vorrei vedere chi grida."
          },
          "segno": {
            "primo": "voce"
          }
        },
        {
          "id": "f02-2",
          "testo": "Conto chi è rimasto.",
          "subito": "Individui tutti e sette quelli rimasti indietro.",
          "avanti": [
            "Ogni compagno comincia accanto a una persona diversa.",
            "Alla conca ti riconosci dal movimento delle labbra."
          ],
          "battuta": {
            "id": "f02-2a",
            "testo": "Guarda anche dietro la vasca. Dei miei quattro è rimasto solo Nico. Gli altri sono già dietro i carri."
          },
          "segno": {
            "primo": "conto"
          }
        },
        {
          "id": "f02-3",
          "testo": "Metto mano alle armi.",
          "subito": "Ti alzi e arretri di due passi. I primi annegati perdono il primo turno.",
          "avanti": [
            "Alla conca ti vedi avanzare mentre gli altri arretrano."
          ],
          "battuta": {
            "id": "f02-3a",
            "testo": "Ti fai spazio. Per colpire aspetti il tuo turno."
          },
          "segno": {
            "primo": "armi"
          }
        }
      ]
    },
    {
      "id": "f03",
      "tipo": "racconto",
      "titolo": "Chi viene alla vasca",
      "luogo": "vasca",
      "sfondo": "piazza.jpg",
      "nodi": [
        "rintocco",
        "fontana"
      ],
      "battute": [
        {
          "id": "f03a",
          "umore": "",
          "testo": "Vengono Fenwald, Sera e Pizzik. Se sei uno di loro, ti ho già contato. Si aggiunge Hilde, oppure Renzo se giochi un ladro o un chierico."
        },
        {
          "id": "f03b",
          "umore": "sorriso",
          "testo": "Con Kaelos in piazza cambia il turno. Alla vasca va lui. Hilde o Renzo portano i bambini dietro i carri. Li ritrovi a cose fatte, anche se ti tocca riaprire gli occhi all’ospizio."
        }
      ],
      "figure": [
        {
          "img": "fenwald.avif",
          "dove": "sinistra"
        },
        {
          "img": "sera.avif",
          "dove": "destra"
        },
        {
          "img": "pizzik.avif",
          "dove": "centro"
        }
      ]
    },
    {
      "id": "f04",
      "tipo": "scheda",
      "titolo": "Dove correvano tutti",
      "luogo": "figli",
      "sfondo": "piazza.jpg",
      "nodi": [
        "fontana"
      ],
      "battute": [
        {
          "id": "f04a",
          "umore": "preoccupato",
          "testo": "Voi partite a sinistra. Nico, Lina e Tito sono dalla vostra parte. Io sono appena sotto la vasca. Più giù c’è il pescatore. Per il cordaio devi passare di sopra. Se fai il giro di sotto, arrivi dalla fornaia."
        },
        {
          "id": "f04b",
          "umore": "",
          "testo": "Mandane uno per parte fin dal primo turno. Per tirar via qualcuno basta l’azione bonus, quindi puoi Scattare e farlo lo stesso. Se l’hai già usata, ti costa l’azione."
        }
      ],
      "figure": [
        {
          "img": "cordaio.avif",
          "dove": "sinistra"
        },
        {
          "img": "fornaia.avif",
          "dove": "destra"
        }
      ],
      "genere": "perdibile",
pianta: {"celle": ["######..########..######", "#......................#", "#..BBB..........BBB....#", "#......................#", ".......%...............#", "..........FFF.....B.....", "#.........FFF.....B.....", "#.........FFF..........#", "#....................%.#", "#..BB..............BB..#", "#......................#", "#......%........%......#", "#......................#", "#######..######..#######"], "segni": [{"tipo": "gruppo", "x": 5, "y": 7}, {"tipo": "gruppo", "x": 4, "y": 5}, {"tipo": "gruppo", "x": 5, "y": 10}, {"tipo": "gruppo", "x": 3, "y": 8}, {"tipo": "nemico", "nome": "Annegato", "x": 13, "y": 6}, {"tipo": "nemico", "nome": "Annegato", "x": 11, "y": 8}, {"tipo": "civile", "nome": "Tessa", "x": 9, "y": 9}, {"tipo": "civile", "nome": "Nico", "x": 7, "y": 10}, {"tipo": "civile", "nome": "Cordaio", "x": 15, "y": 4}, {"tipo": "civile", "nome": "Lina", "x": 8, "y": 3}, {"tipo": "civile", "nome": "Fornaia", "x": 17, "y": 8}, {"tipo": "civile", "nome": "Tito", "x": 8, "y": 12}, {"tipo": "civile", "nome": "Pescatore", "x": 12, "y": 11}, {"tipo": "cosa", "nome": "Pentole", "x": 5, "y": 2}]},
      "righe": [
        {
          "nome": "Tessa",
          "valore": "Appena sotto la vasca, a sinistra"
        },
        {
          "nome": "Nico",
          "valore": "A sinistra, vicino a voi"
        },
        {
          "nome": "Cordaio",
          "valore": "In alto a destra"
        },
        {
          "nome": "Lina",
          "valore": "In alto a sinistra, oltre le pentole"
        },
        {
          "nome": "Fornaia",
          "valore": "A destra, poco più in basso"
        },
        {
          "nome": "Tito",
          "valore": "In basso a sinistra"
        },
        {
          "nome": "Pescatore",
          "valore": "Sotto la vasca"
        }
      ],
      "consigli": [
        "Se torniamo a casa tutti e sette e noi quattro grandi siamo illesi, nell’epilogo cantiamo sulla panca. Con uno di noi ferito, la sua famiglia può cambiare strada."
      ]
    },
    {
      "id": "f05",
      "tipo": "racconto",
      "titolo": "Una mano al colletto",
      "luogo": "cordaio",
      "sfondo": "piazza.jpg",
      "nodi": [
        "fontana"
      ],
      "battute": [
        {
          "id": "f05a",
          "umore": "",
          "testo": "Arriva accanto a qualcuno e usa l’azione bonus per metterlo in salvo. Basta quella. Niente dadi. Ne porti via uno alla volta: se prendi me, Nico resta in piazza. Ognuno si ricorda chi l’ha preso per il colletto."
        },
        {
          "id": "f05b",
          "umore": "triste",
          "testo": "Se arriva prima uno schianto, il primo colpo ferisce. Chi è ferito resta lì e lo puoi ancora portare via. Il secondo colpo uccide. Vale per tutti e sette. Corri prima da chi ha già preso un colpo."
        }
      ],
      "figure": [
        {
          "img": "cordaio.avif",
          "dove": "destra"
        }
      ]
    },
    {
      "id": "f06",
      "tipo": "scheda",
      "titolo": "Quelli che grondano",
      "luogo": "vasca",
      "sfondo": "piazza.jpg",
      "nodi": [
        "fontana"
      ],
      "battute": [
        {
          "id": "f06a",
          "umore": "preoccupato",
          "testo": "Uno esce a destra, l’altro sotto la vasca. Il terzo arriva al terzo round, o appena i primi due sono a terra. Camminano piano. Cercano il più vicino, compresa la gente del mercato. A pari distanza, di solito fra te e il cordaio vengono a cercare te. In Implacabile, invece, vengono a cercare noi."
        },
        {
          "id": "f06b",
          "umore": "",
          "testo": "Quando ne mandi uno a zero, guarda se resta giù. Può fare un tiro salvezza su Costituzione e tenersi un punto ferita. Più forte è stata la botta, più gli costa. Con un colpo critico o danni radiosi gli togli anche quel tiro."
        }
      ],
      "figure": [
        {
          "img": "annegato.avif",
          "dove": "sinistra"
        },
        {
          "img": "annegato.avif",
          "dove": "destra"
        }
      ],
      "genere": "nemico",
      "righe": [
        {
          "nome": "Ciascun annegato",
          "valore": "22 punti ferita · Classe Armatura 8"
        },
        {
          "nome": "Movimento",
          "valore": "4 caselle · portata 1"
        },
        {
          "nome": "Schianto",
          "valore": "+3 al tiro per colpire · 1d6 + 1 danni contundenti"
        },
        {
          "nome": "Tenacia dei non morti",
          "valore": "Costituzione, CD 5 + danni subiti"
        },
        {
          "nome": "Immunità",
          "valore": "Danni da veleno e condizione avvelenato"
        }
      ],
      "consigli": [
        "Per vincere abbattili tutti, anche il terzo, mentre almeno uno dei tuoi ha ancora punti ferita.",
        "Se vinci, chi è ancora in piazza è salvo."
      ]
    },
    {
      "id": "f07",
      "tipo": "racconto",
      "titolo": "Quaranta pentole",
      "luogo": "banco",
      "sfondo": "piazza.jpg",
      "nodi": [
        "fontana"
      ],
      "battute": [
        {
          "id": "f07a",
          "umore": "sorriso",
          "testo": "Sopra di voi, a sinistra, c’è il banco delle pentole. Accostati e spendi un’azione per rovesciarlo. Quaranta pentole. Le sentono tutti."
        },
        {
          "id": "f07b",
          "umore": "",
          "testo": "Al loro turno gli annegati cercano di raggiungere il fracasso. Finiscono il turno senza dare lo schianto, anche se al banco non ci arrivano. Poi se ne scordano. Approfittane per attraversare la piazza. Il banco lo rovesci una volta sola."
        }
      ],
      "figure": [
        {
          "img": "annegato.avif",
          "dove": "destra"
        }
      ]
    },
    {
      "id": "f08",
      "tipo": "scheda",
      "titolo": "La rete dei miei figli",
      "luogo": "figli",
      "sfondo": "piazza_dopo.jpg",
      "nodi": [
        "fontana",
        "famiglie"
      ],
      "battute": [
        {
          "id": "f08a",
          "umore": "",
          "testo": "Al cambio di round, se qualcuno dei tuoi ha metà dei punti ferita o meno, i miei lanciano la rete. Sempre che non l’abbia già lanciata io. Prendono l’annegato più vicino a uno dei vostri. Se manchiamo io o Nico, però, nessuno la tira."
        },
        {
          "id": "f08b",
          "umore": "sorriso",
          "testo": "Colpiscilo adesso che hai vantaggio. Al suo turno spende l’azione per liberarsi. Se gli va male, ritenta al turno dopo. La rete si lancia una volta sola."
        }
      ],
      "figure": [
        {
          "img": "annegato.avif",
          "dove": "destra"
        }
      ],
      "genere": "prova",
      "righe": [
        {
          "nome": "Trattenuto",
          "valore": "Velocità 0 · svantaggio ai suoi tiri per colpire"
        },
        {
          "nome": "Liberarsi",
          "valore": "Prova di Forza, CD 12"
        }
      ],
      "consigli": [
        "Se al mercato mi hai dato una mano con la rete e sono ancora in piazza, la lancio io appena comincia lo scontro. Se hai gridato, potrei essere già fuori. È la stessa rete: dopo non ce n’è un’altra.",
        "Se io e Nico siamo vivi e avete salvato uno di noi, ti parlo della rete dopo lo scontro, se l’abbiamo usata.",
        "Se siamo vivi tutti e due e hai portato via me o Nico, i miei possono incidere il tuo nome sul remo. Se è stato un compagno, posso rifare i colletti con le prese di spago."
      ]
    },
    {
      "id": "f09",
      "tipo": "racconto",
      "titolo": "La pera in mezzo all’acqua",
      "luogo": "vasca",
      "sfondo": "piazza_dopo.jpg",
      "nodi": [
        "fontana_dopo"
      ],
      "battute": [
        {
          "id": "f09a",
          "umore": "",
          "testo": "Se hai vinto, l’acqua torna chiara dai bordi. In mezzo galleggia una pera. Bastiano regola i conti solo se ci siamo ancora tutti. Avevi scommesso sul primo bicchiere? Ti dà una moneta. Sull’ultimo, gliene devi una."
        },
        {
          "id": "f09b",
          "umore": "pensieroso",
          "testo": "A cena portiamo le sedie da casa se ci sono tutti i bambini e manca al massimo uno di noi grandi. Il cordaio o il pescatore, col braccio nella stecca, seguono i discorsi dalla finestra. Alla veglia non li vedi lì."
        }
      ],
      "figure": [
        {
          "img": "bastiano.avif",
          "dove": "destra"
        }
      ]
    },
    {
      "id": "f10",
      "tipo": "bivio",
      "titolo": "Dove guardi per prima cosa",
      "luogo": "vasca",
      "sfondo": "piazza_dopo.jpg",
      "nodi": [
        "fontana_dopo"
      ],
      "battute": [
        {
          "id": "f10a",
          "umore": "",
          "testo": "Dopo la vittoria passi comunque dalle famiglie. Cambia quel che raccontano a Tea. Prova a presentarti all’ospizio dicendo che sei della fontana."
        }
      ],
      "scelte": [
        {
          "id": "f10-1",
          "testo": "Cerco chi ha bisogno d’aiuto.",
          "subito": "Vai subito dai vivi.",
          "avanti": [
            "Se i bambini sono tutti vivi, Tea ti dice che ha saputo chi hai guardato per primo."
          ],
          "battuta": {
            "id": "f10-1a",
            "testo": "Tea lo viene a sapere prima che tu arrivi. I feriti li portiamo dritti da lei, sulle imposte delle botteghe."
          },
          "segno": {
            "dopo": "vivi"
          }
        },
        {
          "id": "f10-2",
          "testo": "Mi metto davanti agli annegati.",
          "subito": "Tieni d’occhio le famiglie da lì.",
          "avanti": [
            "Se le avete mandato dei feriti, Tea può ricordartelo. Se manca un bambino, ti chiede due secchi d’acqua."
          ],
          "battuta": {
            "id": "f10-2a",
            "testo": "Da lì vedi ancora tutti. Per sollevare la vela hai tempo, prima passi da noi."
          },
          "segno": {
            "dopo": "morti"
          }
        },
        {
          "id": "f10-3",
          "testo": "Mi siedo per terra.",
          "subito": "Ti fermi sul selciato bagnato.",
          "avanti": [
            "Tea risponde come se fossi andato davanti ai morti. Sederti non cambia altro."
          ],
          "battuta": {
            "id": "f10-3a",
            "testo": "Ti bagni il fondo dei calzoni. Per Tea è come se avessi guardato i morti."
          },
          "segno": {
            "dopo": "no",
            "persa_fontana": 0
          }
        }
      ]
    },
    {
      "id": "f11",
      "tipo": "racconto",
      "titolo": "Uno stivale sotto lo sgabello",
      "luogo": "letto",
      "sfondo": "ospizio_letto.jpg",
      "nodi": [
        "fontana_persa"
      ],
      "battute": [
        {
          "id": "f11a",
          "umore": "preoccupato",
          "testo": "Tutti a zero punti ferita? Avete perso. La gente del mercato ci mette la rete e Bastiano una panca. Quando la campana tace, gli annegati si fermano. Se sto bene e Nico è vivo, ti trascino fuori per uno stivale. Altrimenti ci pensa Bastiano."
        },
        {
          "id": "f11b",
          "umore": "triste",
          "testo": "Se giochi Senza ritorno e muori, finisce lì. Se muore un compagno, lo perdi. Se invece ti svegli da Tea, puoi chiederle chi ti ha portato. Lo stivale è sotto lo sgabello."
        },
        {
          "id": "f11c",
          "umore": "triste",
          "testo": "Salti i conti con Bastiano. Quel che è successo alla famiglia lo vedi quando torni alla vela. Chi hai portato via è salvo. Chi era ferito ed è rimasto in piazza, no. La raccolta è di cinquanta monete d’oro, dieci in meno per ogni adulto morto. Se manca un bambino, va alla famiglia. Per il viaggio ve ne offrono dieci."
        }
      ],
      "figure": [
        {
          "img": "tea.avif",
          "dove": "destra"
        }
      ]
    },
    {
      "id": "f12",
      "tipo": "bivio",
      "titolo": "A Tea serve il letto",
      "luogo": "letto",
      "sfondo": "ospizio_letto.jpg",
      "nodi": [
        "fontana_persa"
      ],
      "battute": [
        {
          "id": "f12a",
          "umore": "",
          "testo": "Puoi chiedere qualcosa per la testa. Ti lascia il cuscino ancora un momento. Appena ti reggi in piedi torni in piazza, direttamente alla vela."
        }
      ],
      "figure": [
        {
          "img": "tea-pensieroso.avif",
          "dove": "destra"
        }
      ],
      "scelte": [
        {
          "id": "f12-1",
          "testo": "Rifaccio il letto.",
          "subito": "Tea ti corregge un angolo.",
          "avanti": [
            "Al ritorno all’ospizio il letto è occupato e riconosci la piega."
          ],
          "battuta": {
            "id": "f12-1a",
            "testo": "Tornando riconosci l’angolo che ha rimboccato Tea."
          },
          "segno": {
            "letto": "rifatto"
          }
        },
        {
          "id": "f12-2",
          "testo": "Lascio il letto sfatto.",
          "subito": "Tea ci fa sdraiare subito un altro malato.",
          "avanti": [
            "Tornando ricordi che Tea ha visto le lenzuola. Nessun’altra conseguenza."
          ],
          "battuta": {
            "id": "f12-2a",
            "testo": "Il letto serve subito. Tea ci mette già un altro."
          },
          "segno": {
            "letto": "sfatto"
          }
        }
      ]
    },
    {
      "id": "f13",
      "tipo": "racconto",
      "titolo": "Quattro colletti",
      "luogo": "figli",
      "sfondo": "piazza_dopo.jpg",
      "nodi": [
        "famiglie"
      ],
      "battute": [
        {
          "id": "f13a",
          "umore": "pensieroso",
          "testo": "Se io e Nico siamo vivi e hai tirato via me o lui, portami pure quel vestito. Anche fra dieci anni. Se in un’altra casa manca qualcuno, metto i miei quattro in fila per altezza. Anche se li ho già contati, li conto di nuovo."
        },
        {
          "id": "f13b",
          "umore": "",
          "testo": "Se è stato Pizzik a salvarmi e Nico è qui con me, gli sistemo il panciotto. Se io e Nico ce la siamo cavata da soli, il piccolo zoppica. Domenica c’è il ballo. Prova tu a tenergli il piede alzato."
        },
        {
          "id": "f13c",
          "umore": "pensieroso",
          "testo": "A cena, se avete salvato me o Nico, la barca ve la presto. Vale anche se al mercato hai pagato il rammendo o mi hai dato una mano. Altrimenti sono venticinque monete da dare all’ospizio. Alla veglia la barca non si chiede. Se Nico è morto e non sei venuto al funerale, al molo ti dicono di no."
        }
      ]
    },
    {
      "id": "f14",
      "tipo": "bivio",
      "titolo": "Il pane o il gatto",
      "luogo": "fornaia",
      "sfondo": "piazza_dopo.jpg",
      "nodi": [
        "famiglie"
      ],
      "battute": [
        {
          "id": "f14a",
          "umore": "",
          "testo": "Se la fornaia ha perso Tito, di pane non se ne parla. E se il cordaio ha perso Lina, lascia stare il gatto. Il nipote si nasconde nel forno spento solo se nessuno ha portato via né la fornaia né Tito. Se puoi prendere il pane o cercare il gatto, scegli una cosa sola."
        }
      ],
      "figure": [
        {
          "img": "fornaia.avif",
          "dove": "sinistra"
        },
        {
          "img": "cordaio.avif",
          "dove": "destra"
        }
      ],
      "scelte": [
        {
          "id": "f14-1",
          "testo": "Accetto il pane.",
          "chi": "La fornaia e Tito sono vivi e avete salvato lei. Se siamo tutti vivi, basta aver salvato Tito.",
          "subito": "Lo porti via ancora caldo.",
          "avanti": [
            "Puoi dividerlo con Mina all’ospizio. Nell’epilogo la fornaia può dare il tuo nome a una pagnotta."
          ],
          "battuta": {
            "id": "f14-1a",
            "testo": "Mina ne mangia tre bocconi. Per la crosta ha già deciso il giorno. Giovedì."
          },
          "segno": {
            "pane": 1
          }
        },
        {
          "id": "f14-2",
          "testo": "Cerco il gatto.",
          "chi": "Cordaio e Lina vivi. Nessuno ha portato via il cordaio.",
          "subito": "Lo vedi sul campanile, rivolto al mare.",
          "avanti": [
            "Nell’epilogo può tornare dopo tre giorni a dormire sulla gomena."
          ],
          "battuta": {
            "id": "f14-2a",
            "testo": "Guarda in alto. Se aspetti che ti venga incontro, fai prima a portarti da sedere."
          },
          "segno": {
            "gatto": 1
          }
        },
        {
          "id": "f14-3",
          "testo": "Guardo gli annegati.",
          "subito": "Passi alla vela senza prendere il pane né cercare il gatto.",
          "avanti": [
            "Niente pane per Mina. Il resto dell’indagine rimane aperto."
          ],
          "battuta": {
            "id": "f14-3a",
            "testo": "Se ti chini subito, qui hai finito. Prima puoi ancora chiedere dove hanno portato i feriti, se ce ne sono."
          },
          "segno": {
            "pane": 0,
            "gatto": 0,
            "persa_fontana": 0
          }
        }
      ]
    },
    {
      "id": "f15",
      "tipo": "racconto",
      "titolo": "La lenza",
      "luogo": "vecchio",
      "sfondo": "piazza_dopo.jpg",
      "nodi": [
        "famiglie",
        "pescatore"
      ],
      "battute": [
        {
          "id": "f15a",
          "umore": "pensieroso",
          "testo": "Il pescatore è quello sullo sgabello. Anche lui conta per uno. Se nessuno lo tira via, può cavarsela con un livido e la lenza ancora in acqua. Ma può anche morire."
        },
        {
          "id": "f15b",
          "umore": "sorriso",
          "testo": "Se l’hai salvato tu, ti fa posto sullo sgabello. Per la storia vuole la pera anche da te."
        }
      ],
      "figure": [
        {
          "img": "pescatore.avif",
          "dove": "destra"
        }
      ]
    },
    {
      "id": "f16",
      "tipo": "scheda",
      "titolo": "Sotto la vela",
      "luogo": "vasca",
      "sfondo": "piazza_dopo.jpg",
      "nodi": [
        "indizi"
      ],
      "battute": [
        {
          "id": "f16a",
          "umore": "",
          "testo": "Solleva un lembo. Vesti buone, cucite a mano. Un cordino per collo e su ogni cordino una monetina di bronzo. Guarda la campana sul bronzo. Poi apri un colletto. Puoi cominciare da dove vuoi."
        },
        {
          "id": "f16b",
          "umore": "preoccupato",
          "testo": "Lascia per ultima la raccolta delle monete. Appena le prendi devi decidere a chi darle. Se volevi ancora guardare in bocca a quei poveretti, ormai è tardi."
        }
      ],
      "figure": [
        {
          "img": "annegato.avif",
          "dove": "destra"
        }
      ],
      "genere": "perdibile",
      "righe": [
        {
          "nome": "Prima di raccoglierle",
          "valore": "Esamina la moneta e cerca la causa della morte."
        },
        {
          "nome": "Se sei chierico",
          "valore": "Puoi recitare la preghiera lunga. Se io e Nico siamo vivi, mi unisco anch’io."
        }
      ],
      "consigli": [
        "Puoi lasciare la vela anche senza aver scoperto nulla.",
        "Per certi segreti, torna col pensiero a prima del rintocco."
      ],
      "perso": {
        "polvere": "no"
      }
    },
    {
      "id": "f17",
      "tipo": "scheda",
      "titolo": "Mezzo nome sul bordo",
      "luogo": "vasca",
      "sfondo": "piazza_dopo.jpg",
      "nodi": [
        "indizi",
        "moneta_si",
        "moneta_voto"
      ],
      "battute": [
        {
          "id": "f17a",
          "umore": "pensieroso",
          "testo": "Per la moneta serve dodici. Se sbagli, le altre prove che vedi adesso spariscono. Puoi passarla a un compagno, se è con te e si regge in piedi."
        },
        {
          "id": "f17b",
          "umore": "",
          "testo": "Con Storia leggi quel che resta del nome. Fenwald sa perfino dove hanno raschiato le carte nautiche. Con Religione riconosci la campana di Santa Maren. Chiedi che voto fosse e gira il bronzo. Dietro c’è scritto «ascolto»."
        }
      ],
      "figure": [
        {
          "img": "fenwald.avif",
          "dove": "sinistra"
        },
        {
          "img": "sera.avif",
          "dove": "destra"
        }
      ],
      "genere": "prova",
      "righe": [
        {
          "nome": "Storia · CD 12",
          "valore": "Tu oppure Fenwald. Con la sua scheda di partenza ha +5."
        },
        {
          "nome": "Religione · CD 12",
          "valore": "Paladino o chierico, oppure Sera come compagna. Sera parte con +1."
        },
        {
          "nome": "Successo",
          "valore": "Merenvale, sprofondata tre secoli fa."
        }
      ],
      "consigli": [
        "Entrambe le prove usano Intelligenza. Confronta il tuo bonus con quello del compagno."
      ]
    },
    {
      "id": "f18",
      "tipo": "scheda",
      "titolo": "Quello delle ostriche",
      "luogo": "vasca",
      "sfondo": "piazza_dopo.jpg",
      "nodi": [
        "indizi",
        "moneta_occhi"
      ],
      "battute": [
        {
          "id": "f18a",
          "umore": "",
          "testo": "Puoi anche guardare le facce. Il ladro fa finta di sapere già tutto. Kaelos chiede a chi presentare il conto. Il guerriero alza la moneta e domanda di chi sia. Guarda il pollice di quello delle ostriche."
        },
        {
          "id": "f18b",
          "umore": "sorriso",
          "testo": "Se riesci, abbassa gli occhi e si strofina il dito. È il ricettatore. Ti dice lui il nome della città. Ti fa un’offerta quando raccogli le monete."
        }
      ],
      "figure": [
        {
          "img": "ricettatore.avif",
          "dove": "destra"
        }
      ],
      "genere": "prova",
      "righe": [
        {
          "nome": "Ladro",
          "valore": "Carisma (Inganno) · CD 12"
        },
        {
          "nome": "Kaelos protagonista",
          "valore": "Carisma (Persuasione) · CD 12"
        },
        {
          "nome": "Guerriero",
          "valore": "Carisma (Intimidire) · CD 12"
        }
      ],
      "consigli": [
        "Qui tiri tu. Se riesci, il ricettatore torna a farsi avanti quando raccogli le monete."
      ]
    },
    {
      "id": "f19",
      "tipo": "racconto",
      "titolo": "Se riconosci solo il bronzo",
      "luogo": "vecchio",
      "sfondo": "piazza_dopo.jpg",
      "nodi": [
        "moneta_no",
        "indizi",
        "pescatore"
      ],
      "battute": [
        {
          "id": "f19a",
          "umore": "",
          "testo": "Hai mancato il dodici? Se il pescatore è illeso, lo senti tossire. Puoi andare subito da lui o finire di guardare sotto la vela. Se è ferito o è morto, mostra la moneta alla bottonaia. La storia la sa anche lei."
        },
        {
          "id": "f19b",
          "umore": "pensieroso",
          "testo": "Col privilegio del Sapiente scegli «Prima finisco qui». Puoi ritentare con Storia, sempre a dodici. Tiri tu, anche se prima ha sbagliato un altro."
        }
      ],
      "figure": [
        {
          "img": "pescatore-pensieroso.avif",
          "dove": "destra"
        }
      ]
    },
    {
      "id": "f20",
      "tipo": "bivio",
      "titolo": "Quanto costa una leggenda",
      "luogo": "vecchio",
      "sfondo": "piazza_dopo.jpg",
      "nodi": [
        "pescatore",
        "leggenda"
      ],
      "battute": [
        {
          "id": "f20a",
          "umore": "sorriso",
          "testo": "Gli mancano cinque denti. Dalla parte buona mastica benissimo. Anche con mezza storia ti dice il nome della città."
        }
      ],
      "figure": [
        {
          "img": "pescatore-sorriso.avif",
          "dove": "destra"
        }
      ],
      "scelte": [
        {
          "id": "f20-1",
          "testo": "Gli do la mia pera.",
          "chi": "Una pera in tasca",
          "subito": "Consumi una pera e senti tutta la leggenda.",
          "avanti": [
            "Se tieni le monete, nell’epilogo ne conosci l’origine. Il modo in cui l’hai imparata non cambia la scena."
          ],
          "battuta": {
            "id": "f20-1a",
            "testo": "Merenvale aveva tetti di rame e neanche un cimitero. I morti li vendevano. Una campana li chiamava e in cambio arrivava oro."
          }
        },
        {
          "id": "f20-2",
          "testo": "Compro una pera.",
          "chi": "1 o 2 monete",
          "subito": "Una moneta se sono tutti vivi. Due se manca qualcuno.",
          "avanti": [
            "Stesso esito della pera di tasca tua."
          ],
          "battuta": {
            "id": "f20-2a",
            "testo": "Se siamo tutti salvi, i bambini ti danno la pera per una moneta. Se è morto un adulto, ne vogliono due. Se manca un bambino, la compri al banco della frutta. Sempre due."
          }
        },
        {
          "id": "f20-3",
          "testo": "Gli racconto una mia paura.",
          "subito": "Non spendi nulla. Scopri che Merenvale vendeva i morti. Il vecchio si ferma qui.",
          "avanti": [
            "Anche metà leggenda basta per riconoscere le monete nell’epilogo se le tieni."
          ],
          "battuta": {
            "id": "f20-3a",
            "testo": "Ti ascolta fino in fondo. Poi ti dà mezza storia. Se vuoi sapere da chi l’ha sentita, quello puoi ancora chiederglielo."
          },
          "segno": {
            "moneta_sa": "mezza"
          }
        }
      ]
    },
    {
      "id": "f21",
      "tipo": "scheda",
      "titolo": "Nove bottoni",
      "luogo": "vasca",
      "sfondo": "piazza_dopo.jpg",
      "nodi": [
        "indizi",
        "polvere_si",
        "polvere_no"
      ],
      "battute": [
        {
          "id": "f21a",
          "umore": "pensieroso",
          "testo": "Apri il colletto e premi sotto le costole. Dalla bocca esce aria. Ora guarda le labbra. Se hai il privilegio del minatore di Pietragrigia, sai già che cosa cercare. Scegli le labbra nere e risparmi il tiro."
        },
        {
          "id": "f21b",
          "umore": "",
          "testo": "Altrimenti serve Medicina. Io chiamerei Hilde, se c’è. Fenwald ha letto dei libri. Lei ha trent’anni di porto. Anche ai dadi ci sono due punti di differenza."
        }
      ],
      "figure": [
        {
          "img": "hilde.avif",
          "dove": "sinistra"
        },
        {
          "img": "fenwald.avif",
          "dove": "destra"
        }
      ],
      "genere": "prova",
      "righe": [
        {
          "nome": "Saggezza (Medicina)",
          "valore": "CD 10 · tu, Hilde o Fenwald"
        },
        {
          "nome": "Schede di partenza",
          "valore": "Hilde +5 · Fenwald +3"
        },
        {
          "nome": "Minatore di Pietragrigia",
          "valore": "Successo senza prova scegliendo le labbra"
        }
      ],
      "consigli": [
        "Un solo tentativo. Se riesci, puoi richiudere il colletto. Chi l’aveva abbottonato aveva saltato un bottone."
      ]
    },
    {
      "id": "f22",
      "tipo": "scheda",
      "titolo": "Nelle pieghe delle dita",
      "luogo": "vasca",
      "sfondo": "piazza_dopo.jpg",
      "nodi": [
        "polvere_si",
        "polvere_no"
      ],
      "battute": [
        {
          "id": "f22a",
          "umore": "",
          "testo": "Se riesci, raccogli la polvere nera in un pezzo di tela. Luccica e sa di sale. All’ospizio, quando Tea parla di terracotta, mostrale la tela."
        },
        {
          "id": "f22b",
          "umore": "preoccupato",
          "testo": "Se sbagli, ti arriva tutta sulle mani. Puoi strofinarle anche col grembiule di Bastiano. Ne resta abbastanza per riconoscere il nero sulla brocca. Per mostrarne un campione a Tea, invece, ci voleva la tela."
        }
      ],
      "figure": [
        {
          "img": "hilde.avif",
          "dove": "destra"
        }
      ],
      "genere": "perdibile",
      "righe": [
        {
          "nome": "Nella tela",
          "valore": "Puoi opporla a Tea. Anche Hilde la esamina se le chiedi un parere prima di capire il ruolo dell’acqua."
        },
        {
          "nome": "Sulle mani",
          "valore": "Riconosci la traccia sulla brocca, senza ottenere l’indizio da presentare."
        }
      ],
      "consigli": [
        "Se salti l’esame, ti manca anche il confronto con le dita."
      ],
      "perso": {
        "polvere": "mani"
      }
    },
    {
      "id": "f23",
      "tipo": "racconto",
      "titolo": "Dieci per la coppia",
      "luogo": "vasca",
      "sfondo": "piazza_dopo.jpg",
      "nodi": [
        "moneta_tenere"
      ],
      "battute": [
        {
          "id": "f23a",
          "umore": "",
          "testo": "Adesso raccoglile. Sono tiepide, tutte e due. L’uomo col secchio arriva anche se prima non gli hai cavato una parola. Le ostriche sono finte. Le dieci monete d’oro che offre sono per la coppia."
        },
        {
          "id": "f23b",
          "umore": "pensieroso",
          "testo": "Prima di rispondere, chiedigli di quel bronzo che ronzava dieci giorni fa. Ti parla di una cassa chiusa e di una donna a Sottoporto che vuole favori. Puoi fargli la domanda e tenerti il bronzo."
        }
      ],
      "figure": [
        {
          "img": "ricettatore.avif",
          "dove": "destra"
        }
      ]
    },
    {
      "id": "f24",
      "tipo": "bivio",
      "titolo": "Due monete, sette destinazioni",
      "luogo": "vasca",
      "sfondo": "piazza_dopo.jpg",
      "nodi": [
        "moneta_tenere"
      ],
      "battute": [
        {
          "id": "f24a",
          "umore": "",
          "testo": "Se sono con te, puoi darle a Fenwald, a Sera o a Kaelos. Il compagno che scegli guadagna un punto di fiducia."
        }
      ],
      "scelte": [
        {
          "id": "f24-1",
          "testo": "Le tengo io.",
          "subito": "Le separi in due tasche.",
          "avanti": [
            "Alla conca della cisterna puoi bagnarne una. Nell’epilogo si ritrovano insieme. Il ricordo cambia se sai da dove vengono."
          ],
          "battuta": {
            "id": "f24-1a",
            "testo": "Due tasche vanno bene. Al mattino, prima di metterti a cercare la seconda moneta, guarda sotto la prima."
          },
          "segno": {
            "moneta_chi": "io"
          }
        },
        {
          "id": "f24-2",
          "testo": "Le do a Fenwald.",
          "chi": "Fenwald compagno presente",
          "subito": "Fiducia di Fenwald +1. Le mette nel quaderno.",
          "avanti": [
            "Se è ancora con te nell’epilogo, le disegna e poi smette di studiarle."
          ],
          "battuta": {
            "id": "f24-2a",
            "testo": "Una pagina per ciascuna. Così sa da quale collo viene ogni moneta. Io avrei segnato i cordini."
          },
          "segno": {
            "moneta_chi": "fenwald"
          }
        },
        {
          "id": "f24-3",
          "testo": "Le do a Sera.",
          "chi": "Sera compagna presente",
          "subito": "Fiducia di Sera +1. Le avvolge in un fazzoletto.",
          "avanti": [
            "Con fiducia almeno 3 e 5 punti di Imposizione delle Mani, puoi chiederle una cura all’ospizio se nessuno è già guarito. Nell’epilogo, se presente, controlla il nodo ogni sera."
          ],
          "battuta": {
            "id": "f24-3a",
            "testo": "Se con questo punto arrivi a tre, ricordati di Sera quando sei al letto di Giusto o di Mina. Puoi chiederle di curarne uno."
          },
          "segno": {
            "moneta_chi": "sera"
          }
        },
        {
          "id": "f24-4",
          "testo": "Le do a Kaelos.",
          "chi": "Kaelos compagno presente",
          "subito": "Fiducia di Kaelos +1. Le registra come deposito.",
          "avanti": [
            "Se resta con te, nell’epilogo controlla la chiusura della busta ogni sera."
          ],
          "battuta": {
            "id": "f24-4a",
            "testo": "Kaelos dice che puoi richiederle. Qui, una volta affidate, restano a lui. Alla conca non le hai in tasca."
          },
          "segno": {
            "moneta_chi": "kaelos"
          }
        },
        {
          "id": "f24-5",
          "testo": "Le affido a Tessa.",
          "subito": "Se io e Nico siamo vivi, puoi darle a me. Le cucio nell’orlo del grembiule.",
          "avanti": [
            "Nell’epilogo, vicino alla vasca, l’orlo tira verso il mare."
          ],
          "battuta": {
            "id": "f24-5a",
            "testo": "Ho fatto il punto doppio, quello delle ancore. Quando lavoro alla fontana tengo giù l’orlo col ginocchio. Tira di un dito."
          },
          "segno": {
            "moneta_chi": "tessa"
          }
        },
        {
          "id": "f24-6",
          "testo": "Le rimetto al collo dei morti.",
          "subito": "Rifai i nodi. Il ricettatore si volta.",
          "avanti": [
            "Nell’epilogo li seppelliscono sulla scogliera, ciascuno con la sua moneta."
          ],
          "battuta": {
            "id": "f24-6a",
            "testo": "Sulla lapide scrivono «ospiti». La bottonaia ci mette anche il bottone che mancava."
          },
          "segno": {
            "moneta_chi": "morti"
          }
        },
        {
          "id": "f24-7",
          "testo": "Accetto l’oro.",
          "subito": "Ricevi 10 monete d’oro.",
          "avanti": [
            "Nell’epilogo a Sottoporto il prezzo è triplicato. Se scegli quella pista, si ricordano di te."
          ],
          "battuta": {
            "id": "f24-7a",
            "testo": "Guarda il secchio quando ci lascia cadere il bronzo. Saltano perfino le ostriche. E adesso sai quanto ci guadagna lui."
          },
          "segno": {
            "moneta_chi": "vendute"
          }
        }
      ]
    },
    {
      "id": "f25",
      "tipo": "racconto",
      "titolo": "Dalla piazza all’ospizio",
      "luogo": "vasca",
      "sfondo": "piazza_dopo.jpg",
      "nodi": [
        "moneta_tenere"
      ],
      "battute": [
        {
          "id": "f25a",
          "umore": "sorriso",
          "testo": "Ora vai da Tea. Se ci sei già stato, stavolta entri dalla porta sulle tue gambe. E se ti cede quella manica, sai dove trovarmi."
        }
      ]
    }
  ]
});
