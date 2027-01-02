import { al, assert, attendi, clicca, creaDaPagina, js, pausa } from './aiuti.mjs';
export default {
  async 'chierico|il secondo colore cambia la stola nella pagina'() {
    await creaDaPagina('chierico', 'umano', 'Stola'); await al('Aspetto', 'aspetto'); await clicca('[data-k=gruppo-vestiti]'); await attendi(`document.querySelectorAll('[name$="-sotto"]').length>4`, 'i colori di sotto'); await pausa(800);
    const figura = () => js(`(()=>{const c=[...document.querySelectorAll('.palco-scena .strato')].at(-1),x=c?.tagName==='CANVAS'?c:c?.querySelector('canvas');return x?x.toDataURL().length+':'+x.toDataURL().slice(-4000):(c?.outerHTML||'niente').slice(0,600)})()`), prima = await figura(); 
    await js(`[...document.querySelectorAll('[name$="-sotto"]')][6].click()`); await pausa(1500); assert.notEqual(await figura(), prima, 'la figura cambia');
  },
};
