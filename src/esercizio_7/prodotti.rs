#[derive(Debug, Clone)]
pub struct Prodotto {
    pub descrizione: String,
    pub base_asta: i32,
    pub prezzo_riserva: i32,
}

impl Prodotto {
    pub fn new(d: String, ba: i32, pr: i32) -> Prodotto {
        Prodotto {
            descrizione: d,
            base_asta: ba,
            prezzo_riserva: pr,
        }
    }
}

#[derive(Debug, Clone)]
pub struct EsitoAsta {
    pub prodotto: Prodotto,
    pub vincitore: Option<usize>,
    pub prezzo_finale: Option<i32>,
}
