//! L'inizio di chi si scrive il passato: lo sceglie il modello dello studio. Si chiede appena chi gioca lascia il passo del background,
//! perché il modello spento ci mette anche 40 secondi: così «Comincia» di solito trova la risposta già pronta.
//! Studio spento, lento o risposta sbagliata: nessuna risposta, e decide `storia::origine`.
use crate::studio;
use serde_json::Value;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use storia::origine;
use tokio::sync::watch;

/// Quanto può aspettare chi preme «Comincia».
const PAZIENZA: Duration = Duration::from_secs(5);
/// Quanto si aspetta lo studio, che intanto può dover caricare il modello.
const SCADENZA: Duration = Duration::from_secs(90);
/// Null: lo studio non ha saputo rispondere. None: sta ancora pensando.
type Esito = watch::Receiver<Option<Value>>;

#[derive(Default)]
pub struct Inizi {
    /// L'ultimo passato chiesto. Conta solo il testo: cambiare classe o abilità non fa chiedere di nuovo.
    ora: Mutex<Option<(String, Esito)>>,
    /// Allo studio si fa una domanda per volta, anche per le battute da adattare.
    pub turno: Arc<tokio::sync::Mutex<()>>,
}

async fn domanda(porta: u16, corpo: &str) -> Value {
    let r = studio::chiedi(porta, "POST", "/api/avventura/inizio", true, corpo.as_bytes(), SCADENZA).await;
    r.filter(|r| r.codice == 200).and_then(|r| serde_json::from_slice(&r.corpo).ok()).unwrap_or(Value::Null)
}
impl Inizi {
    /// Comincia a chiedere, senza aspettare. Lo stesso testo si chiede di nuovo solo se la prima volta è andata male.
    pub fn prepara(&self, porta: u16, scelte: &Value) -> Option<Esito> {
        let corpo = origine::domanda(scelte)?;
        let passato = corpo["passato"].as_str()?.to_string();
        let mut ora = self.ora.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, e)) = ora.as_ref().filter(|(t, e)| *t == passato && *e.borrow() != Some(Value::Null)) {
            return Some(e.clone());
        }
        let (dice, esito) = watch::channel(None);
        *ora = Some((passato, esito.clone()));
        let turno = self.turno.clone();
        tokio::spawn(async move {
            let _mio = turno.lock().await;
            // se intanto il testo è cambiato non l'aspetta più nessuno
            if !dice.is_closed() {
                let r = domanda(porta, &corpo.to_string()).await;
                let _ = dice.send(Some(r));
            }
        });
        Some(esito)
    }
    pub fn chiesto(&self, passato: &str) -> bool {
        self.ora.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|(t, _)| t == passato)
    }
    /// La risposta del modello a un passato già chiesto, senza fretta; Null se non si è chiesto, perché magari si sta ancora scrivendo.
    pub async fn gia_chiesta(&self, passato: &str) -> Value {
        let e = self.ora.lock().unwrap_or_else(|e| e.into_inner()).as_ref().filter(|(t, _)| t == passato).map(|x| x.1.clone());
        let Some(mut e) = e else { return Value::Null };
        let _ = e.wait_for(Option::is_some).await;
        let r = e.borrow().clone();
        r.unwrap_or(Value::Null)
    }
    /// La risposta del modello, o Null.
    pub async fn risposta(&self, porta: u16, scelte: &Value) -> Value {
        let Some(mut e) = self.prepara(porta, scelte) else { return Value::Null };
        let _ = tokio::time::timeout(PAZIENZA, e.wait_for(Option::is_some)).await;
        let r = e.borrow().clone();
        r.unwrap_or(Value::Null)
    }
}
