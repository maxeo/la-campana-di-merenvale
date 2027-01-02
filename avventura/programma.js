/** Nel gioco a sé stante (avventura-rust/app) la pagina parla col motore che sta nello stesso programma, e lo Studio non c’è. Nel browser è null. */
export const APP = globalThis.__TAURI__?.core ?? null;
/** Il gioco a sé stante su un telefono o un tablet. */
export const TELEFONO = !!APP && /Android|iPhone|iPad/i.test(navigator.userAgent);
