# La campana di Merenvale — tutto il capitolo 2 in un file

Questo file contiene il testo completo del capitolo 2 e ciò che serve per capirlo e correggerlo: regole di scrittura, personaggi, variabili, oggetti, diario, scene, confronti ed epilogo. È aggiornato alla storia in lavorazione, quindi è **più recente** dei file in `avventura/storia/` della versione 0.1.0.

È generato da un programma: le correzioni vanno fatte nei file indicati sotto il titolo di ogni scena, non qui.

Il capitolo 1, che viene prima, è in `docs/storia-capitolo1.md`. Per giudicare che cosa i personaggi sanno già, va letto anche quello. Gli incontri casuali lungo la strada (scene `vg_…`), comuni a più viaggi, non sono qui: stanno in `avventura/storia/viaggio.txt`.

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

In tutto 108 fra scene e confronti.

- **capitolo2/01-mattino.txt**: `sp_mattino`, `sp_tonno`, `sp_scritta`, `sp_libero`, `sp_colazione`, `sp_funerale`, `sp_latte`, `sp_chiave`, `sp_detta`, `sp_taciuta`, `sp_due`, `sp_velluto`, `sp_discesa`
- **capitolo2/02-molo.txt**: `sp_banchina`, `sp_tardi`, `sp_volo`, `sp_presa`, `sp_strappo`, `sp_negata`, `sp_ala`, `sp_chiglia`, `sp_fondo`, `sp_scia`, `sp_taglio`, `sp_ghiaccio`, `sp_accessi`, `sp_firma`
- **capitolo2/03-grata.txt**: `sp_spugna`, `sp_soldo`, `sp_parola`, `sp_sete`, `sp_pedaggio`, `sp_fatica`, `sp_scala`, `sp_grata`, `sp_melma`, `sp_acido`, `sp_mela`
- **capitolo2/04-banchi.txt**: `sp_arco`, `sp_mercato`, `sp_facchini`, `sp_pezzi`, `sp_unione`, `sp_culla`, `sp_ostriche`, `sp_riprese`, `sp_occhi`, `sp_pane`, `sp_conchiglia`, `sp_garanzia`
- **capitolo2/05-murena.txt**: `sp_burro`, `sp_sigillo`, `sp_confronto`, `sp_conti`, `sp_ammette`, `sp_prezzo`, `sp_carte`, `sp_mano`, `sp_grazia`, `sp_scoperto`, `sp_aperte`, `sp_verita`
- **capitolo2/06-libro.txt**: `sp_ponte`, `sp_borsa`, `sp_libro`, `sp_beccato`, `sp_ruota`, `sp_tallone`, `sp_sola`, `sp_segreto`, `sp_boccone`, `sp_credito`
- **capitolo2/07-vicolo.txt**: `sp_conto`, `sp_voto`, `sp_pioggia`, `sp_baffo`, `sp_cerchio`, `sp_scontro`, `sp_resa`, `sp_fuga`, `sp_premio`, `sp_partenza`, `sp_alba`
- **capitolo2/viaggi.txt**: `sp_bivio`, `sp_barca`, `sp_salto`, `sp_lana`, `sp_sentiero`, `sp_dorso`, `sp_giro`, `sp_via`, `sp_mulinello`, `sp_guado`, `sp_strada`
- **Scene in più, scritte in altri file**: `sp_lotta`, `sp_colata`, `fe_suola`, `ira_appello`, `ira_riparo`, `ira_rito`, `ira_garanti`, `ira_turno`, `ira_cambio`, `ira_prova`, `ira_errore`, `ira_esito`, `fe_tela`, `sp_arrivo`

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

### Le voci in più del capitolo 2

È il file `capitolo2/00-bibbia.txt`.

```text
variabile alba: attesa, detto, taciuto, visita = attesa
variabile sp_via: no, scala, grata, amico = no
variabile sp_allarme: 0..1 = 0
variabile sp_turno: 0..1 = 0
variabile sp_pegno: no, copia, voce, privato = no
variabile sp_favore: no, carte, libro, segreto, credito = no
variabile sp_debito: 0..1 = 0
variabile sp_grazia: 0..1 = 0
variabile sp_ghigo: no, sospetta, sa, fiducia = no
variabile sp_segreto: no, porta, lezione, borsa, patto, paura = no
variabile sp_capo: murena, ghigo, guardie = murena
variabile sp_banda: no, libera, presa, fuga = no
variabile sp_dono: no, mantello, arnesi = no
variabile sp_rifiuto: 0..1 = 0
variabile sp_marea: 0..1 = 0
variabile sp_rete: 0..1 = 0
variabile sp_copia: 0..1 = 0
variabile sp_prova: no, facchini, tallone, entrambi = no
variabile sp_pane: no, avviso, vendita = no
variabile sp_patto: 0..1 = 0
oggetto sp_chiave: Chiave di bronzo | indizio | Trovata addosso a un annegato. Una tacca lunga sulla canna e due corte sul dente.
oggetto sp_targa: Cartellino della cassa | indizio | Sotto il prezzo si legge ancora il numero della spedizione, diciassette.
oggetto sp_quietanza: Quietanza del diciassette | indizio | Le due metà uniscono il fondo di Pietragrigia alla dispensa del palazzo ducale.
oggetto sp_matrice: Tallone della spedizione | indizio | Carico diciassette. Addebito al turno di notte di Pietragrigia. Ricevuto a palazzo.
oggetto sp_corvo: Soldo del passo | indizio | Un corvo impresso sopra la testa del Duca. Si cambia alla locanda di Alda Cinta.
oggetto sp_mantello: Mantello elfico | Il cappuccio si chiude con un bottone di legno.
oggetto sp_arnesi: Arnesi da scasso | Un rotolo di cuoio con le iniziali del fabbro cucite all’interno.
variabile sp_viaggio: no, falesia, strada, guado = no
variabile sp_fune: no, taglio, larga, volo = no
// Come si è usciti dal no della barca: remo è con uno dei fratelli, argano senza insistere.
variabile sp_accordo: no, remo, argano = no
variabile sp_manovra: 0..1 = 0
variabile sp_notte: 0..1 = 0
variabile sp_perso: 0..1 = 0
variabile sp_restituito: 0..1 = 0
variabile sp_segno: 0..1 = 0
variabile funerale: no, si = no
variabile promessa: no, si = no
// Stati locali: il valore di partenza lascia com’erano le partite già salvate.
variabile sp_mossa: drago, cucchiaio, smorfia = drago
variabile sp_ruota_persa: 0..1 = 0
variabile sp_tuffo: 0..1 = 0
variabile sp_lancio: 0..1 = 0
variabile sp_impronta: 0..1 = 0
variabile sp_ivo: 0..1 = 0
parlante Alba: Madre Alba, custode del santuario di Santa Maren
parlante Murena: La Murena, a capo della gilda di Sottoporto
parlante Ghigo: Ghigo, suo nipote
parlante Ivo: Ivo, esattore dei turni
parlante Bice: Bice, scaricatrice di porto
parlante Baffo: Un uomo con un baffo solo
parlante Leda: Leda, lavandaia del Verno
parlante Remo: Remo, battelliere della scogliera
luogo scogliera: La salita a Santa Maren
luogo teca: Il santuario di Santa Maren
luogo brocche: Via delle Brocche
luogo molo: Il molo delle reti
luogo nove: Grata dei Nove
luogo banchi: Il mercato nero di Sottoporto
luogo tavolo: La sala della Murena
luogo ponte: Il ponte delle paghe
luogo pioggia: Il vicolo dei bottai
luogo uscita: La porta di terra di Brel

oggetto sp_lenzuolo: Il lenzuolo di Leda | indizio | Il Verno ha lasciato una fascia grigia sulla tela bianca.
variabile sp_furto: 0..1 = 0

tessera sp_brel | peso: 100 | titolo: Prima della partenza
  [se soldi=argano] Appena fuori da Brel si sente ancora il cigolio dell’argano. Si ferma solo il tempo di sganciare un secchio e attaccare il successivo.
  [se soldi=reparto & primo_letto=1] Sulla porta del nuovo reparto qualcuno ha scritto «Se cercate Tea, oggi si dorme». Sotto c’è il disegno di una brocca.
  [se soldi=reparto] Dal porto è salito l’ultimo dei venti letti. Tea lo vuole sotto la finestra, per chi dovrà restarci a lungo.
  [se soldi=meta] Nel magazzino le reti sono tutte da una parte. Gli altri dieci posti, per ora, sono segnati col gesso.
  Tea ha rimesso in fila i venti letti. Fra il penultimo e il muro è riuscita a farci stare anche la cesta dei panni puliti.
tessera sp_piazza | peso: 95 | titolo: Sotto la chiglia
  [se sp_capo=ghigo] Il primo turno che Ghigo ha assegnato a Bice comincia dopo pranzo. Lei è scesa all’alba per controllare che non avesse fatto errori. Lui era già lì.
  [se sp_capo=guardie] Le guardie hanno messo i sigilli sulle scale. Nell’acqua dietro la grata aspettano i pesci di rame, tutti con il muso rivolto verso il banco dei facchini.
  La Murena ha fatto spostare la sedia accanto alla bilancia dei turni. Per reclamare una paga adesso basta attraversare la piazza.
tessera sp_carte | peso: 90 | titolo: La partita
  [se sp_grazia=1 & sp_ghigo=fiducia] Ghigo ha lasciato sul tavolo il foglio col punteggio. Il conto con la zia è chiuso, ma per la rivincita tiene pronta una seconda sedia.
  [se sp_grazia=1] Ghigo racconta ancora la partita al banco delle spugne. Ogni volta si fa prestare due carte per mostrare come ha vinto.
  [se visto.sp_aperte] Sul tavolo delle carte è rimasto un segno bianco. Da quando ha perso, Ghigo vuole imparare a mescolare con una mano sola.
  [se visto.sp_scoperto] Ghigo ha chiesto la rivincita. Ha promesso di non guardare nel bicchiere e ha tolto i cucchiai dal tavolo.
  [se sp_segreto!=no] La sera la Murena ha ricevuto un uomo che parte per il ballo. Per la prima volta da quando la conoscono, le hanno visto rifiutare una seconda fetta di pane.
  Ghigo gioca con le spalle al banco della zia. Ogni tanto si gira a vedere se lei lo guarda.
tessera sp_passaggio | peso: 85 | titolo: Chi aspetta al passo
  [se fe_cintura] Sulla strada del passo il capo della banda tiene su i calzoni con una corda. La ragazza ha detto a Corvo di far pagare il passaggio anche a quelli di Brel.
  [se sp_banda=libera] A Valdoro la ragazza della balestra è arrivata per prima. A Corvo consiglia di lasciar passare il gruppo di Brel dalla porta principale.
  [se sp_banda=presa] Negli uffici della ronda c’è una testimonianza che il procuratore degli appalti avrebbe voluto comprare. Il capitano ha ordinato di farne una seconda copia.
  Nel canale dei bottai i ragazzi di Brel pescano col cestino legato a una corda. Da quando sanno della borsa, in quel punto non si trova un posto libero.
tessera sp_casa | peso: 80 | titolo: La luce in cucina
  [se alba=detto] Madre Alba si è tolta dal turno di stanotte. Prima di coricarsi si è ricordata di alzare il chiavistello del cancello di sotto.
  [se alba=taciuto] La finestra della cucina resta accesa. C’è ancora tempo, tornando a Brel, per bussare.
  [se alba=visita] Al santuario hanno preparato due posti per cena. Il secondo è per chi viene a dare il cambio.
  La nave delle candele si è fermata appena fuori dal porto. Alba ha avvicinato un’altra luce al bordo della teca.
tessera sp_viatico | peso: 75 | titolo: La via di Pietragrigia
  [se sp_debito=1] La gilda ha promesso di fornire aria per la discesa. Per la prima fiala c’è già un favore da restituire, per le altre ci sarà altro lavoro da fare.
  [se sp_prova=entrambi] Il tallone del viaggio e la quietanza sono in due tasche diverse. Se a Pietragrigia qualcuno nega di aver pagato la consegna, una copia può restare alla miniera.
  [se ha.sp_lenzuolo] Quando il lenzuolo di Leda si asciuga, la striscia di fango diventa dura come la corteccia. La stoffa si piega solo dove è rimasta bianca.
  La miniera che tutti dicono chiusa ha pagato il viaggio della Lacrima fino al palazzo del Duca. A Pietragrigia qualcuno deve aver firmato quell’ordine.
```

## Le scene

### capitolo2/01-mattino.txt

#### `sp_mattino` — Il pesce sul tetto

*capitolo2/01-mattino.txt, riga 1.* **Inizio del capitolo.** Porta a: `sp_tonno`, `sp_libero`, `sp_scritta`.

```text
== sp_mattino | luogo: banco_oste | titolo: Il pesce sul tetto | perla
[se pista=sonno] A Brel è già giorno fatto quando un colpo di coda contro le imposte sveglia anche gli ultimi ospiti della locanda di Bastiano.
[se pista!=sonno] Alle prime luci dell’alba, nella locanda di Bastiano, qualcuno bussa alle imposte di una camera al piano di sopra.
Io: «Un momento, che il chiavistello… Ahi!»
Appena si apre la finestra, un tonno sferza l’aria con la coda e si ferma a mezz’aria sopra la piazza. Per un istante resta lì, col sole che gli tinge di rosa le branchie. Poi con un guizzo scavalca il tetto della locanda.
Bastiano, in strada in camicia e con una padella in mano, alza gli occhi verso la finestra.
Bastiano: «È passato anche da lei?»
Io: «Mi ha preso in piena faccia! Che ci fa in strada in camicia, con una padella in mano?»

Il tonno si infila a testa in giù nel comignolo. Bastiano corre in cucina giusto in tempo per vederlo piombare fra le pentole appese sopra il focolare e tirarle giù tutte. {nome} scende in cucina.
Bastiano: «Gli avevo lasciato aperta la finestra apposta. Mi aiuta a tirarlo fuori di lì?»
Io: «Aspetti a prenderlo per la pinna. Guardi com’è attaccata.»
Sul pavimento, fra le pentole ammaccate, il pesce si dibatte in una pozza d’acqua. A ogni guizzo la pinna di rame annerito ruota su una minuscola cerniera.
[se presente.fenwald & protagonista!=fenwald] Fenwald: «Mi scusi, mi farebbe vedere la pancia?»
[se presente.fenwald & protagonista!=fenwald] Bastiano: «A me?»
[se presente.fenwald & protagonista!=fenwald] Fenwald: «Al pesce, se non le dispiace.»
? [colore] Mi inginocchio e cerco di tenerlo fermo con la padella. -> sp_tonno
? [colore] «Via tutti dalla cucina. Lasciamogli la porta aperta.» -> sp_libero
? [colore] [se classe=mago | classe=stregone] [prova arcano 12] Cerco il comando che muove le pinne. -> sp_scritta / sp_libero
// ↓ aggiunta (agganci.txt, riga 8)
~ capitolo 2 | Affari a Sottoporto
[se !ira_sonno] ! riposo lungo
! ira_sonno=0
// ↑ fine aggiunta
```

#### `sp_tonno` — Una pancia di rame

*capitolo2/01-mattino.txt, riga 21.* Si arriva da: `sp_mattino`. Porta a: `sp_scritta`, `sp_libero`.

```text
== sp_tonno | luogo: banco_oste | titolo: Una pancia di rame
Il tonno azzanna l’orlo della padella e Bastiano afferra il manico con tutte e due le mani. A forza di tirare, l’oste riesce a sollevargli la testa quel tanto che basta per scoprire la cerniera sotto la pinna.
Bastiano: «Quanto ci vorrà a cuocere un pesce così grosso?»
Io: «Lo tenga così. Qui sotto c’è un fermo, se ci passo il dito…»
Il fermo scatta. Una grossa vite rotola sulle mattonelle insieme a un tappo di sughero e il pesce si sgonfia. La pelle, sottile come la carta di una lanterna, si tende qua e là sotto i colpi di qualcosa che gratta per uscire.
Bastiano: «Mi pareva che pesasse poco.»
[se presente.pizzik & protagonista!=pizzik] Pizzik: «E tu volevi metterlo in padella! Qui non c’è nemmeno un boccone.»
? [colore] «Tenga lei la vite. Se scappa qualcosa, mi avverte.» -> sp_scritta
  Bastiano: «Se scappa verso di me sì.»
? [colore] Guardo dal foro tenendomi a distanza. -> resta
  Io: «C’è una lente qui dentro. Vedo tutta la cucina a rovescio e in mezzo un occhio enorme.»
  Bastiano: «Provi a strizzare l’occhio sinistro.»
  Io: «Ha fatto lo stesso. È il mio! Mi ha fatto prendere un colpo.»
? [colore] Rimetto il tappo e stringo la vite. Voglio vedere dove va. -> sp_libero
  L’aria torna a gonfiare i fianchi del pesce, che lascia la presa sulla padella.
```

#### `sp_scritta` — Il fattorino

*capitolo2/01-mattino.txt, riga 37.* Si arriva da: `sp_tonno`, `sp_mattino`. Porta a: `sp_colazione`.

```text
== sp_scritta | luogo: banco_oste | titolo: Il fattorino
! sp_segno=1
Io: «Sulla pancia c’è un pesce di rame col numero diciassette al posto dell’occhio. E qui accanto, su questa linguetta d’ottone, c’è scritto “Fermo”. Provo a spingerla nel senso della freccia.»
La bocca del tonno si spalanca e ne esce un granchio grande come un soldo. Mentre il granchio si trascina dentro una briciola di pane, dal vano sotto la linguetta sporge un rotolino di carta oleata.
Io: «La scrittura è tutta storta. Vediamo se riesco a leggere… Al molo delle reti. Portate una lama lunga. Bice.»
Bastiano: «Quella che scarica il ghiaccio?»
Io: «Quante ne conosce?»
Bastiano posa la padella e afferra i calzoni stesi ad asciugare accanto al fuoco.
Bastiano: «Una. Ci vado io, porto il coltello del prosciutto.»
? [colore] Rimetto ogni cosa al suo posto e spingo la linguetta nel verso opposto. -> sp_colazione
  I fianchi del pesce si gonfiano e il tonno si solleva da terra. Dietro la lente che gli fa da occhio il granchio si sistema ai comandi e punta dritto alla finestra.
? [colore] Affido il pesce a Bastiano. «Lo riporti a Bice.» -> sp_colazione
  Bastiano se lo mette sotto il braccio. Dalla coda gli cola acqua nella scarpa.
```

#### `sp_libero` — La strada più corta

*capitolo2/01-mattino.txt, riga 51.* Si arriva da: `sp_tonno`, `sp_mattino`. Porta a: `sp_colazione`.

```text
== sp_libero | luogo: banco_oste | titolo: La strada più corta
Il pesce sguscia fra le gambe di Bastiano e vola fuori dalla cucina. Sulla soglia si ferma un momento, naso a naso con una bambina, poi riparte verso il porto con un pezzo di carta che gli penzola dalla bocca.
Bambina: «Se lo volete prendere dovete fare così.»
La bambina solleva il grembiule per i due angoli e spalanca la bocca. In fondo alla strada il tonno fa dietrofront e le viene incontro a tutta velocità. Lei si scansa appena in tempo per raccoglierlo nel grembiule.
Bastiano: «Da quanto lo sai fare?»
Bambina: «Da adesso.»

Io: «Aspetta, sulla coda c’è scritto qualcosa. Molo delle reti. C’è qualcuno che va da quelle parti?»
Un uomo col grembiule di cuoio alza la mano. La bambina gli spiega come tenere il pesce per la coda e l’uomo parte di corsa verso il molo, col tonno che gli sventola sopra la testa.
? [colore] «Mi fai vedere di nuovo come hai fatto?» -> resta
  La bambina spalanca la bocca e allarga il grembiule. Bastiano ci prova con la camicia e da una finestra del vicolo qualcuno gli tira una mela.
? [colore] Chiedo all’oste un pezzo di pane per la strada. -> sp_colazione
? [colore] [se calce=1] «Stavolta il grembiule lo devi proprio lavare.» -> sp_colazione
  Bambina: «Perché? La calce è venuta tutta via.»
```

#### `sp_colazione` — Prima di mettersi in cammino

*capitolo2/01-mattino.txt, riga 66.* Si arriva da: `ira_appello`, `sp_libero`, `sp_scritta`. Porta a: `sp_funerale`, `vg_mattino`, `ira_appello`.

```text
== sp_colazione | luogo: banco_oste | titolo: Prima di mettersi in cammino
// (va dopo la battuta che comincia con «Glielo dica che tiene»)
// ↓ aggiunta (agganci.txt, riga 699)
[se fe_banco] Bastiano spinge un tavolino zoppo verso {nome}. «A lei non metto la zeppa. Sa già come fare.»
// ↑ fine aggiunta
Nella sala della locanda Tea, che assiste i malati all’ospizio del porto, taglia il pane per la colazione. Ai suoi piedi, sulla pedana del banco, i bagagli sono al riparo dall’acqua che dalla cucina si allarga sotto i tavoli.
// ↓ aggiunta (agganci.txt, riga 211)
Un mercante del nord fruga sotto il banco. Bastiano, l’oste, si china a guardare con lui. «Cerco un galleggiante con il nome di Njord. Lo lego alla prima cesta di pesce per ringraziarlo del viaggio. Mia figlia ha imparato ieri a fare il nodo.»
Bastiano: «Glielo dica che tiene. Ho dovuto tagliare il manico della cesta.»
// ↑ fine aggiunta
[se accanto=tea & tea=amica] Tea: «La prossima volta svegliami. Ho ancora la trama del tovagliolo sulla faccia.»
[se accanto=tea & tea!=amica] Tea: «La prossima volta mi svegli. Ho ancora la trama del tovagliolo sulla faccia.»
[se tea=amica] Tea: «Ti ho messo in cima la camicia buona. Quella di sotto è umida, appendila quando ti fermi.»
Io: «Come vanno le cose all’ospizio?»
[se soldi=reparto & primo_letto=1] Tea: «Il primo letto del reparto nuovo è pronto. Ci ho messo il mio cuscino. Se qualcuno mi cerca, sono occupata.»
[se soldi=reparto & primo_letto=0] Tea: «Stanno arrivando i letti. Venti. Adesso mi tocca trovare chi ci passa in mezzo con le brocche.»
[se soldi=meta] Tea: «Ho fatto spostare le reti. I dieci letti li metto vicino alle finestre, per gli altri ho lasciato lo spazio.»
[se soldi=argano] Tea: «Per montare l’argano alla cisterna sono venuti due cugini del cordaio. Uno ha paura del buio, l’altro dell’altezza. Ci abbiamo messo un po’ a decidere chi andava giù.»
[se presente.kaelos & protagonista!=kaelos] Kaelos: «Quanto a me, l’accordo scadeva ieri al tramonto. Se le sta bene, rimango finché avremo finito le nostre faccende al porto.»
[se soldi=tenute | soldi=debito | soldi=famiglia | soldi=offerta] Tea: «I letti per adesso non li ho ordinati.»
// ↓ aggiunta (agganci.txt, riga 1126)
[se morti>=1 & bambini_morti=0] Tea: «Il funerale per chi è morto alla fontana è domani alle sei, sulla scogliera. Se a quell’ora sarete già in viaggio, nessuno ve ne farà una colpa.»
[se sorte.pescatore=ferita & bambini_morti=0] Tea: «Il pescatore ha già venduto la stessa storia a tre malati. Al terzo ho dovuto spiegare che la pera non la passa l’ospizio.»
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 339)
[se protagonista=fede_buona & tea!=amica] Io: «Tea, se oggi Lino e sua moglie si alzano, per favore li faccia bere dalla brocca della cisterna anche mentre aspettano il traghetto.»
[se protagonista=fede_buona & tea=amica] Io: «Tea, se oggi Lino e sua moglie si alzano, per favore falli bere dalla brocca della cisterna anche mentre aspettano il traghetto.»
[se protagonista=fede_neutra & tea!=amica] Io: «Tea, se le arrivano due descrizioni dello stesso morto, me le tenga separate. Vorrei leggerle senza sapere chi le ha portate.»
[se protagonista=fede_neutra & tea=amica] Io: «Tea, se ti arrivano due descrizioni dello stesso morto, tienimele separate. Vorrei leggerle senza sapere chi le ha portate.»
[se protagonista=fede_malvagia] Io: «Bastiano, se sente parlare un bicchiere lo copra col piattino. Voglio sapere se si sente anche da sotto.»
// ↑ fine aggiunta
[se bambini_morti>=1] Tea: «Il funerale è alle dieci, sulla scogliera. Lo fanno insieme per tutti quelli della fontana. Nessuno si aspetta che restiate.»

[se casa=fornaia & perdita=tutti] I nipoti della fornaia fanno colazione in fondo alla sala. Bastiano ha messo due sgabelli uno sull’altro perché il più piccolo arrivi alla tazza.
[se perdita=no] Nico, Lina e Tito aspettano sulla porta. Appena vedono {nome}, chiedono tutti insieme la stessa cosa. «Quando arriva a Velhaven guarda se da lì si vede il mare?»


[se tea=amica] Tea: «Già che ti ho qui, mi fai una cortesia?»
[se tea!=amica] Tea: «Già che è qui, mi fa una cortesia?»
Tea: «Ieri sera è tornato il carro che porta i panni dell’ospizio al lavatoio. Di solito ci metto mezz’ora a levare il fango dalle ruote. Ieri erano pulite.»
Io: «Dov’è il lavatoio?»
Tea: «Vicino al terzo ponte sul Verno, dove si può guadare il fiume. A piedi ci vogliono quattro ore. Vorrei sapere se ieri ci sono arrivati. Stamattina il carro è ripartito prima dell’alba e ho fatto appena in tempo a guardare sotto il sedile.»
? [colore] «E i panni, almeno quelli li hanno lavati?» -> resta
  Tea: «Sotto il sedile c’era il mio fagotto. Ancora col nodo che ci avevo fatto io. Potevano anche dirmelo, no?»
? [colore] [se guarito=mina] «Mina come sta?» -> resta
  Tea: «Mi ha chiesto quando può tornare a casa. Gliel’ho già detto due volte. Vuole sentirselo dire ancora.»
? [colore] [se guarito=giusto] «Giusto è tornato al campanile?» -> resta
  Tea: «No, gli ho nascosto le scarpe. Un altro giorno a letto lo fa.»
? [bivio] [animo bene] [se bambini_morti>=1 & !visto.sp_funerale] Resto per il funerale e poi scendo in paese. -> sp_funerale
? [eco] [se disegno=copia & promessa=no & perdita!=no] «Bastiano, a Velhaven vado a vedere se si scorge il mare. Lo prometto.» -> resta {promessa=si}
  Bastiano: «Lo dirò a casa. A me quando passavo di là non è mai venuto in mente di guardarci.»
? [bivio] [se pista=santuario] «Pensavo di salire a Santa Maren. Prima di partire guardo sulla carta dove posso chiedere del carro.» -> sp_bivio
? [bivio] [se pista=miniera] «Per la miniera di Pietragrigia ci sono due strade. Controllo sulla carta quale passa dal guado.» -> sp_via
? [bivio] [se pista=sottoporto] «A Sottoporto cerco chi ha trasportato la cassa. Forse conosce anche il carrettiere.» -> sp_banchina
? [bivio] [se pista=sonno | pista=no] «Al porto qualcuno conoscerà il carrettiere. Vediamo quanto ci vuole per arrivarci.» -> sp_banchina
? [bivio] [se pista=sonno | pista=no] «Vorrei parlare con Madre Alba al santuario. Vediamo se riusciamo a fare anche il giro dal guado.» -> sp_bivio
? [bivio] [se pista=sonno | pista=no] «Cerco il terzo ponte sulla carta. Se prendiamo la via bassa per la miniera, posso chiedere alle lavandaie.» -> sp_via
// ↓ aggiunta (agganci.txt, riga 29)
~ devia sp_bivio -> vg_mattino
~ devia sp_via -> vg_mattino
~ devia sp_banchina -> vg_mattino
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 393)
? [svolta] [se devoto & (fede=ammonito | fede=disgrazia | fede=rinuncia)] Mi fermo al carro dei cambi. Voglio parlare del mio servizio. -> ira_appello {ira_dove=sp_colazione}
// ↑ fine aggiunta
```

#### `sp_funerale` — Alle dieci

*capitolo2/01-mattino.txt, riga 105.* Si arriva da: `sp_colazione`. Porta a: `vg_mattino`.

```text
== sp_funerale | luogo: scogliera | titolo: Alle dieci
! funerale=si
Alle dieci sulla scogliera tira vento. Bastiano aspetta che siano saliti tutti.
[se casa=tessa & perdita=bambino] Tessa tiene nel palmo il gesso di Nico. Il vento le porta la polvere bianca sul grembiule. I tre figli le si stringono intorno.
[se casa=tessa & perdita=tutti] Il maggiore dei tre fratelli tiene in mano l’ago di Tessa, avvolto nel filo. Il più piccolo gli tiene la mano libera.
[se casa=cordaio & perdita=bambino] Il cordaio ha in mano lo spago con cui Lina misurava la strada. Sua moglie ne prende un capo. Fra loro lo spago si tende.
[se casa=cordaio & perdita=tutti] La moglie del cordaio stringe nel pugno la chiave del banco e lo spago di Lina. I figli le si riparano dietro, al coperto dal vento.
[se casa=fornaia & perdita=bambino] La fornaia ha acceso il forno stanotte perché a casa non riusciva a stare. Tiene in mano un panino coi tre tagli che faceva Tito.
[se casa=fornaia & perdita=tutti] I nipoti della fornaia sono saliti con Bastiano. Uno tiene in mano la chiave del forno. L’hanno trovata dove Tito teneva le sue cose.
? [colore] Tengo fermo il cancello per chi arriva dal sentiero. -> resta
? [colore] Resto in silenzio accanto agli altri. -> resta
? [eco] [se disegno=copia & promessa=no] «Bastiano, a Velhaven vado a vedere se si scorge il mare. Lo prometto.» -> resta {promessa=si}
  Bastiano: «Lo dirò a casa. A me quando passavo di là non è mai venuto in mente di guardarci.»
? [colore] Scendo in paese e apro la carta per decidere la strada. -> vg_mattino
```

#### `sp_latte` — Il posto della chiave

*capitolo2/01-mattino.txt, riga 120.* Si arriva da: `sp_giro`, `sp_dorso`, `sp_lana`, `sp_salto`, `sp_bivio`. Porta a: `sp_chiave`, `sp_due`, `sp_velluto`.

```text
== sp_latte | luogo: teca | titolo: Il posto della chiave
Nella cucina del santuario di Santa Maren due uomini cercano di far passare un letto per la porta. A ogni spinta la testiera urta contro il battente e Madre Alba, seduta sulla sponda col piede fasciato, deve reggersi al materasso per non cadere.
Alba: «Lasciate stare le gambe del letto, che poi balla. Togliete la porta.»
I due sfilano la porta dai cardini e il letto passa. Intanto il latte sul fuoco sta per traboccare. Alba scivola giù dal letto e a saltelli su un piede solo arriva appena in tempo a togliere il pentolino dal fuoco.
// ↓ aggiunta (agganci.txt, riga 215)
Alba: «Il letto mettetelo di traverso. Lì ci vuole una sedia per chi veglia le navi in nome del Sole del Ritorno. Ieri c’era un uomo che ha pregato tutta la notte nella sua lingua. Stamattina aveva ancora la voce per chiedere il cambio.»
// ↑ fine aggiunta
[se protagonista=sera] Alba: «Dov’eri?»
[se protagonista=sera] Io: «A Brel.»
[se protagonista=sera] Alba: «Questo lo so. Ho mandato a cercarti all’ospizio.»
[se protagonista=sera & confidente!=nessuno] Io (tra sé): «Per un momento ho sperato che qualcuno le avesse già detto tutto. E pensare che ho scelto con tanta cura a chi confidarlo.»
[se protagonista!=sera & presente.sera] Alba: «Sera, mi prendi gli sgabelli? Quello basso per me.»
[se protagonista!=sera & !presente.sera & caduto.sera] Sullo sgabello accanto al fuoco c’è un fodero vuoto. Alba lo raccoglie e lo posa con cura sul cuscino.
[se protagonista!=sera & !presente.sera] Alba: «Entrate, c’è posto. La porta la rimettono dopo.»
Alba versa nelle tazze il latte caldo. In fondo al pentolino resta una lunga scorza di limone.
// ↓ aggiunta (agganci.txt, riga 1001)
[se divinita=ao | divinita=ao_classico] Madre Alba benedice il latte. Mentre passa la tazza a {nome} abbassa la voce.
[se divinita=ao | divinita=ao_classico] Alba: «Hai chinato la testa, ma non hai detto una parola. Tu ci credi o no?»
[se divinita=ao | divinita=ao_classico] Io: «Io prego Ao. Non risponde a nessuno, quindi lo faccio in silenzio. Però la testa l’ho chinata per lei, che stava pregando anche per me.»
// ↑ fine aggiunta
? [colore] «Come si è fatta male?» -> resta
  Alba: «Mi sono addormentata in piedi di guardia alla teca e cadendo ho storto la caviglia. Piano, che i ragazzi sono qui fuori. A loro ho detto che avevano lasciato il pavimento bagnato.»
? [svolta] [se protagonista=sera] «Posso parlarle in privato?» -> sp_chiave
? [bivio] [se protagonista!=sera & presente.sera] «Vi aspettiamo fuori. Sera, se ha bisogno mi chiami.» -> sp_due
? [colore] «Ci mostra la teca da cui hanno rubato la Lacrima di Santa Maren?» -> sp_velluto
? [colore] [se protagonista=sera & chiave=sacca] Infilo la mano nella sacca e cerco la chiave nel calzino. «Madre Alba, possiamo parlare in privato?» -> sp_chiave
```

#### `sp_chiave` — Quando ha smesso di piovere

*capitolo2/01-mattino.txt, riga 139.* Si arriva da: `sp_latte`. Porta a: `sp_detta`, `sp_taciuta`.

