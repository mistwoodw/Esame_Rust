use esame_rust::esercizio_6::persone::Persone;

fn main() {
    let mut persone = Persone::new();


    persone.set_madre("Luca", "Maria");
    persone.set_padre("Luca", "Giovanni");
    persone.set_madre("Giovanni", "NonnaRosa");
    persone.set_padre("Giovanni", "NonnoPietro");
    persone.set_madre("Anna", "Maria");
    persone.set_padre("Anna", "Giovanni");
    persone.set_madre("Marco", "Anna");

    persone.stampa("Luca");
    persone.stampa("Giovanni");
    persone.stampa("Maria");
    persone.stampa("PersonaInesistente");

    let disc_nonna = persone.discendenti("NonnaRosa");
    println!("Discendenti di NonnaRosa: {:?}", disc_nonna);

    let disc_maria = persone.discendenti("Maria");
    println!("Discendenti di Maria: {:?}", disc_maria);
}

