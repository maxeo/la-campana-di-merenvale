# La campana di Merenvale — Revisione del capitolo 3 (secondo giro)

## Copertura effettiva

Ho letto per intero il capitolo 3 locale ([storia-capitolo3.md]), tutte le **3.471 righe**, dalle istruzioni e da `bibbia.txt` / `00-bibbia.txt` fino alla riga 3.471 «FINE DEL FILE». Blocchi letti in sequenza: 1–300, 301–600, 601–900, 901–1200, 1201–1500, 1501–1800, 1801–2100, 2101–2400, 2401–2700, 2701–3000, 3001–3300 e 3301–3471, senza saltare alcuna scena né alcuna tessera.

Ho consultato la prima revisione ([revisione-capitolo3.md]) per non ripetere le segnalazioni già risolte e per verificare le questioni rimaste aperte o nate dalle correzioni. Ho confrontato passi mirati di [storia-capitolo1.md] (sorte alla fontana, `al_molo`, `mulo zoppo` e `accanto=hilde`, `soldi=debito`, `compleanno`, `moneta_chi`/`ira_fatto=bronzi`, `Padrone`) e di [storia-capitolo2.md] (`sp_mattino`, `sp_tonno`, `sp_scritta`, `sp_libero`, `sp_colazione`, `sp_latte`, `sp_detta`, `sp_banchina`, `sp_tardi`, `sp_conto`, `sp_prezzo`, `sp_voto`, `sp_pioggia`, `sp_alba`, `sp_giro`, `sp_via`, `sp_guado`, `sp_strada`, `sp_ammette`, `sp_chiave`, `sp_corvo`, `sp_grazia`, `sp_pegno`). Non dichiaro una copertura integrale dei capitoli 1 e 2.

Verifica statica sul motore Rust e sul compilato nel worktree (cartella locale) (`avventura-rust/storia/src/partita.rs` e `avventura/capitolo1.json`). In particolare ho confermato che:

- gli effetti d’ingresso `!` vengono eseguiti **prima** della valutazione di `blocchi` (`partita.rs`, r. 747 e r. 761);
- le assegnazioni numeriche sono limitate automaticamente all’intervallo `[min, max]` dichiarato in bibbia (`partita.rs`, r. 356): questo chiude la vecchia **B35** (`pg_olio-1` non può scendere sotto `0`);
- le scelte `-> resta` vengono segnate in `usate` per nodo (`partita.rs`, r. 281 e r. 838) e non riappaiono al rientro da `ira_appello`;
- nella mappa compilata `binari` (`capitolo1.json`), l’interazione `turni` che produce `appello` ha `"quando": "ha.pg_ruolo"`: questo chiude la vecchia **B14** (non può scattare prima di `pg_firme`);
- la vecchia **B27** (`ira_riparo`, riga 3282) risulta già corretta; la vecchia **B28** è confermata quanto al meccanismo ma precisata in **B17** (`DA VERIFICARE`);
- il vecchio sospetto su `pg_stalla` riga 1004 (`accanto=hilde` e mulo zoppo) non è un errore: in C1 `ultima_sera` riga 4262 Hilde nomina il mulo zoppo per qualunque classe quando la si sceglie.

I numeri di riga si riferiscono a `storia-capitolo3.md`, salvo diversa indicazione (C1 = `storia-capitolo1.md`, C2 = `storia-capitolo2.md`). Gli originali sono copiati carattere per carattere dal file; per le righe comprese fra `↓ aggiunta` e `↑ fine aggiunta` va corretto il blocco corrispondente in `agganci.txt`, mentre le scene condivise dell’ira divina (`ira_appello`, `ira_riparo`) vanno corrette una volta sola nel sorgente comune.

## PARTE A — Correzioni di testo (5)

### A01 — `pg_forno`
- **Originale** (riga 1065)

```text
? [colore] «Mi insegni a trovare la cisterna se qui salta la luce?» -> pg_paese
```

- **Nuova**

```text
? [colore] «Mi insegni a trovare la botte se qui salta la luce?» -> pg_paese
```

- **Motivo** — In `pg_forno` Livia prende l’acqua da «una botte» (riga 1053), non da una cisterna, e la risposta indica «il rubinetto della botte» (riga 1066).

### A02 — `pg_fermo` / `pg_soffitto`
- **Originale** (riga 1157)

```text
  A metà scala i gradini si fanno tanto vicini che per appoggiare il piede sul successivo bisogna girarsi di schiena.
```

- **Nuova**

```text
  I primi pioli si stringono uno dopo l’altro finché per salire bisogna girarsi di schiena.
```

- **Motivo** — Quando si sceglie la scala da `pg_fermo` (riga 1156), la risposta alla riga 1157 e l’apertura di `pg_soffitto` alla riga 1167 ripetono entrambe «A metà scala» / «A metà della scala» subito di seguito.

### A03 — `pg_baule`
- **Originale** (riga 2877)

```text
[se divinita=ao | divinita=ao_classico] Ugo: «Aspetti un segno degli dèi per scegliere? Guarda che Ada non può stare piegata così fino a domani.»
```

- **Nuova**

```text
[se divinita=ao | divinita=ao_classico] Ugo: «Stai aspettando un segno degli dèi per scegliere? Guarda che Ada non può stare piegata così fino a domani.»
```

- **Motivo** — Ugo dà sempre del **tu** a `{nome}` in tutto il capitolo (`pg_uscio` 1666, `pg_esca` 1728, `pg_squadra` 2196, `pg_paga` 2817, `pg_baule` 2882, 2884–2886, 2888 e 2898); solo in questo inserto (`agganci.txt`, riga 1021) passa al lei con «Aspetti».

### A04 — `fe_letto`
- **Originale** (riga 3172)

```text
? [colore] Gli tengo la scala e gli passo i ferri perché li appenda sopra i cappotti. -> pg_paese
```

- **Nuova**

```text
? [colore] Gli passo i ferri perché li appenda in alto, sopra i cappotti. -> pg_paese
```

- **Motivo** — Nell’officina descritta alle righe 3165–3171 non compare alcuna scala. (Inserto di `agganci.txt`.)

