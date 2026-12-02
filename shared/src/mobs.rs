//! Creatures : genres et caracteristiques communes au client et au serveur.
//! Les identifiants decrivent un comportement ; leur apparence est japonaise :
//! COW = cerf sika, PIG = sanglier, SHEEP = tanuki, CHICKEN = grue, ZOMBIE = oni,
//! SKELETON = samourai squelette, SPIDER = tsuchigumo, BOMBYX = lanterne hantee,
//! SHADE = yurei, BRAISIER = wanyudo, WYRM = Ryujin.
use crate::items::{self, Id};

pub const COW: u8 = 0;
pub const PIG: u8 = 1;
pub const SHEEP: u8 = 2;
pub const CHICKEN: u8 = 3;
pub const ZOMBIE: u8 = 4;
pub const SKELETON: u8 = 5;
pub const SPIDER: u8 = 6;
/// Creature a spores qui explose pres du joueur.
pub const BOMBYX: u8 = 7;
/// Ombre qui se teleporte.
pub const SHADE: u8 = 8;
/// Esprit de feu volant de l'Abime.
pub const BRAISIER: u8 = 9;
/// Dragon du Zenith.
pub const WYRM: u8 = 10;
/// Chariot daihachi : roule sur les rails, se monte et se casse comme un objet. (11 est le modele du joueur.)
pub const CART: u8 = 12;
/// Villageois : paisible, il commerce. Son metier tient dans son age (0 a 4).
pub const VILLAGER: u8 = 13;
/// Mitsubachi, l'abeille.
pub const BEE: u8 = 14;
/// Fune, la barque de bois : elle flotte, se conduit et porte deux passagers.
pub const BOAT: u8 = 15;
pub const WYRM_HP: f64 = 200.0;

pub fn hostile(kind: u8) -> bool {
    (ZOMBIE..=WYRM).contains(&kind)
}

/// La fiche d'une espece : ses chiffres, ceux de son modele dans Minecraft (createAttributes, EntityType).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sheet {
    /// Points de vie.
    pub hp: f64,
    /// Vitesse de marche, en blocs par seconde.
    pub speed: f64,
    /// Degats au contact (difficulte normale).
    pub melee: f64,
    /// Points d'armure.
    pub armor: f64,
    /// Portee de suivi (follow_range) : a quelle distance elle repere un joueur.
    pub follow: f64,
    /// Demi-largeur et hauteur de la boite de collision d'un adulte.
    pub size: (f64, f64),
}

const fn sh(hp: f64, speed: f64, melee: f64, armor: f64, follow: f64, size: (f64, f64)) -> Sheet {
    Sheet { hp, speed, melee, armor, follow, size }
}

/// Les fiches : le cerf (la vache), le sanglier (le cochon), le tanuki (le mouton), la grue (la poule), l'oni (le
/// zombie : 20 PV, 3 de degats, 2 d'armure, 35 blocs de suivi), le samourai squelette (le squelette), la
/// tsuchigumo (l'araignee : 16 PV, 2 de degats, 1,4 x 0,9), la lanterne hantee (le creeper), le yurei
/// (l'enderman : 40 PV, 7 de degats, 64 blocs, 2,9 de haut), le wanyudo (le blaze : 20 PV, 6 au contact,
/// 48 blocs), le Ryujin (le dragon : 200 PV), le villageois, la mitsubachi (l'abeille : 10 PV, 2 de piqure).
/// Les animaux gardent la taille de leur dessin.
pub fn sheet(kind: u8) -> Sheet {
    match kind {
        COW => sh(10.0, 1.2, 0.0, 0.0, 16.0, (0.4, 1.5)),
        PIG => sh(10.0, 1.3, 0.0, 0.0, 16.0, (0.42, 0.95)),
        SHEEP => sh(8.0, 1.2, 0.0, 0.0, 16.0, (0.32, 0.95)),
        CHICKEN => sh(4.0, 1.0, 0.0, 0.0, 16.0, (0.22, 1.3)),
        ZOMBIE => sh(20.0, 2.4, 3.0, 2.0, 35.0, (0.3, 1.95)),
        SKELETON => sh(20.0, 2.0, 0.0, 0.0, 16.0, (0.3, 1.99)),
        SPIDER => sh(16.0, 3.2, 2.0, 0.0, 16.0, (0.7, 0.9)),
        BOMBYX => sh(20.0, 2.2, 0.0, 0.0, 16.0, (0.35, 1.3)),
        SHADE => sh(40.0, 3.0, 7.0, 0.0, 64.0, (0.3, 2.9)),
        BRAISIER => sh(20.0, 4.0, 6.0, 0.0, 48.0, (0.3, 1.8)),
        WYRM => sh(WYRM_HP, 4.0, 10.0, 0.0, 128.0, (1.5, 2.0)),
        CART => sh(1.0, 0.0, 0.0, 0.0, 0.0, (0.5, 0.75)),
        VILLAGER => sh(20.0, 1.0, 0.0, 0.0, 16.0, (0.3, 1.95)),
        BEE => sh(10.0, 2.4, 2.0, 0.0, 16.0, (0.35, 0.6)),
        // La barque : 1,375 bloc de large, 0,5625 de haut.
        BOAT => sh(1.0, 0.0, 0.0, 0.0, 0.0, (0.6875, 0.5625)),
        _ => sh(20.0, 4.0, 0.0, 0.0, 16.0, (0.3, 1.8)),
    }
}

