# La campana di Merenvale — tutto il capitolo 3 in un file

Questo file contiene il testo completo del capitolo 3 e ciò che serve per capirlo e correggerlo: regole di scrittura, personaggi, variabili, oggetti, diario, scene, confronti ed epilogo. È aggiornato alla storia in lavorazione, quindi è **più recente** dei file in `avventura/storia/` della versione 0.1.0.

È generato da un programma: le correzioni vanno fatte nei file indicati sotto il titolo di ogni scena, non qui.

Il capitolo 1, che viene prima, è in `docs/storia-capitolo1.md`. Per giudicare che cosa i personaggi sanno già, va letto anche quello, e così il capitolo 2 in `docs/storia-capitolo2.md`. Gli incontri casuali lungo la strada (scene `vg_…`), comuni a più viaggi, non sono qui: stanno in `avventura/storia/viaggio.txt`.

**È un file lungo.** Chi lo analizza deve leggerlo fino alla riga «FINE DEL FILE». Se lo strumento lo taglia, va letto a pezzi.

## Come si propone una correzione

Per ogni correzione servono: nome della scena, frase originale copiata esatta, frase nuova, motivo. Vanno conservati nomi delle scene, condizioni `[se …]`, effetti `{…}`, prove e costi, a meno che l’errore sia proprio lì.

Le righe fra «↓ aggiunta» e «↑ fine aggiunta» stanno in `agganci.txt`, alla riga scritta accanto. Tutte le altre stanno nel file della scena.

## Come si legge una scena

- `== nome | luogo: … | titolo: …` apre una scena. «una» vuol dire che ci si passa una volta sola.
- Una riga semplice è del narratore. `Nome: «…»` è una battuta. `Io` è il protagonista; `Io (tra sé)` è un pensiero.
- `{nome}` è il nome del protagonista. `{dio}` e `{simbolo}` sono la sua divinità e il simbolo.
- `[se …]` davanti a una riga: compare solo se la condizione è vera. `[se …]{` … `}` vale per tutte le righe in mezzo; `}altrimenti{` apre il caso contrario.
- Nelle condizioni `&` è «e», `|` è «o», `!` è «non».
- `? [peso] testo -> scena {effetti}` è una scelta. Le righe rientrate sotto sono la risposta. Il testo della scelta può essere una battuta detta dal protagonista.
- I pesi dicono quanto conta la scelta: colore (nessun seguito), eco (torna più avanti), bivio (cambia strada), svolta (cambia la storia).
- `-> resta`: si resta nella stessa scena e si può scegliere altro. `-> a / b` dopo una prova: a se riesce, b se fallisce.
- `[prova abilità 12]` è un tiro di dado contro 12. `[costa 1 monete]` toglie la moneta da solo. `[animo …]` sposta di nascosto l’allineamento. `[colpa …]` offende una fede.
- `! effetto` e `{effetto}` cambiano le variabili: `giri+1`, `rammendo=aiuto`, `+pera` (si riceve), `-pera` (si perde).
- `-> scena` da solo è un passaggio automatico: vale il primo con la condizione vera.
- `@battaglia`, `@confronto`, `@visione`, `@livello` avviano una parte di gioco. Nei confronti il giocatore smentisce una dichiarazione mostrando l’indizio giusto (`oppone`).
- `~` ritocca la scena: `devia x -> y` cambia una destinazione, `epilogo` elenca le tessere finali.
- `//` è un commento per chi scrive: il giocatore non lo vede.

## Nomi che non sono variabili

- `protagonista`: il ruolo, cioè la vicenda personale da cui si comincia. `proprio`: il personaggio è stato creato dal giocatore, non è uno di quelli pronti.
- `classe`, `razza`, `genere`, `background`, `privilegio`, `culto`, `divinita`, `devoto`, `credente`: come è fatto il personaggio.
- `presente.x`: x è nel gruppo ed è in piedi, con almeno un punto ferita. Vale anche per il protagonista, se è uno dei personaggi pronti. `caduto.x`: x è caduto.
- `visto.scena`: ci si è già passati. `ha.oggetto`: lo si possiede.
- `sorte.x`, `bimbo.x`, `salvata.x`: che cosa è successo alle persone alla fontana.

## Indice delle scene

In tutto 121 fra scene e confronti.

- **capitolo3/01-case.txt**: `pg_lume`, `pg_porte`, `pg_vuoto`, `pg_cortile`, `pg_finestra`, `pg_olio`, `pg_doppia`, `pg_paese`, `pg_pesa`, `pg_sette`, `pg_tassa`, `pg_stalla`, `pg_zoccolo`, `pg_fieno`, `pg_forno`, `pg_nome`
- **capitolo3/02-binari.txt**: `pg_salita`, `pg_vagone`, `pg_fermo`, `pg_soffitto`, `pg_caduta`, `pg_rotaia`, `pg_risposta`, `pg_quadrante`, `pg_impronte`, `pg_polvere`, `pg_binari`, `pg_cambio`, `pg_cappello`, `pg_allarme`, `pg_riparo`, `pg_corsa`
- **capitolo3/03-sale.txt**: `pg_vena`, `pg_distante`, `pg_palmo`, `pg_peso`, `pg_domanda`, `pg_nomevero`, `pg_falso`, `pg_bivio`, `pg_sponda`, `pg_bacino`, `pg_spruzzo`, `pg_uscio`, `pg_interno`, `pg_filo`, `pg_esca`, `pg_dentro`
- **capitolo3/04-ufficio.txt**: `pg_finestrino`, `pg_tavolo`, `pg_acqua`, `pg_residuo`, `pg_tosse`, `pg_dino`, `pg_anticipo`, `pg_fogli`, `pg_rovescio`, `pg_allieva`, `pg_scrigno`, `pg_buste`, `pg_scatto`
- **capitolo3/05-pozzo.txt**: `pg_firme`, `pg_elenco`, `pg_appello`, `pg_riposo`, `pg_uscita`, `pg_squadra`, `pg_freno`, `pg_deviato`, `pg_canna`, `pg_cengia`, `pg_salvo`, `pg_pozzo`, `pg_modello`, `pg_scala`, `pg_esche`, `pg_ruote`, `pg_ferma`, `pg_lama`, `pg_crepa`
- **capitolo3/06-scarico.txt**: `pg_uncini`, `pg_nodi`, `pg_straccio`, `pg_rinuncia`, `pg_leva`, `pg_silenzio`, `pg_stridio`, `pg_richiamo`, `pg_travi`, `pg_crollo`, `pg_buio`, `pg_chiuso`
- **capitolo3/07-paga.txt**: `pg_vetro`, `pg_consiglio`, `pg_voto`, `pg_paga`, `pg_distribuite`, `pg_riscosse`, `pg_baule`, `pg_destinazione`, `pg_ritorno`, `pg_campo`, `pg_erbe`
- **Scene in più, scritte in altri file**: `livello3`, `pg_turnisti`, `pg_frenata`, `pg_rincorsa`, `pg_ripresa`, `pg_ponte`, `pg_ritirata`, `pg_quiete`, `fe_letto`, `ira_appello`, `ira_riparo`, `ira_rito`, `ira_garanti`, `ira_turno`, `ira_cambio`, `ira_prova`, `ira_errore`, `ira_esito`

## Regole della storia, personaggi, variabili, oggetti e diario

È il file `bibbia.txt` per intero. Alcune voci servono ad altri capitoli.

```text
// La campana di Merenvale, primo pezzo. Tutto ciò che i testi usano è dichiarato qui.
// Ruoli (protagonista=): sera ha aperto la porta alla ladra; fenwald ha detto solo alla sua allieva dove nascondeva la chiave dello scaffale; pizzik deve duecento monete alla gilda; kaelos ha un patto e tre anime oneste da non consegnare.
// Altri sette ruoli sono solo di chi si crea il personaggio: campana, rete, corsia, miniera, tetti, carico, commilitone. Con loro il gruppo è quello di quando si gioca Kaelos: entrano Sera, Fenwald e Pizzik, Hilde o Renzo resta coi bambini, e Kaelos al mercato si incontra ma non si unisce.
// Compagni: Hilde accompagna paladini, maghi e guerrieri; Renzo accompagna ladri e chierici. I due ruoli si escludono a vicenda. Fenwald, Sera e Pizzik entrano al rintocco se non sono il protagonista. Kaelos entra solo se lo si invita al mercato: con lui alla fontana, Hilde o Renzo resta indietro a proteggere i bambini e torna subito dopo.
// Voci. Fenwald: dà del lei, si corregge («cioè»), chiede scusa agli oggetti. Pizzik: veloce, conta soldi, si vanta e poi si vergogna. Hilde: dà del tu e ordini, ha ragione anche quando ha torto.
// Sera: dà del lei, non mente e quindi tace. Renzo: frasi corte, conta le persone, non ammette. Tea: stanca, numeri, niente aggettivi. Tessa: giudica tutto come una cucitura. Kaelos: dà del lei, frasi concluse, parole da contratto, mai minaccioso; preso in fallo cita date e clausole.
// Che cosa non si dice qui: il nome dell’allieva, chi è la pellegrina, chi paga la miniera, chi ascolta dall’altra parte, chi è il Creditore.

// ---------- SCRITTE DAL MOTORE ----------
automatica salve: 0..4 = 0
automatica ferite: 0..4 = 0
// La sorte di chi era alla fontana. salve conta i vivi illesi, ferite i vivi feriti, morti gli adulti morti: la somma è sempre 4. I bambini si contano a parte, in bambini_morti. Nessuna sorte dipende da quella di un parente.
automatica morti: 0..4 = 0
automatica bambini_morti: 0..3 = 0
automatica sorte.tessa: salva, ferita, morta = salva
automatica sorte.cordaio: salva, ferita, morta = salva
automatica sorte.fornaia: salva, ferita, morta = salva
automatica sorte.pescatore: salva, ferita, morta = salva
automatica bimbo.tessa: salvo, morto = salvo
automatica bimbo.cordaio: salvo, morto = salvo
automatica bimbo.fornaia: salvo, morto = salvo
// salvata.x è chi ha portato via quella persona e nessun’altra. Il figlio di Tessa si chiama Nico per chi gioca e «elio» nei dati: Elio è il cestaio.
automatica salvata.tessa: no, sera, fenwald, pizzik, hilde, renzo, kaelos, campana, rete, corsia, miniera, tetti, carico, commilitone, fede_buona, fede_neutra, fede_malvagia = no
automatica salvata.cordaio: no, sera, fenwald, pizzik, hilde, renzo, kaelos, campana, rete, corsia, miniera, tetti, carico, commilitone, fede_buona, fede_neutra, fede_malvagia = no
automatica salvata.fornaia: no, sera, fenwald, pizzik, hilde, renzo, kaelos, campana, rete, corsia, miniera, tetti, carico, commilitone, fede_buona, fede_neutra, fede_malvagia = no
automatica salvata.pescatore: no, sera, fenwald, pizzik, hilde, renzo, kaelos, campana, rete, corsia, miniera, tetti, carico, commilitone, fede_buona, fede_neutra, fede_malvagia = no
automatica salvata.elio: no, sera, fenwald, pizzik, hilde, renzo, kaelos, campana, rete, corsia, miniera, tetti, carico, commilitone, fede_buona, fede_neutra, fede_malvagia = no
automatica salvata.lina: no, sera, fenwald, pizzik, hilde, renzo, kaelos, campana, rete, corsia, miniera, tetti, carico, commilitone, fede_buona, fede_neutra, fede_malvagia = no
automatica salvata.tito: no, sera, fenwald, pizzik, hilde, renzo, kaelos, campana, rete, corsia, miniera, tetti, carico, commilitone, fede_buona, fede_neutra, fede_malvagia = no
automatica segno.rete: 0..1 = 0
automatica segno.condotto: 0..1 = 0
automatica segno.conca: 0..1 = 0
automatica caduto.sera: 0..1 = 0
automatica caduto.fenwald: 0..1 = 0
automatica caduto.pizzik: 0..1 = 0
automatica caduto.hilde: 0..1 = 0
automatica caduto.renzo: 0..1 = 0
automatica caduto.kaelos: 0..1 = 0

// ---------- FIDUCIA ----------
variabile fiducia_sera: 0..4 = 2
variabile fiducia_fenwald: 0..4 = 2
variabile fiducia_pizzik: 0..4 = 2
variabile fiducia_hilde: 0..4 = 2
variabile fiducia_renzo: 0..4 = 2
variabile fiducia_tea: 0..4 = 2
variabile fiducia_kaelos: 0..4 = 2

// ---------- INIZI ----------
variabile chiave: no, collo, sacca, mano = no
variabile pellegrino: no, taciuto, verita, fasciato = no
variabile guanti: no, scala, voce = no
variabile compleanno: 0..1 = 0
variabile lettera: no, tasca, menta, strappata = no
variabile ronzio: no, mare, orecchio, rotto, lezione = no
variabile borsa: no, resa, vuota, rimessa, vantata, scoperta, aggiunta = no
variabile paga: no, presa, lasciata, meta = no
variabile gilda: no, promessa, vanto, spugna = no
variabile firma: no, voce, corretta, pagata = no
variabile kaelos_pizzik: 0..1 = 0

// ---------- INIZI NUOVI ----------
variabile intento: no, testimone, riserbo, quattro, disparte, porzione, conto, avviso, manica, denuncia, secchio, garanzia, due, cambio, spiegazione = no
variabile seguito: 0..1 = 0

// ---------- MERCATO ----------
variabile giri: 0..9 = 0
variabile rammendo: no, pagato, aiuto = no
variabile etichetta: 0..1 = 0
variabile scommessa: no, primo, ultimo = no
variabile bicchieri: 0..1 = 0
variabile calce: 0..1 = 0
variabile brocche_tea: 0..1 = 0
variabile matita: no, detta, altra = no
variabile bussolotti: no, scoperto, perso = no
variabile obolo: 0..1 = 0
variabile poesia: 0..1 = 0
variabile guanti_sera: 0..2 = 0
variabile uomo_renzo: 0..1 = 0

// ---------- FONTANA ----------
variabile primo: no, voce, conto, armi = no
variabile persa_fontana: 0..1 = 0
variabile da_tessa: nessuno, io, altri = nessuno
variabile da_pescatore: nessuno, io = nessuno
variabile dopo: no, vivi, morti = no
variabile pane: 0..1 = 0
variabile gatto: 0..1 = 0
variabile letto: no, rifatto, sfatto = no
variabile moneta_sa: no, storia, voto, occhi, leggenda, mezza = no
variabile polvere: no, vista, mani = no
variabile moneta_chi: nessuno, io, fenwald, sera, kaelos, tessa, morti, vendute = nessuno
// La famiglia colpita che la storia mette in primo piano, una sola. perdita=no: sono vivi tutti e sette.
variabile perdita: no, adulto, bambino, tutti = no
variabile casa: nessuna, tessa, cordaio, fornaia, pescatore = nessuna
// Chi ha portato via il superstite di quella casa.
variabile scampato: no, io, altri = no
variabile al_molo: tessa, figli = tessa

// ---------- OSPIZIO ----------
variabile ora: giorno, sera = giorno
variabile ascolta: 0..1 = 0
variabile mina_crepe: 0..1 = 0
variabile curando: nessuno, mina, giusto = nessuno
variabile guarito: nessuno, mina, giusto = nessuno
variabile cura_sera: 0..1 = 0
variabile dopo_cura: no, verita, gesto = no
variabile acqua: no, forse, traccia, capito = no
variabile tea: no, convinta, amica = no
variabile tea_scale: 0..1 = 0
variabile tea_notte: 0..1 = 0
variabile tea_detto: no, nomi, fiume, vero, silenzio, insieme, lavate = no
variabile giro: no, nomi, canto, coperte = no
variabile confidente: nessuno, sera, fenwald, pizzik, hilde, renzo, kaelos, tea = nessuno

// ---------- CISTERNA ----------
variabile chiede: nessuno, sera, fenwald, pizzik, hilde, renzo, kaelos = nessuno
variabile guida_tono: no, insieme, fischio = no
variabile rientri: 0..2 = 0
variabile persa_cisterna: 0..1 = 0
variabile riva: 0..1 = 0
variabile conca_gesto: no, mano, voce, moneta = no
variabile date: no, copiate, aggiunta, cancellate = no
variabile chiave_conca: no, io, tea, aperta = no
variabile secchio: 0..1 = 0

// ---------- EPILOGO ----------
variabile soldi: no, tenute, reparto, meta, argano, debito, famiglia, offerta = no
variabile primo_letto: 0..1 = 0
variabile accanto: no, hilde, fenwald, sera, pizzik, renzo, kaelos, tea, tessa, famiglia = no
variabile pista: no, sottoporto, miniera, santuario, sonno = no
variabile disegno: no, copia = no

// ---------- OGGETTI ----------
oggetto pera: Una pera salata | È caduta dai Giardini e l’hanno ripescata a Brel.
oggetto cucchiaino_sale: Un cucchiaino d’osso | riservato | Ha tre tacche sul manico. Bastiano giura di averlo tenuto in custodia da ieri.
oggetto polvere_nera: Polvere nera in un pezzo di tela | indizio | Viene dai polmoni degli annegati e sa di sale.
oggetto brocca_riga: Una brocca con la riga nera | indizio | Brocca di terracotta con un manico. Sul fondo si vede un sottile deposito nero.
oggetto brocca_pulita: Una brocca pulita | indizio | È dello stesso vasaio e ha lo stesso manico. Sul fondo non c’è deposito. L’acqua odora di pietra e pioggia.
oggetto fango: Fango d’argine sotto una brocca | indizio | Fango grigio misto ad alghe, raccolto alla base di una delle brocche. Viene dalla riva del Verno.
oggetto registro: Il foglio dei letti | indizio | Su venti righe sono annotati ventuno nomi. Per ciascuno ci sono una data e una crocetta nella colonna C o F.
oggetto parola_mina: La testimonianza di Mina | indizio | Mina ha detto a Tea che l’acqua sapeva di fango. La febbre le è venuta dopo.
oggetto boccetta: Una boccetta d’acqua del Verno | La polvere nera si deposita sul fondo e l’acqua sopra torna limpida.
oggetto vg_debito: Un favore da rendere
oggetto vg_nodo: Un nodo di corda rossa

// ---------- PARLANTI ----------
parlante Sera: img sera | Sera Lumenne, paladina del santuario di Santa Maren
parlante Fenwald: img fenwald | Fenwald Quillbrand, bibliotecario in pensione
parlante Pizzik: img pizzik | Pizzik Morrowsell, ladro di mestiere
parlante Hilde: img hilde | Hilde Brunagor, fondatrice dell’ospizio
parlante Renzo: img renzo | Renzo Calvani, in passato capitano
parlante Kaelos: img kaelos | Kaelos Ardhane, garante di carovane
parlante Tessa: img tessa | Tessa Ago, ripara le reti dei pescatori
parlante Tea: img tea | Tea, addetta ai malati dell’ospizio
parlante Bastiano: img bastiano | Bastiano, l’oste di Brel
parlante Bambina: Una bambina tutta sporca di calce
parlante Mercante: Il mercante della carovana del sale
parlante Garzone: Il garzone della carovana
parlante Pellegrino: Un pellegrino, marito di Ida
parlante Bottonaia: La bottonaia del mercato
parlante Buttafuori: Fa il buttafuori a Sottoporto e vende spugne
parlante Pescatore: Il vecchio pescatore
parlante Ricettatore: Un ricettatore che si spaccia per venditore di ostriche. Al momento non ne ha.
parlante Giusto: Giusto, campanaro
parlante Mina: Mina, una ragazzina di dodici anni
parlante Viandante: Un uomo di mezza età incontrato in viaggio
parlante Contadina: Una donna di mezza età incontrata in viaggio
parlante Figlia: La donna che taglia la vela del padre, al mercato di Sottoporto
parlante Esattore: Chi riscuote i debiti per il Registro di Drusco
parlante Pescivendola: La donna delle sogliole, al mercato di Merenvale
parlante Vecchio: Un uomo anziano incontrato in viaggio
parlante Ragazzo: Un ragazzo incontrato in viaggio

// ---------- LUOGHI ----------
luogo piazza: Piazza del mercato di Brel
luogo piazza_alba: Piazza del mercato di Brel
luogo banco_oste: Piazza del mercato di Brel
luogo banco_bottoni: Piazza del mercato di Brel
luogo ospizio: Ospizio del porto
luogo corridoio: Corridoio dell’ospizio
luogo cisterna: La cisterna
luogo conca: La stanza rotonda
luogo sera: Brel, di sera

// ---------- VISIONI ----------
visione fontana: riserva conca | Hand-drawn comic style with bold black ink outlines, crosshatching and muted warm parchment colors. A town market square seen from below, from under the grey rippling water of a round stone fountain, looking up through a circle of light. Near the fountain, {eroe}, {persona}, {vesti}, {gesto}. Around them, {compagni}. {folla}. In the foreground, seen from behind and underwater, two pale figures in antique buttoned long coats, each with a small bronze bell coin on a cord at the neck, reach upward with open hands toward the voices like people looking for a door in the dark. {esito}. Fishing nets, market stalls, floating pears, morning light, melancholic mood.
visione origine: riserva conca | Hand-drawn comic style with bold black ink outlines, crosshatching and muted warm parchment colors. Scene reflected in the still water of a large bronze basin, soft circular vignette. {origine}. Quiet, intimate, melancholic mood, warm lamp light against deep shadows.

frase eroe
  [se !proprio & protagonista=sera] an adult woman with long silver hair in a low ponytail, gold eyes and pale golden skin
  [se !proprio & protagonista=fenwald] a short elderly gnome man with a long white beard, bushy eyebrows and a long nose
  [se !proprio & protagonista=pizzik] a small wiry goblin man with olive-green skin, large pointed ears and yellow eyes
  [se !proprio & protagonista=kaelos] a tall broad bronze dragonborn man with green-bronze scales, short horned crest and amber vertical-pupil eyes
  [se razza=elfo] a slender elf with long pointed ears
  [se razza=nano] a stocky dwarf with braided hair
  [se razza=halfling] a small curly-haired halfling
  [se razza=gnomo] a short gnome with a long nose and bright eyes
  [se razza=mezzelfo] a half-elf with slightly pointed ears
  [se razza=mezzorco] a tall broad half-orc with grey-green skin and small tusks
  [se razza=tiefling] a tiefling with curved horns and reddish skin
  [se razza=dragonide] a tall dragonborn with a scaled reptilian face
  [se razza=aasimar] a tall aasimar with faintly glowing golden eyes
  [se razza=goblin] a small wiry goblin with green skin and large pointed ears
  a human traveller with a weathered face
frase persona
  [se genere=f] an adult woman
  [se genere=m] an adult man
  an adult with androgynous features
frase vesti
  [se !proprio & protagonista=sera] in a white linen surcoat with a gold sun emblem over a dark blue tunic
  [se !proprio & protagonista=fenwald] in a deep indigo wool robe embroidered with silver stars
  [se !proprio & protagonista=pizzik] in a black shirt, a grey waistcoat and patched trousers
  [se !proprio & protagonista=kaelos] in a black leather doublet with copper buckles over a dark purple wool shirt and a charcoal grey cloak
  [se classe=paladino] in polished mail with a shield and a small silver medal on the chest
  [se classe=chierico] in simple mail and a long priestly tabard with a small silver medal on the chest
  [se classe=mago] in a long travelling robe with ink-stained sleeves and a satchel of books
  [se classe=guerriero] in worn mail and leather with a sword at the belt
  [se classe=warlock] in a dark travelling coat over worn leather, with a short wooden staff
  [se classe=barbaro] in a heavy fur-collared vest over a rough wool shirt and leather bracers, with a large battle axe
  [se classe=ranger] in a weathered green cloak over leather armour, with a longbow on the back
  [se classe=stregone] in a fitted burgundy coat with bronze buttons and open sleeves, sparks of light around the fingers
  [se classe=bardo] in a bright travelling doublet with a rolled collar, with a small lute on the back and a thin rapier at the belt
  [se classe=monaco] in a simple sleeveless grey tunic with cloth-wrapped forearms and a rope belt
  [se classe=druido] in a moss-green cloak over leather armour with a round wooden shield and a wreath of leaves
  in a dark hooded jacket with many pockets
frase gesto
  [se persa_fontana=1 & (sorte.tessa!=salva | bimbo.tessa=morto)] lying unconscious on the wet cobblestones while an innkeeper in an apron drags the hero away by one boot
  [se persa_fontana=1] lying unconscious on the wet cobblestones while a woman with a sewing needle in her hair drags the hero away by one boot
  [se primo=voce] shouting with one arm stretched out to warn the crowd
  [se primo=conto] counting the frightened families with a raised finger
  stepping forward with weapon ready
frase compagni
  [se protagonista=sera & (presente.kaelos | caduto.kaelos)] an old gnome in a starry indigo robe, a small green goblin in a grey waistcoat and a bronze dragonborn man in a charcoal grey cloak
  [se protagonista=fenwald & (presente.kaelos | caduto.kaelos)] a silver-haired woman in a white surcoat with a gold sun, a small green goblin in a grey waistcoat and a bronze dragonborn man in a charcoal grey cloak
  [se protagonista=pizzik & (presente.kaelos | caduto.kaelos)] a silver-haired woman in a white surcoat with a gold sun, an old gnome in a starry indigo robe and a bronze dragonborn man in a charcoal grey cloak
  [se protagonista=sera & (classe=paladino | classe=mago | classe=guerriero | classe=warlock | classe=barbaro | classe=ranger | classe=stregone | classe=bardo | classe=monaco | classe=druido)] an old gnome in a starry indigo robe, a small green goblin in a grey waistcoat and a stocky old dwarf woman with a thick grey braid
  [se protagonista=sera] an old gnome in a starry indigo robe, a small green goblin in a grey waistcoat and a broad man in a dark green tunic with a scar through one eyebrow
  [se protagonista=fenwald & (classe=paladino | classe=mago | classe=guerriero | classe=warlock | classe=barbaro | classe=ranger | classe=stregone | classe=bardo | classe=monaco | classe=druido)] a silver-haired woman in a white surcoat with a gold sun, a small green goblin in a grey waistcoat and a stocky old dwarf woman with a thick grey braid
  [se protagonista=fenwald] a silver-haired woman in a white surcoat with a gold sun, a small green goblin in a grey waistcoat and a broad man in a dark green tunic with a scar through one eyebrow
  [se protagonista=pizzik & (classe=paladino | classe=mago | classe=guerriero | classe=warlock | classe=barbaro | classe=ranger | classe=stregone | classe=bardo | classe=monaco | classe=druido)] a silver-haired woman in a white surcoat with a gold sun, an old gnome in a starry indigo robe and a stocky old dwarf woman with a thick grey braid
  [se protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik] a silver-haired woman in a white surcoat with a gold sun, an old gnome in a starry indigo robe and a small green goblin in a grey waistcoat
  a silver-haired woman in a white surcoat with a gold sun, an old gnome in a starry indigo robe and a broad man in a dark green tunic with a scar through one eyebrow
frase folla
  [se salve>=3 & perdita=no] Families with children being led safely away between the stalls
  [se da_tessa=io & sorte.tessa!=morta & bimbo.tessa=salvo] A woman with a sewing needle in her hair and her four sons taking shelter behind a market cart
  [se ferite>=2] Townspeople carrying neighbours away on wooden shutters used as stretchers
  Townspeople hiding under market stalls and behind carts
frase esito
  [se persa_fontana=1 & sorte.tessa!=morta & bimbo.tessa=salvo] Tessa's sons throw a wide net from the edge of the square
  [se segno.rete & bimbo.tessa=salvo] A wide fishing net hangs in the air, thrown by Tessa's sons
  Broken glasses and overturned pots glitter on the cobblestones
frase origine
  [se protagonista=sera] A small side door of a seaside sanctuary on a rainy night, seen from above, from a little bronze bell: a hand holding an old iron key keeps the door open for a hooded pilgrim in a soaked cloak and long black velvet gloves, who holds an unlit candle, face hidden by the hood
  [se protagonista=fenwald] A Tower laboratory seen from the centre of a practice rune on a worktable, looking up at a young woman tracing a stroke, her face turned away. Beside her, a teacher’s ink-stained hands hold a lamp. A pot of mint stands on the table
  [se protagonista=kaelos] A dawn market square seen from the dark still water of a stone fountain: a bronze dragonborn man rests his bare palm on the cold rim beside a wagon receipt, while three faint handprints linger in red sand at the bottom of the water
  [se protagonista=campana] Inside a coastal bell tower before sunrise, two still bronze bells with hanging clappers, a narrow gap of pale sky between them, a taut rope in the foreground
  [se protagonista=rete] Underwater view up through wet fishing mesh, an overturned wooden stool caught in the net with a long fishing knife wedged between its rungs, floral ribbon on the handle, a hand hauling the net above
  [se protagonista=corsia] Close view from behind a thin translucent ward register held to lamplight, a quill pressing two crowded handwritten entries onto the last line, mismatched hospital beds beyond
  [se protagonista=miniera] A stone bridge with white pebbles along the parapet above a dark river, a worker seen from behind leaning over the wall, a cloth sack tied with a shirt sleeve in the grass
  [se protagonista=tetti] Low view from a net shed courtyard toward a whitewashed tiled roof, a startled figure peering over the eaves, a chalky hand and a knife beside taut fishing mesh in the foreground
  [se protagonista=carico] Close view across a wagon bed laden with six cloth bales, a quill signing a freight slip as an assistant withdraws two fingers from the corner of the paper
  [se protagonista=commilitone] A night watch beside fading embers, a weary guard seen from the side pulling a blanket up over a sleeping companion’s shoulder, two wooden dice on a flat stone
  [se protagonista=fede_buona] Two straw hats on folding cots seen from a moored ferry, a frying pan sticking out of a sack on the quay
  [se protagonista=fede_neutra] A basket maker comparing his profile with a wax likeness on a wooden board in the market arcade
  [se protagonista=fede_malvagia] A closed serving hatch reflected on an empty glass standing on a charcoal cross on a napkin
  A smoky underground card table seen from a hanging bronze lamp: a player seen from above holds a fan of cards and leans over a few last coins, while an elegant old hand with a butter knife waits in the shadow behind the chair

// ---------- TESSERE ----------
tessera pane_e_sale | peso: 89 | titolo: Alla tavola di Bastiano
  [se credente & pantheon=terre] Il primo pezzo di pane è tornato dalla cucina con una fetta di formaggio sopra. A impastare era stato Bastiano.
  [se credente & pantheon=classico] A notte fonda il campanaro di turno è sceso in piazza. Bastiano gli ha scaldato il piatto tenuto da parte alla seconda strofa.
  [se credente & pantheon=reami] A fine cena l’ultimo a ricevere il pane ha attraversato tutta la piazza per restituire un pizzico di sale al primo. L’ha trovato già in camicia da notte.
  [se credente & pantheon=norrene] Al primo brindisi un marinaio ha portato un bicchiere al compagno di guardia sulla barca. Al secondo gli ha portato anche lo stufato.
  [se credente & pantheon=greche] La mattina dopo Bastiano ha spostato la panca. L’unico tratto di terra fra le pietre della piazza, dove la sera prima era stato versato il vino, ora è a portata di mano.
  [se credente & pantheon=egizie & (sorte.fornaia=morta | bimbo.fornaia=morto)] Bastiano ha tagliato una pera in diciassette spicchi.
  [se credente & pantheon=egizie] Bastiano ha tagliato una pera in diciassette spicchi. La fornaia ha voluto vedere il coltello e se l’è fatto prestare per la festa dei nipoti.
  [se credente & pantheon=celtiche] Al terzo colpo sul tavolo è saltato il cucchiaio di Bastiano. Per cercarlo sotto la panca ha ritrovato il mazzo delle chiavi della cantina.
  [se (divinita=ao | divinita=ao_classico) & bambini_morti=0] A fine cena Bastiano ha fatto sollevare il tavolo a quattro facchini. Il calzolaio ha rimesso il tacco alla scarpa di {nome} e sotto la gamba corta ha inchiodato un tacco nuovo.
  salta
tessera ospizio | peso: 100 | titolo: L’ospizio del porto
  [se soldi=reparto & primo_letto=1] Per fare spazio ai venti letti, tutti diversi e arrivati su due carri, hanno portato fuori le reti vecchie. Tea ha dormito nel primo per undici ore senza togliersi le scarpe. Al risveglio ha cambiato le lenzuola per una donna di Ranaccia con due gemelli.
  [se soldi=reparto] Al posto delle reti ci sono venti letti, ancora senza tende. Di notte Tea fa il giro con la lampada bassa. Sotto il quarantotto barrato qualcuno ha scritto «paggato» e un’altra mano ha cancellato una g.
  [se soldi=meta] Tea ha lasciato spazio fra i dieci letti nuovi. Nell’altra metà della stanza Mina gioca al mare fra le reti. Ogni mattina Tea controlla la data segnata sul muro.
  [se soldi=argano] L’argano del cordaio fa due cigolii a ogni giro. I due cugini si danno il cambio e riempiono tutte le brocche alla cisterna. Da tre giorni non si ammala nessuno e Tea ha potuto comprarsi un paio di scarpe.
  [se soldi=debito] I letti sono ancora venti per ventuno malati. Tea ha ripassato il quarantotto sul muro, che cominciava a sbiadire.
  [se tea=amica] Con venti letti e nuovi malati, Tea stende due coperte per terra e dice che almeno laggiù c’è fresco. Se qualcuno chiede di noi, dice che siamo in viaggio e riprende il giro.
  I malati sono ventiquattro, i letti venti. Tea ha tirato una corda nello stanzone delle reti e ci ha steso delle coperte per dare un po’ di riparo a chi dorme a terra.
tessera personale | peso: 98 | titolo: La tua storia
  [se protagonista=sera & confidente=nessuno & segno.conca] Da quando ho visto la pellegrina accendere la candela, mi chiedo quanto di quello che mi ha detto fosse vero. Madre Alba mi ha spedito del miele senza biglietto. Ho messo il barattolo dietro gli altri.
  [se protagonista=sera & confidente=nessuno & chiave=mano] Per combattere ho passato la chiave nella sinistra, poi l’ho rimessa nella destra. Nessuno mi ha chiesto perché la tenessi in mano. Per domani ho pronta almeno la prima parte della risposta. Quella è vera.
  [se protagonista=sera & confidente=nessuno] A sei persone ho parlato della teca vuota. A nessuno ho detto della porta. Dal letto Mina mi ha chiesto come fosse entrata quella donna. Le ho detto di dormire. Era già tardi.
  [se protagonista=sera & chiave=sacca] Ho detto che la porta l’ho aperta io. Ho tolto la chiave dal calzino e l’ho lasciata sul comodino. Ora devo salire da Madre Alba e dirglielo con le stesse parole.
  [se protagonista=sera] Ho raccontato tutto a una persona e con me si comporta come prima. Da Madre Alba ci sono due ore a piedi. Ho preparato solo l’inizio: «Io ho aperto la porta.»
  [se protagonista=fenwald & confidente=nessuno & segno.conca] Ho ricopiato il sette col ricciolo quattro volte, sempre uguale al modello sul muro. A margine ho scritto che è un modo abbastanza diffuso di fare i sette. Agli altri ho detto che la grafia era bella.
  [se protagonista=fenwald & confidente=nessuno] A chi mi ha chiesto del libro ho risposto che la runa era intatta. Nessuno mi ha chiesto chi sapesse dove tenevo la chiave. Meno male.
  [se protagonista=fenwald & segno.conca] Ho raccontato che solo la mia allieva sapeva dove tenevo la chiave. Un sette col mio ricciolo non basta per dire che sia stata lei a scrivere sul muro. La sua risata, quando mi ha corretto, me la ricordo ancora.
  [se protagonista=fenwald] Ho raccontato della mia allieva. Solo a lei avevo detto dove tenevo la chiave. Mi hanno chiesto com’era. Ho risposto per un’ora. Solo alla fine ho capito che ne parlavo ancora con orgoglio, al presente.
  [se protagonista=kaelos & confidente=nessuno] La scadenza resta sul foglio e non ne ho parlato con nessuno. Di notte appoggio la mano sul bordo della brocca. L’acqua resta ferma.
  [se protagonista=kaelos & confidente=tea] Ho parlato del patto a Tea. Non mi ha chiesto di annullarlo. Mi ha chiesto se avevo già cenato e ha segnato la data sul muro.
  [se protagonista=kaelos] Ho detto a una persona della scadenza e delle tre firme che mancano. È il primo atto che non tengo soltanto io.
  [se protagonista=pizzik & soldi=debito] Me ne mancano centocinquanta. Alla gilda hanno contato due volte le monete che ho portato. Una signora ha chiesto chi le aveva mandate e intanto si è tagliata un’altra fetta di pane da imburrare.
  [se protagonista=pizzik & confidente!=nessuno & confidente!=tea] Devo ancora duecento monete. A tavola chi lo sapeva mi ha versato da bere, con la borsa bene in vista. Solo a fine cena ho capito quanto mi avesse fatto piacere.
  [se protagonista=pizzik & confidente=tea] Devo ancora duecento monete. Tea ha messo il mio nome sotto quello del ventunesimo malato. Come malattia ha scritto «conti», così al prossimo giro si ricorda di chiedermi come va.
  [se protagonista=campana & confidente!=nessuno] Dopo che ne ho parlato in corridoio, abbiamo provato a rifare la nota insieme. La mattina dopo ci siamo trovati alla finestra prima delle cinque, senza metterci d’accordo.
  [se protagonista=campana] Prima delle cinque ho teso l’orecchio alla finestra. Ho sentito le due campane di Brel. Per la terza ho aspettato finché Bastiano ha portato il pane.
  [se protagonista=rete & sorte.pescatore=morta] salta
  [se protagonista=rete & confidente!=nessuno] Al vecchio ho raccontato anche la parte che avrei preferito tenere per me. Mi ha fatto sedere sullo sgabello e ha voluto che gli insegnassi quel punto che tiene anche sotto tiro.
  [se protagonista=rete] Al mattino il vecchio ha controllato la rete un palmo alla volta. Mi aspettavo che mi chiedesse del taglio. Voleva sapere se domani uscivo ancora con lui.
  [se protagonista=corsia & confidente!=nessuno] La mattina dopo, insieme al pane per i letti è arrivata una fetta per chi fa il giro. Qualcuno aveva riferito in cucina il mio discorso sulla cena. Ho mangiato prima che si freddasse.
  [se protagonista=corsia] Al mattino ho visto passare ventuno scodelle. L’ultima era di legno, col manico di una tazza. Per far tornare il conto Bastiano ha dovuto frugare in credenza.
  [se protagonista=miniera & confidente!=nessuno] Ho ripetuto a Neri quello che avevo detto in corridoio. Mi ha chiesto di accompagnarlo almeno fino al carro. Il cavallo aspettava e noi abbiamo fatto la strada più lunga.
  [se protagonista=miniera] Quando Neri mi ha chiesto cos’avevo da fare il giorno della partenza, ho tirato fuori ago e filo. Gli ho sistemato il colletto senza rispondergli.
  [se protagonista=tetti & confidente!=nessuno] Ho portato il ragazzo sul tetto e gli ho fatto vedere quanto si distingue da lassù. Ha provato a gridare verso il cortile. Stavolta il salto l’ho fatto io.
  [se protagonista=tetti] Prima di ripartire ho guardato il cortile dal basso. Da dove stava il ragazzo il sole arriva dritto negli occhi. Può darsi che di me abbia sentito soltanto la voce.
  [se protagonista=carico & confidente!=nessuno] Ho fatto leggere al ragazzo il conto per intero. Ha diviso il totale per sei e mi ha chiesto se la prossima volta voglio cominciare con una balla sola.
  [se protagonista=carico] Ho messo via la carta con la mia firma. Sotto ci ho scritto quanto potevo pagare davvero, e ho lasciato il resto della riga in bianco.
  [se protagonista=commilitone & confidente!=nessuno] Ho chiesto a Lupo perché quella volta mi abbia lasciato dormire. Dice che russavo così forte che da lontano sembravamo almeno in quattro.
  [se protagonista=commilitone] A fine cena ho trovato Lupo con la testa sulle braccia. Gli ho tirato su il mantello e ho fatto la guardia alla porta finché si è svegliato.
  [se protagonista=fede_buona & confidente!=nessuno] Mentre rimettevo a posto la padella di Lino, chi mi aveva ascoltato in corridoio mi ha chiesto che fine avesse fatto il pesce di mio padre. Ho dovuto pensarci un momento. L’avevamo mangiato tutti insieme sul molo. Mi ha fatto bene ricordarmi anche quella parte della giornata.
  [se protagonista=fede_buona] Ho rimesso la padella di Lino nella sacca col manico di fuori, come l’avevo trovata. Mi manca il rumore che fa la mattina quando ci batte sopra il cucchiaio per chiamarci a mangiare. Stasera ho appoggiato l’orecchio alla porta per sentire se tossiva ancora.
  [se protagonista=fede_neutra & confidente!=nessuno] A cena ho mostrato il profilo di cera a chi mi aveva ascoltato in corridoio. «Adesso copri il naso e dimmi se ti sembra ancora Elio.» Per la prima volta da stamattina ho avuto il coraggio di guardare anch’io.
  [se protagonista=fede_neutra] Prima di chiudere la cassetta ho girato ancora una volta il profilo di cera verso la luce. Ormai riconoscerei Elio anche di spalle. Mi spaventa pensare a quante volte, per dare un nome a un morto, mi è bastato molto meno.
  [se protagonista=fede_malvagia & confidente!=nessuno] A cena ho chiesto a chi mi aveva ascoltato in corridoio quanto voleva per tenere la bocca chiusa. Mi ha passato il piatto e ha chiesto un’altra fetta di pane. Che sollievo quando ho capito che mi stava prendendo in giro.
  [se protagonista=fede_malvagia] Ho disegnato a memoria la saletta della Triglia, fino alla croce sul tovagliolo di Nuto. Per la prima volta da quando faccio questo mestiere mi preoccupa sapere quanto si sente dall’altra parte del muro quando parlo io.
  [se protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik & protagonista!=kaelos] salta
  [se protagonista=pizzik & (presente.kaelos | caduto.kaelos)] A Kaelos ho detto quanto devo alla gilda. Almeno con lui posso risparmiarmi la storia del buttafuori che sarebbe mio parente. Mi mancano ancora duecento monete.
  Devo ancora duecento monete. A cena ho riso parecchio e ho tenuto per me la faccenda. Quando il buttafuori è passato a salutarmi, ho detto che era un parente.
tessera tessa | peso: 95 | titolo: Tessa Ago
  [se sorte.tessa=morta & bimbo.tessa=salvo] I figli di Tessa finiscono di calafatare la barca. Quando rimettono la vela, si vede fin dove l’aveva rammendata la madre. Da lì in poi i punti vanno un po’ di traverso.
  [se sorte.tessa=morta] salta
  [se bimbo.tessa=morto] Tessa scende al molo e si siede con la schiena contro la barca. Il più piccolo dei tre figli le porta da casa il cuscino che usa per cucire. Lei ne solleva un angolo perché ci si sieda anche lui.
  [se accanto=tessa & fe_ago] Tessa continua a tenere la barca in secca. Se qualcuno le chiede del prestito, mostra l’ago spezzato.
  [se accanto=tessa & (da_tessa!=nessuno | rammendo!=no)] Tessa passa le sere a calafatare la barca con la lampada al collo. I figli l’aiutano senza discutere perché credono che abbia trovato un acquirente. Lei li lascia fare e per una settimana in casa si litiga meno del solito.
  [se accanto=tessa] Sul fianco della barca Tessa ha scritto «venticinque» a gesso e dice a chi passa che i soldi andranno all’ospizio. Il più piccolo dei figli ci va ogni sera, zoppicando, a controllare che si legga ancora.
  [se da_tessa=io] I figli di Tessa hanno inciso il mio nome sul remo sinistro. Tessa ha visto l’errore e ha detto di lasciarlo. Così si riconosce di chi è il lavoro.
  [se da_tessa=altri] Tessa ha cucito quattro colletti nuovi per i figli. Dentro ci ha fissato quattro prese di spago, per poterli afferrare meglio se dovesse ricapitare.
  [se rammendo!=no] Nella rete Tessa ha trovato un buco fatto da un pesce. È l’unico che ha preso e l’hanno diviso in cinque, a tavola con la tovaglia.
  Il più piccolo dei figli di Tessa fa il giro della fontana per mostrarle che può camminare, anche se zoppica. Lei lo tiene d’occhio mentre ricuce una vela. Quando le chiedono dei forestieri, si concentra sull’ago.
tessera lutto | peso: 94 | titolo: Sulla scogliera
  [se morti=1 & bambini_morti=0 & sorte.tessa=morta] Il giorno del funerale di Tessa le reti al molo restano asciutte. Sulla scogliera i figli si passano l’ago per dare gli ultimi punti al sudario che hanno cucito insieme.
  [se morti=1 & bambini_morti=0 & sorte.cordaio=morta] Il banco del cordaio resta chiuso. Sulla scogliera, quando è ora di calare la cassa, sua moglie svolge la gomena che ha portato da casa e ne passa un capo ai vicini.
  [se morti=1 & bambini_morti=0 & sorte.fornaia=morta] Dopo il funerale della fornaia sulla scogliera, a Brel per tre giorni non si trova pane. La quarta mattina i nipoti riaccendono il forno. Prima che sia pronta la prima infornata c’è già la fila.
  [se morti=1 & bambini_morti=0 & sorte.pescatore=morta] Al funerale sulla scogliera va tutta la piazza. Sulla strada del ritorno chi sa la leggenda di Merenvale la racconta a chi non l’ha mai sentita.
  [se morti>=2 & bambini_morti=0] Il giorno del funerale metà dei banchi del mercato resta chiusa. Dalla piazza sale alla scogliera un solo corteo per tutti quelli che Brel ha perso alla fontana.
  salta
tessera famiglie | peso: 90 | titolo: Le famiglie della fontana
  [se perdita=bambino] La mattina dopo una donna passa dalla fontana con le brocche per chi è rimasto a casa. Davanti a ogni porta ne posa una. Aspetta di sentire il chiavistello prima di andare alla porta successiva.
  [se perdita=tutti] La mattina dopo i vicini si ritrovano alla fontana per dividersi il lavoro. Quando hanno finito di decidere chi va al mercato e chi resta coi ragazzi, uno torna a casa a prendere le chiavi.
  [se morti=1 & bambini_morti=0] Le altre famiglie si danno il cambio sulla panca accanto alla vasca. Anche quando c’è da stringersi per far sedere qualcuno, un posto resta libero.
  [se morti>=2 & bambini_morti=0] Alla fontana di Brel non viene più nessuno ad attingere acqua. Chi era in piazza quella mattina fa il giro largo anche quando ha le mani vuote.
  [se salve=4 & perdita=no] Le quattro famiglie hanno messo una panca accanto alla vasca. La sera si danno il cambio lì, con le spalle all’acqua, e cantano tutti e quindici. Fanno posto anche al cordaio, che stona.
  [se ferite=1 & perdita=no & persa_fontana=0 & (sorte.cordaio=ferita | sorte.pescatore=ferita)] Il braccio guarisce bene. Per una pera il malato lo mostra ai bambini e racconta come si è rotto. A ogni racconto alza un po’ la mano per indicare quanto erano alti gli annegati.
  [se salve=3 & perdita=no] Tre famiglie passano ogni mattina dalla fontana, salutano da lontano e proseguono. La quarta preferisce girare per l’altra strada e gli altri la lasciano fare.
  [se persa_fontana=1 & perdita=no] Al mercato, quando raccontano come si sono salvati, tirano fuori la rete, la gomena e la panca. Qualcuno ricorda a voce più bassa che i forestieri erano davanti alla vasca mentre loro si riparavano sotto i banchi.
  [se gatto=1 & sorte.cordaio!=morta] Il gatto del cordaio è sceso dal campanile prima di cena. Ora dorme sulla gomena dalla parte di terra. Il cordaio racconta che l’ho visto io. Dice che chi vive a Brel non si ferma mai a guardare in alto.
  [se ferite>=2 & perdita=no & (sorte.cordaio=ferita | sorte.pescatore=ferita)] All’ospizio chi ha un braccio steccato ha ancora fiato per raccontare la storia della fontana. Tea gli chiede di lasciare il tempo di ordinare da mangiare anche a chi è sul punto di riaddormentarsi.
  [se pane=1 & sorte.fornaia!=morta] La fornaia ha dato il mio nome a una pagnotta bassa e scura, con la crosta dura. Al mercato la chiedono per nome.
  Per attingere alla fontana usano un secchio con la corda lunga. Per strada le famiglie che erano lì quella mattina si riconoscono e si salutano con un cenno.
tessera tea | peso: 88 | titolo: Tea
  [se tea=amica & accanto=tea] Tea si è svegliata all’alba sul tavolo di Bastiano con quattro mantelli addosso. Li ha restituiti tutti piegati. Sul mio ha cucito un bottone.
  [se tea=amica & giro=nomi] Sul foglio nuovo Tea scrive per esteso da dove viene l’acqua di ogni malato. Ha aggiunto il mio nome accanto a «cisterna», nel caso mi serva un letto.
  [se tea=amica & tea_detto=lavate] Tea usa una metà dello straccio per le brocche e l’altra per il davanzale. Ogni volta che le stende ad asciugare una accanto all’altra le viene da ridere.
  [se tea=amica] Al posto delle dodici brocche con la riga, Tea ne ha comprate dodici blu, un po’ storte e più economiche. Al mattino ne riempie due e aspetta che qualcuno venga a prendere la seconda.
  [se tea_detto=nomi] Tea tiene su un foglio i dodici nomi e di sera va a chiedere come stanno. Il settimo si chiama Lello. A lui porta l’acqua per primo, anche se ogni volta lui si lamenta che è fredda.
  [se tea_detto=vero] Tea ha segnato con la stoffa rossa le brocche della cisterna e ha rotto le altre in cortile. Fa ancora i sessantadue gradini cinque volte al giorno, ma sul viso le si vede meno la stanchezza.
  [se tea_detto=fiume] Agli ammalati Tea spiega che la polvere è arrivata dal fiume. Quando è sola lava di nuovo il cucchiaio e lo infila nel cassetto in mezzo agli altri.
  [se fiducia_tea>=3] Tea riesce di nuovo a dormire tre ore sotto la lampada accesa in mezzo alla stanza. Al risveglio conta i letti prima ancora di alzarsi.
  Una volta al giorno Tea si ferma per il tempo di cambiare una pezza e si siede fra il quinto e il sesto letto. La lasciano in pace. Ogni tanto chi dorme nel sesto le posa una mano sulla testa.
tessera acqua | peso: 85 | titolo: L’acqua
  [se segno.condotto & (soldi=argano | secchio=1)] Da quando si beve solo dalla cisterna, nessuno si è più ammalato. Per chi ha ancora la febbre serviranno altre cure.
  [se segno.condotto] Ora si sa perché l’acqua della cisterna è buona. Lungo il fiume hanno segnato i pozzi con stracci neri. Tea sa anche chi ci va lo stesso di notte per risparmiarsi la strada.
  [se riva=1 & ha.boccetta] Nella mia boccetta la polvere si posa ogni sera e torna a mescolarsi all’acqua quando riprendo a camminare. Il Verno scende ancora torbido dalle colline. A monte qualcuno deve aver aperto un passaggio.
  [se riva=1] La mattina dopo, sull’imbocco murato ci sono due file di mattoni in più. Il muratore, che ha una figlia nel letto nove, ha rifiutato il pagamento. Fuori dal muro passa ancora il Verno, limpido in mezzo e nero sul bordo.
  Non abbiamo visto da dove entra l’acqua della cisterna. Tea assaggia la prima brocca e aspetta un’ora prima di darla ai bambini. Finora l’acqua è sempre stata buona.
tessera malati | peso: 80 | titolo: I malati dell’ospizio
  [se guarito=mina & dopo_cura=gesto] Mina è uscita sulle sue gambe, con le scarpe prese in prestito. Torna ogni pomeriggio e stringe la mano a tutti i malati, come mi ha visto fare.
  [se guarito=mina] Il letto di Mina è rimasto vuoto quasi un’ora. Prima di andare ha passato la calce della cugina su tutte e quarantasei le crepe. I malati ora discutono di dove porti quel fiume bianco.
  [se guarito=giusto] Giusto è tornato sul campanile e ha legato i battenti con uno straccio. Dice che è meglio aspettare prima di rispondere. La sera guarda verso il mare e batte il tempo con un dito.
  [se ascolta=1] Da quando qualcuno lo ha ascoltato, Giusto parla del tempo e del prezzo delle candele con gli altri malati. Ha ancora la febbre. Quando si addormenta, tiene la mano aperta contro il pavimento.
  [se mina_crepe=1] Mina ha ancora la febbre. È arrivata a quarantanove crepe e mezza. Quella corta la conta sempre per ultima.
  Dopo due giorni Giusto dice «ascolta» proprio nelle pause in cui Mina prende fiato fra un numero e l’altro. Tea ha provato a separarli ma la mattina dopo ha ritrovato i letti vicini.
tessera moneta | peso: 75 | titolo: Le monete degli annegati
  [se moneta_chi=io & moneta_sa!=no] Tengo addosso le due monete. Sono sempre tiepide. Le separo in due tasche e al mattino le trovo una sopra l’altra. Vicino all’acqua evito di dire Merenvale.
  [se moneta_chi=io] Tengo le due monete. Se mi chiedono cosa siano, dico che sono un ricordo. Non so di chi. Anche se le separo, al mattino le ritrovo una sopra l’altra.
  [se moneta_chi=fenwald & presente.fenwald] Fenwald ha misurato e pesato le monete e ne ha disegnata una per pagina. Una sera si è sorpreso a chiedere scusa ad alta voce per il disturbo. Da allora non le ha più esaminate.
  [se moneta_chi=sera & presente.sera] Ogni sera Sera scioglie il nodo del fazzoletto per controllare che ci siano entrambe le monete. Da un pezzo nessuno le affidava qualcosa. Riannoda il fazzoletto con cura.
  [se moneta_chi=kaelos & presente.kaelos] Kaelos tiene le due monete in una busta di carta spessa, separata dal resto. Ogni sera controlla la chiusura con il dito senza aprirla.
  [se moneta_chi=tessa] Tessa ha cucito le monete nel grembiule. Quando si china sulla fontana l’orlo si tira di un dito verso il mare. Lei lo tiene fermo col ginocchio e lavora.
  [se moneta_chi=morti] Hanno sepolto i due annegati sulla scogliera, ciascuno con la sua moneta al collo. La bottonaia ha aggiunto il bottone che mancava. Sulla lapide, al posto dei nomi, si legge «ospiti».
  [se moneta_chi=vendute] Per le due monete di bronzo ne ho avute dieci d’oro. Tre scale sotto il porto, ora sono esposte sotto una lampada schermata. Sul cartellino il prezzo è già triplicato.
  Quando si è fatto buio, chi aveva le monete in tasca se le è tenute. A quell’ora nessuno aveva più voglia di prenderle in consegna.
tessera conca | peso: 70 | titolo: La stanza rotonda
  [se segno.conca & chiave_conca=io & conca_gesto=voce] Da quando ho preso la chiave, ripenso a quando ho chiesto chi c’era. Di notte, quando il vento si ferma, mi chiedo ancora se il silenzio della Conca fosse una risposta.
  [se segno.conca & chiave_conca=io] Ho una delle due chiavi. Due notti dopo Tea ha trovato della cera fresca davanti alla serratura della porta di bronzo.
  [se segno.conca & chiave_conca=tea] Tea tiene la chiave fra quella della dispensa e quella del lavatoio. Scende ogni giorno a spolverare la Conca. Prima di richiudere controlla il muro e borbotta che potevano almeno chiedere il permesso.
  [se segno.conca & chiave_conca=aperta] Al mattino la porta di bronzo è chiusa. Sullo stuoino qualcuno ha lasciato una candela nuova con un nastro.
  [se segno.conca & chiave_conca=no] L’ultima volta che ho visto la chiave era ancora nella serratura della porta di bronzo.
  [se segno.condotto] Tea appoggia le scope alla porta di bronzo, ancora chiusa. Dice che da allora ronzano meno e che in ogni caso non sapeva dove metterle.
  Fra il nono e il decimo letto sale ancora la nota che non abbiamo potuto seguire. Tea ci ha messo un tappeto. Il suono passa lo stesso e chi scende dal letto trova caldo sotto i piedi.
tessera date | peso: 66 | titolo: Le date della Conca
  [se date=copiate] Tengo in sacca il foglio piegato in quattro. Quasi ogni mattina ci trovo la data di oggi. Mi fermo un momento su quella riga. Non so a chi appartenga.
  [se date=aggiunta] Due giorni dopo qualcuno ha fatto un segno piccolo e preciso accanto alla data che ho scritto. È lo stesso segno che c’è vicino a tutte le altre.
  [se date=cancellate] Due giorni dopo hanno riscritto la colonna che avevo cancellato, con la stessa grafia e nello stesso ordine. Stavolta hanno premuto di più il gesso.
  [se segno.conca] Tea è scesa a leggere le date sul muro. Quando ha trovato il proprio compleanno ha detto «ah» ed è tornata alle pezze.
  I bicchieri di Bastiano hanno ripreso a ronzare la sera. Al banco c’è chi conta i giorni passati e si chiede quanto durerà.
tessera hilde | peso: 62 | titolo: Hilde Brunagor
  [se caduto.hilde & !presente.hilde] Il grembiule di Hilde è ancora al chiodo. Nel forziere c’erano undici monete, la poesia e il conto del secondo reparto, preciso al centesimo. All’ingresso usano la sua mazza per tenere aperta la porta.
  [se classe=chierico & curando!=nessuno] Quattro giorni dopo, Hilde è tornata da Valdoro con il mulo zoppo, undici monete e una poesia. Alle notizie sull’acqua ha posato i sacchi in silenzio. Poi ha chiesto chi aveva recitato il rito e quale avesse usato.
  [se classe=ladro | classe=chierico] Quattro giorni dopo, Hilde è arrivata da Valdoro con un mulo zoppo, undici monete e una poesia. Ha ascoltato il racconto senza sedersi. Poi ha staccato l’aglio dalle finestre e ha chiesto chi fossero i forestieri e se avevano mangiato.
  [se accanto=hilde] Hilde ha lasciato vicino alla porta uno zaino con la corda, il brodo secco e la falce per le erbe del Cerchio delle Querce. Ogni tanto lo guarda, poi si volta verso di me.
  [se soldi=tenute & fiducia_hilde<=1] Durante il viaggio Hilde evita di parlare dei soldi. Quando passiamo davanti a una locanda, conta le coperte che abbiamo e quelle che le mancano.
  [se poesia=1] Hilde ha appeso la poesia della rondine vicino alle istruzioni per lavarsi le mani. Due malati hanno pianto leggendola e lei si è assicurata che non fosse salita la febbre.
  [se obolo=1] Sotto Valdoro, nel registro delle offerte, Hilde ha aggiunto e sottolineato «Brel, forestieri, una». Fa vedere quella riga ogni volta che va a chiedere soldi.
  [se paga=lasciata | paga=meta] Da Valdoro, racconta Hilde, ha riportato undici monete e una spada. Ha già trovato dove spendere tutte le monete. Dice che per la spada deve mettere in tavola di più, ma quando c’è da spostare i letti sa a chi chiedere.
  Tolto l’aglio dalle finestre, Hilde l’ha usato per il brodo. A chi le ricorda quello che diceva dell’aria risponde che ogni tanto bisogna aprire lo stesso, per cambiare odore.
tessera sera | peso: 60 | titolo: Il santuario di Santa Maren
  [se protagonista=sera & pellegrino=taciuto] Il pellegrino è sceso al tramonto dopo aver visto la teca vuota. Mi ha salutato da lontano e ringraziato per le indicazioni. A Ida racconta quanto era bello il vetro.
  [se protagonista=sera & pellegrino=verita] Dopo aver toccato il vetro anche per Ida, il pellegrino è tornato all’ospizio e ha chiesto se c’era da fasciare qualche piede. Ne ha fasciati nove, perché per vedere la teca vuota gli era bastato poco.
  [se protagonista=sera & pellegrino=fasciato] A metà salita il pellegrino si è accorto che gli avevo rifatto la fasciatura e non gli avevo risposto. Al ritorno ha lasciato da Bastiano delle calze fatte da Ida per chi fosse stato gentile con lui.
  [se protagonista=sera] salta
  [se caduto.sera & !presente.sera] Hanno riportato lo scudo di Sera su un carro di rape. Madre Alba è andata ad aspettarlo al cancello. Nella fodera ha trovato un foglio con scritto solo «devo dirle una cosa». Ha messo il foglio nella teca.
  [se accanto=sera] Durante il viaggio Sera rallenta per aspettarmi. Quando la raggiungo prende fiato e dice che forse pioverà. Da giorni vorrebbe parlarmi e finisce sempre per parlare del tempo.
  [se guanti_sera>=1] A ogni porta chiediamo dei guanti neri. Io guardo le mani. Sera guarda in faccia chi ci risponde. La preoccupa che finora sembrino aver detto tutti la verità.
  [se fiducia_sera<=1] Sera cammina, si scalda e mangia con noi. Per la preghiera della sera si allontana sempre di dodici passi.
  Sera passa il panno solo all’interno dello scudo. Di notte dorme poco e, quando bussano alla porta di una locanda, si sveglia prima degli altri.
tessera fenwald | peso: 58 | titolo: Il Tomo delle Maree
  [se protagonista=fenwald & lettera=menta] Dopo i tre inizi e la riga sulla menta ho chiuso la lettera. L’ho affidata a un carrettiere diretto a Cinderwick con scritto «far proseguire». Appena è partito ho ripensato al tono. Forse era troppo gentile.
  [se protagonista=fenwald & lettera=strappata] Una sera, per esercizio, ho ricomposto sul tavolo i pezzi che tenevo in tasca. Manca l’angolo col nome.
  [se protagonista=fenwald] Ho ancora in tasca la lettera coi tre inizi. L’acqua della fontana ha sciolto l’inchiostro dei primi due. Il terzo si legge ancora dai segni della penna, che ha bucato il foglio.
  [se caduto.fenwald & !presente.fenwald] L’ultima nota del quaderno di Fenwald si ferma alle tre e venti, a metà parola. Aveva ancora la matita dietro l’orecchio. A Cinderwick hanno tolto per qualche tempo il suo nome dall’elenco dei ritardi, poi l’hanno rimesso.
  [se accanto=fenwald] Fenwald mi ha fatto leggere una lettera cortese di quattro righe, senza domande. Voleva sapere se si capiva che era preoccupato. Gli ho detto di sì e l’ha piegata soddisfatto.
  [se matita=altra] Fenwald si stupisce di avere due matite. Per disegnare le carrucole usa solo quella che gli ho dato. Dice che gli viene un altro tratto.
  [se matita=detta] Prima di alzarsi Fenwald trova la matita dietro l’orecchio e sorride. Quando cerca gli stivali, gli diciamo dove sono, uno alla volta.
  [se fiducia_fenwald>=3] Fenwald mi ha affidato il quaderno per una giornata. Ogni mezz’ora chiedeva se pesava. La sera ha controllato le pagine con le stelle, poi me l’ha riaffidato.
  Fenwald ricopia i cartelli della strada. Quello della miniera l’ha copiato due volte, perché non si spiega la vernice fresca dopo tanti anni di chiusura.
tessera pizzik | peso: 56 | titolo: La gilda di Sottoporto
  [se protagonista=pizzik & soldi=debito] Il buttafuori mi ha tenuto aperta la porticina. Non l’aveva mai fatto per nessuno. Ho detto «stasera no, grazie». Ha richiuso quando mi ha visto andare via.
  [se protagonista=pizzik & gilda=promessa] Il buttafuori ha detto che pagherò tutto, interessi compresi. Quasi tutti hanno riso con affetto. La signora che imburrava il pane ha chiesto se c’ero alla fontana. Ha fatto cenno di darmi altro tempo.
  [se protagonista=pizzik & gilda=vanto] A Sottoporto scommettono su cosa cercherò di rubare. Quasi tutti puntano sulla campana. Lì per lì mi è sembrata un’idea sciocca. Ci ho pensato tutta la notte.
  [se protagonista=pizzik & gilda=spugna] Il buttafuori dice che gli ho portato fortuna. Ha venduto le altre due spugne e adesso espone il prezzo sulla porta. Mi ricorda il debito con più garbo. La cifra è sempre quella.
  [se protagonista=pizzik] salta
  [se caduto.pizzik & !presente.pizzik] Nelle tasche di Pizzik c’erano tre bussolotti, una pallina e le borse ancora intatte di quasi tutti i presenti. La gilda ha mandato una corona col conto attaccato. Bastiano ha saldato il conto e tenuto la corona.
  [se accanto=pizzik & perdita=no] Pizzik tiene la pera in tasca in un fazzoletto rubato. Dice che quando andrà a male ne cercherà un’altra uguale.
  [se bussolotti=perso] Abbiamo cominciato a chiamare per nome la moneta dei bussolotti. Pizzik me l’ha restituita due volte e in mezzo se l’è vinta di nuovo.
  [se bussolotti=scoperto] Pizzik mi ha mostrato apposta il trucco sbagliato per la pallina. Gliel’ho fatto notare e da allora dice in giro che lavoriamo insieme.
  [se fiducia_pizzik<=1] Pizzik dorme vestito con la finestra socchiusa e la sacca per cuscino. Ogni mattina ha l’aria stupita di essersi svegliato ancora lì.
  Pizzik evita il magazzino delle reti e dice che è per l’umidità. Quando una notte gli hanno lasciato una spugna sul davanzale, ha cambiato stanza.
tessera renzo | peso: 54 | titolo: Renzo Calvani
  [se caduto.renzo & !presente.renzo] Bastiano ha bruciato uno per uno i conti di Renzo Calvani. Sull’ultimo si leggeva ancora «capitano» sotto una riga di penna. Prima di buttarlo nel fuoco l’ha riscritto.
  [se classe!=ladro & classe!=chierico] Alla fontana un uomo dalle spalle larghe e con una cicatrice sul sopracciglio ha rovesciato un tavolo per riparare un cane. Finito lo stufato in piedi, è partito per Valdoro e ha lasciato il conto da Bastiano, firmato «R. Calvani».
  [se accanto=renzo] Renzo ha montato la guardia tutte le notti. Alla terza mi ha passato la lanterna, si è sdraiato ed è rimasto con gli occhi aperti fino al cambio.
  [se borsa=vuota] Renzo sa che gli mancano due monete. Ogni tanto, quando pago io, mi ringrazia per nome e mi guarda un momento più del solito.
  [se uomo_renzo=1] Da quando me ne ha parlato, Renzo chiede più forte nelle osterie se qualcuno ha visto un uomo magro sempre pronto a scherzare. A Brel uno ha riso per una barzelletta e Renzo si è voltato.
  [se borsa=resa | borsa=vantata | borsa=aggiunta] Renzo chiude la borsa con un nodo da marinaio. Ci ho messo quattro secondi a scioglierlo. Adesso ogni mattina lui lo rifà e mi fa riprovare.
  [se fiducia_renzo<=1] Renzo usa la borsa per appoggiarci la schiena quando dorme dall’altra parte del fuoco. Al mattino si massaggia le spalle e si lamenta del terreno.
  Prima di spegnere la lampada Renzo fa il conto a voce alta. Anche quando arriva soltanto a «uno», si toglie gli stivali dopo aver finito.
tessera kaelos | peso: 52 | titolo: Kaelos Ardhane
  [se protagonista=kaelos & firma=voce] Il garzone è ripassato da Brel con un foglio da leggere prima di firmarlo. L’ho letto due volte. Non c’era niente da correggere, e gliel’ho detto.
  [se protagonista=kaelos & firma=corretta] Il mercante ha portato la quietanza da un notaio. Il notaio ha chiesto chi avesse corretto quella riga. Poi ha voluto sapere se cercavo lavoro. Ho ringraziato e ho chiesto di non scrivere il mio nome.
  [se protagonista=kaelos] Il garzone ha lasciato da Bastiano due monete in un cartoccio, col mio nome scritto storto. Le ho segnate come saldo. La ricevuta non l’ha voluta.
  [se caduto.kaelos & !presente.kaelos] Nella custodia delle mappe di Kaelos hanno trovato tre ricevute saldate e un foglio piegato in quattro, senza nome. Bastiano lo tiene dietro i bicchieri.
  [se !presente.kaelos] La mattina della fontana, al tavolo d’angolo, un dragonide di bronzo rileggeva un contratto. Prima di partire ha pagato il conto e si è fatto dare la ricevuta. Bastiano non ne aveva mai scritta una.
  [se kaelos_pizzik=1] Da quando Pizzik gli ha reso una moneta davanti a tutti, Kaelos lascia la borsa chiusa con un nodo solo. Quando passano davanti a un pozzo rallenta comunque.
  [se accanto=kaelos] Kaelos controlla le cinghie prima di partire e chiede sempre una ricevuta anche per il pane. Dice che aiuta a ricordare chi ha pagato.
  [se fiducia_kaelos<=1] Kaelos cammina in coda al gruppo e tiene le mani dentro il mantello. Se gli passano una carta, la legge due volte prima di renderla.
  Kaelos si ferma a ogni pozzo lungo la strada, ascolta un momento e poi riparte senza scrivere niente.
tessera piste | peso: 50 | titolo: Domani
  [se pista=sottoporto & moneta_chi=vendute] Dietro il magazzino delle reti si scende per tre scale. A Sottoporto si ricordano di chi ha portato le due monete di bronzo. Nel frattempo dalla miniera continua a scendere acqua nel Verno.
  [se pista=sottoporto] Chiediamo della cassa a Sottoporto. Poi resta da vedere come fa la miniera chiusa a sporcare ancora il fiume.
  [se pista=miniera & ha.boccetta] Sulla strada per Pietragrigia confronto a ogni ponte l’acqua del fiume con quella della boccetta. Più vado a monte, più l’acqua è nera. A Sottoporto resta da chiedere della cassa.
  [se pista=miniera] Dopo il terzo ponte verso Pietragrigia i cavalli si rifiutano di bere. A Sottoporto resta da chiedere della cassa che ronzava.
  [se pista=santuario & protagonista=sera] La salita al santuario comincia dopo l’ultima casa. Prima voglio parlare con Madre Alba, che a quest’ora starà scaldando il latte. Voglio rivedere la teca vuota.
  [se pista=santuario] Al santuario voglio chiedere se hanno sentito il rintocco anche lassù. Quando scendiamo possiamo cercare la cassa a Sottoporto o seguire la polvere fino alla miniera.
  [se etichetta=1 & sorte.tessa!=morta & bimbo.tessa=salvo] Ci siamo alzati tardi. Sul tavolo c’erano ancora le due strade segnate col vino e la pera con l’etichetta. Tessa aveva aggiunto a penna «Con calma. Prima quelle vicine».
  Abbiamo dormito fino a tardi. Il cane si era seduto fra i due segni lasciati col vino sul tavolo: le tre scale sotto il porto e la miniera.
tessera morte | peso: 100 | titolo: {nome}
  [se visto.scala & tea=amica] Tea è scesa con la lampada e due figli di Tessa. Mi ha lavato il viso con l’acqua buona della cisterna. Ha aggiunto il mio nome e la data al foglio dei letti. La colonna dell’acqua è rimasta vuota e la lampada accesa.
  [se visto.scala & bimbo.tessa=salvo] I figli di Tessa mi hanno trovato ai piedi dei sessantadue gradini. Mi hanno portato su in quattro, attenti agli spigoli. Tea mi ha sistemato nell’unico letto libero.
  [se visto.scala] I figli di Tessa mi hanno trovato ai piedi dei sessantadue gradini. Mi hanno portato su in tre, attenti agli spigoli. Tea mi ha sistemato nell’unico letto libero.
  [se salve>=1 & sorte.tessa!=morta & bimbo.tessa=salvo] A Brel il mercato è rimasto chiuso tutto il giorno. Tessa ha legato un filo rosso al lato della vasca dov’ero io. Chi è tornato a casa quella mattina ora tocca il filo quando passa. Il mio nome l’hanno saputo dagli altri.
  A Brel conoscevano il mio nome e poco altro. Mi hanno sepolto sulla scogliera, un po’ lontano dagli annegati, con la faccia dalla parte di terra. La fontana ha ricominciato a gocciolare la sera stessa.

// Le fedi: gli inizi, l’ira divina, le scelte di male e di violenza.
luogo triglia: Locanda della Triglia, Brel
parlante Rina: Rina, barcaiola di Vela Bassa
parlante Elio: Elio, cestaio di Brel
parlante Nuto: Nuto, oste alla Triglia
variabile incarico_fede: no, barca, brande, coperto, confronto, restituito, annotato = no
variabile ira_dove: letti, ultima_sera, sp_colazione, sp_mercato, sp_partenza, pg_paese, pg_voto, pg_ritorno, pg_campo = letti
variabile ira_passo: 0..3 = 0
variabile ira_errori: 0..6 = 0
variabile ira_guida: no, pelor, nerull, fharlanghn, hextor = no
variabile ira_sonno: 0..1 = 0
variabile ira_segno: 0..1 = 0
variabile ira_fatto: no, rammendo, ago, vetro, tea, nina, cintura, pugno, guscio, tazza, mulo, anticipo, baule, quietanza, stima, bronzi, compleanno, colonna, porta, smorfia, banditi, parola, drago, cucchiaio, murena, ivo, catena, piccone, paghe = no
variabile ira_caso: no, senza, ricomprati = no
variabile ira_esito_fede: no, grazia, pelor, nerull, fharlanghn, hextor = no
luogo fe_carro: Il carro dei cambi
variabile fe_rammendo: 0..1 = 0
variabile fe_banco: 0..1 = 0
variabile fe_conto: 0..1 = 0
variabile fe_tea: 0..1 = 0
variabile fe_quota: 0..1 = 0
variabile fe_turni: 0..1 = 0
variabile fe_ghiaccio: 0..1 = 0
variabile fe_parte: 0..1 = 0
variabile fe_nina: 0..1 = 0
variabile fe_cintura: 0..1 = 0
variabile fe_carte: 0..1 = 0
variabile fe_tazza: 0..1 = 0
variabile fe_mulo: 0..1 = 0
variabile fe_anticipo: 0..1 = 0
variabile fe_tara: 0..1 = 0
variabile fe_cappello: 0..1 = 0
variabile fe_forni: 0..1 = 0
variabile fe_ago: 0..1 = 0
variabile fe_vetro: 0..1 = 0
variabile fe_guscio: 0..1 = 0
variabile fe_resa: 0..1 = 0
variabile fe_baule: 0..1 = 0
```

### Le voci in più del capitolo 3

È il file `capitolo3/00-bibbia.txt`.

```text
variabile pietra: attesa, chiusa, minatori, crollata = attesa
variabile paghe: no, rese, tenute = no
variabile lettura: 0..1 = 0
variabile nome_sale: 0..1 = 0
variabile ritirata: 0..1 = 0
variabile giuramento: no, saldo, rotto = no
variabile pg_olio: 0..2 = 1
variabile pg_olio_finito: 0..1 = 0
variabile pg_campione: 0..1 = 0
variabile pg_filo_sciolto: 0..1 = 0
variabile pg_esca_dino: 0..1 = 0
variabile pg_salita_corda: 0..1 = 0
variabile pg_turno: no, giorno, notte = no
variabile pg_visita: no, nascosta, aperta = no
variabile pg_segnale: no, attesa, risposta = no
variabile pg_ordine: no, uomini, acqua = no
variabile pg_ferro: 0..1 = 0
variabile pg_minatori: chiusi, liberi, fuori = chiusi
variabile pg_morti: lavoro, allarme, fermi = lavoro
variabile pg_guardia: ponte, esca, caduta, chiusa = ponte
variabile pg_sussurro: no, sentito, peso = no
variabile pg_scarico: aperto, leva, travi = aperto
variabile pg_via: no, binari, camino = no
variabile pg_corda: 0..1 = 0
variabile pg_cassa: no, casa, prova = no
variabile pg_arma: no, spada, arco, martello = no
variabile pg_copia: no, clan, corte, paese = no
variabile pg_fiducia: 0..3 = 0
variabile pg_regola: no, aiuto, parola, libero = no
variabile pg_guanto: 0..1 = 0
variabile pg_maniglia: 0..1 = 0
variabile pg_data: 0..1 = 0
variabile pg_polso: 0..1 = 0
variabile pg_compito: no, firme, ricerca, scorta = no
variabile peso_colpa: no, divisa, tolta, data = no
variabile mare: no, cercato = no
oggetto contratti: Contratti firmati | indizio | O. Vey, per il Duca. Il turno di notte è pagato il doppio.
oggetto pg_lettera: Lettera di Valdoro | indizio | La nuova offerta per il martello e la scadenza del ballo.
oggetto pg_ruolo: Foglio dei morti | indizio | Quattro nomi cancellati a matita e leggibili controluce.
oggetto pg_lampada: Lanterna di Berto | Vetro con crepa a forma di sette, maniglia fasciata di corda.
oggetto pg_saggio: Fiala di scarto | indizio | Il residuo che scende dal lavaggio del sale.
oggetto pg_passaggio: Foglio dei passaggi | indizio | Chi ha preso la strada di Brel e dove cambiava carro.
oggetto pg_anticipo: L’anticipo | Destinato a Ghurla Tanesh. L’involto ha ancora la cucitura intatta.
oggetto pg_spada: Spada corta +1 | Una guardia di ottone con un’incisione a forma di fiamma.
oggetto pg_arco: Arco corto +1 | Il legno è ancora caldo della forgia.
oggetto pg_martello: Martello leggero +1 | Un piccolo martello da cintura, col marchio di Pietragrigia.
parlante Nella: Nella, figlia di Berto
parlante Berto: Berto, minatore del turno di notte
parlante Dino: Dino, addetto ai binari
parlante Livia: Livia, maestra delle lampade
parlante Ugo: Ugo, l’anziano della squadra
parlante Voce: Una voce nella vena
parlante Ada: Ada, responsabile della pesa di Pietragrigia
luogo paese: Le case di Pietragrigia
luogo pesa: Il cortile della pesa
luogo imbocco: L’ingresso della miniera abbandonata
luogo rotaie: La galleria dei carrelli
luogo vena: La vena di sale nero
luogo ufficio: L’ufficio del sorvegliante
luogo paratoia: Il pozzo di scarico
luogo camino: Il camino di ventilazione
luogo collina: La collina del Verno

tessera pg_chiave | peso: 100 | titolo: Alla pesa
  [se pietra=minatori] Il primo giorno che tocca a Dino aprire, la squadra lo segue fino a casa. La chiave nuova è nella tasca dei calzoni di ieri.
  [se pietra=crollata] Sulla strada interrotta hanno montato una carrucola per le provviste. La prima cosa che scende dalle case isolate è una torta ancora calda.
  Per tutta la settimana Ada ha mandato indietro chi veniva a comprare il sale. Stamattina si è presentata una donna con una cartella di cuoio e il mandato per l’ispezione.
tessera pg_ferri | peso: 97 | titolo: Il cambio
  [se lettura=1] Quando sono venuti a chiedere le ore di Darun, Dino ha scritto sul foglio il giorno in cui aveva cominciato il turno. Alla riga di sotto, con la data di oggi, ha potuto scrivere anche l’ora in cui l’ha finito.
  [se pietra=crollata] Con l’orecchio sulla rotaia che spunta dalle macerie si sentono ancora battere i picconi. Ugo sta cercando un modo per far arrivare una voce fin laggiù.
  Ugo si è fatto scrivere i nomi su una striscia di tela. Se dalla galleria vengono ancora quei colpi, vuole provare a chiamarli lui.
tessera pg_buste | peso: 93 | titolo: La paga
  [se paghe=rese] Alla pesa sono tornate sette buste vuote. Ada le ha fatte aprire lungo il bordo e cucire insieme. Ci stanno le firme di tutti quelli che vogliono presentarsi a corte.
  Le ottanta monete hanno lasciato il paese. Sulla copia della promessa Ada ha aggiunto il giorno del ballo. A chi viene a chiedere degli arretrati mostra la data.
tessera pg_destino | peso: 81 | titolo: La copia
  [se pg_copia=clan] Al confine un cavaliere ha cambiato due volte cavallo per far arrivare il foglio nelle mani di Urga Tanesh. Ora aspetta che lei lo finisca di leggere.
  [se pg_copia=corte] A palazzo il messo ha dovuto inseguire lo scrivano per mezza scala. Ha la ricevuta. Il numero è scritto sulla manica.
  [se fe_forni] Alla pesa sono tornate sette ricevute infarinate. La copia passa la notte nel forno più lontano, chiusa fra due taglieri.
  Accanto ai prezzi di farina e legna c’è una copia del contratto. A sera Ada esce con una lampada per chi è rimasto a leggere.
tessera pg_luce | peso: 78 | titolo: La finestra
  [se pg_olio=0] Prima di andare a letto Nella versa nella lampada l’olio che aveva tenuto per la spedizione di soccorso. Stavolta Berto le tiene fermo l’imbuto.
  Sul vetro nuovo il sette è venuto un po’ storto. Berto lo riconoscerebbe anche dall’altra parte della valle. Stasera può spegnere la lampada dalla sedia, senza neppure alzarsi.
tessera pg_brel | peso: 77 | titolo: Sotto il tavolo di Bastiano
  [se perdita=no & mare=cercato] A Brel, sotto il tavolo di Bastiano, Nico ha disegnato il mare oltre Velhaven. Lina e Tito gli hanno fatto lasciare un po’ di spazio per le colline. Appena torna {nome} vogliono sapere chi dei tre aveva ragione.
  [se perdita=adulto] A Brel i bambini hanno chiesto a Bastiano di tenere da parte il tavolo. Ogni tanto qualcuno si infila lì sotto per aggiungere alla strada una casa che si vede dal porto. Il tratto dopo Velhaven lo lasciano per quando torna {nome}.
  [se perdita!=no & funerale=si] Bastiano ha ricopiato la strada per chi non l’aveva. In cucina hanno appeso il foglio. A chi chiede fin dove arrivi, mostrano Velhaven. Di quella mattina sulla scogliera ricordano anche la presenza di {nome}.
  [se perdita!=no] A Brel i vicini hanno rimesso in ordine il sentiero che sale dalla piazza. In cima, sulla scogliera, c’è un posto che {nome} deve ancora visitare. Ci si arriva seguendo i fiori che la gente del mercato porta da casa.
  Bastiano ha rimesso il tavolo al suo posto. Ogni sera, quando lava i piani e le gambe, si china a guardare se sotto si legge ancora il nome di Velhaven.
```

## Le scene

### capitolo3/01-case.txt

#### `pg_lume` — La casa con la luce accesa

*capitolo3/01-case.txt, riga 1.* **Inizio del capitolo.** Porta a: `pg_porte`, `pg_vuoto`, `pg_finestra`.

```text
== pg_lume | luogo: paese | titolo: La casa con la luce accesa | perla
La strada di Pietragrigia finisce davanti a una fila di case addossate alla collina. Già alla prima curva si sente un fracasso di ferraglia e dalla porta di un fienile sbuca un carrello da miniera pieno di bambini. Uno, con un secchio in testa, batte il mestolo su un coperchio di rame. Gli altri urlano di frenare.
Io: «Attenti al portone!»
Il carrello entra nella casa di fronte e ne esce due finestre più in là. Una donna che impasta il pane tira una leva col gomito. Le rotaie scattano e il carrello si ferma in salita, sotto la finestra dove una bambina tiene alta una lampada.
Io: «Credevo che qui avessero chiuso la miniera. A chi stanno facendo segnali?»
[se visto.sp_conto] Io (tra sé): «La chiave di bronzo ha battuto contro la mia gamba per tutta la salita. È bastato mettere un piede sulla rotaia per farla stare ferma.»
[se !visto.sp_conto] Fra le case si apre uno scorcio della valle del Verno. A monte del mulino il fiume esce da una galleria scavata sotto le fondamenta del paese.
[se ha.sp_lenzuolo] Io (tra sé): «La ruota del mulino ha la stessa riga nera che l’acqua ha lasciato sul lenzuolo di Leda.»
? [colore] [se protagonista!=miniera & privilegio!=minatore_pietragrigia] «Ma le rotaie passano anche in cucina?» -> resta
  Il bambino col secchio abbassa la voce. «Meglio in cucina. Da mio nonno passano in camera. Se lascia aperto l’armadio, il carrello gli porta via tutti i calzoni.»
? [eco] [se disegno=copia] Mostro la strada al bambino col secchio in testa. -> resta {pg_fiducia+1}
  Il bambino si leva il secchio e col dito raddrizza una curva. «Qui adesso c’è il ponte. Se vuoi vedere il mare, prova a salire sulla collina dietro la capanna di Velhaven. Dal basso ci sono di mezzo gli alberi.»
? [bivio] [prova percezione 12] Seguo il rumore delle ruote per capire quali case sono ancora abitate. -> pg_porte / pg_vuoto
? [bivio] [prova intuizione 12] Chiedo alla donna del pane a che ora tornano i minatori. Voglio vedere chi smette di giocare. -> pg_porte / pg_vuoto
? [colore] Raggiungo la bambina alla finestra. Voglio sapere a chi sta facendo segno con la lampada. -> pg_finestra
// ↓ aggiunta (agganci.txt, riga 13)
~ capitolo 3 | Il turno di notte
// ↑ fine aggiunta
```

#### `pg_porte` — Le porte sul retro

*capitolo3/01-case.txt, riga 17.* Si arriva da: `pg_lume`. Porta a: `pg_finestra`, `pg_cortile`.

```text
== pg_porte | luogo: paese | titolo: Le porte sul retro
Nel vicolo davanti alle case i cardini dei portoni sono arrugginiti e lungo i battenti la vernice è intatta. Per raggiungere le cucine il carrello passa dal cortile interno, dove accanto a ogni gradino c’è una chiazza d’olio fresco.
Io (tra sé): «Ecco che tornano. Stavolta si fermano a ogni porta.»
Alla prima fermata un bambino porge una gavetta al ragazzo col secchio. Alla seconda lo aspetta una vecchia coi capelli bianchi. Altre cinque porte si aprono appena, quanto basta a far passare una mano con la cena.
[se presente.renzo] Renzo: «Sette. E dalle stesse case non è uscito nessuno a vedere chi faceva tutto questo baccano.»
Quando anche l’ultima gavetta è a bordo, la donna del pane viene a riprendersi il mestolo.
Livia: «Finché li mando a raccogliere le cene mi lasciano accendere il forno in pace. Io sono Livia. Cercate qualcuno del turno di notte?»
? [colore] «A dire il vero cercavamo un posto per mangiare.» -> resta
  Livia: «Allora il pane del turno tocca a voi. Aspettate che lo tiri fuori dal forno. Qui nessuno lo viene a ritirare.»
? [eco] «Sette cene per sette persone. Da quanto mancano da casa?» -> pg_finestra {pg_fiducia+1, pg_visita=aperta}
  Livia si asciuga la fronte col polso. «Chiedilo a Nella. Ha fatto un segno sul davanzale per ogni sera.»
? [colore] Aspetto che siano rientrati tutti e giro dietro alle case. -> pg_cortile {pg_visita=nascosta}
```

#### `pg_vuoto` — La corsa di ritorno

*capitolo3/01-case.txt, riga 30.* Si arriva da: `pg_lume`. Porta a: `pg_finestra`, `pg_cortile`.

```text
== pg_vuoto | luogo: paese | titolo: La corsa di ritorno
La donna del pane si volta verso l’interno e chiama a gran voce i bambini. Di finestra in finestra il richiamo arriva fino all’ultima casa della salita. In un attimo la strada è deserta.
Io: «E il carrello? L’hanno lasciato andare col freno aperto!»
Dalla cima della strada scende il carrello con una pila di gavette vuote. Al primo scambio le ruote imboccano il binario che porta dritto al cancello.
[se presente.pizzik & protagonista!=pizzik] Pizzik: «Tira quella! Quella che ha mosso lei col gomito!»
Io: «Provo con la leva della cucina!»
Le rotaie scattano. Il carrello infila il portone e dal fondo della casa arriva il fracasso delle gavette che rimbalzano una dopo l’altra sulle mattonelle.
Dopo un bel po’ esce la donna con la gavetta più piccola appesa alla crocchia.
Livia: «Vi ringrazio. L’altra volta ha buttato giù il cancello.»
? [colore] «Mi dispiace. Ti ho rotto qualcosa?» -> resta
  Livia: «Lo saprò quando riuscirò ad aprire il forno. Mi sembra che dentro si sia mosso qualcosa e fino a stamattina c’era solo pane.»
? [eco] [animo bene] Rimetto insieme le gavette e le porto alla bambina della finestra. -> pg_finestra {pg_visita=aperta}
? [colore] Aiuto la donna a spingere il carrello fuori dal retro. -> pg_cortile {pg_visita=nascosta}
```

#### `pg_cortile` — Sotto il portico

*capitolo3/01-case.txt, riga 44.* Si arriva da: `pg_vuoto`, `pg_porte`. Porta a: `pg_finestra`.

```text
== pg_cortile | luogo: paese | titolo: Sotto il portico
Dietro le case due rotaie entrano in un fienile. Dalla porta socchiusa esce un odore di stoppino bruciato. Dentro, un ragazzo tiene ferma una scala mentre la donna del forno svita da una trave l’ultima lampada a olio.
Io: «Scusa, sai dirmi dove…»
Il ragazzo lascia la scala e scappa dal retro.
Io (tra sé): «Ho afferrato la scala appena in tempo. Da lassù dev’essere convinta che ci sia ancora lui.»
Livia: «Se ti dico di venire alle sei è perché prima devo sfornare. E se ti dico di non dirlo a Nella è perché…»
Una bambina si arrampica sul primo piolo e tira l’orlo della gonna di Livia.
Nella: «Perché?»
Livia guarda in basso e per poco non le cade addosso la lampada.
Livia: «Perché se te lo dico vieni su anche tu. E mi basta avere perso tuo padre.»
Nella: «Non è perso. È alla miniera.»
Livia scende gli ultimi gradini con la lampada stretta al petto. Solo allora si accorge che il ragazzo se n’è andato.
Livia: «Anche questo mi ha piantata qui. Tu sapresti calare una persona con una corda?»
? [colore] «Se deve reggere una persona, preferisco fare un nodo in più.» -> resta
  Livia: «Già meglio di quello che se n’è andato. Gli avevo chiesto soltanto di aspettare.»
? [eco] [animo bene] «Se preparate una squadra per salire, contate su di me.» -> pg_finestra {pg_corda=1}
  Livia porge una matassa che profuma ancora di canapa. «Se vedi che si sfilaccia, non tirarla oltre il primo segno rosso.»
? [colore] «Nella, tuo padre ti ha detto dove andava esattamente?» -> pg_finestra
```

#### `pg_finestra` — Il sette nel vetro

*capitolo3/01-case.txt, riga 63.* Si arriva da: `pg_cortile`, `pg_vuoto`, `pg_porte`, `pg_lume`. Porta a: `pg_olio`, `pg_doppia`.

```text
== pg_finestra | luogo: paese | titolo: Il sette nel vetro
Nella apre la porta della cucina e sposta uno sgabello per lasciar passare. Sotto la finestra ha sistemato un tavolino da scuola. Su un quaderno aperto, fra due bottiglie d’olio, arde una lampada col vetro incrinato. La crepa ha la forma di un sette.
Io: «Aspetti qualcuno con quella luce?»
Nella: «Mio padre. La lampada è sua. Per andare in miniera ne ha presa una che perde olio, perché questa, dice, se cade un’altra volta si rompe.»
Io: «Come si chiama tuo padre?»
Nella: «Berto. Se lo chiami forte ti risponde anche se stai giù alla pesa. Vuoi provare?»
Il dito di Nella si ferma sulla prima di una lunga fila di tacche incise nel davanzale.
Nella: «Magari oggi non ci sente. È dentro da tutte queste sere. Il primo segno l’ho fatto nove sere prima che riaprissero il guado.»
// ↓ aggiunta (agganci.txt, riga 1016)
[se divinita=ao | divinita=ao_classico] Nella: «Tu quando aspetti qualcuno dici una preghiera?»
[se divinita=ao | divinita=ao_classico] Io: «Sì, ad Ao. Ma lui non risponde, e allora a chi aspetto vado incontro. Una volta io e mio fratello abbiamo fatto il giro del paese tre volte prima di accorgerci che ci stavamo cercando tutti e due.»
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 907)
[se credente & pantheon=terre] {nome} conta le tacche a gruppi di sette.
[se credente & pantheon=terre] Nella: «Hai contato i segni a settimane come fanno al tempio qui da noi. Lo vedi che ne manca uno?»
[se credente & pantheon=terre] Io: «Sì. È finito sotto il gomito della tua camicia.»
[se credente & pantheon=classico] {nome} recita una breve preghiera.
[se credente & pantheon=classico] Nella: «Conosco quella preghiera. Ai soldati degli scudi rossi che l’hanno insegnata a papà bastava una riga di sette buchi e un piolo per tenere il conto dei giorni.»
[se credente & pantheon=classico] Io: «Io dopo il settimo giorno sposto il piolo e faccio un buco nuovo. Altrimenti perdo il conto delle settimane.»
[se credente & pantheon=reami] {nome} fa il segno augurale dei mulattieri.
[se credente & pantheon=reami] Nella: «Anche tu fai il segno che fanno i mulattieri dei Reami prima di partire. Mi insegni quello per quando si torna?»
[se credente & pantheon=reami] Io: «Guarda, giro il palmo verso la finestra. Così da fuori si vede bene anche col lume alle spalle.»
[se credente & pantheon=norrene] Nella: «I fabbri del nord mi hanno fatto vedere come si incidono sul legno i nomi degli dèi. Ci si può scrivere anche Berto?»
[se credente & pantheon=norrene] Io: «Sì. Ti faccio la prima lettera sul quaderno. Tu lascia un po’ di posto per le altre.»
[se credente & pantheon=greche] Nella: «Anche tu preghi come i cavatori delle isole? Loro mettono un sasso in una tazza per ogni giorno che passa. Tu come fai a sapere quanti sono senza rovesciarli?»
[se credente & pantheon=greche] Io: «Parto con sette sassi sul piattino. Ne sposto uno al giorno nella tazza. Quando il piattino è vuoto è passata una settimana.»
[se credente & pantheon=egizie] {nome} si bagna le dita.
[se credente & pantheon=egizie] Nella: «La moglie del vetraio viene dal grande fiume. Prima di pregare si bagna le dita come hai fatto tu. Poi ci spegne il lume.»
[se credente & pantheon=egizie] Io: «Io ci bagno il polso. Per spegnere il lume uso il coperchietto.»
[se credente & pantheon=celtiche] {nome} accenna una preghiera cantata.
[se credente & pantheon=celtiche] Nella: «Le donne delle isole verdi cantano quella preghiera mentre filano. Dopo quanto si torna da capo?»
[se credente & pantheon=celtiche] Io: «Quando finisce il filo. A casa mia per farla corta mi davano gli avanzi.»
// ↑ fine aggiunta
[se pg_visita=aperta] I segni sul davanzale sono divisi in gruppi di sette. L’ultimo è stato fatto con un chiodo così grosso che ha lasciato una scheggia sollevata.
[se presente.hilde] Hilde: «Posso vedere come hai fasciato il manico? Questo lavoro l’hai fatto tu?»
[se presente.hilde] Nella: «Lui. Io ho tenuto il filo. Se non lo tieni forte poi si molla quando la lampada scotta.»
Nella avvolge un lembo del grembiule intorno al manico e solleva la lampada con tutte e due le mani.
Nella: «Se gliela porti, quando la vede viene verso di te. Va bene?»
? [colore] «Vorrei che la tenessi tu accesa qui. Se torna e non trova nessuno?» -> resta
  Nella: «Ma dalla miniera si vede solo questa finestra. Se porti via la lampada, qui ci vuole qualcos’altro. Secondo te, nello specchio la luce ci resta un po’?»
? [eco] [animo legge] «Te la riporto prima che finisca l’olio. Fammi vedere quanto ne abbiamo.» -> pg_olio {+pg_lampada, pg_segnale=attesa}
? [colore] «Questa la porto io. Per quella finestra cerchiamo una seconda luce vera.» -> pg_doppia {+pg_lampada, pg_segnale=attesa}
```

#### `pg_olio` — Una misura di buio

*capitolo3/01-case.txt, riga 81.* Si arriva da: `pg_finestra`. Porta a: `pg_paese`.

```text
== pg_olio | luogo: paese | titolo: Una misura di buio
Nella versa l’olio da una boccia col collo sottile. Ogni tanto si china per controllare a che punto è arrivato il livello rispetto a un filo nero teso lungo il vetro.
Io: «Perché hai fatto tutti quei nodi a un dito di distanza l’uno dall’altro?»
Nella: «Uno per arrivare al cancello. Un altro per scendere. Dopo quello rosso cominci a tornare, anche se non lo trovi.»
Io: «E se lo sento chiamare quando arrivo al rosso?»
Nella morde il filo, scioglie il nodo coi denti e lo rifà un po’ più in giù.
Nella: «Così?»
La porta sul retro cigola. Livia appare con un pane ancora fumante avvolto in uno straccio. Sentendola entrare, Nella cerca di nascondere la boccia col gomito.
Livia: «Non serve che la metti via. Il vetro nuovo l’ho già ordinato. Quando scendi, passa a vedere se è arrivato.»
// ↓ aggiunta (agganci.txt, riga 262)
Accanto a Livia una stagnina del nord versa l’ultima goccia d’olio nella lampada piccola. «Mio padre lega un galleggiante alla barca per chiedere a Njord di riportarlo in porto. Quassù lo lego al lume della finestra. Nel buio dal sentiero si vede prima di casa mia.»
// ↑ fine aggiunta
? [colore] «Tu quanto olio hai, Livia?» -> resta
  Livia: «Con una ricarica qui in paese ci fai una notte. In galleria, tre ore se va bene. Laggiù la fiamma segue il respiro di chi la porta. Se ti manca il fiato, consuma il doppio.»
? [eco] [costa 1 moneta] Compro una ricarica al prezzo della bottega. -> pg_paese {pg_olio=2, pg_fiducia+1}
? [eco] [se classe=chierico | classe=mago | classe=stregone] Uso il riflesso sul metallo lucido per tenere più basso lo stoppino. -> pg_paese {pg_olio=2}
? [colore] Mi faccio segnare col carbone la posizione del cancello sul fondo del pane. -> pg_paese
```

#### `pg_doppia` — La seconda luce

*capitolo3/01-case.txt, riga 96.* Si arriva da: `pg_finestra`. Porta a: `pg_paese`.

```text
== pg_doppia | luogo: paese | titolo: La seconda luce
Nella: «Se metto uno specchio da questa parte e l’altro davanti alla lampada, quante luci vedi?»
Io: «Di luce ne vedo una sola. Di bambine col grembiule, invece, ho perso il conto.»
Nella si sporge fra gli specchi e la fila di bambine si sporge con lei. L’ultima, piccola quanto la capocchia di uno spillo, rimane indietro di un istante.
Al secondo tentativo il raggio si concentra sul vaso dei gerani. Quando dal vaso comincia a salire un filo di fumo, Livia entra in cucina e lo sposta sul davanzale esterno, tenendolo per i bordi.
Livia: «C’è un sistema che a me ha sempre funzionato, se volete provare.»
Prende dalla tasca un mozzicone di candela e lo accende.
Nella ci pensa un po’, poi le salta al collo.
[se protagonista=sera] Io (tra sé): «Il modo in cui accosta la mano alla fiamma mi fa pensare ad Alba. Se è sveglia, a quest’ora sarà in cucina.»
[se presente.fenwald & protagonista!=fenwald] Fenwald resta davanti agli specchi a sventolare un dito finché anche l’ultimo riflesso, con un ritardo sensibile, non ha finito di salutarlo.
Nella indica il filo annodato lungo il vetro della lanterna. «Un nodo per arrivare al cancello, un altro per scendere. Dopo quello rosso cominci a tornare.»
? [colore] «Perché si muove dopo?» -> resta
  Livia: «Li hanno fatti col vetro delle cave di sale. Se ti guardi quando hai appena fatto una sciocchezza ti tocca vedertela fare un’altra volta.»
? [eco] Metto la candela davanti allo specchio e mostro a Nella come fare un segnale a suo padre. -> pg_paese {pg_fiducia+1}
? [colore] Lascio che sia lei a decidere dove si vede meglio dalla strada. -> pg_paese
```

#### `pg_paese` — Prima che chiudano i cancelli

*capitolo3/01-case.txt, riga 112.* Si arriva da: `ira_appello`, `fe_letto`, `pg_nome`, `pg_forno`, `pg_fieno`, `pg_zoccolo`, `pg_tassa`, `pg_sette`, `pg_doppia`, `pg_olio`. Porta a: `pg_pesa`, `pg_stalla`, `pg_forno`, `pg_nome`, `pg_salita`, `fe_letto`, `ira_appello`.

```text
== pg_paese | luogo: paese | titolo: Prima che chiudano i cancelli
[se !visto.pg_paese] Nella prende una crosta di pane e si apposta alla finestra più bassa. A ogni bambino che passa dà una briciola e un incarico.
[se !visto.pg_paese] Livia indica il cortile della pesa oltre i camini. Una donna raccoglie le catene che sbarrano la strada della collina.
[se protagonista=miniera & !visto.pg_paese] Livia: «E Neri? Non è con te?»
[se protagonista=miniera & !visto.pg_paese] Io: «È a Brel. Sta bene.»
[se protagonista=miniera & !visto.pg_paese] Livia: «Meno male. Qui lo davano per sparito con gli altri.»
[se privilegio=minatore_pietragrigia & protagonista!=miniera & !visto.pg_paese] Livia: «La strada della collina la conosci. Da quando hanno messo la guardia si passa dietro alle stalle.»
[se !visto.pg_paese] Livia: «Da questa strada sono saliti in sette per il turno di notte. Fra loro c’è mio fratello. Se torni col nome di chi l’ha preso ti do tutto il pane che ho. Se torni con lui, per il pane ci mettiamo d’accordo dopo.»
[se !visto.pg_paese] Io: «Come si chiama?»
[se !visto.pg_paese] Livia: «Dino. È capace di farsi licenziare due volte in un giorno. Ma se l’hanno cacciato, voglio saperlo da lui.»
// ↓ aggiunta (agganci.txt, riga 833)
[se !visto.pg_paese & devoto & divinita=drusco] Livia: «Conosco quel segno. Se vai alla pesa ti accompagno, così se qualcuno ti promette qualcosa per conto di mio fratello lo sento anch’io.»
[se !visto.pg_paese & devoto & divinita=malora] Io: «Anche quassù riconoscete la lanterna di Malora?»
[se !visto.pg_paese & devoto & divinita=malora] Livia tocca il manico della pala. «Mio padre era di Brel. Per la pesa passa di là, dietro il forno. Ti apro io.»
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 363)
[se protagonista=fede_buona & !visto.pg_paese] Io (tra sé): «Se a Brel devo aspettare ancora, posso chiedere a Livia come tiene al fresco l’acqua per il viaggio.»
[se protagonista=fede_neutra & !visto.pg_paese] Io (tra sé): «Quando torneranno quelli del turno, voglio vedere se li riconosco dalle descrizioni delle famiglie.»
[se protagonista=fede_malvagia & !visto.pg_paese] Io (tra sé): «Vorrei sapere se da quelle case si sente parlare chi lavora sotto terra.»
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 243)
[se !visto.pg_paese & devoto & (culto=luce | culto=natura)] Livia: «Per devozione {dio:a} ti apro il forno anche a quest’ora. Prendi il lume piccolo se vuoi controllare l’acqua.»
[se !visto.pg_paese & devoto & (culto=sapere | culto=morte)] Livia: «Se ti occupi dei nomi vieni nel retro. Ti faccio vedere le iniziali sulle gavette. Di quella di mio fratello riconosco anche la botta sul fondo.»
[se !visto.pg_paese & devoto & divinita!=drusco & divinita!=malora & !(culto=luce | culto=natura | culto=sapere | culto=morte)] Livia: «Ho visto il tuo segno. Ti faccio accompagnare alla pesa da una persona che si fida di chi è al servizio {dio:di}.»
// ↑ fine aggiunta
[se visto.pg_paese] Dal forno arriva il rumore della pala che raschia i mattoni. La strada per la collina è ancora libera.
[se ha.sp_matrice | ha.sp_quietanza] Io (tra sé): «Sul cancello della pesa c’è il marchio che ho visto sui documenti del trasporto a Brel.»
[se pg_visita=nascosta] Dietro il fienile un sentiero costeggia gli orti e arriva fino alle stalle al riparo dal cortile della pesa.
? [colore] [se !visto.pg_pesa] «Voglio vedere come si fa a pesare la merce di una miniera chiusa.» Attraverso il cortile. -> pg_pesa
? [eco] [se !visto.pg_stalla] Cerco nelle stalle i segni dell’ultimo viaggio. -> pg_stalla
? [eco] [se !visto.pg_forno] «Prima mi fai vedere da dove prendi l’acqua per il pane?» -> pg_forno
? [bivio] [se proprio & !visto.pg_nome] Chiedo di poter guardare i fogli di chi è partito per Brel. -> pg_nome
? [colore] Salgo con la luce del giorno, anche a costo di aspettare l’alba. -> pg_salita {pg_turno=giorno}
? [colore] Aspetto il cambio della guardia e salgo col buio, come i minatori. -> pg_salita {pg_turno=notte}
// ↓ aggiunta (agganci.txt, riga 243)
? [colore] [se !visto.fe_letto] Entro nell’officina dove Livia sta cercando di sollevare una coperta con tutte e due le mani. -> fe_letto
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 402)
? [svolta] [se devoto & (fede=ammonito | fede=disgrazia | fede=rinuncia)] Mi fermo al carro dei cambi. Voglio parlare del mio servizio. -> ira_appello {ira_dove=pg_paese}
// ↑ fine aggiunta
```

#### `pg_pesa` — La bilancia grande

*capitolo3/01-case.txt, riga 132.* Si arriva da: `pg_paese`. Porta a: `pg_sette`, `pg_tassa`.

```text
== pg_pesa | luogo: pesa | titolo: La bilancia grande
Una fila di pesi di pietra pende da una trave in mezzo al cortile. Dalla parte opposta della bilancia c’è una gabbia abbastanza grande per un carro. Il fondo è segnato da una polvere nera e lucente.
// ↓ aggiunta (agganci.txt, riga 265)
Un pesatore del sud fa aggiungere ad Ada, la donna alla bilancia, il suo compenso e poi lo cancella. «Oggi ti aiuto gratis. Ma prima di farti lo sconto voglio che Thoth possa leggere il conto giusto.»
// ↑ fine aggiunta
Ada: «Pesiamo in entrata o in uscita?»
Io: «Pensavo che la miniera fosse chiusa.»
Ada: «Appunto. In uscita niente. Se volete entrare si pesa. Al ritorno, se pesate di più, la differenza la pagate.»
[se presente.pizzik & protagonista!=pizzik] Pizzik: «E se uno si mangia una pagnotta mentre è là sotto?»
[se presente.pizzik & protagonista!=pizzik] Ada: «Se la pagnotta ce l’hai già in tasca, la peso adesso insieme a te.»
Mentre parla, Ada fa scorrere sulla trave un contrappeso pesante quanto un uomo. La gabbia vuota scende di una spanna.
La catena sotto la gabbia si tende e dal fondo del pozzo arriva un colpo di piccone.
Io: «C’è qualcuno che tira da sotto!»
? [colore] «Hai sentito anche tu il colpo?» -> resta
  Ada si appoggia con entrambe le mani alla trave. «Tra poco arriva l’altro. Attenti al mento.»
  Il secondo colpo fa schizzare i pesi fino all’altezza del naso.
? [bivio] [prova indagare 12] Cerco l’ultima pesata della notte nel libro di Ada. -> pg_sette / pg_tassa
? [eco] [se ha.sp_matrice | ha.sp_quietanza] «Quanto pesava il carico numero diciassette? Se serve, controlliamo insieme la spesa per il trasporto.» -> pg_sette
? [colore] «Pago la differenza quando torno. Mi apri il cancello?» -> pg_tassa
? [colore] [se privilegio=minatore_pietragrigia] Sollevo il fermo della tara come fa chi sale al turno di notte. -> pg_sette
// ↓ aggiunta (agganci.txt, riga 755)
? [eco] [se !fe_tara] [animo caos] Invito Ada a salire sulla bilancia con me e registro come merce anche chi riscuote la tassa. -> resta {fe_tara=1}
  Ada scende e rimette a zero i pesi. «Adesso sali senza di me, che alla riunione voglio mostrare le due cifre.»
// ↑ fine aggiunta
```

#### `pg_sette` — Il peso delle persone

*capitolo3/01-case.txt, riga 150.* Si arriva da: `pg_pesa`. Porta a: `pg_paese`.

```text
== pg_sette | luogo: pesa | titolo: Il peso delle persone
Sul foglio non c’è un nome. Una colonna di pesi in entrata, una di pesi in uscita e in mezzo uno spazio per le osservazioni. A margine dell’ultima settimana di lavoro qualcuno ha disegnato sette piccoli cerchi vuoti.
Ada mette l’indice sul primo.
Ada: «Qui è entrato Berto. Lo riconosco perché si porta dietro due borracce. Una è di sua figlia, così piccola che non ci stanno due sorsi. Fa finta di averne bisogno perché lei gliela prepara.»
Ada passa da un cerchio all’altro, ripetendo a memoria i nomi degli altri sei minatori. Sotto l’ultima riga c’è un’ottava pesata in rosso.
Io: «Aspetta. Questo qui da solo pesa quanto tre uomini.»
Ada: «Quello è il ferro. L’hanno mandato giù in una cassa. Quando ho tolto la catena ha camminato fino al cancello con le sue gambe.»
[se presente.fenwald & protagonista!=fenwald] Fenwald: «Mi scusi, la cassa ha camminato o il contenuto?»
[se presente.fenwald & protagonista!=fenwald] Ada: «Il contenuto. La cassa l’ho presa io per le lenzuola.»
! pg_ferro=1
? [colore] «Ti ricordi se obbediva a un ordine?» -> resta
  Ada: «L’uomo che l’accompagnava si è messo di là dalla riga gialla. La cosa di ferro l’ha seguito fin lì. Quando lui ha fatto un altro passo si è fermata.»
? [eco] [animo legge] Le chiedo di firmare il foglio degli assenti. Lo lascio a Livia. -> pg_paese {pg_fiducia+1}
? [colore] Chiedo di provare il contrappeso. Voglio capire da che parte tira. -> pg_paese
  Io: «Prova anche tu, Ada. Più spingo sulla trave, più forte spingono da sotto.»
```

#### `pg_tassa` — La differenza

*capitolo3/01-case.txt, riga 166.* Si arriva da: `pg_pesa`. Porta a: `pg_paese`.

```text
== pg_tassa | luogo: pesa | titolo: La differenza
Ada gira il registro dalla propria parte e apre lo sportello della gabbia. Prima di chiuderlo controlla che non sporga neppure un lembo di stoffa fra le sbarre.
Ada: «Prima di pesare, svuota le tasche. Dobbiamo capire che cosa posso tenere come garanzia.»
La gabbia cigola e scende sotto il livello della strada. Nel muro umido delle fondamenta, all’altezza del ripiano, c’è un foro scavato a colpi di scalpello. Dall’altra parte compare un occhio, poi la punta di un naso.
Nella: «Se vuoi salire devi dire che hai il permesso di mia zia.»
Io: «Chi è tua zia?»
Nella: «Quella che ti sta pesando.»
La gabbia torna a livello del cortile. Ada batte il tacco sul pavimento di legno.
Ada: «Nella, quando sali richiudi il pollaio.»
[se presente.renzo] Renzo si copre la bocca con una mano. Quando la toglie ha ripreso l’espressione di sempre.
? [colore] «Ho il permesso di tua nipote. Va bene uguale?» -> resta
  Ada: «Con quello al massimo puoi prendere una mela. A meno che tu non abbia intenzione di restare a cena, nel qual caso puoi prendere anche l’altra.»
? [eco] [animo bene] [costa 2 monete] Lascio due monete in garanzia per chi avrà bisogno di portare fuori i ferri. -> pg_paese {pg_fiducia+1}
? [colore] Scendo dalla gabbia e ripasso dalla strada delle case. -> pg_paese
  Ada richiude il libro senza aver scritto un nome. Appena il cancello si richiude, chiama sottovoce la nipote.
```

#### `pg_stalla` — La campanella del mulo

*capitolo3/01-case.txt, riga 182.* Si arriva da: `pg_paese`. Porta a: `pg_zoccolo`, `pg_fieno`.

```text
== pg_stalla | luogo: paese | titolo: La campanella del mulo
Nella stalla i muli sono legati uno lontano dall’altro. Sotto ogni mangiatoia c’è un cerchio di paglia battuta. Il mulo più vecchio continua a camminarci attorno facendo suonare una campanella fessa ogni volta che passa davanti alla porta.
Un ragazzo gli cammina accanto reggendo una ciotola piena di fave.
«Le mangia se gliele do mentre cammina. Se lo fermo per mettergli il basto si butta per terra.»
[se accanto=hilde & presente.hilde] Hilde: «Quello mio zoppica e mi hanno detto di portarlo proprio qui. Adesso vorrei sapere chi è che lo cura.»
Io: «Aspetta, fallo passare ancora una volta. Ha un solco sulla spalla dove gli stringeva la cinghia. E ogni volta che gira scopre qualcosa di ferro nella paglia.»
? [colore] «Da quanto cammina così?» -> resta
  «Dalla notte che è tornato senza carro. Ho provato a portarlo al prato. Ha fatto il giro largo e ha ricominciato qui.»
? [bivio] [prova sag 12] Prendo le fave e mi metto al suo passo. -> pg_zoccolo / pg_fieno
? [eco] [se classe=ranger | classe=druido | privilegio=gente_rete] Tolgo il battaglio dalla campana. Provo a fargli sentire il mio passo al posto del suo. -> pg_zoccolo
? [colore] Scosto la paglia con un forcone restando fuori dal suo giro. -> pg_fieno
// ↓ aggiunta (agganci.txt, riga 747)
? [svolta] [se !fe_mulo] [animo male 2] [colpa natura grave] Anche col solco sulla spalla affitto il mulo al carrettiere e gli rimetto il basto per riscuotere l’anticipo. -> pg_fieno {fe_mulo=1, ira_fatto=mulo}
  Il garzone sfila il basto. Il carrettiere si riprende l’anticipo dalla mano di {nome}. «Il carico fino alla strada me lo porti tu.»
// ↑ fine aggiunta
```

#### `pg_zoccolo` — Il freno del vagone

*capitolo3/01-case.txt, riga 194.* Si arriva da: `pg_stalla`. Porta a: `pg_paese`.

```text
== pg_zoccolo | luogo: paese | titolo: Il freno del vagone
Il mulo rallenta. Per la prima volta da quando il ragazzo ha riempito la ciotola si ferma a mangiare una fava, poi soffia fra le dita in cerca della successiva.
Da fuori arriva un piccolo applauso. Nell’apertura della porta ci sono tre ragazzi. Uno tiene in mano un pennello per segnare il punto in cui l’animale si è fermato.
Nella paglia è rimasta la maniglia di un freno, con due denti di misure diverse.
Io: «Qui dentro ci sono ancora dei fili rossi. Si è strappata la fune che la teneva legata al carro?»
[se presente.renzo] Renzo: «Dalla parte più corta si tira. Dall’altra si preme. Sul passo ne avevamo di simili.»
Il ragazzo infila il dente più corto nell’incastro di una ruota di scorta. La ruota si blocca di colpo. Accanto alla mangiatoia c’è una cima nuova, dello stesso rosso dei fili rimasti sulla maniglia.
! pg_corda=1
? [colore] «Perché vuoi segnare dov’è rimasto fermo?» -> resta
  «Per portargli qui la mangiatoia. Se lo sposto e ricomincia mi tocca dormire un’altra notte con la testa sotto il cuscino.»
? [eco] Mi faccio prestare la maniglia e la cima di ricambio. -> pg_paese {pg_fiducia+1, pg_maniglia=1}
? [colore] Do al mulo l’ultima fava. Tengo solo la corda del carro e lascio il ferro ai ragazzi. -> pg_paese
```

#### `pg_fieno` — Il passaggio nel fieno

*capitolo3/01-case.txt, riga 207.* Si arriva da: `pg_stalla`. Porta a: `pg_paese`.

```text
== pg_fieno | luogo: paese | titolo: Il passaggio nel fieno
Il mulo scarta di lato col posteriore e mette uno zoccolo dentro la cesta delle fave. Il ragazzo allunga le braccia per salvarle. Quando riesce a togliergli la cesta dalla zampa è vuota.
Sotto la paglia è rimasta una vecchia staffa arrugginita. Il mulo ci passa sopra senza nemmeno voltarsi.
Io: «Guarda dove ha spinto il fieno a forza di girare. C’è una porta lì dietro.»
Il ragazzo scosta il mucchio col forcone e apre il passaggio da cui portavano la biada al capannone del turno di notte.
In fondo al corridoio si vede il cartello della miniera. Sul retro hanno appeso una fila di cappotti, tutti della stessa misura, tutti con un numero cucito sulla spalla.
[se classe=ladro] Io (tra sé): «Con quei passanti larghi posso tenere i ferri abbastanza distanti perché non battano l’uno contro l’altro.»
? [colore] Controllo le tasche del primo cappotto. -> resta
  In fondo alla tasca c’è un biglietto di una bambina che chiede al padre di ricordarsi di salutare il mulo. Sotto ha disegnato il mulo col muso grande il doppio del corpo.
? [eco] Rimetto la staffa al suo posto. Avverto Livia del passaggio per quando ci sarà da far uscire qualcuno. -> pg_paese {pg_visita=nascosta}
? [colore] Ripulisco il corridoio e torno di fuori. -> pg_paese
```

#### `pg_forno` — L’acqua per il pane

*capitolo3/01-case.txt, riga 219.* Si arriva da: `pg_paese`. Porta a: `pg_paese`.

```text
== pg_forno | luogo: paese | titolo: L’acqua per il pane
Livia prende l’acqua da una botte che tiene contro il muro più freddo della casa. Sotto la gronda, dove dovrebbe finire il tubo che raccoglie la pioggia, ha sistemato un imbuto di latta. È abbastanza grande per farci il bagno a un bambino.
Livia: «Con quella del Verno mi viene il pane grigio. Adesso faccio come mia nonna. Aspetto la pioggia. Se non piove vendo biscotti.»
// ↓ aggiunta (agganci.txt, riga 1020)
[se divinita=ao | divinita=ao_classico] Livia: «Mia nonna pregava per la pioggia. Mio nonno diceva che lassù non c’era nessuno e metteva fuori i secchi. Tu con chi stai?»
[se divinita=ao | divinita=ao_classico] Io: «Con tua nonna su una cosa. Lassù qualcuno c’è. Per i secchi faccio come tuo nonno. Ne hai uno da mettere sotto l’altro spiovente?»
// ↑ fine aggiunta
Livia spezza una pagnotta piccola e dura che aveva messo da parte. Sotto la crosta intatta una vena nera attraversa tutta la mollica e si divide in rami sempre più sottili.
[se ha.polvere_nera] Io: «Appoggiala su questa tela. Qui c’è la polvere che ho raccolto alla fontana di Brel. Vedi dove finisce quella e dove cominciano le briciole? Io no.»
[se presente.hilde] Hilde: «Questa me la porto. Se la metto davanti a quello del pozzo forse si decide a chiudere la pompa.»
? [colore] «E prima di questa settimana, com’era?» -> resta
  Livia: «Un puntino qua e là, da un anno buono. Credevo fosse il fondo del forno che perdeva. Ho fatto rifare il piano due volte.»
? [eco] Riempio una fiala al rubinetto vecchio. Al pozzo voglio poter confrontare i due depositi. -> pg_paese {+pg_saggio}
? [colore] «Mi insegni a trovare la cisterna se qui salta la luce?» -> pg_paese
  Livia mostra una corda annodata sotto la grondaia. Seguendola con la mano si arriva fino al rubinetto della botte.
// ↓ aggiunta (agganci.txt, riga 743)
? [eco] [se !fe_tazza] [animo male] [colpa natura lieve] Sporco di fuliggine l’acqua pulita nella tazza. «Livia, quanto mi dai per un filtro che ti leva tutto quel nero?» -> pg_paese {fe_tazza=1, ira_fatto=tazza}
  Livia strofina il bordo e vuota la tazza. «Il filtro lo tengo qui. Alla pesa ti faccio vedere come funziona con due testimoni.»
// ↑ fine aggiunta
```

#### `pg_nome` — La lista delle partenze

*capitolo3/01-case.txt, riga 231.* Si arriva da: `pg_paese`. Porta a: `pg_paese`.

```text
== pg_nome | luogo: paese | titolo: La lista delle partenze
Nell’androne della pesa c’è una rastrelliera di tavolette di legno. Per ogni persona che prende il carro si sposta una tavoletta dal lato della montagna a quello del mare. Quando arriva la ricevuta di chi ha fatto l’ultima parte del viaggio, la tavoletta torna al suo posto.
Ada: «Se cerchi qualcuno non guardare in alto. Lì tengo quelli che sono arrivati e mi devono ancora il prezzo del passaggio.»
Io: «E gli altri?»
Ada indica una scatola chiusa con un laccio di cuoio.
Ada: «Quelli avrei bisogno anch’io che qualcuno li cercasse. Sai scrivere il tuo nome?»
// ↓ aggiunta (agganci.txt, riga 1144)
[se perdita!=no] Io (tra sé): «Se anche a Brel ci fossero queste tavolette, saprei un nome da togliere dopo quello che è successo alla fontana.»
// ↑ fine aggiunta
Io: «{nome}. Vuoi anche l’indirizzo dove mi fermo a Brel?»
Ada: «Se ti dispiace metterlo per iscritto me lo dici a voce. Qui c’è chi i fogli li compra.»
[se sp_pegno=privato & al_molo=tessa] Io (tra sé): «A Brel Tessa ha cucito il mio messaggio nella fodera del grembiule. Meglio lasciare anche qui solo il nome.»
[se sp_pegno=privato & al_molo=figli] Io (tra sé): «A Brel il figlio di Tessa tiene il mio messaggio nella fodera del berretto. Meglio lasciare anche qui solo il nome.»
[se background=personalizzato] [adatta] Io (tra sé): «È strano vedere il mio nome sotto quelli di tanta gente che ha preso la mia stessa strada.»
! +pg_passaggio
? [eco] [animo legge] «Mi faccio dare una firma a ogni fermata. Poi ti mando il foglio indietro.» -> pg_paese {pg_compito=firme}
? [eco] «Comincio da chi è sparito fra una sosta e l’altra. In miniera ci sarà qualcuno che se lo ricorda.» -> pg_paese {pg_compito=ricerca}
? [eco] [animo bene] «Per adesso mi impegno ad accompagnare chi torna dalla miniera. Gli altri li cerchiamo insieme.» -> pg_paese {pg_compito=scorta}
```

### capitolo3/02-binari.txt

#### `pg_salita` — La bocca della montagna

*capitolo3/02-binari.txt, riga 1.* Si arriva da: `pg_paese`. Porta a: `pg_vagone`, `pg_fermo`.

```text
== pg_salita | luogo: collina | titolo: La bocca della montagna
[se pg_turno=giorno] In pieno giorno, fra i castagni di Pietragrigia, la luce basta appena a distinguere il sentiero. Già alla prima curva, sui sassi bianchi che segnano il bordo della strada, si allarga il cerchio giallo della lanterna di Berto.
[se pg_turno=notte] A Pietragrigia si spengono le finestre una alla volta. Solo quella di Nella resta accesa. Nella garitta accanto alla pesa la guardia russa con la bocca aperta.
[se pg_visita=nascosta] Il sentiero delle stalle sbuca dietro la garitta. Una spaccatura nel muro permette di passare senza aprire il cancello.
[se pg_visita=aperta] Dal cancello della pesa parte il sentiero dei minatori.
La strada fa il giro della collina: ci vuole un’ora. Le gallerie invece tornano indietro, fin sotto il paese.
In cima alla salita le rotaie finiscono contro un muro di mattoni. Il cartello inchiodato al centro dice che la miniera è chiusa da dodici anni. Dalla fessura sotto il cartello esce un filo di vapore.
Io: «Ascoltate le ruote. Sta arrivando un carrello e da questa parte non c’è nemmeno una porta!»
[se ha.pg_lampada] Nella lanterna di Berto la fiamma si piega verso la parete.
? [colore] Mi metto di lato e osservo come passa il carrello. -> pg_vagone
? [bivio] [prova indagare 12] Cerco il fermo che comanda l’apertura. Voglio bloccare la porta prima che si richiuda. -> pg_fermo / pg_vagone
? [colore] [se visto.pg_sette | visto.pg_fieno] Riconosco il rinvio della pesa sul retro. Sollevo il fermo. -> pg_fermo
? [colore] [se presente.pizzik & protagonista!=pizzik] «Tu quanta fiducia hai in quel muro?» -> resta
  [se presente.pizzik & protagonista!=pizzik] Pizzik: «Tantissima. È fatto per tenere fuori i curiosi. Se ti sposti, magari lo vediamo funzionare.»
```

#### `pg_vagone` — Il vagone rovesciato

*capitolo3/02-binari.txt, riga 16.* Si arriva da: `pg_salita`. Porta a: `pg_rotaia`, `pg_soffitto`, `pg_caduta`, `pg_fermo`.

```text
== pg_vagone | luogo: imbocco | titolo: Il vagone rovesciato
Il muro gira per intero su un perno nel pavimento. Sulla faccia interna c’è scritto in grandi lettere bianche «Frenare». Dal varco, prima ancora che la parete abbia finito di girare, esce un vagone carico di pietre.
Io: «Le ruote sono in alto! Allora cos’è che tiene su i sassi?»
Persino la pala appoggiata al bordo continua a ballare senza cadere. Poi, dove le rotaie del soffitto finiscono, il vagone compie mezzo giro su se stesso.
Le ruote piombano sui binari della strada con un fracasso che fa cadere la polvere dalle fughe dei mattoni.
[se presente.fenwald & protagonista!=fenwald] Fenwald: «Oh. Allora si può fare davvero.»
La parete sta tornando al suo posto. Rimane uno spazio sempre più stretto fra i mattoni e la roccia.
? [colore] Infilo la sacca a terra nel varco e passo carponi. -> pg_rotaia
  Una cinghia rimane presa fra i mattoni e si allunga di un dito prima di liberarsi.
  Io: «E adesso come la porto? Va bene, per un po’ su una spalla sola.»
? [bivio] [prova acrobazia 13] Salto sulla staffa del vagone e mi lascio riportare dentro al prossimo giro. -> pg_soffitto / pg_caduta
? [colore] [se pg_corda=1] Passo la corda nel gancio del muro. Posso fermarlo per tutti. -> pg_fermo
? [colore] Aspetto il prossimo vagone e lancio un sassolino sotto il carro prima che si raddrizzi. -> resta
  Il sasso sale fino al fondo del vagone e resta appiccicato al legno. Appena il carro si raddrizza, cade sulla strada e rotola in mezzo ai binari.
```

#### `pg_fermo` — Il fermo di sicurezza

*capitolo3/02-binari.txt, riga 31.* Si arriva da: `pg_salita`, `pg_vagone`. Porta a: `pg_rotaia`, `pg_soffitto`.

```text
== pg_fermo | luogo: imbocco | titolo: Il fermo di sicurezza
Il perno si blocca e il muro rimane di traverso. Dallo spiraglio fra i mattoni e la roccia esce una folata d’aria calda, seguita dal fracasso di un vagone che passa alla rovescia sul soffitto della galleria.
[se !visto.pg_vagone] Appena fuori dalla porta il vagone si capovolge e ricade con le ruote sui binari della strada.
Io: «Si è girato appena fuori dalla porta. E adesso corre sulla strada come un carrello qualunque. Voglio vedere da dove parte.»
Da questo lato della porta il muro è coperto di scritte a gesso. Una freccia verso il basso porta al pozzo di scarico. Una seconda freccia punta in alto, verso una piattaforma per il cambio di turno.
[se pg_ferro=1] Io: «Ecco la riga gialla di cui parlava Ada. Va dritta al pozzo.»
[se presente.renzo] Renzo: «Lasciamo un segno all’altezza degli occhi. Se tocca uscire di corsa, dal lato sbagliato non si vede il passaggio.»
? [colore] Segno con il gesso il binario che riporta in paese. -> pg_rotaia
? [colpa viaggio lieve] [eco] Prendo la catena anche se il cartello cadrà e chi torna non vedrà il segnale. Potrebbe servirci per la discesa. -> pg_rotaia {pg_corda=1, ira_fatto=catena}
? [colore] Salgo alla piattaforma per scoprire che cosa tiene su le ruote. -> pg_soffitto
  A metà scala i gradini si fanno tanto vicini che per appoggiare il piede sul successivo bisogna girarsi di schiena.
```

#### `pg_soffitto` — Dalla parte delle ruote

*capitolo3/02-binari.txt, riga 43.* Si arriva da: `pg_fermo`, `pg_vagone`. Porta a: `pg_rotaia`.

```text
== pg_soffitto | luogo: rotaie | titolo: Dalla parte delle ruote
[se !visto.pg_fermo] Il vagone si capovolge entrando in galleria. {nome} si lascia scivolare dalla staffa e gli stivali aderiscono alla volta, accanto ai binari.
[se visto.pg_fermo] A metà della scala il gradino successivo è sul soffitto. Per un istante lo stivale che lascia il piolo punta al pavimento, poi si rovescia e la suola aderisce alla volta con tanta forza da sollevare di peso anche l’altra gamba.
[se visto.pg_fermo] Io (tra sé): «Se tengo gli occhi sui binari riesco a camminare. Se guardo in su e vedo la scala che mi pende sopra la testa, mi viene da vomitare.»
[se presente.hilde] Hilde: «Guarda me. Gli occhi qui. Sei in piedi. Se avevi intenzione di sentirti male, aspetta che scenda chi sta sotto.»
Sotto il primo vagone c’è una striscia di cristalli neri inchiodata al legno. A ogni giro delle ruote ne cade qualche briciola. Salendo verso il pavimento le briciole disegnano nell’aria una spirale stretta.
Io: «Fermo lì! C’è qualcuno in mezzo a quella polvere. Sembra che stia lavorando a testa bassa.»
? [colore] Provo a chiamarla. -> resta
  L’immagine volta appena la testa. Dal fondo della galleria risponde un colpo di martello. Le briciole si disperdono in una nuvola scura.
? [eco] Raccolgo alcune briciole di cristallo in una fiala vuota e le porto via per confrontarle con lo scarico. -> pg_rotaia {+pg_saggio}
? [colore] Seguo il binario fino al punto in cui l’aria torna a tirare in basso. -> pg_rotaia
  Io (tra sé): «Magari a occhi chiusi va meglio. Devo solo ricordarmi da che parte cercare il pavimento.»
```

#### `pg_caduta` — Il salto mancato

*capitolo3/02-binari.txt, riga 56.* Si arriva da: `pg_vagone`. Porta a: `pg_rotaia`.

```text
== pg_caduta | luogo: imbocco | titolo: Il salto mancato
La staffa del vagone si ribalta con uno scatto. La presa regge ancora per qualche istante, poi cede. Sotto il binario c’è una montagna di vecchi sacchi. All’impatto cedono quasi fino a terra e dalle cuciture si alza una nuvola di piume bianche.
Io: «Adesso capisco a cosa servono tutti questi sacchi.»
[se presente.pizzik & protagonista!=pizzik] Pizzik: «Bella. Quella di fare il nido sotto il punto dove uno casca me la segno.»
Io: «La lampada è ancora accesa. Ma quanto olio ho perso? Ho la manica zuppa.»
Dal lato dei sacchi il meccanismo della porta è completamente scoperto. Una grande maniglia rossa è assicurata con un laccio di cuoio. Sul legno un disegno mostra un uomo sdraiato che tira la maniglia con un gancio.
! pg_olio-1
? [colore] Seguo le istruzioni alla lettera. Mi sdraio e tiro. -> pg_rotaia
  Dal muro scatta un cuscino a molla, proprio all’altezza della testa di una persona in piedi. Dietro il cuscino la parete comincia ad aprirsi.
? [colore] Mi tolgo le piume dagli occhi e aspetto che passi il prossimo carro. -> pg_rotaia
  Al secondo passaggio il vagone copre per un istante il cuscino a molla. Tra il muro e la roccia rimane lo spazio per passare.
```

#### `pg_rotaia` — Sette colpi

*capitolo3/02-binari.txt, riga 68.* Si arriva da: `pg_fermo`, `pg_soffitto`, `pg_vagone`, `pg_caduta`. Porta a: `pg_risposta`, `pg_quadrante`, `pg_impronte`, `pg_polvere`.

```text
== pg_rotaia | luogo: rotaie | titolo: Sette colpi
Le gallerie si dividono attorno a una colonna di roccia. Sulla parete di sinistra qualcuno ha inchiodato il quadrante di un orologio senza lancette. In quella di destra l’acqua corre così forte da far tremare una passerella di assi.
[se pg_olio=0] La fiamma è ridotta a una linguetta azzurra. Per leggere il quadrante bisogna sporgersi oltre la rotaia.
[se pg_olio=1] Io (tra sé): «L’olio è al primo nodo sul filo di Nella. Posso fermarmi un momento.»
[se pg_olio=2] Io (tra sé): «Non sono ancora al primo nodo. Ho tempo per capire dove portano questi binari.»
Dal muro dietro il quadrante arrivano sette colpi in rapida successione. Dopo una breve pausa ricominciano da capo.
Io: «Sette, quanti ne sono saliti dal paese. Dev’esserci un passaggio dietro questa parete.»
[se presente.renzo] Renzo: «Li sento anche col palmo della mano. Sette anche stavolta.»
? [colore] Batto lo stesso numero di colpi col fondo della lanterna. -> pg_risposta
? [colore] Controllo l’orologio prima di fare rumore. -> pg_quadrante
? [bivio] [prova sopravvivenza 12] Cerco le orme di chi ha spinto l’ultimo carrello a mano. -> pg_impronte / pg_polvere
? [colore] [se pg_compito=ricerca] Cerco fra i turni scritti sulla parete un segno che corrisponda ai passaggi per Brel. -> pg_impronte
? [colore] «Chi c’è?» Avvicino l’orecchio alla pietra. -> resta
  Dal foro nella pietra esce un grido così vicino che le prime parole si perdono nel rimbombo. Dell’ultima si distinguono bene le due sillabe. «Luce!»
```

#### `pg_risposta` — Dall’altra parte del muro

*capitolo3/02-binari.txt, riga 83.* Si arriva da: `pg_rotaia`, `pg_polvere`, `pg_impronte`, `pg_quadrante`. Porta a: `pg_binari`.

```text
== pg_risposta | luogo: rotaie | titolo: Dall’altra parte del muro
Al settimo colpo una scaglia di roccia si stacca dal muro e scopre un foro largo appena quanto un dito. Insieme a una corrente d’aria tiepida arriva una voce dall’altra parte.
Dino: «Berto! Ridammi il cucchiaio, che hanno risposto!»
Dietro il muro due uomini si contendono il cucchiaio. Alla fine il manico spunta dal foro e con la punta incide nella polvere una freccia verso il soffitto.
Io: «Dove siete?»
Dino: «Nell’ufficio. Dov’è che siete voi?»
Io: «Davanti a un orologio senza lancette.»
Dino: «Benissimo. Salite per la galleria nuova, girate dove vi danno il piccone. E occhio al sale.»
Il cucchiaio si ritira di scatto e al posto di Dino si affaccia un altro minatore.
Berto: «Aspetta. Quel giallo che vedo dal buco… per caso hai una lanterna con un sette sul vetro?»
[se ha.pg_lampada] Io: «Sì, Berto. Me l’ha data Nella. Aspetta che ti avvicino il vetro.»
Berto: «Ditele che l’ho vista. Quando tornate a casa. Anche se per qualche ragione… insomma, diteglielo.»
! pg_segnale=risposta
? [colore] «Glielo dici tu appena usciamo. Riuscite a tenere il cucchiaio dalla vostra parte?» -> pg_binari
  Dino: «Ci provo. Berto, se lo pieghi ancora un po’ come la mangiamo la minestra?»
? [eco] Chiedo se al pozzo si può fermare l’acqua senza passare per la galleria. -> pg_binari {pg_ferro=1}
  Berto: «Se vedi un’armatura, resta di qua dalla riga gialla. Poi ti spiego. Prima fammi uscire.»
```

#### `pg_quadrante` — L’ora della paga

*capitolo3/02-binari.txt, riga 101.* Si arriva da: `pg_rotaia`. Porta a: `pg_impronte`, `pg_risposta`, `pg_binari`.

```text
== pg_quadrante | luogo: rotaie | titolo: L’ora della paga
Sul bordo del quadrante le ore sono state sostituite da piccoli mestieri in rilievo. Un uomo spinge una carriola. Una donna a capo scoperto si appoggia al manico di una pala. Un altro ha il naso immerso in una scodella.
Io: «Al posto del dodici c’è una bilancia. Hanno toccato il piatto così tante volte che il metallo è lucido. Provo a premerlo.»
In un attimo la galleria si riempie di minatori che salgono di corsa coi ferri sulle spalle. Uno mangia da una scodella. Una donna si ferma per aggiustarsi il fazzoletto. Dalle dita le pende un filo di polvere nera che, invece di cadere, sale fino al soffitto.
[se presente.sera & protagonista!=sera] Sera: «Mi scusi… Mi sente?»
La donna volta la testa verso il fondo della galleria.
Dal muro arriva un altro colpo. Tutte le figure si fermano insieme, compresa quella col naso nella scodella.
? [colore] Ritraggo la mano. -> resta
  Le figure spariscono. A una seconda pressione la donna ricomincia dallo stesso nodo del fazzoletto. Fra le labbra tiene una spilla.
? [eco] Guardo dove vanno a finire i fili neri. Voglio distinguere un ricordo da una persona viva. -> pg_impronte {pg_polso=1}
? [colore] Rispondo ai colpi nella parete. -> pg_risposta
? [colore] Seguo la donna verso la galleria nuova senza toccarla. -> pg_binari
```

#### `pg_impronte` — La suola di legno

*capitolo3/02-binari.txt, riga 114.* Si arriva da: `pg_rotaia`, `pg_quadrante`. Porta a: `pg_binari`, `pg_risposta`.

```text
== pg_impronte | luogo: rotaie | titolo: La suola di legno
Davanti alla rotaia due impronte profonde finiscono con una riga di traverso. Una scarpa aveva la suola spezzata ed è stata riparata con una tavoletta. Ogni volta che il proprietario spingeva il carrello c’era un momento in cui tutto il peso gli cadeva sul piede sano.
[se pg_polso=1] Le figure che correvano a ritirare la paga non hanno lasciato nemmeno un segno nella polvere. I loro fili risalgono tutti alla stessa fessura nella volta.
[se pg_compito=ricerca] Io (tra sé): «Sul foglio di Ada c’è scritto di portare un paio di scarponi al ritorno. Voglio ricordarmi il nome accanto a quella nota.»
Io: «Da qui in poi conto sette paia di scarpe. Tutte verso la scala con la mano bianca. In senso contrario è passata di corsa una persona sola.»
In mezzo alle orme c’è un guanto imbottito di crine. Sul polsino, in filo giallo, è ricamata la parola «Sale».
? [colore] Mi metto il guanto e verifico che non abbia buchi tra le dita. -> pg_binari {pg_polso=1, pg_guanto=1}
  Io: «Ci sta anche la manica arrotolata. Almeno il polso è coperto.»
? [colore] Lo appendo sul segnale all’ingresso della scala. Se qualcuno corre indietro lo vedrà. -> pg_binari
? [eco] Prima di salire rispondo ai colpi che sento dietro la parete. -> pg_risposta {pg_segnale=risposta}
```

#### `pg_polvere` — Il fiato dei mantici

*capitolo3/02-binari.txt, riga 125.* Si arriva da: `pg_rotaia`. Porta a: `pg_binari`, `pg_risposta`.

```text
== pg_polvere | luogo: rotaie | titolo: Il fiato dei mantici
Accanto alla rotaia la polvere forma una striscia liscia e sottile che attraversa la galleria. A un tratto la striscia si solleva tutta insieme e un soffio d’aria dal pavimento scaglia la polvere all’altezza degli occhi.
Io: «Non vedo più niente. Anzi, vedo tre lanterne e non so quale delle tre ho in mano.»
[se presente.hilde] Hilde: «Su la faccia. Guarda da questa parte. Adesso dimmi se vedi un dito o due.»
[se presente.hilde] Io: «Quanti dovrei vederne?»
[se presente.hilde] Hilde: «Uno. Te lo chiedo di nuovo fra un momento.»
La striscia viene da una bocchetta di ferro nel pavimento. A ogni soffio scuote un nastro di carta inchiodato alla parete. Sul nastro sono scritte le istruzioni per arrivare al locale delle paghe in caso di guasto ai mantici.
La prima riga avverte di non restare davanti alla bocchetta.
! pg_olio-1
? [colore] Seguo i nastri di carta fino alle rotaie della galleria nuova. -> pg_binari
? [colore] Aspetto che finisca il soffio e appoggio l’orecchio al muro per rispondere ai colpi. -> pg_risposta
  Al ronzio dei mantici si sovrappone la voce di un uomo che conta ad alta voce da uno a sette.
```

#### `pg_binari` — La consegna del piccone

*capitolo3/02-binari.txt, riga 138.* Si arriva da: `pg_polvere`, `pg_risposta`, `pg_impronte`, `pg_quadrante`. Porta a: `pg_cambio`, `pg_vena`, `pg_cappello`, `pg_allarme`.

```text
== pg_binari | luogo: rotaie | titolo: La consegna del piccone | perla
Alla prima curva della rotaia nuova un minatore si stacca dalla squadra e avanza col piccone sulla spalla. Porta una giacca di fustagno ancora buona, con una toppa sul gomito. Quando alza la testa verso la lanterna, sotto la falda del casco compare un teschio.
Io (tra sé): «Perché mi porge il manico? Vuole che gli dia il cambio?»
Alle sue spalle altri scheletri lavorano a una parete che luccica come vetro nero. Riempiono un sacco a palate, lo portano fino al carrello e lo svuotano nello stesso mucchio da cui hanno cominciato.
[se visto.pg_risposta] Io (tra sé): «Dino ha detto di girare dove danno il piccone. Ecco il segno bianco per l’ufficio, proprio dietro di loro.»
[se presente.sera & protagonista!=sera] Sera ha portato la mano all’elsa. Davanti al piccone teso aspetta un istante e lascia andare l’impugnatura.
[se presente.pizzik & protagonista!=pizzik] Pizzik: «Secondo te se non lo prendo gli tocca restare qui tutta la notte?»
Lo scheletro col piccone si scosta di un passo per far posto davanti alla parete.
? [colore] [animo bene] Accetto il piccone e provo a dare il cambio al minatore. -> pg_cambio
? [bivio] Provo a passare di fianco col capo chino e le mani ben visibili. -> pg_vena
? [bivio] [prova religione 13] Cerco il segno che li lega alla galleria senza toccare il sale. -> pg_cappello / pg_allarme
? [bivio] [se presente.sera & protagonista!=sera] [prova religione 13 di sera] «Sera, cosa possiamo fare per questi minatori?» -> pg_cappello / pg_allarme
? [colpa guerra lieve] [bivio] Capisco che mi offre il cambio e attacco per primo col vantaggio della sorpresa. -> pg_allarme {ira_fatto=piccone}
? [colore] [se classe=paladino | classe=chierico] Osservo se hanno ancora addosso i segni del funerale. -> resta
  Intorno ai polsi spunta il filo bianco delle esequie. Qualcuno li ha sepolti con gli abiti da lavoro.
```

#### `pg_cambio` — La pausa

*capitolo3/02-binari.txt, riga 154.* Si arriva da: `pg_binari`. Porta a: `pg_cappello`, `pg_vena`.

```text
== pg_cambio | luogo: vena | titolo: La pausa
Appena il piccone cambia mano, lo scheletro si siede sul bordo del carrello e si toglie il casco. Dal fondo estrae con cura una fetta di pane dura come una tegola, avvolta in un pezzo di tela cerata.
Al fruscio della tela gli altri smettono di scavare.
Il minatore segna col dito le porzioni sulla crosta e conta i compagni. Prima di spezzare il pane guarda il piccone passato di mano. Poi spiana di nuovo la fetta sulle ginocchia e ricomincia a dividerla, stavolta con una porzione in più.
[se pane=1] Io (tra sé): «Anche la fornaia di Brel fa così. Non ho mai capito come riesca a farne uscire un pezzo in più.»
Sotto la falda del casco spunta una cucitura di filo bianco. Un nome ricamato sul cuoio, proprio dove sull’esterno è inciso un numero.
? [colore] Mi metto in fila e aspetto la mia razione. -> pg_cappello
  Il minatore mette da parte per l’ospite il pezzo più grande. Misura il proprio, si guarda attorno e di nascosto li scambia.
? [eco] [animo bene] «Mangiate pure. Io controllo quando passa il carrello.» Resto per l’intera pausa. -> pg_cappello {pg_fiducia+1}
? [colore] Lascio il piccone appoggiato nel punto in cui lavorava e proseguo. -> pg_vena
  Lo scheletro si affretta a rimettere via il pane. Con la mano libera cerca il manico ancora prima di alzarsi.
```

#### `pg_cappello` — I nomi dentro

*capitolo3/02-binari.txt, riga 166.* Si arriva da: `pg_binari`, `pg_cambio`. Porta a: `pg_vena`.

```text
== pg_cappello | luogo: vena | titolo: I nomi dentro
[se !visto.pg_cambio] Il minatore inclina il casco per ripararsi dalla polvere. {nome} indica la cucitura all’interno della falda.
Io: «Qui sulla fodera c’è scritto Lauro.»
A quel nome il minatore volta la testa. L’aria che spira dalla vena di sale gli fa tremare i lembi della giacca. Si porta una mano al petto come per presentarsi.
Io: «Lauro?»
La mano scende verso il manico del piccone e si ferma a metà strada.
Per qualche secondo nella galleria regna il silenzio. Poi dal nero della parete una voce secca chiama il numero ventisei. Il minatore si rimette dritto, raccoglie un piccone e torna al lavoro.
[se protagonista=fenwald] Io (tra sé): «Il numero è stato inciso sopra la cucitura. Finché si legge quello, per il turno risponde chi porta il casco.»
[se presente.hilde] Hilde: «Lo voglio sapere anche degli altri. All’ospizio per lo meno mi hanno lasciato segnare i nomi.»
In fondo alla galleria un pannello vuoto porta ancora i fermagli per i fogli dei turni. Su una targhetta d’ottone si legge «Elenco spostato nell’ufficio del sorvegliante».
? [colore] Giro il casco per nascondere il numero. -> resta
  Il minatore si ferma. Poi appoggia il casco sulla testa dalla parte giusta e torna a scavare. Il nome da solo lo ha fatto voltare. Per congedarlo ci vorrà il foglio intero.
? [eco] Ricopio la cucitura. Quando troverò il foglio saprò quale riga cercare. -> pg_vena {pg_polso=1}
? [colore] Mi faccio da parte per lasciar passare il carrello. -> pg_vena
```

#### `pg_allarme` — Il turno si difende

*capitolo3/02-binari.txt, riga 181.* Si arriva da: `pg_binari`. Porta a: `pg_riparo`, `pg_corsa`, `pg_turnisti`.

```text
== pg_allarme | luogo: rotaie | titolo: Il turno si difende
Il minatore ritrae il manico. Alle sue spalle il rumore dei picconi si interrompe di colpo e tutti gli elmi si voltano nella stessa direzione.
Il primo colpo di piccone si pianta nel fianco del carrello. Al secondo si stacca una tavola, al terzo salta il cuneo sotto la ruota.
Io: «Vogliono lanciare il carro giù per la discesa!»
[se presente.renzo] Renzo: «Via dal centro! Verso la nicchia!»
[se presente.fenwald & protagonista!=fenwald] Fenwald si schiaccia dietro il pannello dei turni senza smettere di tenere d’occhio le ruote.
La nicchia a destra della rotaia è libera. C’è spazio per passare in fila, se nessuno si ferma. Sulla sinistra un vecchio freno di emergenza tiene sospesa una grata. I morti non hanno ancora superato la linea di caduta.
! pg_morti=allarme
? [bivio] [prova atletica 13] Strattono la maniglia finché la grata cade tra noi e i minatori. -> pg_riparo / pg_corsa
? [bivio] [se presente.renzo] [prova atletica 13 di renzo] «Renzo, tienili dall’altra parte della grata mentre passiamo!» -> pg_riparo / pg_corsa
? [colore] [se pg_corda=1] Passo il cappio nel freno e tiro dalla nicchia. -> pg_riparo
? [colore] Corro lungo la rotaia fino al primo scambio. -> pg_corsa
? [colore] [se classe=chierico] Batto il simbolo sacro contro il ferro per richiamare la loro attenzione dalla parte opposta alla nicchia, poi aziono il freno della grata. -> pg_riparo
// ↓ aggiunta (agganci.txt, riga 97)
? [bivio] Ci difendiamo dai minatori. -> pg_turnisti
// ↑ fine aggiunta
```

#### `pg_riparo` — Fra le sbarre

*capitolo3/02-binari.txt, riga 195.* Si arriva da: `pg_allarme`, `pg_turnisti`, `pg_frenata`. Porta a: `pg_vena`.

```text
== pg_riparo | luogo: rotaie | titolo: Fra le sbarre
Fra la grata e la parete c’è appena spazio per passare di fianco. L’ultimo colpo batte sul ferro con tanta forza che la polvere cade dalla volta.
Dall’altra parte i minatori restano schierati lungo la rotaia. Quello col gomito rattoppato tiene il piccone sollevato. Un compagno gli dà di gomito e indica il quadrante in fondo alla galleria.
Dal buio della vena qualcuno chiama il numero ventisei. Il minatore con la toppa si volta, solleva il piccone e ricomincia a lavorare.
[se presente.pizzik & protagonista!=pizzik] Pizzik: «Ventisei, eh? Se mi viene dietro provo a chiamarlo anch’io.»
Io: «Da questa parte c’è una manovella. Se blocco la grata li tengo lontani, ma per uscire dall’ufficio servirà un’altra strada.»
? [eco] Metto un cuneo sotto la grata perché possa passare chi viene dall’ufficio. -> pg_vena {pg_morti=lavoro}
? [colore] Tengo la grata chiusa finché non sappiamo come fermarli. -> pg_vena
  La manovella si incastra sotto il binario. Un segno di gesso bianco sul muro indica il punto dove ritrovarla.
```

#### `pg_corsa` — Più veloci del carro

*capitolo3/02-binari.txt, riga 205.* Si arriva da: `pg_allarme`, `pg_turnisti`. Porta a: `pg_vena`.

```text
== pg_corsa | luogo: rotaie | titolo: Più veloci del carro
Il carro imbocca la discesa. Fra un passo e l’altro si distingue ancora il cigolio della ruota, poi le ruote prendono velocità e il cigolio si trasforma in un sibilo continuo.
Io: «Lo scambio è dopo il pilastro! Non faccio in tempo a raggiungere la leva!» 
Il vagone sfiora il pilastro. Sul fondo balla una pagnotta, accanto a una vecchia giacca posata sulla panca. Dietro, in piedi sui respingenti, un minatore si tiene aggrappato al bordo con tutte e due le mani.
[se presente.hilde] Hilde: «Abbassa la testa!»
Una traversa bassa gli porta via il casco. Il vagone sparisce dietro la curva col minatore ancora aggrappato al bordo e il casco rotola fino allo scambio. Nella galleria torna il silenzio.
! pg_olio-1
? [colore] Guardo dentro il casco prima di appenderlo alla parete. -> pg_vena
  Sulla fodera c’è un nome. Lauro. Dalla parte di fuori qualcuno ha inchiodato sopra il nome una targhetta col numero ventisei.
? [eco] Rimetto lo scambio sulla posizione di partenza. Se tornerà un altro carro lo sentiremo da qui. -> pg_vena {pg_corda=1}
  Il cordame appeso al pilastro basta a bloccare la leva e ne avanza ancora una matassa.
```

### capitolo3/03-sale.txt

#### `pg_vena` — La persona che ti manca

*capitolo3/03-sale.txt, riga 1.* Si arriva da: `pg_binari`, `pg_riparo`, `pg_corsa`, `pg_cappello`, `pg_cambio`. Porta a: `pg_distante`, `pg_palmo`, `pg_peso`.

```text
== pg_vena | luogo: vena | titolo: La persona che ti manca
Oltre i binari la galleria si allarga in una sala così alta che la luce della lanterna si perde prima di raggiungere la volta. Sulle pareti, invece, ogni tremolio della fiamma accende migliaia di punti luminosi.
Io: «Pensavo fosse vetro nero. Qui dove si è staccata una scheggia si vede che dentro è sale bianco.»
La vena di sale corre da un capo all’altro della sala, alta quanto una persona. Da dietro la parete si avvicina un rumore di passi.
[se protagonista=sera & !proprio] Io (tra sé): «Ancora un passo e si fermerà sul piede sinistro, come faceva sempre prima di entrare in camera. Era il tempo che avevo per nascondere il libro sotto il letto.»
[se protagonista=fenwald & !proprio] Io (tra sé): «Due colpi di bastone a ogni passo. Quante sere ho aspettato di sentirli fuori dalla biblioteca, quando ancora non mi lasciavano la chiave.»
[se protagonista=pizzik & !proprio] Io (tra sé): «Mi sembra di avere di nuovo le ginocchia sbucciate e il naso all’altezza della tasca del suo grembiule. C’era sempre qualcosa per me, in quella tasca.»
[se protagonista=kaelos & !proprio] Io (tra sé): «Sento perfino la sabbia scricchiolare sotto quei passi. Li ho sentiti l’ultima volta prima di attraversare le dune. Al ritorno c’erano soltanto i miei.»
[se proprio] [adatta] Io (tra sé): «Avevo quasi dimenticato il rumore dei suoi passi davanti a casa.»
Dietro il sale si ferma una figura. Solleva una mano e appoggia il palmo alla parete. In quel punto il sale è sottile quanto la lama di un coltello.
// ↓ aggiunta (agganci.txt, riga 967)
[se credente & divinita=g_ade] Io (tra sé): «Ade, il sale sotto la collina è tuo. Se anche chi ci sta dietro è fra i tuoi morti, vorrei saperlo prima di toccare la parete.»
// ↑ fine aggiunta
? [colore] Mi allontano senza darle le spalle. Voglio vedere se segue me o il lume. -> pg_distante
? [bivio] [prova sag 12] Metto la mano nuda sulla parete. Rischio di sentire la sua voce fino al prossimo riposo. -> pg_palmo / pg_peso
? [colore] [se pg_guanto=1] Appoggio la mano al sale tenendo il guanto. -> pg_distante
? [colore] [se presente.kaelos & protagonista!=kaelos] «Anche lei vede qualcuno?» -> resta
  [se presente.kaelos & protagonista!=kaelos] Kaelos: «Sì. Mi ha appena chiesto il permesso di entrare. La persona che conosco io non ha mai bussato in vita sua.»
// ↓ aggiunta (agganci.txt, riga 72)
~ salvezza sag
// ↑ fine aggiunta
```

#### `pg_distante` — L’altra mano

*capitolo3/03-sale.txt, riga 17.* Si arriva da: `pg_vena`. Porta a: `pg_domanda`, `pg_bivio`.

```text
== pg_distante | luogo: vena | titolo: L’altra mano
Io (tra sé): «Ho fatto un passo verso il pozzo e l’ha fatto anche lei. Se muovo soltanto la lanterna, invece…»
La figura si piega verso la luce, esita e torna al punto di partenza.
Io (tra sé): «Adesso provo con la mano. Tengo il pollice chiuso nel pugno. Vediamo se se ne accorge.»
Dall’altra parte del sale la mano si alza con tutte le dita aperte.
[se presente.sera & protagonista!=sera] Sera: «Continuo a pensare che se mi allontano si troverà sola al buio.»
[se presente.fenwald & protagonista!=fenwald] Fenwald: «Mi è venuta in mente una domanda che potrei fare per capire se è davvero… No. Credo che mi terrei il dubbio.»
Una goccia cade dalla volta e scivola sulla parete. Per un istante il viso dietro il sale si dissolve. Quando ricompare è molto più vicino e gli occhi sono alla stessa altezza della fiamma.
! pg_sussurro=sentito
? [colore] «Mi dispiace. Devo andare a cercare delle persone che aspettano.» -> pg_domanda
? [eco] [animo bene] Lascio una piccola luce in una nicchia perché l’ombra non debba seguirmi. -> pg_bivio {pg_olio-1}
  L’ombra si siede con la schiena al muro, il lume vicino alle ginocchia. Dal fondo del cunicolo se ne distingue ancora il profilo.
? [colore] Vado via senza parlare. -> pg_bivio
```

#### `pg_palmo` — Il punto caldo

*capitolo3/03-sale.txt, riga 31.* Si arriva da: `pg_vena`. Porta a: `pg_domanda`, `pg_bivio`.

```text
== pg_palmo | luogo: vena | titolo: Il punto caldo
Io (tra sé): «È gelido. Solo qui in mezzo al palmo sento caldo, come quando tocco la fronte a qualcuno che ha la febbre.»
Dal centro della mano parte una crepa sottile. Arrivata al mignolo gira intorno al dito e il sale si apre quel tanto che basta perché un altro mignolo si agganci al primo.
Voce: «Mi dai una mano? Ho messo il piede in un buco.»
Io (tra sé): «Anche quella punta di stizza nella voce, come se fosse già la seconda volta che mi chiama. Aspetta… dove finisce il braccio?»
Oltre il polso, dentro il sale, si vede la galleria intera dall’alto. Fra la lanterna e la vena c’è una schiena curva, con la testa vicinissima alla pietra.
Io (tra sé): «Quella è la mia schiena. E oltre la curva, per terra, c’è il casco di un minatore.»
! pg_sussurro=sentito
? [colore] «Non ti vedo bene. Dove sei?» -> pg_domanda
? [colore] Ritiro il dito, anche se per un momento fa male. -> pg_bivio
  La presa si scioglie. Una scaglia nera rimasta sotto l’unghia cade al primo contatto col calore della fiamma.
? [eco] [animo bene] «Mi dispiace.» Poso la lanterna a terra e mostro alla voce il sentiero che conduce all’uscita. -> pg_domanda {pg_fiducia+1}
```

#### `pg_peso` — La prima volta che ti ha chiamato

*capitolo3/03-sale.txt, riga 44.* Si arriva da: `pg_vena`. Porta a: `pg_domanda`, `pg_bivio`.

```text
== pg_peso | luogo: vena | titolo: La prima volta che ti ha chiamato
La roccia si apre su un corridoio di casa. Nel muro, vicino allo stipite, c’è un solco all’altezza dello schienale di una sedia troppo larga per passare dalla porta.
Io (tra sé): «Se allungo la mano riesco a toccarlo.»
Voce: «Sei qui, allora. Perché non mi hai risposto?»
Io (tra sé): «Ho la faccia bagnata. Mi cola l’acqua in bocca e ha un sapore che non sentivo da anni. Cosa mangiavamo a casa che sapeva così?»
[se presente.hilde] Hilde: «Ehi. Guarda dove hai messo le mani. Con calma. Adesso le tiriamo via.»
[se presente.renzo] Renzo afferra la cintura con entrambe le mani, appoggia un piede contro il muro e tira con tutto il suo peso.
[se !presente.hilde & !presente.renzo] {nome} ritira le mani dal sale con uno strattone.
[se presente.hilde & !presente.renzo] Hilde afferra {nome} per un braccio e tira finché le mani si staccano dalla parete.
Con uno schianto il corridoio si piega a metà. Per terra, fra le schegge di sale, la lanterna rotola su un fianco e la volta della miniera torna visibile nel vetro.
Io (tra sé): «La sento ancora, qui all’orecchio. Ogni volta che provo a concentrarmi ricomincia a parlare. Devo trovare un posto dove dormire.»
! pg_sussurro=peso
? [colore] «Dimmi solo se sei qui da molto.» -> pg_domanda
? [eco] [se (presente.hilde | presente.renzo | presente.sera & protagonista!=sera | presente.fenwald & protagonista!=fenwald | presente.pizzik & protagonista!=pizzik | presente.kaelos & protagonista!=kaelos)] Chiedo a chi mi è vicino di continuare a parlarmi finché non saremo dall’altra parte della sala. -> pg_bivio {pg_fiducia+1}
  Sulla scala la voce conta i gradini uno per uno. All’ultimo si sente due volte lo stesso numero.
  Io (tra sé): «Stavo contando anch’io.»
? [colore] Mi rialzo tenendo lo sguardo fisso sulla luce della lampada. -> pg_bivio
// ↓ aggiunta (agganci.txt, riga 75)
! peso sag
// ↑ fine aggiunta
```

#### `pg_domanda` — Il nome che manca

*capitolo3/03-sale.txt, riga 62.* Si arriva da: `pg_peso`, `pg_palmo`, `pg_distante`. Porta a: `pg_nomevero`, `pg_falso`, `pg_bivio`.

```text
== pg_domanda | luogo: vena | titolo: Il nome che manca
Voce: «Ti ricordi quando abbiamo nascosto la moneta sotto il mattone? Per non spenderla tutta insieme.»
[se !proprio] Io (tra sé): «Il mattone lo ricordo bene. Bisognava sollevarlo da sinistra. Ma di soldi non ne avevamo. Ci avevamo nascosto un bottone.»
[se proprio] Io (tra sé): «Per un attimo ho visto perfino il colore del mattone. A casa mia un pavimento così non c’è mai stato.»
[se !proprio] Io: «Che cosa abbiamo comprato con quei soldi?»
[se proprio] Io: «Quale mattone?»
Dal fondo della parete arriva un raschiare di unghie. L’ombra passa una mano davanti al viso.
Voce: «Ti vedo poco. Mi dici come ti chiami?»
[se protagonista=kaelos] Io (tra sé): «Il Creditore faceva la stessa pausa prima dell’ultima parola. È tanto che non lo sento.»
[se protagonista=pizzik] Io (tra sé): «Ogni volta che do a qualcuno il mio nome vero, prima o poi me lo ritrovo alla porta coi conti da pagare.»
[se ha.sp_chiave] Io (tra sé): «La chiave insiste per andare dalla parte opposta. Ancora un po’ e il dente mi buca la tasca.»
? [colore] [se !proprio] «Era un bottone.» -> resta
  Voce: «Sì. Quello grande. Non lo volevi mai lasciare lì.»
  Io (tra sé): «Era così piccolo che per trovarlo fra le crepe avevamo dovuto accendere una candela.»
? [svolta] «Mi chiamo {nome}. Mi riconosci adesso?» -> pg_nomevero {nome_sale=1}
? [colore] «Chiamami come mi chiamavi a casa.» Aspetto che sia la voce a trovare il nome. -> pg_falso
? [colore] Me ne vado senza rispondere. -> pg_bivio
```

#### `pg_nomevero` — Un’eco in più

*capitolo3/03-sale.txt, riga 80.* Si arriva da: `pg_domanda`. Porta a: `pg_bivio`.

```text
== pg_nomevero | luogo: vena | titolo: Un’eco in più
La prima volta il nome torna indietro nello stesso tono in cui è stato pronunciato. La seconda è una domanda. Alla terza, da un cunicolo molto più in basso, una voce sconosciuta prova a ripeterlo.
Nel pavimento si illumina una vena sottile. Corre verso la porta dell’ufficio, la supera, si infila nella giuntura fra due lastre e raggiunge in fondo alla sala un enorme cilindro di ferro.
[se presente.kaelos & protagonista!=kaelos] Kaelos: «Se le rispondono ancora, mi permetta di parlare al posto suo. Ho una certa esperienza con le richieste che seguono.»
[se presente.pizzik & protagonista!=pizzik] Pizzik: «Per la prossima volta, io ne conosco un paio che non usa più nessuno. Di nomi, dico. Uno l’ho tenuto per sei anni.»
Io: «Sulla parete è rimasto il segno delle mie dita. La luce parte da lì e arriva fino a quel foro sopra il cilindro. Ogni volta che si accende cade una goccia di sale nero.»
! pg_ferro=1
? [colore] Studio il cilindro e tengo il conto dei battiti fra due gocce. -> pg_bivio
  Sono sette. All’ottavo la luce si spegne e da un tubo sotto il pavimento sale una boccata d’aria.
? [colore] Chiamo a mia volta per capire quanta strada fa l’eco. -> pg_bivio
  Da dietro una porta chiusa un uomo chiede per favore di smetterla. «Qualcuno qui cerca di dormire.»
```

#### `pg_falso` — Un nome provato a caso

*capitolo3/03-sale.txt, riga 92.* Si arriva da: `pg_domanda`. Porta a: `pg_bivio`.

```text
== pg_falso | luogo: vena | titolo: Un nome provato a caso
Voce: «{Piccolo|Piccola|Anima mia}.»
Dietro il sale la figura inclina la testa e resta in ascolto.
Voce: «Tesoro?»
Io (tra sé): «Ancora un po’ e mi offrirà una sedia. Faceva così quando arrivava un ospite e non si ricordava come si chiamava.»
La voce comincia a provare un nome dietro l’altro. Al dodicesimo un pugno batte contro la porta in fondo alla sala.
Dino: «Basta chiamarmi! La chiave ce l’avete voi, dalla vostra parte!»
La voce si spegne per un istante. Poi imita alla perfezione il rumore dei pugni di Dino contro il muro.
[se presente.fenwald & protagonista!=fenwald] Fenwald: «Copia anche il rumore della manica sul legno. Se la sentissimo un’altra volta non sono affatto sicuro che saprei distinguerla.»
? [colore] «Dino, dimmi qualcosa che non hai ancora detto.» -> resta
  Dino: «Il formaggio è finito ieri sera e Ugo è convinto che l’abbia preso io. Ora che lo sai lo puoi dire anche a lui.»
? [eco] Chiedo a Dino di bussare soltanto in risposta ai nostri colpi. -> pg_bivio {pg_segnale=risposta}
? [colore] Mi allontano dalla vena prima che la voce ritenti con un altro nome. -> pg_bivio
```

#### `pg_bivio` — Una porta e un fiume

*capitolo3/03-sale.txt, riga 106.* Si arriva da: `pg_peso`, `pg_domanda`, `pg_falso`, `pg_nomevero`, `pg_palmo`, `pg_distante`. Porta a: `pg_uscio`, `pg_sponda`.

```text
== pg_bivio | luogo: rotaie | titolo: Una porta e un fiume
All’uscita della sala il fragore del Verno copre ogni altro rumore. Sotto una griglia di ferro il fiume è così limpido che si distinguono i sassi color miele sul fondo. Pochi passi più avanti una colata nera scende da una fenditura nella roccia e li nasconde alla vista.
[se pg_sussurro=peso] Io (tra sé): «Continuo a sentire quella voce fra uno scroscio e l’altro. Se tengo gli occhi sul punto in cui l’acqua si sporca, riesco a seguirne il corso.»
[se pg_segnale=risposta] A sinistra, dal foro di una porta, spunta una mano che batte sul legno il ritmo dei sette colpi. Poi il pollice si alza in segno di saluto.
[se pg_segnale!=risposta] Da una porta a sinistra arriva una discussione animata su chi debba avere l’ultimo pezzo di crosta.
Io: «Ecco da dove viene il fango. Ogni volta che la ruota a destra della passerella avanza di un dente, da quei tubi scende un’altra secchiata di fango. Se si ferma la ruota, forse si ferma anche lo scarico.»
[se presente.hilde] Hilde: «Lo voglio fermo. E voglio sapere chi c’è dietro quella porta. Da sola non riesco a fare tutt’e due le cose.»
[se presente.renzo] Renzo: «Se là dentro c’è gente, prima di aprire voglio sapere dove li portiamo.»
? [bivio] Vado subito all’ufficio. I sette avranno diritto di dire la loro prima che tocchiamo l’impianto. -> pg_uscio {pg_ordine=uomini}
? [bivio] Vado alla passerella. Voglio vedere se posso rallentare lo scarico prima di far muovere i minatori. -> pg_sponda {pg_ordine=acqua}
? [colore] Esamino la griglia sopra il fiume. -> resta
  La griglia è lucida per il passaggio degli stivali. Sotto ce n’è un’altra molto più vecchia, con gli incastri rivolti verso l’alto.
  Io (tra sé): «Da che parte volevano impedire il passaggio? Dalla galleria o dal fiume?»
```

#### `pg_sponda` — Il primo attraversamento

*capitolo3/03-sale.txt, riga 120.* Si arriva da: `pg_bivio`. Porta a: `pg_bacino`, `pg_spruzzo`, `pg_uscio`.

```text
== pg_sponda | luogo: paratoia | titolo: Il primo attraversamento
Al primo passo sulla passerella qualcosa di grosso si solleva da dietro la ruota. La luce della lanterna si riflette nella visiera abbassata di un elmo. Sotto l’elmo c’è un’armatura incrostata di sale, tanto alta da nascondere la ruota per metà.
Io (tra sé): «Da qui vedo attraverso le maglie sotto la gola. È vuota. Eppure quella spada la tiene ben ferma.»
[se pg_ferro=1] Io: «Ecco la riga gialla. La punta del piede si è fermata proprio sulla vernice.»
[se pg_ferro=0] A metà della passerella una riga di vernice gialla attraversa le assi. L’armatura si ferma con la punta del piede sul segno, senza abbassare la spada.
A destra, appena fuori dalla portata della lama, pende una catena collegata a una paletta di ferro larga quanto un badile.
Io (tra sé): «Se tiro la catena, la paletta si sposta sotto il getto. Posso deviare parte del fango in quel bacino vuoto.»
? [colore] Le lancio un sassolino oltre la riga per vedere se lo segue. -> resta
  L’elmo segue il sasso nella caduta. Il resto dell’armatura rimane immobile. Basta invece mezzo passo verso la riga perché il guanto di ferro si stringa sull’elsa.
? [bivio] [prova atletica 13] Tiro la catena restando con entrambi i piedi dietro la riga. -> pg_bacino / pg_spruzzo
? [bivio] [se presente.hilde] [prova atletica 13 di hilde] «Hilde, la catena è tua. Tienila tesa finché non ti dico di mollare.» -> pg_bacino / pg_spruzzo
? [colore] [se pg_corda=1] Faccio un paranco con la corda e la ruota della ringhiera. -> pg_bacino
? [colore] Segno la posizione della riga e torno dai minatori prima che mi tagli la strada. -> pg_uscio {pg_ferro=1}
```

#### `pg_bacino` — Il bacino di decantazione

*capitolo3/03-sale.txt, riga 134.* Si arriva da: `pg_sponda`. Porta a: `pg_uscio`.

```text
== pg_bacino | luogo: paratoia | titolo: Il bacino di decantazione
La paletta si sposta di pochi centimetri, poi il peso dell’acqua fa il resto. Un fiotto nero sale ad arco sopra la ringhiera e ricade nel bacino vuoto.
Sotto la passerella l’acqua si schiarisce quasi subito. Sul fondo, incastrata fra i sassi, c’è una trota col ventre argentato.
Io: «Credevo fosse morta, invece muove ancora le pinne!»
Con uno scatto di coda la trota risale la corrente e sparisce sotto la roccia.
[se presente.hilde] Hilde: «Se me lo raccontano all’ospizio non ci credo. Raccogli un po’ d’acqua. Voglio vedere quanto dura.»
Al terzo giro della ruota un filo di fango torna a passare sopra il bordo. Il bacino si riempirà fra poco. Per chiudere per bene la conduttura serve abbassare la paratoia oltre la riga gialla.
L’armatura è ancora lì. Adesso però ha il ginocchio destro incastrato fra la paletta e il bordo del bacino.
! pg_ferro=1, pg_guardia=esca
? [colore] Lascio la catena legata al parapetto e corro a cercare i sette. -> pg_uscio
? [eco] Raccolgo un po’ di fango dal bacino per farlo vedere a chi lavora qui. -> pg_uscio {+pg_saggio}
  Io: «Guarda come si comporta questa polvere quando agito la fiala. Una parte resta sospesa e poi sale verso il tappo.»
```

#### `pg_spruzzo` — Il contraccolpo

*capitolo3/03-sale.txt, riga 147.* Si arriva da: `pg_sponda`. Porta a: `pg_uscio`.

```text
== pg_spruzzo | luogo: paratoia | titolo: Il contraccolpo
Al primo strattone la catena scivola fra le maglie della guida. La paletta torna indietro come un remo lasciato andare nella corrente e solleva un’ondata di fango nero sopra il parapetto.
Io: «Non vedo niente. Dov’è la ringhiera? Questa è…»
Fra il fango spuntano le dita di un guanto di ferro, chiuse sulla manica della giacca.
L’armatura punta un piede contro il bordo del bacino e tiene l’altro sulla riga. Il braccio si tende finché le maglie del gomito si separano. Dentro scorre soltanto acqua.
[se presente.sera & protagonista!=sera] Sera: «Si tolga la giacca. Piano, che la tengo io.»
Io (tra sé): «Se stringo il gomito contro le costole riesco a sfilare il braccio.»
Per un istante il guanto resta chiuso sul tessuto. Poi la giacca cade sulle assi e l’armatura si ritira oltre il segno.
! pg_ferro=1, pg_olio-1
? [colore] Raccolgo la giacca e torno alla porta dell’ufficio. -> pg_uscio
? [eco] Raschio una parte del fango in una fiala vuota. Se è lo stesso che arriva a Brel, voglio averne la prova. -> pg_uscio {+pg_saggio}
```

#### `pg_uscio` — La chiave sul chiodo

*capitolo3/03-sale.txt, riga 159.* Si arriva da: `pg_bivio`, `pg_sponda`, `pg_spruzzo`, `pg_bacino`. Porta a: `pg_dentro`, `pg_interno`, `pg_filo`.

```text
== pg_uscio | luogo: ufficio | titolo: La chiave sul chiodo
La porta dell’ufficio è di legno verniciato di verde. Una targhetta avverte che per chiedere il pagamento bisogna prima prendere il numero. I numeri sono appesi per ordine a una fila di ganci.
Nello spioncino si affollano due occhi, poi altri due un po’ più in basso.
Ugo: «Se è per la paga, noi abbiamo già preso il numero.»
Dino: «La chiave è sul chiodo.»
Ugo: «Aspetta che ci dicano chi sono.»
Dino: «Chiunque siano, la chiave è sul chiodo.»
Il dito di Dino spunta dallo spioncino e indica la parete di fronte. A due passi dalla porta è appesa una chiave con un nastro rosso legato a fiocco.
[se pg_segnale=risposta] Berto: «La luce! Voi due, per favore, datemi il posto.»
[se ha.pg_lampada] Per un istante il sette della lanterna si riflette in un occhio grigio, vicinissimo al legno.
? [colore] «Che numero avete preso?» -> resta
  Ugo: «Il primo. Per essere sicuri abbiamo preso anche i sei dopo. Ti dispiace se li teniamo? Ho quasi finito un gioco per mia nipote.»
? [colore] Prendo la chiave dal chiodo e apro. -> pg_dentro
? [eco] «La aprite voi. Quando siete pronti.» Passo la chiave attraverso lo spioncino. -> pg_interno {pg_fiducia+1}
? [bivio] [se classe=ladro | ha.sp_arnesi] Prima di girare la chiave controllo se la serratura muove qualche altra cosa. -> pg_filo
? [colore] [se ha.sp_chiave] Confronto la chiave della Murena con quella del sorvegliante. -> resta
  La chiave di bronzo si ritrae dalla serratura con tanta decisione che finisce in fondo alla manica. Dallo spioncino Dino segue il movimento con vivo interesse.
```

#### `pg_interno` — Un giro e mezzo

*capitolo3/03-sale.txt, riga 177.* Si arriva da: `pg_uscio`. Porta a: `pg_filo`, `pg_dentro`.

```text
== pg_interno | luogo: ufficio | titolo: Un giro e mezzo
Dall’interno la chiave urta contro la toppa. Al primo tentativo di girarla si leva un coro di consigli che si contraddicono a vicenda.
Berto: «Mettiti da questa parte. No, l’altra. Lascia fare a lui che ci vede.»
Ugo: «Io una volta ho avuto una serratura come questa. La sera bisognava tirare la porta verso di sé.»
Io: «Volete che spinga?»
Sette voci insieme chiedono di aspettare.
Lo spioncino si chiude. Dall’altra parte spostano una scrivania e qualcosa di molto più pesante. Un giro e mezzo di chiave. La porta si apre di un dito e rimane lì.
Dino: «Adesso puoi spingere. Piano, che ho ancora il piede dietro la porta.»
Appena il battente si muove, da sotto la porta spunta un filo teso fino a un rocchetto fissato al muro.
Io: «Fermi, che di filo ne è rimasto appena un giro!»
? [colore] «Fermi. Dal vostro lato vedete dove va a finire questo?» -> pg_filo
? [eco] Blocco il filo contro il telaio e aspetto che tutti abbiano tolto i piedi. -> pg_dentro {pg_corda=1, pg_filo_sciolto=1}
  Io (tra sé): «È una fune d’allarme. Se la fermo fra le assi prima che la porta si apra del tutto, il campanello non suona.»
```

#### `pg_filo` — Il campanello di servizio

*capitolo3/03-sale.txt, riga 191.* Si arriva da: `pg_uscio`, `pg_interno`. Porta a: `pg_dentro`, `pg_esca`.

```text
== pg_filo | luogo: ufficio | titolo: Il campanello di servizio
La cordicella corre lungo il telaio, sale dietro la targhetta del sorvegliante e sparisce in un tubo di rame che attraversa la parete. Dove passa attorno al primo chiodo qualcuno ha strofinato una noce di grasso. Non può essere lì da molto.
Io: «Silenzio un momento. Se appoggio l’orecchio al tubo sento un passo pesante in fondo alla galleria.»
[se pg_ferro=1] Io: «Sembra il rumore di un’armatura. Il filo deve arrivare fino alla passerella.»
[se pg_ferro=0] Al secondo passo si sente il cigolio di una corazza che si piega. Nel tubo non arriva traccia di respiro.
Dino: «L’ultima volta che ha suonato quello lì il sorvegliante ha preso il cappello e si è messo a correre. Il cappotto è ancora qui.»
[se presente.pizzik & protagonista!=pizzik] Pizzik: «Se lo stacchiamo e ce lo portiamo dietro possiamo chiamare il servizio dove ci pare. Io lo farei.»
! pg_ferro=1
? [eco] Sfilo la fune dal rocchetto senza farla suonare. -> pg_dentro {pg_corda=1, pg_filo_sciolto=1}
? [bivio] [prova rapidita 12] Collego la corda alla porta del magazzino di fianco. Quando serve potrò distrarre la guardia. -> pg_esca / pg_dentro
? [colore] Lascio il meccanismo com’è e avverto di tenere aperto solo lo stretto necessario. -> pg_dentro
```

#### `pg_esca` — La porta sbagliata

*capitolo3/03-sale.txt, riga 203.* Si arriva da: `pg_filo`. Porta a: `pg_dentro`.

```text
== pg_esca | luogo: ufficio | titolo: La porta sbagliata
Dopo due giri di filo intorno alla maniglia del magazzino basta un breve strappo per far tintinnare il campanello in fondo al tubo. Dal lato della passerella risponde un passo pesante.
Al secondo strappo, più deciso, dall’ombra emerge un’armatura vuota con la spada in mano. Si dirige verso il magazzino e si ferma di colpo davanti alla striscia di vernice gialla.
Fa un passo a destra, uno a sinistra e riprova da capo. Ha ricevuto un ordine che non può eseguire.
Dino: «Lo fai di nuovo?»
Io: «Perché?»
Dino: «Perché da qui non vedo niente. Ho il mento di Ugo dentro un orecchio.»
Ugo: «Scusa.»
La porta dell’ufficio si apre quanto basta per far uscire due teste sovrapposte. Restano lì entrambe a guardare la guardia andare avanti e indietro sul bordo della riga.
! pg_guardia=esca
? [colore] «Quanto ci mette a stancarsi?» -> pg_dentro
  Ugo: «Ti piacerebbe. Io ci ho fatto un turno di dodici ore accanto. L’unico che si è seduto sono stato io.»
? [colore] «Adesso vorrei vederli anch’io, gli altri cinque.» -> pg_dentro
  Le due teste si ritirano insieme. Dopo un lieve tonfo e qualche protesta il passaggio si libera.
```

#### `pg_dentro` — Alla fine dell’olio

*capitolo3/03-sale.txt, riga 218.* Si arriva da: `pg_uscio`, `pg_filo`, `pg_esca`, `pg_interno`. Porta a: `pg_tavolo`, `pg_finestrino`.

```text
== pg_dentro | luogo: ufficio | titolo: Alla fine dell’olio
Appena si apre il battente un uomo con la camicia abbottonata storta prende la lampada con tutte e due le mani. Gira il vetro finché la crepa a forma di sette non si trova davanti alla fiamma.
Berto: «È sceso fino al nodo rosso?»
[se pg_olio_finito=1] Io: «Anche un po’ sotto. Nella mi ha dato tutto l’olio che poteva.»
[se pg_olio_finito=0] Io: «Non ancora. Quanto ne abbiamo?»
Berto riempie la lanterna col vetro a forma di sette e accende anche la lampada del sorvegliante.
Berto: «Adesso quanto ne vuoi. Quello teneva l’olio buono nell’armadio insieme alle scarpe di ricambio.»
Si volta per mostrarla agli altri, poi si ferma davanti all’armadio aperto. Ha ancora la mano sulla maniglia.
Berto: «E Nella? Sta bene?»
Io: «Sta bene. Mi ha chiesto di portarti la lampada. Era sicura che appena vedevi il sette le saresti andato incontro.»
Berto appoggia la fronte contro l’anta. Per un po’ gli altri si occupano di raccogliere le proprie cose facendo molta attenzione a non urtarlo.
[se presente.hilde] Hilde: «Uno per volta da me. Chi ha bevuto l’acqua della riserva si siede da questa parte.»
[se visto.pg_filo & !visto.pg_esca & pg_filo_sciolto=0] Dal tubo del campanello arriva un colpo sordo. Dino blocca il filo con il tacco prima che la guardia si avvicini ancora.
! pg_olio_finito=0
[se pg_olio=0] ! pg_olio_finito=1
! pg_olio=2
! pg_minatori=liberi
? [colore] Guardo bene in faccia ognuno dei sette prima di fare altre domande. -> pg_tavolo
? [colore] «Berto, mi fai vedere dov’è il posto migliore per mandarle un segnale?» -> pg_finestrino
? [eco] «Prima accendiamo tutte le lampade. Mi aiuta chi se la sente.» -> pg_tavolo {pg_fiducia+1}
  Ugo le dispone sul tavolo una per ogni posto, compreso quello di chi è venuto ad aprire.
```

### capitolo3/04-ufficio.txt

#### `pg_finestrino` — Il lume nella collina

*capitolo3/04-ufficio.txt, riga 1.* Si arriva da: `pg_dentro`, `pg_tavolo`. Porta a: `pg_tavolo`.

```text
== pg_finestrino | luogo: ufficio | titolo: Il lume nella collina
In fondo all’ufficio Berto trascina lo sgabello del sorvegliante davanti a una cassettiera. Sale col piede sinistro, badando a non appoggiare il destro, ed estrae l’ultimo cassetto in alto. Nel vano rimasto libero luccica l’imboccatura di un tubo d’ottone.
Berto: «Sali tu, adesso. Guarda dentro, dalla parte della lente.»
Io: «C’è una casa sottosopra. E quella bambina che sembra appesa al soffitto…»
Berto: «La riconosci?»
Io: «È Nella! Sta salutando con tutte e due le braccia.»
Berto: «Saluta così ogni volta che guarda verso la miniera. Il tubo l’abbiamo trovato ieri. Per risponderle ci voleva una lampada che riconoscesse. Lei non sa ancora che la vedo.»
Sul fianco del cassetto ci sono le istruzioni per trasmettere il peso dei carichi alla stazione di valle. Per ogni cifra un disegno mostra quante volte coprire la luce con la mano. Subito dopo il nove comincia l’alfabeto.
[se presente.fenwald & protagonista!=fenwald] Fenwald: «Mi scusi, mi lasci dare un’occhiata. Mi pare di ricordare il codice della Torre. La esse si fa con una pausa nel mezzo, a meno che non sia una cifra.»
? [colore] Passo la lampada a Berto. «Falle vedere il sette. Riconoscerà la crepa anche da lì.» -> pg_tavolo
  Nella abbassa le braccia e sparisce dalla finestra. Quando torna, alle sue spalle si affollano i vicini di tutta la strada.
  Berto restituisce la lanterna a {nome}. «Tienila ancora tu, finché siamo fuori.»
? [eco] Trasmetto la parola «aperto» e aspetto che Nella risponda con la luce. -> pg_tavolo {pg_segnale=risposta, pg_fiducia+1}
  Berto ripete a voce alta le lettere che arrivano da valle. Alle ultime due comincia a ridere.
  Berto: «Ha scritto “Avevo capito. Scendi”.»
```

#### `pg_tavolo` — Le cose del sorvegliante

*capitolo3/04-ufficio.txt, riga 17.* Si arriva da: `pg_dentro`, `pg_finestrino`, `pg_scatto`, `pg_buste`, `pg_fogli`, `pg_allieva`, `pg_rovescio`, `pg_dino`, `pg_anticipo`, `pg_acqua`, `pg_tosse`, `pg_residuo`. Porta a: `pg_finestrino`, `pg_acqua`, `pg_dino`, `pg_fogli`, `pg_scrigno`, `pg_firme`.

```text
== pg_tavolo | luogo: ufficio | titolo: Le cose del sorvegliante
[se !visto.pg_tavolo] Nell’ufficio del sorvegliante i sette minatori hanno fatto posto ai pagliericci sopra le cataste di documenti. Hanno lasciato libero il tavolo della paga, dove qualcuno ha inciso col coltello un campo da gioco. Accanto alla cassaforte, sopra una pila di circolari, rimane mezzo secchio d’acqua pulita.
// ↓ aggiunta (agganci.txt, riga 368)
[se protagonista=fede_buona & !visto.pg_tavolo] Io (tra sé): «Berto mi ricorda Lino quando dice che ce la fa a camminare. Prima di credergli voglio vederlo arrivare alla porta.»
[se protagonista=fede_neutra & !visto.pg_tavolo] Io (tra sé): «Qui basta scambiarsi il casco per portare il numero di un altro. A Calcoporto ne ho tre incisi sul retro della cera.»
[se protagonista=fede_malvagia & !visto.pg_tavolo] Io (tra sé): «Quassù metto il bicchiere contro la parete e sento solo chi sta nella stanza. Nella vena avrei risposto a una persona che non c’era.»
// ↑ fine aggiunta
[se !visto.pg_tavolo] Ugo raccoglie i tappi che servono da pedine e li mette via in un sacchetto, separando i bianchi dai rossi.
[se !visto.pg_tavolo] Ugo: «Questa non è finita. Chi passa da casa mia domenica venga prima di pranzo che la finiamo.»
// ↓ aggiunta (agganci.txt, riga 268)
[se !visto.pg_tavolo] Ugo sfila dal martello un cordoncino. «Mio padre lo legava al manico per chiedere a Moradin che il ferro non si staccasse. Stasera lo metto intorno alle carte. Devono arrivare in paese tutte insieme.»
// ↑ fine aggiunta
[se visto.pg_tavolo] Sul tavolo sgombro ora c’è posto per aprire un registro intero. Dino fa la guardia nel corridoio e a ogni passaggio dà un’occhiata dentro dallo spioncino.
[se pg_ordine=acqua & pg_guardia=esca] Berto: «Appoggia due dita sul tubo sotto il finestrino. Senti come vibra? L’armatura si muove ancora.»
[se pg_ordine=uomini] La colata di fango, dal lato della passerella, batte a intervalli sempre più brevi. A ogni colpo uno dei sette alza la testa.
? [colore] [se !visto.pg_finestrino] «Possiamo far sapere a qualcuno che siete vivi?» -> pg_finestrino
? [eco] [se !visto.pg_acqua] «Berto, da quanto tempo hai questa tosse?» -> pg_acqua
? [eco] [se !visto.pg_dino] Aiuto Dino a ripiegare la giacca che non entra in nessuna sacca. -> pg_dino
? [colore] [se !visto.pg_fogli] Sollevo il materasso delle carte e cerco i nomi del turno. -> pg_fogli
? [bivio] [se !visto.pg_scrigno] Provo ad aprire la cassaforte mentre si preparano a uscire. -> pg_scrigno
? [colore] Chiedo a Ugo di avvolgere tutti i documenti nel telo e portarmeli all’uscita. -> pg_firme
// ↓ aggiunta (agganci.txt, riga 759)
? [eco] [se !fe_cappello] [animo caos] Passo il cappello per eleggere chi parla a nome dei sette senza badare all’anzianità. -> resta {fe_cappello=1}
  Ugo: «Il cappello era mio. Posso sapere almeno chi ha vinto?»
  Dino: «Sette voti, sette nomi. Credo che ci tocchi parlare tutti.»
// ↑ fine aggiunta
```

#### `pg_acqua` — Il bicchiere col fondo spesso

*capitolo3/04-ufficio.txt, riga 31.* Si arriva da: `pg_tavolo`. Porta a: `pg_tavolo`, `pg_residuo`, `pg_tosse`.

```text
== pg_acqua | luogo: ufficio | titolo: Il bicchiere col fondo spesso
Berto: «Da quando hanno cambiato il turno. All’inizio mi pizzicava solo qui.»
Berto si tocca l’incavo fra le clavicole. Prima di riprendere a parlare aspetta che il respiro torni regolare.
Berto: «Adesso mi basta sentire i picconi. Mi viene da risponderle e mi manca l’aria.»
Io: «A chi?»
Berto attinge un dito d’acqua dal secchio e fa girare il bicchiere fra le mani. A ogni giro l’acqua sfiora il bordo, ma lui non beve.
Berto: «A mia madre. Mi ha chiesto se mangiavo abbastanza. Le ho risposto che c’era il formaggio, ma l’avevamo già finito. Ho quasi quarant’anni e dico ancora le bugie a mia madre.»
[se pg_sussurro=peso] Io (tra sé): «Anche da qui, dal fondo del bicchiere. È lo stesso rumore che faceva la sedia di casa quando la spostavamo.»
[se nome_sale=1] Io (tra sé): «Il mio nome lo hanno sentito fin qui. Mi chiedo con che voce gli sia arrivato.»
? [colore] «Nella ti aspetta alla finestra. Vuoi che le dica qualcosa quando torno in paese?» -> resta
  Berto: «Dille che sto bene. Del formaggio non dirle niente, poi si preoccupa.»
? [eco] «Anch’io ho riconosciuto una voce nella galleria. Non ti sembrerà tanto strano quando ti dico di chi era.» -> pg_tavolo {pg_fiducia+1}
  Berto ascolta senza interrompere. Alla fine porge il bicchiere. Per un momento nella stanza si sente solo il rotolare di un tappo sfuggito a Ugo.
? [bivio] [se pg_sussurro!=peso] [prova medicina 12] Gli chiedo di tossire dentro un panno chiaro. Voglio capire che cosa arriva fin quassù dal pozzo. -> pg_residuo / pg_tosse
? [bivio] [se pg_sussurro=peso] [prova medicina 12 con svantaggio] Tengo un panno chiaro davanti alla bocca di Berto. Cerco di concentrarmi sulla tosse anche se sento ancora la voce. -> pg_residuo / pg_tosse
? [bivio] [se presente.hilde] [prova medicina 12 di hilde] «Hilde, vieni a sentire come respira adesso che non ha più fretta.» -> pg_residuo / pg_tosse
```

#### `pg_residuo` — La polvere sui denti

*capitolo3/04-ufficio.txt, riga 48.* Si arriva da: `pg_acqua`. Porta a: `pg_tavolo`.

```text
== pg_residuo | luogo: ufficio | titolo: La polvere sui denti
Il panno si copre di piccolissimi punti grigi. Quando Berto cerca di pulirsi i denti con l’angolo della tela lascia una seconda fila di punti esattamente all’altezza della gengiva.
[se pg_campione=1] Io: «Ho qui un campione di quello che ho raccolto lungo la strada. Vedi quei granelli? Sembrano proprio quelli sulla tela.»
[se ha.brocca_riga] Io: «Guarda sul fondo di questa brocca. L’ho portata dall’ospizio di Brel. Anche qui è rimasta una riga di polvere grigia.»
[se ha.brocca_riga] Berto: «Le faceva quello della foce. A Nella ne ho presa una piccola, da tenere a tavola.»
Ugo: «Quella polvere viene dal lavaggio del sale. Per una borsa di sale buono ci restano cento sacchi di scarto. Prima di aprire la vasca lasciavamo che la polvere si depositasse sul fondo.»
Io: «Poi?»
Ugo: «Poi ci hanno chiesto di fare in sette giorni il lavoro di un mese. Dopo un’ora bisognava già aprire lo scarico. Il resto finiva nel Verno.»
Io: «Riempio una fiala con un po’ di questo deposito. Alla pesa dovranno vederlo.»
[se presente.hilde] Hilde: «E il resto vi arriva addosso tutte le volte che il mantice riparte. Tieni la tela davanti alla bocca, Berto. Questa è pulita.»
! pg_campione=0
[se ha.pg_saggio] ! pg_campione=1
! +pg_saggio
? [colore] «Mi fai vedere sul muro quale leva devo toccare?» -> pg_tavolo
  Ugo disegna col carbone una ruota, un gancio e una freccia verso il basso. Poi ci ripensa e aggiunge una seconda freccia più grande.
? [eco] Taglio il panno in modo che ne resti metà a Berto per la dichiarazione alla pesa. -> pg_tavolo {pg_fiducia+1}
```

#### `pg_tosse` — Tutti insieme

*capitolo3/04-ufficio.txt, riga 65.* Si arriva da: `pg_acqua`. Porta a: `pg_tavolo`.

```text
== pg_tosse | luogo: ufficio | titolo: Tutti insieme
Al primo colpo di tosse di Berto, Ugo gli prende il bicchiere perché non se lo rovesci addosso. Al secondo comincia a tossire anche lui.
Io: «C’è una brocca da qualche parte? Aprite la porta, qui manca l’aria!»
Dalla galleria entra una corrente che solleva la polvere nera dal davanzale e la porta dritta verso i letti. Dino strappa una coperta dal tavolo e la blocca nel vano col ginocchio.
Dino: «Bagnala. Passami quel secchio.»
Io: «Quella è l’acqua che bevete.»
Dino: «Ne prendiamo altra quando usciamo. Bagna la coperta.»
A ogni bicchiere versato dall’alto, sulla coperta si allarga una chiazza scura. L’acqua che cola dalla parte dell’ufficio resta limpida. Dall’altra parte, nel corridoio, è grigia. Passa un bel po’ prima che tutti riprendano fiato.
[se presente.hilde] Hilde: «Guarda come si è ridotta la stoffa. Se al posto della coperta ci metti i polmoni di uno che passa qui dodici ore al giorno…»
? [colore] «Da quanto è cambiata l’aria?» -> pg_tavolo
  Dino: «Quando hanno tolto il fermo alla vasca. Puoi contare i giorni sull’ordine di consegna, lì sotto il letto.»
? [eco] [animo bene] Riempio col poco che resta la borraccia piccola di Berto. -> pg_tavolo {pg_fiducia+1}
  Berto la mette nella tasca interna della camicia, quella vicino al cuore.
```

#### `pg_dino` — Una manica pesante

*capitolo3/04-ufficio.txt, riga 79.* Si arriva da: `pg_tavolo`. Porta a: `pg_anticipo`, `pg_tavolo`.

```text
== pg_dino | luogo: ufficio | titolo: Una manica pesante
Seduto sul bordo del pagliericcio, Dino ha già provato a ripiegare la giacca in sette modi diversi. Ogni volta una manica rimane più gonfia dell’altra e alla fibbia della sacca manca un dito per arrivare al primo foro.
Io: «Se levi quello che hai nel polsino magari ci sta.»
Dino: «Se lo levo non so dove metterlo.»
Dino rivolta il polsino. Una seconda cucitura attraversa entrambi gli strati della stoffa. La scuce con la punta del coltello e ne estrae un involto legato con una cordicella verde. Dentro tintinnano delle monete.
Dino: «Sono di Darun Tanesh. Il primo anticipo che aveva preso qui. Voleva portarlo a sua sorella, così smetteva di chiedergli quando si decideva a fare un lavoro serio.»
Sulla stoffa c’è scritto Ghurla Tanesh. La prima lettera è ricamata con una cura particolare. Il resto del nome, per farlo stare nello spazio rimasto, diventa sempre più piccolo.
Io: «Lui dov’è?»
Dino: «È morto con gli altri del suo turno. Lavora ancora ai binari. Quello che offre il piccone a chi passa gli stava accanto anche da vivo.»
? [colore] «Vuoi che lo tenga io finché arriviamo in paese?» -> pg_anticipo {+pg_anticipo}
? [eco] «Lo lasciamo a Livia insieme a una tua lettera per Ghurla. Le dici tu quello che faceva suo fratello qui.» -> pg_tavolo {pg_cassa=casa}
  Dino: «Prima mi fai la cortesia di risistemare la manica? Livia me l’ha già cucita un’altra volta, mi ha detto che questa era l’ultima.»
? [colore] «Come lo riconosco, là fuori?» -> resta
  Dino: «Gli ho messo il mio fazzoletto. Ha due quadri rossi, così larghi. Da pulito era bello.»
```

#### `pg_anticipo` — Per sua sorella

*capitolo3/04-ufficio.txt, riga 94.* Si arriva da: `pg_dino`. Porta a: `pg_tavolo`.

```text
== pg_anticipo | luogo: ufficio | titolo: Per sua sorella
Dino tende l’involto oltre il tavolo, ma al momento di lasciarlo andare tiene ancora un dito nella cordicella verde.
Dino: «Se passi da quelle parti, guarda che lei non sa come è andata. Le avevano detto che lui aveva smesso di lavorare la notte prima.»
Io: «Chi gliel’ha detto?»
Dino: «Io. Mi hanno portato un foglio e mi hanno detto di metterci il nome sotto. Che almeno così a casa non si preoccupavano. Adesso mi sembra una cosa tanto stupida che a dirlo mi viene da ridere.»
Non ride. Gira il polso, libera il dito dalla cordicella e riprende a fare la sacca.
[se presente.renzo] Renzo: «Hai firmato col tuo nome o con quello di lui?»
[se presente.renzo] Dino: «Col mio.»
[se presente.renzo] Renzo: «Bene. Allora il prossimo lo scrivi tu.»
[se presente.kaelos & protagonista!=kaelos] Kaelos: «Se le serve una copia della rettifica, me ne occupo io. Per quella è meglio avere un testimone.»
? [colore] «Lo consegno chiuso a Livia. Lo puoi controllare anche alla pesa.» -> pg_tavolo {pg_cassa=casa, -pg_anticipo}
? [eco] [animo legge] «Lo porto con me quando vado a denunciare la paga sparita. Ghurla deve poter scegliere se essere presente.» -> pg_tavolo {pg_cassa=prova, pg_fiducia+1}
  Dino si siede dall’altra parte del tavolo e detta una frase a Ugo. Quando la rilegge gli fa togliere la parte dove cercava di spiegarsi.
// ↓ aggiunta (agganci.txt, riga 751)
? [svolta] [se !fe_anticipo] [animo male 2] [colpa morte grave] Apro il pacchetto di Darun e trattengo una moneta per la consegna a sua sorella. -> pg_tavolo {fe_anticipo=1, monete+1, pg_cassa=casa, -pg_anticipo, pg_fiducia-1, ira_fatto=anticipo}
  Dino riconta le monete e si riprende l’involto. «Lo porto io a Livia. Dammi l’ago che devo rifare la cucitura.»
// ↑ fine aggiunta
```

#### `pg_fogli` — Inchiostro e burro

*capitolo3/04-ufficio.txt, riga 108.* Si arriva da: `pg_tavolo`. Porta a: `pg_rovescio`, `pg_allieva`, `pg_tavolo`.

```text
== pg_fogli | luogo: ufficio | titolo: Inchiostro e burro
Ugo e Berto sollevano il materasso. Alla paglia sono rimasti appiccicati i fogli su cui il sorvegliante si faceva portare la colazione. In mezzo, protetti da una copertina di cuoio, ci sono i contratti del turno di notte.
Il primo ha una macchia di burro tonda come il fondo di un bicchiere. A un angolo della macchia il grasso ha reso la carta trasparente. Si vede la firma sul retro.
Io: «O. Vey, per il Duca.»
[se protagonista=fenwald] Io (tra sé): «Per due inverni ho visto quella O in cima a ogni pagina di esercizi. Orsola lasciava uno spicchio aperto in alto e lo ripassava con l’inchiostro solo quando aveva riletto il compito.»
[se presente.fenwald & protagonista!=fenwald] Fenwald: «Aspetti un momento, per favore. Posso vedere quella lettera da vicino?»
[se visto.sp_conto] Il numero del fondo da cui arrivavano i soldi del viaggio di Sottoporto è ripetuto a margine, sotto la voce «spese vive».
? [colore] Giro il foglio e provo a leggere le righe nascoste dal grasso. -> pg_rovescio
? [eco] [se protagonista=fenwald | presente.fenwald] Cerco un’altra firma con cui confrontare la prima. -> pg_allieva
? [bivio] [se ha.sp_quietanza | ha.sp_matrice] Sovrappongo il conto del porto alla colonna delle spese. -> pg_rovescio
? [colore] Riordino i fogli così come li abbiamo trovati. -> pg_tavolo
```

#### `pg_rovescio` — Il viaggio pagato coi morti

*capitolo3/04-ufficio.txt, riga 120.* Si arriva da: `pg_fogli`. Porta a: `pg_tavolo`.

```text
== pg_rovescio | luogo: ufficio | titolo: Il viaggio pagato coi morti
Dal contratto capovolto scivola fuori una striscia di carta lunga quanto il tavolo. È il rendiconto di un mese di lavoro. Accanto a ogni nome sono segnate le spese di trasporto da trattenere sulla paga.
Ugo toglie la candela dal suo piattino e la fa passare dietro la pagina.
Ugo: «Adesso guarda che giorno è.»
Il primo viaggio a carico di Lauro risale a tre giorni dopo il funerale. Il secondo gli costa metà della paga del mese. Alla fine del foglio qualcuno gli ha addebitato anche il noleggio di una cassa col marchio del porto.
[se visto.sp_ammette] Io: «Una croce tirata col righello. Ho già visto una firma del genere a Sottoporto, sulla ricevuta di Bice.»
[se !visto.sp_conto] A fianco del viaggio c’è l’indirizzo del banco dei facchini di Sottoporto. Sotto, in caratteri minuti, il disegno di un pesce con una cerniera sulla pinna.
Io: «Quando avete chiesto le paghe vi hanno fatto vedere questo?»
Ugo: «Se ce l’avessero fatto vedere saremmo scesi a denunciarlo la mattina stessa. Ci siamo seduti qui ad aspettare, e quello ci ha girato la chiave.»
? [eco] Tengo il foglio davanti alla candela e ricopio su un’altra carta le righe da mostrare ad Ada. -> pg_tavolo {pg_fiducia+1}
? [colore] Controllo se alla fine del foglio c’è un indirizzo per le contestazioni. -> pg_tavolo
  C’è. La stessa stanza in cui hanno chiuso i sette, il primo giorno di ogni mese, dall’alba alle sei.
```

#### `pg_allieva` — La O aperta

*capitolo3/04-ufficio.txt, riga 133.* Si arriva da: `pg_fogli`. Porta a: `pg_tavolo`.

```text
== pg_allieva | luogo: ufficio | titolo: La O aperta
Sul contratto di Berto il cerchio della O è quasi chiuso. La penna si è fermata appena prima di raggiungere il punto di partenza. Nell’ultima pagina della cartella c’è una nota di quattro righe, firmata per esteso.
[se protagonista=fenwald] Io: «Orsola Vey. È stata mia allieva.»
[se protagonista=fenwald] Berto: «Quella che è venuta qui a farci firmare i contratti?»
[se protagonista=fenwald] Io: «È la sua firma, sì. Mi fai vedere dove finisce la nota?»
[se protagonista!=fenwald & presente.fenwald] Fenwald: «Orsola Vey. Perdonatemi un momento. Le ho insegnato io a tenere la penna senza macchiare il polsino.»
[se protagonista!=fenwald & presente.fenwald] Io: «Quindi riconosce la firma della sua allieva?»
[se protagonista!=fenwald & presente.fenwald] Fenwald: «Sì. E questo è proprio il suo modo di ricordarsi le cose che le restano da fare.»
Accanto alle cifre dei sacchi ancora da consegnare, Orsola ha annotato il nome della figlia di Berto. L’ultima riga, scritta in fretta, dice «Nella. Compleanno in primavera. Chiedere il giorno».
Berto: «E me l’ha chiesto davvero. Credevo le stesse simpatica.»
[se protagonista=sera] Io: «Portava i guanti?»
[se presente.sera & protagonista!=sera] Sera: «Mi scusi. Portava i guanti?»
[se protagonista=sera | presente.sera] Berto: «Neri. Non se li è tolti nemmeno per firmare.»
[se protagonista=sera] Io (tra sé): «Anche a Madre Alba la pellegrina ha chiesto il giorno del compleanno. Quando le ho aperto la porta, aveva i guanti neri.»
[se presente.sera & protagonista!=sera] Sera: «Anche a Madre Alba aveva chiesto il compleanno. Potrebbe essere lei.»
[se segno.conca & protagonista!=sera & !presente.sera] Io (tra sé): «Anche sul muro della cisterna c’erano i compleanni.»
? [eco] «Può darsi che le stia simpatica. Vorrei sentire che cosa le direbbe se Nella le chiedesse di leggere la pagina con la paga di suo padre.» -> pg_tavolo {pg_fiducia+1}
? [colore] Segno il punto e richiudo la copertina. Prima di accusarla voglio sapere chi ha girato la chiave. -> pg_tavolo
  Berto: «Il sorvegliante. Quella notte, qui dentro, lei non l’ho vista.»
```

#### `pg_scrigno` — La domenica del sorvegliante

*capitolo3/04-ufficio.txt, riga 153.* Si arriva da: `pg_tavolo`. Porta a: `pg_buste`, `pg_scatto`.

```text
== pg_scrigno | luogo: ufficio | titolo: La domenica del sorvegliante
La cassaforte è più bassa del secchio che le hanno messo davanti. Sullo sportello c’è un disco nero su cui sono dipinti i giorni della settimana. Una piccola apertura quadrata permette di vedere l’interno. In fondo c’è un mucchio di buste numerate.
Dino: «Se riesci ad aprirla mi fai una cortesia. Da quando siamo entrati è sempre domenica, qua dentro.»
Io: «Provo a spostare la lancetta sul lunedì.»
Da dietro lo sportello arriva un suono di campane lontane e la lancetta torna dritta sulla domenica.
[se visto.pg_quadrante] Io: «L’uomo con la scodella sotto lo sportello è lo stesso del quadrante in galleria. Tiene perfino le mani alla stessa altezza.»
[se presente.pizzik & protagonista!=pizzik] Pizzik: «C’è anche la toppa. La vedete? Io mi concentrerei sulla toppa. A litigare col calendario finisce che ci facciamo notte.»
? [bivio] [prova indagare 13] Cerco il punto in cui il disegno della domenica si sovrappone al giorno di paga. -> pg_buste / pg_scatto
? [bivio] [se presente.pizzik & protagonista!=pizzik] [prova rapidita 13 di pizzik] «Prova con la toppa. Tienimi intere le buste, per favore.» -> pg_buste / pg_scatto
? [eco] [se ha.sp_arnesi | visto.pg_quadrante] Fermo il richiamo del disco mentre Ugo sposta la lancetta sulla bilancia. -> pg_buste
? [colore] «Ugo, a che ora faceva pausa quello che portava la chiave?» -> pg_scatto
```

#### `pg_buste` — Ottanta

*capitolo3/04-ufficio.txt, riga 165.* Si arriva da: `pg_scrigno`. Porta a: `pg_tavolo`.

```text
== pg_buste | luogo: ufficio | titolo: Ottanta
Il fermo rientra con uno schiocco. Le campane suonano ancora una volta, poi si sente il rumore delle posate di una famiglia numerosa che si mette a tavola.
Ugo: «Di solito smetteva all’arrosto.»
Dino allinea le buste davanti ai compagni. Su ognuna ci sono il nome e la somma dovuta per due o tre mesi di arretrati.
Io: «Sette buste, ottanta monete in tutto. Aspetta, sotto ce n’è un’altra.»
Sul fondo c’è una busta vuota con un’annotazione a matita. «Per chi riporta il personale a valle, prelevare il dovuto da queste somme.»
Dino: «Come sarebbe da queste somme?»
Ugo: «Che se ci riportano a casa, i soldi li possono prendere loro.»
Dino: «E io che cosa dico a Livia, che dopo tutta questa fatica ho guadagnato il viaggio fino al forno?»
[se presente.pizzik & protagonista!=pizzik] Pizzik si rilegge la frase, poi gira il foglio per controllare che non continui dall’altra parte.
Io: «Portiamo tutto alla pesa. Le buste restano chiuse finché non siamo in paese.»
? [colore] [animo legge] Faccio contare le buste a Dino prima di chiudere la sacca. -> pg_tavolo
? [eco] Chiedo a Ugo di ricopiare la frase sul suo quaderno. Voglio vedere chi ha il coraggio di difenderla in paese. -> pg_tavolo {pg_fiducia+1}
  Ugo lascia uno spazio bianco sotto la frase grande abbastanza per una firma.
```

#### `pg_scatto` — Quando passa il carrello

*capitolo3/04-ufficio.txt, riga 180.* Si arriva da: `pg_scrigno`. Porta a: `pg_tavolo`.

```text
== pg_scatto | luogo: ufficio | titolo: Quando passa il carrello
Dino: «Lui mangiava alle due. La domenica mangiava tutto il giorno.»
Ugo: «La chiave la portava il capoturno con la cena. Sapete dov’è finita la borsa delle scodelle?»
Si mettono a cercare fra le coperte, guardano sotto al secchio e dentro gli stivali. Finalmente Berto si leva dalla schiena il piccolo cuscino su cui era appoggiato. Dentro, fra due strati di lana, si sente battere qualcosa di duro.
Berto: «E io che pensavo di avere male ai reni.»
La chiave ha perso un dente e si blocca a un quarto di giro dalla fine. Proprio allora un carrello passa sul binario sopra l’ufficio. Alla prima vibrazione l’anta si apre e dal fondo comincia a cadere una pioggia di monete.
Ci vuole un’ora per rimetterle nelle buste, seguendo le somme scritte a matita a fianco di ogni nome.
Dino: «Ottanta. E questa che cosa sarebbe?»
Ugo: «È per chi ci tira fuori di qui. Il sorvegliante dice di pagare il soccorso con i nostri arretrati.»
! pg_olio-1
? [colore] «Richiudiamo tutto. Alla pesa lo facciamo leggere anche alle famiglie.» -> pg_tavolo
? [eco] [animo legge] Scrivo davanti ai sette il conto di quello che ho raccolto. -> pg_tavolo {pg_fiducia+1}
  Dino aspetta che l’inchiostro si asciughi per metterci la mano sopra. «Adesso ti credo. Passami il pennino, che firmo anch’io.»
```

### capitolo3/05-pozzo.txt

#### `pg_firme` — Prima di uscire

*capitolo3/05-pozzo.txt, riga 1.* Si arriva da: `pg_tavolo`. Porta a: `pg_elenco`, `pg_uscita`.

```text
== pg_firme | luogo: ufficio | titolo: Prima di uscire
[se !visto.pg_buste & !visto.pg_scatto] Per portare via la cassaforte Ugo svita i due bulloni che la fissano al pavimento. Quando la solleva il fondo rimane a terra. Sotto le sette buste con le ottanta monete di paga c’è un ordine del sorvegliante. I soccorsi vanno pagati coi soldi dei minatori.
[se visto.pg_buste | visto.pg_scatto] Ugo si carica in spalla la cassetta delle paghe. Prima di chiuderla ha rimesso le buste in ordine di turno e ha aggiunto sul coperchio un ritratto del sorvegliante con due orecchie da somaro.
[se !visto.pg_fogli] Io: «Dentro la cartella di cuoio ci sono sette contratti. Per il turno di notte è prevista la paga doppia. Chi è questa O. Vey che firma per il Duca?»
[se !visto.pg_allieva] Sull’ultima pagina della cartella si legge la firma per esteso: Orsola Vey.
[se !visto.pg_allieva & protagonista=fenwald] Io: «Orsola Vey. È stata mia allieva.»
[se !visto.pg_allieva & presente.fenwald & protagonista!=fenwald] Fenwald: «Orsola Vey. È stata mia allieva.»
[se !visto.pg_allieva] Berto: «La consigliera del duca Harrow. Ci ha preso lei a lavorare. Quando ha firmato mi ha chiesto perfino il giorno del compleanno di mia figlia.»
[se !visto.pg_allieva & protagonista=sera] Io: «Portava i guanti?»
[se !visto.pg_allieva & presente.sera & protagonista!=sera] Sera: «Mi scusi, portava i guanti?»
[se !visto.pg_allieva & (protagonista=sera | presente.sera)] Berto: «Neri. Sempre.»
[se !visto.pg_allieva & protagonista=sera] Io (tra sé): «Anche a Madre Alba avevano chiesto il compleanno. Stavolta ho un nome da darle.»
[se !visto.pg_allieva & presente.sera & protagonista!=sera] Sera: «Anche a Madre Alba aveva chiesto il compleanno. Potrebbe essere lei.»
[se !visto.sp_conto] Io: «La prima spesa del turno è un viaggio della gilda di Sottoporto. Cassa numero diciassette, destinazione Rocca Veyra. Qui manca il nome di chi l’ha ritirata.»
[se visto.sp_conto] Io: «La Murena aveva ragione. Il viaggio della cassa fino a palazzo l’hanno pagato coi soldi di chi scavava qui sotto.»

Ugo stende sul tavolo il telo in cui avvolgere i documenti. Mentre rovescia la cartella per controllare che sia vuota, ne scivolano fuori un foglio pieno di cancellature e una lettera con un corvo disegnato al posto della firma.
Io: «Qui dice che adesso il martello costa il doppio. Dino, ne sai qualcosa?»
Dino: «Lo tengono nella gola di Valdoro. Ci ho messo quasi quattro giorni a portare fin là la prima offerta. Quando ho chiesto a che cosa servisse il martello mi hanno rimandato a casa senza una risposta.»
In fondo alla lettera, nella stessa grafia dei contratti, ci sono poche parole. «Accettare. Prima del ballo del Duca.»
! +contratti, +pg_lettera, +pg_ruolo
? [colore] [se ha.pg_ruolo] Distendo il foglio in fondo alla cartella, quello con le righe cancellate. -> pg_elenco
? [bivio] Porto subito al sicuro i sette. Per il foglio c’è tempo anche più avanti. -> pg_uscita
? [colore] [se ha.sp_corvo] Confronto il corvo della lettera con quello sulla moneta di Valdoro. -> resta
  Dino: «Sono uguali, sì. Guarda la curva della coda. Se tieni il disegno col becco in alto, il profilo del corvo segue la strada della gola. Qui alla curva c’è la locanda di Alda.»
```

#### `pg_elenco` — La riga a matita

*capitolo3/05-pozzo.txt, riga 27.* Si arriva da: `pg_firme`. Porta a: `pg_appello`, `pg_uscita`.

```text
== pg_elenco | luogo: ufficio | titolo: La riga a matita
Sul fondo della cartella c’è l’elenco del vecchio turno. Qualcuno ha passato la matita sui nomi fino a coprire l’inchiostro. Ugo solleva il foglio davanti alla fiamma e inclina la carta finché nel nero della grafite si distinguono i solchi lasciati dal pennino.
Ugo: «Lauro Filza. Teneva sempre un pezzo di pane. Anche se gli davi da mangiare per un esercito, la sera doveva averne un pezzo in tasca.»
Dino: «Qui è Mila. Mila Rame. Quella che aveva le chiavi della lampisteria prima di mia sorella.»
Berto: «Di fianco a lei scrivi Oddo. Senza il cognome. Se lo inventava ogni volta che gli davano da firmare qualcosa.»
Dino esita prima dell’ultimo nome.
Dino: «Darun Tanesh. Se parli a sua sorella chiamalo Darun. Noi lo chiamavamo in un altro modo, ma a casa non gli piaceva.»
[se visto.pg_cappello] Io: «Lauro è il nome cucito nel casco. Quando l’ho chiamato si è voltato. Se leggessi l’elenco davanti a loro, come a un cambio di turno?»
[se !visto.pg_cappello & visto.pg_riparo] Io: «Ogni nome ha accanto il numero di un casco. Ventisei è quello del minatore che mi ha offerto il piccone. Come fate a dare il cambio qui sotto?»
[se !visto.pg_cappello & !visto.pg_riparo] Io: «Ogni nome ha accanto il numero di un casco. Come fate a dare il cambio qui sotto?»
? [colore] «Dino, perché sono rimasti a lavorare anche dopo che li avete sepolti?» -> resta
  Dino: «Sul foglio i loro turni non finiscono mai. Una volta ho provato a chiamare Darun. Mi ha fatto cenno che mancava la firma dell’altro turno.»
? [eco] [animo bene] Torno ai binari con l’elenco. Provo a dare il cambio ai minatori chiamandoli per nome. -> pg_appello {pg_regola=aiuto}
? [colore] Ripiego il foglio. Non voglio che i vivi debbano passare davanti ai loro compagni in quello stato. -> pg_uscita
```

#### `pg_appello` — Il cambio della notte

*capitolo3/05-pozzo.txt, riga 42.* Si arriva da: `pg_elenco`. Porta a: `pg_riposo`.

```text
== pg_appello | luogo: rotaie | titolo: Il cambio della notte
Al fruscio del foglio spiegato sulla ringhiera, il minatore con la toppa sul gomito solleva la testa. Questa volta tiene il piccone stretto contro il petto. Dalla vena di sale, fra un colpo e l’altro, arriva il richiamo del numero ventisei.
[se pg_morti=allarme] Gli altri alzano i picconi. Uno si è rimesso il casco al contrario e lo gira senza mai staccare le dita dal manico.
[se visto.pg_cambio] Sulla panca del carrello c’è ancora il pane diviso per la pausa, con le porzioni in fila sul pezzo di tela cerata.
Dino si ferma dalla parte libera della ringhiera, abbastanza vicino da poter leggere il foglio e farsi sentire dai minatori.
Dino: «Se è come quando si faceva il cambio, dopo ogni nome uno di noi deve rispondere presente. Vuoi che lo faccia io?»
Io: «Se pensi di riuscirci.»
Dino: «Proviamo.»
Io: «Lauro Filza.»
Dino: «Presente.»
Il piccone cade sulla roccia. Le braccia di Lauro restano per un momento piegate, come se reggessero ancora il peso. Poi si abbassano.
Io: «Mila Rame.»
Dino: «Presente.»
La seconda figura appende la pala a un chiodo che non c’è più. La pala resta sospesa a mezz’aria.
Io: «Oddo.»
Dino: «Presente.»
Il terzo richiude il sacco, lo mette in spalla e aspetta.
? [colore] «Darun Tanesh.» Lascio che sia Dino a rispondere anche per lui. -> pg_riposo {lettura=1, pg_morti=fermi}
  Dino apre la bocca e per un lungo momento si sente soltanto l’acqua che scorre sotto i binari. Quando risponde, la voce è ferma.
  Dino: «Presente.»
? [eco] «Darun Tanesh. Presente.» Firmo io per il turno che doveva prendere il suo posto. -> pg_riposo {lettura=1, pg_morti=fermi, pg_fiducia+1}
  Dino tiene il foglio teso fra le mani. Il pennino preme tanto forte che gli resta sul palmo l’ultimo tratto della firma.
```

#### `pg_riposo` — I ferri appesi

*capitolo3/05-pozzo.txt, riga 65.* Si arriva da: `pg_appello`. Porta a: `pg_uscita`.

```text
== pg_riposo | luogo: rotaie | titolo: I ferri appesi
I minatori si mettono in fila davanti al pannello dei turni, dal più basso al più alto. Uno dopo l’altro si tolgono dal polso il filo bianco delle esequie e lo annodano al proprio gancio.
// ↓ aggiunta (agganci.txt, riga 271)
Dino: «Quella che ha cucito i vestiti per il funerale prega Wee Jas. Ha fatto un cappio al filo bianco perché bastasse tirare un capo solo per scioglierlo. Io credevo che toccasse a noi scioglierlo.»
// ↑ fine aggiunta
Dietro la pala sospesa a mezz’aria ricompare il chiodo. Dalla testa del chiodo si allarga una striscia di luce e nella parete si apre una stanza. C’è un vecchio armadio accanto alla finestra e sulla stufa una teiera che comincia a fischiare.
Una donna di spalle toglie la teiera dal fuoco e socchiude la porta.
I minatori entrano. Darun, quello col fazzoletto a quadri, si ferma per ultimo sulla soglia e fruga in tasca. Ne tira fuori una rondella di legno intagliata, la fa rotolare verso Dino e richiude la porta.
La luce si ritira lungo le crepe. I ferri restano appesi al muro.
// ↓ aggiunta (agganci.txt, riga 1147)
[se ((morti=1 & bambini_morti=0) | (morti=0 & bambini_morti=1))] Io (tra sé): «Per ognuno di quei minatori qualcuno ha annodato un filo bianco. Chissà chi l’ha fatto a Brel per la persona che è morta alla fontana.»
[se perdita!=no & !((morti=1 & bambini_morti=0) | (morti=0 & bambini_morti=1))] Io (tra sé): «Per ognuno di quei minatori qualcuno ha annodato un filo bianco. Chissà chi l’ha fatto a Brel per quelli che sono morti alla fontana.»
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 970)
[se credente & divinita=e_anubi] Io (tra sé): «Anubi, ti affido tutti e quattro. Darun è quello col fazzoletto a quadri. Ha fatto tardi per salutare un amico.»
// ↑ fine aggiunta
Dino porta la rondella accanto alla lampada.
Dino: «Ci giocavamo le pause. È un mese che gliela chiedo indietro.»
? [colore] «La vuoi portare tu a Ghurla, la sorella di Darun?» -> pg_uscita
  Dino se la mette in tasca. «Se lei ha voglia di imparare, le faccio vedere anche il gioco.»
? [eco] «Quando dovremo parlare di questa notte voglio che ci sia anche tu.» -> pg_uscita {pg_fiducia+1}
  Dino: «Della stanza, però, se lo dico da solo dicono che ero stanco. Quella la raccontiamo insieme.»
```

#### `pg_uscita` — La strada per i vivi

*capitolo3/05-pozzo.txt, riga 78.* Si arriva da: `pg_firme`, `pg_elenco`, `pg_riposo`. Porta a: `pg_freno`, `pg_canna`, `pg_squadra`.

```text
== pg_uscita | luogo: ufficio | titolo: La strada per i vivi
I sette si raccolgono sotto il telaio della porta. Ugo ha diviso l’ultima crosta rimasta in parti uguali e sta cercando un modo di far mangiare anche chi ha le mani occupate.
[se lettura=1] Al racconto della stanza che si è aperta nella roccia Berto si toglie il casco e lo appende all’ultimo chiodo accanto alla porta.
[se lettura=0] Al rumore dei picconi che viene da dietro la curva una delle donne del turno si rimette in tasca il fazzoletto. «Se li devo rivedere, meglio al ritorno.»
Berto srotola una pianta della miniera sul pavimento. Sulla carta il camino di ventilazione parte appena dietro l’ufficio e risale fino alla casa delle lampade. Le rotaie fanno una curva più lunga passando per un binario di servizio.
Berto: «Da qui col carro ci stiamo tutti. Se si stacca il freno, alla prima curva ci siamo giocati anche i denti buoni. Dal camino si sale in due per volta. Io con il fiato che ho adesso rischio di tenere fermi tutti.»
[se presente.hilde] Hilde: «Tu da solo non vai da nessuna parte. Se ti manca il fiato mi fai un segno prima di sederti, capito?»
? [colore] «E se tiriamo giù le travi sopra lo scarico?» -> resta
  Berto: «Da lì si chiude anche la ferrovia. Prima di farlo ci devi mandare fuori dal punto dove la galleria si stringe. Te lo segno qui.»
? [bivio] Provo il freno del vagone e mando i sette sulla rotaia di servizio. -> pg_freno {pg_via=binari}
? [bivio] Fisso una corda nel camino. Voglio sentirli chiamare dalla cima prima di tornare al pozzo. -> pg_canna {pg_via=camino}
? [colore] [se pg_fiducia>=2] «Berto, scegli tu. Dimmi dove vuoi che dia una mano.» -> pg_squadra
  Berto: «Allora ti affido la mia borraccia finché non siamo di sopra. Ci tengo, sai? Ce l’ho da quando ero bambino.»
```

#### `pg_squadra` — Il voto di Ugo

*capitolo3/05-pozzo.txt, riga 92.* Si arriva da: `pg_uscita`. Porta a: `pg_salvo`.

```text
== pg_squadra | luogo: ufficio | titolo: Il voto di Ugo
Berto: «Chi se la sente di andare col vagone?»
Dino alza la mano. Nessun altro si muove.
Berto: «E chi vuole salire dal camino?»
Stavolta si alzano cinque mani. Tutti guardano Ugo, l’unico che non ha votato. Lui si gratta una guancia e si rimette il cappello.
Ugo: «Il vagone se ne può andare da solo. Ci carichiamo le cose pesanti e lo facciamo salire col contrappeso. Noi gli andiamo dietro sulla scala delle lampade, senza tutto il peso sulle spalle. È così che facevamo quando il montacarichi era rotto.»
Io: «E perché l’hanno tolta dalla pianta?»
Ugo: «Perché se ce n’è una, una volta l’anno la devi venire a controllare. E la miniera è chiusa da dodici anni, se hai letto il cartello.»
La scala è dietro una parete che suona a vuoto. Dino toglie i primi due chiodi usando la punta del coltello. Da dietro il legno arriva aria fredda che odora di pane.
? [colore] «Se arriva fin qui l’odore del forno di Livia vuol dire che c’è un’uscita.» -> pg_salvo {pg_via=camino, pg_corda=1}
? [colore] Controllo i pioli uno a uno prima di far salire Berto. -> pg_salvo {pg_via=camino, pg_corda=1}
  Io: «Aspetta, Ugo, il terzo piolo è crepato.»
  Ugo mostra come superarlo appoggiando il peso sui due montanti.
```

#### `pg_freno` — Il banco del frenatore

*capitolo3/05-pozzo.txt, riga 106.* Si arriva da: `pg_uscita`. Porta a: `pg_salvo`, `pg_deviato`, `pg_canna`.

```text
== pg_freno | luogo: rotaie | titolo: Il banco del frenatore
Sulla panca del frenatore, in mezzo a un groviglio di impronte, c’è un foro rettangolare. Dino passa la mano sotto il sedile e lungo la fiancata. Quando arriva all’estremità del vagone si affaccia a guardare fra le ruote.
Io: «Dino, dov’è la leva del freno?»
Dino: «Dovrebbe essere legata con una corda rossa. Una volta mi sono addormentato tenendola in mano e mi è rimasta la tintura per una settimana.»
[se visto.pg_zoccolo & pg_maniglia=0] Io: «Nella stalla del mulo c’era una maniglia con dei fili rossi. L’ho lasciata ai ragazzi.»
[se pg_maniglia=1] Io: «Guarda questa maniglia che ho portato dalla stalla. Ci sono ancora i fili rossi.»
Ugo apre il pannello alle spalle del sedile. Al posto della leva si può infilare il manico di una pala, ma è necessario che qualcuno lo tenga sempre nella stessa posizione mentre gli altri spingono il carro fino al primo tratto in pendenza.
[se pg_morti=allarme] Dietro la curva i picconi hanno smesso di battere. Sulle traversine striscia qualcosa di duro, a intervalli sempre più brevi.
? [colore] «Chi lo guidava di solito?» -> resta
  Dino: «Io. Bravissimo, fidati. Se chiedi a Livia del cancello ti dirà che era marcio da prima.»
? [bivio] [prova atletica 13] Sostituisco la leva col manico della pala. Salto giù quando la pendenza si addolcisce. -> pg_salvo / pg_deviato
? [bivio] [se presente.renzo] [prova atletica 13 di renzo con vantaggio] «Renzo, tieni il freno. Io corro allo scambio.» -> pg_salvo / pg_deviato
? [colore] [se pg_corda=1] Lego il manico alla tacca giusta. Se la ruota accelera il nodo si stringerà da solo. -> pg_salvo
? [bivio] [se pg_maniglia=1] Infilo la maniglia della stalla nell’incastro e provo il freno. -> pg_salvo
? [colore] «Fermi. Non vale il rischio.» Scendo con loro e apro la strada per il camino. -> pg_canna {pg_via=camino}
```

#### `pg_deviato` — La galleria dei cuscini

*capitolo3/05-pozzo.txt, riga 122.* Si arriva da: `pg_freno`. Porta a: `pg_salvo`.

```text
== pg_deviato | luogo: rotaie | titolo: La galleria dei cuscini
Il manico della pala si spezza con un colpo secco. Il carrello prende velocità e la leva ormai troppo corta rimbalza contro la panca.
Dino: «A sinistra! Tutti di qua!»
I sette si buttano contro la stessa fiancata. Le ruote esterne si sollevano e per qualche secondo il carrello corre sulla sola rotaia di sinistra. Al primo scambio ricade sul binario di servizio e sfonda la porta di un magazzino.
[se visto.pg_caduta] Io: «Di nuovo i sacchi di piume! Non muovetevi, voglio capire se ci siamo tutti.»
[se !visto.pg_caduta] La galleria si riempie di piume. Per frenare le corse fuori controllo qualcuno ha impilato lungo il binario centinaia di sacchi imbottiti.
Io: «Berto, tu sei il sesto. Mi manca Ugo!»
Ugo: «Sette. Qui dentro.»
Da uno dei sacchi spunta la testa di Ugo. Ci vuole ancora un po’ per convincerlo a lasciare la cassetta delle paghe quel tanto che basta per tirarlo fuori.
! pg_olio-1
? [colore] «Dino, quante altre volte sei finito qui dentro?» -> pg_salvo
  Dino: «Prima dimmi che cosa ti ha raccontato mia sorella.»
? [eco] [animo bene] Resto per togliere le schegge dalle mani di chi ha tenuto stretta la fiancata. -> pg_salvo {pg_fiducia+1}
```

#### `pg_canna` — La scala nel vento

*capitolo3/05-pozzo.txt, riga 136.* Si arriva da: `pg_uscita`, `pg_freno`. Porta a: `pg_salvo`, `pg_cengia`.

```text
== pg_canna | luogo: camino | titolo: La scala nel vento
La prima cosa che scende dal camino è un fazzoletto. Arriva svolazzando piano nonostante l’aria soffi verso l’alto. Sulla stoffa c’è un gallo disegnato col carbone.
Dino: «È Livia. Da piccoli mi calava quel fazzoletto dal letto di sopra. Se tiravo l’angolo col gallo sapeva che ero sveglio.»
Si mette in bocca due dita e fischia. Dall’alto arriva una lunga risposta, poi si sente chiaramente una voce che gli chiede se si decide a venire a casa.
[se pg_corda=1] Io: «Ho corda per legare fra loro i primi due. Col resto posso fissare una seconda linea sopra la scala.»
[se pg_corda=0] Io: «Il sale ha mangiato la corda della scala. Se taglio via il tratto marcio, fino al primo anello devo salire senza protezione.»
Berto prova il primo piolo, poi resta piegato sopra il ginocchio e aspetta che la tosse si fermi.
? [bivio] [prova acrobazia 12] Salgo fino al primo anello col capo sano della fune. -> pg_salvo / pg_cengia
? [bivio] [se presente.pizzik & protagonista!=pizzik] [prova acrobazia 12 di pizzik] «Pizzik, da lì riesci a farci passare il capo della corda?» -> pg_salvo / pg_cengia
? [eco] [se pg_corda=1] Faccio un’imbracatura per Berto e lo assicuro fra due compagni. -> pg_salvo {pg_fiducia+1}
? [colore] Chiedo a Livia di calare le corde dalla pesa. Ci vorrà il tempo di smontare tutto l’impianto. -> pg_cengia
```

#### `pg_cengia` — I sette dentro la parete

*capitolo3/05-pozzo.txt, riga 148.* Si arriva da: `pg_canna`. Porta a: `pg_salvo`.

```text
== pg_cengia | luogo: camino | titolo: I sette dentro la parete
Il capo della corda penzola fuori portata. Dal fondo del camino sale una folata d’aria così calda che Berto abbandona la scala e cerca riparo sotto la prima sporgenza.
Livia: «Non salite! Vado a prendere la catena!»
Per far posto a Berto i sette si stringono sulla cengia. La parete alle loro spalle cede un poco sotto il peso e dal vano dietro le assi arriva uno sferragliare di catene.
Dino: «Questa a Livia non gliela raccontate, va bene?»
Con un colpo di tallone sfonda un pannello di legno. Dall’altra parte c’è il vano della pesa. Sulla pedana in fondo al pozzo stanno piovendo pezzi di catena e i contrappesi di pietra che Livia ha cominciato a smontare.
Dino: «Se ci mettiamo lì sopra, più lei alleggerisce dall’altra parte, più…»
Ugo: «Più andiamo giù, Dino. Per salire ti tocca farle rimettere i pesi.»
Livia: «Dino! Dimmi che non devo rimontare la pesa per tirarvi fuori di lì!»
! pg_olio-1
? [colore] Mi affaccio e le chiedo di riportare i pesi alla posizione di prima. -> pg_salvo
? [eco] Mando avanti Dino a spiegare alla sorella perché deve rifare tutto il lavoro. -> pg_salvo {pg_fiducia+1}
  La spiegazione di Dino è insolitamente breve. Inizia con «Scusa» e finisce quando Livia gli tende la mano.
```

#### `pg_salvo` — Dall’altra parte del cancello

*capitolo3/05-pozzo.txt, riga 162.* Si arriva da: `pg_squadra`, `pg_canna`, `pg_cengia`, `pg_freno`, `pg_deviato`. Porta a: `pg_pozzo`.

```text
== pg_salvo | luogo: imbocco | titolo: Dall’altra parte del cancello
[se pg_via=binari & !visto.pg_deviato] Il vagone riprende diritto al primo scambio. Al secondo si ferma da solo davanti alla porta di mattoni. Ugo scende tenendosi ancora alla ringhiera. Gli devono staccare le dita una per una.
[se pg_via=binari & visto.pg_deviato] Dal magazzino delle piume escono sette persone che si tengono per il gomito. Una gallina del paese, incuriosita dal loro aspetto, le segue fino al cancello.
[se pg_via=camino & visto.pg_cengia] La pedana della pesa risale fino al paese. Livia aiuta i sette a scendere, col grembiule del forno ancora addosso.
[se pg_via=camino & !visto.pg_cengia] Dal camino i sette sbucano in un capanno di legno con un tetto che si apre nel mezzo. Livia li aspetta davanti al cancello. Ha la voce roca e il grembiule del forno ancora addosso.
Berto si appoggia alla parete della garitta e si volta verso l’unica finestra di casa che si vede da quell’altezza. Alza una mano per salutare Nella, ma una crisi di tosse lo costringe a piegarsi sulle ginocchia.
[se visto.pg_finestrino] Nella ha già visto il segnale. Dal paese sta salendo una fila di lampade. Quella in testa corre a sbalzi, vicinissima al terreno.
[se !visto.pg_finestrino] Livia manda un ragazzo a dire a Nella che il padre è fuori. Gli raccomanda di parlare prima di arrivare alla finestra o se la troverà già in strada.
Dino: «Per il pozzo servono due persone alla ruota. Se una sono io, l’altra chi è?»
Io: «Tu ti reggi a stento.»
Dino: «Per quello dico due.»
! pg_minatori=fuori
? [eco] [animo bene] «Tu rimani qui e mi spieghi come si fa. Voglio ritrovarti ancora seduto quando torno.» -> pg_pozzo {pg_regola=parola}
? [bivio] «Se ce la fai, vieni fino all’ingresso. Quando ti faccio segno, muovi il contrappeso da questa parte.» -> pg_pozzo {pg_regola=aiuto}
? [colore] «Mi bastano le istruzioni. Il resto lo decidiamo là sotto.» -> pg_pozzo {pg_regola=libero}
  Dino traccia nella polvere il limite che l’armatura non può superare. Pianta un legnetto nel punto da cui si arriva alla ruota senza oltrepassare il segno.
```

#### `pg_pozzo` — Il pozzo di scarico

*capitolo3/05-pozzo.txt, riga 179.* Si arriva da: `pg_salvo`. Porta a: `pg_modello`, `pg_esche`, `pg_travi`, `pg_uncini`.

```text
== pg_pozzo | luogo: paratoia | titolo: Il pozzo di scarico | perla
Il pozzo di scarico occupa tutto il ventre della collina. Quando il vapore si dirada, sotto la passerella appare il Verno diviso in decine di rivoli. Al centro della ruota, appena sopra gli spruzzi, gira una città in miniatura.
Io: «Quel ponte lo conosco. È Brel! C’è perfino la corda del secchio nel cortile della cisterna.»
A ogni giro della ruota una colata di fango scende nel fiume. Nella città in miniatura l’acqua nera sale fino a coprire un’altra fila di finestre.
[se ha.pg_saggio] A ogni passaggio della città il residuo nero nella fiala sale verso il tappo. Appena lo scarico si richiude, ricade.
[se presente.hilde] Hilde: «Aspetta. Quello è il mio ospizio. Vedi i due coppi più chiari? Li ho cambiati io dopo la grandine.»
Due scheletri con lunghi uncini ripuliscono la grata sotto la ruota. Uno alza la testa. L’altro gira il gancio dalla parte della punta.
[se pg_guardia=esca] L’armatura è ancora impegnata a liberarsi. Per il momento la strada fino alla riga gialla è sgombra.
[se pg_guardia=ponte] Davanti alla ruota un’armatura vuota estrae una spada lunga. Sul pettorale il sale è cresciuto tanto che quando si piega le si spacca in grosse placche.
[se pg_regola=aiuto] Dal tubo della pesa arrivano due piccoli colpi. Dino ha raggiunto il contrappeso.
? [colore] Voglio capire che cos’è quella città prima di toccare la ruota. -> pg_modello
? [bivio] Cerco il modo di allontanare i guardiani dalla passerella. -> pg_esche
? [bivio] Punto alle travi. Se faccio cadere la volta posso bloccare il canale per sempre, ma il paese perderà la miniera. -> pg_travi
? [colore] [se pg_guardia=esca] Approfitto del tempo guadagnato prima e vado direttamente ai ganci. -> pg_uncini
? [colore] [se pg_ferro=1] Controllo dove finisce la riga gialla. -> resta
  Io (tra sé): «La riga finisce un passo prima del corridoio. Da lì arrivo al braccio lungo della ruota, se trovo come assicurarmi alla ringhiera.»
```

#### `pg_modello` — La finestra dell’ospizio

*capitolo3/05-pozzo.txt, riga 196.* Si arriva da: `pg_pozzo`. Porta a: `pg_scala`, `pg_esche`, `pg_travi`.

```text
== pg_modello | luogo: paratoia | titolo: La finestra dell’ospizio
A ogni giro della ruota la città passa a un palmo dalla ringhiera. Le case sono cristalli di sale che crescono attorno a gocce d’acqua sospese in aria. Sul tetto dell’ospizio si distingue persino una tegola rotta. Sotto, un quadratino di luce si sposta da una finestra all’altra.
[se soldi=argano] Il secchio nel cortile sale e scende. Sotto il tetto della cisterna, per quanto il fango si accumuli lungo la strada, non ne entra una goccia.
[se soldi=reparto] Io: «Hanno smontato il telaio nel magazzino delle reti. Ci sono due file di letti bianchi e qualcuno che li sta ancora spostando.»
[se soldi=meta] Nello stanzone delle reti c’è una fila di letti da un lato solo. Una persona in grembiule sta aprendo le finestre dall’altro.
[se soldi=tenute | soldi=debito | soldi=famiglia | soldi=offerta] La luce si ferma sul pavimento accanto alla porta. Qualcuno ci ha steso una coperta e vi ha deposto una brocca, con il manico girato dalla parte del letto.
[se protagonista=fenwald | classe=mago] Il sale ha tracciato tutto il percorso dell’acqua, risalendo fino ai punti in cui si ferma più a lungo. È la stessa cosa che fa nelle fessure del muro, solo che qui può crescere in ogni direzione.
Dietro le case, per una frazione di giro, appare un sentiero di pietra che scende oltre il molo e continua sotto il mare.
? [colore] Cerco di seguire il sentiero fino in fondo. -> pg_scala
? [eco] Individuo l’ultima diramazione che porta fango al fiume. Posso usarla per bagnare i piedi dei guardiani. -> pg_esche {pg_ferro=1}
? [bivio] «Ho visto abbastanza.» Vado alle travi. -> pg_travi
```

#### `pg_scala` — Il sentiero sotto il porto

*capitolo3/05-pozzo.txt, riga 208.* Si arriva da: `pg_modello`. Porta a: `pg_esche`, `pg_uncini`, `pg_travi`.

```text
== pg_scala | luogo: paratoia | titolo: Il sentiero sotto il porto
Dietro le case la strada diventa una scala. I gradini scendono dentro una bolla d’acqua nera e si allargano a formare una piazza. A una finestra, tanto piccola da stare sulla punta di un dito, un uomo scuote un grembiule infarinato.
[se ha.sp_chiave] La chiave della Murena si mette di traverso e preme i denti contro la bolla. Il sentiero si illumina fino a una porta a due battenti alta come una torre.
[se !ha.sp_chiave] Sulla porta più grande della piazza compare la forma di una toppa di bronzo. La serratura, vista da qui, sembra più alta di un bambino.
[se moneta_chi=io] Io: «Una delle monete della fontana si muove in tasca. Provo a tirarla fuori.»
[se moneta_chi=io | ha.sp_chiave] Nella piazza una sagoma con due grandi chele alza il capo verso il bronzo.
[se moneta_chi!=io & !ha.sp_chiave] Nella piazza una sagoma con due grandi chele alza il capo.
Un’ombra attraversa la piazza e per un momento la nasconde intera. Poi un dito teso sfiora dall’interno la superficie della bolla, proprio all’altezza di un viso.
Il cristallo si spacca. La città cade nel Verno in una pioggia luminosa. I due scheletri, dal basso, si mettono a raccogliere le case con gli uncini.
? [colore] Lascio che si occupino delle case. Vado a cercare un’esca per la guardia. -> pg_esche
? [eco] Aspetto che siano chini sull’acqua e passo dalla parte interna della ringhiera. -> pg_uncini {pg_ferro=1}
? [colore] Scendo lungo la scaletta che porta sotto le travi. -> pg_travi
```

#### `pg_esche` — Il limite della guardia

*capitolo3/05-pozzo.txt, riga 221.* Si arriva da: `pg_pozzo`, `pg_modello`, `pg_scala`. Porta a: `pg_ruote`, `pg_ferma`, `pg_lama`.

```text
== pg_esche | luogo: paratoia | titolo: Il limite della guardia
Sul primo tratto della passerella, appeso a un gancio, c’è il grembiule da lavoro del sorvegliante con le maniche legate dietro. Dal risvolto spunta un ago. Accanto al gancio è fermo un carrello per i sacchi di scarto, grande abbastanza per reggere il peso di una persona.
// ↓ aggiunta (agganci.txt, riga 964)
[se credente & divinita=g_atena] Io (tra sé): «Atena, vediamo se ho imparato qualcosa. Prima di rischiare la pelle voglio sapere se la guardia distingue un uomo dal suo grembiule.»
// ↑ fine aggiunta
[se pg_guardia=ponte] Io (tra sé): «Se muovo il carrello, l’elmo si gira. La spada però rimane davanti alla ruota. Devo attirarla oltre la riga.»
[se pg_guardia=esca] Io (tra sé): «Ha già cominciato a girare l’elmo da questa parte. Mi resta poco tempo.»
[se presente.kaelos & protagonista!=kaelos] Kaelos: «Sul dorso del guanto ha un marchio da convoglio. Se funziona come le nostre guardie del deserto, dovrebbe seguire chi porta la targa del carico.»
[se pg_regola=aiuto] Io (tra sé): «Per sganciare il peso Dino aspetta un colpo solo.»
? [colore] Infilo il grembiule sul carrello e gli faccio passare una manica oltre la riga. -> pg_ruote
? [bivio] [prova arcano 13] Provo a invertire il segno di guardia usando il riflesso nel sale. -> pg_ferma / pg_lama
? [bivio] [se presente.fenwald & protagonista!=fenwald] [prova arcano 13 di fenwald] «Professore, se le mostriamo il suo stesso ordine da dietro, cosa fa?» -> pg_ferma / pg_lama
? [eco] [se pg_regola=aiuto] Segnalo a Dino di mollare il contrappeso. -> pg_ferma {pg_guardia=esca, pg_esca_dino=1}
  Il contrappeso sfreccia a un palmo dall’elmo. La guardia cerca di fermarlo e rimane col guanto impigliato fra due anelli della catena.
? [colore] Avanzo con l’arma pronta. Voglio costringerla ad allontanarsi dalla ruota. -> pg_lama
```

#### `pg_ruote` — Un uomo di stracci

*capitolo3/05-pozzo.txt, riga 234.* Si arriva da: `pg_esche`. Porta a: `pg_uncini`, `pg_travi`.

```text
== pg_ruote | luogo: paratoia | titolo: Un uomo di stracci
Alla prima spinta il carrello torna indietro. Una delle ruote ha il bordo storto. Alla seconda va a sbattere contro il parapetto e una manica del grembiule si slaccia da sola, proprio davanti alla visiera dell’armatura.
Il colpo di spada stacca la manica dal resto del grembiule.
Io (tra sé): «Già finita? Aspetta, sta rinfoderando la spada…»
La guardia si china a raccogliere la manica fra due dita. La accosta alla spalla del grembiule e cerca il punto da cui si è scucita.
[se presente.pizzik & protagonista!=pizzik] Pizzik: «Già che ci sei, sistemami anche questa. Ho un buco sotto il braccio da un mese.»
Una ruota cigola. La guardia alza la testa di scatto e per un istante resta in ascolto. Poi torna a chinarsi sul lembo di stoffa.
Dietro di lei c’è spazio per passare in fila. Intanto dal basso i due scheletri fanno sbattere gli uncini l’uno contro l’altro per richiamare l’attenzione.
! pg_guardia=esca
? [colore] Passo ora che ha le mani occupate. -> pg_uncini
? [eco] Lascio in cima al carrello l’ago che ho trovato nel risvolto del grembiule. -> pg_uncini {pg_fiducia+1}
  Due dita rivestite di piastre si chiudono con delicatezza sulla manica più vicina all’ago. Appena l’ago è sul carrello, le dita si riaprono.
? [colore] Approfitto del diversivo per esaminare le travi senza espormi alla spada. -> pg_travi
```

#### `pg_ferma` — Un ordine inatteso

*capitolo3/05-pozzo.txt, riga 248.* Si arriva da: `pg_esche`. Porta a: `pg_uncini`, `pg_travi`.

```text
== pg_ferma | luogo: paratoia | titolo: Un ordine inatteso
[se pg_esca_dino=1] Dino: «Si è fermata? Da qui vedo la punta della spada, ma non vedo il braccio.»
[se pg_esca_dino=0] Sulla corazza appare il disegno del marchio, rovesciato. L’armatura indietreggia per controllare chi ha esibito il permesso. Si vede riflessa nel sale e le due guardie si salutano con lo stesso impeccabile movimento della spada.
Il guanto si apre e si chiude due volte. Poi l’armatura si ferma. Dal collo si stacca una colata di sale scuro che sfiora la vernice gialla e si raccoglie in un mucchietto dall’altra parte.
[se presente.fenwald & protagonista!=fenwald] Fenwald: «Le andrei incontro per chiederle cosa vede, ma mi sembra già abbastanza impegnata così.»
La strada per la griglia è libera. Uno dei due scheletri ha già messo un piede sulla passerella. L’altro cerca con la punta dell’uncino il modo di infilarsi sotto la ringhiera.
? [colore] Gli tolgo lo spazio per salire e passo vicino alla ruota. -> pg_uncini {pg_guardia=chiusa}
? [bivio] Resto dietro la guardia, dove i ganci non arrivano, e raggiungo i sostegni della galleria. -> pg_travi {pg_guardia=chiusa}
```

#### `pg_lama` — Una spada molto lunga

*capitolo3/05-pozzo.txt, riga 257.* Si arriva da: `pg_esche`. Porta a: `pg_crepa`, `pg_uncini`, `pg_rinuncia`, `pg_travi`, `pg_ponte`.

```text
== pg_lama | luogo: paratoia | titolo: Una spada molto lunga
La spada descrive un arco sopra la ringhiera e si abbatte sulle assi. Ne salta via una scheggia lunga un braccio. Attraverso il foro si vede la schiuma del fiume molti metri più in basso.
Io (tra sé): «Se ritiro il piede si ferma. Appena rimetto la punta dello stivale oltre la riga, colpisce. Sempre nello stesso punto.»
[se presente.renzo] Renzo: «Tienila ancora lì. Le manca una piastra dietro il ginocchio.»
[se presente.sera & protagonista!=sera] Sera: «Al prossimo colpo le tengo su il braccio con lo scudo. Mi dica se devo aspettare.»
Io (tra sé): «Se riesco a farle mettere il peso sulle assi rotte, il pavimento cederà. Se sbaglio mi tocca saltare sulla griglia, proprio fra gli scheletri.»
? [bivio] [prova acrobazia 13] Salto di lato quando alza la lama. Voglio che pianti il piede sulla parte rotta. -> pg_crepa / pg_uncini
? [bivio] [se presente.sera & protagonista!=sera] [prova atletica 13 di sera] «Adesso, Sera! Spinga verso il buco!» -> pg_crepa / pg_uncini
? [eco] [se pg_ferro=1 & pg_corda=1] Faccio passare il capo della corda sotto la piastra del piede e tiro da dietro la riga. -> pg_crepa
? [bivio] [se !ritirata] Arretro finché siamo fuori dalla sua portata. Torniamo dopo aver ripreso fiato. Intanto lo scarico continuerà a versare. -> pg_rinuncia
? [colore] Abbandono il centro della passerella e scendo sotto le travi. -> pg_travi
// ↓ aggiunta (agganci.txt, riga 117)
? [bivio] Combattiamo sul ponte. -> pg_ponte
// ↑ fine aggiunta
```

#### `pg_crepa` — Il peso del ferro

*capitolo3/05-pozzo.txt, riga 269.* Si arriva da: `pg_lama`. Porta a: `pg_uncini`, `pg_travi`.

```text
== pg_crepa | luogo: paratoia | titolo: Il peso del ferro
L’armatura affonda nella passerella fino alla cintura. Per un istante ha entrambe le braccia allargate come chi sta per farsi misurare un vestito. Poi lascia andare la spada.
La lama cade con un gran fracasso sulla griglia. Mentre i guanti della guardia stringono i bordi del foro, qualcosa sotto il pettorale spinge le piastre verso l’esterno.
Dall’incavo della corazza si solleva una figura minuta di sale nero. Le gambe finiscono alle ginocchia. Prova a reggersi sul bordo e ricade su un fianco. Quando apre la bocca, la voce è quella di un uomo abituato a dare ordini.
Voce: «Chi è di servizio non lascia il posto prima che il livello abbia raggiunto il segno.»
Al giro successivo della ruota il getto la investe in pieno. L’acqua trascina via il sale a strati sottili finché sulle assi non rimangono che i guanti vuoti aggrappati al bordo del foro.
! pg_guardia=caduta
? [colore] Controllo se riesco a recuperare la spada. -> resta
  Uno scheletro la sta già usando per liberare la grata dalle alghe. La lama è incastrata così a fondo che anche l’altro è venuto a tirare.
? [colore] Scendo verso la griglia. -> pg_uncini
? [colore] Prendo la strada sotto la passerella per arrivare ai sostegni. -> pg_travi
```

### capitolo3/06-scarico.txt

#### `pg_uncini` — Un passo sopra l’acqua

*capitolo3/06-scarico.txt, riga 1.* Si arriva da: `pg_pozzo`, `pg_lama`, `pg_crepa`, `pg_ferma`, `pg_ruote`, `pg_scala`. Porta a: `pg_nodi`, `pg_straccio`.

```text
== pg_uncini | luogo: paratoia | titolo: Un passo sopra l’acqua
[se visto.pg_lama & !visto.pg_crepa] Sulla grata di ferro il colpo al ginocchio si sente fin sulla passerella. La guardia infila la spada tra le assi e cerca di colpire di punta, ma la fessura è troppo stretta per girare il polso.
[se !visto.pg_lama | visto.pg_crepa] La grata vibra sotto il primo passo. Appena più sotto, il Verno scorre così vicino alle sbarre che a ogni giro della pompa l’acqua schizza fra le maglie.
Due scheletri lavorano in ginocchio a ripulire lo scolo. Hanno un uncino al posto della mano e un rocchetto per avvolgere le erbacce che tirano su dal fiume.
Uno dei due allunga l’uncino fra le sbarre e aggancia la manica di {nome}.
Io: «Ehi, quella è la mia manica!»
[se lettura=1] Io (tra sé): «Questi hanno i polsi ribattuti come i denti della pompa. E nessuna traccia del filo bianco che teneva al lavoro i minatori.»
[se presente.hilde] Hilde: «Lasciagli la manica! Se ti prendono le dita ci tocca smontare tutto per riaverle.»
Io (tra sé): «Sono incatenati alla grata. Se riesco a farli girare l’uno intorno all’altro, voglio vedere fin dove arrivano con quegli uncini.»
? [bivio] [prova acrobazia 12] Passo fra i due scheletri e giro intorno al più piccolo. -> pg_nodi / pg_straccio
? [bivio] [se presente.pizzik & protagonista!=pizzik] [prova rapidita 12 di pizzik] «Pizzik, infila il fermo nel primo anello. Io li tengo girati!» -> pg_nodi / pg_straccio
? [colore] [se pg_corda=1] Infilo la cima della corda nel rocchetto. Che si prendano quella. -> pg_nodi
? [colore] Strappo la manica e passo sotto la grata per arrivare alla ruota. -> pg_straccio
```

#### `pg_nodi` — Il lavoro dei ganci

*capitolo3/06-scarico.txt, riga 15.* Si arriva da: `pg_uncini`. Porta a: `pg_leva`, `pg_travi`, `pg_rinuncia`.

```text
== pg_nodi | luogo: paratoia | titolo: Il lavoro dei ganci
Il più piccolo dei due scheletri si gira per liberare l’uncino dalla catena del compagno. Così facendo ci avvolge intorno anche la sua. Quando l’altro prova ad allontanarsi, tutti e due finiscono a sedere sulla grata, schiena contro schiena.
Il rocchetto continua a girare. Dal fondo del pozzo risale una vecchia scarpa con un bottone di madreperla impigliato nel laccio.
[se visto.pg_domanda & !proprio] Io (tra sé): «Per un attimo ho creduto che fosse il mio, quello che nascondevo sotto il mattone.»
[se visto.pg_domanda & proprio] Io (tra sé): «Per un attimo ho pensato al mattone di cui parlava la voce.»
Io: «Ecco a cosa servivano quei due. Il filtro è già pieno di foglie e l’acqua è salita fino al secondo gradino.»
[se pg_guardia=caduta & visto.pg_crepa] Della guardia è rimasta mezza corazza incastrata fra le assi della passerella.
[se pg_guardia=caduta & !visto.pg_crepa] Sulla passerella l’armatura non si muove più.
[se pg_guardia=chiusa] La guardia resta ferma oltre la riga gialla.
[se pg_guardia=ponte | pg_guardia=esca] Oltre il getto compare la punta della spada. La guardia saggia a una a una le fessure fra le assi, sempre più vicino alla ruota.
? [colore] Provo a chiudere la paratoia prima che l’acqua copra la scala. -> pg_leva
? [bivio] Scendo a vedere se si può far crollare la volta soltanto sullo scarico. -> pg_travi
? [colore] [se !ritirata] Risalgo a riprendere fiato. Intanto gli scarti continueranno a finire nel Verno. -> pg_rinuncia
```

#### `pg_straccio` — Dalla parte del fiume

*capitolo3/06-scarico.txt, riga 29.* Si arriva da: `pg_uncini`. Porta a: `pg_leva`, `pg_travi`, `pg_rinuncia`.

```text
== pg_straccio | luogo: paratoia | titolo: Dalla parte del fiume
La manica si strappa all’altezza del gomito. Sotto la passerella c’è appena lo spazio per restare appesi al bordo con le punte dei piedi nell’acqua. A ogni scarica della pompa la corrente arriva alle ginocchia.
Io (tra sé): «Devo arrivare alla staffa sotto la ruota. Se allungo la mano adesso…»
Un uncino batte sul ferro proprio accanto alla staffa. Per arrivare fin lì lo scheletro si è infilato fra le sbarre fino al bacino. L’altro lo tira per un braccio nel tentativo di disincastrarlo.
[se presente.renzo] Renzo: «Adesso! Finché gli tengo quest’asse sul collo non si gira.»
[se !presente.renzo] Un ramo si mette di traverso fra le sbarre. Appena l’uncino si alza per agganciarlo, la via è libera.
Io: «Finalmente un posto dove mettere i piedi. E da qui si vede bene anche la trave di mezzo. È spaccata per il lungo… Se cede quella, col peso della vasca vengono giù tutte.»
! pg_olio-1
? [bivio] Mi tiro su fino alla ruota. Voglio salvare la galleria anche a costo di fare rumore. -> pg_leva
? [colore] Resto sotto il ponte e passo dalla staffa al sostegno centrale. -> pg_travi
? [eco] [se !ritirata] Risalgo a riprendere fiato. Ogni giro della pompa manda altri scarti verso Brel. -> pg_rinuncia {ritirata=1}
```

#### `pg_rinuncia` — L’acqua non aspetta

*capitolo3/06-scarico.txt, riga 41.* Si arriva da: `pg_quiete`, `pg_travi`, `pg_straccio`, `pg_nodi`, `pg_lama`, `pg_ritirata`. Porta a: `pg_leva`, `pg_travi`.

```text
== pg_rinuncia | luogo: imbocco | titolo: L’acqua non aspetta
Fuori dalla miniera il vento porta fino alla garitta l’odore della legna che brucia sotto il paiolo di Livia.
Io: «Livia, mi daresti qualcosa da mangiare? Resto qui per terra. Ho paura che se provo ad alzarmi adesso mi debba raccogliere tu.»
[se pg_regola=parola] Dino: «Se vuoi ti lascio la sedia. Me l’ha portata qui mia sorella, io da dove m’hai detto di aspettare non ho fatto un passo.»
[se pg_regola!=parola] Livia: «Prima fammi vedere se riesci a tenere in mano la scodella. Al cucchiaio ci pensiamo dopo.»
Per il tempo che ci vuole a mangiare e a preparare la discesa, la pompa continua a girare. Dal piazzale si vede una macchia nera allargarsi nel fiume all’altezza del mulino.
[se soldi=argano] Livia: «Da quando c’è l’argano, Tea l’acqua la prende alla cisterna. Ma guarda laggiù al guado. Corrono tutte a tirar su i panni prima che arrivi lo sporco.»
[se soldi!=argano] Livia: «E quando quest’acqua arriva a Brel e la gente la beve, dove li mettono gli altri malati? All’ospizio son già finiti i letti.»
Berto stende sulle ginocchia una carta unta e segue col dito un cunicolo che passa sotto l’impianto.
Berto: «Di qua salti il ponte. Alla fine del cunicolo se guardi in su vedi la ruota della paratoia. Se guardi di sotto, i sostegni.»
! ritirata=1, riposo breve, pg_olio=2
? [colore] Seguo il cunicolo fino alla ruota. -> pg_leva
? [bivio] Prendo a prestito corda e cunei dal forno. Se faccio crollare le travi, la miniera chiude per un anno. -> pg_travi {pg_corda=1}
```

#### `pg_leva` — La ruota dal dente rotto

*capitolo3/06-scarico.txt, riga 55.* Si arriva da: `pg_quiete`, `pg_rinuncia`, `pg_travi`, `pg_straccio`, `pg_nodi`, `pg_ponte`. Porta a: `pg_silenzio`, `pg_stridio`.

```text
== pg_leva | luogo: paratoia | titolo: La ruota dal dente rotto
La ruota che comanda la paratoia è grande quanto la macina di un mulino. Ai capi dei raggi ci sono maniglie di legno, lisce e consumate dove le mani fanno presa. Basta lasciarne andare una perché la spinta dell’acqua riporti di colpo la ruota al punto di partenza.
Io: «Per poco non ci lascio la mano! Come facevano a tenerla ferma?»
Io (tra sé): «Qui c’era un dente. Si vede ancora il segno del perno sul ferro. Qualcuno l’ha tolto apposta per impedire al fermo di far presa.»
[se pg_regola=aiuto] Dino: «Quando vuoi! Dalla mia parte ho ancora una catena!»
[se pg_morti=fermi] Nella galleria dove lavoravano i morti è tornato il silenzio.
[se pg_morti!=fermi] Io (tra sé): «Da qui sento battere i picconi. Se lascio stridere la ruota, dalla galleria sentono anche me.»
? [colore] Controllo se riesco a trattenere la ruota col peso del corpo. -> resta
  Io (tra sé): «Se mi appendo qui, arrivo alla prima tacca senza fatica. Per arrivare alla seconda devo trovare il modo di spingere anche con i piedi.»
? [bivio] [prova atletica 14] Mi tiro la maniglia contro il petto e spingo col piede su quella sotto. Se scivolo, la paratoia si chiuderà di colpo. -> pg_silenzio / pg_stridio
? [bivio] [se presente.renzo] [prova atletica 14 di renzo] «Renzo, al mio segnale tutta la forza sulla seconda maniglia!» -> pg_silenzio / pg_stridio
? [bivio] [se pg_regola=aiuto | pg_corda=1] [prova atletica 14 con vantaggio] Uso il rinvio della catena per tirare dalla parte del muro. -> pg_silenzio / pg_stridio
? [eco] [se ha.sp_arnesi & pg_ferro=1] Metto l’asta più robusta dei miei arnesi al posto del dente. La lascio lì finché Ugo non ne fa uno nuovo. -> pg_silenzio {pg_corda=1}
? [colore] Uso il carrello di scarto come contrappeso. Il colpo si sentirà fino al paese. -> pg_stridio
```

#### `pg_silenzio` — Un palmo alla volta

*capitolo3/06-scarico.txt, riga 70.* Si arriva da: `pg_leva`. Porta a: `pg_chiuso`.

```text
== pg_silenzio | luogo: paratoia | titolo: Un palmo alla volta
La paratoia scende di un dito appena e già la pressione sulla ruota diminuisce. Ora la seconda maniglia si lascia spingere senza sforzo. Manca una spanna alla chiusura quando dal fondo dello scarico spunta il manico di una lampada.
Io: «Aspetta, aspetta… Se la schiaccio là sotto rimane uno spiraglio.»
[se pg_regola=aiuto] Dal capannone Dino mette in tensione la catena. La ruota si ferma.
[se pg_regola!=aiuto] Io (tra sé): «Con un piede contro il muro e il ginocchio sotto la maniglia dovrei reggere il tempo che ci vuole a spostarla.»
Basta un colpetto con la punta dello stivale per far rotolare la lampada fuori dalla guida.
La paratoia si posa sul fondo e il getto si interrompe. Ora, fra un soffio e l’altro dei mantici, si sentono perfino i ciottoli che il Verno trascina sul fondo.
! pg_scarico=leva
? [colore] Recupero la vecchia lampada. Voglio sapere di chi era. -> pg_chiuso
  Io: «La vernice è la stessa di quella di Berto. Dev’essere quella che perdeva olio. E dentro… chi ci ha messo una barchetta di carta?»
? [eco] Faccio passare nella staffa un perno tolto dal carrello. Voglio che per riaprirla ci voglia un fabbro. -> pg_chiuso {pg_ferro=1}
```

#### `pg_stridio` — Il richiamo della ruota

*capitolo3/06-scarico.txt, riga 82.* Si arriva da: `pg_leva`. Porta a: `pg_richiamo`, `pg_chiuso`, `pg_rincorsa`.

```text
== pg_stridio | luogo: paratoia | titolo: Il richiamo della ruota
Le maniglie sfuggono alla presa e la ruota gira di scatto. L’ultimo quarto di giro produce uno stridio che si sente fino in fondo alla galleria. La paratoia batte sul fondo e per qualche istante gli spruzzi nascondono lo scarico.
Io: «È chiusa!»
[se pg_morti!=fermi] Di colpo i picconi smettono di battere. Da dietro la curva si sente il rumore di passi che si avvicinano e di ferri trascinati sulla pietra.
[se pg_morti=fermi] L’eco si spegne nella galleria dove i minatori hanno appeso i ferri. Da quella parte non arriva nessuno.
[se pg_guardia=caduta & visto.pg_crepa] I guanti rimasti appesi alla passerella si chiudono di scatto. La corazza scende ancora di un palmo e si ferma.
[se pg_guardia=caduta & !visto.pg_crepa] La corazza rimane immobile sulla passerella.
[se pg_guardia=chiusa] La guardia resta ferma al proprio posto.
[se pg_guardia=ponte | pg_guardia=esca] La guardia si volta verso lo scarico. Puntando la spada a terra si lascia scivolare a sedere contro il muro.
[se presente.hilde] Hilde: «A me fischiano le orecchie. L’acqua si è fermata, vero?»
! pg_scarico=leva
? [bivio] [se pg_morti!=fermi] Apro l’elenco del turno. Provo a fermare i minatori chiamandoli per nome. -> pg_richiamo
? [eco] [se pg_morti!=fermi] Per evitarli prendo la via più lunga. Risalgo dal camino. -> pg_chiuso {pg_via=camino, pg_morti=allarme}
? [colore] [se pg_morti=fermi] Controllo la tenuta della paratoia prima di risalire. -> pg_chiuso
? [colore] [se pg_morti=fermi] Riprendo fiato con la schiena appoggiata al muro. -> pg_chiuso
// ↓ aggiunta (agganci.txt, riga 107)
? [bivio] [se pg_morti!=fermi] Li aspettiamo con le armi in mano. -> pg_rincorsa
// ↑ fine aggiunta
```

#### `pg_richiamo` — Il turno in ritardo

*capitolo3/06-scarico.txt, riga 98.* Si arriva da: `pg_stridio`, `pg_rincorsa`, `pg_turnisti`. Porta a: `pg_chiuso`.

```text
== pg_richiamo | luogo: paratoia | titolo: Il turno in ritardo
Il primo a sbucare da dietro il pilastro trascina la gamba sinistra. A ogni passo la punta del piccone rimbalza sulla pietra. Sull’elenco del turno il suo nome si legge anche da lontano, scritto a lettere grandi in cima al foglio.
[se !visto.pg_elenco] Io (tra sé): «E gli altri? Hanno cancellato le tre righe sotto… Alla luce della lampada si vedono ancora i solchi della matita.»
[se !visto.pg_elenco] {nome} inclina il foglio davanti alla fiamma finché sotto la matita si distinguono i solchi dell’inchiostro: Lauro Filza, Mila Rame, Oddo e Darun Tanesh.
Io: «Lauro Filza. Fine del turno.»
Lauro si toglie il casco. Quelli dietro gli finiscono addosso e per un po’ si danno di gomito nel tentativo di mettersi in fila.
Io: «Mila Rame. Oddo.»
Al nome di Oddo uno dei minatori dà una spinta al vicino per farlo uscire dalla fila. Oddo sorride a testa bassa.
Io: «Darun Tanesh. Il cambio è arrivato.»
Nessuno si muove. Dalla schiena di ogni minatore parte un filo bianco che si perde nel buio della galleria. Sono tutti tesi.
Io (tra sé): «Cosa manca? Ho letto i nomi, ho detto che è arrivato il cambio… Sul registro però non c’è la firma di chi entra in servizio.»
[se presente.sera & protagonista!=sera] Sera: «Se serve qualcuno che firmi, posso farlo io.»
? [colore] [animo bene] «Presente.» Scrivo il mio nome sotto i loro e strappo l’ordine di continuare a scavare. -> pg_chiuso {lettura=1, pg_morti=fermi}
  I fili si allentano e i minatori fanno insieme un passo indietro. Sulla pietra restano quattro paia di stivali pieni di polvere.
? [eco] [animo bene] [se (presente.hilde | presente.renzo | presente.sera & protagonista!=sera | presente.fenwald & protagonista!=fenwald | presente.pizzik & protagonista!=pizzik | presente.kaelos & protagonista!=kaelos)] Passo il foglio a chi mi sta vicino e chiedo di rispondere insieme a me per dar loro il cambio. -> pg_chiuso {lettura=1, pg_morti=fermi, pg_fiducia+1}
  [se pg_regola=aiuto] Dal tubo della pesa arriva un ultimo «Presente!» con la voce di Dino. I fili si afflosciano e gli stivali dei minatori restano vuoti.
  [se pg_regola!=aiuto] La persona che tiene il foglio risponde «Presente!» insieme a {nome}. I fili si afflosciano e gli stivali dei minatori restano vuoti.
```

#### `pg_travi` — La struttura della volta

*capitolo3/06-scarico.txt, riga 116.* Si arriva da: `pg_quiete`, `pg_rinuncia`, `pg_pozzo`, `pg_straccio`, `pg_nodi`, `pg_lama`, `pg_ritirata`, `pg_crepa`, `pg_ferma`, `pg_ruote`, `pg_modello`, `pg_scala`. Porta a: `pg_crollo`, `pg_leva`, `pg_rinuncia`.

```text
== pg_travi | luogo: paratoia | titolo: La struttura della volta
Sotto la passerella il soffitto si abbassa tanto che per arrivare alle travi bisogna chinare la testa. Tre grossi tronchi di quercia reggono la roccia che sporge sopra lo scarico. In quello di mezzo si apre una fessura larga un pugno.
[se pg_minatori=fuori] Dal condotto di servizio si vede la garitta. Gli ultimi sette minatori sono già fuori.
Io (tra sé): «Se pianto un cuneo qui, la roccia viene giù proprio sull’imbocco del canale. Per riaprire la miniera dovranno scavare un altro ingresso. Berto dice che ci vorrà almeno un anno.»
[se presente.renzo] Renzo: «Prima vediamo da dove si esce. Se le travi cedono tutte insieme, alla scala non ci arriviamo.»
[se presente.pizzik & protagonista!=pizzik] Pizzik: «Un anno senza lavoro è lungo. Magari intanto si riesce a fargli avere la paga del mese scorso.»
? [colore] Esamino il punto in cui il camino passa al di sopra delle travi. -> resta
  Io (tra sé): «Sopra la scala sporge un ripiano di roccia. Se assicuro una corda lassù, al primo cedimento posso salire al camino senza ripassare dal ponte.»
? [bivio] Mi metto al riparo e batto un cuneo nella spaccatura. La miniera chiuderà per almeno un anno. -> pg_crollo {pg_scarico=travi, pietra=crollata, pg_via=camino}
? [bivio] Torno alla ruota. Voglio chiudere lo scarico e salvare la galleria. -> pg_leva
? [bivio] [se !ritirata] Prima di decidere, torno all’aperto a prendere fiato. Intanto la pompa continuerà a scaricare. -> pg_rinuncia
```

#### `pg_crollo` — Quando cade la montagna

*capitolo3/06-scarico.txt, riga 128.* Si arriva da: `pg_travi`. Porta a: `pg_chiuso`, `pg_buio`.

```text
== pg_crollo | luogo: camino | titolo: Quando cade la montagna
Al primo colpo di martello la fessura si allarga. Al secondo comincia a piovere polvere dalle assi della passerella. Il terzo colpo spinge il cuneo fino alla testa e dall’altra parte del ponte si spengono tutte le luci.
Io (tra sé): «La trave è aperta in due. Come fa a reggere ancora?»
Nel silenzio si sente il cuneo cadere a terra.
Un’intera parete di roccia scivola nel canale. Scende così piano che per qualche istante si distingue ancora una radice che pende dalla pietra. Poi l’acqua del Verno, respinta dal crollo, schizza fino alla volta e torna indietro verso la scala.
[se visto.pg_soffitto] Io: «Anche il sale va in su! Fa gli stessi giri che faceva sopra il carrello!»
[se (presente.hilde | presente.renzo | presente.sera & protagonista!=sera | presente.fenwald & protagonista!=fenwald | presente.pizzik & protagonista!=pizzik | presente.kaelos & protagonista!=kaelos)] L’onda strappa via la scala. L’ultima persona della fila resta appesa con tutte e due le mani all’orlo del ripiano.
[se !(presente.hilde | presente.renzo | presente.sera & protagonista!=sera | presente.fenwald & protagonista!=fenwald | presente.pizzik & protagonista!=pizzik | presente.kaelos & protagonista!=kaelos)] Io (tra sé): «Ho perso l’appoggio… È venuta via tutta la scala! Devo arrivare al ripiano.»
[se pg_corda=1] Alla cintura c’è ancora la matassa di corda, assicurata con un nodo che si scioglie con uno strattone.
? [eco] [animo bene] [se pg_corda=1 & (presente.hilde | presente.renzo | presente.sera & protagonista!=sera | presente.fenwald & protagonista!=fenwald | presente.pizzik & protagonista!=pizzik | presente.kaelos & protagonista!=kaelos)] Lancio la corda a chi è rimasto indietro e tiro finché siamo tutti sul ripiano. -> pg_chiuso {pg_fiducia+1}
? [bivio] [animo bene] [se (presente.hilde | presente.renzo | presente.sera & protagonista!=sera | presente.fenwald & protagonista!=fenwald | presente.pizzik & protagonista!=pizzik | presente.kaelos & protagonista!=kaelos)] [prova acrobazia 12] Scivolo sotto il braccio teso e faccio leva con la spalla per tirare su l’ultima persona. -> pg_chiuso / pg_buio
? [eco] [se pg_corda=1 & !(presente.hilde | presente.renzo | presente.sera & protagonista!=sera | presente.fenwald & protagonista!=fenwald | presente.pizzik & protagonista!=pizzik | presente.kaelos & protagonista!=kaelos)] Lancio la corda oltre una trave e mi tiro su. -> pg_chiuso {pg_salita_corda=1}
? [bivio] [se !(presente.hilde | presente.renzo | presente.sera & protagonista!=sera | presente.fenwald & protagonista!=fenwald | presente.pizzik & protagonista!=pizzik | presente.kaelos & protagonista!=kaelos)] [prova acrobazia 12] Mi do la spinta contro il muro e afferro il bordo del ripiano. -> pg_chiuso / pg_buio
? [colore] Sfilo la cinghia dalla sacca e la aggancio a una sporgenza. Perderò tutto l’olio che mi resta. -> pg_buio
```

#### `pg_buio` — Senza il sette

*capitolo3/06-scarico.txt, riga 143.* Si arriva da: `pg_crollo`. Porta a: `pg_chiuso`.

```text
== pg_buio | luogo: camino | titolo: Senza il sette
[se (presente.hilde | presente.renzo | presente.sera & protagonista!=sera | presente.fenwald & protagonista!=fenwald | presente.pizzik & protagonista!=pizzik | presente.kaelos & protagonista!=kaelos)] Sul bordo del ripiano spunta finalmente un ginocchio e le mani dei compagni afferrano la persona rimasta appesa. C’è appena il tempo di schiacciarsi contro la pietra prima che l’acqua passi sopra le teste di tutti. Una seconda ondata per fortuna non arriva.
[se !(presente.hilde | presente.renzo | presente.sera & protagonista!=sera | presente.fenwald & protagonista!=fenwald | presente.pizzik & protagonista!=pizzik | presente.kaelos & protagonista!=kaelos)] Sul ripiano c’è posto appena per un ginocchio. L’acqua passa sopra la sporgenza e per un momento copre la roccia fino in cima. Quando si ritira, in basso il canale è ormai del tutto sepolto.
Io: «La lampada! Dev’essersi aperto lo sportello. Ho tutto l’olio addosso.»
Nel buio risuonano sette colpi in rapida successione. L’eco risale dal pozzo così forte da coprire quasi del tutto la seconda serie di colpi, che viene dall’alto del camino.
Io: «Dino?»
Voce: «No!»
La risposta arriva acuta e indignata, con la voce di una bambina.
Nella: «La lampada è intera?»
Io (tra sé): «La crepa sul vetro la sento ancora col dito. Finisce qui, proprio come prima… E io che faccio di sì con la testa. Mica può vedermi da lassù.»
Io: «È intera!»
Dal camino scende una candela in una gabbietta da uccelli. Livia l’ha fissata al fondo con un po’ di grasso del forno. Per seguire la discesa della gabbia Nella si sporge tanto che a metà strada una mano la prende per il colletto.
Dall’alto Livia cala anche una corda. Il capo arriva fino al ripiano.
! pg_olio=0
? [colore] Uso la candela per afferrare la corda e risalgo tenendo la lanterna sotto il braccio. -> pg_chiuso
? [eco] [animo bene] [se (presente.hilde | presente.renzo | presente.sera & protagonista!=sera | presente.fenwald & protagonista!=fenwald | presente.pizzik & protagonista!=pizzik | presente.kaelos & protagonista!=kaelos)] Lascio che gli altri risalgano per la corda. Alla bambina chiedo di contare le persone che escono. -> pg_chiuso {pg_segnale=risposta}
  La voce di Nella si fa più sicura a ogni numero. Per l’ultimo, da lassù le danno una mano tutti quanti.
```

#### `pg_chiuso` — La prima acqua pulita

*capitolo3/06-scarico.txt, riga 161.* Si arriva da: `pg_stridio`, `pg_richiamo`, `pg_ripresa`, `pg_silenzio`, `pg_crollo`, `pg_buio`. Porta a: `pg_vetro`.

```text
== pg_chiuso | luogo: collina | titolo: La prima acqua pulita
[se pg_scarico=travi] All’uscita del camino la polvere imbianca perfino i capelli. A metà della collina, dove prima il pendio scendeva diritto, ora c’è una conca con un filare di castagni tutti storti.
[se pg_scarico=leva & pg_via=camino] La scala del camino gira più volte intorno al pozzo. A metà salita già non si sente più la pompa e in cima, oltre gli ultimi pioli, si sente il vento tra i castagni.
[se pg_scarico=leva & pg_via=binari] Il binario di servizio risale fino alla garitta. Per tutto il tragitto la rotaia rimane ferma. Dalla miniera non arriva più un solo carrello.
Ai piedi della collina l’acqua che filtra dal fango comincia a scorrere limpida. Un uomo si china con le mani a coppa e Livia gli pianta uno stivale in mezzo al rivolo.
Livia: «Aspetta a bere! Se ti ammali anche tu, chi mi aiuta a portare a casa mio fratello?»
Dino: «Guarda che ci arrivo anche da solo.»
Al primo gradino della garitta Dino barcolla e porge il braccio alla sorella.
[se presente.hilde] Hilde: «Livia ha ragione. Ci vorrà qualche giorno perché il fiume porti via tutto lo sporco. E per chi ha già la febbre ci servono le erbe del Cerchio delle Querce.»
[se !presente.hilde] Livia: «Per la febbre mia madre mandava a prendere le erbe al Cerchio delle Querce. Bisogna passare da Velhaven. Se parti prima del caldo ti accompagno al bivio.»
? [colore] Cerco Nella per restituirle la lampada. -> pg_vetro
? [colore] [se pg_regola=parola] «Dino, hai tenuto la parola?» -> resta
  Dino: «Anche quando ho dovuto andare dietro al capanno mi sono portato la sedia.»
  Livia: «Non è vero. Ci ha provato, però.»
? [eco] Per la deposizione raccolgo due campioni d’acqua, uno a monte e uno a valle dello scarico. -> pg_vetro {+pg_saggio}
```

### capitolo3/07-paga.txt

#### `pg_vetro` — Il vetro nuovo

*capitolo3/07-paga.txt, riga 1.* Si arriva da: `pg_chiuso`. Porta a: `pg_consiglio`.

```text
== pg_vetro | luogo: paese | titolo: Il vetro nuovo
[se pg_salita_corda=1] Io (tra sé): «Ho ancora i palmi bruciati dalla corda. Meno male che la trave ha retto il tempo di tirarmi su.»
Nella arriva di corsa e si ferma a un passo dalla lampada. Tende la mano, col palmo in su.
Io: «Eccola qui. Guarda se la crepa è rimasta com’era.»
[se pg_olio=0] Nella: «L’olio però l’hai finito.»
[se pg_olio=0] Io: «Sì. Mi dispiace.»
[se pg_olio=0] Nella: «Non importa. Se ne mette dell’altro.»
[se pg_olio>0] Nella: «Aspetta che la giro… C’è ancora olio! E io che ne avevo messo via dell’altro per venirti a cercare.»
Berto riposa sul muretto della garitta, con la testa appoggiata all’intonaco. Nella gli porta la lampada e la tiene alta con tutte e due le mani perché il padre possa guardare il vetro senza doversi alzare.
Berto: «La facciamo aggiustare, adesso? Livia dice che è arrivato il vetro nuovo.»
Nella: «E poi come fai a sapere che sono io?»
Livia ha già tagliato a misura il vetro di ricambio. Nella lo prende per un angolo e col dito sporco di fuliggine ci disegna sopra un sette. Poi lo alza contro la luce e ripassa la gamba del sette, che da lontano si vede poco.
! -pg_lampada
? [colore] «Mi fai vedere come si mette il vetro senza che si rompa?» -> resta
  Berto e Nella cominciano a spiegare nello stesso momento. Quando se ne accorgono si fermano insieme. Al secondo tentativo succede la stessa cosa.
  Io: «Facciamo così. Nella mi spiega come si apre e tu, Berto, come si chiude.»
? [colore] Li lascio al loro lavoro. Porto i fogli alla pesa. -> pg_consiglio
? [eco] «Quel pezzo crepato lo posso tenere io?» -> pg_consiglio {pg_fiducia+1}
  Nella avvolge il vetro in una pagina di quaderno piena di sette su tutte e due le facciate.
```

#### `pg_consiglio` — La chiave della miniera

*capitolo3/07-paga.txt, riga 21.* Si arriva da: `pg_vetro`. Porta a: `pg_voto`.

```text
== pg_consiglio | luogo: pesa | titolo: La chiave della miniera
Alla pesa Ada fa posare la cassetta delle paghe sul piatto grande della bilancia. Su quello piccolo mette un peso per famiglia. Sta ancora cercando l’ultimo nella tasca del grembiule quando sul tavolo, in mezzo ai fogli, cade un grosso mazzo di chiavi.
Ada: «Prima dei soldi sistemiamo questa faccenda. A chi le do? Il sorvegliante ha lasciato qui anche la chiave della polveriera e in paese ci sono dei bambini che sanno arrivare fin sul tetto.»
[se pg_scarico=travi] Io: «Dalla pesa si vede fin dove ha ceduto la collina. Prima dell’autunno prossimo di scavare non se ne parla. A chi affidiamo il lavoro di chiudere le gallerie rimaste aperte?»
[se pg_scarico=leva] Berto si alza per parlare, ma dopo due parole gli prende la tosse. Nella gli spinge uno sgabello dietro le ginocchia.
[se pg_scarico=leva] Berto: «Le chiavi le teniamo noi che ci lavoriamo, se siete d’accordo. Possiamo cominciare a sistemare le rotaie all’aperto. Quello riesco a farlo anch’io. A scavare si torna quando sappiamo dove mettere lo scarto.»
// ↓ aggiunta (agganci.txt, riga 764)
[se fe_tara] Ada mostra le due pesate. «Quella che fa pagare la tassa pesa meno di chi non la vuole pagare.»
[se fe_cappello] I sette si mettono in fila per parlare. Ugo controlla che dal cappello siano usciti tutti i biglietti.
[se fe_anticipo] Dino: «Ada, alla sorella di Darun manca una moneta. Scrivi che l’ho visto io quando è stata presa.»
// ↑ fine aggiunta
[se lettura=1] Dino legge i nomi dei quattro che non torneranno al lavoro. Dopo l’ultimo lascia passare qualche istante prima di ripiegare il foglio, come se anche quassù aspettasse una risposta.
? [colore] «E se un giorno riaprite senza il permesso del Duca, che cosa rischiate?» -> resta
  Ada: «Alla prima vendita mi mandano un esattore a chiedere la parte del Duca. Per quel giorno voglio un registro con le pagine numerate. Vediamo se riescono a far sparire anche quelle.»
? [bivio] [animo caos] [se pg_scarico!=travi] «Mettiamo ai voti la proposta di Berto. Se chi lavora tiene anche la cassa, lo scriviamo davanti a tutti.» -> pg_voto {pietra=minatori}
? [bivio] [animo legge] [se pg_scarico=leva] «Quel che è successo al Verno può succedere di nuovo. Teniamola chiusa finché non arriva un’ispezione da fuori.» -> pg_voto {pietra=chiusa}
? [bivio] [se pg_scarico=travi] Propongo di affidare ad Ada le chiavi superstiti. Prima dell’inverno bisognerà mettere in sicurezza la collina. -> pg_voto
? [eco] [animo bene] [se pg_scarico=travi] Chiedo che la prima squadra pagata sia quella che riaprirà la strada alle case rimaste isolate. -> pg_voto {pg_fiducia+1}
```

#### `pg_voto` — Per alzata di mano

*capitolo3/07-paga.txt, riga 35.* Si arriva da: `pg_consiglio`, `ira_appello`. Porta a: `pg_paga`, `ira_appello`.

```text
== pg_voto | luogo: pesa | titolo: Per alzata di mano
[se visto.pg_voto] Ada tiene i fogli della riunione accanto alla cassetta delle paghe.
[se pietra=minatori & !visto.pg_voto] Alla proposta di affidare la miniera a chi ci lavora si alzano tutte le mani tranne quella di Ada. Per preparare le paghe le occorre qualcuno che le dia il cambio alla bilancia.
[se pietra=minatori & !visto.pg_voto] Livia si offre, purché le tengano acceso il forno. Ada alza la mano col mazzo di chiavi e fra gli applausi del cortile ne stacca una per Livia.
[se pietra=chiusa & !visto.pg_voto] Al primo voto passa la proposta di tenere chiusa la miniera fino all’ispezione. Berto però tiene la mano alzata. Vuole che si scriva chi va a chiedere l’ispezione e che si voti anche su quello. Al secondo voto sul foglio c’è il nome di Ada.
[se pietra=chiusa & !visto.pg_voto] Io: «La chiave si smonta? Allora i denti li prende Livia e il resto lo chiudiamo nella cassaforte della pesa. Per riaprire ci vorranno tutte e due.»
[se pietra=crollata & !visto.pg_voto] Livia segna sulla carta le case rimaste isolate. Ada prende in custodia le chiavi e chiude quella della polveriera sotto due serrature. Prima che finisca la riunione, al muro del forno è già appeso il primo turno di lavoro per sgombrare la strada.
[se pg_compito=firme & ha.pg_passaggio] Ada: «Ecco il foglio dei passaggi. Ho fatto firmare tutti quelli che hanno visto uscire i sette. Conta un po’ se ci sono tutti.»
[se pg_compito=ricerca] Dino: «Guarda dove hanno cambiato barca. Sono scesi al lavatoio. Se ne cerchi uno, chiedi del secondo battello, quello che non carica la biancheria.»
[se pg_compito=scorta] Livia: «Per accompagnare Berto fino a casa siamo già in tre. Se vuoi venire anche tu, sulla strada dei carri ti teniamo un posto.»
? [colore] [se pg_cassa=prova & ha.pg_anticipo] Mostro il sacchetto cucito. «Questo è un anticipo personale. Va tenuto fuori dalla divisione.» -> resta
  Dino: «È per Ghurla Tanesh. Se serve metterci un nome sotto, chiamate me.»
? [colore] [se pg_cassa=casa] Controllo con Livia dove resterà l’anticipo finché arriva Ghurla. -> resta
  Livia: «Nel barattolo vuoto della farina. Mia madre ci teneva i soldi per le feste e per fortuna mio fratello non ha mai imparato a fare la pasta.»
? [colore] «Ada, ci leggi cosa ha scritto il sorvegliante a proposito delle paghe?» -> pg_paga
? [colore] Chiedo che sia Dino ad aprire le buste davanti alle famiglie. -> pg_paga
// ↓ aggiunta (agganci.txt, riga 405)
? [svolta] [se devoto & (fede=ammonito | fede=disgrazia | fede=rinuncia)] Mi fermo al carro dei cambi. Voglio parlare del mio servizio. -> ira_appello {ira_dove=pg_voto}
// ↑ fine aggiunta
```

#### `pg_paga` — I soldi per tornare a casa

*capitolo3/07-paga.txt, riga 52.* Si arriva da: `pg_voto`. Porta a: `pg_distribuite`, `pg_riscosse`.

```text
== pg_paga | luogo: pesa | titolo: I soldi per tornare a casa | perla
Ugo ha disposto le sette buste in ordine di peso. Accanto alla più pesante ce n’è un’ottava, destinata a chi ha riportato in superficie i minatori.
Io: «Questa è vuota. Ada, quanto ha promesso il sorvegliante per il soccorso?»
Ada: «Tutto quello che c’è nella cassa. Ottanta monete d’oro.»
Io: «Ma quelle sono già nelle buste.»
Ada: «Appunto. Se le riscuoti tu, devo cancellare dal registro i pagamenti di oggi.»
Dino: «Anche il mio?»
Ada: «Anche il tuo, Dino. Per pagarti mi devono mandare altri soldi.»
Dino apre la bocca e la richiude. Cerca con gli occhi la sorella. Livia sta facendo il conto di quanti pani può mettere in forno con la farina rimasta. Li segna col gesso sul grembiule, uno per famiglia.
// ↓ aggiunta (agganci.txt, riga 838)
Uno dei sette indica ad Ada la guardia accanto alle buste. «È quello che ha portato via il letto a mia madre. Adesso fa la guardia alle nostre paghe?»
Ada abbassa la voce. «Ha giurato sull’altare del Padrone di eseguire gli ordini del capitano. Stamattina il capitano gli ha detto di tenere d’occhio i soldi.»
La guardia si volta. «Sua madre ha fatto bene a protestare. Nell’ordine c’era scritto di prendere anche il materasso. Il guanciale l’ho preso di mia iniziativa e il capitano mi ha tolto un mese di paga.»
// ↑ fine aggiunta
[se soldi=tenute] Io (tra sé): «Questo nodo lo riconosco. Lo fa Bastiano ai sacchetti della raccolta di Brel. Là almeno i soldi per il soccorso li avevano messi insieme le famiglie.»
[se soldi=debito & sp_grazia=0] Io (tra sé): «Se verso ottanta monete me ne restano settanta da pagare. Potrei tornare al banco senza aspettare ogni volta che se ne vada quello delle spugne.»
[se presente.renzo] Renzo: «Li ho già visti, fogli così. Cambiava il nome della compagnia. La riga in fondo era uguale.»
[se pg_fiducia>=2] Ugo: «Qui ho scritto quello che hai fatto per tirarci fuori. Questo resta nel libro, qualunque cosa decidi.»
? [colore] «Se non firmo niente che succede?» -> resta
  Ada: «Le ottanta monete tornano al palazzo come somma non reclamata. Preferirei non fargli questo regalo.»
? [svolta] [animo bene 2] «Firmo e restituisco ogni busta a chi ci trova scritto il suo nome. In cambio vi chiedo di testimoniare a corte.» -> pg_distribuite {paghe=rese}
? [colpa mestieri grave] [bivio] [animo male 2] «Riscuoto le ottanta monete. Mi prendo anche la responsabilità di portare al Duca la richiesta degli arretrati.» -> pg_riscosse {paghe=tenute, monete+80, ira_fatto=paghe}
```

#### `pg_distribuite` — Le firme in fondo

*capitolo3/07-paga.txt, riga 70.* Si arriva da: `pg_paga`. Porta a: `pg_baule`.

```text
== pg_distribuite | luogo: pesa | titolo: Le firme in fondo
Ada indica il punto dove firmare per tutte e ottanta le monete. Poi gira il foglio e sul retro, man mano che le buste passano di mano, scrive il nome di chi ritira la paga.
Berto mette la sua busta ancora chiusa in mano a Nella perché senta quanto pesa. La bambina se la porta all’orecchio per far tintinnare le monete. Alla terza scrollata Berto le ferma la mano e scioglie il laccio.
Berto: «Avevamo fatto un accordo. Alla prima paga un soldo per ogni sera che tenevi accesa la luce.»
Nella: «Anche se di giorno la spegnevo?»
Berto: «Di giorno avevi altro da fare.»
Dino ha già consegnato la busta a Livia. Alla pesa si presenta col foglio che ha appena dettato a Ugo.
Dino: «Al palazzo come ci devo andare vestito? Ho una giacca con una manica un po’ più corta dell’altra.»
Io: «A me interessa che racconti quello che hai visto. Alla manica pensiamo dopo.»
[se presente.sera & protagonista!=sera] Sera: «Se vuole gliela sistemo io. Alla mia giacca ho dovuto farlo da tutte e due le parti.»
? [colore] «Vieni con gli altri sei. Se fanno domande è bene che vi vedano tutti.» -> pg_baule
? [eco] Chiedo ad Ada di riservare un posto anche a chi accompagna Berto. -> pg_baule {pg_fiducia+1}
  Ada: «Ecco, ho segnato anche il posto in più. Adesso basta scrivere o stasera con questa mano non tengo il cucchiaio.»
```

#### `pg_riscosse` — Il silenzio della pesa

*capitolo3/07-paga.txt, riga 84.* Si arriva da: `pg_paga`. Porta a: `pg_baule`.

```text
== pg_riscosse | luogo: pesa | titolo: Il silenzio della pesa
Una per una le buste pesano poco. Tutte insieme tirano il fondo del sacco fino alle ginocchia. Il laccio è già stretto intorno all’apertura quando Berto si fa avanti.
Berto: «Scusa, quella con la B la puoi aprire un momento?»
Io: «Certo. Cosa c’è dentro?»
Berto fa scorrere un dito lungo il bordo della busta e tira fuori un pezzetto di carta piegato in quattro.
Berto: «Il conto delle ore. Se vado al palazzo a chiedere la paga e mi domandano quanti turni ho fatto, cosa gli faccio vedere?»
Rimette nella busta le monete che sono scivolate sul tavolo e la restituisce. Sulla porta Nella lo prende per mano e gli chiede qualcosa all’orecchio. Berto le mostra il foglietto.
[se presente.hilde] Hilde: «La richiesta per gli arretrati dove la tieni? Se ti succede qualcosa, la porto io al Duca.»
[se presente.renzo] Renzo resta a lungo con le mani sul tavolo a leggere la ricevuta. Quando rialza la testa, Berto e Nella sono già usciti.
? [colore] [animo legge] «Ada, voglio una copia della mia promessa. E un’altra da lasciare a chi non viene a corte.» -> pg_baule
  Ada: «Una a te e una alla pesa. Per il viaggio però dovrai arrangiarti.»
? [eco] [animo legge] Chiedo ai sette di fissare una data entro la quale ricevere una risposta. -> pg_baule {pg_regola=parola, pg_data=1}
  Dino: «Il giorno dopo il ballo. Tanto se la signora vuole la festa, prima di allora non ci sente.»
```

#### `pg_baule` — Il fondo che non pesa

*capitolo3/07-paga.txt, riga 98.* Si arriva da: `pg_riscosse`, `pg_distribuite`. Porta a: `pg_destinazione`.

```text
== pg_baule | luogo: pesa | titolo: Il fondo che non pesa
Per far scorrere sulla bilancia la cassetta ormai vuota bastano due dita. Eppure appena Ada la rimette al centro del piatto la lancetta va a fondo corsa e resta lì a tremare contro il fermo.
Ada: «Ecco perché ogni volta che il sorvegliante si portava dietro questa cassetta mi toccava rifare la tara.»
Io: «Prova a sollevare il feltro. Qui sotto c’è una maniglia.»
Sotto il rivestimento ce ne sono altre due. Ciascuna è al centro di un incavo nel legno, sagomato in modo da contenere un’arma.
Ada tira appena la prima maniglia e dal fondo spunta un palmo di lama. Intanto il legno si richiude sopra gli altri due incavi, che ricompaiono soltanto quando Ada lascia la presa.
Ugo: «Il baule del soccorso! Mio padre c’era, il giorno che l’hanno chiuso. Chi tira fuori qualcuno dalla miniera ha diritto di scegliere un’arma dell’officina.»
// ↓ aggiunta (agganci.txt, riga 1024)
[se divinita=ao | divinita=ao_classico] Ugo: «Aspetti un segno degli dèi per scegliere? Guarda che Ada non può stare piegata così fino a domani.»
[se divinita=ao | divinita=ao_classico] Io: «Aspetto che Ada tolga le dita. Ho visto quanto in fretta si richiude il legno.»
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 928)
[se credente & (pantheon=terre | pantheon=classico | pantheon=reami | pantheon=norrene | pantheon=greche | pantheon=egizie | pantheon=celtiche)] {nome} saluta l’officina secondo l’usanza della propria fede.
[se credente & pantheon=terre] Ugo: «Hai salutato l’officina come si fa qui in collina. Allora lo sai che quando prendi un ferro devi lasciare il posto pulito. Tieni lo straccio.»
[se credente & pantheon=classico] Ugo: «Quel saluto lo portò qui un vecchio soldato. In caserma, diceva, prima di scegliere un’arma si ringrazia chi l’ha tenuta in ordine. Per stavolta ringrazia Ada.»
[se credente & pantheon=reami] Ugo: «Ho visto che hai fatto il segno dei mercanti dei Reami. Puoi controllare il marchio anche senza tirare le maniglie. Ti presto lo specchietto.»
[se credente & pantheon=norrene] Ugo: «Ho riconosciuto il saluto dei fabbri del nord. Aspetta che ti prendo il pezzetto di corno. Per sentire come suona il ferro non batterci con la moneta, che si piega.»
[se credente & pantheon=greche] Ugo: «Gli armaioli delle isole prima di scegliere fanno come te. Pregano e poi si voltano per non vedere gli intarsi. Vuoi che ti copra le impugnature?»
[se credente & pantheon=egizie] Ugo: «Conosco quel gesto. Gli arcieri del grande fiume prima di toccare un’arma si lavano fino ai gomiti. Ada, mi passi la brocca?»
[se credente & pantheon=celtiche] Ugo: «I coltellinai delle isole verdi mi hanno insegnato il principio di quella benedizione. Mi scrivi come finisce? Te la tengo ferma io, la carta.»
// ↑ fine aggiunta
[se ha.pg_lettera] Io (tra sé): «Una fiamma con la punta in giù. Il marchio accanto al martello nella lettera di Valdoro era diverso.»
? [colore] «Se proviamo a tirare tutte le maniglie insieme?» -> resta
  Ugo: «Mio padre lo fece. È per quello che me lo ricordo. Gli uscì una scopa e gliela lasciarono tenere.»
? [bivio] Scelgo la spada corta +1 e la infilo nel fodero cucito col filo nero. -> pg_destinazione {pg_arma=spada, +pg_spada}
? [bivio] Estraggo l’arco corto +1. Provo la corda tendendola appena. -> pg_destinazione {pg_arma=arco, +pg_arco}
? [bivio] Prendo il martello leggero +1. Voglio sentire quanto pesa in mano. -> pg_destinazione {pg_arma=martello, +pg_martello}
// ↓ aggiunta (agganci.txt, riga 278)
? [colore] [se credente & culto=mestieri] Chiedo a Ugo di mostrarmi il marchio dell’officina. -> resta
  Ugo: «Qui sotto, dove il pollice lo consuma. Se la riporti fra dieci anni vedo subito quanto l’hai usata.»
? [colore] [se credente & culto=guerra] Provo il peso di ogni arma senza sfilarla dal baule. -> resta
  Ugo: «Col martello attento al polso. Il manico è corto e la testa pesa quanto quella del mio.»
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 773)
? [svolta] [se !fe_baule & (allineamento=legale_malvagio | allineamento=neutrale_malvagio | allineamento=caotico_malvagio)] [animo male 2] [colpa mestieri grave] Spingo Ugo contro il coperchio e spezzo il fermo. «Adesso mi tiri fuori anche la seconda arma.» -> pg_destinazione {fe_baule=1, ira_fatto=baule}
  Ada abbassa tutte e tre le maniglie. Ugo fa portare via il baule dalla squadra. «Il soccorso l’ho già scritto. Adesso aggiungo quello che hai fatto qui.»
// ↑ fine aggiunta
```

#### `pg_destinazione` — Prima che parta il carro

*capitolo3/07-paga.txt, riga 112.* Si arriva da: `pg_baule`. Porta a: `pg_ritorno`.

```text
== pg_destinazione | luogo: paese | titolo: Prima che parta il carro
[se ha.pg_spada] Quando la spada entra nel fodero, lungo la cucitura corre una sottile linea di luce. Si spegne appena l’elsa tocca il cuoio. Sull’impugnatura resta un puntino di brace.
[se ha.pg_arco] Io: «La corda vibra da sola. E il legno è caldo come se fosse appena uscito dalla forgia.»
[se ha.pg_martello] Io: «In mano pesa quanto un comune martello da cintura. Guarda invece cosa succede se lo appoggio sulla bilancia. La lancetta continua a girare!»
Sul gradino della casa delle lampade asciuga al sole una copia dei sette contratti.
Ada: «Di carta buona per una copia autentica ne avevo giusto un foglio. Fra poco passa la posta per il palazzo. Se invece vuoi mandarla al confine di Krathor c’è un mercante che parte oggi e si ferma a Valdoro a cambiare i muli.»
[se ha.contratti] Io: «L’originale con la firma di Orsola lo tengo io.»
[se paghe=rese] Ada: «I sette ti raggiungono a corte. Berto mi ha già chiesto il posto vicino allo sportello per poter allungare le gambe.»
[se paghe=tenute] Livia chiude le persiane della stanza dove riposano i minatori. Nessuno dei sette ha chiesto un posto sulla carrozza per il ballo.
[se !visto.sp_conto] Io (tra sé): «Il contratto indica la cassa numero diciassette e Rocca Veyra. A Sottoporto devo ancora scoprire chi l’ha ritirata.»
[se visto.sp_conto] Io (tra sé): «So chi ha ricevuto la cassa e chi ha ordinato il sale. Per il martello ho tempo fino al ballo. All’ospizio però aspettano le erbe del Cerchio.»
Dino: «Io la manderei a Urga Tanesh, a Krathor. L’anticipo di Darun spetta a sua sorella Ghurla, ma quando c’è da decidere per tutta la famiglia è Urga che parla a nome loro.»
? [eco] «Mandiamola a Urga Tanesh col mercante. La risposta me la faccia lasciare alla locanda di Valdoro.» -> pg_ritorno {pg_copia=clan}
? [eco] [animo legge] «Mandiamola a palazzo. Chiedete al postiglione di depositarla alla porta delle suppliche e di farsi dare il numero.» -> pg_ritorno {pg_copia=corte}
? [eco] [animo caos] «Ada, appendila qui alla pesa. Voglio che in paese tutti possano leggere chi ha firmato.» -> pg_ritorno {pg_copia=paese}
// ↓ aggiunta (agganci.txt, riga 769)
? [eco] [se !fe_forni] [animo caos] «Livia, invece di chiamare il messo faccio passare la copia da un forno all’altro. Mi presti la prima cesta?» -> pg_ritorno {fe_forni=1, pg_copia=paese}
  Ada numera le fermate. Livia lega la copia all’esterno della cesta, lontana dal pane caldo.
// ↑ fine aggiunta
```

#### `pg_ritorno` — I due carri

*capitolo3/07-paga.txt, riga 128.* Si arriva da: `ira_appello`, `pg_destinazione`. Porta a: `vg_ritorno`, `ira_appello`.

```text
== pg_ritorno | luogo: collina | titolo: I due carri
[se visto.pg_ritorno] I carri aspettano ancora sulla strada della collina.
[se pg_copia=clan & !visto.pg_ritorno] Mercante: «Lego il tubo alla cintura, così le carte restano con me anche quando cambio i muli. Al confine chiedo di Urga Tanesh.»
[se pg_copia=corte & !visto.pg_ritorno] Il postiglione timbra una striscia di cuoio e la taglia in due. A Rocca Veyra basterà presentare la metà con la tacca per ottenere il numero anche a sportello chiuso.
[se !fe_forni & pg_copia=paese & !visto.pg_ritorno] Al secondo colpo di martello arriva un bambino con una scala. Ada sposta i chiodi più in alto, dove il foglio si vedrà anche dal fondo della piazza.
[se pietra=crollata & !visto.pg_ritorno] La collina si assesta con un brontolio profondo. In un campo le galline si alzano in volo tutte insieme e per un po’ nessuno riprende a parlare.
[se pietra=minatori & !visto.pg_ritorno] La squadra del turno di giorno è già in cortile con un secchio di vernice. Per prima cosa coprono la scritta che vietava di sedersi.
[se pietra=chiusa & !visto.pg_ritorno] Livia si avvia al forno coi denti della chiave in tasca. Ada porta l’altra metà alla pesa.
// ↓ aggiunta (agganci.txt, riga 373)
[se protagonista=fede_buona] Io (tra sé): «Mando a Tea la notizia che abbiamo fermato lo scarico. Per il viaggio di Lino le raccomando ancora l’acqua della cisterna.»
[se protagonista=fede_neutra] Io (tra sé): «Sulla copia per Calcoporto ho lasciato i numeri dei caschi e cancellato i nomi che ne avevo ricavato. Chiederò alle famiglie un secondo segno.»
[se protagonista=fede_malvagia] Io (tra sé): «Sul foglio per la maestra scrivo dove ho sentito parlare il sale. Se mi chiede di chi fosse la voce, quella parte la tengo per me.»
// ↑ fine aggiunta
[se !visto.sp_conto] Sul carro per Brel le casse del ghiaccio sono foderate di paglia e sepolte nella segatura. Devono resistere per due giorni e mezzo di strada. Sulla tavoletta del carrettiere è segnato il giorno in cui Bice riproverà a tirare su la rete.
[se visto.sp_conto] Livia: «Ho mandato avanti un ragazzo con una coperta e la chiave della capanna, appena fuori Velhaven. Per arrivarci ci vuole più di un giorno. La prima notte ti tocca dormire per strada.»
Seduto sul timone di un carro, un uomo tenta di piegare una carta di Orèvia. Il vento gliela riapre in faccia. Dalla parte rimasta in vista, proprio sopra le montagne di Krathor, c’è il disegno di una balena.
// ↓ aggiunta (agganci.txt, riga 274)
[se pietra=crollata] Il carrettiere disegna col dito il giro nuovo sulla carta. «Per noi della Parentela Verde la strada bisogna insegnarla anche allo spirito del sentiero. Se no quello domani mi riporta davanti alla frana.»
[se pietra!=crollata] Il carrettiere stende la carta sul timone. «Noi della Parentela Verde gli facciamo vedere dove andiamo. Speriamo che col vento riesca a leggerla almeno lui.»
// ↑ fine aggiunta
? [colore] «Che ci fa una balena in montagna?» -> resta
  Il carrettiere ride. La balena l’ha disegnata sua figlia e lui ha promesso che la prossima volta che passa per quelle montagne guarda se c’è davvero.
  Finalmente riesce a girare il foglio. Sotto la balena c’è una bambina a cavallo, con un cannocchiale puntato verso il mare.
? [bivio] [se !visto.sp_conto] Controllo sulla carta la strada per Brel. Voglio arrivare al molo quando riprovano a tirare la rete. -> sp_banchina
? [colore] [se visto.sp_conto] Cerco sulla carta la strada per Velhaven e un posto dove passare la notte lungo il cammino. -> pg_campo
// ↓ aggiunta (agganci.txt, riga 45)
~ devia sp_banchina -> vg_ritorno
~ devia pg_campo -> vg_ritorno
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 408)
? [svolta] [se devoto & (fede=ammonito | fede=disgrazia | fede=rinuncia)] Mi fermo al carro dei cambi. Voglio parlare del mio servizio. -> ira_appello {ira_dove=pg_ritorno}
// ↑ fine aggiunta
```

#### `pg_campo` — Il posto accanto al fuoco

*capitolo3/07-paga.txt, riga 145.* Si arriva da: `ira_appello`. Porta a: `livello3`, `ira_appello`.

```text
== pg_campo | luogo: collina | titolo: Il posto accanto al fuoco | perla
Dopo la notte passata lungo la strada, a Velhaven resta ancora qualche ora di luce per trovare la capanna e fare legna. Al tramonto il fuoco è acceso sotto la tettoia di vimini. Nell’unico letto della capanna, al riparo dall’umidità, ci sono le sacche.
Io: «Per stanotte mi tengo la coperta e il posto più vicino al fuoco.»
// ↓ aggiunta (agganci.txt, riga 1151)
[se morti>=1 & bambini_morti=0] Io: «Penso ancora a chi è morto alla fontana. Mi chiedo se potevo arrivarci in tempo.»
[se morti>=1 & bambini_morti=0] Nessuno risponde. A {nome} va bene così.
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 955)
[se credente & divinita=selune] Io (tra sé): «Dalla tettoia vedo il punto in cui la luna sparisce dietro il colle. Selûne, se stanotte devo ritrovare la strada, fammi vedere almeno la curva del sentiero.»
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 378)
[se protagonista=fede_buona & incarico_fede=barca] Io (tra sé): «Rina mi ha fatto arrivare un involto a Velhaven. Lino e sua moglie sono tornati a Vela Bassa. Stavolta hanno fatto frittelle per tutta la barca. Le mie sono ancora buone.»
[se protagonista=fede_buona & incarico_fede=brande] Io (tra sé): «Rina scrive che Lino e sua moglie sono tornati a Vela Bassa. Le brande le hanno lasciate al molo per chi aspetta. Mi hanno mandato le frittelle nella padella, con preghiera di renderla.»
[se protagonista=fede_neutra & incarico_fede=coperto] Io (tra sé): «Chiudo il rapporto per Calcoporto. Il viso che somiglia a Elio resta coperto e senza nome. Allego le misure e i disegni dei bottoni. D’ora in poi prenderò anche le impronte delle mani.»
[se protagonista=fede_neutra & incarico_fede=confronto] Io (tra sé): «Chiudo il rapporto per Calcoporto. In piazza hanno riconosciuto Elio in dodici e ognuno per un motivo diverso. L’altro uomo resta senza nome. Alla prossima visita porto anche i disegni delle mani.»
[se protagonista=fede_malvagia & incarico_fede=restituito] Io (tra sé): «Scrivo a Nuto che gli abbuoniamo la seconda prova. Gli chiedo di provare la sala ogni mattina prima di affittarla e cancello dalla garanzia la parola “assoluto”. Sua sorella gli ha dato in affitto metà magazzino.»
[se protagonista=fede_malvagia & incarico_fede=annotato] Io (tra sé): «Nella relazione per Cava Muta segno che a Brel il silenzio si garantisce solo dopo una prova a sala vuota. Tengo per me il nome della nuova proprietaria. So già a chi offrire la metà asciutta del magazzino.»
// ↑ fine aggiunta
[se pg_copia=clan] Io (tra sé): «Lassù sul crinale c’è ancora un carro in viaggio. Chissà dov’è arrivato il mercante con la lettera per Urga.»
[se pg_sussurro=peso] Io (tra sé): «Da quando sono qui la voce sotto il sale mi lascia in pace. Adesso però mi si chiudono gli occhi. M’è caduto il pane nella cenere.»
[se nome_sale=1] Io (tra sé): «Ho sentito il mio nome. Veniva da quel secchio, eppure l’acqua è ferma… Per stanotte lo svuoto e lo tengo capovolto.»
[se pg_data=1] Io (tra sé): «Il giorno dopo il ballo. Lo scrivo sul margine del contratto. A Dino ho promesso una risposta per quel giorno.»
[se ha.pg_martello & pg_arma=martello] Il martello nuovo tiene fermo un angolo della carta. Gli altri si arricciano al calore del fuoco.
[se ha.pg_arco & pg_arma=arco] L’arco appeso ad asciugare sull’uscio proietta sul muro l’ombra di un ramo con tutte le foglie.
[se ha.pg_spada & pg_arma=spada] Sulla guardia della spada brilla ancora una piccola fiamma. Il cuoio dell’impugnatura è appena tiepido.
[se protagonista=sera & alba=detto] Io (tra sé): «Quando ho messo la chiave in mano a Madre Alba credevo che per me fosse finita lì. Adesso vorrei che fosse qui a sentire quello che sto per dire.»
[se presente.renzo] Renzo: «Chi fa il primo turno? Stavolta provo a dormire un po’. Se mi chiamate a metà notte vi do il cambio.»
[se presente.hilde] Hilde: «La prossima volta che in salita ti fischia il naso come sulla strada per la miniera, ti siedi un po’. Anche se manca poco. Intesi?»

[se perdita=no & (presente.hilde | presente.renzo | presente.sera & protagonista!=sera | presente.fenwald & protagonista!=fenwald | presente.pizzik & protagonista!=pizzik | presente.kaelos & protagonista!=kaelos)] Attorno al fuoco si stringono tutti sulla stessa carta. Uno tiene fermo un angolo, un altro avvicina la lampada e insieme ripercorrono col dito la strada da Brel.
[se bambini_morti>=1 & presente.hilde] Hilde: «Alla fontana ho continuato a contare i bambini. Il conto non mi tornava e l’ho rifatto. Da allora mi chiedo se potevo fare di più.»
[se bambini_morti>=1 & presente.renzo & !presente.hilde] Renzo: «Alla fontana li ho contati più volte. Ne mancava qualcuno. Continuo a chiedermi se potevo fare qualcosa di più.»
[se bambini_morti>=1 & presente.sera & protagonista!=sera & !presente.hilde & !presente.renzo] Sera: «Continuo a pensare a quando ho visto che mancava qualcuno vicino alla vasca. Mi sono fermata a contare anch’io. Forse se facevo ancora un passo riuscivo a prendere un’altra mano.»
[se bambini_morti>=1 & !presente.hilde & !presente.renzo & !(presente.sera & protagonista!=sera)] Io (tra sé): «Mi torna in mente la piazza di Brel. Provo a contare i passi che mi separavano dalla vasca. Ogni volta me ne viene uno in meno.»
// Riposo spostato a livello3, dopo l’ultima possibilità di veglia.
? [eco] [se bambini_morti>=1 & peso_colpa=no & presente.hilde] «C’ero anch’io, Hilde. Ce la portiamo in due.» -> resta {peso_colpa=divisa, fiducia_hilde+1}
  Hilde sposta la coperta per fare posto a {nome}. «Vieni qui che da quella parte tira vento.»
? [eco] [se bambini_morti>=1 & peso_colpa=no & presente.hilde] «Hilde, non è colpa tua.» -> resta {peso_colpa=tolta}
  Hilde: «Vorrei riuscire a dormire una notte senza rifare quel conto.»
? [eco] [se bambini_morti>=1 & peso_colpa=no & presente.hilde] «Sì, Hilde. Potevi arrivarci tu.» -> resta {peso_colpa=data, fiducia_hilde-1}
  Hilde ripiega la coperta e va a sedersi dall’altra parte del fuoco.
? [eco] [se bambini_morti>=1 & peso_colpa=no & presente.renzo & !presente.hilde] «C’ero anch’io, Renzo. Ce la portiamo in due.» -> resta {peso_colpa=divisa, fiducia_renzo+1}
  Renzo: «Allora se stanotte mi sveglio di nuovo ti chiamo. Ti va?»
? [eco] [se bambini_morti>=1 & peso_colpa=no & presente.renzo & !presente.hilde] «Renzo, non è colpa tua.» -> resta {peso_colpa=tolta}
  Renzo: «Anche a me, di giorno, sembra di no.»
? [eco] [se bambini_morti>=1 & peso_colpa=no & presente.renzo & !presente.hilde] «Sì, Renzo. Potevi arrivarci tu.» -> resta {peso_colpa=data, fiducia_renzo-1}
  Renzo abbassa la testa e si strofina a lungo la spalla dove di solito appoggia la cinghia della sacca.
? [eco] [se bambini_morti>=1 & peso_colpa=no & presente.sera & protagonista!=sera & !presente.hilde & !presente.renzo] «C’ero anch’io, Sera. Ce la portiamo in due.» -> resta {peso_colpa=divisa, fiducia_sera+1}
  Sera: «Le dispiace se resto qui con lei ancora un po’?»
? [eco] [se bambini_morti>=1 & peso_colpa=no & presente.sera & protagonista!=sera & !presente.hilde & !presente.renzo] «Sera, non è colpa sua.» -> resta {peso_colpa=tolta}
  Sera guarda le proprie mani. «È quello che direi a lei, se me lo chiedesse.»
? [eco] [se bambini_morti>=1 & peso_colpa=no & presente.sera & protagonista!=sera & !presente.hilde & !presente.renzo] «Sì, Sera. Poteva arrivarci lei.» -> resta {peso_colpa=data, fiducia_sera-1}
  Sera annuisce. Si alza per prendere altra legna anche se accanto al fuoco ce n’è ancora.
? [eco] [se disegno=copia & perdita=no] Salgo sulla collina prima che faccia buio. Vediamo chi aveva ragione sul mare. -> resta {mare=cercato}
  Io (tra sé): «Fin dove riesco a vedere ci sono altre colline. Sul retro del foglio le disegno tutte e in basso ci metto la capanna col fuoco acceso. Voglio vedere quanto spago ci vorrà per misurare tutte queste salite.»
? [eco] [se disegno=copia & perdita!=no] Porto il disegno sulla collina prima che faccia buio. -> resta {mare=cercato}
  Dalla cima si vedono altre colline, una dietro l’altra. {nome} le disegna sul retro del foglio. In basso, dove c’è ancora spazio, aggiunge la capanna e il fuoco acceso sotto la tettoia.
? [svolta] [animo bene, legge] [se protagonista=sera | classe=paladino] Davanti al fuoco faccio un giuramento. Proteggerò chi me lo chiede e non lo giudicherò prima di averlo ascoltato. -> pg_erbe {giuramento=saldo}
? [eco] [se protagonista=fenwald] Leggo ad alta voce la prima pagina scritta dalla mia allieva. Un tempo l’avrei firmata senza guardare. -> pg_erbe {pg_regola=aiuto}
  Io: «Un momento, questo conto è sbagliato. A chi avranno tolto la paga per far tornare la somma?»
? [eco] [se protagonista=pizzik & (presente.hilde | presente.renzo | presente.sera & protagonista!=sera | presente.fenwald & protagonista!=fenwald | presente.pizzik & protagonista!=pizzik | presente.kaelos & protagonista!=kaelos)] Tiro fuori il mazzo e propongo una partita in cui si vince il diritto di dormire un’ora di più. -> pg_erbe {pg_regola=aiuto}
  Voce: «E quelle nella manica?»
  {nome} si rimbocca le maniche davanti a tutti.
? [eco] [se protagonista=kaelos] Controllo le firme una per una prima di ripiegare la carta. «Sono sette nomi. Li voglio tutti giusti.» -> pg_erbe {pg_regola=parola}
? [colore] Mi preparo per la prima guardia. Domattina vorrei dormire almeno finché è pronta la colazione. -> pg_erbe {pg_regola=libero}
// ↓ aggiunta (agganci.txt, riga 16)
~ devia pg_erbe -> livello3
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 411)
? [svolta] [se devoto & (fede=ammonito | fede=disgrazia | fede=rinuncia)] Prima di congedare i carri chiedo di finire qui il mio servizio. Ho ancora tutta la notte. -> ira_appello {ira_dove=pg_campo}
// ↑ fine aggiunta
```

#### `pg_erbe` — Prima che si alzi la nebbia

*capitolo3/07-paga.txt, riga 196.* Si arriva da: `livello3`.

```text
== pg_erbe | luogo: collina | titolo: Prima che si alzi la nebbia | fine
All’alba, sulla soglia della capanna, aspetta un cane con un orecchio dritto e l’altro ripiegato in avanti. Al primo movimento sotto la coperta si avvicina al fuoco ormai spento e posa sul bordo della coperta un mazzetto di fiori bianchi.
Io: «Me li hai portati tu? Fammi vedere… Sono legati con un filo di lana. Qualcuno ci ha messo una gran cura, ha tagliato i due capi proprio alla stessa altezza.»
[se pg_regola=aiuto & (presente.hilde | presente.renzo | presente.sera & protagonista!=sera | presente.fenwald & protagonista!=fenwald | presente.pizzik & protagonista!=pizzik | presente.kaelos & protagonista!=kaelos)] Il cane provvede a svegliare il resto della compagnia. Entra di corsa nella capanna e salta sul letto di legno dove sono ammucchiate le sacche. Una delle assi cede sotto il suo peso. Il tonfo fa scappare gli uccelli dalla tettoia.
[se pg_regola=parola] Sul margine del foglio ripiegato la sera prima è rimasta l’impronta di una zampa sporca di sale.
[se pg_regola=libero] Nel cielo si vede ancora l’ultima stella. Il cane alza il naso e annusa il vento umido che arriva dalla palude.
[se giuramento=saldo] Sul rovescio della coperta c’è una piccola quercia ricamata. Il cane mette una zampa sul tronco e spinge avanti la stoffa.
[se peso_colpa=divisa] Chi ha parlato della fontana ieri sera ha fatto anche l’ultimo turno di guardia per lasciar dormire {nome}.
[se peso_colpa=tolta] Chi ieri sera parlava della fontana è in piedi da prima dell’alba e ha già messo a scaldare l’acqua.
[se peso_colpa=data] Accanto alla porta, lontana dalle altre, c’è già pronta la sacca di chi ieri sera ha parlato della fontana.
Dalla strada di Velhaven arriva un richiamo lungo e basso. Dietro i salici si muove qualcosa di grosso. A una a una le fronde si piegano fino a toccare l’acqua.
Il cane balza in piedi e si infila nella nebbia scodinzolando.
// ↓ aggiunta (agganci.txt, riga 25)
~ epilogo 3 | sp_piazza, sp_carte, sp_passaggio, pg_chiave, pg_ferri, pg_buste, pg_destino, pg_luce, pg_brel
// ↑ fine aggiunta
```

### Scene in più, scritte in altri file

#### `livello3` — Alla fine della giornata

*agganci.txt, riga 19.* Si arriva da: `pg_campo`. Porta a: `pg_erbe`.

```text
== livello3 | luogo: collina | titolo: Alla fine della giornata
[se !ira_sonno] ! riposo lungo
! ira_sonno=0
@livello 3
-> pg_erbe
```

#### `pg_turnisti` — Il turno si difende

*agganci.txt, riga 100.* Si arriva da: `pg_allarme`. Porta a: `pg_frenata`, `pg_corsa`, `pg_riparo`, `pg_richiamo`.

```text
== pg_turnisti | luogo: rotaie | titolo: Il turno si difende
@battaglia binari -> vinta: pg_frenata | persa: pg_corsa | fuga: pg_corsa | sbarra: pg_riparo | appello: pg_richiamo
```

#### `pg_frenata` — Il turno si difende

*agganci.txt, riga 103.* Si arriva da: `pg_turnisti`. Porta a: `pg_riparo`.

```text
== pg_frenata | luogo: rotaie | titolo: Il turno si difende
{nome} aziona il freno di emergenza. La grata cade tra il gruppo e i binari.
-> pg_riparo
```

#### `pg_rincorsa` — Il richiamo della ruota

*agganci.txt, riga 110.* Si arriva da: `pg_stridio`. Porta a: `pg_ripresa`, `pg_richiamo`.

```text
== pg_rincorsa | luogo: rotaie | titolo: Il richiamo della ruota
@battaglia binari -> vinta: pg_ripresa | persa: pg_ripresa | fuga: pg_ripresa | sbarra: pg_ripresa | appello: pg_richiamo
```

#### `pg_ripresa` — Il richiamo della ruota

*agganci.txt, riga 113.* Si arriva da: `pg_rincorsa`. Porta a: `pg_chiuso`.

```text
== pg_ripresa | luogo: rotaie | titolo: Il richiamo della ruota
! pg_morti=allarme, pg_via=camino
-> pg_chiuso
```

#### `pg_ponte` — Una spada molto lunga

*agganci.txt, riga 120.* Si arriva da: `pg_lama`. Porta a: `pg_quiete`, `pg_ritirata`, `pg_leva`.

```text
== pg_ponte | luogo: paratoia | titolo: Una spada molto lunga
@battaglia pozzo -> vinta: pg_quiete | persa: pg_ritirata | fuga: pg_ritirata | ruota: pg_leva
```

#### `pg_ritirata` — Una spada molto lunga

*agganci.txt, riga 123.* Si arriva da: `pg_ponte`. Porta a: `pg_travi`, `pg_rinuncia`.

```text
== pg_ritirata | luogo: paratoia | titolo: Una spada molto lunga
[se ritirata] -> pg_travi
-> pg_rinuncia
```

#### `pg_quiete` — Una spada molto lunga

*agganci.txt, riga 127.* Si arriva da: `pg_ponte`. Porta a: `pg_leva`, `pg_travi`, `pg_rinuncia`.

```text
== pg_quiete | luogo: paratoia | titolo: Una spada molto lunga
Sulla passerella non si muove più nulla.
! pg_guardia=caduta
? [colore] Raggiungo la ruota della paratoia e provo a chiudere il flusso. -> pg_leva
? [bivio] Scendo ai sostegni di legno per capire dove far cadere la volta senza farla cadere su di noi. -> pg_travi
? [colore] [se !ritirata] Lascio il lavoro a metà per riprendere fiato. La vasca continuerà a svuotarsi nel fiume. -> pg_rinuncia

// Capitolo 1
```

#### `fe_letto` — Il letto dell’officina

*agganci.txt, riga 249.* Si arriva da: `pg_paese`. Porta a: `pg_paese`.

```text
== fe_letto | luogo: paese | titolo: Il letto dell’officina
Livia solleva un lembo della coperta e dal letto rotola giù una tenaglia. Il fabbro la raccoglie prima che le cada su un piede.
Io: «Quanta roba c’è lì sotto?»
«Sette ferri. Quando uno va a lavorare in collina mi lascia qualcosa da aggiustare. Così quando torna sa dove trovarmi.»
Io: «E per aggiustarli li tiene al caldo?»
Livia: «Il letto lo tiene caldo per Brando. Dovrebbe dormirci chi si ammala sul lavoro. Chiedigli da quanto tempo dorme sulla panca.»
Il fabbro scopre il cuscino. Sul manico di ogni ferro è legato un cartellino con un nome.
«Se li appendo alla parete ci mettono davanti i cappotti e quando entra qualcuno mi tocca spostare tutto per vedere chi manca.»
? [colore] Gli tengo la scala e gli passo i ferri perché li appenda sopra i cappotti. -> pg_paese
  Livia rimette a posto il cuscino. Il fabbro si siede sulla panca per togliersi gli stivali.
? [colore] Gli faccio posto sul davanzale. «Da qui può leggerli anche chi passa fuori.» -> pg_paese
  Il fabbro gira i cartellini verso la strada e stende la coperta sul letto vuoto.
```

#### `ira_appello` — Chi risponde di me

*agganci.txt, riga 414.* Si arriva da: `pg_voto`, `pg_campo`, `pg_ritorno`, `pg_paese`, `ira_esito`, `ira_prova`, `ira_errore`, `ira_rito`, `ira_cambio`, `ira_garanti`, `ira_turno`, `ira_riparo`. Porta a: `ira_riparo`, `ira_rito`, `ira_garanti`, `ira_cambio`, `ira_prova`, `ira_esito`, `letti`, `ultima_sera`, `sp_colazione`, `sp_mercato`, `sp_partenza`, `pg_paese`, `pg_voto`, `pg_ritorno`, `pg_campo`.

```text
== ira_appello | luogo: fe_carro | titolo: Chi risponde di me
[se ira_esito_fede=no & fede=ammonito] ! ira_passo=0
[se ira_esito_fede=no & fede=ammonito] ! ira_errori=0
[se ira_esito_fede=grazia] ! fede grazia
[se ira_esito_fede=pelor] ! nuovo dio pelor
[se ira_esito_fede=nerull] ! nuovo dio nerull
[se ira_esito_fede=fharlanghn] ! nuovo dio fharlanghn
[se ira_esito_fede=hextor] ! nuovo dio hextor
! ira_esito_fede=no
[se ira_segno=1 & fede=grazia] Io (tra sé): «Quando chiudo la mano sento ancora il bordo della vecchia insegna sul palmo.»
[se fede=ammonito & culto=luce] Io (tra sé): «La lampada si riflette sulla fibbia e sulla tazza. Sul mio simbolo non vedo più la fiamma.»
[se fede=ammonito & culto=guerra] Io (tra sé): «La fibbia batte due volte contro il petto anche se resto immobile.»
[se fede=ammonito & culto=legge] Io (tra sé): «Sul bordo del simbolo è rimasta l’impronta rovesciata di un sigillo.»
[se fede=ammonito & culto=natura] Io (tra sé): «Una goccia d’acqua dolce ha lasciato un cerchio di sale sul metallo.»
[se fede=ammonito & culto=viaggio] Io (tra sé): «Ogni volta che raddrizzo il laccio il simbolo torna a puntare verso la strada che ho appena fatto.»
[se fede=ammonito & culto=sapere] Io (tra sé): «Ho pulito le incisioni e si sono di nuovo riempite di gesso.»
[se fede=ammonito & culto=fortuna] Io (tra sé): «Ho appoggiato il simbolo di taglio sulla panca. È ancora in equilibrio.»
[se fede=ammonito & culto=mestieri] Io (tra sé): «Ogni volta che lo tocco mi resta sul pollice una striscia di limatura.»
[se fede=ammonito & culto=morte] Io (tra sé): «Il mio simbolo ha preso il freddo della pietra bagnata. Non riesco a scaldarlo fra le mani.»
[se fede=ammonito & culto=tenebra] Io (tra sé): «Ho sollevato il simbolo. La sua ombra è rimasta sulla camicia.»
[se ira_dove=letti | ira_dove=ultima_sera] Tea: «Al lavatoio trovi chi porta i panni e chi fa il giro dei malati. Se hai un conto da chiudere, qui sanno da chi mandarti.»
[se ira_dove=sp_colazione | ira_dove=sp_partenza] Tea: «Ho fermato il carro dei cambi. Prima di partire ritirano le ricevute per il porto e le case di collina.»
[se ira_dove=sp_mercato] Bice: «Il carro parte quando hanno finito di contare le ore. Se vuoi parlare con chi garantisce per il turno, ti tengo il posto.»
[se ira_dove=pg_paese | ira_dove=pg_voto | ira_dove=pg_ritorno] Livia: «Il carro che porta il pane va anche a Brel. Se devi rendere qualcosa a qualcuno, ti presento chi fa le consegne.»
[se ira_dove=pg_campo] Sotto la tettoia di Velhaven il capo dei carri apre la cassetta degli incarichi. «C’è tempo fino al cambio. Se dobbiamo tornare indietro ti accompagno io. Gli altri ci aspettano qui.»
[se fede=ammonito & ira_fatto=rammendo] Io (tra sé): «Ho preso la moneta che il cliente doveva a Tessa per l’orlo della giacca.»
[se fede=ammonito & ira_fatto=ago] Io (tra sé): «Ho spezzato l’ago di Tessa per farmi fare un rammendo gratis.»
[se fede=ammonito & ira_fatto=vetro] Io (tra sé): «Ho spinto i bicchieri di Bastiano giù dal banco per sentirli andare in pezzi.»
[se fede=ammonito & ira_fatto=tea] Io (tra sé): «Ho chiesto a Tea di curarmi gratis per tacere dell’acqua del fiume.»
[se fede=ammonito & ira_fatto=nina] Io (tra sé): «Ho preso una moneta per nascondere a Nina che insieme al pane vendevano il suo voto.»
[se fede=ammonito & ira_fatto=cintura] Io (tra sé): «Ho fatto pagare al capo della banda la libertà con la sua cintura.»
[se fede=ammonito & ira_fatto=pugno] Io (tra sé): «Ho dato un pugno a Baffo quando aveva già posato la spada.»
[se fede=ammonito & ira_fatto=guscio] Io (tra sé): «Ho spezzato gli aghi della moglie del ricettatore per costringerlo a darmi un nome.»
[se fede=ammonito & ira_fatto=tazza] Io (tra sé): «Ho sporcato l’acqua di Livia con la fuliggine per venderle un filtro.»
[se fede=ammonito & ira_fatto=mulo] Io (tra sé): «Ho rimesso il basto al mulo pur avendo visto il solco sulla spalla.»
[se fede=ammonito & ira_fatto=anticipo] Io (tra sé): «Ho preso una moneta dall’anticipo che Darun aveva lasciato a sua sorella.»
[se fede=ammonito & ira_fatto=baule] Io (tra sé): «Ho spinto Ugo contro il baule e rotto il fermo per prendermi due armi.»
[se fede=ammonito & ira_fatto=quietanza] Io (tra sé): «Ho cercato di cambiare di nascosto il nome di chi doveva pagare la cassa di sale.»
[se fede=ammonito & ira_fatto=stima] Io (tra sé): «Ho mostrato al ricettatore il bronzo di un annegato per farmi fare un prezzo.»
[se fede=ammonito & ira_fatto=bronzi] Io (tra sé): «Ho venduto le due monete che gli annegati portavano al collo.»
[se fede=ammonito & ira_fatto=compleanno] Io (tra sé): «Ho aggiunto la mia data di nascita alle date sul muro della conca.»
[se fede=ammonito & ira_fatto=colonna] Io (tra sé): «Ho cancellato una colonna di date senza lasciarne copia.»
[se fede=ammonito & ira_fatto=porta] Io (tra sé): «Ho lasciato aperta la porta della conca perché si accorgessero del nostro passaggio.»
[se fede=ammonito & ira_fatto=smorfia] Io (tra sé): «Ho finto di restarci male prima di scoprire la carta per suggerire a Ghigo la mia mano.»
[se fede=ammonito & ira_fatto=banditi] Io (tra sé): «Ho offerto ai banditi di dire alla pattuglia che la strada era libera.»
[se fede=ammonito & ira_fatto=parola] Io (tra sé): «Ho detto a Bastiano che il venditore di spugne mi mandava a controllare la parola d’ordine.»
[se fede=ammonito & ira_fatto=drago & !visto.sp_scoperto] Io (tra sé): «Ho svegliato il drago fingendo di aver sbagliato il conto per far vincere Ghigo.»
[se fede=ammonito & ira_fatto=drago & visto.sp_scoperto] Io (tra sé): «Ho cercato di svegliare il drago fingendo di aver sbagliato il conto. Ghigo se n’è accorto in tempo.»
[se fede=ammonito & ira_fatto=cucchiaio] Io (tra sé): «Ho lasciato che Ghigo vedesse la secca nel riflesso del cucchiaio.»
[se fede=ammonito & ira_fatto=murena] Io (tra sé): «Ho raccontato a Ghigo che la Murena mi aveva chiesto di perdere apposta.»
[se fede=ammonito & ira_fatto=ivo] Io (tra sé): «Ho approfittato del braccio incastrato di Ivo per portare il suo registro alla Murena.»
[se fede=ammonito & ira_fatto=catena] Io (tra sé): «Ho preso la catena del cartello lasciando senza indicazioni chi doveva tornare in paese.»
[se fede=ammonito & ira_fatto=piccone] Io (tra sé): «Ho attaccato il minatore che mi offriva il piccone per chiedermi il cambio.»
[se fede=ammonito & ira_fatto=paghe] Io (tra sé): «Ho riscosso le ottanta monete che spettavano ai sette minatori.»
[se fede=ammonito & ira_fatto=no & ira_segno=1] Io (tra sé): «Ho preso il nuovo impegno. Il garante aspetta che faccia il primo turno con lui.»
[se fede=ammonito & classe=paladino] Io (tra sé): «Finché non rimedio non potrò incanalare il potere {dio:di}.»
[se fede=ammonito & classe!=paladino] Io (tra sé): «Per ora la mia preghiera arriva debole. Tornerà piena quando avrò fatto quello che devo.»
[se fede=disgrazia] Il capo dei carri osserva il simbolo spento. «Con quello al collo prima bastava la tua parola. Se vuoi tornare in grazia mi occorre la ricevuta di chi ha subito il danno. Se cerchi un altro dio ti presento i garanti.»
[se fede=rinuncia] Io (tra sé): «La cicatrice sul palmo è ancora lì. Posso usare i trucchetti. Per gli altri incantesimi dovrò aspettare il voto.»
? [bivio] [se fede=ammonito] Restituisco subito quanto devo, anche se occorre tutta la mia borsa, e faccio il turno di chi ha subito il torto. Rinuncio al prossimo riposo lungo. -> ira_riparo {ira_sonno=1}
? [bivio] [se fede=disgrazia & ira_passo=0] Mi impegno a restituire subito quanto devo, anche se occorre tutta la mia borsa. Per la differenza lavorerò. -> ira_riparo
? [bivio] [se fede=disgrazia & ira_passo=1] Mostro la ricevuta e scelgo a cosa rinunciare. -> ira_riparo
? [bivio] [se fede=disgrazia & ira_passo=2] Riprendo il rito davanti al testimone. -> ira_rito
? [svolta] [se fede=disgrazia] Prima di rinunciare {dio:a} voglio conoscere chi può garantire per me. -> ira_garanti
? [bivio] [se fede=rinuncia & ira_passo=1] Raggiungo chi mi deve dare il cambio. -> ira_cambio
? [bivio] [se fede=rinuncia & ira_passo=2] Mi presento per la prova del nuovo culto. -> ira_prova
? [bivio] [se fede=rinuncia & ira_passo=3] Sono qui per pronunciare il voto. -> ira_esito
? [colore] [se ira_dove=letti] Per ora torno alle mie cose. -> letti
? [colore] [se ira_dove=ultima_sera] Per ora torno alle mie cose. -> ultima_sera
? [colore] [se ira_dove=sp_colazione] Per ora torno alle mie cose. -> sp_colazione
? [colore] [se ira_dove=sp_mercato] Per ora torno alle mie cose. -> sp_mercato
? [colore] [se ira_dove=sp_partenza] Per ora torno alle mie cose. -> sp_partenza
? [colore] [se ira_dove=pg_paese] Per ora torno alle mie cose. -> pg_paese
? [colore] [se ira_dove=pg_voto] Per ora torno alle mie cose. -> pg_voto
? [colore] [se ira_dove=pg_ritorno] Per ora torno alle mie cose. -> pg_ritorno
? [colore] [se ira_dove=pg_campo] Per ora torno alle mie cose. -> pg_campo
```

#### `ira_riparo` — La ricevuta

*agganci.txt, riga 491.* Si arriva da: `ira_appello`, `ira_riparo`. Porta a: `ira_riparo`, `ira_esito`, `ira_rito`, `ira_appello`.

```text
== ira_riparo | luogo: fe_carro | titolo: La ricevuta
! ira_caso=no
[se ira_passo=0 & (ira_fatto=anticipo | ira_fatto=rammendo | ira_fatto=nina) & monete<1] ! ira_caso=senza
[se ira_passo=0 & ira_fatto=bronzi & moneta_chi=io] ! ira_caso=ricomprati
[se ira_passo=0 & ira_fatto=paghe & paghe=tenute & monete<80] ! monete=0
[se ira_passo=0 & ira_fatto=paghe & paghe=tenute & monete>=80] ! monete-80
[se ira_passo=0 & ira_fatto=paghe & paghe=tenute] ! paghe=rese
[se ira_passo=0 & ira_caso=senza] Io: «Adesso non ho nemmeno una moneta. Farò un turno di lavoro per guadagnarla e, appena l’avrò, la restituirò.»
[se ira_passo=0 & (ira_fatto=anticipo | ira_fatto=rammendo | ira_fatto=nina) & monete>=1] ! monete-1
[se ira_passo=0 & ira_caso=ricomprati] Io: «Ho ricomprato le due monete di bronzo. Le consegno al becchino perché le rimetta al collo dei due morti prima della sepoltura.»
[se ira_passo=0 & ira_fatto=bronzi & ira_caso!=ricomprati] Io: «Chiedo al becchino di ritirare i due bronzi per la sepoltura. Il banco pretende trenta monete per la coppia. Sul conto faccio segnare soltanto quanto resta da pagare e lavoro per la differenza.»
[se ira_passo=0 & ira_fatto=bronzi & moneta_chi=vendute & monete<30] ! monete=0
[se ira_passo=0 & ira_fatto=bronzi & moneta_chi=vendute & monete>=30] ! monete-30
[se ira_passo=0 & ira_fatto=bronzi & (moneta_chi=vendute | moneta_chi=io)] ! moneta_chi=morti
[se ira_passo=0 & ira_fatto=rammendo & sorte.tessa!=morta & ira_caso!=senza] Io: «Porto a Tessa la moneta dell’orlo e vado con lei dal cliente. Gli dico chi ha fatto il lavoro e gli mostro il punto sull’orlo.»
[se ira_passo=0 & ira_fatto=rammendo & sorte.tessa=morta & ira_caso!=senza] Io: «Porto ai figli di Tessa la moneta dell’orlo e vado con loro dal cliente. Gli dico chi ha fatto il lavoro e gli mostro il punto sull’orlo.»
[se ira_passo=0 & ira_fatto=rammendo & sorte.tessa!=morta & ira_caso=senza] Io: «Appena avrò guadagnato la moneta dell’orlo, la porterò a Tessa e andrò con lei dal cliente.»
[se ira_passo=0 & ira_fatto=rammendo & sorte.tessa=morta & ira_caso=senza] Io: «Appena avrò guadagnato la moneta dell’orlo, la porterò ai figli di Tessa e andrò con loro dal cliente.»
[se ira_passo=0 & ira_fatto=ago & sorte.tessa!=morta & sorte.cordaio!=morta] Io: «Il cordaio si occupa del conto. Io vado con Tessa a scegliere un ago della misura giusta e le tengo la rete finché recupera il lavoro che le ho fatto perdere.»
[se ira_passo=0 & ira_fatto=ago & sorte.tessa!=morta & sorte.cordaio=morta] Io: «Vado con Tessa a scegliere un ago della misura giusta e le tengo la rete finché recupera il lavoro che le ho fatto perdere.»
[se ira_passo=0 & ira_fatto=ago & sorte.tessa=morta] Io: «Vado con i figli di Tessa a scegliere un ago della misura giusta e tengo loro la rete finché recuperano il lavoro che ho fatto perdere alla madre.»
[se ira_passo=0 & ira_fatto=vetro] Io: «A Bastiano serve qualcuno che vada dal vetraio. Ritiro io i bicchieri del suo ordine e gli pulisco il banco, fin dentro le fessure dove sono finite le schegge.»
[se ira_passo=0 & ira_fatto=tea] Io: «Ritiro la richiesta davanti a Tea e a Giusto. Poi faccio con lei il giro dei dodici malati e porto su dalla cisterna tutta l’acqua che serve.»
[se ira_passo=0 & ira_fatto=nina & ira_caso!=senza] Io: «Rendo la moneta al banco e faccio scrivere sulla ricevuta che il voto appartiene a Nina Mestolo. Le mando la copia a Panperso con la mia firma.»
[se ira_passo=0 & ira_fatto=nina & ira_caso=senza] Io: «Appena avrò guadagnato la moneta, la renderò al banco e farò scrivere sulla ricevuta che il voto appartiene a Nina Mestolo.»
[se ira_passo=0 & ira_fatto=cintura] Io: «Rimando a Baffo la cintura col primo carro per il passo. Alla ragazza della balestra consegno una ricevuta in cui ammetto di avergli imposto il pedaggio.»
[se ira_passo=0 & ira_fatto=pugno] Io: «Vado alla ronda e faccio mettere a verbale che Baffo si era già arreso. Gli porto le bende e mi offro di fare il suo lavoro fino a quando si rimette.»
[se ira_passo=0 & ira_fatto=guscio & !visto.sp_premio] Io: «Chiedo alla guardia di destinare al risarcimento le quindici monete che devo. Ritaglio due valve di stoffa e ricucio il portaghi per la moglie del ricettatore.»
[se ira_passo=0 & ira_fatto=guscio & visto.sp_premio] Io: «Chiedo alla guardia di comprare gli aghi col denaro trattenuto dalla scorta. Ritaglio due valve di stoffa e ricucio il portaghi per la moglie del ricettatore.»
[se ira_passo=0 & ira_fatto=tazza] Io: «Lavo la tazza di Livia e ripeto la prova alla pesa davanti ai suoi due testimoni. Mostro dove avevo nascosto la fuliggine e come l’ho fatta cadere nell’acqua.»
[se ira_passo=0 & ira_fatto=mulo] Io: «Porto io il carico del carrettiere. Poi aiuto il garzone a imbottire la cinghia e sposto la mangiatoia dove il mulo si ferma a riposare.»
[se ira_passo=0 & ira_fatto=anticipo & ira_caso!=senza] Io: «Rimetto una moneta nella busta per Ghurla Tanesh. Chiedo a Dino di rifare il conto davanti a Livia e ricucio io la manica che ha scucito per custodirla.»
[se ira_passo=0 & ira_fatto=anticipo & ira_caso=senza] Io: «Appena avrò guadagnato la moneta, la rimetterò nella busta per Ghurla Tanesh.»
[se ira_passo=0 & ira_fatto=baule] Io: «Mi presento ad Ada perché aggiunga la mia deposizione a quella di Ugo. In officina preparo un fermo nuovo e resto a provarlo con la squadra finché si apre una sola custodia alla volta.»
[se ira_passo=0 & ira_fatto=quietanza] Io: «Chiedo al vettore e al garzone di rileggere con me la quietanza. Dichiaro al mercante quale parola ho cercato di sostituire e preparo una copia fedele per ciascuno.»
[se ira_passo=0 & ira_fatto=stima] Io: «Ritiro l’offerta al banco delle ostriche. Consegno al becchino il disegno dei due bronzi e gli indico dove cercarli, così le famiglie potranno riconoscerli.»
[se ira_passo=0 & ira_fatto=compleanno] Io: «Mostro a Tea dove ho aggiunto il mio compleanno. Cancello soltanto le cifre scritte da me e le lascio una copia della colonna corretta.»
[se ira_passo=0 & ira_fatto=colonna] Io: «Con Tea ricopio le colonne rimaste per chi verrà a consultarle. Al posto delle date perdute lascio uno spazio bianco e firmo una nota che spiega come sono andate perse.»
[se ira_passo=0 & ira_fatto=porta] Io: «Avverto Tea che chi torna alla conca può seguire le nostre tracce fino all’ospizio. Richiudo la porta e faccio la guardia alle scale mentre lei avverte il turno di notte.»
[se ira_passo=0 & ira_fatto=smorfia] Io: «Mi siedo davanti a Ghigo e gli mostro quando ho fatto la smorfia per attirare la sua attenzione sulla secca. Gli lascio scegliere chi mescola per la rivincita.»
[se ira_passo=0 & ira_fatto=banditi] Io: «Indico alla pattuglia il punto in cui i banditi hanno messo il carro di traverso. Torno al bivio e avverto i viandanti finché arriva la guardia.»
[se ira_passo=0 & ira_fatto=parola] Io: «Riunisco Bastiano e il venditore di spugne e ammetto che la verifica era una mia invenzione. Faccio il giro degli scaricatori per avvisarli del cambio di parola.»
[se ira_passo=0 & ira_fatto=drago] Io: «Rimetto sul tavolo le carte di quella mano e rifaccio il conto con Ghigo. Gli mostro il vento che avrei potuto giocare e gli offro una partita senza accordi con sua zia.»
[se ira_passo=0 & ira_fatto=cucchiaio] Io: «Rimetto il cucchiaio al suo posto e faccio sedere Ghigo dalla mia parte. Gli mostro il riflesso, poi sparecchio e gli lascio dare le carte per una mano leale.»
[se ira_passo=0 & ira_fatto=murena] Io: «Dico alla Murena esattamente che cosa ho raccontato a suo nipote. Ghigo ormai lo sa. Chiedo a entrambi di lasciarmi spiegare la mia parte davanti a chi ha assistito alla partita.»
[se ira_passo=0 & ira_fatto=ivo] Io: «Accompagno Ivo dalla Murena e le spiego come ho preso il registro. Ricopio con lui i turni che gli servono e gli consegno la copia davanti ai facchini.»
[se ira_passo=0 & ira_fatto=catena] Io: «Riporto alla squadra una catena per il cartello. Aiuto a fissarlo sull’ultimo tratto percorribile e controllo dalla galleria che si legga anche tornando al buio.»
[se ira_passo=0 & ira_fatto=piccone] Io: «Porto a Dino il disegno della toppa sul gomito del minatore. Gli chiedo di aiutarmi a trovare la famiglia. Davanti ai suoi racconto che mi aveva teso il manico e che il primo colpo è stato il mio.»
[se ira_passo=0 & ira_fatto=paghe] Io: «Porto ad Ada le ottanta monete dei sette. Quel che manca lo guadagno scaricando carri. Resto alla pesa con lei finché ogni busta contiene la paga giusta.»
[se ira_passo=0 & ira_fatto=no] Io: «Chiedo a chi ha subito il torto di stabilire con me come rimediare. Resto a lavorare finché avremo saldato il conto.»
? [eco] [se ira_passo=0] Rendo il maltolto e lavoro fino al saldo. Chiedo a chi ha subito il torto di firmare soltanto a lavoro finito. -> ira_riparo {ira_passo=1}
  La ricevuta torna sul carro con la firma in fondo e una riga di traverso sullo spazio rimasto vuoto.
? [svolta] [se ira_passo=1 & fede=ammonito] Faccio anche il turno promesso. Prima di tornare dai miei controllo che sia arrivato il cambio. -> ira_esito
? [svolta] [se ira_passo=1 & fede=disgrazia] Oltre al lavoro già fatto cedo il prossimo riposo lungo. Copro due turni e consegno la paga a chi mi ha dato il cambio. -> ira_rito {ira_sonno=1, ira_passo=2}
? [svolta] [se ira_passo=1 & fede=disgrazia & ha.sp_mantello] Lascio il mantello elfico alla squadra che presta soccorso. Chiedo che il mio nome sia cancellato dall’elenco dei proprietari. -> ira_rito {-sp_mantello, ira_passo=2}
? [svolta] [se ira_passo=1 & fede=disgrazia & ha.sp_arnesi] Lascio gli arnesi da scasso alla squadra che presta soccorso. Chiedo che il mio nome sia cancellato dall’elenco dei proprietari. -> ira_rito {-sp_arnesi, ira_passo=2}
? [svolta] [se ira_passo=1 & fede=disgrazia & ha.pg_arco] Lascio l’arco alla squadra che presta soccorso. Chiedo che il mio nome sia cancellato dall’elenco dei proprietari. -> ira_rito {-pg_arco, ira_passo=2}
? [svolta] [se ira_passo=1 & fede=disgrazia & ha.pg_spada] Lascio la spada alla squadra che presta soccorso. Chiedo che il mio nome sia cancellato dall’elenco dei proprietari. -> ira_rito {-pg_spada, ira_passo=2}
? [svolta] [se ira_passo=1 & fede=disgrazia & ha.pg_martello] Lascio il martello alla squadra che presta soccorso. Chiedo che il mio nome sia cancellato dall’elenco dei proprietari. -> ira_rito {-pg_martello, ira_passo=2}
? [svolta] [se ira_passo=1 & fede=disgrazia & soldi=tenute & monete>=50] [costa 50 monete] Rinuncio alla raccolta della piazza. Porto le cinquanta monete al reparto e passo la sera a montare letti. -> ira_rito {ira_passo=2, soldi=reparto}
? [colore] [se ira_passo>=2 | (ira_passo=1 & fede!=ammonito)] Ripongo il foglio e torno al carro. -> ira_appello
```

#### `ira_rito` — A mani vuote

*agganci.txt, riga 553.* Si arriva da: `ira_appello`, `ira_errore`, `ira_riparo`. Porta a: `ira_esito`, `ira_errore`, `ira_appello`.

```text
== ira_rito | luogo: fe_carro | titolo: A mani vuote
[se ira_fatto!=no & ira_fatto!=compleanno & ira_fatto!=colonna & ira_fatto!=porta & ira_fatto!=catena & ira_fatto!=banditi] {nome} posa la ricevuta accanto al simbolo, ripete l’impegno preso {dio:davanti a} e pronuncia il nome della persona a cui ha fatto torto.
[se (ira_fatto=no | ira_fatto=compleanno | ira_fatto=colonna | ira_fatto=porta | ira_fatto=catena | ira_fatto=banditi)] {nome} posa la ricevuta accanto al simbolo, ripete l’impegno preso {dio:davanti a} e descrive il torto a cui ha rimediato.
? [svolta] [se ira_errori=0] [prova religione 13] Ripercorro davanti al testimone le parole e i gesti del rito. -> ira_esito / ira_errore
? [svolta] [se ira_errori=1] [prova religione 12] Ripercorro davanti al testimone le parole e i gesti del rito. -> ira_esito / ira_errore
? [svolta] [se ira_errori=2] [prova religione 11] Ripercorro davanti al testimone le parole e i gesti del rito. -> ira_esito / ira_errore
? [svolta] [se ira_errori>=3] [prova religione 10] Ripercorro davanti al testimone le parole e i gesti del rito. -> ira_esito / ira_errore
? [colore] Torno dai miei. Riprenderò il lavoro alla prossima sosta. -> ira_appello
```

#### `ira_garanti` — Chi offre il cambio

*agganci.txt, riga 562.* Si arriva da: `ira_appello`. Porta a: `ira_turno`, `ira_appello`.

```text
== ira_garanti | luogo: fe_carro | titolo: Chi offre il cambio
Io (tra sé): «Se rinuncio adesso mi resteranno solo i trucchetti fino al nuovo voto. Sul palmo porterò per sempre il segno {dio:di}. Prima di scegliere voglio ascoltare le condizioni.»

[se divinita!=pelor] L’ortolano di Pelor offre a {nome} un posto sul carro in cambio dell’assistenza a un malato fino al cambio del turno.
[se divinita!=nerull] Il becchino di Nerull ha un feretro da accompagnare. Vuole che il morto arrivi alla fossa con tutto quello che gli appartiene.

[se divinita!=fharlanghn & visto.sp_colazione] Il corriere di Fharlanghn cerca una guida per gli ultimi due carri. Mostra a {nome} il bastone da viaggio che intende affidare a chi accetterà.

[se divinita!=hextor & visto.pg_paese] La caposquadra di Hextor ha bisogno di qualcuno che faccia rispettare gli ordini alla retroguardia. Indica a {nome} dove si aspetta il cambio.
? [svolta] [se divinita!=pelor] Rinuncio alla vecchia fede. Chiedo a chi serve Pelor di garantire per me. -> ira_turno {ira_guida=pelor, ira_passo=0, ira_errori=0}
? [svolta] [se divinita!=nerull] Rinuncio alla vecchia fede. Chiedo a chi serve Nerull di garantire per me. -> ira_turno {ira_guida=nerull, ira_passo=0, ira_errori=0}
? [svolta] [se divinita!=fharlanghn & visto.sp_colazione] Rinuncio alla vecchia fede. Chiedo a chi serve Fharlanghn di garantire per me. -> ira_turno {ira_guida=fharlanghn, ira_passo=0, ira_errori=0}
? [svolta] [se divinita!=hextor & visto.pg_paese] Rinuncio alla vecchia fede. Chiedo a chi serve Hextor di garantire per me. -> ira_turno {ira_guida=hextor, ira_passo=0, ira_errori=0}
? [colore] Per ora conservo la mia fede. Torno al carro. -> ira_appello
```

#### `ira_turno` — Il primo tratto

*agganci.txt, riga 577.* Si arriva da: `ira_garanti`. Porta a: `ira_appello`, `ira_cambio`.

```text
== ira_turno | luogo: fe_carro | titolo: Il primo tratto
[se ira_guida!=no] ! rinuncia
[se ira_guida!=no] ! ira_segno=1
[se ira_guida!=no] Quando {nome} apre la mano, sul palmo è rimasto il contorno del vecchio simbolo. Il capo dei carri stacca dal registro il foglio del turno e lo consegna a chi ha accettato di fare da garante.
? [colore] [se ira_guida=no] Chiedo al capo dei carri di verificare a chi è affidato il mio turno. -> ira_appello
? [bivio] [se ira_guida=pelor] Gli sistemo il cuscino e cammino al suo fianco per sentirlo respirare. -> ira_cambio {ira_passo=1}
? [bivio] [se ira_guida=nerull] Inventario gli oggetti del morto e veglio accanto alla cassa finché cambia la guardia. -> ira_cambio {ira_passo=1}
? [bivio] [se ira_guida=fharlanghn] Cammino in coda e segno con la punta del bastone ogni svolta fino alla prima sosta. -> ira_cambio {ira_passo=1}
? [bivio] [se ira_guida=hextor] Prendo il posto che mi ha assegnato e aspetto che sia lei a dare il segnale di partenza. -> ira_cambio {ira_passo=1}
```

#### `ira_cambio` — Alla sosta

*agganci.txt, riga 587.* Si arriva da: `ira_appello`, `ira_turno`. Porta a: `ira_prova`, `ira_appello`.

```text
== ira_cambio | luogo: fe_carro | titolo: Alla sosta
È passata la prima parte della notte. Sul cassone del carro il capo dei turni sistema uno sgabello per chi ha finito il servizio.
Io (tra sé): «Se mi siedo adesso mi addormento. Vorrei sapere almeno se posso lasciare il posto.»
? [bivio] [se ira_guida=pelor] Avverto chi mi dà il cambio che il malato non regge il viaggio da seduto. Gli lascio la mia coperta. -> ira_prova {ira_passo=2}
? [bivio] [se ira_guida=nerull] Rifiuto il denaro del compratore e controllo con il becchino che i sigilli siano ancora intatti. -> ira_prova {ira_passo=2}
? [bivio] [se ira_guida=fharlanghn] Rinuncio al posto sul carro per accompagnare a piedi chi ha perso una scarpa. -> ira_prova {ira_passo=2}
? [bivio] [se ira_guida=hextor] Lascio scendere il mio bagaglio per fare posto ai ferri che la caposquadra vuole sul primo carro. -> ira_prova {ira_passo=2}
? [colore] Torno dai miei. Riprenderò il lavoro alla prossima sosta. -> ira_appello
```

#### `ira_prova` — Il lavoro più difficile

*agganci.txt, riga 596.* Si arriva da: `ira_appello`, `ira_errore`, `ira_cambio`. Porta a: `ira_esito`, `ira_errore`, `ira_appello`.

```text
== ira_prova | luogo: fe_carro | titolo: Il lavoro più difficile
Il garante restituisce il foglio con le due ore del cambio segnate sul bordo. «Fin qui hai seguito le mie istruzioni. Ora dimmi dove ti servo e il resto fallo tu.»
? [svolta] [se ira_guida=pelor & ira_errori=0] [prova medicina 16] Preparo una seconda barella per il malato che non regge il viaggio. Tengo al coperto anche chi aspetta sulla prima. -> ira_esito / ira_errore
? [svolta] [se ira_guida=pelor & ira_errori=1] [prova medicina 15] Preparo una seconda barella per il malato che non regge il viaggio. Tengo al coperto anche chi aspetta sulla prima. -> ira_esito / ira_errore
? [svolta] [se ira_guida=pelor & ira_errori=2] [prova medicina 14] Preparo una seconda barella per il malato che non regge il viaggio. Tengo al coperto anche chi aspetta sulla prima. -> ira_esito / ira_errore
? [svolta] [se ira_guida=pelor & ira_errori=3] [prova medicina 13] Preparo una seconda barella per il malato che non regge il viaggio. Tengo al coperto anche chi aspetta sulla prima. -> ira_esito / ira_errore
? [svolta] [se ira_guida=pelor & ira_errori=4] [prova medicina 12] Preparo una seconda barella per il malato che non regge il viaggio. Tengo al coperto anche chi aspetta sulla prima. -> ira_esito / ira_errore
? [svolta] [se ira_guida=pelor & ira_errori=5] [prova medicina 11] Preparo una seconda barella per il malato che non regge il viaggio. Tengo al coperto anche chi aspetta sulla prima. -> ira_esito / ira_errore
? [svolta] [se ira_guida=pelor & ira_errori=6] [prova medicina 10] Preparo una seconda barella per il malato che non regge il viaggio. Tengo al coperto anche chi aspetta sulla prima. -> ira_esito / ira_errore
? [svolta] [se ira_guida=nerull & ira_errori=0] [prova religione 16] Distinguo i segni funebri dai contrassegni che obbligano il morto al lavoro. Li separo senza cancellare la prova. -> ira_esito / ira_errore
? [svolta] [se ira_guida=nerull & ira_errori=1] [prova religione 15] Distinguo i segni funebri dai contrassegni che obbligano il morto al lavoro. Li separo senza cancellare la prova. -> ira_esito / ira_errore
? [svolta] [se ira_guida=nerull & ira_errori=2] [prova religione 14] Distinguo i segni funebri dai contrassegni che obbligano il morto al lavoro. Li separo senza cancellare la prova. -> ira_esito / ira_errore
? [svolta] [se ira_guida=nerull & ira_errori=3] [prova religione 13] Distinguo i segni funebri dai contrassegni che obbligano il morto al lavoro. Li separo senza cancellare la prova. -> ira_esito / ira_errore
? [svolta] [se ira_guida=nerull & ira_errori=4] [prova religione 12] Distinguo i segni funebri dai contrassegni che obbligano il morto al lavoro. Li separo senza cancellare la prova. -> ira_esito / ira_errore
? [svolta] [se ira_guida=nerull & ira_errori=5] [prova religione 11] Distinguo i segni funebri dai contrassegni che obbligano il morto al lavoro. Li separo senza cancellare la prova. -> ira_esito / ira_errore
? [svolta] [se ira_guida=nerull & ira_errori=6] [prova religione 10] Distinguo i segni funebri dai contrassegni che obbligano il morto al lavoro. Li separo senza cancellare la prova. -> ira_esito / ira_errore
? [svolta] [se ira_guida=fharlanghn & ira_errori=0] [prova sopravvivenza 16] Torno nella nebbia a cercare i segni della strada e riconduco alla colonna i due carri rimasti indietro. -> ira_esito / ira_errore
? [svolta] [se ira_guida=fharlanghn & ira_errori=1] [prova sopravvivenza 15] Torno nella nebbia a cercare i segni della strada e riconduco alla colonna i due carri rimasti indietro. -> ira_esito / ira_errore
? [svolta] [se ira_guida=fharlanghn & ira_errori=2] [prova sopravvivenza 14] Torno nella nebbia a cercare i segni della strada e riconduco alla colonna i due carri rimasti indietro. -> ira_esito / ira_errore
? [svolta] [se ira_guida=fharlanghn & ira_errori=3] [prova sopravvivenza 13] Torno nella nebbia a cercare i segni della strada e riconduco alla colonna i due carri rimasti indietro. -> ira_esito / ira_errore
? [svolta] [se ira_guida=fharlanghn & ira_errori=4] [prova sopravvivenza 12] Torno nella nebbia a cercare i segni della strada e riconduco alla colonna i due carri rimasti indietro. -> ira_esito / ira_errore
? [svolta] [se ira_guida=fharlanghn & ira_errori=5] [prova sopravvivenza 11] Torno nella nebbia a cercare i segni della strada e riconduco alla colonna i due carri rimasti indietro. -> ira_esito / ira_errore
? [svolta] [se ira_guida=fharlanghn & ira_errori=6] [prova sopravvivenza 10] Torno nella nebbia a cercare i segni della strada e riconduco alla colonna i due carri rimasti indietro. -> ira_esito / ira_errore
? [svolta] [se ira_guida=hextor & ira_errori=0] [prova intimidire 16] Fermo la lite fra i conducenti e faccio passare per primo il carro dei ferri, anche se il mio carico resterà a terra. -> ira_esito / ira_errore
? [svolta] [se ira_guida=hextor & ira_errori=1] [prova intimidire 15] Fermo la lite fra i conducenti e faccio passare per primo il carro dei ferri, anche se il mio carico resterà a terra. -> ira_esito / ira_errore
? [svolta] [se ira_guida=hextor & ira_errori=2] [prova intimidire 14] Fermo la lite fra i conducenti e faccio passare per primo il carro dei ferri, anche se il mio carico resterà a terra. -> ira_esito / ira_errore
? [svolta] [se ira_guida=hextor & ira_errori=3] [prova intimidire 13] Fermo la lite fra i conducenti e faccio passare per primo il carro dei ferri, anche se il mio carico resterà a terra. -> ira_esito / ira_errore
? [svolta] [se ira_guida=hextor & ira_errori=4] [prova intimidire 12] Fermo la lite fra i conducenti e faccio passare per primo il carro dei ferri, anche se il mio carico resterà a terra. -> ira_esito / ira_errore
? [svolta] [se ira_guida=hextor & ira_errori=5] [prova intimidire 11] Fermo la lite fra i conducenti e faccio passare per primo il carro dei ferri, anche se il mio carico resterà a terra. -> ira_esito / ira_errore
? [svolta] [se ira_guida=hextor & ira_errori=6] [prova intimidire 10] Fermo la lite fra i conducenti e faccio passare per primo il carro dei ferri, anche se il mio carico resterà a terra. -> ira_esito / ira_errore
? [colore] Torno dai miei. Riprenderò il lavoro alla prossima sosta. -> ira_appello
```

#### `ira_errore` — Un altro giro

*agganci.txt, riga 628.* Si arriva da: `ira_prova`, `ira_rito`. Porta a: `ira_rito`, `ira_prova`, `ira_appello`.

```text
== ira_errore | luogo: fe_carro | titolo: Un altro giro
[se ira_errori<6] ! ira_errori+1
[se fede=disgrazia] Il testimone rimette il foglio nelle mani di {nome}. «Hai saltato un passaggio. Alla prossima veglia te lo mostro prima di cominciare.»
[se fede=rinuncia] Il garante prende in mano il lavoro e lo porta a termine. «Al prossimo giro lo facciamo più lentamente. Prima però devi dare il cambio alla squadra che ha aspettato per noi.»
? [bivio] [se fede=disgrazia] Faccio un’altra veglia a piedi e riprovo il rito. Rinuncio al prossimo riposo lungo. -> ira_rito {ira_sonno=1}
? [bivio] [se fede=rinuncia] Scarico a mano il carro del cambio, rinuncio al prossimo riposo lungo e riprovo con il garante. -> ira_prova {ira_sonno=1}
? [colore] Faccio il turno supplementare ma rimando la prova alla prossima sosta. -> ira_appello {ira_sonno=1}
  Il capo dei carri firma il foglio soltanto al rientro della squadra.
```

#### `ira_esito` — Il nome sul foglio

*agganci.txt, riga 637.* Si arriva da: `ira_appello`, `ira_prova`, `ira_rito`, `ira_riparo`. Porta a: `ira_appello`.

```text
== ira_esito | luogo: fe_carro | titolo: Il nome sul foglio
[se fede=rinuncia] ! ira_passo=3
[se fede=rinuncia] Il garante posa il nuovo simbolo sopra il foglio del turno. «Se fai voto adesso metto la mia firma accanto alla tua. La prima volta che ti chiameranno al lavoro ci andremo insieme.»
[se fede!=rinuncia] Il testimone solleva la ricevuta. Sotto il foglio il simbolo ha ripreso luce.
? [svolta] [se fede!=rinuncia] Riprendo il simbolo e lascio a chi ho risarcito l’originale della ricevuta. -> ira_appello {ira_esito_fede=grazia, ira_passo=0, ira_errori=0, ira_fatto=no}
? [svolta] [se fede=rinuncia & ira_guida=pelor] Faccio voto a Pelor. «Prendo il prossimo turno senza scegliere chi assistere.» -> ira_appello {ira_esito_fede=pelor, ira_passo=0, ira_errori=0, ira_guida=no, ira_fatto=no}
  La cicatrice resta visibile sotto il nuovo simbolo. Il garante segna una prima ammonizione accanto alla firma.
? [svolta] [se fede=rinuncia & ira_guida=nerull] Faccio voto a Nerull. «Giuro che nessun padrone avrà in consegna i morti che mi vengono affidati.» -> ira_appello {ira_esito_fede=nerull, ira_passo=0, ira_errori=0, ira_guida=no, ira_fatto=no}
  La cicatrice resta visibile sotto il nuovo simbolo. Il garante segna una prima ammonizione accanto alla firma.
? [svolta] [se fede=rinuncia & ira_guida=fharlanghn] Faccio voto a Fharlanghn. «Mi impegno a riaccompagnare anche chi dovrà tornare indietro.» -> ira_appello {ira_esito_fede=fharlanghn, ira_passo=0, ira_errori=0, ira_guida=no, ira_fatto=no}
  La cicatrice resta visibile sotto il nuovo simbolo. Il garante segna una prima ammonizione accanto alla firma.
? [svolta] [se fede=rinuncia & ira_guida=hextor] Faccio voto a Hextor. «Assumo il comando della retroguardia e risponderò alla caposquadra di ogni ordine.» -> ira_appello {ira_esito_fede=hextor, ira_passo=0, ira_errori=0, ira_guida=no, ira_fatto=no}
  La cicatrice resta visibile sotto il nuovo simbolo. Il garante segna una prima ammonizione accanto alla firma.
? [colore] [se fede=rinuncia] Conservo il foglio firmato. Deciderò alla prossima sosta. -> ira_appello
```

---

FINE DEL FILE
