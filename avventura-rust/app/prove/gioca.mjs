// Gioca da solo nella pagina vera: gli scontri, e la storia fino a dove serve. Lo usano partita.mjs e android.mjs.
import { pausa } from './finestra.mjs';

const BAT = `document.querySelector('.battaglia').battaglia`;
/** `quale`: la finestra di adesso, perché la prova la chiude e la riapre. */
export function giocatore(quale) {
  const pronta = () => quale().attendi(`(()=>{const b=document.querySelector('.battaglia')?.battaglia;return b&&!b.occupata&&!b.ciclo&&(b.mia||b.b.esito||b.tut)})()`, 'tocca al giocatore', 40000);
  async function casella(x, y) { await quale().js(`${BAT}.griglia.segui(${x},${y},.12)`); await pausa(40); const p = await quale().js(`(()=>{const b=${BAT},r=b.tela.getBoundingClientRect(),[p,q]=b.griglia.schermo(${x}+.5,${y}+.5);return{x:r.x+p,y:r.y+q}})()`); await quale().premi(p.x, p.y); }
  async function turno() {
    await pronta(); const s = await quale().js(`(()=>{const b=${BAT};if(b.b.esito)return{esito:b.b.esito};const u=b.u,lontano=(c,x,y)=>Math.max(Math.abs(c.x-x),Math.abs(c.y-y)),n=b.b.unita.filter(c=>c.lato==='n'&&c.pf>0&&b.b.ora[c.x+','+c.y]).sort((p,q)=>lontano(p,u.x,u.y)-lontano(q,u.x,u.y)),v=n.find(c=>b.valido(c));if(v&&u.az.azione)return{va:[v.x,v.y]};if(n[0]&&u.az.mov>0){const m=Object.entries(b.ant.raggi).filter(([,t])=>!t.pieno&&t.c).map(([k,t])=>{const[x,y]=k.split(',').map(Number);return{x,y,c:t.c,d:lontano(n[0],x,y)}}).sort((p,q)=>p.d-q.d||p.c-q.c)[0];if(m&&m.d<lontano(n[0],u.x,u.y))return{va:[m.x,m.y]}}return{}})()`);
    if (s.esito) return s.esito; if (s.va) await casella(...s.va); else await quale().tasto('f'); await pausa(40); return null;
  }
  /** Avanza la storia finché `basta` è vero. */
  async function avanti(basta, max = 200) {
    for (let i = 0; i < max; i++) {
      if (await basta()) return;
      const dove = await quale().js(`document.body.dataset.passaggio?'passa':document.querySelector('#dado').open?'dado':document.querySelector('#conferma').open?'conferma':document.querySelector('#finestra').open?'finestra':document.querySelector('.battaglia')?'battaglia':document.querySelector('.comandi-confronto')?'confronto':document.querySelector('.scelte')?'scelte':'scena'`);
      if (dove === 'passa') await pausa(60); else if (dove === 'battaglia') return;
      else if (dove === 'dado') { await quale().clicca('#dado button', 'Lancia'); await quale().attendi(`document.querySelector('#dado .esito').textContent.trim()&&!document.querySelector('#dado button').disabled`, 'esito del dado'); await quale().clicca('#dado button', 'Continua'); await quale().attendi(`!document.querySelector('#dado').open`, 'il dado si chiude'); }
      else if (dove === 'conferma') await quale().clicca('#conferma button:last-child'); else if (dove === 'finestra') await quale().tasto('Escape'); else if (dove === 'confronto') await quale().tasto('l');
      else if (dove === 'scelte') await quale().js(`(document.querySelector('.scelte .prosegui')||document.querySelector('.scelta:not(.chiusa)'))?.click()`); else await quale().tasto(' ');
      await pausa(120);
    }
    throw new Error('La storia non arriva dove deve.');
  }
  return { pronta, turno, avanti };
}
