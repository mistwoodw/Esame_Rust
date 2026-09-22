use rand::prelude::*;
use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub struct Campo {
    pub dimensione: usize,
    pub mappa: Vec<Vec<Cella>>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Cella {
    Vuota,
    Cibo(i32),
    Veleno(i32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Personaggio {
    pub nome: String,
    pub x: usize,
    pub y: usize,
    pub direzione: Direzione,
    pub forza: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Direzione {
    Su,
    Giu,
    Destra,
    Sinistra,
}

#[derive(Clone, Debug)]
pub struct Configurazione {
    pub campo: Campo,
    pub personaggio: Personaggio,
    pub mosse: usize,
}

impl Campo {
    pub fn new(dimensione: usize, num_oggetti: usize) -> Campo {
        assert!(
            dimensione * dimensione >= 2 * num_oggetti + 1,
            "Errore critico: la griglia {}x{} è troppo piccola per {} oggetti!",
            dimensione,
            dimensione,
            num_oggetti
        );
        let mut nuovo_campo = Vec::new();
        let mut lista_campo = vec![Cella::Vuota; dimensione * dimensione - 2 * num_oggetti];
        let mut rng = rand::rng();
        for _ in 0..num_oggetti {
            lista_campo.push(Cella::Cibo(rng.random_range(0..10)));
            lista_campo.push(Cella::Veleno(rng.random_range(0..10)));
        }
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
}

// display del campo di gioco, nel loop avviene il controllo della presenza del personaggio in una cella o la rappresentaizione di una cella
impl fmt::Display for Configurazione {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for _ in 0..self.campo.dimensione + 2 {
            write!(f, "  ⬜️ ")?;
        }
        writeln!(f)?;
        for r in 0..self.campo.dimensione {
            write!(f, "  ⬜️ ")?;
            for c in 0..self.campo.dimensione {
                if r == self.personaggio.x && c == self.personaggio.y {
                    write!(f, "{}", self.personaggio)?;
                } else {
                    write!(f, "{}", &self.campo.mappa[r][c])?;
                }
            }
            writeln!(f, "  ⬜️")?;
        }
        for _ in 0..self.campo.dimensione + 2 {
            write!(f, "  ⬜️ ")?;
        }
        writeln!(f)
    }
}

impl fmt::Display for Cella {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self {
            Cella::Vuota => write!(f, "  🟩 "),
            Cella::Cibo(c) => write!(f, " 🍎{:02}", *c),
            Cella::Veleno(v) => write!(f, " ☠️ {:02}", *v),
        }
    }
}

impl Personaggio {
    pub fn new(nome: String, forza: i32) -> Personaggio {
        Personaggio {
            nome,
            x: 0,
            y: 0,
            direzione: Direzione::Destra,
            forza,
        }
    }

    // il personaggio è inizializzato in un campo di gioco campionando a caso le celle del campo fino a trovarne una vuota
    // la soluzione è adatta solo per campi di piccole dimensioni o con molte celle vuote
    pub fn init(&mut self, campo: &Campo) {
        let mut rng = rand::rng();
        let mut find_pos = true;
        while find_pos {
            let x = rng.random_range(0..campo.dimensione);
            let y = rng.random_range(0..campo.dimensione);
            if let Cella::Vuota = &campo.mappa[x][y] {
                self.x = x;
                self.y = y;
                find_pos = false;
            }
        }
    }

    pub fn cambia_direzione(&mut self) {
        let mut rng = rand::rng();
        self.direzione = match rng.random_range(0..4) {
            0 => Direzione::Su,
            1 => Direzione::Giu,
            2 => Direzione::Destra,
            _ => Direzione::Sinistra,
        };
    }

    pub fn inverti_direzione(&mut self) {
        self.direzione = match self.direzione {
            Direzione::Su => Direzione::Giu,
            Direzione::Giu => Direzione::Su,
            Direzione::Destra => Direzione::Sinistra,
            Direzione::Sinistra => Direzione::Destra,
        };
    }
}

impl fmt::Display for Personaggio {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.direzione {
            Direzione::Su => write!(f, " 👆🤠"),
            Direzione::Giu => write!(f, " 🤠👇"),
            Direzione::Destra => write!(f, " 🤠👉"),
            Direzione::Sinistra => write!(f, " 👈🤠"),
        }
    }
}

impl Configurazione {
    // la funzione muovi() muove il personaggio se possibile e consuma eventuali oggetti nella cella di destinazione. La funzione trova_destinazione()
    // trova la cella di destinazione se esistente (in particolare utile per la gestione degli errori agli estremi della matrice), la funzione
    // bump() svolge ulteriori verifiche sulla natura della cella di destinazione e consente un'eventuale espansione del gioco per aggiungere delle 
    // celle di tipo "Muro" all'interno del campo di gioco.
    pub fn muovi(&mut self) {
        let destinazione = match self.trova_destinazione() {
            Ok(coor) => coor,
            Err(_) => {
                println!("Bump!");
                self.personaggio.inverti_direzione();
                return;
            }
        };
        match self.bump(destinazione.0, destinazione.1) {
            Ok(cella_destinazione) => {
                self.consuma_cella(destinazione, cella_destinazione);
            }
            Err(_) => {
                println!("Bump!");
                self.personaggio.inverti_direzione();
            }
        }
    }

    pub fn trova_destinazione(&self) -> Result<(usize, usize), String> {
        match self.personaggio.direzione {
            Direzione::Su => {
                if let Some(new_x) = self.personaggio.x.checked_sub(1) {
                    Ok((new_x, self.personaggio.y))
                } else {
                    Err(format!("usize_Bump"))
                }
            }
            Direzione::Giu => Ok((self.personaggio.x + 1, self.personaggio.y)),
            Direzione::Destra => Ok((self.personaggio.x, self.personaggio.y + 1)),
            Direzione::Sinistra => {
                if let Some(new_y) = self.personaggio.y.checked_sub(1) {
                    Ok((self.personaggio.x, new_y))
                } else {
                    Err(format!("usize_Bump"))
                }
            }
        }
    }

    pub fn consuma_cella(&mut self, destinazione: (usize, usize), cella_destinazione: Cella) {
        self.personaggio.x = destinazione.0;
        self.personaggio.y = destinazione.1;
        match cella_destinazione {
            Cella::Vuota => {}
            Cella::Cibo(c) => self.personaggio.forza += c,
            Cella::Veleno(v) => self.personaggio.forza -= v,
        }
        self.campo.mappa[destinazione.0][destinazione.1] = Cella::Vuota;
    }

    pub fn bump(&self, r_dest: usize, c_dest: usize) -> Result<Cella, String> {
        if let Some(riga) = self.campo.mappa.get(r_dest) {
            if let Some(cella) = riga.get(c_dest) {
                Ok(cella.clone())
            } else {
                Err(format!("Bump"))
            }
        } else {
            Err(format!("Bump"))
        }
    }
}
