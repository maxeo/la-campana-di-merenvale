//! Le regole di un solo scontro, scritte nella mappa sotto `campo`: ritirata, resa, chi fa la guardia, chi va dietro ai rumori.
//! Le mappe senza `campo` funzionano come prima.
use crate::azioni::{no, FATTA};
use crate::dadi::Dadi;
use crate::effetti::Salvezza;
use crate::griglia::P;
use crate::schede::{intero, vero, Ia, Oggetto, ABILITA, DES};
use crate::stato::*;
use crate::Esito;
use serde_json::Value;

/// Il primo round in cui ci si può ritirare: prima bisogna almeno averci provato.
const RITIRATA: i32 = 2;

impl Battaglia {
    fn campo(&self, k: &str) -> Option<&Value> {
        self.altro.get("campo")?.get(k)
    }
    /// I punti ferita di un nemico secondo quanti sono i personaggi: `vita: {tipo: [fino a quattro, cinque, sei]}`, sempre entro i dadi della SRD.
    pub(crate) fn in_quanti_siamo(&self, tipo: &str, fissi: &mut Oggetto) {
        let quanti = self.unita.iter().filter(|u| u.eroe()).count();
        if let Some(n) = self.campo("vita").and_then(|v| v[tipo][quanti.clamp(4, 6) - 4].as_i64()) {
            fissi.insert("pfMax".into(), n.into());
        }
    }
    /// Qui ci si può ritirare?
    pub fn ritirabile(&self) -> bool {
        self.fase == Fase::Battaglia && vero(self.campo("fuga"))
    }
    /// Tutta la squadra lascia lo scontro, portandosi via chi è a terra.
    pub(crate) fn si_ritira(&mut self, u: usize) -> Esito {
        if !self.ritirabile() || self.unita[u].lato != Lato::G {
            return no("Da qui non ci si può ritirare.");
        }
        if self.round < RITIRATA {
            return no("Ci si può ritirare dal secondo round.");
        }
        if self.az(u).azione < 1 {
            return no(FATTA);
        }
        if self.solo_prova {
            return Ok(());
        }
        self.az_mut(u).azione -= 1;
        self.scrivi(format!("{} dà il segnale: ci si ritira.", self.unita[u].nome));
        self.finisce("fuga");
        Ok(())
    }
    fn finisce(&mut self, esito: &str) {
        self.esito = Some(esito.into());
        self.spegne_tutte();
        self.tutti_in_se();
    }
    /// Una banda si arrende quando cade chi comanda, quando chi comanda è malridotto e metà dei suoi è a terra, o quando ne resta uno.
    pub(crate) fn si_arrendono(&mut self) -> bool {
        let Some(capo) = self.campo("resa").and_then(|r| r["capo"].as_str()).map(String::from) else { return false };
        let nemici = || self.unita.iter().filter(|u| u.lato == Lato::N);
        let (tutti, vivi) = (nemici().count(), nemici().filter(|u| u.vivo()).count());
        let capo = nemici().filter(|u| u.scheda.tipo.as_deref() == Some(&*capo)).map(|u| if u.vivo() { u.pf * 2 <= u.scheda.pf_max } else { true }).next();
        let caduto = !nemici().any(|u| u.vivo() && u.scheda.tipo.as_deref() == self.campo("resa").and_then(|r| r["capo"].as_str()));
        let arresi = vivi > 0 && (caduto || vivi == 1 || capo == Some(true) && vivi * 2 <= tutti);
        if arresi {
            self.scrivi("Chi è ancora in piedi butta le armi: si arrendono.".into());
        }
        arresi
    }
    /// Chi fa la guardia a un posto lascia stare chi ne sta fuori, finché nessuno la ferisce.
    pub(crate) fn non_lo_riguarda(&self, u: usize, q: P) -> bool {
        let io = &self.unita[u];
        let Some(r) = self.campo("guardie").zip(io.scheda.tipo.as_ref()).and_then(|(g, t)| g[&**t].as_array()) else { return false };
        let n: Vec<i32> = r.iter().filter_map(intero).collect();
        n.len() == 4 && io.pf >= io.scheda.pf_max && !((n[0]..=n[2]).contains(&q.x) && (n[1]..=n[3]).contains(&q.y))
    }
    /// Il rumore attira tutti i nemici di questo scontro, non solo gli annegati.
    pub(crate) fn sente_il_rumore(&self) -> bool {
        vero(self.campo("rumore"))
    }
    /// Quale segno lascia la rete, e come si racconta se non sono i figli di Tessa a gettarla.
    pub(crate) fn rete_del_campo(&self, su: usize) -> (String, Option<String>) {
        let testo = |k| self.campo(k).and_then(Value::as_str);
        (testo("rete").unwrap_or("rete").into(), testo("nota_rete").map(|t| t.replace("{}", &self.unita[su].nome)))
    }
    /// Le cose che chiudono lo scontro o che travolgono chi è sulla strada. Falso se la cosa si usa come le altre.
    pub(crate) fn adopera_del_campo(&mut self, u: usize, o: usize) -> bool {
        let cosa = self.cose[o].clone();
        let che = cosa.effetto.as_deref().unwrap_or("");
        if !matches!(che, "fine" | "travolge") {
            return false;
        }
        let testo = cosa.testo.as_deref().unwrap_or("").to_string();
        if let Some(p) = cosa.dati.get("prova") {
            let (abilita, cd) = (p["abilita"].as_str().unwrap_or("atletica"), p["cd"].as_i64().unwrap_or(10) as i32);
            let nome = ABILITA.get(abilita).and_then(|a| a[0].as_str()).unwrap_or("Prova").to_string();
            let r = self.d20_di(u, self.di_prova(u, abilita == "atletica"));
            let tot = r.n + self.unita[u].scheda.bonus_abilita(abilita).unwrap_or(0);
            let (ok, tot) = self.prova(u, r, tot, cd, &nome);
            if !ok {
                let male = cosa.dati.get("male").and_then(Value::as_str).unwrap_or("Non basta.");
                self.scrivi(format!("{}: {tot} contro {cd}. {male}", self.unita[u].nome));
                return true;
            }
        }
        self.cose[o].fatto = Some(true);
        self.segni.insert(cosa.id.to_string(), 1.into());
        self.scrivi(testo);
        if che == "fine" {
            self.finisce(cosa.finisce.as_deref().unwrap_or("vinta"));
        } else {
            self.travolge(&cosa);
        }
        true
    }
    /// Tutti quelli nella zona: tiro salvezza su Destrezza, metà danni a chi lo supera; gli altri finiscono a terra.
    fn travolge(&mut self, cosa: &Cosa) {
        let z: Vec<i32> = cosa.dati.get("zona").and_then(Value::as_array).into_iter().flatten().filter_map(intero).collect();
        let [x0, y0, x1, y1] = z[..] else { return };
        let dado = cosa.dati.get("dado").and_then(Value::as_str).and_then(Dadi::leggi).unwrap_or(Dadi::nuovi(1, 6, 0));
        let cd = cosa.dati.get("cd").and_then(intero).unwrap_or(10);
        let danni = self.rng.tira(dado, false);
        let presi: Vec<usize> = (0..self.unita.len()).filter(|i| self.unita[*i].vivo() && (x0..=x1).contains(&self.unita[*i].pos.x) && (y0..=y1).contains(&self.unita[*i].pos.y)).collect();
        for v in presi {
            let s = Salvezza { ts: DES, cd, v: self.avvantaggiato(v, DES) as i32, piu: 0, inerme: self.cede(v) };
            let (ok, come) = self.salva(v, s);
            let n = if ok { danni / 2 } else { danni };
            self.scrivi(format!("{}, tiro salvezza su Destrezza: {come}. {n} danni{}.", self.unita[v].nome, if ok { "" } else { " e finisce a terra" }));
            self.ferisci(v, n, "contundente", false);
            if !ok && self.unita[v].vivo() {
                self.butta_a_terra(v);
            }
        }
    }
    /// Chi non vede nessuno va a cercare: negli scontri della storia nessuno resta fermo al buio ad aspettare.
    pub(crate) fn cerca(&self, u: usize, chi: Option<usize>) -> Option<P> {
        self.altro.get("campo").or(self.altro.get("difficolta"))?;
        self.passo_verso(u, self.unita[chi?].pos, 1).filter(|_| self.az(u).azione > 0)
    }
    /// Le creature con un'arma a distanza: chi è arciere tira appena può, gli altri solo se non arrivano addosso a nessuno.
    pub(crate) fn tira_da_lontano(&self, u: usize, scelto: usize) -> Option<Azione> {
        let t = self.unita[u].scheda.tiro.as_ref().filter(|_| self.az(u).azione > 0)?;
        let q = self.unita[scelto].pos;
        let passo = || self.passo_verso(u, q, 1).is_some_and(|p| crate::dist(p, q) <= 1);
        if self.impedimento_arma(u, Some(t.arma), scelto).is_some() || self.unita[u].scheda.ia != Ia::Arciere && passo() {
            return None;
        }
        Some(Azione { a: Some(self.unita[scelto].id.clone()), arma: Some(t.arma.id.clone()), ..Azione::di_tipo("attacca") })
    }
}
