# La campana di Merenvale — tutto il capitolo 1 in un file

Questo file contiene il testo completo del capitolo 1 e ciò che serve per capirlo e correggerlo: regole di scrittura, personaggi, variabili, oggetti, diario, scene, confronti ed epilogo. È aggiornato alla storia in lavorazione, quindi è **più recente** dei file in `avventura/storia/` della versione 0.1.0.

È generato da un programma: le correzioni vanno fatte nei file indicati sotto il titolo di ogni scena, non qui.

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

In tutto 155 fra scene e confronti.

- **1-inizi.txt**: `inizio_sera`, `sera_pellegrino`, `sera_bottoni`, `bottoni_si`, `bottoni_no`, `inizio_fenwald`, `fenwald_maniglia`, `maniglia_si`, `maniglia_no`, `inizio_pizzik`, `borsa_si`, `borsa_no`, `pizzik_buttafuori`, `inizio_kaelos`, `kaelos_ricevuta`, `firma_voce_si`, `firma_voce_no`, `firma_corretta_si`, `firma_corretta_no`, `firma_pagata`
- **1-inizi-nuovi.txt**: `inizio_campana`, `campana_panca`, `campana_pietra`, `campana_oste`, `campana_ore`, `inizio_rete`, `rete_taglio`, `rete_piombi`, `rete_cima`, `rete_fiori`, `inizio_corsia`, `corsia_cena`, `corsia_cucchiaio`, `corsia_campanello`, `corsia_banco`, `inizio_miniera`, `miniera_sacco`, `miniera_fondo`, `miniera_macchia`, `miniera_ponte`, `inizio_tetti`, `tetti_colmo`, `tetti_vicolo`, `tetti_tenda`, `tetti_paga`, `inizio_carico`, `carico_porta`, `carico_segno`, `carico_spugne`, `carico_pegno`, `inizio_commilitone`, `commilitone_dadi`, `commilitone_ora`, `commilitone_brodo`, `commilitone_piazza`
- **1-inizi-fedi.txt**: `inizio_fede_buona`, `fb_bagagli`, `fb_lista`, `fb_farina`, `fb_marea`, `inizio_fede_neutra`, `fn_sgabello`, `fn_lobo`, `fn_sole`, `fn_tela`, `inizio_fede_malvagia`, `fm_parete`, `fm_orlo`, `fm_latte`, `fm_offerta`
- **2-mercato.txt**: `mercato`, `tessa`, `bastiano`, `pere`, `tea_piazza`, `incontro_fenwald`, `incontro_pizzik`, `pizzik_trucco`, `incontro_hilde`, `incontro_sera`, `incontro_renzo`, `incontro_kaelos`
- **3-fontana.txt**: `rintocco`, `fontana`, `fontana_dopo`, `famiglie`, `fontana_persa`, `indizi`, `moneta_si`, `moneta_voto`, `moneta_occhi`, `moneta_no`, `pescatore`, `leggenda`, `polvere_si`, `polvere_no`, `moneta_tenere`
- **4-ospizio.txt**: `ospizio_arrivo`, `letti`, `giusto`, `mina`, `guarigione`, `rito_no`, `brocche`, `brocche_si`, `brocche_orme`, `brocche_no`, `prima_di_tea`, `confronto_tea`, `tea`, `tea_vinta`, `tea_dopo`, `tea_sera`, `brocche_sera`, `scala_sera`, `corridoio`, `confessione`, `confessione_dopo`
- **5-cisterna.txt**: `scala`, `cisterna`, `cisterna_uscita`, `cisterna_persa`, `riva`, `conca`, `conca_fontana`, `conca_tua`, `conca_muro`, `dopo_conca`, `risalita`
- **6-epilogo.txt**: `cinquanta`, `soldi_dopo`, `ultima_sera`, `domani`, `notte`, `brocca_trema`, `livello`, `fine`
- **7-segreto.txt**: `inizio_segreto`, `segreto_banco`, `segreto_indagine_si`, `segreto_indagine_no`, `segreto_bottonaia`, `segreto_chiusura`, `segreto_rifiuto`, `segreto_vicenda`
- **Scene in più, scritte in altri file**: `fe_stoppini`, `ira_appello`, `ira_riparo`, `ira_rito`, `ira_garanti`, `ira_turno`, `ira_cambio`, `ira_prova`, `ira_errore`, `ira_esito`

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

## Le scene

### 1-inizi.txt

#### `inizio_sera` — Due ore a piedi

*1-inizi.txt, riga 5.* **Inizio del ruolo sera.** Porta a: `sera_pellegrino`.

```text
== inizio_sera | luogo: piazza | titolo: Due ore a piedi | memorabile | evento: origine
! monete+6
[se !proprio] Dalla scalinata che scende al porto di Brel si vede tutta la piazza del mercato. È quasi l’alba e per ora, fra i banchi chiusi, c’è un solo pellegrino. {nome}, che custodisce la porta del santuario di Santa Maren, sperava di trovarci una donna.
[se proprio] La scalinata che scende al porto di Brel finisce nella piazza del mercato. È quasi l’alba e fra i banchi chiusi c’è un solo pellegrino, un vecchio seduto sul bordo della fontana.
[se !proprio] Io (tra sé): «Cerco una pellegrina coi guanti neri. Fin qui è facile. Ma come spiego perché la sto cercando?»
[se proprio] Io (tra sé): «Custodisco la porta del santuario di Santa Maren e sto cercando una pellegrina coi guanti neri. Fin qui è facile da spiegare. Ma cosa rispondo se mi chiedono perché la cerco?»

Io (tra sé): «Dieci giorni fa l’ho vista pregare davanti alla reliquia. Mi ricordo che prima di andarsene ha chiesto a Madre Alba quando compiva gli anni. Che strana domanda da fare a una sconosciuta.»
Io (tra sé): «Quella notte è tornata sotto la pioggia. Voleva accendere una candela per sua madre. Madre Alba dormiva e le ho aperto io.»
[se !proprio] Io (tra sé): «Ho giurato di dare riparo a chi viene in pellegrinaggio.»
[se proprio & classe=paladino] [adatta] Io (tra sé): «Ho giurato di proteggere chi bussa alla porta.»
[se proprio & classe=chierico] [adatta] Io (tra sé): «La regola dice di aprire a chi viene ad accendere una candela. La so a memoria.»

Io (tra sé): «Al mattino la teca era vuota. Ho provato la serratura tre volte. Era ancora chiusa a chiave.»
Io (tra sé): «A Madre Alba ho raccontato del furto. Quando stavo per dirle della visita, si è alzata a scaldarmi il latte. Sono dieci sere che mi siedo a bere quel latte in cucina con lei e ancora non gliel’ho detto.»
? [eco] La chiave del santuario la porto al collo, sotto la tunica. -> sera_pellegrino {chiave=collo}
  Io (tra sé): «La chiave mi batte sul petto a ogni gradino.»
? [eco] La chiave è in fondo alla sacca, dentro un calzino. -> sera_pellegrino {chiave=sacca}
? [eco] La chiave la tengo in mano. Non ho ancora deciso dove metterla. -> sera_pellegrino {chiave=mano}
  Io (tra sé): «Mi sono rimasti i denti della chiave sul palmo.»
```

#### `sera_pellegrino` — Sei giorni di cammino

*1-inizi.txt, riga 26.* Si arriva da: `inizio_sera`. Porta a: `sera_bottoni`.

```text
== sera_pellegrino | luogo: piazza | titolo: Sei giorni di cammino
Il vecchio seduto alla fontana sta finendo di fasciarsi un piede. Al rumore di passi alza gli occhi dalla benda e per vedere meglio si tira in piedi, facendo forza con entrambe le mani sul bordo della vasca.
[se !proprio] Pellegrino: «Quel sole cucito lì è di Santa Maren, vero?»
[se proprio & razza!=tiefling] Pellegrino: «La medaglia è di Santa Maren, vero?»
[se proprio & razza=tiefling] Pellegrino: «Oh. Scusi, ho visto prima le corna. Quella è la medaglia di Santa Maren, vero?»
Pellegrino: «Mi sa dire quanta strada rimane? Sono in cammino da sei giorni. Mia moglie Ida ci teneva tanto a toccare la teca, ma con quelle ginocchia… Alla fine mi ha mandato a farlo per tutti e due.»
? [eco] [animo caos] «Due ore. La porta è sempre aperta.» Della teca non dico niente. -> sera_bottoni {pellegrino=taciuto}
  Pellegrino: «Grazie. Mi dia la mano, così la ringrazio come si deve.»
  Io: «Mi scusi, devo andare. Buon cammino.»
? [eco] [animo legge] «La teca è vuota. Dieci giorni fa hanno rubato la reliquia.» -> sera_bottoni {pellegrino=verita}
  Pellegrino: «Ah. Be’, tocco il vetro lo stesso. A Ida avevo promesso di arrivare fin lì.»
? [eco] [animo bene] Mi inginocchio e gli rifaccio la fasciatura. La risposta può aspettare. -> sera_bottoni {pellegrino=fasciato}
  Pellegrino: «Così tiene, sì. L’ultima volta me la sono fatta da me e si è sciolta alla prima salita.»
? [colore] «E se non riuscisse a vedere la reliquia?» -> resta
  Pellegrino: «Sono venuto fin qui per Ida. Almeno una preghiera davanti alla teca la dirò.»
```

#### `sera_bottoni` — La bottonaia

*1-inizi.txt, riga 42.* Si arriva da: `sera_pellegrino`. Porta a: `bottoni_si`, `bottoni_no`, `mercato`.

```text
== sera_bottoni | luogo: piazza | titolo: La bottonaia
Dall’altra parte della fontana la bottonaia è la prima ad aprire il banco. Tira fuori da sotto il telo una scatola di guanti e ne infila uno su una mano di legno. Il pollice si piega all’indietro. Lei lo raddrizza e si guarda intorno per vedere se qualcuno se n’è accorto.
Bottonaia: «Se cerca dei guanti, oggi ho solo quelli di lana. Questi qui li faccio io.»
Io: «Posso dare un’occhiata?»
? [bivio] [prova persuasione 12] «Cerco una donna che portava guanti neri. Di velluto.» -> bottoni_si / bottoni_no
? [bivio] [se privilegio!=gente_banco] [costa 2 monete] Compro sei bottoni per attaccare discorso, poi le chiedo dei guanti. -> bottoni_si
? [bivio] [se privilegio=gente_banco] [costa 1 monete] Tra gente di mercato ci si fa lo sconto. Prendo sei bottoni e le chiedo dei guanti. -> bottoni_si
? [colore] «Chi compra guanti, con questo tempo?» -> resta
  Bottonaia: «Per dirne uno, quello che imbianca i tetti. La calce gli spacca le mani.»
? [colore] «Sto solo dando un’occhiata.» Mi allontano dal banco. -> mercato
  Bottonaia: «Se cambia idea, i guanti di lana ce li ho qui.»
```

#### `bottoni_si` — Velluto

*1-inizi.txt, riga 54.* Si arriva da: `sera_bottoni`. Porta a: `mercato`.

```text
== bottoni_si | luogo: piazza | titolo: Velluto
! guanti=scala
Bottonaia: «Di velluto nero? Una signora con quei guanti mi ha fermata al porto. Sa cosa voleva sapere? Quando compio gli anni. Era tanto che non me lo chiedeva nessuno. Gliel’ho detto senza neanche pensarci.»

Io: «Si ricorda che giorno era?»
Bottonaia: «Dieci giorni fa, all’alba. Aveva due facchini con sé che le portavano una cassa. Ho dovuto spostarmi per farli passare.»
Io: «Da che parte andavano?»
Bottonaia: «Ha presente il magazzino delle reti? Sul retro c’è una porticina. Lei è scesa dietro ai facchini. Ci sono tre rampe di scale per arrivare in fondo. Io mi sono fermata sulla soglia.»
? [colore] «Quelle scale portano a Sottoporto, vero?» -> mercato
  Bottonaia: «Sì, e parli piano, per favore. Uno di quei facchini viene qui tutte le mattine a comprarsi le uova.»
? [eco] «E quando compie gli anni?» -> mercato {compleanno=1}
  Bottonaia: «Il nove di marzo. Perché? L’ha chiesto anche a lei?»
? [colore] Ringrazio e me ne vado prima che le domande le faccia lei. -> mercato
```

#### `bottoni_no` — La bottonaia non risponde

*1-inizi.txt, riga 68.* Si arriva da: `sera_bottoni`. Porta a: `mercato`.

```text
== bottoni_no | luogo: piazza | titolo: La bottonaia non risponde
! guanti=voce
Bottonaia: «Scusi, ma come mai la cerca? Le deve dei soldi o è lei che ha motivo di preoccuparsi?»
Io (tra sé): «Ecco, lo sapevo che me l’avrebbe chiesto.»
La bottonaia aspetta una risposta. Poi si sporge verso il banco accanto e domanda alla donna delle uova se per caso conosce una signora coi guanti neri.
? [colore] Torno indietro. «Nessuna delle due.» -> mercato
  Bottonaia: «Va bene. Mi basta sapere che qui non ci sono debiti di mezzo.»
? [colore] Tiro dritto. -> mercato
  Al banco delle uova le voci si spengono.

// ---------- CHI HA DETTO DOVE TENEVA LA CHIAVE ----------
```

#### `inizio_fenwald` — La porta sbagliata

*1-inizi.txt, riga 79.* **Inizio del ruolo fenwald.** Porta a: `fenwald_maniglia`.

```text
== inizio_fenwald | luogo: piazza | titolo: La porta sbagliata | memorabile | evento: origine
! monete+6
[se !proprio] Quando il carro si ferma nella piazza del mercato di Brel, il sole sta appena spuntando dal mare. {nome} ha fatto il viaggio dalla Torre di Cinderwick per recuperare un libro rubato alla biblioteca. La strada per il porto è rimasta un bel pezzo indietro.
[se proprio] All’alba il carro che viene dalla Torre di Cinderwick si ferma fra i banchi del mercato di Brel. Il carrettiere indica la strada per il porto, un bel pezzo indietro, e riparte prima che qualcuno possa chiedergli un passaggio per il ritorno.
[adatta] Io (tra sé): «Dovevo scendere alla porta della città. C’era un nodo nel legno che sembrava girare, come certe rune della Torre. Ho sporto la testa per vedere meglio. Dovevo sporgere un piede.»
Io (tra sé): «Alla Torre mi hanno chiesto perché vengo a cercare proprio a Brel il Tomo delle Maree che ci hanno rubato. Basta leggere il capitolo sulla città sprofondata qui al largo. Ci sono le istruzioni per riportarla a galla.»

Io (tra sé): «A dire il vero, se mi chiedessero come faccio a sapere che cosa c’è scritto in quel capitolo, sarei in imbarazzo.»
[se !proprio] Io (tra sé): «Da bibliotecario ho scritto di mio pugno il divieto di aprire il Tomo. Poi una sera l’ho aperto. Mi costa ancora dirlo.»
[se proprio] Io (tra sé): «Una notte, quando insegnavo alla Torre, ho aperto il Tomo. Il regolamento diceva fin dove potevo leggere. Ho letto fino alla fine del capitolo. Mi costa ancora dirlo.»

[se !proprio] Io (tra sé): «Una runa tiene chiuso lo scaffale del Tomo. In trent’anni alla Torre ho detto solo alla mia allieva migliore dove nascondevo la chiave incisa per aprirlo. Teneva sempre un vaso di menta sul tavolo dove studiava.»
[se proprio] Io (tra sé): «Alla Torre insegnavo a leggere le rune. Per aprire lo scaffale protetto dalla runa serve una chiave incisa. Solo alla mia allieva migliore ho detto dove la nascondevo. Teneva sempre un vaso di menta sul tavolo dove studiava.»
Io (tra sé): «La runa era intatta. Insieme al Tomo è sparito anche il suo vaso. Vorrei chiederle se è stata lei a prendere il libro. Ho cominciato tre volte la lettera che dovrei farle arrivare. Ce l’ho ancora in tasca.»
? [eco] Tengo la lettera in tasca finché non ho qualcosa di concreto da scrivere. -> fenwald_maniglia {lettera=tasca}
? [eco] Aggiungo una riga: «Come sta la menta?» -> fenwald_maniglia {lettera=menta}
  [adatta] Io (tra sé): «Messa così, sembra un’accusa. Ormai l’ho scritta. Aspetto che l’inchiostro asciughi.»
? [eco] Strappo la lettera. Non voglio accusarla senza prove. -> fenwald_maniglia {lettera=strappata}
  I pezzi della lettera tornano in tasca.
? [colore] Rileggo i tre inizi. -> resta
  Io (tra sé): «“Gentile allieva.” Poi “Cara collega.” Alla terza ho scritto solo il nome. Ho premuto tanto che la penna ha bucato il foglio.»
```

#### `fenwald_maniglia` — Quattordici secondi

*1-inizi.txt, riga 101.* Si arriva da: `inizio_fenwald`. Porta a: `maniglia_si`, `maniglia_no`, `mercato`.

```text
== fenwald_maniglia | luogo: piazza | titolo: Quattordici secondi
Sul fianco del magazzino delle reti, lungo la strada che riporta al porto, c’è una porta con una maniglia di bronzo. A intervalli regolari la placchetta intorno alla serratura si mette a ronzare.
Io (tra sé): «Meno male che ho fatto una sosta qui. Con tutto il chiasso dei carri, per poco non mi sfuggiva.»
Io (tra sé): «La maniglia vibra sotto le dita. Alla Torre certi incantesimi fanno lo stesso ronzio e attirano il metallo. Chissà se anche qui… Be’, questo posso verificarlo.»
? [bivio] [prova arcano 12] Appendo il mio anello a un filo e lo tengo accanto alla maniglia. Voglio vedere se qualcosa lo attira. -> maniglia_si / maniglia_no
? [bivio] [se privilegio=campanaro] [prova percezione 12] Appendo il mio anello a un filo e lo avvicino alla maniglia. Se batte sul bronzo, ascolto la nota come facevo con le campane. -> maniglia_si / maniglia_no
? [bivio] [costa 2 monete] Compro un piombo da lenza. Lo appendo a un filo accanto alla maniglia per vedere da che parte si sposta. -> maniglia_si
? [eco] Appoggio l’orecchio alla maniglia per sentire cosa c’è dall’altra parte. -> mercato {ronzio=orecchio}
  Un facchino si ferma accanto alla porta e chiede se va tutto bene.
  Io: «Sto bene, grazie. Dall’altra parte sento delle voci, ma dalla maniglia non distinguo le parole.»
? [colore] Annoto il ronzio, l’ora e il tempo. -> resta
  Io (tra sé): «Il ronzio è debole. Sono quasi le nove e il tempo è bello, se può avere qualche importanza.»
  Io (tra sé): «Ah, la matita ce l’avevo già in mano.»
```

#### `maniglia_si` — Due dita verso il mare

*1-inizi.txt, riga 115.* Si arriva da: `fenwald_maniglia`. Porta a: `mercato`.

```text
== maniglia_si | luogo: piazza | titolo: Due dita verso il mare
! ronzio=mare
Io (tra sé): «Il peso si sposta di due dita verso il mare. Resta lì per quattordici secondi, torna al centro e poi si sposta di nuovo. Anche stavolta conto quattordici secondi.»
Io (tra sé): «Con certi incantesimi della Torre succedeva lo stesso quando qualcuno posava una mano dall’altra parte della porta.»
? [colore] Lo scrivo. Poi cancello «qualcuno» e scrivo «qualcosa». -> mercato
? [colore] Rifaccio la misura altre tre volte. -> mercato
  Io (tra sé): «Ho rifatto la misura tre volte: sempre due dita. Nel frattempo hanno aperto i banchi.»
  Un cane si accuccia sopra le scarpe.
  Io: «Scusi, signor cane. Mi servono i piedi.»
```

#### `maniglia_no` — Una moneta a bicchiere

*1-inizi.txt, riga 125.* Si arriva da: `fenwald_maniglia`. Porta a: `mercato`.

```text
== maniglia_no | luogo: piazza | titolo: Una moneta a bicchiere
! ronzio=rotto
Il filo si tende di colpo e si spezza. L’anello schizza verso il banco di Bastiano, l’oste, e finisce dentro un bicchiere con tanta forza da mandarlo in pezzi.
Bastiano: «Il bicchiere costa una moneta. Se vuole spiegarmi com’è successo, aspetti che spazzi i cocci.»
? [colore] [animo legge] [costa 1 monete] Pago il bicchiere. -> mercato
  Bastiano: «Grazie. La prossima volta faccia l’esperimento un po’ più in là.»
? [eco] [animo legge] [costa 2 monete] Pago per due. «Dunque. Lei sa che cos’è una risonanza?» -> mercato {ronzio=lezione, monete+1}
  Bastiano: «Tenga, le ridò una moneta. Quando ha fatto la prima pausa credevo che avesse finito.»
? [colore] Riprendo l’anello e mi scuso con i bicchieri superstiti. -> mercato
  Bastiano: «Guardi che il banco è mio. Da lei mi aspettavo almeno delle scuse.»

// ---------- CHI HA UN DEBITO ----------
```

#### `inizio_pizzik` — Duecento monete

*1-inizi.txt, riga 137.* **Inizio del ruolo pizzik.** Porta a: `pizzik_buttafuori`, `borsa_si`, `borsa_no`.

```text
== inizio_pizzik | luogo: piazza | titolo: Duecento monete | memorabile | evento: origine
! monete+3
[se classe=guerriero] ! entra hilde
[se !proprio] All’alba, al mercato di Brel, i primi a mettere mano alla borsa sono i marinai che scendono dalle navi per fare colazione. {nome} cerca fra la folla una persona che preferirebbe evitare. Oggi la gilda di Sottoporto, che presta denaro al porto, rivuole i suoi soldi.
[se proprio] Al mercato di Brel i primi a pagare in contanti sono i marinai che sbarcano all’alba e si fermano a fare colazione. Tra i banchi si aggira già il buttafuori della gilda di Sottoporto. A quest’ora di solito cerca chi ha un debito da saldare.
[se classe!=guerriero]{
[adatta] Io (tra sé): «Le tasche spalancate le lascio stare. C’è chi ci mette una trappola per topi per prendere chi ci allunga le dita.»

[se !proprio] Io (tra sé): «Alla gilda di Sottoporto dovevo cinquanta monete d’oro. Con due scommesse dovevo rifarmi, invece adesso ne vogliono duecento. Io ne ho tre. Il loro buttafuori sa dove trovarmi.»
[se proprio] Io (tra sé): «Alla gilda di Sottoporto dovevo cinquanta monete d’oro. Con due scommesse dovevo rifarmi, invece adesso ne vogliono duecento. Io non arrivo a dieci. Il loro buttafuori sa dove trovarmi.»

Un uomo dalle spalle larghe si china a esaminare la merce. Ha una cicatrice sul sopracciglio e una borsa alla cintura fissata con un laccio solo.
Io (tra sé): «Quattro secondi per sciogliere il nodo. Ecco fatto. Vediamo quanto mi manca per arrivare a duecento.»
Io (tra sé): «Dal peso mi aspettavo di più. Due monete, una fibbia d’ottone con una tacca e undici conti d’osteria da pagare. Li ha anche piegati in ordine di data.»
}
[se classe=guerriero]{
Io (tra sé): «Il mulo zoppicava. Così da Valdoro a Brel ho portato il forziere in spalla per tre giorni. La nana ha parlato quasi per tutta la strada.»
[adatta] Io (tra sé): «La spada è ancora pulita. Nessuno ha provato a derubarci.»

Io (tra sé): «Alla gilda di Sottoporto dovevo cinquanta monete d’oro. Nel retro di una pescheria ho scommesso su di me. Al quarto scambio l’altro ha detto “scusa”. Dopo, buio.»
Io (tra sé): «Ora la gilda ne vuole duecento e io non arrivo a dieci. Il loro buttafuori sa dove trovarmi.»

Hilde Brunagor, fondatrice dell’ospizio del porto, apre il forziere sul bordo della fontana.
[se presente.hilde] Hilde: «Undici monete e una poesia per l’ospizio del porto. Di queste, due sono per te. È la paga che avevamo detto.»
}
? [eco] [animo legge] [se classe!=guerriero] Gliela riporto. «L’hai persa.» -> pizzik_buttafuori {borsa=resa, fiducia_renzo+1}
  Renzo: «Aspetta. L’avevo legata alla cintura.»
  Io: «Sarà che le cinghie si sciolgono, ogni tanto.»
? [bivio] [animo legge] [se classe!=guerriero] [prova rapidita 13] Gli rimetto la borsa alla cintura, conti compresi. -> borsa_si / borsa_no
? [eco] [animo caos, male] [se classe!=guerriero] Tengo le due monete e gli riattacco alla cintura la borsa con tutto il resto. -> pizzik_buttafuori {borsa=vuota, monete+2}
  [adatta] Io (tra sé): «Mi viene già da fischiare. Mi hanno preso due volte proprio per questo.»
? [colore] [se classe!=guerriero] Leggo i conti. -> resta
  Io (tra sé): «Tre stufati, vino e una sedia. Firma sempre “R. Calvani, capitano”. Nell’ultimo conto ha cancellato “capitano” con la stessa penna.»
? [eco] [se classe=guerriero] Accetto le due monete che avevamo pattuito. -> pizzik_buttafuori {paga=presa, monete+2}
  [se presente.hilde] Hilde: «Bene. La paga l’avevamo decisa a Valdoro e mi fa piacere che tu la prenda.»
? [eco] [animo bene] [se classe=guerriero] «Le tenga per le coperte.» -> pizzik_buttafuori {paga=lasciata, fiducia_hilde+1}
  [se presente.hilde] Hilde: «Allora vieni a mangiare all’ospizio. Ti metto da parte una scodella.»
? [eco] [animo bene] [se classe=guerriero] Ne prendo una. L’altra gliela rimetto nel forziere quando si volta. -> pizzik_buttafuori {paga=meta, monete+1}
  [se presente.hilde] Hilde: «Ho sentito la moneta. Se qualcuno chiede, non ho sentito niente.»
? [colore] [se classe=guerriero] «Tutto qui, da tutta Valdoro?» -> resta
  [se presente.hilde] Hilde: «Poca roba, sì. Però il forziere è di buon legno, quello lo teniamo.»
```

#### `borsa_si` — Lavoro pulito

*1-inizi.txt, riga 179.* Si arriva da: `inizio_pizzik`. Porta a: `pizzik_buttafuori`.

```text
== borsa_si | luogo: piazza | titolo: Lavoro pulito
! borsa=rimessa
L’uomo con la cicatrice si tasta il fianco. Apre la borsa e conta.
[se razza=goblin | razza=gnomo | razza=halfling | razza=nano] Io (tra sé): «L’uomo con la cicatrice guarda in faccia quelli alti come lui. Da quaggiù gli vedo appena la cintura.»
[se razza!=goblin & razza!=gnomo & razza!=halfling & razza!=nano] Io (tra sé): «Mi ha guardato senza riconoscermi. Ora fissa un ragazzino con le mani in tasca, che già giura di non aver fatto niente.»
? [colore] Mi godo la scena da sotto il banco delle rape. -> pizzik_buttafuori
  Io (tra sé): «Quasi un minuto qua sotto. A chi lo racconto, alle rape?»
? [eco] Gli dico che gli ho rimesso la borsa alla cintura. Voglio vedere che faccia fa. -> pizzik_buttafuori {borsa=vantata, fiducia_renzo+1}
  Renzo: «La borsa l’hai presa tu. Hai letto i conti? Ti ha preso il rimorso?»
  Io: «Ho letto i conti. Poi ho deciso di riportartela.»
```

#### `borsa_no` — Renzo ti scopre

*1-inizi.txt, riga 190.* Si arriva da: `inizio_pizzik`. Porta a: `pizzik_buttafuori`.

```text
== borsa_no | luogo: piazza | titolo: Renzo ti scopre
! borsa=scoperta, fiducia_renzo-1
La borsa è quasi al suo posto quando l’uomo con la cicatrice, Renzo, si volta e stringe una mano intorno al polso che regge il laccio.
Renzo: «Prima me la sfili dalla cintura e adesso me la riporti?»
? [colore] «Era leggera. Tieni, te la ridò.» -> pizzik_buttafuori
  Renzo: «Fatti gli affari tuoi. E stai lontano dalla mia cintura.»
? [colore] «Te la lascio qui.» -> pizzik_buttafuori
  Renzo apre la mano un dito alla volta.
? [eco] [costa 1 monete] Ci metto dentro una moneta delle mie. -> pizzik_buttafuori {borsa=aggiunta, fiducia_renzo+2}
  Renzo: «E questa?»
  Io: «Una moneta perché lasci il polso. Ci stai?»
```

#### `pizzik_buttafuori` — Spugne

*1-inizi.txt, riga 202.* Si arriva da: `inizio_pizzik`, `borsa_no`, `borsa_si`. Porta a: `mercato`.

```text
== pizzik_buttafuori | luogo: piazza | titolo: Spugne
Dietro il magazzino delle reti, la gilda di Sottoporto tiene un uomo di guardia a una porticina. Per dare l’impressione che sia lì a vendere spugne, il buttafuori ne ha messe in mostra tre.
Buttafuori: «Ti salutano, giù.»
Io (tra sé): «Sono quattro anni che tiene lì quelle spugne senza venderne neanche una. Da quando, poi, tutto questo riguardo?»
? [eco] [animo legge] «Di’ giù che pago. Tutto, con gli interessi.» -> mercato {gilda=promessa}
  Buttafuori: «Glielo riferisco. Poi vorranno sapere quando.»
? [eco] [animo caos] «Di’ giù che sto preparando un colpo che racconteranno per anni.» -> mercato {gilda=vanto}
  Buttafuori: «Quelli si ricordano ancora il colpo dell’anno scorso. Se vuoi, gli dico che questa volta ti servono un paio di giorni.»
? [eco] [costa 1 monete] «Quanto viene una spugna?» -> mercato {gilda=spugna}
  Il buttafuori aspetta di vedere la moneta. Incarta la spugna e lega il pacchetto con un fiocco.
? [colore] «Che aria tira?» -> resta
  Buttafuori: «Male. Dieci giorni fa è passata di qui una cassa che ronzava. Da allora basta alzare la voce e si girano tutti.»

// ---------- L’ULTIMA FIRMA ----------
```

#### `inizio_kaelos` — L’ultima firma

*1-inizi.txt, riga 216.* **Inizio del ruolo kaelos.** Porta a: `kaelos_ricevuta`.

```text
== inizio_kaelos | luogo: piazza | titolo: L’ultima firma | memorabile | evento: origine
! monete+6
La carovana entra a Brel all’alba e si ferma nella piazza del mercato. Per {nome}, che ha garantito la consegna del carico, il viaggio finisce qui. Mentre i mercanti scaricano le casse davanti alla fontana, c’è tempo per ascoltare l’acqua senza che nessuno faccia domande.
Io (tra sé): «Di solito a quest’ora so già per chi lavorerò domani. Stavolta prima di firmare un altro contratto vorrei liberarmi di quello che ho col Creditore.»
Io (tra sé): «Lungo la strada mi bastava chinarmi su un pozzo per sentirlo parlare. Dal tono della voce capivo se la scadenza del patto era vicina.»

Io (tra sé): «Sono dieci giorni che provo a ogni sosta e non mi risponde più.»
Io (tra sé): «Deve pur esserci qualcuno a Brel che sa come si scioglie un patto prima della scadenza. Intanto proviamo anche qui.»
Sul bordo della fontana, sotto il palmo della mano destra, la pietra è fredda. Dall’acqua non arriva una voce.
Un mercante si stacca dal carro con un foglio piegato e una penna.
Mercante: «Mi serve la sua firma sulla quietanza prima che tolgano il dazio del mattino.»
? [colore] Guardo ancora un attimo l’acqua della fontana. -> resta
  Io (tra sé): «È acqua ferma. Sotto si vede solo una moneta vecchia e un po’ di ghiaia.»
? [colore] «Vengo subito.» Raccolgo la custodia delle mappe e vado al carro. -> kaelos_ricevuta
  Io (tra sé): «Dieci giorni di silenzio. Meglio chiudere almeno le carte che capisco.»
```

#### `kaelos_ricevuta` — La riga in fondo

*1-inizi.txt, riga 232.* Si arriva da: `inizio_kaelos`. Porta a: `firma_voce_si`, `firma_voce_no`, `firma_corretta_si`, `firma_corretta_no`, `firma_pagata`.

```text
== kaelos_ricevuta | luogo: piazza | titolo: La riga in fondo
Sul coperchio della quarta cassa c’è una tavola spaccata di traverso. Accanto, un ragazzo raccoglie una cinghia fradicia.
Mercante: «Tutto scaricato, tutto intero tranne quella lì. L’ho segnata sotto. Una firma e siamo pari.»
Io (tra sé): «Prima di firmare leggo sempre le righe scritte in piccolo. Ce n’è una fin quasi sul bordo del foglio.»
Io: «Qui dice due monete scalate dalla paga del ragazzo.»
Mercante: «Con la tavola rotta il compratore mi paga meno il sale. E quelle due monete chi me le ridà?»
Garzone: «Io l’ho detto il primo giorno che il telone perdeva. Era già crepata nel cortile.»
Mercante: «Stai zitto e lega la cinghia. Non eri tu a rispondere del carico.»
Io (tra sé): «Mi si scalda appena il palmo sinistro, proprio mentre il ragazzo guarda dritto il padrone.»
Io (tra sé): «Adesso non mi serve questo.»
? [bivio] [animo bene] [prova persuasione 12] Leggo la riga ad alta voce, abbastanza perché la sentano i banchi vicini. -> firma_voce_si / firma_voce_no
? [colpa legge grave] [bivio] [animo caos, bene] [prova inganno 13] «Mi presti la penna.» Mentre firmo, sostituisco «garzone» con «vettore». -> firma_corretta_si / firma_corretta_no {ira_fatto=quietanza}
? [bivio] [animo bene] [costa 2 monete] Firmo il foglio com’è e poso due monete sulla cassa. -> firma_pagata
? [colore] «Lei quanto ci rimette su una cassa di sale?» -> resta
  Mercante: «Un carro pieno di tasse, ecco cosa ci rimetto. E se resto qui a fare conti col garante, ci rimetto anche il banco.»
  Garzone: «Mi paghi le due monete che mancano, mastro. Io a casa ci devo arrivare.»
```

#### `firma_voce_si` — Davanti a tutti

*1-inizi.txt, riga 249.* Si arriva da: `kaelos_ricevuta`. Porta a: `mercato`.

```text
== firma_voce_si | luogo: piazza | titolo: Davanti a tutti
! firma=voce
Io: «“Danni da viaggio alla quarta cassa: due monete trattenute al garzone.” È corretto?»
Un pescatore smette di sistemare la cesta. Anche la bottonaia alza la testa.
Mercante: «Abbassi la voce, per piacere. Qui ci sono compratori.»
Io: «Sto leggendo ciò che mi chiede di garantire. Data: due giorni fa. Pioggia dal mattino. Telone bucato segnalato alla partenza.»
Mercante: «Me la sta facendo pagare cara.»
Il mercante tira un tratto secco sulla riga, spinge due monete verso il ragazzo e ripiega il foglio in tasca.
Mercante: «Ecco. Contenta tutta la piazza. La prossima volta cerchi un altro carro.»
Garzone: «Io il conto lo so fare da me, ma grazie. Se ripasso da Brel, le porto una cinghia nuova per la custodia.»
Io (tra sé): «Il palmo brucia ancora un poco. Lo chiudo sulla cinghia della custodia.»
Io: «Non serve. Buona strada.»
? [colore] Aspetto che il mercante si allontani, poi entro tra i banchi. -> mercato
  Io (tra sé): «Il ragazzo ha riavuto le sue due monete. Adesso vorrei capire perché mi brucia ancora la mano.»
```

#### `firma_voce_no` — La clausola del garante

*1-inizi.txt, riga 264.* Si arriva da: `kaelos_ricevuta`. Porta a: `firma_pagata`, `mercato`.

```text
== firma_voce_no | luogo: piazza | titolo: La clausola del garante
Mercante: «Bene. Già che legge forte, legga anche la riga sopra. “In mancanza di copertura, il garante risponde del danno.”»
Dai banchi nessuno si volta a guardare. Un uomo sposta due casse di mele più in là e basta.
Mercante: «O paga il ragazzo, o paga lei. Scelga prima che tolga il carro.»
Io (tra sé): «Ha ragione sulla forma. Ho corso troppo senza rileggere il secondo capoverso.»
Io (tra sé): «Quando mi prendono in fallo mi vengono in mente le date esatte.»
Io: «Secondo capoverso, riga nove: risponde il garante salvo vizio di partenza. La cassa era segnata alla porta di levante, il giorno della partenza, prima dell’alba.»
Mercante: «Allora lo racconti a un giudice. Se oggi non mi dà due monete, domani lo sanno tutti che la sua firma non vale niente.»
? [bivio] [animo bene] [costa 2 monete] «Tenga. Chiudiamo la quietanza adesso.» -> firma_pagata
? [eco] [animo legge] «Non pago io e non paga lui. Se vuole, metto a verbale giorno e ora.» -> mercato {firma=voce}
  Mercante: «Si tenga il suo verbale. All’osteria dirò che lei cambia idea dopo la partenza.»
  Il mercante sfila le due monete dalla cassa del ragazzo e sale sul carro. Il ragazzo resta a terra con le mani vuote.
  Io: «Mi dia il suo nome. Alla scadenza gliele porto io.»
  Garzone: «Non so dove sarà lei fra un mese. Comunque, grazie del tentativo.»
```

#### `firma_corretta_si` — Due parole in più

*1-inizi.txt, riga 279.* Si arriva da: `kaelos_ricevuta`. Porta a: `mercato`.

```text
== firma_corretta_si | luogo: piazza | titolo: Due parole in più
! firma=corretta
Io: «Mi manca il sigillo sul retro. Regga un attimo la ceralacca?»
Il mercante si volta a prendere il bastoncino di ceralacca dal carro.
Io (tra sé): «Basta una riga di penna su “garzone”. Adesso scrivo “vettore” con lo stesso inchiostro. Il danno lo pagherà chi ha trasportato la cassa.»
Sotto la correzione resta l’impronta del sigillo di bronzo. Pochi granelli di sabbia asciugano l’inchiostro fresco.
Io: «Ecco. Quietanza chiusa, in fede.»
Mercante: «Bene. Almeno uno che non fa teatro.»
Il mercante infila il foglio nella cintura senza rileggere.
Mercante: «Tu, prendi la paga e sparisci.»
Garzone: «Mi ha dato tutto? Due e quattro, sei?»
Io: «Sì. Conti bene prima di andare.»
Io (tra sé): «Quando il mercante riaprirà la quietanza si accorgerà della correzione. Non oggi.»
? [colore] Raccolgo la balestra e vado verso il mercato. -> mercato
  Io (tra sé): «Il ragazzo ha la paga intera. Il resto lo vedremo.»
```

#### `firma_corretta_no` — Inchiostro fresco

*1-inizi.txt, riga 295.* Si arriva da: `kaelos_ricevuta`. Porta a: `firma_pagata`, `mercato`.

```text
== firma_corretta_no | luogo: piazza | titolo: Inchiostro fresco
Mercante: «Fermi la mano. Quello che ha scritto è ancora lucido.»
Il mercante prende il foglio dall’angolo e lo inclina contro la luce.
Mercante: «“Vettore”? Ma questa è una truffa!»
Io (tra sé): «Mi si asciuga la bocca. Devo stare sui fatti.»
Io: «È una rettifica. La quarta cassa imbarcava acqua già alla porta di levante, prima dell’alba. Lei l’ha vista prima del peso.»
Mercante: «Non mi interessa chi ha visto cosa. O mi lascia il foglio pulito e due monete sue, o faccio girare voce da Bastiano che lei falsifica le bolle.»
Garzone: «Mastro, non serve. Mi tolga pure le due monete dalla settimana, basta che finisca qui.»
Io (tra sé): «Il ragazzo rinuncia alla paga per tirarmi fuori dai guai. Per la seconda volta mi si scalda il palmo.»
? [bivio] [animo bene] [costa 2 monete] «Ecco due monete. Scriva saldo chiuso e basta.» -> firma_pagata
? [eco] «Tenga pure il foglio così. Da Bastiano ci vado io, prima di lei.» -> mercato {firma=corretta}
  Mercante: «Faccia pure. Voglio vedere chi le affida il prossimo carico.»
  Il ragazzo raccoglie la cinghia e si avvia in silenzio verso il porto.
```

#### `firma_pagata` — Saldo chiuso

*1-inizi.txt, riga 309.* Si arriva da: `kaelos_ricevuta`, `firma_corretta_no`, `firma_voce_no`. Porta a: `mercato`.

```text
== firma_pagata | luogo: piazza | titolo: Saldo chiuso
! firma=pagata
Accanto alla firma, sul legno asciutto della cassa, ci sono le due monete che il mercante ha chiesto.
Il mercante batte una moneta sull’anello, poi raccoglie entrambe e piega il foglio.
Mercante: «Garante serio. Ce ne fossero.»
Il carro si muove. Il ragazzo non sale subito.
Garzone: «Non le dovevo niente. Perché ha pagato lei?»
Io: «Perché se firmavo così, quei soldi li toglievano a lei. Col mercante siamo pari.»
Garzone: «A me non piace avere debiti con chi non conosco.»
Io (tra sé): «Il palmo sinistro si scalda di colpo. Chiudo la mano.»
Io: «Non è un debito. In fede, buona strada.»
? [colore] Lascio il ragazzo alla fontana e vado verso i banchi del mercato. -> mercato
  Io (tra sé): «Quattro monete in tasca, dieci giorni senza risposta. Almeno questo conto è finito.»
```

### 1-inizi-nuovi.txt

#### `inizio_campana` — Prima dell’alba

*1-inizi-nuovi.txt, riga 1.* **Inizio del ruolo campana.** Porta a: `campana_panca`.

```text
== inizio_campana | luogo: piazza_alba | titolo: Prima dell’alba | memorabile | evento: origine
! monete+6
Un rintocco fa vibrare i vetri dell’osteria del mercato di Brel. Fuori è ancora buio. Bastiano, l’oste, sta impilando le panche per portarle in piazza. L’unico tavolo che ha lasciato al suo posto è quello dove {nome} ha passato la notte, con la testa appoggiata sulle braccia.
Io: «Che ora è?»
Bastiano: «Le cinque le battono fra poco. Le avevo detto che su quel tavolo ci si dorme bene.»
Io: «Allora che campana ho sentito?»
Bastiano posa la panca. Per un po’ si sente solo il crepitio della legna in cucina. Poi la campana piccola batte le cinque e quella grande ripete i colpi un momento dopo, più piano.

Io: «Ce n’è un’altra, più bassa di queste due. Dove la tenete?»
Bastiano: «A Brel ne abbiamo due. E ci fanno già pagare abbastanza per quelle.»
[adatta] Io (tra sé): «Mi succede ancora di svegliarmi con la paura di aver fatto tardi al lavoro.»
Io: «Mi fa uscire? Vorrei sentirla da fuori.»
Bastiano: «Aspetti, {nome}, mi regga la porta che passo anch’io.»
? [colore] Tengo la porta col piede e prendo un capo della panca. -> campana_panca
? [colore] «Chi suona a quest’ora?» -> resta
  Bastiano: «Il sostituto di Giusto. Fa piano con la grossa perché sua moglie dorme ancora.»
```

#### `campana_panca` — Le gambe della panca

*1-inizi-nuovi.txt, riga 18.* Si arriva da: `inizio_campana`. Porta a: `campana_pietra`, `campana_oste`.

```text
== campana_panca | luogo: piazza_alba | titolo: Le gambe della panca
Davanti al banco dell’oste la panca dondola. Bastiano si china a cercare una zeppa e proprio allora risuona la nota di prima, così vicina che sembra venire da sotto il sedile.
Bastiano: «Che c’è? Le ho pestato un piede?»
Io: «L’ha sentita adesso?»
Bastiano: «Ho sentito battere la panca. Provi a tenerla ferma.»
? [bivio] [prova percezione 11] Appoggio l’orecchio al legno e sollevo una gamba alla volta. -> campana_pietra / campana_oste
? [bivio] [prova indagare 12] Guardo se la polvere fra le pietre si muove quando risuona la nota. -> campana_pietra / campana_oste
```

#### `campana_pietra` — La lastra

*1-inizi-nuovi.txt, riga 26.* Si arriva da: `campana_panca`. Porta a: `campana_ore`.

```text
== campana_pietra | luogo: piazza_alba | titolo: La lastra
Io: «Bastiano, guardi. Alzo la panca da questa parte e il rumore sparisce. La rimetto giù… eccolo di nuovo. Mi vibrano perfino i denti.»
Io: «Si sieda qui. Tenga i piedi su questa lastra.»
Bastiano si siede. Dopo un poco solleva tutti e due i piedi insieme.
Bastiano: «Oh. E io che volevo farci mettere un tavolo.»
Bastiano trascina la panca sulla lastra accanto. Prima di sedersi di nuovo prova a picchiare i tacchi sul selciato.
Io: «Qui non si sente più. Eppure ci siamo spostati di un passo appena.»
-> campana_ore
```

#### `campana_oste` — La zeppa

*1-inizi-nuovi.txt, riga 35.* Si arriva da: `campana_panca`. Porta a: `campana_ore`.

```text
== campana_oste | luogo: piazza_alba | titolo: La zeppa
Appena {nome} accosta l’orecchio al legno, Bastiano dà un colpo di martello sulla zeppa. Il colpo rimbomba da un capo all’altro della panca.
Io: «Aspetti un momento prima di dare l’altro.»
Bastiano: «Ho finito. Guardi che se ha bisogno di dormire il tavolo è ancora libero.»
Bastiano torna dalla cucina con un panno bagnato nell’acqua fresca. Quando finalmente il fischio all’orecchio si attenua, in piazza stanno già aprendo i banchi.
Io: «Grazie, va già meglio.»
Io: «Mi crede almeno un po’?»
Bastiano: «Non dico che abbia ragione, ma nemmeno che se lo sia immaginato.»
-> campana_ore
```

#### `campana_ore` — Il cambio

*1-inizi-nuovi.txt, riga 45.* Si arriva da: `campana_oste`, `campana_pietra`. Porta a: `mercato`.

```text
== campana_ore | luogo: banco_oste | titolo: Il cambio
Bastiano: «Giusto mi ha chiesto la stessa cosa martedì. Voleva sapere se ci credevo, a una campana che sentiva solo lui. Poi gli è salita la febbre.»
Io: «Dov’è adesso?»
Bastiano: «All’ospizio. Alle dieci il suo sostituto scende in piazza a mangiare. Se gli lascia detto qualcosa glielo porta.»
[adatta] Io (tra sé): «Una volta mi hanno dato la colpa di un turno andato male. Mi ricordo ancora chi si è fatto avanti per me.»
Io (tra sé): «Resto fino alle dieci. Voglio sapere se dal campanile si sente anche mentre suonano le ore.»
? [eco] «Dica pure in giro che la sento anch’io. Se ridono, mi trovano qui.» -> mercato {intento=testimone}
  Bastiano: «Comincio da mia moglie. Ha già riso di me martedì.»
? [eco] «Vorrei parlarne prima con Giusto. Mi indichi il sostituto quando arriva.» -> mercato {intento=riserbo}
  Bastiano: «Le porto due scodelle insieme. Così vi lasciano mangiare in pace.»
```

#### `inizio_rete` — La pesca di stamattina

*1-inizi-nuovi.txt, riga 56.* **Inizio del ruolo rete.** Porta a: `rete_taglio`.

```text
== inizio_rete | luogo: piazza_alba | titolo: La pesca di stamattina | memorabile | evento: origine
! monete+6
All’alba, al molo di Brel, la rete che {nome} ha preso in prestito per la notte pesa tanto che per tirarla su bisogna puntare i piedi contro la bitta. Il vecchio pescatore che l’ha prestata sposta il cesto a ogni strattone per non perdere nemmeno un pesce.
Pescatore: «Piano, {nome}. Se è grosso come sembra ci mangiamo anche domani.»
La rete si apre e nel cesto cade uno sgabello da cucina con le gambe all’aria. Fra le traverse è incastrato un lungo coltello da rete.
Pescatore: «Per mangiare abbiamo da sederci. Il resto lo prendiamo domani.»

Io: «Questo sgabello lo conosco. Ieri sera lo usavo mentre aggiustavo la rete che mi ha prestato. L’avevo lasciato sotto la tettoia, accanto alla rete.»
Pescatore: «E il coltello?»
Io: «Quello l’ho restituito a lei.»
Il vecchio si tocca la cintura e tira fuori il suo, col manico di osso. Quello fra le traverse ha il manico avvolto in una fettuccia a fiori.
[adatta] Io (tra sé): «Mi hanno insegnato a rendere le cose in prestito un po’ meglio di come le ho avute.»
? [colore] Distendo la rete sul molo per controllare il lavoro di ieri. -> rete_taglio
? [colore] «Lo sgabello di chi era?» -> resta
  Pescatore: «Mio. Vede la gamba corta? L’ho segata io. Dovevo solo pareggiarla alle altre tre.»
```

#### `rete_taglio` — Il filo nuovo

*1-inizi-nuovi.txt, riga 72.* Si arriva da: `inizio_rete`. Porta a: `rete_piombi`, `rete_cima`.

```text
== rete_taglio | luogo: piazza_alba | titolo: Il filo nuovo
Il rammendo tiene. Due spanne più in là qualcuno ha tagliato la rete. L’ultima maglia è ancora impigliata sulla punta del coltello. Il bordo della rete comincia a scivolare fra le assi.
Pescatore: «Se perde anche i piombi, stasera a casa mi tocca spiegare a mia moglie perché presto ancora la roba.»
? [bivio] [prova atletica 11] Punto i piedi sulla bitta e sollevo tutto insieme. -> rete_piombi / rete_cima
? [bivio] [prova sopravvivenza 12] Passo la cima nella maglia intera per tirare su il peso dal centro. -> rete_piombi / rete_cima
```

#### `rete_piombi` — Tutti e dodici

*1-inizi-nuovi.txt, riga 78.* Si arriva da: `rete_taglio`. Porta a: `rete_fiori`.

```text
== rete_piombi | luogo: piazza_alba | titolo: Tutti e dodici
Sul molo, in mezzo a una manciata di gamberetti, rotolano i piombi della rete. Il vecchio li conta due volte, poi raccoglie i gamberetti e li porge a {nome}.
Pescatore: «Tutti e dodici. Questi se li tenga per l’esca.»
Il vecchio tira fuori un pezzo di carta per avvolgere la lama.
Io: «Tenga lei l’esca. Io porto il coltello alla bottonaia. Magari riconosce il nastro.»
-> rete_fiori
```

#### `rete_cima` — Il pezzo che manca

*1-inizi-nuovi.txt, riga 85.* Si arriva da: `rete_taglio`. Porta a: `rete_fiori`.

```text
== rete_cima | luogo: piazza_alba | titolo: Il pezzo che manca
La traversa si spezza. Il coltello passa fra le assi insieme all’ultimo tratto di rete. Del manico resta soltanto la fettuccia a fiori, ancora stretta nel pugno.
Pescatore: «Due piombi. Posso recuperarli quando si ritira l’acqua, se mi aiuta a sollevare le assi.»
Io: «Ci sarò. A che ora?»
Pescatore: «Venga alla fontana. Quando l’ombra arriva alla mia lenza, andiamo.»
Io: «Intanto vado a mostrare questa fettuccia alla bottonaia. Se l’ha venduta lei, magari si ricorda a chi.»
-> rete_fiori
```

#### `rete_fiori` — Fiori di lino

*1-inizi-nuovi.txt, riga 93.* Si arriva da: `rete_cima`, `rete_piombi`. Porta a: `mercato`.

```text
== rete_fiori | luogo: banco_bottoni | titolo: Fiori di lino
Al mercato di Brel la bottonaia ha appena aperto il banco. Per esaminare i fiorellini sul nastro si mette gli occhiali e avvicina la stoffa alla punta del naso.
Bottonaia: «Questo nastro lo do a Tessa Ago. Ci fascia i manici perché i suoi figli si riempiono le mani di vesciche.»
Io: «Uno di quei manici era nella rete che dovevo rendere intera stamattina.»
Bottonaia: «Allora aspetti qui. Vengono tutti e quattro ad aiutare la madre alla fontana. Se vuol sapere chi ha perso il coltello, guardi a chi manca.»
[adatta] Io (tra sé): «A me bastava che mi chiedessero conto di qualcosa davanti agli altri per farmi passare la voglia di parlare.»
? [eco] Chiedo alla bottonaia di mandarmi i quattro insieme. Voglio che vedano il danno. -> mercato {intento=quattro}
  Bottonaia: «Le lascio il banco grande per stenderci la rete.»
? [eco] «Se uno viene a cercare il nastro, me lo mandi da solo. Gli tengo il posto qui.» -> mercato {intento=disparte}
  La bottonaia offre uno sgabello.
  Io (tra sé): «Prima di sedermi stavolta guardo bene cosa c’è fra le traverse.»
```

#### `inizio_corsia` — Alla fine del turno

*1-inizi-nuovi.txt, riga 105.* **Inizio del ruolo corsia.** Porta a: `corsia_cena`.

```text
== inizio_corsia | luogo: corridoio | titolo: Alla fine del turno | memorabile | evento: origine
! monete+6
Sulla porta dell’ospizio del porto di Brel è appeso l’elenco dei malati di febbre. Per {nome} il turno di notte è finito, ma prima di uscire c’è un conto da rifare. Il dito che scorre sotto i nomi arriva in fondo al foglio e ricomincia da capo.
Io (tra sé): «Ventuno nomi. E ieri sera io ho distribuito venti scodelle. A chi è mancata la cena?»
Dal cortile arriva il rumore del primo carro diretto al mercato.
Io (tra sé): «Ho promesso a Bastiano di riportargli la pentola appena apre il banco. Se davvero ho saltato qualcuno, sul fondo c’è ancora la minestra che mi ha lasciato per colazione.»
[adatta] Io (tra sé): «Quando faccio la notte ho fame a metà turno. Al mattino mi passa e mi prende freddo.»
? [colore] Rientro con la pentola. Voglio sapere chi ho lasciato senza cena. -> corsia_cena
? [colore] Cerco la riga che ho saltato. -> resta
  Due nomi stanno sulla stessa riga. Il secondo continua sul legno dello stipite.
```

#### `corsia_cena` — Ai piedi del letto

*1-inizi-nuovi.txt, riga 116.* Si arriva da: `inizio_corsia`. Porta a: `corsia_cucchiaio`, `corsia_campanello`.

```text
== corsia_cena | luogo: ospizio | titolo: Ai piedi del letto
In fondo alla stanza due persone dormono nello stesso letto, coi piedi dell’una accanto alla testa dell’altra. A terra c’è una scodella sola. Sul bordo sono rimaste due croste di pane.
Io (tra sé): «Ieri sera qui dormiva una persona sola. Poi mi hanno mandato in cucina a lavare le stoviglie. A che ora è arrivata l’altra?»
Da sotto la coperta spunta la mano di una donna. Le dita si chiudono intorno al polso di {nome} e allentano subito la presa. Tremano.
? [bivio] [prova medicina 11] Controllo se riesce a deglutire prima di offrirle il brodo. -> corsia_cucchiaio / corsia_campanello
? [bivio] [prova intuizione 12] Le porgo il cucchiaio e cerco di capire dal gesto se vuole aiuto. -> corsia_cucchiaio / corsia_campanello
```

#### `corsia_cucchiaio` — Due croste

*1-inizi-nuovi.txt, riga 123.* Si arriva da: `corsia_cena`. Porta a: `corsia_banco`.

```text
== corsia_cucchiaio | luogo: ospizio | titolo: Due croste
La donna si tira su da sola. Appena riceve il cucchiaio lo posa in mezzo alle due croste di pane e ne spinge una verso l’uomo che dorme ai suoi piedi.
Io: «Una scodella a metà?»
La donna fa di sì.
Io: «Allora aspetti un momento che scaldo la mia colazione. Per due tazze ce n’è abbastanza.»
Quando è ora di riportare la pentola all’oste, sul pavimento accanto al letto ci sono due tazze vuote.
-> corsia_banco
```

#### `corsia_campanello` — Un colpo sul bordo

*1-inizi-nuovi.txt, riga 131.* Si arriva da: `corsia_cena`. Porta a: `corsia_banco`.

```text
== corsia_campanello | luogo: ospizio | titolo: Un colpo sul bordo
Io: «Può aprire la bocca un momento?»
La donna stringe i denti e batte l’unghia sulla scodella. Alla luce della lampada si sveglia anche l’uomo ai suoi piedi.
L’uomo mima il gesto di mangiare un cucchiaio per uno. Quando vede la pentola, la donna scuote la testa.
Io: «Va bene, la minestra la metto da parte. Vi lascio una tazza per uno. Se avete bisogno di qualcosa, battete sul bordo così.»
Dal letto arriva subito un colpetto. La donna alza la mano per salutare. In cucina c’è il tempo di travasare la minestra e lavare la pentola prima che apra il banco dell’oste.
-> corsia_banco
```

#### `corsia_banco` — Il conto della cucina

*1-inizi-nuovi.txt, riga 139.* Si arriva da: `corsia_campanello`, `corsia_cucchiaio`. Porta a: `mercato`.

```text
== corsia_banco | luogo: banco_oste | titolo: Il conto della cucina
Bastiano: «{nome}, se mi riporta la pentola a quest’ora vuol dire che il fondo si è attaccato.»
Io: «Il fondo è pulito. Quante porzioni ha mandato ieri?»
Bastiano: «Venti per i letti e una per chi lavava i piatti. Perché?»
Io: «Stanotte è arrivata una donna. In due hanno mangiato per uno. A mezzogiorno come facciamo?»
Bastiano tira fuori una tavoletta. Sotto ogni numero c’è il disegno di una scodella.
Bastiano: «La fornaia viene a ritirare il conto qui in piazza. Se resta fino a quando arriva, le facciamo cambiare anche quello del pane.»
[adatta] Io (tra sé): «Ho visto passare giornate intere prima che qualcuno si accorgesse di una razione in meno.»
? [eco] [animo bene] «Per oggi dia alla donna la mia porzione. Aspetto qui la fornaia.» -> mercato {intento=porzione}
  Bastiano: «E intanto si mangi almeno il fondo della pagnotta.»
? [eco] «Aggiunga una scodella al conto. Alla fornaia lo spiego io.» -> mercato {intento=conto}
  Bastiano fa spazio accanto alla tavoletta e porge il gesso a {nome}.
```

#### `inizio_miniera` — Il carro di Pietragrigia

*1-inizi-nuovi.txt, riga 152.* **Inizio del ruolo miniera.** Porta a: `miniera_sacco`.

```text
== inizio_miniera | luogo: piazza_alba | titolo: Il carro di Pietragrigia | memorabile | evento: origine
! monete+6
All’alba, nella piazza del mercato di Brel, {nome} aspetta un vecchio compagno di lavoro. Arriva anche l’ultimo carro dalle colline. Sul sedile dei passeggeri c’è soltanto un sacco legato con la manica di una camicia.
Io (tra sé): «Quella è la camicia di Neri. Il rammendo storto sul gomito gliel’ho fatto io.»
Io: «Dov’è Neri?»
Il carrettiere si toglie il berretto per grattarsi la testa. Di Neri non sa nulla. Ha raccolto il sacco sul ciglio della strada, al terzo ponte. Lo consegna a {nome} e riparte senza aspettare altre domande.
Io (tra sé): «Al terzo ponte. Da lì fino a Brel ci vuole mezza giornata a piedi. Neri è partito tre giorni fa.»
[se background=minatore_pietragrigia] Io (tra sé): «A Pietragrigia eravamo nella stessa squadra. Quando hanno chiuso la miniera mi ha aiutato a portare a casa i ferri.»
[se background!=minatore_pietragrigia] Io (tra sé): «Abbiamo lavorato nella stessa squadra sulle colline. Per anni, se c’era un lavoro per due, chiamavano noi.»
[adatta] Io (tra sé): «Con tutta la gente che scende da questi carri, il passo di Neri lo riconoscerei anche di spalle.»
? [colore] Porto il sacco all’osteria dove dovevamo incontrarci. -> miniera_sacco
? [colore] Controllo se sulla tavola è rimasto altro. -> resta
  Sul legno c’è la sagoma del sacco, disegnata dalla polvere che ha perso per strada.
```

#### `miniera_sacco` — Il fagotto

*1-inizi-nuovi.txt, riga 166.* Si arriva da: `inizio_miniera`. Porta a: `miniera_fondo`, `miniera_macchia`.

```text
== miniera_sacco | luogo: banco_oste | titolo: Il fagotto
Bastiano: «Ancora qui, {nome}? Se fosse arrivato di notte l’avrei mandato a svegliarla.»
Io: «È arrivata la sua roba. Posso aprirla sul banco?»
Bastiano protegge il banco con un grembiule. Sciolto il nodo della manica, dal sacco rotola fuori un cartoccio. Fra un paio di calze e il pane secco si è sparsa un po’ della polvere nera che contiene.
? [bivio] [prova natura 12] Metto un pizzico di polvere in un piatto. Voglio vedere cosa resta sul fondo quando ci verso l’acqua. -> miniera_fondo / miniera_macchia
? [bivio] [prova indagare 12] Cerco fra le pieghe della carta qualche granello da esaminare sul piatto. -> miniera_fondo / miniera_macchia
```

#### `miniera_fondo` — Il piatto bianco

*1-inizi-nuovi.txt, riga 173.* Si arriva da: `miniera_sacco`. Porta a: `miniera_ponte`.

```text
== miniera_fondo | luogo: banco_oste | titolo: Il piatto bianco
Nell’acqua la polvere si deposita subito. Appena il piatto s’inclina, sul fondo brillano minuscole pagliuzze.
Io (tra sé): «Ne ho viste di uguali nei fossi sotto la miniera di Pietragrigia.»
Io: «Mi fa tenere il piatto fino a quando tornano i carri? Vorrei farlo vedere a chi passa di lassù.»
Bastiano: «Se lo tenga. Per la minestra ormai si vede troppo il nero.»
Sul davanzale al sole il fondo del piatto comincia già ad asciugarsi.
-> miniera_ponte
```

#### `miniera_macchia` — Il grembiule

*1-inizi-nuovi.txt, riga 181.* Si arriva da: `miniera_sacco`. Porta a: `miniera_ponte`.

```text
== miniera_macchia | luogo: banco_oste | titolo: Il grembiule
Il cartoccio scivola sul bordo del piatto e rovescia la brocca. L’acqua raggiunge il pane e sul grembiule di Bastiano si allarga una macchia nera.
Bastiano: «Ci ho già perso un grembiule con quella roba. Il carrettiere che è finito all’ospizio ci si era pulito gli stivali.»
Io: «Si ricorda da dove veniva?»
Bastiano: «Dalle colline. A lui può chiederlo, sta al dodicesimo letto.»
Il grembiule finisce a sgocciolare sul filo dietro il banco.
-> miniera_ponte
```

#### `miniera_ponte` — La strada a ritroso

*1-inizi-nuovi.txt, riga 189.* Si arriva da: `miniera_macchia`, `miniera_fondo`. Porta a: `mercato`.

```text
== miniera_ponte | luogo: piazza | titolo: La strada a ritroso
Bastiano accompagna {nome} alla fermata dei carri. Per tornare alle colline i carrettieri devono passare davanti alla fontana.
Io: «Al terzo ponte ci si può fermare?»
Bastiano: «Ci cambiano i cavalli. Chi sta di turno lassù viene al mercato col primo carro di ritorno. Guardi là, stanno già liberando il posto.»
[adatta] Io (tra sé): «Quando tardavo io, a casa lasciavano il lume alla finestra. Mi dava fastidio che lo sapessero tutti.»
Io (tra sé): «Se aspetto qui posso chiedergli perché al ponte c’era il sacco senza Neri.»
? [eco] Scrivo il nome di Neri su una tavola e la alzo perché si legga dai carri. -> mercato {intento=avviso}
  Bastiano regge l’altra estremità della tavola perché il vento non la rovesci.
? [eco] Ripiego la manica sul rammendo. Mostrerò solo quello a chi era di turno. -> mercato {intento=manica}
  Io (tra sé): «Se voleva far perdere le tracce, vorrei sapere perché prima di chiamare mezzo paese.»
```

#### `inizio_tetti` — Dalla parte del mare

*1-inizi-nuovi.txt, riga 200.* **Inizio del ruolo tetti.** Porta a: `tetti_colmo`.

```text
== inizio_tetti | luogo: piazza_alba | titolo: Dalla parte del mare | memorabile | evento: origine
! monete+6
Al mercato di Brel il sole sta appena spuntando dal mare e sul tetto sopra il banco dei bottoni la calce fresca copre già metà dei coppi. La bottonaia ha promesso a {nome} la colazione se il lato verso il porto sarà tutto bianco prima dell’apertura.
[adatta] Io (tra sé): «Mi piace lavorare a quest’ora. Prima che comincino a chiedermi quanto manca riesco a fare il doppio.»
Dall’orlo del tetto, dove pende il secchio della calce, si vede il cortile del magazzino delle reti. Un uomo trascina una rete sotto il portico. La tende fra due chiodi, si guarda intorno e ci passa il coltello da cima a fondo.
Io: «Ehi!»

L’uomo alza la testa e si copre la faccia col bavero. Molla la rete e si infila nel vicolo. Sul muro dove si è appoggiato resta l’impronta bianca di una mano.
Bottonaia: «{nome}, se ha finito mi cala il secchio? Mi sta colando la calce sui nastri.»
? [colore] «Un momento, voglio vedere dove va quello che è uscito dal cortile.» -> tetti_colmo
? [colore] «Dal suo banco vede il vicolo?» -> resta
  Bottonaia: «Vedo le ginocchia di chi passa. Se vuole sapere chi è, deve dirmi almeno di che colore ha le calze.»
```

#### `tetti_colmo` — I coppi asciutti

*1-inizi-nuovi.txt, riga 213.* Si arriva da: `inizio_tetti`. Porta a: `tetti_vicolo`, `tetti_tenda`.

```text
== tetti_colmo | luogo: piazza_alba | titolo: I coppi asciutti
Io (tra sé): «Dal colmo vedrei tutte e due le uscite. Per arrivarci devo passare sulla calce fresca. A meno di mettere i piedi su quell’unica fila di coppi ancora asciutti.»
? [bivio] [prova acrobazia 12] Lascio la pennellessa nel secchio e salgo lungo la fila. -> tetti_vicolo / tetti_tenda
? [bivio] [prova percezione 13] Cerco i coppi ben fermi prima di mettere il piede sul colmo. -> tetti_vicolo / tetti_tenda
```

#### `tetti_vicolo` — Una manica bianca

*1-inizi-nuovi.txt, riga 218.* Si arriva da: `tetti_colmo`. Porta a: `tetti_paga`.

```text
== tetti_vicolo | luogo: piazza_alba | titolo: Una manica bianca
Dal colmo del tetto si vede l’uomo fermarsi all’uscita del vicolo per rivoltare una manica sporca di calce. Sotto il braccio ha una seconda rete, avvolta stretta.
Io: «Va alla fontana. Ha una rete con sé.»
Bottonaia: «Da qui vedo quattro paia di gambe. Tutti con le stesse calze.»
Io: «Aspetti che scendo. Le faccio vedere come ha rivoltato la manica. Così magari lo riconosce.»
-> tetti_paga
```

#### `tetti_tenda` — Le impronte

*1-inizi-nuovi.txt, riga 225.* Si arriva da: `tetti_colmo`. Porta a: `tetti_paga`.

```text
== tetti_tenda | luogo: banco_bottoni | titolo: Le impronte
Il primo coppo si muove sotto il piede. Per fortuna la scala regge allo strattone, ma nel secchio della calce finisce uno stivale fino alla caviglia. La calce trabocca sulla tenda del banco.
Bottonaia: «Resti sulla scala. Da sotto vedo dove ha ceduto il coppo.»
La bottonaia tiene ferma la scala fino all’ultimo gradino. Una volta staccata la tenda, sotto la striscia di calce fresca si distingue l’impronta di una mano. È già asciutta.
Io: «Qualcuno si era pulito qui prima di me.»
Io: «Le do una mano a lavarla alla fontana. Prenda l’altro capo, così la portiamo senza sporcarci.»
-> tetti_paga
```

#### `tetti_paga` — Chi ha preso la calce

*1-inizi-nuovi.txt, riga 233.* Si arriva da: `tetti_tenda`, `tetti_vicolo`. Porta a: `mercato`.

```text
== tetti_paga | luogo: banco_bottoni | titolo: Chi ha preso la calce
Bottonaia: «Ieri sera ho lasciato qui il secchio pieno. Stamattina ne mancava un palmo. Ho pensato che avesse cominciato presto.»
Io: «Quando ho messo il piede sul primo piolo ne mancava già un palmo.»
Bottonaia: «Allora qualcuno si è servito prima. E adesso al magazzino chi glielo spiega che quello con la calce sulle mani ha tagliato una rete?»
Io: «Ho le mani bianche anch’io.»
La bottonaia porge il pane avvolto in un tovagliolo.
[adatta] Io (tra sé): «La prima paga che ho perso per un lavoro fatto da altri me la ricordo fino all’ultimo soldo.»
Io: «Aspetto qui chi viene a ritirare la rete. Se si mettono a cercare qualcuno con le mani bianche vorrei esserci anch’io.»
? [eco] [animo legge] «Dica a chi passa che dal tetto ho visto tagliare la rete. Se mi cercano, sono qui.» -> mercato {intento=denuncia}
  Prima ancora che finisca la colazione, la bottonaia chiama la vicina del banco delle uova.
? [eco] «Mi tenga il secchio. Voglio vedere chi torna a prenderne ancora.» -> mercato {intento=secchio}
  La bottonaia lo mette al solito posto, con il manico girato verso il vicolo.
```

#### `inizio_carico` — Il carro vuoto

*1-inizi-nuovi.txt, riga 246.* **Inizio del ruolo carico.** Porta a: `carico_porta`.

```text
== inizio_carico | luogo: piazza_alba | titolo: Il carro vuoto | memorabile | evento: origine
! monete+6
Il carro col carico garantito da {nome} è già nella piazza del mercato di Brel. Da sotto il telone spunta il capo di una corda. A sollevare il telo si scopre che la corda, arrotolata con cura, è tutto quello che rimane delle sei balle di tela caricate la sera prima.
Io (tra sé): «Sei balle di tela da reti, da consegnare a Tessa Ago prima dell’apertura del mercato. Se manca qualcosa pago io. Sotto c’è la mia firma.»
[adatta] Io (tra sé): «Da quando ho cominciato a rispondere dei guai degli altri mi sveglio a ogni rumore.»
Il garzone arriva di corsa con un fascio di cinghie. Alla vista di {nome} rallenta e comincia a districarle una per una.

Garzone: «Mi hanno detto di portarle qui. Se cerca il carro del sale è quello più avanti.»
Io: «Cerco la tela. Ieri sera quando abbiamo chiuso il telone c’era ancora tutta.»
Garzone: «Ho aiutato a scaricare prima che facesse luce. Lei dormiva. Dovevamo svegliarla?»
? [colore] «Sì. Adesso mi fa vedere dove l’avete messa?» -> carico_porta
? [colore] «Chi le ha detto di lasciarmi dormire?» -> resta
  Garzone: «Lei, ieri sera. Ha detto che per una volta voleva arrivare fino all’alba.»
```

#### `carico_porta` — La consegna

*1-inizi-nuovi.txt, riga 260.* Si arriva da: `inizio_carico`. Porta a: `carico_segno`, `carico_spugne`.

```text
== carico_porta | luogo: piazza_alba | titolo: La consegna
Il ragazzo fa strada fino al retro del magazzino delle reti. Accanto a una porticina un uomo dispone tre spugne sopra una cassetta.
Garzone: «Qui c’era uno col foglio. Ha contato sei e ci ha mandati a prendere le cinghie.»
Io: «E la ricevuta?»
Il garzone porge a {nome} un foglio piegato in otto. C’è scritta una parola sola, «ricevo». Chi ha firmato ha premuto tanto da strappare la carta.
? [bivio] [prova indagare 12] Accosto i lembi dello strappo e cerco di leggere la firma. -> carico_segno / carico_spugne
? [bivio] [prova persuasione 12] Chiedo al venditore di spugne di aiutarmi a ricomporre la firma. -> carico_segno / carico_spugne
```

#### `carico_segno` — Il segno in fondo

*1-inizi-nuovi.txt, riga 268.* Si arriva da: `carico_porta`. Porta a: `carico_pegno`.

```text
== carico_segno | luogo: piazza_alba | titolo: Il segno in fondo
Sotto il polpastrello si distingue il solco lasciato dalla penna. Alla fine della firma le linee formano il disegno di un’ostrica aperta, col puntino in mezzo.
Io: «Chi firma così?»
Buttafuori: «Quello delle ostriche. Se lo trovi chiedigli anche quando pensa di portarmele, che aspetto da giovedì.»
Io: «Aspetti che mi copio il segno. Ecco, si riprenda la ricevuta.»
-> carico_pegno
```

#### `carico_spugne` — Carta bagnata

*1-inizi-nuovi.txt, riga 275.* Si arriva da: `carico_porta`. Porta a: `carico_pegno`.

```text
== carico_spugne | luogo: piazza_alba | titolo: Carta bagnata
Appena il foglio si posa sulla cassetta, dalle spugne cola acqua sulla firma. Il garzone prova ad asciugarla sulla camicia. Gli resta sul petto, a rovescio.
Buttafuori: «Se dovete farvi dare un’altra firma, quello che ha ritirato la tela vende ostriche in piazza.»
Garzone: «E se adesso dice che non mi ha mai visto?»
Io: «Ci vengo anch’io. Tenga il foglio, anche così.»
-> carico_pegno
```

#### `carico_pegno` — In attesa del banco

*1-inizi-nuovi.txt, riga 282.* Si arriva da: `carico_spugne`, `carico_segno`. Porta a: `mercato`.

```text
== carico_pegno | luogo: piazza | titolo: In attesa del banco
Al banco delle ostriche c’è solo un secchio vuoto. Il ragazzo si china sulla garanzia e legge la firma in fondo al foglio.
Garzone: «{nome}, quanto le costa se non troviamo la tela?»
Io: «Più di quello che ho. E se dico che l’ha consegnata lei a un altro, quanto costa a lei?»
Garzone: «Il posto. A casa aspettano la paga sabato.»
[adatta] Io (tra sé): «La prima volta che ho dovuto rendere conto di un errore ho passato la notte a rifare i conti.»
Io: «Resto in piazza finché apre. Se ha ricevuto sei balle voglio sapere per conto di chi.»
? [eco] [animo bene] «Vada al suo carro. Sul foglio basta il mio nome.» -> mercato {intento=garanzia}
  Il ragazzo si allontana, poi torna a lasciare sul banco la cinghia che teneva in mano.
? [eco] [animo legge] «Mi serve un testimone. Se resta con me diciamo tutti e due come sono andate le cose.» -> mercato {intento=due}
  Garzone: «Prima lo dico io. Se sbaglio qualcosa mi corregge.»
```

#### `inizio_commilitone` — Il posto davanti alla porta

*1-inizi-nuovi.txt, riga 294.* **Inizio del ruolo commilitone.** Porta a: `commilitone_dadi`.

```text
== inizio_commilitone | luogo: banco_oste | titolo: Il posto davanti alla porta | memorabile | evento: origine
! monete+6
Nell’osteria del mercato di Brel, alla luce del fuoco della cucina, {nome} rilegge la lettera di un vecchio compagno di guardia.
Io (tra sé): «“Vieni subito a Brel. Mi trovi all’osteria del mercato, al solito posto davanti alla porta. Porta i dadi, che qui mi fanno pagare anche quelli.”»
Davanti alla porta c’è una sedia vuota, col sedile sfondato. Bastiano, l’oste, la usa per tenere aperto il battente mentre scarica la legna.
Io: «Da quanto manca Lupo?»
Bastiano: «Dipende. Lei è {nome}?»
Io: «Sì. Ci conosciamo da quando facevamo la guardia insieme. Mi ha scritto di venire subito.»

Bastiano: «Allora manca da ieri sera. Mi ha detto che sarebbe tornato prima che arrivasse lei, e che se faceva tardi dovevo darle la cena.»
Io: «A quest’ora?»
Bastiano: «Gliel’ho tenuta in caldo tutta la notte. Fra un po’ devo chiamarla colazione.»
[adatta] Io (tra sé): «Quando ci davano il cambio mangiavo così in fretta che poi chiedevo agli altri cosa c’era nel piatto.»
? [colore] Mi siedo a mangiare dove vedo la porta. -> commilitone_dadi
? [colore] «Perché gli avete sfondato la sedia?» -> resta
  Bastiano: «Ci si è messo in piedi per far vedere quanto era alto il suo capitano. Da allora fa vedere solo la sedia.»
```

#### `commilitone_dadi` — La posta

*1-inizi-nuovi.txt, riga 311.* Si arriva da: `inizio_commilitone`. Porta a: `commilitone_ora`, `commilitone_brodo`.

```text
== commilitone_dadi | luogo: banco_oste | titolo: La posta
Bastiano posa sul tavolo lo stufato e un bicchiere capovolto. Sotto ci sono due dadi di legno che mostrano un cinque e un due.
Io: «E mi ha fatto portare i miei?»
Bastiano: «Questi li ha fatti ieri col manico di un cucchiaio. Me li ha lasciati in pagamento. Dice che lei sa leggerli.»
Io (tra sé): «Di guardia segnavamo col carbone due facce dei dadi. Una per il posto e una per l’ora. Se i numeri erano uguali si restava sul posto e si sommavano i punti per sapere l’ora. Con tutto questo nero come faccio a leggerli?»
? [bivio] [prova percezione 12] Giro i dadi contro la fiamma e cerco i punti opachi. -> commilitone_ora / commilitone_brodo
? [bivio] [prova indagare 11] Confronto i segni sui dadi con quelli sul fondo del bicchiere. -> commilitone_ora / commilitone_brodo
```

#### `commilitone_ora` — Due cinque

*1-inizi-nuovi.txt, riga 319.* Si arriva da: `commilitone_dadi`. Porta a: `commilitone_piazza`.

```text
== commilitone_ora | luogo: banco_oste | titolo: Due cinque
Sotto lo strato di grasso, su ciascun dado il carbone segna la faccia col cinque.
Io: «Cinque e cinque, dieci. È l’ora del cambio. Lupo vuole che lo aspetti qui.»
Bastiano: «Allora le porto un altro po’ di sugo. Prima delle dieci fa in tempo a finirlo.»
Sul davanzale, bene in vista dalla piazza, i due dadi mostrano entrambi il cinque.
-> commilitone_piazza
```

#### `commilitone_brodo` — Il mestolo

*1-inizi-nuovi.txt, riga 326.* Si arriva da: `commilitone_dadi`. Porta a: `commilitone_piazza`.

```text
== commilitone_brodo | luogo: banco_oste | titolo: Il mestolo
Un dado cade nello stufato. Bastiano lo pesca col mestolo. Il carbone si stacca e lascia una striscia nera nel piatto.
Bastiano: «Forse dovevo dirle subito che ha chiesto a che ora qui si cambia la guardia.»
Io: «E lei cosa gli ha detto?»
Bastiano: «Alle dieci, davanti alla fontana. Poi mi sono accorto che mi mancava il cucchiaio.»
Una volta lavato, il dado finisce accanto all’altro sul davanzale.
-> commilitone_piazza
```

#### `commilitone_piazza` — Fino alle dieci

*1-inizi-nuovi.txt, riga 334.* Si arriva da: `commilitone_brodo`, `commilitone_ora`. Porta a: `mercato`.

```text
== commilitone_piazza | luogo: piazza | titolo: Fino alle dieci
Mentre trascina la sedia in piazza, Bastiano indica col mento il magazzino delle reti.
Bastiano: «Ieri sera è andato lì a dare il cambio a uno che vende spugne. Aveva paura ad andarci da solo. Me l’ha detto mentre gli allacciavo il polsino.»
Io: «Ci riesce benissimo da solo.»
Bastiano: «Ieri gli tremava la mano.»
[adatta] Io (tra sé): «A me prendeva alle ginocchia. Per nasconderlo mi offrivo di fare il giro lungo.»
Io (tra sé): «Aspetto il cambio qui in piazza. Se non torna, almeno saprò a chi chiedere dove ha passato la notte.»
? [eco] [animo bene] «Se lo vede prima di me, gli dica che gli copro io il prossimo turno.» -> mercato {intento=cambio}
  Bastiano: «Glielo dico. Adesso mi aiuta a rimettere la sedia contro la porta?»
? [eco] «Se torna gli dica che stavolta voglio sapere in che cosa mi sta tirando dentro.» -> mercato {intento=spiegazione}
  Bastiano: «Glielo dico con le sue parole. Le mie le ha già sentite ieri sera.»
```

### 1-inizi-fedi.txt

#### `inizio_fede_buona` — Due posti a poppa

*1-inizi-fedi.txt, riga 1.* **Inizio del ruolo fede_buona.** Porta a: `fb_bagagli`.

```text
== inizio_fede_buona | luogo: molo | titolo: Due posti a poppa | memorabile | evento: origine
! monete+6
È ancora buio quando il traghetto delle saline attracca al molo di Brel. A poppa, su due brande affiancate, ci sono due cappelli di paglia. Rina lega la barca al primo anello libero e stringe il nastro del cappello più largo.
Io: «Quello è di Lino. Se lo stringe ancora un po’ gli tocca fare tutto il viaggio tenendolo in mano.»
Rina: «E il mio dove l’ho messo?»
Io: «Ce l’ha in testa, Rina.»

Sulla banchina un facchino tende a {nome} un pezzo di carta piegato in quattro. Sul retro, accanto a una macchia d’unto, c’è l’indirizzo della casa di riposo di Vela Bassa.
Io: «Aspetti a caricare le sacche. Qui dice che stanotte a Lino e a sua moglie è tornata la febbre. Sono ancora all’ospizio del porto.»
Rina: «Ma ieri erano già sulla porta con le sacche.»
Io: «Lo so. La superiora della nostra casa di riposo mi manda a prenderli. Ha già liberato per loro la sua stanza al pianterreno.»
? [colore] Scendo sul molo e chiedo al facchino chi gli ha dato il biglietto. -> fb_bagagli
? [colore] «Quanta gente aspetta di partire con noi?» -> resta
  Rina: «Otto con la cesta del pesce e uno che ha solo la cesta. Il pesce l’ha venduto nell’attesa.»
```

#### `fb_bagagli` — Il bagaglio di Lino

*1-inizi-fedi.txt, riga 16.* Si arriva da: `inizio_fede_buona`. Porta a: `fb_lista`, `fb_farina`.

```text
== fb_bagagli | luogo: molo | titolo: Il bagaglio di Lino
Il facchino indica una donna che sale verso la piazza con una brocca per mano. Ai piedi di {nome} ci sono le sacche dei due coniugi. Da una sporge il manico di una padella.
Io: «Questa la conosco. Lino ci cuoce le frittelle per tutta la casa ogni volta che torna a Vela Bassa.»
Rina: «Sulla vela leggo “{dio}”. Il viaggio lo paga il tempio anche se sono soltanto in due?»
Io: «Sì. Il mio lavoro è accompagnare chi non se la cava da solo.»
[se culto=luce] Io: «Prima di partire controllo come respirano i malati. Con Lino è sempre un’impresa: non smette mai di parlare delle sue frittelle.»
[se culto=guerra] Io: «Prima di partire faccio provare il cambio a chi porta le brande. Sul pontile basta che uno lasci la presa troppo presto e finiamo tutti in acqua.»
[se culto=mestieri] Io: «Guardi le gambe della branda. Le ho accorciate io perché Lino possa mettere i piedi a terra senza chiedere aiuto.»
Io: «Aspetti, c’è un foglio sotto la padella. Me la tiene sollevata mentre provo a sfilarlo?»
? [bivio] [prova rapidita 11] Infilo due dita sotto il bordo e provo a sfilare il foglio senza strapparlo. -> fb_lista / fb_farina
? [bivio] [prova indagare 11] Cerco il capo della cucitura per aprire la sacca dal fondo. -> fb_lista / fb_farina
```

#### `fb_lista` — La lista della spesa

*1-inizi-fedi.txt, riga 28.* Si arriva da: `fb_bagagli`. Porta a: `fb_marea`.

```text
== fb_lista | luogo: molo | titolo: La lista della spesa
Io: «Farina, sei uova, un limone. È la scrittura di sua moglie. Guardi, in fondo ha fatto il conto per trentadue persone.»
Rina: «Quanti siete alla casa?»
Io: «Trenta. Ha contato anche noi due.»
Sul margine del foglio, sotto la piega, ci sono altre due righe a matita.
Io: «Lunedì pronti per partire, martedì febbre. Giovedì pronti, venerdì febbre. E con oggi è la terza volta che disfanno le sacche.»
-> fb_marea
```

#### `fb_farina` — Un chilo di farina

*1-inizi-fedi.txt, riga 36.* Si arriva da: `fb_bagagli`. Porta a: `fb_marea`.

```text
== fb_farina | luogo: molo | titolo: Un chilo di farina
Il fondo della sacca si apre di colpo. Una nuvola di farina avvolge le scarpe di Rina. Il foglio cade fra due assi e si allontana sul pelo dell’acqua.
Io: «Mi dispiace. Le spazzolo io appena asciugano.»
Rina: «Lasci stare il foglio. La moglie di Lino mi aveva già raccontato tutto: lunedì erano pronti, martedì avevano la febbre. Giovedì e venerdì è successo di nuovo. Si era messa a segnare i giorni per capire cosa succedeva.»
Io: «E a me l’hanno detto solo ieri.»
-> fb_marea
```

#### `fb_marea` — Prima che giri la marea

*1-inizi-fedi.txt, riga 43.* Si arriva da: `fb_farina`, `fb_lista`. Porta a: `mercato`.

```text
== fb_marea | luogo: molo | titolo: Prima che giri la marea
Rina: «Se parto adesso riesco a tornare con la marea di domani. Se aspetto fino a mezzogiorno perdo il viaggio e quelli con le ceste perdono la giornata.»
Io: «Ho fatto una promessa {dio:davanti a}. Finché chi deve partire non ci dice che preferisce restare, il posto è suo.»
Io (tra sé): «Se lascio qui le brande posso farli riposare a terra. Ma se oggi stanno bene e domani ricominciano da capo?»
Dalla salita che porta al mercato si vede ancora la donna con le brocche. Si è fermata ad aspettare che passino due carri.
Io: «Vado a chiederle cosa succede fra il momento in cui fanno le sacche e quello in cui li rimettono a letto.»
? [eco] «Aspetti qui fino a mezzogiorno. Vado io a spiegare agli altri perché aspettiamo.» -> mercato {incarico_fede=barca}
  Rina: «Cominci da quello con la cesta vuota. Ha già fatto due volte il giro delle altre e sta pensando di ricomprare il pesce.»
? [eco] «Mi aiuti a sbarcare le brande. Oggi accompagno io quei due dalla corsia fino al mare, anche se ci fermiamo sul molo.» -> mercato {incarico_fede=brande}
  Rina: «Allora le lascio anche i cappelli. Li metta sotto la padella, che fra poco si alza il vento.»
```

#### `inizio_fede_neutra` — Il naso di Elio

*1-inizi-fedi.txt, riga 54.* **Inizio del ruolo fede_neutra.** Porta a: `fn_sgabello`.

```text
== inizio_fede_neutra | luogo: piazza_alba | titolo: Il naso di Elio | memorabile | evento: origine
! monete+6
All’alba, sotto il portico del mercato di Brel, un uomo con un fascio di vimini sotto il braccio guarda da un pezzo le tre facce di cera che {nome} ha disposto sul banco. Ogni tanto si tocca il naso.
Io: «Se ne riconosce una, posso farle vedere anche l’altro profilo. Le tenga per la tavoletta, per favore. Al caldo delle dita la cera si piega.»
Elio: «Io quello di mezzo lo vedo tutte le mattine quando mi faccio la barba.»
Io: «Si avvicini un po’. Posso chiederle come si chiama?»
Elio: «Elio. Faccio le ceste qui dietro. Senta, fra poco arriva mia moglie a darmi il cambio. Quanto ci mette a sciogliere quella faccia?»
Io: «A scioglierla ci metto poco. Il guaio è che un anno fa ho fatto quel ritratto a un uomo che avevano ripescato in mare. Se lo sciolgo, ai suoi cosa faccio vedere?»
? [colore] Gli faccio posto sullo sgabello e giro la tavoletta verso la luce. -> fn_sgabello
? [colore] «Come mai le dispiace tanto che lo veda sua moglie?» -> resta
  Elio: «Un anno fa sono rimasto fuori due notti per una burrasca. Lei ha fatto il giro della costa a cercarmi. Se vede quello, le tocca riviverle tutte e due.»
```

#### `fn_sgabello` — Presi di profilo

*1-inizi-fedi.txt, riga 66.* Si arriva da: `inizio_fede_neutra`. Porta a: `fn_lobo`, `fn_sole`.

```text
== fn_sgabello | luogo: piazza_alba | titolo: Presi di profilo
Elio si siede con i vimini sulle ginocchia. Dal banco accanto la bottonaia si sporge per vedere meglio. Elio le volta la schiena.
Io: «Vengo da Calcoporto. Quando il mare ci restituisce qualcuno e nessuno sa come si chiama, prendo l’impronta del viso. Poi porto i ritratti nei paesi della costa. Così le famiglie possono cercare i loro anche se non hanno i soldi per il viaggio.»
[se credente] Io: «A mandarmi qui è la mia confraternita. Vede il nome sul coperchio? {dio}. Sotto ci sono i nomi di chi ha pagato il viaggio.»
[se !credente] Io: «Stavolta mi manda a Brel l’ufficio del porto. Una volta all’anno ci presta un carro per fare il giro dei mercati.»
Elio: «E come fa la gente a sapere che oggi viene qui?»
Io: «Abbiamo scritto alle famiglie. Può scostarsi i capelli dall’orecchio?»
[se credente & culto=morte] Io (tra sé): «Lascio sempre scoperte le orecchie dei morti fino all’ultimo saluto. Se qualcuno vuol parlare piano, può farlo.»
[se credente & culto=sapere] Io (tra sé): «Tengo le misure sul retro, dove nessuno può leggerle prima di aver descritto il viso che cerca.»
[se credente & culto=mestieri] Io (tra sé): «Per ogni volto conservo un secondo calco. Se sbaglio qualcosa, posso tornare a controllare il primo.»
? [bivio] [prova percezione 11] Confronto la curva dell’orecchio di Elio con quella impressa nella cera. -> fn_lobo / fn_sole
? [bivio] [prova indagare 12] Misuro con un filo la distanza fra il naso e il lobo dell’orecchio. -> fn_lobo / fn_sole
```

#### `fn_lobo` — Il segno dell’ago

*1-inizi-fedi.txt, riga 79.* Si arriva da: `fn_sgabello`. Porta a: `fn_tela`.

```text
== fn_lobo | luogo: piazza_alba | titolo: Il segno dell’ago
Io: «Qui in basso lei ha un buchino. Da quanto tempo porta l’orecchino?»
Elio: «Da quando avevo sei anni. Me l’ha fatto mia madre con lo stesso ago con cui cuciva i manici alle sporte.»
Io: «Nella cera il lobo è intero. Vede?»
Elio accosta la tavoletta al naso, poi la porge alla bottonaia senza alzarsi dallo sgabello.
Elio: «Guarda anche tu. A mia moglie in due glielo spieghiamo meglio.»
-> fn_tela
```

#### `fn_sole` — Il bordo della tavoletta

*1-inizi-fedi.txt, riga 87.* Si arriva da: `fn_sgabello`. Porta a: `fn_tela`.

```text
== fn_sole | luogo: piazza_alba | titolo: Il bordo della tavoletta
Per prendere luce Elio inclina la tavoletta verso la piazza. Lungo il bordo la cera si è staccata dal legno, proprio all’altezza dell’orecchio.
Io: «Aspetti, se la piega ancora le resta in mano.»
Elio: «Allora siamo uguali?»
Io: «Da questa parte non saprei dirglielo. Mi serve un’altra persona che lo conoscesse.»
Elio: «Me o lui?»
Io: «A questo punto preferirei una che avesse conosciuto tutt’e due.»
-> fn_tela
```

#### `fn_tela` — Una sedia fra i banchi

*1-inizi-fedi.txt, riga 96.* Si arriva da: `fn_sole`, `fn_lobo`. Porta a: `mercato`.

```text
== fn_tela | luogo: piazza_alba | titolo: Una sedia fra i banchi
La bottonaia porta una sedia e la mette dall’altra parte del banco. Elio sfila un vimine dal fascio e lo piega intorno al manico rotto della cassetta di {nome}.
[se credente] Io: «Chi riconosce un volto si siede qui, racconta come lo ricorda e io lo scrivo. Rispondo {dio:davanti a} di ogni parola che aggiungo di mio. Gli altri aspettano lontano, così nessuno suggerisce niente.»
[se !credente] Io: «A Calcoporto chi riconosce un volto si siede qui e racconta come lo ricorda. Gli altri aspettano lontano, così nessuno suggerisce niente.»
Elio: «E se arriva mia moglie e dice che sono io?»
Io: «Le chiedo che cosa aveva addosso l’ultima volta che l’ha visto. Di quell’uomo ho conservato perfino i bottoni.»
Io (tra sé): «Per oggi mi serve un posto dove si possa parlare in pace. Fra il banco della frutta e la fontana c’è ancora spazio.»
? [eco] Copro il ritratto e porto la sedia in piazza. «Lo mostrerò solo a chi viene a chiedermi di una persona precisa.» -> mercato {incarico_fede=coperto}
  Elio: «Le porto io la cassetta. Almeno vediamo se il manico regge.»
? [eco] «Andiamo prima a spiegare tutto a sua moglie. Poi si siede accanto al ritratto? Chiederò a chi passa come fa a distinguervi.» -> mercato {incarico_fede=confronto}
  Elio: «Va bene. Ma se mia moglie riconosce prima quello, lei mi aiuta a riportare a casa le ceste.»
```

#### `inizio_fede_malvagia` — Il prezzo del silenzio

*1-inizi-fedi.txt, riga 108.* **Inizio del ruolo fede_malvagia.** Porta a: `fm_parete`.

```text
== inizio_fede_malvagia | luogo: triglia | titolo: Il prezzo del silenzio | memorabile | evento: origine
// ↓ aggiunta (agganci.txt, riga 779)
[se devoto & divinita=drusco] Nuto: «Ho sentito anche a chi ha chiesto il perdono. Se per la prova bisogna dire un nome, la prossima volta usi il mio, per cortesia.»
[se devoto & divinita=malora] Nuto posa il cucchiaio e tocca il legno dello sportello. «Mi ha fatto prendere un colpo. Qui al porto perfino quando mandiamo qualcuno in malora…»
[se devoto & divinita=malora] Nuto tocca il legno un’altra volta.
// ↑ fine aggiunta
! monete+6
Nella saletta della Triglia, una locanda di Brel a due passi dal mercato, l’oste ha preparato due colazioni. Una è sul tavolo davanti a {nome}. L’altra, dall’altra parte del muro, si vede attraverso lo sportello per passare i piatti.
Io: «Nuto, se tiene aperto lo sportello le posso dire anche quanto zucchero mette nel latte.»
Nuto: «L’ho lasciato aperto per farle vedere dove mi siedo. Ora lo chiudo, lei dice qualcosa e io torno a ripeterglielo.»
Io: «D’accordo. Scelgo io la frase.»
Nuto abbassa lo sportello. Dall’altra parte scorre un chiavistello.
Io: «A Cava Muta abbiamo mangiato per sei giorni di fila la stessa minestra di cipolle. Ho chiesto {dio:a} di perdonare il cuoco.»
Una chiave gira nella serratura e l’oste rientra col cucchiaio in mano.
Nuto: «Sei giorni di fila?»
Io: «Una volta sola. Ma lei non avrebbe dovuto sentire nemmeno una parola.»
? [colore] Mi faccio mostrare il posto esatto dove ha sentito la mia voce. -> fm_parete
? [colore] «Da quanto le succede?» -> resta
  Nuto: «Da una settimana. Prima per sapere se volevano vino dovevo aspettare che bussassero col piede.»
```

#### `fm_parete` — La stanza accanto

*1-inizi-fedi.txt, riga 123.* Si arriva da: `inizio_fede_malvagia`. Porta a: `fm_orlo`, `fm_latte`.

```text
== fm_parete | luogo: triglia | titolo: La stanza accanto
Nuto porta la seconda colazione vicino al muro. Sul tovagliolo ha disegnato a carbone una croce nel punto in cui appoggia il bicchiere.
Nuto: «Rivoglio le dodici monete che ho pagato per far foderare le pareti. Ho già dovuto restituire l’affitto della sala a due capitani.»
Io: «La maestra delle udienze dirige la nostra casa di preghiera a Cava Muta. Mi manda a controllare il lavoro. Se il difetto è nostro, le rendo i soldi.»
Io (tra sé): «A Cava Muta gli armatori pagano per trattare i noli nelle nostre stanze. Noi ascoltiamo dallo sportello dietro gli scaffali e vendiamo le cifre a chi deve ancora fare un’offerta. Se basta sedersi a colazione per sentirle, chi ci paga più?»
Io: «Ha ancora la scala che ho usato per foderarle la sala?»
Nuto: «Sì, e stavolta ci sale lei a mandar via i ragni.»
[se culto=tenebra] Io (tra sé): «Cambio sempre una parola fra una prova e l’altra. Se me la ripetono so da quale stanza è uscita.»
[se culto=guerra] Io (tra sé): «Do due ordini diversi a distanza di un respiro. Dal corridoio di solito si capisce soltanto il secondo.»
[se culto=morte] Io (tra sé): «Per la prova uso i nomi dei morti di casa mia. Almeno di quelli posso parlare senza dover rendere conto a nessuno.»
[se culto=natura] Io (tra sé): «Accosto una canna vuota alle giunture del legno. Dove passa l’aria si sente fischiare.»
? [bivio] [prova percezione 11] Appoggio l’orecchio alla parete e chiedo a Nuto di ripetere la frase dalla saletta. -> fm_orlo / fm_latte
? [bivio] [prova indagare 12] Sposto il bicchiere un dito alla volta mentre faccio parlare Nuto dall’altra parte. -> fm_orlo / fm_latte
```

#### `fm_orlo` — Un dito sull’orlo

*1-inizi-fedi.txt, riga 137.* Si arriva da: `fm_parete`. Porta a: `fm_offerta`.

```text
== fm_orlo | luogo: triglia | titolo: Un dito sull’orlo
Io: «Ripeta ancora una volta, Nuto. Credo di aver capito.»
La voce di Nuto esce dal bicchiere vuoto. Appena {nome} posa un dito sull’orlo, la voce si interrompe. Quando lo solleva, al posto di Nuto parla una donna.
«Per il magazzino offro diciotto. Se mio fratello si presenta con venti, digli che può tenersi anche i topi.»
Io: «Nuto, venga di qua. Chi altro c’è nella saletta?»
Nuto: «Nessuno. Quella è mia sorella.»
-> fm_offerta
```

#### `fm_latte` — La tovaglia

*1-inizi-fedi.txt, riga 145.* Si arriva da: `fm_parete`. Porta a: `fm_offerta`.

```text
== fm_latte | luogo: triglia | titolo: La tovaglia
La manica di {nome} si impiglia nel manico della lattiera. Nuto arriva di corsa con uno straccio e solleva il bicchiere per asciugare la tovaglia.
«Per il magazzino offro diciotto. Se mio fratello si presenta con venti, digli che può tenersi anche i topi.»
Nuto lascia cadere lo straccio dentro la tazza.
Io: «Da dove è uscita quella voce?»
Nuto: «Dal bicchiere. E se conosco mia sorella, adesso chiede lo sconto per il tetto.»
-> fm_offerta
```

#### `fm_offerta` — Diciotto monete

*1-inizi-fedi.txt, riga 153.* Si arriva da: `fm_latte`, `fm_orlo`. Porta a: `mercato`.

```text
== fm_offerta | luogo: triglia | titolo: Diciotto monete
Io: «Sua sorella è qui alla Triglia?»
Nuto: «È al mercato da prima dell’alba. Il magazzino lo mettono all’asta stamattina. Le offerte si consegnano chiuse.»
Io: «E lei quanto aveva intenzione di offrire?»
Nuto piega il tovagliolo sulla croce di carbone.
Nuto: «Sedici. Senta, se questa cosa succede anche da Bastiano io le dodici monete non gliele chiedo più. Sono giorni che lo vedo portare fuori i bicchieri e metterli in fila sul banco.»
Io (tra sé): «Alla prima udienza ho giurato {dio:davanti a} di non vendere due volte la stessa notizia. Questa potrei venderla anche prima di colazione, se Nuto tiene la bocca chiusa.»
Io: «Mi accompagni in piazza. Prima voglio sentire quei bicchieri, poi vediamo che cosa fare dei suoi.»
? [eco] «Se tiene l’offerta a sedici, la seconda prova la faccio gratis. A sua sorella racconto quello che abbiamo sentito e le lascio cambiare la cifra.» -> mercato {incarico_fede=restituito}
  Nuto: «Allora venga con me a dirglielo. Se ci vado da solo si convince che ho passato la notte sotto il suo letto.»
? [eco] Annoto le due offerte nella fodera del taccuino. Prima dell’asta voglio sapere chi altro ha bisogno di un magazzino. -> mercato {incarico_fede=annotato}
  Nuto: «Se trova un terzo, gli dica che quando piove bisogna spostare tutto dalla parte delle scale.»
```

### 2-mercato.txt

#### `mercato` — Giorno di mercato

*2-mercato.txt, riga 3.* Si arriva da: `segreto_vicenda`, `fe_stoppini`, `incontro_kaelos`, `incontro_renzo`, `incontro_hilde`, `incontro_pizzik`, `pizzik_trucco`, `incontro_sera`, `incontro_fenwald`, `tea_piazza`, `pere`, `bastiano`, `tessa`, `fm_offerta`, `fn_tela`, `fb_marea`, `commilitone_piazza`, `carico_pegno`, `tetti_paga`, `miniera_ponte`, `corsia_banco`, `rete_fiori`, `campana_ore`, `firma_pagata`, `firma_corretta_no`, `firma_corretta_si`, `firma_voce_no`, `firma_voce_si`, `pizzik_buttafuori`, `fenwald_maniglia`, `maniglia_no`, `maniglia_si`, `sera_bottoni`, `bottoni_no`, `bottoni_si`. Porta a: `tessa`, `bastiano`, `pere`, `tea_piazza`, `incontro_fenwald`, `incontro_sera`, `incontro_pizzik`, `incontro_hilde`, `incontro_renzo`, `incontro_kaelos`, `rintocco`, `fe_stoppini`.

```text
== mercato | luogo: piazza | titolo: Giorno di mercato | perla | una
[se giri=0]{
Al mercato di Brel c’è tanta gente intorno ai pescatori che per passare bisogna stringersi contro i sacchi di rape delle campagne di Valdoro. Una donna si alza in punta di piedi per vedere cosa hanno preso dopo una settimana senza pesce. Dalla prima cesta rotola fuori una pera, impigliata in un ciuffo d’alghe.

Oltre i tetti bianchi si distinguono appena i Giardini Erranti, le isole cariche di frutteti che ogni autunno sorvolano la costa. Quest’anno passano così al largo che le pere cadono in mare. I pescatori le hanno tirate su con le reti.
Io (tra sé): «Quella donna aspetta ancora. Forse spera che nella seconda cesta ci sia del pesce.»

La donna chiede se può portare almeno una pera al marito. Ha la febbre e all’ospizio del porto sono finiti i letti.
Io (tra sé): «Se mi sposto contro il banco del cordaio, forse riesce a passare.»
Il cordaio tira indietro una gomena per farle strada.
// ↓ aggiunta (agganci.txt, riga 784)
[se !visto.mercato] Un pescatore offre una cesta di pere a chi gli presta i soldi per una rete nuova. Il cordaio gli indica un tempietto fra due case e abbassa la voce. «Hai provato a chiederla al Padrone?»
[se !visto.mercato] Il pescatore scuote la testa. «Con quel dio basta dire il suo nome e la preghiera è fatta. Domattina ho la rete e per trent’anni gli devo metà della pesca.»
// ↑ fine aggiunta
Sotto il tavolo di Bastiano, Nico, Lina e Tito disegnano col gesso sul legno la strada che faranno quando usciranno da Brel. Sono arrivati a Velhaven e da un pezzo discutono se da lì si veda il mare.
}
[se giri=1] Il gatto del cordaio dorme su una gomena, con una zampa fuori dal bordo.
[se giri=2] Il gatto del cordaio si sveglia e alza la testa verso il mare.
[se giri=3] Il gatto del cordaio non c’è più. Il cordaio lo chiama, prima per nome e poi per insulto.
[se giri>=4] La fontana gocciola più piano.
[se privilegio=criminale & giri=0] Io (tra sé): «Quello delle ostriche tiene il secchio vuoto e dà il resto a chi passa. Chissà cosa vende oggi.»
[se privilegio=custode_soglia & giri=0] Io (tra sé): «Sulla porta del magazzino ci sono due graffi alla stessa altezza. Ci è passato qualcosa di largo e chi lo portava ha dovuto girarlo.»
[se privilegio=imbiancatetti & giri=0] Io (tra sé): «Dal tettuccio di questo banco vedo anche dietro i carri. Quella donna con le due brocche non riuscirà mai a passare di lì.»
// ↓ aggiunta (agganci.txt, riga 293)
[se protagonista=fede_buona & incarico_fede=barca & !visto.mercato] Io (tra sé): «Prima di mezzogiorno devo tornare da Rina. Da qui vedo ancora l’albero del traghetto.»
[se protagonista=fede_buona & incarico_fede=brande & !visto.mercato] Io (tra sé): «Ho lasciato le brande al coperto. Se piove di traverso mi tocca correre giù al molo.»
[se protagonista=fede_neutra & incarico_fede=coperto & !visto.mercato] Io (tra sé): «Tengo il panno sulla faccia che somiglia a Elio. Già due persone mi hanno chiesto di sollevarlo.»
[se protagonista=fede_neutra & incarico_fede=confronto & !visto.mercato] Io (tra sé): «Vicino al suo ritratto Elio ha cominciato a farsi dare del lei anche dagli amici.»
[se protagonista=fede_malvagia & incarico_fede=restituito & !visto.mercato] Io (tra sé): «Ho promesso a Nuto una seconda prova gratis. Da Bastiano vorrei provare con un bicchiere pulito.»
[se protagonista=fede_malvagia & incarico_fede=annotato & !visto.mercato] Io (tra sé): «Ho due cifre nella fodera del taccuino. Prima di venderle voglio sapere quante persone le hanno sentite.»
// ↑ fine aggiunta
? [colore] [se !fe_ago & giri<4] Vado dalla donna che esamina una rete sul bordo della fontana. -> tessa
? [colore] [se !fe_vetro & giri<4] Vado al banco dell’oste, dove ci sono dei bicchieri in fila su un canovaccio bagnato. -> bastiano
? [colore] [se giri<4] Vado dai tre bambini sporchi di calce che prendono pere da una cesta. -> pere
? [colore] [se giri<4] Vado incontro alla donna che attraversa la piazza con due brocche. -> tea_piazza
? [colore] [se protagonista!=fenwald & giri<4] Mi avvicino al vecchio gnomo che sta ascoltando attraverso la porta. -> incontro_fenwald
? [colore] [se protagonista!=sera & giri<4] Chiedo alla donna con un sole ricamato sul petto chi sta cercando. -> incontro_sera
? [colore] [se protagonista!=pizzik & giri<4] Mi fermo a guardare il goblin che gioca con tre bussolotti. -> incontro_pizzik
? [colore] [se classe!=ladro & classe!=chierico & giri<4] Mi avvicino alla nana che discute con il mulattiere. -> incontro_hilde
? [colore] [se (classe=ladro | classe=chierico) & giri<4] Mi avvicino al tavolo dell’uomo che mangia lo stufato a credito. -> incontro_renzo
? [colore] [se protagonista!=kaelos & giri<4] Mi avvicino al tavolo d’angolo dove un dragonide rilegge un contratto. -> incontro_kaelos
? [colore] Mi siedo un momento sul bordo della fontana. -> rintocco
// ↓ aggiunta (agganci.txt, riga 135)
? [colore] [se !visto.fe_stoppini] Vado a vedere perché due donne si contendono una lampada accesa dopo l’alba. -> fe_stoppini
// ↑ fine aggiunta
```

#### `tessa` — Un buco a forma di coltello

*2-mercato.txt, riga 34.* Si arriva da: `mercato`. Porta a: `mercato`.

```text
== tessa | luogo: piazza | titolo: Un buco a forma di coltello
! giri+1
Sul bordo della fontana Tessa Ago tiene un capo della rete sotto il tallone e l’altro sulle ginocchia. Per stenderla tutta, sei braccia da un’estremità all’altra, le basterebbe chiedere aiuto a uno dei suoi quattro figli. Sono lì dietro di lei, tutti e quattro occupatissimi a guardare altrove.
// ↓ aggiunta (agganci.txt, riga 976)
[se credente & divinita=c_lugh] Io (tra sé): «Lugh, tu che sai fare tutti i mestieri, come si tiene ferma una rete così lunga con un piede solo?»
// ↑ fine aggiunta
[se proprio & protagonista=rete] Io (tra sé): «Tessa ferma l’ago. Sul manico delle sue forbici riconosco i fiori della fettuccia.»
Tessa: «Mi tiene quest’angolo, per cortesia? Ecco, se tira un po’ si vede meglio. Guardi dove ho il dito. Lo vede com’è diritto lo strappo?»

Io: «Sembra un taglio. I suoi figli sanno com’è successo?»
Tessa: «Dicono che sia stato un pesce. Intanto sono sette giorni che non escono a pesca. Stamattina, per tenersi occupati, mi hanno aggiustato una porta che si chiudeva benissimo.»
// ↓ aggiunta (agganci.txt, riga 152)
Tessa: «Ho spostato il banco di tre passi e già mi mancano due aghi. Se ne trova uno me lo porti qui. A casa mia seguiamo la Parentela Verde. A Fronda bisogna insegnare la strada nuova anche per una cosa piccola così.»
// ↑ fine aggiunta
Sul fondo della cesta di Tessa, accanto al rocchetto, c’è una pera con un’etichetta cucita alla buccia. Tessa prende il filo e alza gli occhi sul vestito di {nome}.
[se !proprio & protagonista!=pizzik] Tessa: «Aspetti, ha una cucitura che sta cedendo. Già che ho l’ago in mano…»
[se proprio | protagonista=pizzik] Tessa: «Vedo che anche il suo vestito ha bisogno di qualche punto. Già che ho l’ago in mano…»
[se protagonista=sera & !proprio] Tessa: «Quella sopraveste le tira sulla spalla. Guardi, qui i punti sono troppo stretti.»
[se proprio] Tessa: «Al gomito si vede già attraverso la stoffa. Se mi dà la manica adesso, me la cavo con due punti.»
[se protagonista=fenwald & !proprio] Tessa: «Maestro, guardi la tasca. Si sta staccando proprio qui, lungo la cucitura.»
[se protagonista=pizzik & !proprio] Tessa: «Quella toppa l’ha fatta lei? L’ago ha preso appena il bordo. Se ci mette qualcosa in tasca, le cede.»
[se protagonista=kaelos & !proprio] Tessa: «La fibbia sul fianco le ha tagliato la lana. Se la lascia così, alla prossima tappa cede tutta la cucitura.»
[se protagonista=kaelos & !proprio] Io: «Meglio sistemarla subito. Quanto mi costa?»
? [eco] [se !fe_rammendo & privilegio=gente_banco & rammendo=no] «Le tengo il banco mentre finisce il lavoro. Per il mio vestito facciamo alla pari?» -> mercato {rammendo=aiuto}
  Tessa: «Alla pari. Intanto dica a chi chiede che i rammendi li prendo anche domani.»
? [eco] [se privilegio=scrivano & etichetta=0] Avvicino la pera agli occhi e seguo col dito le lettere sbiadite sull’etichetta. -> resta {etichetta=1}
  Io: «Chiede di avvisare Ama Tela a Lastalta se troviamo le pere in mare. Ha scritto piccolo per farci stare anche il nome del paese, lassù in montagna.»
? [eco] [se !fe_rammendo & privilegio=aggiustatutto] Raddrizzo il gancio della sua cesta con due colpi sul bordo della vasca. «Facciamo cambio col rammendo?» -> mercato {rammendo=aiuto}
  Tessa: «Provi a sollevarla. Tiene? Bene, adesso dia qua la manica.»
? [eco] [costa 1 monete] «Allora la ripari. Pago adesso.» -> mercato {rammendo=pagato}
  Tessa: «Ecco. Il filo l’ho tirato due volte. Provi a muovere il braccio.»
? [se !fe_rammendo] [eco] «Se l’aiuto a finire la rete, mi sistema anche il vestito?» -> mercato {rammendo=aiuto}
  Tessa: «Va bene. La tenga un po’ più su. Ecco, così vedo dove finisce lo strappo.»
? [eco] [se privilegio!=scrivano] Noto un’etichetta cucita a una pera. Mi chino a leggerla. -> resta {etichetta=1}
  Io: «C’è scritto: se ci trovate in mare, avvisate Ama Tela a Lastalta. Ma Lastalta è in cima alle montagne.»
  Tessa: «Vorrei scriverle. Guardi che punti regolari ha fatto Ama Tela per fermare l’etichetta.»
? [colore] [se privilegio=gente_rete] «Taglio di lama, e la corda era asciutta. L’hanno fatto a terra.» -> resta
  Tessa posa l’ago. I figli alzano tutti gli occhi verso il campanile. Il più piccolo è il primo a cedere e a voltarsi verso {nome}.
  Tessa: «Allora lei le reti le conosce. Io glielo dico da una settimana, a questi quattro.»
? [colore] «Ha qualche idea di chi possa averla tagliata?» -> resta
  I quattro figli guardano il campanile, tutti insieme.
  Tessa: «No. Ma un taglio così lo faccio col coltello, non con i denti.»
? [colore] Lascio Tessa al suo rammendo. -> mercato
// ↓ aggiunta (agganci.txt, riga 653)
? [eco] [se !fe_rammendo & !fe_ago] [animo male] [colpa mestieri lieve] Faccio segno al cliente che ritira la giacca di pagare me. «L’orlo gliel’ho rifatto io.» -> mercato {fe_rammendo=1, monete+1, ira_fatto=rammendo}
  Tessa: «E l’ago lo tiene coi denti come me? Stasera le porto il conto.»
? [svolta] [se !fe_ago & (allineamento=legale_malvagio | allineamento=neutrale_malvagio | allineamento=caotico_malvagio)] [animo male 2] [colpa mestieri grave] Spezzo l’ago grande di Tessa. «Ora mi fa gratis il rammendo o passo a quelli piccoli.» -> mercato {fe_ago=1, ira_fatto=ago}
  Tessa chiude la cesta e chiama il cordaio. «Tu hai visto. Alla prima paga mi fai avere cinque monete per gli aghi. La barca da me questa gente se la scorda.»
// ↑ fine aggiunta
```

#### `bastiano` — Ventiquattro bicchieri

*2-mercato.txt, riga 72.* Si arriva da: `mercato`. Porta a: `mercato`.

```text
== bastiano | luogo: piazza | titolo: Ventiquattro bicchieri
! giri+1
Il banco di Bastiano, l’oste, dà sulla piazza. Fra la gente che si appoggia per ordinare e quella che aspetta il resto, lui riesce a tenere libera una striscia di legno per una fila di bicchieri.
[se ha.cucchiaino_sale] Bastiano: «La chiave della quattro me la ridà quando riparte. Prima non mi serve.»
[se razza=goblin] Bastiano continua a parlare con un avventore e leva i cucchiai dal banco.
[se razza=dragonide | razza=tiefling | razza=mezzorco] Bastiano (a gran voce): «Buongiorno! Venga pure, qui al banco c’è posto!»
[se razza=halfling | razza=nano | razza=gnomo] Bastiano accosta col piede una cassetta della frutta, senza alzare lo sguardo.
[se ronzio=rotto | ronzio=lezione] Bastiano: «Ventitré bicchieri. Stamattina ne avevo ventiquattro. Ora mi tocca comprarne un altro.»
[se guanti=voce] Bastiano: «Lei cerca la signora con i guanti. Me l’hanno detto al banco delle uova.»
[se protagonista=kaelos & firma=voce] Bastiano: «Al banco delle spezie parlano già della sua lettura ad alta voce. Il mercante non ha ancora pagato la tassa del carro.»
[se protagonista=kaelos & firma=voce] Io: «La clausola era scritta in chiaro. Io ho letto il testo.»
[se protagonista=kaelos & firma=corretta] Bastiano: «Il mercante ha lasciato detto che cerca un garante che non tocchi i suoi fogli. Se torna a protestare per la correzione, cosa gli dico?»
[se protagonista=kaelos & firma=corretta] Io: «Se vuole un arbitro, gli dia il nome di un notaio.»
[se protagonista=kaelos & firma=pagata] Bastiano: «Mi ha detto il garzone che lei ha chiuso la quietanza di tasca propria. Da queste parti non capita spesso.»
[se protagonista=kaelos & firma=pagata] Io: «Per due monete avrei dovuto lasciare che ci rimettesse il ragazzo?»
// ↓ aggiunta (agganci.txt, riga 155)
Bastiano: «La coppa col dado la lasci lì. Me l’ha portata un vetraio di fuori che prega Tymora prima di scommettere. La vuole sempre davanti quando gioca. Io invece voglio vedere i soldi.»
// ↑ fine aggiunta

Io: «Come mai li tiene così distanti, quei bicchieri?»
Bastiano: «È una settimana che di sera cominciano a vibrare. Fanno un ronzio che lo sente fin nei denti. Se non ci metto un canovaccio bagnato sotto e un dito di spazio in mezzo, si rompono tutti.»
Io: «E sa da cosa dipende?»
Bastiano: «Sono i topi.»
[se privilegio=teatrante] Io (tra sé): «Prima di dire “topi” ha preso fiato e guardato il pubblico. Qualcuno deve aver riso, la prima volta.»
? [colore] [se privilegio=campanaro] «Ha provato a tenere un bicchiere per il piede mentre gli altri suonano?» -> resta
  Bastiano: «Sì. Se stringo piano lo sento meglio. Se stringo forte, poi mi tocca spazzare.»
? [colore] [se privilegio=garante_carovane] «Sono tutti dello stesso vetraio? Quelli in fondo sembrano diversi.» -> resta
  Bastiano: «Quelli li ho comprati l’anno scorso. Si riconoscono dal piede. Se se ne rompe uno, mi costa il doppio.»
? [colore] [se privilegio=aggiustatutto] Blocco col sughero la gamba corta del banco. -> resta
  Bastiano: «Ora almeno se cade un bicchiere so che la colpa è dei topi.»
? [colore] «Da quando i topi ronzano?» -> resta
  Bastiano posa la bottiglia e spinge avanti un bicchiere con un dito.
  Bastiano: «È una settimana che fanno quel rumore. Se ha una spiegazione migliore dei topi, la ascolto volentieri.»
? [eco] «Scommettiamo. Il primo a cadere sarà il primo della fila.» -> mercato {scommessa=primo}
  Bastiano: «Sono fermi da stamattina. Ci sto per una moneta.»
? [eco] «Scommettiamo. Il primo a cadere sarà l’ultimo in fondo.» -> mercato {scommessa=ultimo}
  Bastiano: «Quello è il più pesante. Se vuol puntare proprio su quello, facciamo una moneta.»
? [eco] Appoggio un dito sull’orlo di un bicchiere e aspetto. -> mercato {bicchieri=1}
  Il vetro non vibra. Per un istante {nome} crede di sentire una voce alle proprie spalle e si volta.
  Io: «Ha sentito anche lei? Mi sembrava che qualcuno mi chiamasse.»
? [colore] [se razza=goblin] «I cucchiai li avevo già contati. Sono undici.» -> resta
  Bastiano: «Dieci, undici. Aspetti. Da questa parte, con le maniche bene in vista.»
? [colore] [se classe=guerriero] «Se le serve una mano a tenere a bada gli avventori, posso fermarmi stasera.» -> resta
  Bastiano: «Mio cognato resta fino a chiusura. Se stasera mi tocca mandarlo a casa, quanto mi prende per una mano?»
? [colore] Chiedo qualcosa da bere e faccio cenno di segnare sul conto. -> mercato
  Bastiano: «Vada pure. Il bicchiere lo segno per la prossima volta.»
// ↓ aggiunta (agganci.txt, riga 659)
? [eco] [se !fe_banco & !fe_vetro] [animo male] Faccio ballare il banco col ginocchio e chiedo un boccale gratis per fermarlo. -> mercato {fe_banco=1}
  Bastiano: «Le lascio il fondo della caraffa. Quando ha finito mi libera anche il ginocchio.»
? [svolta] [se !fe_vetro & allineamento=caotico_malvagio] [animo male 2] [animo caos] [colpa mestieri grave] Per il gusto di sentirli andare in pezzi spingo giù dal banco la fila di bicchieri davanti a me. -> mercato {fe_vetro=1, ira_fatto=vetro}
  Bastiano sposta il cane dietro il banco. «Fuori. Quando arriva il vetraio gli dice lei dove prendere le dieci monete.»
// ↑ fine aggiunta
```

#### `pere` — I tetti imbiancati

*2-mercato.txt, riga 116.* Si arriva da: `mercato`. Porta a: `mercato`.

```text
== pere | luogo: piazza | titolo: I tetti imbiancati
! giri+1
Accanto alle ceste dei pescatori tre bambini si dividono le pere ripescate in mare. Due le infilano sotto la camicia. La terza, una bambina sporca di calce fino alle orecchie, ne tiene una alta sopra il naso di un cane.

La bambina si accorge di {nome} e indica i tetti.
Bambina: «Vedi? Li facciamo bianchi così dalle isole sanno dove calare le ceste. Ma quest’anno le pere sono finite tutte in mare!»
Il cane si volta verso chi arriva.
? [eco] [se privilegio=gente_banco] «Una pera per assaggio? Se mi piace ti mando i clienti.» -> mercato {+pera}
  Bambina: «Allora prendi quella grossa. E quando la mangi mettiti dove ti vedono.»
? [colore] [se privilegio=gente_rete] «Le avete raccolte dove gira la corrente, dietro il molo?» -> resta
  Bambina: «Sì. Tu come fai a saperlo? Da qui si vede solo quando l’acqua è bassa.»
? [eco] [se privilegio=cresciuto_strada] Mi accovaccio vicino al cane. «Fate a metà anche con chi passa di qui per la prima volta?» -> mercato {+pera}
  Bambina: «Questa la puoi tenere intera. Il cane ha già mangiato la mia metà.»
? [colore] [se privilegio=cuoco_bordo] Annuso una pera vicino al picciolo. «Scommetto che sotto il sale è dolce.» -> resta
  Bambina: «Lì sì. Dalla parte dove ha battuto sul molo sa un po’ di barca.»
? [eco] [se privilegio=mandriano] Faccio annusare al cane il dorso della mano e aspetto che si avvicini. -> mercato {+pera}
  Il cane posa una pera ai piedi di {nome}.
  Bambina: «Puoi prenderla. A lui piace solo andare a cercarle.»
? [eco] [se privilegio!=mandriano & privilegio!=gente_banco & privilegio!=cresciuto_strada] Chiedo una pera e me la metto in tasca. -> mercato {+pera}
  Bambina: «Mangiala prima di sera. Io ieri ne ho mangiata una a letto e sono rimasta sveglia a pensare finché ha fatto giorno.»
? [eco] Mi faccio insegnare a impastare la calce. -> mercato {calce=1}
  Bambina: «Mettici ancora un po’ d’acqua. Ah, aspetta, ne hai messa troppa.»
  [se razza=goblin | razza=elfo | razza=mezzelfo] Bambina: «Aspetta, non muoverti. Voglio vedere se queste orecchie sono vere.»
  [se razza=goblin | razza=elfo | razza=mezzelfo] La bambina tocca entrambe le orecchie di {nome} con le mani sporche di calce.
  [se razza=goblin | razza=elfo | razza=mezzelfo] Bambina: «Ma allora sono vere! Guarda, adesso sono tutte e due bianche!»
  [se razza!=goblin & razza!=elfo & razza!=mezzelfo] Bambina: «Girati. Ci metto la mia mano così si sa che l’abbiamo fatta insieme. Adesso hai la schiena bianca.»
? [colore] Ne assaggio una. -> resta
  Io: «È salata.»
  Bambina: «È di mare.»
? [colore] [se razza=dragonide | razza=tiefling] «Perché mi guardi così?» -> resta
  Bambina: «Aspetto di vedere se sai fare il fuoco. Lo sai fare?»
? [colore] [se protagonista=kaelos] «Quanto chiedi per una di quelle pere?» -> resta
  Bambina: «Una moneta.»
  Io: «Ti ringrazio. Per il momento non ne prendo.»
? [colore] «E se quest’anno le ceste non scendono?» -> resta
  Bambina: «Li lasciamo bianchi. Tanto prima o poi piove.»
? [colore] Saluto la bambina. Poi, per correttezza, il cane. -> mercato
```

#### `tea_piazza` — Due brocche

*2-mercato.txt, riga 154.* Si arriva da: `mercato`. Porta a: `mercato`.

```text
== tea_piazza | luogo: piazza | titolo: Due brocche
// ↓ aggiunta (agganci.txt, riga 158)
Una vecchia tende una scodella alla donna delle brocche. «Tre sorsi per la festa di Nara, Bel e Sima?»
Tea: «Oggi ho due brocche per ventuno persone. Se domani riesco a portarne tre, la prima la dividete come volete.»
// ↑ fine aggiunta
! giri+1
A metà della piazza Tea, che lavora all’ospizio del porto, deve fermarsi. Ha una brocca piena per mano e davanti a lei due carri si sono messi di traverso. Tessa, la donna che rammenda le reti alla fontana, le libera un posto sulla pietra per posare il carico.
Tessa: «Tea, siediti un momento. Quanti malati avete adesso?»
Tea: «I letti sono venti e stanotte ho dovuto metterne due nello stesso letto, uno ai piedi dell’altro. E c’è il vecchio in fondo che continua a chiamarmi. Dice “ascolta” e appena mi chino per sentire sta zitto.»
? [eco] [animo bene] [se privilegio=accolito] «Se vuole fermarsi un momento, le tengo io le brocche.» -> resta {fiducia_tea+1}
  Tea: «Grazie, ne ho proprio bisogno. Mi chiamano tutti insieme e sono così stanca che a volte non capisco nemmeno chi mi cerca.»
? [colore] [se privilegio=mani_corsia] «Appoggi il peso sul fianco. Così un braccio resta libero.» -> resta
  Tea: «E con quello apro la porta. Mi fa vedere come cambia lato senza posarle?»
? [eco] [animo bene] «Dia qua, le porto io le brocche fino all’ospizio.» -> mercato {brocche_tea=1}
  Io: «Questa brocca ha il fondo pulito. Come mai l’altra è sporca, bagnata fuori e sa di fango?»
  Tea: «L’ho posata sull’argine per riprendere fiato. Ecco la porta dell’ospizio, adesso ce la faccio da sola. Grazie.»
? [colore] «Da quanto tempo non dorme?» -> resta
  Tea: «Da martedì, credo.»
  Tea: «Aspetti. Sì, martedì. Mi riprendo le brocche.»
? [colore] [se protagonista=sera] «Posso darle una benedizione.» -> resta
  Tea: «Intanto mi regge una brocca, per favore?»
? [colore] [se protagonista=fenwald] «Venti letti e ventuno malati. Chi sta in due?» -> resta
  Tea: «I due più magri. Adesso si danno fastidio e hanno ripreso a lamentarsi. È un buon segno.»
? [colore] [se protagonista=kaelos] «Se manca un letto, chi firma la consegna dei nuovi?» -> resta
  Tea: «Nessuno. Mi servono quarantotto monete, e i conti li so già fare.»
? [colore] [se classe=ladro] «Quanto vale una brocca vuota?» -> resta
  Tea: «Vuota non mi serve. Piena ci faccio bere un malato.»
? [colore] [se classe=guerriero] «All’ospizio serve qualcuno per i pesi?» -> resta
  Tea: «Venga pure. Ci sono venti letti e per rifarne certi devo spostare chi ci dorme.»
? [colore] La lascio passare. -> mercato

// ---------- I COMPAGNI ----------
```

#### `incontro_fenwald` — La maniglia

*2-mercato.txt, riga 182.* Si arriva da: `mercato`. Porta a: `mercato`.

```text
== incontro_fenwald | luogo: piazza | titolo: La maniglia
! giri+1
Alla porta del magazzino delle reti un vecchio gnomo tiene premuto il fondo di un bicchiere contro la maniglia di bronzo. Per arrivare ad appoggiare l’orecchio all’orlo del bicchiere deve stare in punta di piedi. Sulla manica della veste indaco una macchia d’inchiostro copre metà delle stelle ricamate.
Fenwald: «Sento un ronzio. Se stacco il bicchiere dal metallo smette. Ah, mi perdoni. Fenwald Quillbrand, bibliotecario in pensione. Per caso ha visto una matita?»
La maniglia vibra di nuovo. Fenwald si stacca appena in tempo per riprendere il bicchiere.
? [eco] [se matita=no] «Ce l’ha dietro l’orecchio.» -> resta {matita=detta, fiducia_fenwald+1}
  Fenwald: «Come, dietro l’orecchio? Ah. La ringrazio, è da stamattina che la cerco.»
? [eco] [se matita=no] Gli indico una matita per terra, diversa dalla sua. -> resta {matita=altra}
  Fenwald: «Va bene anche questa. Anzi, scrive subito.»
  Io: «Adesso ne ha una di scorta. L’altra è dietro l’orecchio.»
? [colore] «Che cosa cerca, a Brel?» -> resta
  Fenwald: «Cerco un libro. L’hanno preso dalla biblioteca dove lavoravo. E insieme al libro è sparito un vaso di menta.»
? [colore] [se classe=ladro] «Vuole che provi ad aprire la porta?» -> resta
  Fenwald: «È già aperta, guardi. Mi pare che ronzi la placchetta. Potrebbe esserci di mezzo un incantesimo.»
? [colore] [se protagonista=pizzik] «Se il rumore viene da sotto, so a chi chiedere. Lei sa seguirlo? Io cerco un lavoro a Sottoporto. Mi accompagna fin dove si sente?» -> mercato {entra fenwald}
  Fenwald: «Volentieri. Cerco un libro sparito dalla Torre. Se sa a chi chiedere anche di quello, meglio.»
? [colore] [se protagonista=sera] «Cerco una pellegrina. Mi aiuta a chiedere ai banchi? Posso cercare chi ha sentito il ronzio.» -> mercato {entra fenwald}
  Fenwald: «Volentieri. Già che ci siamo chiedo anche di un libro sparito dalla biblioteca dove lavoravo.»
? [colore] [se protagonista=kaelos] «Alla biblioteca avevate libri sui patti? Vorrei scioglierne uno prima della scadenza.» -> resta
  Fenwald: «Ne avevamo uno scaffale intero. Di patti sciolti prima del tempo, che io ricordi, nessuno. Però non li ho letti tutti.»
  Io: «Allora una possibilità c’è.»
? [colore] [se protagonista=kaelos] «Mi accompagna a controllare questo ronzio? In cambio, se ha qualcosa in draconico, glielo leggo io.» -> mercato {entra fenwald}
  Fenwald: «Accordo equo. Cioè, mi conviene molto.»
? [colore] Lo lascio alla sua maniglia. -> mercato
```

#### `incontro_pizzik` — Tre bussolotti

*2-mercato.txt, riga 207.* Si arriva da: `mercato`. Porta a: `pizzik_trucco`, `mercato`.

```text
== incontro_pizzik | luogo: piazza | titolo: Tre bussolotti
! giri+1
Sul banco di un goblin passano di mano in mano tre bussolotti di legno. Il pubblico si sposta a destra e a sinistra per seguire la pallina. Pizzik aspetta che tutti abbiano scelto da che parte stare e scambia di nuovo i bussolotti.
Pizzik: «Dov’è la pallina? Una moneta a tentativo! Il signore di prima ha indovinato. Dov’è finito? Ah, è andato a comprarsi un cavallo.»
[se protagonista=sera] I bussolotti rallentano.
[se protagonista=sera] Pizzik: «Viene dal santuario? Una moneta a tentativo anche per lei, regole uguali per tutti.»
[se protagonista=kaelos] Io (tra sé): «Un tavolo da gioco senza registro. Lo tengo d’occhio come un debitore in ritardo.»
[se protagonista=kaelos] Pizzik: «Il signore con le squame vuole puntare? Da lei prendo anche due monete alla volta.»
? [eco] «La pallina ce l’hai in mano.» -> pizzik_trucco {bussolotti=scoperto, fiducia_pizzik+1}
  Pizzik: «Piano, che sentono gli altri. Pizzik Morrowsell.»
? [eco] [costa 1 monete] Punto sul bussolotto di mezzo. -> pizzik_trucco {bussolotti=perso}
  Pizzik solleva prima il bussolotto di mezzo, poi gli altri due. Sotto sono vuoti.
  Pizzik: «Visto? Non avevi nemmeno sbagliato. Pizzik Morrowsell.»
? [colore] «A Sottoporto queste cose si fanno ancora?» -> pizzik_trucco
  Pizzik: «Laggiù preferiscono le carte. Io resto qui per un po’. È più asciutto.»
? [colore] [se protagonista=sera] «Un mestiere onesto non le interessa?» -> pizzik_trucco
  Pizzik: «Ne ho provati due. Nel primo rubava il padrone.»
? [colore] Passo oltre, con una mano sulla borsa. -> mercato
  Pizzik: «Quella è la mano giusta! Tasca sbagliata, però!»
```

#### `pizzik_trucco` — La pallina

*2-mercato.txt, riga 227.* Si arriva da: `incontro_pizzik`. Porta a: `mercato`.

```text
== pizzik_trucco | luogo: piazza | titolo: La pallina
Pizzik impila i bussolotti. La pallina gli cade sul banco e lui la ferma col mignolo.
? [colore] [se protagonista=fenwald] «Mi fa vedere come la nasconde?» -> mercato {entra pizzik}
  Pizzik: «Senti qua.»
  Pizzik batte un bussolotto sul banco con la destra. Con la sinistra si chiude la pallina nel palmo.
  Io: «Guardavo il bussolotto. Alla Torre facevamo scattare un fermo per distrarre chi apriva il sigillo. Da stamattina mi distrae una maniglia che ronza.»
  Pizzik: «Ronza? Ho sentito ronzare una cassa mentre la portavano giù a Sottoporto.»
  Io: «Mi accompagna? Vorrei sentire se è lo stesso rumore.»
  Pizzik: «Ti porto alla scala. Se capisci che cosa c’è nella cassa, magari mi pagano per la dritta.»
? [colore] [se protagonista=sera] «Mi insegna come la nasconde?» -> mercato {entra pizzik}
  Pizzik: «Senta qua.»
  Pizzik batte un bussolotto sul banco con la destra. Con la sinistra si chiude la pallina nel palmo.
  Io: «Basta un colpo e guardo dalla parte sbagliata. Se hanno fatto così al santuario, capisco come hanno aperto la teca senza farsi vedere.»
  Pizzik: «Una teca? Il tipo delle spugne conosce gente che apre serrature. Posso indicarle il banco.»
  Io: «Mi accompagna? Gli chiedo anche della pellegrina che sto cercando.»
  Pizzik: «Va bene, se parla lei. Con me vuole parlare solo di soldi.»
? [colore] [se protagonista=kaelos] «Una moneta a tentativo e da me ne prenderebbe due. Ha un debito da pagare?» -> mercato {entra pizzik}
  Pizzik: «Non è un debito. Be’, sono duecento monete.»
  Io: «Da dieci giorni non sento più una voce nei pozzi. Vorrei chiedere a Sottoporto se qualcuno sa perché. Mi accompagna?»
  Pizzik: «Se il conto lo paga lei, le indico la scala.»
  Io: «Una giornata alla volta. In fede, niente anticipi.»
? [colore] Passo oltre. -> mercato
```

#### `incontro_hilde` — Undici monete e una poesia

*2-mercato.txt, riga 250.* Si arriva da: `mercato`. Porta a: `mercato`.

```text
== incontro_hilde | luogo: piazza | titolo: Undici monete e una poesia
! giri+1
[se proprio & classe=guerriero & visto.inizio_pizzik] Io: «Hilde! Siamo arrivati dopo tre giorni di strada e ha già ripreso a scaricare.»
Al banco del mulattiere Hilde Brunagor, una nana, scarica dal mulo due sacche di bende. La prima viene via subito, la seconda resta impigliata nella cinghia e il mulo si sposta di lato. Hilde saluta in nanico la persona più vicina e le chiede con un cenno di tenere la sacca.
Hilde: «Dammi una mano, che il mulattiere ha paura di sporcarsi. Queste bende vanno all’ospizio del porto. L’ho aperto coi soldi del mio funerale e sono tre settimane che giro in cerca di altri soldi per tenerlo aperto.»
Hilde: «A Valdoro ho bussato a ventidue case, con tanto d’inchino. Ho rimediato undici monete e una poesia. Prendi il sacco da sotto. Piega le ginocchia, così.»
[se razza=nano] Io: «Quel saluto in nanico lo usavamo in famiglia. Era tanto che non lo sentivo.»
[se razza=nano] Hilde: «Allora sai anche cosa si fa in famiglia quando uno scarica il mulo. Si prende l’altro sacco.»
? [eco] [animo bene] [costa 1 monete] Metto una moneta nel forziere. -> resta {obolo=1, fiducia_hilde+1}
  Hilde: «La segno sotto Brel. Una moneta, e ho fatto meno fatica che a Valdoro.»
? [eco] «E la poesia com’è?» -> resta {poesia=1}
  Hilde: «Ce l’ho nel grembiule. Senti come comincia, con quella rondine che sta male.»
  Hilde: «Alla terza riga la rondine respira a fatica. Secondo me aveva la polmonite, ma chi ha scritto la poesia non se n’è accorto.»
? [colore] [animo bene] «Porto io un sacco. All’ospizio vorrei chiedere della febbre.» -> mercato {entra hilde}
  Hilde: «Prendi quello delle bende. Ti presento Tea.»
? [colore] «Ha già visto l’ospizio?» -> resta
  Hilde: «Sono arrivata adesso. Prima le bende. Se entro a mani vuote Tea, la ragazza che cura i malati, mi chiede se ho mangiato, e poi non mi racconta niente.»
? [colore] [se protagonista=fenwald] «Che cosa pensa di questa febbre?» -> resta
  Hilde: «Aria di palude. L’ho detto dal primo giorno.»
  Io: «Alla Torre lo dicevo con la stessa sicurezza. Ha visto da dove viene l’aria?»
? [colore] [se protagonista=kaelos] «Lei cerca fondi senza garanti. Quante firme le servono?» -> resta
  Hilde: «Mi bastano monete buone e due braccia. Le firme le metto io sul registro.»
? [colore] [se proprio & classe=guerriero & visto.inizio_pizzik] «Tre giorni, e la poesia non me l’ha detta.» -> resta
  Hilde: «Avevi già il forziere sulla schiena. C’è un limite a quello che si può chiedere.»
? [colore] Piego le ginocchia come mi ha mostrato Hilde, l’aiuto a mettere giù il sacco e la saluto. -> mercato
```

#### `incontro_sera` — Una signora con i guanti

*2-mercato.txt, riga 276.* Si arriva da: `mercato`. Porta a: `mercato`.

```text
== incontro_sera | luogo: piazza | titolo: Una signora con i guanti
! giri+1
Una donna dai capelli d’argento ripete la stessa domanda a ogni banco. Sulla sopravveste ha un sole ricamato e sugli stivali la polvere di parecchie miglia di strada. Al banco delle uova le indicano due vicoli diversi. Lei si volta e fissa gli occhi dorati su {nome}.
Sera: «Forse lei mi può aiutare. Cerco una pellegrina che portava guanti neri. È passata di qui dieci giorni fa. Io vengo dal santuario di Santa Maren e… mi dispiace, più di questo non posso dirle.»
[se protagonista=kaelos] Io: «Mi scusi per il disturbo.»
[se protagonista=kaelos] Io (tra sé): «Le ho chiesto scusa prima ancora di sapere il suo nome. Mi scotta il palmo sinistro.»
[se protagonista=kaelos] Sera: «È molto cortese. Di solito mi guardano prima i capelli e poi mi mandano altrove.»
? [eco] [se protagonista=kaelos] «Le do una mano a chiedere ai banchi. Se sente parlare di un patto o di una voce nei pozzi, mi avvisi.» -> mercato {guanti_sera=1, fiducia_sera+1, entra sera}
  Sera: «Mi chiamo Sera Lumenne. Le devo la mia parola: se sento qualcosa, glielo riferisco.»
  Io: «Basta la parola. Grazie.»
? [eco] [se protagonista=fenwald] «Le do una mano a cercarla ai banchi. Può chiedere anche di un libro della Torre?» -> mercato {guanti_sera=1, fiducia_sera+1, entra sera}
  Sera: «Mi chiamo Sera Lumenne. Grazie. Gli altri mi hanno chiesto tutti perché. Va bene, chiedo del libro.»
? [eco] [se protagonista=pizzik] «Cerchiamola ai banchi. Già che ci sono chiedo se qualcuno cerca una mano.» -> mercato {guanti_sera=1, fiducia_sera+1, entra sera}
  Sera: «Mi chiamo Sera Lumenne. Grazie. Al banco delle uova cercavano un facchino. Cominciamo da lì?»
? [colore] «Perché la cerca?» -> resta
  Sera: «Le ho detto che non posso.»
  Sera abbassa gli occhi sulle mani.
? [colore] [se protagonista=pizzik] «Quanto paga, se la trovo?» -> resta
  Sera: «Se la vede, mi faccia la cortesia di avvisarmi. Una ricompensa non gliela posso promettere.»
  Io: «Di solito per una notizia così mi pagano. Se cambia idea, sa dove cercarmi.»
? [eco] [se protagonista=pizzik] «C’è un tale che vende spugne davanti a una scala. La accompagno, ma chieda lei. Con me parla solo del mio debito.» -> mercato {guanti_sera=2, fiducia_sera+1, entra sera}
  Sera: «Quello delle spugne. Va bene. Chiedo della pellegrina e sento se ha un lavoro da offrirle.»
? [colore] [se protagonista=fenwald] «Guanti di che stoffa?» -> resta
  Sera: «Di velluto nero. Li aveva ancora quando è tornata con la candela in mano.»
? [colore] «Mi dispiace, non l’ho vista.» -> mercato
  Sera: «Grazie lo stesso.»
```

#### `incontro_renzo` — Stufato

*2-mercato.txt, riga 303.* Si arriva da: `mercato`. Porta a: `mercato`.

```text
== incontro_renzo | luogo: piazza | titolo: Stufato
! giri+1
[se borsa=no] Al tavolo vicino alla porta dell’osteria, Renzo Calvani mangia lo stufato con una mano e tiene l’altra vicino alla spada. Dall’altro capo della sala Bastiano, l’oste, gli mostra il conto. Renzo alza il sopracciglio segnato da una cicatrice e fa cenno di aggiungerci anche il pane.
[se borsa=resa | borsa=vantata | borsa=aggiunta] Renzo Calvani sposta la borsa sull’altro fianco e accosta uno sgabello col piede.
[se borsa=rimessa] Io (tra sé): «Renzo Calvani tiene la borsa davanti al piatto. Ha guardato dalla mia parte senza riconoscermi.»
[se borsa=scoperta] Renzo Calvani copre la borsa con una mano e continua a mangiare.
[se borsa=vuota] Renzo: «Renzo Calvani. Aspetta. Mi mancano due monete.»
Un avventore ride vicino alla porta. Renzo si volta e posa il cucchiaio.
Renzo: «Per un attimo ho creduto fosse lui. Cerco uno che ha sempre la battuta pronta. Se lo incontri, tieni d’occhio la borsa. Mentre tu ridi lui ti conta i soldi.»
? [eco] «Com’è fatto?» -> resta {uomo_renzo=1, fiducia_renzo+1}
  Renzo: «Magro. Si fa voler bene in fretta. Una notte era di guardia mentre noi quaranta dormivamo.»
  Renzo torna al piatto e mangia in silenzio.
? [eco] [animo legge] [se borsa=vuota] [costa 2 monete] «Queste le ho trovate per terra.» -> resta {borsa=resa, fiducia_renzo+1}
  Renzo: «Per terra.»
  Io: «Per terra proprio vicino alla tua cintura.»
? [colore] [se classe=ladro] «Io vado a cercare lavoro ai banchi. Vieni? Ti aiuto a tenere d’occhio chi passa.» -> mercato {entra renzo}
  Renzo: «Va bene. Dammi il tempo di finire lo stufato.»
? [colore] [se classe=ladro] «Io faccio ridere tutti. È un problema?» -> resta
  Renzo: «Dipende. Mentre ridono, tu dove tieni le mani?»
? [colore] «Hai l’aria di uno che comanda.» -> resta
  Renzo: «Comandavo.»
  Il cucchiaio si ferma a mezz’aria, poi riparte.
? [colore] [se classe=chierico] «Vuole che preghi per qualcuno?» -> resta
  Renzo: «Ci sono quaranta nomi. Se hai tempo, te li dico.»
  Renzo: «Ci vuole un po’. Prendi, c’è mezzo pane.»
? [colore] [se classe=chierico & protagonista=sera] «Ti ascolto mentre cerchiamo il tuo uomo. Tu mi dai una mano a chiedere della pellegrina?» -> mercato {entra renzo}
  Renzo: «Sì. Di lei chiediamo al banco del pane.»
? [colore] [se classe=chierico & protagonista!=sera] «Ti ascolto mentre cerchiamo il tuo uomo. Vieni con me fra i banchi?» -> mercato {entra renzo}
  Renzo: «Prima il pane. Se è a Brel, a quest’ora è lì.»
? [colore] Mi scuso, avevo scambiato il tavolo. -> mercato
```

#### `incontro_kaelos` — Il garante d’angolo

*2-mercato.txt, riga 334.* Si arriva da: `mercato`. Porta a: `mercato`.

```text
== incontro_kaelos | luogo: piazza | titolo: Il garante d’angolo
! giri+1
Al tavolo d’angolo dell’osteria un dragonide dalle scaglie di bronzo rilegge una ricevuta. Tiene il segno con la punta della penna. Quando l’ombra di {nome} cade sul foglio, lui sposta la custodia delle mappe dallo sgabello accanto al suo.
Kaelos: «Kaelos Ardhane. Garante di carovane. Se cerca un posto, quello di fianco è libero.»
[se razza=dragonide] Kaelos: «Non ne vedo molti sulla costa. Si sieda pure.»
? [colore] «Che cosa fa un garante di carovane?» -> resta
  Kaelos: «Metto la firma su un carico. Se la merce si perde, pago io. Questa è arrivata all’alba e a Brel il mio lavoro sarebbe finito.»
  Kaelos: «Prima di ripartire vorrei sciogliere un patto. Il guaio è che da dieci giorni chi l’ha stretto con me non risponde più.»
? [colore] [se lingua.draconico] «Gli appunti sul margine sono in draconico?» -> resta
  Kaelos: «Sì. Di solito i mercanti non li sanno leggere, e io posso scrivere quello che penso di loro.»
  Kaelos gira la ricevuta dall’altra parte.
? [colore] [se presente.renzo] «Lei e Renzo vi conoscete?» -> resta
  Kaelos: «Solo di vista, mangiamo nella stessa osteria. Sa a memoria quanto deve all’oste. Per uno del mio mestiere è un buon segno.»
? [eco] [se protagonista=fenwald] «Cerco un libro rubato alla Torre di Cinderwick. Parla di una città sprofondata qui al largo. Forse è arrivato a Brel con una carovana. Mi aiuta a chiedere ai banchi?» -> mercato {entra kaelos, fiducia_kaelos+1}
  Kaelos: «Con la mia non viaggiavano libri. Però mi si è scaldato il palmo mentre parlava di quella città.»
  Kaelos si guarda la mano sinistra, poi la richiude.
  Kaelos: «Va bene. Le tengo il passo fino al tramonto. In fede, niente promesse oltre la piazza.»
  Kaelos raccoglie la custodia delle mappe e chiude il sigillo nella tasca interna.
? [eco] [se protagonista=sera] «Cerco una pellegrina con i guanti neri. È passata di qui dieci giorni fa. Lei conosce chi viaggia: mi aiuta a chiedere ai banchi?» -> mercato {entra kaelos, fiducia_kaelos+1}
  Kaelos: «Dieci giorni. Anch’io aspetto una risposta da dieci giorni. Mi si è scaldato il palmo mentre parlava.»
  Kaelos si guarda la mano sinistra, poi la richiude.
  Kaelos: «Va bene. Le tengo il passo fino al tramonto. In fede, niente promesse oltre la piazza.»
  Kaelos raccoglie la custodia delle mappe e chiude il sigillo nella tasca interna.
? [eco] [se protagonista=pizzik] «Alla gilda di Sottoporto dovevo cinquanta monete. Adesso ne vogliono duecento. Lei che se ne intende, mi accompagna a sentire perché?» -> mercato {entra kaelos, fiducia_kaelos+1}
  Kaelos: «Da cinquanta a duecento. Vorrei leggere che cosa le hanno fatto firmare. Mi si è scaldato il palmo mentre parlava.»
  Kaelos si guarda la mano sinistra, poi la richiude.
  Kaelos: «Va bene. Le tengo il passo fino al tramonto. In fede, niente promesse oltre la piazza.»
  Kaelos raccoglie la custodia delle mappe e chiude il sigillo nella tasca interna.
? [colore] Lo lascio alle sue carte. -> mercato
  Kaelos: «Buona giornata. Se le serve una firma, sa dove trovarmi.»
```

### 3-fontana.txt

#### `rintocco` — Il primo rintocco

*3-fontana.txt, riga 3.* Si arriva da: `mercato`. Porta a: `fontana`.

```text
== rintocco | luogo: piazza | titolo: Il primo rintocco | perla
Sul bordo della fontana Tessa, la rammendatrice, posa l’ago sulla pietra. L’ago si mette a girare da solo. Lei lo ferma con due dita. Appena lo lascia, l’ago fa un altro mezzo giro e si ferma con la punta verso il mare.
// ↓ aggiunta (agganci.txt, riga 973)
[se credente & divinita=e_bastet] Io (tra sé): «Bastet, il gatto del cordaio dev’essersi accorto di qualcosa prima di tutti. Dove si sarà cacciato?»
// ↑ fine aggiunta

[se fe_vetro] Bastiano ha appena messo in fila i bicchieri di riserva sul canovaccio bagnato. Vibrano e scivolano. Il primo si rompe sul selciato. Un rintocco lungo e profondo riempie la piazza. Un cane si rifugia sotto un carro.
[se !fe_vetro] Al banco dell’oste i bicchieri vibrano così forte che scivolano sul canovaccio bagnato. Il primo della fila si rompe sul selciato. Prima che Bastiano possa afferrare gli altri, un rintocco lungo e profondo riempie la piazza. Un cane si rifugia sotto un carro.
// ↓ aggiunta (agganci.txt, riga 301)
[se protagonista=fede_buona] Io (tra sé): «Con questo fracasso dal molo crederanno che li chiami per partire.»
[se protagonista=fede_neutra] Io (tra sé): «Mi si è rovesciata la cassetta. Per fortuna Elio ha legato bene il manico.»
[se protagonista=fede_malvagia] Io (tra sé): «Alla Triglia per sentirlo così forte avrebbero dovuto suonare dentro il bicchiere.»
// ↑ fine aggiunta
[se proprio & protagonista=campana] Io (tra sé): «È la nota che ho sentito prima delle cinque. Ora so che la sentono anche gli altri.»
[se proprio & protagonista=corsia] Io (tra sé): «Anche all’ospizio il vetro è su un ripiano sopra i letti. Spero che qualcuno lo tolga di lì.»
[se proprio & protagonista=miniera] Io (tra sé): «Quella manica che spunta dal carro… Per un momento ho creduto che fosse Neri.»
[se proprio & protagonista=tetti] Io (tra sé): «Quando l’ago gira, guardo verso il cortile. La rete tagliata è ancora appesa a un chiodo.»
[se proprio & protagonista=carico] Io (tra sé): «Fra i banchi che si svuotano cerco quello delle ostriche. Il secchio è sparito.»
[se proprio & protagonista=commilitone] Io (tra sé): «Sono già passate le dieci. Davanti alla porta vedo la sedia di Lupo rovesciata.»
[se ronzio=mare] Io (tra sé): «Il rintocco è durato quattordici secondi. Tanto quanto la deviazione del filo.»
[se ronzio=orecchio] Io (tra sé): «È il brusio della maniglia. Ora lo sento in tutta la piazza.»
[se bicchieri=1] Io (tra sé): «Mi giro prima degli altri. Mi aspettavo di sentire il mio nome.»

Per un istante dalla fontana non cade più una goccia. Nella vasca sale una nuvola di fango grigio e, in mezzo al fango, spunta una mano. Le dita si aggrappano alla pietra proprio dove Tessa tiene il piede.
[se protagonista!=fenwald & !presente.fenwald] Fenwald: «È lo stesso suono che ho sentito alla porta del magazzino delle reti. Mi faccia passare, vorrei capire da dove viene.»
[se protagonista!=sera & !presente.sera] Sera: «Mi aiuta ad allontanare la gente? Sono troppo vicini alla vasca.»
[se protagonista!=pizzik & !presente.pizzik] Pizzik: «Da questa parte! Dietro la vasca ci sono ancora dei bambini!»
[se classe!=ladro & classe!=chierico & !presente.hilde & (protagonista=sera | protagonista=fenwald | protagonista=pizzik) & !presente.kaelos] Hilde: «Ti copro io le spalle. Se qualcuno si fa male ho qui le bende.»
[se (classe=ladro | classe=chierico) & !presente.renzo & (protagonista=sera | protagonista=fenwald | protagonista=pizzik) & !presente.kaelos] Renzo: «Vai avanti, ti tengo libero il passaggio.»
[se classe!=ladro & classe!=chierico & ((protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik) | presente.kaelos)] Hilde: «Voi andate alla vasca. Io porto i bambini dietro i carri e resto con loro.»
[se (classe=ladro | classe=chierico) & ((protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik) | presente.kaelos)] Renzo: «Voi andate alla vasca. Io porto i bambini dietro i carri e resto con loro.»
[se privilegio=campanaro] Io (tra sé): «La nota dura anche quando il vetro si rompe. Provo a seguirla a bocca chiusa e mi vibra il naso.»
[se privilegio=mandriano] Io (tra sé): «Il cane ha la coda fra le gambe, ma tiene il muso fuori da sotto il carro. Seguo il suo sguardo fino all’acqua.»
? [colore] [se privilegio=soldato] «Ai lati dei carri! Lasciate libero il centro!» -> resta
  Due carrettieri spostano le stanghe e in mezzo alla piazza si apre un passaggio.
? [eco] [animo bene] [se privilegio=imbiancatetti] Salgo sulla traversa di un carro per controllare se qualcuno è rimasto intrappolato. Tra i tetti scorgo un gatto sul campanile. -> resta {gatto=1}
  Io: «Il gatto è sul campanile! Lassù è al sicuro.»
? [eco] [se classe!=ladro & classe!=chierico] Grido «Via dalla vasca!» per allontanare la gente e attirare su di me l’attenzione di qualunque cosa stia uscendo dall’acqua. -> fontana {primo=voce, entra fenwald, entra sera, entra pizzik, entra hilde}
  Metà della piazza obbedisce. L’altra metà si volta a vedere chi ha gridato.
? [eco] [se classe=ladro | classe=chierico] Grido «Via dalla vasca!» per allontanare la gente e attirare su di me l’attenzione di qualunque cosa stia uscendo dall’acqua. -> fontana {primo=voce, entra fenwald, entra sera, entra pizzik, entra renzo}
  Metà della piazza obbedisce. L’altra metà si volta a vedere chi ha gridato.
? [eco] [se classe!=ladro & classe!=chierico] Mando ogni compagno accanto a una persona diversa, cominciando dalle più esposte. -> fontana {primo=conto, entra fenwald, entra sera, entra pizzik, entra hilde}
  Io (tra sé): «Conto sette persone ancora vicino alla vasca. Gli altri si stanno riparando dietro i carri.»
? [eco] [se classe=ladro | classe=chierico] Mando ogni compagno accanto a una persona diversa, cominciando dalle più esposte. -> fontana {primo=conto, entra fenwald, entra sera, entra pizzik, entra renzo}
  Io (tra sé): «Conto sette persone ancora vicino alla vasca. Gli altri si stanno riparando dietro i carri.»
? [eco] [se classe!=ladro & classe!=chierico] Sfodero le armi e mi preparo a colpire ciò che sta uscendo dalla vasca. -> fontana {primo=armi, entra fenwald, entra sera, entra pizzik, entra hilde}
  Io (tra sé): «Sento dei passi anche al mio fianco.»
? [eco] [se classe=ladro | classe=chierico] Sfodero le armi e mi preparo a colpire ciò che sta uscendo dalla vasca. -> fontana {primo=armi, entra fenwald, entra sera, entra pizzik, entra renzo}
  Io (tra sé): «Sento dei passi anche al mio fianco.»
? [colore] [se protagonista=fenwald] Annoto l’ora esatta. -> resta
  Io (tra sé): «Le dieci e sette. La mano è ferma, ma la matita vibra.»
? [colore] [se protagonista=sera] Dico il nome di Santa Maren. -> resta
  Io: «Santa Maren.»
  L’acqua si solleva nel mezzo della vasca.
? [colore] [se classe=guerriero] Guardo dove metterei dieci uomini, se li avessi. -> resta
  Io (tra sé): «Due al vicolo, tre ai banchi, il resto davanti alla vasca. Tre si muovono già da quella parte.»
? [colore] [se classe=ladro] Guardo da che parte si scappa. -> resta
  Io (tra sé): «Venti passi al vicolo del cordaio. È libero e asciutto.»
? [colore] [se protagonista=kaelos] Guardo i bordi della fontana prima di muovermi. -> resta
  Io (tra sé): «Stamattina, quando ho ascoltato l’acqua, non si muoveva niente. Dieci giorni di silenzio e adesso spunta una mano.»
```

#### `fontana` — La fontana

*3-fontana.txt, riga 56.* Si arriva da: `rintocco`. Porta a: `fontana_dopo`, `fontana_persa`.

```text
== fontana | luogo: piazza | titolo: La fontana
[se ((protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik) | presente.kaelos)] ! esce hilde
[se ((protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik) | presente.kaelos)] ! esce renzo
Due figure si issano sul bordo della vasca e scavalcano la sponda. Indossano abiti come se ne portavano tre secoli fa, abbottonati fino al collo. Dalle maniche cola acqua a fiotti. Qualcuno grida ed entrambe si voltano di scatto verso la voce.
@battaglia fontana -> vinta: fontana_dopo | persa: fontana_persa
```

#### `fontana_dopo` — Dopo il rintocco

*3-fontana.txt, riga 62.* Si arriva da: `fontana`. Porta a: `famiglie`.

```text
== fontana_dopo | luogo: piazza | titolo: Dopo il rintocco | memorabile | evento: fontana
// Chi manca e chi resta. Ogni riga ha la condizione intera: non conta l’ordine.
// ↓ aggiunta (agganci.txt, riga 1036)
[se morti>=1 & scommessa!=no & bambini_morti=0] Fra i cocci Bastiano ritrova il fondo del primo bicchiere.
[se morti>=1 & scommessa!=no & bambini_morti=0] Bastiano: «Lasciamo perdere la scommessa, che non mi ricordo neanche più chi deve pagare chi.»
[se morti>=1 & presente.hilde & bambini_morti=0] Hilde si inginocchia, cerca il battito al polso e con due dita chiude gli occhi a chi è morto.
[se morti>=1 & presente.hilde & bambini_morti=0] Hilde: «Chi respira ancora? Fatemi vedere dove.»
[se morti>=1 & presente.renzo & bambini_morti=0] Renzo conta ad alta voce le persone in piazza. Gli manca ancora tutta una fila.
[se morti>=1 & presente.renzo & bambini_morti=0] Renzo: «Undici, dodici, tredici…»
// ↑ fine aggiunta
[se ((protagonista=sera & salvata.tessa!=sera & salvata.tessa!=no) | (protagonista=fenwald & salvata.tessa!=fenwald & salvata.tessa!=no) | (protagonista=pizzik & salvata.tessa!=pizzik & salvata.tessa!=no) | (protagonista=kaelos & salvata.tessa!=kaelos & salvata.tessa!=no) | (protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik & protagonista!=kaelos & (salvata.tessa=sera | salvata.tessa=fenwald | salvata.tessa=pizzik | salvata.tessa=hilde | salvata.tessa=renzo | salvata.tessa=kaelos))) | ((protagonista=sera & salvata.elio!=sera & salvata.elio!=no) | (protagonista=fenwald & salvata.elio!=fenwald & salvata.elio!=no) | (protagonista=pizzik & salvata.elio!=pizzik & salvata.elio!=no) | (protagonista=kaelos & salvata.elio!=kaelos & salvata.elio!=no) | (protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik & protagonista!=kaelos & (salvata.elio=sera | salvata.elio=fenwald | salvata.elio=pizzik | salvata.elio=hilde | salvata.elio=renzo | salvata.elio=kaelos)))] ! da_tessa=altri
[se ((protagonista=sera & salvata.tessa=sera) | (protagonista=fenwald & salvata.tessa=fenwald) | (protagonista=pizzik & salvata.tessa=pizzik) | (protagonista=kaelos & salvata.tessa=kaelos) | (salvata.tessa!=no & salvata.tessa!=sera & salvata.tessa!=fenwald & salvata.tessa!=pizzik & salvata.tessa!=hilde & salvata.tessa!=renzo & salvata.tessa!=kaelos)) | ((protagonista=sera & salvata.elio=sera) | (protagonista=fenwald & salvata.elio=fenwald) | (protagonista=pizzik & salvata.elio=pizzik) | (protagonista=kaelos & salvata.elio=kaelos) | (salvata.elio!=no & salvata.elio!=sera & salvata.elio!=fenwald & salvata.elio!=pizzik & salvata.elio!=hilde & salvata.elio!=renzo & salvata.elio!=kaelos))] ! da_tessa=io
[se bambini_morti=0 & morti>=1] ! perdita=adulto
[se bimbo.tessa=morto & sorte.tessa!=morta] ! perdita=bambino, casa=tessa
[se bimbo.tessa=morto & sorte.tessa=morta] ! perdita=tutti, casa=tessa
[se bimbo.tessa=salvo & bimbo.cordaio=morto & sorte.cordaio!=morta] ! perdita=bambino, casa=cordaio
[se bimbo.tessa=salvo & bimbo.cordaio=morto & sorte.cordaio=morta] ! perdita=tutti, casa=cordaio
[se bimbo.tessa=salvo & bimbo.cordaio=salvo & bimbo.fornaia=morto & sorte.fornaia!=morta] ! perdita=bambino, casa=fornaia
[se bimbo.tessa=salvo & bimbo.cordaio=salvo & bimbo.fornaia=morto & sorte.fornaia=morta] ! perdita=tutti, casa=fornaia
[se bambini_morti=0 & sorte.tessa=morta] ! casa=tessa
[se bambini_morti=0 & sorte.tessa!=morta & sorte.cordaio=morta] ! casa=cordaio
[se bambini_morti=0 & sorte.tessa!=morta & sorte.cordaio!=morta & sorte.fornaia=morta] ! casa=fornaia
[se bambini_morti=0 & sorte.tessa!=morta & sorte.cordaio!=morta & sorte.fornaia!=morta & sorte.pescatore=morta] ! casa=pescatore
[se sorte.tessa=morta | bimbo.tessa=morto] ! al_molo=figli
[se bimbo.tessa=morto & sorte.tessa!=morta & ((protagonista=sera & salvata.tessa=sera) | (protagonista=fenwald & salvata.tessa=fenwald) | (protagonista=pizzik & salvata.tessa=pizzik) | (protagonista=kaelos & salvata.tessa=kaelos) | (salvata.tessa!=no & salvata.tessa!=sera & salvata.tessa!=fenwald & salvata.tessa!=pizzik & salvata.tessa!=hilde & salvata.tessa!=renzo & salvata.tessa!=kaelos))] ! scampato=io
[se bimbo.tessa=morto & sorte.tessa!=morta & ((protagonista=sera & salvata.tessa!=sera & salvata.tessa!=no) | (protagonista=fenwald & salvata.tessa!=fenwald & salvata.tessa!=no) | (protagonista=pizzik & salvata.tessa!=pizzik & salvata.tessa!=no) | (protagonista=kaelos & salvata.tessa!=kaelos & salvata.tessa!=no) | (protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik & protagonista!=kaelos & (salvata.tessa=sera | salvata.tessa=fenwald | salvata.tessa=pizzik | salvata.tessa=hilde | salvata.tessa=renzo | salvata.tessa=kaelos)))] ! scampato=altri
[se bambini_morti=0 & sorte.tessa=morta & ((protagonista=sera & salvata.elio=sera) | (protagonista=fenwald & salvata.elio=fenwald) | (protagonista=pizzik & salvata.elio=pizzik) | (protagonista=kaelos & salvata.elio=kaelos) | (salvata.elio!=no & salvata.elio!=sera & salvata.elio!=fenwald & salvata.elio!=pizzik & salvata.elio!=hilde & salvata.elio!=renzo & salvata.elio!=kaelos))] ! scampato=io
[se bambini_morti=0 & sorte.tessa=morta & ((protagonista=sera & salvata.elio!=sera & salvata.elio!=no) | (protagonista=fenwald & salvata.elio!=fenwald & salvata.elio!=no) | (protagonista=pizzik & salvata.elio!=pizzik & salvata.elio!=no) | (protagonista=kaelos & salvata.elio!=kaelos & salvata.elio!=no) | (protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik & protagonista!=kaelos & (salvata.elio=sera | salvata.elio=fenwald | salvata.elio=pizzik | salvata.elio=hilde | salvata.elio=renzo | salvata.elio=kaelos)))] ! scampato=altri
[se bimbo.tessa=salvo & bimbo.cordaio=morto & sorte.cordaio!=morta & ((protagonista=sera & salvata.cordaio=sera) | (protagonista=fenwald & salvata.cordaio=fenwald) | (protagonista=pizzik & salvata.cordaio=pizzik) | (protagonista=kaelos & salvata.cordaio=kaelos) | (salvata.cordaio!=no & salvata.cordaio!=sera & salvata.cordaio!=fenwald & salvata.cordaio!=pizzik & salvata.cordaio!=hilde & salvata.cordaio!=renzo & salvata.cordaio!=kaelos))] ! scampato=io
[se bimbo.tessa=salvo & bimbo.cordaio=morto & sorte.cordaio!=morta & ((protagonista=sera & salvata.cordaio!=sera & salvata.cordaio!=no) | (protagonista=fenwald & salvata.cordaio!=fenwald & salvata.cordaio!=no) | (protagonista=pizzik & salvata.cordaio!=pizzik & salvata.cordaio!=no) | (protagonista=kaelos & salvata.cordaio!=kaelos & salvata.cordaio!=no) | (protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik & protagonista!=kaelos & (salvata.cordaio=sera | salvata.cordaio=fenwald | salvata.cordaio=pizzik | salvata.cordaio=hilde | salvata.cordaio=renzo | salvata.cordaio=kaelos)))] ! scampato=altri
[se bambini_morti=0 & sorte.tessa!=morta & sorte.cordaio=morta & ((protagonista=sera & salvata.lina=sera) | (protagonista=fenwald & salvata.lina=fenwald) | (protagonista=pizzik & salvata.lina=pizzik) | (protagonista=kaelos & salvata.lina=kaelos) | (salvata.lina!=no & salvata.lina!=sera & salvata.lina!=fenwald & salvata.lina!=pizzik & salvata.lina!=hilde & salvata.lina!=renzo & salvata.lina!=kaelos))] ! scampato=io
[se bambini_morti=0 & sorte.tessa!=morta & sorte.cordaio=morta & ((protagonista=sera & salvata.lina!=sera & salvata.lina!=no) | (protagonista=fenwald & salvata.lina!=fenwald & salvata.lina!=no) | (protagonista=pizzik & salvata.lina!=pizzik & salvata.lina!=no) | (protagonista=kaelos & salvata.lina!=kaelos & salvata.lina!=no) | (protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik & protagonista!=kaelos & (salvata.lina=sera | salvata.lina=fenwald | salvata.lina=pizzik | salvata.lina=hilde | salvata.lina=renzo | salvata.lina=kaelos)))] ! scampato=altri
[se bimbo.tessa=salvo & bimbo.cordaio=salvo & bimbo.fornaia=morto & sorte.fornaia!=morta & ((protagonista=sera & salvata.fornaia=sera) | (protagonista=fenwald & salvata.fornaia=fenwald) | (protagonista=pizzik & salvata.fornaia=pizzik) | (protagonista=kaelos & salvata.fornaia=kaelos) | (salvata.fornaia!=no & salvata.fornaia!=sera & salvata.fornaia!=fenwald & salvata.fornaia!=pizzik & salvata.fornaia!=hilde & salvata.fornaia!=renzo & salvata.fornaia!=kaelos))] ! scampato=io
[se bimbo.tessa=salvo & bimbo.cordaio=salvo & bimbo.fornaia=morto & sorte.fornaia!=morta & ((protagonista=sera & salvata.fornaia!=sera & salvata.fornaia!=no) | (protagonista=fenwald & salvata.fornaia!=fenwald & salvata.fornaia!=no) | (protagonista=pizzik & salvata.fornaia!=pizzik & salvata.fornaia!=no) | (protagonista=kaelos & salvata.fornaia!=kaelos & salvata.fornaia!=no) | (protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik & protagonista!=kaelos & (salvata.fornaia=sera | salvata.fornaia=fenwald | salvata.fornaia=pizzik | salvata.fornaia=hilde | salvata.fornaia=renzo | salvata.fornaia=kaelos)))] ! scampato=altri
[se bambini_morti=0 & sorte.tessa!=morta & sorte.cordaio!=morta & sorte.fornaia=morta & ((protagonista=sera & salvata.tito=sera) | (protagonista=fenwald & salvata.tito=fenwald) | (protagonista=pizzik & salvata.tito=pizzik) | (protagonista=kaelos & salvata.tito=kaelos) | (salvata.tito!=no & salvata.tito!=sera & salvata.tito!=fenwald & salvata.tito!=pizzik & salvata.tito!=hilde & salvata.tito!=renzo & salvata.tito!=kaelos))] ! scampato=io
[se bambini_morti=0 & sorte.tessa!=morta & sorte.cordaio!=morta & sorte.fornaia=morta & ((protagonista=sera & salvata.tito!=sera & salvata.tito!=no) | (protagonista=fenwald & salvata.tito!=fenwald & salvata.tito!=no) | (protagonista=pizzik & salvata.tito!=pizzik & salvata.tito!=no) | (protagonista=kaelos & salvata.tito!=kaelos & salvata.tito!=no) | (protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik & protagonista!=kaelos & (salvata.tito=sera | salvata.tito=fenwald | salvata.tito=pizzik | salvata.tito=hilde | salvata.tito=renzo | salvata.tito=kaelos)))] ! scampato=altri
[se (protagonista=sera & salvata.pescatore=sera) | (protagonista=fenwald & salvata.pescatore=fenwald) | (protagonista=pizzik & salvata.pescatore=pizzik) | (protagonista=kaelos & salvata.pescatore=kaelos) | (salvata.pescatore!=no & salvata.pescatore!=sera & salvata.pescatore!=fenwald & salvata.pescatore!=pizzik & salvata.pescatore!=hilde & salvata.pescatore!=renzo & salvata.pescatore!=kaelos)] ! da_pescatore=io
[se classe!=ladro & classe!=chierico & ((protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik) | presente.kaelos | caduto.kaelos)] ! entra hilde
[se (classe=ladro | classe=chierico) & ((protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik) | presente.kaelos | caduto.kaelos)] ! entra renzo
Quando l’ultimo annegato cade sul selciato, l’acqua ricomincia a gocciolare nella vasca. La prima striscia di acqua limpida compare lungo il bordo, poi si allarga fino al centro. In mezzo galleggia una pera.
// ↓ aggiunta (agganci.txt, riga 1029)
[se morti=1 & sorte.tessa=morta & bimbo.tessa=salvo] Tessa è a terra accanto alla vasca. Il filo le si è stretto intorno all’indice fino a tagliarle la pelle. Dietro il banco la bottonaia tiene con sé tutti e quattro i figli di Tessa.
[se morti=1 & sorte.cordaio=morta & bimbo.cordaio=salvo] Il cordaio è a terra con la gomena in pugno. Sua moglie prova a sfilargliela con tutte e due le mani. Riesce soltanto a trascinargli il braccio sul selciato.
[se morti=1 & sorte.fornaia=morta & bimbo.fornaia=salvo] La fornaia è a terra fra le pagnotte sparse sul selciato. L’acqua le ha inzuppate e sotto la sua guancia la mollica è rossa. Un vicino si toglie il grembiule e le copre il viso.
[se morti=1 & sorte.pescatore=morta] Il vecchio pescatore è caduto accanto allo sgabello. La lenza è ancora in acqua. Ogni tanto si tende e gli solleva un dito.
[se morti>=2] Sulla pietra della vasca è rimasta l’impronta di una mano insanguinata. Dai banchi la gente aspetta che si rialzi ancora qualcuno. Quando si capisce che gli altri sono morti, nessuno si avvicina.
// ↑ fine aggiunta
[se salve=4 & !(salvata.tessa=no & salvata.cordaio=no & salvata.fornaia=no & salvata.pescatore=no & salvata.elio=no & salvata.lina=no & salvata.tito=no) & perdita=no] Intorno alla fontana la gente si conta due volte per essere sicura. Ci sono tutti.
[se perdita=no & ferite>=1 & ferite<=2 & !(salvata.tessa=no & salvata.cordaio=no & salvata.fornaia=no & salvata.pescatore=no & salvata.elio=no & salvata.lina=no & salvata.tito=no)] La gente cerca i propri familiari. Qualcuno comincia a piangere quando li vede arrivare.
[se perdita=no & salvata.tessa=no & salvata.cordaio=no & salvata.fornaia=no & salvata.pescatore=no & salvata.elio=no & salvata.lina=no & salvata.tito=no] Le famiglie si sono salvate da sole, dietro i carri e sotto i banchi. Adesso guardano la vasca da lì, senza uscire.
[se ferite=1 & (sorte.tessa=ferita | sorte.fornaia=ferita)] Staccano un’imposta da una bottega per trasportare chi è ferito.
[se ferite=1 & (sorte.cordaio=ferita | sorte.pescatore=ferita)] Qualcuno è rimasto a terra con un braccio rotto. Lo portano via su un’imposta, e lui dà indicazioni ai portatori.
[se ferite=2] Staccano due imposte dalle botteghe per trasportare i feriti.
[se ferite=3] Staccano tre imposte dalle botteghe per trasportare i feriti.
[se ferite=4] Le imposte dei negozi servono da barelle. Ne staccano quattro, e il cartolaio resta senza.
[se ferite>=2] Mentre passano le barelle, i feriti indicano i forestieri e raccontano a chi li porta cosa hanno visto fare a ciascuno.

[se bambini_morti>=1] Dal fondo della piazza una voce chiama un nome. Lo chiama ancora una volta, poi smette. Anche ai banchi più lontani hanno capito. Nessuno guarda più la vasca.


[se classe!=ladro & classe!=chierico & ((protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik) | presente.kaelos | caduto.kaelos) & bambini_morti=0] Hilde esce da dietro i carri con un bambino per mano e altri due attaccati al grembiule. Cerca subito con gli occhi chi ha bisogno di una fasciatura.
[se classe!=ladro & classe!=chierico & ((protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik) | presente.kaelos | caduto.kaelos) & bambini_morti>=1] Hilde esce da dietro i carri coi bambini. Li riaccompagna dai genitori uno alla volta. Stavolta, mentre li conta, le si muovono appena le labbra.
[se (classe=ladro | classe=chierico) & ((protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik) | presente.kaelos | caduto.kaelos) & bambini_morti=0] Renzo esce da dietro i carri con un bambino in braccio e altri due attaccati al mantello. Cerca fra la gente della fontana chi ha bisogno di soccorso.
[se (classe=ladro | classe=chierico) & ((protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik) | presente.kaelos | caduto.kaelos) & bambini_morti>=1] Renzo prende per mano i bambini che erano dietro i carri e li riporta ai genitori, uno per uno. Ogni volta che ne consegna uno chiude un dito della mano libera.
[se caduto.hilde & presente.hilde & bambini_morti=0] Hilde si rimette in piedi da sola e proibisce a chiunque di commentare.
[se caduto.sera & presente.sera] Sera è in piedi, appoggiata al bordo della vasca. Sta chiedendo a tutti se stanno bene.
[se caduto.fenwald & presente.fenwald] Fenwald riapre gli occhi, chiede l’ora e la segna sul polsino.
[se caduto.pizzik & presente.pizzik & bambini_morti=0] Pizzik giura che era una finta. Continua a sostenerlo anche da seduto, massaggiandosi la testa.
[se caduto.renzo & presente.renzo & bambini_morti=0] Renzo si rialza dicendo che era inciampato. Il segno sulla fronte ha la forma del bordo della fontana.
[se caduto.kaelos & presente.kaelos] Kaelos controlla la custodia delle mappe prima di alzarsi. Ringrazia con un cenno e non aggiunge altro.
[se scommessa=primo & perdita=no] Bastiano attraversa i cocci con una moneta in mano.
[se scommessa=primo & perdita=no] Bastiano (di malavoglia): «È caduto il primo della fila. Ecco la moneta.»
[se scommessa=primo & perdita=no] ! monete+1
[se scommessa=ultimo & perdita=no] Bastiano si china sui cocci. L’ultimo bicchiere è ancora in piedi, da solo, in fondo al banco. Bastiano tende la mano per riscuotere.
[se scommessa=ultimo & perdita=no] ! monete-1
? [eco] [animo bene] Vado a vedere chi ha bisogno di aiuto tra le famiglie. -> famiglie {dopo=vivi}
? [eco] [animo bene] Mi metto fra gli annegati a terra e le famiglie. Se uno si rialza, lo vedo subito. -> famiglie {dopo=morti}
? [colore] Mi siedo per terra dove sono. -> famiglie
  [se bambini_morti=0] Io (tra sé): «Potevo anche scegliere un posto asciutto. Adesso però chi si alza più?»
? [colore] [se ha.dote_creditore & bambini_morti=0] [costa pozzo] Immergo due dita nella vasca e ascolto l’ultima frase detta qui vicino. -> resta
  Io (tra sé): «“Lasciami, che la pera è mia.” Un bambino. L’ha detto un attimo prima del rintocco.»
? [colore] [se classe=ladro] Controllo di avere ancora tutto in tasca. -> resta
  [se bambini_morti=0] Io (tra sé): «C’è tutto. E questo cucchiaio quando l’ho preso?»
```

#### `famiglie` — Le quattro famiglie

*3-fontana.txt, riga 131.* Si arriva da: `fontana_dopo`. Porta a: `indizi`.

```text
== famiglie | luogo: piazza | titolo: Le quattro famiglie | perla

[se perdita=no] Nico sbuca da sotto un banco e si butta contro il grembiule di Tessa. Lei gli gira il colletto per vedere quanto si è scucito.
[se perdita=no] Tessa: «Guarda un po’ dove ha ceduto. E sì che lì ci avevo dato due passate.»

[se perdita=no] Il cordaio e Lina si cercano ai due capi della stessa fila di banchi. Quando si incontrano lui le spiega che stava per intervenire. Lina gli chiede se per favore può smettere di stringerla così forte.

[se perdita=no & !(salvata.fornaia=no & salvata.tito=no)] La fornaia riconosce Tito da dietro, per la farina che ha sui calzoni. Lo abbraccia e poi dà da distribuire il pane a lui e agli altri nipoti. «Tito, quello che hai morso lo tieni tu.»

[se casa=tessa & perdita=bambino] Tessa ha l’ago in mano. Uno dei figli le porge il filo e lei gli chiede di andare a prendere Nico. Il ragazzo resta dov’è.
[se casa=tessa & perdita=bambino] Tessa: «Lo so, lo so. È che se mi serve il filo chiamo sempre lui.»
[se casa=tessa & perdita=bambino] Si copre la bocca col grembiule e si piega sulle ginocchia.

[se casa=tessa & perdita=bambino & scampato=io] Tessa: «Mi ricordo che mi ha preso per il grembiule. Perché ha preso me? Non lo vedeva Nico?»

[se casa=cordaio & perdita=bambino] Il cordaio fa un nodo in fondo alla gomena. Lo disfa coi denti e lo rifà nello stesso punto. «Era questo che non riusciva a fare Lina.» La moglie aspetta che finisca.

[se casa=cordaio & perdita=bambino & scampato=io] Il cordaio guarda {nome}. «È lei che mi ha tirato via. Perché ha preso me e non Lina?»

[se casa=cordaio & perdita=bambino] Quando il cordaio ricomincia, la moglie gli leva la corda di mano e lo accompagna a casa.

[se casa=fornaia & perdita=bambino] La fornaia taglia il pane per i nipoti. Quando hanno avuto tutti la loro parte, le resta in mano una fetta. «A Tito piace il fondo del filone. Glielo tengo sempre.» Si siede sulla cesta rovesciata e piange con la fetta in mano.

[se casa=fornaia & perdita=bambino & scampato=io] La fornaia riconosce {nome}. «Quando mi ha preso per il braccio, Tito era ancora in piazza. Perché non ha preso lui?»

[se casa=tessa & perdita=tutti] Dei quattro fratelli ne restano tre. Un vicino chiede dove deve portare la rete di Tessa. Il maggiore si volta per chiedere a sua volta, poi risponde che va bene a casa. Per strada il più piccolo gli cammina così vicino che ogni tanto gli pesta un piede.

[se casa=cordaio & perdita=tutti] La moglie del cordaio conta le chiavi e ne sfila una dal mazzo. «Mi chiude lei il banco? Devo mettere a letto gli altri figli.» Il vicino prende la chiave. Sotto il banco trova lo spago di Lina e lo avvolge sulla gomena del padre.

[se casa=fornaia & perdita=tutti] Uno dei nipoti della fornaia dice che a casa la chiave la teneva la nonna e Tito sapeva dove. Bastiano chiede chi c’è ad aspettarli. Si guardano fra loro.
[se casa=fornaia & perdita=tutti] Bastiano: «Allora venite a dormire da me. Per la chiave ci pensiamo domani.»

[se bambini_morti=2 & bimbo.fornaia=salvo] Anche a casa del cordaio stasera mancherà Lina.
[se bambini_morti=2 & bimbo.fornaia=morto] Anche a casa della fornaia stasera mancherà Tito.
[se bambini_morti=3] Anche a casa del cordaio e a casa della fornaia preparano la cena senza Lina e senza Tito.

[se sorte.tessa=morta & bimbo.tessa=salvo] I quattro figli di Tessa si sono seduti insieme. Nico tiene il rocchetto della madre e il più piccolo gli regge il capo del filo. Il maggiore raccoglie il rammendo dalla vasca. «Dove lo mettiamo?» Nico fa un po’ di posto sulle ginocchia.

[se casa=tessa & perdita=adulto & scampato=io] Nico si rivolge a {nome}. «Quando mi ha portato via lei, mamma era rimasta indietro. Credevo che ci raggiungesse al banco.»

[se sorte.cordaio=morta & bimbo.cordaio=salvo] Lina vuole portare a casa la gomena del padre. Riesce a sollevarne un giro, poi un altro. Al terzo le scivolano tutti e due. La madre se la carica sulla spalla e le lascia in mano il capo. Aspetta che sia Lina a partire.

[se casa=cordaio & perdita=adulto & scampato=io] Lina indica a {nome} il vicolo. «Mi ha portata fin là, si ricorda? Papà era rimasto indietro. Continuavo a girarmi per vedere se arrivava.»

[se sorte.fornaia=morta & bimbo.fornaia=salvo] Tito vuole accendere lui il forno della nonna. Per quanto si alzi sulle punte non arriva al chiavistello. Bastiano lo solleva. Tito apre lo sportello e guarda dentro per un po’. «Adesso mi può mettere giù.»

[se casa=fornaia & perdita=adulto & scampato=io] Tito si avvicina a {nome}. «Quando mi ha preso in braccio, la nonna era ancora là. Pensavo che venisse anche lei.»

[se da_tessa=io & sorte.tessa!=morta & perdita!=no & bimbo.tessa=salvo] Tessa mette i quattro figli in fila per altezza. Anche se li ha già contati, li conta un’altra volta.
[se da_tessa=io & sorte.tessa!=morta & bimbo.tessa=salvo] Tessa: «Se le si strappa qualcosa, me lo porti. Anche fra dieci anni, per quel che ha fatto oggi.»
[se da_tessa=altri & salvata.tessa=pizzik & presente.pizzik & sorte.tessa!=morta & bimbo.tessa=salvo] Tessa tiene Pizzik per una spalla per farlo stare fermo mentre gli ricuce il panciotto senza farglielo togliere.
[se da_tessa=altri & salvata.tessa=pizzik & presente.pizzik & sorte.tessa!=morta & bimbo.tessa=salvo] Tessa: «Pizzik mi ha presa per un orecchio e mi ha tirata via dalla vasca. Guardi com’è conciato il panciotto.»
[se da_tessa=altri & salvata.tessa=pizzik & !presente.pizzik & sorte.tessa!=morta & bimbo.tessa=salvo] Tessa stringe fra le mani il panciotto di Pizzik. Continua a raccontare a chi passa come il goblin l’abbia tirata via dalla vasca.
[se da_tessa=altri & salvata.tessa!=pizzik & sorte.tessa!=morta & bimbo.tessa=salvo] Tessa: «Uno dei vostri è arrivato in tempo. I colletti li rifaccio volentieri.»
[se da_tessa=nessuno & sorte.tessa!=morta & bimbo.tessa=salvo] I figli di Tessa si sono messi in salvo da soli. Il più piccolo zoppica. Tessa fa un cenno di saluto, l’ago stretto fra i denti.
[se segno.rete & da_tessa!=nessuno & sorte.tessa!=morta & bimbo.tessa=salvo] Tessa: «Dopo sono tornati a darmi una mano con la rete. Era da una settimana che non ci prendevamo niente.»

[se salvata.cordaio=pizzik & protagonista!=pizzik & sorte.cordaio!=morta & bimbo.cordaio=salvo] Il cordaio racconta di essere stato spinto in un vicolo da un goblin che contava ad alta voce quanto gli sarebbe costato.
[se salvata.cordaio=kaelos & protagonista!=kaelos & sorte.cordaio!=morta & bimbo.cordaio=salvo] Il cordaio giura che il dragonide con una mano gli indicava il vicolo e con l’altra contava i passi che gli mancavano.
[se salvata.cordaio=no & gatto=1 & sorte.cordaio=salva & bimbo.cordaio=salvo] In cima al campanile spunta la coda del gatto. Il cordaio è già pronto con la scala, ma la moglie gliela sfila di mano prima che metta il piede sul primo piolo.
[se salvata.cordaio=no & gatto=0 & sorte.cordaio!=morta & bimbo.cordaio=salvo] Il cordaio cerca il gatto con la voce rotta. La moglie, seduta su un barile, gli ricorda che il gatto è stato l’unico ad accorgersi in tempo di quello che stava succedendo.
[se perdita!=no & salvata.fornaia!=no & sorte.fornaia!=morta & bimbo.fornaia=salvo] La fornaia distribuisce pane ai nipoti, che non hanno fame, e poi a chiunque passi.
[se salvata.fornaia=no & salvata.tito=no & sorte.fornaia!=morta & bimbo.fornaia=salvo] La fornaia ha perso la cesta e il grembiule. Per cinque minuti ha cercato anche il nipote, che nel frattempo si era nascosto nel forno spento.
[se da_pescatore=io & sorte.pescatore=salva] Io (tra sé): «Il vecchio pescatore mi fa segno. Sta ancora arrotolando la lenza.»
[se salvata.pescatore=no & sorte.pescatore=salva] Il vecchio pescatore non si è mai mosso dal suo sgabello. Ha un livido e la lenza ancora in acqua.
// ↓ aggiunta (agganci.txt, riga 1044)
[se sorte.tessa=ferita & bimbo.tessa=salvo & bambini_morti=0] Tessa: «Il braccio è rotto, ma se mi lega la stecca così mi fa una piega qui sotto. La sento già. Spiani la benda col pollice prima di stringere.»
[se sorte.cordaio=ferita & bambini_morti=0] Il cordaio segue la benda che gli avvolgono sul braccio rotto. «Per il nodo passi il capo sotto e poi…» Sua moglie gli posa una mano sul ginocchio. «Sta’ zitto, per piacere.»
[se sorte.fornaia=ferita & bambini_morti=0] Col braccio rotto, la fornaia lascia che siano i nipoti a distribuire il pane. «A quello col cappello l’avete già dato. Guardate cosa tiene sotto il cappello.»
[se sorte.pescatore=morta] Lo sgabello del vecchio pescatore è vuoto. Un ragazzo del mercato tira su la lenza. All’amo c’è un pesce piccolo. Il ragazzo lo stacca e lo ributta nella vasca.
[se sorte.pescatore=ferita] Mentre lo portano via col braccio rotto, il vecchio si sporge dall’imposta.
[se sorte.pescatore=ferita] Pescatore: «E lo sgabello? Portate via anche quello! Tu, ragazzo, mi guardi la lenza finché torno?»
// ↑ fine aggiunta
? [eco] [se (salvata.fornaia!=no | (perdita=no & salvata.tito!=no)) & sorte.fornaia!=morta & bimbo.fornaia=salvo] Accetto il pane. -> indizi {pane=1}
  Io (tra sé): «È ancora caldo. Lo tengo sotto il braccio.»
? [eco] [animo bene] [se salvata.cordaio=no & gatto=0 & sorte.cordaio!=morta & bimbo.cordaio=salvo] Do una mano a cercare il gatto. -> indizi {gatto=1}
  Io: «Il gatto è sul campanile. Guarda il mare. Muove solo la punta della coda.»
? [colore] [animo bene] [se da_tessa=io & sorte.tessa!=morta & bimbo.tessa=salvo] «Tessa, per quello che è successo alla vasca non mi deve niente.» -> resta
  Tessa: «Lo faccio volentieri. Mi porti il vestito quando le cede una manica.»
? [colore] [se da_tessa=nessuno & sorte.tessa!=morta & bimbo.tessa=salvo] «Tessa, mi dispiace che il più piccolo si sia fatto male.» -> resta
  Tessa: «Domenica c’è il ballo. Se riesco a farlo riposare col piede alzato fino a sabato, magari potrà andarci anche lui.»
? [colore] [se ferite>=1] «Dove portano i feriti?» -> resta
  [se sorte.tessa!=morta & bimbo.tessa=salvo] Tessa: «All’ospizio. I letti sono finiti ieri, ma Tea un angolo glielo trova.»
  [se sorte.tessa=morta | bimbo.tessa=morto] Bastiano: «All’ospizio. I letti sono finiti ieri, ma Tea un angolo glielo trova.»
? [colore] Mi chino a guardare gli annegati. -> indizi

// Chi perde alla fontana si sveglia all'ospizio e poi torna in piazza.
// ↓ aggiunta (agganci.txt, riga 665)
? [eco] [se ferite>=1 & !fe_conto & sorte.fornaia!=morta & bimbo.fornaia=salvo] [animo male] Chiedo alla fornaia di pagarmi per i viaggi che hanno fatto i vicini a portare i feriti. -> indizi {fe_conto=1}
  La fornaia si fa ripetere i nomi di chi reggeva le barelle. «Al lavatoio li vedo tutti. Glielo chiedo io quanto le spetta.»
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 1044)
? [colore] [se morti>=1 & bambini_morti=0] Prendo un lembo della tela per aiutare a coprire chi è morto. -> resta
  Una donna del mercato prende l’altro capo e insieme stendono la tela.
// ↑ fine aggiunta
```

#### `fontana_persa` — Un letto occupato

*3-fontana.txt, riga 210.* Si arriva da: `fontana`. Porta a: `indizi`.

```text
== fontana_persa | luogo: ospizio | titolo: Un letto occupato | memorabile | evento: fontana
// ↓ aggiunta (agganci.txt, riga 1054)
[se morti=1 & bambini_morti=0]{
  Io: «E chi altro c’era alla fontana? Sono riusciti a scappare tutti?»
  Tea ha ancora le maniche sporche di sangue. Non ha avuto il tempo di cambiarsi.
  Tea: «Una persona non ce l’ha fatta.»
  [se sorte.tessa=morta] Tea: «È morta Tessa Ago.»
  [se sorte.cordaio=morta] Tea: «È morto il cordaio.»
  [se sorte.fornaia=morta] Tea: «È morta la fornaia.»
  [se sorte.pescatore=morta] Tea: «È morto il vecchio pescatore.»
}
[se morti>=2 & bambini_morti=0]{
  [se morti=2] Tea: «Alla fontana sono morte due persone.»
  [se morti=3] Tea: «Alla fontana sono morte tre persone.»
  [se morti=4] Tea: «Alla fontana sono morte quattro persone.»
  Tea: «I nomi glieli diranno in piazza. Si prenda un momento.»
}
// ↑ fine aggiunta
! persa_fontana=1
// Chi manca e chi resta. Ogni riga ha la condizione intera: non conta l’ordine.
[se ((protagonista=sera & salvata.tessa!=sera & salvata.tessa!=no) | (protagonista=fenwald & salvata.tessa!=fenwald & salvata.tessa!=no) | (protagonista=pizzik & salvata.tessa!=pizzik & salvata.tessa!=no) | (protagonista=kaelos & salvata.tessa!=kaelos & salvata.tessa!=no) | (protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik & protagonista!=kaelos & (salvata.tessa=sera | salvata.tessa=fenwald | salvata.tessa=pizzik | salvata.tessa=hilde | salvata.tessa=renzo | salvata.tessa=kaelos))) | ((protagonista=sera & salvata.elio!=sera & salvata.elio!=no) | (protagonista=fenwald & salvata.elio!=fenwald & salvata.elio!=no) | (protagonista=pizzik & salvata.elio!=pizzik & salvata.elio!=no) | (protagonista=kaelos & salvata.elio!=kaelos & salvata.elio!=no) | (protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik & protagonista!=kaelos & (salvata.elio=sera | salvata.elio=fenwald | salvata.elio=pizzik | salvata.elio=hilde | salvata.elio=renzo | salvata.elio=kaelos)))] ! da_tessa=altri
[se ((protagonista=sera & salvata.tessa=sera) | (protagonista=fenwald & salvata.tessa=fenwald) | (protagonista=pizzik & salvata.tessa=pizzik) | (protagonista=kaelos & salvata.tessa=kaelos) | (salvata.tessa!=no & salvata.tessa!=sera & salvata.tessa!=fenwald & salvata.tessa!=pizzik & salvata.tessa!=hilde & salvata.tessa!=renzo & salvata.tessa!=kaelos)) | ((protagonista=sera & salvata.elio=sera) | (protagonista=fenwald & salvata.elio=fenwald) | (protagonista=pizzik & salvata.elio=pizzik) | (protagonista=kaelos & salvata.elio=kaelos) | (salvata.elio!=no & salvata.elio!=sera & salvata.elio!=fenwald & salvata.elio!=pizzik & salvata.elio!=hilde & salvata.elio!=renzo & salvata.elio!=kaelos))] ! da_tessa=io
[se bambini_morti=0 & morti>=1] ! perdita=adulto
[se bimbo.tessa=morto & sorte.tessa!=morta] ! perdita=bambino, casa=tessa
[se bimbo.tessa=morto & sorte.tessa=morta] ! perdita=tutti, casa=tessa
[se bimbo.tessa=salvo & bimbo.cordaio=morto & sorte.cordaio!=morta] ! perdita=bambino, casa=cordaio
[se bimbo.tessa=salvo & bimbo.cordaio=morto & sorte.cordaio=morta] ! perdita=tutti, casa=cordaio
[se bimbo.tessa=salvo & bimbo.cordaio=salvo & bimbo.fornaia=morto & sorte.fornaia!=morta] ! perdita=bambino, casa=fornaia
[se bimbo.tessa=salvo & bimbo.cordaio=salvo & bimbo.fornaia=morto & sorte.fornaia=morta] ! perdita=tutti, casa=fornaia
[se bambini_morti=0 & sorte.tessa=morta] ! casa=tessa
[se bambini_morti=0 & sorte.tessa!=morta & sorte.cordaio=morta] ! casa=cordaio
[se bambini_morti=0 & sorte.tessa!=morta & sorte.cordaio!=morta & sorte.fornaia=morta] ! casa=fornaia
[se bambini_morti=0 & sorte.tessa!=morta & sorte.cordaio!=morta & sorte.fornaia!=morta & sorte.pescatore=morta] ! casa=pescatore
[se sorte.tessa=morta | bimbo.tessa=morto] ! al_molo=figli
[se bimbo.tessa=morto & sorte.tessa!=morta & ((protagonista=sera & salvata.tessa=sera) | (protagonista=fenwald & salvata.tessa=fenwald) | (protagonista=pizzik & salvata.tessa=pizzik) | (protagonista=kaelos & salvata.tessa=kaelos) | (salvata.tessa!=no & salvata.tessa!=sera & salvata.tessa!=fenwald & salvata.tessa!=pizzik & salvata.tessa!=hilde & salvata.tessa!=renzo & salvata.tessa!=kaelos))] ! scampato=io
[se bimbo.tessa=morto & sorte.tessa!=morta & ((protagonista=sera & salvata.tessa!=sera & salvata.tessa!=no) | (protagonista=fenwald & salvata.tessa!=fenwald & salvata.tessa!=no) | (protagonista=pizzik & salvata.tessa!=pizzik & salvata.tessa!=no) | (protagonista=kaelos & salvata.tessa!=kaelos & salvata.tessa!=no) | (protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik & protagonista!=kaelos & (salvata.tessa=sera | salvata.tessa=fenwald | salvata.tessa=pizzik | salvata.tessa=hilde | salvata.tessa=renzo | salvata.tessa=kaelos)))] ! scampato=altri
[se bambini_morti=0 & sorte.tessa=morta & ((protagonista=sera & salvata.elio=sera) | (protagonista=fenwald & salvata.elio=fenwald) | (protagonista=pizzik & salvata.elio=pizzik) | (protagonista=kaelos & salvata.elio=kaelos) | (salvata.elio!=no & salvata.elio!=sera & salvata.elio!=fenwald & salvata.elio!=pizzik & salvata.elio!=hilde & salvata.elio!=renzo & salvata.elio!=kaelos))] ! scampato=io
[se bambini_morti=0 & sorte.tessa=morta & ((protagonista=sera & salvata.elio!=sera & salvata.elio!=no) | (protagonista=fenwald & salvata.elio!=fenwald & salvata.elio!=no) | (protagonista=pizzik & salvata.elio!=pizzik & salvata.elio!=no) | (protagonista=kaelos & salvata.elio!=kaelos & salvata.elio!=no) | (protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik & protagonista!=kaelos & (salvata.elio=sera | salvata.elio=fenwald | salvata.elio=pizzik | salvata.elio=hilde | salvata.elio=renzo | salvata.elio=kaelos)))] ! scampato=altri
[se bimbo.tessa=salvo & bimbo.cordaio=morto & sorte.cordaio!=morta & ((protagonista=sera & salvata.cordaio=sera) | (protagonista=fenwald & salvata.cordaio=fenwald) | (protagonista=pizzik & salvata.cordaio=pizzik) | (protagonista=kaelos & salvata.cordaio=kaelos) | (salvata.cordaio!=no & salvata.cordaio!=sera & salvata.cordaio!=fenwald & salvata.cordaio!=pizzik & salvata.cordaio!=hilde & salvata.cordaio!=renzo & salvata.cordaio!=kaelos))] ! scampato=io
[se bimbo.tessa=salvo & bimbo.cordaio=morto & sorte.cordaio!=morta & ((protagonista=sera & salvata.cordaio!=sera & salvata.cordaio!=no) | (protagonista=fenwald & salvata.cordaio!=fenwald & salvata.cordaio!=no) | (protagonista=pizzik & salvata.cordaio!=pizzik & salvata.cordaio!=no) | (protagonista=kaelos & salvata.cordaio!=kaelos & salvata.cordaio!=no) | (protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik & protagonista!=kaelos & (salvata.cordaio=sera | salvata.cordaio=fenwald | salvata.cordaio=pizzik | salvata.cordaio=hilde | salvata.cordaio=renzo | salvata.cordaio=kaelos)))] ! scampato=altri
[se bambini_morti=0 & sorte.tessa!=morta & sorte.cordaio=morta & ((protagonista=sera & salvata.lina=sera) | (protagonista=fenwald & salvata.lina=fenwald) | (protagonista=pizzik & salvata.lina=pizzik) | (protagonista=kaelos & salvata.lina=kaelos) | (salvata.lina!=no & salvata.lina!=sera & salvata.lina!=fenwald & salvata.lina!=pizzik & salvata.lina!=hilde & salvata.lina!=renzo & salvata.lina!=kaelos))] ! scampato=io
[se bambini_morti=0 & sorte.tessa!=morta & sorte.cordaio=morta & ((protagonista=sera & salvata.lina!=sera & salvata.lina!=no) | (protagonista=fenwald & salvata.lina!=fenwald & salvata.lina!=no) | (protagonista=pizzik & salvata.lina!=pizzik & salvata.lina!=no) | (protagonista=kaelos & salvata.lina!=kaelos & salvata.lina!=no) | (protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik & protagonista!=kaelos & (salvata.lina=sera | salvata.lina=fenwald | salvata.lina=pizzik | salvata.lina=hilde | salvata.lina=renzo | salvata.lina=kaelos)))] ! scampato=altri
[se bimbo.tessa=salvo & bimbo.cordaio=salvo & bimbo.fornaia=morto & sorte.fornaia!=morta & ((protagonista=sera & salvata.fornaia=sera) | (protagonista=fenwald & salvata.fornaia=fenwald) | (protagonista=pizzik & salvata.fornaia=pizzik) | (protagonista=kaelos & salvata.fornaia=kaelos) | (salvata.fornaia!=no & salvata.fornaia!=sera & salvata.fornaia!=fenwald & salvata.fornaia!=pizzik & salvata.fornaia!=hilde & salvata.fornaia!=renzo & salvata.fornaia!=kaelos))] ! scampato=io
[se bimbo.tessa=salvo & bimbo.cordaio=salvo & bimbo.fornaia=morto & sorte.fornaia!=morta & ((protagonista=sera & salvata.fornaia!=sera & salvata.fornaia!=no) | (protagonista=fenwald & salvata.fornaia!=fenwald & salvata.fornaia!=no) | (protagonista=pizzik & salvata.fornaia!=pizzik & salvata.fornaia!=no) | (protagonista=kaelos & salvata.fornaia!=kaelos & salvata.fornaia!=no) | (protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik & protagonista!=kaelos & (salvata.fornaia=sera | salvata.fornaia=fenwald | salvata.fornaia=pizzik | salvata.fornaia=hilde | salvata.fornaia=renzo | salvata.fornaia=kaelos)))] ! scampato=altri
[se bambini_morti=0 & sorte.tessa!=morta & sorte.cordaio!=morta & sorte.fornaia=morta & ((protagonista=sera & salvata.tito=sera) | (protagonista=fenwald & salvata.tito=fenwald) | (protagonista=pizzik & salvata.tito=pizzik) | (protagonista=kaelos & salvata.tito=kaelos) | (salvata.tito!=no & salvata.tito!=sera & salvata.tito!=fenwald & salvata.tito!=pizzik & salvata.tito!=hilde & salvata.tito!=renzo & salvata.tito!=kaelos))] ! scampato=io
[se bambini_morti=0 & sorte.tessa!=morta & sorte.cordaio!=morta & sorte.fornaia=morta & ((protagonista=sera & salvata.tito!=sera & salvata.tito!=no) | (protagonista=fenwald & salvata.tito!=fenwald & salvata.tito!=no) | (protagonista=pizzik & salvata.tito!=pizzik & salvata.tito!=no) | (protagonista=kaelos & salvata.tito!=kaelos & salvata.tito!=no) | (protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik & protagonista!=kaelos & (salvata.tito=sera | salvata.tito=fenwald | salvata.tito=pizzik | salvata.tito=hilde | salvata.tito=renzo | salvata.tito=kaelos)))] ! scampato=altri
[se (protagonista=sera & salvata.pescatore=sera) | (protagonista=fenwald & salvata.pescatore=fenwald) | (protagonista=pizzik & salvata.pescatore=pizzik) | (protagonista=kaelos & salvata.pescatore=kaelos) | (salvata.pescatore!=no & salvata.pescatore!=sera & salvata.pescatore!=fenwald & salvata.pescatore!=pizzik & salvata.pescatore!=hilde & salvata.pescatore!=renzo & salvata.pescatore!=kaelos)] ! da_pescatore=io
[se classe!=ladro & classe!=chierico & ((protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik) | presente.kaelos | caduto.kaelos)] ! entra hilde
[se (classe=ladro | classe=chierico) & ((protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik) | presente.kaelos | caduto.kaelos)] ! entra renzo
All’ospizio del porto una crepa attraversa il soffitto da una parete all’altra. Sotto, un letto scricchiola.
Io (tra sé): «L’ultima cosa che ricordo è la fontana. Chi mi ha portato qui? Non riesco neanche a sollevare la testa.»
[se protagonista!=fenwald & protagonista!=pizzik & protagonista!=kaelos] Io (tra sé): «Che mal di testa. Devo chiedere se sono usciti tutti dalla piazza.»
[se protagonista=fenwald] Io (tra sé): «Mi fa male anche solo seguire quella crepa con gli occhi. Quanto tempo è passato?»
[se protagonista=pizzik] Io (tra sé): «Che botta. Aspetta. La borsa ce l’ho ancora?»
[se protagonista=kaelos] Io (tra sé): «Prima di perdere i sensi c’era ancora gente in piazza. Quanti sono riusciti a uscire?»
[se classe!=ladro & classe!=chierico & ((protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik) | presente.kaelos | caduto.kaelos)] Al letto accanto Hilde alza la testa dalla fasciatura che sta rifacendo. Fa un cenno di saluto e finisce il nodo.
[se (classe=ladro | classe=chierico) & ((protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik) | presente.kaelos | caduto.kaelos)] Renzo è seduto vicino alla porta. Appena {nome} apre gli occhi, si alza in piedi.
Tea: «Mi sente? Provi a mettersi a sedere, piano. Appena può alzarsi ho bisogno del letto.»
Io: «Che fine hanno fatto quelli che sono usciti dalla fontana?»
[se sorte.tessa!=morta & sorte.cordaio=salva & bimbo.tessa=salvo & bimbo.cordaio=salvo] Tea: «I figli di Tessa hanno buttato la rete addosso a tutti. Il cordaio l’ha stretta con la gomena e Bastiano l’ha tenuta giù con una panca. Finché si sentiva la campana hanno continuato a dibattersi. Poi si sono fermati.»
[se sorte.tessa=morta | sorte.cordaio!=salva | bimbo.tessa=morto | bimbo.cordaio=morto] Tea: «La gente del mercato ha gettato una rete sugli annegati. Bastiano ci ha messo sopra una panca e l’ha tenuta ferma finché la campana ha smesso di suonare. Solo allora hanno smesso di dibattersi.»
[se sorte.cordaio=ferita | sorte.pescatore=ferita] Nel letto accanto un uomo col braccio steccato volta la faccia appena incrocia lo sguardo.
[se (caduto.hilde & !presente.hilde) | (caduto.renzo & !presente.renzo) | (caduto.fenwald & !presente.fenwald) | (caduto.sera & !presente.sera) | (caduto.pizzik & !presente.pizzik) | (caduto.kaelos & !presente.kaelos)] Tea dice chi non si è svegliato. Pronuncia ogni nome piano, poi aspetta in silenzio.
[se bambini_morti>=1 & casa=tessa] Io: «Chi c’era ancora alla fontana?»
[se bambini_morti>=1 & casa=tessa] Tea: «La famiglia di Tessa è ancora in piazza.»
[se bambini_morti>=1 & casa=tessa] Tea tira su la coperta al malato del letto accanto.
[se bambini_morti>=1 & casa=cordaio] Io: «Chi c’era ancora alla fontana?»
[se bambini_morti>=1 & casa=cordaio] Tea: «La famiglia del cordaio è ancora in piazza.»
[se bambini_morti>=1 & casa=cordaio] Tea tira su la coperta al malato del letto accanto.
[se bambini_morti>=1 & casa=fornaia] Io: «Chi c’era ancora alla fontana?»
[se bambini_morti>=1 & casa=fornaia] Tea: «I nipoti della fornaia sono ancora in piazza.»
[se bambini_morti>=1 & casa=fornaia] Tea tira su la coperta al malato del letto accanto.
? [eco] Mi alzo e rifaccio il letto. -> indizi {letto=rifatto}
  Tea corregge un angolo del lenzuolo.
? [colore] «Chi mi ha portato qui?» -> resta
  [se sorte.tessa=salva & bimbo.tessa=salvo] Tea: «Tessa. Per trascinarla fuori dalla piazza l’ha presa per uno stivale. Se lo cerca è sotto lo sgabello. L’altro ce l’ha ancora al piede.»
  [se sorte.tessa!=salva | bimbo.tessa=morto] Tea: «Bastiano. Per trascinarla fuori dalla piazza l’ha presa per uno stivale. Se lo cerca è sotto lo sgabello. L’altro ce l’ha ancora al piede.»
? [eco] Mi alzo e barcollo fuori. Il letto lo rifarà qualcun altro. -> indizi {letto=sfatto}
  Tea fa subito sdraiare un altro malato.
? [colore] «Ha qualcosa per la testa?» -> resta
  Tea: «Posso darle il cuscino ancora un momento. Poi mi serve per il letto.»
```

#### `indizi` — Sotto la vela

*3-fontana.txt, riga 275.* Si arriva da: `fontana_persa`, `polvere_no`, `leggenda`, `moneta_voto`, `moneta_si`, `polvere_si`, `moneta_no`, `moneta_occhi`, `famiglie`. Porta a: `moneta_occhi`, `moneta_no`, `polvere_si`, `moneta_si`, `moneta_voto`, `pescatore`, `leggenda`, `polvere_no`, `moneta_tenere`.

```text
== indizi | luogo: piazza | titolo: Sotto la vela | una | perla
[se persa_fontana=1 & !visto.indizi] Dall’ospizio alla piazza ci sono poche case. Alla fontana gli annegati sono ancora per terra, coperti con una vela. In tutto il quartiere nessuno ha voluto toccarli per paura che portasse sfortuna.
// ↓ aggiunta (agganci.txt, riga 1071)
[se persa_fontana=1 & morti>=1 & bambini_morti=0 & !visto.indizi] Dall’altra parte della piazza, lontano dalla vela, una donna è seduta accanto a un telo pulito. Sul selciato resta una striscia di sangue, anche dove hanno già versato secchi d’acqua.
// ↑ fine aggiunta
[se persa_fontana=1 & !visto.indizi] Io (tra sé): «Ecco perché guardano tutti da questa parte. A chi viene da fuori la sfortuna la lasciano volentieri.»
[se persa_fontana=0 & !visto.indizi] Qualcuno ha steso una vela sugli annegati. La gente che ha trovato riparo sotto i banchi è rimasta lì a guardare. Anche i più curiosi si fermano a parecchi passi dai piedi che spuntano da sotto la tela.
// ↓ aggiunta (agganci.txt, riga 1074)
[se persa_fontana=0 & morti>=1 & bambini_morti=0 & !visto.indizi] I vicini cercano un’altra tela. Non vogliono che i morti di Brel stiano sotto la stessa vela degli annegati. Una donna si accorge di avere le mani sporche di sangue e passa il lenzuolo a un altro.
// ↑ fine aggiunta

[se bambini_morti>=1 & !visto.indizi] Fra la vela e la prima fila di banchi c’è spazio per far passare un carro. Alla porta della bottega la gente si stringe per far entrare chi arriva dalla piazza.

[se persa_fontana=1 & !visto.indizi & perdita=bambino] Sulla soglia della bottega qualcuno si è seduto ad aspettare. «A quest’ora mi veniva sempre a cercare qui.» Un vicino si siede sul gradino accanto.
[se persa_fontana=1 & !visto.indizi & perdita=tutti] Alla porta della bottega i vicini si dividono le cose rimaste in piazza. Uno prende le chiavi di casa e chiede chi dei ragazzi ha un posto dove dormire.
[se persa_fontana=1 & !visto.indizi & perdita=adulto & casa!=pescatore] Sotto il tavolo di Bastiano una mano passa e ripassa il gesso sullo stesso tratto di strada. Ogni tanto si ferma per asciugare una guancia.
[se persa_fontana=1 & !visto.indizi & bambini_morti=2 & bimbo.fornaia=salvo] Anche a casa del cordaio stasera mancherà Lina.
[se persa_fontana=1 & !visto.indizi & bambini_morti=2 & bimbo.fornaia=morto] Anche a casa della fornaia stasera mancherà Tito.
[se persa_fontana=1 & !visto.indizi & bambini_morti=3] Anche a casa del cordaio e a casa della fornaia preparano la cena senza Lina e senza Tito.

[se visto.indizi & polvere=no] Un lembo della vela si solleva al vento.
[se visto.indizi & polvere=no] Io (tra sé): «Controllo che sotto sia tutto fermo.»
[se visto.indizi & polvere!=no] Qualcuno ha messo due candele accanto alla vela. Il vento le spegne, e un bambino le riaccende.
[se !visto.indizi] Sotto la vela gli annegati indossano abiti di buona stoffa, cuciti a mano. Al collo di ciascuno, in mezzo alle pieghe del colletto, c’è una monetina di bronzo appesa a un cordino. Su entrambe è impressa la stessa campana.
// ↓ aggiunta (agganci.txt, riga 306)
[se protagonista=fede_buona & !visto.indizi] Io (tra sé): «Se devo far posto a un ferito, come lo spiego a Lino? Gli ho promesso che il posto era suo.»
[se protagonista=fede_neutra & !visto.indizi] Io (tra sé): «Di questi due prendo le misure adesso. Se aspetto domani non avrò più lo stesso profilo.»
[se protagonista=fede_malvagia & !visto.indizi] Io (tra sé): «Avrei giurato che le voci venissero dal vetro. Qui vicino non c’è un bicchiere intero.»
// ↑ fine aggiunta
[se proprio & protagonista=rete & !visto.indizi & sorte.tessa!=morta & bimbo.tessa=salvo] Io (tra sé): «Il più giovane dei figli di Tessa ha il fodero vuoto. Mi vede guardare e ci posa sopra la mano.»
[se proprio & protagonista=tetti & !visto.indizi] Io (tra sé): «Sotto la vela spuntano le scarpe degli annegati. Dietro di me sento qualcuno strofinarsi le mani con la sabbia.»
[se moneta_sa!=no & polvere=no] Io (tra sé): «Devo ancora capire quando e come sono morti.»
// ↓ aggiunta (agganci.txt, riga 162)
[se !visto.indizi] Un marinaio del sud strappa due strisce dall’orlo della camicia. «Da noi copriamo gli occhi ai morti prima di affidarli ad Anubi. Mi tiene il filo? A bordo ho un ago per riattaccare l’orlo.»
// ↑ fine aggiunta
? [colpa morte lieve] [bivio] [se privilegio=criminale & moneta_sa=no & !visto.moneta_no] Faccio vedere il bronzo al banco delle ostriche per venderlo al miglior offerente. -> moneta_occhi {ira_fatto=stima}
? [bivio] [animo caos] [se privilegio=teatrante & moneta_sa=no & !visto.moneta_no] [prova inganno 12 con vantaggio] Alzo la moneta e comincio un discorso sulle sue origini. Intanto guardo chi si agita. -> moneta_occhi / moneta_no
? [bivio] [se privilegio=becchino & polvere=no] Sostengo la nuca con la tela e allento il colletto per vedere se ha ancora acqua in bocca. -> polvere_si
? [eco] [se proprio & protagonista=tetti & seguito=0 & sorte.tessa!=morta & bimbo.tessa=salvo] Torno al cortile e chiedo a Tessa di aiutarmi a staccare la rete dal chiodo. -> resta {seguito=1}
  Dal risvolto cade una striscia di lino con la calce ancora umida dentro. Tessa la apre e riconosce i punti che ha fatto lei.
? [eco] [se proprio & protagonista=rete & seguito=0 & sorte.tessa!=morta & bimbo.tessa=salvo] Mostro al più giovane la fettuccia a fiori. «Ha visto chi ha buttato in acqua lo sgabello?» -> resta {seguito=1}
  Il ragazzo fa strada fino alla tettoia. Nel varco fra due assi passa appena uno sgabello messo di costa. Con le mani mostra come l’ha girato per farlo cadere in acqua.
? [bivio] [se moneta_sa=no & !visto.moneta_no] [prova storia 12] Esamino il bordo e il conio della moneta per capire da dove viene. -> moneta_si / moneta_no
? [bivio] [se moneta_sa=no & !visto.moneta_no & (classe=paladino | classe=chierico)] [prova religione 12] Guardo la campana sulla moneta. A chi era rivolto il voto? -> moneta_voto / moneta_no
? [bivio] [animo caos] [se moneta_sa=no & !visto.moneta_no & classe=ladro] [prova inganno 12] La mostro in giro come se sapessi che cos’è, e guardo chi abbassa gli occhi. -> moneta_occhi / moneta_no
? [bivio] [se moneta_sa=no & !visto.moneta_no & protagonista=kaelos] [prova persuasione 12] Mostro la moneta ai vicini. «A chi devo chiedere il saldo?» -> moneta_occhi / moneta_no
? [bivio] [se moneta_sa=no & !visto.moneta_no] [prova storia 12 di fenwald] La passo a Fenwald, che la sta già fissando. -> moneta_si / moneta_no
? [bivio] [se moneta_sa=no & !visto.moneta_no] [prova religione 12 di sera] Chiedo a Sera a quale santo sia dedicata la campana sulla moneta. -> moneta_voto / moneta_no
? [bivio] [se moneta_sa=no & !visto.moneta_no & classe=guerriero] [prova intimidire 12] La alzo in mezzo alla piazza. «Di chi è questa?» -> moneta_occhi / moneta_no
? [colore] [se moneta_sa=no & visto.moneta_no & sorte.pescatore=salva] Mostro la moneta al vecchio pescatore che tossisce sullo sgabello. «La riconosce?» -> pescatore
? [bivio] [se moneta_sa=no & visto.moneta_no & sorte.pescatore!=salva] Porto la moneta al banco della bottonaia. «Ha mai visto una campana come questa?» -> leggenda {moneta_sa=leggenda}
? [bivio] [se moneta_sa=no & visto.moneta_no & privilegio=sapiente] [prova storia 12] Riguardo la moneta con calma. Un disegno così l’ho già visto su qualche libro. -> moneta_si / moneta_no
? [bivio] [se polvere=no] [prova medicina 10] Apro il colletto a uno di loro e guardo com’è morto. -> polvere_si / polvere_no
? [bivio] [se polvere=no & privilegio=minatore_pietragrigia] Guardo le labbra. Riconosco la polvere di miniera nelle pieghe della pelle. -> polvere_si
? [bivio] [se polvere=no] [prova medicina 10 di hilde] «Hilde, puoi controllare di che cosa sono morti?» -> polvere_si / polvere_no
? [bivio] [se polvere=no] [prova medicina 10 di fenwald] «Fenwald, lei ha studiato medicina?» «Ho letto dei libri.» -> polvere_si / polvere_no
? [colore] [se classe=chierico] Recito la preghiera lunga per chi è morto in mare. -> resta
  A metà della preghiera si uniscono altre voci.
  [se sorte.tessa!=morta & bimbo.tessa=salvo] Tessa la sa a memoria e continua a occhi chiusi.
? [colore] Raccolgo le due monete. Bisogna decidere che cosa farne. -> moneta_tenere
// ↓ aggiunta (agganci.txt, riga 162)
? [colore] [se credente & culto=morte] Sostengo la testa del primo annegato mentre il marinaio annoda la benda. -> resta
? [colore] [se credente & culto=luce] Sposto la vela perché le famiglie possano vedere bene i volti. -> resta
// ↑ fine aggiunta
```

#### `moneta_si` — La moneta di Merenvale

*3-fontana.txt, riga 322.* Si arriva da: `indizi`. Porta a: `indizi`.

```text
== moneta_si | luogo: piazza | titolo: La moneta di Merenvale
! moneta_sa=storia
Io (tra sé): «Sul bordo manca metà del nome. Ma se seguo le lettere a partire dalla campana…»
[se protagonista=fenwald] Io (tra sé): «Riconosco il nome sulla moneta. È Merenvale, la città del Tomo delle Maree, sprofondata tre secoli fa a dieci miglia da qui. A Cinderwick ho visto le carte nautiche di corte. Dove c’era la città resta un rettangolo più chiaro. Hanno raschiato via Merenvale dalla carta.»
[se protagonista!=fenwald & presente.fenwald] Fenwald: «Qui c’era scritto “Merenvale”. È una città affondata tre secoli fa. L’hanno cancellata dalle carte di corte. Cioè, hanno raschiato la pergamena proprio dove c’era la città.»
[se protagonista!=fenwald & !presente.fenwald] Io (tra sé): «Quel nome sulla moneta dev’essere Merenvale, la città sprofondata delle storie. Le nonne le raccontavano per far rientrare i bambini. Non sapevo che la città fosse esistita davvero.»
? [colore] «Perché quei morti sono usciti dalla fontana proprio oggi, con le monete di Merenvale al collo?» -> indizi
  Nessuno risponde. Dal banco di Bastiano viene ancora un breve tintinnio.
? [colore] Dico «Merenvale» ad alta voce per vedere chi si gira. -> indizi
  Si gira una donna con la spesa. Fa un gesto con le dita, di quelli che si imparano prima di parlare, e cambia strada.
```

#### `moneta_voto` — Un voto

*3-fontana.txt, riga 333.* Si arriva da: `indizi`. Porta a: `indizi`.

```text
== moneta_voto | luogo: piazza | titolo: Un voto
! moneta_sa=voto
[se protagonista=sera] Io (tra sé): «Al santuario ce n’è una uguale in un cassetto. Sulla busta Madre Alba ha scritto “chiedere”. Tutte le volte che l’ho aperta ho pensato di domandarle a chi.»
[se protagonista!=sera & presente.sera] Sera: «Al santuario ne abbiamo una uguale. Sta in un cassetto, in una busta con scritto “chiedere”. Io non ho mai chiesto.»
[se protagonista=kaelos] Io (tra sé): «Sembra una ricevuta appesa al collo. Non c’è la data di chiusura.»
Io (tra sé): «Riconosco la campana di Merenvale, la città sprofondata tre secoli fa. Santa Maren veniva da lì. Nelle prediche di Brel si dice solo che veniva dal largo.»
? [colore] «Che cosa promettevano, con questa al collo?» -> indizi
  Io: «Qui dietro c’è scritto “ascolto”. Sarà una promessa o un ordine?»
? [colore] Richiudo la mano sulla moneta e dico due parole per i morti. -> indizi
  Un paio di persone si tolgono il cappello. Bastiano, che non ce l’ha, si toglie il grembiule.
```

#### `moneta_occhi` — Il ricettatore

*3-fontana.txt, riga 344.* Si arriva da: `indizi`. Porta a: `indizi`.

```text
== moneta_occhi | luogo: piazza | titolo: Il ricettatore
! moneta_sa=occhi
[se protagonista=kaelos] Io (tra sé): «Ogni volta che chiedo di chi sia il debito, quello delle ostriche abbassa gli occhi e si strofina il pollice. Vediamo se parla.»
[se protagonista!=kaelos] Io (tra sé): «Quello delle ostriche ha riconosciuto la moneta. Appena gliel’ho mostrata ha abbassato gli occhi e adesso continua a strofinarsi il pollice.»
[se !proprio] Ricettatore: «È una moneta di Merenvale. La città è sott’acqua da tre secoli. Mettila via, {nome}, che la gente guarda.»
[se proprio] Ricettatore: «È una moneta di Merenvale. La città è sott’acqua da tre secoli. Mettila via, che la gente guarda.»
? [colore] «Quanto vale?» -> indizi
  Ricettatore: «Se vuoi che te la compri, passa più tardi. Qui siamo in mezzo al mercato.»
? [colore] «Chi la compra?» -> indizi
  Ricettatore: «Io. Quando avrai smesso di sventolarla.»
```

#### `moneta_no` — Bronzo

*3-fontana.txt, riga 355.* Si arriva da: `indizi`. Porta a: `pescatore`, `leggenda`, `indizi`.

```text
== moneta_no | luogo: piazza | titolo: Bronzo
Io (tra sé): «È bronzo. Vedo una campana, ma il bordo è troppo consumato. Non capisco da dove venga.»
[se presente.fenwald & protagonista!=fenwald] Fenwald: «L’ho già vista. Cioè, ho visto il disegno. Se avessi qui il mio libro potrei dirle dove.»
[se protagonista=fenwald] Io (tra sé): «Di quel disegno ho letto in fondo a una pagina a sinistra. Stavo mangiando una mela. Il titolo del libro non mi viene.»
[se sorte.pescatore=salva] Il vecchio pescatore, sul suo sgabello, tossisce.
? [colore] [se sorte.pescatore=salva] Chiedo al pescatore se riconosce la moneta. -> pescatore
? [bivio] [se sorte.pescatore!=salva] Chiedo alla bottonaia se sa da dove viene la moneta con la campana. -> leggenda {moneta_sa=leggenda}
? [colore] Prima finisco qui. -> indizi
```

#### `pescatore` — Il prezzo di una leggenda

*3-fontana.txt, riga 364.* Si arriva da: `indizi`, `moneta_no`. Porta a: `leggenda`.

```text
== pescatore | luogo: piazza | titolo: Il prezzo di una leggenda
[se da_pescatore=io] Il vecchio si sposta su un angolo dello sgabello.
Pescatore: «La riconosco, sì. Le racconto la storia per una pera. Mio padre le raccontava gratis ed è morto povero.»
Io (tra sé): «Gli mancano cinque denti. Dall’altro lato può ancora mordere una pera.»
? [bivio] [se privilegio=gente_banco & perdita=no] [costa 1 monete] Compro una pera al prezzo che si fanno fra loro quelli dei banchi. -> leggenda {moneta_sa=leggenda}
? [bivio] [animo caos] [se privilegio=gente_rete] «Le dico a che ora tornare al molo per trovare le pere senza pagarle. Ci sta?» -> leggenda {moneta_sa=leggenda}
  Pescatore: «Mi scriva l’ora qui sul polsino. A casa dirò che me lo ha detto il medico.»
? [bivio] [costa pera] Gli do la pera che ho in tasca. -> leggenda {moneta_sa=leggenda}
? [bivio] [se perdita=no & privilegio!=gente_banco] [costa 1 monete] Compro una pera dai bambini. Visto che alla fontana si sono salvati tutti, a noi la danno a metà prezzo. -> leggenda {moneta_sa=leggenda}
? [bivio] [se bambini_morti>=1] [costa 2 monete] Compro una pera al banco della frutta e la porto al pescatore. -> leggenda {moneta_sa=leggenda}
? [bivio] [se perdita=adulto] [costa 2 monete] Compro una pera dai bambini, che hanno appena alzato i prezzi. -> leggenda {moneta_sa=leggenda}
? [bivio] «E se invece di una pera le dessi una storia?» -> leggenda {moneta_sa=mezza}
  Io (tra sé): «Gli ho raccontato di quella volta che ho avuto paura. Ha ascoltato fino in fondo.»
  Pescatore: «Questa vale mezza pera. Le racconto metà di quello che so.»
? [colore] [se da_pescatore=io] «Alla fontana le ho salvato la vita.» -> resta
  Pescatore: «E io sono vivo, no? Siamo pari. La pera è a parte.»
```

#### `leggenda` — La città che vendette i morti

*3-fontana.txt, riga 381.* Si arriva da: `indizi`, `pescatore`, `moneta_no`. Porta a: `indizi`.

```text
== leggenda | luogo: piazza | titolo: La città che vendette i morti
// ↓ aggiunta (agganci.txt, riga 1077)
[se sorte.pescatore=morta] Bottonaia: «Per anni, tutte le mattine, ho sentito il vecchio raccontare la storia di quella moneta. Se non gliela racconto io adesso, chi gliela racconta?»
[se sorte.pescatore=ferita] Bottonaia: «Il vecchio è all’ospizio, ma la storia della moneta la so a memoria anch’io. Oggi gliela racconto gratis. Se passa a trovarlo, non glielo dica.»
// ↑ fine aggiunta
[se sorte.pescatore=salva] Pescatore: «Quella moneta viene da Merenvale. Era la città più ricca della costa. Aveva i tetti di rame e neanche un cimitero. Chi veniva da fuori pensava che laggiù non morisse nessuno. Invece i morti li vendevano.»
[se moneta_sa=leggenda & sorte.pescatore=salva] Pescatore: «Quando suonava la campana i morti restavano in città, e le famiglie che li avevano venduti si tenevano l’oro. Una notte di tre secoli fa il mare ha sommerso Merenvale con tutti quelli che ci abitavano. Mia nonna diceva che così avevano pagato anche i vivi.»
[se moneta_sa=mezza] Pescatore: «Mia nonna mi diceva anche a chi li vendevano. Ma questo è nell’altra metà.»
[se sorte.pescatore!=salva] Bottonaia: «Vede la campana? Questa è di Merenvale. Era la città più ricca della costa, coi tetti di rame. E sa quanti cimiteri avevano? Neanche uno. A chi veniva da fuori pareva che lì non morisse mai nessuno. Invece i morti li vendevano.»
[se sorte.pescatore!=salva] Bottonaia: «Le famiglie si tenevano l’oro della vendita e al suono della campana i morti restavano in città. Poi una notte, tre secoli fa, il mare ha coperto Merenvale con tutti quelli che ci abitavano.»
[se sorte.pescatore=salva] Il pescatore torna a guardare la lenza.
? [colore] «E lei ci crede?» -> indizi
  [se sorte.pescatore=salva] Pescatore: «Fino a stamattina la raccontavo per le pere.»
  [se sorte.pescatore!=salva] Bottonaia: «Fino a stamattina no.»
? [colore] [se sorte.pescatore=salva] «Sua nonna l’ha saputo da chi?» -> indizi
  Pescatore: «Dalla sua. In casa mia se la raccontano da allora. Se cerca qualcuno che l’abbia messa per iscritto, non saprei aiutarla.»
```

#### `polvere_si` — La polvere nera

*3-fontana.txt, riga 394.* Si arriva da: `indizi`. Porta a: `indizi`.

```text
== polvere_si | luogo: piazza | titolo: La polvere nera
! polvere=vista, +polvere_nera
Il primo bottone del colletto cede appena si solleva il mento dell’annegato.
Io (tra sé): «Se premo qui sotto le costole dovrebbe uscire l’acqua… Sento passare soltanto aria.»
[se presente.hilde] Hilde: «Trent’anni di porto e non ne avevo mai visto uno asciutto.»
Io: «Aspetta, sulle labbra c’è della polvere nera. È uscita insieme all’aria. Luccica e sa di sale. Ne raccolgo un po’ in questa tela.»
? [colore] «Questa polvere l’ha respirata.» -> indizi
  Io: «Ha respirato la polvere, non l’acqua. Nel posto da cui vengono questi annegati doveva esserci aria.»
? [colore] Gli richiudo il colletto, bottone per bottone. -> indizi
  Io (tra sé): «Nove bottoni. Chi l’ha chiuso l’ultima volta ne ha saltato uno.»
```

#### `polvere_no` — Dita nere

*3-fontana.txt, riga 405.* Si arriva da: `indizi`. Porta a: `indizi`.

```text
== polvere_no | luogo: piazza | titolo: Dita nere
! polvere=mani
Dal petto dell’annegato esce un soffio così brusco che sembra un colpo di tosse. Sulla tela accanto alla bocca si sparge una polvere fine.
Io: «Ho le mani piene di polvere nera.»
Io (tra sé): «Sa di sale. Anche dopo averle lavate alla fontana e strofinate sul grembiule di Bastiano, ho ancora le dita nere nelle pieghe.»
Bastiano: «Ehi, era pulito stamattina. Aspetti, per le mani le do uno straccio.»
? [colore] Nascondo le dita macchiate e torno a esaminare le monete. -> indizi
? [colore] [se protagonista=fenwald] Le confronto con le mie macchie d’inchiostro. -> indizi
  Io (tra sé): «Le macchie d’inchiostro sono opache. Questa polvere luccica.»
? [colore] Me ne farò una ragione. -> indizi
```

#### `moneta_tenere` — Due monete di bronzo

*3-fontana.txt, riga 416.* Si arriva da: `indizi`. Porta a: `ospizio_arrivo`.

```text
== moneta_tenere | luogo: piazza | titolo: Due monete di bronzo | perla
Io (tra sé): «Le due monete sono leggere. Mi aspettavo il bronzo freddo. È tiepido.»
// ↓ aggiunta (agganci.txt, riga 949)
[se credente & divinita=nerull] Io (tra sé): «Quando chiedo a Nerull che una vita finisca, intendo che finisca. Com’è che a questi una volta sola non è bastata?»
// ↑ fine aggiunta
[se moneta_sa!=occhi] Un uomo si fa largo fra i curiosi con un secchio di ostriche. A guardarle da vicino hanno tutte la stessa scheggiatura sul guscio. Sono copie fatte con uno stampo.
[se moneta_sa=occhi] Si fa avanti il ricettatore del banco delle ostriche.
Ricettatore: «Dieci monete d’oro per tutte e due. Ho visto da dove le hai prese. Dieci giorni fa da noi è passato un altro pezzo di bronzo. Quello faceva un ronzio che si sentiva attraverso la cassa.»
[se proprio & protagonista=carico] Io (tra sé): «Dal secchio delle ostriche spunta un capo di tela con la cimosa del mio carico.»
[se proprio & protagonista=commilitone] Io (tra sé): «Mentre il venditore di ostriche parla di dieci giorni fa mi torna in mente la guardia di Lupo al magazzino.»
[se guanti=scala] Io (tra sé): «“Da noi.” Le tre rampe dietro il magazzino delle reti. La cassa è scesa di lì dieci giorni fa.»
[se protagonista=pizzik] Io (tra sé): «“Da noi” vuol dire Sottoporto. Si ricorda che sono della gilda quando gli fa comodo.»
[se protagonista=kaelos] Io (tra sé): «Non sembra un ricordo di viaggio. Sembra la prova di un debito pagato a metà.»
? [colore] [se privilegio=criminale] «Quanto te ne resta, tolta la parte di chi ti tiene la porta?» -> resta
  Ricettatore: «A te posso dirlo. Una su dieci, e se la roba scotta devo portarmela giù da me.»
? [colore] [se privilegio=teatrante] Fingo di lanciare una moneta al venditore, ma la tengo fra le dita. -> resta
  Il venditore tende la mano per afferrare la moneta. Quando si accorge che è rimasta fra le dita di {nome} si mette a ridere.
? [colore] [se privilegio=becchino] Controllo il segno dei cordini sul collo per capire da quanto li portavano. -> resta
  Io (tra sé): «La pelle sotto il nodo è liscia. Devono averli portati abbastanza a lungo da consumare anche la cucitura del colletto.»
? [eco] [se proprio & protagonista=commilitone & seguito=0] Chiedo al venditore di portare a Lupo uno dei miei dadi, così saprà che sono qui. -> resta {seguito=1}
  Lo fa rotolare sul bordo della vasca prima di darlo a un facchino. Il facchino lo porta alla porticina delle spugne.
? [eco] [se proprio & protagonista=carico & seguito=0] «Prima delle monete mi fa vedere a chi ha consegnato sei balle di tela?» -> resta {seguito=1}
  Dal secchio spunta un foglio unto. Prima che il venditore riesca a rimetterlo via, la carta si strappa a metà.
  Io: «Questa parte la tengo io. Qui ci sono il numero delle balle e la sua firma.»
? [eco] Le tengo io. -> ospizio_arrivo {moneta_chi=io}
  Io (tra sé): «Le ho messe in due tasche diverse. Dopo dieci passi ho ancora una mano su ciascuna.»
? [eco] [se presente.fenwald & protagonista!=fenwald] «Fenwald, le studi lei.» -> ospizio_arrivo {moneta_chi=fenwald, fiducia_fenwald+1}
  Fenwald: «Le metto nel quaderno. Su due pagine diverse, voglio dire, così posso segnare quale viene da quale corpo.»
? [eco] [se presente.sera & protagonista!=sera] «Sera, sono più al sicuro con lei.» -> ospizio_arrivo {moneta_chi=sera, fiducia_sera+1}
  Sera prende le monete con un fazzoletto.
  Sera (in fretta): «Di solito le cose che mi affidano non finiscono bene.»
? [eco] [se presente.kaelos & protagonista!=kaelos] «Kaelos, le tenga in custodia lei.» -> ospizio_arrivo {moneta_chi=kaelos, fiducia_kaelos+1}
  Kaelos: «Le segno come deposito, non come proprietà. Quando le rivuole, me le chieda pure.»
? [eco] [se sorte.tessa!=morta & bimbo.tessa=salvo] Affido tutte e due le monete a Tessa. -> ospizio_arrivo {moneta_chi=tessa}
  Tessa infila le monete nell’orlo del grembiule e ripassa due volte la cucitura.
? [svolta] [animo bene] Le rimetto al collo dei due morti. -> ospizio_arrivo {moneta_chi=morti}
  Io (tra sé): «Rifaccio i nodi. Il ricettatore si è girato dall’altra parte.»
? [colpa morte grave] [svolta] [animo male 2] Accetto le dieci monete d’oro per entrambe. -> ospizio_arrivo {moneta_chi=vendute, monete+10, ira_fatto=bronzi}
  Il ricettatore conta l’oro in fretta. Quando lascia cadere le due monetine di bronzo nel secchio, tutte le ostriche fanno un salto.
  [se presente.sera & protagonista!=sera] Sera (gelida): «Erano al collo di qualcuno.»
  [se presente.hilde] Hilde (cupa): «Una coperta costa due monete. Così, per farti i conti.»
  [se presente.renzo] Renzo: «Mai vendere una cosa che il compratore ha paura di toccare.»
  [se presente.kaelos & protagonista!=kaelos] Kaelos: «Dieci monete per due ricevute di bronzo. Non sappiamo ancora chi le riscuoterà.»
? [colore] «Che cos’è passato da voi dieci giorni fa? Quella roba di bronzo che ronzava.» -> resta
  Ricettatore: «Era una cassa chiusa. Io la merce chiusa la lascio com’è. C’è una signora a Sottoporto che ricorda dov’è finita, ma per parlare chiede favori, non monete.»
```

### 4-ospizio.txt

#### `ospizio_arrivo` — Venti letti

*4-ospizio.txt, riga 3.* Si arriva da: `moneta_tenere`. Porta a: `letti`.

```text
== ospizio_arrivo | luogo: ospizio | titolo: Venti letti | perla
[se persa_fontana=0] L’ospizio del porto occupa una sola stanza, lunga abbastanza da ospitare due file di dieci letti. Dalle finestre spalancate entra l’odore del porto, che si mescola a quello del sapone sulle lenzuola.
[se persa_fontana=1] La corsia dell’ospizio sembra molto più lunga ora che si può percorrerla in piedi. Dall’ingresso si vede la crepa sul soffitto sopra il letto dove {nome} ha ripreso conoscenza.

Io (tra sé): «Venti letti e una brocca di terracotta per letto. Da dove viene allora quest’odore di metallo?»
Nel letto vicino alla porta un malato sussurra «Ascolta». Dall’altra parte della corsia, dopo qualche istante, un altro ripete la stessa parola.

[se protagonista=sera & !proprio] Io (tra sé): «Hanno visto il sole sulla mia sopraveste.»
[se protagonista=sera & proprio & divinita=sole] Io (tra sé): «Hanno visto la medaglia di Santa Maren.»
[se protagonista=sera & proprio & divinita!=sole] Io (tra sé): «Mi riconoscono dai turni alla porta.»
[se protagonista=sera] Io (tra sé): «Ho fatto appena in tempo a stringere una mano e se ne sono tese altre nove. Come faccio a passare oltre?»
[se protagonista!=sera & presente.sera] Appena vedono Sera, i malati le tendono la mano. Lei passa da un letto all’altro e le stringe tutte.
[se !presente.sera] All’aprirsi della porta qualcuno alza la testa. Guarda chi è entrato, poi torna a stendersi.
[se protagonista=kaelos] Io (tra sé): «Sul registro all’ingresso ho contato ventuno nomi. Prima di firmare che ognuno ha il suo letto vorrei vedere dove hanno messo il ventunesimo.»
[se presente.hilde] Hilde conta i malati ad alta voce indicandoli uno per uno. Arriva a ventuno.
[se presente.hilde] Hilde: «Quando sono partita erano sei.»

[se razza=goblin] La signora del terzo letto vede {nome} e infila in fretta il borsellino sotto il cuscino.
Tea: «Per le fasciature aspettate qui. Se qualcuno può aiutarmi, venga con me. E adesso lasciatemi passare, per favore.»
// ↓ aggiunta (agganci.txt, riga 1081)
[se ferite>=2] Lungo il muro i feriti della fontana aspettano sulle sedie o seduti su coperte ripiegate.
[se ferite>=2] Tea: «I letti erano venti anche stamattina e già ne mancava uno.»
[se sorte.pescatore=ferita & bambini_morti=0] In mezzo alla corsia il pescatore siede sul suo sgabello col braccio steccato.
[se sorte.pescatore=ferita & bambini_morti=0] Pescatore: «Tea, per la fasciatura le va bene una leggenda? Ne ho una che dura fino a cena.»
[se morti>=1 & bambini_morti=0] Tea: «Chi è morto alla fontana è nella stanza fredda. Il registro lo aggiorno stasera. Adesso mi serve una mano a girare il malato del sei.»
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 788)
[se devoto & divinita=drusco] Tea vede l’anello col sigillo al dito di {nome} e rimette nella cesta la benda che stava per porgere. «Se mi dà una mano coi feriti, a chi arriva il conto?»
[se devoto & divinita=drusco] Io: «A nessuno. Ho promesso al priore di Drusco un turno in corsia. Se mi dice a che ora finisce, mi fermo fino al cambio.»
[se devoto & divinita=drusco] Tea: «Allora tenga. Cominci da quello col braccio al collo, per favore.»
[se devoto & divinita=malora] Tea: «Al letto d’angolo c’è un marinaio che è rimasto tre giorni su uno scoglio. Per cortesia, prima di avvicinarsi si metta quella lanterna sotto la camicia. La sedia è pronta.»
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 179)
[se devoto & divinita!=drusco & (culto=guerra | culto=legge)] Tea: «Vedo il segno {dio:di}. Mi tenga in fila quelli che aspettano una benda, per favore.»
[se devoto & divinita!=malora & (culto=morte | culto=tenebra)] Tea: «Prima di mandarla al letto d’angolo ho chiesto se quel segno gli faceva paura. Ha detto che gli fa più paura restare solo. Le ho messo una sedia.»
[se devoto & !(culto=morte | culto=tenebra | culto=guerra | culto=legge)] Tea: «È qui per conto {dio:di}? Allora le affido la cesta delle pezze pulite. L’ultima me la tenga da parte.»
// ↑ fine aggiunta
[se brocche_tea=1] Tea riconosce {nome} e, in segno di gratitudine per l’aiuto di prima, indica uno sgabello col mento.
[se letto=rifatto] Io (tra sé): «Il mio letto è già occupato. Il lenzuolo è ancora rimboccato dove l’aveva sistemato Tea.»
[se letto=sfatto] Io (tra sé): «Tea ha visto come ho lasciato le lenzuola. È passata al letto dopo.»
? [eco] [se privilegio=mandriano] Richiamo fuori il cane che si è infilato fra i letti e lo faccio accucciolare sulla soglia. -> letti {fiducia_tea+1}
  Tea: «È la terza volta che entra. Se riesce a farlo restare lì, gli porto io gli avanzi.»
? [eco] [se privilegio=soldato] «Chi può stare in piedi faccia passare chi ha bisogno di sedersi.» -> letti {fiducia_tea+1}
  Si liberano tre sgabelli. Tea indica una coperta che spunta da sotto un letto. Lì sotto ce n’è un quarto.
? [colore] «Posso dare una mano. Da dove comincio?» -> letti
  Tea: «Faccia il giro dei letti e chieda a chi serve qualcosa.»
? [colore] «Siamo quelli della fontana.» -> letti
  [se dopo=vivi & bambini_morti=0 & ferite>=1] Tea: «Mi hanno detto che ha cercato subito i feriti. Ha fatto bene: ogni minuto conta.»
  [se dopo=vivi & bambini_morti=0 & ferite=0] Tea: «Mi hanno detto che ha guardato prima chi era ancora vivo. Di solito si fa ressa attorno ai morti.»
  [se dopo!=vivi & ferite>=1 & bambini_morti=0] Tea: «Lo so. Dalla fontana mi avete mandato un bel po’ di gente.»
  [se dopo!=vivi & perdita=no & ferite=0] Tea: «Lo so. Di chi era in piazza, quanti possono restare a darmi una mano?»
  [se dopo!=vivi & ferite=0 & perdita=adulto] Tea: «Lo so.»
  [se bambini_morti>=1] Tea finisce di strizzare una pezza. Per un momento la tiene sospesa sul catino.
  [se bambini_morti>=1] Tea: «Mi porti dell’acqua per lavare queste. Due secchi.»
? [colore] [se presente.hilde] Lascio che parli Hilde. -> letti
  Hilde: «Hai mangiato?»
  Tea: «Più tardi. Hai trovato i soldi?»
  Hilde e Tea si guardano un momento. Poi Tea va al letto successivo.
? [colore] [se classe=guerriero] «Non me ne intendo di cure. C’è qualcosa da trasportare?» -> letti
  Tea: «Sì, c’è sempre da portare acqua.»
? [colore] [se classe=ladro] «Posso dare un’occhiata in giro?» -> letti
  Tea: «Sì, purché lasci stare la roba dei malati.»
```

#### `letti` — Il giro dei letti

*4-ospizio.txt, riga 48.* Si arriva da: `ospizio_arrivo`, `ira_appello`, `brocche_no`, `brocche_si`, `brocche_orme`, `mina`, `rito_no`, `guarigione`, `giusto`. Porta a: `giusto`, `mina`, `brocche`, `prima_di_tea`, `ira_appello`.

```text
== letti | luogo: ospizio | titolo: Il giro dei letti | una | perla
[se !visto.letti] Tea comincia il giro dal primo letto vicino alla porta. Prima di sollevare la testa a un malato o cambiargli la pezza sulla fronte lo chiama per nome e aspetta che apra gli occhi. Quando si allontana, il manico della brocca è sempre dalla parte della mano buona.
// ↓ aggiunta (agganci.txt, riga 1088)
[se sorte.cordaio=ferita & bambini_morti=0 & !visto.letti] Il cordaio guarda i nodi delle tende della corsia. «Mi avvicina la sedia? Quelli lì glieli rifaccio anche con una mano sola.»
[se sorte.fornaia=ferita & bambini_morti=0 & !visto.letti] La fornaia ferma Tea per il grembiule. «In quanti sono a mangiare qui in corsia?»
[se sorte.fornaia=ferita & bambini_morti=0 & !visto.letti] Tea: «Ventuno. Anche se conta venti letti.»
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 167)
[se !visto.letti] Un ortolano con la febbre spalanca l’imposta. «Il medico mi ha detto di prendere il sole. Al resto penserà Pelor.»
[se !visto.letti] Il vicino gli richiude metà dell’imposta. «Da questa parte Mina ha appena preso sonno.»
// ↑ fine aggiunta
[se proprio & protagonista=corsia & !visto.letti] Dal fondo della corsia la donna di stanotte alza bene in vista la scodella che oggi ha tutta per sé.
[se proprio & protagonista=miniera & !visto.letti] Al dodicesimo letto un uomo ha ai piedi gli stessi stivali infangati dei carrettieri delle colline.
[se visto.letti & !ha.brocca_riga] Tea è appena a metà della corsia quando dal primo letto la chiamano di nuovo.
[se visto.letti & ha.brocca_riga] Durante il giro Tea si ferma a voltare le brocche che trova col manico dalla parte sbagliata.
[se privilegio=sapiente & !visto.letti] Io (tra sé): «Nei vecchi registri degli ospizi si segnava da dove veniva il malato. Qui le crocette sono a destra, dove di solito si scrive quello che gli danno.»
? [eco] [se privilegio=custode_soglia & !ha.fango & acqua!=capito] Seguo le impronte dalla soglia fino alle brocche e raccolgo un po’ di terra da sotto una base. -> resta {+fango}
  Io (tra sé): «In mezzo al fango grigio ci sono ancora le alghe. La pista parte dalla porta che dà sul fiume.»
? [eco] [animo bene] [se privilegio=mani_corsia & !visto.brocche] Cambio le pezze a un capo della stanza mentre Tea comincia dall’altro. -> resta {fiducia_tea+1}
  A metà della corsia le due pile di pezze pulite finiscono insieme.
  Tea: «Stavolta da che parte vuole cominciare?»
? [eco] [se privilegio=garante_carovane & !ha.registro] Confronto le date e le due colonne del registro e ne faccio una copia. -> resta {+registro}
  Io (tra sé): «Nove croci sotto C, dodici sotto F. Tutti gli arrivi dell’ultima settimana sono nella seconda colonna.»
? [eco] [se privilegio=scrivano & !ha.registro] Copio il foglio dei letti tenendo la stessa distanza fra le crocette. -> resta {+registro}
  Io (tra sé): «Venti righe e ventuno nomi. Ho dovuto stringere le lettere anch’io. Nove crocette sotto C e dodici sotto F.»
? [eco] [animo bene] [se privilegio=aggiustatutto] Fisso la traversa che cigola sotto il peso del primo malato. -> resta {fiducia_tea+1}
  Tea: «Grazie. Stanotte ho dovuto metterci sotto il piede per farlo dormire.»
? [eco] [se proprio & protagonista=miniera & seguito=0] Mostro al carrettiere il rammendo di Neri. «L’ha visto al terzo ponte?» -> resta {seguito=1}
  Il carrettiere riconosce la manica. Ha visto Neri attraversare il Verno e ricorda perfino il nome del barcaiolo.
  Io: «Me lo ripete piano? Lo scrivo qui sul polsino.»
? [eco] [se proprio & protagonista=corsia & seguito=0] Disegno due scodelle accanto ai due nomi sulla stessa riga e ricontrollo il foglio. -> resta {seguito=1, fiducia_tea+1}
  Tea porge la matita a {nome}. Al giro successivo le basta cercare sul foglio chi non ha la scodella accanto al nome per sapere dove fermarsi con la minestra.
? [colore] Mi siedo accanto al vecchio dell’angolo. -> giusto
? [colore] Vado dalla ragazzina che conta le crepe del soffitto. -> mina
? [bivio] Guardo bene le brocche. -> brocche
? [eco] [se privilegio!=garante_carovane & privilegio!=scrivano] Leggo il foglio appeso alla porta. -> resta {+registro}
  Io (tra sé): «Venti righe, ventuno nomi. Per ogni nome Tea segna la data e una crocetta, sotto C o sotto F. Nove sotto C, tutte di più di una settimana fa. Dodici sotto F. Che siano i posti dove Tea va a prendere l’acqua?»
? [colore] [se presente.hilde] Chiedo a Hilde che cosa ne pensa. -> resta
  [se acqua=capito] Hilde: «Ora chiudo le finestre. Con questa storia dell’aria li ho fatti stare al freddo.»
  [se acqua!=capito] Hilde: «Senti che aria di palude. Tieni aperto e, se trovi dell’aglio, mettilo nel brodo. Qui facciamo così da trent’anni.»
  [se polvere=vista & acqua!=capito] Hilde smette di parlare e si china sulla polvere nera nella tela.
? [colore] [se presente.fenwald & protagonista!=fenwald] Chiedo a Fenwald che cosa ne pensa. -> resta
  Fenwald: «Ha sentito anche lei? Dicono tutti la stessa parola. Se fosse la febbre, mi aspetterei che ognuno delirasse a modo suo. Forse sentono tutti lo stesso rumore.»
? [colore] [se presente.renzo] Chiedo a Renzo che cosa ne pensa. -> resta
  Renzo: «Controllerei l’acqua. In due assedi ho visto cedere chi l’aveva cattiva. Una volta toccò a noi.»
? [colore] [se presente.kaelos & protagonista!=kaelos] Chiedo a Kaelos che cosa ne pensa. -> resta
  Kaelos: «Controlli il registro alla porta. Veda se chi si è ammalato da poco ha bevuto acqua dello stesso posto.»
? [bivio] [se visto.brocche] «Tea, ha un momento?» -> prima_di_tea
// ↓ aggiunta (agganci.txt, riga 387)
? [svolta] [se devoto & (fede=ammonito | fede=disgrazia | fede=rinuncia)] Mi fermo al carro dei cambi. Voglio parlare del mio servizio. -> ira_appello {ira_dove=letti}
// ↑ fine aggiunta
```

#### `giusto` — Il vecchio dell’angolo

*4-ospizio.txt, riga 88.* Si arriva da: `letti`. Porta a: `letti`, `guarigione`, `rito_no`.

```text
== giusto | luogo: ospizio | titolo: Il vecchio dell’angolo
Nel letto d’angolo, il più lontano dalla porta, Giusto tiene una mano dietro l’orecchio per raccogliere un suono. Ha fatto il campanaro di Brel per quarantun anni. Da quando ha la febbre si mette così anche di notte, con la testa fuori dal letto.
Giusto: «Ascolta.»
[se proprio & protagonista=campana] Io: «Stamattina, prima delle cinque, ho sentito suonare anch’io. Aspetti che mi metto come lei.»
Giusto aspetta che in corsia torni il silenzio.
Io (tra sé): «Per un attimo mi è sembrato di sentire una nota.»
// ↓ aggiunta (agganci.txt, riga 940)
[se divinita=ao | divinita=ao_classico] Giusto: «Ao? Quello che sta sopra tutti gli altri dèi? E stai qui con la testa di lato come me? Credevo che a lui si potesse parlare tutta la vita senza sentire una risposta.»
[se divinita=ao | divinita=ao_classico] Io: «Infatti non mi ha mai risposto. È la campana che cerco di sentire. Mi fa un po’ di posto?»
// ↑ fine aggiunta
? [eco] [se proprio & protagonista=campana & seguito=0] Batto sul legno del letto il tempo che passava fra i colpi prima dell’alba. -> resta {seguito=1, ascolta=1}
  Giusto posa la mano su quella di {nome} per interrompere i colpi. Poi si sporge dal letto e continua a battere lo stesso ritmo con un dito sul pavimento.
? [eco] Aspetto in silenzio. -> letti {ascolta=1}
  Io (tra sé): «Qualcuno tossisce. Sento il fruscio delle coperte e, giù al porto, il cigolio di una carrucola.»
  Giusto indica il pavimento.
  Io (tra sé): «Adesso la sento anch’io. È una nota bassa. Se tengo la mano sulla gamba del letto la sento vibrare.»
? [colore] «Che cosa devo ascoltare?» -> resta
  Giusto: «Aspetta. Se continui a parlare non la senti.»
? [eco] [se privilegio=campanaro] «Le campane delle ore le riconosco. Questa non la conosco.» -> letti {ascolta=1}
  Giusto: «Oh, un collega. Allora conta con me. Dal momento che smetti di sentire la nota fino a quando ricomincia.»
? [colore] «È una campana?» -> resta
  Giusto: «Di campane me ne intendo. Questa fa una nota sola e poi c’è una pausa. A me pare che aspetti una risposta.»
? [bivio] [animo bene] [se classe=paladino & (fede=grazia | fede=ammonito) & guarito=nessuno] [costa 5 mani] Gli poso le mani sulla fronte. Posso usare questo potere per una persona sola, oggi. -> guarigione {curando=giusto}
? [bivio] [animo bene] [se classe=chierico & guarito=nessuno & curando=nessuno] [prova religione 12] Recito il rito della febbre. Per spezzarla dovrò prenderla su di me. -> guarigione / rito_no {curando=giusto}
? [bivio] [se protagonista!=sera & presente.sera & fiducia_sera>=3 & guarito=nessuno] [costa 5 mani di sera] Faccio cenno a Sera di avvicinarsi. Appena vede Giusto, si rimbocca le maniche. -> guarigione {curando=giusto, cura_sera=1}
? [colore] Gli aggiusto il cuscino e torno dagli altri. -> letti
```

#### `mina` — Mina e le crepe

*4-ospizio.txt, riga 111.* Si arriva da: `letti`. Porta a: `guarigione`, `rito_no`, `letti`.

```text
== mina | luogo: ospizio | titolo: Mina e le crepe
Mina ha dodici anni. È entrata all’ospizio per un polso rotto, e adesso, anche se porta ancora la fasciatura, con quella mano riesce a reggere la brocca piena. A tenerla a letto è la febbre che le è venuta qui in corsia.
Mina: «Ieri ho contato quarantacinque crepe sul soffitto. Oggi sono a quarantasei. Aspetta, forse quella l’ho contata due volte.»
// ↓ aggiunta (agganci.txt, riga 946)
[se credente & divinita=pelor] Io: «Ti insegno come conto le ore quando prego Pelor per un malato. Vedi la striscia di sole sul soffitto? Vediamo quante crepe attraversa prima di sera.»
// ↑ fine aggiunta
[se razza=goblin] Mina: «Lo sai che ti si muovono le orecchie quando ascolti?»
[se razza=dragonide | razza=tiefling | razza=mezzorco] Mina: «Ti posso chiedere una cosa sulla tua faccia? Va bene, magari dopo.»
[se protagonista=kaelos] Io: «Prima finiamo di contare le crepe, signorina.»
[se calce=1] Mina: «Hai della calce addosso. Scommetto che è stata mia cugina.»
? [colore] [se privilegio=accolito] «Vuoi che resti qui finché ti addormenti?» -> resta
  Mina: «Solo finché chiudo gli occhi. Se poi mi sveglio e non ci sei, lo so già che avevi da fare.»
? [eco] [se privilegio=imbiancatetti] «Se salgo sul davanzale ti dico se quelle due crepe si toccano.» -> resta {mina_crepe=1}
  Mina: «Aspetta che ti indico quali. Quelle sopra il mio letto le so già tutte.»
  Io: «Da quassù si vede bene. Fra le punte ci passa appena un’unghia, ma un po’ di spazio c’è. Contane due.»
? [eco] [se privilegio=cresciuto_strada & !ha.parola_mina] «Qui ti ascoltano quando dici che qualcosa non va? Anche con quello che ti danno da bere?» -> resta {+parola_mina}
  Mina: «No. Ho detto a Tea che l’acqua sapeva di fango e lei dava la colpa alla febbre. Ma la febbre mi è venuta dopo.»
? [eco] Conto le crepe con lei. -> resta {mina_crepe=1}
  Io: «Quarantasette. Ah, ne hai trovata un’altra. È corta. La contiamo per mezza?»
? [eco] [se privilegio!=cresciuto_strada] «Che cosa ti danno da bere?» -> resta {+parola_mina}
  Mina: «Acqua. Sapeva di fango e l’ho detto a Tea. Lei ha detto che era per via della febbre, solo che la febbre mi è venuta dopo.»
? [bivio] [animo bene] [se classe=paladino & (fede=grazia | fede=ammonito) & guarito=nessuno] [costa 5 mani] Le prendo la mano. È l’unica persona che posso curare così oggi. -> guarigione {curando=mina}
? [bivio] [animo bene] [se classe=chierico & guarito=nessuno & curando=nessuno] [prova religione 12] Provo il rito della febbre. Dura poco, di solito dopo devo sedermi. -> guarigione / rito_no {curando=mina}
? [bivio] [se protagonista!=sera & presente.sera & fiducia_sera>=3 & guarito=nessuno] [costa 5 mani di sera] Chiedo a Sera se può fare qualcosa per lei. -> guarigione {curando=mina, cura_sera=1}
? [colore] [animo bene] [se pane=1] Divido il pane della fornaia con lei. -> resta
  Ne mangia tre bocconi e tiene la crosta per giovedì, quando, dice, le verrà fame sul serio.
? [colore] «Se trovo un’altra crepa torno a dirtelo.» -> letti
```

#### `guarigione` — La febbre scende

*4-ospizio.txt, riga 136.* Si arriva da: `mina`, `giusto`. Porta a: `letti`.

```text
== guarigione | luogo: ospizio | titolo: La febbre scende
[se curando=mina] ! guarito=mina
[se curando=giusto] ! guarito=giusto
[se classe=chierico & cura_sera=0] ! pf-3
[se classe=paladino & cura_sera=0] Io (tra sé): «Sento la febbre diminuire sotto le mie mani. Per oggi ho esaurito le forze.»
[se classe=chierico & cura_sera=0] Io (tra sé): «Conosco tutte e undici le parole del rito. Alla nona sento la febbre passare dalla sua mano alla mia. Devo aggrapparmi al letto per riuscire a dire le ultime due.»
[se cura_sera=1] Sera chiude gli occhi e dalle dita le esce un filo di luce. Quando si spegne, rimane china ancora un po’. Oggi non potrà più curare nessuno in questo modo.
[se curando=mina] La fronte di Mina si asciuga. Appena si sente meglio, ricomincia a contare le crepe per vedere se le tornano i conti.
[se curando=giusto] Giusto stacca la mano dall’orecchio e si gira verso le voci degli altri letti. Ora riesce a sentirle.
[se curando=giusto] Giusto: «Quel suono viene dal mare. Qui lo sento salire dal pavimento. Dev’esserci una stanza sotto di noi. Il suono si ferma lì.»

Dall’altra parte della corsia qualcuno ha visto la cura e si sporge dal materasso per tendere una mano. Segue il vicino di letto. La voce si sparge per la corsia. Presto quasi tutti tendono una mano verso {nome}.
? [eco] [animo legge] Mi rivolgo a tutta la stanza. «Mi dispiace, per oggi non possiamo fare altre cure.» -> letti {dopo_cura=verita}
  Le mani scendono. Qualcuno dice grazie.
? [eco] [animo bene] Passo fra i letti e stringo la mano a chi la tende. -> letti {dopo_cura=gesto}
  Io (tra sé): «Al dodicesimo letto un uomo mi prende le mani. Si è accorto che le ho fredde.»
? [colore] Esco a prendere aria. -> letti
  Io (tra sé): «Resto a guardare le galline in cortile finché mi riprendo.»
```

#### `rito_no` — Il rito interrotto

*4-ospizio.txt, riga 155.* Si arriva da: `mina`, `giusto`. Porta a: `letti`.

```text
== rito_no | luogo: ospizio | titolo: Il rito interrotto
! pf-3
Io (tra sé): «Ho pronunciato solo le prime nove parole. La decima l’ha detta qualcun altro al posto mio. La voce veniva da sotto il pavimento.»
Io (tra sé): «Il rito non ha funzionato. Mi manca il fiato e ho le labbra salate.»
? [colore] «Domani ci riprovo.» -> letti
? [colore] «Chi l’ha detto?» -> letti
  Nessuno risponde. Giusto punta il dito verso il pavimento.
```

#### `brocche` — Venti brocche

*4-ospizio.txt, riga 163.* Si arriva da: `letti`. Porta a: `brocche_orme`, `brocche_si`, `brocche_no`.

```text
== brocche | luogo: ospizio | titolo: Venti brocche
Le brocche di terracotta sono tutte dello stesso vasaio. Sotto il manico di ciascuna è rimasta l’impronta del pollice con cui l’ha fissato all’argilla.
Io (tra sé): «Se giro questa verso la finestra si vede una riga nera sul fondo. Vediamo se c’è anche nelle altre.»
[se polvere=vista] Io (tra sé): «Sembra la polvere che ho raccolto nella tela.»
[se polvere=mani] Io (tra sé): «È lo stesso nero che mi è rimasto sulle dita.»
[se brocche_tea=1] Io (tra sé): «Una delle due che ho portato stamattina sapeva di fango.»
[se privilegio=minatore_pietragrigia] Io (tra sé): «Ho visto righe così sul fondo dei secchi che usano per lavare la pietra. Voglio vedere se si stacca anche questa.»
? [bivio] [se privilegio=cuoco_bordo] Avvicino al naso i due manici ancora umidi. Seguo l’odore di fango fino alla base. -> brocche_orme
? [bivio] [se privilegio!=mani_corsia & !strumento.borsa_erborista] [prova medicina 13] Annuso l’acqua e ne filtro un po’ nella manica. Ne assaggio una goccia prima di sputarla. -> brocche_si / brocche_no
? [bivio] [se privilegio=mani_corsia | strumento.borsa_erborista] [prova medicina 13 con vantaggio] Filtro un po’ d’acqua in una pezza pulita, come si fa con gli infusi, e guardo che cosa resta. -> brocche_si / brocche_no
? [bivio] [prova natura 13] Aspetto che l’acqua si fermi e controllo il deposito sul fondo. -> brocche_si / brocche_no
? [bivio] [prova indagare 13] Controllo orlo, manico e base delle brocche. -> brocche_orme / brocche_no
? [bivio] [prova natura 13 di hilde] «Hilde, mi aiuti a capire che cos’è questa riga?» -> brocche_si / brocche_no
? [bivio] [prova medicina 13 di fenwald] Porto una brocca a Fenwald e gli chiedo di esaminare l’acqua. -> brocche_si / brocche_no
? [bivio] [prova indagare 13 di pizzik] «Pizzik, se dovessi capire da dove arrivano queste brocche, dove guarderesti?» -> brocche_orme / brocche_no
```

#### `brocche_si` — L’acqua del Verno

*4-ospizio.txt, riga 179.* Si arriva da: `brocche`. Porta a: `letti`.

```text
== brocche_si | luogo: ospizio | titolo: L’acqua del Verno
! acqua=capito, +brocca_riga, +brocca_pulita
Io (tra sé): «Dodici brocche hanno la riga nera e un leggero odore di fango. Le altre otto sono pulite. In queste l’acqua ha lo stesso sapore della pioggia raccolta nelle cisterne.»
Io: «Sembra polvere di miniera. Potrebbe essere questa a farli ammalare. A monte di Brel c’è la miniera di Pietragrigia, ma credevo fosse chiusa da dodici anni.»
[se presente.hilde] Hilde (piano): «E io che continuavo a pensare che fosse l’aria della corsia.»
[se protagonista!=fenwald & presente.fenwald] Fenwald: «Dodici col deposito e otto senza. Direi che dobbiamo capire dove hanno riempito le dodici.»
? [colore] Metto da parte una brocca per tipo. -> letti
? [colore] Guardo Tea, che sta versando da bere. -> letti
  Tea versa da bere al quinto letto.
  Io (tra sé): «Vedo il fondo. È una delle otto pulite.»
```

#### `brocche_orme` — Fango d’argine

*4-ospizio.txt, riga 190.* Si arriva da: `brocche`. Porta a: `letti`.

```text
== brocche_orme | luogo: ospizio | titolo: Fango d’argine
! acqua=traccia, +brocca_riga, +fango
[se protagonista!=pizzik & presente.pizzik] Pizzik: «Guarda sotto. Otto sono pulite, le altre hanno ancora il fango attaccato. Vedi le alghe? Scommetto che sono proprio quelle con la riga nera.»
[se protagonista=pizzik | !presente.pizzik] Io (tra sé): «Otto brocche sono pulite. Alle altre dodici è rimasto attaccato il fango grigio dell’argine, con qualche alga. E sono proprio quelle che hanno la riga nera sul fondo.»
Io (tra sé): «Devo scoprire che cosa c’è nell’acqua del fiume. Chi sarà andato a prenderla? Fra tutti quelli che vanno e vengono qui dentro, solo Tea ha le scarpe bagnate.»
? [colore] Guardo le scarpe di Tea. -> letti
  Le scarpe sono legate con lo spago e una suola si stacca quasi del tutto.
? [colore] Ripulisco una base con il pollice e metto da parte le altre. -> letti
```

#### `brocche_no` — Acqua per terra

*4-ospizio.txt, riga 199.* Si arriva da: `brocche`. Porta a: `letti`.

```text
== brocche_no | luogo: ospizio | titolo: Acqua per terra
! acqua=forse, +brocca_riga
Una brocca sfugge alla presa e l’acqua corre sotto tre letti. La terracotta, per fortuna, è intatta. Tea arriva con lo straccio prima ancora che la brocca, rotolando, raggiunga il letto di fronte.
Tea: «Quella era l’acqua di Mina per stanotte.»
Lungo il bordo della pozza, dove le assi cominciano ad asciugarsi, è rimasta una riga nera. Tea ci passa sopra due volte con lo straccio senza riuscire a toglierla.
? [colore] Chiedo lo straccio e asciugo io. -> letti
  Tea esita un momento prima di cedere lo straccio.
? [colore] «E se fosse l’acqua?» -> letti
  Tea: «Ha trovato qualcosa nell’acqua?»
  La chiamano da un letto e lei si allontana.
```

#### `prima_di_tea` — Parlare con Tea

*4-ospizio.txt, riga 210.* Si arriva da: `letti`. Porta a: `confronto_tea`, `tea_sera`.

```text
== prima_di_tea | luogo: ospizio | titolo: Parlare con Tea | perla
A metà del giro Tea si ferma fra due letti con una brocca per mano. Sposta il peso da una gamba all’altra. Ogni volta che prova a posare le brocche, da qualche punto della corsia qualcuno la chiama per nome.
[se presente.hilde] Hilde (sottovoce): «Guarda come si regge in piedi. Chissà da quante ore è qui. Parlale piano.»
[se presente.renzo] Renzo (sottovoce): «È ancora di turno. Guarda come fa fatica a tenere gli occhi aperti.»
[se presente.sera & protagonista!=sera] Sera (sottovoce): «Credo che abbia diritto di sapere. Può cominciare facendole una domanda.»
[se presente.pizzik & protagonista!=pizzik] Pizzik (sottovoce): «Tieni pronti gli indizi. Guarda com’è stanca: a me verrebbe voglia di lasciar perdere.»
[se presente.kaelos & protagonista!=kaelos] Kaelos (sottovoce): «Una domanda per volta. Una persona così stanca le darebbe ragione pur di tornare al lavoro.»
? [bivio] «Dobbiamo parlare delle brocche.» -> confronto_tea
? [bivio] [animo bene] «Mi dia le brocche. Fino a stasera il giro lo faccio io.» -> tea_sera
  Tea passa una brocca alla volta e aspetta che siano ben ferme.
? [colore] «Da quanto lavora qui?» -> resta
  Tea: «Da quando è morta mia madre, qui all’ospizio. Sapevo dove tenevano le lenzuola e mi hanno chiesto di restare a dare una mano.»
// ↓ aggiunta (agganci.txt, riga 846)
? [colore] [se credente & pantheon=terre] «Da noi, prima del giro, si dice il nome di chi verrà a darci il cambio. Chi viene dopo di lei?» -> resta
  Tea: «Nessuno. Per ora ci sono solo io.»
? [colore] [se credente & pantheon=classico] «Posso fare il saluto che usano i soldati degli scudi rossi al tempio? Basta aprire la mano.» -> resta
  Tea: «Quello dei guaritori venuti con la fanteria? Provi col vecchio in fondo. A loro rispondeva.»
? [colore] [se credente & pantheon=reami] «Le reggo una brocca mentre saluto i malati. Per il saluto che si fa nei templi dei Reami mi bastano due dita.» -> resta
  Tea: «Come i carrettieri dei Reami, allora. Con l’altra tengono le redini. Prenda la più pesante.»
? [colore] [se credente & pantheon=norrene] «Le tengo il gomito? Da noi si saluta così chi ha le mani occupate.» -> resta
  Tea: «Mi pareva di riconoscere il saluto dei marinai del nord. Piano, che ieri ci ho preso lo stipite.»
? [colore] [se credente & pantheon=greche] «Qui si porta ancora un ramo d’ulivo a chi si alza dal letto per la prima volta?» -> resta
  Tea: «Da quando sono arrivati quelli delle isole. Guardi dietro la porta. Se ne prende uno, lo scuota fuori.»
? [colore] [se credente & pantheon=egizie] «Posso lasciare un fiore sul bordo della brocca, come nei templi del grande fiume?» -> resta
  Tea: «L’ultimo che mi hanno portato i barcaioli del sud ha fatto le radici. Lo vede sul davanzale?»
? [colore] [se credente & pantheon=celtiche] «Se le faccio un anello di giunco per il fondo, la brocca starà dritta anche sul letto.» -> resta
  Tea: «Come quelli che intrecciano le donne di Brigid dopo la preghiera? Me ne faccia due, per favore.»
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 989)
? [colore] [se divinita=ao | divinita=ao_classico] «Tea, mentre gli altri pregano per i malati io di solito rispondo a chi chiama. Come si chiama quello che ha appena alzato la mano?» -> resta
  Tea: «Piero. Se le chiede che ore sono gli dica quanto manca alla prossima scodella. Se gli dice l’ora mi tocca tornare a fare il conto sulle dita.»
// ↑ fine aggiunta
```

#### `confronto_tea` — Le domande sulle brocche

*4-ospizio.txt, riga 223.* Si arriva da: `prima_di_tea`. Porta a: `tea_vinta`, `tea_sera`.

```text
== confronto_tea | luogo: ospizio | titolo: Le domande sulle brocche
Tea posa le brocche e si asciuga le mani sul grembiule. Mentre aspetta la domanda tiene d’occhio la porta, da dove le arrivano le voci di chi è ancora in attesa di un letto.
@confronto tea
```

#### `tea`

*4-ospizio.txt, riga 227.*

```text
=== confronto tea | chi: Tea | luogo: ospizio | pazienza: 3 | vinto: tea_vinta | rinuncia: tea_sera
sbaglio: Tea: «Che cosa c’entra con l’acqua? Ho sette pezze da cambiare.»
sbaglio: Tea: «Venga a sedersi un momento. Ha bisogno di riprendere fiato.»
sbaglio: Tea: «Devo tornare ai letti. Se vuole aiutare, prenda le brocche.»
# uguali
Tea: «L’acqua è uguale in tutte le brocche. Ne metto una a ogni letto, venti in tutto.»
  incalza: Tea: «Sono tutte di terracotta, con un manico. Le ha fatte in una volta sola lo stesso vasaio. È morto, altrimenti potrebbe chiedere a lui.»
  oppone brocca_riga: Io: «Guardi questa riga nera. C’è anche nelle altre? Controlliamo insieme.» -> avanti
# terra
Tea: «In alcune c’è, in altre no. Secondo me è solo terracotta che si stacca dal fondo.»
  incalza: Tea: «La prima volta che ho visto quella riga? Una settimana fa, forse dieci giorni. Prima non so. A malapena avevo il tempo di riempirle.»
  oppone polvere_nera: Io: «Confronti la riga con la polvere che ho raccolto alla fontana. È la stessa che usciva dalla bocca degli annegati. Come ci sarebbe arrivata la terracotta?» -> avanti
# posto
Tea: «Le riempio tutte alla cisterna. L’acqua del fiume la uso solo per lavarle.»
  incalza: Tea: «Sono sessantadue gradini per la cisterna, quattro per il fiume. Quelle in fondo le ho riempite alla cisterna lunedì. Lunedì riuscivo ancora a fare tutte quelle scale.» {tea_scale=1, +brocca_pulita}
  oppone fango: Io: «Le dodici brocche sporche di fango sono anche quelle con la riga nera. È sicura di averle soltanto lavate al fiume?» -> avanti {tea_scale=1, +brocca_pulita}
# febbre
Tea: «Avevano già la febbre quando sono arrivati qui.»
  incalza: Tea: «Quasi tutti. Mina aveva un polso rotto. Quello gliel’abbiamo fatto guarire.»
  oppone parola_mina: Io: «Mina le ha detto che l’acqua sapeva di fango quando è arrivata per il polso. La febbre le è venuta dopo averla bevuta. Mi fa vedere una brocca della cisterna?» -> avanti {tea_notte=1, tea_scale=1, +brocca_pulita}
# notte
[se tea_scale=1] Tea: «Se non ce la faccio più con le scale vado al fiume. Mi sarà capitato qualche volta.»
  incalza: Tea: «Di notte. Quando mi chiamano in sei e sono sola, scendo al fiume. Se faccio le scale ci metto il doppio.» {tea_notte=1}
  oppone registro: Io: «Nel suo registro C sta per cisterna e F per fiume, vero? Guardi le date. Accanto a ogni nome che ha aggiunto questa settimana la crocetta è sotto la F.» -> avanti {tea_notte=1}
# colpa
[se tea_notte=1] Tea: «Se è l’acqua a farli ammalare, allora anche quella della cisterna fa male. Io ho dato da bere a tutti. A chi non riusciva a bere ho dato il cucchiaio.»
  incalza: Tea: «Mina diceva che sapeva di fango. Ha girato la faccia e io le ho tenuto ferma la testa.»
  oppone brocca_pulita: Io: «Questa l’ha riempita alla cisterna. Guardi il fondo, qui la riga nera non c’è. D’ora in poi attingiamo solo alla cisterna. Le do una mano io.» -> vinto
```

#### `tea_vinta` — Tea si siede

*4-ospizio.txt, riga 256.* Si arriva da: `confronto_tea`. Porta a: `tea_dopo`.

```text
== tea_vinta | luogo: ospizio | titolo: Tea si siede
! tea=convinta
Tea inclina la brocca verso la luce e ne controlla il fondo. Poi la posa e si siede tra il quinto e il sesto letto.
Tea: «Ho dato l’acqua del fiume a dodici malati. Vuole sapere chi sono? Me li ricordo tutti.»
[se ha.parola_mina] Mina: «Io l’avevo detto.»
[se ha.parola_mina] Mina (dopo una pausa): «Ormai non importa.»
[se presente.hilde] Hilde si piega piano sulle ginocchia e si siede accanto a Tea. Rimane lì in silenzio.
? [eco] «Sì, mi dica i nomi.» -> tea_dopo {tea_detto=nomi}
  Per ciascuno dei dodici Tea dice il nome e l’età. Di qualcuno ricorda anche su che fianco preferisce dormire. Arrivata al settimo si ferma. Ci vuole un po’ prima che le torni la voce.
? [eco] «La polvere arriva dal fiume. Lei cercava di farli bere.» -> tea_dopo {tea_detto=fiume}
  Tea: «Forse. Vorrei aver creduto a Mina quando mi ha detto del fango.»
  Si passa una mano sul grembiule e guarda la brocca per terra.
? [eco] «I nomi me li dirà dopo. Da oggi può riempire tutte le brocche alla cisterna.» -> tea_dopo {tea_detto=vero}
  Tea torna a guardare le brocche e riprende fiato.
? [eco] Mi siedo per terra accanto a Tea, senza parlare. -> tea_dopo {tea_detto=silenzio}
  Dal sesto letto scende una mano e si posa sui capelli di Tea. Il malato continua a dormire.
// ↓ aggiunta (agganci.txt, riga 669)
? [svolta] [se !fe_tea] [animo male 2] [colpa luce grave] «Se da oggi mi cura gratis, nessuno saprà che cosa ha dato da bere a quei dodici.» -> tea_dopo {fe_tea=1, fiducia_tea-1, ira_fatto=tea}
  Tea: «Giusto, ha un momento? Mercoledì le ho dato l’acqua del fiume. Ora le spiego perché le porto via la brocca.»
// ↑ fine aggiunta
```

#### `tea_dopo` — La cisterna sotto l’ospizio

*4-ospizio.txt, riga 273.* Si arriva da: `tea_vinta`. Porta a: `corridoio`.

```text
== tea_dopo | luogo: ospizio | titolo: La cisterna sotto l’ospizio
Tea si alza e svuota nello scolo le dodici brocche. Le dispone capovolte, una accanto all’altra, ad asciugare.
Tea: «La cisterna è qui sotto. In primavera Hilde ha fatto murare l’apertura sul fiume per via dei topi. Da qualche giorno quando scendo sento un rumore dietro il muro. Ieri, per la prima volta, ho dovuto lasciar andare il secchio.»
[se presente.hilde] Hilde: «Dimmi un po’. I topi sono entrati lo stesso?»
[se presente.hilde] Tea: «Subito.»
[se !presente.hilde & (classe=ladro | classe=chierico)] Tea: «Hilde è via da tre settimane a cercare soldi per l’ospizio. I topi sono entrati appena finiti i lavori.»
? [colore] «Andiamo a vedere che cosa c’è di sotto.» -> corridoio
  Tea: «Faccia attenzione vicino al bordo. Se cade, da qui non la sente nessuno.»
? [colore] «Che cosa è successo al secchio?» -> resta
  Tea: «Ho tirato. Il secchio si è alzato appena, poi qualcosa ha tirato dall’altra parte. Come quando qualcuno ti si aggrappa alla mano.»
? [colore] [se ascolta=1] «Ha sentito una nota bassa?» -> resta
  Tea guarda il letto di Giusto.
  Tea: «Giusto cerca di farmela sentire da martedì. Pensavo che avesse sete.»

// Aiutare Tea fino a sera: si perde mezza giornata.
```

#### `tea_sera` — Aiutare Tea

*4-ospizio.txt, riga 288.* Si arriva da: `prima_di_tea`, `confronto_tea`. Porta a: `brocche_sera`.

```text
== tea_sera | luogo: ospizio | titolo: Aiutare Tea
! ora=sera
[se visto.confronto_tea] Io: «Le domande possono aspettare. Dia qua le brocche.»
[se visto.confronto_tea] Più tardi, dall’altro capo della stanza, Tea alza la voce.
[se visto.confronto_tea] Tea: «Grazie per le brocche.»
[se tea_notte=1] Io (tra sé): «Venti brocche, due alla volta. Per arrivare alla cisterna ci sono sessantadue gradini; al fiume ne bastano quattro. Alla terza salita capisco perché Tea abbia cercato una scorciatoia.»
[se tea_notte=0] Io (tra sé): «Venti brocche, due alla volta. Per arrivare alla cisterna ci sono sessantadue gradini; al fiume ne bastano quattro. Alla terza salita la scorciatoia comincia a tentarmi.»
[se presente.renzo] Renzo porta quattro brocche alla volta, due per mano, senza versare una goccia. Quando si accorge che lo guardano, ne prende anche una quinta.
[se presente.hilde] Hilde lava e strizza le pezze bestemmiando piano in nanico. I malati si rilassano a sentirla.
[se presente.pizzik & protagonista!=pizzik] Pizzik fa sparire una moneta dietro l’orecchio di Mina e si fruga invano nella manica. Mina apre il pugno e gliela mostra.
[se presente.fenwald & protagonista!=fenwald] Fenwald legge a chi è ancora sveglio. Ha portato soltanto un trattato sulle rilegature e i malati lo ascoltano volentieri.
[se presente.kaelos & protagonista!=kaelos & sorte.fornaia=ferita & bimbo.fornaia=salvo] Kaelos riscrive la colonna delle date sul registro di Tea. Le righe sono così dritte che la fornaia chiede se presta il righello.
[se presente.kaelos & protagonista!=kaelos & (sorte.fornaia!=ferita | bimbo.fornaia=morto)] Kaelos riscrive la colonna delle date sul registro di Tea.
[se !presente.renzo & !presente.hilde & !presente.pizzik & !presente.fenwald & !presente.kaelos & (protagonista=sera | !presente.sera)] Io (tra sé): «Per venti letti ci siamo solo io e Tea.»
La chiazza di sole sul pavimento arriva fino agli ultimi letti.
? [eco] Cerco di imparare tutti e ventuno i nomi. -> brocche_sera {giro=nomi}
  Io (tra sé): «Al decimo nome ne confondo due.»
  Dall’altra parte della stanza Tea sente il nome sbagliato e lo corregge senza alzare gli occhi dal lavoro.
? [eco] Canto a bassa voce mentre verso l’acqua. -> brocche_sera {giro=canto}
  [se protagonista=sera] Io (tra sé): «A metà dell’inno ho rallentato fino a farne una ninna nanna.»
  [se protagonista=kaelos] Io (tra sé): «So un’unica strofa da carovana. La ripeto tre volte, piano, finché chi dorme al quarto letto smette di tossire.»
  [se protagonista!=sera & protagonista!=kaelos] Io (tra sé): «So metà della canzone da taverna. Dal terzo letto sento cantare il resto.»
? [eco] [animo bene] Fra un viaggio e l’altro rammendo due coperte. -> brocche_sera {giro=coperte}
  Io (tra sé): «A guardarli sono un disastro, questi punti. Però anche a tirare forte i lembi restano uniti.»
? [colore] [se classe=guerriero] Provo a fare cinque viaggi con quattro brocche per volta. -> resta
  Io (tra sé): «Al quarto viaggio mi gira la testa. Tea mi ferma e mi mette un panno freddo sulla nuca.»
  Tea: «Si sieda un minuto. Per le ultime brocche faccio io.»
? [colore] [se classe=chierico] Mi offro di recitare una preghiera per chi la vuole. -> resta
  Io (tra sé): «In quattro chiedono di pregare. Un quinto vuole che gli tenga la mano mentre ascolta.»
? [colore] «Tea, per un’ora posso cavarmela.» -> resta
  Tea dorme seduta per venti minuti. Ogni tanto socchiude un occhio per controllare i letti.
```

#### `brocche_sera` — Venti brocche in fila

*4-ospizio.txt, riga 320.* Si arriva da: `tea_sera`. Porta a: `scala_sera`.

```text
== brocche_sera | luogo: ospizio | titolo: Venti brocche in fila
! acqua=capito, tea=amica, +brocca_riga, +brocca_pulita
Io: «Ecco l’ultima sul davanzale. Si vede il fondo finché c’è il sole.»
Io: «Guardi le brocche in fila, Tea. In alcune si vede una riga nera. In quelle che abbiamo riempito oggi alla cisterna il fondo è pulito.»
Tea conta le brocche due volte. La seconda ripete il nome del malato a cui appartiene ciascuna.
Tea: «Mercoledì. L’ho vista mercoledì, quella riga. Mi sono detta che il giorno dopo avrei guardato meglio. Poi ho cominciato a rifare i letti e me ne sono dimenticata.»
[se presente.hilde] Hilde: «Io insistevo con l’aria e intanto gli davamo quest’acqua. Dai, fammi posto.»
? [eco] «Adesso l’abbiamo vista insieme.» -> scala_sera {tea_detto=insieme}
  [se !proprio] Tea: «Senti, è tutto il giorno che lavoriamo insieme e non ti ho ancora chiesto come ti chiami. Io sono Tea.»
  [se proprio] Tea: «Senti, è tutto il giorno che lavoriamo insieme. Io sono Tea.»
  [se !proprio] Io: «{nome}.»
  [se proprio] Io: «Piacere, Tea.»
  [se !proprio] Tea: «{nome}, mi passi lo straccio?»
  [se proprio] Tea: «Mi passi lo straccio?»
? [eco] Vuoto le brocche sporche nello scolo e le lavo. -> scala_sera {tea_detto=lavate}
  Tea prende uno straccio e si mette a strofinare. Alla terza brocca lo straccio si strappa in due. Si mette a ridere e porta una mano al fianco.
? [colore] «Da dove viene la polvere?» -> resta
  Tea: «La porta giù il Verno, dalla miniera di Pietragrigia. Sono dodici anni che l’hanno chiusa, almeno così dicono.»
```

#### `scala_sera` — Un secchio pesante

*4-ospizio.txt, riga 339.* Si arriva da: `brocche_sera`. Porta a: `corridoio`.

```text
== scala_sera | luogo: ospizio | titolo: Un secchio pesante
Sulla scala che scende alla cisterna, Tea si siede sul primo gradino per dividere la cena. Taglia una cipolla e offre la metà più grossa con una fetta di pane all’olio.
Tea: «Oggi abbiamo preso l’acqua vicino al bordo. Ieri ho calato il secchio al centro. Quando ho provato a tirarlo su, qualcosa ha tirato così forte che ho mollato la corda. Da allora sento un ronzio nella cisterna.»
Io: «Sento una nota bassa. Continua anche adesso. Vibrano anche i vetri dell’ospizio.»
[se guarito=giusto] Giusto, ormai senza febbre, riconosce un si bemolle. Dal letto dice che gli dà fastidio.
? [colore] «Scendo io a dare un’occhiata alla cisterna.» -> corridoio
  Tea: «Prima finisci la cipolla. Poi vai.»
? [colore] «Chi altro lo sa?» -> resta
  Tea: «Solo tu. Se l’avessi scritto a Hilde sarebbe tornata di corsa. E chi andava a chiedere i soldi per le coperte?»
```

#### `corridoio` — La porta in fondo

*4-ospizio.txt, riga 349.* Si arriva da: `scala_sera`, `tea_dopo`. Porta a: `confessione`, `scala`.

```text
== corridoio | luogo: corridoio | titolo: La porta in fondo | perla
// ↓ aggiunta (agganci.txt, riga 311)
[se protagonista=fede_buona & incarico_fede=barca] Io (tra sé): «Ho mandato a dire a Rina che può partire senza di noi. Le devo una giornata di lavoro.»
[se protagonista=fede_buona & incarico_fede=brande] Io (tra sé): «Ho fatto portare le due brande all’ingresso. Per portarle dentro mi serve qualcuno che tenga aperta la porta.»
[se protagonista=fede_neutra] Io (tra sé): «Ho paura che un giorno una madre riconosca nella mia cera un figlio che sta benissimo da un’altra parte.»
[se protagonista=fede_malvagia] Io (tra sé): «Se dico a chi affitta le nostre sale che anche noi ascoltiamo dietro la parete, a Cava Muta mi tolgono il lavoro.»

// ↑ fine aggiunta
[se ferite<=1] ! pozioni+2
[se ferite>=2] ! pozioni+1
[se presente.hilde & paga=meta] ! monete+1
La porta bassa in fondo al corridoio si apre sulla scala della cisterna. Sul primo gradino la pietra è bagnata e dal fondo della scala sale un ronzio continuo.
[se ferite<=1] Tea si ferma sulla soglia e porge due boccette avvolte in una pezza.
[se ferite>=2] Tea si ferma sulla soglia e porge una boccetta avvolta in una pezza.
[se tea=amica & ferite<=1] Tea: «Sono le mie ultime due pozioni di guarigione. Pensavo di tenerle per me. Prendile, giù ti serviranno di più.»
[se tea=amica & ferite>=2] Tea: «Mi resta una sola pozione di guarigione. L’altra è servita stamattina per i feriti della fontana. Tieni, portala con te.»
[se giro=nomi] Io (tra sé): «Mi salutano dai letti. Ricambio. Stavolta sbaglio un nome solo.»
[se giro=coperte] Io (tra sé): «Ho rammendato due coperte. Me le hanno chieste in quattro.»
[se giro=canto] Io (tra sé): «Al terzo letto cantano ancora la mia canzone. L’ultima strofa se la sono inventata.»
[se tea!=amica & ferite>=2] Tea: «Delle due pozioni di guarigione ne è rimasta una. L’altra è servita per i feriti della fontana. Se non le serve, me la riporti.»
[se tea!=amica & ferite<=1] Tea: «Sono due pozioni di guarigione. Quelle che non usate riportatele qui, per favore.»
// ↓ aggiunta (agganci.txt, riga 171)
Un portatore delle colline posa un sasso sul muretto del pianerottolo. «Da noi al valico si aggiunge una pietra al mucchio. Così Oreva indica la strada a chi si perde nella nebbia.»
Tea: «Se ne ha un’altra la metta al bivio di sotto. Ieri sono finiti in tre nella carbonaia.»
// ↑ fine aggiunta
[se ora=sera] Io (tra sé): «Abbiamo abbassato le fiamme per risparmiare olio. Da sotto la porta arriva aria fredda, a folate.»
[se ora=giorno] Io (tra sé): «È primo pomeriggio. Da sotto la porta sento aria fredda alle caviglie, a folate.»

[se presente.fenwald & protagonista!=fenwald] Fenwald ripete una frase in una lingua morta e ogni volta si ferma allo stesso verbo.
[se presente.pizzik & protagonista!=pizzik] Pizzik si china a esaminare la serratura e arriccia il naso quando si accorge che è già aperta.
[se presente.hilde & paga=lasciata] Hilde: «Tieni la scodella. Te l’avevo promessa.»
[se presente.hilde & paga=meta] Hilde: «La moneta che hai rimesso nel forziere mi è avanzata. Tieni.»
[se presente.hilde & paga=presa] Hilde: «Ho finito i soldi per la cisterna. Aspetta, quella cinghia della spada è lenta.»
[se presente.hilde & paga=presa] Hilde stringe la cinghia.
[se presente.renzo] Renzo fa il conto dei presenti. Poi ricomincia, toccando a ciascuno la spalla.
[se presente.sera & protagonista!=sera] Sera si allaccia lo scudo e chiede se qualcuno vuole pregare. Aspetta un momento e recita una breve preghiera a bassa voce per tutti.
[se presente.kaelos & protagonista!=kaelos] Kaelos controlla le cinghie dello zaino e prende posto vicino allo stipite con la balestra ancora scarica, appoggiata al petto.
[se privilegio=custode_soglia] Io (tra sé): «Il legno è liscio all’altezza del fianco. Per aprire con le mani occupate basta una spinta, proprio qui.»
? [svolta] [se protagonista=campana & confidente=nessuno] «Prima di scendere vorrei far sentire a qualcuno la nota di stamattina.» -> confessione
? [svolta] [se protagonista=rete & confidente=nessuno] «Prima di andare giù, posso raccontarvi cosa ho tirato su stamattina?» -> confessione
? [svolta] [se protagonista=corsia & confidente=nessuno] «Prima di scendere devo dire una cosa sulla cena dei malati.» -> confessione
? [svolta] [se protagonista=miniera & confidente=nessuno] «Vorrei dirvi perché cerco Neri. Lavoravamo insieme sulle colline.» -> confessione
? [svolta] [se protagonista=tetti & confidente=nessuno] «Mi tenete un momento la lampada? Vorrei mostrarvi dov’ero quando ho visto tagliare la rete.» -> confessione
? [svolta] [se protagonista=carico & confidente=nessuno] «Prima di scendere vorrei un parere su una firma. La mia.» -> confessione
? [svolta] [se protagonista=commilitone & confidente=nessuno] «Prima di prendere le scale vorrei raccontarvi di un cambio di guardia che ho saltato.» -> confessione
? [svolta] [se protagonista=sera & confidente=nessuno] Prima di scendere vorrei raccontare a qualcuno cos’è successo al santuario. -> confessione
? [svolta] [se protagonista=fenwald & confidente=nessuno] Chiudo il quaderno. «Prima di andare, vorrei dirvi una cosa sul Tomo.» -> confessione
? [svolta] [se protagonista=pizzik & confidente=nessuno] «Aspettate un momento. Devo dirvi che cos’è successo a Sottoporto.» -> confessione
? [svolta] [se protagonista=kaelos & confidente=nessuno] «Prima di scendere devo chiudere un conto rimasto aperto.» -> confessione
? [colore] Ricontrollo le cinghie. -> resta
  Io (tra sé): «Alzo gli occhi. Stanno stringendo anche le loro.»
? [colore] [se classe=guerriero] Sfodero la spada per provarne il peso prima di scendere. -> resta
  Un malato si affaccia nel corridoio. Dice «bello» quando vede la spada e torna a letto.
? [colore] [se classe=chierico] Benedico le lampade prima di scendere. -> resta
  [se tea=amica] Tea: «Quella a sinistra perde dal beccuccio. Buttaci un occhio, già che ci sei.»
  [se tea!=amica] Tea: «Quella a sinistra perde dal beccuccio. Ci butti un occhio, già che c’è.»
? [eco] [animo bene] [se tea!=amica] [costa 1 monete] Do una moneta a un ragazzo perché vada a prendere un’altra lampada per l’ospizio. -> resta {fiducia_tea+1}
  Tea appende al centro della stanza la lampada da due soldi. Venti facce si voltano verso la luce e qualcuna sorride.
? [colore] Apro la porta. -> scala
// ↓ aggiunta (agganci.txt, riga 311)
? [svolta] [se protagonista=fede_buona & confidente=nessuno] «Prima di scendere vorrei raccontarvi una cosa sul viaggio dei malati.» -> confessione
? [svolta] [se protagonista=fede_neutra & confidente=nessuno] «Ho una faccia di cera nella sacca. Vorrei parlarne con qualcuno.» -> confessione
? [svolta] [se protagonista=fede_malvagia & confidente=nessuno] «Vorrei dire a qualcuno come ci guadagniamo da vivere a Cava Muta.» -> confessione
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 691)
? [eco] [se !fe_turni] [animo caos] Stacco il foglio dei turni. «Stasera decidete voi a coppie chi sveglia chi per bere.» -> resta {fe_turni=1}
  Tea riscrive i nomi. Al primo letto le chiedono di tenere insieme i due vicini che hanno già regolato la sveglia.
// ↑ fine aggiunta
```

#### `confessione` — La confessione

*4-ospizio.txt, riga 398.* Si arriva da: `corridoio`. Porta a: `confessione_dopo`, `scala`.

```text
== confessione | luogo: corridoio | titolo: La confessione
[se protagonista=sera] Io (tra sé): «Da dieci giorni cerco le parole. Quella notte ho aperto la porta piccola con la mia chiave. Ho lasciato entrare la pellegrina coi guanti neri.»
[se protagonista=sera & chiave=collo] Io (tra sé): «Sotto la tunica la chiave è calda.»
[se protagonista=sera & chiave=mano] Io (tra sé): «Ho la chiave in mano. Potrei cominciare mostrando questa.»
[se protagonista=fenwald] Io (tra sé): «Il Tomo era nello scaffale alto. Solo la mia allieva sapeva dove nascondevo la chiave. Gliel’ho detto io. Era così brava. Mi piaceva vederla imparare.»
[se protagonista=pizzik] Io (tra sé): «A Sottoporto lo sanno tutti. Duecento monete. Qui nessuno mi ha ancora chiesto quanto devo.»
[se protagonista=kaelos] Io (tra sé): «Un patto con il Creditore. Tre anime oneste entro un anno. Io ho già deciso di non consegnarle, ma il silenzio di questi dieci giorni non mi rassicura.»
[se protagonista=campana] Io (tra sé): «Se provo a rifarla qui, con tutto questo rimbombo, magari la sento tornare indietro.»
[se protagonista=rete] Io (tra sé): «Se dico dello sgabello rideranno. Devo cominciare dal taglio.»
[se protagonista=corsia] Io (tra sé): «Continuo a vedere quei due nomi stretti sulla stessa riga.»
[se protagonista=miniera] Io (tra sé): «Potrei cominciare da quando mi ha chiesto di partire con lui.»
[se protagonista=tetti] Io (tra sé): «Col dito potrei disegnare il cortile nella polvere qui per terra.»
[se protagonista=carico] Io (tra sé): «Mi è più facile dire quanto costa la tela che spiegare perché ho firmato.»
[se protagonista=commilitone & seguito=0] Io (tra sé): «Ho ancora in tasca i dadi che Lupo mi ha chiesto di portare.»
[se protagonista=commilitone & seguito=1] Io (tra sé): «Mi è rimasto un dado solo in tasca. Chissà se l’altro è già arrivato a Lupo.»
Io (tra sé): «A chi lo dico?»
? [bivio] [se presente.hilde] Lo racconto a Hilde. -> confessione_dopo {confidente=hilde, fiducia_hilde+1}
? [bivio] [se presente.renzo] Lo racconto a Renzo. -> confessione_dopo {confidente=renzo, fiducia_renzo+1}
? [bivio] [se presente.fenwald & protagonista!=fenwald] Lo racconto a Fenwald. -> confessione_dopo {confidente=fenwald, fiducia_fenwald+1}
? [bivio] [se presente.sera & protagonista!=sera] Lo racconto a Sera. -> confessione_dopo {confidente=sera, fiducia_sera+1}
? [bivio] [se presente.pizzik & protagonista!=pizzik] Lo racconto a Pizzik. -> confessione_dopo {confidente=pizzik, fiducia_pizzik+1}
? [bivio] [se presente.kaelos & protagonista!=kaelos] Lo racconto a Kaelos. -> confessione_dopo {confidente=kaelos, fiducia_kaelos+1}
? [se !fe_tea] [bivio] Lo racconto a Tea. -> confessione_dopo {confidente=tea, fiducia_tea+1}
? [svolta] Tengo la cosa per me e apro la porta. -> scala
  Io (tra sé): «Ho la mano sulla porta. Aspettano che apra.»
```

#### `confessione_dopo` — Dopo la confessione

*4-ospizio.txt, riga 424.* Si arriva da: `confessione`. Porta a: `scala`.

```text
== confessione_dopo | luogo: corridoio | titolo: Dopo la confessione
[se protagonista=sera] Io: «Quella notte pioveva. Ho aperto io la porta del santuario alla pellegrina. Ha detto che voleva accendere una candela per sua madre e l’ho lasciata passare. Madre Alba ancora non lo sa.»
[se protagonista=fenwald] Io: «Per due inverni ho insegnato alla mia allieva a leggere, tracciare e sciogliere le rune. Quella dello scaffale era intatta. Solo lei sapeva dove tenevo la chiave. Gliel’ho detto io. Insieme al Tomo è sparito il suo vaso di menta. Ho paura che il libro l’abbia preso lei.»
[se protagonista=pizzik & visto.pizzik_buttafuori] Io: «Devo duecento monete alla gilda. Sì, d’oro. Mi hanno già mandato qualcuno a salutarmi. Se nei prossimi giorni vi manca qualcosa, adesso sapete perché.»
[se protagonista=pizzik & !visto.pizzik_buttafuori] Io: «Devo duecento monete alla gilda. Sì, d’oro. Il buttafuori sa dove trovarmi. Se nei prossimi giorni vi manca qualcosa, adesso sapete perché.»
[se protagonista=kaelos] Io: «Ho un patto aperto con il Creditore. Mi ha chiesto tre anime oneste entro un anno. Non ho intenzione di consegnarle. Da dieci giorni non sento più la sua voce nei pozzi.»
[se protagonista=campana] Io: «Prima dell’alba ho sentito quella campana. Alla fontana l’ho riconosciuta subito. Quando si è rotto il bicchiere mi ha fatto piacere che la sentissero tutti. Mi vergogno a dirlo, con la paura che avevano.»
[se protagonista=rete] Io: «Ho preso in prestito una rete. Ho trovato un coltello fra le maglie e ho pensato di rammendare il taglio senza dire niente a chi me l’ha prestata. Eppure da chi l’ha tagliata pretendo di sapere tutto.»
[se protagonista=corsia] Io: «Quando ho contato le porzioni ho pensato di tagliare il pane a fette più sottili. Mi vergogno di quanto ci ho messo a pensare che potevo dare via il mio.»
[se protagonista=miniera] Io: «Neri mi aveva chiesto di fare la strada insieme. Ho detto che avevo da fare. Avrei potuto rimandare tutto di un giorno. Ora ho la sua roba e ancora non so dove sia.»
[se protagonista=tetti] Io: «Dal tetto ho visto tagliare una rete. Ho gridato e quello è scappato. La prima cosa che ho fatto dopo è stata guardarmi le mani per vedere se avevo addosso la stessa calce.»
[se protagonista=carico] Io: «Ho garantito per sei balle di tela senza avere i soldi per pagarne nemmeno una. Il garzone mi ha chiesto quanto rischiavo. Gli ho detto solo che era più di quello che avevo.»
[se protagonista=commilitone] Io: «Una volta ho lasciato Lupo di guardia due turni di fila. Dormivo e lui mi ha lasciato dormire. Da quando ho letto la sua lettera mi chiedo da quante ore sia in piedi.»
// ↓ aggiunta (agganci.txt, riga 321)
[se protagonista=fede_buona] Io: «Ogni volta che il traghetto aspetta un malato, qualcuno perde la giornata. So quanto costa perché mio padre una volta è rimasto sul molo col pesce fino a sera. Quando torno a spiegare agli altri che devono aspettare penso sempre a lui.»
[se protagonista=fede_neutra] Io: «Ho visto un uomo guardare il proprio ritratto fra quelli dei morti. Finora quando una famiglia riconosceva una faccia mi bastava. Quante volte avrò detto a qualcuno di smettere di aspettare per un naso che somigliava a quello giusto?»
[se protagonista=fede_malvagia] Io: «I capitani ci pagano perché nessuno senta quanto offrono per un carico. Poi veniamo pagati una seconda volta per dirlo agli altri capitani. Se un bicchiere può farlo gratis, la casa chiude. E io dove vado?»
// ↑ fine aggiunta
[se (protagonista=campana | protagonista=rete | protagonista=corsia | protagonista=miniera | protagonista=tetti | protagonista=carico | protagonista=commilitone | protagonista=fede_buona | protagonista=fede_neutra | protagonista=fede_malvagia) & confidente=sera & presente.sera] Sera: «Grazie per avermelo raccontato. Se vuole, al ritorno ci fermiamo qui e ne parliamo ancora.»
[se (protagonista=campana | protagonista=rete | protagonista=corsia | protagonista=miniera | protagonista=tetti | protagonista=carico | protagonista=commilitone | protagonista=fede_buona | protagonista=fede_neutra | protagonista=fede_malvagia) & confidente=fenwald & presente.fenwald] Fenwald: «Mi scusi, stavo già pensando a cosa consigliarle. Cioè, forse voleva solo che ascoltassi.»
[se (protagonista=campana | protagonista=rete | protagonista=corsia | protagonista=miniera | protagonista=tetti | protagonista=carico | protagonista=commilitone | protagonista=fede_buona | protagonista=fede_neutra | protagonista=fede_malvagia) & confidente=pizzik & presente.pizzik] Pizzik: «Vuoi che me lo tenga per me? Va bene. Guarda, ho già cambiato discorso. Quanti gradini sono?»
[se (protagonista=campana | protagonista=rete | protagonista=corsia | protagonista=miniera | protagonista=tetti | protagonista=carico | protagonista=commilitone | protagonista=fede_buona | protagonista=fede_neutra | protagonista=fede_malvagia) & confidente=hilde & presente.hilde] Hilde: «Dammi la lampada. Per un momento puoi lasciare che ci pensi io a dove metti i piedi.»
[se (protagonista=campana | protagonista=rete | protagonista=corsia | protagonista=miniera | protagonista=tetti | protagonista=carico | protagonista=commilitone | protagonista=fede_buona | protagonista=fede_neutra | protagonista=fede_malvagia) & confidente=renzo & presente.renzo] Renzo: «Ti ho sentito. Adesso siamo in due a saperlo.»
[se (protagonista=campana | protagonista=rete | protagonista=corsia | protagonista=miniera | protagonista=tetti | protagonista=carico | protagonista=commilitone | protagonista=fede_buona | protagonista=fede_neutra | protagonista=fede_malvagia) & confidente=kaelos & presente.kaelos] Kaelos: «Può contare sulla mia discrezione. Quando risaliamo, se vuole, riprendiamo il discorso.»
[se confidente=hilde & presente.hilde & protagonista=sera] Hilde: «E tu come facevi a sapere che cosa avrebbe fatto una volta dentro? Adesso mangia qualcosa.»
[se confidente=hilde & presente.hilde & protagonista=fenwald] Hilde: «Ho insegnato a due ragazze a dosare la belladonna. Una è diventata un’ottima levatrice. L’altra no. Avevo insegnato a tutte e due lo stesso metodo.»
[se confidente=hilde & presente.hilde & protagonista=pizzik] Hilde: «Io ne devo trecento, tra fornaio, vetraio e vescovo. A me per fortuna danno quasi sempre tempo fino a domenica.»
[se confidente=hilde & presente.hilde & protagonista=kaelos] Hilde: «Tre anime? Non sono affari da fare al buio. Finché sei qui con noi non si consegna nessuno, chiaro?»
[se confidente=fenwald & presente.fenwald & protagonista=sera] Fenwald: «Capisco. Anch’io ho dato a qualcuno modo di prendere una cosa che dovevo custodire. Magari le racconto della chiave quando torniamo.»
[se confidente=fenwald & presente.fenwald & protagonista=pizzik] Fenwald: «Io ne devo trecentoquaranta alla biblioteca per aver tenuto i libri troppo a lungo. È diverso, certo. Però capisco come comincia.»
[se confidente=fenwald & presente.fenwald & protagonista=kaelos] Fenwald: «Un patto senza clausola di recesso. Non saprei come annullarlo, ma in biblioteca ho letto che i silenzi lunghi cambiano i termini.»
[se confidente=pizzik & presente.pizzik & protagonista=sera] Pizzik: «Furba, quella. Con la storia della candela sapeva come convincerti ad aprire. Comunque puoi stare tranquill{o|a}: non lo dirò a nessuno.»
[se confidente=pizzik & presente.pizzik & protagonista=fenwald] Pizzik: «Un momento. La sua allieva sa sciogliere le rune e lei le dice pure dov’è la chiave? Mi sarebbe piaciuto studiare da lei.»
[se confidente=pizzik & presente.pizzik & protagonista=kaelos] Pizzik: «Anime no. Io già fatico a restituire le monete. Però se il suo Creditore si presenta alla porta, gli dico che è uscito.»
[se confidente=sera & presente.sera & protagonista=fenwald] Sera: «Se la sua allieva le avesse chiesto il libro, glielo avrebbe dato? Io almeno avrei ascoltato le sue ragioni.»
[se confidente=sera & presente.sera & protagonista=pizzik] Sera: «La ringrazio di avercelo detto. A me capita di aspettare finché è troppo tardi per fare qualcosa.»
[se confidente=sera & presente.sera & protagonista=kaelos] Sera: «Non so come si sciolga un patto così. La ringrazio di averlo detto adesso, prima di scendere.»
[se confidente=renzo & presente.renzo & protagonista=pizzik] Renzo: «Ho conti di stufato aperti in nove città. Se pagassi il primo dovrei ammettere gli altri. Quando quelli della gilda vengono a cercarti, conta pure su di me.»
[se confidente=renzo & presente.renzo & protagonista=sera] Renzo: «Una volta ho lasciato il mio turno di guardia a un amico. Eravamo in quaranta a dormire. Tu almeno quella donna non la conoscevi.»
[se confidente=renzo & presente.renzo & protagonista=kaelos] Renzo: «Finché non consegni niente, la partita è ancora aperta. Scendiamo e teniamo la porta chiusa.»
[se confidente=kaelos & presente.kaelos & protagonista=sera] Kaelos: «Lei ha aperto a una donna che chiedeva riparo. Prima di prendersi la colpa del furto, scopra chi ha aperto la teca.»
[se confidente=kaelos & presente.kaelos & protagonista=fenwald] Kaelos: «Lei si fidava della sua allieva. Prima di accusarla vorrei sapere una cosa. Quando prendeva la chiave, chi poteva vederla?»
[se confidente=kaelos & presente.kaelos & protagonista=pizzik] Kaelos: «Duecento monete sono un conto chiaro. Almeno lei conosce il nome del creditore.»
[se confidente=tea & tea!=amica & protagonista=sera] Tea: «Pioveva e ha bussato. Qui di notte apro anch’io. Tenga uno straccio, di sotto gocciola.»
[se confidente=tea & tea=amica & protagonista=sera] Tea: «Pioveva e ha bussato. Qui di notte apro anch’io. Tieni uno straccio, di sotto gocciola.»
[se confidente=tea & tea!=amica & protagonista=kaelos] Tea: «Non so nulla di creditori. Se non consegna nessuno, intanto mi aiuti a controllare di sotto.»
[se confidente=tea & tea=amica & protagonista=kaelos] Tea: «Non so nulla di creditori. Se non consegni nessuno, intanto aiutami a controllare di sotto.»
[se confidente=tea & tea!=amica & protagonista!=sera & protagonista!=kaelos] Tea: «Va bene. Adesso lo so anch’io. Se ne vuole parlare ancora, facciamo quando torna su.»
[se confidente=tea & tea=amica & protagonista!=sera & protagonista!=kaelos] Tea: «Va bene. Adesso lo so anch’io. Se ne vuoi parlare ancora, facciamo quando torni su.»
? [colore] «Andiamo giù.» -> scala
? [colore] Stringo le cinghie dello zaino e prendo le scale. -> scala
  Io (tra sé): «Aspetta. Si è allentata di nuovo questa cinghia.»
```

### 5-cisterna.txt

#### `scala` — Sessantadue gradini

*5-cisterna.txt, riga 3.* Si arriva da: `corridoio`, `confessione`, `confessione_dopo`. Porta a: `cisterna`.

```text
== scala | luogo: cisterna | titolo: Sessantadue gradini
[se protagonista=sera & presente.fenwald] ! chiede=fenwald
[se protagonista=sera & !presente.fenwald & presente.hilde] ! chiede=hilde
[se protagonista=sera & !presente.fenwald & !presente.hilde & presente.pizzik] ! chiede=pizzik
[se protagonista=sera & !presente.fenwald & !presente.hilde & !presente.pizzik & presente.renzo] ! chiede=renzo
[se protagonista=fenwald & presente.pizzik] ! chiede=pizzik
[se protagonista=fenwald & !presente.pizzik & presente.sera] ! chiede=sera
[se protagonista=fenwald & !presente.pizzik & !presente.sera & presente.hilde] ! chiede=hilde
[se protagonista=pizzik & presente.renzo] ! chiede=renzo
[se protagonista=pizzik & !presente.renzo & presente.hilde] ! chiede=hilde
[se protagonista=pizzik & !presente.renzo & !presente.hilde & presente.sera] ! chiede=sera
[se protagonista=pizzik & !presente.renzo & !presente.hilde & !presente.sera & presente.fenwald] ! chiede=fenwald
[se protagonista=fenwald & !presente.pizzik & !presente.sera & !presente.hilde & presente.renzo] ! chiede=renzo
[se protagonista=sera & !presente.fenwald & !presente.hilde & !presente.pizzik & !presente.renzo & presente.kaelos] ! chiede=kaelos
[se protagonista=fenwald & !presente.pizzik & !presente.sera & !presente.hilde & !presente.renzo & presente.kaelos] ! chiede=kaelos
[se protagonista=pizzik & !presente.renzo & !presente.hilde & !presente.sera & !presente.fenwald & presente.kaelos] ! chiede=kaelos
[se (protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik) & presente.sera] ! chiede=sera
[se (protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik) & !presente.sera & presente.fenwald] ! chiede=fenwald
[se (protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik) & !presente.sera & !presente.fenwald & presente.pizzik] ! chiede=pizzik
[se (protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik) & !presente.sera & !presente.fenwald & !presente.pizzik & presente.hilde] ! chiede=hilde
[se (protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik) & !presente.sera & !presente.fenwald & !presente.pizzik & !presente.hilde & presente.renzo] ! chiede=renzo
[se (protagonista!=sera & protagonista!=fenwald & protagonista!=pizzik & protagonista!=kaelos) & !presente.sera & !presente.fenwald & !presente.pizzik & !presente.hilde & !presente.renzo & presente.kaelos] ! chiede=kaelos
A metà dei sessantadue gradini che scendono sotto l’ospizio non si sentono più le voci dei malati. In fondo alla scala, alla luce di una lanterna, si distinguono due porte. Davanti a quella che usa Tea il pavimento è bagnato. Dietro l’altra qualcosa rosicchia il legno, si ferma e ricomincia.
[se proprio & protagonista=campana] [adatta] Io (tra sé): «Sto contando le pause fra un morso e l’altro come stamattina contavo i secondi tra i rintocchi.»
[se proprio & protagonista=rete] [adatta] Io (tra sé): «Quando un legno scricchiola sotto il piede mi viene ancora da cercare l’acqua fra le assi.»
[se proprio & protagonista=corsia] [adatta] Io (tra sé): «Mi ritrovo a camminare in punta di piedi come quando attraverso una stanza di gente che dorme.»
[se proprio & protagonista=miniera] [adatta] Io (tra sé): «In miniera prima di passare sotto una volta così ci mettevamo uno per parte e battevamo sulla roccia. Dal suono si capiva se dietro c’era un vuoto.»
[se proprio & protagonista=tetti] [adatta] Io (tra sé): «Anche qui sotto faccio come sui tetti. Prima di andare avanti, guardo dove mettere il piede se devo tornare indietro in fretta.»
[se proprio & protagonista=carico] [adatta] Io (tra sé): «Anche al buio mi sorprendo a rifare i conti di quello che posso permettermi di perdere.»
[se proprio & protagonista=commilitone] [adatta] Io (tra sé): «Quando scendo al buio tengo il passo di chi mi precede. L’ho imparato a forza di pestare talloni.»
[se privilegio=mandriano] Io (tra sé): «Ogni volta che poso il piede sul gradino, là dietro smettono di rosicchiare. Provo a tenerlo sollevato. Stavolta continuano.»
[se privilegio=gente_rete] Io (tra sé): «Al porto a quest’ora la marea sale. Qui mi fermo a sentire se lo sciabordio si avvicina. Resta lontano, in fondo alle scale.»
[se ora=sera] Con il calare della sera il ronzio si è fatto più forte. La fiamma della lanterna si piega da un lato, benché non ci sia corrente.

[se chiede=fenwald] Fenwald si ferma sulla scala e abbassa la voce.
[se chiede=fenwald & presente.fenwald & protagonista!=fenwald] Fenwald: «Mi faccia un cenno quando ho spazio per lanciare Onda Tonante. Non vorrei scaraventare via anche voi.»
[se chiede=pizzik] Pizzik si avvicina e parla sottovoce, tutto d’un fiato.
[se chiede=pizzik & presente.pizzik & protagonista!=pizzik] Pizzik: «Se spunta un topo, indicami da che parte scappare. Al buio finisce che gli corro incontro.»
[se chiede=renzo] Renzo si ferma sull’ultimo gradino ed esita prima di parlare.
[se chiede=renzo & presente.renzo] Renzo: «Per vent’anni ho dato ordini io. Stavolta preferisco seguire i tuoi. Dimmi dove vuoi che mi metta.»
[se chiede=sera] Sera cerca di vedere oltre la lanterna, poi si volta.
[se chiede=sera & presente.sera & protagonista!=sera] Sera: «Se qualcuno è in pericolo, mi viene istintivo correre ad aiutarlo. Qui sotto però dobbiamo restare uniti. Mi dica dove vuole che stia.»
[se chiede=hilde] Hilde alza una mano prima dell’ultimo gradino.
[se chiede=hilde & presente.hilde] Hilde: «Se qualcuno si fa male, io corro a curarlo e perdo di vista il resto. Tieni d’occhio la stanza e chiamami se c’è da spostarsi.»
[se chiede=kaelos] Kaelos si ferma due gradini sopra e controlla la corda della balestra.
[se chiede=kaelos & presente.kaelos & protagonista!=kaelos] Kaelos: «Mi indichi quale lato devo coprire. Preferirei metterci d’accordo adesso. Quando ci tirano addosso faccio fatica a sentirla.»
[se chiede=nessuno] Io: «Cinquantanove, sessanta, sessantuno…»
? [colore] [se chiede!=nessuno] «Stiamo vicini. Ci penso io a dare indicazioni.» -> cisterna {guida attiva}
? [eco] [se chiede!=nessuno] «Decidiamo insieme. Se trascuro qualcosa, fatemelo sapere.» -> cisterna {guida attiva, guida_tono=insieme}
  Gli altri fanno subito un cenno d’assenso.
? [eco] [se chiede!=nessuno] «Ognuno faccia come sa. Se serve, faccio un fischio.» -> cisterna {guida attiva, guida_tono=fischio}
  Al primo fischio di prova, dietro la porta cessa di colpo il rumore dei denti sul legno.
? [colore] [se chiede=nessuno] Scendo l’ultimo gradino. -> cisterna
```

#### `cisterna` — La cisterna

*5-cisterna.txt, riga 57.* Si arriva da: `scala`, `dopo_conca`, `cisterna_uscita`, `cisterna_persa`. Porta a: `cisterna_persa`, `cisterna_uscita`, `conca`.

```text
== cisterna | luogo: cisterna | titolo: La cisterna
[se !visto.cisterna] Io (tra sé): «Questa è la porta che usa Tea. Devo fare attenzione a dove finisce il pavimento. La lanterna illumina appena i primi passi e sento già l’acqua muoversi qui davanti.»
[se visto.cisterna] Io (tra sé): «Riconoscerei la strada per la cisterna anche senza lanterna. L’odore della melma arriva fin sulla scala.»
@battaglia cisterna -> persa: cisterna_persa | uscita: cisterna_uscita | conca: conca
```

#### `cisterna_uscita` — Ritorno in corridoio

*5-cisterna.txt, riga 62.* Si arriva da: `cisterna`. Porta a: `cisterna`, `riva`, `risalita`.

```text
== cisterna_uscita | luogo: corridoio | titolo: Ritorno in corridoio
In cima ai sessantadue gradini Tea aspetta con la lampada. Conta a voce bassa le persone che risalgono. A ciascuna accosta il lume per controllare se ci sono ferite da medicare.
[se guida_tono=fischio] Io (tra sé): «Ho fischiato due volte. Al primo fischio è sbucato un topo.»
[se guida_tono=insieme] Io (tra sé): «Abbiamo dato indicazioni tutti insieme. Eppure ci siamo capiti.»
[se segno.condotto & segno.conca] Io: «Tea, dietro la grata abbiamo trovato il muro che dà sul fiume. E sotto i letti c’è una stanza rotonda. Lo sapeva?»
[se segno.condotto & !segno.conca] Io: «Tea, ho trovato da dove entra l’acqua pulita. Il muro tiene fuori quella del fiume. Là sotto però c’è anche una porta di bronzo che continua a ronzare.»
[se !segno.condotto & segno.conca] Io: «Tea, ho trovato una stanza rotonda sotto l’ospizio. Quello che non riesco a trovare è il punto in cui l’acqua entra nella cisterna.»
[se !segno.condotto & !segno.conca] Io (tra sé): «Ho gli stivali pieni d’acqua e ancora non so da dove entra nella cisterna.»
? [bivio] [se rientri<2 & (!segno.conca | !segno.condotto)] Ci fermiamo a riprendere fiato prima di scendere di nuovo. -> cisterna {rientri+1, riposo breve}
  Tea passa un mestolo d’acqua pulita a chi si è seduto sui gradini.
? [bivio] [se !segno.condotto & ora=giorno] Cerco il condotto lungo l’argine. Sarà sera quando torno. -> riva
? [bivio] [se !segno.condotto & ora=sera] Esco con la lanterna per trovare il condotto lungo l’argine. -> riva
? [colore] [se segno.condotto | segno.conca] Resto su e racconto a Tea quello che ho visto. -> risalita
```

#### `cisterna_persa` — Di nuovo in un letto

*5-cisterna.txt, riga 76.* Si arriva da: `cisterna`. Porta a: `cisterna`, `riva`.

```text
== cisterna_persa | luogo: ospizio | titolo: Di nuovo in un letto
! persa_cisterna=1
La prima cosa che torna a fuoco è una lunga crepa sul soffitto dell’ospizio. Accanto al letto c’è Tea con una lampada in mano.
Io: «Quanto tempo è passato? Chi mi ha tirato fuori di là?»
[se (persa_fontana=1 | visto.cisterna_persa) & tea=amica] Tea: «Di nuovo qui? A questo punto ti tengo il letto.»
[se (persa_fontana=1 | visto.cisterna_persa) & tea!=amica] Tea: «Di nuovo qui? A questo punto le tengo il letto.»
[se persa_fontana=0 & !visto.cisterna_persa & tea=amica] Tea: «Non alzarti ancora. Ti spiego tutto appena ti riprendi.»
[se persa_fontana=0 & !visto.cisterna_persa & tea!=amica] Tea: «Non si alzi ancora. Le spiego tutto appena si riprende.»
[se sorte.tessa!=morta & bimbo.tessa=salvo] I figli di Tessa si affacciano alla porta, ancora bagnati. Tea li ha mandati a chiamare quando ha visto che nessuno risaliva dalla cisterna. Hanno calato la rete dall’apertura che serve a tirar su i secchi e poi hanno tirato tutti e quattro insieme. Dicono che era un mese che non pescavano niente di così pesante.
[se sorte.tessa=morta | bimbo.tessa=morto] I figli di Tessa si affacciano alla porta, ancora bagnati. Tea li ha mandati a chiamare quando ha visto che nessuno risaliva dalla cisterna. Hanno calato la rete dall’apertura che serve a tirar su i secchi e poi hanno tirato tutti insieme.
[se tea=amica] Io (tra sé): «Tea ha messo i miei stivali ad asciugare vicino ai suoi.»
? [bivio] [se rientri<2] Mi tiro su. «Facciamo un altro tentativo, con più calma.» -> cisterna {rientri+1, riposo breve}
  Tea ha già alzato lo stoppino e porge la lanterna.
? [bivio] Cerco il condotto dall’argine del fiume. -> riva
? [colore] «A quante crepe siamo arrivati?» -> resta
  Mina: «Una in più. L’ho appena trovata.»
```

#### `riva` — L’imbocco sul fiume

*5-cisterna.txt, riga 93.* Si arriva da: `cisterna_uscita`, `cisterna_persa`. Porta a: `risalita`.

```text
== riva | luogo: sera | titolo: L’imbocco sul fiume
! ora=sera, acqua=capito, riva=1
Per raggiungere la parete dell’ospizio che dà sul Verno ci vuole un’ora di cammino fra le canne. Dopo l’ultima curva l’argine si fa così stretto che la traccia del sentiero sparisce nell’acqua.
Io (tra sé): «Qui anche chi ha le gambe lunghe affonda nel fango fino al ginocchio.»
[se razza=goblin | razza=gnomo | razza=halfling | razza=nano] Io (tra sé): «Nei punti più profondi non tocco il fondo. Mi tocca nuotare.»
[se !visto.tea_sera] Io (tra sé): «Ecco l’apertura. Ancora un po’ e faceva troppo buio per vederla.»
[se visto.tea_sera] Io (tra sé): «Ho dovuto passare due volte con la lanterna per trovare l’apertura. È quasi tutta nascosta dalle canne.»
Il Verno scorre davanti a un arco basso, chiuso da un muro di mattoni con la calce ancora bianca. Sul lato esposto alla corrente, all’altezza raggiunta dall’acqua quando il fiume si alza, c’è una fascia nera e lucida alta un palmo.
Io: «La striscia di sporco finisce dove cominciano i mattoni. Il muro che Hilde ha fatto alzare per tenere fuori i topi ha fermato anche l’acqua del fiume.»
[se presente.hilde] Hilde: «Quel muro l’ho fatto fare per i topi. Meno male che ho insistito.»
[se protagonista!=fenwald & presente.fenwald] Fenwald: «A monte c’è la miniera di Pietragrigia. Al porto ho letto un avviso che diceva che è chiusa da dodici anni. Il curioso è che sul foglio l’inchiostro era ancora fresco.»
? [eco] Prendo un campione dell’acqua del fiume in una boccetta. -> risalita {+boccetta}
  Io (tra sé): «È passato un minuto. Alla luce vedo già il nero sul fondo. L’acqua sopra è limpida.»
? [colore] Guardo verso monte, in direzione delle colline. -> risalita
  A monte il Verno scompare fra le canne dopo la prima curva. Per arrivare alla miniera di Pietragrigia bisogna seguirlo per giorni.
? [colore] Sto per lavarmi le mani, poi le ritiro dall’acqua. -> risalita

// ---------- LA CONCA ----------
```

#### `conca` — La Conca dei Rintocchi

*5-cisterna.txt, riga 111.* Si arriva da: `cisterna`. Porta a: `conca_fontana`.

```text
== conca | luogo: conca | titolo: La Conca dei Rintocchi
La porta di bronzo dà su una stanza rotonda, asciutta fino all’ultima pietra del pavimento. Al centro c’è un bacile tanto grande che a braccia aperte sarebbe difficile toccarne i due orli opposti. È pieno d’acqua fino al bordo. Dal centro si allargano piccoli cerchi, uno dopo l’altro.
[se protagonista=sera] Io (tra sé): «Al santuario c’è un piedistallo di pietra con un incavo grande così. Madre Alba ci tiene i gerani.»
[se protagonista!=sera & presente.sera] Sera: «Al santuario c’è un piedistallo con un incavo grande così. Ora Madre Alba ci tiene i gerani. Dice che prima c’era un oggetto che ripeteva quello che sentiva.»
[se protagonista=fenwald] Io (tra sé): «È la Conca dei Rintocchi. Dal disegno me l’aspettavo più piccola. Nell’acqua si rivede quello che è successo quando ha suonato la campana. A margine qualcuno aveva scritto “non chinarsi”.»
[se protagonista!=fenwald & presente.fenwald] Fenwald: «È la Conca dei Rintocchi. Nell’acqua si rivede quello che è successo quando ha suonato la campana. Il libro raccomandava di guardare senza chinarsi. Io resterei qui.»
[se classe=guerriero] Io (tra sé): «Saranno duecento chili di bronzo. Anche a spingere con tutta la spalla non si muove di un dito.»
[se classe=ladro] Io (tra sé): «Duecento chili e da quella porta non passa. Quanto costerebbe farla uscire? Poi ci vorrebbe pure chi se la compra.»
[se !presente.sera & !presente.fenwald] Io (tra sé): «Sull’orlo leggo appena “Conca dei Rintocchi”. Il bronzo fa la stessa nota dei bicchieri di Bastiano.»
[se protagonista=kaelos] Io (tra sé): «Sono dieci giorni che il Creditore tace. E io continuo a fermarmi ad ascoltare appena vedo un po’ d’acqua. Stamattina alla fontana, adesso qui.»
[se protagonista!=kaelos & presente.kaelos] Kaelos: «Sul bordo c’è la stessa campana della moneta. Non ci metta le dita prima di sapere chi risponde.»
? [eco] Appoggio una mano sull’orlo. -> conca_fontana {conca_gesto=mano}
  Io (tra sé): «Il bronzo è tiepido. Sotto il palmo pulsa al ritmo del mio cuore.»
? [eco] «Chi c’è?» -> conca_fontana {conca_gesto=voce}
  L’acqua torna ferma e nella stanza non si sente più nulla.
? [eco] [se moneta_chi=io] Bagno la monetina nell’acqua. -> conca_fontana {conca_gesto=moneta}
  Io (tra sé): «Sull’orlo c’è la stessa campana della monetina. La bagno e sento due rintocchi insieme.»
? [colore] Mi chino e guardo. -> conca_fontana
```

#### `conca_fontana` — La visione della fontana

*5-cisterna.txt, riga 130.* Si arriva da: `conca`. Porta a: `conca_tua`.

```text
== conca_fontana | luogo: conca | titolo: La visione della fontana
Io (tra sé): «Quello è il bordo della fontana di Brel. Vedo le facce di stamattina, tutte affacciate su un cerchio di luce. È come se guardassi la piazza dal fondo della vasca.»
[se primo=voce] Io (tra sé): «In mezzo alle altre facce c’è la mia. Da qui sotto il mio grido copre tutto.»
[se primo=conto] Io (tra sé): «Quella è la mia faccia. Dalle labbra vedo che sto contando.»
[se primo=armi] Io (tra sé): «Mi vedo in mezzo agli altri. Loro indietreggiano e io mi avvicino.»
Nell’acqua della Conca appaiono anche gli annegati. Sembrano in ascolto, immobili nel buio. Al primo grido che arriva dalla piazza alzano la testa. Poi si sollevano verso il cerchio di luce, le mani tese in direzione delle voci.
// ↓ aggiunta (agganci.txt, riga 1093)
[se morti=1 & bambini_morti=0] Io (tra sé): «Ecco chi è morto alla fontana. Un momento prima era ancora lì in piedi, a un passo da me. So cosa viene dopo e giro la testa.»
[se morti>=2 & bambini_morti=0] Io (tra sé): «Quelli che sono morti alla fontana sono ancora tutti in piedi. Da sotto vedo salire un pugno. Prima che riesca a voltarmi vedo i denti cadere nell’acqua.»
// ↑ fine aggiunta

[se persa_fontana=1 & sorte.tessa=salva & bimbo.tessa=salvo] Io (tra sé): «Mi vedo cadere. Tessa mi afferra per uno stivale. Il più vecchio si tira su la veste e mi scavalca piano, senza toccarmi.»
[se persa_fontana=1 & (sorte.tessa!=salva | bimbo.tessa=morto)] Io (tra sé): «Mi vedo cadere. Bastiano mi afferra per uno stivale. Il più vecchio si tira su la veste e mi scavalca piano, senza toccarmi.»
[se persa_fontana=0 & salve>=3] Io (tra sé): «Mentre portano via le famiglie, gli annegati si voltano a ogni voce. Ora dalla vasca sento soltanto le nostre. Ecco perché vengono verso di noi.»
[se persa_fontana=0 & salve<=2] La gente fugge in direzioni diverse. Gli annegati si voltano a ogni grido finché, fra tante voci, riconoscono il rumore del ferro che batte sulla pietra.
[se morti=0 & (sorte.cordaio=ferita | sorte.pescatore=ferita) & bambini_morti=0] Io (tra sé): «Ecco come si è rotto quel braccio. Per risalire l’annegato ci ha messo sopra tutto il peso.»
[se bambini_morti>=1] Io (tra sé): «Da qui sotto vedo perfino il fondo del tavolo di Bastiano. Riconosco la strada disegnata col gesso. L’ago di Tessa comincia appena a girare. Distolgo gli occhi.»
@visione fontana
-> conca_tua
```

#### `conca_tua` — Un’altra visione

*5-cisterna.txt, riga 146.* Si arriva da: `conca_fontana`. Porta a: `conca_muro`.

```text
== conca_tua | luogo: conca | titolo: Un’altra visione
Un’increspatura attraversa la superficie della Conca. Il cerchio di luce si allarga fino all’orlo del bacile e per un istante al posto della piazza si vede soltanto il riflesso della lanterna.
// ↓ aggiunta (agganci.txt, riga 326)
[se protagonista=fede_buona] Io (tra sé): «Vedo il fondo della padella di Lino. Da sotto la tela si vede Rina che prova a leggere il foglio a rovescio.»
[se protagonista=fede_neutra] Io (tra sé): «È la faccia di Elio vista da dentro la cera. Muove il naso e aspetta che lo muova anch’io.»
[se protagonista=fede_malvagia] Io (tra sé): «Vedo la croce sul tovagliolo dal fondo del bicchiere. Nuto appoggia il cucchiaio e tutto il tavolo trema.»
// ↑ fine aggiunta
[se protagonista=campana] Io (tra sé): «Vedo il campanile dall’interno. Fra le due campane c’è un pezzo di cielo che schiarisce. Alla prima nota cerco il battente che si muove. Restano fermi tutti e due.»
[se protagonista=rete] Io (tra sé): «Vedo la rete da sotto. Prima passa una gamba dello sgabello, poi la lama si impiglia fra due maglie. Tiro e il taglio si allunga fino alla mia mano.»
[se protagonista=corsia] Io (tra sé): «Vedo il foglio dei letti dal lato del muro. La punta della penna passa così vicina che vedo la carta gonfiarsi. Sull’ultima riga la mano si ferma, poi stringe un secondo nome accanto al primo.»
[se protagonista=miniera] Io (tra sé): «Riconosco il terzo ponte dai sassi bianchi sul parapetto. Neri si china a guardare il fiume. Si sfila il sacco dalla spalla e lo posa nell’erba. Aspetto che lo riprenda, ma l’acqua si muove e non lo vedo più.»
[se protagonista=tetti] Io (tra sé): «Dal cortile vedo la mia testa spuntare sopra i coppi. Sento il mio grido. Per un momento tengo il coltello io e cerco dove nascondere le mani.»
[se protagonista=carico] Io (tra sé): «Vedo passare la mia penna sopra la carta. Da qui sotto si vede anche il garzone che regge il foglio per un angolo. Quando firmo tira via le dita per lasciarmi spazio.»
[se protagonista=commilitone] Io (tra sé): «Vedo Lupo dall’altra parte di un fuoco quasi spento. Ha già la mano sulla mia spalla per svegliarmi. Poi mi tira su la coperta e torna al suo posto.»
[se protagonista=sera] Io (tra sé): «Sto guardando l’ingresso del santuario dall’alto, dal punto dove è appesa la campanella. Mi vedo aprire alla donna coi guanti neri. Ha in mano la candela spenta. Aspetta che io torni a letto per accenderla e solo molto più tardi si avvicina alla teca.»
[se protagonista=sera] Io (tra sé): «Prima di aprire la teca si volta verso la porta. Muove le labbra. Mi pare che dica “grazie”.»
[se protagonista=fenwald] Io (tra sé): «Dal centro di una runa sul tavolo del laboratorio vedo la mia allieva che si esercita. Seguo la punta della sua penna. Mi vedo accanto a lei con la lampada in mano. Le suggerisco di proposito il tratto sbagliato. Mi corregge subito e ci mettiamo a ridere.»
[se protagonista=fenwald] Io (tra sé): «Ogni volta che si volta a guardarmi, l’immagine trema. Ah, sono io. Se tengo ferma la mano con l’altra, l’acqua torna calma.»
[se protagonista=pizzik] Io (tra sé): «Dalla lampada vedo il tavolo di Sottoporto. Mi vedo con le carte in mano. A giudicare dalla faccia, contavo ancora di rifarmi.»
[se protagonista=pizzik & classe=ladro] Io (tra sé): «Conosco quella faccia. La fanno tutti quando gli porto via i soldi.»
[se protagonista=pizzik & classe=guerriero] Io (tra sé): «Quando facevo la guardia alle taverne, all’alba mi toccava accompagnare alla porta gente con quella faccia.»
[se protagonista=pizzik] Io (tra sé): «Alle mie spalle c’è qualcuno con le mani curate e un coltello da burro fra le dita. Quella sera non ho visto niente. Avevo gli occhi sulle carte.»
[se protagonista=kaelos] Io (tra sé): «Sotto le dita sento sabbia rossa. Ci sono tre impronte di mani una accanto all’altra. Le prime due sono fredde. Quando passo il palmo sulla terza sento ancora un po’ di calore.»
[se protagonista=kaelos] Io (tra sé): «Sotto, dove dovrebbe esserci la firma, il foglio è bianco. Si sta consumando a partire dai bordi, come carta sulla brace.»
@visione origine
-> conca_muro
```

#### `conca_muro` — Le date sul muro

*5-cisterna.txt, riga 168.* Si arriva da: `conca_tua`. Porta a: `dopo_conca`.

```text
== conca_muro | luogo: conca | titolo: Le date sul muro
La luce della lanterna raggiunge il muro dietro il bacile. Dal pavimento fin quasi alla volta si allineano colonne di date scritte col gesso, tutte nella stessa grafia tonda. Di ogni data ci sono il giorno e il mese. Sotto le ultime è ancora posata sul pavimento la polvere fresca del gesso.
// ↓ aggiunta (agganci.txt, riga 184)
[se devoto & culto=sapere] Io (tra sé): «Il sette cambia a metà colonna. Da lì in poi chi scrive tiene la mano molto più inclinata.»
[se devoto & culto=mestieri] Io (tra sé): «Qui hanno cambiato gesso. Quello nuovo lascia due righe perché ha una scheggia nel mezzo.»
// ↑ fine aggiunta
[se protagonista=sera] Io (tra sé): «Ventidue novembre. È il compleanno di Madre Alba. Le faccio una torta di mele ogni anno. Viene sempre bassa.»
[se protagonista=sera & compleanno=1] Io (tra sé): «Due righe sotto c’è il nove marzo. Il compleanno della bottonaia. La pellegrina aveva chiesto anche a lei quando compiva gli anni.»
[se protagonista!=sera & presente.sera] Sera indica una data senza toccare il gesso: il ventidue di novembre.
[se protagonista!=sera & presente.sera] Sera: «Il compleanno di Madre Alba. Una pellegrina coi guanti neri le aveva chiesto quando compiva gli anni.»
[se protagonista=fenwald] Io (tra sé): «Il sette con la traversa e quel ricciolo in fondo lo faccio anch’io. Possibile che la mia allieva abbia preso da me anche quello? Prima la menta, adesso la grafia. Mi servono altre prove.»
[se protagonista!=fenwald & presente.fenwald] Fenwald: «Vede quel sette col ricciolo? Lo scrivo anch’io così. Chi ha scritto queste date potrebbe aver imparato da me. Dovrei vedere il resto della grafia.»
[se protagonista!=fenwald & presente.fenwald] Fenwald guarda ancora un momento i sette e non dice più niente.
[se protagonista=kaelos] Io (tra sé): «Trecentododici righe e nessuna scadenza accanto al giorno. Un elenco senza totale non mi piace mai.»
[se protagonista!=kaelos & presente.kaelos] Kaelos: «Se sono date di consegna, ne mancano almeno due colonne. Io le copierei prima di toccare il resto.»
? [eco] Trascrivo tutte le date per esaminarle più tardi. -> dopo_conca {date=copiate}
  Io (tra sé): «Trecentododici. Dalla duecentesima ho scritto più piano per non sbagliarne una. Ancora non so di chi siano.»
? [colpa sapere lieve] [eco] Aggiungo il mio compleanno in fondo all’ultima colonna. -> dopo_conca {date=aggiunta, ira_fatto=compleanno}
  Io (tra sé): «La mia si riconosce subito. Le altre cifre sono tutte tonde.»
? [colpa sapere grave] [eco] Cancello l’ultima colonna di date senza lasciarne copia. -> dopo_conca {date=cancellate, ira_fatto=colonna}
  Io (tra sé): «Una passata ed è pulito. Mi è rimasta una striscia di gesso sul gomito.»
? [colore] [se presente.renzo] Chiedo a Renzo che cosa gli ricordano quelle colonne. -> resta
  Renzo: «Ho visto tenere elenchi così quando manca qualcuno.»
  Renzo torna a controllare la porta.
? [colore] Lascio stare le date. -> dopo_conca
```

#### `dopo_conca` — La chiave

*5-cisterna.txt, riga 190.* Si arriva da: `conca_muro`. Porta a: `cisterna`, `risalita`.

```text
== dopo_conca | luogo: conca | titolo: La chiave
Nella serratura della porta di bronzo c’è ancora la chiave recuperata nella melma.
Io (tra sé): «La porta era chiusa e questa chiave era fuori, nella cisterna. Chi torna qui a scrivere sul muro deve averne un’altra.»
[se !segno.condotto] Io (tra sé): «Sento ancora l’acqua cadere nella sala grande.»
? [bivio] [se !segno.condotto & rientri<2] Cerco da dove entra l’acqua prima di risalire. -> cisterna {rientri+1}
? [eco] Chiudo la porta e tengo la chiave. -> risalita {chiave_conca=io}
  Io (tra sé): «La chiave gira senza un cigolio. Questa serratura ha ricevuto più olio di quelle dell’ospizio.»
? [eco] [animo legge] Chiudo la porta e porto la chiave a Tea. -> risalita {chiave_conca=tea}
? [colpa tenebra lieve] [eco] Lascio la porta aperta perché al ritorno si accorgano della nostra visita. -> risalita {chiave_conca=aperta, ira_fatto=porta}
  Io (tra sé): «Lo stuoino è di traverso. Lo raddrizzo col piede.»
```

#### `risalita` — Il rapporto a Tea

*5-cisterna.txt, riga 201.* Si arriva da: `dopo_conca`, `cisterna_uscita`, `riva`. Porta a: `cinquanta`.

```text
== risalita | luogo: ospizio | titolo: Il rapporto a Tea | perla
[se segno.conca] All’ospizio Tea ascolta in silenzio il racconto della stanza rotonda. Per capire dove si trova conta i letti a partire dalla porta e si ferma a guardare il pavimento fra il nono e il decimo.
[se segno.conca] Tea: «Lì dormiva uno che russava. Diceva che di notte gli rispondevano.»
[se segno.conca & chiave_conca=tea] Tea infila la chiave nel mazzo, fra quella della dispensa e quella del lavatoio.
[se segno.condotto] Io: «L’imbocco del fiume è murato. Nella cisterna entra solo pioggia. Si può bere.»
[se segno.condotto & tea=amica] Tea: «Me lo ripeti? Si può bere?»
[se segno.condotto & tea!=amica] Tea: «Me lo ripete? Si può bere?»
[se riva=1] Io: «Tea, ho visto l’imbocco dall’argine. Il muro ferma l’acqua sporca del Verno. Quella della cisterna è buona. Nel fiume la polvere arriva già dalle colline.»
[se !segno.condotto & riva=0] Tea: «Le otto brocche pulite le abbiamo riempite alla cisterna. Per me possiamo continuare a bere quell’acqua.»
[se acqua!=capito] Io: «Qualcuno sa com’è l’acqua a monte?»
[se acqua!=capito] Dal dodicesimo letto risponde un carrettiere. La miniera di Pietragrigia è chiusa, dice, eppure lassù i cavalli non bevono più dal Verno.
// ↓ aggiunta (agganci.txt, riga 695)
[se fe_turni] I primi due malati si passano le brocche vuote sopra la testa di Tea. «Prima lui. Io ho bevuto mentre dormiva.»
// ↑ fine aggiunta

[se tea=amica] Tea porge il suo asciugamano. Ha un rammendo con i punti tutti alla stessa distanza.
[se caduto.hilde & !presente.hilde] Tea lascia al chiodo il grembiule di Hilde.
? [colore] [se classe=guerriero] Scendo con la botte vuota sulla spalla. -> cinquanta
  La botte piena pesa come una persona. Sulla scala Tea conta i gradini per dare il ritmo. Agli ultimi dieci contano con lei tutti i malati.
? [colore] «Da stasera prendiamo da bere soltanto alla cisterna.» -> cinquanta
  Tea: «Venti brocche, due volte al giorno. E a ogni viaggio sessantadue gradini.»
  Tea comincia a raccogliere le brocche che restano da riempire.
? [eco] Scendo a riempire il primo secchio. -> cinquanta {secchio=1}
  Io (tra sé): «Quaranta gradini. Riprendo fiato un momento… Ecco il sessantaduesimo. E Tea ha già pronto un altro secchio vuoto.»
? [colore] [se guarito=mina] Mina si è alzata a piedi nudi e tiene una brocca. Vado da lei. -> cinquanta
  Mina: «Sto bene adesso. Se mi rimetti a letto mi tocca contare di nuovo le crepe.»
  Tea le trova un paio di scarpe da prestarle e le affida la brocca più piccola.
? [colore] [se guarito=giusto] Chiedo a Giusto se sente ancora la nota. -> cinquanta
  Giusto: «Da quando è passata la febbre la sento appena. Peccato, era intonata.»
? [colore] [se presente.pizzik & protagonista!=pizzik] «Pizzik, cos’hai messo in tasca?» -> resta
  Pizzik: «Me la sono guadagnata, questa.»
  Pizzik mostra una zampa di topo. Esita un momento, poi se la rimette in tasca.
```

### 6-epilogo.txt

#### `cinquanta` — La raccolta

*6-epilogo.txt, riga 3.* Si arriva da: `risalita`. Porta a: `soldi_dopo`.

```text
== cinquanta | luogo: ospizio | titolo: La raccolta | perla
[se ora=giorno & perdita=no] Prima di cena, nel cortile dell’ospizio, si presentano in sei vestiti a festa. Si fermano al lavatoio per decidere chi deve parlare. Alla fine tocca a Bastiano, che per l’occasione si è perfino tolto il grembiule.
[se ora=giorno & perdita!=no] Prima di cena, nel cortile dell’ospizio, si presenta soltanto Bastiano. Si è tolto il grembiule.
[se ora=sera & perdita=no] Sul bordo del lavatoio, nel cortile dell’ospizio, aspettano sei persone vestite a festa. Devono essere lì da parecchio perché una si è addormentata con la testa sulla spalla del cordaio. L’oste fa segno di lasciarla dormire.
[se ora=sera & perdita!=no] Sul bordo del lavatoio, nel cortile dell’ospizio, aspetta soltanto Bastiano. Dev’essere lì da parecchio.
Bastiano si fa avanti con un sacchetto e la lista delle offerte raccolte in piazza.
// ↓ aggiunta (agganci.txt, riga 1097)
[se morti=1 & bambini_morti=0] A metà della lista c’è un nome con una riga sopra. Accanto, dove Bastiano ha scritto quanto ha dato ciascuno, il foglio è bianco.
[se morti>=2 & bambini_morti=0] Bastiano piega il foglio per il lungo. Delle righe che ha tirato sui nomi si vedono soltanto le punte, appena oltre la piega.
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 175)
[se perdita=no] Al lavatoio il cordaio intinge uno straccio nell’acqua e chiama Bastiano. «Al tempio di Aldera tengo io la fila. Mi accorgo se qualcuno passa due volte. Qui invece hai segnato due volte la mia quota e sono passato una volta sola.»
[se perdita=no] Bastiano: «Aspetti a strofinare che sotto c’è il cane.»
// ↑ fine aggiunta
[se perdita=no] Accanto a ogni nome c’è una cifra. Solo l’ultima riga, quella in cui ha scritto «il cane», è rimasta senza importo.
[se perdita=no] Bastiano: «La gente del mercato ha messo insieme cinquanta monete d’oro per voi, per quello che avete fatto stamattina alla fontana. Le contiamo qui davanti a tutti, così dopo nessuno ha da ridire.»
[se morti=1 & bambini_morti=0] Bastiano: «Una parte della raccolta servirà alle famiglie. Per voi sono rimaste quaranta monete d’oro.»
[se morti=2 & bambini_morti=0] Bastiano: «Una parte della raccolta servirà alle famiglie. Per voi sono rimaste trenta monete d’oro.»
[se morti=3 & bambini_morti=0] Bastiano: «Una parte della raccolta servirà alle famiglie. Per voi sono rimaste venti monete d’oro.»
[se morti=4 & bambini_morti=0] Bastiano: «Una parte della raccolta servirà alle famiglie. Per voi sono rimaste dieci monete d’oro.»

[se bambini_morti>=1] Bastiano mette da parte dieci monete e richiude il sacchetto.
[se bambini_morti>=1] Bastiano: «La raccolta del mercato va a chi ha perso qualcuno alla fontana. Queste dieci me le hanno rimandate indietro per voi, per il viaggio.»

[se razza=goblin & perdita=no] Bastiano: «Aspetta. Le conto io. Tu tieni le mani sul tavolo.»
[se razza=goblin & perdita=no] Bastiano si ferma, poi porge il sacchetto. Dietro di lui qualcuno tira il fiato.
[se persa_fontana=1 & bambini_morti=0] Bastiano: «Sappiamo com’è finita. Però abbiamo votato e la piazza ha deciso così. Voi alla vasca ci siete andati. Noi eravamo sotto i banchi.»
[se perdita=no] La fornaia dice che cinquanta monete per quattro famiglie salvate sono poche. Il cordaio le dà una gomitata.
[se protagonista=kaelos & firma=voce & perdita=no] Bastiano: «Sul foglio ho segnato anche la sua lettura di stamattina. Il garzone è passato a lasciarle due noci per il disturbo.»
[se protagonista=kaelos & firma=corretta & perdita=no] Bastiano: «Il mercante ha mandato a dire che quel foglio lo fa rileggere a un notaio. Ho risposto che qui le monete sono contate giuste.»
[se protagonista=kaelos & firma=pagata & perdita=no] Bastiano: «Accanto al suo nome ho segnato anche le due monete che ha pagato per il ragazzo. È giusto che lo sappiano tutti.»
// ↓ aggiunta (agganci.txt, riga 673)
[se fe_conto & perdita=no] La fornaia legge i nomi dei portatori e distribuisce il pane. Arrivata a {nome} ripiega il foglio e chiude la cesta.
[se fe_vetro] Bastiano: «Ho qui il conto del vetraio. Le dieci monete le prendiamo dalla sua parte, appena riscuote.»
// ↑ fine aggiunta

Dalla porta dell’ospizio Tea guarda il magazzino delle reti, dall’altra parte del cortile. Sulla parete accanto alla sua spalla c’è ancora il conto fatto a matita per trasformare lo stanzone in una seconda corsia. Per altri venti letti ci vorrebbero quarantotto monete.
[se privilegio=garante_carovane & perdita=no] Io (tra sé): «Rifaccio la somma mentre Bastiano conta. Non manca una moneta.»
[se privilegio=scrivano & perdita=no] Io (tra sé): «Riconosco la mano di Bastiano anche in fondo alla pagina. Per scrivere “il cane” ha fatto la stessa coda lunga che mette nei conti del vino.»
? [colore] [se privilegio=soldato & perdita=no] «Chi ha già dato faccia un passo indietro, così vediamo se manca qualcuno.» -> resta
  Fanno tutti un passo indietro. Bastiano controlla la lista e indica il cane, che è rimasto al suo posto.
? [svolta] [se perdita=no] Tengo le cinquanta monete per pagare le spese di viaggio. -> soldi_dopo {soldi=tenute, monete+50}
? [svolta] [se morti=1 & bambini_morti=0] Tengo le quaranta monete per pagare le spese di viaggio. -> soldi_dopo {soldi=tenute, monete+40}
? [svolta] [se morti=2 & bambini_morti=0] Tengo le trenta monete per pagare le spese di viaggio. -> soldi_dopo {soldi=tenute, monete+30}
? [svolta] [se morti=3 & bambini_morti=0] Tengo le venti monete per pagare le spese di viaggio. -> soldi_dopo {soldi=tenute, monete+20}
? [svolta] [se morti=4 & bambini_morti=0] Tengo le dieci monete per pagare le spese di viaggio. -> soldi_dopo {soldi=tenute, monete+10}
? [svolta] [animo bene 2] [se perdita=no] Consegno il sacchetto a Tea per aprire il secondo reparto. -> soldi_dopo {soldi=reparto, fiducia_tea+2}
? [svolta] [animo bene 2] [se morti=1 & bambini_morti=0] [costa 10 monete] Aggiungo dieci monete delle mie e do a Tea tutte e cinquanta per aprire il secondo reparto. -> soldi_dopo {soldi=reparto, fiducia_tea+2}
? [svolta] [animo bene 2] [se morti=2 & bambini_morti=0] [costa 20 monete] Aggiungo venti monete delle mie e do a Tea tutte e cinquanta per aprire il secondo reparto. -> soldi_dopo {soldi=reparto, fiducia_tea+2}
? [svolta] [animo bene 2] [se morti=3 & bambini_morti=0] [costa 30 monete] Aggiungo trenta monete delle mie e do a Tea tutte e cinquanta per aprire il secondo reparto. -> soldi_dopo {soldi=reparto, fiducia_tea+2}
? [svolta] [animo bene 2] [se morti=4 & bambini_morti=0] [costa 40 monete] Aggiungo quaranta monete delle mie e do a Tea tutte e cinquanta per aprire il secondo reparto. -> soldi_dopo {soldi=reparto, fiducia_tea+2}
? [svolta] [animo bene] [se perdita=no] Do venticinque monete a Tea per i primi dieci letti. Tengo le altre per il viaggio. -> soldi_dopo {soldi=meta, monete+25, fiducia_tea+1}
? [svolta] [animo bene] [se morti=1 & bambini_morti=0] Do venticinque monete a Tea per i primi dieci letti. Tengo le altre quindici per il viaggio. -> soldi_dopo {soldi=meta, monete+15, fiducia_tea+1}
? [svolta] [animo bene] [se morti=2 & bambini_morti=0] Do venticinque monete a Tea per i primi dieci letti. Tengo le altre cinque per il viaggio. -> soldi_dopo {soldi=meta, monete+5, fiducia_tea+1}
? [svolta] [animo bene] [se morti=3 & bambini_morti=0] [costa 5 monete] Aggiungo cinque monete delle mie e do a Tea venticinque monete per i primi dieci letti. -> soldi_dopo {soldi=meta, fiducia_tea+1}
? [svolta] [animo bene] [se morti=4 & bambini_morti=0] [costa 15 monete] Aggiungo quindici monete delle mie e do a Tea venticinque monete per i primi dieci letti. -> soldi_dopo {soldi=meta, fiducia_tea+1}
? [svolta] [animo bene 2] [se morti<=1 & bambini_morti=0] «Con questi soldi compriamo un argano e una corda buona e paghiamo due persone per tirare su l’acqua.» -> soldi_dopo {soldi=argano, fiducia_tea+1}
? [svolta] [animo bene 2] [se morti=2 & bambini_morti=0] [costa 10 monete] «Ci metto altre dieci monete. Con quaranta compriamo l’argano e una corda buona e paghiamo due persone per tirare su l’acqua.» -> soldi_dopo {soldi=argano, fiducia_tea+1}
? [svolta] [animo bene 2] [se morti=3 & bambini_morti=0] [costa 20 monete] «Ci metto altre venti monete. Con quaranta compriamo l’argano e una corda buona e paghiamo due persone per tirare su l’acqua.» -> soldi_dopo {soldi=argano, fiducia_tea+1}
? [svolta] [animo bene 2] [se morti=4 & bambini_morti=0] [costa 30 monete] «Ci metto altre trenta monete. Con quaranta compriamo l’argano e una corda buona e paghiamo due persone per tirare su l’acqua.» -> soldi_dopo {soldi=argano, fiducia_tea+1}
? [svolta] [animo bene, legge] [se classe=warlock & perdita=no] «Per l’argano bastano quaranta monete, se mettiamo per iscritto i turni di chi tira su l’acqua e la paga di ciascuno.» Le altre dieci le tengo. -> soldi_dopo {soldi=argano, monete+10, fiducia_tea+1}
? [svolta] [animo legge] [se protagonista=pizzik & perdita=no] Porto tutte e cinquanta le monete al buttafuori della gilda stasera. Me ne resteranno centocinquanta da pagare. -> soldi_dopo {soldi=debito}
? [svolta] [animo legge] [se protagonista=pizzik & morti=1 & bambini_morti=0] [costa 10 monete] Alle quaranta monete ne aggiungo dieci delle mie. Stasera ne porto cinquanta al buttafuori della gilda. Me ne resteranno centocinquanta da pagare. -> soldi_dopo {soldi=debito}
? [svolta] [animo legge] [se protagonista=pizzik & morti=2 & bambini_morti=0] [costa 20 monete] Alle trenta monete ne aggiungo venti delle mie. Stasera ne porto cinquanta al buttafuori della gilda. Me ne resteranno centocinquanta da pagare. -> soldi_dopo {soldi=debito}
? [svolta] [animo legge] [se protagonista=pizzik & morti=3 & bambini_morti=0] [costa 30 monete] Alle venti monete ne aggiungo trenta delle mie. Stasera ne porto cinquanta al buttafuori della gilda. Me ne resteranno centocinquanta da pagare. -> soldi_dopo {soldi=debito}
? [svolta] [animo legge] [se protagonista=pizzik & morti=4 & bambini_morti=0] [costa 40 monete] Alle dieci monete ne aggiungo quaranta delle mie. Stasera ne porto cinquanta al buttafuori della gilda. Me ne resteranno centocinquanta da pagare. -> soldi_dopo {soldi=debito}
? [svolta] [animo bene] [se bambini_morti>=1] «Riporti anche queste dieci a chi gliele ha date.» -> soldi_dopo {soldi=famiglia}
  Bastiano: «Va bene. Dirò che ve le ho offerte e che mi avete chiesto di riportarle a casa.»
? [svolta] [se bambini_morti>=1] Prendo le dieci monete per il viaggio. -> soldi_dopo {soldi=offerta, monete+10}
  Bastiano: «Domattina passo a dire che vi sono arrivate.»
? [svolta] [animo bene 2] [se bambini_morti>=1] [costa 50 monete] Lascio le dieci monete alla famiglia. Do a Tea cinquanta monete delle mie per aprire il secondo reparto. -> soldi_dopo {soldi=reparto, fiducia_tea+2}
? [svolta] [animo bene] [se bambini_morti>=1] [costa 25 monete] Lascio le dieci monete alla famiglia. Do a Tea venticinque monete delle mie per i primi dieci letti. -> soldi_dopo {soldi=meta, fiducia_tea+1}
? [svolta] [animo bene 2] [se bambini_morti>=1] [costa 40 monete] «Le dieci monete lasciatele alla famiglia. Ne metto quaranta delle mie per l’argano, una corda buona e due persone che tirino su l’acqua.» -> soldi_dopo {soldi=argano, fiducia_tea+1}
? [svolta] [animo legge] [se protagonista=pizzik & bambini_morti>=1] [costa 50 monete] Lascio le dieci monete alla famiglia. Stasera porto cinquanta monete delle mie al buttafuori della gilda. Me ne resteranno centocinquanta da pagare. -> soldi_dopo {soldi=debito}
? [colore] [se perdita=no] «Chi ha contribuito di più?» -> resta
  Bastiano: «Il cordaio, tre monete. Mi ha anche chiesto se gli davo il resto.»
? [colore] [se perdita=no] «Bastiano, perché c’è il cane sulla lista?» -> resta
  Bastiano: «Ha portato un osso. L’ho messo in conto a me, già che l’avevo scritto.»
// ↓ aggiunta (agganci.txt, riga 673)
? [eco] [se !fe_quota & perdita=no] [animo male] Copro col dito la cifra del cordaio e gli faccio versare un’altra moneta nella mia mano. -> resta {fe_quota=1, monete+1}
  Il cordaio mostra una tacca sul rocchetto. «Questo segno l’ho fatto stamattina davanti a sua moglie, Bastiano. A cena glielo faccio vedere.»
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 1101)
? [colore] [se morti>=1 & bambini_morti=0] «Perché non date questi soldi a chi è rimasto?» -> resta
  Bastiano: «Per loro ho già fatto il giro dei banchi. È la prima cosa che abbiamo fatto. Questi sono per voi che siete andati alla vasca.»
// ↑ fine aggiunta
```

#### `soldi_dopo` — Il sacchetto

*6-epilogo.txt, riga 70.* Si arriva da: `cinquanta`. Porta a: `ultima_sera`.

```text
== soldi_dopo | luogo: ospizio | titolo: Il sacchetto
// ↓ aggiunta (agganci.txt, riga 679)
[se fe_ago & sorte.tessa!=morta & sorte.cordaio!=morta & bimbo.tessa=salvo & bimbo.cordaio=salvo] Il cordaio presenta a {nome} il conto di Tessa. «Per quello che manca mi basta una giornata al banco.»
[se fe_ago & sorte.tessa!=morta & (sorte.cordaio=morta | bimbo.cordaio=morto) & bimbo.tessa=salvo] Tessa presenta a {nome} il suo conto. «Per quello che manca mi basta una giornata al banco.»
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 1105)
[se soldi=tenute & morti>=1 & bambini_morti=0] Bastiano: «Va bene, allora segno che le avete prese per il viaggio. Buona sera.»
[se soldi=reparto & morti>=1 & bambini_morti=0] Tea: «Venti letti. Per il secondo so già chi chiamare.»
[se soldi=reparto & morti>=1 & bambini_morti=0] Sotto il conto del reparto Tea scrive sul muro «20 letti» e di fianco, in piccolo, un nome che non si legge.
// ↑ fine aggiunta
[se soldi=reparto & presente.hilde] ! fiducia_hilde+1
[se soldi=reparto & presente.sera] ! fiducia_sera+1
[se soldi=tenute & presente.hilde] ! fiducia_hilde-1
[se soldi=tenute & presente.sera] ! fiducia_sera-1
[se soldi=argano & presente.fenwald] ! fiducia_fenwald+1
[se soldi=meta & presente.pizzik] ! fiducia_pizzik+1
[se soldi=debito & presente.renzo] ! fiducia_renzo+1
[se soldi=tenute] Io (tra sé): «Il sacchetto è qui. Volevo dire a Tea cosa ho deciso di farne, ma è già tornata dai malati. Dov’era appoggiata ha lasciato una macchia accanto al quarantotto.»

[se soldi=famiglia] Bastiano rimette le dieci monete nel sacchetto, stringe il laccio e torna in piazza. Tea gli tiene aperta la porta.
[se soldi=offerta] Bastiano ripiega la lista. Le dieci monete pesano tutte dalla stessa parte e {nome} ne sposta metà nell’altra tasca.

[se soldi=reparto] Tea prende la matita da dietro l’orecchio, barra il quarantotto e scrive «Avanzano due monete». Sottolinea il due.
[se soldi=meta] Tea rifà sul muro il conto per dieci letti. Sa già a chi dare il primo. In fondo alla corsia c’è ancora chi divide il letto con un’altra persona.
[se soldi=argano & sorte.cordaio!=morta & bimbo.cordaio=salvo] Il cordaio si offre di montare l’argano. La carrucola ce l’ha già, la corda può metterla lui e ha due cugini che cercano lavoro. Tea si siede sul barile e per la prima volta da quando è cominciato il turno si sfila una scarpa per guardarsi il piede.
[se soldi=argano & (sorte.cordaio=morta | bimbo.cordaio=morto)] Due cugini del cordaio si offrono di montare l’argano. Tea si siede sul barile e per la prima volta da quando è cominciato il turno si sfila una scarpa per guardarsi il piede.
[se soldi=debito] Io: «Ecco il sacchetto. Sono cinquanta.»
[se soldi=debito] Il buttafuori conta le monete e annota il pagamento.
[se soldi=debito] Buttafuori: «Ne mancano centocinquanta. È la prima volta che qualcuno torna con tutto il sacchetto.»
[se soldi=debito & gilda=spugna] Buttafuori: «E con la spugna come ti trovi?»

[se soldi=reparto & presente.hilde] Hilde va nello stanzone a vedere dove si possono aprire le finestre.
[se soldi=tenute & presente.hilde] Hilde: «Se ti servono per la strada, tienile. La piazza le ha date a voi.»
[se soldi=tenute & presente.hilde] Hilde prende una pila di coperte, la posa su un’altra sedia e dopo un momento la rimette dov’era.
[se soldi=tenute & presente.sera & protagonista!=sera] Sera: «Capisco che debba pensare anche al viaggio.»
[se soldi=tenute & presente.sera & protagonista!=sera] Sera guarda il conto sul muro e si prende un momento prima di tornare dagli altri.
[se (soldi=reparto | soldi=argano) & presente.pizzik & protagonista!=pizzik] Pizzik segue con lo sguardo il sacchetto fino alla porta.
[se soldi=tenute & presente.pizzik & protagonista!=pizzik & perdita=no] Pizzik: «Cinquanta? Quando cominciano a fare le parti chiamami. A me va bene anche quello che avanza.»
[se soldi=meta & presente.pizzik & protagonista!=pizzik & perdita=no] Pizzik: «Venticinque per noi. Se ci chiedono quanto resta, stavolta mi torna il conto.»
[se soldi=argano & presente.fenwald & protagonista!=fenwald] Fenwald prova tre disegni per la carrucola. Al terzo trova un punto in cui fissarla.
[se soldi=debito & presente.renzo] Renzo: «Hai fatto il primo pagamento, allora.»
[se soldi=debito & presente.renzo] Renzo resta un po’ a pensarci, poi cerca in borsa il primo dei suoi conti d’osteria e se lo rilegge.
[se soldi=debito & presente.hilde] Hilde annuisce. Si volta a contare i letti e, quando ha finito, annuisce di nuovo, più piano.
[se soldi=reparto & presente.renzo] Renzo si fa dare un martello per liberare il magazzino. Entro mezzanotte ha portato in cortile tutte le reti vecchie.
[se soldi=reparto & presente.kaelos & protagonista!=kaelos] Kaelos controlla le due monete avanzate, le spinge verso Tea e chiede che vengano annotate sotto il conto del reparto.
[se soldi=tenute & presente.kaelos & protagonista!=kaelos] Kaelos: «Se sono nostre per il viaggio, almeno le segniamo in chiaro. Quando torniamo si riprende il discorso.»
? [eco] [se soldi=reparto & tea=amica] «Hai già pensato a chi dare il primo letto?» -> ultima_sera {primo_letto=1}
  Tea: «Ci dormirei io, una notte sola. La mattina lo rifaccio per il prossimo.»
? [eco] [se soldi=reparto & tea!=amica] «Ha già pensato a chi dare il primo letto?» -> ultima_sera {primo_letto=1}
  Tea: «Ci dormirei io, una notte sola. La mattina lo rifaccio per il prossimo.»
? [colore] [se soldi=tenute] «Possiamo riparlarne quando torniamo?» -> ultima_sera
  [se tea=amica] Tea: «Sì, passa quando torni.»
  [se tea!=amica] Tea: «Sì, passi quando torna.»
  Lo dice dalla stanza accanto, mentre torna a occuparsi dei letti.
? [colore] [se soldi=meta] «Quando torniamo, penseremo agli altri dieci.» -> ultima_sera
  Tea annota sul muro gli altri dieci letti e ci aggiunge la data.
? [colore] [se soldi=argano] «Si risparmia sessantadue gradini a viaggio.» -> ultima_sera
  Tea: «Centoventiquattro. Bisogna contarli anche all’andata.»
? [colore] [se soldi=debito] Chiedo al buttafuori di segnare la data del primo pagamento. -> ultima_sera
  Buttafuori: «Adesso si aspettano che torni con il resto. Fossi in te, comincerei a cercarlo.»
? [colore] Cerco un posto dove mangiare. -> ultima_sera
// ↓ aggiunta (agganci.txt, riga 679)
[se fe_ago & monete<5 & sorte.tessa!=morta & bimbo.tessa=salvo] ! monete=0
[se fe_ago & monete>=5 & sorte.tessa!=morta & bimbo.tessa=salvo] ! monete-5
[se fe_vetro & monete<10] ! monete=0
[se fe_vetro & monete>=10] ! monete-10
// ↑ fine aggiunta
```

#### `ultima_sera` — La sera in piazza

*6-epilogo.txt, riga 123.* Si arriva da: `ira_appello`, `soldi_dopo`. Porta a: `domani`, `ira_appello`.

```text
== ultima_sera | luogo: sera | titolo: La sera in piazza | perla
[se ora=sera & perdita=adulto] È quasi mezzanotte. Ai tavoli di Bastiano, in piazza, c’è chi aspetta ancora a mangiare per far compagnia a chi arriva adesso. I sei bicchieri rimasti interi passano di mano in mano.
[se ora=sera & perdita=no] È quasi mezzanotte e in piazza, ai tavoli di Bastiano, c’è ancora chi chiede un altro piatto di stufato. La cena la offre l’oste, che passa fra le panche a ricordare a tutti fin dove arriva l’invito. I sei bicchieri rimasti interi passano di mano in mano.
[se ora=giorno & perdita=adulto] Bastiano ha portato i tavoli in piazza. I sei bicchieri rimasti interi passano di mano in mano. Anche da questo capo della tavolata si sente gocciolare la fontana.
[se ora=giorno & perdita=no] Bastiano ha apparecchiato in piazza e fa il giro dei tavoli per spiegare agli ospiti che cosa offre lui e che cosa devono pagarsi. Restano sei bicchieri interi e passano di mano in mano. Ogni volta che la fontana smette di gocciolare, per un momento si abbassano anche le voci.
// ↓ aggiunta (agganci.txt, riga 993)
[se (divinita=ao | divinita=ao_classico) & bambini_morti=0] Bastiano: «Come ha fatto a fermare il tavolo? È da primavera che balla. A chi ha chiesto la grazia?»
[se (divinita=ao | divinita=ao_classico) & bambini_morti=0] Io: «Io prego Ao, e Ao i tavoli non li aggiusta.»
[se (divinita=ao | divinita=ao_classico) & bambini_morti=0] Bastiano: «Quello che sta sopra a tutti gli altri? Raccontano che una volta ha cacciato gli dèi dal cielo perché trascuravano chi li pregava. Però non ho mai sentito di qualcuno a cui abbia risposto.»
[se (divinita=ao | divinita=ao_classico) & bambini_morti=0] Io: «Nemmeno a me ha mai risposto. Lui guarda che gli altri facciano il loro lavoro. Per il tavolo mi è bastato il tacco che ho perso stamattina.»
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 862)
[se credente & pantheon=terre] Bastiano: «Ha fatto il segno del pane come mia madre. Saprà anche a chi tocca il primo taglio.»
[se credente & pantheon=terre] Io: «A chi ha impastato. Mi dia il coltello, le porto il pezzo in cucina.»
[se credente & pantheon=classico] Bastiano: «Quel canto lo portò a Brel la compagnia degli scudi rossi. Per la seconda strofa devo portare un altro piatto?»
[se credente & pantheon=classico] Io: «Sì, per chi è ancora di guardia. Una volta ho cenato così a mezzanotte.»
[se credente & pantheon=reami] Bastiano: «Ho sentito come ha ringraziato per la cena. Ai mercanti dei Reami porto sempre un pizzico di sale a parte.»
[se credente & pantheon=reami] Io: «Me ne dia due. Uno lo devo restituire a chi mi passa il pane.»
[se credente & pantheon=norrene] Bastiano: «A quel brindisi i marinai del nord si alzano tutti in piedi. Devo far spostare la panca?»
[se credente & pantheon=norrene] Io: «Mi basta lo spazio per alzare il gomito. Il primo sorso è per chi è rimasto a bordo.»
[se credente & pantheon=greche] Bastiano: «Quella preghiera la conosco dai vasai delle isole. Le verso un po’ di vino da offrire agli dèi?»
[se credente & pantheon=greche] Io: «Un dito appena. Mi indichi un punto dove sotto la panca ci sia terra.»
[se credente & pantheon=egizie] Bastiano: «I barcaioli del sud recitano quelle parole prima di dividere i datteri. Qui stasera abbiamo pere.»
[se credente & pantheon=egizie] Io: «Vanno benissimo. Me ne tagli una in tanti spicchi quanti siamo da questa parte del tavolo.»
[se credente & pantheon=celtiche] Bastiano: «Quella benedizione finisce con tre colpi sul tavolo, vero? L’ho sentita dai pastori delle isole verdi.»
[se credente & pantheon=celtiche] Io: «Sì. Mi regge la scodella? A casa mia il cucchiaio finisce sempre sotto la panca.»
// ↑ fine aggiunta
[se perdita=bambino] Per la veglia Bastiano ha lasciato in piazza pochi tavoli, con le lampade basse. Chi passa si ferma appena il tempo di stringere una mano. Dei sei bicchieri rimasti interi ce n’è sempre uno pieno che nessuno ha toccato.
[se perdita=tutti] I vicini hanno portato le sedie per la veglia. Bastiano ha apparecchiato pochi tavoli e ha abbassato le luci. I sei bicchieri rimasti interi bastano per tutti, perché quasi nessuno si ferma a lungo.
[se tea=amica] Tea arriva con la sua sedia. Non era sicura di trovarne una libera.
[se morti<=1 & bambini_morti=0] Le famiglie hanno portato le sedie da casa. Ogni tanto qualcuno alza il bicchiere come per brindare, poi beve in silenzio.
// ↓ aggiunta (agganci.txt, riga 1110)
[se sorte.tessa=morta & bimbo.tessa=salvo & bambini_morti=0] I quattro figli di Tessa arrivano a cena con cinque sedie. Per portarne due insieme il maggiore le ha incastrate una nell’altra.
[se sorte.cordaio=morta & bimbo.cordaio=salvo & bambini_morti=0] La moglie del cordaio passa a prendere due piatti di stufato e li porta a casa. Il gatto le trotta dietro.
[se sorte.fornaia=morta & bimbo.fornaia=salvo & bambini_morti=0] Bastiano: «Il pane l’ho fatto io, stasera. È venuto duro anche in mezzo. Se lo lasciate un po’ nel sugo…»
[se sorte.fornaia=morta & bimbo.fornaia=salvo & bambini_morti=0] Quando torna a ritirare il piatto del pane non ne è rimasto.
[se sorte.pescatore=morta] A capotavola qualcuno ha messo lo sgabello del vecchio pescatore e ci ha posato sopra una pera. Nessuno la tocca.
[se (sorte.tessa=ferita | sorte.cordaio=ferita | sorte.fornaia=ferita) & bambini_morti=0] Col braccio al collo è difficile tagliare la carne dello stufato. Chi siede accanto avvicina il piatto e la taglia senza aspettare che glielo chiedano.
[se proprio & protagonista=rete & sorte.tessa=morta & bimbo.tessa=salvo] Il più piccolo dei figli di Tessa si avvicina a {nome}. «La rete l’ho tagliata io. Volevo tagliare lo spago e mi è scappato il coltello. Poi lo sgabello ha cominciato a ronzare e l’ho buttato in acqua. A mamma volevo dirlo appena eravamo soli. C’era sempre qualcuno.»
[se proprio & protagonista=tetti & sorte.tessa=morta & bimbo.tessa=salvo] Uno dei figli di Tessa riporta alla bottonaia la calce che le aveva preso in prestito. «Mi serviva per segnare dove tagliare la rete. Volevo farne due da getto e farle vedere a mamma quando erano finite.»
// ↑ fine aggiunta
[se (sorte.cordaio=ferita | sorte.pescatore=ferita) & bambini_morti=0] Un malato col braccio nella stecca segue la tavolata dalla finestra e interviene ogni tanto nei discorsi.
// ↓ aggiunta (agganci.txt, riga 687)
[se fe_rammendo & sorte.tessa!=morta & bimbo.tessa=salvo] Tessa lascia accanto al piatto di {nome} un pezzo di stoffa con il conto ricamato sopra. «Quello lo riconosce? È il mio punto.»
[se fe_quota] Bastiano: «Il cordaio ha già dato. La seconda moneta la metta sul tavolo accanto al mio piatto.»
// ↑ fine aggiunta

[se perdita=no] Bastiano rovescia il tavolo. Nico aggiunge i pesci sotto le barche, Lina misura le curve con lo spago che il gatto le tira via e Tito segna le locande con una pagnotta ciascuna. A Velhaven finiscono la strada. Sul mare litigano ancora.
[se casa=pescatore] Bastiano rovescia il tavolo. Nico finisce le barche, Lina tende lo spago e Tito segna l’ultima locanda. Parlano piano di quanto dev’essere alta la collina per vedere il mare da Velhaven.
[se perdita=adulto & casa=tessa] Nico è sotto il tavolo. Quando Bastiano lo rovescia, si vedono le barche in fila lungo il molo. Ne manca una. «Quella di mamma la facevo per ultima.» Nico rimette il gesso in tasca.
[se perdita=bambino & casa=tessa] Appena Bastiano rovescia il tavolo, Tessa mette la mano fra lo straccio e il disegno.
[se perdita=bambino & casa=tessa] Tessa: «Qui sotto ci sono i pesci di Nico. Aspetti che li guardi tutti, per favore.»
[se perdita=adulto & casa=cordaio] Sotto il tavolo Lina ha misurato metà della strada. Quando Bastiano lo rovescia, tiene un dito sul punto dove si è fermata. «Papà mi teneva lo spago dall’altra parte.»
[se perdita=bambino & casa=cordaio] Il cordaio è tornato per la veglia. Ferma il polso di Bastiano prima che passi lo straccio sul tavolo rovesciato. «Questa curva l’ha rifatta sei volte, Lina. Mi lasci qui il tavolo ancora un po’.»
[se perdita=adulto & casa=fornaia] Tito è sotto il tavolo. Bastiano lo aiuta a rovesciarlo e gli indica una locanda senza pagnotta. «Qui la nonna diceva che fanno il pane lungo. Non mi ricordo più quanto.» Tito posa il gesso.
[se perdita=bambino & casa=fornaia] La fornaia prende lo straccio dalle mani di Bastiano. Sul fondo del tavolo rovesciato, in ogni pagnotta, Tito ha segnato tre tagli. «Anche in quella piccola. Venga a vedere, che da lì non si vede.»
[se perdita=tutti] Dalla casa dove mancano tutti e due non viene nessuno alla veglia. I vicini portano fuori le sedie e a turno restano accanto al tavolo rovesciato. Quando comincia a scendere l’umidità lo spostano sotto la tettoia.
[se perdita=tutti & casa=cordaio] Prima di sedersi, il vicino che ha chiuso il banco mette un piattino per il gatto accanto alla porta.
[se perdita=tutti & casa=fornaia] I vicini si mettono d’accordo per portare la colazione ai nipoti alla locanda. Per domani il forno resta spento.

[se rammendo=pagato] Il rammendo di Tessa è ancora intatto. Il vestito ha ceduto tutto intorno alla cucitura.
[se rammendo=aiuto & sorte.tessa!=morta & bimbo.tessa=salvo] Io (tra sé): «Tessa mi fa cenno di reggerle la rete. Anche al buio si vede che non ha buchi.»
[se persa_cisterna=1 & sorte.tessa!=morta & bimbo.tessa=salvo & bambini_morti=0] I figli di Tessa raccontano per la quarta volta come hanno calato la rete dall’apertura dei secchi per tirare fuori tutti dalla cisterna. A ogni racconto il carico diventa un po’ più pesante.
[se secchio=1] Io (tra sé): «Il manico del secchio mi ha lasciato un solco sul palmo.»
[se protagonista=kaelos & firma=voce & visto.firma_voce_no] Io (tra sé): «Fra un mese devo portare due monete al ragazzo. E poi c’è la scadenza col Creditore.»
[se protagonista=kaelos & firma=corretta & visto.firma_corretta_no] Io (tra sé): «Il mercante potrebbe ancora contestare la correzione. E ho già un conto aperto col Creditore.»
[se protagonista=kaelos & (firma=pagata | visto.firma_voce_si | visto.firma_corretta_si)] Io (tra sé): «Per il carico di stamattina ho finito di fare i conti. Col Creditore no.»
[se proprio & protagonista=campana] Il sostituto di Giusto raggiunge {nome} a tavola. Durante il rintocco era in cima al campanile e ha visto la fune tremare fra le sue mani. Le due campane erano ferme.
[se proprio & intento=testimone] Io: «Lo ripeta per favore anche a quelli laggiù. Stamattina ridevano quando Giusto diceva di aver sentito una terza campana.»
[se proprio & intento=riserbo] Prima che la notizia faccia il giro dei tavoli, Giusto riceve la visita di {nome} e del suo sostituto. Li fa accomodare ai piedi del letto per sentire tutta la storia.
[se proprio & protagonista=campana & seguito=1] Io (tra sé): «Ho provato a battere il ritmo di Giusto sul tavolo. Il suo sostituto mi ha fermato la mano proprio dove si era fermato lui.»
[se proprio & protagonista=rete & sorte.tessa!=morta & bimbo.tessa=salvo] Il più giovane dei figli di Tessa finalmente racconta come si è tagliata la rete. L’aveva appoggiata sullo sgabello per tagliare un pezzo di spago e gli era scappata la lama. Quando il legno si è messo a ronzare ha spinto via lo sgabello col piede, proprio nel punto dove al mattino è stata calata la rete.
[se proprio & intento=quattro & sorte.tessa!=morta & bimbo.tessa=salvo] I fratelli gli reggono la rete mentre rifà il tratto tagliato. Ogni tanto uno gli sfila l’ago per fargli vedere come si fa.
[se proprio & intento=disparte & sorte.tessa!=morta & bimbo.tessa=salvo] In disparte, su una panca, il ragazzo si siede a rammendare con {nome}. Ai fratelli che lo chiamano risponde che arriva appena ha finito.
[se proprio & protagonista=rete & seguito=1 & sorte.tessa!=morta & bimbo.tessa=salvo] Col martello del vecchio pescatore e una tavola avanzata dal banco, il ragazzo e {nome} chiudono il varco sotto la tettoia.

[se proprio & protagonista=rete & bimbo.tessa=morto] Sulla strada per la piazza il più piccolo dei figli di Tessa ferma {nome}. «La rete l’ho tagliata io. Mi è scappata la lama mentre tagliavo lo spago. Poi lo sgabello ha cominciato a ronzare e l’ho spinto in acqua. Volevo che lo sapesse.»

[se proprio & protagonista=corsia] Bastiano stende sul tavolo il conto della fornaia e indica l’ultima riga.
[se proprio & protagonista=corsia] Bastiano: «{nome}, da stasera il pane si conta per bocche. Ventuno.»
[se proprio & intento=porzione] Io (tra sé): «La donna che ha avuto il mio pranzo ha chiesto a Bastiano di tenermi il pezzo con più sale sulla crosta. Come faceva a sapere che è quello che preferisco?»
[se proprio & intento=conto & sorte.fornaia!=morta & bimbo.fornaia=salvo] Accanto alla scodella in più, la fornaia ha segnato una pagnotta. Prima di chiudere il conto chiede a {nome} di controllare la somma.
[se proprio & protagonista=corsia & seguito=1] Io (tra sé): «Anche sul conto di domani ci sono due cerchietti in fondo all’ultima riga. Sono uguali a quelli che ho disegnato sul foglio dei letti.»
[se proprio & protagonista=miniera] Sul carro di ritorno dalle colline c’è Neri. Saluta {nome} col braccio che ha ancora la manica. Si è fermato al terzo ponte per cercare il punto in cui l’acqua del Verno comincia a trascinare con sé la polvere nera.
[se proprio & intento=avviso] Al ponte gli hanno riferito del cartello col suo nome. Per la prossima volta Neri chiede la cortesia di scriverlo almeno un po’ più piccolo.
[se proprio & intento=manica] Io (tra sé): «Gli ho mostrato il rammendo e chiesto sottovoce se si nascondeva da qualcuno. Dice che per passare inosservato avrebbe scelto una camicia intera.»
[se proprio & protagonista=miniera & seguito=1] Neri riconosce il nome del barcaiolo scritto sul polsino di {nome} e fa aggiungere lì accanto che gli deve ancora il prezzo del ritorno.
[se proprio & protagonista=tetti & sorte.tessa!=morta & bimbo.tessa=salvo] Bottonaia: «{nome}, venga a vedere chi mi ha riportato la calce.»
[se proprio & protagonista=tetti & sorte.tessa!=morta & bimbo.tessa=salvo] È uno dei figli di Tessa. Con un dito sporco di calce mostra come ha segnato di bianco una fila di maglie per seguirla col coltello al buio. Da quella rete doveva ricavare due reti da getto e aveva paura di dirlo a sua madre.
[se proprio & intento=denuncia & sorte.tessa!=morta & bimbo.tessa=salvo] Il ragazzo chiede a {nome} di accompagnarlo al banco delle uova. Ci tiene che anche lì sappiano che la rete era sua.
[se proprio & intento=secchio & sorte.tessa!=morta & bimbo.tessa=salvo] Il ragazzo rimette il secchio al suo posto. Stavolta, prima di prendere un pugno di calce per il lavoro di domani, chiede il permesso.
[se proprio & protagonista=tetti & seguito=1 & sorte.tessa!=morta & bimbo.tessa=salvo] Tessa gli restituisce la striscia di lino. Il ragazzo se la avvolge al polso per mostrare come ci tiene fermo il filo.

[se proprio & protagonista=tetti & bimbo.tessa=morto] Alla porta di casa il secondo figlio di Tessa restituisce la calce alla bottonaia. «Mi serviva per segnare le maglie da tagliare. Volevo fare due reti da getto.» Fa vedere a {nome} la riga bianca che gli è rimasta sulla manica.

[se proprio & protagonista=carico & sorte.tessa!=morta & bimbo.tessa=salvo] Tessa arriva a cena con sei pezzi di cimosa, uno per ogni balla di tela. Il venditore di ostriche le aveva fatte portare al deposito di sotto. Lì Tessa le ha trovate ancora legate, tutte e sei col nome di {nome} sul cartellino.
[se proprio & protagonista=carico & al_molo=figli & !(sorte.tessa=morta & bimbo.tessa=morto)] Uno dei figli di Tessa posa accanto al piatto di {nome} sei cimose, una per balla. Il venditore di ostriche aveva mandato la tela al deposito di sotto. Lì il ragazzo ha trovato le sei balle ancora legate, ognuna col nome di {nome} sul cartellino.
// ↓ aggiunta (agganci.txt, riga 1122)
[se proprio & protagonista=carico & seguito=1 & sorte.tessa=morta & bimbo.tessa=salvo] Io: «Mi è rimasta solo metà della ricevuta. Mi firmi qui per le sei balle di tela?»
[se proprio & protagonista=carico & seguito=1 & sorte.tessa=morta & bimbo.tessa=salvo] Il maggiore dei figli di Tessa scrive «ricevuto tutto» e firma col proprio nome.
// ↑ fine aggiunta
[se proprio & protagonista=carico & sorte.tessa=morta & bimbo.tessa=morto] Bastiano posa accanto al piatto di {nome} sei cimose, una per balla. Gliele ha affidate uno dei figli di Tessa. Il venditore di ostriche aveva mandato la tela al deposito di sotto. Lì il ragazzo ha trovato le sei balle ancora legate, ognuna col nome di {nome} sul cartellino.
[se proprio & intento=garanzia] Io: «Per il ritiro firmo io. Ehi, mi sente da lassù sul carro? Sabato si porti a casa la paga intera!»
[se proprio & intento=due & sorte.tessa!=morta & bimbo.tessa=salvo] Il garzone racconta la consegna davanti a Tessa. Quando arriva al foglio strappato lei gli fa vedere come piegarlo perché tenga.
[se proprio & protagonista=carico & seguito=1 & sorte.tessa!=morta & bimbo.tessa=salvo] Sulla mezza ricevuta che {nome} posa davanti a Tessa, lei scrive «ricevuto tutto». Stavolta la firma si legge fino in fondo.
[se proprio & protagonista=carico & seguito=1 & bimbo.tessa=morto] Io: «Mi firmi qui per le sei balle di tela? È la metà della ricevuta che è rimasta a me.»
[se proprio & protagonista=carico & seguito=1 & bimbo.tessa=morto] Il maggiore dei figli di Tessa appoggia il foglio allo stipite di casa, scrive «ricevuto tutto» e sotto mette il proprio nome.
[se proprio & protagonista=commilitone] Bastiano: «{nome}, si giri. Stavolta Lupo è riuscito a farsi dare il cambio.»
[se proprio & protagonista=commilitone] Lupo prende posto accanto a {nome}. Da tre notti, mentre fa la guardia alla porta del magazzino, sente ronzare la maniglia di bronzo. Prima di dirlo agli altri voleva che a sentirla fosse anche una persona di cui si fida.
[se proprio & intento=cambio] Io: «Finisci pure lo stufato. Poi andiamo alla porticina e ci mettiamo d’accordo per il cambio.»
[se proprio & intento=spiegazione] Io (tra sé): «Gli ho fatto raccontare tutto da capo. Quando gli ho chiesto quanto lo pagano per stare alla porta mi ha risposto all’orecchio.»
[se proprio & protagonista=commilitone & seguito=1] Io (tra sé): «Mi ha restituito il dado. Stavolta ha annerito una faccia sola, quella che usavamo per dire che si poteva andare a dormire.»
// ↓ aggiunta (agganci.txt, riga 331)
[se protagonista=fede_buona & incarico_fede=barca] Io (tra sé): «Rina ha lasciato i due cappelli da Bastiano. Dentro quello di Lino c’è il conto del viaggio perso.»
[se protagonista=fede_buona & incarico_fede=brande] Io (tra sé): «Sulle brande all’ingresso hanno riposato in sei, a turno. Lino mi ha fatto sapere che rivuole il cappello.»
[se protagonista=fede_neutra & incarico_fede=coperto] Io (tra sé): «Elio mi ha riportato il panno lavato. Sua moglie ha riconosciuto la cucitura di Calcoporto, ma sul viso non si è pronunciata.»
[se protagonista=fede_neutra & incarico_fede=confronto] Io (tra sé): «La moglie di Elio ha indicato subito il marito. Dice che da quando lo conosce non è mai stato zitto quanto quello di cera.»
[se protagonista=fede_malvagia & incarico_fede=restituito] Io (tra sé): «Nuto ha offerto sedici e sua sorella ha vinto. Adesso lui mi chiede come si fa a farsi invitare all’inaugurazione.»
[se protagonista=fede_malvagia & incarico_fede=annotato] Io (tra sé): «L’asta è finita prima che trovassi un compratore. Ho ancora le due cifre e un nome da dare a chi vuole affittare il magazzino.»
// ↑ fine aggiunta

[se bambini_morti>=1] Un carrettiere indica {nome}. «Con tutta quella gente armata in piazza, possibile che nessuno potesse arrivarci prima?»
[se bambini_morti>=1] Bastiano abbassa la voce.
[se bambini_morti>=1] Bastiano: «Dal tuo carro si vedeva la vasca? Dal mio banco vedevo appena chi avevo davanti.»

Io (tra sé): «Se domani partiamo presto, questa è l’ultima occasione per fare due chiacchiere con calma.»
[se privilegio=accolito] Una donna prende posto accanto a {nome}. A veder passare il mestolo dello stufato le torna in mente suo padre, che a tavola riusciva a far ridere tutti con un cucchiaio.
[se privilegio=cresciuto_strada & bambini_morti=0] Io (tra sé): «Da sotto la panca mi è arrivato un cartoccio con tre noccioli di pesca. Sul foglio c’è scritto che per giocare devo rimandarne indietro due. Vediamo cosa succede se ne tengo uno.»
[se privilegio=cuoco_bordo & bambini_morti=0] Io: «Bastiano, è questa la cipolla che ha lasciato cuocere tutto il giorno? Mi dia un pezzo di pane che raccolgo il sugo sul fondo.»
[se privilegio=mandriano] Il cane gira due volte sotto la panca. Appena trova spazio fra i piedi di {nome} si accuccia col muso appoggiato a un ginocchio.
[se privilegio=becchino] La bottonaia chiede a {nome} come si fa a chiudere il colletto di un morto senza sollevargli la testa. Segue il giro dell’ago curvo con tanta attenzione che si dimentica di mangiare.
? [eco] Aiuto a ricopiare la strada su carta da pacchi. -> resta {disegno=copia}
  [se perdita=no | casa=pescatore] Ne fanno due. Una resta a casa, l’altra la consegnano a {nome}. Prima di lasciarla andare, Lina controlla con lo spago che le curve siano lunghe uguali.
  [se perdita!=no & casa!=pescatore] Bastiano regge la carta mentre {nome} ripassa le linee. Alla fine ci sono due copie. Bastiano ne mette via una per la famiglia e consegna l’altra a {nome}.
? [colore] [se bambini_morti>=1] «Lei dov’era quando ha sentito suonare?» -> resta
  Il carrettiere indica il fondo della piazza. «Dietro il carro. Mi tenevo stretto alla ruota.»
? [eco] [se presente.hilde] Mi siedo accanto a Hilde. -> domani {accanto=hilde, fiducia_hilde+1}
  Hilde: «Per la gente che è già a letto mi servono le erbe del Cerchio delle Querce. Mi mancano settantadue ore di sonno e il mulo zoppica. Se vuoi venire, tieni pronta la sacca. Il resto lo carico io.»
? [eco] [se presente.fenwald & protagonista!=fenwald] Mi siedo accanto a Fenwald. -> domani {accanto=fenwald, fiducia_fenwald+1}
  Fenwald: «A un certo punto ho smesso di correggere i compiti di una mia allieva. Era molto brava, ne ero sicuro. Ora che ci penso, alla fine del trimestre mi faceva anche comodo avere un quaderno in meno sulla scrivania.»
? [eco] [se presente.sera & protagonista!=sera] Mi siedo accanto a Sera. -> domani {accanto=sera, fiducia_sera+1}
  Sera: «Le è mai successo di far entrare qualcuno perché pensava che avesse bisogno d’aiuto?»
  Sera si versa un po’ d’acqua e controlla il fondo del bicchiere. Poi chiede di riparlarne un’altra volta.
? [eco] [se presente.pizzik & protagonista!=pizzik] Mi siedo accanto a Pizzik. -> domani {accanto=pizzik, fiducia_pizzik+1}
  [se perdita=no] Pizzik: «Oggi mi hanno ringraziato in quattro. Ho tenuto il conto. Uno mi ha dato anche una pera. Non mi era mai capitato.»
  [se perdita!=no & morti<=3] Pizzik: «Oggi mi hanno ringraziato. Non mi era mai capitato.»
  Pizzik si strofina gli occhi e borbotta delle cipolle. Sulla tavola non ce ne sono.
  [se protagonista=kaelos] Pizzik spinge sul tavolo una moneta da un soldo. «Questa l’ho presa dalla tasca del buttafuori per sbaglio. Gliela renda lei, visto che conta tutto.»
  [se protagonista=kaelos & bambini_morti=0] Io (tra sé): «Il palmo sinistro si scalda di colpo. È la prima volta oggi che mi viene da ridere.»
  [se protagonista=kaelos] Io: «La tengo in deposito. Gliela restituisco appena ci passiamo davanti.»
? [eco] [se presente.renzo] Mi siedo accanto a Renzo. -> domani {accanto=renzo, fiducia_renzo+1}
  Renzo: «Per la guardia di stanotte segna me. Ho già deciso che resto sveglio.»
? [eco] [se presente.kaelos & protagonista!=kaelos] Mi siedo accanto a Kaelos. -> domani {accanto=kaelos, fiducia_kaelos+1}
  [se presente.pizzik & protagonista!=pizzik] Pizzik passa dietro il tavolo e posa una moneta davanti a Kaelos. «Le è caduta dalla sacca. Io l’ho solo raccolta. Sul serio.»
  [se presente.pizzik & protagonista!=pizzik & bambini_morti=0] Kaelos si guarda la mano aperta, poi ride piano, una volta sola.
  Kaelos: «Se domani si parte davvero, stabiliamo almeno chi paga le tappe. Mi fido più dei conti che delle promesse.»
? [eco] Mi siedo vicino a Tea, che dorme col viso sul tavolo. -> domani {accanto=tea, fiducia_tea+1}
  Tea ha la guancia sul tovagliolo e stringe ancora il manico di una brocca vuota.
  Io: «Piano. Lasciamola dormire.»
? [bivio] [se sorte.tessa!=morta & bimbo.tessa=salvo & bambini_morti=0] Mi siedo con Tessa. «Se ci servisse una barca, potremmo chiederla a lei?» -> domani {accanto=tessa}
  [se fe_ago] Tessa: «Dopo quello che ha fatto al mio ago? La barca resta al molo.»
  [se !fe_ago & (da_tessa!=nessuno | rammendo!=no)] Tessa: «Ne ho una sola, in secca. Puzza e tira a sinistra, ma prendetela pure. Se fate un buco, indicatemelo prima di riportarla in acqua.»
  [se !fe_ago & da_tessa=nessuno & rammendo=no] Tessa: «Tira a sinistra. Se la volete per il viaggio, date venticinque monete all’ospizio. Con quella barca ci lavorano quattro figli.»
? [eco] [se (casa=tessa & perdita!=adulto) | casa=cordaio | casa=fornaia] Mi siedo con chi è rimasto. -> domani {accanto=famiglia}
  [se casa=tessa] Sulla soglia di casa il maggiore dei figli di Tessa si sposta per far posto a {nome}. Restano seduti sul gradino finché è ora di tornare in piazza.
  [se casa=cordaio] La moglie del cordaio chiede a {nome} se domani pioverà. Dalla porta di casa si vede appena un pezzo di cielo. Per un po’ guardano passare le nuvole.
  [se casa=fornaia] Alla locanda uno dei nipoti della fornaia fa scorrere una noce da un capo all’altro della panca. Quando arriva a {nome}, una mano la rimanda indietro.
// ↓ aggiunta (agganci.txt, riga 390)
? [svolta] [se devoto & (fede=ammonito | fede=disgrazia | fede=rinuncia)] Mi fermo al carro dei cambi. Voglio parlare del mio servizio. -> ira_appello {ira_dove=ultima_sera}
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 1110)
? [bivio] [se sorte.tessa=morta & bimbo.tessa=salvo & bambini_morti=0] Mi siedo coi figli di Tessa. «Ci prestereste la barca di vostra madre?» -> domani {accanto=tessa}
  Il maggiore fa posto sulla panca. «È in secca al molo delle reti. Prendetela pure in prestito, ma tenete d’occhio la prua. Tira a sinistra.»
// ↑ fine aggiunta
```

#### `domani` — Le piste per domani

*6-epilogo.txt, riga 243.* Si arriva da: `ultima_sera`. Porta a: `notte`.

```text
== domani | luogo: sera | titolo: Le piste per domani | perla
[se (protagonista=kaelos & accanto=pizzik) | (accanto=kaelos & presente.pizzik & protagonista!=pizzik)] ! kaelos_pizzik=1
Prima di sparecchiare, Bastiano sposta i piatti per far posto a una carta del ducato disegnata col dito intinto nel vino. Il corso del Verno attraversa il tavolo dalle colline di Pietragrigia fino al porto di Brel.
Un carrettiere posa il dito a monte, dove la miniera è chiusa da dodici anni. È da lassù, dice, che il fiume porta ancora a valle polvere fresca di miniera.
Bastiano: «E qui, dietro il magazzino delle reti, ci sono le scale per Sottoporto. Dieci giorni fa ci hanno portato una cassa che ronzava.»
[se guanti=scala] La bottonaia ha visto bene una signora coi guanti neri che scendeva dietro alla cassa.
[se moneta_chi=vendute] Io: «A Sottoporto sono arrivate anche le due monetine con la campana. Me le hanno pagate dieci monete d’oro.»
[se ha.boccetta] Io: «Mi fate posto per la boccetta? Guardate il nero sul fondo.»
[se segno.conca] Io: «E sotto l’ospizio c’è la stanza rotonda. Qualcuno ci torna ancora a scrivere date sul muro.»
[se privilegio=sapiente] Io (tra sé): «Ho visto una carta del ducato con le distanze segnate in ore di carro. A risalire il Verno ci voleva il doppio che a scendere.»
[se privilegio=minatore_pietragrigia] Io: «Quella di Pietragrigia si riconosce anche dopo che ti lavi le mani. Basta guardare fra le dita, dove luccica ancora.»
? [bivio] «Andiamo prima a Sottoporto. Chiediamo chi ha visto passare quella cassa.» -> notte {pista=sottoporto}
? [bivio] «Cominciamo dalla miniera. Finché l’acqua del Verno è sporca, qui non possono berla.» -> notte {pista=miniera}
? [bivio] «Saliamo prima al santuario. Voglio sapere se lassù hanno sentito il rintocco.» -> notte {pista=santuario}
  [se protagonista=sera] Io (tra sé): «Domani rifaccio la salita. A metà strada so già che comincerò a provare quello che devo dire a Madre Alba quando metterà il latte sul fuoco.»
  [se protagonista!=sera & presente.sera] Sera annuisce appena sente nominare il santuario. Passa il resto della conversazione in silenzio.
? [colore] «Decidiamo dopo aver dormito.» -> notte {pista=sonno}
  Sono tutti d’accordo. Il cane è sotto il tavolo e dorme da un’ora.
```

#### `notte` — Prima di dormire

*6-epilogo.txt, riga 262.* Si arriva da: `domani`. Porta a: `brocca_trema`, `livello`.

```text
== notte | luogo: sera | titolo: Prima di dormire
[se !visto.conca_fontana] Io (tra sé): «Un sorso d’acqua e poi spengo la luce. Aspetta… Perché l’acqua trema se la brocca è ancora sul davanzale?»
[se visto.conca_fontana] Io (tra sé): «Prima di bere ho guardato due volte il fondo della brocca. Dopo quello che ho visto nella Conca mi aspettavo di trovare qualcosa anche qui.»
[se !visto.conca_fontana] -> brocca_trema
-> livello
```

#### `brocca_trema` — La visione nella brocca

*6-epilogo.txt, riga 268.* Si arriva da: `notte`. Porta a: `livello`.

```text
== brocca_trema | luogo: sera | titolo: La visione nella brocca
Io (tra sé): «Nella brocca vedo la piazza di stamattina, dal fondo della fontana. Lassù, in mezzo a tutte quelle facce, gli annegati tendono le mani verso chi sta gridando.»
[se persa_fontana=1] Io (tra sé): «Mi vedo a terra. Uno di loro mi scavalca e guarda dove mette i piedi.»
[se persa_fontana=0] Io (tra sé): «Mi riconosco fra le facce sopra la vasca. Da qui sotto il rumore che faccio copre le altre voci.»
Io (tra sé): «Adesso sul fondo si vede soltanto la terracotta. L’acqua ha il sapore di quella buona della cisterna.»
@visione fontana
-> livello
```

#### `livello` — Alla fine della giornata

*6-epilogo.txt, riga 276.* Si arriva da: `notte`, `brocca_trema`. Porta a: `fine`.

```text
== livello | luogo: sera | titolo: Alla fine della giornata | perla
[se protagonista=campana] Io (tra sé): «Mi metto a letto e aspetto che battano l’ora. Alla seconda campana riesco a chiudere gli occhi.»
[se protagonista=rete] Io (tra sé): «Scuoto le scarpe sul pavimento. Ne esce abbastanza sabbia da farmi tornare in mente il molo.»
[se protagonista=corsia] Io (tra sé): «Conto i piatti che tornano in cucina. Stavolta aspetto anche quello di chi ha portato la cena.»
[se protagonista=miniera] Io (tra sé): «Ho ricucito uno strappo sul polsino di Neri. Il punto storto sul gomito l’ho lasciato dov’era.»
[se protagonista=tetti] Io (tra sé): «Mi lavo le mani nel catino. Fra le dita c’è ancora del bianco e sul fondo si vede ogni impronta.»
[se protagonista=carico] Io (tra sé): «Per la prima volta da stamattina piego il foglio senza rifare il conto di sei balle di tela.»
[se protagonista=commilitone] Io (tra sé): «Metto i dadi sul comodino. Uno rotola giù e dalla stanza accanto mi chiedono quanto ho fatto.»
[se protagonista=sera] Io (tra sé): «Lo scudo è già pulito. Ci passo il panno un’altra volta. Alla luce della candela vedo che oggi mi è venuto un callo nuovo.»
[se protagonista=fenwald] Io (tra sé): «Dieci pagine senza alzare gli occhi. A margine della terza c’è una formula che ieri non avrei saputo ricavare.»
[se protagonista=kaelos] Io (tra sé): «Appoggio il palmo sulla brocca fredda sul davanzale. Non c’è nessuna voce. Sono dieci giorni di silenzio. Il patto è ancora aperto e non so ancora chi lo chiuderà.»
[se classe=guerriero] Io (tra sé): «Stamattina quella parata mi è riuscita per caso. Al buio mi riesce di nuovo.»
[se classe=guerriero] Al secondo tentativo la spada batte contro il comodino.
[se classe=ladro] Io (tra sé): «A letto provo il trucco. La moneta passa fra le dita e nella manica. Al buio mi riesce così bene che adesso devo cercarla. Eccola. Dietro l’orecchio.»
@livello 2
-> fine
```

#### `fine` — Brel, di notte

*6-epilogo.txt, riga 293.* Si arriva da: `livello`. Porta a: `sp_mattino`.

```text
== fine | luogo: sera | titolo: Brel, di notte
[se !fe_vetro] Nel porto si spengono le luci, una finestra dopo l’altra. Sul banco di Bastiano i sei bicchieri rimasti interi cominciano a ronzare. Stavolta, sul canovaccio umido, scivolano tutti e sei nella stessa direzione, verso il mare.
[se fe_vetro] Nel porto si spengono le luci. Bastiano rimette sul canovaccio i sei bicchieri di riserva rimasti interi. Cominciano a ronzare e a scivolare tutti insieme verso il mare.
-> sp_mattino
// ↓ aggiunta (agganci.txt, riga 5)
~ epilogo 1 | ospizio, personale, tessa, lutto, famiglie, tea, acqua, malati, moneta, conca, date, hilde, sera, fenwald, pizzik, renzo, kaelos, piste
// ↑ fine aggiunta
// ↓ aggiunta (agganci.txt, riga 983)
~ epilogo 1 | ospizio, personale, tessa, lutto, famiglie, pane_e_sale, tea, acqua, malati, moneta, conca, date, hilde, sera, fenwald, pizzik, renzo, kaelos, piste
// ↑ fine aggiunta
```

### 7-segreto.txt

#### `inizio_segreto` — La stanza quattro

*7-segreto.txt, riga 2.* **Inizio del ruolo segreto.** Porta a: `segreto_banco`.

```text
== inizio_segreto | luogo: piazza_alba | titolo: La stanza quattro | memorabile | evento: origine
! monete+6
Quando {nome} raggiunge la piazza del mercato di Brel è appena l’alba. L’acqua con cui hanno lavato le persiane della locanda gocciola ancora sul selciato. La porta è aperta e dalla cucina viene un buon odore di brodo caldo.
Io (tra sé): «Prima volta a Brel. Chiedo all’oste di indicarmi la strada, finché ha il banco libero. Magari riesco anche a rimediare qualcosa di caldo.»
Bastiano si affaccia sulla soglia, asciugando un bicchiere col grembiule. Alza gli occhi dal vetro e per un attimo smette di strofinare.
Bastiano: «Ah, {nome}. Credevo che dormisse fino all’apertura dei banchi. Il letto l’ho già rifatto.»
Io: «Aspetti. Come fa a sapere il mio nome? È la prima volta che metto piede a Brel.»

Bastiano guarda le scarpe ancora coperte della polvere della strada. Poi indica col mento la lavagnetta appesa dietro lo stipite.
Bastiano: «A giudicare dagli stivali direi che di strada stamattina ne ha fatta parecchia. Ma venga a vedere cosa ho scritto qui ieri sera.»
Sotto due conti del vino e un debito del cordaio c’è scritto col gesso: «{nome}. Stanza quattro. Pagata.»
? [colore] Guardo la riga con il mio nome più da vicino. -> resta
  Io (tra sé): «Stessa scrittura fitta e inclinata dei conti del vino. Accanto al quattro ha aggiunto “poca cipolla”.»
? [eco] «È uno scherzo che fate a chi arriva da fuori?» -> segreto_banco
  Bastiano: «Gli scherzi li lascio ai marinai. Io ho la cantina da scaricare e un letto già pagato.»
? [eco] «E io cosa le avrei pagato, esattamente?» -> segreto_banco
```

#### `segreto_banco` — Una moneta di resto

*7-segreto.txt, riga 19.* Si arriva da: `inizio_segreto`. Porta a: `segreto_indagine_si`, `segreto_indagine_no`, `segreto_bottonaia`.

```text
== segreto_banco | luogo: banco_oste | titolo: Una moneta di resto
! +cucchiaino_sale
Bastiano posa il bicchiere sul banco e si china a frugare nello scaffale di sotto. Accanto alla scodella dove tiene gli spiccioli trova una chiave di ferro con una targhetta di legno e un involto di tela legato con lo spago.
Bastiano: «Tre monete per la stanza, due per il pane e la zuppa. Me ne ha date sei. Prima di salire mi ha lasciato qui il resto e questo pacchetto.»
Scioglie lo spago della tela. Dentro c’è un cucchiaino da sale, in osso, con tre tacche incise di traverso sul manico.
Bastiano: «Mi ha detto: “Lo tenga finché ripasso. Se mi perdo tra i banchi, lo lasci pure alla bottonaia, che sa cosa farsene.”»
Io (tra sé): «È la prima volta che vedo questo cucchiaino. Eppure il pollice mi è andato dritto sulle tacche, prima ancora che lo girassi.»

Bastiano: «Al posto suo andrei subito dalla bottonaia. Dovevate finire quel discorso prima che alzasse il telone.»
Io: «Quale discorso?»
Bastiano: «E come faccio a saperlo? Io intanto ero qui a lavare i piatti.»
? [bivio] [prova indagare 12] Controllo la lavagnetta, la polvere sulla cornice e la riga del mio conto. -> segreto_indagine_si / segreto_indagine_no
? [bivio] Prendo la chiave e il cucchiaino e vado al banco della bottonaia. -> segreto_bottonaia
? [colore] «Si ricorda qualcosa della conversazione di ieri sera?» -> resta
  Bastiano: «Abbiamo parlato del brodo di pesce. Ha detto che sapeva di cenere, ma ne ha chiesto comunque un altro mestolo.»
? [colore] «Se rifiuto il cucchiaino, lei che fa?» -> resta
  Bastiano: «Lo metto nella cassetta delle posate spaiate. Non ci dormo male.»
```

#### `segreto_indagine_si` — Tre tacche e un conto giusto

*7-segreto.txt, riga 37.* Si arriva da: `segreto_banco`. Porta a: `segreto_bottonaia`.

```text
== segreto_indagine_si | luogo: banco_oste | titolo: Tre tacche e un conto giusto
! monete+1
Sul bordo inferiore della lavagnetta si è raccolto un dito di farina mista a cenere. Un velo della stessa polvere copre anche le scritte in gesso, fino all’ultima riga.
Io (tra sé): «La riga col mio nome non l’hanno scritta stamattina. Il gesso è opaco come quello del cordaio, due righe sopra.»
Sotto il nome di {nome} c’è una nota in caratteri più piccoli, incisa con la punta di un’unghia. Dice «Ha chiesto se il campanile suona da solo».
Io: «Questa riga l’ha aggiunta lei?»

Bastiano: «Sì. Scrivo due parole sui clienti nuovi per farmeli tornare in mente. Lei, per esempio, non beve il vino della casa e prima di prendere la stanza ha voluto controllare che la porta si chiudesse a chiave.»
Bastiano spinge una moneta consunta accanto al cucchiaino.
Bastiano: «Tenga anche il resto, allora. Così chiudiamo la contabilità della stanza quattro.»
Io (tra sé): «Mi stringo la moneta in tasca. La cosa peggiore è che del vino della casa, a fiuto, non mi fido nemmeno adesso.»
? [colore] Infilo cucchiaino e chiave in tasca e passo ai banchi. -> segreto_bottonaia
  Bastiano: «La chiave la lasci sul chiodo se esce dal paese. Almeno quella non me la faccia cambiare.»
```

#### `segreto_indagine_no` — Lo straccio nel secchio

*7-segreto.txt, riga 51.* Si arriva da: `segreto_banco`. Porta a: `segreto_bottonaia`.

```text
== segreto_indagine_no | luogo: banco_oste | titolo: Lo straccio nel secchio
Per leggere l’ultima riga bisogna sporgersi oltre il banco. La manica di {nome} sfiora il gesso e trascina con sé lo strofinaccio pulito, che finisce dritto nel secchio della salamoia.
Bastiano mette subito al sicuro la lavagnetta dietro le bottiglie.
Bastiano: «Se vuol leggere i conti li legge con gli occhi, non coi gomiti. Ci avevo appena segnato le ceste di triglie.»
Io: «Pago lo straccio se serve. Mi lasci solo capire come ci è finito quel nome.»

Bastiano: «La moneta di resto intanto me la tengo in pegno. Quando ha finito con la bottonaia ripassa e facciamo pari.»
Mentre Bastiano strizza lo strofinaccio, nel punto dove la manica ha sbavato il gesso compare un tratto di gesso più chiaro. Sotto la prima lettera di {nome} ce n’era un’altra, cancellata col pollice.
Io (tra sé): «C’era un altro nome o il mio scritto due volte? Meglio non chiederglielo adesso, finirei per pagare anche le triglie.»
? [colore] Ringrazio in fretta e attraverso la piazza verso il banco dei bottoni. -> segreto_bottonaia
  Bastiano: «E non si dimentichi la chiave. Almeno quella se la tenga in tasca.»
```

#### `segreto_bottonaia` — La misura su tela

*7-segreto.txt, riga 63.* Si arriva da: `segreto_banco`, `segreto_indagine_no`, `segreto_indagine_si`. Porta a: `segreto_chiusura`, `segreto_rifiuto`.

```text
== segreto_bottonaia | luogo: banco_bottoni | titolo: La misura su tela
Davanti alla fontana la bottonaia ha appena aperto due casse di legno. Sul banco, sotto il telone ancora mezzo abbassato, ha già disposto le scatole di latta e i cartoncini con il filo avvolto intorno.
Al rumore dei passi di {nome} infila una mano nella tasca del grembiule senza neppure alzare gli occhi.
Bottonaia: «Ah, ecco. Credevo che non passasse più a ritirare i bottoni.»
Dalla tasca esce una bustina di carta gialla ripiegata a triangolo. La bottonaia la apre sulla cassetta delle spole. Dentro ci sono tre bottoni di corno scuro.
Bottonaia: «Li ha già pagati ieri sera, appena prima che chiudessi. Mi ha lasciato uno straccio con due segni di gesso a quattro dita di distanza. Dovevamo chiuderle una tasca che si apre da sola.»

Io: «E per caso le ho anche detto il mio nome?»
Bottonaia: «No, a me bastava la misura. Mi ha chiesto soltanto di non fare domande sulla stoffa.»
Io (tra sé): «Quattro dita. È proprio la larghezza della mia tasca. Ma quello straccio non l’ho mai visto.»
? [bivio] Prendo i bottoni e le mostro il cucchiaino d’osso. «Me l’ha dato Bastiano. Ne sa qualcosa?» -> segreto_chiusura
? [bivio] «Si tenga i bottoni e la carta. Non sono la persona di ieri.» -> segreto_rifiuto
? [colore] «C’era qualcuno con me, quando li ho ordinati?» -> resta
  Bottonaia: «Nessuno. Aveva fretta perché voleva trovare una stanza prima che calasse il buio.»
  Io (tra sé): «E adesso la stanza ce l’ho davvero.»
```

#### `segreto_chiusura` — Prima di aprire i banchi

*7-segreto.txt, riga 79.* Si arriva da: `segreto_bottonaia`. Porta a: `segreto_vicenda`.

```text
== segreto_chiusura | luogo: banco_bottoni | titolo: Prima di aprire i banchi
La bottonaia prende il cucchiaino per il bordo, lo gira sotto la luce chiara e ci passa il pollice sulle tre tacche.
Bottonaia: «Questo non viene dal mio banco. L’osso è vecchio e le tacche sono fatte col coltello da rete. Di solito si segna così il sale per la barca, una tacca per ogni sacco.»
La bottonaia restituisce a {nome} il cucchiaino insieme alla bustina gialla.

Bottonaia: «Io me lo terrei in tasca. Chi l’ha lasciato da Bastiano gli ha detto perfino a chi darlo se non passava lei. Ci teneva che lo trovasse.»
Intorno alla fontana i banchi aprono uno dopo l’altro. Un contadino scarica sacchi di rape e i pescatori si fanno largo fra i carri con le ceste in spalla.
Io (tra sé): «Ho in tasca la chiave di una stanza dove non ho dormito e i bottoni che non ho comprato. E adesso mi tocca anche capire chi voleva farmi avere questo cucchiaino.»
? [colore] Saluto la bottonaia e mi mescolo ai banchi del mercato. -> segreto_vicenda
  Bottonaia: «Se poi la tasca si apre ancora, torni pure. L’ago lo tengo sul grembiule.»
```

#### `segreto_rifiuto` — Come ieri

*7-segreto.txt, riga 90.* Si arriva da: `segreto_bottonaia`. Porta a: `segreto_vicenda`.

```text
== segreto_rifiuto | luogo: banco_bottoni | titolo: Come ieri
La bottonaia ripiega il triangolo di carta e lo ripone nel cassetto di latta, senza prendersi la briga di ricontare i bottoni.
Bottonaia: «Come vuole. I soldi restano segnati qui sotto. Se cambia idea fino a sera, i bottoni non scappano.»
Chiude il cassetto con il fianco e raddrizza una scatola di nastri.
Bottonaia: «Sa che cosa mi fa strano? Anche ieri sera, quando mi ha messo le monete sul banco, mi ha detto proprio così. “Non sono la persona di ieri.”»
Io (tra sé): «Meglio che mi tenga stretto il cucchiaino. Se continuo a far domande finisco per scoprire che qui ci vengo tutte le mattine.»
Alla fontana un secchio trabocca sul selciato. I primi carri si fermano davanti ai banchi e il rumore delle ruote copre per un momento la voce della bottonaia.
? [colore] Lascio il banco dei bottoni ed entro tra la gente del mercato. -> segreto_vicenda
  Bottonaia: «Se ripassa, lo straccio con la misura l’ho tenuto sotto il banco.»
```

#### `segreto_vicenda` — Quello per cui sono qui

*7-segreto.txt, riga 100.* Si arriva da: `segreto_rifiuto`, `segreto_chiusura`. Porta a: `mercato`.

```text
== segreto_vicenda | luogo: piazza_alba | titolo: Quello per cui sono qui
Io (tra sé): «Di ieri sera non so più che cosa pensare. Ma il motivo per cui ho fatto tanta strada per venire a Brel, quello me lo ricordo bene.»
// ↓ aggiunta (agganci.txt, riga 286)
[se protagonista=fede_buona] Io (tra sé): «A Vela Bassa mi hanno affidato il viaggio di due convalescenti. Lino e sua moglie hanno di nuovo la febbre. Cerco chi ha scritto il biglietto che mi aspettava sul molo.»
[se protagonista=fede_neutra] Io (tra sé): «Devo mostrare tre ritratti di cera alle famiglie di Brel. Spero che qualcuno riconosca almeno uno dei morti di Calcoporto.»
[se protagonista=fede_neutra] Sulla strada per la piazza un cestaio si ferma a guardare i ritratti. Si chiama Elio. Mentre lega con un vimine il manico rotto della cassetta, indica il volto di mezzo.
[se protagonista=fede_neutra] Elio: «Quello lo vedo ogni mattina quando mi faccio la barba.»
[se protagonista=fede_malvagia] Io (tra sé): «Alla Triglia un bicchiere vuoto ha ripetuto l’offerta di una donna per un magazzino. Devo scoprire se succede anche qui prima di rimborsare l’oste.»
// ↑ fine aggiunta
[se protagonista=sera] Io (tra sé): «Cerco una donna coi guanti neri.»
[se protagonista=sera] Io (tra sé): «Dieci giorni fa ha pregato davanti alla reliquia di Santa Maren. Prima di uscire ha chiesto a Madre Alba quando compiva gli anni.»
[se protagonista=sera] Io (tra sé): «Quella notte è tornata sotto la pioggia per accendere una candela a sua madre. Madre Alba dormiva. Le ho aperto io.»
[se protagonista=sera] Io (tra sé): «Al mattino la reliquia era sparita dalla teca. La serratura era intatta, e la porta era sotto la mia custodia.»
[se protagonista=fenwald] Io (tra sé): «Cerco il Tomo delle Maree. L’hanno rubato dalla biblioteca della Torre di Cinderwick.»
[se protagonista=fenwald] Io (tra sé): «Il Tomo descrive una città sprofondata al largo di Brel e spiega come riportarla a galla.»
[se protagonista=fenwald] Io (tra sé): «La runa che chiude lo scaffale era intatta. Solo la mia allieva migliore sapeva dove nascondevo la chiave incisa per aprirlo. Gliel’ho detto io.»
[se protagonista=fenwald] Io (tra sé): «Le rune comuni la annoiavano. Si esercitava su quelle del laboratorio e le scioglieva più in fretta di me. Insieme al Tomo è sparito il suo vaso di menta. Temo che il libro l’abbia preso lei. Ho cominciato tre volte la lettera per chiederglielo. È ancora in tasca.»
[se protagonista=pizzik] Io (tra sé): «Alla gilda di Sottoporto dovevo cinquanta monete d’oro. Con due scommesse dovevo rifarmi, invece adesso ne vogliono duecento. Io non arrivo a dieci. Il loro buttafuori sa dove trovarmi.»
[se protagonista=campana] Io (tra sé): «Prima dell’alba, sulla strada per Brel, ho sentito una campana. Poi dal campanile sono arrivate due note diverse. Voglio chiedere a chi suona dove tengono la terza.»
[se protagonista=rete] Io (tra sé): «Sotto la tettoia del molo di Brel ho tirato su uno sgabello con un coltello da rete incastrato fra le traverse. Ho in tasca il nastro a fiori che fasciava il manico. Al mercato voglio sapere chi mi ha tagliato la rete che avevo in prestito.»
[se protagonista=corsia] Io (tra sé): «Mi hanno chiamato per il turno di notte all’ospizio del porto. Mi hanno mandato la lista della cucina. Venti letti, ventuno nomi. Una donna arrivata stanotte ha diviso la scodella col vicino. Ho chiesto all’oste di mandarne una in più.»
[se protagonista=miniera] Io (tra sé): «Cerco Neri, un compagno di squadra partito per Brel tre giorni fa. Al terzo ponte ho trovato il suo sacco legato con una manica. Dentro c’era un cartoccio di polvere nera. Aspetto al mercato chi fa la strada delle colline.»
[se protagonista=tetti] Io (tra sé): «Dall’ultimo tetto prima della piazza ho visto un uomo tagliare una rete nel cortile del magazzino. Quando ho gridato è scappato. Sul muro è rimasta l’impronta della sua mano sporca di calce. Anche le mie sono bianche. Voglio trovare chi ha visto il resto.»
[se protagonista=carico] Io (tra sé): «Ho garantito per sei balle di tela destinate a Tessa Ago e il carro è arrivato vuoto. Il garzone dice che ha firmato per il ritiro quello che vende ostriche al mercato. Devo trovarlo. Se quella tela non salta fuori, la pago io.»
[se protagonista=commilitone] Io (tra sé): «Lupo mi ha scritto di venire subito a Brel. Facevamo la guardia insieme. Doveva aspettarmi davanti alla porta dell’osteria, invece la sedia è vuota. Fino al cambio delle dieci lo aspetto in piazza. Ho portato i dadi come mi ha chiesto.»
-> mercato
```

### Scene in più, scritte in altri file

#### `fe_stoppini` — L’ultimo a bordo

*agganci.txt, riga 138.* Si arriva da: `mercato`. Porta a: `mercato`.

```text
== fe_stoppini | luogo: piazza | titolo: L’ultimo a bordo
Una donna con un canestro di sogliole tiene la mano sopra il vetro della lampada. Tessa Ago le tiene il polso.
Io: «Se è caldo glielo sollevo io con la manica.»
Tessa: «Se lo solleva, quella soffia. Le pare che si possa spegnere il lume del Sole del Ritorno con uno ancora in mare?»
Pescivendola: «Mio marito è sceso alle quattro. Le sogliole chi me le ha portate?»
Io: «E la barca dove l’ha lasciata?»
La donna indica la bocca del porto. Oltre le ultime case si vede una vela rammendata con un pezzo di tela a righe.
Pescivendola: «L’ha presa mio fratello. È andato a ritirare le nasse.»
Io: «Allora quando torna chi glielo dice che per suo marito ha tenuto acceso il lume tutta la notte e per lui ha risparmiato l’olio?»
La donna posa il canestro e tira fuori uno stoppino nuovo.
? [colore] Le reggo il vetro mentre lo cambia e poi torno ai banchi. -> mercato
? [colore] Cerco la vela a righe fra le case prima di riprendere il giro. -> mercato
  Tessa: «È dietro la dogana. L’ho cucita io quella toppa. La vedo anche con la nebbia.»
```

#### `ira_appello` — Chi risponde di me

*agganci.txt, riga 414.* Si arriva da: `letti`, `ultima_sera`, `ira_esito`, `ira_prova`, `ira_errore`, `ira_rito`, `ira_cambio`, `ira_garanti`, `ira_turno`, `ira_riparo`. Porta a: `ira_riparo`, `ira_rito`, `ira_garanti`, `ira_cambio`, `ira_prova`, `ira_esito`, `letti`, `ultima_sera`, `sp_colazione`, `sp_mercato`, `sp_partenza`, `pg_paese`, `pg_voto`, `pg_ritorno`, `pg_campo`.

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
