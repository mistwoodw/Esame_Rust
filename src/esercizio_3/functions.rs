use crate::esercizio_3::types::*;

pub fn game_loop(config: &mut Configurazione) {
    let moneta  = Moneta::lancia_moneta();
    match moneta {
        Moneta::Testa => {
            println!("{:?}! Avanti!", moneta);
        }
        Moneta::Croce => {
            config.personaggio.cambia_direzione();
            println!("{:?}! Nuova direzione!", moneta);
        }
    }
    config.muovi();
    println!("{}", config);
    println!("Forza: {}\n", config.personaggio.forza)
}


pub fn gioca(config: &mut Configurazione) {
    config.personaggio.cambia_direzione();
    for _ in 0..config.mosse {
        game_loop(config);
        if config.personaggio.forza <= 0 {
            println!("Hai perso!");
            return;
        }
    }
    println!("Hai vinto!");
}

#[derive(Clone, Debug)]
pub enum Moneta {
    Testa,
    Croce,
}

impl Moneta {
    pub fn lancia_moneta() -> Moneta {
        if rand::random() {
            Moneta::Testa
        } else {
            Moneta::Croce
        }
    }
}