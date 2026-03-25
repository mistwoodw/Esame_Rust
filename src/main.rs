use esame_rust::esercizio_1::transpose;

fn main() {
    let vprova = vec!["melemarce".to_string(), 
        "arance".to_string(),
        "pere".to_string(),
        "albicocche".to_string(),
        "kiwi".to_string(),
        "limoni".to_string()];
    let vprova1 = vec!["mela".to_string()];
    let vt = transpose(&vprova1);
    for s in vt {
        println!("{}", s);
    }
}