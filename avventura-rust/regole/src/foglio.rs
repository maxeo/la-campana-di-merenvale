//! I numeri di una scheda, ognuno con le voci che lo compongono: li danno le stesse funzioni che si usano per combattere.
use crate::dadi::Dadi;
use crate::magie::cura_in_piu;
use crate::schede::{arma, magia, Arma, Genere, Magia, ABILITA, ARMI, CAR, DES, NOMI_CAR, SAG};
use crate::stato::{Battaglia, RUGGINE};
use serde_json::{json, Value};

pub fn voce(nome: &str, n: i32) -> Value {
    json!({"nome": nome, "n": n})
}
/// Le voci che valgono zero non si dicono.
fn voci<const N: usize>(l: [(&str, i32); N]) -> Vec<Value> {
    l.iter().filter(|v| v.1 != 0).map(|(nome, n)| voce(nome, *n)).collect()
}
fn formula(d: Dadi) -> String {
    match (d.n, d.piu) {
        (0, piu) => piu.max(0).to_string(),
        (n, 0) => format!("{n}d{}", d.facce),
        (n, piu) => format!("{n}d{}{}{}", d.facce, if piu < 0 { "−" } else { "+" }, piu.abs()),
    }
}

impl Battaglia {
    fn proprieta(&self, u: usize, w: &Arma) -> Vec<&'static str> {
        let s = &self.unita[u].scheda;
        let lancio = w.gittata.is_some() && !w.due_mani || ARMI.iter().any(|x| x.base.as_deref() == Some(&*w.id));
        [
            ("accurata", w.agile && !w.due_mani),
            ("leggera", w.leggera),
            ("due mani", w.due_mani),
            ("versatile", w.una_mano.is_some()),
            ("da lancio", lancio),
            ("ricarica", w.ricarica),
            ("magica", crate::classi::incorruttibile(s, w)),
        ]
        .into_iter()
        .filter(|p| p.1)
        .map(|p| p.0)
        .collect()
    }
    fn foglio_arma(&self, u: usize, w: &Arma) -> Option<Value> {
        let (io, s) = (&self.unita[u], &self.unita[u].scheda);
        let c = self.colpo_di(u, Some(w), u)?;
        let incantato = w.legno && self.ha_effetto(u, "randello_incantato");
        let car = self.car_arma(incantato, s, w);
        let (nome, forza) = (NOMI_CAR[car], s.modif(car));
        // lo Stile Duello sta già nel dado dell'arma
        let duello = if &*w.id == "spada_lunga_duello" { c.dado.piu } else { 0 };
        let base = Dadi { piu: c.dado.piu - duello, ..c.dado };
        let mut danno = voci([(nome, forza), ("Stile Duello", duello), ("ira", self.furore(u, w)), ("arma magica", w.magica), ("corrosa", -io.ruggine(w))]);
        danno.insert(0, json!({"nome": if &*w.id == "pugno" { "colpo" } else if incantato { "Randello incantato" } else { "arma" }, "n": formula(base)}));
        let mut v = json!({
            "id": w.id, "nome": w.nome, "bonus": c.bonus, "bonus_voci": voci([(nome, forza), ("competenza", s.competenza()), ("Stile Tiro", s.mira(w)), ("arma magica", w.magica), ("Arma consacrata", self.sacra(u, Some(w)))]),
            "danno": formula(Dadi { piu: c.dado.piu + c.mod_danno, ..c.dado }), "danno_voci": danno, "tipo": c.tipo, "proprieta": self.proprieta(u, w),
            "quante": s.armi.iter().filter(|x| x.id == w.id).count().max(1),
        });
        if self.ha_effetto(u, "favore_divino") {
            v["in_piu"] = json!("1d4 radiosi");
        }
        if let Some(d) = w.una_mano {
            v["una_mano"] = json!(formula(Dadi { piu: d.piu + c.mod_danno, ..d }));
        }
        if w.gittata.is_some() { v["gittata"] = json!(w.gittata) } else { v["portata"] = json!(w.portata) }
        Some(v)
    }
    /// I numeri di ogni arma, com'è adesso: li leggono la scheda e la plancia.
    pub fn foglio_attacchi(&self, u: usize) -> Vec<Value> {
        let s = &self.unita[u].scheda;
        if let Some(a) = &s.attacco {
            let mut v = json!({"id": "attacco", "nome": a.nome, "bonus": a.col, "bonus_voci": [], "danno": formula(a.dado), "danno_voci": [], "tipo": a.tipo, "proprieta": [], "quante": 1});
            if a.gittata.is_some() { v["gittata"] = json!(a.gittata) } else { v["portata"] = json!(a.portata) }
            return vec![v];
        }
        let mut l: Vec<&Arma> = vec![];
        for w in &s.armi {
            if !l.iter().any(|x| x.id == w.id) {
                l.push(w);
            }
        }
        // le armi che si possono lanciare, e il colpo a mani nude di chi non conosce le arti marziali
        l.extend(ARMI.iter().filter(|w| w.base.as_ref().is_some_and(|b| s.armi.iter().any(|x| x.id == *b))));
        l.extend(arma("pugno").filter(|_| !s.armi.iter().any(|w| w.id.starts_with("arti_marziali"))));
        l.into_iter().filter_map(|w| self.foglio_arma(u, w)).collect()
    }
    /// Che cosa si tira lanciandolo con lo slot più basso.
    fn foglio_magia(&self, u: usize, m: &Magia) -> Value {
        let s = &self.unita[u].scheda;
        let mut f = m.dado;
        if m.liv == 0 && s.liv >= 5 && f.n == 1 && !m.raggi {
            f.n = 2;
        }
        f.piu += match m.genere {
            Genere::Cura => s.modif(s.inc_car) + cura_in_piu(s.cura_piu, m.liv - 1),
            Genere::Attacco => s.danno_in_piu(m),
            _ => 0,
        };
        let mut v = json!({"id": m.id});
        if m.genere == Genere::Attacco {
            v["bonus"] = json!(s.bonus_incantesimi());
        }
        if let Some(ts) = m.ts {
            (v["cd"], v["ts"]) = (json!(s.cd_di(m)), json!(NOMI_CAR[ts]));
        }
        if m.dado.n > 0 {
            let volte = if m.genere == Genere::Dardi { m.numero } else if m.raggi { self.bersagli_di(u, m, None) as i32 } else { 1 };
            (v["dado"], v["volte"], v["tipo"]) = (json!(formula(f)), json!(volte), json!(m.tipo));
        }
        v
    }
    /// Tutti i numeri della scheda di un personaggio, com'è adesso. Le voci della Classe Armatura di base le sa la storia: qui c'è solo ciò che si aggiunge.
    pub fn foglio(&self, u: usize) -> Value {
        let (io, s) = (&self.unita[u], &self.unita[u].scheda);
        let comp = s.competenza();
        let prova = |c: usize, volte: i32| voci([(NOMI_CAR[c], s.modif(c)), (if volte > 1 { "maestria" } else { "competenza" }, volte * comp), ("Factotum", if volte > 0 { 0 } else { s.factotum() })]);
        let caratteristiche: Vec<Value> = (0..6)
            .map(|c| json!({"id": CAR[c], "nome": NOMI_CAR[c], "valore": s.car[c], "mod": s.modif(c), "ts": s.bonus_ts(c), "sa": s.ts[c], "voci": voci([(NOMI_CAR[c], s.modif(c)), ("competenza", if s.ts[c] { comp } else { 0 }), ("stirpe", s.stirpe.ts)])}))
            .collect();
        let abilita: Vec<Value> = ABILITA
            .iter()
            .filter_map(|(id, d)| {
                let (c, volte) = (crate::schede::indice_car(d[1].as_str()?)?, s.volte(id));
                Some(json!({"id": id, "nome": d[0], "car": CAR[c], "bonus": s.bonus_abilita(id)?, "sa": volte > 0, "maestria": volte > 1, "voci": prova(c, volte)}))
            })
            .collect();
        let mut passiva = prova(SAG, s.volte("percezione"));
        passiva.insert(0, voce("base", 10));
        let mut aggiunte: Vec<Value> = self.effetti.iter().filter(|e| e.su.contains(&(u as u32))).map(|e| (&e.m.nome, crate::effetti::ca_piu(&e.m.id))).filter(|e| e.1 != 0).map(|(nome, n)| voce(nome, n)).collect();
        if io.cond.forma.is_none() && !io.cond.armata {
            aggiunte.extend(voci([("corrosa", -io.ris(RUGGINE))]));
        }
        // da bestia non si lancia niente, ma ciò che si conosce resta
        let note: Vec<&Magia> = s.fissi.get("magie").and_then(Value::as_array).into_iter().flatten().filter_map(|i| magia(i.as_str()?)).collect();
        let incanti = (!note.is_empty()).then(|| {
            json!({
                "car": NOMI_CAR[s.inc_car], "bonus": s.bonus_incantesimi(), "cd": s.cd(), "voci": voci([(NOMI_CAR[s.inc_car], s.modif(s.inc_car)), ("competenza", comp)]),
                "ferma": io.cond.forma.is_some(), "note": note.iter().map(|m| self.foglio_magia(u, m)).collect::<Vec<_>>(),
            })
        });
        let velocita = self.velocita(u);
        json!({
            "ca": {"tot": io.ca, "armata": io.cond.armata, "aggiunte": aggiunte},
            "iniziativa": {"tot": s.modif(DES) + s.factotum() + s.stirpe.iniziativa, "voci": voci([(NOMI_CAR[DES], s.modif(DES)), ("Factotum", s.factotum()), ("stirpe", s.stirpe.iniziativa)])},
            "velocita": {"tot": velocita, "in_piu": velocita - s.vel}, "competenza": comp, "passiva": {"tot": s.passivo("percezione"), "voci": passiva}, "scuro": s.scuro, "cieca": s.cieca,
            "caratteristiche": caratteristiche, "abilita": abilita, "attacchi": self.foglio_attacchi(u), "per_azione": s.attacchi.max(1), "incanti": incanti,
        })
    }
}
