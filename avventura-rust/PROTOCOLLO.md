# Protocollo del server di gioco

`merenvale [cartella dell'avventura]` ascolta su `http://127.0.0.1:8192`. Senza argomento usa `avventura/` accanto a questa cartella, da qualunque posto lo si avvii.

| Variabile | Che cosa cambia |
|---|---|
| `MERENVALE_PORTA` | la porta |
| `MERENVALE_SALVATAGGI` | la cartella dei salvataggi (di solito `avventura-rust/salvataggi`) |
| `MERENVALE_STUDIO` | la porta dello studio in Python (8190) |
| `MERENVALE_ATTESA_MS` | ogni quanto si avvisa che una richiesta è ancora in corso (3000) |
| `MERENVALE_VOCI` | l'attrezzo che fa le voci in partita (di solito `progetto/attrezzi/voci-partita.mjs`); `no` per farne a meno, come nelle prove |
| `MERENVALE_FRETTA` | solo per le prove: i salvataggi non aspettano la conferma del disco e non si rileggono |
| `MERENVALE_INIZIO` | solo per le prove: `normale` o `segreto` forza il tiro dell'inizio di chi si scrive il passato |

Se la porta o la cartella dei salvataggi è già di un altro server, esce con codice 1 e lo scrive su stderr.

- `GET /salute` risponde `{"ok": true, "gioco": "merenvale"}`.
- `GET /avventura/…` serve i file della cartella (con la barra in fondo, l’`index.html` di quella cartella: `/avventura/guida/`), mai i salvataggi né ciò che racconterebbe la storia in anticipo: `capitolo1.json`, `storia/`, `prove/` e gli `*.mjs` rispondono 404. `voci-partita/indice.json`, che cresce mentre si gioca, c'è sempre: vuoto (`{}`) finché non si è fatta nessuna voce.
- `/gioco` è la WebSocket.
- Passano allo studio, così come sono: `GET /file/…`, `GET /api/stato`, `GET` e `POST /api/avventura/visione` e `/api/avventura/ritratto`, `GET /api/avventura/ritratti`. Le `POST` vogliono `X-Studio: 1`. A studio spento rispondono 502 e il gioco va avanti con le immagini di riserva.
- `Host` deve essere `127.0.0.1` o `localhost` con la porta del server; `Origin`, se c'è, lo stesso con `http://` davanti. Altrimenti 403.

## Messaggi

Richiesta: `{"id": 1, "op": "…", …}`. `id` è un numero o un testo e torna uguale nella risposta.

- Riuscita: `{"id": 1, "ok": true, …}`
- Rifiutata: `{"id": 1, "errore": "testo da mostrare", "codice": 400}`
- Ancora in corso: `{"id": 1, "attesa": true}`. Può arrivare più volte; la risposta vera arriva dopo.

Un messaggio illeggibile o senza `id` riceve `"id": null`. Oltre 1 MB la finestra viene chiusa. Le richieste di una finestra si servono in ordine. Chiudere la WebSocket non chiude la partita.

| Codice | Significato | Che cosa fare |
|---|---|---|
| 400 | richiesta o mossa rifiutata, non è cambiato niente | mostrare `errore` |
| 403 | la partita è di un altro dispositivo | mostrare `errore` |
| 404 | la partita non è aperta nel server | `carica` |
| 409 | la versione non è quella di adesso | `stato`; se risponde 404, `carica` |
| 500 | errore del server o del disco | `stato`; se risponde 404, `carica` |
| 503 | in «Senza ritorno» una mossa aspetta di essere salvata | `riprova` |

## Versione

Ogni risposta su una partita porta `versione`. Il numero cresce sempre, anche dopo un riavvio, ma non di uno in uno. Se la partita è aperta, chi la cambia deve mandare l'ultima ricevuta: `mossa`, `agisci`, `automatico`, `riprova`, `salva`, `carica`, `chiudi`, `elimina`. Se è vecchia o manca la risposta è 409. Per `carica` ed `elimina` di una partita chiusa non serve.

## Recupero

Quando la WebSocket cade, una risposta non arriva o `versione_base` non è la versione della copia che si ha:

1. riaprire `/gioco`;
2. `stato`. Risponde con la partita intera, compresa la mossa di cui si è persa la risposta, se era arrivata;
3. se risponde 404 il server è ripartito o l'ha chiusa: `carica` dal posto `auto`. In modo normale si perdono i passi fatti dopo l'ultimo `salva`;
4. se risponde 503 c'è una mossa in sospeso: `riprova` con la versione che si aveva prima di quella mossa, finché riesce.

Una mossa di cui non si conosce l'esito non si rimanda prima di aver guardato `stato`.

## Dispositivi

Ogni richiesta porta `dispositivo`: da 8 a 64 lettere e cifre che la pagina sceglie a caso la prima volta e tiene nel browser. Per una finestra aperta sul computer del server vale sempre `pc`, qualunque cosa dica. La partita è del dispositivo che la crea: `elenco` dà solo le sue, e le altre operazioni su quelle altrui rispondono 403. Le partite salvate prima dei dispositivi non sono di nessuno: le vedono tutti, e diventano di chi per primo le apre e salva.

## Partite

`partita` è l'id: lettere e cifre, al massimo 64; maiuscole e minuscole sono la stessa cosa. `storia` manca per la storia vera, oppure è il nome di un file in `prove/` senza `.json`. Le partite delle storie di prova stanno in una cartella loro: per `elenco`, `carica` ed `elimina` va ripetuta la stessa `storia`.

