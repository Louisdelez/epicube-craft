//! Les postes : ce devant quoi l'on travaille de ses mains (un four, une enclume, un alambic, une presse). Chacun a son application, qui
//! montre la vraie machine et obeit a la main : on y pose, on y prend, on y regle un registre, on y fait un geste. Le serveur dit ou en
//! est la machine quelques fois par seconde (`Poste`) ; il est seul a savoir ce qu'elle fait.
use crate::blocks::B;
use crate::items::{Id, Stack};
use crate::proto::PieceVue;
use serde::{Deserialize, Serialize};

pub type P3 = [i32; 3];

/// Combien l'on prend d'un tas ou d'une pile a la fois.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Part {
    /// Un objet, ou un kilo.
    #[default]
    Un,
    /// Un panier : cinq kilos, huit objets.
    Panier,
    Tout,
}
impl Part {
    pub fn kilos(self) -> f64 {
        [1.0, 5.0, f64::INFINITY][self as usize]
    }
    pub fn objets(self) -> u8 {
        [1, 8, u8::MAX][self as usize]
    }
}

/// Un geste devant un poste. Les numeros (`ou`, `quoi`) sont ceux de l'etat que le serveur vient de dire.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum Geste {
    Quitter,
    /// Pose la ce que tient cette case du sac.
    Mettre { case: u8, part: Part, ou: u16 },
    /// Reprend ce qui est la.
    Prendre { ou: u16, part: Part },
    /// Mene un registre, une porte, une manivelle jusque-la (de zero a un).
    Regler { quoi: u16, v: f32 },
    /// Un geste : souffler, frapper, plonger. `force` va de zero a un ; `x`, `y` : ou, sur la piece.
    Agir { quoi: u16, force: f32, x: f32, y: f32 },
}

/// Ce que montre le poste ouvert.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum Poste {
    Four(Box<Four>),
    Machine(Box<Machine>),
    /// Une enclume, une meule, un bac de trempe : une piece que l'on tient a la pince.
    Forge(Box<Forge>),
}
impl Poste {
    /// Le bloc devant lequel on est.
    pub fn pos(&self) -> P3 {
        match self {
            Poste::Four(f) => f.pos,
            Poste::Machine(m) => m.pos,
            Poste::Forge(f) => f.pos,
        }
    }
}

// ---- Le four ----

/// Le foyer, et la sole ou l'on pose ce qui cuit (`Geste::Mettre`) ; une chose posee se reprend par `SOLE + son rang`.
pub const FOYER: u16 = 0;
pub const SOLE: u16 = 1;
/// Les gestes du four.
pub const ALLUMER: u16 = 0;
pub const SOUFFLER: u16 = 1;
pub const EAU: u16 = 2;
/// Ce qu'un coup de soufflet pousse d'air au plus (kg) : dix litres.
pub const SOUFFLET: f64 = 0.012;