```text
== sp_chiave | luogo: teca | titolo: Quando ha smesso di piovere
Alba aspetta che siano usciti tutti. Quando uno degli uomini chiede dove appoggiare la porta, gli indica il muro in fondo al cortile. Soltanto allora, con i due fuori portata d’orecchio, riprende a parlare.
Alba: «Hai fatto colazione?»
Io: «Qualcosa.»
Alba: «Sei qui per il turno di stanotte?»
Io: «No. È per quella notte che hanno rubato la Lacrima. Si ricorda la pellegrina coi guanti neri? È tornata dopo che lei era andata a dormire.»
Alba: «Mi sono svegliata che aveva già smesso di piovere.»
Io: «Non lo sapevo. Tornando a letto ho guardato sotto la sua porta. Era buio.»
[se chiave=collo] Io (tra sé): «Se mi tolgo la chiave dal collo adesso, mentre mi guarda, dovrò pur spiegarle perché gliela rendo.»
[se chiave=mano] Io (tra sé): «Ho stretto così forte la chiave che mi sono rimasti i segni dei denti sul palmo.»
? [colore] «Che cosa l’ha svegliata?» -> resta
  Alba: «Un rumore in cortile. Ho guardato giù dalla finestra e ho visto il gatto tutto bagnato. Mi sono detta che era lui.»
? [svolta] [animo legge 2] «Le ho aperto io. È venuta a chiedere una candela per sua madre e l’ho lasciata entrare.» -> sp_detta {alba=detto}
? [eco] [animo caos] «Avrei dovuto svegliarla. È questo che volevo dirle.» -> sp_taciuta {alba=taciuto}
```

#### `sp_detta` — Il turno di stanotte

*capitolo2/01-mattino.txt, riga 154.* Si arriva da: `sp_chiave`, `sp_taciuta`. Porta a: `sp_velluto`.

```text
== sp_detta | luogo: teca | titolo: Il turno di stanotte
Alba beve un lungo sorso di latte. È ancora così caldo che le vengono le lacrime agli occhi.
Alba: «L’hai vista uscire?»
Io: «Io…»
Alba: «Pensaci bene. Aveva qualcosa in mano?»
[se guanti=voce] Io: «Non lo so. Mi ricordo meglio la voce. Se chiudo gli occhi la sento ancora.»
[se guanti!=voce] Io: «Mi ricordo i guanti. Non so cosa avesse in mano.»
Alba: «Va bene. Dammi la chiave.»
La chiave scivola sul tavolo fino alla mano di Alba. Lei ci posa sopra la tazza per sbaglio e un po’ di latte si rovescia sulla tovaglia.
Io: «Chi tiene la porta stanotte?»
Alba: «Viene il mugnaio. Se ti ricordi qualcosa, anche in piena notte…»
Io: «La sveglio.»
Alba: «Sì.»

Fuori in cortile i due uomini discutono a bassa voce se sia il caso di rimettere la porta sui cardini. Uno dei due si affaccia in cucina. Alba gli fa cenno di aspettare e spezza a metà il pane rimasto sulla tavola.
Alba: «E adesso me lo dici che cosa hai mangiato?»
? [colore] «Un po’ di pane. Abbiamo avuto un problema col pesce.» -> sp_velluto
  Alba si ferma col pane a mezz’aria.
  Alba: «Per caso era di rame?»
? [colore] «Posso restare qui a finire il latte?» -> sp_velluto
  Alba accosta i due sgabelli. Quando uno degli uomini bussa allo stipite, il latte nel pentolino è ormai freddo.
```

#### `sp_taciuta` — Il latte freddo

*capitolo2/01-mattino.txt, riga 176.* Si arriva da: `sp_chiave`. Porta a: `sp_detta`, `sp_velluto`.

```text
== sp_taciuta | luogo: teca | titolo: Il latte freddo
Alba: «E se mi avessi svegliata, che cosa mi avresti detto?»
Dal cortile arriva un colpo di martello, seguito da un urlo. Uno dei due uomini si tiene il pollice stretto fra le ginocchia. Alba prende una benda dal cassetto e zoppica fuori a fasciargli la mano.
Io (tra sé): «Se esco adesso posso raggiungere gli altri senza nemmeno passarle davanti.»
Alba: «Sei ancora qui. Bene. Allora puoi prendere tu il turno di stanotte?»
Io: «Dobbiamo partire.»
Alba prende dalla mensola il foglio dei turni e lo stende sul tavolo accanto alle tazze. Nella colonna di destra, sotto la voce “Notte”, compare quasi sempre il suo nome.
? [colore] «Mi fa vedere chi è di guardia il giorno di mercato?» -> resta
  Alba: «Di solito io. Se me lo ricordo in tempo chiedo il cambio al mugnaio, ma poi bisogna andarlo a prendere e faccio prima da me.»
? [svolta] [animo legge 2] «Aspetti. Non voglio che mi rimetta di guardia senza sapere che quella donna l’ho fatta entrare io.» -> sp_detta {alba=detto}
? [eco] [animo caos] Le avvicino il lume perché legga meglio. Lascio che scelga un’altra persona. -> sp_velluto {alba=taciuto}
```

#### `sp_due` — Dalla parte del cortile

*capitolo2/01-mattino.txt, riga 188.* Si arriva da: `sp_latte`. Porta a: `sp_velluto`.

```text
== sp_due | luogo: teca | titolo: Dalla parte del cortile
Dal cortile, fra un colpo di martello e l’altro, si sente il tintinnio di un cucchiaino contro una tazza. Quando la porta è di nuovo sui cardini e gli uomini hanno raccolto gli attrezzi, il cucchiaino batte ancora allo stesso ritmo.
[se presente.sera & protagonista!=sera] Sera: «Mi scusi, può venire un momento?»
Il tintinnio cessa. Alba ha in mano la chiave del santuario.
Alba: «Stasera ho bisogno di qualcuno che tenga aperto finché arriva l’ultima barca. Conoscete una persona di cui posso fidarmi?»
[se presente.sera & protagonista!=sera] Sera: «Madre Alba, posso raccontare della chiave anche agli altri?»
Alba: «Certo, Sera. Diglielo tu. Io intanto cerco qualcuno che ti dia il cambio.»
? [colore] «Al porto chiedo a chi finisce il turno presto.» -> sp_velluto {alba=visita}
  Alba strappa un angolo del foglio dei turni e ci scrive a che ora bisogna presentarsi al santuario.
? [eco] «Potremmo chiedere a Bastiano di chiudere per una sera.» -> sp_velluto {alba=visita, fiducia_sera+1}
  [se presente.sera & protagonista!=sera] Sera: «Dice sempre che c’è posto per un altro a cena. Vediamo se viene lui, una volta.»
```

#### `sp_velluto` — Il volo delle candele

*capitolo2/01-mattino.txt, riga 200.* Si arriva da: `sp_latte`, `sp_due`, `sp_taciuta`, `sp_detta`. Porta a: `sp_discesa`.

```text
== sp_velluto | luogo: teca | titolo: Il volo delle candele
Nella cappella di Santa Maren le candele ardono anche di giorno, disposte in due file ai lati dell’altare. Appena Alba solleva il coperchio della teca vuota, le fiammelle si staccano dagli stoppini e corrono basse sulle lastre di pietra. Una dopo l’altra salgono sotto il vetro, dove a poco a poco si disegna il profilo di un porto al calare della sera.
Io: «Guardi, c’è una nave che esce dal porto. Quell’uomo a poppa ci sta salutando col berretto!»
Sulla vela si muove persino l’ombra del suo braccio. Poi la nave imbocca lo stretto fra due ceri e si spegne.
Alba: «Ecco. Prima tornava indietro.»
Io: «Prima che portassero via la Lacrima?»
Alba: «Sì. Si fermava qui. A volte si vedeva scendere la gente.»

Alba scosta il velluto che riveste il fondo della teca. Nel gancio che reggeva la reliquia è rimasto impigliato un filo nero.
Io: «Posso vederlo alla luce?»
Alba: «Sì, appena si riaccendono le candele. Intanto c’è dell’altro. La mattina del furto ho trovato questo sotto l’altare.»
Dal libro delle preghiere Alba estrae un cartellino di cartone strappato lungo un bordo. Sotto il prezzo è stampato un pesce di rame con un diciassette al posto dell’occhio.
[se sp_segno=1] Io: «Questo l’ho già visto. È lo stesso marchio che aveva sulla pancia il pesce che portava il messaggio di Bice.»
? [colore] «Se la nave riparte, posso provare a farle strada con la mano?» -> resta
  Alba abbassa il coperchio e lo rialza. Al riparo della mano si accende un punto d’oro.
  Io: «La sento passare. Mi ha lasciato una scia d’acqua fresca sul polso.»
  Le fiammelle tornano una a una sui loro stoppini.
? [colore] [se presente.fenwald & protagonista!=fenwald] «Professore, ha mai visto qualcosa di simile?» -> resta
  [se presente.fenwald & protagonista!=fenwald] Fenwald: «Una volta, in un bicchiere. Ho avuto la pessima idea di rovesciarlo per vedere dove andava a finire il mare.»
? [bivio] «Posso portare via il cartellino? Vorrei ritrovare chi ha fatto la consegna.» -> sp_discesa {+sp_targa}
? [colore] «Lo tenga al sicuro. Il numero me lo ricordo.» -> sp_discesa
```

#### `sp_discesa` — Il cancello di sotto

*capitolo2/01-mattino.txt, riga 222.* Si arriva da: `sp_velluto`. Porta a: `vg_discesa`.

```text
== sp_discesa | luogo: scogliera | titolo: Il cancello di sotto
[se visto.sp_conto] Io: «Per avere notizie della cassa può scrivere a Rocca Veyra. Indirizzi la lettera alla porta del pane.»
[se visto.sp_conto] Alba: «Finalmente un indirizzo. Stasera gli mando il conto di tutte le candele.»
Nonostante la fasciatura, Alba insiste per accompagnare gli ospiti fino al cancello di sotto, dove comincia la discesa verso Brel. Sulla pietra asciutta del viottolo, dalla soglia della cappella fino al bordo di una pozzanghera, si vedono decine di piccole orme bagnate.
Io: «Queste impronte sono così piccole che ne copro una con l’unghia del pollice. Vengono dalla cappella…»
[se alba=detto] Alba: «Quando torni vieni dal cancello di sotto. Lascio il chiavistello alzato.»
[se alba=taciuto] Alba: «Quando torni mi fai sapere se puoi coprirmi almeno il mattino?»
[se alba=attesa & protagonista=sera] Io (tra sé): «Per tutta la salita ho sperato che fosse lei a chiedermi chi ho fatto entrare quella notte. Adesso mi tiene aperto il cancello.»
[se alba=attesa & protagonista!=sera] Alba: «Se trovate la cassa e dentro c’è ancora la Lacrima, tenetela lontana dall’acqua. La corrente se la porta via anche dentro un pugno chiuso.»
[se ha.sp_targa] Io: «Il cartellino mi scotta in tasca. Guardi, in controluce si vede un rettangolo più chiaro sul retro. Qui c’era incollata una ricevuta, direi.»
? [svolta] [animo legge 2] [se protagonista=sera & alba=attesa & !visto.sp_conto] Mi fermo al cancello. «Senta, la notte del furto devo raccontargliela dall’inizio.» -> sp_banchina {alba=detto}
  La molla del cancello è così forte che per tenerlo aperto Alba deve puntare il piede sano contro lo stipite.
  Io: «Lasci, lo tengo io. Quella notte la pellegrina è tornata a chiedere una candela per sua madre. Le ho aperto io.»
  Alba: «E la mattina dopo, quando mi hai detto che mancava la Lacrima, perché non mi hai detto anche questo?»
  Io: «Lei mi ha chiesto se la porta era chiusa.»
  Alba: «Sì.»
  Io: «L’avevo richiusa io.»
  Alba: «Ecco perché mi hai risposto così in fretta.»

  Per un poco dalla scogliera si sente soltanto il mare. Alba blocca il cancello con una pietra.
  Alba: «Mi lasci la chiave, per favore?»
  [se chiave=mano] Sul palmo che si apre davanti ad Alba non c’è niente.
  [se chiave=mano] Io: «Mi scusi, è nell’altra mano. Mi tremano tutte e due.»
  [se chiave=mano] Alba: «Lo vedo. Vieni qui.»
  [se chiave=collo] {nome} si toglie la chiave dal collo e la porge ad Alba.

  [se chiave=sacca] {nome} cerca la chiave nella sacca e la porge ad Alba.

  Alba stringe fra le sue la mano chiusa sulla chiave e aspetta che le dita si distendano.
? [svolta] [animo legge 2] [se protagonista=sera & alba=attesa & visto.sp_conto] Mi fermo al cancello. «Senta, la notte del furto devo raccontargliela dall’inizio.» -> sp_partenza {alba=detto}
  La molla del cancello è così forte che per tenerlo aperto Alba deve puntare il piede sano contro lo stipite.
  Io: «Lasci, lo tengo io. Quella notte la pellegrina è tornata a chiedere una candela per sua madre. Le ho aperto io.»
  Alba: «E la mattina dopo, quando mi hai detto che mancava la Lacrima, perché non mi hai detto anche questo?»
  Io: «Lei mi ha chiesto se la porta era chiusa.»
  Alba: «Sì.»
  Io: «L’avevo richiusa io.»
  Alba: «Ecco perché mi hai risposto così in fretta.»

  Per un poco dalla scogliera si sente soltanto il mare. Alba blocca il cancello con una pietra.
  Alba: «Mi lasci la chiave, per favore?»
  [se chiave=mano] Sul palmo che si apre davanti ad Alba non c’è niente.
  [se chiave=mano] Io: «Mi scusi, è nell’altra mano. Mi tremano tutte e due.»
  [se chiave=mano] Alba: «Lo vedo. Vieni qui.»
  [se chiave=collo] {nome} si toglie la chiave dal collo e la porge ad Alba.

  [se chiave=sacca] {nome} cerca la chiave nella sacca e la porge ad Alba.

  Alba stringe fra le sue la mano chiusa sulla chiave e aspetta che le dita si distendano.
? [colore] [se !visto.sp_conto] Scendo al molo delle reti. -> sp_banchina
? [bivio] [se visto.sp_conto] Riprendo la strada per la porta di terra. -> sp_partenza
// ↓ aggiunta (agganci.txt, riga 34)
~ devia sp_banchina -> vg_discesa
~ devia sp_partenza -> vg_discesa
// ↑ fine aggiunta
```

### capitolo2/02-molo.txt

#### `sp_banchina` — L’ala sotto il molo

*capitolo2/02-molo.txt, riga 1.* Si arriva da: `sp_arrivo`, `sp_strada`. Porta a: `sp_volo`, `sp_strappo`, `sp_presa`.

```text
== sp_banchina | luogo: molo | titolo: L’ala sotto il molo
[se bimbo.tessa=morto & sorte.tessa!=morta] Tessa è seduta contro la chiglia della barca in secca. Al suo posto lavorano i tre figli. Devono finire la rete da carico e ne devono ancora pagare metà.
[se bimbo.tessa=morto & sorte.tessa=morta] Al posto di Tessa lavorano i tre fratelli rimasti. Hanno portato da casa gli aghi della madre per finire la rete da carico. Ne devono ancora pagare metà.

Al molo delle reti gli scaricatori di Brel stanno tirando su una cassa di ghiaccio quando dal fondo del porto arriva un boato. La banchina si solleva di un palmo e i barili in fila davanti al magazzino cominciano a rotolare verso il mare.
// ↓ aggiunta (agganci.txt, riga 1130)
[se sorte.tessa=morta & bimbo.tessa=salvo] I figli di Tessa sono al lavoro al posto della madre. Devono finire di rammendare la rete da carico e ne devono ancora pagare metà.
// ↑ fine aggiunta
[se al_molo=tessa] Tessa: «Giù!»
[se al_molo=figli] Dal molo il maggiore dei figli di Tessa grida «Giù!»
Un cavo di canapa spazza il molo all’altezza della testa. A un capo c’è ancora appesa la rete da carico e, impigliata per un piede fra le maglie, una donna con una lunga treccia rossa.
Mentre la rete la solleva fin sopra i tetti delle baracche, la donna si stringe la treccia fra i denti per avere le mani libere.
[se sp_segno=1] Io: «Bice! Dov’è la lama?»
[se sp_segno=1] Bice sputa la treccia.
[se sp_segno=1] Bice: «Nello stivale! Quello che ho ancora addosso!»
[se al_molo=tessa & sp_segno=0] Tessa: «Bice! Tieniti forte alla rete, ti veniamo a prendere!»
[se sp_segno=0 & al_molo=figli] Il maggiore dei figli di Tessa corre sotto la rete. «Bice, tieniti forte! Ti veniamo a prendere!»

Sotto di lei emerge dalla schiuma un’ala larga quanto la piazza del mercato. Fra le macchie luminose a forma di stella si apre un occhio scuro grande come una ruota. Segue Bice a ogni oscillazione della rete.
[se visto.sp_salto] Io: «È la razza che ho visto dalla barca di Remo! Ha un gancio della rete conficcato nell’ala.»
[se !visto.sp_salto] Io: «È una razza! Guardate dove le si è piantato il gancio della rete, proprio sul bordo dell’ala.»
? [bivio] [animo bene] [prova atletica 13] Afferro il cavo quando ripassa. Voglio arrivare fino a Bice. -> sp_volo / sp_strappo
? [bivio] [se presente.pizzik & protagonista!=pizzik] [prova acrobazia 12 di pizzik] «Pizzik, ti lancio io. Riesci a prenderla?» -> sp_volo / sp_strappo
? [eco] [se al_molo=tessa] Aiuto Tessa a stendere la rete sotto Bice. Lascio che sia lei a dirci quando tagliare. -> sp_presa {sp_rete=1}
? [eco] [se al_molo=figli] Stendo la rete sotto Bice coi figli di Tessa. Per tagliare aspetto il loro segnale. -> sp_presa {sp_rete=1}
? [colore] Taglio subito il cavo d’ormeggio. Cadrà in acqua, lontano dai pali. -> sp_strappo
// ↓ aggiunta (agganci.txt, riga 59)
? [bivio] [se privilegio=aggiustatutto] Libero il freno di un solo scatto per abbassare Bice sulla rete. -> sp_presa {sp_rete=1}
// ↑ fine aggiunta
```

#### `sp_tardi` — Mezzogiorno

*capitolo2/02-molo.txt, riga 25.* Si arriva da: `sp_arrivo`. Porta a: `sp_presa`, `sp_strappo`.

```text
== sp_tardi | luogo: molo | titolo: Mezzogiorno
! sp_perso=1
A mezzogiorno, scendendo di corsa dalla scogliera, si vede Bice appesa per un piede sopra il porto. Della rete da carico restano poche maglie. Il cavo si sfila dall’argano. Sotto Bice affiora l’ala di una razza enorme col gancio piantato nel bordo.
Bice: «Prendete il cavo!»
? [bivio] [prova atletica 14] Afferro il cavo insieme a chi è sceso con me dalla scogliera. -> sp_presa / sp_strappo
? [colore] Corro alla scaletta del molo. Bice sta per cadere in acqua. -> sp_strappo
```

#### `sp_volo` — Un palmo fuori portata

*capitolo2/02-molo.txt, riga 32.* Si arriva da: `sp_banchina`. Porta a: `sp_ala`, `sp_presa`.

```text
== sp_volo | luogo: molo | titolo: Un palmo fuori portata
Il cavo si tende di colpo e solleva anche il tratto di rete rimasto sul molo. Per un momento Bice è a portata di mano, poi una folata di vento la spinge al largo. Per tornare indietro deve arrampicarsi a forza di braccia, con un piede ancora prigioniero.
Bice: «La lama, presto!»
[se presente.pizzik & protagonista!=pizzik] Pizzik è già sul cavo. Si tiene con le ginocchia e le porge una lama dalla parte del manico.
[se !presente.pizzik | protagonista=pizzik] Io: «Lascia stare la rete, il coltello te lo prendo io dallo stivale. Ecco, afferra il manico.»
Bice taglia la maglia che le stringe il piede e si aggrappa alla fune. Dondola per un po’ a gambe larghe, in attesa che la razza torni a galla.
Bice: «Sai nuotare?»
Io: «Quanto lontano?»
Bice: «Fino a lì.»
L’ala passa sotto il cavo. Appena sotto il gancio, fra due chiazze luminose, si schiude una seconda bocca irta di denti minuscoli.
Io: «Se devo saltare, passami il coltello. Provo a liberarla.»
! sp_rete=1
? [bivio] «Al mio tre!» Ci lasciamo cadere sull’ala. -> sp_ala {sp_fune=volo}
? [colore] [se al_molo=tessa] «Tessa, tira!» Faccio scendere Bice per prima verso il molo. -> sp_presa
? [colore] [se al_molo=figli] «Tirate, ragazzi!» Aiuto Bice a scendere per prima verso il molo. -> sp_presa
```

#### `sp_presa` — Una maglia alla volta

*capitolo2/02-molo.txt, riga 48.* Si arriva da: `sp_banchina`, `sp_volo`, `sp_tardi`. Porta a: `sp_ala`, `sp_chiglia`, `sp_negata`, `sp_taglio`.

```text
== sp_presa | luogo: molo | titolo: Una maglia alla volta
[se (da_tessa!=nessuno | rammendo!=no) & al_molo=tessa] Tessa: «Queste maglie stringono. Se le avvolge attorno al gomito, le resta una mano libera.»
[se da_tessa=nessuno & rammendo=no & al_molo=tessa] Tessa: «Metta il gomito qui. La mano la lasci libera. La vuole usare anche domani, sì?»
[se visto.sp_volo] Bice scende lungo la fune finché riesce ad appoggiare i piedi sulla rete tesa sopra la chiatta.
[se al_molo=tessa & !visto.sp_volo] Tessa tende una seconda rete fra la banchina e la prua di una chiatta. Appena Tessa dà il segnale, Bice piomba nella rete di schiena, col coltello ancora in pugno. La rete si abbassa fin quasi a toccare l’acqua e il fasciame della chiatta scricchiola sotto lo strappo.
[se al_molo=figli & !visto.sp_volo] I figli di Tessa tendono una seconda rete fra la banchina e la prua di una chiatta. Il maggiore aspetta che Bice sia proprio sopra di loro e grida «Ora!» Bice cade di schiena nella rete, col coltello in pugno. Le maglie sfiorano l’acqua e il fasciame della chiatta scricchiola.
[se !visto.sp_volo] Per un attimo nessuno si muove. Poi dalla rete spunta una mano che stringe un coltello.
[se !visto.sp_volo] Bice: «Qualcuno lo prende? Non riesco a girarmi.»
[se !visto.sp_volo] Io: «Tienilo per il manico e dammi l’altra mano. Appoggia un piede sul bordo. Così, adesso tira.»
Bice riesce a reggersi in piedi. Sulla caviglia si distinguono già i segni delle maglie.
[se presente.hilde] Hilde: «Siediti. Se dici che non hai niente, giuro che ti ci metto io.»
Bice: «Va bene. Ma staccatela da quel ferro o ci porta via il molo.»
[se bimbo.tessa=morto & funerale=si] Il maggiore dei figli di Tessa riconosce {nome}. «Ci siamo visti sulla scogliera. Se vuole passare sotto l’ala, prenda la nostra barca. La mettiamo in acqua noi.»
? [bivio] [animo bene] Prendo il coltello e scendo con la rete fin sul dorso della bestia. -> sp_ala {sp_fune=volo}
? [eco] [se al_molo=tessa] «Tessa, la sua barca può passarci sotto?» -> sp_chiglia {sp_fune=larga}
? [eco] [se sorte.tessa=morta & bimbo.tessa=salvo] «Con la barca di vostra madre riusciamo a passarci sotto?» -> sp_chiglia {sp_fune=larga}
? [eco] [se bimbo.tessa=morto & funerale=si] «Sì, proviamo a passarci sotto con la vostra barca.» -> sp_chiglia {sp_fune=larga}
? [eco] [se bimbo.tessa=morto & funerale=no] «Con la barca di vostra madre riusciamo a passarci sotto?» -> sp_negata
? [colore] Apro il fermo dell’argano. Si porterà dietro la rete. -> sp_taglio {sp_fune=taglio}
```

#### `sp_strappo` — Fra i pali

*capitolo2/02-molo.txt, riga 68.* Si arriva da: `sp_banchina`, `sp_tardi`. Porta a: `sp_chiglia`, `sp_negata`, `sp_taglio`.

```text
== sp_strappo | luogo: molo | titolo: Fra i pali
La corda cede con un rumore secco. Bice descrive un arco sopra la banchina e sparisce in acqua. Una scarpa finisce nel cesto di una pescivendola.
La schiuma nasconde perfino la scaletta del pontile. Poi un pugno sfonda dal basso il coperchio di una nassa e dall’apertura spunta una treccia rossa.
Bice: «Mi aiuti o aspetti che faccia le uova?»
Io: «Spingi sul fondo della nassa mentre io tiro via il coperchio!»
Il vimini cede. Bice si sfila la nassa dalla testa e la corrente la spinge contro la scaletta.
[se presente.renzo] Renzo: «Ce l’ho. Prendi l’altra mano.»
Quando arriva in cima Bice si guarda il piede nudo, poi guarda la scarpa nel cesto.
Bice: «Mi hanno detto che oggi facevo mezza giornata.»
Sotto il molo la razza dà un altro strattone. Dalle fessure fra le assi l’acqua schizza fin sopra i tetti delle baracche.

[se bimbo.tessa=morto & funerale=si] Il maggiore dei figli di Tessa riconosce {nome}. «Ci siamo visti sulla scogliera. Se vuole passare sotto l’ala, prenda la nostra barca. La mettiamo in acqua noi.»

! sp_perso=1
? [bivio] [se al_molo=tessa] Aiuto Bice ad alzarsi e chiedo a Tessa di portarmi sotto il molo. -> sp_chiglia {sp_fune=larga}
? [bivio] [se sorte.tessa=morta & bimbo.tessa=salvo] Aiuto Bice a rimettersi in piedi. «Ragazzi, mi portate sotto il molo con la barca di vostra madre?» -> sp_chiglia {sp_fune=larga}
? [bivio] [se bimbo.tessa=morto & funerale=si] Aiuto Bice ad alzarsi e accetto il passaggio sulla barca. -> sp_chiglia {sp_fune=larga}
? [bivio] [se bimbo.tessa=morto & funerale=no] Aiuto Bice a rimettersi in piedi. «Ragazzi, mi portate sotto il molo con la barca di vostra madre?» -> sp_negata
? [colore] Sgancio l’argano prima che si stacchi anche il pontile. -> sp_taglio {sp_fune=taglio}
? [colore] «La scarpa la recupero io.» -> resta
  La pescivendola l’ha già vuotata. Nella punta c’era un gamberetto vivo che si tiene per il disturbo.
```

#### `sp_negata` — Sui due tronchi

*capitolo2/02-molo.txt, riga 90.* Si arriva da: `sp_presa`, `sp_strappo`. Porta a: `sp_chiglia`, `sp_taglio`, `sp_ala`, `sp_fondo`.

```text
== sp_negata | luogo: molo | titolo: Sui due tronchi
[se sorte.tessa!=morta] La barca è in secca su due tronchi. Tessa è seduta per terra con la schiena contro la chiglia. Quando vede arrivare {nome} scuote la testa.
[se sorte.tessa!=morta] Tessa: «Lei per Nico non aveva tempo. La barca la lasci dov’è.»
[se sorte.tessa!=morta] Anche i tre figli di Tessa sono lì, accanto alla barca.
[se sorte.tessa=morta] La barca è in secca su due tronchi. Il più piccolo dei figli di Tessa tiene il remo e guarda il maggiore. Il maggiore scuote la testa. «Per mamma e Nico non vi siete fermati. La barca resta qui.»
? [bivio] [prova persuasione 13] «Se la razza si porta via il molo, si porta via anche chi ci lavora.» -> sp_chiglia / sp_taglio
? [eco] [se disegno=copia] «Venga uno di voi al remo. Decidete voi quando si torna.» -> sp_chiglia {sp_accordo=remo}
  Il maggiore riconosce la carta da pacchi che spunta dalla sacca di {nome}. «Al remo ci vengo io. Quando dico di tornare, però, mi dia retta.»
? [bivio] [prova atletica 13] Lascio la barca dov’è e scendo lungo i pali con una corda. -> sp_ala / sp_fondo {sp_fune=volo}
? [colore] Lascio stare la barca e apro il fermo dell’argano. -> sp_taglio {sp_accordo=argano}
  I ragazzi si scostano per lasciare libero il passaggio fino all’argano.
```

#### `sp_ala` — Sulla schiena della razza

*capitolo2/02-molo.txt, riga 102.* Si arriva da: `sp_presa`, `sp_negata`, `sp_volo`. Porta a: `sp_scia`, `sp_fondo`.

```text
== sp_ala | luogo: molo | titolo: Sulla schiena della razza
[se visto.sp_negata] La corda tiene. Quando l’ala passa sotto il palo, {nome} lascia la presa e ci si lascia cadere sopra.

Al primo contatto con la pelle della razza si accende una macchia azzurra. La luce corre da una macchia all’altra lungo tutta l’ala e per un istante sul molo si distinguono le facce degli scaricatori anche in fondo alle baracche.
[se al_molo=tessa] Tessa: «Giù la testa! Sta per riprendere fiato!»
[se al_molo=figli] Dal molo il maggiore dei figli di Tessa grida «Giù la testa, che riprende fiato!»
La razza inarca il dorso. Fra due file di denti si apre una fessura da cui irrompe un getto d’aria calda, carica di sale.
Io (tra sé): «Il gancio è penetrato fino alla curva. Per far uscire la punta devo spingerlo ancora un poco. Se si immerge adesso mi porta giù con lei.»
[se classe=paladino | classe=chierico] Io (tra sé): «Conosco questo tremore. Lo sento anche quando curo una ferita e chi ho sotto le mani ha paura che gli faccia ancora più male.»
? [colore] [se privilegio=gente_rete | classe=ladro] Smonto la punta avvitata del gancio e lo sfilo all’indietro. -> sp_scia {sp_rete=1}
? [bivio] [prova medicina 12] Aspetto il respiro, accompagno il ferro e lo libero. -> sp_scia / sp_fondo
? [bivio] [prova sag 12] Appoggio la mano vicino all’occhio. Provo a tenerla calma mentre lavoro. -> sp_scia / sp_fondo
? [colore] Taglio la maglia vicinissima al gancio. Almeno può allontanarsi. -> sp_fondo
```

#### `sp_chiglia` — Il lato che tira

*capitolo2/02-molo.txt, riga 116.* Si arriva da: `sp_presa`, `sp_negata`, `sp_strappo`. Porta a: `sp_scia`, `sp_fondo`.

```text
== sp_chiglia | luogo: molo | titolo: Il lato che tira
! sp_fune=larga
[se !visto.sp_negata | sp_accordo!=no] La barca di Tessa è in secca su due tronchi. Ci vogliono tutte le spalle disponibili per spingerla in acqua.
// ↓ aggiunta (agganci.txt, riga 1133)
[se sorte.tessa=morta & bimbo.tessa=salvo] Il maggiore dei figli di Tessa ripete le parole di sua madre. «Tenetela un po’ a destra, che a sinistra ci va da sola.»
// ↑ fine aggiunta
[se visto.sp_negata & sp_accordo=no] Arriva un cenno d’assenso. Il maggiore chiama i fratelli. «Prendetela a poppa. A prua spingo io.»
[se visto.sp_negata & sp_accordo=no] Ci vogliono tutte le spalle disponibili per spingere la barca in acqua.
[se bimbo.tessa=morto & sp_accordo!=remo] Il maggiore dei figli di Tessa indica la prua. «La tenga un po’ a destra, come ci ha insegnato mamma. Appena la lascia fare tira a sinistra.»
[se accanto=tessa & al_molo=tessa & !fe_ago] Tessa: «Si ricorda che le dicevo della barca? Guardi come tira a sinistra anche senza remi.»
[se al_molo=tessa & fe_ago] Tessa: «Per tirare fuori la gente da lì sotto ve la do. Poi me la riportate qui. Tenetela a destra, che tira a sinistra.»
[se da_tessa!=nessuno] Due dei figli di Tessa saltano a bordo ancora prima che la chiglia tocchi l’acqua.
[se rammendo=pagato & al_molo=tessa] Tessa: «Piano quando si china a prua. Il mio rammendo tiene, ma la stoffa lì accanto è vecchia.»
A prua l’ala della razza copre tutto il cielo. Fra la pelle dell’animale e il bordo della barca nuota un banco di pesciolini trasparenti. Dove filtra un raggio di sole si vede sul legno perfino l’ombra delle lische.
[se al_molo=tessa] Io: «Tessa, ancora una spanna a destra e ci arrivo. No, aspetti, stiamo tornando indietro!»
[se al_molo=figli] Io: «Una spanna più a destra, ragazzi, e ci arrivo. Aspettate, andiamo indietro!»
? [colore] [se al_molo=tessa] «Tessa, mi dia il remo. La teniamo ferma sotto il palo.» -> sp_scia {sp_rete=1}
  Tessa: «Punti la pala sul fondo! Il manico affonda nel fango.»
? [colore] [se al_molo=figli] «Tenete il remo con me. Se facciamo forza insieme la teniamo ferma sotto il palo.» -> sp_scia {sp_rete=1}
  Il maggiore stringe il remo insieme a {nome}. «Sul fondo ci va la pala! Se lo giriamo, il manico affonda nel fango.»
? [bivio] [se presente.sera & protagonista!=sera] [prova atletica 11 di sera] «Sera, mi tiene per la cintura? Devo sporgermi ancora.» -> sp_scia / sp_fondo
? [bivio] [prova acrobazia 12] Passo sul bordo e salto oltre il gancio. Col mio peso dovrebbe sganciarsi. -> sp_scia / sp_fondo
? [colore] Lascio andare il ferro. Voglio vedere dove s’infila quando si immerge. -> sp_fondo
```

#### `sp_fondo` — A occhi aperti

*capitolo2/02-molo.txt, riga 137.* Si arriva da: `sp_negata`, `sp_ala`, `sp_chiglia`. Porta a: `sp_ghiaccio`.