| op | Campi | Risposta |
|---|---|---|
| `storia` | `storia?` | `versione_storia`, `scene` (i luoghi esplorabili), `regia` (i ritocchi ai disegni), `luoghi`, `oggetti`, `difficolta` (i livelli, dal più facile: `{id, nome, testo}`), `difficolta_predefinita` |
| `elenco` | `storia?` | `partite`, la più recente per prima |
| `leggi` | `partita`, `posto?` (`auto`), `storia?` | per la guida, solo dal disco: `protagonista`, `nome`, `classe`, `variabili`, `percorso` (le scene viste, in ordine; l’ultima è quella di adesso), `scelte` (per scena, gli indici delle opzioni già usate). Non apre la partita, non cambia versione e non scrive; se è aperta, i passi non salvati restano dove sono e non si vedono |
| `nuova` | `partita`, `protagonista`, `modo`, `difficolta?`, `seme`, `proprio?`, `storia?` | partita intera |
| `carica` | `partita`, `posto?` (`auto`), `storia?`, `versione` se è aperta | partita intera, più `avviso` se la storia è cambiata |
| `stato` | `partita` | partita intera, com'è in memoria |
| `mossa` | `partita`, `versione`, `mossa` | esito di una mossa |
| `agisci` | `partita`, `versione`, `az` | come `mossa` con `{"t": "battaglia", "az": az}` |
| `automatico` | `partita`, `versione`, `blocco?` (`true`) | come `mossa` con `{"t": "automatico", "blocco": …}` |
| `riprova` | `partita`, `versione` di prima della mossa in sospeso | l'esito di quella mossa |
| `anteprima` | vedi sotto | |
| `salva` | `partita`, `versione`, `posto?` (`auto`, un numero da 1 in su, o `nuovo`: il primo numero dopo quelli usati) | `versione`, `posto` |
| `chiudi` | `partita`, `versione` | toglie la partita dalla memoria |
| `elimina` | `partita`, `posto?`, `storia?`, `versione` se è aperta | `tutta`: vero se non ne resta niente |

Partita intera: `versione`, `salvata`, `stato` (lo stesso JSON di `motore.js`), `vista`, `scena`, `mappa` (`{id, titolo, stile}` o `null`). `scena` sono i blocchi del nodo mentre si legge una risposta, altrimenti `null`.

Una partita dell'elenco: `id`, `protagonista`, `proprio`, `nome`, `ritratto`, `modo`, `difficolta`, `creata`, `finita`, `posti` (`{posto, quando, titolo, luogo}`, tempi in secondi).

`nuova` e `palestra` rifiutano un id già aperto o già sul disco. Restano aperte al massimo 32 partite: oltre si chiude da sola quella ferma da più tempo fra le salvate; se nessuna lo è, la richiesta è rifiutata senza scrivere niente.

## Salvataggi

- **Senza ritorno.** Il server salva da solo in `auto` prima di rispondere. Se il disco non risponde arriva 503, senza dire com'è andata la mossa; ogni altra richiesta su quella partita ritenta e, finché non riesce, riceve 503. `carica` su una partita aperta ridà quella in memoria.
- **Normale.** Si salva solo con `salva`. `carica` e `chiudi` buttano i passi non salvati.

Un posto sono due file uguali, `<posto>.a` e `<posto>.b`: nella prima riga lo sha256 di ciò che segue, poi il JSON `{n, quando, creata, titolo, luogo, stato, campagna?}`. Si scrive e si manda sul disco prima la copia più vecchia, poi l'altra; il salvataggio è confermato quando lo sono entrambe. In lettura vale la copia intera e utilizzabile con `n` più alto. `campagna` manca per la storia vera.

```
salvataggi/server.blocco                  tenuto bloccato dal server acceso
salvataggi/partite/<partita>/auto.a …
salvataggi/prove/<storia>/<partita>/…
```

## Esito di una mossa

Se continua la stessa battaglia:

- `versione`, `eventi`
- `differenze`, da applicare alla battaglia che la pagina ha già
- `turno`: `{id, esito, turno, automatico}`
- `partita`: `passi`, `finita`, `morte`, `guida`, `guidaPerId`, `difficolta`, `tutorial`, `visioni`

Altrimenti la partita intera, più `eventi`: sostituisce tutto quello che la pagina ha.

### Differenze

| Campo | Contenuto |
|---|---|
| `versione_base` | la versione a cui vanno applicate: se la copia ne ha un'altra, buttarle e chiedere `stato` |
| `unita` | unità cambiate: `id` e i soli campi mobili |
| `nuove` | unità intere, da aggiungere in fondo |
| `ora` | `{"x,y": luce}` per le caselle cambiate; `0` vuol dire che non si vede più |
| `visti` | caselle viste per la prima volta |
| `registro` | `piu`: righe da aggiungere; `lunghezza`: quante tenerne, le ultime |
| `campi` | campi della battaglia cambiati, col valore intero |
| `tolti` | campi della battaglia da cancellare |

`nuove`, `registro` e `tolti` mancano quando non servono. Un campo mobile che manca in un'unità cambiata va cancellato.

```js
const MOBILI = ['x', 'y', 'pf', 'ca', 'cond', 'az', 'reaz', 'ini', 'spareggio', 'morte', 'auto', 'sveglio', 'stabile', 'morto', 'via', 'ferita', 'salva', 'punisci', 'caduto', 'slot', 'ris', 'temp', 'spente'];
function applica(b, d) {
  const per = new Map(b.unita.map((u) => [u.id, u]));
  for (const n of d.unita) { const u = per.get(n.id); for (const k of MOBILI) delete u[k]; Object.assign(u, n); }
  b.unita.push(...(d.nuove || []));
  for (const [k, l] of Object.entries(d.ora)) if (l) b.ora[k] = l; else delete b.ora[k];
  for (const k of d.visti) b.visti[k] = 1;
  if (d.registro) { b.log.push(...d.registro.piu); b.log = b.log.slice(b.log.length - d.registro.lunghezza); }
  for (const k of d.tolti || []) delete b[k];
  Object.assign(b, d.campi);
}
```

`ev` non è nelle differenze: gli eventi della mossa sono in `eventi`.

## Anteprima

`{"op": "anteprima", "partita", "unita"?, …}`. Senza `unita` vale chi è di turno, o chi esplora. Si chiedono una o più parti; tornano insieme a `versione` e `unita`.

| Si chiede | Torna |
|---|---|
| `movimento: true` | `movimento`: `movimento` (quanto ne resta, `null` in esplorazione); `caselle`: `[x, y, costo, indice della casella precedente (-1 se non c'è o non si è mai vista), 1 se occupata da un amico]`; `opportunita`: `[indice della casella, [chi colpisce lungo la strada]]`; `alzarsi`: movimento che se ne va prima per rialzarsi; `scivola`: indici delle caselle unte dove si può cadere; `attraverso` (solo negli scontri): `[indice della casella, [di chi si attraversa la casella lungo la strada]]`, e ognuna costa il doppio |
| `percorso: {x, y}` | `percorso`: `via`, `costo`, `opportunita`, `scivola`, `attraverso`; `null` se non ci si arriva |
| `bersagli: [modi]` | `bersagli[modo]`: elenco di `{id, impedimento, probabilita, …}` |
| `area: {magia, x, y, slot?}` | `area`: `impedimento`, `caselle`, `presi` (come i bersagli), `protetti` (quanti compagni si possono risparmiare) |
| `chiuse: true` | `chiuse`: per ogni azione il motivo per cui non si può, o `null`; `magie`: per ogni incantesimo `{quanti, bonus, accesa?, slot?}`, cioè quanti bersagli si possono scegliere, se adesso costa l'azione bonus, per le reazioni se è accesa e, solo se c'è da scegliere, gli slot: `[{liv, quanti}]`; `salva` (solo se ci sono civili): `bonus` o `azione`, quanto costa adesso mettere in salvo qualcuno |
| `colpi: true` | `colpi`: per ogni arma che si può usare adesso, pugno e lanci compresi, `{id, nome, bonus, danno, tipo, in_piu?, …}`: gli stessi `attacchi` della scheda, con effetti, ira e ruggine già contati |
| `salto: true` | `salto`: `adesso` e `rincorsa` (caselle da qui e con la rincorsa), `caselle`: `[{x, y, costo, prove?, opportunita?}]`, con `prove` `[{nome, cd, probabilita}]`; `null` in esplorazione |

