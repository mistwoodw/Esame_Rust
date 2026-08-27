use crate::esercizio_2::code::Razionali;
use std::cmp::Ordering;
use std::ops::{Add, Mul};

impl Add for Razionali {
    type Output = Self;

    fn add(self, other: Self) -> Self::Output {
        self.somma(&other)
    }
}

impl Mul for Razionali {
    type Output = Self;

    fn mul(self, other: Self) -> Self::Output {
        self.prodotto(&other)
    }
}

impl PartialOrd for Razionali {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match self.confronta(other) {
            0 => Some(Ordering::Equal),
            1 => Some(Ordering::Greater),
            -1 => Some(Ordering::Less),
            _ => None,
        }
    }
}