```text
== sp_fondo | luogo: nove | titolo: A occhi aperti
[se visto.sp_negata & !visto.sp_ala & !visto.sp_chiglia] La corda scivola lungo il palo bagnato. Per un momento {nome} resta a pelo d’acqua, poi l’ala si alza.

Il colpo d’ala solleva un muro d’acqua che si richiude sopra la rete. Sott’acqua, fra le bolle, per un momento è impossibile distinguere il fondo dalla superficie. Poi, in alto, compaiono i piedi di Bice che penzolano dal pontile.
La razza si infila di taglio fra due pali e le sue macchie illuminano la volta di un grande arco sommerso. Dietro le sbarre che chiudono il passaggio, un uomo mangia tranquillamente una mela.
D’un tratto l’uomo sgrana gli occhi e indica in alto.
Dalla banchina Bice cala una pertica. Quando la ritira, fra gli spruzzi si sente un gran tossire.
Bice: «Piano. Hai tutto il tempo per respirare.»
Io: «Quello con la mela…»
Bice: «Mio fratello. Gli hai fatto prendere un colpo.»
! sp_marea=1
! sp_perso=1
? [colore] «Tuo fratello respira sott’acqua?» -> resta
  Bice: «Dall’altra parte c’è aria. Ti sembra di averlo davanti, poi allunghi una mano e ti bagni fino al gomito. Anche lui, la prima settimana, tornava a casa con una manica sola da strizzare.»
? [colore] Mi lascio tirare su e chiedo un panno asciutto. -> sp_ghiaccio
? [colore] Resto ancora un attimo a guardare le luci che si allontanano. -> sp_ghiaccio
  L’ultima a spegnersi è una macchia a forma di stella appena sotto la coda.
```

#### `sp_scia` — Dietro la coda

*capitolo2/02-molo.txt, riga 155.* Si arriva da: `sp_ala`, `sp_chiglia`. Porta a: `sp_ghiaccio`.

```text
== sp_scia | luogo: molo | titolo: Dietro la coda
Appena il ferro si sfila, la rete si affloscia e l’ala torna libera.
Io: «Fate largo, che ho ancora in mano il gancio! È più lungo del mio braccio…»
Sulla banchina nessuno si muove. Tutti guardano in alto.
La razza vola sopra le case di Brel, tanto vicina ai tetti che dalla finestra dell’ospizio un malato sporge il braccio fasciato per accarezzarla. Il sole le attraversa le pinne e sui muri del porto corrono le ombre dei piccoli pesci che nuotano nel velo d’acqua rimasto sulle ali.
La bestia fa un giro attorno al campanile e si lascia cadere oltre i frangiflutti. Un’onda entra nelle cantine, solleva i coperchi dei barili e deposita sulla banchina il carico di ghiaccio che Bice stava cercando di recuperare.
[se presente.fenwald & protagonista!=fenwald] Fenwald: «Non credo che… Mi scusi, potrebbe tenermi il cappello? Voglio vedere se lo rifà.»
! sp_marea=1
! sp_rete=1
? [colore] Saluto la razza agitando il gancio. -> sp_ghiaccio
  Per un istante, al largo, si alza la punta di un’ala.
? [colore] Controllo se dall’ospizio hanno visto. -> sp_ghiaccio
  Alla finestra si sono affacciate tante facce che per farcele stare hanno dovuto aprire anche l’altra imposta.
```

#### `sp_taglio` — La parte che resta

*capitolo2/02-molo.txt, riga 169.* Si arriva da: `sp_presa`, `sp_negata`, `sp_strappo`. Porta a: `sp_ghiaccio`.

```text
== sp_taglio | luogo: molo | titolo: La parte che resta
! sp_fune=taglio
[se visto.sp_negata & sp_accordo=no] Nessuno si muove. Un palo si inclina verso il mare e {nome} corre ad aprire il fermo dell’argano.

La catena dell’argano corre sul tamburo sempre più veloce. Salta l’ultimo perno e la rete sparisce sotto la superficie.
[se al_molo=tessa] Tessa si trascina indietro per non finire in acqua.
[se al_molo=figli] Il maggiore dei figli di Tessa si aggrappa alle assi e si tira indietro appena in tempo.
La razza attraversa il porto trascinandosi dietro la rete. Quando passa di taglio fra due rocce il gancio si incastra e per liberarsi la bestia deve strapparsi un pezzo d’ala. Anche da lontano si vede la tacca che le è rimasta sul bordo.
[se al_molo=tessa] Tessa: «Va bene. Allora si ricomincia.»
[se al_molo=figli] Il ragazzo si asciuga le mani sui calzoni. «Domani ci tocca ricominciare dalla prima maglia.»
[se al_molo=tessa] Io: «La rete era sua?»
[se al_molo=figli] Io: «Quella che si è portata via era la rete di vostra madre?»
[se al_molo=tessa] Tessa: «La metà. L’altra metà la stavo ancora pagando.»
[se sorte.tessa=morta] Il ragazzo annuisce. «Mamma ne aveva pagata metà. L’altra metà la dobbiamo ancora pagare noi.»
[se al_molo=figli & sorte.tessa!=morta] Il ragazzo annuisce. «È di mamma. Per metà l’ha già pagata. Per l’altra metà ci eravamo messi d’accordo di dare qualcosa alla fine di ogni settimana.»
Bice si siede con la schiena contro l’argano e si toglie le alghe dai capelli. Sotto il pontile dondolano i resti di una cassa piena di ghiaccio. L’oste e due ragazzi si sono già tirati su i calzoni per andare a prenderla.
? [colore] [animo legge] «Quanto le devo per la mia parte?» -> resta
  [se al_molo=tessa] Tessa: «Ha visto come tirava? Se aspettava un altro po’ ci toccava pagare il molo. Venga domani, se ha tempo, che mi serve una mano.»
  [se al_molo=figli] Il ragazzo scuote la testa. «Se aspettava ancora un po’ veniva giù anche il molo. Se domani ha un’ora, ci dia una mano con la rete.»
? [eco] [animo bene] Resto a tirar su le maglie che galleggiano, anche se facciamo tardi. -> sp_ghiaccio {sp_rete=1, sp_perso=1}
? [colore] Aiuto Bice a controllare il carico. -> sp_ghiaccio
```

#### `sp_ghiaccio` — La consegna

*capitolo2/02-molo.txt, riga 191.* Si arriva da: `sp_taglio`, `sp_fondo`, `sp_scia`. Porta a: `sp_accessi`.

```text
== sp_ghiaccio | luogo: molo | titolo: La consegna
Sul molo gli scaricatori hanno raccolto tutto il ghiaccio che sono riusciti a salvare. Bice ne stacca una scheggia col dorso di un coltello e sotto la crosta bianca si vede il fianco di un pesce di rame. Dietro la lente che gli fa da occhio un granchio muove appena una zampa.
Bice: «Ce n’erano sei. Uno è partito da solo a cercare aiuto. Gli altri, se si scaldano prima di arrivare al mercato, mi scappano da tutte le parti.»
// ↓ aggiunta (agganci.txt, riga 218)
Una capitana delle isole apre una cesta. «Il primo pesce lo tengo sul ghiaccio per offrirlo a Poseidone.»
Bice: «Prenda quello sotto. Quello sopra se lo butta in mare torna al banco da solo.»
// ↑ fine aggiunta
[se sp_segno=1] Io: «Quel biglietto che aveva in pancia l’hai scritto tu?»
[se sp_segno=1] Bice: «Mentre quello scemo di mio fratello mi assicurava che il cavo teneva benissimo.»
// ↓ aggiunta (agganci.txt, riga 346)
[se protagonista=fede_buona & incarico_fede=barca] Io: «Bice, mi bastano due posti all’ombra per quando tornano a prendere i malati.»
[se protagonista=fede_buona & incarico_fede=brande] Io: «Bice, mi tieni libero il tratto di molo dove devo riportare le brande?»
// ↑ fine aggiunta
[se sp_viaggio=guado] Io: «Per il vostro ghiaccio il carro dell’ospizio è finito nel Verno.»
[se sp_viaggio!=guado] Io: «Tea mi ha chiesto del carro dell’ospizio. Quella volta che è tornato coi panni ancora da lavare, sei arrivata fino al lavatoio?»
[se sp_viaggio!=guado] Bice: «Sì, l’ho portato io. Quando sono arrivata avevano già chiuso. Ci hanno tolto un turno e adesso devo anche consegnare il ghiaccio prima dei panni. E devono ancora pagarmi per quella cassa che cantava.»
[se sp_viaggio=guado & !visto.pg_paga & sp_ruota_persa=0] Bice: «Lo so. Finito il giro qui sotto vado a vedere che cosa serve al carrettiere. Ci hanno tolto un turno e pretendono che consegniamo tutto lo stesso. Devono ancora pagarmi per quella cassa che cantava.»
[se sp_viaggio=guado & !visto.pg_paga & sp_ruota_persa=1] Bice: «Lo so. Finito il giro qui sotto procuro una ruota al carrettiere. Ci hanno tolto un turno e pretendono che consegniamo tutto lo stesso. Devono ancora pagarmi per quella cassa che cantava.»
[se sp_viaggio=guado & visto.pg_paga] Bice: «Lo so. Ci hanno tolto un turno e pretendono che consegniamo tutto lo stesso. Devono ancora pagarmi per quella cassa che cantava.»
[se ha.sp_targa] Bice prende il cartellino del santuario, asciuga con la manica il numero sotto il prezzo e se lo avvicina agli occhi.
[se !ha.sp_targa] Io: «La cassa che hanno portato giù a Sottoporto? Ti ricordi il numero della spedizione?»
Bice: «Il diciassette. Quel numero l’ho scritto tante di quelle volte per chiedere la paga che me lo ricordo anche di notte.»
[se !visto.pg_paga] Bice: «Se scopri chi ha pagato, vieni a dirmelo.»
[se visto.pg_paga] Io: «L’ha pagato la miniera, coi soldi del turno di notte. Mi manca la vostra ricevuta.»
? [colore] «Cantava? Pensavo che ronzasse.» -> resta
  Bice: «Da fuori. Con la cassa sulla spalla e l’orecchio contro il legno si sentiva una donna. Ogni volta che cambiavo spalla ricominciava da capo.»
? [colore] «Mi fai vedere come funziona il pesce?» -> resta
  Bice solleva la lente. Il granchio si gira e le presenta le pinze.
  Bice: «Con me è arrabbiato. Di solito gli fai annusare un pezzo di stoffa e lui ti trova chi la portava. Se non trova nessuno va da Bastiano, perché gli dà da mangiare.»
? [bivio] [se !visto.pg_paga] «Ci vediamo al banco dei facchini. Voglio sapere chi vi deve la paga.» -> sp_accessi
? [bivio] [se visto.pg_paga] «Ci vediamo al banco dei facchini. Vorrei confrontare la tua ricevuta con quello che ho letto alla miniera.» -> sp_accessi
? [eco] [animo bene] «Porto io una cassa. Così tu vai a spiegare a Tea cosa è successo al carro.» -> sp_accessi {sp_turno=1}
// ↓ aggiunta (agganci.txt, riga 702)
? [eco] [se !fe_ghiaccio] [animo male] «Se mi dai un soldo non dico a Tea che hai fatto passare il ghiaccio prima dei panni.» -> sp_accessi {fe_ghiaccio=1}
  Bice stringe il soldo nel pugno. «Mi costa meno mandarle un pesce. Tea lo sa aprire.»
// ↑ fine aggiunta
```

#### `sp_accessi` — Sotto le cantine

*capitolo2/02-molo.txt, riga 216.* Si arriva da: `sp_ghiaccio`, `sp_firma`. Porta a: `sp_spugna`, `sp_parola`, `sp_grata`, `sp_firma`.

```text
== sp_accessi | luogo: molo | titolo: Sotto le cantine
Dietro il magazzino delle reti, al riparo di una tettoia, una porticina dà sulle scale che scendono a Sottoporto. Il buttafuori della gilda tiene un braccio di traverso sull’ingresso. Con la mano libera mostra a una cliente una spugna alla volta.
Io (tra sé): «Per arrivare al banco dei facchini mi serve la parola d’ordine. A meno che non ci sia un altro ingresso.»
[se sp_turno=1] Io (tra sé): «Con la cassa di Bice sulle spalle potrei passare per una persona del turno.»
[se sp_marea=1] Sotto il pontile si è scoperta una fila di sbarre. L’acqua resterà bassa ancora per poco.
[se sp_marea=0] Sotto il pontile l’acqua entra a ondate fra le sbarre di una grata. Ogni volta che si ritira, dietro si vede uno spazio asciutto.
// ↓ aggiunta (agganci.txt, riga 232)
[se devoto & (culto=viaggio | culto=natura)] Io (tra sé): «Prima di lasciarmi, Bice mi ha indicato dove mettere i piedi sotto il pontile. Dice che gliel’ha insegnato uno che portava il mio stesso segno.»
[se devoto & culto=tenebra & al_molo=tessa] Io (tra sé): «Appena ha visto il mio segno, Bice ha chiamato Tessa. Voleva che sapesse con chi scendeva a Sottoporto.»
[se devoto & culto=tenebra & al_molo=figli] Io (tra sé): «Appena ha visto il mio segno, Bice ha chiamato i figli di Tessa. Voleva che sapessero con chi scendeva a Sottoporto.»
// ↑ fine aggiunta
[se protagonista=pizzik & gilda=spugna] Il buttafuori saluta {nome} agitando una spugna nuova, grande il doppio di quella che {nome} ha comprato.
[se presente.pizzik & protagonista!=pizzik] Pizzik: «La parola la so. Se però la dico io, quello mi tiene qui finché pago.»
? [bivio] [se protagonista=pizzik | presente.pizzik | sp_turno=1 | protagonista=commilitone] Vado a parlare con quello delle spugne. -> sp_spugna
? [se !fe_vetro] [bivio] Cerco Bastiano. A chi viene a bere da lui deve pur scappare la parola d’ordine. -> sp_parola
? [bivio] Scendo sotto il pontile a guardare la grata. -> sp_grata
? [colore] [se proprio & !visto.sp_firma & al_molo=tessa] Prima di scendere lascio un messaggio a Tessa. -> sp_firma
? [colore] [se proprio & !visto.sp_firma & al_molo=figli] Prima di scendere chiedo ai figli di Tessa di tenermi un messaggio. -> sp_firma
// ↓ aggiunta (agganci.txt, riga 232)
? [eco] [se devoto & (culto=viaggio | culto=natura | (culto=tenebra & visto.sp_firma))] Seguo le impronte di Bice sui pali asciutti fino alla grata. -> sp_grata {sp_marea=1}
// ↑ fine aggiunta
```

#### `sp_firma` — Una persona che lo sappia

*capitolo2/02-molo.txt, riga 230.* Si arriva da: `sp_accessi`. Porta a: `sp_accessi`.

```text
== sp_firma | luogo: molo | titolo: Una persona che lo sappia
// ↓ aggiunta (agganci.txt, riga 50)
[se proprio & protagonista=campana] Io: «La nota che ho sentito prima dell’alba non veniva dal campanile. Le segno dove ero quando l’ho sentita.»
[se proprio & protagonista=rete & al_molo=tessa] Io: «Se a suo figlio serve una mano per finire quel rammendo, torno stasera.»
[se proprio & protagonista=corsia] Io: «Quel nome in più sul foglio dei malati non mi ha lasciato dormire. Lo metta accanto al mio, per favore.»
[se proprio & protagonista=miniera] Io: «Se non torno, lo dica a Neri. Lo trova dove si fermano i carri delle colline.»
[se proprio & protagonista=tetti] Io: «Mi fa una croce qui sopra? È il tetto da cui vedevo giù fino al molo.»
[se proprio & protagonista=carico] Io: «Con le balle di tela mi è andata bene. Stavolta, prima che firmi, mi rilegge il foglio?»
[se proprio & protagonista=commilitone] Io: «Se non mi vede tornare, lo dica a Lupo. È di guardia al magazzino.»
// ↑ fine aggiunta
[se al_molo=tessa] Tessa trova una matita e un pezzo di carta da pacchi. Sul lato buono c’è ancora l’indirizzo di una fabbrica di galleggianti.
[se al_molo=figli] Il maggiore dei figli di Tessa rimedia una matita e spiana un pezzo di carta da pacchi. Su un lato si legge ancora l’indirizzo di una fabbrica di galleggianti.
[se al_molo=tessa] Tessa: «Che nome devo scrivere?»
[se al_molo=figli] Il ragazzo appoggia la punta sul foglio. «Che nome scrivo?»
Io: «{nome}.»
Lo ripete mentre scrive. Quando arriva al bordo gira il foglio e continua sul retro.
[se al_molo=tessa] Tessa: «Così almeno se viene qualcuno a chiedere dov’è glielo mando dietro. O preferisce che gli dica di ripassare?»
[se al_molo=figli] Il ragazzo alza gli occhi dal foglio. «Se viene qualcuno a cercarla, gli dico dove trovarla o lo faccio ripassare?»
[se background=personalizzato] [adatta] Io (tra sé): «Di quelli che potrebbero venire a cercarmi qui, a uno vorrei proprio far sapere cosa ho visto.»
[se privilegio=campanaro] Io: «L’anello di bronzo sul palo della scala ha dato la stessa nota che ho sentito in piazza. Mi presti la matita, la segno sopra il mio nome.»
[se privilegio=mani_corsia] Io: «Accanto all’indirizzo disegno la croce che Tea ricama sulle lenzuola di chi deve restare a letto. Se il foglio arriva all’ospizio capirà da dove vengo.»
? [eco] «Lasci una copia del foglio all’ospizio. Ci scrivo anche quello che so della cassa.» -> sp_accessi {sp_pegno=copia}
? [eco] «Lo dica a chi viene a chiedere. Se non viene nessuno, lo racconti lei a cena.» -> sp_accessi {sp_pegno=voce}
? [eco] «Solo a me, quando torno. Non so ancora di chi posso fidarmi.» -> sp_accessi {sp_pegno=privato}
  [se al_molo=tessa] Tessa piega la carta e la cuce con due punti nella fodera del grembiule.
  [se al_molo=figli] Il ragazzo si toglie il berretto, piega il foglio in quattro e lo infila nella fodera.
```

### capitolo2/03-grata.txt

#### `sp_spugna` — Il socio di sopra

*capitolo2/03-grata.txt, riga 1.* Si arriva da: `sp_accessi`. Porta a: `sp_soldo`, `sp_scala`, `sp_grata`.

```text
== sp_spugna | luogo: molo | titolo: Il socio di sopra
Il buttafuori finisce di incartare la spugna e passa un dito sulla carta per tirare bene la piega. Intanto, da sopra la spalla della cliente, esamina una faccia alla volta le persone in attesa davanti alla scala.
[se protagonista=pizzik & soldi=debito] Buttafuori: «Cinquanta le ho segnate. Se ne hai altre centocinquanta oggi ti offro da bere io.»
[se protagonista=pizzik & soldi!=debito] Buttafuori: «Duecento. Non dirmi che le hai tutte addosso perché sentirei il tintinnio da in fondo alla scala.»
[se protagonista=pizzik & gilda=vanto] Buttafuori: «Ho detto che prepari un altro colpo. Vogliono sapere se stavolta ti bastano due giorni.»
[se protagonista=pizzik & gilda=promessa] Buttafuori: «Ho riferito quello che mi hai chiesto. Hanno detto che ti aspettano qui sotto.»
[se protagonista!=pizzik & presente.pizzik] Pizzik: «Per la spugna passo domani.»
[se protagonista!=pizzik & presente.pizzik] Buttafuori: «Per i soldi invece sei già qui. Guarda che bella cosa.»
[se protagonista!=pizzik & !presente.pizzik & protagonista!=commilitone] Buttafuori: «Il banco del ghiaccio chiude tra poco. Avete il contrassegno?»
[se protagonista=commilitone] Buttafuori: «Tu sei della compagnia di Lupo. Alla porta del magazzino stanotte c’era lui.»
[se protagonista=kaelos & accanto=pizzik & !presente.pizzik] Io (tra sé): «Il soldo è ancora nel farsetto. Ho promesso di restituirglielo e adesso ne ho l’occasione.»
[se protagonista=kaelos & accanto=pizzik & presente.pizzik] Io (tra sé): «Il soldo è ancora nel farsetto. Ho promesso di restituirglielo e preferirei farlo prima che si metta a contare i debiti di Pizzik.»
? [eco] [animo legge] [se protagonista=kaelos & accanto=pizzik] «Prima le devo rendere questo. Era in deposito da me.» -> sp_soldo {sp_restituito=1}
? [bivio] [se sp_turno=1] «Tocchi qui. Se aspettiamo ancora, il ghiaccio lo consegno in un bicchiere.» -> sp_scala {sp_via=amico}
? [bivio] [se protagonista=pizzik | presente.pizzik] «Per pagare dobbiamo scendere a parlare con chi può darci lavoro.» -> sp_scala {sp_via=amico}
? [bivio] [se protagonista=commilitone] «Lupo mi ha detto del ronzio. Vorrei scendere a vedere.» -> sp_scala {sp_via=amico}
? [colore] «Mi sa che abbiamo sbagliato magazzino.» Mi allontano e scendo sotto il molo. -> sp_grata
```

#### `sp_soldo` — L’interesse

*capitolo2/03-grata.txt, riga 19.* Si arriva da: `sp_spugna`. Porta a: `sp_scala`.

```text
== sp_soldo | luogo: molo | titolo: L’interesse
Il buttafuori si mette il soldo nel palmo. Lo gira dall’altra parte, poi apre un cassettino del banco e prende un secondo soldo. Li fa combaciare lungo il bordo.
Buttafuori: «Sì, è il mio. Vede il taglietto? Li segno tutti da quella volta che ho dato due volte il resto alla stessa persona.»
[se presente.pizzik & protagonista!=pizzik] Pizzik: «La seconda volta il resto gliel’hai dato tu, senza che te lo chiedesse.»
[se presente.pizzik & protagonista!=pizzik] Buttafuori: «Mi pare che la seconda volta avessi i baffi.»
[se !presente.pizzik] Il buttafuori aspetta un momento, come se a quel punto della storia di solito intervenisse qualcun altro. Poi ripone il soldo nel cassetto.
Buttafuori: «Quanto le devo per avermelo riportato?»
Io: «Nulla. Mi basta che si ricordi chi glielo ha mandato.»
Buttafuori: «Quello me lo ricordo bene.»
Si toglie dal passaggio. Sotto il banco, dietro le spugne, c’è un campanello con il batacchio avvolto nella lana.
? [colore] «Non lo suona?» -> resta
  Buttafuori: «Oggi no. Oggi avete fatto una cosa che mi dispiacerebbe dover spiegare di sotto.»
? [colore] Scendo prima che cambi idea. -> sp_scala {sp_via=amico}
? [eco] «A nome di chi faccio segnare la restituzione?» -> sp_scala {sp_via=amico, sp_patto=1}
  Buttafuori: «Segni quello che ha fatto la fatica di riportarlo. Se tocca sempre agli altri far bella figura, lei quando ci guadagna?»
```

#### `sp_parola` — Quello che bevono gli altri

*capitolo2/03-grata.txt, riga 35.* Si arriva da: `sp_accessi`. Porta a: `sp_sete`, `sp_pedaggio`, `sp_grata`.

```text
== sp_parola | luogo: banco_oste | titolo: Quello che bevono gli altri
Sotto la tettoia del pesce Bastiano ha sistemato un banco di assi su due barili. Da un pezzo gli scaricatori seduti al tavolo vicino lo guardano tentare di cavare il tappo di una damigiana con i rebbi di una forchetta.
Bastiano: «Se è per l’acqua calda deve aspettare che torni in piazza.»
Io: «È per la scala dietro al magazzino.»
La forchetta scivola. Il tappo cade nella damigiana.
Bastiano: «Si può sapere perché quella scala vi interessa tanto?»
[se guanti=scala] Io: «La bottonaia ha visto una donna con i guanti scendere dietro la cassa. Voglio sapere da che parte è uscita.»
[se guanti!=scala] Io: «Cerchiamo chi ha portato la cassa a Sottoporto. Per scendere serve una parola d’ordine. Pensavo che qualcuno dei suoi clienti potesse conoscerla.»
Bastiano: «Io la so. Ma se la dico a chiunque me la chieda, gli scaricatori vanno a bere da un altro.»
Al tavolo vicino due scaricatori hanno posato i bicchieri. Uno porta al bavero un fazzoletto pieno di briciole.
? [colore] «Perché gli scaricatori dovrebbero bere da un altro?» -> resta
  Bastiano: «Perché da me chiedono il solito e io so cosa portare anche quando cambiano parola. C’è voluto un anno per farmi includere nel giro.»
? [bivio] [animo caos] [prova persuasione 13] «Tea mi ha affidato una commissione per quelli di sotto. Vuole che lasci i malati e venga a chiederle la parola di persona?» -> sp_sete / sp_pedaggio
? [colpa legge lieve] [bivio] [animo caos] [prova inganno 13] «Ce l’ha già detta quello delle spugne. Ci manda a vedere se la sa anche lei.» -> sp_sete / sp_pedaggio {ira_fatto=parola}
? [colore] [se privilegio=gente_banco] Prendo l’ordinazione al tavolo vicino mentre Bastiano cerca un’altra forchetta. -> sp_sete
? [colore] Rinuncio alla parola. Andiamo dalla grata. -> sp_grata
```

#### `sp_sete` — Un goccio di pioggia

*capitolo2/03-grata.txt, riga 52.* Si arriva da: `sp_parola`. Porta a: `sp_scala`.

```text
== sp_sete | luogo: banco_oste | titolo: Un goccio di pioggia
Lo scaricatore col fazzoletto al bavero batte la forchetta sul bicchiere e alza la voce per farsi sentire sopra il chiasso del mercato.
«Per me una pioggia corta. E una lunga al collega.»
Bastiano riempie due bicchieri dalla damigiana col tappo che galleggia. In uno versa un dito di sciroppo rosso, nell’altro lascia cadere una scorza d’arancia.
Bastiano: «Mi fa il favore di servirli? Quella lunga è con la buccia. Passi da dietro, così non si mettono a fare domande.»
I due alzano i bicchieri, annusano e bevono senza protestare.

Io: «Adesso ho capito perché vengono da lei. Quale delle due devo chiedere alla scala?»
Bastiano: «Prima chieda se ha smesso di piovere. Se dice di sì, pioggia corta. Se dice di no, lunga.»
Io: «E se dice che non ha mai cominciato?»
Bastiano: «Allora ha capito il trucco. A quel punto si arrangi.»
? [colore] «Mi fa assaggiare quella corta?» -> resta
  Io: «Con tutto quello sciroppo pensavo fosse una cosa da bambini. Adesso mi brucia il naso!»
  Bastiano: «Ecco perché corta.»
? [colore] Vado a chiedere del tempo all’uomo delle spugne. -> sp_scala {sp_via=scala}
? [colore] [se protagonista=pizzik] Mi avvolgo un pezzo di grembiule intorno alla faccia prima di passargli davanti. -> sp_scala {sp_via=scala}
  Bastiano: «Se chiede perché, gli dica che è in lutto. Per il grembiule.»
```

#### `sp_pedaggio` — Cinque a testa

*capitolo2/03-grata.txt, riga 70.* Si arriva da: `sp_parola`. Porta a: `sp_scala`, `sp_fatica`, `sp_grata`.

```text
== sp_pedaggio | luogo: banco_oste | titolo: Cinque a testa
Bastiano: «Un momento. Quello col fazzoletto prima ci dava le spalle. Da quanto è che sta a sentire?»
Lo scaricatore ha già scostato la sedia. Lascia sul tavolo il bicchiere ancora pieno e, appena fuori dalla tettoia, si mette a correre verso il vicolo dei bottai.
Bastiano: «Va ad avvertire il buttafuori. Adesso per scendere toccherà pagare. Vengo anch’io, vediamo quanto vuole.»

Alla scala il buttafuori ascolta la storia fin quasi alla fine, poi solleva una mano con le dita aperte.
Buttafuori: «Cinque a testa. La parola ve la dico così domani entrate da soli. Se a qualcuno mancano i soldi, oggi paga l’oste.»
Bastiano: «Io?»
Buttafuori: «Puoi anche mandarmeli a spostare il ghiaccio. Quanto ci vorrà, un’ora?»
Bastiano ha già la mano in tasca.
Io: «Aspetti a tirar fuori i soldi. Magari ci mettiamo d’accordo.»
! sp_allarme=1
? [bivio] [animo legge] [costa 5 monete] «Pago la mia quota. Quelle degli altri le scalate dal prossimo lavoro che facciamo qui sotto.» -> sp_scala {sp_via=scala, sp_turno=1}
  Buttafuori: «Va bene. Stasera vi presentate al carico prima di ritirare la paga.»
? [eco] [animo bene] «La sua tasca la lasci stare, Bastiano. Ci mettiamo al lavoro tutti quanti.» -> sp_fatica {sp_turno=1, sp_via=scala}
? [colore] «Per oggi rinuncio. Provo sotto il molo.» -> sp_grata
```

#### `sp_fatica` — La stanza fredda

*capitolo2/03-grata.txt, riga 87.* Si arriva da: `sp_pedaggio`. Porta a: `sp_scala`.

```text
== sp_fatica | luogo: molo | titolo: La stanza fredda
La prima cassa di ghiaccio scivola appena si stacca dal mucchio. Il buttafuori la blocca col piede e strappa in due un sacco di iuta da avvolgere attorno alle maniglie.
Buttafuori: «Se senti grattare lasciala a terra e chiamami.»
[se presente.hilde] Hilde: «Avete tutto questo ghiaccio a due passi dall’ospizio?»
[se presente.hilde] Buttafuori: «Dipende da chi lo compra.»
[se presente.hilde] Hilde: «Segna il mio nome. Domani ne voglio due blocchi. E se vuoi ancora usare quel piede ti conviene levarlo da lì.»
A metà del carico, da sotto un coperchio arriva un grattare leggero.
Io: «Venga a sentire questa.»
Il buttafuori accosta l’orecchio al legno e gratta a sua volta. Da dentro rispondono con due colpetti.
Buttafuori: «Questo è sveglio. Mettilo in cima.»
Io (tra sé): «Non sento più le dita. Per chiudere la sacca mi tocca tirare la cinghia coi denti.»
! sp_perso=1
? [colore] «Adesso me la dice la parola?» -> sp_scala
  Buttafuori: «Pioggia lunga. Oggi se mi chiedono del tempo rispondo che viene giù a secchi.»
? [colore] Scendo insieme al primo carrello. -> sp_scala
```

#### `sp_scala` — Le tre scale

*capitolo2/03-grata.txt, riga 103.* Si arriva da: `sp_pedaggio`, `sp_fatica`, `sp_sete`, `sp_spugna`, `sp_soldo`. Porta a: `sp_arco`.

```text
== sp_scala | luogo: banchi | titolo: Le tre scale
[se sp_via=scala & sp_allarme=0] Io: «Ha smesso di piovere?»
[se sp_via=scala & sp_allarme=0] Buttafuori: «Magari.»
[se sp_via=scala & sp_allarme=0] Io: «Allora una pioggia lunga.»
[se sp_via=scala & sp_allarme=0] Il buttafuori alza il braccio quel tanto che basta per lasciar passare una persona alla volta a testa bassa.
[se sp_via=scala & sp_allarme=1] Il buttafuori riconosce il gruppo e solleva il braccio. «Passate pure.»
[se sp_via=amico & sp_restituito=0] Buttafuori: «Va bene. Se non vi vedo risalire prima del cambio, vengo giù e vi cerco io.»
[se sp_restituito=1] In cima alla scala il buttafuori fa tintinnare il soldo contro il coperchio del cassetto prima di rimettersi al suo posto.
La prima rampa scende in una cantina che sa di mele. Oltre le botti comincia la seconda, scavata in uno strato di conchiglie che si frantumano sotto le suole. Alla terza, dove dovrebbe esserci il muro di fondo, si apre il mare.
I gradini girano attorno a una torre sommersa. Fra la scala e il mare c’è appena un velo d’acqua verticale, così limpido che a ogni passo un branco di acciughe scatta di lato per scansare le scarpe.
[se presente.renzo] Renzo: «Uno alla volta. Se cede, provate a tornare verso il muro.»
? [colore] Infilo la punta di un dito nella parete d’acqua. -> resta
  Le acciughe scappano tutte insieme. Una sola torna indietro a mordicchiare la punta dell’unghia.
? [colore] [se protagonista=kaelos] Controllo il palmo alla luce che arriva dal mare. -> resta
  Io (tra sé): «Ho della sabbia rossa nelle pieghe della mano. Se la scuoto sui gradini… risale la scala.»
? [colore] Mi affaccio oltre il parapetto. -> sp_arco
? [colore] Tengo il passo di chi scende col carico. -> sp_arco
```

#### `sp_grata` — La nona sbarra

*capitolo2/03-grata.txt, riga 121.* Si arriva da: `sp_accessi`, `sp_parola`, `sp_pedaggio`, `sp_spugna`. Porta a: `sp_melma`.

```text
== sp_grata | luogo: nove | titolo: La nona sbarra
Sotto il pontile, dietro una cortina d’alghe, si apre un cunicolo così basso che per entrarci bisogna chinarsi. Bastano due passi perché il fracasso dei carri sulle assi del molo si perda del tutto. Resta solo il gocciolio dei vestiti.
Io: «Conto nove sbarre. Quelle otto hanno tutte le cozze attaccate alla base. Perché l’ultima è pulita? E guardate da che parte cade l’ombra.»
[se passivo.percezione>=12] Io (tra sé): «Anche se mi sposto, l’ombra rimane uguale. Sul muro accanto c’è una pennellata di ruggine ancora umida.»
[se classe=ladro] Io (tra sé): «Ho visto un pittore alla fiera far sparire una porta così. Da dietro si vedeva benissimo dov’erano i cardini.»
? [colore] Tocco la sbarra liscia. -> resta
  Io: «Mi è rimasta la vernice sul dito. La sbarra è dipinta su un’anta di pietra. Basta una spinta per farla girare.»
? [colore] Cerco una serratura nelle altre otto. -> resta
  Fra le cozze spunta la coda di un pesciolino di stagno. Sul fianco è inciso «Per chi ha fretta». Alla prima tirata il pesciolino si stacca e le sbarre restano al loro posto.
? [bivio] Spingo il muro di fianco all’ultima sbarra e passo di taglio. -> sp_melma {sp_via=grata}
? [eco] [se sp_marea=0] Aspetto che l’acqua scenda e passo sotto la fila di cozze. -> sp_melma {sp_via=grata, sp_marea=1, sp_perso=1}
```

