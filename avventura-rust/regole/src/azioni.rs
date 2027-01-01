//! Le azioni di un turno. Ogni rifiuto avviene prima di toccare lo stato: per questo non serve copiarlo.
use crate::colpi::Colpo;
use crate::dadi::D20;
use crate::dadi::Dadi;
use crate::griglia::{dist, P};
use crate::schede::{arma, magia, Arma, Genere, DES, FOR};
use crate::stato::*;
use crate::vista::Ostacoli;
use crate::Esito;
use serde_json::Value;

pub(crate) const FATTA: &str = "Hai già usato l’azione.";
pub(crate) const FATTO_BONUS: &str = "Hai già usato l’azione bonus.";
pub(crate) const POZIONE: Dadi = Dadi::nuovi(2, 4, 2);
pub(crate) fn no<T>(t: impl Into<String>) -> Result<T, String> {
    Err(t.into())
}

impl Battaglia {
    pub(crate) fn az(&self, u: usize) -> &Az {
        self.unita[u].az.as_ref().expect("chi agisce ha le sue azioni")
    }
    pub(crate) fn az_mut(&mut self, u: usize) -> &mut Az {
        self.unita[u].az.as_mut().expect("chi agisce ha le sue azioni")
    }
    pub(crate) fn serve_azione(&self, u: usize) -> Esito {
        if self.az(u).azione < 1 { no(FATTA) } else { Ok(()) }
    }
    /// Un attacco che resta dall'azione di Attacco, o l'azione per farne una.
    pub(crate) fn serve_attacco(&self, u: usize) -> Esito {
        if self.az(u).attacchi.unwrap_or(0) > 0 { Ok(()) } else { self.serve_azione(u) }
    }
    /// Un'arma con la proprietà Ricarica ha già tirato in questa azione (SRD p. 73).
    pub(crate) fn scarica(&self, u: usize, w: &Arma) -> bool {
        w.ricarica && self.unita[u].az.as_ref().is_some_and(|a| a.scarica && a.attacchi.unwrap_or(0) > 0)
    }
    pub(crate) fn spendi_attacco(&mut self, u: usize) {
        let quanti = self.unita[u].scheda.attacchi.max(1);
        let a = self.az_mut(u);
        match a.attacchi {
            Some(n) if n > 0 => a.attacchi = Some(n - 1),
            _ => {
                a.azione -= 1;
                a.attacchi = Some(quanti - 1);
                a.scarica = false;
            }
        }
    }
    fn nome(&self, u: usize) -> String {
        self.unita[u].nome.to_string()
    }

