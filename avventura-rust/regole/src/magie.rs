//! Lanciare incantesimi: controlli, bersagli, aree, effetti. Le pagine sono quelle della SRD 5.1 italiana.
use crate::azioni::{no, FATTA, FATTO_BONUS};
use crate::colpi::Colpo;
use crate::dadi::Dadi;
use crate::griglia::{dist, p, P};
use crate::schede::{magia, vero, Chi, Genere, Magia, Sagoma, DES, INT, NOMI_CAR};
use crate::stato::*;
use crate::Esito;

const NUMERI: [&str; 12] = ["", "un", "due", "tre", "quattro", "cinque", "sei", "sette", "otto", "nove", "dieci", "undici"];

/// Dominio della Vita: 2 + il livello dello slot (SRD p. 18). La scheda tiene il conto del 1° livello, cioè 3;
/// i 2 del Dominio della Fornace di Hilde, che è nostro, restano fissi.
pub fn cura_in_piu(scheda: i32, piu: i32) -> i32 {
    scheda + if scheda >= 3 { piu } else { 0 }
}

impl Battaglia {
    /// Livelli dello slot oltre il minimo: quello scelto, o il più basso che ha.
    pub fn livelli_in_piu(&self, u: usize, m: &Magia, slot: Option<i32>) -> i32 {
        if m.liv < 1 { 0 } else { slot.or(self.unita[u].slot_per(m.liv)).map_or(0, |s| s - m.liv).max(0) }
    }
    /// Fra quali slot scegliere: vuoto se non cambierebbe niente.
    pub fn slot_da_scegliere(&self, u: usize, m: &Magia) -> Vec<i32> {
        let l: Vec<i32> = (m.liv.max(1)..=9).filter(|s| self.unita[u].slot(*s) > 0).collect();
        if m.cresce() && l.len() > 1 { l } else { vec![] }
    }
    /// Quanti bersagli al massimo, con lo slot scelto o il più basso.
    pub fn bersagli_di(&self, u: usize, m: &Magia, slot: Option<i32>) -> usize {
        if m.raggi && m.liv == 0 {
            return if self.unita[u].scheda.liv >= 5 { 2 } else { 1 };
        }
        m.quanti(self.livelli_in_piu(u, m, slot))
    }
    /// Perché l'incantesimo non farebbe niente a `c`, anche se è a tiro. Vale per il lancio e per l'anteprima.
    pub(crate) fn inutile(&self, u: usize, m: &Magia, c: usize) -> Option<&'static str> {
        let v = &self.unita[c];
        let s = &v.scheda;
        match m.genere {
            Genere::Cura if &*m.id == "preghiera_guarigione" => return (!self.unita.iter().any(|v| self.puo_pregare_per(v))).then_some("Nessuno ha ferite."),
            Genere::Cura if v.pf >= s.pf_max => return Some("Non ha ferite."),
            Genere::Cura if self.senza_cure(c) => return Some("Per ora non può essere curato."),
            Genere::Armatura if !s.senza_armatura && !s.doti.gratis(&m.id) || v.cond.armata => return Some("Non serve a chi porta già un’armatura."),
            Genere::Stabilizza if v.pf > 0 || v.stabile() || !v.eroe() => return Some("Non ha bisogno di soccorso."),
            Genere::Attacco | Genere::Ts | Genere::Dardi if s.immune.contains(&m.tipo) => return Some("È immune."),
            Genere::Effetto if self.ha_effetto(c, &m.id) => return Some("Ce l’ha già."),
            _ => {}
        }
        match &*m.id {
            "luce" if !self.buio => Some("Qui c’è già luce."),
            "risata_incontenibile" if s.car[INT] <= 4 => Some("Non funziona su chi ha Intelligenza 4 o meno."),
            "amicizia_animali" if &*s.natura != "bestia" || s.car[INT] >= 4 => Some("Funziona solo sulle bestie."),
            "charme_persone" if &*s.natura != "umanoide" => Some("Funziona solo sugli umanoidi."),
            "comando" if s.non_morto => Some("Non funziona sui non morti."),
            "comando" if !s.capisce => Some("Non capisce gli ordini."),
            "blocca_persone" if &*s.natura != "umanoide" => Some("Funziona solo sugli umanoidi."),
            "cecita_sordita" if s.immune_a("accecato") || self.accecato(c) => Some("Non avrebbe effetto."),
            "randello_incantato" if !self.unita[u].scheda.armi.iter().any(|w| w.legno) => Some("Serve un randello o un bastone."),
            _ => None,
        }
    }
    /// Le luci danzanti accese, o il marchio di chi è già caduto: si spostano con un'azione bonus, senza slot.
    pub fn da_spostare(&self, u: usize, m: &Magia) -> Option<usize> {
        let i = self.effetti.iter().position(|e| e.di == u as u32 && e.m.id == m.id)?;
        match &*m.id {
            "luci_danzanti" | "arma_spirituale" | "bagliore_lunare" => Some(i),
            "marchio_cacciatore" if self.effetti[i].su.iter().all(|c| !self.unita[*c as usize].vivo()) => Some(i),
            _ => None,
        }
    }
    /// Il round del prossimo turno di `c`.
    pub(crate) fn prossimo_turno(&self, c: usize) -> i32 {
        let dove = self.ordine.as_ref().and_then(|l| l.iter().position(|i| *i == c as u32));
        if dove > self.t { self.round } else { self.round + 1 }
    }

    /// I dardi accettano `bersagli`, un id per dardo; con il solo `a` vanno tutti lì. Chi prende più creature ne vuole una per volta.
    pub(crate) fn lancia(&mut self, u: usize, az: &Azione, mut c: Option<usize>) -> Esito {
        if self.unita[u].cond.forma.is_some() {
            return no("In forma di bestia non può lanciare incantesimi.");
        }
        let Some(m) = az.id.as_ref().filter(|i| self.unita[u].scheda.conosce(i)).and_then(|i| magia(i)) else { return no("Non conosci questo incantesimo.") };
        match m.genere {
            Genere::Reazione => return no("Parte da solo quando serve."),
            Genere::Scena => return no("Si lancia dalla scheda, fuori dalla mappa."),
            Genere::Cura if &*m.id == "preghiera_guarigione" && self.fase == Fase::Battaglia => return no("Ci vogliono dieci minuti: si lancia fuori dagli scontri."),
            _ => {}
        }
        if let Some(l) = &az.bersagli {
            if !(m.genere == Genere::Dardi || m.raggi || m.numero > 0) || l.is_empty() {
                return no("Bersagli non validi.");
            }
            c = self.trova(&l[0]);
            if c.is_none() {
                return no(if m.chi == Some(Chi::Amici) { "Scegli un compagno." } else { "Scegli un nemico." });
            }
        }
        if m.chi == Some(Chi::Se) {
            c = Some(u);
        }
        let sposta = self.da_spostare(u, m);
        let rapido = sposta.is_none() && self.rapido(u, m);
        let bonus = m.bonus || (sposta.is_some() && &*m.id != "bagliore_lunare") || rapido; // il bagliore lunare si sposta con l'azione
        let a = self.az(u);
        if if bonus { a.bonus < 1 } else { a.azione < 1 } {
            return no(if bonus { FATTO_BONUS } else { FATTA });
        }
        if self.soffio_finito(u, m) {
            return no(if &*m.id == "mano_luce" { "Già usata: serve un riposo lungo." } else { "Già usato: serve un riposo." });
        }
        let gratis = self.unita[u].scheda.doti.gratis(&m.id);
        if let Some(e) = c.and_then(|c| self.vieta_dote(u, m, c)) {
            return no(e);
        }
        let mut slot = None;
        if sposta.is_none() {
            if !bonus && m.liv > 0 && a.magia_bonus {
                return no("Dopo un incantesimo bonus puoi lanciare solo un trucchetto.");
            }
            if bonus && a.magia_piena {
                return no("In questo turno hai già lanciato un incantesimo con slot.");
            }
            slot = if m.liv > 0 && !gratis { self.unita[u].slot_per(m.liv) } else { None };
            if m.liv > 0 && !gratis && slot.is_none() {
                return no("Non hai più slot.");
            }
            // un incantesimo si può lanciare con uno slot più alto (SRD p. 115)
            if let Some(s) = az.slot.filter(|_| m.liv > 0 && !gratis) {
                if !(m.liv..=9).contains(&s) || self.unita[u].slot(s) < 1 {
                    return no("Non hai uno slot di quel livello.");
                }
                slot = Some(s);
            }
        }
        if m.genere == Genere::Mano {
            return self.mano(u, m, az, slot);
        }
        let da = self.unita[u].pos;
        let q = c.map(|c| self.unita[c].pos).or(az.punto()).unwrap_or(da);
        if let Some(e) = self.impedimento_magia(u, m, q) {
            return no(format!("{e}."));
        }
        // la fiamma si può anche tenere in mano
        let in_mano = &*m.id == "produrre_fiamma" && c == Some(u);
        let lato = self.unita[u].lato;
        let piu = slot.map_or(0, |s| s - m.liv);
        let mut scelti: Vec<usize> = vec![];
        if in_mano {
            if self.ha_effetto(u, &m.id) {
                return no("Ce l’hai già in mano.");
            }
        } else if let Some(chi) = m.chi {
            let amici = chi != Chi::Nemici;
            let manca = if amici { "Scegli un compagno." } else { "Scegli un nemico." };
            let quanti = if m.genere == Genere::Dardi { (m.numero + piu) as usize } else { self.bersagli_di(u, m, slot) };
            let l: Vec<Option<usize>> = match &az.bersagli {
                Some(l) => l.iter().map(|i| self.trova(i)).collect(),
                None if m.genere == Genere::Dardi || m.raggi => vec![c; quanti],
                None => vec![c],
            };
            if m.genere == Genere::Dardi && l.len() != quanti {
                return no(format!("I dardi sono {quanti}: scegli un bersaglio per ciascuno."));
            }
            if l.len() > quanti {
                return no(if quanti == 1 { "Un bersaglio solo.".into() } else { format!("Al massimo {quanti} bersagli.") });
            }
            for v in l {
                let buono = |v: &usize| {
                    let v = &self.unita[*v];
                    if amici { v.lato == lato && !v.morto() && v.occupa() } else { v.lato != lato && v.lato != Lato::C && v.vivo() }
                };
                let Some(c) = v.filter(buono) else { return no(manca) };
                let v = &self.unita[c];
                if scelti.contains(&c) && m.genere != Genere::Dardi && !m.raggi {
                    return no("Scegli bersagli diversi.");
                }
                // il primo è già stato guardato
                if let Some(e) = Some(v).filter(|v| v.pos != q).and_then(|v| self.impedimento_magia(u, m, v.pos)) {
                    let mut e = e.chars();
                    let prima = e.next().map(|c| c.to_lowercase().to_string()).unwrap_or_default();
                    return no(format!("{}: {prima}{}.", v.nome, e.as_str()));
                }
                if &*m.id == "fiotto_acido" && scelti.iter().any(|d| dist(self.unita[*d].pos, v.pos) > 1) {
                    return no("I due bersagli devono essere vicini tra loro.");
                }
                if let Some(e) = self.inutile(u, m, c) {
                    return no(if az.bersagli.as_ref().is_some_and(|l| l.len() > 1) { format!("{}: {e}", v.nome) } else { e.to_string() });
                }
                scelti.push(c);
            }
        }
        if m.forma.is_some_and(Sagoma::da_chi_lancia) && q == da {
            return no("Scegli una direzione.");
        }
        let area = m.forma.map(|_| self.area_con(u, m, q, piu));
        if matches!(m.genere, Genere::Zona | Genere::Luci) && area.as_ref().is_some_and(Vec::is_empty) {
            return no("Lì non c’è posto.");
        }
        if m.genere == Genere::Acqua && !area.iter().flatten().any(|q| self.nebbia.binary_search(&(self.forma.k(*q) as u32)).is_ok()) {
            return no("Lì non c’è nebbia da disperdere.");
        }

        if m.genere == Genere::Passo && (self.forma.blocca(q) || self.chi_e(q).is_some()) {
            return no("Lì non c’è posto.");
        }
        if m.id.as_ref() == "scacciare_sacrileghi" {
            scelti = self.da_scacciare(u);
            if scelti.is_empty() {
                return no("Qui vicino non ci sono non morti.");
            }
        }

        // da qui in poi l'incantesimo parte
        if self.solo_prova {
            return Ok(());
        }
        if rapido {
            self.usa_metamagia(u, "rapido");
        }
        let lontano = scelti.iter().map(|c| self.unita[*c].pos).chain([q]).map(|q| dist(da, q)).max().unwrap_or(0);
        if m.gittata > 0 && lontano > m.gittata {
            self.usa_metamagia(u, "distante");
        }
        let mut colpi: Vec<(usize, i32)> = vec![]; // chi è stato ferito da dardi o raggi, e quante volte
        self.paga(u, bonus, slot);
        if slot.is_none() {
            self.paga_dote(u, m);
        }
        let per_ciascuno = m.genere == Genere::Dardi || scelti.len() > 1;
        self.ev.push(Evento::Magia {
            id: self.unita[u].id.clone(),
            magia: m.id.clone(),
            x: q.x,
            y: q.y,
            area: area.as_ref().map(|l| l.iter().map(|q| [q.x, q.y]).collect()),
            a: c.map(|c| self.unita[c].id.clone()),
            bersagli: per_ciascuno.then(|| scelti.iter().map(|v| self.unita[*v].id.clone()).collect()),
        });
        if m.liv > 0 && &*m.id != "invisibilita" {
            self.si_mostra(u);
        }
        if let Some(i) = sposta.filter(|_| &*m.id != "arma_spirituale") {
            self.scrivi(format!("{} sposta {}.", self.unita[u].nome, m.nome_minuscolo));
            self.effetti[i].su = scelti.iter().map(|c| *c as u32).collect();
            self.effetti[i].zona = area.unwrap_or_default();
            self.rifai_zone();
            return Ok(());
        }
        let scheda = self.unita[u].scheda.clone();
        let nome = self.unita[u].nome.clone();
        let mut f = m.dado;
        if m.liv == 0 {
            // un trucchetto cresce al livello 5: un dado in più, o un raggio in più
            if scheda.liv >= 5 && f.n == 1 && !m.raggi {
                f.n = 2;
            }
        } else {
            f.n += piu * if matches!(m.genere, Genere::Sonno | Genere::Colori) { 2 } else { !m.raggi as i32 };
        }
        match m.genere {
            Genere::Attacco if in_mano => {
                self.metti_effetto(Effetto::nuovo(m, u, vec![u as u32], self.scade(m)));
                self.scrivi(format!("{nome} tiene una fiamma nel palmo della mano: fa luce."));
            }
            Genere::Attacco => {
                for c in scelti {
                    if !self.unita[c].vivo() || !self.unita[u].vivo() {
                        continue;
                    }
                    let colpo = Colpo {
                        nome: m.nome_minuscolo.clone(),
                        bonus: scheda.bonus_incantesimi(),
                        dado: f,
                        mod_danno: scheda.danno_in_piu(m),
                        tipo: m.tipo.clone(),
                        lontano: Some(!m.mischia),
                        oltre: false,
                        arma: None,
                        magia: Some(m),
                        reazione: false,
                        nota: "",
                        piu: None,
                    };
                    let prima = self.vita(c);
                    self.attacca(u, c, colpo);
                    if self.vita(c) < prima {
                        match colpi.iter_mut().find(|q| q.0 == c) {
                            Some(q) => q.1 += 1,
                            None => colpi.push((c, 1)),
                        }
                    }
                }
                if &*m.id == "arma_spirituale" && sposta.is_none() {
                    self.metti_effetto(Effetto::nuovo(m, u, vec![u as u32], self.scade(m)));
                }
                if &*m.id == "produrre_fiamma" {
                    // chi la scaglia non ce l'ha più in mano
                    if let Some(i) = self.effetto_su(u, &m.id) {
                        self.togli_effetto(i);
                    }
                }
            }
            Genere::Dardi => {
                // si tira tutto prima, poi i danni arrivano insieme, sommati per bersaglio
                let mut per: Vec<(usize, usize, i32)> = vec![];
                for v in scelti {
                    let n = self.rng.tira(m.dado, false);
                    match per.iter_mut().find(|q| q.0 == v) {
                        Some(q) => (q.1, q.2) = (q.1 + 1, q.2 + n),
                        None => per.push((v, 1, n)),
                    }
                }
                let detto = |(i, (v, n, danni)): (usize, &(usize, usize, i32))| {
                    let quanti = if i > 0 && *n == 1 { "uno".into() } else { NUMERI.get(*n).map_or_else(|| n.to_string(), |t| t.to_string()) };
                    let dardi = if i > 0 { "" } else if *n > 1 { " dardi" } else { " dardo" };
                    format!("{quanti}{dardi} su {}: {danni} danni", self.unita[*v].nome)
                };
                let detto = per.iter().enumerate().map(detto).collect::<Vec<_>>().join("; ");
                self.scrivi(format!("{nome} lancia {}: {detto}.", m.nome_minuscolo));
                for (v, quanti, n) in per {
                    let prima = self.vita(v);
                    self.ferisci(v, n, &m.tipo, false);
                    if self.vita(v) < prima {
                        colpi.push((v, quanti as i32));
                    }
                }
            }
            Genere::Passo => self.passa_oltre(u, q),
            Genere::Cura if &*m.id == "preghiera_guarigione" => self.prega(u, m, f, piu),
            Genere::Cura => {
                let mano = &*m.id == "mano_luce";
                let n = if mano { self.rng.tira(m.dado, false) + crate::stirpe::mano_luce(&scheda) } else { self.rng.tira(f, false) + scheda.modif(scheda.inc_car) + cura_in_piu(scheda.cura_piu, piu + m.liv - 1) };
                self.cura(scelti[0], n);
                let chi = self.su_chi(u, scelti[0]);
                self.scrivi(if mano { format!("{nome} posa una mano di luce su {chi}: {n} punti ferita.") } else { format!("{nome} lancia {} su {chi}: {n} punti ferita.", m.nome_minuscolo) });
            }
            Genere::Armatura => {
                let c = scelti[0];
                self.arma_di_magia(c);
                self.scrivi(format!("{} è avvolto da un’armatura invisibile: Classe Armatura {}.", self.unita[c].nome, self.unita[c].ca));
            }
            Genere::Sonno => {
                let presi = self.presi(u, false, &area.unwrap_or_default());
                self.addormenta(&nome, m, presi, f);
            }
            Genere::Ts => self.investe(u, m, q, scelti, f),
            Genere::Area => {
                let presi = self.presi(u, m.forma.is_some_and(Sagoma::da_chi_lancia), &area.unwrap_or_default());
                self.investe(u, m, q, presi, f);
            }
            Genere::Effetto => self.lascia_effetto(u, m, scelti),
            Genere::Colori => {
                let presi = self.presi(u, true, &area.unwrap_or_default());
                self.abbaglia(u, m, presi, f);
            }
            Genere::Temporanei => {
                let n = self.rng.tira(m.dado, false) + piu * 5;
                let ora = self.unita[u].temp.unwrap_or(0).max(n);
                self.unita[u].temp = Some(ora);
                self.scrivi(format!("{nome} lancia {}: {ora} punti ferita temporanei.", m.nome_minuscolo));
            }
            Genere::Zona | Genere::Luci => self.stendi(u, m, area.unwrap_or_default()),
            Genere::Stabilizza => {
                let v = &mut self.unita[scelti[0]];
                v.stabile = Some(true);
                v.morte = Forse::Nullo;
                let chi = v.nome.clone();
                self.scrivi(format!("{nome} tocca {chi}: è fuori pericolo."));
            }
            Genere::Fiuto => {
                self.scrivi(format!("{nome} lancia {}.", m.nome_minuscolo));
                self.metti_effetto(Effetto::nuovo(m, u, vec![], self.scade(m)));
            }
            Genere::Bacche => {
                self.bacche += m.numero;
                self.scrivi(format!("{nome} crea {} bacche: ognuna ridà 1 punto ferita.", m.numero));
            }
            Genere::Acqua => {
                let via = area.unwrap_or_default();
                for e in self.effetti.iter_mut().filter(|e| &*e.m.id == "nube_nebbia") {
                    e.zona.retain(|q| !via.contains(q));
                }
                while let Some(i) = self.effetti.iter().position(|e| &*e.m.id == "nube_nebbia" && e.zona.is_empty()) {
                    self.togli_effetto(i);
                }
                self.rifai_zone();
                self.scrivi(format!("{nome} fa cadere la pioggia: lì la nebbia sparisce."));
            }
            Genere::Mano | Genere::Reazione | Genere::Scena => {}
        }
        if slot.is_some() {
            self.rimbomba(u, &colpi);
        }
        Ok(())
    }
    fn paga(&mut self, u: usize, bonus: bool, slot: Option<i32>) {
        let a = self.az_mut(u);
        if bonus {
            a.bonus -= 1;
        } else {
            a.azione -= 1;
        }
        if let Some(s) = slot {
            if bonus {
                a.magia_bonus = true;
            } else {
                a.magia_piena = true;
            }
            self.spendi_slot(u, s);
        }
    }
    /// Quando finisce un incantesimo lanciato adesso. Fuori dagli scontri il tempo non si conta in round.
    fn scade(&self, m: &Magia) -> Option<i32> {
        (self.fase == Fase::Battaglia && m.durata < 600).then_some(self.round + m.durata)
    }
    fn su_chi(&self, u: usize, c: usize) -> String {
        if c == u { "se stessa".into() } else { self.unita[c].nome.to_string() }
    }
    /// Una mano spettrale (o un servitore) apre una porta, prende una cosa leggera o fa cadere qualcosa (SRD pp. 178 e 206).
    fn mano(&mut self, u: usize, m: &'static Magia, az: &Azione, slot: Option<i32>) -> Esito {
        if m.liv > 0 && self.fase == Fase::Battaglia {
            return no("Non combatte: si usa fuori dagli scontri.");
        }
        let Some(o) = self.cosa_da_usare(az) else { return no("Scegli una porta o un oggetto.") };
        if let Some(e) = self.mano_impedita(u, m, o) {
            return no(e);
        }
        if self.solo_prova {
            return Ok(());
        }
        self.paga(u, false, slot);
        let q = self.cose[o].pos;
        self.ev.push(Evento::Magia { id: self.unita[u].id.clone(), magia: m.id.clone(), x: q.x, y: q.y, area: None, a: None, bersagli: None });
        self.scrivi(format!("{} lancia {}.", self.unita[u].nome, m.nome_minuscolo));
        if self.fase == Fase::Battaglia { self.adopera(u, o) } else { self.prendi_o_apri(o) }
    }
    /// Perché la mano non può usare quella cosa.
    pub fn mano_impedita(&self, u: usize, m: &Magia, o: usize) -> Option<&'static str> {
        let (da, cosa) = (self.unita[u].pos, &self.cose[o]);
        let chiave = self.cose.iter().any(|c| c.serve.as_ref() == Some(&cosa.id));
        let chiusa = cosa.serve.as_ref().is_some_and(|s| !vero(self.segni.get(&**s)));
        let adatta = if self.fase == Fase::Battaglia { cosa.effetto.is_some() } else { cosa.finisce.is_none() && (cosa.apre || cosa.pozioni > 0 || chiave) };
        if chiusa {
            Some("È chiusa a chiave.")
        } else if !adatta {
            Some("Qui la mano non serve.")
        } else if dist(da, cosa.pos) > m.gittata {
            Some("Troppo lontano.")
        } else if !self.vede(u, cosa.pos) {
            Some("Non lo vedi.")
        } else {
            None
        }
    }

    /// Chi sta dentro un'area, in ordine di arrivo in campo.
    pub(crate) fn presi(&self, u: usize, cubo: bool, area: &[P]) -> Vec<usize> {
        let mut dentro = vec![0u64; self.forma.parole()];
        for q in area {
            let k = self.forma.k(*q);
            dentro[k / 64] |= 1 << (k % 64);
        }
        let sotto = |q: P| {
            let k = self.forma.k(q);
            dentro[k / 64] >> (k % 64) & 1 == 1
        };
        (0..self.unita.len()).filter(|i| self.unita[*i].occupa() && sotto(self.unita[*i].pos) && !(cubo && *i == u)).collect()
    }

    /// Perché il sonno lo salta, senza consumare punti ferita del tiro.
    pub(crate) fn non_si_addormenta(&self, c: usize) -> Option<&'static str> {
        let v = &self.unita[c];
        if v.scheda.non_morto || v.scheda.insonne || v.scheda.immune_a("affascinato") {
            return Some("È immune.");
        }
        v.cond.dorme().then_some("Dorme già.")
    }
    fn addormenta(&mut self, nome: &str, m: &Magia, mut presi: Vec<usize>, f: Dadi) {
        let tot = self.rng.tira(f, false);
        let mut n = tot;
        presi.retain(|i| self.unita[*i].pf > 0 && self.unita[*i].lato != Lato::C && self.non_si_addormenta(*i).is_none());
        presi.sort_by_key(|i| self.unita[*i].pf);
        let mut giu = vec![];
        for i in presi {
            let v = &mut self.unita[i];
            if v.pf <= n {
                n -= v.pf;
                v.cond.dorme = Some(10);
                giu.push((i, v.nome.to_string()));
            }
        }
        let nomi: Vec<&str> = giu.iter().map(|g| &*g.1).collect();
        let esito = match nomi.len() {
            0 => "nessuno si addormenta".into(),
            1 => format!("{} si addormenta", nomi[0]),
            _ => format!("{} si addormentano", nomi.join(", ")),
        };
        self.scrivi(format!("{nome} lancia {} ({tot} punti ferita): {esito}.", m.nome_minuscolo));
        for (i, _) in giu {
            self.butta_a_terra(i); // chi si sveglia deve rialzarsi (SRD p. 407)
            self.smetti(i, " perde la concentrazione");
        }
    }
    /// Spruzzo colorato: acceca dal più debole, finché bastano i punti ferita tirati (SRD p. 210).
    fn abbaglia(&mut self, u: usize, m: &'static Magia, mut presi: Vec<usize>, f: Dadi) {
        let tot = self.rng.tira(f, false);
        let mut n = tot;
        presi.retain(|i| {
            let v = &self.unita[*i];
            v.pf > 0 && v.lato != Lato::C && !v.cond.dorme() && !self.accecato(*i) && !v.scheda.immune_a("accecato")
        });
        presi.sort_by_key(|i| self.unita[*i].pf);
        let mut su = vec![];
        for i in presi {
            if self.unita[i].pf <= n {
                n -= self.unita[i].pf;
                su.push(i as u32);
            }
        }
        let nomi: Vec<&str> = su.iter().map(|i| &*self.unita[*i as usize].nome).collect();
        let esito = if nomi.is_empty() { "nessuno resta accecato".into() } else { format!("non vede più niente: {}", nomi.join(", ")) };
        self.scrivi(format!("{} lancia {} ({tot} punti ferita): {esito}.", self.unita[u].nome, m.nome_minuscolo));
        if !su.is_empty() {
            self.metti_effetto(Effetto::nuovo(m, u, su, self.scade(m)));
        }
    }
    /// Il punto da cui si guarda la copertura per i tiri salvezza su Destrezza.
    pub(crate) fn origine(&self, u: usize, m: &Magia, q: P) -> P {
        if m.forma.is_none_or(Sagoma::da_chi_lancia) { self.unita[u].pos } else { q }
    }
    pub(crate) fn copre(&self, u: usize, m: &Magia, q: P, v: usize) -> i32 {
        if m.ts == Some(DES) && !m.senza_copertura { self.copertura(self.origine(u, m, q), self.unita[v].pos) } else { 0 }
    }
    /// Tiri salvezza, danni e spinte di chi è preso da un incantesimo.
    pub(crate) fn investe(&mut self, u: usize, m: &'static Magia, q: P, presi: Vec<usize>, f: Dadi) {
        let (cd, base) = (self.unita[u].scheda.cd_di(m), self.tira_danni(u, Some(m), f, false));
        let come = if crate::classi::soffio(m) { "usa il" } else { "lancia" };
        self.scrivi(format!("{} {come} {}.", self.unita[u].nome, m.nome_minuscolo));
        let Some(ts) = m.ts else { return };
        if presi.iter().any(|v| self.nemico_di(u, *v)) {
            self.rompe_santuario(u);
        }
        let salvi = self.risparmiati(u, m, &presi);
        if !salvi.is_empty() {
            self.usa_metamagia(u, "preciso");
        }
        for v in presi {
            if self.unita[v].lato == Lato::C {
                self.ferisci(v, 1, &m.tipo, false);
                continue;
            }
            let qui = self.unita[u].pos;
            let s = crate::effetti::Salvezza { piu: self.copre(u, m, q, v), ..self.salvezza(v, m, Some(u), cd, 0) };
            let (ok, come) = if salvi.contains(&v) { (true, "superato, l’incantesimo lo risparmia".into()) } else { self.salva(v, s) };
            let n = if !ok { base } else if m.meta { base / 2 } else { 0 };
            let danni = if n != 0 { format!("{n} danni.") } else { "Niente danni.".into() };
            self.scrivi(format!("{}, tiro salvezza su {}: {come}. {danni}", self.unita[v].nome, NOMI_CAR[ts]));
            if n != 0 {
                self.ferisci(v, n, &m.tipo, false);
                self.abbatte(u, v);
            }
            if m.spinge > 0 && !ok && self.unita[v].vivo() {
                self.spingi(v, qui, m.spinge);
            }
            if &*m.id == "beffa_crudele" && !ok && self.unita[v].vivo() {
                self.a_fine_turno(u, m, v, cd);
            }
        }
    }
    /// Un effetto che finisce alla fine del prossimo turno di chi lo subisce.
    fn a_fine_turno(&mut self, u: usize, m: &'static Magia, v: usize, cd: i32) {
        let fine = Some(self.prossimo_turno(v));
        self.metti_effetto(Effetto { turno: v as u32, al_termine: true, cd, ..Effetto::nuovo(m, u, vec![v as u32], fine) });
    }
    /// Benedizioni, protezioni, maledizioni: resta su chi è scelto, se non supera il tiro salvezza.
    fn lascia_effetto(&mut self, u: usize, m: &'static Magia, scelti: Vec<usize>) {
        let scheda = self.unita[u].scheda.clone();
        let cd = scheda.cd();
        let nomi = scelti.iter().map(|c| if *c == u { "sé".to_string() } else { self.unita[*c].nome.to_string() }).collect::<Vec<_>>().join(", ");
        let detto = if m.chi == Some(Chi::Se) { String::new() } else { format!(" su {nomi}") };
        self.scrivi(format!("{} lancia {}{detto}.", self.unita[u].nome, m.nome_minuscolo));
        if m.conc {
            self.smetti(u, " cambia incantesimo");
        }
        let mut su = vec![];
        for v in scelti {
            if let Some(ts) = m.ts {
                // contro chi sta combattendo lo charme è più difficile (SRD p. 141)
                let favore = (&*m.id == "charme_persone" && self.fase == Fase::Battaglia) as i32;
                let (ok, come) = self.salva(v, self.salvezza(v, m, Some(u), cd, favore));
                self.scrivi(format!("{}, tiro salvezza su {}: {come}. {}", self.unita[v].nome, NOMI_CAR[ts], if ok { "Resiste." } else { "Non resiste." }));
                if ok {
                    continue;
                }
            }
            su.push(v as u32);
        }
        if su.is_empty() {
            return;
        }
        let mut e = Effetto { cd, ..Effetto::nuovo(m, u, su.clone(), self.scade(m)) };
        match &*m.id {
            "comando" => {
                for v in su {
                    self.a_fine_turno(u, m, v as usize, cd);
                }
                return;
            }
            "colpo_accurato" => e.al_termine = true,
            "eroismo" => e.piu = scheda.modif(scheda.inc_car).max(0),
            "blocca_persone" => {
                for v in su {
                    self.smetti(v as usize, " perde la concentrazione");
                }
            }
            "risata_incontenibile" => {
                for v in su {
                    self.butta_a_terra(v as usize);
                    self.smetti(v as usize, " perde la concentrazione");
                }
            }
            "ritirata_rapida" => {
                self.metti_effetto(e);
                return self.scatta(u);
            }
            _ => {}
        }
        self.metti_effetto(e);
    }
    /// Il movimento in più di uno scatto.
    pub(crate) fn scatta(&mut self, u: usize) {
        let piu = (self.velocita(u) - if self.unita[u].cond.lento.is_some() { 2 } else { 0 }).max(0);
        let a = self.az_mut(u);
        a.mov += piu;
        a.scatto = true;
        self.scrivi(format!("{} scatta.", self.unita[u].nome));
    }
    /// Unto, nebbia, rampicanti, luci: ciò che resta sul terreno, e chi ci si trova in mezzo.
    fn stendi(&mut self, u: usize, m: &'static Magia, area: Vec<P>) {
        let cd = self.unita[u].scheda.cd();
        self.scrivi(if &*m.id == "polla" { format!("{} fa sgorgare una pozza d’acqua.", self.unita[u].nome) } else { format!("{} lancia {}.", self.unita[u].nome, m.nome_minuscolo) });
        let presi: Vec<usize> = if m.ts.is_some() { self.presi(u, false, &area).into_iter().filter(|v| self.unita[*v].lato != Lato::C).collect() } else { vec![] };
        if m.conc {
            self.smetti(u, " cambia incantesimo");
        }
        if &*m.id == "bagliore_lunare" {
            self.metti_effetto(Effetto { zona: area, cd, ..Effetto::nuovo(m, u, vec![], self.scade(m)) });
            return;
        }
        if &*m.id == "unto" {
            self.metti_effetto(Effetto { zona: area, cd, ..Effetto::nuovo(m, u, vec![], self.scade(m)) });
            for v in presi {
                self.scivola(v);
            }
            return;
        }
        let mut su = vec![];
        for v in presi {
            let s = self.salvezza(v, m, Some(u), cd, 0);
            let (ok, come) = self.salva(v, s);
            let male = if &*m.id == "intralciare" { "Resta trattenuto." } else { "Brilla: è facile colpirlo." };
            self.scrivi(format!("{}, tiro salvezza su {}: {come}. {}", self.unita[v].nome, NOMI_CAR[m.ts.unwrap_or(DES)], if ok { "Lo evita." } else { male }));
            if !ok {
                su.push(v as u32);
            }
        }
        // la luminescenza sta addosso a chi l'ha presa, non sul terreno
        let zona = if &*m.id == "luminescenza" { vec![] } else { area };
        if !su.is_empty() || !zona.is_empty() {
            self.metti_effetto(Effetto { zona, cd, ..Effetto::nuovo(m, u, su, self.scade(m)) });
        }
    }
    pub(crate) fn spingi(&mut self, v: usize, da: P, quanto: i32) {
        let q = self.unita[v].pos;
        let (dx, dy) = ((q.x - da.x).signum(), (q.y - da.y).signum());
        let mut via = vec![[q.x, q.y]];
        self.libera_casella(v);
        for _ in 0..quanto {
            let q = p(self.unita[v].pos.x + dx, self.unita[v].pos.y + dy);
            if self.forma.blocca(q) || self.chi_e(q).is_some() {
                break;
            }
            self.unita[v].pos = q;
            via.push([q.x, q.y]);
        }
        self.occupa_casella(v);
        if via.len() > 1 {
            self.ev.push(Evento::Muovi { id: self.unita[v].id.clone(), via, insieme: false, come: None });
            if self.unta(self.unita[v].pos) && !self.unta(q) {
                self.scivola(v);
            }
        }
    }
}
