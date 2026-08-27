use esame_rust::esercizio_1::transpose;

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