/// Un vrai four : tout ce qui communique avec le creux que l'on a ouvert, bloc sur bloc.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct Four {
    pub pos: P3,
    /// Ses blocs : leur place (depuis `pos`), leur parure, ou en sont leurs morceaux, leurs tas et ce qui s'y cuit.
    pub blocs: Vec<(P3, u64, PieceVue)>,
    pub creux: Vec<Creux>,
    pub courants: Vec<Courant>,
    pub reglages: Vec<Reglage>,
    pub mets: Vec<Met>,
    /// L'air du dehors (degres), et combien de fois plus vite que la montre va le temps.
    pub dehors: f32,
    pub vite: f32,
    /// Ce que ses braises donnent (W), et ce qu'il leur reste a ce train (s).
    pub watts: f32,
    pub reste: f32,
    /// Ce que tire sa cheminee (Pa).
    pub tirage: f32,
    /// Ce que son foyer peut encore prendre (kg de charbon), et sa sole (kg).
    pub place: (f32, f32),
}
/// L'air d'un creux.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct Creux {
    pub bloc: u8,
    /// Sa chaleur (degres), et celle que recoit ce que l'on y pose.
    pub t: f32,
    pub recu: f32,
    /// Les parts de son air (en volumes) : oxygene, gaz carbonique, oxyde de carbone, vapeur.
    pub gaz: [f32; 4],
    pub eau: f32,
    pub ouvert: bool,
    /// Les cases de son bloc qu'il occupe, par suites (`Fluides::cases`).
    pub cases: Vec<(u16, u16)>,
    pub tas: Option<Tas>,
}
/// Un tas : ce qu'il y a dedans (la substance, combien de kilos, quelle part en est fondue).
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct Tas {
    pub t: f32,
    /// La part qui a pris feu.
    pub braise: f32,
    pub kg: Vec<(u8, f32, f32)>,
}
/// Ce qui passe par une ouverture : d'un creux a l'autre (255 : le dehors), ou (m, depuis `pos`), vers ou, sa taille (m2), combien
/// (g/s, en moins : a rebours), a quelle vitesse (m/s).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
pub struct Courant {
    pub a: u8,
    pub b: u8,
    pub ou: [f32; 3],
    pub vers: [f32; 3],
    pub aire: f32,
    pub debit: f32,
    pub vite: f32,
}
/// Une piece qui coulisse, et que la main mene : une porte, un registre, une cle de tirage.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
pub struct Reglage {
    pub quoi: u16,
    pub bloc: u8,
    pub morceau: u16,
    pub axe: u8,
    /// Ou elle en est, et ses deux bouts (m, depuis sa place dessinee).
    pub s: f32,
    pub bornes: (f32, f32),
    /// Son milieu, la ou elle est dessinee (m, depuis `pos`), et ce qu'elle mesure.
    pub ou: [f32; 3],
    pub taille: [f32; 3],
}
impl Reglage {
    /// La face d'une plaque : l'axe ou elle est la plus mince.
    pub fn face(&self) -> usize {
        (0..3).min_by(|a, b| self.taille[*a].total_cmp(&self.taille[*b])).unwrap_or(1)
    }
    fn aire(&self) -> f32 {
        let f = self.face();
        (0..3).filter(|k| *k != f).map(|k| self.taille[k]).product()
    }
    /// Ou elle en est, de zero a un.
    pub fn part(&self) -> f32 {
        ((self.s - self.bornes.0) / (self.bornes.1 - self.bornes.0).max(1e-6)).clamp(0.0, 1.0)
    }
}
/// A quoi sert une plaque qui coulisse.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Porte,
    /// En haut, couchee : elle ouvre et ferme la cheminee.
    Tirage,
    /// En bas : l'air qui entre sous les braises.
    Air,
}
impl Four {
    /// La porte : la plus grande des plaques debout.
    pub fn porte(&self) -> Option<&Reglage> {
        self.reglages.iter().filter(|r| r.face() != 1).max_by(|a, b| a.aire().total_cmp(&b.aire()))
    }
    pub fn role(&self, r: &Reglage) -> Role {
        if r.face() == 1 { Role::Tirage } else if self.porte().is_some_and(|p| p.quoi == r.quoi) { Role::Porte } else { Role::Air }
    }
    /// De combien elle est ouverte, de zero a un : une plaque est dessinee fermee.
    pub fn ouverte(&self, r: &Reglage) -> f32 {
        let loin = r.bornes.0.abs().max(r.bornes.1.abs()).max(1e-6);
        (r.s.abs() / loin).clamp(0.0, 1.0)
    }
    /// Ce qu'il faut demander (`Geste::Regler`) pour l'ouvrir de tant.
    pub fn pour_ouvrir(&self, r: &Reglage, k: f32) -> f32 {
        let but = k.clamp(0.0, 1.0) * if r.bornes.0.abs() > r.bornes.1.abs() { r.bornes.0 } else { r.bornes.1 };
        ((but - r.bornes.0) / (r.bornes.1 - r.bornes.0).max(1e-6)).clamp(0.0, 1.0)
    }
}
/// Une chose posee dans un four : ou en est sa cuisson, et de combien elle a trop chauffe (de zero a un : au-dela, elle brule).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub struct Met {
    pub bloc: u8,
    pub st: Stack,
    pub fait: f32,
    pub trop: f32,
}

/// Les reperes d'un four (degres Celsius) : ce que l'on fait a cette chaleur.
pub const REPERES: [(f32, &str); 7] = [(100.0, "L'eau bout"), (220.0, "Pain, viande"), (430.0, "Pizza"), (850.0, "Terre cuite"), (1085.0, "Le cuivre fond"), (1250.0, "Le fer se forge"), (1538.0, "Le fer fond")];

/// Ce qui porte une flamme ou une etincelle : le briquet, un silex, une torche, une boule de feu.
pub fn donne_du_feu(s: Id) -> bool {
    matches!(s, crate::items::LIGHTER | crate::items::FLINT | crate::items::HIDAMA) || s == crate::blocks::TORCH as Id
}

/// L'objet que l'on montre pour ce lot, cette chute, cette pile.
pub fn montre(st: &Stack) -> Id {
    crate::sortes::chute(st).map_or(st.id, |c| c.0)
}

// ---- Les machines ----

/// Ce qu'une machine travaille, et ce qu'elle a fait (`Geste::Mettre`, `Geste::Prendre`) ; son foyer est `FOYER`.
pub const DEDANS: u16 = 1;
pub const SORTI: u16 = 2;
/// La premiere fiole d'un alambic ; les deux autres suivent.
pub const FIOLE: u16 = 10;
/// Ce qui se regle (`Geste::Regler`) : la prise d'air de son foyer, le poids au bout de son levier.
pub const TIRAGE: u16 = 0;
pub const POIDS: u16 = 1;
/// Tourner sa manivelle (`Geste::Agir`) : `force`, les tours faits depuis la derniere fois.
pub const TOURNER: u16 = 3;