#### `sp_melma` — Una pozzanghera in salita

*capitolo2/03-grata.txt, riga 133.* Si arriva da: `sp_grata`. Porta a: `sp_mela`, `sp_colata`, `sp_acido`.

```text
== sp_melma | luogo: nove | titolo: Una pozzanghera in salita
Oltre la grata il pavimento di pietra sale verso una scala. Diverse chiazze d’acqua grigia risalgono il pendio contro corrente, un dito alla volta. La prima raggiunge una fibbia mezza sepolta nel fango e le scorre sopra. Quando passa la seconda, della fibbia resta solo una polvere rossiccia.
[se presente.fenwald & protagonista!=fenwald] Fenwald: «Melma grigia. Per favore le tolga da davanti tutto quello che ha di ferro. Anche se è un ferro a cui non tiene, mi farebbe questa cortesia?»
[se sp_marea=1] L’acqua bassa ha lasciato scoperto un cornicione largo abbastanza per camminarci.
[se sp_marea=0] Io (tra sé): «Dove l’acqua è bassa il passaggio è stretto. Se provo a passare lì, quelle cose mi arrivano agli stivali.»
In cima alla scala un uomo legge il giornale mangiando una mela. A portata di mano ha il capo di una catena che pende dalla volta fino a sfiorare l’acqua.
Io (tra sé): «Se riesco ad afferrarla e a farmi vedere, può tirarmi su.»
? [bivio] [se sp_marea=1] [prova furtivita 12 con vantaggio] Seguo il cornicione tenendomi alla parete. -> sp_mela / sp_acido
? [bivio] [se sp_marea=0] [prova furtivita 12] Passo nei punti in cui l’acqua è più scura. -> sp_mela / sp_acido
? [bivio] [se presente.pizzik & protagonista!=pizzik] [prova furtivita 12 di pizzik] «Pizzik, fai salire la catena senza che tocchi per terra.» -> sp_mela / sp_acido
? [colore] Lancio un sasso oltre la grata per attirare le melme. Rischio di farmi sentire anche di sopra. -> sp_acido
? [colore] [se classe=mago | classe=stregone] Studio come si ritrae davanti alla corrente fredda. Apro il canaletto dell’acqua di mare. -> sp_mela
// ↓ aggiunta (agganci.txt, riga 90)
~ devia fallimenti sp_acido -> sp_colata
? [bivio] Affrontiamo la melma. -> sp_colata
// ↑ fine aggiunta
```

#### `sp_acido` — Il rumore della catena

*capitolo2/03-grata.txt, riga 146.* Si arriva da: `sp_colata`, `sp_melma`. Porta a: `sp_arco`.

```text
== sp_acido | luogo: nove | titolo: Il rumore della catena
La chiazza più vicina si gonfia. Per un momento sembra che stia per scivolare giù verso la grata, poi si appiattisce e comincia a risalire la parete. Dietro, le altre si allargano fino a coprire il passaggio.
L’uomo con la mela butta il giornale e tira la catena. Dal muro si stacca una pioggia di scaglie di ruggine.
«Via! Per di qua!»
Al suo grido si spalancano gli sportelli di legno sulla volta della galleria. Una donna rovescia di sotto un secchio di gusci d’ostrica e le melme si raccolgono attorno ai gusci con uno sfrigolio.
Io: «Ho preso la catena! Tirate!»
In tre si mettono a tirare finché l’ultimo anello non arriva sul pavimento di una cucina piena di vapore.
! sp_allarme=1
! sp_perso=1
? [colore] «Scusate il disturbo. Posso passare?» -> sp_arco
  La cuoca indica la porta col mestolo, poi controlla che non manchi niente alla fila dei coltelli.
? [colore] «Come fate a tenere le melme lontane dalle scale?» -> sp_arco
  «Con gli scarti. Ultimamente dalle fogne della città vecchia scende tanta di quella roba che sono cresciute il doppio. E adesso abbiamo finito le ostriche.»
```

#### `sp_mela` — Il lettore

*capitolo2/03-grata.txt, riga 160.* Si arriva da: `sp_colata`, `sp_melma`. Porta a: `sp_arco`.

```text
== sp_mela | luogo: nove | titolo: Il lettore
In cima alla rampa l’uomo con la mela tiene il giornale aperto sulle ginocchia. Volta pagina e sulle colonne fitte di caratteri vede un’ombra ferma accanto alla propria. Fa un salto tale che la sedia urta contro la ringhiera.
[se visto.sp_fondo] «Sei tu! Per poco non mi è andata di traverso la mela, prima, quando ti ho visto sott’acqua. Ho visto la pertica di mia sorella Bice. La prossima volta bussa.»
[se !visto.sp_fondo] «Non vi hanno insegnato a bussare?»
Io: «Alla grata?»
L’uomo indica la catena che pende sopra le melme.
«No, basta dare un colpetto alla catena. Piano, però.»
Quando richiude il giornale, sul retro compare una pianta della piazza al piano di sotto. Accanto a una macchia di sugo c’è un banco cerchiato a matita.
Io: «È lì che gli scaricatori vanno a riscuotere la paga?»
«Sì, quando ce la danno.»
? [colore] «È per quello che stai qui di guardia? Per essere il primo a riscuotere?» -> resta
  «L’ultimo. Finché c’è qualcuno in fila la signora della cucina mi tiene da parte la cena. Se vado per primo mi fanno tornare di guardia.»
? [eco] «Mi lasci la pianta del mercato? Bice mi ha detto che manca una paga.» -> sp_arco {sp_patto=1}
  L’uomo strappa l’angolo col disegno e lo porge oltre la ringhiera. «Se fanno votare per i turni, conta anche il mio voto.»
? [colore] «Ti lascio finire la mela.» -> sp_arco
```

### capitolo2/04-banchi.txt

#### `sp_arco` — La piazza di sotto

*capitolo2/04-banchi.txt, riga 1.* Si arriva da: `sp_acido`, `sp_mela`, `sp_scala`. Porta a: `sp_mercato`.

```text
== sp_arco | luogo: banchi | titolo: La piazza di sotto | perla
Io (tra sé): «Per un attimo avrei giurato che lassù ci fosse la luna. Poi ho visto il timone.»
Sopra la piazza di Sottoporto galleggia una nave dalla chiglia tonda, incrostata di conchiglie bianche. Dal selciato gli archi di pietra salgono fino alla superficie del mare. Fra i pilastri aspettano i pesci di rame, ritti sulla coda, e un ragazzo con una scala passa a caricarli uno alla volta.
Sull’arco d’ingresso è inciso «Qui nessuno ha visto niente». Sotto qualcuno ha aggiunto a matita «Ma si può chiedere quanto costa».
// ↓ aggiunta (agganci.txt, riga 1006)
[se divinita=ao | divinita=ao_classico] Sotto l’arco, {nome} alza gli occhi verso la superficie del mare. Il ragazzo con la scala si toglie il berretto e aspetta in silenzio.
[se divinita=ao | divinita=ao_classico] Io: «Passa pure, non sto pregando. Sto contando i pesci. Mi manca sempre quello che hai dietro la schiena.»
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 880)
[se credente & pantheon=terre] Al saluto che si usa alle porte dei santuari di Brel, il ragazzo con la scala risponde con un cenno del mento. Sposta la scala per lasciar passare {nome}.
[se credente & pantheon=classico] Il ragazzo con la scala sente {nome} intonare le prime note di un inno che i soldati di guarnigione hanno portato a Brel. Tiene il tempo girando la chiave di un pesce. All’ultima nota gli avanza mezzo giro.
[se credente & pantheon=reami] Il ragazzo con la scala vede {nome} toccare la pietra dell’arco con due dita e completa il saluto dei mercanti dei Reami. Sulla pietra restano quattro impronte, due nere di grasso.
[se credente & pantheon=norrene] Il ragazzo con la scala scambia il saluto di {nome} per il segnale di partenza e dà la carica a un pesce. Solo quando vede la mano ancora alzata si ricorda di rispondere al saluto dei templi del nord.
[se credente & pantheon=greche] Quando {nome} alza un’oliva per offrirla agli dèi, il ragazzo con la scala indica la conchiglia che i marinai delle isole hanno murato alla base dell’arco. Dentro c’è già un’oliva.
[se credente & pantheon=egizie] Il ragazzo con la scala riconosce il saluto dei barcaioli del grande fiume. Per rispondere deve incrociare le braccia sul petto e per un momento la scala resta in piedi da sola.
[se credente & pantheon=celtiche] Al saluto dei pellegrini delle isole verdi il ragazzo con la scala scosta i fili di lana che pendono dall’arco perché {nome} possa annodarne un altro. Quelli lasciati dai tessitori arrivano ormai fino a terra.
// ↑ fine aggiunta
[se protagonista=pizzik] Io (tra sé): «Per il conto della cassa mi serve la persona che comanda qui. Al porto la chiamano la Murena.»
[se protagonista!=pizzik] Io (tra sé): «Per il conto della cassa mi serve chi dirige la gilda. Provo a chiedere qui.»
[se sp_via=grata] Un venditore vede arrivare le prime impronte bagnate dalla grata e sposta il cesto delle ostriche all’altro capo del banco.
[se sp_via=amico] Basta un cenno del buttafuori in cima alla scala perché il ragazzo di guardia si faccia da parte.
[se sp_allarme=1] Dietro la guardiola un uomo si riallaccia il fazzoletto sul naso e sparisce dietro l’angolo.
[se sp_perso=1] Il banco degli scaricatori ha già abbassato metà della tenda. Si può ancora entrare piegando la schiena.
[se sp_perso=0] Al banco degli scaricatori una donna con una treccia rossa sta accendendo le lampade.
? [colore] Aspetto di veder partire uno dei pesci. -> resta
  Una donna in grembiule gli infila in bocca un mazzetto di viole. Il pesce punta dritto verso la superficie. La attraversa d’un balzo e sparisce in un turbine di bolle azzurre.
? [colore] [se protagonista=pizzik] Chiedo dove si trova la Murena. -> resta
  Dodici persone indicano contemporaneamente il tavolo di una donna che sta spalmando burro sul pane. Quando lei alza gli occhi hanno tutti le mani occupate.
? [colore] [se protagonista!=pizzik] Chiedo dove posso trovare chi dirige la gilda. -> resta
  Dodici persone indicano contemporaneamente il tavolo di una donna che sta spalmando burro sul pane. Quando lei alza gli occhi hanno tutti le mani occupate.
? [colore] Mi faccio spazio tra i banchi. -> sp_mercato
? [colore] [se protagonista=pizzik] Provo a entrare senza che mi riconoscano. -> sp_mercato
  Da tre banchi diversi si alzano voci che ricordano a {nome} quanto manca alla scadenza dei suoi debiti.
```

#### `sp_mercato` — Il giro dei banchi

*capitolo2/04-banchi.txt, riga 22.* Si arriva da: `sp_arco`, `fe_tela`, `ira_appello`, `fe_suola`, `sp_conchiglia`, `sp_garanzia`, `sp_pane`, `sp_occhi`, `sp_ostriche`, `sp_riprese`, `sp_facchini`, `sp_culla`, `sp_unione`. Porta a: `sp_facchini`, `sp_ostriche`, `sp_occhi`, `sp_pane`, `sp_conchiglia`, `sp_burro`, `fe_suola`, `ira_appello`, `fe_tela`.

```text
== sp_mercato | luogo: banchi | titolo: Il giro dei banchi
[se !visto.sp_mercato] Sulla parete della cisterna una grande carta di Orèvia mostra le rotte delle navi lungo la costa. A sud, nel punto in cui il Mare delle Pere si restringe attorno al porto di Brel, il pittore ha lasciato un forellino nella pietra. A ogni onda ne esce uno zampillo.
[se !visto.sp_mercato] Sul lato asciutto della piazza Bice tiene il banco dei facchini sotto una tenda a righe. Di fronte, fra due venditori di conchiglie, il ricettatore ha aperto un chiosco di ostriche. Su ogni guscio ha legato con lo spago una perla.
// ↓ aggiunta (agganci.txt, riga 350)
[se protagonista=fede_malvagia & !visto.sp_mercato] Io (tra sé): «Se è vero che un guscio porta la voce fino all’altro banco, posso provare a mettere un bicchiere vuoto fra i due e vedere che cosa arriva prima.»
// ↑ fine aggiunta
[se !visto.sp_mercato & protagonista!=pizzik] Dal fondo della piazza qualcuno chiama la donna che sta imburrando il pane. «Murena!» Lei alza gli occhi. Bice la indica a {nome}. «È lei che dirige la gilda.»
[se visto.sp_mercato] Qualcuno sopra la volta ha gettato una cima in acqua. La sua ombra serpeggia fra i banchi.
Dal fondo della piazza arriva lo schiocco di una carta buttata sul tavolo. Al banco del pane, intanto, passano di mano foglietti piegati in quattro.
[se moneta_chi=vendute & !visto.sp_ostriche] Io (tra sé): «Quelle sotto la lampada sono le monete degli annegati. Sul cartellino c’è scritto trenta. Le ho vendute a dieci.»
[se sp_prova=facchini] Le due parti della quietanza combaciano anche controluce. Il segno in fondo all’ultima riga è ancora coperto di cera.
[se visto.sp_occhi] Il ragazzo delle carte ha cambiato posizione a tutti i bicchieri.
[se sp_pane=avviso] Il pesce che ha preso la via di Panperso ha lasciato una traccia di bollicine sotto lo scafo.
? [eco] [se !visto.sp_facchini] Vado a cercare Bice al banco dei turni. -> sp_facchini
? [colore] [se !visto.sp_ostriche] Guardo che cos’ha da vendere oggi il ricettatore. -> sp_ostriche
? [eco] [se !visto.sp_occhi] Mi fermo dietro a quello che sta perdendo a carte. -> sp_occhi
? [eco] [se !visto.sp_pane] Cerco di capire perché al banco del pane si scambiano foglietti invece di pagnotte. -> sp_pane
? [colore] [se !visto.sp_conchiglia] Accosto all’orecchio una delle conchiglie appese al muro. -> sp_conchiglia
? [bivio] Vado a sedermi davanti alla Murena. -> sp_burro
// ↓ aggiunta (agganci.txt, riga 189)
? [colore] [se !visto.fe_suola] Mi chino a guardare le scarpe allineate sotto il banco dei turni. -> fe_suola
? [colore] [se credente & culto=fortuna] Faccio girare una moneta sulla carta e guardo verso quale banco rotola. -> resta
  Bice: «Se va verso il canale la fermi prima della grata.»
? [colore] [se credente & culto=legge] Controllo sulla lavagna a chi tocca servire per primo. -> resta
  Bice: «A me. Quello che ha scritto il suo nome sopra il mio non sa che la lavagna la giro io.»
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 396)
? [svolta] [se devoto & (fede=ammonito | fede=disgrazia | fede=rinuncia)] Mi fermo al carro dei cambi. Voglio parlare del mio servizio. -> ira_appello {ira_dove=sp_mercato}
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 795)
? [colore] [se !visto.fe_tela] Guardo perché una donna sta tagliando in due una vela mentre un uomo ne misura l’orlo. -> fe_tela
// ↑ fine aggiunta
```

#### `sp_facchini` — La squadra scomparsa

*capitolo2/04-banchi.txt, riga 39.* Si arriva da: `sp_mercato`. Porta a: `sp_pezzi`, `sp_culla`, `sp_mercato`.

```text
== sp_facchini | luogo: banchi | titolo: La squadra scomparsa
Al banco dei facchini Bice tiene ferma una candela mentre un ragazzo le spalma sulla caviglia una pomata che sa di resina. Ogni volta che lui sfiora un livido, la fiamma si avvicina un po’ di più ai suoi capelli.
Bice: «Dice che mi devo riposare. Ti va di tirare su quella tenda?»
Appena si alza la tenda, dall’altra parte del banco compaiono otto persone in fila. Ciascuna ha in mano metà di un foglio.
Bice: «Ecco il mio riposo. Vieni dentro.»
Bice si sposta su un lato dello sgabello per far posto.
Io: «Come fanno a riscuotere la paga con mezzo foglio?»
Bice: «Quando scarichiamo una cassa strappiamo la ricevuta in due. Metà a noi, metà a chi ritira la merce. Ivo, il contabile, mette insieme le due parti e segna la paga sul registro.»

Io: «Dov’è Ivo?»
Bice: «Me lo chiedo anch’io da due giorni. È sparito col libro e adesso dicono che il turno in cui abbiamo scaricato la cassa diciassette non c’è mai stato.»
[se sp_rete=1] Bice apre il pugno. Nella mano ha la metà superiore di un foglio pieno di cifre.
[se sp_rete=0] Bice aspetta che la tenda sia di nuovo abbassata prima di mostrare la sua metà della ricevuta. La tiene ben coperta col palmo, lontana dagli occhi della fila.
// ↓ aggiunta (agganci.txt, riga 1136)
[se sorte.tessa=morta & bimbo.tessa=salvo] Bice: «Conoscevo Tessa. Prima di fare un nodo voleva sapere quanto le davo. I figli sanno già fare tutti i nodi, ma a farsi pagare devono ancora imparare.»
[se bimbo.tessa=morto] Bice: «I figli di Tessa oggi hanno fatto il lavoro della madre. Ho segnato tutte le ore, anche quella che ci hanno messo a preparare le reti.»
[se sorte.cordaio=morta] Bice: «Le corde del cordaio le controllava lui prima di darcele. Da oggi le controlliamo due volte, io e chi ci si deve appendere.»
// ↑ fine aggiunta
? [colore] «La cassa cantava anche al ritorno?» -> resta
  Bice: «Al ritorno era vuota. È lì che abbiamo preso su un vecchio con la febbre. Per quello ci ho messo tanto a riportarla.»
? [bivio] «Possiamo cercare insieme la seconda metà. A chi l’hai consegnata?» -> sp_pezzi
? [colore] «Non voglio metterti in difficoltà. Mi basta sapere cosa c’era dentro.» -> sp_culla
? [colore] [se ha.sp_targa] Appoggio il diciassette al lato strappato del foglio. -> sp_pezzi
  Bice: «E tu questo dove l’hai trovato? C’era perfino il segno del coltello, qui. Mi sono tagliata per levarlo.»
// ↓ aggiunta (agganci.txt, riga 706)
? [eco] [se !fe_parte] [animo male] «Per testimoniare mi tengo una moneta ogni dieci che recuperi. Ti sta bene?» -> sp_mercato {fe_parte=1}
  Bice scrive la cifra accanto al nome di {nome}. «Così quando ti richiamo mi ricordo quanto costi.»
// ↑ fine aggiunta
```

#### `sp_pezzi` — Il cassetto dei resi

*capitolo2/04-banchi.txt, riga 59.* Si arriva da: `sp_facchini`, `sp_culla`. Porta a: `sp_unione`, `sp_culla`.

```text
== sp_pezzi | luogo: banchi | titolo: Il cassetto dei resi
Bice: «La seconda metà è tornata con la cassa vuota. L’hanno buttata insieme alle altre, in quel cassetto lì. Puoi provare, se hai una giornata.»
Al primo strappo della maniglia il cassetto scorre fuori dal banco, attraversa il corridoio e continua a uscire. Quando arriva al chiosco delle ostriche, il ricettatore solleva uno sportellino per farlo passare.
Bice: «Fermalo, che la volta scorsa l’abbiamo dovuto andare a riprendere alla grata.»
Il cassetto si ferma con un sobbalzo. Fra le ricevute più vecchie, scritte su scorza di betulla, spuntano foglietti coperti di lettere d’argento. Basta un soffio per farle cambiare di posto.
[se sp_rete=1] Bice si toglie la scarpa e punta il piede sul bordo per tenere fermo il cassetto. «Comincio da questa parte. Tu controlla il fondo.»
? [bivio] [prova indagare 13] Cerco la stessa filigrana sul rovescio dei fogli. -> sp_unione / sp_culla
? [bivio] [se presente.fenwald & protagonista!=fenwald] [prova indagare 13 di fenwald] «Professore, ha mai catalogato qualcosa che si muove?» -> sp_unione / sp_culla
? [colore] [se sp_rete=1 | ha.sp_targa] Confronto il bordo strappato con quello dei fogli del turno di Bice. -> sp_unione
? [colore] [se classe=mago | protagonista=fenwald] Cerco sul legno la sigla di chi l’ha costruito. -> resta
  Sul fondo c’è il timbro della Torre di Cinderwick. Qualcuno ha raschiato via la raccomandazione di inchiodare i mobili al pavimento.
? [eco] «Ci vorrà un pezzo e ci vedranno tutti. Ma se mi dai una mano li controlliamo uno per uno.» -> sp_unione {sp_perso=1, sp_allarme=1}
// ↓ aggiunta (agganci.txt, riga 62)
? [eco] [se privilegio=scrivano | privilegio=garante_carovane] Faccio combaciare i due riccioli della firma scritta a cavallo dei fogli. -> sp_unione {sp_copia=1}
// ↑ fine aggiunta
```

#### `sp_unione` — Pagato alla partenza

*capitolo2/04-banchi.txt, riga 72.* Si arriva da: `sp_culla`, `sp_pezzi`. Porta a: `sp_mercato`.

```text
== sp_unione | luogo: banchi | titolo: Pagato alla partenza
Bice accosta i due lembi strappati sul banco. L’inchiostro passa da un foglio all’altro attraverso il taglio, finché le lettere spezzate a metà tornano intere. In fondo, sotto un grumo di cera, si intravede una firma.
Io: «Fondo di Pietragrigia, turno di notte. Ricevuto alla dispensa del palazzo ducale. Cassa diciassette.»
Bice: «Leggi dopo. La riga in piccolo.»
Io: «Trasporto pagato alla partenza.»
Bice avvicina il lume alla carta. La cera si ammorbidisce e sul bordo della macchia compare il nome di Bice, scritto da una mano diversa dalla sua.
Bice: «A me hanno detto che pagavano all’arrivo. Ho fatto tutta la strada seduta sul cassone per non perdermi quello che aveva i soldi.»
[se protagonista=kaelos & firma=corretta] Io (tra sé): «Anche sulla quietanza della carovana bastava cambiare una parola per far pagare qualcun altro. Questa volta l’inchiostro è già asciutto.»
[se presente.renzo] Renzo: «Chi ha firmato per voi?»
[se presente.renzo] Bice: «Guarda la firma qui in fondo. Hanno messo una croce accanto al mio nome. Io so firmare, non ho bisogno che lo facciano per me.»
! +sp_quietanza, sp_prova=facchini
? [colore] «Posso tenerla finché sento l’altra parte?» -> sp_mercato
  Bice: «Se la perdi mi tocca riaprire quel cassetto. Pensa bene a dove la metti.»
? [eco] «La porto alla Murena. Ci mettiamo anche la tua firma, se vuoi.» -> sp_mercato {sp_copia=1}
  Bice firma così vicino alla riga falsa che l’ultima lettera si arrampica sul bordo.
```

#### `sp_culla` — La cassa da restituire

*capitolo2/04-banchi.txt, riga 88.* Si arriva da: `sp_facchini`, `sp_pezzi`. Porta a: `sp_mercato`, `sp_unione`, `sp_pezzi`.

```text
== sp_culla | luogo: banchi | titolo: La cassa da restituire
[se visto.sp_pezzi] Il cassetto si richiude con una botta. Sul banco rimane un’unica ricevuta per dodici paia di calze da battesimo. Bice la mette da parte e solleva il coperchio di una cassa piena di paglia sotto lo sgabello.
[se !visto.sp_pezzi] Bice si china e da sotto il banco trascina fuori una cassa col fondo coperto di paglia.
Sotto la paglia c’è un’imbottitura di velluto con un incavo a forma di goccia. Tutt’attorno minuscoli punti di filo nero disegnano il profilo di una scogliera. Nell’angolo, impresso a fuoco sul legno, c’è il marchio della spedizione.
[se visto.sp_velluto] Io: «È la costa sotto il santuario. Guardate, hanno ricamato perfino la finestra della cucina di Madre Alba.»
[se protagonista=sera] Io (tra sé): «La Lacrima va qui dentro con la punta in giù. La prima volta l’avevo messa al contrario e il coperchio non si chiudeva.»
Bice: «La riprendono stasera. Ho sentito che la rivogliono al palazzo del Duca. Mi fai il piacere di non dire che ci ho fatto sedere dentro uno con la febbre?»
? [colore] «Come sta adesso?» -> resta
  Bice: «L’ho portato all’ospizio. Quando sono passata a chiedere di lui dormiva. Anche la ragazza a cui l’ho chiesto.»
? [eco] «Quello lo tengo per me. Però lasciami prendere l’impronta del marchio sul fondo.» -> sp_mercato {sp_copia=1, sp_impronta=1}
? [colore] [se visto.sp_pezzi & !ha.sp_quietanza] «Riapriamo il cassetto. Stavolta un foglio alla volta.» -> sp_unione {sp_perso=1, sp_allarme=1}
? [bivio] [se !visto.sp_pezzi & !ha.sp_quietanza] «Possiamo cercare insieme la seconda metà. A chi l’hai consegnata?» -> sp_pezzi
? [colore] La aiuto a rimettere la paglia e richiudo il coperchio. -> sp_mercato
```

#### `sp_ostriche` — Il prezzo esposto

*capitolo2/04-banchi.txt, riga 102.* Si arriva da: `sp_mercato`. Porta a: `sp_riprese`, `sp_mercato`.

```text
== sp_ostriche | luogo: banchi | titolo: Il prezzo esposto
Ricettatore: «Un’ostrica?»
Io: «Quale? Quella di stoffa?»
Ricettatore: «Quella è l’unica che non si vende. Le altre le ho finite da poco.»
Sul banco del ricettatore ci sono sei valve lucidate a specchio. Da una spunta una linguetta di stoffa rosa e proprio accanto, su un cuscino di velluto, c’è posto per due monete.
[se protagonista=carico] Ricettatore: «Le sei balle di tela. Le hai riavute, no?»
[se protagonista=carico] Io: «Sì. Erano segnate a mio nome.»
[se moneta_chi=vendute] Sul cuscino le due monetine degli annegati stanno appoggiate l’una all’altra. Il ricettatore sposta appena la lampada per illuminare il prezzo. Trenta monete d’oro per la coppia.
[se moneta_chi=vendute] Ricettatore: «Se le prendi tutte e due te le incarto insieme. Fa un bell’effetto, se è per un regalo.»
[se moneta_chi!=vendute] Un cartello sopra la cassa offre dieci monete d’oro per una coppia di pezzi di bronzo con una campana. Sul retro del cartello, già pronto per essere girato, il prezzo è trenta.
? [colore] «Perché proprio in coppia?» -> resta
  Ricettatore: «Le metto ai due lati della testa, qui sulle orecchie. Chi le prova dice che sente parlare da sotto il mare. Io ci ho provato tutta la notte. Mi è venuto solo male alle braccia.»
? [bivio] [se moneta_chi=vendute] [costa 30 monete] «Le riprendo. E stavolta mi fai la ricevuta.» -> sp_riprese {moneta_chi=io}
? [colore] [se moneta_chi=vendute] «Me ne hai date dieci per tutte e due. Come sei arrivato a trenta?» -> resta
  Ricettatore: «Sono sceso per tre scale con una scarpa piena d’acqua. Il rischio non lo conti?»
? [colore] «Quella con la stoffa rosa, quanto viene?» -> resta
  Ricettatore: «Quella è per mia moglie. Ci mette gli aghi.»
? [colore] Lascio stare la merce e torno in piazza. -> sp_mercato
? [eco] [se moneta_chi=vendute] «Tienimele finché torno con la paga. Se non torno puoi venderle.» -> sp_mercato {sp_patto=1}
// ↓ aggiunta (agganci.txt, riga 733)
? [svolta] [se !fe_guscio & (allineamento=legale_malvagio | allineamento=neutrale_malvagio | allineamento=caotico_malvagio)] [animo male 2] [colpa mestieri grave] «Chi compra il bronzo?» Schiaccio l’ostrica di stoffa di sua moglie e spezzo gli aghi che ci tiene dentro per costringerlo a parlare. -> sp_mercato {fe_guscio=1, ira_fatto=guscio}
  Ricettatore: «Questa l’aveva cucita lei.»
  La serranda si abbassa. Una guardia della gilda scrive quindici monete di danni sul foglio dei pagamenti.
// ↑ fine aggiunta
```

#### `sp_riprese` — Di nuovo in tasca

*capitolo2/04-banchi.txt, riga 122.* Si arriva da: `sp_ostriche`. Porta a: `sp_mercato`.

```text
== sp_riprese | luogo: banchi | titolo: Di nuovo in tasca
Il ricettatore conta il denaro e lo riconta spingendolo con un dito da una valva all’altra.
Ricettatore: «Ecco qua, due pezzi di bronzo. Se qualcuno ti chiede da dove vengono…»
Io: «Dalla fontana, lo so.»
Ricettatore: «Ah. Allora ti ricordi anche di me.»
Mette la propria impronta sul retro di un biglietto da visita. Il dito lascia sulla carta il profilo di un’ostrica con due gambe sottili. Per un momento l’ostrica cammina, poi si ferma sotto la cifra.
[se presente.pizzik & protagonista!=pizzik] Pizzik: «Trenta. Ti ricordi che quando le abbiamo date via erano dieci, vero?»
[se presente.sera & protagonista!=sera] Sera: «Se vuole ne porto una io. In due tasche diverse dovrebbero essere più al sicuro.»
Sotto il banco qualcosa fa un piccolo rumore di passi. Il ricettatore infila la scarpa fra due assi e il rumore cessa.
? [colore] «Quelle gambe sul marchio le hai inventate tu?» -> resta
  Ricettatore: «Magari! Se ne vedi una in giro prendila dalla parte del guscio. Le gambe pizzicano.»
? [colore] Infilo le monetine in due tasche diverse. -> sp_mercato
? [colore] Provo a sentirle come dice lui prima di andar via. -> sp_mercato
  Io: «Aspetta, sento un uomo che chiama qualcuno per la cena.»
  La voce continua anche dopo che le monete sono tornate in tasca. Viene dal banco del pesce.
```

#### `sp_occhi` — Il re nel bicchiere

*capitolo2/04-banchi.txt, riga 138.* Si arriva da: `sp_mercato`. Porta a: `sp_mercato`.

```text
== sp_occhi | luogo: tavolo | titolo: Il re nel bicchiere
Un uomo con la faccia da sonno posa un re sul tavolo. Il ragazzo di fronte a lui ha già la mano tesa verso le carte quando si ferma.
Ghigo: «Scusa, mi fai vedere le altre?»
«Si scoprono alla fine.»
Ghigo: «Siamo alla fine.»
L’uomo lascia cadere le carte. Sono tre re.
Ghigo: «Perché ne hai buttato via uno?»
«Non ci ho fatto caso.»
Ghigo: «Avevi in mano solo quelli.»
L’uomo si alza per andare a bere, lasciando sul tavolo un bicchiere pieno. Il ragazzo lo ruota di mezzo giro. Sul vetro, fra i riflessi delle lampade, compare il re che ha ancora in mano.
// ↓ aggiunta (agganci.txt, riga 222)
Uno degli spettatori si sfila un asso dal polsino. «Da quando ho smesso di barare faccio un regalo a Olidammara ogni volta che scopro un trucco. Stavolta gli devo un mazzo intero.» Il ragazzo fa cenno a {nome} di avvicinarsi.
// ↑ fine aggiunta
Ghigo: «Mi chiamo Ghigo. Ti va di fare una prova? Siediti al posto suo e dimmi se da lì vedi la figura.»
[se protagonista=pizzik] Io (tra sé): «Ghigo. L’ultima volta che l’ho visto doveva stare su due cuscini per arrivare al tavolo. Adesso mi tocca alzare la testa per parlargli.»
? [colore] Mi siedo al posto dell’uomo e guardo nel bicchiere. -> resta
  Io: «Da qui vedo perfino il colore della corona. E dal tuo posto si vede la stessa cosa.»
  Ghigo: «Allora sapeva che gli vedevo le carte. Perché ha giocato lo stesso?»
? [eco] «Secondo me ti fanno vincere. Con chi hai giocato quando hai perso l’ultima volta?» -> sp_mercato {sp_ghigo=sa}
  Ghigo: «Con mio padre. Avevo undici anni.»
  Sposta il bicchiere e lascia sul tavolo un anello bagnato.
? [eco] «Si vede il re. Vuoi un consiglio? La prossima volta dagli un boccale di legno.» -> sp_mercato {sp_ghigo=sospetta}
  Ghigo: «E se poi perde lo stesso? Va bene, ci provo.»
? [colore] «Se te lo dico e poi giochiamo insieme, a me che vantaggio resta?» -> sp_mercato
  Ghigo sorride e mette da parte un mazzo ancora chiuso.
// ↓ aggiunta (agganci.txt, riga 728)
? [eco] [se !fe_carte] [animo caos] Giro il tavolo verso gli spettatori. «La prossima mano la giochiamo tutti a carte scoperte.» -> sp_mercato {fe_carte=1}
  Ghigo: «Chi punta sul primo che sbaglia?»
  L’uomo col bicchiere se lo porta al banco più lontano.
// ↑ fine aggiunta
```

#### `sp_pane` — Pane da leggere

*capitolo2/04-banchi.txt, riga 161.* Si arriva da: `sp_mercato`. Porta a: `sp_mercato`.

