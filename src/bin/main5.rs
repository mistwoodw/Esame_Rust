use esame_rust::esercizio_5::context::DistributoreAutomatico;
use esame_rust::esercizio_5::states::CartaAccettata;

fn main() {
    let mut distributore = DistributoreAutomatico::new();
    distributore.prodotti.insert("Acqua".to_string(), 5);
    distributore.prodotti.insert("Cola".to_string(), 3);

    distributore.stato = Some(Box::new(CartaAccettata {}));
    distributore.seleziona_prodotto("Acqua".to_string());
    distributore.conferma_selezionato();
    distributore.preleva_prodotto();
}
