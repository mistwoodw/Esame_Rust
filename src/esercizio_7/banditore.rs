use super::partecipanti::MessaggioPartecipante;
use super::prodotti::{EsitoAsta, Prodotto};
use std::sync::{Arc, Mutex, mpsc};

pub struct Avvio;
pub struct Rilanci;
pub struct Conclusione;

pub enum MessaggioBanditore {
    AvvioAsta { descrizione: String, base_asta: i32 },
    NuovoPrezzo(i32),
    ChiusuraAsta(bool),
    PubblicazioneEsito,
}

pub struct Banditore<S> {
    pub prodotto: Prodotto,
    pub elenco_partecipanti: Vec<(mpsc::Sender<MessaggioBanditore>, bool)>, //tx, partecipante_attivo
    pub ultimo_rilancio: Option<(usize, i32)>, //id_partecipante, importo
    pub rx: mpsc::Receiver<MessaggioPartecipante>,
    pub esito: Arc<Mutex<Option<EsitoAsta>>>,
    pub stato: S,
}

impl Banditore<Avvio> {
    pub fn new(
        prodotto: Prodotto,
        elenco_partecipanti: Vec<(mpsc::Sender<MessaggioBanditore>, bool)>,
        rx: mpsc::Receiver<MessaggioPartecipante>,
        esito: Arc<Mutex<Option<EsitoAsta>>>,
    ) -> Banditore<Avvio> {
        Banditore {
            prodotto,
            elenco_partecipanti,
            ultimo_rilancio: None,
            rx,
            esito,
            stato: Avvio,
        }
    }

    pub fn verifica_registrazioni(self) -> Banditore<Rilanci> {
        for _ in 0..self.elenco_partecipanti.len() {
            let _msg = self.rx.recv().unwrap();
        }
        for p in &self.elenco_partecipanti {
            p.0.send(MessaggioBanditore::AvvioAsta {
                descrizione: self.prodotto.descrizione.clone(),
                base_asta: self.prodotto.base_asta,
            })
            .unwrap();
        }
        Banditore {
            prodotto: self.prodotto,
            elenco_partecipanti: self.elenco_partecipanti,
            ultimo_rilancio: None,
            rx: self.rx,
            esito: self.esito,
            stato: Rilanci,
        }
    }

    pub fn run(self) {
        let banditore_rilanci = self.verifica_registrazioni();
        for p in &banditore_rilanci.elenco_partecipanti {
            p.0.send(MessaggioBanditore::NuovoPrezzo(
                banditore_rilanci.prodotto.base_asta,
            ))
            .unwrap();
        }
        let banditore_conclusione = banditore_rilanci.conduzione();
        banditore_conclusione.pubblica_esiti();
    }
}

impl Banditore<Rilanci> {
    pub fn conduzione(mut self) -> Banditore<Conclusione> {
        let mut num_part_att = self.elenco_partecipanti.len();
        let mut check_loop = num_part_att > 0;
        while check_loop {
            match self.rx.recv() {
                Ok(MessaggioPartecipante::Rilancio { id, importo }) => {
                    let prezzo_da_battere = match self.ultimo_rilancio {
                        Some((_, importo_ultimo_rilancio)) => importo_ultimo_rilancio,
                        None => self.prodotto.base_asta,
                    };
                    if importo > prezzo_da_battere {
                        self.ultimo_rilancio = Some((id, importo));
                        println!(
                            "Banditore: Nuovo rilancio da partecipante {} con importo {}",
                            id, importo
                        );
                        if num_part_att <= 1 {
                            check_loop = false;
                        } else {
                            self.broadcast_nuovo_prezzo();
                        }
                    }
                }

                Ok(MessaggioPartecipante::Abbandono(id)) => {
                    if self.elenco_partecipanti[id].1 {
                        self.elenco_partecipanti[id].1 = false;
                        num_part_att -= 1;
                    }
                    if num_part_att == 1 {
                        // se l'ultimo partecipante ha rilanciato per ultimo allora l'asta è conclusa
                        if let Some((id_ultimo_rilancio, _)) = self.ultimo_rilancio {
                            if id_ultimo_rilancio != id {
                                check_loop = false;
                            }
                        }
                    } else if num_part_att == 0 {
                        check_loop = false;
                    }
                }

                Ok(MessaggioPartecipante::Registrazione(_)) => {}

                Err(_) => {
                    check_loop = false;
                }
            }
        }
        self.broadcast_chiusura_asta();
        Banditore {
            prodotto: self.prodotto,
            elenco_partecipanti: self.elenco_partecipanti,
            ultimo_rilancio: self.ultimo_rilancio,
            rx: self.rx,
            esito: self.esito,
            stato: Conclusione,
        }
    }

    fn broadcast_nuovo_prezzo(&self) {
        if let Some((id_leader, importo)) = self.ultimo_rilancio {
            for (i, (tx_partecipante, stato_partecipante)) in
                self.elenco_partecipanti.iter().enumerate()
            {
                if *stato_partecipante && i != id_leader {
                    let _ = tx_partecipante.send(MessaggioBanditore::NuovoPrezzo(importo));
                }
            }
        }
    }

    fn broadcast_chiusura_asta(&self) {
        let n = self.elenco_partecipanti.len();
        if let Some((id_ultimo_rilancio, importo_ultimo_rilancio)) = self.ultimo_rilancio {
            for i in 0..n {
                let tx = &self.elenco_partecipanti[i].0;
                let is_winner = i == id_ultimo_rilancio
                    && importo_ultimo_rilancio >= self.prodotto.prezzo_riserva;
                let _ = tx.send(MessaggioBanditore::ChiusuraAsta(is_winner));
            }
        } else {
            for (tx, _) in &self.elenco_partecipanti {
                let _ = tx.send(MessaggioBanditore::ChiusuraAsta(false));
            }
        }
    }
}

impl Banditore<Conclusione> {
    pub fn pubblica_esiti(self) {
        let mut memoria_condivisa = self.esito.lock().unwrap();
        let (vincitore, prezzo_finale) = match self.ultimo_rilancio {
            Some((id, importo)) if importo >= self.prodotto.prezzo_riserva => {
                (Some(id), Some(importo))
            }
            _ => (None, None), // Nessuna offerta o riserva non raggiunta
        };
        *memoria_condivisa = Some(EsitoAsta {
            prodotto: self.prodotto,
            vincitore,
            prezzo_finale,
        });

        println!("Banditore: Asta conclusa ed esito pubblicato nel server.");
        for (tx, _) in &self.elenco_partecipanti {
            let _ = tx.send(MessaggioBanditore::PubblicazioneEsito);
        }
    }
}
