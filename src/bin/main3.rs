use esame_rust::esercizio_3::functions::*;
use esame_rust::esercizio_3::types::*;

fn main() {
    let mut pers = Personaggio::new("Luke".to_string(), 15);
    // Griglia 5x5 con 5 cibi e 5 veleni
    let campo = Campo::new(5, 5);
    pers.init(&campo);

    let mut conf = Configurazione {
        campo,
        personaggio: pers,
        mosse: 15,
    };

    println!("Configurazione Iniziale:");
    println!("{}", conf);
    println!("Forza iniziale: {}", conf.personaggio.forza);
    println!("Numero di mosse massime: {}\n", conf.mosse);
    println!("--- Inizio Partita ---");

    gioca(&mut conf);
}