```text
== sp_pane | luogo: banchi | titolo: Pane da leggere
Sul banco non c’è una pagnotta. Ci sono foglietti di carta piegati in quattro e un piatto di caramelle. A chi posa un foglietto sul banco danno mezza moneta. Il bambino di una donna in fila allunga la mano verso il piatto. La madre gli abbassa il braccio.
«Se ne prendi una ci tocca restituirgli il resto.»
L’impiegato mostra le caramelle col palmo aperto. «Quelle può prenderle. Sono del signor Conto.»
[se presente.pizzik & protagonista!=pizzik] Pizzik: «Sestilio? Ecco perché non si fa vedere in giro.»
[se protagonista=pizzik] Io (tra sé): «Sestilio Conto. Una volta mi ha comprato per mezzo soldo una colazione già pagata. Era la mia.»

La donna porge il foglio oltre la spalla del bambino. È la ricevuta per una pagnotta al giorno, pagata in anticipo per tutto l’inverno al Mulino delle Brame.
Io: «Qui sotto c’è il nome di Nina Mestolo. E dice che chi presenta la ricevuta può parlare in assemblea. Se la vendete, a chi va il voto?»
«Al signor Conto, per la gilda. Nina sta a Panperso e crede ancora di averci venduto soltanto il pane.»
? [colore] «Perché cedete la ricevuta se avete già pagato il pane?» -> resta
  «Perché il mulino è sott’acqua. Se mi danno mezza moneta oggi, per stasera qualcosa da mettere in pentola lo trovo.»
? [eco] [animo legge] Mando un avviso a Nina con un pesce di rame. La gilda sta comprando anche i voti. -> sp_mercato {sp_pane=avviso}
  L’impiegato allunga il collo per leggere il messaggio. La donna gli offre una caramella, tenendogliela proprio davanti agli occhi. Il pesce parte per Panperso prima che lui riesca a scostarle la mano.
? [eco] [animo bene] Tengo fermo il foglio perché la donna possa firmare con una mano sola e portare a casa la cena. -> sp_mercato {sp_pane=vendita}
  Il bambino prende una caramella. La mette in tasca alla madre.
// ↓ aggiunta (agganci.txt, riga 713)
? [svolta] [se !fe_nina] [animo male 2] [colpa fortuna grave] «Per una moneta vi faccio passare anche il voto. A Nina dirò che avete comprato solo il pane.» -> sp_mercato {fe_nina=1, monete+1, ira_fatto=nina}
  L’impiegato paga. La donna avvicina la bocca all’orecchio del pesce di rame. «Nina, segnati anche questo nome.»
// ↑ fine aggiunta
```

#### `sp_conchiglia` — Una voce nel muro

*capitolo2/04-banchi.txt, riga 178.* Si arriva da: `sp_mercato`. Porta a: `sp_garanzia`, `sp_mercato`.

```text
== sp_conchiglia | luogo: banchi | titolo: Una voce nel muro
Dalla conchiglia appesa alla parete arriva prima il rumore del mare, poi quello di una sedia trascinata sul pavimento. Quando le gambe della sedia si fermano, una voce parla così vicino che il guscio vibra.
«Sei ancora lì?»
Io (tra sé): «Basta staccarla appena dall’orecchio e non sento più niente.»
[se protagonista=fede_malvagia] {nome} accosta un bicchiere vuoto alla conchiglia. Dal guscio arriva ancora la voce. Dal bicchiere non si sente niente.
Al banco vicino un uomo sta infilando un altro guscio in una crepa della parete. Dalla parte opposta della piazza una donna fa lo stesso, scrive l’ora sul muro e se ne va senza aspettare la risposta.
[se ascolta=1] Io (tra sé): «Giusto faceva proprio così nel letto dell’ospizio. Teneva l’orecchio contro il cuscino e aspettava.»
[se protagonista=kaelos] Io (tra sé): «Posso riprendere fiato. La voce del Creditore la riconoscerei alla prima parola.»
[se presente.kaelos & protagonista!=kaelos] Kaelos: «Se le fa una domanda, non si senta in obbligo di rispondere.»
? [colore] «Chi cerca?» -> resta
  «Quello della sedia. Mi aveva promesso che la portava su prima di pranzo.»
  Segue un lungo fracasso e qualcuno impreca. La voce adesso arriva anche attraverso le assi del soffitto.
? [colore] Chiedo al venditore perché comprano le conchiglie a coppie. -> resta
  «Una la lasci in casa. L’altra la porti con te. Finché resti sotto la stessa volta funziona. Se vai più lontano, ogni tanto ti capita la casa di un altro.»
? [bivio] [animo bene] [se protagonista=kaelos] Rifiuto il modulo che offre tre passaggi in cambio della garanzia personale di tre sconosciuti. -> sp_garanzia
? [colore] Rimetto la conchiglia nella sua nicchia. -> sp_mercato
```

#### `sp_garanzia` — Il garante

*capitolo2/04-banchi.txt, riga 195.* Si arriva da: `sp_conchiglia`. Porta a: `sp_mercato`.

```text
== sp_garanzia | luogo: banchi | titolo: Il garante
Io: «Questi qui che cosa hanno garantito esattamente?»
Il venditore si sporge dal banco. Alza il bordo del foglio, vede il timbro e si rilassa.
«Che tornate a restituire le conchiglie. Se vi perdete nel canale, vengono loro a lavorare al vostro posto.»
Io: «Gliel’ha chiesto?»
«Sono gli ultimi tre che hanno firmato. Funziona così anche per voi. Quando firmate, il prossimo che passa vi trova già sul foglio.»
Io (tra sé): «Mi brucia il palmo sinistro. Di solito basta tenerlo aperto sul legno fresco del banco. Stavolta il bruciore non passa.»
[se firma=pagata] Io (tra sé): «Ho ancora i segni delle monete che ho pagato per il garzone. Qui non dicono nemmeno quanto dovrei sborsare.»
Io: «Faccia una riga sui nomi. Se rompo qualcosa lo pago io.»
«Allora dovete lasciarmi le conchiglie.»
Io: «Le ho già lasciate.»
Il venditore guarda la nicchia, poi il foglio. Tira una riga. Il calore si ritira fino alle punte delle dita.
! sp_rifiuto=1
? [colore] «Mi dia la parte cancellata. Non vorrei che tornasse sul banco.» -> sp_mercato
  La striscia di carta si stacca con un fruscio.
  Io (tra sé): «Per un momento ha avuto il colore della sabbia di casa.»
? [colore] Resto finché anche la copia sotto il foglio è stata corretta. -> sp_mercato
  Per la seconda copia l’uomo usa il righello. Stavolta la riga è dritta.
```

### capitolo2/05-murena.txt

#### `sp_burro` — Una fetta anche per te

*capitolo2/05-murena.txt, riga 1.* Si arriva da: `sp_mercato`. Porta a: `sp_confronto`, `sp_prezzo`, `sp_sigillo`.

```text
== sp_burro | luogo: tavolo | titolo: Una fetta anche per te
In fondo alla sala la donna che dirige la gilda di Sottoporto sta spalmando il burro su una fetta di pane. Ha i capelli bianchi raccolti in un pettine di tartaruga e un piede sullo scaldino. L’altro, senza scarpa, riposa sulla traversa della sola sedia libera.
La Murena ritira il piede e con la punta delle dita spinge la sedia fuori da sotto il tavolo.
[se protagonista!=pizzik] Murena: «Prima mi fa la cortesia di tagliarmi il pane? Mi si è rotto un dente e una fetta spessa non riesco a morderla.»
[se protagonista=pizzik] Murena: «Prima tagliami il pane, fammi la cortesia. Mi si è rotto un dente e una fetta spessa non riesco a morderla.»
Accanto alla pagnotta c’è un coltello lungo e sottile. Sul dorso della lama una serie di tacche segna lo spessore esatto delle fette già tagliate.
[se protagonista=pizzik & soldi=debito] Murena: «Ho ricevuto il sacchetto. Il mio uomo non se lo aspettava. Dovresti tornare a trovarlo più spesso, gli fa bene.»
[se protagonista=pizzik & soldi!=debito] Murena: «Con te siamo a duecento. Non facciamo confusione fra quello che mi devi e quello che potrei dovere io a te.»
[se sp_restituito=1] Murena: «Il mio uomo alla scala ha speso due soldi per mandarmi un pesce ad avvertirmi che gliene hanno restituito uno. Dev’essere proprio contento.»
[se sp_pane=avviso] Murena: «Quante belle notizie per la signora Mestolo. La prossima volta il pesce lo paga lei, però.»
[se !visto.pg_paga] Io: «Cerco chi ha comprato la cassa diciassette, quella che è passata di qui la notte del furto a Santa Maren.»
[se visto.pg_paga] Io: «So già chi ha pagato il viaggio da Pietragrigia. Vorrei sapere chi ha comprato la cassa.»
Murena: «La cassa è ancora mia. Immagino che la domanda riguardi il contenuto. O stiamo parlando del prezzo del viaggio?»
? [colore] «Che cosa comprendeva il viaggio?» -> resta
  Murena: «I miei facchini portavano il carico fino a destinazione. Al cambio dei cavalli il carro entrava in un cortile privato. Nessuno aveva il permesso di aprire la cassa.»
? [bivio] [se ha.sp_quietanza] «Allora perché qualcuno ha messo la firma di Bice sulla vostra ricevuta?» -> sp_confronto
? [colore] «Mi dica quanto costa il nome.» -> sp_prezzo
? [colore] [se protagonista=fenwald | classe=mago] Prima le chiedo di mostrarmi il sigillo di una delle sue casse. -> sp_sigillo
```

#### `sp_sigillo` — Cera vergine

*capitolo2/05-murena.txt, riga 20.* Si arriva da: `sp_burro`. Porta a: `sp_prezzo`.

```text
== sp_sigillo | luogo: tavolo | titolo: Cera vergine
A un cenno della Murena un fattorino porta una scatola di legno legata con un filo. La donna lascia cadere sul nodo una goccia di cera azzurra, si sfila il pettine dai capelli e preme i denti nella cera ancora tenera.
Murena: «Ora provi ad aprirla. E quando me la rende voglio ritrovare il sigillo intatto.»
[se protagonista=fenwald] Io (tra sé): «Al corso sui sigilli ho dato la stessa prova alla mia allieva. A me ci volle quasi un inverno. Lei finì prima di cena.»
[se protagonista=fenwald & lettera=menta] Io (tra sé): «Quanto tempo è che non le chiedo della sua menta? Chissà se si capisce dalla lettera che vorrei sapere come sta lei.»
[se protagonista=fenwald & lettera=strappata] Io (tra sé): «Su uno dei pezzi della lettera potrei disegnarle il sigillo. Capirebbe subito.»
[se protagonista!=fenwald] Io (tra sé): «I denti del pettine sono tutti diversi. Se rompo la cera, per rifare il sigillo dovrei sfilarle il pettine dai capelli.»
Io: «Mi presta lo scaldino? Basta scaldare il legno da sotto. Vede come si stacca la cera? Adesso posso sfilare il filo dal lato dei cardini.»
Il coperchio si solleva. Dentro c’è un biscotto, avvolto in un quadratino di carta.
Murena: «Adesso capisco perché al ritorno mi mancava una briciola di cera dalla parte di sotto. Lo sanno fare in molti?»
? [colore] «Abbastanza da non poterle dare un nome.» -> sp_prezzo
  Murena: «Peccato. Per il nome che interessa a lei, invece, possiamo trattare.»
? [eco] [animo legge] [se protagonista=fenwald] «Ho insegnato io a farlo. Vorrei che lo mettesse in conto a me se le manca qualcosa.» -> sp_prezzo {sp_copia=1}
? [colore] Le porgo la scatola. «Il biscotto è compreso?» -> sp_prezzo
  Murena: «Lo mangi, prima che mio nipote se lo giochi a carte.»
```

#### `sp_confronto` — Una firma di troppo

*capitolo2/05-murena.txt, riga 36.* Si arriva da: `sp_burro`. Porta a: `sp_ammette`, `sp_prezzo`.

```text
== sp_confronto | luogo: tavolo | titolo: Una firma di troppo
La Murena stende sul tavolo la ricevuta della cassa diciassette e segue le righe con l’unghia fino al grumo di cera che copre la firma. Dall’altra parte della piazza Bice si è alzata per vedere meglio.
Murena: «Piano. Se vuole che quella ragazza prenda dei soldi, mi faccia vedere dove avrei sbagliato.»
@confronto sp_conti
```

#### `sp_conti`

*capitolo2/05-murena.txt, riga 41.*

```text
=== confronto sp_conti | chi: Murena | luogo: tavolo | pazienza: 3 | vinto: sp_ammette | rinuncia: sp_prezzo
sbaglio: Murena: «Questo lo rimetta via. Sta facendo vedere gli affari suoi a tutto il mercato.»
sbaglio: Murena: «Se lo guardi bene. Le pare che ci sia scritto qui chi ha preso i soldi?»
sbaglio: Murena: «Chiamiamo Bice quando avremo qualcosa da darle.»
# turno
Murena: «La seconda metà della ricevuta potrebbe non essere mai tornata qui.»
  incalza: Murena: «La cassa vuota me l’hanno rimessa sotto il banco. Può avercela portata chiunque.»
  oppone sp_quietanza: Io: «Bice ha ritrovato entrambe le metà qui a Sottoporto. Su quella restituita c’è il timbro della dispensa di palazzo.» -> avanti
# firma
Murena: «Va bene, ammettiamo che Bice abbia fatto anche il ritorno. Ma quella firma dice che ha già riscosso tutto alla partenza.»
  incalza: Murena: «Qui sotto la cera. C’è la croce dei facchini. Chi non sa firmare si fa aiutare dal capoturno.»
  oppone sp_quietanza: Io: «Avviciniamo la carta al lume. Vede? Sotto la cera c’è una croce. Un braccio passa sopra il timbro della dispensa. Come faceva a esserci già alla partenza se il timbro l’hanno messo all’arrivo?» -> vinto
```

#### `sp_ammette` — Il segno sotto la cera

*capitolo2/05-murena.txt, riga 54.* Si arriva da: `sp_confronto`. Porta a: `sp_prezzo`.

```text
== sp_ammette | luogo: tavolo | titolo: Il segno sotto la cera
La Murena inclina la ricevuta verso la luce. L’ultima goccia di cera scivola via. La donna segue con l’unghia il tratto che attraversa il timbro.
Murena: «Bice, vieni un momento.»
Bice avanza fra le sedie appoggiandosi agli schienali.
Murena: «Quanto vi spetta?»
Bice: «Con la sosta o senza?»
Murena: «Perché, vi siete fermati?»
Bice esita. Sotto il tavolo si gratta col piede sano la caviglia coperta di pomata.
Bice: «Sì. C’era un vecchio sulla strada che non si reggeva in piedi. L’ho fatto salire. La sosta la pago io.»

La Murena chiama il fattorino e gli dà la chiave di un cassetto.
Murena: «La sosta la metti sul conto di chi si è permesso di fare quella croce. Quando sappiamo chi è. Per ora lo tieni aperto.»
Bice si siede accanto al tavolo finché il fattorino torna con la paga. Prima di rimettersi in piedi conta le monete due volte. Solo allora sorride e fa cenno agli altri di avvicinarsi.
! sp_copia=1, sp_patto=1
? [colore] [se !visto.pg_paga] «Vede perché mi serve il nome di chi ha pagato?» -> sp_prezzo
  Murena: «Io lo vedo benissimo. Quello che non vedo è perché le dovrei regalare il resto della storia.»
? [colore] [se visto.pg_paga] «Vede perché mi serve il nome di chi ha ritirato la cassa?» -> sp_prezzo
  Murena: «Io lo vedo benissimo. Quello che non vedo è perché le dovrei regalare il resto della storia.»
? [colore] «E se quella croce l’avesse fatta uno dei suoi?» -> sp_prezzo
  Murena: «Mi dispiacerebbe. Mi costa un occhio ogni volta che devo insegnare il mestiere a uno nuovo.»
```

#### `sp_prezzo` — La proposta

*capitolo2/05-murena.txt, riga 75.* Si arriva da: `sp_burro`, `sp_sigillo`, `sp_confronto`, `sp_ammette`. Porta a: `sp_ponte`, `sp_carte`, `sp_segreto`, `sp_credito`.

```text
== sp_prezzo | luogo: tavolo | titolo: La proposta
La Murena spiana col coltello un panetto di burro. Con la punta della lama ci disegna in mezzo un cerchio, lo divide in due e per un po’ si dedica a correggere il disegno finché le due metà sono uguali.
Murena: «Da una parte ci metto il posto dove è arrivata la cassa e chi ha messo i soldi. Se ha già una ricevuta, le dico anche a quale porta bussare. Dall’altra parte cosa ci mette lei?»
Io: «Dipende da cosa le serve.»
Murena: «Mi serve il registro dei turni. Da due giorni Ivo, il mio contabile, se lo porta in giro sotto la giacca. Adesso è sul ponte delle paghe. Gli è caduta una borsa nel canale.»

La Murena aspetta che dal tavolo delle carte si alzi una risata, poi abbassa la voce.
Murena: «Oppure c’è mio nipote Ghigo, quello che dà le carte. Vorrei che vincesse una bella partita. La difficoltà sta nel fargli credere di aver vinto per merito suo.»
[se protagonista=pizzik] Murena: «Se ti riesce, su quello che mi devi ci mettiamo una pietra sopra. Tutto quanto.»
[se protagonista!=pizzik & presente.pizzik] Pizzik: «Per curiosità, se ci riesce si può parlare anche di quel mio piccolo…»
[se protagonista!=pizzik & presente.pizzik] Murena: «Sì. Ma stai zitto mentre gioca.»
? [colore] «E se ci provo e va male?» -> resta
  Murena: «Lei avrà la sua risposta. Io le manderò una richiesta quando ci sarà un’altra occasione. Potrebbe non piacerle, glielo dico subito.»
? [colore] «Che cosa le è rimasto da sapere, con tutta questa gente che le racconta tutto?» -> resta
  Murena: «Di lei? Un mucchio di cose. Se me ne dice una vera e che le preme, vale quanto il libro. Badi che se me la chiedono poi la vendo.»
? [bivio] «Vado da Ivo. Prima voglio sentire perché si è preso il libro.» -> sp_ponte {sp_favore=libro}
? [svolta] [animo caos] «Mi porti un mazzo. A suo nipote ci penso io.» -> sp_carte {sp_favore=carte}
? [bivio] «Una cosa mia, che potrà rivendere. Mi lasci scegliere quale.» -> sp_segreto {sp_favore=segreto}
? [eco] «Preferisco doverle un favore. Per oggi mi serve la risposta.» -> sp_credito {sp_favore=credito, sp_debito=1}
```

#### `sp_carte` — Mare alto

*capitolo2/05-murena.txt, riga 95.* Si arriva da: `sp_prezzo`. Porta a: `sp_mano`.

```text
== sp_carte | luogo: tavolo | titolo: Mare alto
Ghigo sposta la sedia di traverso perché la luce della lampada cada sulle carte. Sul tavolo, una di fronte all’altra, ci sono due navi a vele spiegate. A metà strada fra le due sta un’isola con un drago addormentato sulla spiaggia.
Ghigo: «Sai giocare a Mare alto?»
Io: «Fammi vedere come giochi tu.»
Ghigo: «A turno mettiamo una carta davanti alla nostra nave. Un vento la fa andare avanti di un posto, un vento doppio di due. Con una secca resti fermo. Vince chi arriva prima all’isola.»
Io: «E il drago?»
Ghigo: «Puoi svegliarlo una volta per mano. Con un soffio rimanda tutte e due le navi alla partenza.»
Prende un mazzetto, lo apre a ventaglio. Il drago dipinto sbadiglia e si gratta un’ala.
// ↓ aggiunta (agganci.txt, riga 952)
[se credente & divinita=tymora] Io (tra sé): «Tymora, stavolta pesco la prima che capita. Fa’ che sia vento doppio.»
// ↑ fine aggiunta
[se sp_ghigo=sa] Ghigo: «Se avevi ragione prima e qui si lasciano battere tutti, tu come pensi di giocare?»
[se sp_ghigo=sospetta] Ghigo: «Guarda. Mi sono fatto prestare un boccale dalla cucina.»
[se sp_ghigo=sospetta] Dal banco di fronte il proprietario del boccale di legno guarda con aria afflitta la birra che gli hanno lasciato in un piatto.
? [colore] «Il drago lo sveglio come?» -> resta
  Ghigo: «Grattagli qui, dove gli prudono le scaglie. Piano, che è di mio nonno e sotto ha già perso colore.»
? [eco] «La posta la scegli tu. Una cosa che vuoi davvero.» -> sp_mano {sp_patto=1}
  Ghigo: «Chi perde domani viene a giocare di nuovo. Anche se mia zia non c’è.»
? [colore] «Mescola tu. E fammi vedere bene le mani.» -> sp_mano
  Ghigo si rimbocca le maniche fino alle spalle. Dalla piega di un gomito spunta una carta. La guarda un momento, perplesso, poi la rimette nel mazzo.
```

#### `sp_mano` — A un soffio dall’isola

*capitolo2/05-murena.txt, riga 113.* Si arriva da: `sp_carte`. Porta a: `sp_grazia`, `sp_scoperto`, `sp_aperte`.

```text
== sp_mano | luogo: tavolo | titolo: A un soffio dall’isola
Ghigo vince la prima mano con due venti di fila. Alla seconda, ogni volta che pesca una secca, passa il pollice avanti e indietro sul bordo della carta.
Io (tra sé): «Ecco come ho fatto a pareggiare. Adesso però ha smesso. Forse si è accorto che gli guardavo le mani.»
Attorno al tavolo si è fatto un po’ di vuoto. La Murena, di spalle, discute con una venditrice di bottoni.
Io (tra sé): «Mi manca un posto per arrivare all’isola. Se gioco il vento ho vinto. Se gioco la secca, Ghigo può ancora battermi con un vento doppio.»
Ghigo: «Aspetta. Prima di giocare guardami un momento.»
Ghigo posa le carte coperte e indica con gli occhi la zia.
Ghigo: «Ti ha detto lei di venire qui?»
[se protagonista=pizzik & soldi=debito] Io (tra sé): «Centocinquanta monete. Con quelle che ho già dato ci compravo una barca.»
[se protagonista=pizzik & soldi!=debito] Io (tra sé): «Se riesco a perdere questa mano senza farmi scoprire, la Murena mi cancella duecento monete d’oro di debito.»
? [colpa fortuna lieve] [svolta] [animo caos] [prova inganno 14] «Vuoi che ti dica anche le carte che ho?» Sveglio il drago fingendo di aver sbagliato il conto. -> sp_grazia / sp_scoperto {ira_fatto=drago, sp_mossa=drago}
? [colpa fortuna lieve] [svolta] [animo caos] [se visto.sp_occhi] [prova inganno 14 con vantaggio] Lascio che veda la secca nel riflesso del cucchiaio. «Tu cos’avresti fatto al mio posto?» -> sp_grazia / sp_scoperto {ira_fatto=cucchiaio, sp_mossa=cucchiaio}
? [colpa tenebra grave] [eco] [animo legge] «Sì. Mi ha chiesto di perdere apposta. Se vuoi finiamo per conto nostro.» -> sp_aperte {sp_ghigo=fiducia, sp_debito=1, ira_fatto=murena}
? [colore] [animo legge] Metto giù il vento che mi fa vincere. Gli devo almeno una partita vera. -> sp_aperte {sp_ghigo=sa, sp_debito=1}
// ↓ aggiunta (agganci.txt, riga 68)
? [colpa fortuna lieve] [svolta] [animo caos] [se privilegio=teatrante] [prova inganno 14 con vantaggio] Fingo una delusione prima ancora di scoprire la carta. Lascio che sia lui a notare la secca. -> sp_grazia / sp_scoperto {ira_fatto=smorfia, sp_mossa=smorfia}
// ↑ fine aggiunta
```

#### `sp_grazia` — Il drago di carta

*capitolo2/05-murena.txt, riga 128.* Si arriva da: `sp_mano`. Porta a: `sp_verita`, `sp_conto`.

```text
== sp_grazia | luogo: tavolo | titolo: Il drago di carta
[se sp_mossa!=drago] {nome} gioca la secca. Ghigo pesca un vento doppio e la sua nave raggiunge l’isola.
[se sp_mossa=drago] Dall’isola si leva un gran fumo dorato. Il drago scavalca il bordo della carta, mette una zampa nel piatto delle briciole e soffia.
[se sp_mossa=drago] Il soffio rimanda le navi alla partenza. Ghigo copre il mazzo con entrambe le mani, ma una carta sfugge di mano a {nome} e vola sotto la sedia della venditrice di bottoni che la blocca col tacco. Quando il fumo si dirada, la donna la raccoglie e la restituisce a Ghigo.

[se sp_mossa=drago] Ghigo: «Non ci credo. Avevi il vento buono?»
[se sp_mossa=drago] Ghigo volta la carta appena recuperata.
[se sp_mossa=drago] Ghigo: «Ce l’avevi! Ti ha fregato il drago!»
[se sp_mossa=drago] Ghigo ride tanto che gli va la saliva di traverso. Si versa da bere, si bagna la camicia e finisce la mano in piedi, gocciolando sul tavolo. Con un vento doppio e uno semplice arriva all’isola e corre dalla zia a raccontarle la partita.
[se sp_mossa!=drago] Ghigo corre dalla zia a raccontarle come ha vinto.
Da sopra la spalla del nipote la Murena fa un piccolo cenno d’intesa.
[se protagonista=pizzik] Poi ripiega in quattro il conto di {nome}, lungo due anni, e lo lascia sul tavolo da gioco. In fondo c’è scritto «Saldato».
[se protagonista!=pizzik & presente.pizzik] Poi ripiega in quattro il conto di Pizzik, lungo due anni, e lo lascia sul tavolo da gioco. In fondo c’è scritto «Saldato».
! sp_grazia=1
? [colore] [se sp_mossa=drago] «Posso tenere il drago un attimo?» -> resta
  Io: «Pesa poco più di un passero. Che zampe calde!»
  Il drago si rimette a dormire con un occhio aperto.
? [svolta] [animo legge] Lo raggiungo prima che vada a vantarsene con gli amici. «Ghigo, devo dirti perché ho giocato quella carta.» -> sp_verita {sp_ghigo=fiducia}
? [eco] Lo lascio raccontare la partita. È stata questa la promessa. -> sp_conto {sp_ghigo=sospetta}
```

#### `sp_scoperto` — La carta in mano

*capitolo2/05-murena.txt, riga 148.* Si arriva da: `sp_mano`. Porta a: `sp_verita`, `sp_conto`.

```text
== sp_scoperto | luogo: tavolo | titolo: La carta in mano
[se sp_mossa!=drago] Ghigo ferma la mano di {nome} prima che la carta tocchi il tavolo. «Aspetta. Fammi vedere che cos’altro avevi.»
[se sp_mossa=drago] Ghigo copre con la mano la carta del drago prima che la bestiola si svegli.
[se sp_mossa=drago] Ghigo: «Fammi vedere.»
Gira il vento e la secca. Poi, partendo dalla nave avversaria, conta ad alta voce quanti posti mancano all’isola.
Ghigo: «Uno. Scommetto che lo sapevi.»
La venditrice di bottoni si allontana con l’aria di chi vorrebbe essere dall’altra parte della piazza. La Murena posa il coltello.
Ghigo: «Zia, vieni a vedere. Stavolta ho capito come fanno!»
Ha le guance rosse per l’eccitazione. Mette la secca davanti a sé e spinge dall’altra parte del tavolo il vento buono.
Ghigo: «Aspetta, lo voglio rifare io. Dimmi quando si vede che sto guardando da un’altra parte.»
[se protagonista=pizzik] Io (tra sé): «Se la racconta in giro, domani per pagare mi tocca vendere anche le scarpe. E intanto è la prima volta che lo vedo così contento.»
! sp_debito=1, sp_ghigo=sa
? [eco] «Te lo faccio vedere. Poi mi dai una mano con una cosa che tua zia non vuole sentirsi dire.» -> sp_verita {sp_ghigo=fiducia}
? [colore] «Prova con lei. È da un po’ che vi dovete una partita.» -> sp_conto
  Ghigo fa scivolare il mazzo davanti alla Murena. Lei appoggia il piatto per terra e si siede.
```

#### `sp_aperte` — La prima sconfitta

*capitolo2/05-murena.txt, riga 164.* Si arriva da: `sp_mano`. Porta a: `sp_verita`, `sp_conto`.

```text
== sp_aperte | luogo: tavolo | titolo: La prima sconfitta
[se sp_ghigo=fiducia] Ghigo guarda la zia, poi indica le carte di {nome}.
[se sp_ghigo=fiducia] Ghigo: «Allora gioca quella che avresti giocato se non ti avesse detto niente.»
La nave arriva a riva. Il marinaio salta sulla spiaggia, si toglie il cappello e comincia a sventolarlo. Il drago lo scaccia con una zampata e si rimette a dormire.
Ghigo si china così vicino al tavolo che la punta del naso tocca il bordo dell’isola.
Ghigo: «E così ho perso.»
Io: «Tutto bene?»
Ghigo: «Mi dà un fastidio incredibile.»
Ghigo si caccia le carte in tasca senza rimetterle nella scatola. Dall’altra tasca tira fuori una matita e scrive il risultato direttamente sul legno, sopra una fila di segni bianchi.
Ghigo: «Da oggi ricomincio a contare. Una vittoria per te. Voglio segnare solo le partite in cui ci proviamo tutti e due.»
[se presente.renzo] Renzo: «Fai una croce di fianco alla prima. Altrimenti fra un mese non sai più da dove hai cominciato.»
? [eco] «Ti spiego cosa mi aveva offerto tua zia. Poi decidi se la prossima la vuoi giocare con me.» -> sp_verita {sp_ghigo=fiducia}
? [colore] «La prossima volta mi fai vedere come hai fatto a tenerti i due venti?» -> sp_conto
  Ghigo: «Uno era una secca. Ho visto che guardavi il pollice.»
  Si infila la matita dietro l’orecchio e finalmente sorride.
```

#### `sp_verita` — Senza la zia

*capitolo2/05-murena.txt, riga 180.* Si arriva da: `sp_aperte`, `sp_scoperto`, `sp_grazia`. Porta a: `sp_conto`.

```text
== sp_verita | luogo: tavolo | titolo: Senza la zia
Io: «Tua zia mi ha offerto uno scambio. Per sapere dove hanno portato la cassa e chi ha messo i soldi, dovevo lasciarti vincere.»
Ghigo allinea le carte lungo il bordo del tavolo. Alla parola soldi dà una spinta al mazzo e le carte si sparpagliano per terra.
Ghigo: «Da quanto va avanti questa storia?»
Io: «Questo lo devi chiedere a lei.»
Ghigo: «Gliel’ho già chiesto. Ha detto che mio padre, quando era malato, si faceva battere per farmi tornare il giorno dopo. E che dopo, quando lui non c’era più, a lei sembrava brutto che io…»

Ghigo si china per raccogliere le carte. Sotto il tavolo, accanto a un cucchiaio, ci sono anche due re che non appartengono al mazzo di Mare alto.
Ghigo: «Mi dai una mano?»
Io: «Tieni, questi due erano sotto la mia sedia.»
Ghigo: «No, dico dopo. Stasera i facchini scelgono chi tiene il libro dei turni. Mi presento anch’io. E adesso mi è venuto il dubbio che mi lascino vincere anche lì.»
Io: «Come facciamo a scoprirlo?»
Ghigo: «La zia deve stare fuori mentre contano. E qualcuno deve avere il coraggio di dirglielo.»
? [eco] «Quando è il momento, ti faccio da testimone.» -> sp_conto {sp_patto=1}
  Ghigo: «Allora tieni uno dei re. L’altro lo do a Bice. Se ci perdiamo di vista, mostrale il tuo e ti porta lei al voto.»
? [colore] «Se vuoi il posto, devi riuscire a dirglielo tu. Io resto a guardare.» -> sp_conto
  Ghigo prova a bassa voce un paio di inizi. Il secondo gli piace abbastanza da ripeterlo.
```

### capitolo2/06-libro.txt

#### `sp_ponte` — L’esattore a quattro zampe

*capitolo2/06-libro.txt, riga 1.* Si arriva da: `sp_prezzo`. Porta a: `sp_libro`, `sp_beccato`, `sp_borsa`.

```text
== sp_ponte | luogo: ponte | titolo: L’esattore a quattro zampe
Sotto il ponte delle paghe scorre uno dei canali che sboccano in mare. Una ruota dentata aziona il pistone della pompa che svuota le fogne di Sottoporto. A ogni colpo del pistone, dai fori nella passerella di ferro sale una ventata che sa di cavolo cotto.
A metà del ponte un uomo lungo e magro tiene entrambe le braccia infilate fra le sbarre. Da sotto la giacca sporge il dorso di un libro verde.
Io: «Signor Ivo? Vengo da parte della Murena.»
Ivo: «Fermi i piedi, per piacere. L’ho quasi presa.»
A un chiodo che sporge sotto la passerella è rimasta appesa per il laccio una borsa di pelle. Ogni volta che il pistone risale, la borsa oscilla un po’ più vicina alle dita di Ivo. Il laccio comincia a sfilacciarsi.
[se presente.renzo & borsa=vuota] Renzo si prende la borsa dalla cintura e se la infila sotto la camicia prima di chinarsi.
[se presente.pizzik & protagonista!=pizzik] Pizzik: «Se vuoi il libro, ora. Prima che ritiri le braccia.»
? [colore] «Quanto c’è dentro?» -> resta
  Ivo: «Chiodini, un nastro e un granchio che mi serve per il lavoro. Mi regge per le caviglie? Il laccio sta per cedere.»
? [bivio] [animo caos] [prova rapidita 13] Sfilo il libro da sotto la giacca finché è occupato. -> sp_libro / sp_beccato
? [bivio] [animo caos] [se presente.pizzik & protagonista!=pizzik] [prova rapidita 13 di pizzik] Faccio un cenno a Pizzik. Io distraggo Ivo, lui prende il registro. -> sp_libro / sp_beccato
? [eco] [animo bene] Lo afferro per la cintura. «Si sporga pure. Se cado anch’io, almeno siamo in due a cercarla.» -> sp_borsa
? [colore] [se classe=guerriero | classe=barbaro] Sollevo la lastra di ferro dal lato delle cerniere. -> sp_borsa
  Ivo: «La tenga, la tenga! Una volta l’ho fatto anch’io. Vede il dito più corto degli altri?»
```

