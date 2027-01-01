# Com’è fatto

La regola che tiene insieme tutto: **la pagina mostra, il motore decide**. Dadi, regole, scene e salvataggi stanno nel motore in Rust. La pagina riceve una scena alla volta e non può leggere il resto della storia.

| Cartella | Che cosa c’è |
|---|---|
| `avventura/` | la pagina: JavaScript, CSS e immagini, senza librerie e senza passaggi di compilazione |
| `avventura/storia/` | i testi della storia, da cui `compila.mjs` fa `capitolo1.json` (tutti e tre i capitoli) |
| `avventura/prove/` | le prove della storia e della pagina |
| `avventura-rust/regole/` | le regole di gioco (SRD 5.1): solo calcoli, non sanno niente della storia |
| `avventura-rust/storia/` | nodi, scelte, prove, creazione del personaggio, viaggi |
| `avventura-rust/merenvale/` | partite aperte, salvataggi e server per giocare nel browser |
| `avventura-rust/contenuti/` | scarica e controlla gli archivi di immagini, suoni e voci |
| `avventura-rust/app/` | l’app, con [Tauri](https://tauri.app): una finestra con la pagina e, nello stesso programma, il motore |
| `avventura-rust/riferimento/` | il vecchio motore in JavaScript: serve alle prove, che confrontano i due |
| `progetto/attrezzi/` | gli attrezzi per voci, sagome e archivi |

## Pagina e motore

Parlano con messaggi JSON, sempre gli stessi: nel browser passano da una WebSocket, nell’app da una chiamata diretta. Nella pagina se ne occupa solo `avventura/ponte.js`. I messaggi sono descritti in [PROTOCOLLO.md](../avventura-rust/PROTOCOLLO.md).

Ogni mossa porta il numero dell’ultima versione della partita che la pagina ha visto: una mossa vecchia viene rifiutata. Il dado che rotola sullo schermo arriva a un numero già deciso dal motore. Stesso seme e stesse mosse danno gli stessi tiri, e così le prove possono ripetere una partita.

## Salvataggi

Ogni posto sono due file uguali, `.a` e `.b`, ognuno con la sua impronta. Si riscrive prima la copia più vecchia: se va via la corrente a metà, l’altra è intera. Se i testi della storia sono cambiati dopo il salvataggio, il motore riallinea la partita e avvisa.

## Numeri

Armi, incantesimi, creature, mappe, classi, razze e divinità non sono nel codice ma in `avventura-rust/regole/dati` e `avventura-rust/storia/dati`. Nella pagina ci sono ancora `motore.js`, `regole.js`, `creazione.js` e `mappe.js`: sono il vecchio motore, e servono al compilatore della storia e ad alcune prove. Cambiare un numero lì non cambia il gioco.

## Contenuti e aggiornamenti

Il programma installato è piccolo. `avventura/contenuti.json` elenca gli archivi da scaricare, ciascuno con la sua impronta SHA-256 e la Release in cui sta. Un archivio pubblicato non cambia mai: i file nuovi vanno in archivi nuovi, e chi aggiorna scarica solo quelli.

Le versioni del gioco sono le Release `vX.Y.Z`. Il launcher legge `latest.json` della Release e installa solo un pacco firmato con la chiave giusta e per quella versione.

## Lo Studio

Nel codice e nel protocollo si parla ogni tanto dello «Studio»: è un programma a parte, che non è in questo repository e disegna ritratti e visioni mentre si gioca. Non serve. Senza, il gioco usa i disegni pronti; nell’app è sempre spento.