### A05 — `ira_riparo`
- **Originale** (riga 3313)

```text
[se ira_passo=0 & ira_fatto=paghe] Io: «Porto ad Ada le ottanta monete dei sette. Quel che manca lo guadagno scaricando carri. Resto alla pesa con lei finché ogni busta contiene la paga giusta.»
```

- **Nuova**

```text
[se ira_passo=0 & ira_fatto=paghe] Io: «Porto ad Ada quanto ho messo da parte per le paghe dei sette; se manca qualcosa lo guadagno scaricando carri. Resto alla pesa con lei finché ogni busta contiene la paga giusta.»
```

- **Motivo** — Alla riga 3313 gli effetti d’ingresso (3269–3270) hanno già sottratto fino a 80 monete; la frase afferma sia che si portano tutte e ottanta sia che «quel che manca» si guadagna lavorando, risultando imprecisa quando `monete<80` o quando `monete>=80` (non manca nulla). Scena condivisa in `agganci.txt` (vale anche per C1 e C2).

## PARTE B — Problemi di logica (17)

### B01 — `pg_filo`: blocco `[se pg_ferro=0]` irraggiungibile per l’effetto d’ingresso
- **Gravità** — alta *(punto aperto del primo giro)*
- **Quando** — Qualsiasi ingresso in `pg_filo` con `pg_ferro=0` (ad esempio `pg_uscio -> pg_filo` o `pg_interno -> pg_filo` senza passare da `pg_sette`, `pg_risposta`, `pg_nomevero`, `pg_sponda`, `pg_bacino` o `pg_spruzzo`).
- **Perché** — Gli effetti d’ingresso `!` scattano prima dei blocchi di testo (`partita.rs`, r. 747 e r. 761), e nel compilato `capitolo1.json` il nodo `pg_filo` ha `"effetti": [{"t": "poni", "n": "pg_ferro", "v": 1}]`. Di conseguenza la condizione `[se pg_ferro=0]` (riga 1703) è **sempre falsa** (testo morto) e la battuta `[se pg_ferro=1]` (riga 1702, frutto della vecchia A08) compare sempre, anche quando `pg_ferro` valeva `0` all’ingresso.

**pg_filo**, riga 1702

```text
[se pg_ferro=1] Io: «Sembra il rumore di un’armatura. Il filo deve arrivare fino alla passerella.»
```

**pg_filo**, riga 1703

```text
[se pg_ferro=0] Al secondo passo si sente il cigolio di una corazza che si piega. Nel tubo non arriva traccia di respiro.
```

**pg_filo**, riga 1706

```text
! pg_ferro=1
```

- **Correzione** — Rimuovere `! pg_ferro=1` dall’ingresso del nodo (riga 1706) e spostare `pg_ferro=1` sulle tre scelte di uscita (righe 1707–1709): in questo modo le condizioni 1702 e 1703 leggono il vero valore in ingresso senza introdurre nuove variabili (in `partita.rs`, r. 842, gli effetti della scelta si applicano anche in caso di prova fallita, quindi `pg_esca` e `pg_dentro` ricevono comunque `pg_ferro=1`).
- **Frase nuova**

```text
Rimuovere riga 1706 (`! pg_ferro=1`) e aggiornare gli effetti delle scelte 1707–1709:
? [eco] Sfilo la fune dal rocchetto senza farla suonare. -> pg_dentro {pg_ferro=1, pg_corda=1, pg_filo_sciolto=1}
? [bivio] [prova rapidita 12] Collego la corda alla porta del magazzino di fianco. Quando serve potrò distrarre la guardia. -> pg_esca / pg_dentro {pg_ferro=1}
? [colore] Lascio il meccanismo com’è e avverto di tenere aperto solo lo stretto necessario. -> pg_dentro {pg_ferro=1}
```

### B02 — `pg_ritorno`: Bice e la «rete» date per note senza passare da Sottoporto
- **Gravità** — alta *(punto aperto del primo giro)*
- **Quando** — Percorso verso Pietragrigia senza Sottoporto (`!visto.sp_conto`), ad esempio in C2: `sp_mattino -> sp_tonno -> sp_libero -> sp_colazione -> sp_via -> sp_guado -> sp_strada -> pg_lume` (o `sp_latte -> ... -> pg_lume`), poi fino a `pg_ritorno`.
- **Perché** — Senza `sp_scritta` né `sp_banchina` (e senza la scelta facoltativa di `sp_giro`, C2 riga 3190), il protagonista **non ha mai sentito il nome di Bice**. In più, nemmeno passando da `sp_scritta` (C2 righe 756 e 763: «Quella che scarica il ghiaccio») sa nulla di una «rete» da «riprovare» a tirare su. Anche in C2 `sp_banchina` (riga 1095) gli scaricatori stanno tirando su «una cassa di ghiaccio» quando la razza aggancia la rete: non c’è alcun tentativo precedente fallito. In quel percorso, invece, `sp_guado` (C2 riga 3251) ha mostrato l’ordine di consegnare il ghiaccio al «molo delle reti».

**pg_ritorno**, riga 2952

```text
[se !visto.sp_conto] Sul carro per Brel le casse del ghiaccio sono foderate di paglia e sepolte nella segatura. Devono resistere per due giorni e mezzo di strada. Sulla tavoletta del carrettiere è segnato il giorno in cui Bice riproverà a tirare su la rete.
```

**pg_ritorno**, riga 2962

```text
? [bivio] [se !visto.sp_conto] Controllo sulla carta la strada per Brel. Voglio arrivare al molo quando riprovano a tirare la rete. -> sp_banchina
```

- **Correzione** — Riferirsi soltanto al carico di ghiaccio e al molo delle reti, senza nominare Bice né un secondo tentativo alla rete prima di arrivarci.
- **Frase nuova**

```text
[se !visto.sp_conto] Sul carro per Brel le casse del ghiaccio sono foderate di paglia e sepolte nella segatura. Devono resistere per due giorni e mezzo di strada. Sulla tavoletta del carrettiere c’è la data della prossima consegna al molo delle reti.
? [bivio] [se !visto.sp_conto] Controllo sulla carta la strada per Brel. Voglio arrivare al molo delle reti per l’ora dello scarico. -> sp_banchina
```