#### `sp_borsa` — La paga di un giorno

*capitolo2/06-libro.txt, riga 17.* Si arriva da: `sp_ponte`. Porta a: `sp_tallone`.

```text
== sp_borsa | luogo: ponte | titolo: La paga di un giorno
Al colpo del pistone la borsa si solleva abbastanza da arrivare a portata di mano. Ivo la strappa dal chiodo con una tirata che gli fa sbattere la nuca contro il ferro.
Ivo si siede sul bordo del ponte a riprendere fiato. Dalla borsa tira fuori un lungo nastro bagnato. Legata in fondo al nastro c’è una gabbietta d’ottone con un granchio piccolissimo, riconoscibile per una pinza tutta bianca.
Io: «È per lui che ha rischiato di finire sotto il pistone?»
Ivo: «È il fattorino della cassa diciassette. Conosce così bene la strada per il palazzo che cerca di tornarci anche quando lo tolgo dal pesce di rame.»

Poggia la gabbietta sul parapetto. Il granchio si volta verso l’uscita del canale che dà a nord. Comincia a camminare con ostinazione contro le sbarre.
Ivo: «Lo vede dove vuole andare? Dritto a palazzo. L’ultima volta è tornato con questo.»
Ha una strisciolina di carta stretta nella pinza bianca. Ivo gli avvicina un dito. Il granchio pizzica. Lui aspetta paziente che lasci la presa.
? [colore] «Se lo merita un pezzetto di pane, direi.» -> resta
  Ivo: «Gli piace il grasso di prosciutto. Gli altri sei figli di sua madre potrebbero fare il viaggio con una briciola, lui vuole il grasso tagliato fine.»
? [eco] «La Murena vuole il libro. Vorrei capire perché l’ha portato via prima di decidere se ridarglielo.» -> sp_tallone {sp_copia=1}
? [colore] «Prima tiriamo fuori il granchio da quella gabbia. Mi sta facendo venire il nervoso.» -> sp_tallone
  Ivo apre lo sportello. Il granchio gli sale lungo il braccio e si sistema nella piega dietro l’orecchio.
```

#### `sp_libro` — Il libro verde

*capitolo2/06-libro.txt, riga 32.* Si arriva da: `sp_ponte`. Porta a: `sp_tallone`, `sp_sola`.

```text
== sp_libro | luogo: ponte | titolo: Il libro verde
Il registro scivola fuori dalla giacca senza che Ivo alzi la testa. Sulla copertina, a lettere d’oro ormai quasi tutte consumate, si legge «Turni di facchinaggio e risarcimenti per lavoro in acqua».
Io (tra sé): «Ecco perché la copertina restava sollevata. Fra le pagine c’è il tallone di trasporto della cassa diciassette. L’hanno piegato attorno al sigillo per non rompere la cera azzurra.»
Dal basso viene il rumore di un laccio che si spezza.
Ivo: «No!»
Con due dita Ivo riesce ad afferrare il passante della borsa. Per arrivarci ha dovuto infilare la spalla fra le sbarre e adesso, per quanto tiri, non riesce più a sfilarsela.
[se presente.sera & protagonista!=sera] Sera: «Quando si rialza se ne accorge. Me lo dia, glielo rimetto io.»
[se presente.sera & protagonista!=sera] Sera è già in ginocchio sul ponte e sta cercando di capire da che parte girargli il braccio.
? [colore] Leggo il tallone prima che si volti. -> resta
  Io (tra sé): «Dispensa del palazzo ducale. Spese di trasporto a carico della miniera di Pietragrigia. Peccato per la firma, con l’acqua ne è rimasto solo il punto.»
? [eco] [animo bene, legge] «Mi scusi, le ho preso il registro. Appena le libero il braccio glielo rendo.» Mi inginocchio per aiutarlo. -> sp_tallone {sp_copia=1}
? [colpa luce lieve] [bivio] [animo male] Approfitto del braccio incastrato per tenermi il libro. Faccio chiamare aiuto dal banco più vicino e porto il registro alla Murena prima che Ivo possa fermarmi. -> sp_sola {+sp_matrice, ira_fatto=ivo}
  Uno scaricatore lascia la zuppa sul banco e corre con una leva. Prima ancora che arrivi, Ivo ha già cominciato a dargli istruzioni.

  Prima di consegnare il registro, {nome} sfila il tallone di trasporto e lo ripone nella sacca.
```

#### `sp_beccato` — Una manica cucita

*capitolo2/06-libro.txt, riga 48.* Si arriva da: `sp_ponte`. Porta a: `sp_tallone`, `sp_ruota`.

```text
== sp_beccato | luogo: ponte | titolo: Una manica cucita
La fodera della giacca viene via insieme al libro. Un filo teso fra due bottoni fa suonare un campanellino così acuto che il cuoco alla finestra lascia cadere il mestolo.
Ivo si volta di scatto. La borsa sparisce nel canale.
Ivo: «Ma cosa vi è venuto in mente?»
Io: «La Murena voleva…»
Ivo: «Me lo tenga, adesso!»
Ivo lascia il libro sul parapetto, si sfila la giacca e si tuffa di testa nel varco fra due sbarre rotte.
Per un lungo momento nell’acqua passano solo bucce di cipolla. Poi spunta una mano, la borsa vola sul ponte e Ivo sparisce di nuovo proprio mentre il pistone comincia a scendere.
[se presente.hilde] Hilde: «Tieni! Legalo attorno alla vita!»
[se !presente.hilde] Dal banco accanto il cuoco lancia una corda. A un’estremità c’è già un cappio abbastanza largo per passarci le spalle.
! sp_debito=1
? [bivio] [animo bene] [prova atletica 11] Mi calo dalla parte da cui è sparito. Lo voglio vedere prima che scenda il pistone. -> sp_tallone / sp_ruota {sp_tuffo=1}
? [colore] [animo bene] Blocco l’ingranaggio infilando il libro fra i denti. Le pagine andranno perse. -> sp_ruota
? [colore] [animo bene] [se classe=mago | classe=warlock] Allungo la giacca nel canale e uso la luce che passa dalle grate per seguire la sua ombra. -> sp_tallone
  Ivo si aggrappa alla manica della giacca. Il cuoco corre a dare una mano e insieme riescono a tirarlo fuori un istante prima che riparta la pompa.
```

#### `sp_ruota` — Sotto il pistone

*capitolo2/06-libro.txt, riga 64.* Si arriva da: `sp_beccato`. Porta a: `sp_tallone`.

```text
== sp_ruota | luogo: ponte | titolo: Sotto il pistone
[se visto.sp_beccato & sp_tuffo=1] Il cuoco afferra il registro rimasto sul parapetto e lo spinge fra i denti della ruota per fermare il pistone.
[se visto.sp_beccato & sp_tuffo=0] Il registro scivola fra i denti della ruota. La copertina si piega in due e per un istante sembra che l’ingranaggio riesca a inghiottire anche quella.
Poi la ruota si blocca. L’acqua intrappolata sotto il ponte risale attraverso i fori del ferro e la passerella si trasforma in una fontana lunga venti passi.
Ivo ricompare dall’altro lato del parapetto. Ha in bocca la copertina del registro. Il resto del libro si sta disfacendo contro la ruota.
Io: «Si tenga al parapetto! La prendo sotto le braccia. Adesso, dia una spinta coi piedi!»
Ivo rotola sul ponte e si sputa in mano un angolo di cuoio.

Ivo: «La buona notizia è che non mi tocca più ricopiare il turno di martedì.»
Io: «E quella cattiva?»
Ivo: «Tutti gli altri li devo rifare adesso. Mi prestate un tavolo?»
Dal banco della cucina il cuoco spinge sul ponte una cassa vuota. Ivo ci si appoggia per alzarsi e si sfila gli stivali. Insieme all’acqua ne escono diversi chiodini e un rettangolo di pergamena piegato in otto.
? [colore] «Il registro glielo spiego io alla Murena.» -> sp_tallone
  Ivo: «Allora le spieghi anche perché ho dovuto smettere di lavorare. Segni l’ora, per piacere.»
? [eco] Raccolgo i pezzi che si leggono ancora. «Il turno di Bice lo rifacciamo per primo.» -> sp_tallone {sp_copia=1}
```

#### `sp_tallone` — Chi prende la paga

*capitolo2/06-libro.txt, riga 80.* Si arriva da: `sp_borsa`, `sp_beccato`, `sp_ruota`, `sp_libro`. Porta a: `sp_conto`.

```text
== sp_tallone | luogo: ponte | titolo: Chi prende la paga
[se visto.sp_beccato & !visto.sp_ruota & sp_tuffo=1] {nome} afferra Ivo sotto le braccia. Dal ponte tirano la corda e li issano insieme prima che scenda il pistone.
[se visto.sp_beccato & !visto.sp_ruota] Ivo si siede sul ponte accanto alla borsa e tira fuori il tallone di trasporto. L’acqua ha cancellato la firma, ma le righe della destinazione e del pagamento si leggono ancora.
[se visto.sp_libro] Ivo si massaggia il braccio, riprende il registro e lo riapre alla pagina col sigillo di cera azzurra.
[se visto.sp_borsa] Ivo accosta il granchio alla bocca e gli sussurra qualcosa. La pinza bianca si apre e lascia cadere la striscia di carta.
[se visto.sp_borsa] Ivo: «Gli ho promesso due fette di prosciutto. Questa è la copia per il vettore. La lasciamo al fattorino perché con la sua pinza ci si mette anche un’ora a levargliela. Se uno ci vuole fregare, deve avere tempo.»
[se !visto.sp_borsa] Ivo: «È la copia per il vettore. Di solito la porta il granchio del pesce. Questa ho preferito tenerla io.»
Io: «Qui dice che la cassa diciassette è stata consegnata alla dispensa del palazzo ducale. E a pagare il trasporto è stato il turno di notte della miniera di Pietragrigia. Perché ha portato via il libro?»
Ivo: «Mi hanno chiesto di cancellare le ore di Bice. Volevo portare il registro a chi paga e chiedere spiegazioni. Poi in cima alla scala ho visto degli uomini col fazzoletto sul naso che mi aspettavano.»
Io: «Quanti?»
Ivo: «Cinque. Uno mi ha perfino chiesto se avevo visto passare me.»
! +sp_matrice
[se ha.sp_quietanza] ! sp_prova=entrambi
[se !ha.sp_quietanza] ! sp_prova=tallone
? [eco] [animo bene] «Glielo spieghiamo insieme. Se viene con me non le possono far dire una cosa diversa.» -> sp_conto {sp_patto=1, sp_ivo=1}
  Ivo allaccia la borsa dalla parte interna della cintura. «Mi lascia andare dalla parte del muro?»
? [colore] «Stia qui finché non siamo usciti. Il libro, o quel che resta, lo porto io.» -> sp_conto
```

#### `sp_sola` — Un libro senza il proprietario

*capitolo2/06-libro.txt, riga 98.* Si arriva da: `sp_libro`. Porta a: `sp_conto`.

```text
== sp_sola | luogo: tavolo | titolo: Un libro senza il proprietario
Appena il libro tocca la tovaglia, la Murena lo apre alla prima pagina. Controlla il nome di Ivo e sfoglia il registro fino ai turni dell’ultima settimana. Sul bordo di una pagina è rimasto un pezzetto di cera azzurra.
Murena: «Qui c’era un foglietto.»
Io: «Questo?»
Io: «Glielo faccio vedere, ma resta in mano mia.»
La Murena inforca un paio d’occhiali che teneva nascosti sotto il piatto del pane.
Murena: «Quello. Se lo tenga pure. Mi serviva sapere se l’aveva già venduto.»
Io: «Il libro?»
Murena: «Il foglietto. Se l’avesse venduto, qui non lo facevo più entrare. Visto che ce l’aveva ancora, può tornare al turno di mattina.»
[se ha.sp_quietanza] ! sp_prova=entrambi
[se !ha.sp_quietanza] ! sp_prova=tallone
? [colore] [animo legge] «Gli dica anche chi gliel’ha preso. Non voglio che sospetti di Bice.» -> sp_conto
  Murena: «Se è rimasto al ponte lo sa già. La cuoca di laggiù vede anche attraverso i muri.»
? [eco] «Facciamone una copia da lasciare fuori dalla gilda. Altrimenti fra una settimana siamo da capo.» -> sp_conto {sp_copia=1}
  La Murena chiama un ragazzo con una penna. Fa un piccolo sospiro quando si accorge che è arrivato senza inchiostro.
```

#### `sp_segreto` — Il prezzo di una confidenza

*capitolo2/06-libro.txt, riga 114.* Si arriva da: `sp_prezzo`. Porta a: `sp_boccone`, `sp_credito`.

```text
== sp_segreto | luogo: tavolo | titolo: Il prezzo di una confidenza
La Murena sposta il piatto del burro al centro della tavola. Poi solleva un lembo della tovaglia e preme col piede una leva. Dalla volta scende una campana di vetro larga abbastanza da racchiudere il tavolo con le due sedie.
Fuori, Ghigo rincorre una carta che il vento gli porta via a ogni passo. Si volta a chiamare gli amici e solo dal movimento delle labbra si capisce che sta gridando.
Murena: «Ora può parlare tranquillamente. Da qui in poi lo saprà soltanto chi paga.»
[se confidente!=nessuno] Io (tra sé): «Quando l’ho raccontato all’ospizio speravo che mi avrebbero fatto una domanda. Adesso spero che non me ne faccia.»
[se protagonista=sera & alba=detto] Io (tra sé): «Ad Alba l’ho detto guardandola in faccia. Questa volta devo pensare a chi potrebbe comprarsi la storia.»
[se protagonista=kaelos & sp_rifiuto=0] Io (tra sé): «Sotto il piatto c’è un contratto di noleggio per le conchiglie. Hanno messo tre clienti a garanzia senza nemmeno chiederglielo.»
? [eco] [animo bene] [se protagonista=kaelos & sp_rifiuto=0] «Prima cancelli quella garanzia sul modulo delle conchiglie. Se rompo qualcosa qui dentro ne rispondo io.» -> resta {sp_rifiuto=1}
  Murena: «Guardate un po’ cosa si inventano quando non li controllo.»
  La Murena strappa il foglio in due e spinge la metà con i nomi dall’altra parte della tavola.
? [svolta] [se protagonista=sera] «Alla donna che ha portato via la Lacrima ho aperto io. Quel turno era mio.» -> sp_boccone {sp_segreto=porta}
? [eco] [se protagonista=fenwald] «Temo che la mia allieva abbia preso il Tomo. Solo lei sapeva dove nascondevo la chiave dello scaffale. Gliel’ho detto io.» -> sp_boccone {sp_segreto=lezione}
? [eco] [se protagonista=pizzik] «Alla prima scommessa potevo ancora pagare. Ho rilanciato perché mi guardavano tutti.» -> sp_boccone {sp_segreto=borsa}
? [eco] [se protagonista=kaelos] «Ho promesso tre anime oneste. Non ho intenzione di consegnarle.» -> sp_boccone {sp_segreto=patto}
? [eco] «Quando è uscita la prima mano dalla fontana, per un momento ho sperato che prendesse qualcun altro.» -> sp_boccone {sp_segreto=paura}
? [colore] «Alzi il vetro. Preferisco restarle in debito.» -> sp_credito {sp_favore=credito, sp_debito=1}
```

#### `sp_boccone` — Una cosa vera

*capitolo2/06-libro.txt, riga 131.* Si arriva da: `sp_segreto`. Porta a: `sp_conto`.

```text
== sp_boccone | luogo: tavolo | titolo: Una cosa vera
[se sp_segreto=porta] Murena: «E lei cosa credeva che volesse?»
[se sp_segreto=porta] Io: «Una candela per sua madre. Ancora oggi penso che quella la volesse davvero.»
[se sp_segreto=lezione] Murena: «L’allieva lo sa che ha quei sospetti?»
[se sp_segreto=lezione] Io: «Non so se l’abbia capito. Ho cominciato la lettera tre volte. A lei l’ho detto al primo colpo.»
[se sp_segreto=borsa] Murena: «Mi ricordo quella sera. Ero io che ti tenevo il posto.»
[se sp_segreto=borsa] Io: «Allora si ricorda che quando ho finito i soldi ho continuato a ridere. Fuori mi tremavano le ginocchia. Ho dovuto sedermi sulle scale.»
[se sp_segreto=patto] Murena: «Posso chiederle quando scade l’impegno?»
[se sp_segreto=patto] Io: «Può chiedermelo. La data però le costerebbe un altro favore.»
[se sp_segreto=paura] Murena: «C’è qualcuno in particolare a cui ha pensato?»
[se sp_segreto=paura] Io: «Il nome me lo tengo.»
La Murena scrive due parole nel burro con la punta del coltello. Le rilegge una volta, poi spalma il burro sulla fetta di pane più sottile. Per masticare deve spostare il boccone da una parte all’altra della bocca.
Murena: «Mi perdoni se ci metto un po’. È proprio dalla parte del dente rotto.»
? [colore] «Se glielo ricompro adesso, quanto mi costa?» -> resta
  Murena: «Adesso temo che non possa permetterselo. Dopo il ballo del Duca, se le interessa ancora, ne riparliamo.»
? [colore] Aspetto che finisca il boccone. -> sp_conto
? [colore] Le verso un po’ d’acqua. -> sp_conto
  La beve tutta senza respirare. Quando rialza il vetro è lei a chiedere ancora un momento.
```

#### `sp_credito` — Nessuna scadenza

*capitolo2/06-libro.txt, riga 150.* Si arriva da: `sp_prezzo`, `sp_segreto`. Porta a: `sp_conto`.

```text
== sp_credito | luogo: tavolo | titolo: Nessuna scadenza
La Murena solleva la tovaglia. Lungo il bordo del tavolo, appesi a una fila di ganci, ci sono tanti cucchiai di legno. Alcuni sono anneriti dal tempo, altri hanno ancora il manico ruvido di pialla.
Murena: «Scelga.»
Io: «Un cucchiaio?»
Murena: «Metà per uno. Il giorno che mi serve quel favore le mando la mia metà. Se i due pezzi combaciano, sa che la richiesta viene da me.»
Io: «Quello chiaro col nodo vicino alla punta. Così lo riconosco anche al buio.»
La Murena lo spacca per il lungo e rimette sul gancio la metà più grande.
[se presente.kaelos & protagonista!=kaelos] Kaelos: «Vorrei sapere se per estinguere l’obbligo basta una sola prestazione.»
[se presente.kaelos & protagonista!=kaelos] Murena: «Una. Per la cassa. Se poi servirà qualcosa per uscire vivi da un viaggio, di quello si parla a parte.»
? [colore] «Ci sono lavori che non farò. Meglio dirglielo adesso.» -> sp_conto
  Murena: «Allora quando arriva il cucchiaio venga lei a dirmelo. Finché si presenta di persona io la ascolto.»
? [eco] [animo bene] «Le anticipo che se si tratta di mettere qualcun altro al mio posto, rifiuto.» -> sp_conto {sp_rifiuto=1}
  Murena: «D’accordo. Se viene qualcuno col suo pezzo di legno lo rimando indietro.»
```

### capitolo2/07-vicolo.txt

#### `sp_conto` — La porta del pane

*capitolo2/07-vicolo.txt, riga 1.* Si arriva da: `sp_credito`, `sp_boccone`, `sp_aperte`, `sp_verita`, `sp_scoperto`, `sp_grazia`, `sp_tallone`, `sp_sola`. Porta a: `sp_voto`.

```text
== sp_conto | luogo: tavolo | titolo: La porta del pane | perla
[se visto.sp_ruota & sp_ivo=1] Ivo posa davanti alla Murena quel che resta del registro dei turni.
[se visto.sp_ruota & sp_ivo=0] {nome} posa davanti alla Murena quel che resta del registro dei turni.
[se sp_favore=libro & sp_debito=1 & visto.sp_ruota] Murena: «Lasci pure tutto qui sul tavolo. Il falegname mi ha già mandato il conto della ruota. Quando avrò bisogno di una mano la vengo a cercare.»
[se sp_favore=libro & sp_debito=1 & !visto.sp_ruota] Murena: «Ivo è tornato sul ponte fradicio e per poco non ci rimetto il contabile. Mi deve ancora un favore. Quando avrò bisogno di una mano la vengo a cercare.»
[se visto.sp_tallone & !visto.sp_ruota & sp_ivo=1] Il registro dei turni passa finalmente dalle mani di Ivo a quelle della Murena.
[se visto.sp_tallone & !visto.sp_ruota & sp_ivo=0] {nome} consegna alla Murena il registro dei turni.
[se sp_favore=libro & sp_debito=0] La Murena ripone il registro sotto la sedia e ci appoggia sopra i piedi. A ogni passaggio del cameriere controlla con l’alluce che sia ancora al suo posto.
[se sp_favore=carte & sp_grazia=0] Murena: «Mi è costata parecchio, quella partita. Prima o poi cercherò il modo di rifarmi. Con lei.»
[se sp_grazia=1 & sp_ghigo=fiducia] Murena: «Le avevo chiesto che lui non lo capisse.»
[se sp_grazia=1 & sp_ghigo=fiducia] Io: «Alla fine della partita non l’aveva capito. Dopo gliel’ho detto io.»
[se sp_grazia=1 & sp_ghigo=fiducia] Murena: «È vero. E io ho già pagato. Mi toccherà imparare a spiegarmi meglio.»
[se sp_grazia=1 & protagonista!=pizzik & presente.pizzik] Pizzik: «Ha visto cosa ha scritto? Saldato. Posso abbracciarla? Le giuro che stavolta le mani le tengo lontane dalle tasche.»
[se sp_segreto!=no] La Murena ripulisce il coltello sulla crosta del pane. Nel piatto, del segreto scritto nel burro non è rimasta una briciola.
[se sp_prova=entrambi] Io: «Ecco la quietanza accanto alla copia del fattorino. Le cifre coincidono fino all’ultimo soldo.»
[se sp_prova=facchini | sp_prova=tallone] Murena: «Leggo la stessa cosa che ha letto lei. Adesso le dico quello che sul foglio non c’è.»
Murena: «La cassa è entrata a Rocca Veyra dalla porta del pane, dove si lasciano le suppliche per il Duca. In questi giorni di preparativi per il ballo passano di lì tanti carri di provviste che nessuno bada a una cassa in più.»
Io: «Chi ha firmato alla consegna?»
Murena: «Il capodispensa ha ritirato la Lacrima a nome del palazzo. Il viaggio l’ha pagato la miniera di Pietragrigia coi soldi del turno di notte.»
Io: «Ha aperto la cassa davanti a voi?»
Murena: «Sì. Ha preso la pietra in mano e l’acqua è uscita da tutti i barili. Da allora in dispensa tengono la farina appesa alle travi.»

Dal grembiule la Murena estrae una chiave di bronzo lunga un palmo. Ha due tacche sul dente e una sola sulla canna. La donna la posa di traverso sul piatto, bloccandola col coltello appena comincia a muoversi.
Murena: «L’hanno trovata addosso a un annegato finito nelle reti. Appena hanno messo la cassa vuota sul molo, questa chiave ha cominciato a muoversi.»
Io: «Verso la cassa?»
Murena: «Sì, cercava di entrarci. La prenda dal lato tondo.»
// ↓ aggiunta (agganci.txt, riga 1010)
[se divinita=ao | divinita=ao_classico] Murena: «Di solito a questo punto mi chiedono su che dio giuro che la chiave è quella buona.»
[se divinita=ao | divinita=ao_classico] Io: «A me basta che tolga il coltello un momento. Voglio vedere da che parte tira.»
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 889)
[se credente & pantheon=terre] Murena: «Conosco quel gesto. Anche qui sotto si prega prima di girare una chiave. Ha già trovato la serratura?»
[se credente & pantheon=terre] Io: «No. Di solito comincio dal buco e guardo se c’è luce dall’altra parte.»
[se credente & pantheon=classico] Murena: «Quella formula la usavano i soldati davanti ai forzieri della paga. Le serve un testimone?»
[se credente & pantheon=classico] Io: «Mi basta che si ricordi a chi l’ha data. Se la chiave torna qui da sola, me la tenga.»
[se credente & pantheon=reami] Murena: «Prima di prendere una cosa in custodia i mercanti dei Reami invocano gli dèi e chiedono una ricevuta. Le porto la penna?»
[se credente & pantheon=reami] Io: «La tenga pronta. Prima vediamo se la chiave si lascia mettere in tasca.»
[se credente & pantheon=norrene] Murena: «Con quella preghiera i capitani del nord si passano il timone. Devo tenerle il polso anch’io?»
[se credente & pantheon=norrene] Io: «Sì, finché le dico di lasciare. Sente quanto tira?»
[se credente & pantheon=greche] Murena: «Mi ha fatto il giuramento dei marinai delle isole o sta solo baciando la chiave?»
[se credente & pantheon=greche] Io: «Ho avvicinato il bronzo alle labbra per sentire se vibra. Per giurare mi serve un po’ di vino.»
[se credente & pantheon=egizie] Murena: «I custodi dei templi del sud avvolgono le chiavi in una striscia di lino dopo quelle parole. Le basta un tovagliolo?»
[se credente & pantheon=egizie] Io: «Sì, se mi lascia anche lo spago. Al primo strappo mi scappa di mano.»
[se credente & pantheon=celtiche] Murena: «Quel nodo lo fanno i pellegrini delle isole verdi alle porte dei pozzi. Le do una corda più lunga?»
[se credente & pantheon=celtiche] Io: «Sì, vorrei legarla alla cintura e avere ancora modo di sedermi.»
// ↑ fine aggiunta
! +sp_chiave
? [colore] L’appoggio sul tavolo e le lascio spazio. -> resta
  La chiave avanza a piccoli scatti, col dente proteso. Arrivata al bordo punta in basso, verso l’acqua nera fra le assi del pavimento.
  Io: «Presa! Per poco non finiva nel canale.»
? [colore] «Lei sa a che cosa serve la Lacrima?» -> resta
  Murena: «Fino all’arrivo della cassa ero convinta che facesse tornare i mariti dal mare. Poi ho visto in che stato tornavano. Spero di essermi sbagliata.»
? [colore] «Perché mi regala la chiave?» -> sp_voto
  Murena: «Perché ho provato tutte le porte e mi sta venendo un gran nervoso. Se trova quella giusta, mandi a dirmelo.»
? [eco] «La chiave la porto io. Lei mi tenga da parte qualcosa per respirare là sotto, se dovessi seguirla.» -> sp_voto {sp_patto=1}
  Murena: «Dica all’uomo delle spugne quante fiale vi occorrono. Le trova anche se io non ci sono.»
```

#### `sp_voto` — Chi tiene il libro

*capitolo2/07-vicolo.txt, riga 38.* Si arriva da: `sp_conto`. Porta a: `sp_pioggia`.

```text
== sp_voto | luogo: banchi | titolo: Chi tiene il libro
[se sp_grazia=1 & sp_ghigo=sospetta] Ghigo racconta ancora la partita agli scaricatori quando il capoturno gli mette in mano il suo chiodo per il voto.
[se !visto.sp_occhi & !visto.sp_carte] Bice: «Stasera si sceglie chi tiene il libro dei turni. O la Murena, come sempre, o suo nipote Ghigo. È quello là, col mazzo di carte.»
Al centro della sala Bice appende due secchi ai bracci di una bilancia e distribuisce ai facchini i chiodini d’ottone con cui si vota.
Bice: «Chi vuole lasciare i turni alla Murena metta il chiodo nel secchio della farina. Chi vuole Ghigo al banco e me alla cassa lo metta in quello del sale. Prima però chiederei alla Murena di aspettare fuori.»
[se sp_ghigo=fiducia] Ghigo si aggiusta il colletto e si avvicina alla zia. «Puoi uscire un momento? Se li guardi mentre votano finisce come con le carte.»
[se sp_ghigo!=fiducia & !(sp_grazia=1 & sp_ghigo=sospetta)] Ghigo resta sulla soglia senza avvicinarsi ai secchi. Tiene il mazzo sotto il braccio così stretto che le carte in mezzo si sono incurvate.
Murena: «E se mi manca il sale per la cena?»
Bice: «Ti porto fuori la saliera.»
// ↓ aggiunta (agganci.txt, riga 225)
Una scaricatrice delle isole alza le mani aperte sopra i secchi. «Giuro su Zeus che conto ogni chiodo una volta sola. E se qualcuno vuole che giuri anche la Murena, glielo chiede lui.»
// ↑ fine aggiunta

La Murena guarda la fila in attesa. Una alla volta le mani si chiudono sui chiodi. Alle sue spalle, sul muro, una scritta avverte che tirando la fune rossa si chiudono tutti gli accessi alla piazza e si chiamano le guardie di sopra.
// ↓ aggiunta (agganci.txt, riga 353)
[se protagonista=fede_neutra] Io (tra sé): «Basta che il primo apra bocca e gli altri gli vanno dietro. Dei testimoni che hanno visto gli annegati, solo due mi hanno dato lo stesso nome. Voglio sapere se hanno parlato fra loro prima di venire da me.»
// ↑ fine aggiunta
[se sp_patto=1] Uno scaricatore chiede un controllo dei secchi prima del voto e fa posto a un testimone accanto alla bilancia.
// ↓ aggiunta (agganci.txt, riga 710)
[se fe_parte] Bice chiama a testimoniare un facchino del turno precedente. Prima di dargli posto gli chiede se deve pagare anche lui.
// ↑ fine aggiunta
[se sp_copia=1 & ha.sp_quietanza & visto.sp_ammette] Io (tra sé): «Posso mostrare alle guardie la croce sopra il timbro della dispensa. Bice non ha riscosso la paga alla partenza.»
[se sp_copia=1 & ha.sp_quietanza & !visto.sp_ammette] Io (tra sé): «Sulla quietanza c’è il nome di Bice. Posso chiedere alle guardie di controllare chi ha firmato.»
[se sp_copia=1 & !ha.sp_quietanza & ha.sp_matrice] Io (tra sé): «Col tallone posso mostrare alle guardie chi ha pagato il viaggio e dove è finita la cassa.»
[se sp_impronta=1 & !ha.sp_quietanza & !ha.sp_matrice] Io (tra sé): «Ho il marchio della spedizione. Può aiutare le guardie a identificare la cassa, ma non dimostra chi ha falsificato i conti.»
[se sp_pane=vendita] La donna delle ricevute è in fila col bambino in braccio e il chiodo in mano. Qui si vota per i turni. Con la ricevuta del pane si vota invece all’assemblea del mulino.
? [colore] «Da quando si vota per chi comanda qui sotto?» -> resta
  Bice: «Per chi comanda mai. Per chi ci segna le ore, ogni autunno. Solo che da quando passano tutti dalla porta di terra chi tiene il libro decide anche chi entra.»
? [svolta] [animo legge] [se sp_ghigo=fiducia | sp_patto=1] «Le porto la sedia fuori, signora. Fra un momento le dico com’è andata.» Chiedo a Bice di contare i voti davanti a tutti. -> sp_pioggia {sp_capo=ghigo}
  Il secchio del sale scende di due dita. Ghigo chiede di ricontare. La seconda volta vince per un chiodo in più, rimasto attaccato al fondo.
? [svolta] [animo legge 2] [se ha.sp_matrice | ha.sp_quietanza] Tiro la fune rossa e consegno gli estremi del trasporto alle guardie. Chiuderanno la piazza, anche per chi ci lavora. -> sp_pioggia {sp_capo=guardie}
  Bice raccoglie i chiodi nel grembiule. Mentre scendono le saracinesche si volta indietro verso il banco dei turni, poi corre alla scala.
? [eco] Lascio che la Murena assista allo spoglio. Voglio che risponda lei delle paghe, finché la cassa è sua. -> sp_pioggia {sp_capo=murena}
  I primi quattro mettono il chiodo nel secchio della farina. Il quinto guarda la Murena e lascia cadere il suo nello stesso secchio senza aprire la mano fino all’ultimo.
```

#### `sp_pioggia` — Il vicolo dei bottai

*capitolo2/07-vicolo.txt, riga 64.* Si arriva da: `sp_voto`. Porta a: `sp_baffo`, `sp_cerchio`.

```text
== sp_pioggia | luogo: pioggia | titolo: Il vicolo dei bottai
[se sp_capo=guardie] L’ultima saracinesca cade in fondo alla scala. La guardia che ha raccolto la denuncia resta dall’altra parte a tenere indietro la folla.
[se sp_capo=ghigo] Dalla scala sale la voce di Ghigo che legge il primo turno di domani. Ogni tanto Bice lo interrompe per dirgli come si pronuncia un cognome.
[se sp_capo=murena] Sul primo pianerottolo il fattorino della Murena avverte gli ultimi facchini che la paga si ritira di sopra, al banco delle spugne.
La scala sbuca nel vicolo dei bottai. Piove così forte che l’acqua scavalca le grondaie e cade nel mezzo della strada. A metà della salita due uomini coi fazzoletti sul naso stanno sotto lo scroscio senza fare un passo per mettersi al riparo. Un terzo, sotto la tettoia, tiene la mano sull’elsa della spada.
// ↓ aggiunta (agganci.txt, riga 958)
[se credente & divinita=n_thor] Io (tra sé): «Thor, un bel tuono adesso. Con tutto il ferro che ho addosso mi sentono anche sotto la pioggia.»
// ↑ fine aggiunta
[se ha.sp_chiave] Io (tra sé): «La chiave si è girata di colpo nella tasca. Ho sentito la punta attraverso la stoffa.»
[se sp_allarme=1] Sulla porta in cima alla scala c’è una croce di calce fresca. Una uguale segna l’uscio di fronte.
[se visto.sp_tallone] Io (tra sé): «Ivo ha detto che erano in cinque. Dove si sono messi gli altri due?»
[se sp_fune=taglio] Io (tra sé): «Nella bocca di scolo si è incastrato un pezzo della rete di Tessa. Riconosco il filo.»
[se sp_fune=volo & visto.sp_scia] Io (tra sé): «Pensavo fosse un taglio. Con la pioggia la riga rossa sul palmo viene via. Era ruggine del gancio.»
[se sp_fune=larga] La barca di Tessa è ormeggiata appena oltre il muro basso, dalla parte del canale.
? [colore] [se presente.renzo & accanto=renzo] «Renzo, come va dopo la notte di guardia?» -> resta
  Renzo: «Meglio di quello sul tetto. È la terza volta che si strofina gli occhi.»
? [bivio] [prova percezione 13] Guardo nei riflessi delle pozzanghere, senza alzare la testa. -> sp_baffo / sp_cerchio
? [bivio] [se presente.renzo] [prova percezione 13 di renzo] Lascio a Renzo il tempo di contare le persone sotto le gronde. -> sp_baffo / sp_cerchio
? [colore] [se sp_allarme=0 & (passivo.percezione>=13 | visto.sp_tallone)] Mi fermo prima della tettoia e aspetto che si scoprano. -> sp_baffo
? [colore] Faccio cenno di stringere le file e vado avanti. -> sp_cerchio
// ↓ aggiunta (agganci.txt, riga 65)
? [bivio] [se privilegio=imbiancatetti | privilegio=custode_soglia] Controllo da quale abbaino si arriva sul tetto senza lasciare impronte per strada. -> sp_baffo
// ↑ fine aggiunta
```

