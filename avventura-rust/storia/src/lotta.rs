//! Le battaglie dentro la partita: chi comanda chi, gli incantesimi che risparmiano i compagni, che cosa resta alla fine.
use crate::partita::{della_storia, mappa, Fatto, Partita, Stato};
use crate::schede::{self as sk, t};
use crate::testi::{Speciale, Storia};
use regole::schede::{intero, magia, vero, Genere, Oggetto, Sagoma};
use regole::stato::Cond;
use regole::{p, Azione, Battaglia, Evento, Fase, Lato, Opzioni, Rng};
use serde_json::{json, Map, Value};

const RIGHE_REGISTRO: usize = 300;

fn no<T>(t: impl Into<String>) -> Result<T, String> {
    Err(t.into())
}
/// Vero se tocca a chi gioca da solo, o a chi non può agire.
pub(crate) fn da_solo(b: &Battaglia) -> bool {
    b.esito.is_none() && b.attivo().is_some_and(|i| b.unita[i].lato != Lato::G || b.unita[i].auto() || b.unita[i].pf <= 0 || b.unita[i].cond.dorme())
}
/// Ciò che le regole danno per scontato e che un'azione scritta male potrebbe rompere.
fn difetto(b: &Battaglia, az: &Value) -> Result<Azione, String> {
    if !az["t"].is_string() {
        return no("Azione sconosciuta.");
    }
    let di = az["di"].as_str().filter(|d| !d.is_empty());
    let u = match (b.fase, di) {
        (Fase::Battaglia, _) => b.attivo(),
        (_, Some(d)) => b.trova(d),
        _ => b.unita.iter().position(|v| v.lato == Lato::G && !v.auto()),
    };
    let Some(u) = u.map(|u| &b.unita[u]).filter(|u| u.lato == Lato::G && !u.auto()) else { return no("Questo personaggio gioca da solo.") };
    if b.fase == Fase::Esplora && u.pf <= 0 {
        return no("Non può agire.");
    }
    for (k, max) in [("x", b.forma.w), ("y", b.forma.h)] {
        if az.get(k).is_some_and(|v| !intero(v).is_some_and(|v| (0..max).contains(&v))) {
            return no("Punto fuori dalla mappa.");
        }
    }
    if az.get("n").is_some_and(|v| !intero(v).is_some_and(|v| v > 0)) {
        return no("Quantità non valida.");
    }
    Azione::leggi(az)
}
fn esegui(b: &mut Battaglia, az: &Azione) -> Fatto {
    if let Some(u) = b.attivo() {
        let scheda = b.unita[u].scheda.clone();
        let bonus = b.unita[u].az.as_ref().map_or(0, |a| a.bonus);
        if az.t == "scatto" && scheda.azione_scaltra && bonus > 0 {
            let prima = b.unita[u].az.clone();
            if let Some(a) = &mut b.unita[u].az {
                a.azione += 1;
                a.bonus -= 1;
            }
            let r = b.agisci(az);
            if r.is_err() {
                b.unita[u].az = prima;
            }
            return r;
        }
        let invocatore = scheda.fissi.get("tradizione").is_some_and(|t| t == "invocazione");
        if az.t == "magia" && invocatore && az.id.as_deref().and_then(magia).is_some_and(|m| m.genere == Genere::Area) && scheda.conosce(az.id.as_deref().unwrap_or("")) {
            return plasma(b, u, az);
        }
    }
    b.agisci(az)
}
/// Plasmare incantesimi: per la durata del lancio i compagni protetti non sono sulla mappa.
fn plasma(b: &mut Battaglia, u: usize, az: &Azione) -> Fatto {
    let m = az.id.as_deref().and_then(magia).ok_or("Non conosci questo incantesimo.")?;
    let punto = match &az.a {
        Some(a) => b.trova(a).map(|c| b.unita[c].pos),
        None => az.x.zip(az.y).map(|(x, y)| p(x, y)),
    };
    let (Some(q), Some(slot)) = (punto, az.slot.or(b.unita[u].slot_per(m.liv))) else { return b.agisci(az) };
    let dentro = b.area(u, m, q, az.slot);
    let cubo = m.forma.is_some_and(Sagoma::da_chi_lancia);
    let mut salvi: Vec<usize> = (0..b.unita.len())
        .filter(|i| {
            let v = &b.unita[*i];
            v.lato == Lato::G && v.vivo() && !(cubo && *i == u) && dentro.contains(&v.pos)
        })
        .collect();
    salvi.sort_by_key(|i| b.unita[*i].pf);
    salvi.truncate(1 + slot.clamp(1, 9) as usize);
    if salvi.is_empty() {
        return b.agisci(az);
    }
    let fuori = |b: &mut Battaglia, via: Option<bool>| {
        for i in &salvi {
            b.unita[*i].via = via;
        }
        b.rifai_griglia();
    };
    fuori(b, Some(true));
    let in_lotta = b.fase == Fase::Battaglia;
    let r = b.agisci(az);
    // chi è spinto si ferma prima dei protetti
    let posti: Vec<_> = salvi.iter().map(|i| b.unita[*i].pos).collect();
    let mut ev = std::mem::take(&mut b.ev);
    for e in &mut ev {
        if let Evento::Muovi { id, via, .. } = e {
            let Some(v) = b.trova(id) else { continue };
            while via.len() > 1 && posti.contains(&b.unita[v].pos) {
                via.pop();
                if let Some([x, y]) = via.last() {
                    b.unita[v].pos = p(*x, *y);
                }
            }
        }
    }
    b.ev = ev;
    fuori(b, None);
    r?;
    if in_lotta && b.fase == Fase::Esplora {
        // la fine dello scontro ha saltato chi non era sulla mappa
        for i in &salvi {
            let u = &mut b.unita[*i];
            u.cond = Cond { armata: u.cond.armata, ..Cond::default() };
            u.az = None;
        }
    }
    let nomi: Vec<&str> = salvi.iter().map(|i| &*b.unita[*i].nome).collect();
    b.scrivi(format!("L’incantesimo gira intorno a {}.", nomi.join(" e ")));
    b.aggiorna_vista();
    Ok(())
}