    /// Fa la strada una casella alla volta, a piedi o con un salto. Chi è nella sua presa gli viene dietro.
    pub(crate) fn cammina(&mut self, u: usize, strada: &[usize], salto: bool) {
        let coppia = |q: P| [q.x, q.y];
        let (come, peso) = (salto.then_some("salto"), self.peso(u));
        let guada = self.guada(u);
        let (mut fatti, mut dietro) = (vec![coppia(self.unita[u].pos)], vec![]);
        // chi cammina non occupa caselle finché non si ferma
        self.libera_casella(u);
        for k in &strada[1..] {
            let (qui, la) = (self.unita[u].pos, self.forma.punto(*k));
            if self.fase == Fase::Battaglia && !self.unita[u].cond.disimpegno {
                for n in self.vicini_vivi(qui) {
                    if !self.nemico_di(u, n) || !self.opportunita(n, u, qui, la) {
                        continue;
                    }
                    self.unita[n].reaz = Some(0);
                    let w = self.arma_pronta(n);
                    let Some(colpo) = self.colpo_di(n, w, u) else { continue };
                    self.racconta_passi(u, &mut fatti, &mut dietro, come);
                    self.attacca(n, u, Colpo { reazione: true, nota: ", attacco di opportunità", ..colpo });
                    if self.unita[u].pf <= 0 || self.unita[u].via() || self.unita[u].cond.prono {
                        return self.cade_per_strada(u, strada);
                    }
                }
            }
            let costo = if salto { 1 } else { peso * if self.frena(u, la, guada) || self.chi_e(la).is_some() { 2 } else { 1 } };
            if let Some(a) = &mut self.unita[u].az {
                a.mov -= costo;
                a.rincorsa += 1;
            }
            self.unita[u].pos = la;
            self.unita[u].cond.nascosto = false;
            if !salto && self.fase == Fase::Battaglia {
                self.sbuca(u, la);
            }
            fatti.push(coppia(la));
            self.trascina(u, qui, strada, &mut dietro);
            if self.ha_sete(u) {
                self.racconta_passi(u, &mut fatti, &mut dietro, come);
                self.disseta(u);
            }
            for n in self.preparati_contro(u, qui, la) {
                self.racconta_passi(u, &mut fatti, &mut dietro, come);
                self.colpo_preparato(n, u);
                if self.unita[u].pf <= 0 || self.unita[u].via() || self.unita[u].cond.prono {
                    return self.cade_per_strada(u, strada);
                }
            }
            if self.unta(la) && !self.unta(qui) && (!salto || Some(k) == strada.last()) {
                self.racconta_passi(u, &mut fatti, &mut dietro, come);
                if self.scivola(u) {
                    return self.cade_per_strada(u, strada);
                }
            }
        }
        self.occupa_casella(u);
        self.racconta_passi(u, &mut fatti, &mut dietro, come);
    }
    /// Scrive l'evento dei passi fatti finora, suoi e di chi trascina, e ricomincia da qui.
    fn racconta_passi(&mut self, u: usize, fatti: &mut Vec<[i32; 2]>, dietro: &mut Vec<(usize, Vec<[i32; 2]>)>, come: Option<&'static str>) {
        if fatti.len() < 2 {
            return;
        }
        let q = self.unita[u].pos;
        let via = std::mem::replace(fatti, vec![[q.x, q.y]]);
        self.ev.push(Evento::Muovi { id: self.unita[u].id.clone(), via, insieme: false, come });
        for (v, via) in dietro.drain(..) {
            self.ev.push(Evento::Muovi { id: self.unita[v].id.clone(), via, insieme: true, come: Some("trascinato") });
        }
    }
    /// Chi cade mentre passa sulla casella di un compagno finisce sull'ultima casella libera della strada fatta.
    fn cade_per_strada(&mut self, u: usize, strada: &[usize]) {
        if self.unita[u].occupa() {
            let qui = self.forma.k(self.unita[u].pos);
            let fin = strada.iter().position(|k| *k == qui).unwrap_or(0);
            let libera = strada[..=fin].iter().rev().find(|k| self.griglia[**k] == NESSUNO && !self.forma.blocca(self.forma.punto(**k))).map(|k| self.forma.punto(*k));
            let q = libera.or_else(|| self.posti_liberi(self.unita[u].pos, 1).first().copied()).unwrap_or(self.unita[u].pos);
            if q != self.unita[u].pos {
                let da = self.unita[u].pos;
                self.unita[u].pos = q;
                self.ev.push(Evento::Muovi { id: self.unita[u].id.clone(), via: vec![[da.x, da.y], [q.x, q.y]], insieme: false, come: None });
            }
        }
        self.occupa_casella(u);
    }
    /// `n` può colpire chi passa da `qui` a `la`? Vale anche per l'avviso prima di muoversi.
    pub(crate) fn opportunita(&self, n: usize, u: usize, qui: P, la: P) -> bool {
        let v = &self.unita[n];
        v.reaz.unwrap_or(0) > 0 && !self.incapacitato(n) && !self.distolto(n) && !self.affascinato_da(n, u) && !self.ha_effetto(u, "invisibilita") && dist(v.pos, qui) <= 1 && dist(v.pos, la) > 1 && (v.lato != Lato::N || v.sveglio()) && self.vede(n, qui)
    }