### B03 — `pg_voto`, `pg_ritorno`, `pg_campo`: ripetizioni rientrando da `ira_appello`
- **Gravità** — media *(punto aperto del primo giro)*
- **Quando** — Personaggio devoto con `fede=ammonito`, `disgrazia` o `rinuncia` che sceglie `ira_appello` da `pg_voto` (2791), `pg_ritorno` (2969) o `pg_campo` (3047) e poi torna alla scena di partenza (`ira_appello`, righe 3255–3257).
- **Perché** — Le guardie aggiunte con la vecchia B32 coprono solo `pg_voto` 2776–2780 e `pg_ritorno` 2941–2946; restano scoperti e si ripetono integralmente al rientro:
  - in `pg_voto`: le righe 2781–2783 (`pg_compito=firme`, `ricerca`, `scorta`), subito dopo la riga 2775 (`[se visto.pg_voto]`);
  - in `pg_ritorno`: le righe 2948–2950 (`fede_buona` / `fede_neutra` / `fede_malvagia`), 2952–2953 (`!visto.sp_conto` / `visto.sp_conto`, con Livia che annuncia di nuovo di aver mandato un ragazzo avanti), 2954 (l’uomo che prova ancora a piegare la carta con la balena) e 2956–2957 (il carrettiere della Parentela Verde);
  - in `pg_campo`: **nessun** blocco ha `!visto.pg_campo`, quindi si ripetono l’arrivo a Velhaven, l’accensione del fuoco, i pensieri sui morti, su Selûne, sugli incarichi di fede, su Urga, sulla voce nel sale, sul pane caduto nella cenere, sulle armi, su Madre Alba, i turni di Renzo/Hilde, la mappa e perfino il lamento per i bambini morti (3008–3011), anche se `peso_colpa` è già stato scelto prima di andare a `ira_appello`.

**pg_voto**, riga 2781

```text
[se pg_compito=firme & ha.pg_passaggio] Ada: «Ecco il foglio dei passaggi. Ho fatto firmare tutti quelli che hanno visto uscire i sette. Conta un po’ se ci sono tutti.»
```

**pg_voto**, riga 2782

```text
[se pg_compito=ricerca] Dino: «Guarda dove hanno cambiato barca. Sono scesi al lavatoio. Se ne cerchi uno, chiedi del secondo battello, quello che non carica la biancheria.»
```

**pg_voto**, riga 2783

```text
[se pg_compito=scorta] Livia: «Per accompagnare Berto fino a casa siamo già in tre. Se vuoi venire anche tu, sulla strada dei carri ti teniamo un posto.»
```

**pg_ritorno**, righe 2948–2950 (`agganci.txt`, riga 371)

```text
[se protagonista=fede_buona] Io (tra sé): «Mando a Tea la notizia che abbiamo fermato lo scarico. Per il viaggio di Lino le raccomando ancora l’acqua della cisterna.»
[se protagonista=fede_neutra] Io (tra sé): «Sulla copia per Calcoporto ho lasciato i numeri dei caschi e cancellato i nomi che ne avevo ricavato. Chiederò alle famiglie un secondo segno.»
[se protagonista=fede_malvagia] Io (tra sé): «Sul foglio per la maestra scrivo dove ho sentito parlare il sale. Se mi chiede di chi fosse la voce, quella parte la tengo per me.»
```

**pg_ritorno**, righe 2952–2954 e 2956–2957 (2956–2957 in `agganci.txt`, riga 274)

```text
[se !visto.sp_conto] Sul carro per Brel le casse del ghiaccio sono foderate di paglia e sepolte nella segatura. Devono resistere per due giorni e mezzo di strada. Sulla tavoletta del carrettiere è segnato il giorno in cui Bice riproverà a tirare su la rete.
[se visto.sp_conto] Livia: «Ho mandato avanti un ragazzo con una coperta e la chiave della capanna, appena fuori Velhaven. Per arrivarci ci vuole più di un giorno. La prima notte ti tocca dormire per strada.»
Seduto sul timone di un carro, un uomo tenta di piegare una carta di Orèvia. Il vento gliela riapre in faccia. Dalla parte rimasta in vista, proprio sopra le montagne di Krathor, c’è il disegno di una balena.
```

```text
[se pietra=crollata] Il carrettiere disegna col dito il giro nuovo sulla carta. «Per noi della Parentela Verde la strada bisogna insegnarla anche allo spirito del sentiero. Se no quello domani mi riporta davanti alla frana.»
[se pietra!=crollata] Il carrettiere stende la carta sul timone. «Noi della Parentela Verde gli facciamo vedere dove andiamo. Speriamo che col vento riesca a leggerla almeno lui.»
```

**pg_campo**, righe 2979–2980 (più i blocchi 2982–3011; 2982–2994 in `agganci.txt`)

```text
Dopo la notte passata lungo la strada, a Velhaven resta ancora qualche ora di luce per trovare la capanna e fare legna. Al tramonto il fuoco è acceso sotto la tettoia di vimini. Nell’unico letto della capanna, al riparo dall’umidità, ci sono le sacche.
Io: «Per stanotte mi tengo la coperta e il posto più vicino al fuoco.»
```

- **Correzione** — Aggiungere `& !visto.pg_voto` alle righe 2781–2783; aggiungere `& !visto.pg_ritorno` (o `[se !visto.pg_ritorno]`) alle righe 2948–2950, 2952–2954 e 2956–2957 (tenendo conto anche di **B02** per 2952 e di **B13** per 2950); in `pg_campo` proteggere i blocchi 2979–3011 con `[se !visto.pg_campo]` (anche negli inserti di `agganci.txt`) e inserire una sola riga breve per il rientro, lasciando intatte tutte le scelte.
- **Frase nuova**

```text
In `pg_voto`: aggiungere `& !visto.pg_voto` alle condizioni delle righe 2781–2783.
In `pg_ritorno`: aggiungere `& !visto.pg_ritorno` (o `[se !visto.pg_ritorno]`) alle righe 2948–2950, 2952–2954 e 2956–2957.
In `pg_campo`:
[se visto.pg_campo] Il fuoco brucia ancora sotto la tettoia di vimini di Velhaven.
(e proteggere con `!visto.pg_campo` le righe 2979–3011, lasciando invariate le scelte).
```

