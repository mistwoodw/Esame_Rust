use esame_rust::esercizio_3::types::*;
use esame_rust::esercizio_3::functions::*;
use esame_rust::esercizio_5::context::DistributoreAutomatico;

fn main3() {
    let mut pers = Personaggio::new("luke".to_string(), 10);
    let mut campo = Campo::new(5, 5);
    pers.init(&campo);
    let mut conf = Configurazione {
        campo,
        personaggio: pers,
        mosse: 10,
    };
    gioca(&mut conf);
}

fn main() {
    let mut distributore_prova = DistributoreAutomatico::new();
    distributore_prova.prodotti.insert("Acqua".to_string(), 10);
    distributore_prova.prodotti.insert("Cola".to_string(), 5);
}