#### `sp_baffo` — Mezzo travestimento

*capitolo2/07-vicolo.txt, riga 82.* Si arriva da: `sp_pioggia`. Porta a: `sp_resa`, `sp_cerchio`, `sp_scontro`.

```text
== sp_baffo | luogo: pioggia | titolo: Mezzo travestimento
L’uomo sotto la tettoia tiene il fazzoletto premuto sulla bocca e la spada sguainata lungo la gamba. Una goccia gli scivola dalla punta del naso. Nel tentativo di asciugarla si tira via anche metà dei baffi.
Il baffo finto gli resta attaccato al pollice.
// ↓ aggiunta (agganci.txt, riga 961)
[se credente & divinita=n_loki] Io (tra sé): «Loki si cambia la faccia intera. A questo qui per un paio di baffi bastava un po’ più di colla.»
// ↑ fine aggiunta
[se visto.sp_pedaggio] Io (tra sé): «Il fazzoletto è ancora pieno di briciole. Era lui al tavolo di Bastiano.»
Baffo: «Se avete finito di guardare, mi servono i fogli della cassa. Poi vi lascio andare.»
Io: «E se non ne abbiamo?»
Baffo: «Allora vi tocca venire a dirlo di persona a quello che mi paga. Per me è uguale.»
Sul tetto un uomo fa rotolare una botte fino al bordo. In fondo al vicolo una ragazza sta prendendo la mira con una balestra.
Io (tra sé): «Se riesco a farla spostare di un passo, fra lei e me ci sarà tutta l’acqua della grondaia.»
[se presente.sera & protagonista!=sera] Sera: «Mi dica dove vuole lo scudo. A quelli dietro posso pensarci io.»
? [colore] «Aspetti. Il baffo ce l’ha ancora sul dito.» -> resta
  Senza abbassare la spada, l’uomo si porta il pollice al labbro e tenta di riattaccarsi il baffo. Sul tetto qualcuno ride e la botte avanza ancora un palmo.
? [bivio] [animo male] [prova intimidire 14 con vantaggio] «La Murena sa che siamo usciti di qui. Vuole che vada a dirle chi le porta via i clienti?» -> sp_resa / sp_cerchio
? [bivio] [animo caos] [prova inganno 14 con vantaggio] «La Murena mi paga per trovare chi ha fatto la firma falsa. Se le faccio il suo nome, chi la paga dirà che non l’ha mai vista.» -> sp_resa / sp_cerchio
? [eco] [se !fe_ago & sp_fune=larga] Salto nella barca di Tessa e aggancio a prua la fune dell’argano. Faccio forza col remo per rovesciargli addosso la tettoia. -> sp_resa {sp_manovra=1}
? [colore] Do una spallata alla pila delle botti prima che riescano a chiuderci in mezzo. -> sp_scontro
```

#### `sp_cerchio` — Il cerchio si stringe

*capitolo2/07-vicolo.txt, riga 99.* Si arriva da: `sp_pioggia`, `sp_baffo`. Porta a: `sp_resa`, `sp_scontro`, `sp_fuga`.

```text
== sp_cerchio | luogo: pioggia | titolo: Il cerchio si stringe
Un barile si sfascia contro il muro accanto all’uscita di Sottoporto. Dal fondo rotola fuori una matassa di corda bagnata. I due uomini sotto la pioggia ne afferrano un capo ciascuno e in un attimo la corda tesa sbarra la ritirata.
In alto, sul tetto, uno si sporge per vedere dove è caduto il barile. La quinta persona è una ragazza con una balestra. Continua a spostarsi per trovare uno spiraglio fra i suoi.
Baffo: «Chi mi porta la carta di quel viaggio?»
[se !ha.sp_matrice & !ha.sp_quietanza] Io: «Ha sbagliato persone. Di quel viaggio non ho un foglio da darle.»
[se !ha.sp_matrice & !ha.sp_quietanza] Baffo: «Allora venite a spiegare al procuratore perché da stamattina tutti chiedono dei soldi di Pietragrigia.»
[se ha.sp_matrice | ha.sp_quietanza] Io (tra sé): «Tiene gli occhi sulla sacca. Ogni volta che la sposto, lui la segue con la punta della spada.»
[se presente.hilde] Hilde: «Quella lassù ha le dita viola. Se aspettiamo ancora, la freccia le parte anche se non vuole.»
Sul lato della strada le botti vuote sono trattenute da una zeppa. Sotto il peso dell’acqua comincia a cedere.
? [bivio] [animo caos] [prova inganno 14] «Della cassa abbiamo parlato tutti con la guardia. Vi conviene passare dalla caserma.» -> sp_resa / sp_scontro
? [bivio] [animo male] [prova intimidire 14] «Guarda dove hai messo i piedi. Se tiro via quel legno arrivi al porto prima di me.» -> sp_resa / sp_scontro
? [bivio] [animo caos] [se presente.pizzik & protagonista!=pizzik] [prova inganno 14 di pizzik con vantaggio] «Pizzik, perché non gli spieghi cosa fa la Murena a chi deruba i suoi?» -> sp_resa / sp_scontro
? [colore] Sfilo la zeppa e mi lancio contro l’uomo con la spada. -> sp_scontro
? [eco] [animo bene] Lascio la borsa da viaggio in mezzo alla strada per dare a tutti il tempo di uscire. -> sp_fuga {sp_banda=fuga, sp_lancio=1}
```

#### `sp_scontro` — Tutto in discesa

*capitolo2/07-vicolo.txt, riga 114.* Si arriva da: `sp_cerchio`, `sp_baffo`. Porta a: `sp_resa`, `sp_fuga`, `sp_lotta`.

```text
== sp_scontro | luogo: pioggia | titolo: Tutto in discesa
[se visto.sp_baffo & !visto.sp_cerchio] I due uomini sotto la pioggia tendono una corda fra i muri per chiudere il passaggio.
[se visto.sp_baffo & !visto.sp_cerchio] La pila di botti oscilla sotto il colpo e la zeppa salta via.
[se visto.sp_cerchio] Senza più la zeppa a trattenerle, le botti cominciano a rotolare.
La prima botte sfonda il parapetto. Le altre le rimbalzano contro, cambiano direzione e piombano su quelli della corda. Uno molla la presa per saltarci sopra. L’altro si tuffa sotto un carro. Il viottolo è libero per pochi istanti.
Il capo avanza al riparo del coperchio di un barile. Al primo affondo la punta della spada striscia contro il muro e fa saltare una scheggia di pietra.
[se presente.fenwald & protagonista!=fenwald] Fenwald: «Mi lasci vedere il canale, per cortesia!»
[se presente.renzo] Renzo: «Quello col coperchio! Gli altri guardano lui!»
[se presente.kaelos & protagonista!=kaelos] Kaelos si mette di traverso sotto la gronda. Per un istante le sue scaglie rimandano la luce di una distesa di sabbia al sole. La ragazza con la balestra chiude gli occhi.
[se sp_rete=1] Dal muro di cinta arriva un fischio. Bice lancia in strada un lembo della rete del molo, tenendosi stretta all’altro capo. I piombi schioccano sulla pietra davanti ai piedi dell’uomo con la spada.
[se guida_tono=fischio] Io (tra sé): «Provo col fischio della cisterna. Se lo sentono anche dal molo, sapranno dove siamo.»
? [bivio] [prova atletica 13] Afferro il bordo del coperchio e lo tiro giù insieme al capo. -> sp_resa / sp_fuga
? [bivio] [prova acrobazia 13] Scivolo sotto il colpo e gli porto via l’appoggio dietro il ginocchio. -> sp_resa / sp_fuga
? [bivio] [se presente.fenwald & protagonista!=fenwald] [prova arcano 12 di fenwald] «Ora!» Gli libero la visuale perché geli l’acqua sotto i piedi del capo. -> sp_resa / sp_fuga
? [bivio] [se classe=mago | classe=stregone | classe=warlock] [prova arcano 12] Punto alla catena che regge il telo inzuppato sopra il capo. Lo voglio sotto quel peso. -> sp_resa / sp_fuga
? [eco] [se sp_rete=1] Passo i piombi dietro al coperchio. «Bice, adesso tira!» -> sp_resa {sp_manovra=1}
? [colore] [animo bene] Mi ritrovo contro il muro. Lancio la borsa oltre la corda e porto via gli altri finché quelli si voltano. -> sp_fuga {sp_lancio=1}
// ↓ aggiunta (agganci.txt, riga 83)
~ togli prove -> sp_resa
? [bivio] Affrontiamo la banda nel vicolo. -> sp_lotta
// ↑ fine aggiunta
```

#### `sp_resa` — Il soldo di Valdoro

*capitolo2/07-vicolo.txt, riga 132.* Si arriva da: `sp_cerchio`, `sp_scontro`, `sp_lotta`, `sp_baffo`. Porta a: `sp_premio`.

```text
== sp_resa | luogo: pioggia | titolo: Il soldo di Valdoro
[se visto.sp_scontro] Il coperchio finisce nel canale. L’uomo mette un ginocchio a terra, lascia la spada e alza le mani. Il primo a gettare le armi dopo di lui è quello sul tetto. La sua mazza atterra a un dito dal piede del capo.
[se !visto.sp_scontro & sp_manovra=0] L’uomo cerca con gli occhi la ragazza della balestra. Lei scuote il capo e allenta la corda. Dopo un lungo sospiro anche lui abbassa la spada.
[se !visto.sp_scontro & sp_manovra=1] Quando la fune si tende a prua, la tettoia si inclina e tutta l’acqua raccolta sul telo si rovescia addosso al capo della banda. L’uomo si rialza a fatica, posa la spada sul muretto e la gira col manico verso la barca.
Baffo: «Dieci minuti, mi ha detto. La prossima volta viene lui.»
Io: «Chi le aveva promesso dieci minuti?»
Baffo: «Il procuratore degli appalti di palazzo. Quello che ha segnato il viaggio. Se scoprono che si tiene le paghe dei facchini, lo mandano a processo.»
Tira fuori un soldo col profilo del Duca. Sulla fronte è stato battuto un corvo.
[se presente.renzo] Renzo: «Valdoro. Li accetta Alda alla locanda. Vi hanno pagati tutti con quei soldi?»
[se !presente.renzo] Io: «E questo dove lo spende?»
Baffo: «Questi sono per vitto e alloggio da Alda Cinta, a Valdoro. Il resto lo prendiamo nella gola quando torniamo dal nostro capo, Corvo. Se ci lasciate tornare.»
! +sp_corvo
? [colore] [se visto.sp_baffo] «Con un travestimento così chi sperava di ingannare?» -> resta
  Baffo: «Mia madre. Vende le scope nella via accanto.»
? [eco] [animo bene] «Tornate da Corvo. Avvisatelo che voglio parlargli di chi paga a palazzo.» -> sp_premio {sp_banda=libera}
  [se visto.sp_baffo] La ragazza si mette la balestra a tracolla e gli toglie anche l’altro baffo, con un gesto quasi affettuoso.
  [se !visto.sp_baffo] La ragazza si mette la balestra a tracolla e gli stacca i baffi finti con un gesto quasi affettuoso.
? [bivio] [animo legge] Li faccio sedere sotto il portico fino all’arrivo della ronda. Voglio che facciano quel nome anche al capitano. -> sp_premio {sp_banda=presa}
  Il capo chiede un pezzo di carta per scrivere a sua madre. La ragazza gli offre il retro del mandato.
// ↓ aggiunta (agganci.txt, riga 721)
? [eco] [se !fe_cintura] [animo male] [colpa guerra lieve] «Tornate da Corvo. La cintura del capo però me la tengo come pedaggio.» -> sp_premio {fe_cintura=1, sp_banda=libera, ira_fatto=cintura}
  Baffo si tiene i calzoni con una mano. La ragazza si rimette in spalla la balestra. «Al passo provate a chiedere se vi fanno entrare. Io non ci metto una parola.»
? [svolta] [se !fe_resa & allineamento=caotico_malvagio] [animo male 2] [animo caos] [colpa guerra grave] Ora che ha posato la spada gli do un pugno per il gusto di farlo. -> sp_premio {fe_resa=1, sp_banda=presa, fiducia_sera-1, ira_fatto=pugno}
  La ragazza si mette fra i due. «A questo punto preferisco la ronda.»
  [se presente.sera & protagonista!=sera] Sera: «Anch’io. Venga, la accompagno io dal capitano.»
// ↑ fine aggiunta
```

#### `sp_fuga` — Al riparo del carro

*capitolo2/07-vicolo.txt, riga 152.* Si arriva da: `sp_cerchio`, `sp_scontro`, `sp_lotta`. Porta a: `sp_premio`.

```text
== sp_fuga | luogo: pioggia | titolo: Al riparo del carro
! sp_banda=fuga
[se monete>=2 & monete<=3] ! monete-1, sp_furto=1
[se monete>=4 & monete<=5] ! monete-2, sp_furto=1
[se monete>=6 & monete<=7] ! monete-3, sp_furto=1
[se monete>=8 & monete<=9] ! monete-4, sp_furto=1
[se monete>=10 & monete<=11] ! monete-5, sp_furto=1
[se monete>=12 & monete<=13] ! monete-6, sp_furto=1
[se monete>=14 & monete<=15] ! monete-7, sp_furto=1
[se monete>=16 & monete<=17] ! monete-8, sp_furto=1
[se monete>=18 & monete<=19] ! monete-9, sp_furto=1
[se monete>=20 & monete<=21] ! monete-10, sp_furto=1
[se monete>=22 & monete<=23] ! monete-11, sp_furto=1
[se monete>=24 & monete<=25] ! monete-12, sp_furto=1
[se monete>=26 & monete<=27] ! monete-13, sp_furto=1
[se monete>=28 & monete<=29] ! monete-14, sp_furto=1
[se monete>=30 & monete<=31] ! monete-15, sp_furto=1
[se monete>=32 & monete<=33] ! monete-16, sp_furto=1
[se monete>=34 & monete<=35] ! monete-17, sp_furto=1
[se monete>=36 & monete<=37] ! monete-18, sp_furto=1
[se monete>=38 & monete<=39] ! monete-19, sp_furto=1
[se monete>=40 & monete<=41] ! monete-20, sp_furto=1
[se monete>=42 & monete<=43] ! monete-21, sp_furto=1
[se monete>=44 & monete<=45] ! monete-22, sp_furto=1
[se monete>=46 & monete<=47] ! monete-23, sp_furto=1
[se monete>=48 & monete<=49] ! monete-24, sp_furto=1
[se monete>=50 & monete<=51] ! monete-25, sp_furto=1
[se monete>=52 & monete<=53] ! monete-26, sp_furto=1
[se monete>=54 & monete<=55] ! monete-27, sp_furto=1
[se monete>=56 & monete<=57] ! monete-28, sp_furto=1
[se monete>=58 & monete<=59] ! monete-29, sp_furto=1
[se monete>=60 & monete<=61] ! monete-30, sp_furto=1
[se monete>=62 & monete<=63] ! monete-31, sp_furto=1
[se monete>=64 & monete<=65] ! monete-32, sp_furto=1
[se monete>=66 & monete<=67] ! monete-33, sp_furto=1
[se monete>=68 & monete<=69] ! monete-34, sp_furto=1
[se monete>=70 & monete<=71] ! monete-35, sp_furto=1
[se monete>=72 & monete<=73] ! monete-36, sp_furto=1
[se monete>=74 & monete<=75] ! monete-37, sp_furto=1
[se monete>=76 & monete<=77] ! monete-38, sp_furto=1
[se monete>=78 & monete<=79] ! monete-39, sp_furto=1
[se monete>=80 & monete<=81] ! monete-40, sp_furto=1
[se monete>=82 & monete<=83] ! monete-41, sp_furto=1
[se monete>=84 & monete<=85] ! monete-42, sp_furto=1
[se monete>=86 & monete<=87] ! monete-43, sp_furto=1
[se monete>=88 & monete<=89] ! monete-44, sp_furto=1
[se monete>=90 & monete<=91] ! monete-45, sp_furto=1
[se monete>=92 & monete<=93] ! monete-46, sp_furto=1
[se monete>=94 & monete<=95] ! monete-47, sp_furto=1
[se monete>=96 & monete<=97] ! monete-48, sp_furto=1
[se monete>=98 & monete<=99] ! monete-49, sp_furto=1
[se monete>=100 & monete<=101] ! monete-50, sp_furto=1
[se monete>=102 & monete<=103] ! monete-51, sp_furto=1
[se monete>=104 & monete<=105] ! monete-52, sp_furto=1
[se monete>=106 & monete<=107] ! monete-53, sp_furto=1
[se monete>=108 & monete<=109] ! monete-54, sp_furto=1
[se monete>=110 & monete<=111] ! monete-55, sp_furto=1
[se monete>=112 & monete<=113] ! monete-56, sp_furto=1
[se monete>=114 & monete<=115] ! monete-57, sp_furto=1
[se monete>=116 & monete<=117] ! monete-58, sp_furto=1
[se monete>=118 & monete<=119] ! monete-59, sp_furto=1
[se monete>=120 & monete<=121] ! monete-60, sp_furto=1
[se monete>=122 & monete<=123] ! monete-61, sp_furto=1
[se monete>=124 & monete<=125] ! monete-62, sp_furto=1
[se monete>=126 & monete<=127] ! monete-63, sp_furto=1
[se monete>=128 & monete<=129] ! monete-64, sp_furto=1
[se monete>=130 & monete<=131] ! monete-65, sp_furto=1
[se monete>=132 & monete<=133] ! monete-66, sp_furto=1
[se monete>=134 & monete<=135] ! monete-67, sp_furto=1
[se monete>=136 & monete<=137] ! monete-68, sp_furto=1
[se monete>=138 & monete<=139] ! monete-69, sp_furto=1
[se monete>=140 & monete<=141] ! monete-70, sp_furto=1
[se monete>=142 & monete<=143] ! monete-71, sp_furto=1
[se monete>=144 & monete<=145] ! monete-72, sp_furto=1
[se monete>=146 & monete<=147] ! monete-73, sp_furto=1
[se monete>=148 & monete<=149] ! monete-74, sp_furto=1
[se monete>=150 & monete<=151] ! monete-75, sp_furto=1
[se monete>=152 & monete<=153] ! monete-76, sp_furto=1
[se monete>=154 & monete<=155] ! monete-77, sp_furto=1
[se monete>=156 & monete<=157] ! monete-78, sp_furto=1
[se monete>=158 & monete<=159] ! monete-79, sp_furto=1
[se monete>=160 & monete<=161] ! monete-80, sp_furto=1
[se monete>=162 & monete<=163] ! monete-81, sp_furto=1
[se monete>=164 & monete<=165] ! monete-82, sp_furto=1
[se monete>=166 & monete<=167] ! monete-83, sp_furto=1
[se monete>=168 & monete<=169] ! monete-84, sp_furto=1
[se monete>=170 & monete<=171] ! monete-85, sp_furto=1
[se monete>=172 & monete<=173] ! monete-86, sp_furto=1
[se monete>=174 & monete<=175] ! monete-87, sp_furto=1
[se monete>=176 & monete<=177] ! monete-88, sp_furto=1
[se monete>=178 & monete<=179] ! monete-89, sp_furto=1
[se monete>=180 & monete<=181] ! monete-90, sp_furto=1
[se monete>=182 & monete<=183] ! monete-91, sp_furto=1
[se monete>=184 & monete<=185] ! monete-92, sp_furto=1
[se monete>=186 & monete<=187] ! monete-93, sp_furto=1
[se monete>=188 & monete<=189] ! monete-94, sp_furto=1
[se monete>=190 & monete<=191] ! monete-95, sp_furto=1
[se monete>=192 & monete<=193] ! monete-96, sp_furto=1
[se monete>=194 & monete<=195] ! monete-97, sp_furto=1
[se monete>=196 & monete<=197] ! monete-98, sp_furto=1
[se monete>=198 & monete<=199] ! monete-99, sp_furto=1
[se monete>=200 & monete<=201] ! monete-100, sp_furto=1
[se monete>=202] ! monete-100, sp_furto=1
[se sp_lancio=0] Nella confusione uno degli uomini afferra la borsa di {nome} e la strappa via.

La borsa va a sbattere contro una ruota e si apre. Quelli della corda le saltano addosso. Una manciata di fibbie rotola giù per la discesa fino a una grata che le inghiotte una dopo l’altra.
Baffo: «Tornatevene a casa! E dite a quello che vi manda che da domani per un viaggio così ne voglio il doppio!»
Sotto il carro c’è appena lo spazio per ripararsi. La pioggia batte sul pianale tanto forte da coprire le grida della banda.
Io (tra sé): «Da qui vedo solo gli stivali. Finché non passano tutti e cinque non mi muovo.»
Quando anche l’ultimo paio sparisce dietro l’angolo, accanto alla ruota compare una scarpa sola.
Bice: «Puoi uscire. L’altra me la sono tolta io, mi stringeva troppo.»

Bice appoggia la borsa sul mozzo della ruota. Nella mano aperta ha un soldo col disegno di un corvo.
Bice: «I nostri li hanno seguiti fino al deposito del sale. Hanno buttato la borsa dietro il muro e a uno di loro è caduto questo.»
[se monete>=1 & sp_furto=1] Io: «Si sono presi una bella parte dei soldi. Almeno il resto è ancora qui.»
[se sp_furto=0] Io: «Con quel poco che c’era non si sono nemmeno presi la briga di rubare. Ma quel soldo col corvo non è mio.»
Bice: «Questo è di Valdoro. Lo fa segnare così Alda Cinta per chi arriva dalla gola. Se ci andate, chiedetele chi è che manda i suoi a rubare qui.»
! +sp_corvo
? [colore] «Della borsa non importa. Ci siamo tutti?» -> sp_premio
  Bice conta le persone che escono dai ripari. Quando arriva all’ultima si siede sul mozzo della ruota per rimettersi la scarpa.
? [colore] «Avete visto chi li aspettava?» -> sp_premio
  Bice: «Il messo del procuratore degli appalti. È lui che ci porta a firmare le ricevute. Domani gli faccio una bella accoglienza.»
// ↓ aggiunta (agganci.txt, riga 78)
~ togli effetti se monete
[se monete>=2] ! sp_furto=1, monete/2
// ↑ fine aggiunta
```

#### `sp_premio` — La paga della scorta

*capitolo2/07-vicolo.txt, riga 275.* Si arriva da: `sp_fuga`, `sp_resa`. Porta a: `sp_partenza`, `vg_notte`.

```text
== sp_premio | luogo: molo | titolo: La paga della scorta
Al banco delle spugne il buttafuori ha arrotolato la tenda per far scolare la pioggia. Sulla sola mensola rimasta asciutta ci sono due pacchi legati con lo spago. Per tenerli fermi sotto le raffiche di vento l’uomo ci ha posato sopra un sacchetto di monete.
Buttafuori: «Da parte di Bice. Finché quelli tenevano gli occhi su di voi, ha fatto uscire tutta la squadra dal canale. Avete scortato otto persone senza nemmeno saperlo.»
[se !fe_cintura & sp_banda=libera] Buttafuori: «Quello coi baffi è già andato a chiedere un passaggio sul carro per Valdoro. Ha detto che al passo vi fanno entrare da davanti.»
[se sp_banda=presa] Buttafuori: «Ho visto passare la ronda con cinque persone legate insieme. Per fare il giro dell’angolo hanno dovuto mettersi d’accordo a voce alta.»
[se sp_banda=fuga] Buttafuori: «La prossima volta tieni il denaro di qua dalla cintura. Così, se ti cade la borsa, ci rimetti solo il pranzo.»
Buttafuori: «Sessanta monete per la scorta. In più potete scegliere fra il mantello elfico e il rotolo degli arnesi da scasso.»
// ↓ aggiunta (agganci.txt, riga 738)
[se fe_guscio] Buttafuori: «Per il portaghi e gli aghi che hai rotto ti trattengono quindici monete. Da quello delle ostriche non ci torno nemmeno per conto tuo.»
[se fe_resa] Buttafuori: «Venti delle sessanta vanno alla ronda per la cauzione. La prossima volta che uno si arrende, fermati.»
// ↑ fine aggiunta
[se sp_debito=1] Buttafuori: «Per le fiale, quando vi servono, c’è da restituire un favore a testa. La signora ha lasciato detto che potete pagare al ritorno.»
[se sp_debito=0] Buttafuori: «Se dovete andare sott’acqua ho già le fiale in deposito. Una a testa, non dovete niente.»
[se visto.sp_pedaggio & sp_via=scala & !visto.sp_fatica] Buttafuori: «Ho sistemato le altre quote. Il giro al canale per coprire la ritirata dei ragazzi vale il turno che mi dovevate.»
// ↓ aggiunta (agganci.txt, riga 238)
[se devoto & culto=mestieri] Buttafuori: «Quelli al servizio {dio:di} mi chiedono sempre di sentire la molla. Se apre il rotolo, provi sulla serratura del banco.»
[se devoto & culto=guerra] Buttafuori: «Per chi combatte al servizio {dio:di} conta anche come si sgancia il mantello. Quando apre il pacco, mi dia il cappuccio da tenere e tiri il bottone.»
// ↑ fine aggiunta
[se !fe_guscio & !fe_resa] ! monete+60
[se fe_guscio & !fe_resa] ! monete+45
[se !fe_guscio & fe_resa] ! monete+40
[se fe_guscio & fe_resa] ! monete+25
? [colore] Apro il pacco più grande e mi tiro il cappuccio sulla faccia per provarlo. -> resta
  Buttafuori: «Ehi, dov’è che…»
  Io: «Davanti a lei. E se abbasso il cappuccio?»
  Buttafuori: «Viene bene, vero? L’ho provato con mia moglie. Ha fatto finta di non vedermi anche dopo.»
? [eco] [se !fe_guscio & moneta_chi=vendute & visto.sp_ostriche] [costa 30 monete] «Mi fa portare su le due monete dal banco delle ostriche?» -> resta {moneta_chi=io}
  Il buttafuori manda un ragazzo. Torna con le monete incartate insieme.
? [bivio] Scelgo il mantello elfico. Voglio poter passare senza farmi vedere. -> sp_partenza {+sp_mantello, sp_dono=mantello}
? [bivio] Prendo il rotolo degli arnesi da scasso. Prima o poi troverò una porta che quella chiave non apre. -> sp_partenza {+sp_arnesi, sp_dono=arnesi}
? [bivio] [se !visto.sp_latte] Prendo il mantello. Dopo una notte da Bastiano voglio salire da Madre Alba. -> sp_bivio {+sp_mantello, sp_dono=mantello, sp_notte=1}
? [bivio] [se !visto.sp_latte] Scelgo gli arnesi. Domattina, dopo una notte da Bastiano, porto al santuario le notizie sulla Lacrima. -> sp_bivio {+sp_arnesi, sp_dono=arnesi, sp_notte=1}
// ↓ aggiunta (agganci.txt, riga 38)
~ devia sp_bivio -> vg_notte
// ↑ fine aggiunta
```

#### `sp_partenza` — Gli ultimi passi a Brel

*capitolo2/07-vicolo.txt, riga 300.* Si arriva da: `ira_appello`, `sp_premio`. Porta a: `vg_sera`, `ira_appello`.

```text
== sp_partenza | luogo: uscita | titolo: Gli ultimi passi a Brel | perla
Alla porta di terra, dove i carrettieri si fermano a far controllare il carico prima di lasciare Brel, Tea aspetta con una cesta di panni sul fianco. Ogni volta che un carro scoperto le passa accanto si alza in punta di piedi per guardare sotto il sedile.
// ↓ aggiunta (agganci.txt, riga 1141)
[se morti>=2 & bambini_morti=0] Un carrettiere che era in piazza alla fontana riconosce {nome}. Sta per salutare, poi si volta dall’altra parte. Tea lo vede e continua a cercare il carro.
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 228)
Una ricamatrice venuta da lontano disfa una croce di giunchi per legare la cesta delle bende.
Tea: «Aspetti. So che per Brigid ne intrecciate una ogni anno. Le do una cinghia e lei mi insegna a rifarla.»
// ↑ fine aggiunta
[se visto.sp_guado] Io: «Ho parlato con Leda al guado. Per i panni dell’ospizio ha promesso di venire lei col battello.»
[se visto.sp_guado] Tea: «Bene, allora smetto di cercare il carro. Questi sono i panni di oggi. Per gli altri mi metterò d’accordo con Leda.»
[se !visto.sp_guado] Io: «Hanno mandato il carro a caricare ghiaccio prima del lavaggio. Bice dice che hanno tagliato un turno.»
[se !visto.sp_guado] Tea: «Allora faccio venire Leda col battello. Vuole un lenzuolo buono per ogni viaggio, ma almeno arriva.»
// ↓ aggiunta (agganci.txt, riga 829)
Un carrettiere si china a raccogliere un ferro di cavallo spezzato. «Ma va’ in malora!» Sputa subito a terra. Dal carro, sua moglie si sporge per toccare la stanga di legno. «Proprio oggi che nostro figlio si imbarca?»
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 717)
[se fe_nina] Tea: «È arrivata una protesta da Panperso. Nina Mestolo rivuole il voto. La moneta, dice, può tenersela chi ha fatto l’affare.»
[se fe_ghiaccio] Tea: «Il pesce di Bice è arrivato prima dei panni. Per un soldo potevo farle fare anche il bucato?»
// ↑ fine aggiunta
[se sp_pegno=copia & tea=amica & al_molo=tessa] Tea: «Tessa mi ha dato il foglio con il tuo nome. L’ho messo nel cassetto dei conti, dove nessuno si azzarda a guardare.»
[se sp_pegno=copia & tea=amica & al_molo=figli] Tea: «I figli di Tessa mi hanno portato il foglio col tuo nome. L’ho messo nel cassetto dei conti. Lì non ci guarda nessuno.»
[se sp_pegno=copia & tea!=amica & al_molo=tessa] Tea: «Tessa mi ha dato il foglio con il suo nome. L’ho messo nel cassetto dei conti, dove nessuno si azzarda a guardare.»
[se sp_pegno=copia & tea!=amica & al_molo=figli] Tea: «I figli di Tessa mi hanno portato il foglio col suo nome. L’ho messo nel cassetto dei conti. Lì non ci guarda nessuno.»
[se sp_pegno=voce & al_molo=tessa] Dalla piazza arriva la voce di Tessa, già a metà del racconto. Si interrompe per offrire la parola alla persona di cui sta raccontando le imprese.
[se sp_pegno=voce & al_molo=figli] Dalla piazza si sente il maggiore dei figli di Tessa. Sta raccontando a chi si è fermato al banco quello che ha fatto {nome} al molo.
[se sp_pegno=privato & al_molo=figli] Il maggiore dei figli di Tessa passa con la lanterna schermata. Appena vede {nome} si tocca il berretto, nel punto dove ha nascosto il foglio.
[se sp_pegno=privato & al_molo=tessa] Tessa passa con la lanterna schermata e si tocca la cucitura del grembiule. Il messaggio è ancora lì.
// ↓ aggiunta (agganci.txt, riga 356)
[se protagonista=fede_buona & incarico_fede!=brande] Io (tra sé): «Bice mi ha fatto riservare due posti al coperto sul molo. Ho chiesto a Tea di far partire i miei passeggeri solo quando riescono a scendere fin lì senza fermarsi.»
[se protagonista=fede_buona & incarico_fede=brande] Io (tra sé): «Bice sa che devo riportare le brande al molo. Prima di partire devo assicurarmi che Tea sappia dove farle lasciare.»
[se protagonista=fede_neutra] Io (tra sé): «Tea mi ha portato le due descrizioni. Uno ricorda un fratello mancino, l’altro un padre che aveva perso la mano sinistra. Su entrambe le tavolette ho disegnato due mani intere.»
[se protagonista=fede_malvagia & visto.sp_conchiglia] Io (tra sé): «Ho provato al banco delle conchiglie. Il guscio parlava e il bicchiere accanto era muto. Devo avvertire Nuto che un solo mattino di silenzio non basta.»
[se protagonista=fede_malvagia & !visto.sp_conchiglia] Io (tra sé): «Non ho ancora capito come passa la voce da una conchiglia all’altra. Dovrò trovare un’altra occasione per provarci.»
// ↑ fine aggiunta
[se protagonista=miniera & !visto.pg_paga] Sul carro delle colline Neri ha steso la camicia di traverso sulla panca, per tenere libero un secondo posto accanto al suo.
[se protagonista=commilitone] Lupo aspetta accanto alla porta. Prima di tornare di guardia raccomanda la locanda di Alda Cinta, dove mangia tutta la compagnia quando passa da Valdoro.
[se protagonista=rete & al_molo=tessa] Il più giovane dei figli di Tessa ha portato un ago da rete di scorta. Perché la punta non buchi la sacca l’ha avvolto in uno straccio.

[se bambini_morti>=1 & casa=tessa & funerale=si & !visto.sp_guado] Il maggiore dei figli di Tessa raggiunge {nome} per salutare. Il carrettiere della veglia gli fa spazio. Tea li vede e continua a guardare sotto i sedili.
[se bambini_morti>=1 & casa=tessa & funerale=si & visto.sp_guado] Il maggiore dei figli di Tessa raggiunge {nome} per salutare. Il carrettiere della veglia gli fa spazio. Tea li vede e aspetta che si siano salutati.
[se bambini_morti>=1 & casa=tessa & funerale=no] Il maggiore dei figli di Tessa vede {nome} dalla porta di terra. Rimane dov’è, accanto al carrettiere della veglia. Tea se ne accorge e non dice niente.
[se bambini_morti>=1 & casa=cordaio & funerale=si] La moglie del cordaio è venuta a salutare {nome}. Il carrettiere della veglia ferma il carro per lasciarla passare. Tea aspetta in silenzio.
[se bambini_morti>=1 & casa=cordaio & funerale=no] La moglie del cordaio riconosce {nome} e resta dall’altra parte della strada. Il carrettiere della veglia le si ferma accanto. Tea vede e non dice niente.
[se bambini_morti>=1 & casa=fornaia & funerale=si] Uno dei nipoti della fornaia corre a salutare {nome}. Il carrettiere della veglia trattiene i cavalli. Tea li guarda senza dire niente.
[se bambini_morti>=1 & casa=fornaia & funerale=no] Uno dei nipoti della fornaia si sporge dal carro per vedere {nome}, ma non scende. A cassetta c’è il carrettiere della veglia. Tea li guarda in silenzio.

[se alba=detto] Nella cesta c’è una bottiglia di latte con un foglietto legato al collo. «Per la strada. E ricordati il cancello di sotto.»
[se alba=taciuto] Io (tra sé): «Da qui si vede la luce nella cucina del santuario. Madre Alba starà cercando ancora qualcuno per il turno di stanotte.»
[se sp_dono=mantello & ha.sp_mantello & tea=amica] Tea: «Quel mantello lì tiralo su solo quando sei fuori. Poco fa ho visto un paio di gambe camminare da sole e ho dovuto sedermi.»
[se sp_dono=mantello & ha.sp_mantello & tea!=amica] Tea: «Quel mantello lo tiri su solo quando è fuori. Poco fa ho visto un paio di gambe camminare da sole e ho dovuto sedermi.»
[se sp_dono=arnesi & ha.sp_arnesi] Tea: «Sono arnesi da scasso, quelli? Al ritorno ci sarebbe da aprire il cassetto della biancheria. La chiave ce l’ha il falegname, che è partito per sposarsi.»
[se ha.sp_corvo] Nel palmo il soldo di Valdoro è già asciutto.
// ↓ aggiunta (agganci.txt, riga 979)
[se credente & divinita=c_morrigan & ha.sp_corvo] Io (tra sé): «Prima di una battaglia guardo in alto per vedere se arriva il corvo di Morrigan. Stavolta ce l’ho sul palmo della mano. Per fortuna è solo un disegno.»
// ↑ fine aggiunta
[se ha.sp_corvo & ha.sp_chiave] La chiave invece continua a stillare acqua di mare.
? [colore] [se sp_pane=avviso] «Se arriva una risposta da Panperso, posso passare a ritirarla qui?» -> resta
  Tea: «Se è un altro pesce lo lascio a Bastiano. Uno mi ha già mangiato tutti i bottoni del polsino.»
? [colore] [se sp_pane=vendita] «C’è una donna che ha venduto il pane dell’inverno. Se viene qui col bambino…» -> resta
  Tea: «Quello con la caramella? Hanno mangiato entrambi. C’è del filo per ricucirgli una tasca?»
? [colore] [se sp_rifiuto=1 & (visto.sp_garanzia | (protagonista=kaelos & visto.sp_segreto))] Racconto a Tea del tentativo di far lavorare una persona al posto di un’altra. -> resta
  Tea: «Che vengano qui, se gli riesce così bene. Stanotte ho due turni di fila.»
? [colore] [se sp_rifiuto=1 & !visto.sp_garanzia & !(protagonista=kaelos & visto.sp_segreto)] Racconto a Tea che non voglio mandare altri a lavorare al posto mio. -> resta
  Tea: «Qui invece un cambio mi farebbe comodo. Stanotte ho due turni di fila.»
? [colore] [se visto.sp_guado & !visto.pg_paga] Cerco sulla carta la Via delle Brocche. Vorrei evitare il guado, stavolta. -> sp_alba
? [colore] [se !visto.sp_guado & !visto.pg_paga] Apro la carta alla porta di terra. Voglio vedere quali strade portano a Pietragrigia. -> sp_alba
? [colore] [se visto.pg_paga] Per la miniera siamo già passati. Cerco Velhaven sulla carta. -> pg_campo
// ↓ aggiunta (agganci.txt, riga 41)
~ devia sp_alba -> vg_sera
~ devia pg_campo -> vg_sera
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 399)
? [svolta] [se devoto & (fede=ammonito | fede=disgrazia | fede=rinuncia)] Mi fermo al carro dei cambi. Voglio parlare del mio servizio. -> ira_appello {ira_dove=sp_partenza}
// ↑ fine aggiunta
```