### B04 — `pg_fermo` e `pg_sponda`: la «riga gialla» attribuita ad Ada o data per nota senza averla mai sentita
- **Gravità** — alta
- **Quando** —
  1. `pg_sette` -> uscita a riga 961 o 962 senza fare la domanda facoltativa `-> resta` alla riga 960 -> `pg_paese -> pg_salita -> pg_fermo` (oppure `pg_sponda`).
  2. `pg_domanda -> pg_nomevero` (riga 1546: `! pg_ferro=1`, nessuna menzione di una riga gialla) -> `pg_bivio -> pg_sponda`.
- **Perché** — `pg_sette` imposta `! pg_ferro=1` in modo incondizionato (riga 958), ma Ada parla della «riga gialla» soltanto nella scelta facoltativa alla riga 960. Eppure `pg_fermo` (riga 1152) afferma «Ecco la riga gialla di cui parlava Ada.» Allo stesso modo, in `pg_sponda` (riga 1601) «Ecco la riga gialla.» suona come una conferma di qualcosa di già sentito anche arrivando da `pg_nomevero`, dove non si è mai parlato di alcuna striscia gialla.

**pg_sette**, righe 958–960

```text
! pg_ferro=1
? [colore] «Ti ricordi se obbediva a un ordine?» -> resta
  Ada: «L’uomo che l’accompagnava si è messo di là dalla riga gialla. La cosa di ferro l’ha seguito fin lì. Quando lui ha fatto un altro passo si è fermata.»
```

**pg_fermo**, riga 1152

```text
[se pg_ferro=1] Io: «Ecco la riga gialla di cui parlava Ada. Va dritta al pozzo.»
```

**pg_nomevero**, riga 1546

```text
! pg_ferro=1
```

**pg_sponda**, riga 1601

```text
[se pg_ferro=1] Io: «Ecco la riga gialla. La punta del piede si è fermata proprio sulla vernice.»
```

- **Correzione** — Descrivere la riga gialla senza attribuirla ad Ada in `pg_fermo` e senza presupporre che il protagonista la conosca già in `pg_sponda`; non servono nuove variabili.
- **Frase nuova**

```text
In `pg_fermo` (riga 1152):
[se pg_ferro=1] Una riga di vernice gialla attraversa la soglia e va dritta verso il pozzo.

In `pg_sponda` (riga 1601):
[se pg_ferro=1] A metà della passerella corre una riga di vernice gialla. L’armatura si ferma con la punta del piede proprio sul segno.
```

### B05 — `pg_fermo`: catena e cartello interno mai introdotti
- **Gravità** — media
- **Quando** — Qualsiasi arrivo in `pg_fermo` da `pg_salita` o `pg_vagone`.
- **Perché** — Le righe 1148–1153 descrivono il perno, le scritte a gesso sul muro e (se `pg_ferro=1`) la riga gialla, ma non nominano alcuna catena né alcun cartello sul lato interno. Il cartello di `pg_salita` (riga 1111) è inchiodato al centro della facciata esterna. La scelta alla riga 1155 (`ira_fatto=catena`, ripresa anche in `ira_riparo` riga 3311) parla invece subito di «la catena» e di «il cartello» che cadrà.

**pg_fermo**, riga 1151

```text
Da questo lato della porta il muro è coperto di scritte a gesso. Una freccia verso il basso porta al pozzo di scarico. Una seconda freccia punta in alto, verso una piattaforma per il cambio di turno.
```

**pg_fermo**, riga 1155

```text
? [colpa viaggio lieve] [eco] Prendo la catena anche se il cartello cadrà e chi torna non vedrà il segnale. Potrebbe servirci per la discesa. -> pg_rotaia {pg_corda=1, ira_fatto=catena}
```

- **Correzione** — Aggiungere un breve dettaglio che introduca il cartello appeso alla catena prima delle scelte.
- **Frase nuova**

```text
Accanto alla soglia, una corta catena regge un cartello di legno che indica la via di ritorno verso il paese.
```

### B06 — `pg_riparo`: si nomina «l’ufficio» senza averlo mai sentito
- **Gravità** — media
- **Quando** — `pg_rotaia -> (pg_polvere | pg_impronte | pg_quadrante) -> pg_binari -> pg_allarme -> pg_riparo` (oppure `pg_turnisti -> pg_frenata -> pg_riparo`), saltando sia `pg_risposta` (riga 1228) sia `pg_cappello` (riga 1351).
- **Perché** — In quel percorso `{nome}` non ha ancora incontrato la parola «ufficio»: `pg_polvere` (riga 1289) nomina il «locale delle paghe» e `pg_binari` (riga 1306) mostra «ufficio» solo se `visto.pg_risposta`. Eppure in `pg_riparo` le righe 1391–1392 danno per noto «l’ufficio» e chi ci sta dentro.

**pg_riparo**, riga 1391

```text
Io: «Da questa parte c’è una manovella. Se blocco la grata li tengo lontani, ma per uscire dall’ufficio servirà un’altra strada.»
```

**pg_riparo**, riga 1392

```text
? [eco] Metto un cuneo sotto la grata perché possa passare chi viene dall’ufficio. -> pg_vena {pg_morti=lavoro}
```

- **Correzione** — Distinguere chi conosce già l’ufficio (`visto.pg_risposta`) da chi parla in generale del passaggio verso il fondo della galleria.
- **Frase nuova**

```text
[se visto.pg_risposta] Io: «Da questa parte c’è una manovella. Se blocco la grata li tengo lontani, ma per uscire dall’ufficio servirà un’altra strada.»
[se !visto.pg_risposta] Io: «Da questa parte c’è una manovella. Se blocco la grata li tengo lontani, ma per tornare indietro da questo lato servirà un’altra strada.»
? [eco] [se visto.pg_risposta] Metto un cuneo sotto la grata perché possa passare chi viene dall’ufficio. -> pg_vena {pg_morti=lavoro}
? [eco] [se !visto.pg_risposta] Metto un cuneo sotto la grata perché il passaggio resti aperto anche al ritorno. -> pg_vena {pg_morti=lavoro}
```

