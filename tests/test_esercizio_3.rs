use esame_rust::esercizio_3::types::*;

#[test]
fn test_creazione_campo() {
    let dim = 5;
    let num_oggetti = 3;
    let campo = Campo::new(dim, num_oggetti);

    assert_eq!(campo.dimensione, dim);
    assert_eq!(campo.mappa.len(), dim);
    for riga in &campo.mappa {assert_eq!(riga.len(), dim)};

    let mut count_cibo = 0;
    let mut count_veleno = 0;
    let mut count_vuota = 0;

    for r in 0..dim {
        for c in 0..dim {
            match campo.mappa[r][c] {
                Cella::Cibo(_) => count_cibo += 1,
                Cella::Veleno(_) => count_veleno += 1,
                Cella::Vuota => count_vuota += 1,
            }
        }
    }

    assert_eq!(count_cibo, num_oggetti);
    assert_eq!(count_veleno, num_oggetti);
    assert_eq!(count_vuota, dim * dim - 2 * num_oggetti);
}

#[test]
#[should_panic(expected = "Errore critico")]
fn test_creazione_campo_griglia_troppo_piccola() {
    // 3*3 = 9 celle, con 5 cibi e 5 veleni servirebbero almeno 11 celle -> panic
    Campo::new(3, 5);
}

#[test]
fn test_personaggio_init_posiziona_in_cella_vuota() {
    let campo = Campo::new(4, 2);
    let mut personaggio = Personaggio::new("Eroe".to_string(), 20);

    personaggio.init(&campo);

    // Verifica che la posizione iniziale scelta sia effettivamente una cella vuota
    assert_eq!(campo.mappa[personaggio.x][personaggio.y], Cella::Vuota);
}

#[test]
fn test_inverti_direzione() {
    let mut pers = Personaggio::new("Eroe".to_string(), 10);

    pers.direzione = Direzione::Su;
    pers.inverti_direzione();
    assert_eq!(pers.direzione, Direzione::Giu);

    pers.inverti_direzione();
    assert_eq!(pers.direzione, Direzione::Su);

    pers.direzione = Direzione::Destra;
    pers.inverti_direzione();
    assert_eq!(pers.direzione, Direzione::Sinistra);

    pers.inverti_direzione();
    assert_eq!(pers.direzione, Direzione::Destra);
}

#[test]
fn test_movimento_e_consumo_cibo() {
    let mut campo = Campo::new(3, 0);
    campo.mappa[0][1] = Cella::Cibo(5);

    let mut pers = Personaggio::new("Eroe".to_string(), 10);
    pers.x = 0;
    pers.y = 0;
    pers.direzione = Direzione::Destra;

    let mut conf = Configurazione {
        campo,
        personaggio: pers,
        mosse: 5,
    };

    // Muove a destra: da (0, 0) a (0, 1) dove c'è Cibo(5)
    conf.muovi();

    assert_eq!(conf.personaggio.x, 0);
    assert_eq!(conf.personaggio.y, 1);
    assert_eq!(conf.personaggio.forza, 15);
    assert_eq!(conf.campo.mappa[0][1], Cella::Vuota);
}

#[test]
fn test_movimento_e_consumo_veleno() {
    let mut campo = Campo::new(3, 0);
    campo.mappa[1][0] = Cella::Veleno(4);

    let mut pers = Personaggio::new("Eroe".to_string(), 10);
    pers.x = 0;
    pers.y = 0;
    pers.direzione = Direzione::Giu;

    let mut conf = Configurazione {
        campo,
        personaggio: pers,
        mosse: 5,
    };

    // Muove verso il basso: da (0, 0) a (1, 0) dove c'è Veleno(4)
    conf.muovi();

    assert_eq!(conf.personaggio.x, 1);
    assert_eq!(conf.personaggio.y, 0);
    assert_eq!(conf.personaggio.forza, 6);
    assert_eq!(conf.campo.mappa[1][0], Cella::Vuota);
}

#[test]
fn test_rimbalzo_sul_muro() {
    let campo = Campo::new(3, 0);
    let mut pers = Personaggio::new("Eroe".to_string(), 10);
    pers.x = 0;
    pers.y = 0;
    pers.direzione = Direzione::Su; // Verso il muro superiore

    let mut conf = Configurazione {
        campo,
        personaggio: pers,
        mosse: 5,
    };

    conf.muovi();

    // La posizione non deve cambiare, la direzione deve essere invertita
    assert_eq!(conf.personaggio.x, 0);
    assert_eq!(conf.personaggio.y, 0);
    assert_eq!(conf.personaggio.direzione, Direzione::Giu);
    assert_eq!(conf.personaggio.forza, 10);
}

#[test]
fn test_display_configurazione() {
    let campo = Campo::new(3, 0);
    let pers = Personaggio::new("Eroe".to_string(), 10);
    let conf = Configurazione {
        campo,
        personaggio: pers,
        mosse: 5,
    };

    let display_str = format!("{}", conf);
    assert!(!display_str.is_empty());
    assert!(display_str.contains("⬜️"));
}

