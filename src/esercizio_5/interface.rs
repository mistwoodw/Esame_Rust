use super::context::DistributoreAutomatico;

pub trait StatoDistributore {
    /* I metodi non validi per gli stati sono implementati all'interno dei traits degli stati
    in quanto non è possibile implentare un comportamento di default all'interno 
    dell'interfaccia restituendo un valore Box<dyn StatoDistributore> senza uno stato definito 
    per problemi di Object Safety. Il prezzo da pagare è la duplicazione del codice per la
    gestione delli metodi non validi all'interno degli stati. */

    fn inserisci_carta(self: Box<Self>) -> Box<dyn StatoDistributore>;

    fn seleziona_prodotto(self: Box<Self>, distributore: &mut DistributoreAutomatico, prodotto: String) -> Box<dyn StatoDistributore>;

    fn conferma_selezionato(self: Box<Self>, distributore: &mut DistributoreAutomatico) -> Box<dyn StatoDistributore>;

    fn cancella(self: Box<Self>) -> Box<dyn StatoDistributore>;

    fn preleva_prodotto(self: Box<Self>, distributore: &mut DistributoreAutomatico) -> Box<dyn StatoDistributore>;
}
