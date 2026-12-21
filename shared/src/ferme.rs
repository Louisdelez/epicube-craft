//! Ce que les betes de ferme des pays donnent a la main (lot B4 du plan de la Suisse) : leur lait, leur laine. Chaque
//! pays le dit dans sa fiche (`terre::Nation::ferme`) ; le serveur demande ici, sans savoir de quel pays est la bete.
use crate::items::Id;
use crate::mobs::Espece;

/// La ferme d'un pays.
pub struct Ferme {
    /// Les betes qu'on trait.
    pub traite: &'static [Espece],
    /// Le lait d'une bete traite a `hauteur` blocs au-dessus des eaux ; None : le seau de lait du jeu.
    pub lait: fn(Espece, i32) -> Option<Id>,
    /// Les betes qu'on tond, et ce que donne leur toison (le meme objet, quelle que soit sa couleur).
    pub toison: &'static [(Espece, Id)],
}

fn de(e: Espece) -> Option<&'static Ferme> {
    crate::betes::nation(e)?.ferme
}

/// Cette creature de pays se trait-elle ?
pub fn traite(e: Espece) -> bool {
    de(e).is_some_and(|f| f.traite.contains(&e))
}

/// Le seau qu'on emporte en trayant cette bete a cette hauteur au-dessus des eaux.
pub fn lait(e: Espece, hauteur: i32) -> Id {
    de(e).filter(|f| f.traite.contains(&e)).and_then(|f| (f.lait)(e, hauteur)).unwrap_or(crate::items::MILK_BUCKET)
}

/// Ce que donne la toison de cette bete, si c'est un objet a elle.
pub fn toison(e: Espece) -> Option<Id> {
    de(e)?.toison.iter().find(|t| t.0 == e).map(|t| t.1)
}
