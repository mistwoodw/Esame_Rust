use super::banditore::MessaggioBanditore;
use super::prodotti::EsitoAsta;
use std::sync::{Arc, Mutex, mpsc};

pub struct Registrazione;
pub struct Attivo;
pub struct Abbandono;
pub struct Termine;

pub enum MessaggioPartecipante {
    Registrazione(usize),
    //usize identifica il partecipante con il proprio id per permettere al banditore di distinguere i messaggi ricevuti
    Rilancio { id: usize, importo: i32 },
    Abbandono(usize),
}

pub struct Partecipante<S> {
    pub id: usize,
    pub budget: i32,
    pub tx: mpsc::Sender<MessaggioPartecipante>,
    pub rx: mpsc::Receiver<MessaggioBanditore>,
    pub esito: Arc<Mutex<Option<EsitoAsta>>>,
    pub stato: S,
}

impl Partecipante<Registrazione> {
    pub fn new(
        id: usize,
        tx: mpsc::Sender<MessaggioPartecipante>,
        rx: mpsc::Receiver<MessaggioBanditore>,
        esito: Arc<Mutex<Option<EsitoAsta>>>,
    ) -> Partecipante<Registrazione> {
        let portafoglio = rand::random_range(15..=20) * 100;
        Partecipante {
            id,
            budget: portafoglio,
            tx,
            rx,
            esito,
            stato: Registrazione,
        }
    }

    // messaggio di conferma partecipazione asta
    pub fn ping_partecipante(self) -> Partecipante<Attivo> {
        self.tx
            .send(MessaggioPartecipante::Registrazione(self.id))
            .unwrap();

        Partecipante {
            id: self.id,
            budget: self.budget,
            tx: self.tx,
            rx: self.rx,
            esito: self.esito,
            stato: Attivo,
        }
    }

    pub fn run(self) {
        let partecipante_attivo = self.ping_partecipante();
        let partecipante_abbandono = partecipante_attivo.rilancia_o_abbandona();
        let partecipante_curioso = partecipante_abbandono.guarda_bacheca();
        partecipante_curioso.leggi_bacheca();
    }
}

impl Partecipante<Attivo> {
    pub fn rilancia_o_abbandona(self) -> Partecipante<Abbandono> {
        let mut base: i32 = 0;
        // il loop prosegue fino all'abbandono o alla chiusura dell'asta
        while let Ok(msg) = self.rx.recv() {
            match msg {
                // il partecipante registra il valore della base d'asta
                MessaggioBanditore::AvvioAsta {
                    descrizione: _,
                    base_asta,
                } => {
                    base = base_asta;
                }
                // il partecipante rilancia (con un incremento prestabilito) o abbandona
                MessaggioBanditore::NuovoPrezzo(prezzo_minimo) => {
                    let incremento = (base * 10 / 100).max(1);
                    let prezzo_rilancio = prezzo_minimo + incremento;
                    if self.scelta_rilancio_o_abbandono(prezzo_rilancio, base) {
                        let _ = self.tx.send(MessaggioPartecipante::Rilancio {
                            id: self.id,
                            importo: prezzo_rilancio,
                        });
                        println!(
                            "Partecipante {} ha rilanciato con importo {}",
                            self.id, prezzo_rilancio
                        );
                    } else {
                        let _ = self.tx.send(MessaggioPartecipante::Abbandono(self.id));
                        println!("Partecipante {} ha abbandonato l'asta", self.id);
                        break;
                    }
                }
                MessaggioBanditore::ChiusuraAsta(_) => {
                    break;
                }
                _ => {}
            }
        }
        Partecipante {
            id: self.id,
            budget: self.budget,
            tx: self.tx,
            rx: self.rx,
            esito: self.esito,
            stato: Abbandono,
        }
    }

    // logica di decisione di abbandono casuale
    pub fn scelta_rilancio_o_abbandono(&self, prezzo_rilancio: i32, base: i32) -> bool {
        if prezzo_rilancio > self.budget || self.budget <= base {
            false
        } else {
            if rand::random_ratio(
                (self.budget - prezzo_rilancio) as u32,
                (self.budget - base) as u32,
            ) {
                true
            } else {
                false
            }
        }
    }
}

impl Partecipante<Abbandono> {
    pub fn guarda_bacheca(self) -> Partecipante<Termine> {
        // consuma tutti i messaggi del banditore fino al messaggio di pubblicazione dell'esito
        while let Ok(msg) = self.rx.recv() {
            if let MessaggioBanditore::PubblicazioneEsito = msg {
                break;
            }
        }
        Partecipante {
            id: self.id,
            budget: self.budget,
            tx: self.tx,
            rx: self.rx,
            esito: self.esito,
            stato: Termine,
        }
    }
}

impl Partecipante<Termine> {
    pub fn leggi_bacheca(self) {
        let memoria_condivisa = self.esito.lock().unwrap();
        if let Some(esito) = memoria_condivisa.as_ref() {
            println!(
                "Partecipante {} ha visionato la bacheca: {:?}",
                self.id, esito
            );
        }
    }
}
