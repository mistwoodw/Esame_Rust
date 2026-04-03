use crate::esercizio_2::code::Razionali;

#[test]
fn test_riduci() {
    let nprova = Razionali::riduci(6, 9, true);
    assert_eq!(nprova.num, 2);
    assert_eq!(nprova.denum, 3);
    assert_eq!(nprova.segno, true);
    assert_eq!(
        nprova,
        Razionali {
            num: 2,
            denum: 3,
            segno: true
        }
    );
    assert_eq!(
        Razionali::riduci(0, 5, false),
        Razionali {
            num: 0,
            denum: 1,
            segno: true
        }
    );
}

#[test]
fn new() {
    let nprova = Razionali::new(6, 9);
    assert_eq!(nprova.num, 2);
    assert_eq!(nprova.denum, 3);
    assert_eq!(nprova.segno, true);
    assert_eq!(
        nprova,
        Razionali {
            num: 2,
            denum: 3,
            segno: true
        }
    );
    assert_eq!(
        Razionali::new(0, -5),
        Razionali {
            num: 0,
            denum: 1,
            segno: true
        }
    );
}

#[test]
#[should_panic(expected = "0 al denominatore!")]
fn test_riduci_zero_al_denum() {
    Razionali::riduci(3, 0, false);
}

#[test]
fn test_int_to_razionale() {
    assert_eq!(
        Razionali::int_to_razionale(5),
        Razionali {
            num: 5,
            denum: 1,
            segno: true
        }
    );
    assert_eq!(
        Razionali::int_to_razionale(-0),
        Razionali {
            num: 0,
            denum: 1,
            segno: true,
        },
    );
}

#[test]
fn test_inverso() {
    let nprova = Razionali::new(6, 9);
    assert_eq!(
        nprova.inverso(),
        Razionali {
            num: 3,
            denum: 2,
            segno: true
        }
    );
}

#[test]
#[should_panic(expected = "0 al denominatore!")]
fn test_inverso_zero_al_denum() {
    let prova = Razionali::new(0, -3);
    prova.inverso();
}

#[test]
fn test_confronta() {
    let n1 = Razionali::new(-3, 4);
    let n2 = Razionali::new(-1, 2);
    let n3 = Razionali::new(0, 1);
    let n4 = Razionali::new(-0, 1);
    let n5 = Razionali::new(2, 3);
    assert_eq!(n1.confronta(&n2), -1);
    assert_eq!(n3.confronta(&n4), 0);
    assert_eq!(n4.confronta(&n2), 1);
    assert_eq!(n5.confronta(&n3), 1);
    assert_eq!(n2.confronta(&n5), -1);
}

#[test]
fn test_somma() {
    let n1 = Razionali::new(-3, 4);
    let n2 = Razionali::new(-1, 2);
    let n3 = Razionali::new(-5, 4);
    let n4 = Razionali::new(0, 1);
    let n5 = Razionali::new(2, 3);
    let n6 = Razionali::new(1, 6);
    assert_eq!(n1.somma(&n2), n3);
    assert_eq!(n1.somma(&n4), n1);
    assert_eq!(n4.somma(&n5), n5);
    assert_eq!(n5.somma(&n2), n6);
}

#[test]
fn test_moltiplicazione() {
    let n1 = Razionali::new(-3, 4);
    let n2 = Razionali::new(-1, 2);
    let n3 = Razionali::new(3, 8);
    let n4 = Razionali::new(0, 1);
    assert_eq!(n1.moltiplicazione(&n2), n3);
    assert_eq!(n1.moltiplicazione(&n4), n4);
}
