use rand::prelude::*;

pub struct Campo {
    dimensione: usize,
    mappa: Vec<Vec<Cella>>,
}

#[derive(Clone, Copy, Debug)]
pub enum Cella {
    Vuota,
    Cibo(u32),
    Veleno(u32),
    Personaggio,
}

pub struct Personaggio {
    nome: String,
    x: usize,
    y: usize,
    direzione: Direzione,
    forza: u32,
}

pub enum Direzione {
    Su,
    Giu,
    Destra,
    Sinistra,
}

impl Campo {
    pub fn new(dimensione: usize, num_oggetti: usize) -> Campo {
        assert!(dimensione * dimensione >= 2 * num_oggetti + 1,
            "Errore critico: la griglia {}x{} è troppo piccola per {} oggetti!",
            dimensione,dimensione, num_oggetti);
        let mut nuovo_campo = Vec::new();
        let mut lista_campo = vec![Cella::Vuota; dimensione*dimensione-2*num_oggetti-1];
        let mut rng = rand::rng();
        for _ in 0..num_oggetti {
            lista_campo.push(Cella::Cibo(rng.random_range(0..10)));
            lista_campo.push(Cella::Veleno(rng.random_range(0..10)));
        }
        lista_campo.push(Cella::Personaggio);
        lista_campo.shuffle(&mut rng);
        for _r in 0..dimensione {
            let mut riga_corrente = vec![];
            for _c in 0..dimensione {
                if let Some(nuova_cella) = lista_campo.pop() {
                    riga_corrente.push(nuova_cella);
                }
            }
            nuovo_campo.push(riga_corrente);
        }
        Campo {
            dimensione,
            mappa: nuovo_campo,
        }
    }

    pub fn new1(dimensione: usize) -> Campo {
        let mut nuovo_campo = Vec::new();
        let mut rng = rand::rng();
        for _r in 0..dimensione {
            let mut riga_corrente = vec![];
            for _c in 0..dimensione {
                let nuova_cella = match rng.random_range(0..3) {
                    0 => Cella::Cibo(rng.random_range(0..10)),
                    1 => Cella::Veleno(rng.random_range(0..10)),
                    _ => Cella::Vuota,
                };
                riga_corrente.push(nuova_cella);
            }
            nuovo_campo.push(riga_corrente);
        }
        Campo {
            dimensione,
            mappa: nuovo_campo,
        }
    }

    pub fn stampa_campo(&self) {
        for r in 0..self.dimensione {
            for c in 0..self.dimensione {
                (&self.mappa[r][c]).stampa_cella();
            }
            println!("");
        }
    }
}

impl Cella {
    pub fn stampa_cella(&self) {
        match &self {
            Cella::Vuota => print!("_ "),
            Cella::Cibo(_) => print!("C "),
            Cella::Veleno(_) => print!("V "),
            Cella::Personaggio => print!("P "),
        };
    }
}
