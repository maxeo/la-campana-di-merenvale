//! Incantesimi lanciati fuori dalla battaglia: slot, durata e ciò che resta attivo. La storia li legge con `attiva.<id>`.
use crate::partita::{Fatto, Partita, Stato};
use crate::schede::{self as sk, n, t};
use regole::schede::{indice_car, intero, magia, modificatore, pf_massimi, vero, Chi, Genere, Magia, Oggetto, CAR};
use regole::stato::RUGGINE;
use regole::classi::gratis;
use regole::{cura_in_piu, Battaglia};
use serde_json::{json, Value};

/// Un incantesimo ancora attivo: chi l'ha lanciato, su chi, e fino a quando.
#[derive(Clone, Debug, PartialEq)]
pub struct Attivo {
    pub m: &'static Magia,
    pub di: String,
    pub su: Vec<String>,
}
fn no<T>(t: impl Into<String>) -> Result<T, String> {
    Err(t.into())
}
/// Fuori dagli scontri il tempo non si misura: ogni durata finisce con ciò che nella storia la fa passare.
fn fino(m: &Magia) -> &'static str {
    match m.durata {
        ..=10 => "scena",
        ..=100 => "luogo",
        ..=600 => "riposo_breve",
        ..=14_400 => "riposo_lungo",
        _ => "sempre",
    }
}
impl Attivo {
    fn json(&self) -> Value {
        json!({"id": &*self.m.id, "di": self.di, "su": self.su})
    }
    pub(crate) fn leggi(v: &Value) -> Option<Attivo> {
        let su = v["su"].as_array()?.iter().filter_map(|s| s.as_str().map(String::from)).collect();
        Some(Attivo { m: magia(v["id"].as_str()?)?, di: v["di"].as_str()?.into(), su })
    }
}
pub(crate) fn in_json(l: &[Attivo]) -> Value {
    l.iter().map(Attivo::json).collect()
}
/// Chi può lanciare i rituali senza slot (SRD p. 116).
fn sa_i_rituali(p: &Oggetto) -> bool {
    matches!(sk::chiave(p, "classe").as_str(), "mago" | "chierico" | "druido" | "bardo")
}
fn slot_libero(p: &Oggetto, m: &Magia) -> Option<i32> {
    (m.liv..=9).find(|l| quanti_slot(p, *l) > 0)
}
/// Gli slot di quel livello, compresi quelli del patto, che stanno fra le risorse.
fn quanti_slot(p: &Oggetto, l: i32) -> i32 {
    sk::dentro(p, "slot", &l.to_string()).unwrap_or(0) + slot_del_patto(p, l)
}
fn slot_del_patto(p: &Oggetto, l: i32) -> i32 {
    if n(p, "patto") == l { sk::dentro(p, "ris", "patto").unwrap_or(0) } else { 0 }
}

/// I livelli di slot con cui si può lanciare.
fn slot_scelti(p: &Oggetto, m: &Magia) -> Vec<i32> {
    (m.liv.max(1)..=9).filter(|l| quanti_slot(p, *l) > 0).collect()
}

/// Quanti lanci senza slot gli restano di un incantesimo che viene dalla razza. None se non funziona così.
fn usi(p: &Oggetto, m: &Magia) -> Option<i32> {
    regole::stirpe::usi_propri(p, &m.id).map(|k| sk::dentro(p, "ris", k).unwrap_or(0))
}

