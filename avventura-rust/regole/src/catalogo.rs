//! Mappe e creature. Quelle dentro il programma sono la base; una storia ne porta di sue, che le sostituiscono o se ne aggiungono.
//! Le fonti sono in avventura/storia/: si cambiano lì, e `compila.mjs` le mette in `capitolo1.json`.
use crate::schede::{json, Oggetto, Scheda};
use std::sync::{LazyLock, RwLock};

struct Catalogo {
    mappe: Oggetto,
    creature: Oggetto,
}
static BASE: LazyLock<Catalogo> = LazyLock::new(|| Catalogo { mappe: json(include_str!("../../../avventura/storia/mappe.json")), creature: json(include_str!("../../../avventura/storia/creature.json")) });
static ORA: RwLock<Option<&'static Catalogo>> = RwLock::new(None);

fn ora() -> &'static Catalogo {
    ORA.read().unwrap_or_else(|e| e.into_inner()).unwrap_or_else(|| &BASE)
}
pub fn mappe() -> &'static Oggetto {
    &ora().mappe
}
pub fn creature() -> &'static Oggetto {
    &ora().creature
}
fn sopra(base: &Oggetto, nuove: Option<&Oggetto>) -> Oggetto {
    let mut o = base.clone();
    o.extend(nuove.into_iter().flatten().map(|(k, v)| (k.clone(), v.clone())));
    o
}
/// La base con sopra ciò che porta una storia, senza cambiare ciò che si sta usando.
pub fn unite(mappe: Option<&Oggetto>, creature: Option<&Oggetto>) -> (Oggetto, Oggetto) {
    (sopra(&BASE.mappe, mappe), sopra(&BASE.creature, creature))
}
/// La scheda di una creatura si legge come in battaglia.
pub fn controlla_creatura(c: &Oggetto) -> Result<(), String> {
    let mut o = c.clone();
    o.remove("nome");
    o.remove("ca");
    Scheda::leggi(o).map(|_| ())
}
/// D'ora in poi valgono la base e, sopra, queste. Quelle di prima restano in memoria per chi le sta ancora leggendo:
/// si cambia solo quando si carica una storia diversa, cioè all'avvio (o, nel server, dopo `compila.mjs`).
pub fn usa(mappe: Option<&Oggetto>, creature: Option<&Oggetto>) {
    let (mappe, creature) = unite(mappe, creature);
    let nuovo = Catalogo { mappe, creature };
    let mut c = ORA.write().unwrap_or_else(|e| e.into_inner());
    let ora = c.unwrap_or_else(|| &BASE);
    if ora.mappe != nuovo.mappe || ora.creature != nuovo.creature {
        *c = Some(Box::leak(Box::new(nuovo)));
    }
}
