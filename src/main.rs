use esame_rust::esercizio_2::Razionali;

fn main() {
    let nprova = Razionali::riduci(6, 9, true);
    let _nprova1 = Razionali::inverso(&nprova);
    //let nresult = nprova.somma(&nprova1);
    let nresult = Razionali::new(-3, -9);
    Razionali::stampa_razionale(&nresult);
}