impl Stato {
    pub(crate) fn attiva(&self, id: &str) -> bool {
        self.incantesimi.iter().any(|a| &*a.m.id == id)
    }
    /// Finiscono gli incantesimi che durano al massimo fino a uno di questi momenti.
    pub(crate) fn scadono(&mut self, momenti: &[&str]) {
        self.incantesimi.retain(|a| !momenti.contains(&fino(a.m)));
    }
    /// Il bardo che può aiutare `chi` in una prova col suo dado: sé stesso no.
    pub(crate) fn chi_ispira(&self, chi: &str) -> Option<&str> {
        let puo = |p: &&Oggetto| n(p, "pf") > 0 && sk::chiave(p, "classe") == "bardo" && sk::dentro(p, "ris", "ispirazione").unwrap_or(0) > 0;
        self.tutti().filter(puo).map(|p| t(p, "id")).find(|b| *b != chi)
    }
    /// Chi può dare Guida a una prova: la conosce, è in piedi e non si sta concentrando su altro.
    pub(crate) fn chi_guida(&self) -> Option<&str> {
        let libero = |id: &str| !self.incantesimi.iter().any(|a| a.m.conc && a.di == id);
        self.tutti().find(|p| n(p, "pf") > 0 && sk::contiene(p, "magie", "guida") && libero(t(p, "id"))).map(|p| t(p, "id"))
    }
    /// Perché `id` non si può lanciare adesso, o None. `a`: su chi.
    fn magia_impedita(&self, di: &str, m: &Magia, a: Option<&str>, rituale: bool) -> Option<&'static str> {
        let Some(p) = self.scheda(di) else { return Some("Non è nel gruppo.") };
        if n(p, "pf") <= 0 {
            return Some("Non può agire.");
        }
        if !sk::contiene(p, "magie", &m.id) {
            return Some("Non conosce questo incantesimo.");
        }
        if !m.fuori {
            return Some("Serve solo negli scontri.");
        }
        if rituale && !(m.rituale && sa_i_rituali(p)) {
            return Some("Non può lanciarlo come rituale.");
        }
        let gratis = gratis(p, &m.id);
        let usi = usi(p, m);
        if !rituale && usi == Some(0) && (m.liv < 1 || slot_libero(p, m).is_none()) {
            return Some("Per lanciarlo ancora serve un riposo lungo.");
        }
        if m.liv > 0 && !rituale && !gratis && usi.is_none() && slot_libero(p, m).is_none() {
            return Some("Non hai più slot.");
        }
        let su = match (m.chi, a) {
            (Some(Chi::Amici), Some(a)) => a,
            (Some(Chi::Amici), None) => return None, // si sceglie dopo
            _ => di,
        };
        let Some(v) = self.scheda(su) else { return Some("Scegli un compagno.") };
        if gratis && su != di {
            return Some("Puoi lanciarlo solo su di te.");
        }
        let gia = self.incantesimi.iter().any(|x| x.m.id == m.id && (x.su.is_empty() || x.su.iter().any(|s| s == su)));
        match m.genere {
            Genere::Cura if m.chi == Some(Chi::Se) => self.tutti().all(|p| n(p, "pf") <= 0 || n(p, "pf") >= pf_massimi(p)).then_some("Nessuno ha ferite."),
            Genere::Cura if n(v, "pf") >= pf_massimi(v) => Some("Non ha ferite."),
            Genere::Armatura if regole::classi::gia_difeso(v) => Some("La sua difesa è già buona così."),
            Genere::Armatura if !gratis && !vero(v.get("senzaArmatura")) => Some("Non serve a chi porta già un’armatura."),
            Genere::Bacche | Genere::Temporanei => None,
            _ => gia.then_some("È già attivo."),
        }
    }
    pub(crate) fn lancia(&mut self, v: &Value) -> Fatto {
        let di = v["di"].as_str().filter(|d| !d.is_empty()).unwrap_or(&self.protagonista).to_string();
        let Some(m) = v["id"].as_str().and_then(magia) else { return no("Incantesimo sconosciuto.") };
        let (a, rituale) = (v["a"].as_str().filter(|a| !a.is_empty()), v["rituale"] == true);
        if m.chi == Some(Chi::Amici) && a.is_none() {
            return no("Scegli un compagno.");
        }
        if let Some(e) = self.magia_impedita(&di, m, a, rituale) {
            return no(e);
        }
        let mut rng = self.rng;
        let Some(p) = self.scheda_mut(&di) else { return no("Non è nel gruppo.") };
        let mut piu = 0;
        let usi = usi(p, m).filter(|u| *u > 0 && !rituale);
        if let (Some(u), Some(k)) = (usi, regole::stirpe::usi_propri(p, &m.id).map(String::from)) {
            p["ris"][k] = json!(u - 1);
        } else if m.liv > 0 && !rituale && !gratis(p, &m.id) {
            let Some(mut s) = slot_libero(p, m) else { return no("Non hai più slot.") };
            if !v["slot"].is_null() {
                let Some(l) = intero(&v["slot"]).filter(|l| slot_scelti(p, m).contains(l)) else { return no("Non ha uno slot di quel livello.") };
                s = l;
            }
            piu = s - m.liv;
            if slot_del_patto(p, s) > 0 {
                p["ris"]["patto"] = json!(slot_del_patto(p, s) - 1);
            } else {
                p["slot"][s.to_string()] = json!(sk::dentro(p, "slot", &s.to_string()).unwrap_or(0) - 1);
            }
        }
        let (inc, mut cura_piu) = (t(p, "incCar").to_string(), n(p, "curaPiu"));
        let mut forte = indice_car(&inc).map_or(0, |i| modificatore(sk::dentro(p, "car", CAR[i]).unwrap_or(10)));
        if &*m.id == "mano_luce" {
            (forte, cura_piu) = (n(p, "liv").max(1), 0); // non è un incantesimo
        }
        // chi si concentrava su altro smette
        if m.conc {
            self.incantesimi.retain(|x| !(x.m.conc && x.di == di));
        }
        let su = match m.chi {
            Some(Chi::Amici) => a.unwrap_or(&di).to_string(),
            _ => di.clone(),
        };
        let mut e = json!({"t": "incantesimo", "id": &*m.id, "di": di, "a": su, "rituale": rituale});
        match m.genere {
            Genere::Cura => {
                let mut f = m.dado;
                f.n += piu;
                let fisso = forte + cura_in_piu(cura_piu, piu + m.liv - 1);
                // Preghiera di guarigione: fino a sei compagni in piedi, i più feriti per primi (SRD p. 191)
                let chi: Vec<String> = if m.chi == Some(Chi::Se) {
                    let mut l: Vec<_> = self.tutti().filter(|p| n(p, "pf") > 0 && n(p, "pf") < pf_massimi(p)).map(|p| (n(p, "pf") - pf_massimi(p), t(p, "id").to_string())).collect();
                    l.sort_by_key(|x| x.0);
                    e["a"] = Value::Null;
                    l.into_iter().take(6).map(|x| x.1).collect()
                } else {
                    vec![su]
                };
                let mut ridati = 0;
                for su in chi {
                    let cura = rng.tira(f, false) + fisso;
                    if let Some(v) = self.scheda_mut(&su) {
                        let (prima, dopo) = (n(v, "pf"), (n(v, "pf") + cura).min(pf_massimi(v)));
                        v.insert("pf".into(), dopo.into());
                        ridati += dopo - prima;
                    }
                }
                e["n"] = json!(ridati);
            }
            Genere::Temporanei => {
                let x = rng.tira(m.dado, false) + piu * 5;
                if let Some(v) = self.scheda_mut(&su) {
                    let x = n(v, "temp").max(x);
                    v.insert("temp".into(), x.into());
                    e["n"] = json!(x);
                }
            }
            Genere::Bacche => {
                self.bacche += m.numero as i64;
                e["n"] = json!(m.numero);
            }
            _ => {
                let chi = if m.chi == Some(Chi::Nemici) || m.genere == Genere::Scena { vec![] } else { vec![su] };
                self.incantesimi.retain(|x| x.m.id != m.id || x.su != chi);
                self.incantesimi.push(Attivo { m, di, su: chi });
            }
        }
        self.rng = rng;
        self.evento(e);
        Ok(())
    }
    /// Smettere di concentrarsi, o lasciar finire un incantesimo.
    pub(crate) fn smetti(&mut self, v: &Value) -> Fatto {
        let prima = self.incantesimi.len();
        self.incantesimi.retain(|a| v["id"] != *a.m.id);
        if self.incantesimi.len() == prima { no("Non è attivo.") } else { Ok(()) }
    }
    pub(crate) fn mangia(&mut self, v: &Value) -> Fatto {
        let id = v["a"].as_str().filter(|a| !a.is_empty()).unwrap_or(&self.protagonista).to_string();
        if self.bacche <= 0 {
            return no("Non avete bacche.");
        }
        let Some(p) = self.scheda_mut(&id) else { return no("Scegli un compagno.") };
        let (pf, max) = (n(p, "pf"), pf_massimi(p));
        if pf >= max {
            return no("Non ha ferite.");
        }
        p.insert("pf".into(), (pf + 1).into());
        self.bacche -= 1;
        self.evento(json!({"t": "bacca", "a": id}));
        Ok(())
    }
    /// Per la scheda: che cosa è attivo e che cosa si può lanciare adesso. None se nel gruppo non c'è niente di tutto questo.
    pub(crate) fn vista_magie(&self) -> Option<Value> {
        let attive: Vec<Value> = self
            .incantesimi
            .iter()
            .map(|a| {
                let mut v = a.json();
                (v["fino"], v["conc"]) = (json!(fino(a.m)), json!(a.m.conc));
                v
            })
            .collect();
        let mut pronte = vec![];
        for p in self.tutti() {
            let di = t(p, "id");
            for m in p.get("magie").and_then(Value::as_array).into_iter().flatten().filter_map(|i| i.as_str().and_then(magia)).filter(|m| m.fuori) {
                let su: Vec<&str> = match m.chi {
                    Some(Chi::Amici) => self.tutti().map(|v| t(v, "id")).filter(|a| self.magia_impedita(di, m, Some(a), false).is_none()).collect(),
                    _ => vec![],
                };
                let mut chiusa = self.magia_impedita(di, m, None, false);
                if chiusa.is_none() && m.chi == Some(Chi::Amici) && su.is_empty() {
                    chiusa = Some(if m.genere == Genere::Cura { "Nessuno ha ferite." } else { "Ora non serve a nessuno." });
                }
                let rituale = m.rituale && self.magia_impedita(di, m, None, true).is_none();
                let mut v = json!({"id": &*m.id, "di": di, "su": (m.chi == Some(Chi::Amici)).then_some(su), "chiusa": chiusa, "rituale": rituale});
                let slot = slot_scelti(p, m);
                if gratis(p, &m.id) {
                    v["gratis"] = json!(true);
                } else if let Some(u) = usi(p, m).filter(|u| *u > 0) {
                    v["usi"] = json!(u);
                } else if m.cresce() && slot.len() > 1 {
                    v["slot"] = json!(slot);
                }
                pronte.push(v);
            }
        }
        // la Classe Armatura di chi ne ha una diversa, per la magia o per la melma che l'ha corrosa
        let ca: Oggetto = self
            .tutti()
            .filter_map(|p| {
                let ha = |id: &str| self.incantesimi.iter().any(|a| &*a.m.id == id && a.su.iter().any(|s| s == t(p, "id")));
                let base = if ha("armatura_magica") { 13 + modificatore(sk::dentro(p, "car", "des").unwrap_or(10)) + p.get("stirpe").and_then(|s| intero(&s["ca"])).unwrap_or(0) } else { n(p, "ca") };
                let ora = base + if ha("scudo_fede") { 2 } else { 0 } - sk::dentro(p, "ris", RUGGINE).unwrap_or(0);
                (ora != n(p, "ca")).then(|| (t(p, "id").to_string(), ora.into()))
            })
            .collect();
        if attive.is_empty() && pronte.is_empty() && self.bacche == 0 && ca.is_empty() {
            return None;
        }
        Some(json!({"attive": attive, "pronte": pronte, "bacche": self.bacche, "ca": ca}))
    }
}
impl Partita {
    /// Porta in battaglia ciò che è attivo nella storia.
    pub(crate) fn porta_in_battaglia(&self, b: &mut Battaglia) {
        b.bacche = self.st.bacche as i32;
        for a in &self.st.incantesimi {
            b.riprendi(a.m, &a.di, &a.su);
        }
        if !self.st.incantesimi.is_empty() {
            b.aggiorna_vista();
        }
    }
    /// Riporta nella storia ciò che dura più dello scontro.
    pub(crate) fn riporta_dalla_battaglia(&mut self, b: &Battaglia) {
        let st = &mut self.st;
        st.bacche = b.bacche as i64;
        st.incantesimi.retain(|a| !regole::Battaglia::riprende(a.m));
        for (m, di, su) in b.restano() {
            if m.conc {
                st.incantesimi.retain(|a| !(a.m.conc && a.di == di));
            }
            st.incantesimi.push(Attivo { m, di, su });
        }
        for u in b.unita.iter().filter(|u| u.eroe()) {
            let Some(s) = st.scheda_mut(&u.id) else { continue };
            match u.temp {
                Some(x) => s.insert("temp".into(), x.into()),
                None => s.remove("temp"),
            };
        }
    }
}
