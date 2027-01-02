//! Preparazione, iniziativa e turni.
use crate::dadi::Rng;
use crate::griglia::{dist, p, Forma, P};
use crate::catalogo::creature;
use crate::schede::{num, testo, Oggetto, Scheda, Testo, DES};
use crate::stato::*;
use crate::Esito;
use serde_json::{Map, Value};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

/// Righe del registro che si tengono: con centinaia di creature crescerebbe senza fine.
pub const RIGHE: usize = 400;

#[derive(Default)]
pub struct Opzioni<'a> {
    pub pozioni: i32,
    /// Chi gioca da solo. Senza una risposta: tutti tranne il primo.
    #[allow(clippy::type_complexity)]
    pub auto: Option<&'a dyn Fn(&str) -> Option<bool>>,
}

impl Battaglia {
    /* ---------- preparazione ---------- */
    pub fn nuova(def: &Definizione, gruppo: &[Value], rng: Rng, opz: &Opzioni) -> Result<Battaglia, String> {
        let mut b = Self::prepara(def, gruppo, rng, opz)?;
        let quanti = b.unita.len() as i32;
        for n in def.nemici.iter().chain(&def.alleati).filter(|n| n.da <= quanti) {
            b.schiera(n)?;
        }
        for c in &def.civili {
            b.entra(c.clone())?;
        }
        b.si_avvicina(def);
        b.aggiorna_vista();
        if !def.esplora {
            b.inizia();
        }
        Ok(b)
    }
    fn prepara(def: &Definizione, gruppo: &[Value], rng: Rng, opz: &Opzioni) -> Result<Battaglia, String> {
        if gruppo.is_empty() {
            return Err("Il gruppo è vuoto.".into());
        }
        let mut b = Battaglia::vuota(def, Forma::nuova(&def.celle)?, rng, opz.pozioni);
        for (i, s) in gruppo.iter().enumerate() {
            let q = *def.gruppo.get(i).or(def.gruppo.first()).ok_or("La mappa non dice dove sta il gruppo.")?;
            let q = *b.posti_liberi(q, 1).first().ok_or("Non c'è posto per il gruppo.")?;
            let mut o = s.as_object().ok_or("Una scheda non è valida.")?.clone();
            let id = testo(&o, "id")?.ok_or("Una scheda non ha «id».")?;
            let auto = opz.auto.and_then(|f| f(&id)).unwrap_or(i > 0);
            for (k, v) in [("lato", "g".into()), ("x", q.x.into()), ("y", q.y.into()), ("auto", auto.into()), ("cond", Value::Object(Map::new()))] {
                o.insert(k.into(), v);
            }
            if i == 0 && def.lume != 0 {
                o.insert("lume".into(), def.lume.into()); // chi guida porta la lanterna
            }
            let u = b.entra(o)?;
            b.unita[u].ca -= b.unita[u].ris(RUGGINE);
            b.incoraggia(u);
        }
        Ok(b)
    }
    /// Rientra in una mappa già esplorata: restano porte aperte, cose usate, nemici e caselle viste; cambia solo la squadra.
    pub fn rientra(vecchia: Battaglia, def: &Definizione, gruppo: &[Value], rng: Rng, opz: &Opzioni) -> Result<Battaglia, String> {
        let mut b = Self::prepara(def, gruppo, rng, opz)?;
        b.esplorazione = true;
        // chi è rimasto lì tiene i numeri che aveva: per quelli nuovi c'è `adegua`
        b.altro.remove("difficolta");
        if let Some(d) = vecchia.altro.get("difficolta") {
            b.altro.insert("difficolta".into(), d.clone());
        }
        if vecchia.forma.caselle() != b.forma.caselle() || vecchia.forma.w != b.forma.w {
            return Err("La mappa salvata non è più la stessa.".into());
        }
        (b.forma, b.luci, b.cose, b.segni, b.visti, b.arrivi, b.rete) = (vecchia.forma, vecchia.luci, vecchia.cose, vecchia.segni, vecchia.visti, vecchia.arrivi, vecchia.rete);
        for mut u in vecchia.unita.into_iter().filter(|u| u.lato != Lato::G) {
            u.az = None;
            if u.lato == Lato::N {
                u.cond = Cond::default();
                u.sveglio = Some(false);
            }
            b.aggiungi(u)?;
        }
        b.rifai_griglia();
        for n in &def.alleati {
            b.schiera(n)?; // dopo i vecchi, o ne prenderebbero l'id
        }
        for c in b.cose.iter_mut().filter(|c| c.finisce.is_some()) {
            c.fatto = Some(false);
        }
        b.firma = None;
        b.rifai_griglia();
        b.aggiorna_vista();
        Ok(b)
    }
    fn entra(&mut self, o: Oggetto) -> Result<usize, String> {
        let mut schede = std::mem::take(&mut self.schede);
        let u = Unita::leggi(o, &mut schede, &|_| None);
        self.schede = schede;
        self.aggiungi(u?)
    }
    fn aggiungi(&mut self, u: Unita) -> Result<usize, String> {
        if !self.forma.dentro(u.pos) {
            return Err(format!("{} è fuori dalla mappa.", u.nome));
        }
        if self.unita.len() >= MASSIMO_UNITA {
            return Err("Troppe creature.".into());
        }
        let i = self.unita.len();
        if self.indice.insert(u.id.clone(), i as u32).is_some() {
            return Err(format!("Ci sono due «{}».", u.id));
        }
        if u.scheda.lume != 0 {
            self.lumi.push(i as u32);
        }
        self.unita.push(u);
        self.occupa_casella(i);
        Ok(i)
    }
    /// Le n caselle libere più vicine a `q`, anche in mezzo alla folla.
    pub(crate) fn posti_liberi(&self, q: P, n: usize) -> Vec<P> {
        let (f, mut l) = (&self.forma, vec![]);
        if !f.dentro(q) || n == 0 {
            return l;
        }
        let mut visti = vec![false; f.caselle()];
        visti[f.k(q)] = true;
        let mut coda = VecDeque::from([q]);
        while let Some(c) = coda.pop_front() {
            if !f.blocca(c) && self.griglia[f.k(c)] == NESSUNO {
                l.push(c);
                if l.len() >= n {
                    break;
                }
            }
            for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
                let v = p(c.x + dx, c.y + dy);
                if !f.dentro(v) || visti[f.k(v)] || (f.blocca(v) && !f.blocca(c)) {
                    continue;
                }
                visti[f.k(v)] = true;
                coda.push_back(v);
            }
        }
        l
    }
    /// Nome, Classe Armatura e scheda di una creatura, coi numeri di questo scontro.
    pub(crate) fn scheda_di(&mut self, tipo: &Testo, lato: Lato) -> Result<(Testo, i32, Arc<Scheda>), String> {
        let dati = creature().get(&**tipo).and_then(Value::as_object).ok_or_else(|| format!("Creatura sconosciuta: {tipo}."))?;
        let mut fissi = dati.clone();
        self.in_quanti_siamo(tipo, &mut fissi);
        if lato == Lato::N {
            self.piu_o_meno_forte(&mut fissi);
        }
        let nome = testo(dati, "nome")?.unwrap_or_else(|| tipo.clone());
        let ca = num(dati, "ca")?.unwrap_or(10);
        fissi.remove("nome");
        fissi.remove("ca");
        fissi.insert("tipo".into(), (**tipo).into());
        let chiave = serde_json::to_string(&fissi).map_err(|e| e.to_string())?;
        let scheda = match self.schede.get(&chiave) {
            Some(x) => x.clone(),
            None => {
                let x = Arc::new(Scheda::leggi(fissi)?);
                self.schede.insert(chiave, x.clone());
                x
            }
        };
        Ok((nome, ca, scheda))
    }
    /// Mette in campo le creature attorno al punto. Chi non trova posto resta fuori.
    fn schiera(&mut self, s: &Schiera) -> Result<Vec<usize>, String> {
        if s.fino > 0 && self.unita.iter().filter(|u| u.eroe()).count() as i32 > s.fino {
            return Ok(vec![]);
        }
        let (nome, ca, scheda) = self.scheda_di(&s.tipo, s.lato)?;
        let mut k = self.unita.iter().filter(|u| u.scheda.tipo.as_ref() == Some(&s.tipo)).count();
        let branca: Testo = format!("{}:{}:{}", s.lato.testo(), s.tipo, s.gruppo.as_deref().unwrap_or("")).into();
        let mut l = vec![];
        for pos in self.posti_liberi(s.pos, s.n.max(0) as usize) {
            k += 1;
            let id = match &s.id {
                Some(id) if s.n <= 1 && !self.indice.contains_key(id) => id.clone(),
                _ => {
                    // dopo un rientro il conto può ripassare da un numero già preso
                    while self.indice.contains_key(&*format!("{}{k}", s.tipo)) {
                        k += 1;
                    }
                    format!("{}{k}", s.tipo).into()
                }
            };
            let g = s.lato == Lato::G;
            l.push(self.aggiungi(Unita {
                id,
                nome: if s.solo { nome.clone() } else { format!("{nome} {k}").into() },
                lato: s.lato,
                gruppo: s.gruppo.clone(),
                branca: Some(branca.clone()),
                evocato: s.di.clone().filter(|_| g),
                pos,
                pf: scheda.pf_max,
                ca,
                cond: Cond::default(),
                az: None,
                reaz: None,
                ini: None,
                spareggio: None,
                morte: Forse::Manca,
                auto: g.then_some(s.auto),
                sveglio: Some(s.sveglio),
                stabile: None,
                morto: None,
                via: None,
                ferita: None,
                salva: None,
                punisci: None,
                caduto: None,
                slot: None,
                ris: None,
                temp: None,
                spente: vec![],
                scheda: scheda.clone(),
            })?);
        }
        Ok(l)
    }
    /// Fa arrivare creature a battaglia in corso. `o`: {tipo, n, x, y, lato, di, gruppo}. Tirano un'iniziativa sola e agiscono dal loro posto nell'ordine.
    pub fn evoca(&mut self, o: &Oggetto) -> Result<Vec<usize>, String> {
        let di = testo(o, "di")?.and_then(|i| self.trova(&i)).map(|i| self.unita[i].pos);
        let mut s = Schiera::leggi(o, Lato::G, di)?;
        if !o.contains_key("gruppo") {
            s.gruppo = Some(format!("ev{}", self.unita.len()).into());
        }
        let l = self.schiera(&s)?;
        if l.is_empty() {
            return Ok(l);
        }
        if self.fase == Fase::Battaglia {
            self.in_ordine(&l);
        }
        for i in &l {
            self.ev.push(Evento::Arriva { id: self.unita[*i].id.clone() });
        }
        Ok(l)
    }

    /* ---------- iniziativa ---------- */
    /// Inserisce i nuovi arrivati nell'ordine senza spostare il turno di chi sta agendo.
    pub(crate) fn in_ordine(&mut self, nuovi: &[usize]) {
        self.tira_tutti(nuovi);
        let mut l = self.ordine.take().unwrap_or_default();
        let ora = self.t.and_then(|t| l.get(t).copied());
        l.extend(nuovi.iter().map(|i| *i as u32));
        l.sort_by(|a, c| self.per_iniziativa(*a, *c));
        self.t = ora.and_then(|o| l.iter().position(|i| *i == o));
        self.ordine = Some(l);
    }
    /// Le creature uguali dello stesso branco tirano una volta sola, come nel manuale: agiscono di fila.
    fn tira_tutti(&mut self, l: &[usize]) {
        let mut fatte: HashMap<Testo, (Option<i32>, Option<f64>)> = HashMap::new();
        for i in l {
            let branca = self.unita[*i].branca.clone().filter(|b| !b.is_empty());
            let gia = branca.as_ref().and_then(|b| fatte.get(b)).copied();
            let (ini, spareggio) = gia.unwrap_or_else(|| {
                let n = self.d20_di(*i, 0).n;
                let u = &self.unita[*i];
                let (des, mezzo) = (u.scheda.modif(DES), if u.lato == Lato::G { 0.5 } else { 0.0 });
                (Some(n + des + u.scheda.factotum() + u.scheda.stirpe.iniziativa + self.prontezza(*i)), Some(des as f64 + mezzo))
            });
            (self.unita[*i].ini, self.unita[*i].spareggio) = (ini, spareggio);
            if let Some(b) = branca {
                fatte.entry(b).or_insert((ini, spareggio));
            }
        }
    }
    fn per_iniziativa(&self, a: u32, c: u32) -> Ordering {
        let (a, c) = (&self.unita[a as usize], &self.unita[c as usize]);
        let br = |u: &Unita| u.branca.clone().unwrap_or_else(|| "".into());
        c.ini
            .unwrap_or(0)
            .cmp(&a.ini.unwrap_or(0))
            .then_with(|| c.spareggio.unwrap_or(0.0).total_cmp(&a.spareggio.unwrap_or(0.0)))
            .then_with(|| if a.branca == c.branca { Ordering::Equal } else { br(a).cmp(&br(c)) })
    }
    pub fn inizia(&mut self) {
        self.fase = Fase::Battaglia;
        self.round = 1;
        let entra = |u: &Unita| u.lato != Lato::C && (u.lato == Lato::G || u.sveglio());
        let l: Vec<usize> = (0..self.unita.len()).filter(|i| entra(&self.unita[*i])).collect();
        self.tira_tutti(&l);
        let mut o: Vec<u32> = l.into_iter().filter(|i| !self.unita[*i].via()).map(|i| i as u32).collect();
        o.sort_by(|a, c| self.per_iniziativa(*a, *c));
        let (mut righe, mut dove): (Vec<(usize, i32)>, HashMap<Testo, usize>) = (vec![], HashMap::new());
        for i in &o {
            let u = &self.unita[*i as usize];
            let k = u.branca.clone().filter(|b| !b.is_empty()).unwrap_or_else(|| u.id.clone());
            let r = *dove.entry(k).or_insert_with(|| {
                righe.push((*i as usize, 0));
                righe.len() - 1
            });
            righe[r].1 += 1;
        }
        let righe: Vec<String> = righe
            .into_iter()
            .map(|(i, n)| {
                let u = &self.unita[i];
                let ini = u.ini.unwrap_or(0);
                match u.scheda.tipo.as_ref().and_then(|t| creature().get(&**t)).and_then(|c| c["nome"].as_str()) {
                    Some(nome) if n > 1 => format!("{nome} ×{n} {ini}"),
                    _ => format!("{} {ini}", u.nome),
                }
            })
            .collect();
        self.ordine = Some(o);
        self.t = Some(0);
        self.effetti_in_round();
        self.scrivi(format!("Iniziativa: {}.", righe.join(", ")));
        self.inizio_turno();
    }
    pub fn scrivi(&mut self, t: String) {
        let t: Testo = t.into();
        self.log.push(t.clone());
        self.righe_scritte += 1;
        self.ev.push(Evento::Testo { testo: t });
    }
    pub(crate) fn accorcia_registro(&mut self) {
        if self.log.len() > RIGHE {
            self.log.drain(..self.log.len() - RIGHE);
        }
    }

    /* ---------- turni ---------- */
    fn inizio_turno(&mut self) {
        let Some(i) = self.attivo() else { return };
        let vel = self.velocita(i);
        {
            let u = &mut self.unita[i];
            u.reaz = Some(1);
            u.cond.schiva = false;
            u.cond.disimpegno = false;
            // il lento che si toglie più sotto (se l'ha causato lui stesso) conta ancora per questo turno
            let mov = (vel - if u.cond.lento.is_some() { 2 } else { 0 }).max(0);
            u.az = Some(Az { mov, azione: 1, bonus: 1, attacchi: Some(0), furtivo: Some(true), magia_bonus: false, magia_piena: false, scatto: false, rincorsa: 0, leggera: None, scarica: false, sotto: false });
            u.cond.preparato = None;
        }
        for v in &mut self.unita {
            if let Some(a) = &mut v.az {
                a.furtivo = Some(true); // il furtivo vale una volta per turno, anche in quello degli altri
            }
            if v.cond.lento == Some(i as u32) {
                v.cond.lento = None;
            }
            if v.cond.distratto == Some(i as u32) {
                v.cond.distratto = None;
            }
        }
        self.apri_turno(i);
        let (id, nome) = (self.unita[i].id.clone(), self.unita[i].nome.clone());
        self.ev.push(Evento::Turno { id: id.clone() });
        let u = &self.unita[i];
        if u.pf <= 0 && u.eroe() && !u.stabile() && !u.morto() {
            let mut r = self.d20_di(i, 0);
            self.eroica(i, &mut r, 10);
            let n = r.n;
            let mut m = self.unita[i].morte.valore().unwrap_or_default();
            self.ev.push(Evento::D20 { id, n, v: None, bonus: None, tot: None, contro: None, ok: None, nome: "Tiro salvezza contro morte".into() });
            if n == 20 {
                self.unita[i].pf = 1;
                self.unita[i].morte = Forse::Nullo;
                self.scrivi(format!("{nome}: 20 naturale! Riapre gli occhi con 1 punto ferita."));
            } else {
                // è un tiro salvezza: valgono Benedizione, Anatema e Resistenza
                let sua = self.unita[i].scheda.stirpe.ts;
                let mut tot = n + sua + self.dadini(i).0;
                tot += self.dadino(i, "resistenza", 10 - tot);
                tot += if n > 1 { self.ispirazione(i, 10 - tot) } else { 0 };
                match n {
                    1 => m.no += 2,
                    _ if tot < 10 => m.no += 1,
                    _ => m.ok += 1,
                }
                self.unita[i].morte = Forse::C(m);
                self.scrivi(format!("{nome}, tiro contro morte: {n}{}. {} successi, {} fallimenti.", if tot != n { format!(", {} {tot}", if sua != 0 { "in tutto" } else { "con la magia" }) } else { String::new() }, m.ok, m.no.min(3)));
                self.conta_morte(i);
            }
        }
    }
    /// In modo normale nessuno resta morto: a scontro finito si rialza, un passo più in là se qualcuno si è fermato lì.
    pub fn rialza_morto(&mut self, i: usize) {
        let u = &mut self.unita[i];
        (u.morto, u.morte, u.stabile, u.pf, u.caduto) = (Some(false), Forse::Nullo, Some(false), 1, Some(true));
        if let Some(q) = self.posti_liberi(self.unita[i].pos, 1).first() {
            self.unita[i].pos = *q;
        }
        self.occupa_casella(i);
    }
    pub(crate) fn conta_morte(&mut self, i: usize) {
        let m = self.unita[i].morte.valore().unwrap_or_default();
        let nome = self.unita[i].nome.clone();
        if m.no >= 3 {
            self.muore(i);
        } else if m.ok >= 3 {
            self.unita[i].stabile = Some(true);
            self.unita[i].morte = Forse::Nullo;
            self.scrivi(format!("{nome} è fuori pericolo, ma non può combattere."));
        }
    }
    pub(crate) fn fine_turno(&mut self) {
        let quanti = |b: &Self| b.ordine.as_ref().map_or(0, Vec::len);
        let mut giri = 0;
        if let Some(i) = self.attivo() {
            self.chiudi_turno(i);
        }
        while giri < quanti(self) + 1 {
            giri += 1;
            let mut t = self.t.map_or(0, |t| t + 1);
            if t >= quanti(self) {
                t = 0;
                self.t = Some(0);
                self.round += 1;
                self.arrivi();
                self.lancia_rete();
                t = self.t.unwrap_or(t);
            }
            self.t = Some(t);
            let Some(i) = self.attivo() else { return };
            self.scadenze(i, false);
            let u = &self.unita[i];
            if if u.eroe() { !u.via() && !u.morto() && !u.stabile() } else { u.vivo() } {
                self.inizio_turno();
                let u = &mut self.unita[i];
                if (u.pf > 0 && !u.cond.dorme()) || self.esito.is_some() {
                    return;
                }
                u.cond.dorme = u.cond.dorme.map(|n| n - 1).filter(|n| *n > 0);
                self.chiudi_turno(i);
            } else {
                self.scadenze(i, true); // chi non può più agire non tiene in piedi ciò che scadeva nel suo turno
            }
        }
    }
    /// I figli di Tessa aiutano una volta sola, se la squadra se la vede brutta.
    fn lancia_rete(&mut self) {
        let g: Vec<P> = self.unita.iter().filter(|u| u.lato == Lato::G).map(|u| u.pos).collect();
        // dopo un lutto i figli di Tessa non la tirano più
        let in_lutto = self.della_mappa("rete_lutto").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).filter_map(|c| self.trova(c)).any(|c| self.unita[c].lato == Lato::C && self.unita[c].morto());
        if !self.rete || in_lutto || !self.unita.iter().any(|u| u.lato == Lato::G && u.pf * 2 <= u.scheda.pf_max) {
            return;
        }
        let vicino = |i: &usize| g.iter().map(|q| dist(*q, self.unita[*i].pos)).min();
        let Some(i) = (0..self.unita.len()).filter(|i| self.unita[*i].lato == Lato::N && self.unita[*i].vivo()).min_by_key(vicino) else { return };
        self.rete = false;
        let (segno, nota) = self.rete_del_campo(i);
        self.segni.insert(segno, 1.into());
        self.unita[i].cond.trattenuto = true;
        self.ev.push(Evento::Rete { id: self.unita[i].id.clone() });
        if let Some(nota) = nota {
            return self.scrivi(nota);
        }
        let detto = self.testo_mappa("rete", "Qualcuno tira una rete su {}.").replace("{}", &self.unita[i].nome);
        self.scrivi(detto);
    }
    fn arrivi(&mut self) {
        for k in 0..self.arrivi.len() {
            if self.arrivi[k].fatto == Some(true) || self.round < self.arrivi[k].round {
                continue;
            }
            self.arriva(k);
        }
    }
    fn arriva(&mut self, k: usize) {
        self.arrivi[k].fatto = Some(true);
        let a = self.arrivi[k].clone();
        let Ok(l) = self.schiera(&a.chi) else { return };
        if l.is_empty() {
            return;
        }
        self.in_ordine(&l);
        let detto = match &a.testo {
            Some(t) => t.to_string(),
            None if l.len() > 1 => format!("Arrivano {} creature: {}.", l.len(), creature()[&*a.chi.tipo]["nome"].as_str().unwrap_or("")),
            None => format!("Arriva {}.", self.unita[l[0]].nome),
        };
        self.scrivi(detto);
        for i in l {
            self.ev.push(Evento::Arriva { id: self.unita[i].id.clone() });
        }
    }
    /// Chi doveva arrivare più tardi arriva subito, se in campo non c'è più nessuno da combattere.
    fn anticipa(&mut self) {
        if self.unita.iter().any(|u| u.lato == Lato::N && u.vivo()) || !self.unita.iter().any(|u| u.lato == Lato::G && u.pf > 0) {
            return;
        }
        if let Some(k) = self.arrivi.iter().position(|a| a.vuoto && a.fatto != Some(true)) {
            self.arriva(k);
            self.aggiorna_vista();
        }
    }
    pub(crate) fn controlla_fine(&mut self) {
        if self.esito.is_some() || self.fase != Fase::Battaglia {
            return;
        }
        self.anticipa();
        if !self.unita.iter().any(|u| u.lato == Lato::G && u.pf > 0) {
            self.esito = Some("persa".into());
        } else if self.si_arrendono() || !self.unita.iter().any(|u| u.lato == Lato::N && u.vivo() && u.sveglio()) && self.arrivi.iter().all(|a| a.fatto == Some(true)) {
            if !self.esplorazione {
                self.esito = Some("vinta".into());
                self.spegne_tutte();
                self.tutti_in_se();
                return;
            }
            self.fase = Fase::Esplora;
            self.ev.push(Evento::Calma);
            self.scrivi("Torna la calma.".into());
            self.spegne_tutte();
            self.tutti_in_se();
            self.effetti_dopo_scontro();
            self.adegua_dopo();
            for i in 0..self.unita.len() {
                let u = &mut self.unita[i];
                if u.lato != Lato::G || !(u.occupa() || u.morto()) {
                    continue;
                }
                u.cond = Cond { armata: u.cond.armata, ..Cond::default() };
                u.az = None;
                if u.pf <= 0 && !u.morto() {
                    u.pf = 1;
                    u.morte = Forse::Nullo;
                    u.stabile = Some(false);
                    let nome = u.nome.clone();
                    self.scrivi(format!("{nome} si rialza a fatica, con 1 punto ferita."));
                }
            }
            self.aggiorna_vista();
        }
    }

    /* ---------- le due porte d'ingresso ---------- */
    /// Esegue una mossa. Se è rifiutata lo stato non cambia (si svuotano solo gli eventi).
    pub fn agisci(&mut self, az: &Azione) -> Esito {
        self.ev.clear();
        let u = self.attivo();
        self.esegui(az)?;
        self.dopo_azione(u, az);
        self.percepisce();
        self.aggiorna_vista();
        self.controlla_fine();
        self.chiudi_civili();
        self.accorcia_registro();
        Ok(())
    }
    /// Gioca di fila tutti i turni automatici dello stesso branco (o di un solo personaggio), con tutti gli eventi insieme.
    /// Falso, senza cambiare niente, se non tocca a chi gioca da solo.
    pub fn automatico_gruppo(&mut self) -> bool {
        let auto = |u: &Unita| u.lato != Lato::G || u.auto();
        let Some(primo) = self.attivo().filter(|i| self.esito.is_none() && auto(&self.unita[*i])) else { return false };
        self.ev.clear();
        let chiave = |u: &Unita| u.branca.clone().filter(|b| !b.is_empty()).unwrap_or_else(|| u.id.clone());
        let (k, round) = (chiave(&self.unita[primo]), self.round);
        let (mut turno, mut passi) = (usize::MAX, 0);
        while let Some(i) = self.attivo() {
            let u = &self.unita[i];
            if chiave(u) != k || self.round != round || !auto(u) {
                break;
            }
            let g = u.lato == Lato::G;
            if i != turno {
                (turno, passi) = (i, 0);
            }
            passi += 1;
            let az = if passi > 40 { Azione::di_tipo("fine") } else { self.decidi() };
            if self.esegui(&az).is_err() {
                let _ = self.esegui(&Azione::di_tipo("fine"));
            }
            self.dopo_azione(Some(i), &az);
            if g && (az.t == "muovi" || az.t == "fine") {
                self.aggiorna_vista();
            }
            self.controlla_fine();
            if self.esito.is_some() || self.fase != Fase::Battaglia {
                break;
            }
        }
        self.percepisce();
        self.aggiorna_vista();
        self.chiudi_civili();
        self.accorcia_registro();
        true
    }
    /// La rincorsa vale solo subito dopo i passi; le prese si controllano a ogni mossa.
    fn dopo_azione(&mut self, u: Option<usize>, az: &Azione) {
        if let Some(a) = u.and_then(|u| self.unita[u].az.as_mut()).filter(|_| az.t != "muovi") {
            a.rincorsa = 0;
        }
        self.rompi_prese();
    }
    /// Id usati più di una volta: uno stato sano non ne ha.
    pub fn id_doppi(&self) -> usize {
        self.unita.len() - self.unita.iter().map(|u| &u.id).collect::<HashSet<_>>().len()
    }
}
