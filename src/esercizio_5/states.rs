use super::context::DistributoreAutomatico;
use super::interface::StatoDistributore;
use rand;

pub struct InAttesaCarta;
pub struct CartaAccettata;
pub struct SelezionatoProdotto;
pub struct ProdottoEsaurito;
pub struct ProdottoDisponibile;

impl StatoDistributore for InAttesaCarta {
    fn inserisci_carta(self: Box<Self>) -> Box<dyn StatoDistributore> {
        let accettata: bool = rand::random();
        if accettata {
            println!("Carta accettata.");
            Box::new(CartaAccettata {})
        } else {
            println!("Operazione non Valida.");
            self
        }
    }

    fn seleziona_prodotto(self: Box<Self>, _: &mut DistributoreAutomatico, _: String) -> Box<dyn StatoDistributore> {println!("Operazione non valida.");self}
    fn conferma_selezionato(self: Box<Self>, _: &mut DistributoreAutomatico) -> Box<dyn StatoDistributore> {println!("Operazione non valida.");self}
    fn cancella(self: Box<Self>) -> Box<dyn StatoDistributore> {println!("Operazione non valida.");self}
    fn preleva_prodotto(self: Box<Self>, _: &mut DistributoreAutomatico) -> Box<dyn StatoDistributore> {println!("Operazione non valida.");self}

}

impl StatoDistributore for CartaAccettata {
    fn seleziona_prodotto(self: Box<Self>, distributore: &mut DistributoreAutomatico, prodotto: String) -> Box<dyn StatoDistributore> {
        if distributore.prodotti.contains_key(&prodotto) {
            println!("Prodotto {} presente.", prodotto);
            distributore.prodotto_in_erogazione = Some(prodotto);
            Box::new(SelezionatoProdotto {})
        }
        else {
        println!("Scegli altro prodotto.");
        self
        }
    }

    fn cancella(self: Box<Self>) -> Box<dyn StatoDistributore> {
        println!("Operazione cancellata.");
        Box::new(InAttesaCarta {})
    }

    fn inserisci_carta(self: Box<Self>) -> Box<dyn StatoDistributore> {println!("Operazione non valida.");self}
    fn conferma_selezionato(self: Box<Self>, _: &mut DistributoreAutomatico) -> Box<dyn StatoDistributore> {println!("Operazione non valida.");self}
    fn preleva_prodotto(self: Box<Self>, _: &mut DistributoreAutomatico) -> Box<dyn StatoDistributore> {println!("Operazione non valida.");self}

}

impl StatoDistributore for SelezionatoProdotto {
    fn conferma_selezionato(self: Box<Self>, distributore: &mut DistributoreAutomatico) -> Box<dyn StatoDistributore> {
        if let Some(prodotto) = &distributore.prodotto_in_erogazione {
            if let Some(quantita) = distributore.prodotti.get(prodotto) {
                if *quantita > 0 {
                    println!("Prodotto {} disponibile.", prodotto);
                    return Box::new(ProdottoDisponibile {})
                } else {
                    println!("Prodotto {} esaurito.", prodotto);
                    return Box::new(ProdottoEsaurito {})
                }
            }
        }
        println!("Errore nella scelta del prodotto.");
        distributore.prodotto_in_erogazione = None;
        Box::new(InAttesaCarta {})
    }

    fn cancella(self: Box<Self>) -> Box<dyn StatoDistributore> {
        println!("Operazione cancellata.");
        Box::new(InAttesaCarta {})
    }

    fn inserisci_carta(self: Box<Self>) -> Box<dyn StatoDistributore> {println!("Operazione non valida.");self}
    fn seleziona_prodotto(self: Box<Self>, _: &mut DistributoreAutomatico, _: String) -> Box<dyn StatoDistributore> {println!("Operazione non valida.");self}
    fn preleva_prodotto(self: Box<Self>, _: &mut DistributoreAutomatico) -> Box<dyn StatoDistributore> {println!("Operazione non valida.");self}

}

impl StatoDistributore for ProdottoEsaurito {
    fn cancella(self: Box<Self>) -> Box<dyn StatoDistributore> {
        println!("Operazione cancellata.");
        Box::new(InAttesaCarta {})
    }
    
    fn inserisci_carta(self: Box<Self>) -> Box<dyn StatoDistributore> {println!("Operazione non valida.");self}
    fn seleziona_prodotto(self: Box<Self>, _: &mut DistributoreAutomatico, _: String) -> Box<dyn StatoDistributore> {println!("Operazione non valida.");self}
    fn conferma_selezionato(self: Box<Self>, _: &mut DistributoreAutomatico) -> Box<dyn StatoDistributore> {println!("Operazione non valida.");self}
    fn preleva_prodotto(self: Box<Self>, _: &mut DistributoreAutomatico) -> Box<dyn StatoDistributore> {println!("Operazione non valida.");self}

}

impl StatoDistributore for ProdottoDisponibile{
    fn preleva_prodotto(self: Box<Self>, distributore: &mut DistributoreAutomatico) -> Box<dyn StatoDistributore> {
        if let Some(prodotto) = distributore.prodotto_in_erogazione.take() {
            if let Some(quantita) = distributore.prodotti.get_mut(&prodotto) {
                *quantita -= 1;
            println!("Erogazione del {}.", prodotto);
            return Box::new(InAttesaCarta {})
            }
        }
        println!("Errore nell'erogazione del prodotto.");
        Box::new(InAttesaCarta {})
    }
    
    fn inserisci_carta(self: Box<Self>) -> Box<dyn StatoDistributore> {println!("Operazione non valida.");self}
    fn seleziona_prodotto(self: Box<Self>, _: &mut DistributoreAutomatico, _: String) -> Box<dyn StatoDistributore> {println!("Operazione non valida.");self}
    fn conferma_selezionato(self: Box<Self>, _: &mut DistributoreAutomatico) -> Box<dyn StatoDistributore> {println!("Operazione non valida.");self}
    fn cancella(self: Box<Self>) -> Box<dyn StatoDistributore> {println!("Operazione non valida.");self}

}

/*
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inserisci_carta() {
        let mut distributore = DistributoreAutomatico::new();
        distributore.stato = Some(Box::new(InAttesaCarta {}));
        distributore.inserisci_carta();
        assert!(distributore.stato.unwrap() == Box::new(CartaAccettata {}) || Box::new(InAttesaCarta {}));
    }

    #[test]
    fn test_seleziona_prodotto() {
        let mut distributore = DistributoreAutomatico::new();
        distributore.stato = Box::new(CartaAccettata {});
        distributore
            .stato
            .seleziona_prodotto(&mut distributore, "pippo".to_string());
        assert!(distributore.stato == Box::new(CartaAccettata {}));
        distributore
            .stato
            .seleziona_prodotto(&mut distributore, "Acqua".to_string());
        assert!(distributore.stato == Box::new(SelezionatoProdotto {}));
    }
}
*/