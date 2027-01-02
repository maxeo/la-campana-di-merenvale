# Contribuire

Correzioni, idee e segnalazioni sono benvenute. Per le cose grandi apri prima una [segnalazione](https://github.com/maxeo/la-campana-di-merenvale/issues), così ne parliamo. Chi manda una modifica accetta che esca con le licenze del progetto: MIT per il codice, CC-BY 4.0 per i contenuti.

Codice, commenti e testi sono in italiano. Com’è fatto il programma è in [docs/architettura.md](docs/architettura.md). I comandi qui sotto partono dalla cartella principale. Serve Node.js 22 o più recente; non c’è niente da installare con npm.

## La storia

I testi stanno in `avventura/storia/`, un file per parte. Le regole di scrittura sono nei commenti in cima a `avventura/compila.mjs` e `avventura/compila-viaggi.mjs`. Dopo una modifica:

```sh
node avventura/compila.mjs        # controlla tutto e riscrive avventura/capitolo1.json
node avventura/prove/regia.mjs    # ogni scena ha sfondo e figure
```

Il compilatore si ferma se trova vicoli ciechi, nomi non dichiarati o personaggi che parlano da assenti. `capitolo1.json` va messo nel commit insieme ai testi.

## Le prove

```sh
node avventura/prove/regia.mjs && node avventura/prove/regia-bambini.mjs
node avventura/prove/regole.mjs && node avventura/prove/dado.mjs

cd avventura-rust
node prove/tracce.mjs   # le partite di confronto per le regole: una volta sola
cargo test
```

Le prove della pagina aprono un browser vero contro un server vero. Oggi funzionano solo su Windows, con Edge o Chrome:

```sh
cd avventura-rust && cargo build --release -p merenvale && cd ..
node avventura/prove/pagina.mjs storia creazione   # senza nomi li fa tutti
```

Il gruppo `voci` vuole le voci registrate in `avventura/voci/`, che non sono nel repository: senza, fallisce.

Quelle dell’app sono in `avventura-rust/app/prove`; ognuna dice in cima come si lancia. Per alcune servono gli archivi dei contenuti in `progetto/lavori/contenuti`, che si scaricano dalle Release.

## Le voci

Si fanno con [Pocket TTS](https://github.com/kyutai-labs/pocket-tts) e ffmpeg, su Windows. Il programma va in `progetto/lavori/voci/pocket/pocket-tts-4.0.1-x86_64-pc-windows-msvc/`; la prima volta scarica da sé il modello.

```sh
node progetto/attrezzi/voci.mjs stato              # quante frasi mancano
node progetto/attrezzi/voci.mjs crea mercato       # fa quelle mancanti o cambiate di una parte
node progetto/attrezzi/voci.mjs rifai IMPRONTA     # rifà una frase che suona male
node progetto/attrezzi/voci-guida.mjs              # le battute della guida
```

Chi dice che cosa, e con quale tono, è nella tabella `VOCI` di `voci.mjs`; come si pronunciano i nomi difficili è in `GRAFIE`. Il riascolto automatico (`ascolto.mjs`) è facoltativo: vuole Python con transcribe.cpp, e `MERENVALE_PYTHON` se non è quello di sempre. Una voce nuova va aggiunta a [CREDITI.md](CREDITI.md), e deve avere una licenza che permetta di ridistribuirla.

## Le figure

`progetto/attrezzi/sagome.py` ritaglia le figure dal fondo e scrive figura e sagoma in AVIF. Vuole Python con numpy, scipy, opencv e Pillow, e l’originale in PNG su fondo unito in `progetto/originali/figure/`. Gli originali delle figure che ci sono già non sono nel repository, perché pesano troppo. Dopo aver aggiunto un’immagine va rifatto l’elenco: `node avventura/prove/regia.mjs --elenco`.

## Gli archivi dei contenuti

Il gioco scarica immagini, suoni e voci da archivi nelle Release. Se cambiano, si rifanno:

```sh
node progetto/attrezzi/contenuti.mjs controlla immagini             # l’elenco è aggiornato?
node progetto/attrezzi/contenuti.mjs crea immagini immagini-002     # archivi nuovi, per la Release immagini-002
```

Gli archivi escono in `progetto/lavori/contenuti` (quelli di prima devono esserci già) e l’elenco in `avventura/contenuti.json`. Chi manda una modifica non deve farlo: ci pensa chi pubblica.

## Compilare per Android

Servono JDK 17, l'SDK di Android con `platforms;android-36`, `build-tools;36.0.0` e `ndk;28.2.13676358`, le variabili `ANDROID_HOME`, `NDK_HOME`, `JAVA_HOME`, e `rustup target add aarch64-linux-android x86_64-linux-android`. Poi, da `avventura-rust/app`:

```
npx @tauri-apps/cli@2.13.1 android build --debug --apk --target x86_64    # per l'emulatore
npx @tauri-apps/cli@2.13.1 android build --apk --target aarch64           # per i telefoni, da firmare
```

Le prove sull'emulatore sono in `avventura-rust/app/prove/android.mjs`.

## Pubblicare una versione

Solo per chi mantiene il progetto.

**La prima volta: la chiave.** Quella in `avventura-rust/app/tauri.conf.json`, alla voce `plugins.updater.pubkey`, è **di prova**. Finché c’è, l’uscita si ferma apposta.

1. Crea la coppia di chiavi fuori dal repository: `npx @tauri-apps/cli@2.13.1 signer generate -w CARTELLA_SICURA/merenvale.key`
2. Metti la chiave **pubblica** in `plugins.updater.pubkey`.
3. Metti la chiave **privata** e la sua password nei segreti del repository: `TAURI_SIGNING_PRIVATE_KEY` e `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.
4. Conserva una copia della privata al sicuro: se si perde, chi ha già il gioco non riceve più aggiornamenti.

**Per Android** serve anche una chiave sua: l’archivio `.p12` in base64 nel segreto `ANDROID_KEYSTORE` e la password in `ANDROID_KEYSTORE_PASSWORD`. Il nome della chiave è `merenvale`. Se si perde, chi ha il gioco deve disinstallarlo per avere le versioni nuove.

**Ogni volta:**

1. Cambia la versione in `avventura-rust/app/Cargo.toml` e fai aggiornare il suo `Cargo.lock`. Se è cambiato anche il launcher per computer, metti lo stesso numero in `avventura-rust/launcher/Cargo.toml`; altrimenti lascialo com’è, e chi gioca scarica solo il gioco.
2. Pubblica le Release degli archivi nominate in `avventura/contenuti.json`, se non ci sono già.
3. Crea e manda il tag, per esempio `v0.1.0`. GitHub controlla versione, chiave e archivi, compila, firma e prepara una Release **in bozza**.
4. Prova l’installatore della bozza, scrivi le novità e pubblicala. Da quel momento il launcher la propone a tutti.
