#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Razionali {
    pub num: u32,
    pub denum: u32,
    pub segno: bool,
}

impl Razionali {
    //riduzione ai minimi termini di un razionale
    pub fn riduci(n: u32, d: u32, s: bool) -> Self {
        if d == 0 {
            panic!("0 al denominatore!");
        }
        // rappresento per convenzione lo 0 come +0/1
        if n == 0 {
            Self {
                num: 0,
                denum: 1,
                segno: true,
            }
        } else {
            let mcd = Self::calcola_MCD(n, d);
            Self {
                num: n / mcd,
                denum: d / mcd,
                segno: s,
            }
        }
    }

    pub fn new(n: i32, d: i32) -> Razionali {
        let mut segno = n >= 0;
        let n_res = n.unsigned_abs();
        if d < 0 {
            segno = !segno;
        }
        let d_res = d.unsigned_abs();
        Self::riduci(n_res, d_res, segno)
    }

    pub fn int_to_razionale(n: i32) -> Razionali {
        let segno = n >= 0;
        let n_res = n.unsigned_abs();
        Self::riduci(n_res, 1, segno)
    }

    pub fn inverso(&self) -> Self {
        Self::riduci(self.denum, self.num, self.segno)
    }

    pub fn confronta(&self, secondo: &Razionali) -> i32 {
        let mut ris_confronto = 0;
        if self.segno == secondo.segno {
            let mcd = Self::calcola_MCD(self.denum, secondo.denum);
            let self_num_aggiustato = self.num * (secondo.denum / mcd);
            let secondo_num_aggiustato = secondo.num * (self.denum / mcd);
            if self_num_aggiustato < secondo_num_aggiustato {
                ris_confronto = -1;
            } else if self_num_aggiustato > secondo_num_aggiustato {
                ris_confronto = 1;
            }
            //scambio logica di confronto per razionali con segno negativo
            if !self.segno {
                ris_confronto = -ris_confronto;
            }
        } else if self.segno {
            // se i segni sono diversi e self è positivo, è maggiore
            ris_confronto = 1;
        } else {
            // se i segni sono diversi e self e negativo, è minore
            ris_confronto = -1;
        }
        ris_confronto
    }

    pub fn somma(&self, addendo: &Razionali) -> Razionali {
        //calcolo minimo comune denominatore
        let mcm = Self::calcola_mcm(self.denum, addendo.denum);
        //calcolo massimo comune divisore
        let mcd = Self::calcola_MCD(self.denum, addendo.denum);
        let self_num_aggiustato = self.num * (addendo.denum / mcd);
        let addendo_num_aggiustato = addendo.num * (self.denum / mcd);
        let num_res: u32;
        let mut segno = self.segno;
        // gestione somma o ordine delle sottrazioni per gli u32
        if self.segno == addendo.segno {
            num_res = self_num_aggiustato + addendo_num_aggiustato;
        } else if self_num_aggiustato > addendo_num_aggiustato {
            num_res = self_num_aggiustato - addendo_num_aggiustato;
        } else {
            num_res = addendo_num_aggiustato - self_num_aggiustato;
            segno = addendo.segno;
        }
        Self::riduci(num_res, mcm, segno)
    }

    pub fn prodotto(&self, fattore: &Razionali) -> Razionali {
        Self::riduci(
            self.num * fattore.num,
            self.denum * fattore.denum,
            self.segno == fattore.segno,
        )
    }

    pub fn stampa_razionale(&self) {
        if !self.segno {
            print!("-");
        }
        println!("{}/{}", self.num, self.denum);
    }

    //massimo comune divisore
    #[allow(non_snake_case)]
    pub fn calcola_MCD(mut a: u32, mut b: u32) -> u32 {
        let mut r: u32 = 1;
        while r != 0 {
            r = a % b;
            a = b;
            b = r;
        }
        a
    }

    //minimo comune multiplo
    pub fn calcola_mcm(a: u32, b: u32) -> u32 {
        let mcd = Self::calcola_MCD(a, b);
        (a / mcd) * b
    }
}
