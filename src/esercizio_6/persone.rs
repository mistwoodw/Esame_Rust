use super::persona::Person;
use std::cell::RefCell;
use std::rc::Rc;
use std::collections::HashSet;

#[derive(Debug)]
pub struct Persone(Vec<Rc<RefCell<Person>>>);

impl Persone {
    pub fn new() -> Self {
        Persone(Vec::new())
    }

    pub fn aggiungi_persona(&mut self, nome: &str) -> Result<Rc<RefCell<Person>>, String> {
        for persona in &self.0 {
            if persona.borrow().nome == nome {
                return Err(format!("La persona con il nome '{}' esiste già.", nome));
            }
        }
        let nuova_persona = Person::new(nome);
        self.0.push(Rc::clone(&nuova_persona));
        Ok(nuova_persona)
    }

    pub fn cerca_persona(&self, nome: &str) -> Option<Rc<RefCell<Person>>> {
        for persona in &self.0 {
            if persona.borrow().nome == nome {
                return Some(Rc::clone(persona));
            }
        }
        None
    }

    fn trova_o_aggiungi(&mut self, persona: &str) -> Rc<RefCell<Person>> {
        if let Some(p) = self.cerca_persona(persona) {
            p
        } else {
            let nuova_persona = Person::new(persona);
            self.0.push(Rc::clone(&nuova_persona));
            nuova_persona
        }
    }

    pub fn set_madre(&mut self, figlio: &str, madre: &str) {
        let m = self.trova_o_aggiungi(madre);

        let f = self.trova_o_aggiungi(figlio);

        f.borrow_mut().madre = Some(Rc::clone(&m));
        m.borrow_mut().figli.push(Rc::clone(&f));
    }

    pub fn set_padre(&mut self, figlio: &str, padre: &str) {
        let p = self.trova_o_aggiungi(padre);

        let f = self.trova_o_aggiungi(figlio);

        f.borrow_mut().madre = Some(Rc::clone(&p));
        p.borrow_mut().figli.push(Rc::clone(&f));
    }

    pub fn stampa(&self, nome: &str) {
        if let Some(persona) = self.cerca_persona(nome) {
            println!("{}", persona.borrow());
        } else {
            println!("Nessun risultato per {}.", nome)
        }
    }

    fn discendenti(&self, nome: &str) -> Vec<String> {
        let mut disc = Vec::new();
        if let Some(persona) = self.cerca_persona(nome) {
            for figlio in persona.borrow().figli.iter() {
                let nome_figlio = figlio.borrow().nome.clone();
                let disc_figlio = self.discendenti(&nome_figlio);
                disc.push(nome_figlio);
                disc.extend(disc_figlio);
            }
            let mut visitati = HashSet::new();
            disc.retain(|n| visitati.insert(n.clone()));
            disc
        } else {
            println!("{} non è nel database", nome);
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