    /// Perché questa mossa verrebbe rifiutata adesso, o None. Fa gli stessi controlli di `agisci` e si ferma prima di cambiare qualcosa.
    pub fn rifiuto(&mut self, az: &Azione) -> Option<String> {
        self.solo_prova = true;
        let r = self.esegui(az).err();
        self.solo_prova = false;
        r
    }
    pub(crate) fn esegui(&mut self, az: &Azione) -> Esito {
        if self.esito.is_some() {
            return no("La battaglia è finita.");
        }
        if self.fase == Fase::Esplora {
            return self.esplora(az);
        }
        let Some(u) = self.attivo() else { return no("Non è il suo turno.") };
        if az.di.as_ref().is_some_and(|d| *d != self.unita[u].id) {
            return no("Non è il suo turno.");
        }
        if az.t == "fine" {
            if self.solo_prova {
                return Ok(());
            }
            if az.scorda {
                self.unita[u].cond.rumore = Forse::Manca;
            }
            self.fine_turno();
            return Ok(());
        }
        match &*az.t {
            "smetti" => return self.smetti_apposta(u),
            "reazione" => return self.accendi_reazione(u, az),
            _ => {}
        }
        if self.unita[u].pf <= 0 || self.bloccato(u) {
            return no("Non può agire.");
        }
        let c = az.a.as_ref().and_then(|a| self.trova(a));
        let qui = self.unita[u].pos;
        let accanto = |b: &Self, c: usize| dist(qui, b.unita[c].pos) <= 1;
        let nome = self.nome(u);
        match &*az.t {
            "muovi" => {
                if self.unita[u].cond.trattenuto {
                    return no("È trattenuto dalla rete.");
                }
                if self.trattenuto(u) {
                    return no("I rampicanti lo trattengono.");
                }
                if let Some(da) = self.unita[u].cond.afferrato {
                    return no(format!("È nella presa di {}: prima deve liberarsi.", self.unita[da as usize].nome));
                }
                let passi = self.passi(u);
                if self.unita[u].cond.prono && passi < 0 {
                    return no("È a terra: per rialzarsi serve metà del movimento.");
                }
                const LONTANO: &str = "Non ci arrivi con questo movimento.";
                let Some(k) = az.punto().filter(|q| self.forma.dentro(*q)).map(|q| self.forma.k(q)) else { return no(LONTANO) };
                let t = self.raggiungibili(u, self.cammino(u), Ostacoli::Tutti, Some(k));
                let strada = if t.trovata(k) && !t.pieno(k) { Some(t.percorso(k)) } else { None };
                self.rendi(t);
                let Some(strada) = strada else { return no(LONTANO) };
                if self.solo_prova {
                    return Ok(());
                }
                self.rialza(u);
                self.cammina(u, &strada, false);
            }
            "alzati" => {
                if !self.unita[u].cond.prono {
                    return no("È già in piedi.");
                }
                if self.fermato(u) {
                    return no("È trattenuto: non riesce ad alzarsi.");
                }
                if self.passi(u) < 0 {
                    return no("Per rialzarsi serve metà del movimento.");
                }
                if self.solo_prova {
                    return Ok(());
                }
                self.rialza(u);
            }
            "bacca" => {
                self.serve_azione(u)?;
                self.bacca_per(u)?;
                if self.solo_prova {
                    return Ok(());
                }
                self.az_mut(u).azione -= 1;
                self.mangia_bacca(u);
            }
            "attacca" => {
                self.serve_attacco(u)?;
                let Some(c) = c.filter(|c| (self.unita[*c].pf > 0 || self.unita[*c].lato == Lato::G) && !self.unita[*c].via()) else { return no("Scegli un bersaglio.") };
                if self.unita[u].lato == Lato::G && self.unita[c].lato != Lato::N {
                    return no("Non è un nemico.");
                }
                if self.affascinato_da(u, c) {
                    return no("È affascinato: non vuole fargli del male.");
                }
                let w = az.arma.as_ref().and_then(|a| arma(a));
                if let Some(e) = self.impedimento_arma(u, w, c) {
                    return no(format!("{e}."));
                }
                let Some(colpo) = self.colpo_di(u, w, c) else { return no("Non ha quest’arma.") };
                if self.solo_prova {
                    return Ok(());
                }
                if w.is_some_and(|w| self.scarica(u, w)) {
                    self.az_mut(u).attacchi = Some(0); // si passa a un'altra azione
                }
                self.spendi_attacco(u);
                self.az_mut(u).scarica |= w.is_some_and(|w| w.ricarica);
                self.segna_leggera(u, w);
                self.segna_marziale(u, w);
                self.attacca(u, c, colpo);
                self.sull_orda(u, c, w);
            }
            "ira" => return self.si_infuria(u),
            "irruento" => return self.si_espone(u),
            "frenesia" => return self.colpo_frenetico(u, c),
            "fonte" => return self.fonte(u, az),
            "ispira" => return self.ispira(u, c),
            "voce_altrove" => return self.voce_altrove(u, c),
            "arti" => return self.altro_pugno(u, c),
            "raffica" => return self.raffica(u, az, c),
            "paziente" => return self.paziente(u),
            "passo_vento" => return self.passo_vento(u, az),
            "forma" => return self.si_trasforma(u, az),
            "torna" => return self.torna_in_se(u),
            "spingi" | "atterra" | "afferra" => return self.di_forza(u, az, c),
            "lascia" => return self.lascia(u, c),
            "salta" => return self.salta(u, az),
            "aiuto" => return self.aiuta(u, c),
            "sveglia" => return self.scuote(u, c),
            "preparati" => return self.si_prepara(u, az),
            "seconda_mano" => return self.con_la_seconda(u, c),
            "magia" => return self.lancia(u, az, c),
            "scatto" => {
                let magia = self.ha_effetto(u, "ritirata_rapida") && self.az(u).bonus > 0;
                let adrenalina = !magia && self.adrenalina(u);
                let bonus = magia || adrenalina;
                if !bonus {
                    self.serve_azione(u)?;
                }
                if self.solo_prova {
                    return Ok(());
                }
                let a = self.az_mut(u);
                if bonus {
                    a.bonus -= 1;
                } else {
                    a.azione -= 1;
                }
                self.scatta(u);
                if adrenalina {
                    let n = self.unita[u].ris("adrenalina") - 1;
                    self.unita[u].metti_ris("adrenalina", n);
                    self.temporanei(u, 2, "Scarica di adrenalina");
                }
            }
            "schiva" => {
                self.serve_azione(u)?;
                if self.solo_prova {
                    return Ok(());
                }
                self.az_mut(u).azione -= 1;
                self.unita[u].cond.schiva = true;
                self.scrivi(format!("{nome} si mette sulla difensiva: chi l’attacca ha svantaggio."));
            }
            "disimpegno" | "nascondi" => return self.svicola(u, az.t == "nascondi"),
            "mani" => {
                self.serve_azione(u)?;
                if self.unita[u].ris("mani") == 0 {
                    return no("Non hai più punti da dare.");
                }
                let Some(c) = c.filter(|c| self.unita[*c].lato == Lato::G && accanto(self, *c) && !self.oltre_ogni_cura(*c)) else { return no("Serve un compagno accanto.") };
                let n = self.punti_mani(u, c, az)?;
                if self.solo_prova {
                    return Ok(());
                }
                self.az_mut(u).azione -= 1;
                let restano = self.unita[u].ris("mani") - n;
                self.unita[u].metti_ris("mani", restano);
                self.cura(c, n);
                let chi = if c == u { "se stessa".into() } else { self.nome(c) };
                self.scrivi(format!("{nome} impone le mani su {chi}: {n} punti ferita."));
            }
            "vento" => {
                if self.az(u).bonus < 1 {
                    return no(FATTO_BONUS);
                }
                if self.unita[u].ris("vento") == 0 {
                    return no("Già usato: serve un riposo.");
                }
                if self.solo_prova {
                    return Ok(());
                }
                self.unita[u].metti_ris("vento", 0);
                self.az_mut(u).bonus -= 1;
                let n = self.rng.dado(10) + self.unita[u].scheda.liv;
                self.cura(u, n);
                self.scrivi(format!("{nome} riprende fiato: {n} punti ferita."));
            }
            "pozione" => {
                self.serve_azione(u)?;
                if self.unita[u].cond.forma.is_some() {
                    return no("In forma di bestia non può.");
                }
                if self.pozioni <= 0 {
                    return no("Non avete pozioni.");
                }
                let d = if az.a.is_some() { c } else { Some(u) };
                let Some(d) = d.filter(|d| self.unita[*d].lato == Lato::G && accanto(self, *d) && !self.oltre_ogni_cura(*d)) else { return no("Serve un compagno accanto.") };
                if self.unita[d].pf >= self.unita[d].scheda.pf_max {
                    return no("Non ha ferite.");
                }
                if self.solo_prova {
                    return Ok(());
                }
                self.pozioni -= 1;
                self.az_mut(u).azione -= 1;
                let n = self.rng.tira(POZIONE, false);
                self.cura(d, n);
                let su = if d == u { String::new() } else { format!(" su {}", self.unita[d].nome) };
                self.scrivi(format!("{nome} usa una pozione{su}: {n} punti ferita."));
            }
            "usa" => return self.usa(u, az, c),
            "ritirata" => return self.si_ritira(u),
            "libera" => {
                self.serve_azione(u)?;
                if !self.fermato(u) {
                    return no("Non è trattenuto.");
                }
                if self.solo_prova {
                    return Ok(());
                }
                self.az_mut(u).azione -= 1;
                // prima la rete, poi i rampicanti, poi le mani di qualcuno
                if let Some(da) = self.unita[u].cond.afferrato.filter(|_| !self.trattenuto(u)) {
                    self.divincola(u, da as usize);
                    return Ok(());
                }
                let rete = self.unita[u].cond.trattenuto;
                let rami = self.effetto_su(u, "intralciare");
                let cd = if rete { 12 } else { rami.map_or(12, |i| self.effetti[i].cd) };
                let r = self.d20_di(u, self.di_prova(u, true));
                let tot = r.n + self.unita[u].scheda.modif(FOR) + self.unita[u].scheda.factotum();
                let (ok, tot) = self.prova(u, r, tot, cd, "Forza");
                if ok && rete {
                    self.unita[u].cond.trattenuto = false;
                } else if let Some(i) = rami.filter(|_| ok) {
                    self.togli_da(i, u);
                }
                let cosa = if rete { "la rete" } else { "i rampicanti" };
                self.scrivi(format!("{nome} strattona {cosa}: {tot} contro {cd}. {}", if ok { "Si libera." } else { "Resta impigliato." }));
            }
            "soccorri" => {
                self.serve_azione(u)?;
                let serve = |c: &usize| {
                    let v = &self.unita[*c];
                    v.lato == Lato::G && v.pf <= 0 && !self.oltre_ogni_cura(*c) && !v.stabile()
                };
                let Some(c) = c.filter(serve) else { return no("Non ha bisogno di soccorso.") };
                if !accanto(self, c) {
                    return no("Devi essere accanto.");
                }
                if self.solo_prova {
                    return Ok(());
                }
                self.az_mut(u).azione -= 1;
                let r = self.d20_di(u, self.di_prova(u, false));
                let tot = r.n + self.unita[u].scheda.bonus_abilita("medicina").unwrap_or(0);
                let (ok, tot) = self.prova(u, r, tot, 10, "Medicina");
                if ok {
                    self.unita[c].stabile = Some(true);
                    self.unita[c].morte = Forse::Nullo;
                }
                self.scrivi(format!("{nome} soccorre {}: {tot} contro 10. {}", self.unita[c].nome, if ok { "È fuori pericolo." } else { "Non basta." }));
            }
            "impeto" => {
                if self.unita[u].ris("impeto") == 0 {
                    return no("Già usata: serve un riposo.");
                }
                if self.solo_prova {
                    return Ok(());
                }
                self.unita[u].metti_ris("impeto", 0);
                self.az_mut(u).azione += 1;
                self.scrivi(format!("{nome} trova il tempo per un’altra azione."));
            }
            "punisci" if !self.unita[u].scheda.punizione => return no("Non è una sua capacità."),
            "punisci" if self.solo_prova => {}
            "punisci" => self.unita[u].punisci = Some(self.unita[u].punisci != Some(true)),
            _ => return no("Azione sconosciuta."),
        }
        Ok(())
    }
    /// Quanti punti dare con le mani, o perché no.
    pub(crate) fn punti_mani(&self, u: usize, c: usize, az: &Azione) -> Result<i32, String> {
        let v = &self.unita[c];
        let n = self.unita[u].ris("mani").min(v.scheda.pf_max - v.pf).min(az.n.filter(|n| *n != 0).unwrap_or(99));
        if n < 1 { no("Non ha ferite.") } else { Ok(n) }
    }
    /// Smettere di concentrarsi non costa niente.
    pub(crate) fn smetti_apposta(&mut self, u: usize) -> Esito {
        if self.concentrato(u).is_none() {
            return no("Non si sta concentrando.");
        }
        if !self.solo_prova {
            self.smetti(u, " smette di concentrarsi");
        }
        Ok(())
    }
    /// Accende o spegne una reazione che parte da sola.
    pub(crate) fn accendi_reazione(&mut self, u: usize, az: &Azione) -> Esito {
        if let Some(i) = &az.id {
            self.prepara_metamagia(u, i)?;
            if &**i == "rimbombo" {
                self.prepara_rimbombo(u)?;
            }
        }
        if az.id.as_ref().is_some_and(|i| self.accendi_dote(u, i)) {
            return Ok(());
        }
        let Some(m) = az.id.as_ref().filter(|i| self.unita[u].scheda.conosce(i)).and_then(|i| magia(i)).filter(|m| m.genere == Genere::Reazione) else { return no("Non ha questa reazione.") };
        if self.solo_prova {
            return Ok(());
        }
        let l = &mut self.unita[u].spente;
        if l.contains(&m.id) {
            l.retain(|i| *i != m.id);
        } else {
            l.push(m.id.clone());
        }
        Ok(())
    }
    pub(crate) fn bacca_per(&self, u: usize) -> Esito {
        if self.bacche <= 0 {
            return no("Non avete bacche.");
        }
        if self.unita[u].pf >= self.unita[u].scheda.pf_max {
            return no("Non ha ferite.");
        }
        Ok(())
    }
    pub(crate) fn mangia_bacca(&mut self, u: usize) {
        self.bacche -= 1;
        self.scrivi(format!("{} mangia una bacca: 1 punto ferita.", self.unita[u].nome));
        self.cura(u, 1);
    }
    /// Scrive l'evento di una prova contro una difficoltà. Se manca poco, Guida aggiunge il suo dado.
    pub(crate) fn prova(&mut self, u: usize, r: D20, tot: i32, contro: i32, nome: &str) -> (bool, i32) {
        let (mut r, mut tot) = (r, tot);
        loop {
            tot += self.dadino(u, "guida", contro - tot);
            tot += self.ispirazione(u, contro - tot);
            let prima = r.n;
            if !self.eroica(u, &mut r, contro - tot + prima) {
                break;
            }
            tot += r.n - prima;
        }
        let n = r.n;
        let ok = tot >= contro;
        self.ev.push(Evento::D20 { id: self.unita[u].id.clone(), n, v: None, bonus: None, tot: Some(tot), contro: Some(contro), ok: Some(ok), nome: nome.into() });
        (ok, tot)
    }
    /// Disimpegno e nascondersi: chi è svelto li fa come azione bonus.
    fn svicola(&mut self, u: usize, nascondi: bool) -> Esito {
        let scheda = self.unita[u].scheda.clone();
        let bonus = (scheda.fuga || scheda.azione_scaltra) && self.az(u).bonus != 0;
        if if bonus { self.az(u).bonus < 1 } else { self.az(u).azione < 1 } {
            return no(if bonus { FATTO_BONUS } else { FATTA });
        }
        let qui = self.unita[u].pos;
        if nascondi && self.luce(qui) == 2 && !self.dietro_a_qualcuno(u) && self.nemici(u).any(|n| self.vede(n, qui) && self.copertura(self.unita[n].pos, qui) < 5) {
            return no("Un nemico ti vede bene: serve un riparo o la penombra.");
        }
        if self.solo_prova {
            return Ok(());
        }
        let a = self.az_mut(u);
        if bonus {
            a.bonus -= 1;
        } else {
            a.azione -= 1;
        }
        let nome = self.nome(u);
        if !nascondi {
            self.unita[u].cond.disimpegno = true;
            self.scrivi(format!("{nome} si disimpegna: può allontanarsi senza subire attacchi."));
            return Ok(());
        }
        // la cotta di maglia dà svantaggio (SRD pp. 69-70)
        // il mantello elfico aiuta chi si nasconde e confonde chi lo cerca (SRD p. 266)
        let mantello = scheda.fissi.get("portati").and_then(Value::as_array).is_some_and(|l| l.iter().any(|x| x == "sp_mantello"));
        let r = self.d20_di(u, (self.di_prova(u, false).min(0) - scheda.metallo as i32).max(-1) + self.di_prova(u, false).max(0) + mantello as i32);
        let tot = r.n + scheda.modif(DES) + if scheda.volte("furtivita") > 0 { scheda.volte("furtivita") * scheda.competenza() } else { scheda.factotum() } + self.senza_tracce(u);
        // contro la Percezione passiva più alta (SRD p. 88)
        let cd = self.nemici(u).filter_map(|n| self.unita[n].scheda.passivo("percezione")).max().unwrap_or(8).max(8) - if mantello { 5 } else { 0 };
        let (ok, tot) = self.prova(u, r, tot, cd, "Furtività");
        if ok {
            self.unita[u].cond.nascosto = true;
        }
        self.scrivi(format!("{nome} prova a nascondersi: {tot} contro {cd}. {}", if ok { "Sparito." } else { "Lo vedono." }));
        Ok(())
    }
    fn usa(&mut self, u: usize, az: &Azione, c: Option<usize>) -> Esito {
        let qui = self.unita[u].pos;
        if let Some(o) = self.cosa_da_usare(az) {
            let svelto = self.mani_veloci(u);
            if !svelto {
                self.serve_azione(u)?;
            }
            if self.cose[o].effetto.is_none() {
                return no("Non ora: c’è uno scontro in corso.");
            }
            if dist(qui, self.cose[o].pos) > 1 {
                return no("Devi essere accanto.");
            }
            if self.solo_prova {
                return Ok(());
            }
            self.spendi_mano(u, svelto);
            return self.adopera(u, o);
        }
        let Some(c) = c.filter(|c| self.unita[*c].lato == Lato::C && !self.unita[*c].via()) else { return no("Non c’è niente da usare.") };
        self.mette_in_salvo(u, c)
    }
    /// Una cosa che in battaglia fa qualcosa: il banco di pentole.
    pub(crate) fn adopera(&mut self, u: usize, o: usize) -> Esito {
        if self.adopera_del_campo(u, o) {
            return Ok(());
        }
        self.cose[o].fatto = Some(true);
        let cosa = self.cose[o].clone();
        self.segni.insert(cosa.id.to_string(), 1.into());
        if cosa.effetto.as_deref() == Some("rumore") {
            for n in self.nemici(u).collect::<Vec<_>>() {
                if self.unita[n].scheda.ia == crate::schede::Ia::Annegato || self.sente_il_rumore() {
                    self.unita[n].cond.rumore = Forse::C(cosa.pos);
                }
            }
        }
        self.scrivi(cosa.testo.as_deref().unwrap_or("").to_string());
        Ok(())
    }
    pub(crate) fn cosa_da_usare(&self, az: &Azione) -> Option<usize> {
        let id = az.cosa.as_ref()?;
        self.cose.iter().position(|q| q.id == *id && !q.fatto())
    }
}
