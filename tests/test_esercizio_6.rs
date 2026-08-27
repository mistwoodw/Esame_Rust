use esame_rust::esercizio_6::persone::Persone;

#[test]
fn test_aggiungi_persona() {
    let mut persone = Persone::new();
    assert!(persone.aggiungi_persona("Andrea").is_ok());
    assert!(persone.aggiungi_persona("Luca").is_ok());
    assert!(persone.aggiungi_persona("Andrea").is_err());
}

#[test]
fn test_cerca_persona() {
    let mut persone = Persone::new();
    persone.aggiungi_persona("Andrea").unwrap();
    persone.aggiungi_persona("Luca").unwrap();
    assert!(persone.cerca_persona("Andrea").is_some());
    assert!(persone.cerca_persona("Luca").is_some());
    assert!(persone.cerca_persona("Giovanni").is_none());
}

#[test]
fn test_set_madre() {
    let mut persone = Persone::new();
    persone.set_madre("Luca", "Maria");
    let luca = persone.cerca_persona("Luca").unwrap();
    let maria = persone.cerca_persona("Maria").unwrap();
    assert_eq!(luca.borrow().madre.as_ref().unwrap().borrow().nome, "Maria");
    assert_eq!(maria.borrow().figli[0].borrow().nome, "Luca");
}

#[test]
fn test_discendenti() {
    let mut persone = Persone::new();
    persone.set_madre("Giovanni", "Antenata");
    persone.set_padre("Giovanni", "Giovannone");
    persone.set_madre("Giovannone", "Antenata");
    assert_eq!(persone.discendenti("Antenata").len(), 2);
}