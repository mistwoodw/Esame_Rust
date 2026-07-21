use std::collections::HashMap;
use super::interface::StatoDistributore;
use super::states::InAttesaCarta;

pub struct DistributoreAutomatico {
    pub prodotti: HashMap<String, i32>,
    pub prodotto_in_erogazione: Option<String>,
    stato: Option<Box<dyn StatoDistributore>>,
}

impl DistributoreAutomatico {
    pub fn new() -> Self {
        DistributoreAutomatico {
            prodotti: HashMap::new(),
            stato: Some(Box::new(InAttesaCarta {})),
            prodotto_in_erogazione: None,
        }
    }

    pub fn inserisci_carta(&mut self) {
        if let Some(stato) = self.stato.take() {
            self.stato = Some(stato.inserisci_carta());
        }
    }

    pub fn seleziona_prodotto(&mut self, prodotto: String) {
        if let Some(stato) = self.stato.take() {
            self.stato = Some(stato.seleziona_prodotto(self, prodotto));
        }
    }

    pub fn conferma_selezionato(&mut self) {
        if let Some(stato) = self.stato.take() {
            self.stato = Some(stato.conferma_selezionato(self));
        }
    }

    pub fn cancella(&mut self) {
        if let Some(stato) = self.stato.take() {
            self.stato = Some(stato.cancella());
        }
    }

    pub fn preleva_prodotto(&mut self) {
        if let Some(stato) = self.stato.take() {
            self.stato = Some(stato.preleva_prodotto(self));
        }
    }
}