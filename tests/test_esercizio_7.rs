use esame_rust::esercizio_7::asta::{avvia_asta, nuova_asta};
use esame_rust::esercizio_7::prodotti::Prodotto;

#[test]
fn test_creazione_nuova_asta() {
    let prodotto = Prodotto::new("Quadro d'Autore".to_string(), 500, 1000);
    let num_partecipanti = 4;
    let (partecipanti, banditore) = nuova_asta(prodotto, num_partecipanti);

    assert_eq!(partecipanti.len(), num_partecipanti);
    assert_eq!(banditore.elenco_partecipanti.len(), num_partecipanti);

    for (i, p) in partecipanti.iter().enumerate() {
        assert_eq!(p.id, i);
    }

    let esito_condiviso = banditore.esito.lock().unwrap();
    assert!(esito_condiviso.is_none());
}

#[test]
fn test_esecuzione_asta_completa() {
    let prodotto = Prodotto::new("Vaso".to_string(), 500, 1200);
    let (partecipanti, banditore) = nuova_asta(prodotto, 3);
    let esito_condiviso = banditore.esito.clone();

    avvia_asta(partecipanti, banditore);

    // Verifica che l'esito finale sia stato scritto nella bacheca condivisa
    let esito_lock = esito_condiviso.lock().unwrap();
    assert!(esito_lock.is_some());

    let esito = esito_lock.as_ref().unwrap();

    // Se c'è un vincitore, il prezzo finale deve essere almeno pari al prezzo di riserva
    if let Some(vincitore_id) = esito.vincitore {
        assert!(vincitore_id < 3);
        let prezzo = esito.prezzo_finale.unwrap();
        assert!(prezzo >= 1200, "Il prezzo finale deve essere >= del prezzo di riserva");
    }
}

#[test]
fn test_asta_prezzo_riserva_non_raggiungibile() {
    // Prezzo di riserva molto alto (100.000) che supera il budget massimo dei partecipanti (<= 2000)
    let prodotto = Prodotto::new("Diamante".to_string(), 200, 100_000);
    let (partecipanti, banditore) = nuova_asta(prodotto, 3);
    let esito_condiviso = banditore.esito.clone();

    avvia_asta(partecipanti, banditore);

    let esito_lock = esito_condiviso.lock().unwrap();
    assert!(esito_lock.is_some());

    let esito = esito_lock.as_ref().unwrap();
    assert_eq!(esito.vincitore, None);
    assert_eq!(esito.prezzo_finale, None);
}

#[test]
fn test_asta_con_un_solo_partecipante() {
    let prodotto = Prodotto::new("Scultura".to_string(), 300, 500);
    let (partecipanti, banditore) = nuova_asta(prodotto, 1);
    let esito_condiviso = banditore.esito.clone();

    avvia_asta(partecipanti, banditore);

    let esito_lock = esito_condiviso.lock().unwrap();
    assert!(esito_lock.is_some());
}