#### `sp_alba` — Le luci nel fiume

*capitolo2/07-vicolo.txt, riga 345.* Porta a: `pg_lume`.

```text
== sp_alba | luogo: uscita | titolo: Le luci nel fiume
Poco fuori Brel, all’ultima ansa del Verno prima dei campi, una fila di luci si muove a pelo d’acqua. Dalla strada sembrano i lumi di una processione sulla riva opposta, finché la prima luce attraversa il fiume e si ferma fra le canne.
Io: «Venite a vedere. C’è un uomo là dentro.»
Nella luce un minatore è chino sulla roccia col piccone alzato. Appena cala il colpo, la figura si spezza in mille riflessi e si ricompone un poco più a monte.

Dietro di lui risalgono la corrente altri minatori. Uno regge il manico di una lampada che non c’è più. Un altro batte sulla pietra con un piccone senza punta. L’ultimo si ferma a guardare la strada e si leva il berretto, come per chiedere un passaggio.
[se presente.hilde] Hilde: «Lo conosco. È venuto a farsi togliere un dente l’inverno scorso.»
[se presente.renzo] Renzo: «Fermi un momento. Voglio vedere dove va quando finisce l’acqua.»
L’uomo si rimette il berretto e fa un passo verso la sponda. Per un momento le suole dei suoi stivali poggiano sui ciottoli asciutti. Poi un’onda gli bagna i piedi e la corrente lo riporta in mezzo al fiume.
Io: «Adesso li vedo di nuovo tutti insieme. Vanno a monte, verso Pietragrigia.»
-> pg_lume
```

### capitolo2/viaggi.txt

#### `sp_bivio` — Due miglia di scale

*capitolo2/viaggi.txt, riga 1.* Porta a: `sp_barca`, `sp_sentiero`, `sp_latte`.

```text
== sp_bivio | luogo: scogliera | titolo: Due miglia di scale
[se sp_notte=1] Io (tra sé): «Dopo una notte da Bastiano credevo di avere ancora nelle orecchie il fracasso delle botti. Invece viene da lassù.»
Poco oltre le ultime case di Brel, ai piedi della rupe di Santa Maren, due grosse carrucole di legno battono l’una contro l’altra. Dalla finestra della cucina del santuario fino a uno sperone di roccia corre un filo da bucato. Appesa al filo sventola una benda lunga quanto l’albero di una nave.
Sotto le carrucole un battelliere tiene ferma una barca con un piede. Dalla prua sale una fune che si perde fra i gabbiani.
Remo: «Mi date una mano? Mi manca giusto un po’ di peso da questa parte per far scendere l’altra.»
Io: «L’altra cosa?»
Remo: «L’altra barca. Sono legate alla stessa fune. Quando una va giù, l’altra viene su.»
Dal bordo della rupe sporge una chiglia nera. Sopra la murata, una accanto all’altra, si affacciano le pecore.

Io: «Quanto pesano tutte quelle pecore? Siamo sicuri che basti salire a bordo per farle scendere?»
[se presente.renzo] Renzo: «Ne conto sette. A occhio, trecento chili.»
Remo: «Dovrebbe bastare. Se manca un po’ di peso, aggiungiamo un sacco di crusca.»
Remo indica col mento le orme dipinte di bianco sulla roccia, dove il cavo sfiora la parete.
Remo: «Mi farebbe comodo anche qualcuno lassù, a controllare che la fune non si impigli.»
? [colore] «Da quanto fa questo mestiere?» -> resta
  Remo: «La barca ce l’ho da trent’anni. A tirarla su abbiamo cominciato la settimana scorsa, da quando non si pesca.»
? [bivio] «Le faccio io da contrappeso. Dove mi tengo quando parte?» -> sp_barca {sp_viaggio=falesia}
? [eco] «Controllo che la fune non si impigli lassù, dove cominciano i segni bianchi.» -> sp_sentiero {sp_viaggio=strada}
? [colore] [animo bene] Aiuto Remo a caricare i sacchi di crusca per fare da contrappeso. Poi riprendo il cammino. -> sp_latte
  Al terzo sacco la fune comincia a scorrere e la barca delle pecore si stacca dalla rupe. Remo alza una mano in segno di saluto senza lasciare il freno con l’altra.
? [colore] [se privilegio=gente_rete] Controllo da quale parte tira il vento. -> resta
  Io (tra sé): «Il vento spinge la barca di sopra verso la roccia. Se tende la cima di poppa, Remo può tenerla lontana dalla parete.»
```

#### `sp_barca` — La barca delle pecore

*capitolo2/viaggi.txt, riga 24.* Si arriva da: `sp_bivio`. Porta a: `sp_salto`, `sp_lana`.

```text
== sp_barca | luogo: scogliera | titolo: La barca delle pecore
Sulla rupe di Santa Maren le barche di Remo salgono e scendono a coppie, legate ai capi della stessa fune. Oggi a fare da contrappeso alla barca in salita ci sono sette pecore. Tanto basta per sollevare Remo e i suoi passeggeri fin sopra i tetti di Brel.
Io: «Da questo buco sotto il sedile si vede la punta del campanile!»
Remo: «Quello l’hanno rifatto dopo il fulmine. Se guardi bene si vede dove…»

Una pecora si sporge dalla barca in discesa e resta appesa per il collare. La cordicella del collare si avvolge attorno al cavo che sostiene la barca di Remo. A ogni strattone gli scafi si avvicinano.
Remo: «Non toccare quella grossa! È quella che ci tiene su!»
Io: «Ho la cima di poppa qui ai piedi. Remo, tenga d’occhio il campanile, che fra poco ci sbattiamo contro!»
[se presente.pizzik & protagonista!=pizzik] Pizzik: «Remo, se quella cade, noi dove finiamo?»
? [bivio] [prova acrobazia 12] Passo sul bordo e salto sull’altra barca per liberare la pecora. -> sp_salto / sp_lana
? [bivio] [prova atletica 13] Tiro la cima di poppa per allontanare gli scafi. -> sp_salto / sp_lana
? [bivio] [se presente.renzo] [prova atletica 13 di renzo] «Renzo, reggi la poppa. Io prendo la corda della pecora.» -> sp_salto / sp_lana
? [eco] [se privilegio=gente_rete | classe=ranger | classe=druido] Aspetto che il vento giri la prua e sfilo il cappio col mezzo marinaio. -> sp_salto
? [colore] «Remo, mi tenga per i piedi.» Taglio la cordicella dal basso, anche a costo di rovesciare il secchio dell’acqua. -> sp_lana
```

#### `sp_salto` — Sopra il campanile

*capitolo2/viaggi.txt, riga 39.* Si arriva da: `sp_barca`. Porta a: `sp_latte`.

```text
== sp_salto | luogo: scogliera | titolo: Sopra il campanile
Il nodo si scioglie di colpo e la barca delle pecore scende tanto in fretta che per un istante la bestia rimane sospesa sopra le compagne. Poi piomba in mezzo al gregge, con tutte e quattro le zampe larghe.
Remo tira il freno a due mani. Dal legno della carrucola si leva un filo di fumo.
Remo: «Se vi chiedono come siete saliti, dite a piedi. La licenza è per le merci.»
In mare, al largo di Brel, una macchia chiara sale dal fondo e si avvicina al molo delle reti. A mano a mano che risale si distinguono due ali enormi che battono piano.
Io: «Remo, la vede?»
Remo: «Sì. È tornata.»
Sulla schiena della creatura ci sono le ombre sottili di una dozzina di barche.
! sp_marea=1
? [colore] «È pericolosa?» -> resta
  Remo: «È lei che rischia. L’ultima volta s’è portata via mezzo impianto delle reti. Adesso ci hanno messo i ganci.»
? [colore] Mi faccio indicare il punto in cui si immerge. -> sp_latte
  Remo: «La vedi la torre tonda? Sotto c’è una grata. Se la cerchi con l’acqua bassa la trovi anche da terra.»
? [colore] [animo bene] Aiuto Remo a legare la barca all’attracco prima di proseguire. -> sp_latte
```

#### `sp_lana` — La benedizione del gregge

*capitolo2/viaggi.txt, riga 54.* Si arriva da: `sp_barca`. Porta a: `sp_latte`.

```text
== sp_lana | luogo: scogliera | titolo: La benedizione del gregge
La pecora si libera portandosi dietro il secchio dell’acqua. Il secchio passa da una barca all’altra, si rovescia sui sacchi di crusca e finisce fra i piedi di Remo. Prima che il battelliere ritrovi il freno i due scafi hanno fatto due giri completi attorno al cavo.
Io: «La prossima volta che faccio da contrappeso voglio sapere chi c’è dall’altra parte.»
[se presente.hilde] Hilde: «Alza un braccio. Adesso l’altro. Bene, puoi aiutarmi a svuotare la barca.»
[se presente.sera & protagonista!=sera] Sera: «Mi scusi, ha un ciuffo qui. Posso?»
Remo chiama il pastore. Dal basso rispondono soltanto i belati. Per rimettere in equilibrio le barche bisogna aspettare che a terra qualcuno convinca le pecore a scendere una per volta.
All’attracco il vento ha già asciugato buona parte dei vestiti. Resta un odore di pecora bagnata che i cani del santuario trovano irresistibile.
! sp_perso=1
? [colore] «Per scendere ci sono le scale, vero?» -> sp_latte
  Remo: «Sì. A scendere preferisco anch’io le scale.»
? [colore] [se classe=bardo] Chiedo il nome di Remo per la canzone che ho in mente. -> sp_latte
  Remo: «Va bene Remo. Purché non ci metta anche il cognome, che il pastore è mio cognato.»
? [colore] Mi scrollo di dosso l’ultimo cane e proseguo. -> sp_latte
```

#### `sp_sentiero` — Il tratto delle impronte

*capitolo2/viaggi.txt, riga 68.* Si arriva da: `sp_bivio`. Porta a: `sp_dorso`, `sp_giro`.

```text
== sp_sentiero | luogo: scogliera | titolo: Il tratto delle impronte
Sulla scala di Santa Maren, tagliata nella roccia a picco sul mare, qualcuno ha dipinto un piede bianco ogni venti gradini. Al primo tornante le orme deviano verso il ciglio del sentiero. La successiva, appena oltre il bordo, sembra dipinta sull’aria.
Una vecchia col cesto del pane mette una scarpa su quell’orma e prosegue tranquillamente nel vuoto. Sotto la suola si vede il mare, cento metri più in basso.
Io: «Scusi! Si può passare?»
La vecchia si volta e col gomito solleva il cesto per mostrare dove appoggia i piedi.
«Oggi sì. Seguite le orme delle persone, però.»
Io: «Ora capisco perché lo dice. Accanto alle sue ci sono orme a quattro dita lunghe più del mio braccio. Vedo perfino le scaglie sotto le unghie. Ecco un’altra impronta.»
[se presente.fenwald & protagonista!=fenwald] Fenwald: «Una cortesia. Prima di fare un altro passo, mi dice se vede anche lei quelle unghie?»
? [colore] Spargo un po’ di polvere sopra il primo gradino invisibile. -> resta
  La polvere disegna il contorno di una scaglia trasparente. Sotto la scaglia un occhio giallo si apre, si muove da un lato all’altro e torna a chiudersi.
? [bivio] [prova natura 12] Studio il ritmo dei passi per attraversare senza disturbarlo. -> sp_dorso / sp_giro
? [colore] [se classe=druido | classe=ranger] Aspetto che espiri. Passo dove le scaglie si accavallano. -> sp_dorso
? [colore] Resto sulla scala di pietra, anche se ci metto di più. -> sp_giro
```

#### `sp_dorso` — La lucertola di vetro

*capitolo2/viaggi.txt, riga 82.* Si arriva da: `sp_sentiero`. Porta a: `sp_latte`.

```text
== sp_dorso | luogo: scogliera | titolo: La lucertola di vetro
Io (tra sé): «Sotto la suola sento il calore delle scaglie. A ogni respiro mi si alza il piede di un palmo. Meglio aspettare che butti fuori l’aria.»
Dall’altra parte del tornante la vecchia sbriciola una pagnotta sul bordo della rupe. Da quell’altezza si distinguono le barche che entrano nelle cantine del porto e la risacca che passa dalle finestre delle case a pelo d’acqua.
Una lunga lingua guizza verso il pane. Per raggiungere le ultime briciole la lucertola trasparente appoggia il muso sul sentiero.
Io: «Un altro passo e ci sono. Le è rimasto un po’ di pane per tenerla ferma?»
«Quanto basta per arrivare di qua. Quando sale la marea si stacca dalla parete e va a pescare. Al ritorno dovrete fare il giro lungo.»
[se presente.pizzik & protagonista!=pizzik] Pizzik: «Se lo raccontiamo a Bastiano ci fa bere gratis. Se glielo facciamo vedere, secondo me ci dà anche da mangiare.»
! sp_marea=1
? [colore] Guardo bene dov’è l’ingresso delle cantine prima che l’acqua risalga. -> sp_latte
? [colore] Saluto la vecchia e corro a vedere se da qui si vede ancora la coda. -> sp_latte
  La coda si vede. L’hanno scambiata per un filo del bucato e ci hanno steso sopra una benda lunghissima.
```

#### `sp_giro` — La strada dei muli

*capitolo2/viaggi.txt, riga 94.* Si arriva da: `sp_sentiero`. Porta a: `sp_latte`.

```text
== sp_giro | luogo: scogliera | titolo: La strada dei muli
Appena oltre il primo gradino di pietra, il sentiero nel vuoto si arrotola su se stesso. Per il tempo di un respiro una lucertola trasparente grande come un peschereccio resta appesa sotto il tornante. Poi cade in mare a zampe larghe.
Lo spruzzo raggiunge la strada.
Io: «Meno male che la signora col pane era già dall’altra parte.»
[se presente.kaelos & protagonista!=kaelos] Kaelos: «La signora aveva precisato oggi. Per il ritorno conviene chiederle anche l’ora.»
La scala gira attorno allo sperone e s’infila in una gola fra le ginestre. A metà della salita, in una nicchia, c’è un vecchio inginocchiatoio. Fra le tacche scavate nel legno spiccano due iniziali incise da poco accanto al disegno di una barca con le ali.
! sp_perso=1
? [colore] Mi fermo a leggere le iniziali. -> resta
  Io: «Una B e una R. Qualcuno ha completato il primo nome, Bice. Qui a fianco c’è anche una data.»
? [colore] Faccio l’ultimo tratto aiutandomi con la ringhiera. -> sp_latte
? [colore] [se protagonista=sera] Cerco la scorciatoia che porta alla cucina. -> sp_latte
  Io (tra sé): «Il passaggio c’è ancora. E il rovo continua a prendermi la manica sempre nello stesso punto.»
```

#### `sp_via` — Il terzo ponte

*capitolo2/viaggi.txt, riga 107.* Porta a: `sp_guado`, `sp_mulinello`.

```text
== sp_via | luogo: brocche | titolo: Il terzo ponte
! sp_viaggio=guado
A quattro ore di cammino da Brel la Via delle Brocche attraversa per la terza volta il Verno. Sulle pietre chiare della riva corre una striscia di fango nero. Un carrettiere ha staccato i cavalli e cerca di farli bere, ma appena annusano l’acqua le bestie si tirano indietro.
[se protagonista=miniera] Io (tra sé): «I sassi bianchi sul parapetto. Il sacco di Neri era qui, nell’erba.»
[se ha.boccetta] Io (tra sé): «Nella boccetta la polvere si è posata sul fondo. Se la scuoto adesso, l’acqua prende lo stesso colore del fiume.»
A valle del ponte, al lavatoio, due donne cercano di liberare un lenzuolo teso fra due pali nel guado. Nelle pieghe della tela un pesce continua a battere la coda.
Leda: «Voi con le armi! Andate a corte?»
Io: «A Pietragrigia.»
Leda: «Allora prima di passare dateci una mano! Quel carro s’è piantato nel guado. Il timone ha preso il lenzuolo e non riusciamo più a staccarlo.»
Fra le pieghe della stoffa affiora una stanga di legno. La corrente gonfia la tela e il palo più vicino alla riva si inclina verso il fiume.
? [bivio] [animo bene] [prova atletica 12] Entro nel guado e metto una spalla contro il palo. -> sp_guado / sp_mulinello
? [bivio] [se presente.hilde] [prova atletica 12 di hilde] «Hilde, reggi tu? Io vado a sciogliere il lenzuolo.» -> sp_guado / sp_mulinello
? [colore] Prendo una corda dal carrettiere e ne lancio un capo alle lavandaie dal ponte. -> sp_guado
? [colore] [se privilegio=minatore_pietragrigia] Controllo il fango nelle orme delle ruote. -> resta
  Io (tra sé): «È lo scarto che resta dopo il lavaggio del minerale. È fresco e il fiume lo spinge lungo i solchi delle ruote fin dentro i campi.»
```

#### `sp_mulinello` — A mollo

*capitolo2/viaggi.txt, riga 123.* Si arriva da: `sp_via`. Porta a: `sp_guado`.

```text
== sp_mulinello | luogo: brocche | titolo: A mollo
Il palo cede e la corrente trascina il lenzuolo sopra il carro. Per un momento dalla riva si vedono soltanto due mani che lottano per liberarsi dalla tela bagnata.
Leda afferra un lembo del lenzuolo e tira finché la stoffa si strappa.
Io: «Ce la faccio, ho trovato il pianale! Ma sotto le assi c’è una ruota che gira a vuoto…»
Leda: «Piedi su!»
La ruota si stacca dall’asse, sfonda il pianale e scende a tutta velocità verso Brel.
Leda si siede sul bordo del carro. Le manca una scarpa.
Leda: «Che numero porti?»
Io: «Perché?»
Leda: «Perché se peschiamo due scarpe diverse ti lascio scegliere.»
Per liberare il carro e stendere sui sassi il contenuto delle sacche ci vogliono tre ore. Alla fine Leda è ancora sul pianale, intenta a scrutare la corrente in cerca della scarpa.
! sp_perso=1, sp_ruota_persa=1
? [colore] Offro a Leda il braccio per scendere. -> sp_guado
? [colore] «Ci passano spesso i carri di qui?» -> sp_guado
  Leda: «Di sopra sì. Di sotto questo è il primo.»
```

#### `sp_guado` — La biancheria di corte

*capitolo2/viaggi.txt, riga 139.* Si arriva da: `sp_mulinello`, `sp_via`. Porta a: `sp_strada`.

```text
== sp_guado | luogo: brocche | titolo: La biancheria di corte
Le lavandaie stendono il lenzuolo sui sassi della riva. La parte rimasta fuori dall’acqua è bianca. Il resto è di un grigio così scuro che si distingue perfino la sagoma chiara del pesce rimasto impigliato nelle pieghe.
Leda: «Lo pieghiamo con la parte sporca dentro o poi dicono che lo abbiamo trascinato nella polvere. Se vedete il Duca, glielo aprite davanti.»
[se sp_ruota_persa=1] Mentre lo piega, dalla tasca le cade un pesciolino d’argento. Lo rimette in acqua.
[se sp_ruota_persa=0] Il carrettiere smonta la ruota prima che la corrente se la porti via. Sotto il sedile trova un mazzo di pezze asciutte.

Sul fianco del carro, sotto il fango, ricompare il marchio dell’ospizio del porto. Al sedile è inchiodato un ordine della gilda. Il ghiaccio va consegnato al molo delle reti prima di ogni altro carico.
Io: «Ecco perché il carro è partito prima dell’alba. Per arrivare fin qui e tornare a Brel ci vuole una giornata intera anche senza la consegna del ghiaccio.»
Leda: «Per guadagnare mezz’ora ha provato a tagliare per il guado. Ora dovrà tornare a prendere una ruota.»
Io: «E i panni di Tea?»
Leda: «Li aspetto da ieri. Stavolta scendo io a Brel col battello. Dille che passo all’ospizio.»
? [eco] [animo legge] «Datemi il lenzuolo. Lo porto io fino a palazzo.» -> sp_strada {+sp_lenzuolo}
? [colore] «Tenetelo qui. A corte è meglio che ci andiate voi a raccontarlo.» -> sp_strada
  Leda: «Io a palazzo? La camicia buona è questa che ho addosso.»
```

#### `sp_strada` — Il carro senza ruota

*capitolo2/viaggi.txt, riga 154.* Si arriva da: `sp_guado`. Porta a: `sp_banchina`, `pg_lume`.

```text
== sp_strada | luogo: brocche | titolo: Il carro senza ruota
Al terzo ponte una fila di muli col basto vuoto si ferma a bere alla botte del carrettiere. L’ultimo porta una lanterna ancora accesa. Intanto il carrettiere ha raccolto in un sacco i ferri della ruota. A Brel gli daranno il ricambio solo se riporta quelli vecchi.
[se ha.sp_lenzuolo] Leda ha fermato il lenzuolo piegato con due mollette. Sotto la stoffa asciutta il fango scricchiola a ogni piega.
[se presente.renzo] Renzo: «Da qui alla miniera ci sono ancora due giorni di strada. Se andiamo avanti, stanotte cerchiamo un posto lontano dall’acqua.»
[se presente.hilde] Hilde: «Quel mulo ha le zampe grigie fino al ginocchio. A monte dev’esserci un bel guaio.»
Al lavatoio Leda scioglie gli ormeggi del battello.
Leda: «Se qualcuno ha affari al porto, ho posto anche per il sacco. Con questa corrente in tre ore siamo a Brel.»
? [colore] «Aspetta, quella lanterna di chi è?» -> resta
  Il mulattiere solleva la lanterna. Sul fondo qualcuno ha scritto col carbone «Turno di notte». L’olio è quasi finito.
? [bivio] Torno con Leda a Brel. Voglio sapere chi può far saltare un giro di biancheria per una consegna di ghiaccio. -> sp_banchina
? [bivio] [animo bene] Aiuto il carrettiere a imbarcare i ferri e lo accompagno al molo. Prendo il suo posto per una consegna. -> sp_banchina {sp_turno=1}
? [bivio] Lascio il carro alle lavandaie e proseguo lungo il Verno verso Pietragrigia. -> pg_lume
```

### Scene in più, scritte in altri file

#### `sp_lotta` — Tutto in discesa

*agganci.txt, riga 87.* Si arriva da: `sp_scontro`. Porta a: `sp_resa`, `sp_fuga`.

```text
== sp_lotta | luogo: pioggia | titolo: Tutto in discesa
@battaglia vicolo -> vinta: sp_resa | persa: sp_fuga | fuga: sp_fuga
```

#### `sp_colata` — Una pozzanghera in salita

*agganci.txt, riga 94.* Si arriva da: `sp_melma`. Porta a: `sp_mela`, `sp_acido`.

```text
== sp_colata | luogo: nove | titolo: Una pozzanghera in salita
@battaglia grata -> vinta: sp_mela | persa: sp_acido | fuga: sp_acido
```

#### `fe_suola` — Due sinistri

*agganci.txt, riga 196.* Si arriva da: `sp_mercato`. Porta a: `sp_mercato`.

```text
== fe_suola | luogo: banchi | titolo: Due sinistri
Un corriere ha messo in fila sotto il banco tre paia di sandali, dal più piccolo al più grande. Uno scaricatore ne prende due, li volta e glieli restituisce.
«Mi servono due sinistri. Il destro ce l’ho ancora buono.»
Io: «Posso vedere quello che ha consumato?»
Dalla suola spuntano tre chiodi piegati tutti dalla stessa parte.
Io: «Ci frena il carrello?»
«In discesa. Mio fratello tiene il timone con me. Quando arriviamo alla curva mettiamo giù il piede insieme.»
Io: «E se per una volta frenaste col destro?»
Lo scaricatore fa cenno di guardare dietro il banco. Suo fratello sta infilando il piede destro in una tinozza d’acqua con una manciata di sale.
Il corriere sospira. «A Fharlanghn ho promesso un paio di sandali a ogni viaggio. Se comincio a scompagnare le paia, fra un mese qui sotto apro bottega.»
? [colore] Cerco due sinistri della misura giusta e rimetto in fila i destri. -> sp_mercato
  Io: «Al ritorno passi di qui. Magari stasera fanno la salita.»
? [colore] Chiedo al corriere di lasciare anche i destri per chi arriva domani. -> sp_mercato
  Il corriere li lega per i lacci alla traversa del banco.
```

#### `ira_appello` — Chi risponde di me

*agganci.txt, riga 414.* Si arriva da: `sp_mercato`, `sp_partenza`, `sp_colazione`, `ira_esito`, `ira_prova`, `ira_errore`, `ira_rito`, `ira_cambio`, `ira_garanti`, `ira_turno`, `ira_riparo`. Porta a: `ira_riparo`, `ira_rito`, `ira_garanti`, `ira_cambio`, `ira_prova`, `ira_esito`, `letti`, `ultima_sera`, `sp_colazione`, `sp_mercato`, `sp_partenza`, `pg_paese`, `pg_voto`, `pg_ritorno`, `pg_campo`.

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

#### `fe_tela` — Dodici braccia di tela

*agganci.txt, riga 798.* Si arriva da: `sp_mercato`. Porta a: `sp_mercato`.

```text
== fe_tela | luogo: banchi | titolo: Dodici braccia di tela
Fra due banchi di Sottoporto una donna in stivali da pesca ha steso una vela ancora bagnata. A ogni taglio delle forbici l’uomo col metro deve fare un passo indietro. Al mignolo porta un anello col sigillo.
Esattore: «Le chiedo un momento di pazienza, signora. Il priore mi aspetta a mezzogiorno con dodici braccia di tela o il loro prezzo in denaro.»
La donna gli mostra le forbici.
Figlia: «Le ho detto che può prendersi le sei braccia senza buchi. Mio padre ha comprato la vela, ma sono stata io a ripescarla. Per il lavoro mi tengo il resto.»
Io: «E suo padre dov’è?»
La donna smette di tagliare.
Figlia: «In fondo al mare, con la barca.»
L’esattore apre il contratto.
Esattore: «Suo padre ha chiesto una vela nuova prima della partenza. Drusco, il Padrone dei Patti, gliel’ha fatta trovare sull’albero la mattina stessa. Qui sotto c’è scritto che alla sua morte paga lei.»
Io: «E chi ha aggiunto la riga in fondo?»
L’esattore porge il foglio a {nome}.
Esattore: «L’ho aggiunta io. Il padre non si decideva a firmare. Quando gli ho detto che poteva lasciare tutto il debito alla figlia, mi ha chiesto la penna.»
La donna si rimbocca la manica. Sul polso ha una lanterna rotta con la fiamma verde. Appena l’esattore la vede, lei ci tira sopra il polsino.
L’esattore ritira il metro.
Esattore: «Conosco quel segno. Con i suoi lumi sugli scogli la vostra signora ha già mandato a fondo tre barche del Registro.»
La donna riapre le forbici.
Figlia: «E voi del Registro venite a riscuotere prima ancora che il mare mi restituisca mio padre. Levi quel metro. Quello che il mare lascia a riva è di chi se lo prende.»
[se devoto & divinita=drusco] L’esattore riconosce al dito di {nome} un anello uguale al suo e si inchina.
[se devoto & divinita=drusco] Esattore: «Le dispiace controllare la misura? Se la signora trattiene un palmo di troppo, ce ne deve uno. Se lo trattengo io, il priore me ne fa restituire dieci.»
[se devoto & divinita=malora] La donna scopre di nuovo il polso e avvicina la fiamma verde a quella di {nome}.
[se devoto & divinita=malora] Figlia: «Una volta tanto la Madre mi manda qualcuno che sa da che parte si tengono le forbici.»
? [colore] [animo legge] Tengo ferma la tela finché l’esattore ha misurato le dodici braccia che gli spettano. -> sp_mercato
  L’esattore taglia la tela e consegna alla donna la ricevuta. Lei gli rende il metro tagliato in quattro.
? [colore] [animo caos] Butto in testa all’esattore il pezzo coi buchi e faccio segno alla donna di scappare col resto. -> sp_mercato
  Quando l’esattore si libera, la donna è già sulla scala. Lui ripiega con cura il pezzo coi buchi.
? [colore] [se devoto & divinita=drusco] «Drusco le concede di pagare in denaro. Quanto ci dà il banco delle vele per la metà buona?» -> sp_mercato
  Al nome di Drusco il velaio si toglie il berretto. Per le sei braccia senza un buco paga quanto basta a saldare il conto. L’esattore barra il debito. Alla donna restano le corde e abbastanza tela per due fiocchi.
? [colore] [se devoto & divinita=malora] [animo caos] «Per Malora!» Taglio i legacci del rotolo dei contratti e rovescio i fogli fra i banchi. -> sp_mercato
  L’esattore si butta in ginocchio a raccogliere i fogli. La donna arrotola la vela e la vende al primo che le offre qualcosa. Con le forbici taglia la firma di suo padre dal contratto caduto ai suoi piedi.
```

#### `sp_arrivo`

*viaggio.txt, riga 12.* Porta a: `sp_tardi`, `sp_banchina`.

```text
== sp_arrivo | luogo: molo
[se funerale=si & !visto.sp_latte & !visto.sp_via & !visto.pg_lume] -> sp_tardi
-> sp_banchina

// Dal santuario: al porto se manca ancora, se no a Brel.
```

---

FINE DEL FILE
