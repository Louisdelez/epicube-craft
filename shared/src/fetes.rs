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
    /// Les cloches chassent l'hiver : chaque coup fond un peu de la neige posee sur la place.
    Cloches,
    /// Au bout de la nuit, les lampes s'eteignent ; on defile dans le noir, une lanterne peinte a la main.
    Lanternes,
    /// Un bonhomme de neige plein de petards brule sur son bucher.
    Bonhomme,
    /// Le troupeau monte a l'alpage (ou en redescend), fleuri : on le suit.
    Troupeau { monte: bool },
    /// Des feux sur les hauteurs, a la tombee du soir, et des fusees de ces couleurs.
    Feux(&'static [u8]),
    /// Le rond de sciure, la pierre et le palet : les jeux des bergers.
    Bergers,
    /// La nuit, des groupes masques passent de maison en maison ; on leur ouvre.
    Visiteurs,
}

/// Un recit de la veillee : ses phrases (la derniere lance le defi) et le rang de ce defi (voir `server::contes`).
pub struct Conte {
    pub defi: u8,
    pub phrases: &'static [&'static str],
}

/// Une langue parlee dans un pays, pour son decor : le salut, le nom d'un village, une enseigne. Le jeu, lui, reste
/// dans la langue du joueur.
pub struct Parler {
    /// Le salut de l'habitant `g` a cette heure du jour : le mot, et ce qu'il veut dire.
    pub salut: fn(crate::gen::Seed, i32, i32, f64, u32) -> (&'static str, &'static str),
    /// La meme chose dans un vrai lieu de la Terre.
    pub salut_au: fn(&crate::planete::lieux::Lieu, f64, u32) -> (&'static str, &'static str),
    pub village: fn(crate::gen::Seed, &crate::villages::Village) -> String,
    pub enseigne: fn(crate::gen::Seed, i32, i32, &'static str) -> &'static str,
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
    /// On vote en cercle sur la place, a main levee ; sinon, d'un clic.
    pub main_levee: bool,
    /// Le projet (son rang) que tout le village repare ensemble, et le jour du cycle des fetes ou il s'y met. On ne le
    /// vote pas : il est le dernier de `projets`.
    pub corvee: Option<(usize, u64)>,
    /// Ce qu'on raconte le soir au coin du feu.
    pub contes: &'static [Conte],
    /// Ce qu'on offre a qui aide au chantier, et a qui finit une quete.
    pub merci: Id,
    pub prix: &'static [(Id, u8)],
    /// Les langues du decor ; None : celle du jeu.
    pub parler: Option<&'static Parler>,
}

impl Commune {
    /// Le rang de la fete de ce jour, s'il y en a une.
    pub fn rang_de_la_fete(&self, jour: u64) -> Option<usize> {
        (jour > 0 && !self.fetes.is_empty() && jour % self.entre_fetes == 0).then(|| (jour / self.entre_fetes % self.fetes.len() as u64) as usize)
    }

    /// Les projets que la reunion peut voter.
    pub fn votables(&self) -> usize {
        self.projets.len() - self.corvee.is_some() as usize
    }

    /// Le village fait-il sa corvee ce jour-la ?
    pub fn jour_de_corvee(&self, jour: u64) -> bool {
        self.corvee.is_some_and(|c| jour > 0 && jour % (self.entre_fetes * self.fetes.len() as u64) == c.1)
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
