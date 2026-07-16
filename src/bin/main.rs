use esame_rust::esercizio_3::types::*;
use esame_rust::esercizio_3::functions::*;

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
    
}
