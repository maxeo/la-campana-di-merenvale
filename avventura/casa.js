// L’indirizzo https di casa, l’unico da cui il telefono può installare il gioco. Va caricato prima di chi legge le preferenze.
// Vuoto vuol dire spento. Chi mette il server dietro un indirizzo https suo lo scrive qui, senza barra in fondo: 'https://merenvale.example'
export const SICURO = '';
const MIO = 'merenvale:', ID = MIO + 'dispositivo', NUMERI = /^http:\/\/192\.168\.\d{1,3}\.\d{1,3}:8192(\/|$)/;
const tutte = () => Object.fromEntries(Object.keys(localStorage).filter((k) => k.startsWith(MIO)).map((k) => [k, localStorage.getItem(k)]));
/** Il collegamento all’indirizzo https: porta con sé il nome del dispositivo e le preferenze, così si ritrovano le stesse partite. */
export const passaggio = () => `${SICURO}/avventura/#da=${encodeURIComponent(JSON.stringify(tutte()))}`;
/** Il telefono ha il certificato di casa, e quindi può passare all’indirizzo https? */
export const raggiungibile = () => fetch(SICURO + '/avventura/app/manifest.json', { mode: 'no-cors', cache: 'no-store', signal: AbortSignal.timeout(4000) }).then(() => true, () => false);

if (location.hash.startsWith('#da=')) {
  try {
    const v = JSON.parse(decodeURIComponent(location.hash.slice(4)));
    if (location.origin === SICURO && NUMERI.test(document.referrer) && /^[a-z0-9]{8,64}$/i.test(v[ID])) { // le preferenze solo la prima volta: dopo valgono quelle cambiate qui
      if (!localStorage.getItem(MIO + 'arrivato')) for (const [k, t] of Object.entries(v)) if (k.startsWith(MIO) && typeof t === 'string') localStorage.setItem(k, t);
      localStorage.setItem(ID, v[ID]); localStorage.setItem(MIO + 'arrivato', '1');
    }
  } catch { /* collegamento rovinato: si comincia da capo */ }
  history.replaceState(null, '', location.pathname);
} else if (SICURO && NUMERI.test(location.href) && /Android|iPhone|iPad/i.test(navigator.userAgent)) raggiungibile().then((si) => { if (si && (document.body?.dataset.vista || 'inizio') === 'inizio' && !document.querySelector('dialog[open]')) location.replace(passaggio()); });