### B07 — `pg_cappello`: il casco non viene rimesso in testa dopo `pg_cambio`
- **Gravità** — bassa
- **Quando** — `pg_binari -> pg_cambio -> pg_cappello`, scegliendo poi l’opzione `-> resta` alla riga 1352.
- **Perché** — In `pg_cambio` (riga 1325) lo scheletro «si toglie il casco». In `pg_cappello` la riga 1343 è protetta da `[se !visto.pg_cambio]`, e alla riga 1348 il minatore «raccoglie un piccone e torna al lavoro» senza aver rimesso il casco. La risposta alla scelta 1352 («appoggia il casco sulla testa dalla parte giusta») presuppone invece che l’avesse indossato o almeno ripreso in mano.

**pg_cambio**, riga 1325

```text
Appena il piccone cambia mano, lo scheletro si siede sul bordo del carrello e si toglie il casco. Dal fondo estrae con cura una fetta di pane dura come una tegola, avvolta in un pezzo di tela cerata.
```

**pg_cappello**, riga 1348

```text
Per qualche secondo nella galleria regna il silenzio. Poi dal nero della parete una voce secca chiama il numero ventisei. Il minatore si rimette dritto, raccoglie un piccone e torna al lavoro.
```

**pg_cappello**, righe 1352–1353

```text
? [colore] Giro il casco per nascondere il numero. -> resta
  Il minatore si ferma. Poi appoggia il casco sulla testa dalla parte giusta e torna a scavare. Il nome da solo lo ha fatto voltare. Per congedarlo ci vorrà il foglio intero.
```

- **Correzione** — Aggiungere il gesto di rimettere il casco quando si entra da `pg_cambio`.
- **Frase nuova**

```text
[se visto.pg_cambio] Il minatore si rimette il casco, raccoglie un piccone e torna al lavoro.
[se !visto.pg_cambio] Il minatore si rimette dritto, raccoglie un piccone e torna al lavoro.
```
*(da usare al posto dell’ultima frase della riga 1348)*

### B08 — `pg_scatto`: l’ottava busta con la nota compare dal nulla
- **Gravità** — media
- **Quando** — `pg_tavolo -> pg_scrigno -> pg_scatto`.
- **Perché** — A differenza di `pg_buste` (riga 2020: «Sul fondo c’è una busta vuota con un’annotazione a matita…»), in `pg_scatto` si dice soltanto di rimettere le monete nelle buste (riga 2042). Subito dopo Dino chiede «E questa che cosa sarebbe?» (2043) e Ugo spiega l’ordine del sorvegliante (2044), senza che l’ottava busta o la scritta siano state introdotte.

**pg_scatto**, righe 2042–2044

```text
Ci vuole un’ora per rimetterle nelle buste, seguendo le somme scritte a matita a fianco di ogni nome.
Dino: «Ottanta. E questa che cosa sarebbe?»
Ugo: «È per chi ci tira fuori di qui. Il sorvegliante dice di pagare il soccorso con i nostri arretrati.»
```

- **Correzione** — Introdurre il ritrovamento dell’ottava busta vuota con l’annotazione prima della domanda di Dino.
- **Frase nuova**

```text
Ci vuole un’ora per rimetterle nelle buste, seguendo le somme scritte a matita a fianco di ogni nome. Sul fondo della cassaforte rimane una busta vuota con una riga scritta a matita.
```

### B09 — `pg_esca` e `pg_pozzo`: stato dell’armatura incongruente fra `pg_bacino`, `pg_esca` e `pg_pozzo`
- **Gravità** — media
- **Quando** —
  1. `pg_bivio -> pg_sponda -> pg_bacino` (ginocchio incastrato, `pg_guardia=esca`) -> `pg_uscio -> pg_filo -> pg_esca`.
  2. `pg_bivio -> pg_uscio -> pg_filo -> pg_esca` (armatura che cammina avanti e indietro davanti alla riga gialla, `pg_guardia=esca`) -> `pg_dentro -> ... -> pg_salvo -> pg_pozzo`.
- **Perché** — Nel primo percorso l’armatura esce «dall’ombra» in `pg_esca` (riga 1719) benché avesse il ginocchio incastrato fra la paletta e il bacino in `pg_bacino` (riga 1625). Nel secondo percorso `pg_pozzo` (riga 2319) afferma che «è ancora impegnata a liberarsi», condizione vera solo dopo `pg_bacino` e falsa dopo `pg_esca`.

**pg_bacino**, righe 1625–1626

```text
L’armatura è ancora lì. Adesso però ha il ginocchio destro incastrato fra la paletta e il bordo del bacino.
! pg_ferro=1, pg_guardia=esca
```

**pg_esca**, righe 1719–1720

```text
Al secondo strappo, più deciso, dall’ombra emerge un’armatura vuota con la spada in mano. Si dirige verso il magazzino e si ferma di colpo davanti alla striscia di vernice gialla.
Fa un passo a destra, uno a sinistra e riprova da capo. Ha ricevuto un ordine che non può eseguire.
```

**pg_pozzo**, riga 2319

```text
[se pg_guardia=esca] L’armatura è ancora impegnata a liberarsi. Per il momento la strada fino alla riga gialla è sgombra.
```

- **Correzione** — Differenziare con `visto.pg_bacino` / `visto.pg_esca` senza nuove variabili.
- **Frase nuova**

```text
In `pg_esca` (al posto della riga 1719):
[se !visto.pg_bacino] Al secondo strappo, più deciso, dall’ombra emerge un’armatura vuota con la spada in mano. Si dirige verso il magazzino e si ferma di colpo davanti alla striscia di vernice gialla.
[se visto.pg_bacino] Al secondo strappo, più deciso, dalla passerella arriva uno schianto di ferro: l’armatura strappa il ginocchio dal bordo del bacino, si dirige verso il magazzino e si ferma di colpo davanti alla striscia di vernice gialla.

In `pg_pozzo` (al posto della riga 2319):
[se pg_guardia=esca & !visto.pg_esca] L’armatura è ancora impegnata a liberarsi. Per il momento la strada fino alla riga gialla è sgombra.
[se pg_guardia=esca & visto.pg_esca] L’armatura va ancora avanti e indietro lungo la riga gialla, voltata verso il magazzino. Per il momento la strada fino alla ruota è sgombra.
```