/// Une presse, un moulin, une friteuse : ce que l'on y a mis, ce qui en sort, et ce qui la fait aller.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct Machine {
    pub pos: P3,
    pub bloc: B,
    pub vite: f32,
    /// L'air autour (degres).
    pub dehors: f32,
    pub dedans: Option<Stack>,
    pub sorti: Option<Stack>,
    /// Les trois fioles au bout du serpentin d'un alambic ; ce qu'il infuse est `dedans`.
    pub fioles: [Option<Stack>; 3],
    /// Ce qu'elle en fera, et combien d'un seul ; ou en est ce qu'elle travaille, de zero a un ; combien elle en travaille d'un coup.
    pub fera: Option<(Id, u8)>,
    pub fait: f32,
    pub lot: u8,
    /// Ce qui reste a ce train (s) ; rien : elle n'avance pas.
    pub reste: Option<f32>,
    /// Ce qui a trop chauffe, trop serre (de zero a un : perdu).
    pub trop: f32,
    pub feu: Option<Feu>,
    pub bras: Option<Bras>,
    pub vent: Option<Vent>,
    /// Le poids au bout du levier d'une presse, de zero a un.
    pub poids: Option<f32>,
}
/// Ce qui chauffe dans une machine.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
pub struct Feu {
    /// Ce qu'elle chauffe (degres) : son huile, son lait, son tambour.
    pub t: f32,
    pub allume: bool,
    /// Le charbon de son foyer (kg), et ce qu'il peut en tenir.
    pub kg: f32,
    pub plein: f32,
    /// Sa prise d'air, de zero a un ; ce que son feu donne (W), et pour combien de temps il en a (s).
    pub air: f32,
    pub watts: f32,
    pub reste: f32,
    /// Entre quelles chaleurs elle travaille bien, et ou elle brule ce qu'elle tient.
    pub bon: (f32, f32),
    pub brule: f32,
}
/// Ce qui la fait tourner.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
pub struct Bras {
    /// Les tours par minute, ce que le bras y met et ce que son moteur y met (W).
    pub tours: f32,
    pub watts: f32,
    pub moteur: f32,
    /// Les tours de manivelle qu'il faut pour un lot.
    pub faut: f32,
}
/// L'air qui seche : sa chaleur (degres), son humidite (de zero a un), son vent (m/s), le soleil, et de combien il va plus vite que
/// par beau temps ordinaire.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
pub struct Vent {
    pub t: f32,
    pub humide: f32,
    pub vent: f32,
    pub soleil: bool,
    pub pluie: bool,
    pub allure: f32,
}
// ---- L'enclume, la meule, le bac de trempe ----

/// Ou l'on pose (`Mettre`, `Prendre`) : la piece que l'on travaille, et de quoi la refaire.
pub const PIECE: u16 = 0;
pub const APPORT: u16 = 1;
/// Le gabarit que l'on pose sur une armure : son motif s'y incruste a petits coups, dans le metal ou la pierre de l'apport.
pub const MOTIF: u16 = 2;
/// Ce que l'on regle : ou est la piece (`PLACES`), l'angle et l'appui sur la meule, son filet d'eau.
pub const OU: u16 = 0;
pub const ANGLE: u16 = 1;
pub const APPUI: u16 = 2;
pub const FILET: u16 = 3;
/// Ce que l'on fait (`TOURNER` aussi) : frapper (ou, de quelle force), plonger (dans quel bain), graver son nom.
pub const FRAPPER: u16 = 4;
pub const PLONGER: u16 = 5;
pub const GRAVER: u16 = 6;
/// Les angles d'une meule, de zero a un (degres).
pub const ANGLES: (f32, f32) = (8.0, 52.0);
/// La piece est sur l'enclume, au coeur du feu, ou au-dessus des braises, ou il fait trois fois moins chaud.
pub const DEHORS: u8 = 0;
pub const COEUR: u8 = 1;
pub const BORD: u8 = 2;
pub const AU_BORD: f64 = 0.33;

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct Forge {
    pub pos: P3,
    pub bloc: B,
    pub dehors: f32,
    /// Ce que l'on travaille reste dans le sac : sa case, et elle.
    pub piece: Option<(u8, Stack)>,
    pub apport: Option<(u8, Stack)>,
    pub motif: Option<(u8, Stack)>,
    /// La chaleur de la piece, ou elle est, et celle du feu a portee de pince (degres).
    pub t: f32,
    pub place: u8,
    pub feu: f32,
    /// Les coups donnes, ce que valait le dernier (de zero a un ; moins que rien : il l'a abimee), et ce qui en est grave.
    pub coups: u32,
    pub vaut: f32,
    pub grave: f32,
    /// Le metal qu'il lui manque, et celui deja chaud, pret a s'y souder (kg).
    pub manque: f32,
    pub pret: f32,
    /// Ce que la trempe et le revenu lui ont fait, si on l'a trempee ici.
    pub corps: Option<crate::forge::Corps>,
    pub fendue: bool,
    /// La meule : son angle (degres), l'appui, le filet d'eau, la part du fil refaite.
    pub angle: f32,
    pub appui: f32,
    pub filet: bool,
    pub fil: f32,
}

