use esame_rust::esercizio_3::types::*;
use esame_rust::esercizio_3::functions::*;
use esame_rust::esercizio_5::context::DistributoreAutomatico;
use esame_rust::esercizio_6::persona::Person;
use esame_rust::esercizio_6::persone::Persone;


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

fn main5() {
    let mut distributore_prova = DistributoreAutomatico::new();
    distributore_prova.prodotti.insert("Acqua".to_string(), 10);
    distributore_prova.prodotti.insert("Cola".to_string(), 5);
}

fn main() {
    let mut persone = Persone::new();
    persone.set_madre("Luca", "Maria");
    let luca = persone.cerca_persona("Luca").unwrap();
    let maria = persone.cerca_persona("Maria").unwrap();
    println!("{}",luca.borrow());
    println!("{}",maria.borrow());
    persone.stampa("Luca");
    persone.stampa("goivanni");
}