### B10 — `pg_crollo` e `pg_buio`: si perde «tutto l’olio» anche con `pg_olio=0`
- **Gravità** — media
- **Quando** — Dopo `pg_dentro` (`pg_olio=2`, riga 1753), subendo due cali d’olio fra `pg_scatto` (2045), `pg_deviato` (2240), `pg_cengia` (2278) e `pg_straccio` (2517), senza passare da `pg_rinuncia` (che ricarica a `2`, riga 2538), poi `pg_travi -> pg_crollo -> pg_buio`.
- **Perché** — Arrivando a `pg_crollo` con `pg_olio=0`, la scelta alla riga 2667 parla dell’olio «che mi resta» e in `pg_buio` (riga 2678) il protagonista dice di avere «tutto l’olio addosso», benché la lanterna fosse già vuota.

**pg_crollo**, riga 2667

```text
? [colore] Sfilo la cinghia dalla sacca e la aggancio a una sporgenza. Perderò tutto l’olio che mi resta. -> pg_buio
```

**pg_buio**, riga 2678

```text
Io: «La lampada! Dev’essersi aperto lo sportello. Ho tutto l’olio addosso.»
```

- **Correzione** — Separare i casi `pg_olio>0` e `pg_olio=0` in `pg_crollo` e `pg_buio`.
- **Frase nuova**

```text
In `pg_crollo` (al posto della riga 2667):
? [colore] [se pg_olio>0] Sfilo la cinghia dalla sacca e la aggancio a una sporgenza. Perderò tutto l’olio che mi resta. -> pg_buio
? [colore] [se pg_olio=0] Sfilo la cinghia dalla sacca e la aggancio a una sporgenza, anche se rischia di cadermi la lanterna. -> pg_buio

In `pg_buio` (al posto della riga 2678):
[se pg_olio>0] Io: «La lampada! Dev’essersi aperto lo sportello. Ho tutto l’olio addosso.»
[se pg_olio=0] Io: «La lampada! S’è spenta del tutto, e con lo sportello aperto.»
```

*(Nota tecnica: verificare che `! pg_olio=0` in `pg_buio`, riga 2688, non annulli il controllo su `pg_olio>0`; poiché `!` scatta prima del testo, spostare `! pg_olio=0` sulle scelte 2689–2690 oppure usare un flag d’ingresso come `pg_olio_finito` in `pg_dentro`.)*

### B11 — `pg_rinuncia`: Livia dice che all’ospizio «son già finiti i letti» anche con `soldi=reparto`
- **Gravità** — media
- **Quando** — `soldi=reparto` (oppure `soldi=meta`) e ingresso in `pg_rinuncia`.
- **Perché** — Alla riga 2534 (`soldi=argano`) Livia mostra di conoscere lo stato dell’ospizio di Brel. Con `soldi=reparto` sono stati aperti venti letti nuovi (C2 `sp_colazione` righe 807–808; C3 `pg_modello` riga 2338), e con `soldi=meta` dieci. La riga 2535 (`[se soldi!=argano]`) fa invece dire sempre che i letti «son già finiti».

**pg_rinuncia**, riga 2535

```text
[se soldi!=argano] Livia: «E quando quest’acqua arriva a Brel e la gente la beve, dove li mettono gli altri malati? All’ospizio son già finiti i letti.»
```

- **Correzione** — Distinguere `soldi=reparto` e `soldi=meta` dal caso senza nuovi letti.
- **Frase nuova**

```text
[se soldi=reparto] Livia: «E quando quest’acqua arriva a Brel e la gente la beve, finirà per riempire anche il reparto nuovo dell’ospizio.»
[se soldi=meta] Livia: «E quando quest’acqua arriva a Brel e la gente la beve, dove li mettono gli altri malati? Non basteranno nemmeno i dieci letti nuovi.»
[se soldi!=argano & soldi!=reparto & soldi!=meta] Livia: «E quando quest’acqua arriva a Brel e la gente la beve, dove li mettono gli altri malati? All’ospizio son già finiti i letti.»
```

### B12 — `pg_destinazione`: Dino nomina «l’anticipo di Darun» e «Ghurla» senza che siano mai stati introdotti
- **Gravità** — media
- **Quando** — Si saltano le scene facoltative `pg_dino` (da `pg_tavolo`, riga 1807) e `pg_elenco` (da `pg_firme`, riga 2079), arrivando a `pg_destinazione`; oppure si vede `pg_elenco` ma non `pg_dino`.
- **Perché** — Senza `pg_dino` (righe 1894–1895) il giocatore non ha mai sentito parlare dell’anticipo né del nome `Ghurla`; se salta anche `pg_elenco` (riga 2096), non conosce neppure `Darun Tanesh`. La battuta alla riga 2924 parla di entrambi come se fossero già noti.

**pg_destinazione**, riga 2924

```text
Dino: «Io la manderei a Urga Tanesh, a Krathor. L’anticipo di Darun spetta a sua sorella Ghurla, ma quando c’è da decidere per tutta la famiglia è Urga che parla a nome loro.»
```

- **Correzione** — Aggiungere una breve variante per `!visto.pg_dino` che presenti chi è Darun e perché la copia riguarda la famiglia Tanesh.
- **Frase nuova**

```text
[se visto.pg_dino] Dino: «Io la manderei a Urga Tanesh, a Krathor. L’anticipo di Darun spetta a sua sorella Ghurla, ma quando c’è da decidere per tutta la famiglia è Urga che parla a nome loro.»
[se !visto.pg_dino] Dino: «Io la manderei a Urga Tanesh, a Krathor. Fra i minatori morti laggiù c’era suo parente Darun: quando c’è da decidere per tutta la famiglia è Urga che parla a nome loro.»
```

