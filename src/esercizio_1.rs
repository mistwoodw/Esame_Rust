pub fn transpose(v: &Vec<String>) -> Vec<String> {
    if v.is_empty() {
        return Vec::new();
    }

    let min_l = min_len(v);

    if min_l == 0 {
        return vec!["".to_string()];
    }

    let mut vt: Vec<String> = Vec::new();

    for i in 0..min_l {
        let mut nth_letters = String::new();
        for word in v {
            nth_letters.push(word.chars().nth(i).unwrap());
        }
        vt.push(nth_letters);
    }
    vt
}

fn min_len(v: &Vec<String>) -> usize {
    let mut min_l = v[0].len();
    for word in v {
        if word.len() < min_l {
            min_l = word.len();
        }
    }
    println!("{}", min_l);
    min_l
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transpose() {
        let vprova1 = vec![
            "melemarce".to_string(),
            "arance".to_string(),
            "pere".to_string(),
            "albicocche".to_string(),
            "kiwi".to_string(),
            "limoni".to_string(),
        ];
        let vsoluzione1 = vec![
            "mapakl".to_string(),
            "erelii".to_string(),
            "larbwm".to_string(),
            "eneiio".to_string(),
        ];
        let vprova2 = vec!["mele".to_string(), "".to_string()];
        let vprova3 = vec![];
        assert_eq!(transpose(&vprova1), vsoluzione1);
        assert_eq!(transpose(&vprova2), ["".to_string()]);
        assert_eq!(transpose(&vprova3), Vec::<String>::new());
    }
}