/// Un vehicule : il ne vit pas, il se monte et se casse comme un objet.
pub fn vehicle(kind: u8) -> bool {
    matches!(kind, CART | BOAT)
}

/// Places d'un vehicule : une dans le chariot, deux dans la barque.
pub fn seats(kind: u8) -> usize {
    match kind {
        BOAT => 2,
        CART => 1,
        _ => 0,
    }
}

/// Ou s'assied le passager numero `k` (sur `n`) d'un vehicule tourne vers `yaw`, par rapport au vehicule (ses
/// pieds) : dans la barque, devant (0,2 bloc) et derriere (-0,6) quand ils sont deux, un animal 0,2 plus en avant,
/// a 0,1875 du fond (un joueur, assis, 0,35 sous le vehicule : ses jambes reposent sur le plancher, au-dessus de
/// l'eau) ; dans le chariot, sur son plancher.
pub fn seat_offset(kind: u8, yaw: f64, k: usize, n: usize, player: bool, animal: bool) -> [f64; 3] {
    match kind {
        BOAT => {
            let mut f = if n > 1 { if k == 0 { 0.2 } else { -0.6 } } else { 0.0 };
            if n > 1 && animal {
                f += 0.2;
            }
            let lift = if player { -0.35 } else { 0.1875 };
            [yaw.sin() * f, lift, yaw.cos() * f]
        }
        _ => [0.0, 0.3, 0.0],
    }
}

/// (demi-largeur, hauteur) de la boite de collision d'un adulte.
pub fn size(kind: u8) -> (f64, f64) {
    sheet(kind).size
}

pub fn max_hp(kind: u8) -> f64 {
    sheet(kind).hp
}

/// Vitesse de marche en blocs par seconde.
pub fn speed(kind: u8) -> f64 {
    sheet(kind).speed
}

/// Points d'armure.
pub fn armor(kind: u8) -> f64 {
    sheet(kind).armor
}

/// Aliment qui attire l'animal et le met en mode reproduction.
pub fn lure(kind: u8) -> Option<Id> {
    match kind {
        COW | SHEEP => Some(items::WHEAT_ITEM),
        PIG => Some(items::CARROT_ITEM),
        CHICKEN => Some(items::SEEDS),
        _ => None,
    }
}

/// Ce qu'un animal mange (et suit) : le riz pour le cerf et le tanuki (le ble), le daikon pour le sanglier
/// (la carotte), toutes les graines pour la grue (riz, kabocha, soja, comme les graines du poulet).
pub fn food(kind: u8, id: Id) -> bool {
    match kind {
        COW | SHEEP => id == items::WHEAT_ITEM,
        PIG => id == items::CARROT_ITEM,
        CHICKEN => matches!(id, items::SEEDS | items::KABOCHA_SEEDS | items::SOY_BEANS),
        // L'abeille, les fleurs.
        BEE => id == crate::blocks::FLOWER as Id || id == crate::blocks::CACTUS_FLOWER as Id,
        _ => false,
    }
}

/// Vitesse d'un animal qui suit la nourriture (TemptGoal) : 1,25 pour le cerf, 1,2 pour le sanglier, 1,1 pour
/// le tanuki, 1 pour la grue.
pub fn tempt_speed(kind: u8) -> f64 {
    match kind {
        COW => 1.25,
        PIG => 1.2,
        SHEEP => 1.1,
        _ => 1.0,
    }
}

/// Elevage, comme Animal de Minecraft : 30 s d'envie, 5 min de repos pour les parents, 20 min pour qu'un petit
/// grandisse, des partenaires cherches a 8 blocs, qui doivent rester 3 s a moins de 3 blocs l'un de l'autre.
pub const LOVE_TIME: f64 = 30.0;
pub const BREED_REST: f64 = 300.0;
pub const BABY_TIME: f64 = 1200.0;
pub const MATE_RANGE: f64 = 8.0;
pub const MATE_CLOSE: f64 = 3.0;
pub const MATE_TIME: f64 = 3.0;
/// La nourriture se voit a 10 blocs ; l'animal s'arrete a 2,5 blocs du joueur.
pub const TEMPT_RANGE: f64 = 10.0;

/// Portee de suivi (l'attribut `follow_range` de Minecraft) : a quelle distance un monstre repere un
/// joueur, et jusqu'ou il le poursuit.
pub fn follow_range(kind: u8) -> f64 {
    sheet(kind).follow
}

/// Degats infliges au joueur au contact.
pub fn melee(kind: u8) -> f64 {
    sheet(kind).melee
}