Modi: `arma:<id>`, `magia:<id>`, `mani`, `pozione`, `soccorri`, `spingi`, `atterra`, `afferra`, `aiuto`, `sveglia`, `seconda_mano`. Per l'attacco proprio di una creatura: `arma:attacco`; a mani nude `arma:pugno`, col pugnale lanciato `arma:pugnale_lanciato`.

Un bersaglio può avere `bonus`, `contro` (Classe Armatura senza copertura, o difficoltà della salvezza), `copertura`, `salvezza` `vantaggio` (`{v, favore, contro}`) e `inerme` (non può evitare l'incantesimo). `probabilita` è in centesimi: colpire, o che il bersaglio fallisca la salvezza. I nemici che la squadra non vede non compaiono. Per `spingi`, `atterra` e `afferra` ci sono `bonus`, `resiste` (`[nome della prova, bonus]`) e, per `spingi`, `arrivo` (`[x, y]`: dove finisce).

I bersagli di un incantesimo dipendono da `chi`: nemici, amici o solo chi lancia. Per `mano_magica` e `servitore_inosservato` sono cose: `{cosa, impedimento}`.

I dardi si possono dividere: `{"t": "magia", "id": "dardo_incantato", "bersagli": [id, …]}` con un id per dardo, `numero` dell'incantesimo più uno per ogni livello di slot sopra il suo. Con il solo `a` vanno tutti lì. Gli incantesimi che prendono più creature vogliono in `bersagli` un id diverso per ciascuna, fino a `quanti`.

### Lo slot da usare

La mossa `magia`, negli scontri e dalla scheda, accetta `slot`: il livello dello slot da spendere. Senza, vale il più basso che basta. Se manca uno slot di quel livello la mossa è rifiutata. Fuori dagli scontri i livelli fra cui scegliere sono in `magie.pronte[].slot`, e solo se cambia qualcosa.

### Spingere, saltare e le altre

| Azione | Che cosa fa |
|---|---|
| `{"t": "spingi", "a"}`, `{"t": "atterra", "a"}`, `{"t": "afferra", "a"}` | una prova di forza al posto di un attacco |
| `{"t": "lascia", "a"?}` | lascia andare chi si tiene, senza costo |
| `{"t": "libera"}` | anche per uscire da una presa |
| `{"t": "salta", "x", "y"}` | col movimento; la rincorsa sono due caselle a piedi subito prima |
| `{"t": "aiuto", "a"}` | `a` è il nemico: il primo compagno che lo attacca ha vantaggio |
| `{"t": "sveglia", "a"}` | sveglia un compagno accanto |
| `{"t": "preparati", "arma"}` | colpisce per reazione il primo nemico che entra a portata; chiave `preparati:<arma>` |
| `{"t": "seconda_mano", "a"}` | l'altra arma leggera, con l'azione bonus |

Campi facoltativi nuovi: `cond.afferrato` e `cond.distratto` (chi tiene, chi distrae), `cond.preparato` (l'arma), `az.rincorsa` (caselle fatte di fila a piedi), `az.leggera` (l'arma leggera già usata), `az.scarica` (la balestra ha già tirato con questa azione), `ris.ruggine` e `ris.ruggine_<arma>` (quanto la melma ha corroso armatura e armi: la Classe Armatura in vista ne tiene già conto; passa col riposo lungo). Nelle creature: `cieca` (vista cieca, in caselle), `corrode`, `attacco.atterra` (CD di Forza per non cadere). L'evento `muovi` può avere `come`: `salto`, `spinta` o `trascinato`.

### Altre azioni degli incantesimi

| Azione | Che cosa fa |
|---|---|
| `{"t": "magia", "id", "cosa"}` | la mano magica prende o apre una cosa |
| `{"t": "reazione", "id"}` | accende o spegne `scudo` o `intimorire_infernale` (chiave `reazione:<id>`): da accese partono da sole |
| `{"t": "smetti"}` | smette di concentrarsi, senza costo |
| `{"t": "alzati"}` | si rialza con metà del movimento |
| `{"t": "bacca", "a"?}` | mangia una bacca benefica |

La battaglia ha due campi facoltativi: `bacche` e `effetti`, `[{id, di, su, zona?, fine?, turno?, alTermine?, cd?, piu?}]`: chi ha lanciato, chi ha l'effetto addosso, le caselle coperte, il round e il turno in cui finisce. Nelle unità: `temp` (punti ferita temporanei), `spente` (reazioni spente), `cond.prono`.

## Incantesimi fuori dagli scontri

Mosse: `{"t": "magia", "id", "di"?, "a"?, "rituale"?}`, `{"t": "smetti", "id"}`, `{"t": "bacca", "a"?}`. Eventi: `{"t": "incantesimo", "id", "di", "a", "rituale", "n"?}` e `{"t": "bacca", "a"}`.

`vista.magie`, se c'è qualcosa da dire:

- `attive`: `[{id, di, su, fino, conc}]`, con `fino` fra `scena`, `luogo`, `riposo_breve`, `riposo_lungo` e `sempre`
- `pronte`: `[{id, di, su, chiusa, rituale}]`; `su` è l'elenco di chi può riceverlo, o `null` se non si sceglie
- `bacche`
- `ca`: la Classe Armatura di chi l'ha cambiata con un incantesimo

Lo stato salva `incantesimi` e `bacche` solo se ci sono: le partite di prima si leggono come sempre. Le condizioni della storia hanno `attiva.<id>` (è in corso) e `ha.magia_<id>` (il protagonista la sa lanciare).

Una prova superata grazie a Guida ha nell'evento `guida` (il d4) e `guidaDi`; `probabilita` ne tiene già conto.

## Viaggi

La carta si apre nei nodi con `@viaggio`. I dati stanno in `viaggi.json` e `viaggi-casuali.json`, nella cartella dei testi; come si scrivono è detto in testa a `avventura/compila-viaggi.mjs`. Probabilità, fasce e prezzi stanno in `regole/dati/difficolta.json`, sotto `viaggi`. Tutto si decide qui: la pagina manda solo le scelte.

`vista.tipo` è `viaggio` e `vista.viaggio` contiene:

| Campo | Contenuto |
|---|---|
| `fase` | `scelta`: si sceglie una destinazione. `fermo`: si è per strada, dopo un incontro. `dado`: è uscito un incontro e il d100 è già tirato, ma non ancora visto. `campo`: è sera, si sceglie chi mangia e se dormire |
| `giorno`, `minuti`, `giornata` | giorno del calendario, minuti di cammino già fatti in quel giorno, minuti che ci stanno in un giorno |
| `scadenza` | giorno entro cui conviene arrivare, oppure `null`: la pagina avvisa, non impedisce |
| `qui` | `nome` (vuoto per strada) e `punto` |
| `cibo` | `razioni`, `bacche`, `persone`, `prezzo` (costo di 1, 2, 3, 4 e 5 giorni per tutto il gruppo; `null` dove non si compra) |
| `mete` | in `scelta`: `verso`, `nome`, `punto`, `resta` e `strade`, ognuna con `via`, `nome`, `motivo`, `per`, `terreno`, `km`, `minuti`, `arrivo`, `servono` (razioni), `forzata`, `rischio` da 0 a 3 (la pagina lo dice a parole), `punti` |
| `verso`, `indietro` | in `fermo`: ciò che manca all’arrivo e, se si può, al ritorno, con `arrivo` |
| `notte` | il campo è montato |
| `dado` | in `dado`: `n` da 1 a 100, `quando` (l’ora a parole), `notte` |
| `campo` | in `campo`: `trovato` `{n, chi}` (cibo raccolto in marcia), `cibo`, `persone`, `massimo` (livelli di sfinimento a cui si crolla), `muore` (vero se in questa partita chi crolla muore), `dritto` (dove si arriva senza dormire) |

`arrivo` è `{giorno, minuti, notti, locande}`: `locande` sono le notti al coperto, le altre sono all’aperto. `forzata` ha la stessa forma, con `servono`, per chi cammina dieci ore al giorno; è `null` se non fa arrivare in un giorno prima. In `campo.persone` ognuno ha `id`, `nome`, `fame` (giorni di fila senza cibo), `stremo` (livelli di sfinimento), `digiuno` e `meta` (`{cd, riesce}`: la prova che farebbe saltando il pasto o mangiando metà) e `veglia` (livelli che prenderebbe senza dormire). I luoghi con una condizione non ancora vera non compaiono. I punti sono nelle unità di `avventura/viaggio-carta.json`.

- `{"t": "parti", "verso", "via", "forzata"?}`: `via` è quella della strada scelta; per restare dove si è non serve. `forzata: true` è la marcia forzata
- `{"t": "razioni", "n"}`: compra razioni; solo in un paese con `locanda`
- `{"t": "fato"}`: il giocatore ha visto il dado, si apre l’incontro
- `{"t": "campo", "mangia", "dormi", "sicuro"?}`: `mangia` è `"tutti"`, `"meta"` o l’elenco degli id; `dormi: false` tira dritto. Se qualcuno morirebbe, la mossa è rifiutata senza `sicuro: true`
- `{"t": "riprendi"}`: di nuovo in cammino, o di nuovo a dormire se è notte
- `{"t": "rientra"}`: si torna al punto di partenza

Una mossa che fa camminare porta l’evento `{"t": "cammino", "punti", "minuti", "soste", "da", "a", "fine", "notte"}`, con `fine` `arrivo`, `incontro` (uno obbligato), `tiro` (si apre la fase `dado`) o `campo`. Ogni sosta è una notte, `{dopo, paese, giorno}`: si dorme arrivati al punto numero `dopo`, in quel paese o, se è `null`, all’aperto. Durante l’incontro la vista è quella delle scene. Quando la storia arriva a una scena di rientro si torna sulla carta.

**Eventi brevi e testi del campo.** Si leggono con la vista delle scene e poi il viaggio riprende da solo: la risposta a `continua` porta già l’evento `cammino`. In questi casi `vista.strada` è `true`, `vista.titolo` è il nome della strada e `vista.luogo` il suo sfondo, non quello del nodo da cui si è partiti. I testi del campo (cena, mezza razione, digiuno, veglia, riposo) stanno in `campo`, dentro `viaggi-casuali.json`: al massimo uno per notte, mai lo stesso due volte di fila, e senza effetti di gioco. Il tempo perso di notte fa partire più tardi la mattina.

| Evento | Contenuto |
|---|---|
| `razioni` | `n`, `costo`: comprate |
| `pasto` | `mangiano` (quante persone), `meta` (vero se tutti hanno mangiato metà), `digiuni` `[{id, regge, stremo}]`, `razioni` rimaste |
| `veglia` | `stanchi`: chi ha preso sfinimento per la notte senza dormire |
| `marcia` | `ore`, `stanchi`: la marcia forzata, CD 10 più le ore oltre l’ottava |
| `crolla` | `chi`, `morto` |

**Incontri.** Un controllo silenzioso per ogni ora di marcia e di campo. La probabilità è base × strada × difficoltà, al massimo quattro incontri per giornata (due a Racconto), da un’alba all’altra, compresi quelli obbligati. In locanda non capita niente. Minuto e numero di ogni ora vengono dal seme della partita: cambia solo la soglia, quindi ricaricare, tornare indietro, cambiare strada o difficoltà non fa ritirare. Il d100 è salvato prima di mostrarlo. Gli obbligati non lo tirano. Fasce, soglie e probabilità non si mandano mai alla pagina, nemmeno negli eventi.

**Sera.** Si mangia una razione a testa; nei paesi si mangia in locanda. Chi salta il pasto fa un tiro salvezza su Costituzione, CD 10 e +5 per ogni giorno di fila; chi sbaglia prende un livello di sfinimento. Dopo otto ore ci si accampa: la notte è un riposo lungo, e toglie un livello solo a chi ha mangiato. Una notte senza dormire dà un livello sicuro, due dalla seconda di fila. Due incontri nella stessa notte tolgono il riposo lungo ma non sfiniscono. Si dorme in un paese anche passandoci nelle ultime due ore del giorno, e si può tirare lungo di un’ora per arrivarci.

`vista.razioni` sono le razioni del gruppo. `vista.cronaca` è il diario dei viaggi, `[{giorno, strada, quando, frase, fatto}]`; per un evento breve `fatto` è la sua prima frase.

Cominciati i viaggi, anche un riposo lungo della storia (`! riposo lungo`) porta il calendario al giorno dopo.

Lo stato salva `viaggio` solo dopo il primo viaggio; le partite di prima partono con razioni per tre giorni. Alla pagina questo campo non si manda.

## Creazione del personaggio

| op | Campi | Risposta |
|---|---|---|
| `creazione` | | `tabelle` (razze, classi, serie, punti, costo, abilità, magie, armi, `origini` coi background, `poteri` di classi, razze, patroni, draghi e origini), `pronti` |
| `proposta` | `classe` | `scelte` |
| `esamina` | `scelte` | `esame`: `errori`, `abilita`, `trucchetti`, `incantesimi`, `bonus`, `finali`, `background` (i suoi errori), `lingue` già note, `lingueOStrumenti` da scegliere, `inizi` (quelli da offrire), `consigliato` (background), `poteri` a gruppi, `scheda`, `foglio` (come in `poteri`; null senza scheda) |
| `completa` | `scelte` | `scelte` rimesse in regola dopo un cambio di razza, classe, background o caratteristiche |
| `prepara` | `scelte` | niente: intanto si chiede allo studio l'inizio per chi si scrive il passato. La pagina lo manda lasciando il passo del background; il server chiede una cosa per volta, aspetta fino a 90 s e non richiede lo stesso testo |
| `poteri` | `partita` | `poteri`: per ogni id del gruppo i gruppi `classe`, `sottoclasse`, `suppliche`, `razza`, `background` (chi si è creato, e i pronti che ne hanno uno nella scheda; il suo potere è il privilegio, con `id`, `privilegio` — il tipo: `occhio`, `parola` o `mestiere` — e `dove`). `fogli`: per ogni id i numeri della scheda, con le `voci` `{nome, n}` che li compongono: `ca` (e le voci), `iniziativa`, `velocita`, `competenza`, `passiva`, `scuro`, `caratteristiche`, `abilita`, `attacchi`, `per_azione`, `incanti` (`car`, `bonus`, `cd`, `note`; null per chi non ne ha), `slot`, `dadi_vita`, `indossa`, `forma`. Distanze in caselle. Fuori dagli scontri contano gli incantesimi attivi, dentro lo stato dello scontro |

`scelte.bonus` è `{piu2, piu1}`: le due caratteristiche, diverse, che ricevono +2 e +1. Se è `null` valgono i `tipici` della razza, completati con le più utili alla classe. `scelte.magie` tiene insieme trucchetti (esattamente quanti dice `trucchetti`) e incantesimi preparati (al massimo `incantesimi`). Nelle classi, `predefiniti` è la scelta proposta, `priorita[0]` la caratteristica principale e `aiuti` una riga per caratteristica.

`scelte.background` è `{id, lingue, strumento?}`; `scelte.inizio` è uno degli `inizi` di quel background. Con `id: "personalizzato"` porta anche `abilita` (due), `strumenti`, `testo` (il passato, da 40 a 1000 caratteri) e `privilegio?` (l'id di un background che ne ha uno, o di `origini.privilegi_liberi`), e l'inizio non si sceglie.

Le `scelte` si passano a `nuova` in `proprio`; `protagonista` è allora `scelte.inizio`, o null se il background è personalizzato: in quel caso l'inizio lo decide il server (`storia/src/origine.rs`), con la risposta dello studio (`POST /api/avventura/inizio`, al massimo 5 s) o senza. Il tiro resta nel salvataggio e non si manda mai alla pagina.

Con il passato scritto a mano il server chiede allo studio anche di ridire le battute `"adatta": true` della storia (`POST /api/avventura/adatta`, due per volta: `passato`, `genere`, `razza`, `classe`, `nome?`, `battute` `[{id, testo, prima}]`; risposta `battute` `{id: testo}`). Comincia da `esamina`, appena ci sono genere o nome, e continua dopo `nuova` e `carica` senza far aspettare. Ogni battuta si controlla (`storia/src/adatta.rs`); quelle buone stanno nel salvataggio in `adattate` (testo della storia → testo della partita), che alla pagina non si manda. Quelle arrivate tardi non toccano ciò che si è già letto.

Dopo `nuova` e `carica` di un personaggio creato, `merenvale/src/voci.rs` fa registrare le voci che mancano (il nome, le battute adattate) in `avventura/voci-partita/`.

## Allineamento

- Scelta di creazione in più, nel passo «Fede» fra caratteristiche e background: `allineamento`, un id di `tabelle.allineamenti` (`{id, nome, frase}`, nove, nell'ordine della griglia: una riga per buono, neutrale e malvagio, da legale a caotico). Se manca vale `neutrale`. Per paladini e chierici può distare da quello della `divinita` al massimo un passo, su uno solo dei due assi; gli altri scelgono liberamente. Nella scheda resta scritto come `allineamento_iniziale`; `esame.allineamento` è la voce della tabella.
- È solo la partenza: dentro è un punto su due assi, legge/caos e bene/male, da -10 a 10, che parte da 0 o da ±6. Si prende il nome di un lato arrivando a 4 e lo si perde scendendo a 2. Lo spostano le scelte della storia che nel JSON hanno `animo` `{legge?, bene?}` (da -3 a 3; caos e male sotto zero; nei testi si scrive `[animo …]`), una volta sola ciascuna. Il punto è nel salvataggio, in `allineamento` `{legge, bene, id, contate}`, e non si manda alla pagina. Non cambia nessuna regola.
- Ogni personaggio di `vista.gruppo` che ne ha uno porta `allineamento` `{id, nome, frase}`; il protagonista anche `partenza`, fatta allo stesso modo. I compagni hanno il loro, che non cambia.
- Quando il nome cambia: evento `allineamento` `{id, nome}` e una riga nel `diario`, con id `allineamento_<id>`.
- Condizioni della storia: `allineamento=caotico_buono`, `allineamento.legge>=4`, `allineamento.bene<0`.

## Fedi

Regole: `storia/src/fede.rs`. Dati: `storia/dati/fede.json` (precetti e presagio dei culti; precetto e simbolo delle divinità). «Devoto» è chi gioca un paladino o un chierico; «credente» chi ha un dio che non sia Ao.

- **Creazione.** `tabelle.precetti[id]` ha `precetti` (tre frasi: due del culto, una del dio), `simbolo` (una parola) e `indole` (`buona`, `neutra`, `malvagia`), per tutte le divinità tranne Ao. La frase breve è `testo` in `tabelle.doti.divinita[id]`.
- **Inizi.** `esame.inizi` sono gli inizi da offrire adesso. Nelle liste dei background compaiono insieme `sera`, `fede_buona`, `fede_neutra` e `fede_malvagia`: ne vale uno solo, secondo il dio. `sera` è dei fedeli di `sole`; gli altri vanno secondo l'indole; senza fede, o con Ao, `fede_neutra`. Se si manda un altro dei quattro il motore mette quello giusto.
- **Scelte.** `opzioni[i].colpa` `{peso: "lieve" | "grave", testo, poi}` c'è solo per il devoto che quella scelta offende. La colpa vale anche se la prova fallisce, e pesa quando finisce la scena, mai in mezzo a uno scontro. Ogni volta che si ripete conta di nuovo.
- **Stati.** `grazia` → `ammonito` (una colpa lieve) → `disgrazia` (una grave, o una qualsiasi da ammonito). `rinuncia`: ha lasciato il vecchio dio e cerca il nuovo; risponde già ai precetti di quello che ha scelto. In disgrazia una colpa azzera la penitenza, in rinuncia riporta al turno col garante.
- **Poteri spenti.** Ammonito: al paladino Incanalare divinità (prima del 3° livello non perde niente), al chierico uno slot del livello più alto che ha, purché gliene resti almeno uno; `colpa.poi` e `fede.testo` lo dicono secondo la classe. Disgrazia: anche Imposizione delle mani, Punizione divina, incantesimi di dominio o del giuramento, e metà degli slot di ogni livello (resta la metà per eccesso). Rinuncia: restano i trucchetti e gli incantesimi della razza. Salendo di livello i poteri nuovi arrivano spenti. Nella scheda ciò che manca non c'è proprio, quindi battaglie e scene non hanno casi a parte; nel salvataggio sta nella scheda sotto `spento`.
- **`vista.fede`**, solo per i devoti: `stato`, `titolo`, `testo`, `divinita`, `nome`, `frase`, `precetti`, `simbolo` `{parola, stato: "acceso" | "spento"}`, `passi` `[{testo, fatto}]`, `prossimo` e `dove` (null in grazia), `spenti` `[{nome, perche}]`, `riposo_ceduto`, `segno`; in disgrazia `altra_strada`; in rinuncia `nuovo` `{divinita, nome, precetti}`.
- **Poteri.** Il gruppo `divinita` ha anche `precetti`, `simbolo`, `indole`. Un potere spento ha `spento` `{perche, in_parte}`.
- **Eventi.** `fede` `{stato, prima, titolo, testo, simbolo, dio}`: il presagio, la caduta, il ritorno, il voto (`dio` è l'id del nuovo). `riposo_ceduto` `{testo}`: al posto di `riposo`, quando la notte passa ma nessuno recupera. Nel `diario` le righe hanno id `fede_<stato>` e `fede_voto_<dio>`.
- **Condizioni:** `devoto`, `credente`, `culto=legge`, `divinita=pelor` (anche `ao` e `ao_classico`, che per il resto valgono come nessun dio), `pantheon=norrene`, `indole=buona`, `fede=grazia|ammonito|disgrazia|rinuncia` (`no` per chi non è devoto).
- **Testi della storia.** Scelte: `[colpa legge lieve]`, `[colpa dio:hextor grave]`, nel JSON `colpe` `[{culto | dio, peso}]`. Un `{ira_fatto=…}` nella stessa scelta si scrive solo se la colpa vale. Effetti: `! fede grazia`, `! fede ammonito`, `! rinuncia`, `! nuovo dio pelor`. Segnaposto: `{dio}`, `{dio:a}` (anche `di`, `da`, `per`, `davanti a`), `{simbolo}`.
- Le voci ricevono anche `devoto`, `credente`, `culto`, `divinita`, `pantheon`, `indole`, `fede`.
- Lo stato salva `fede` `{stato, attesa?}` solo fuori dalla grazia; `attesa` sono le colpe della scena in corso. Alla pagina non si manda. Le partite di prima cominciano in grazia.

## Sottorazze

- Scelta di creazione in più: `sottorazza`, per tutte le razze tranne il dragonide (che ha `drago`). Se manca, `esamina` risponde «Scegli la sottorazza.»; `completa` mette la prima.
- `tabelle.sottorazze[razza][id]` ha i dati (`vel`, `comp`, `trucchetti`, `stirpe`); `tabelle.poteri.sottorazze[razza][id]` nomi, `testo`, `pelle` e `poteri` con `id`. I dati stanno in `storia/dati/sottorazze.json`, i testi dei tratti in `storia/dati/poteri.json`.
- La scheda porta `sottorazza` e `stirpe`; nelle risorse `ris` ci sono `mano_luce`, `adrenalina`, `sotto` e gli usi degli incantesimi propri. Una prova rifatta con la Fortuna ha nell'evento `fortuna: true`; con l'Ispirazione eroica (`ris.eroica`) ha `eroica`, il numero ritirato. In battaglia si accende e si spegne come una reazione, `ispirazione_eroica`.
- I salvataggi di prima ricevono all'apertura la sottorazza che corrisponde ai tratti che avevano, senza cambiare numeri; gli umani di prima restano senza.

## Warlock e dragonide

- `tabelle.doti`: `patroni`, `draghi`, `suppliche`, `doni`, con nomi e testi; `tabelle.soffi`: i dieci soffi e la `polla` del druido nel formato di `tabelle.magie`.
- Scelte di creazione in più: `patrono` (warlock) e `drago` (dragonide). Se mancano valgono `immondo` e `rosso`; per le altre classi e razze non contano.
- Slot del patto: la scheda porta `patto` (il loro livello) e `ris.patto` (quanti ne restano); `slot` resta `{}`. Tornano con ogni riposo.
- Soffio: `{"t": "magia", "id": "soffio_<drago>", "x", "y"}`; ne resta quanto dice `ris.soffio`. Forma nuova delle aree: `linea`, con `lungo` in caselle; come cubo e cono si sceglie solo la direzione.
- `{"t": "reazione", "id"}` accende e spegne anche `conto_aperto` e `deflagrazione_respingente`; nell'anteprima `magie.<id>.accesa`.
- Le suppliche a volontà mettono l'incantesimo fra le `magie`: nell'anteprima (e in `vista.magie.pronte`) `gratis: true` vuol dire senza slot e solo su di sé.
- Condizione nuova: `cond.debito` `{di, r}`, il conto aperto.
- Livello 2: `vista.livello` porta anche `quante`, `scelte` (le suppliche) e `incantesimi` `{quanti, elenco}`; la mossa è `{"t": "livello", "scelte": [id, id], "incantesimi": [id]}`.
- Palestra a `livello: 5`: le scelte di creazione possono avere `avanza` `{scelte, incantesimi, dono, lama, tomo}`. `dono` è `patto_lama` o `patto_tomo`; ciò che manca si sceglie da solo.
- Storia: condizioni `ha.dote_creditore` e `ha.dote_immondo`, costo `[costa pozzo]` per Voce nel pozzo.

## Barbaro, ranger e stregone

- `tabelle.doti` ha anche `origini`, `stili`, `metamagia` e `sottoclassi`. Scelta di creazione in più: `origine` dello stregone, `draconica` (se manca) o `rintocco`. La scheda porta `sottoclasse`, `stileCombattimento`, `metamagia`.
- Scelta di creazione in più, nel passo «Fede»: `divinita`, un id di `tabelle.doti.divinita`. Chierici e paladini ne hanno sempre una (se manca vale `sole`) e non possono prendere quelle con `senza_poteri`; per le altre classi è facoltativa e assente o null vuol dire nessuna. Ogni voce ha `nome`, `fede` (di che cosa si occupa), `testo`, `gruppo` (un id di `tabelle.doti.pantheon`, l’elenco in ordine dei pantheon con `id` e `nome`), `culto` (uno fra luce, guerra, legge, natura, viaggio, sapere, fortuna, mestieri, morte, tenebra), `allineamento`, `domini`, `arma` e, se il nome è lungo, `breve`: sono informazioni e non cambiano nessuna regola. Per aggiungerne una bastano la voce e i due disegni `<id>.webp` (512×512) e `<id>-medaglia.webp` (256×256) in `img/aspetto/divinita/`. La scheda porta `divinita`, e fra i `poteri` c’è il gruppo `divinita` con `id`, `nome`, `fede`, `testo`, `allineamento`, `domini`, `arma`. Il simbolo sull’abito è solo di chierici e paladini: nell’indirizzo `/aspetto/…` è il campo `divinita_<id>` (chi non ce l’ha vale `sole`). I salvataggi di prima di chierici e paladini ricevono all’apertura `sole`, Hilde `fucina`.
- Risorse nuove in `ris`: `ira`, `stregoneria`, `bronzo`, `rimbombo`; `sfinito: 1` dopo una frenesia dà svantaggio alle prove fino a un riposo lungo.
- Azioni nuove: `{"t": "ira"}` (bonus), `{"t": "irruento"}` (prima del primo attacco), `{"t": "frenesia", "a"}` (bonus; il suo modo nell'anteprima è `frenesia`), `{"t": "fonte", "n"}` crea uno slot di livello `n`, `{"t": "fonte", "slot"}` lo scioglie in punti. In `chiuse` le chiavi della fonte sono `fonte:crea<n>` e `fonte:sciogli<n>`.
- `{"t": "reazione", "id"}` accende e spegne anche `frenesia` (la prossima ira), `risacca`, `voce_bronzo`, `rimbombo`, `rapido`, `potenziato`, `preciso`, `distante`. Le metamagie e `rimbombo` si spengono da sole dopo l'uso; `rimbombo` costa anche l'azione bonus e vale solo per dardi e raggi lanciati con uno slot.
- Condizioni nuove: `cond.ira` (round in cui finisce), `cond.frenesia`, `cond.irruento`, `cond.acceso` (in questo turno ha attaccato o è stato ferito).
- Livello 2 di ranger e stregone: come il warlock, `{"t": "livello", "scelte": [], "incantesimi": []}`. In `vista.livello` ci sono anche `titolo` (di che cosa sono le `scelte`) e `manca` (che cosa dire se non bastano); `quante` può essere 0.
- Palestra a `livello: 5`: `avanza` può avere `sottoclasse`, `scelte` (lo stile), `incantesimi`, `metamagia` (due).

## Bardo, monaco e druido

- `tabelle.doti` ha anche `forme` (le bestie) e le `sottoclassi` nuove: `sapienza` e `richiami`, `mano_aperta` e `fiato`, `terra` e `sorgenti`. `tabelle.soffi` contiene anche `polla`.
- Risorse nuove in `ris`: `ispirazione`, `ki`, `forma`, `naturale`.
- Azioni nuove: `{"t": "ispira", "a"}`, `{"t": "voce_altrove", "a"}`, `{"t": "arti", "a"}`, `{"t": "raffica", "a", "id"?}` (`atterra`, `spinge` o `distoglie`, solo con la Mano Aperta), `{"t": "paziente"}`, `{"t": "passo_vento", "id"}` (`scatto` o `disimpegno`), `{"t": "torna"}`, tutte bonus; `{"t": "forma", "id"}` è un'azione. La polla si lancia come un incantesimo ad area, `{"t": "magia", "id": "polla", "x", "y"}`, con l'azione bonus. In `chiuse` l'`id` segue i due punti: `raffica:atterra`, `forma:lupo`.
- Modi nuovi in `bersagli`: `ispira`, `voce_altrove`, `arti`, `raffica` e `raffica:<id>`.
- `{"t": "reazione", "id"}` accende e spegne anche `ispirazione` (di chi ha ricevuto il dado), `parole_taglienti` e `colpo_stordente`.
- Condizioni nuove: `cond.ispirato` `{di, r}` (`r`: le facce del dado), `cond.confuso`, `cond.stona`, `cond.sviato`, `cond.stordito`, `cond.fiato`, `cond.marziale`, `cond.vento`, `cond.forma`.
- `cond.forma` porta tutto ciò che serve a mostrare la bestia: `id`, `nome`, `img`, `attacco`, `car`, `vel`, `pf`, `pfMax`. Il `pf` dell'unità resta quello della forma vera; `ca` è quella di adesso.
- Una prova riuscita grazie al bardo ha nell'evento `ispirazione` (il d6) e `ispirazioneDi`; `probabilita` ne tiene già conto.
- Livello 2: bardo e druido come il ranger; nelle `scelte` del druido c'è il circolo.
- Palestra a `livello: 5`: `avanza` può avere anche `trucchetto` (Circolo della Terra), `abilita` (i collegi) e `maestria` (due, bardo).

## Capitoli, 3° livello e oggetti da portare

- `vista.capitolo` `{n, titolo}`: c'è solo nella prima scena di un capitolo nuovo.
- Epilogo in mezzo alla storia: `vista.tipo` è `fine` con `continua: true`, `finito` (il numero del capitolo) ed `epilogo` (le tessere). `{"t": "continua"}` passa al capitolo dopo. All'ultimo epilogo `continua` non c'è e lo stato ha `finita`.
- In `elenco` una partita ferma alla fine di un capitolo non risulta `finita` se la storia prosegue. Vale anche per i salvataggi del motore di prima.
- 3° livello: `vista.livello` ha `liv: 3`, `novita` e `gruppi` `[{id, titolo, manca, quanti, voci: [{id, nome, testo, liv?, serve?}], se?: [gruppo, voce]}]`. Un gruppo con `se` vale solo dopo quella scelta. La mossa è `{"t": "livello", "<id del gruppo>": [id, …], …}`; senza gruppi è `{"t": "continua"}`. I compagni crescono da soli.
- Un oggetto da portare ha `porta` `{chi, possono}`: `chi` è null finché sta nella borsa. `{"t": "equipaggia", "oggetto", "chi"}` lo dà a qualcuno o, con `chi: null`, lo rimette via; fuori dagli scontri. L'evento è `equipaggiato` `{id, chi, nome}`.
- Nella `prova` di un'opzione: `salvezza: true` per un tiro salvezza, `pesa: true` se lo svantaggio viene dalla voce del sale. Lo stato porta `peso_<caratteristica>` fino al riposo lungo.
- Scontri: `{"t": "ritirata"}` dal secondo round, solo dove la mappa ha `campo.fuga`. Esiti nuovi oltre a `vinta` e `persa`: `fuga`, `sbarra`, `appello`, `ruota`.
- Mappe: `campo` `{fuga, resa, guardie, rete, rumore, vita}` accende le regole di un solo scontro. `vita` dà i punti ferita per gruppi di 4, 5 e 6. Un nemico con `da: N` c'è solo se i personaggi sono almeno N. `cose` può avere `effetto` `travolge`, `fine` o `rumore`.

## Difficoltà

Quattro livelli: `racconto`, `equilibrata` (vale se manca, anche nei salvataggi di prima), `tattica`, `implacabile`. Nomi, testi e numeri stanno tutti in `regole/dati/difficolta.json`; lo stato della partita ha `difficolta`.

- Si sceglie con `nuova` (e con `palestra`), si cambia con la mossa `{"t": "difficolta", "livello"}`. L'evento è `difficolta` `{livello, nome, dopo}`: `dopo` è vero se c'è uno scontro aperto, che finisce coi suoi numeri. Nella cisterna, dove gli scontri sono più d'uno, il livello nuovo vale alla calma per chi dorme ancora.
- In «Senza ritorno» la mossa è rifiutata, col perché. Negli scontri di prova anche.
- Ogni battaglia porta con sé `difficolta`: i numeri con cui è cominciata. Se manca, le creature sono quelle dei dati.
- Nella tabella: `prove` si somma alla difficoltà delle prove fuori dagli scontri, e la probabilità mandata è già quella vera. `nemici` vale per tutti gli scontri: `vita` (per quanto si moltiplicano i punti ferita), `colpire`, `danni`, `astuzia` (0: il più vicino; 1 e 2: scelgono il bersaglio, gli arcieri si allontanano, usano più spesso prese e spinte; solo per chi capisce una lingua o caccia in branco), `temporanei` (al gruppo). `scontri.<mappa>.<livello>` cambia gli stessi numeri per uno scontro solo e aggiunge `attacchi` (quanti colpi con la stessa azione), `civili` (quanto i nemici li lasciano stare: più è basso, più li cercano), `iniziativa` (quanto si somma al loro tiro), `in_piu` (creature; con un `gruppo` proprio non le tocca l’avvicinamento) e `rinforzi` (arrivi, con `round` e `testo`). Una creatura con `fino: N` c'è solo se i personaggi sono al massimo N.

## Civili

Le unità con `lato: "c"`. Ognuna è una persona sola, con la sua casella: il primo colpo la ferisce, il secondo la uccide. Le regole stanno in `regole/src/civili.rs`.

- Campi dell’unità: `ferita` (ha preso un colpo), `via` (non è più in piazza), `salva` (l’ha portata via qualcuno), `morto` con `via` (è morta). Un colpo manda l’evento `danno`; quando la persona muore c’è anche `cade`.
- `{"t": "usa", "a"}` accanto a un civile mette in salvo solo lui: costa l’azione bonus, o l’azione se la bonus è già usata.
- `segni` ha `salve`, `ferite` e `morti`, contati su tutte le persone, e `chi` (`{civile: chi l’ha portato via}`). Vinta: chi è ancora in piazza è salvo. Persa: chi è ferito e ancora in piazza muore.
- Nella mappa ogni civile può avere i testi `ferito` e `morto`, e `figlio_di` (l’adulto della famiglia: serve solo alle variabili della storia). Il figlio di Tessa ha id `elio` e si chiama Nico. `avvicinamento` dice quale variabile della storia conta: `primo` (`voce`, `conto`, `armi`) e `rete` (variabile e valore con cui Tessa lancia subito la rete). Un arrivo con `vuoto: true` viene prima del suo round se non ci sono più nemici in campo, e lo scontro non finisce finché non è arrivato.
- Nella definizione di `palestra` si possono dare direttamente `primo` e `rete_subito`.

## Palestra

`{"op": "palestra", "partita", "mappa", "gruppo", "livello"?, "seme"?, "pozioni"?, "modo"?, "difficolta"?, "automatici"?}` apre uno scontro senza storia, che non si salva. Due unità con lo stesso id si rifiutano.

- `mappa`: il nome di una mappa o la sua definizione
- `gruppo`: fino a 8, id di personaggi o scelte di creazione
- `livello: 5`: le schede di quinto livello
- `automatici: true`: giocano tutti da soli
