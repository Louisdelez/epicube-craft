//! Ce que vivent les villages d'un pays (lots H12 a H16 des USA, F3 de la Suisse) : la reunion qui vote, le cirque, les
//! veillees, les fetes et leur musique. Chaque pays ecrit sa `Commune` (`usa::ouvrages`) ; le serveur la fait vivre
//! (`server::commune`, `server::fetes`) sans savoir de quel pays elle est.
use crate::items::Id;
use crate::terre::{nation, Terre};
use crate::villages::{Bloc, Maquette};

/// Un air : ses notes (la hauteur, de 0 a 24 demi-tons ; la duree, en croches).
pub struct Air {
    pub nom: &'static str,
    /// Le nombre de ticks d'une croche.
    pub pas: u64,
    pub notes: &'static [(u8, u8)],
}

/// Un silence.
pub const TU: u8 = 99;

/// La voix du banjo (la botte de paille sous un tambour), celle de la fanfare (le cuivre), celle des clochettes.
pub const BANJO_VOIX: u8 = 14;
pub const CUIVRE: u8 = 16;
pub const CLOCHETTES: u8 = 8;

/// Un petit montage du decor : ou le poser autour du milieu de la place, et ses blocs, depuis le sol.
pub struct Montage {
    pub a: [i32; 2],
    pub blocs: Vec<Bloc>,
}

/// Ce qu'on fait a une fete, en plus de manger ensemble.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Jeu {
    Repas,
    /// Un defile : cet objet pleut des balcons.
    Defile(Id),
    /// La foire : ses trois concours a la coupe, et la plus belle prise.
    Foire,
    /// Un feu d'artifice a la tombee du soir, de ces couleurs.
    Artifice(&'static [u8]),
    /// Les monstres se deguisent, les habitants donnent des bonbons.
    Masques,
}

pub struct Fete {
    pub nom: &'static str,
    /// Le mot d'accueil, et ce que recoit chaque joueur.
    pub mot: &'static str,
    pub dons: &'static [(Id, u8)],
    /// L'air qu'on y joue, et sa voix.
    pub air: Option<(&'static Air, u8)>,
    pub jeu: Jeu,
    /// Ce qui habille la place ce jour-la, selon un tirage.
    pub decor: fn(u32) -> Vec<Montage>,
    /// Un mot de plus, dit seulement si ceux dont il parle l'ont relu.
    pub memoire: Option<(fn() -> bool, &'static str)>,
}

pub struct Commune {
    /// Ce que la reunion peut voter : le nom dit a tous, en francais, et le batiment, selon un tirage.
    pub projets: &'static [&'static str],
    pub projet: fn(usize, u32) -> Maquette,
    /// Le cirque y passe ; un conteur y parle le soir, au coin du feu.
    pub cirque: bool,
    pub veillees: bool,
    /// Les fetes a tour de role, une tous les `entre_fetes` jours.
    pub fetes: &'static [Fete],
    pub entre_fetes: u64,
}

impl Commune {
    /// Le rang de la fete de ce jour, s'il y en a une.
    pub fn rang_de_la_fete(&self, jour: u64) -> Option<usize> {
        (jour > 0 && !self.fetes.is_empty() && jour % self.entre_fetes == 0).then(|| (jour / self.entre_fetes % self.fetes.len() as u64) as usize)
    }

    pub fn fete(&self, jour: u64) -> Option<&'static Fete> {
        self.rang_de_la_fete(jour).map(|k| &self.fetes[k])
    }
}

/// Ce que vivent les villages de ce monde ; None : ceux du Japon ont leur propre vie.
pub fn commune(d: Terre) -> Option<&'static Commune> {
    nation(d)?.commune
}

/// La fete de ce jour dans ce monde.
pub fn fete(d: Terre, jour: u64) -> Option<&'static Fete> {
    commune(d)?.fete(jour)
}
