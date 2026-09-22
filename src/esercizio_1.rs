pub fn transpose(v: &Vec<String>) -> Vec<String> {
    if v.is_empty() {
        return Vec::new();
    }

    let min_l = min_len(v);

    if min_l == 0 {
        return vec!["".to_string()];
    }

    let mut vt: Vec<String> = Vec::new();

    // l'utilizzo di chars permette di trattare stringhe codificate utf-8 senza preoccuparsi della dimensione del singolo carattere nell'indicizzazione
    for i in 0..min_l {
        let mut nth_letters = String::new();
        for word in v {
            nth_letters.push(word.chars().nth(i).unwrap());
        }
        vt.push(nth_letters);
    }
    vt
}

// trova la lunghezza della parola più corta
fn min_len(v: &Vec<String>) -> usize {
    let mut min_l = v[0].chars().count();
    for word in v {
        if word.chars().count() < min_l {
            min_l = word.chars().count();
        }
    }
    min_l
}