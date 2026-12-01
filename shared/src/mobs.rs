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
pub const WYRM_HP: f64 = 200.0;

pub fn hostile(kind: u8) -> bool {
    (ZOMBIE..=WYRM).contains(&kind)
}

/// (demi-largeur, hauteur) de la boite de collision d'un adulte.
pub fn size(kind: u8) -> (f64, f64) {
    match kind {
        COW => (0.4, 1.5),
        PIG => (0.42, 0.95),
        SHEEP => (0.32, 0.95),
        CHICKEN => (0.22, 1.3),
        ZOMBIE => (0.35, 2.0),
        SPIDER => (0.6, 0.8),
        BOMBYX => (0.35, 1.3),
        SHADE => (0.3, 2.5),
        BRAISIER => (0.55, 1.4),
        WYRM => (1.5, 2.0),
        CART => (0.5, 0.75),
        BEE => (0.35, 0.6),
        _ => (0.3, 1.8),
    }
}

pub fn max_hp(kind: u8) -> f64 {
    match kind {
        COW => 10.0,
        PIG => 10.0,
        SHEEP => 8.0,
        CHICKEN => 4.0,
        BEE => 10.0,
        SPIDER => 16.0,
        SHADE => 30.0,
        BRAISIER => 14.0,
        WYRM => WYRM_HP,
        _ => 20.0,
    }
}

/// Vitesse de marche en blocs par seconde.
pub fn speed(kind: u8) -> f64 {
    match kind {
        CHICKEN | VILLAGER => 1.0,
        COW | SHEEP => 1.2,
        PIG => 1.3,
        ZOMBIE => 2.4,
        SKELETON => 2.0,
        SPIDER => 3.2,
        BOMBYX => 2.2,
        BEE => 2.4,
        _ => 4.0,
    }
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
/// joueur, et jusqu'ou il le poursuit. 35 blocs pour l'oni (le zombie), 16 pour les autres.
pub fn follow_range(kind: u8) -> f64 {
    match kind {
        ZOMBIE => 35.0,
        BRAISIER => 48.0,
        _ => 16.0,
    }
}

/// Degats infliges au joueur au contact.
pub fn melee(kind: u8) -> f64 {
    match kind {
        ZOMBIE => 3.0,
        SPIDER => 2.0,
        SHADE => 5.0,
        _ => 0.0,
    }
}