### B13 — `pg_ritorno`: `fede_malvagia` dice di aver «sentito parlare il sale» anche dopo `pg_distante`
- **Gravità** — media
- **Quando** — `protagonista=fede_malvagia`, percorso `pg_vena -> pg_distante -> pg_bivio` (scelta 1460 o 1462, senza passare da `pg_domanda`).
- **Perché** — In `pg_distante` (righe 1450–1463) la figura dietro il sale non pronuncia alcuna parola: non compare mai una battuta di `Voce`. Eppure in `pg_ritorno` (riga 2950, inserto `agganci.txt`, riga 371) il protagonista dichiara di aver «sentito parlare il sale» e si chiede di chi fosse «la voce».

**pg_ritorno**, riga 2950

```text
[se protagonista=fede_malvagia] Io (tra sé): «Sul foglio per la maestra scrivo dove ho sentito parlare il sale. Se mi chiede di chi fosse la voce, quella parte la tengo per me.»
```

- **Correzione** — Separare i percorsi in cui la voce ha parlato (`pg_palmo`, `pg_peso`, `pg_domanda`) dal caso in cui si è vista solo la sagoma muta in `pg_distante`. (In `agganci.txt`, riga 371; coordinare con `& !visto.pg_ritorno` di **B03**.)
- **Frase nuova**

```text
[se protagonista=fede_malvagia & !visto.pg_ritorno & (visto.pg_palmo | visto.pg_peso | visto.pg_domanda)] Io (tra sé): «Sul foglio per la maestra scrivo dove ho sentito parlare il sale. Se mi chiede di chi fosse la voce, quella parte la tengo per me.»
[se protagonista=fede_malvagia & !visto.pg_ritorno & !visto.pg_palmo & !visto.pg_peso & !visto.pg_domanda] Io (tra sé): «Sul foglio per la maestra scrivo di quella figura dietro il sale. Che mi abbia copiato il passo, quella parte la tengo per me.»
```

### B14 — `pg_campo` e `ira_appello`: «carri» e «capo dei carri» inesistenti a Velhaven
- **Gravità** — media
- **Quando** — Personaggio devoto con `fede=ammonito`, `disgrazia` o `rinuncia` arrivato in `pg_campo` (Velhaven).
- **Perché** — La scena `pg_campo` (riga 2979) colloca il gruppo alla capanna fuori Velhaven, dopo una notte per strada, senza alcun carro (i carri sono rimasti a Pietragrigia in `pg_ritorno`). La scelta 3047 (`agganci.txt`, riga 409) parla invece di «congedare i carri», e `ira_appello` riga 3207 (`agganci.txt`, riga 412) fa comparire sotto la tettoia «il capo dei carri» con «Gli altri ci aspettano qui.»

**pg_campo**, riga 3047

```text
? [svolta] [se devoto & (fede=ammonito | fede=disgrazia | fede=rinuncia)] Prima di congedare i carri chiedo di finire qui il mio servizio. Ho ancora tutta la notte. -> ira_appello {ira_dove=pg_campo}
```

**ira_appello**, riga 3207

```text
[se ira_dove=pg_campo] Sotto la tettoia di Velhaven il capo dei carri apre la cassetta degli incarichi. «C’è tempo fino al cambio. Se dobbiamo tornare indietro ti accompagno io. Gli altri ci aspettano qui.»
```

- **Correzione** — Evitare il riferimento a carri da congedare in `pg_campo` oppure chiarire che si va incontro al carro dei cambi sulla strada di Velhaven.
- **Frase nuova**

```text
In `pg_campo` (riga 3047):
? [svolta] [se devoto & (fede=ammonito | fede=disgrazia | fede=rinuncia)] Prima di dormire raggiungo il carro dei cambi fermo sulla strada di Velhaven. Voglio finire qui il mio servizio. -> ira_appello {ira_dove=pg_campo}

In `ira_appello` (riga 3207):
[se ira_dove=pg_campo] Vicino alla tettoia di Velhaven il capo del carro dei cambi apre la cassetta degli incarichi. «C’è tempo fino al cambio. Se dobbiamo tornare indietro ti accompagno io. Gli altri ti aspettano al fuoco.»
```

### B15 — `pg_campo` e `pg_buio`: l’etichetta parlante `Voce:` è definita come «Una voce nella vena»
- **Gravità** — media
- **Quando** —
  1. `pg_campo`, `protagonista=pizzik` con almeno un compagno presente, scegliendo la partita a carte (riga 3038).
  2. `pg_buio`, qualsiasi ingresso (riga 2681).
- **Perché** — In `00-bibbia.txt` (riga 639) e nel compilato `capitolo1.json` (`parlanti.Voce`), il parlante `Voce` ha come descrizione **«Una voce nella vena»**. In `pg_campo` riga 3039 una battuta ironica al fuoco di Velhaven appare così pronunciata dalla voce della vena di sale; in `pg_buio` riga 2681 il «No!» indignato di Nella dal camino porta la stessa etichetta della vena (e in `pg_crepa` riga 2454 la porta la figurina di sale dentro l’armatura).

**00-bibbia.txt**, riga 639

```text
parlante Voce: Una voce nella vena
```

**pg_buio**, riga 2681

```text
Voce: «No!»
```

**pg_campo**, riga 3039

```text
  Voce: «E quelle nella manica?»
```

- **Correzione** — Non usare `Voce:` fuori dalla vena di sale: in `pg_campo` e in `pg_buio` rendere la battuta anonima come avviene già in `pg_stalla` e `fe_letto` (oppure creare un parlante distinto in bibbia, ad esempio `Dall’alto` / `Qualcuno`, senza etichettare il personaggio come «Una voce nella vena»).
- **Frase nuova**

```text
In `pg_buio` (riga 2681):
«No!»

In `pg_campo` (riga 3039):
  «E quelle nella manica?»
```

### B16 — `pg_rincorsa`/`pg_ripresa` e `pg_ponte`/`pg_ritirata`: transizioni vuote dopo la battaglia
- **Gravità** — media · **DA VERIFICARE** in gioco
- **Quando** —
  1. `pg_stridio` -> scelta 2603 -> `pg_rincorsa` (`@battaglia binari`), esito `vinta`, `persa`, `fuga` o `sbarra` -> `pg_ripresa` -> `pg_chiuso`.
  2. `pg_lama` -> scelta 2441 -> `pg_ponte` (`@battaglia pozzo`), esito `persa` o `fuga` con `ritirata=1` -> `pg_ritirata` -> `pg_travi`.
