use std::cell::RefCell;
use std::rc::Rc;
use std::fmt;

#[derive(Debug)]
pub struct Person {
    pub nome: String,
    pub madre: Option<Rc<RefCell<Person>>>,
    pub padre: Option<Rc<RefCell<Person>>>,
    pub figli: Vec<Rc<RefCell<Person>>>,
}
    
impl Person {
    pub fn new(nome: &str) -> Rc<RefCell<Person>> {
        Rc::new(RefCell::new(Person {
            nome: nome.to_string(),
            madre: None,
            padre: None,
            figli: Vec::new(),
        }))
    }
}

impl fmt::Display for Person {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let nome_padre = if let Some(pers_padre) = &self.padre {
            pers_padre.borrow().nome.clone()
        } else {"Padre sconosciuto".to_string()};
        let nome_madre =if let Some(pers_madre) = &self.madre {
            pers_madre.borrow().nome.clone()
        } else {"Madre sconosciuta".to_string()};
        
        writeln!(f, "Nome:\t {}\nmadre:\t {}\npadre:\t {}\n", self.nome, nome_madre, nome_padre)
    }
}