impl Partita {
    /// Una partita di sola battaglia, senza storia: la Palestra e le prove.
    pub fn palestra(id: &str, def: &regole::Definizione, gruppo: &[Value], senza_ritorno: bool, seme: i64, opz: &Opzioni) -> Result<Partita, String> {
        let eroe = gruppo.first().and_then(|g| g["id"].as_str()).ok_or("Il gruppo è vuoto.")?;
        let mut st = Stato::di_prova(id, eroe, senza_ritorno, json!(seme));
        let b = Battaglia::nuova(def, gruppo, Rng { s: st.rng.s }, opz)?;
        st.gruppo = gruppo.iter().filter_map(|g| g.as_object().cloned()).map(sk::recluta).collect();
        st.rng = b.rng;
        st.eventi_battaglia = true;
        Ok(Partita { st, battaglia: Some(b), mappe: Map::new() })
    }
    pub(crate) fn combatti(&mut self, az: &Value) -> Fatto {
        let Some(b) = &mut self.battaglia else { return no("Non c’è nessuna battaglia.") };
        if b.esito.is_some() {
            return no("La battaglia è finita.");
        }
        if da_solo(b) {
            return no("Adesso gioca da solo.");
        }
        let az = difetto(b, az)?;
        self.gioca(|b| esegui(b, &az))
    }
    /// Gioca chi è in automatico; con `blocco`, tutto il branco di fila.
    pub(crate) fn automatico(&mut self, blocco: bool) -> Fatto {
        let Some(b) = &self.battaglia else { return no("Non c’è nessuna battaglia.") };
        if b.esito.is_some() {
            return no("La battaglia è finita.");
        }
        if !da_solo(b) {
            return no("Adesso tocca a te.");
        }
        let branco = blocco && b.attivo().is_some_and(|i| b.unita[i].lato != Lato::G || b.unita[i].auto());
        self.gioca(|b| {
            if branco && b.automatico_gruppo() {
                return Ok(());
            }
            let az = b.decidi();
            b.agisci(&az).or_else(|_| b.agisci(&Azione::di_tipo("fine")))
        })
    }
    fn gioca(&mut self, f: impl FnOnce(&mut Battaglia) -> Fatto) -> Fatto {
        let (st, Some(b)) = (&mut self.st, &mut self.battaglia) else { return no("Non c’è nessuna battaglia.") };
        let dadi = std::mem::replace(&mut b.rng, st.rng);
        let prima = std::mem::take(&mut b.ev);
        let (righe, scritte) = (b.log.len(), b.righe_scritte);
        if let Err(e) = f(b) {
            (b.ev, b.rng) = (prima, dadi);
            return Err(e);
        }
        if st.senza_ritorno {
            if b.trova(&st.protagonista).is_some_and(|i| b.unita[i].morto()) {
                b.esito = Some("persa".into());
            }
        } else if b.fase == Fase::Esplora {
            // in modo normale nessuno resta a terra
            let mut rialzati = false;
            for i in (0..b.unita.len()).filter(|i| b.unita[*i].eroe() && b.unita[*i].morto()).collect::<Vec<_>>() {
                b.rialza_morto(i);
                rialzati = true;
            }
            if rialzati {
                b.aggiorna_vista();
            }
        }
        stallo(b, &st.protagonista);
        b.chiudi_civili();
        if b.log.len() > RIGHE_REGISTRO {
            b.log.drain(..b.log.len() - RIGHE_REGISTRO);
        }
        // conta anche le righe tolte da `agisci` quando un branco ne scrive più di cento in una volta
        let tolte = righe as i64 + (b.righe_scritte - scritte) as i64 - b.log.len() as i64;
        if tolte > 0 {
            let gia = b.altro.get("logTolte").and_then(Value::as_i64).unwrap_or(0);
            b.altro.insert("logTolte".into(), (gia + tolte).into());
        }
        st.rng = b.rng;
        st.eventi_battaglia = true;
        Ok(())
    }
    /// Perché questa azione verrebbe rifiutata adesso, o None.
    pub fn rifiuto(&mut self, az: &Value) -> Option<String> {
        let b = self.battaglia.as_mut()?;
        if b.esito.is_some() {
            return Some("La battaglia è finita.".into());
        }
        if da_solo(b) {
            return Some("Adesso gioca da solo.".into());
        }
        let az = match difetto(b, az) {
            Ok(az) => az,
            Err(e) => return Some(e),
        };
        if az.t == "scatto" && b.attivo().is_some_and(|u| b.unita[u].scheda.azione_scaltra && b.unita[u].az.as_ref().is_some_and(|a| a.bonus > 0)) {
            return None;
        }
        b.rifiuto(&az)
    }
    pub(crate) fn chiudi(&mut self, storia: &Storia) -> Fatto {
        let Some(mut b) = self.battaglia.take() else { return no("Non c’è nessuna battaglia.") };
        let mappe = self.mappe.clone();
        b.chiudi_civili(); // di solito è già fatto, ma uno scontro può essere finito con le regole di prima
        let r = self.chiudi_con(storia, &b);
        if r.is_err() {
            self.battaglia = Some(b);
            self.mappe = mappe;
        }
        r
    }
    fn chiudi_con(&mut self, storia: &Storia, b: &Battaglia) -> Fatto {
        let Some(esito) = &b.esito else { return no("La battaglia non è finita.") };
        let id = b.id.as_deref().unwrap_or("");
        let st = &mut self.st;
        if st.nodo.is_none() {
            return no("Questo scontro non fa parte di una storia.");
        }
        let def = mappa(id)?;
        for u in b.unita.iter().filter(|u| u.eroe()) {
            let mio = *u.id == *st.protagonista;
            let Some(s) = st.scheda_mut(&u.id) else { continue };
            let slot: Oggetto = u.slot.iter().flatten().enumerate().filter_map(|(i, n)| Some(((i + 1).to_string(), (*n)?.into()))).collect();
            s.insert("slot".into(), slot.into());
            s.insert("ris".into(), u.ris.as_deref().cloned().unwrap_or_default().into());
            s.insert("pf".into(), if u.pf > 0 { u.pf } else { 1 }.into());
            if u.morto() && st.senza_ritorno && mio {
                if let Some(s) = st.scheda_mut(&u.id) {
                    s.insert("pf".into(), 0.into());
                }
                (st.morte, st.finita) = (true, true);
            }
            if !mio && (u.morto() || u.caduto == Some(true)) {
                st.automatica(storia, &format!("caduto.{}", u.id), json!(1));
                if u.morto() && st.senza_ritorno {
                    st.gruppo.retain(|x| t(x, "id") != &*u.id);
                    st.temporanei.retain(|x| t(x, "id") != &*u.id);
                }
            }
        }
        self.riporta_dalla_battaglia(b);
        let st = &mut self.st;
        st.pozioni = b.pozioni as i64;
        if !def.civili.is_empty() {
            let sorti = b.sorti();
            // i conti della storia sono sugli adulti; i bambini hanno il loro
            let quante = |come: &str| json!(sorti.iter().filter(|s| s.figlio_di.is_none() && s.come == come).count());
            for (k, come) in [("salve", "salva"), ("ferite", "ferita"), ("morti", "morta")] {
                st.automatica(storia, k, quante(come));
            }
            st.automatica(storia, "bambini_morti", json!(sorti.iter().filter(|s| s.figlio_di.is_some() && s.come == "morta").count()));
            for s in &sorti {
                st.automatica(storia, &format!("sorte.{}", s.id), json!(s.come));
                if let Some(adulto) = s.figlio_di {
                    st.automatica(storia, &format!("bimbo.{adulto}"), json!(if s.come == "morta" { "morto" } else { "salvo" }));
                }
            }
            for c in &def.civili {
                let c = t(c, "id");
                let chi = b.segni.get("chi").and_then(|l| l.get(c)).filter(|v| vero(Some(v))).cloned().unwrap_or_else(|| json!("no"));
                st.automatica(storia, &format!("salvata.{c}"), chi);
            }
        }
        for k in b.segni.keys().filter(|k| !matches!(k.as_str(), "salve" | "ferite" | "morti" | "chi")) {
            st.automatica(storia, &format!("segno.{k}"), json!(1));
        }
        if b.esplorazione && **esito != *"persa" {
            let mut v = serde_json::to_value(b).map_err(|e| format!("Errore interno: {e}"))?;
            v["ev"] = json!([]);
            self.mappe.insert(id.into(), v);
        }
        st.guida_per_id.retain(|k, _| della_storia(k)); // le scelte sugli alleati finiscono con loro
        st.evento(json!({"t": "fine_battaglia", "esito": esito}));
        if st.morte {
            st.evento(json!({"t": "morte"}));
            return Ok(());
        }
        let dove = match &st.nodo(storia)?.speciale {
            Some(Speciale::Battaglia { esiti, .. }) => esiti.get(&**esito).cloned(),
            _ => None,
        };
        self.vai(storia, dove.as_deref().unwrap_or("undefined"))
    }
    /// Chi comanda i compagni: tutti, un branco o uno solo.
    pub(crate) fn guida(&mut self, m: &Value) -> Fatto {
        let st = &mut self.st;
        if st.guida == "no" && st.nodo.is_some() {
            return no("Per ora i compagni fanno da soli.");
        }
        let Some(come) = m["come"].as_str().filter(|c| matches!(*c, "auto" | "manuale")) else { return no("Scelta sconosciuta.") };
        let suoi: Vec<_> = self.battaglia.iter().flat_map(|b| &b.unita).filter(|u| u.lato == Lato::G && *u.id != *st.protagonista).collect();
        if let Some(branca) = m.get("branca") {
            let l: Vec<String> = suoi.iter().filter(|u| u.branca.as_deref().is_some_and(|b| branca == b)).map(|u| u.id.to_string()).collect();
            if l.is_empty() {
                return no("Questo branco non c’è.");
            }
            st.guida_per_id.extend(l.into_iter().map(|id| (id, json!(come))));
        } else if let Some(id) = m.get("id") {
            let id = id.as_str().unwrap_or("");
            if id == st.protagonista || !(st.scheda(id).is_some() || suoi.iter().any(|u| *u.id == *id)) {
                return no("Non è un compagno.");
            }
            st.guida_per_id.insert(id.into(), json!(come));
        } else {
            st.guida = come.into();
            st.guida_per_id = Map::new();
        }
        if let Some(b) = &mut self.battaglia {
            b.ev.clear();
            for u in b.unita.iter_mut().filter(|u| u.lato == Lato::G && *u.id != *st.protagonista) {
                u.auto = Some(st.comando_auto(&u.id));
            }
        }
        Ok(())
    }
}
/// Con il protagonista a terra, se per dieci round nessuno si muove e nessuno si fa male, lo scontro finisce lì:
/// altrimenti la partita resterebbe bloccata.
fn stallo(b: &mut Battaglia, protagonista: &str) {
    let a_terra = b.trova(protagonista).is_some_and(|i| b.unita[i].pf <= 0);
    if b.fase != Fase::Battaglia || b.esito.is_some() || !a_terra {
        b.altro.remove("stallo");
        return;
    }
    use std::fmt::Write;
    let mut firma = String::with_capacity(b.unita.len() * 14);
    for u in &b.unita {
        if !firma.is_empty() {
            firma.push(';');
        }
        let _ = write!(firma, "{},{},{},{},", u.pos.x, u.pos.y, u.pf, u.via() as i32);
        match u.morte.valore() {
            Some(m) => _ = write!(firma, "{},{}", m.ok, m.no),
            None => firma.push(','),
        }
    }
    let prima = b.altro.get("stallo").filter(|s| s["firma"] == *firma).and_then(|s| s["round"].as_i64());
    match prima {
        None => {
            b.altro.insert("stallo".into(), json!({"firma": firma, "round": b.round}));
        }
        Some(r) if b.round as i64 - r >= 10 => {
            b.esito = Some("persa".into());
            b.scrivi("Nessuno si muove più. Dopo un po’ qualcuno viene a cercarvi.".into());
        }
        _ => {}
    }
}
/// Quante caselle protegge chi sa plasmare: i compagni risparmiati, 0 se non è il caso.
pub fn protetti(b: &Battaglia, u: usize, m: &regole::schede::Magia, slot: Option<i32>) -> i32 {
    let invoca = b.unita[u].scheda.fissi.get("tradizione").is_some_and(|t| t == "invocazione");
    if invoca && m.genere == Genere::Area { 1 + slot.or(b.unita[u].slot_per(m.liv)).unwrap_or(1) } else { 0 }
}
