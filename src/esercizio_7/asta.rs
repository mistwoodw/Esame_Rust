use super::banditore;
use super::partecipanti;
use super::prodotti;
use std::sync::{mpsc, Arc, Mutex};

pub fn nuova_asta(prodotto: prodotti::Prodotto, numero_partecipanti: usize) -> (Vec<partecipanti::Partecipante<partecipanti::Registrazione>>, banditore::Banditore<banditore::Avvio>) {
    let mut partecipanti = Vec::new();
    let mut elenco_partecipanti: Vec<(mpsc::Sender<banditore::MessaggioBanditore>, bool)> = Vec::new();
    let esito = Arc::new(Mutex::new(None));
    let (p_tx,p_rx) = mpsc::channel();

    for i in 0..numero_partecipanti {
        let (b_tx,b_rx) = mpsc::channel();
        let partecipante = partecipanti::Partecipante::new(i, p_tx.clone(), b_rx, esito.clone());
        partecipanti.push(partecipante);
        elenco_partecipanti.push((b_tx, true));    
    }

    let banditore = banditore::Banditore::new(prodotto, elenco_partecipanti, p_rx, esito.clone());
    (partecipanti, banditore)
}

pub fn crea_thread_partecipanti(partecipanti: Vec<partecipanti::Partecipante<partecipanti::Registrazione>>) -> Vec<std::thread::JoinHandle<()>> {
    let mut handles = Vec::new();
    for partecipante in partecipanti {
        let handle = std::thread::spawn(move || {
            partecipante.run()
        });
        handles.push(handle);
    }
    handles
}

pub fn avvia_asta(
    partecipanti: Vec<partecipanti::Partecipante<partecipanti::Registrazione>>, 
    banditore: banditore::Banditore<banditore::Avvio>
) {
    let handles = crea_thread_partecipanti(partecipanti);
    banditore.run();
    for h in handles {
        h.join().unwrap();
    }
    
    println!("Main: Tutti i thread sono terminati con successo.");
}
