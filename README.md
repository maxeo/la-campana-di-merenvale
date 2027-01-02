# La campana di Merenvale

Un gioco di ruolo da giocare da soli, in italiano. Si legge una storia, si fanno scelte, si tirano i dadi e si combatte a turni su una mappa, con le regole della quinta edizione. A Brel, un porto sul mare, una campana suona da sotto l’acqua: da lì si comincia.

- Tre capitoli, con scelte che cambiano il seguito.
- Quattro personaggi pronti, oppure uno tuo: razza, classe, passato, fede e volto.
- Voci registrate per quasi tutte le battute, musica e suoni.
- Dopo il primo scaricamento si gioca senza internet.
- È gratuito: niente pubblicità, niente acquisti, niente account.

![Una scena: Sera all’alba nella piazza del mercato di Brel](docs/schermate/scena.webp)

![Una battaglia a turni intorno alla fontana](docs/schermate/battaglia.webp)

## Installarlo su Windows

Serve Windows 10 o 11 a 64 bit.

1. Apri la pagina delle [versioni](https://github.com/maxeo/la-campana-di-merenvale/releases) e scegli la più recente che comincia per «v».
2. Scarica il file che finisce con `-windows-x64.exe` e aprilo.
3. Windows probabilmente mostrerà l’avviso «PC protetto da Windows». Per andare avanti: **Ulteriori informazioni**, poi **Esegui comunque**.

**Perché quell’avviso?** SmartScreen avverte quando un programma non ha un certificato a pagamento ed è ancora poco scaricato. Questo gioco il certificato non ce l’ha. L’avviso non dice che c’è un virus, ma nemmeno che non c’è: vuol dire che Windows non sa chi ha fatto il programma. Scaricalo solo da questa pagina. Se non ti fidi, il codice è tutto qui e puoi [compilarlo da te](#compilarlo).

**Al primo avvio** il gioco scarica circa 400 MB: prima le immagini (76 MB), poi suoni e voci. Appena ci sono le immagini si può giocare, mentre il resto continua a scaricarsi. Finché le voci non ci sono, legge la voce di Windows.

Quando esce una versione nuova lo dice la prima schermata. Si installa solo se lo chiedi tu.

## Installarlo su Android

Serve un telefono a 64 bit (arm64). Il gioco è provato su Android 15 e 17.

1. Dal telefono apri la stessa pagina delle versioni.
2. Scarica il file che finisce con `-android-arm64.apk` e aprilo.
3. Android chiede il permesso di installare app da questa fonte: concedilo al browser, poi torna indietro e installa.

Le versioni nuove le propone il gioco stesso all’apertura, e le partite restano. Anche qui al primo avvio si scaricano circa 400 MB: meglio in Wi-Fi.

Per Linux, Mac e iPhone non c’è ancora niente da scaricare.

## Dove stanno le partite

Sul tuo computer, e da nessun’altra parte:

| Che cosa | Cartella |
|---|---|
| Partite salvate | `%APPDATA%\it.merenvale.gioco\salvataggi` |
| Immagini, suoni e voci scaricati | `%LOCALAPPDATA%\it.merenvale.gioco\contenuti` |

Per aprirne una, incolla il percorso nella barra degli indirizzi di Esplora file. Per una copia di sicurezza basta copiare la cartella `salvataggi`. Aggiornare il gioco non tocca le partite; quando lo si disinstalla restano, a meno che non si chieda di cancellarle.

Il gioco va in rete solo per cercare versioni nuove e scaricare i file da GitHub. Non manda niente su di te o sulle tue partite.

## Segnalare un problema

Apri una [segnalazione](https://github.com/maxeo/la-campana-di-merenvale/issues/new) (serve un account GitHub gratuito) e scrivi:

- che cosa stavi facendo e che cosa è successo;
- la versione, che si legge nella prima schermata;
- se puoi, una schermata e il file della partita.

Le segnalazioni sono pubbliche: prima di allegare qualcosa, controlla che non ci siano dati tuoi.

## Compilarlo

Servono [Rust](https://rustup.rs), [Node.js](https://nodejs.org) 22 o più recente e, su Windows, gli strumenti C++ di Visual Studio («Sviluppo di applicazioni desktop con C++»).

```sh
git clone https://github.com/maxeo/la-campana-di-merenvale.git
cd la-campana-di-merenvale/avventura-rust/app
npx @tauri-apps/cli@2.13.1 build
```

L’installatore esce in `avventura-rust/app/target/release/bundle/nsis`. Se la tua toolchain predefinita non è quella msvc, metti prima `RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-msvc` fra le variabili d’ambiente.

Si può anche giocare nel browser, senza app e senza scaricare niente (le voci registrate però mancano):

```sh
cd la-campana-di-merenvale/avventura-rust
cargo run --release -p merenvale
```

e poi aprire <http://127.0.0.1:8192/avventura/>.

Per cambiare la storia, aggiungere voci o lanciare le prove c’è [CONTRIBUIRE.md](CONTRIBUIRE.md). Com’è fatto il programma è in [docs/architettura.md](docs/architettura.md).

## Licenze e crediti

- Il codice è sotto licenza [MIT](LICENSE).
- Testi, immagini e suoni nostri sono sotto licenza [CC-BY 4.0](LICENZA-CONTENUTI.md).
- Regole, suoni e voci di altri hanno la loro licenza: l’elenco completo è in [CREDITI.md](CREDITI.md).

Immagini, voci e musica sono fatte con strumenti di intelligenza artificiale.

Nomi e personaggi di Wizards of the Coast appartengono a loro: il gioco è gratuito, non ufficiale e non approvato da loro, e quelle parti non sono coperte dalla nostra licenza.
