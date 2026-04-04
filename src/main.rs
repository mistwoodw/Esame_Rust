use esame_rust::esercizio_3::types::*;
use esame_rust::esercizio_3::functions::*;

fn main() {
    let mut pers = Personaggio::new("luke".to_string(), 10);
    let mut campo = Campo::new(10, 40);
    pers.init(&campo);
    let mut conf = Configurazione {
        campo,
        personaggio: pers,
        mosse: 500,
    };
    gioca(&mut conf);
}
