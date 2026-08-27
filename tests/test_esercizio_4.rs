use esame_rust::esercizio_2::code::Razionali;

#[test]
fn test_somma_trait() {
    let n1 = Razionali::new(-3, 4);
    let n2 = Razionali::new(-1, 2);
    let n3 = Razionali::new(-5, 4);
    let n4 = Razionali::new(0, 1);
    let n5 = Razionali::new(2, 3);
    let n6 = Razionali::new(1, 6);
    assert_eq!(n1 + n2, n3);
    assert_eq!(n1 + n4, n1);
    assert_eq!(n4 + n5, n5);
    assert_eq!(n5 + n2, n6);
}

#[test]
fn test_prodotto_trait() {
    let n1 = Razionali::new(-3, 4);
    let n2 = Razionali::new(-1, 2);
    let n3 = Razionali::new(3, 8);
    let n4 = Razionali::new(0, 1);
    assert_eq!(n1 * n2, n3);
    assert_eq!(n1 * n4, n4);
}

#[test]
fn test_confronta_trait() {
    let n1 = Razionali::new(-3, 4);
    let n2 = Razionali::new(-1, 2);
    let n3 = Razionali::new(0, 1);
    let n4 = Razionali::new(-0, 1);
    let n5 = Razionali::new(2, 3);
    assert!(n1 < n2);
    assert!(n3 == n4);
    assert!(n4 > n2);
    assert!(n5 > n3);
    assert!(n2 < n5);
}