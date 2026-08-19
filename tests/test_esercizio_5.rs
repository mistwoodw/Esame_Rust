use esame_rust::esercizio_5::context::DistributoreAutomatico;
use esame_rust::esercizio_5::states::*;

#[test]
fn test_creazione_distributore() {
    let distributore = DistributoreAutomatico::new();
    assert!(distributore.prodotti.is_empty());
    assert_eq!(distributore.prodotto_in_erogazione, None);
    assert!(distributore.stato.is_some());
}

#[test]
fn test_seleziona_prodotto_esistente() {
    let mut distributore = DistributoreAutomatico::new();
    distributore.prodotti.insert("Acqua".to_string(), 5);
    distributore.stato = Some(Box::new(CartaAccettata {}));

    distributore.seleziona_prodotto("Acqua".to_string());

    assert_eq!(distributore.prodotto_in_erogazione, Some("Acqua".to_string()));
}

#[test]
fn test_seleziona_prodotto_inesistente() {
    let mut distributore = DistributoreAutomatico::new();
    distributore.stato = Some(Box::new(CartaAccettata {}));

    distributore.seleziona_prodotto("Fanta".to_string());

    assert_eq!(distributore.prodotto_in_erogazione, None);
}

#[test]
fn test_flusso_erogazione_con_successo() {
    let mut distributore = DistributoreAutomatico::new();
    distributore.prodotti.insert("Caffe".to_string(), 2);
    
    distributore.prodotto_in_erogazione = Some("Caffe".to_string());
    distributore.stato = Some(Box::new(SelezionatoProdotto {}));

    distributore.conferma_selezionato();
    distributore.preleva_prodotto();

    assert_eq!(distributore.prodotti.get("Caffe"), Some(&1));
    assert_eq!(distributore.prodotto_in_erogazione, None);
}

#[test]
fn test_prodotto_esaurito() {
    let mut distributore = DistributoreAutomatico::new();
    distributore.prodotti.insert("Caffe".to_string(), 0);
    
    distributore.prodotto_in_erogazione = Some("Caffe".to_string());
    distributore.stato = Some(Box::new(SelezionatoProdotto {}));

    distributore.conferma_selezionato();
    distributore.preleva_prodotto();

    assert_eq!(distributore.prodotti.get("Caffe"), Some(&0));
}

#[test]
fn test_cancellazione_operazione() {
    let mut distributore = DistributoreAutomatico::new();
    distributore.stato = Some(Box::new(CartaAccettata {}));

    distributore.cancella();

    distributore.prodotti.insert("Acqua".to_string(), 5);
    distributore.seleziona_prodotto("Acqua".to_string());

    assert_eq!(distributore.prodotto_in_erogazione, None);
}