- **Perché** — Sia `pg_ripresa` (3120–3122) sia `pg_ritirata` (3139–3141) sono nodi privi di testo (`blocchi: []`). In `pg_rincorsa` perfino una **vittoria** imposta `! pg_morti=allarme, pg_via=camino` e catapulta direttamente il giocatore in cima al camino in `pg_chiuso` senza spiegare come mai i minatori siano ancora attivi o come si sia raggiunta l’uscita. In `pg_ponte` (con `ritirata=1`), sconfitta o fuga portano di colpo sotto le travi in `pg_travi` senza raccontare il ripiegamento. Da verificare in gioco se la schermata di fine battaglia mostra già una riga propria di chiusura.

**pg_rincorsa**, riga 3112

```text
@battaglia binari -> vinta: pg_ripresa | persa: pg_ripresa | fuga: pg_ripresa | sbarra: pg_ripresa | appello: pg_richiamo
```

**pg_ripresa**, righe 3120–3122

```text
== pg_ripresa | luogo: rotaie | titolo: Il richiamo della ruota
! pg_morti=allarme, pg_via=camino
-> pg_chiuso
```

**pg_ritirata**, righe 3139–3141

```text
== pg_ritirata | luogo: paratoia | titolo: Una spada molto lunga
[se ritirata] -> pg_travi
-> pg_rinuncia
```

- **Correzione** — Se l’interfaccia di battaglia non mostra già un testo di raccordo, inserire una riga breve in `pg_ripresa` (che motivi la fuga su per il camino) e in `pg_ritirata` per il caso `ritirata=1`.
- **Frase nuova**

```text
In `pg_ripresa`:
Dopo lo scontro i picconi tornano a muoversi nell’ombra. {nome} si sgancia verso il camino di ventilazione e comincia a risalire.

In `pg_ritirata`:
[se ritirata] Il gruppo si stacca dalla passerella e raggiunge i sostegni sotto il ponte.
```

### B17 — `ira_riparo`: addebito monete e cambio stato prima della scelta di conferma
- **Gravità** — alta · **DA VERIFICARE** in gioco *(residuo della vecchia B28)*
- **Quando** — `ira_riparo` con `ira_passo=0` e `ira_fatto=paghe` (`paghe=tenute`) oppure `ira_fatto=bronzi` (`moneta_chi=vendute` o `io`).
- **Perché** — Controllando le uscite di `ira_riparo`, quando `ira_passo=0` non c’è alcun ritorno a `ira_appello` (la scelta 3325 richiede `ira_passo>=2 | (ira_passo=1 & fede!=ammonito)`): in gioco normale il giocatore deve quindi premere la scelta 3315 (`-> ira_riparo {ira_passo=1}`). Restano però da verificare due rischi reali dovuti al fatto che `! monete-80` / `! monete=0` / `! paghe=rese` (righe 3269–3271) e `! monete-30` / `! monete=0` / `! moneta_chi=morti` (righe 3276–3278) scattano all’ingresso (`partita.rs`, r. 747):
  1. l’interfaccia può mostrare la borsa già svuotata e lo stato di riparazione già concluso prima che il giocatore confermi alla riga 3315;
  2. una chiusura o un salvataggio in quel momento lascia lo stato mutato (`paghe=rese` o `moneta_chi=morti`) senza la ricevuta firmata (`ira_passo=1`).

**ira_riparo**, righe 3269–3271

```text
[se ira_passo=0 & ira_fatto=paghe & paghe=tenute & monete<80] ! monete=0
[se ira_passo=0 & ira_fatto=paghe & paghe=tenute & monete>=80] ! monete-80
[se ira_passo=0 & ira_fatto=paghe & paghe=tenute] ! paghe=rese
```

**ira_riparo**, righe 3276–3278

```text
[se ira_passo=0 & ira_fatto=bronzi & moneta_chi=vendute & monete<30] ! monete=0
[se ira_passo=0 & ira_fatto=bronzi & moneta_chi=vendute & monete>=30] ! monete-30
[se ira_passo=0 & ira_fatto=bronzi & (moneta_chi=vendute | moneta_chi=io)] ! moneta_chi=morti
```

**ira_riparo**, riga 3315

```text
? [eco] [se ira_passo=0] Rendo il maltolto e lavoro fino al saldo. Chiedo a chi ha subito il torto di firmare soltanto a lavoro finito. -> ira_riparo {ira_passo=1}
```

- **Correzione** — Verificare in gioco la visualizzazione della borsa e del salvataggio su `ira_riparo`; se confermato, spostare l’addebito e il cambio di `paghe=rese` / `moneta_chi=morti` negli effetti della scelta 3315 (con un flag che eviti doppi addebiti). Coordinare la formulazione della riga 3313 con **A05**. Vale per il blocco condiviso di `agganci.txt` (C1, C2, C3).
- **Frase nuova**

```text
Nessuna nuova battuta oltre alla modifica già proposta in A05: spostare gli effetti delle righe 3269–3271 e 3276–3278 nella scelta 3315 (protetti dalla condizione su `ira_passo=0`).
```

---

Verifica consigliata dopo l’applicazione: ricompilare `avventura/capitolo1.json` e controllare in partita `pg_filo` con `pg_ferro=0` e `pg_ferro=1`; il rientro da `ira_appello` in `pg_voto`, `pg_ritorno` e `pg_campo`; Pietragrigia raggiunta da `sp_strada` senza Sottoporto fino a `pg_ritorno`; `pg_fermo` e `pg_sponda` dopo `pg_sette` senza scelta facoltativa e dopo `pg_nomevero`; `pg_scatto`; la catena `pg_bacino -> pg_esca -> pg_pozzo`; `pg_crollo -> pg_buio` con `pg_olio=0`; la voce `Voce:` in `pg_campo` e `pg_buio`; le uscite di battaglia `pg_ripresa` e `pg_ritirata`; `ira_riparo` prima della conferma 3315.
