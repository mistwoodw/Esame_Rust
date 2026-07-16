use std::ops::{Add, Mul};
use std::cmp::Ordering;
use crate::esercizio_2::code::Razionali;

impl Add for Razionali {
    type Output = Self;
    
    fn add(self, other: Self) -> Self::Output {
        self.somma(&other)
    }
}

impl Mul for Razionali {
    type Output = Self;
    
    fn mul(self, other: Self) -> Self::Output {
        self.moltiplicazione(&other)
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


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_somma_trait() {
        let n1 = Razionali::new(-3, 4);
        let n2 = Razionali::new(-1, 2);
        let n3 = Razionali::new(-5, 4);
        let n4 = Razionali::new(0, 1);
        let n5 = Razionali::new(2, 3);
        let n6 = Razionali::new(1, 6);
        assert_eq!(n1+n2, n3);
        assert_eq!(n1+n4, n1);
        assert_eq!(n4+n5, n5);
        assert_eq!(n5+n2, n6);
    }

    #[test]
    fn test_moltiplicazione_trait() {
        let n1 = Razionali::new(-3, 4);
        let n2 = Razionali::new(-1, 2);
        let n3 = Razionali::new(3, 8);
        let n4 = Razionali::new(0, 1);
        assert_eq!(n1*n2, n3);
        assert_eq!(n1*n4, n4);
    }

    #[test]
    fn test_confronta_trait() {
        let n1 = Razionali::new(-3, 4);
        let n2 = Razionali::new(-1, 2);
        let n3 = Razionali::new(0, 1);
        let n4 = Razionali::new(-0, 1);
        let n5 = Razionali::new(2, 3);
        assert!(n1<n2);
        assert!(n3==n4);
        assert!(n4>n2);
        assert!(n5>n3);
        assert!(n2<n5);
    }

}