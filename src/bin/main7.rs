use esame_rust::esercizio_7::asta::{avvia_asta, nuova_asta};
use esame_rust::esercizio_7::prodotti::Prodotto;

fn main() {
    let quadro = Prodotto::new(
        String::from("Quadro"),
        1000, 
        1500, 
    );

    println!("Prodotto all'asta:");
    println!("  - Descrizione: {}", quadro.descrizione);
    println!("  - Prezzo Base: {}", quadro.base_asta);
    println!("  - Prezzo di Riserva: {}\n", quadro.prezzo_riserva);

    let numero_partecipanti = 10;
    println!(
        "Creazione di {} partecipanti con thread dedicati...\n",
        numero_partecipanti
    );

    let (partecipanti, banditore) = nuova_asta(quadro, numero_partecipanti);

    avvia_asta(partecipanti, banditore);
}
