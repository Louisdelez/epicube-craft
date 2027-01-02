//! Les tsubu, les particules courantes (les particules de Minecraft 26.3, en nos propres mots) :
//! - ce que les blocs font d'eux-memes (`animateTick`) : vingt fois par seconde, 667 cases tirees au hasard a 16
//!   blocs et autant a 32 ; la case tiree fume, flambe, goutte ou scintille selon ce qu'elle est (torches, bougies,
//!   feu, irori, fourneaux, lave, gouttes sous les plafonds, fil de ki, voile du torii, portail celeste, autel et ses
//!   bibliotheques, feuillages qui tombent et s'egouttent sous la pluie, stele maudite, onibi, cendres de Yomi) ;
//! - ce qui arrive : le nuage d'une explosion, les eclats du bloc que l'on mine, les miettes d'un repas, le croissant
//!   d'un balayage, les coeurs sombres des degats, les tourbillons des effets.
//!
//! Une particule courante n'a pas de tuile : son numero (a partir de `BASE`) dit sa couleur, sa taille et si elle
//! luit d'elle-meme (`look`).
use glam::{IVec3, Vec3};
use shared::blocks::{self as bk, B};

pub const BASE: shared::blocks::Tile = shared::blocks::Tile::MAX - 256;
pub const SMOKE: shared::blocks::Tile = BASE;
pub const BIG_SMOKE: shared::blocks::Tile = BASE + 1;
pub const FLAME: shared::blocks::Tile = BASE + 2;
/// La petite flamme des bougies (small_flame).
pub const SMALL_FLAME: shared::blocks::Tile = BASE + 105;
pub const SOUL_FLAME: shared::blocks::Tile = BASE + 3;
pub const GREEN_FLAME: shared::blocks::Tile = BASE + 4;
pub const KI: shared::blocks::Tile = BASE + 5;
pub const DRIP_WATER: shared::blocks::Tile = BASE + 6;
pub const DRIP_LAVA: shared::blocks::Tile = BASE + 7;
pub const LAVA: shared::blocks::Tile = BASE + 8;
pub const PORTAL: shared::blocks::Tile = BASE + 9;
pub const GLYPH: shared::blocks::Tile = BASE + 10;
pub const ASH: shared::blocks::Tile = BASE + 11;
pub const WHITE_ASH: shared::blocks::Tile = BASE + 12;
pub const PETAL: shared::blocks::Tile = BASE + 13;
pub const CLOUD: shared::blocks::Tile = BASE + 14;
pub const SWEEP: shared::blocks::Tile = BASE + 15;
pub const DAMAGE: shared::blocks::Tile = BASE + 16;
pub const HAPPY: shared::blocks::Tile = BASE + 17;
pub const SPELL: shared::blocks::Tile = BASE + 18;
pub const SPLASH: shared::blocks::Tile = BASE + 19;
pub const CRUMB: shared::blocks::Tile = BASE + 20;
pub const LEAF: shared::blocks::Tile = BASE + 21;
pub const MAPLE: shared::blocks::Tile = BASE + 22;
/// La suie d'un petrole qui brule.
pub const SUIE: shared::blocks::Tile = BASE + 240;
/// La fumee d'une prairie ou d'un bois en feu.
pub const FUMEE_GRISE: shared::blocks::Tile = BASE + 241;
/// Les feuilles d'automne.
pub const FEUILLE_ORANGE: shared::blocks::Tile = BASE + 57;
pub const FEUILLE_JAUNE: shared::blocks::Tile = BASE + 58;
pub const COUNT: shared::blocks::Tile = shared::proto::particle::COUNT as shared::blocks::Tile;
/// Le premier des genres venus en G25 (tous ceux de Minecraft 26.3), decrits par `MORE`.
pub const FIRST_MORE: shared::blocks::Tile = BASE + 23;

/// Les noms des tsubu pour la commande /particule (dans l'ordre des numeros).
pub const NAMES: [&str; COUNT as usize] = shared::proto::particle::NAMES;

/// Les genres venus en G25, a partir de `FIRST_MORE` : leur couleur, leur demi-taille, s'ils luisent, leur duree et
/// leur pesanteur (negative : ils montent).
pub const MORE: [([u8; 3], [f32; 3], bool, f32, f32); (COUNT - 23) as usize] = [
    ([70, 70, 74], [0.06, 0.06, 0.02], false, 1.0, 0.0), // colere
    ([255, 255, 255], [0.045, 0.045, 0.045], false, 0.8, 12.0), // bloc
    ([255, 255, 255], [0.25, 0.25, 0.25], false, 4.0, 0.0), // marque_bloc
    ([210, 240, 255], [0.03, 0.03, 0.03], false, 1.0, -2.0), // bulle
    ([235, 220, 90], [0.03, 0.03, 0.03], false, 1.0, -2.0), // bulle_soufre
    ([170, 190, 70], [0.06, 0.06, 0.06], false, 2.0, -0.2), // gaz_nocif
    ([160, 180, 60], [0.2, 0.2, 0.2], false, 2.5, -0.1), // nuage_nocif
    ([225, 240, 255], [0.05, 0.05, 0.05], false, 1.2, 9.0), // geyser
    ([235, 245, 255], [0.08, 0.08, 0.08], false, 0.8, -0.5), // geyser_base
    ([240, 245, 250], [0.12, 0.12, 0.12], false, 0.6, -0.5), // geyser_bouffee
    ([225, 240, 255], [0.1, 0.1, 0.1], false, 1.5, -1.0), // geyser_panache
    ([250, 245, 210], [0.03, 0.03, 0.03], true, 0.5, 2.0), // critique
    ([255, 120, 24], [0.02, 0.03, 0.02], true, 1.5, 10.0), // lave_qui_tombe
    ([255, 110, 20], [0.03, 0.008, 0.03], true, 1.0, 0.0), // lave_au_sol
    ([70, 120, 255], [0.02, 0.03, 0.02], false, 1.5, 10.0), // eau_qui_tombe
    ([255, 0, 0], [0.03, 0.03, 0.03], false, 0.8, 0.0), // poussiere
    ([255, 0, 0], [0.03, 0.03, 0.03], false, 0.8, 0.0), // poussiere_changeante
    ([200, 90, 220], [0.04, 0.04, 0.04], true, 1.5, 0.0), // souffle_orochi
    ([110, 140, 130], [0.5, 0.5, 0.02], false, 1.5, 0.0), // visage_ancien
    ([110, 220, 255], [0.03, 0.03, 0.03], true, 0.5, 2.0), // coup_enchante
    ([255, 255, 240], [0.025, 0.025, 0.025], true, 2.0, 0.0), // baton_lumineux
    ([255, 255, 255], [0.03, 0.03, 0.03], false, 1.0, -0.5), // effet_colore
    ([235, 232, 226], [0.5, 0.5, 0.5], false, 0.6, 0.0), // grande_explosion
    ([235, 232, 226], [0.25, 0.25, 0.25], false, 0.5, 0.0), // explosion
    ([235, 245, 255], [0.3, 0.3, 0.3], false, 0.4, 0.0), // rafale
    ([235, 245, 255], [0.15, 0.15, 0.15], false, 0.3, 0.0), // petite_rafale
    ([235, 245, 255], [0.4, 0.4, 0.4], false, 0.5, 0.0), // rafales
    ([235, 245, 255], [0.25, 0.25, 0.25], false, 0.4, 0.0), // petites_rafales
    ([90, 200, 210], [0.5, 0.5, 0.02], true, 0.4, 0.0), // onde
    ([255, 255, 255], [0.03, 0.03, 0.03], false, 2.0, 2.0), // poussiere_qui_tombe
    ([255, 250, 230], [0.025, 0.025, 0.025], true, 1.0, 1.0), // etincelle
    ([230, 240, 255], [0.02, 0.02, 0.02], false, 0.8, 0.0), // sillage
    ([130, 130, 130], [0.03, 0.03, 0.03], false, 0.8, -0.5), // infeste
    ([225, 225, 215], [0.045, 0.008, 0.035], false, 4.0, 0.04), // feuille_pale
    ([230, 140, 40], [0.045, 0.008, 0.035], false, 4.0, 0.04), // feuille_orange
    ([235, 200, 60], [0.045, 0.008, 0.035], false, 4.0, 0.04), // feuille_jaune
    ([86, 150, 64], [0.045, 0.008, 0.035], false, 4.0, 0.04), // feuille_teintee
    ([60, 200, 210], [0.03, 0.03, 0.03], true, 1.5, -0.5), // ame_bleue
    ([60, 210, 220], [0.04, 0.005, 0.04], true, 0.8, 0.0), // charge
    ([80, 220, 230], [0.03, 0.03, 0.03], true, 0.4, 0.0), // charge_eclate
    ([120, 220, 240], [0.04, 0.04, 0.04], true, 1.5, -0.6), // ame
    ([255, 255, 255], [0.5, 0.5, 0.5], true, 0.15, 0.0), // eclair
    ([110, 170, 60], [0.025, 0.025, 0.025], false, 0.8, 0.0), // compost
    ([235, 50, 70], [0.05, 0.05, 0.015], false, 1.2, -0.6), // coeur
    ([255, 255, 255], [0.03, 0.03, 0.03], false, 0.8, -0.5), // effet_instantane
    ([255, 255, 255], [0.045, 0.045, 0.045], false, 0.8, 12.0), // objet
    ([255, 255, 255], [0.025, 0.025, 0.025], true, 1.0, 0.0), // trainee
    ([100, 130, 255], [0.03, 0.03, 0.03], false, 1.0, -0.5), // pause_croissance
    ([255, 230, 120], [0.03, 0.03, 0.03], false, 1.0, -0.5), // reprise_croissance
    ([110, 200, 90], [0.04, 0.04, 0.04], false, 0.8, 12.0), // boule_gluante
    ([235, 235, 235], [0.04, 0.04, 0.04], false, 0.8, 12.0), // toile
    ([245, 250, 255], [0.04, 0.04, 0.04], false, 0.8, 12.0), // boule_de_neige
    ([150, 120, 150], [0.015, 0.015, 0.015], false, 1.0, 0.0), // spore_mycelium
    ([80, 220, 80], [0.05, 0.06, 0.015], true, 1.0, -0.3), // note
    ([240, 240, 240], [0.08, 0.08, 0.08], false, 0.6, -0.4), // bouffee
    ([200, 212, 224], [0.007, 0.012, 0.007], false, 0.4, 12.0), // pluie
    ([235, 235, 235], [0.06, 0.06, 0.06], false, 1.0, -0.4), // fumee_blanche
    ([120, 200, 80], [0.04, 0.04, 0.04], false, 0.8, 0.0), // eternuement
    ([245, 245, 240], [0.05, 0.05, 0.05], false, 0.6, 6.0), // crachat
    ([20, 20, 28], [0.06, 0.06, 0.06], false, 1.2, 0.0), // encre
    ([190, 230, 80], [0.03, 0.03, 0.03], true, 2.0, 1.2), // omamori
    ([160, 180, 190], [0.008, 0.008, 0.008], false, 2.0, 0.0), // sous_eau
    ([140, 60, 160], [0.03, 0.03, 0.03], false, 1.0, -0.4), // sorciere
    ([210, 240, 255], [0.04, 0.04, 0.04], false, 0.2, 0.0), // bulle_eclate
    ([200, 230, 255], [0.02, 0.02, 0.02], false, 0.8, 4.0), // courant_bas
    ([210, 240, 255], [0.03, 0.03, 0.03], false, 1.0, -6.0), // colonne_bulles
    ([120, 220, 240], [0.035, 0.035, 0.01], true, 1.5, 0.0), // nautile
    ([80, 140, 220], [0.015, 0.015, 0.015], false, 0.6, 0.0), // iruka
    ([160, 160, 164], [0.25, 0.25, 0.25], false, 8.0, -0.8), // fumee_irori
    ([170, 170, 174], [0.3, 0.3, 0.3], false, 14.0, -1.2), // fumee_signal
    ([230, 160, 30], [0.02, 0.03, 0.02], false, 1.5, 1.0), // goutte_miel
    ([230, 160, 30], [0.02, 0.03, 0.02], false, 1.5, 6.0), // miel_qui_tombe
    ([230, 160, 30], [0.03, 0.008, 0.03], false, 3.0, 0.0), // miel_au_sol
    ([240, 200, 60], [0.015, 0.015, 0.015], false, 1.5, 2.0), // nectar
    ([100, 170, 70], [0.015, 0.015, 0.015], false, 2.0, 1.0), // spore_qui_tombe
    ([200, 40, 40], [0.012, 0.012, 0.012], false, 3.0, 0.0), // spore_rouge
    ([40, 170, 170], [0.012, 0.012, 0.012], false, 3.0, 0.0), // spore_bleue
    ([110, 180, 80], [0.012, 0.012, 0.012], false, 4.0, 0.0), // spore_dans_l_air
    ([130, 40, 220], [0.02, 0.03, 0.02], true, 1.5, 1.0), // goutte_larme
    ([130, 40, 220], [0.02, 0.03, 0.02], true, 1.5, 10.0), // larme_qui_tombe
    ([130, 40, 220], [0.03, 0.008, 0.03], true, 1.5, 0.0), // larme_au_sol
    ([196, 96, 255], [0.03, 0.03, 0.03], true, 1.0, 0.0), // portail_inverse
    ([255, 176, 64], [0.02, 0.02, 0.02], true, 0.5, -0.05), // petite_flamme
    ([240, 248, 255], [0.015, 0.015, 0.015], false, 2.0, 1.0), // flocon
    ([255, 120, 24], [0.02, 0.03, 0.02], true, 1.5, 1.0), // goutte_stalactite_lave
    ([255, 120, 24], [0.02, 0.03, 0.02], true, 1.5, 10.0), // lave_stalactite
    ([70, 120, 255], [0.02, 0.03, 0.02], false, 1.5, 1.0), // goutte_stalactite
    ([70, 120, 255], [0.02, 0.03, 0.02], false, 1.5, 10.0), // eau_stalactite
    ([70, 230, 220], [0.06, 0.06, 0.06], true, 1.2, 0.0), // encre_luisante
    ([120, 255, 230], [0.02, 0.02, 0.02], true, 1.5, 0.0), // lueur
    ([255, 190, 60], [0.025, 0.025, 0.025], true, 0.8, 0.0), // cire
    ([250, 250, 250], [0.025, 0.025, 0.025], true, 0.8, 0.0), // cire_otee
    ([255, 255, 200], [0.02, 0.02, 0.02], true, 0.4, 0.0), // etincelle_electrique
    ([100, 210, 200], [0.025, 0.025, 0.025], true, 0.8, 0.0), // grattage
    ([80, 200, 210], [0.3, 0.005, 0.3], true, 1.0, -2.0), // cri
    ([245, 240, 220], [0.02, 0.02, 0.02], false, 0.6, 6.0), // coquille
    ([200, 190, 160], [0.05, 0.05, 0.05], false, 0.8, -0.3), // panache_poussiere
    ([255, 160, 40], [0.03, 0.03, 0.03], true, 0.8, -0.5), // detection_epreuve
    ([80, 200, 230], [0.03, 0.03, 0.03], true, 0.8, -0.5), // detection_sinistre
    ([255, 200, 80], [0.025, 0.025, 0.025], true, 1.0, 0.0), // lien_coffre
    ([255, 255, 255], [0.05, 0.05, 0.05], false, 1.0, -2.0), // pilier_poussiere
    ([80, 200, 230], [0.03, 0.03, 0.03], true, 1.0, 0.0), // apparition_sinistre
    ([200, 40, 40], [0.03, 0.03, 0.03], true, 1.0, 0.0), // presage_raid
    ([80, 200, 230], [0.03, 0.03, 0.03], true, 1.0, 0.0), // presage_epreuve
    ([255, 255, 255], [0.05, 0.05, 0.05], false, 0.6, 8.0), // bloc_effrite
    ([200, 255, 90], [0.02, 0.02, 0.02], true, 2.0, 0.0), // luciole
    ([230, 210, 80], [0.04, 0.04, 0.04], false, 1.0, 8.0), // glu_soufre
    ([90, 210, 220], [0.03, 0.03, 0.03], true, 1.0, 0.0), // visee
];

/// La duree et la pesanteur d'une tsubu lancee par /particule.
pub fn defaults(tile: shared::blocks::Tile) -> (f32, f32) {
    match tile {
        SMOKE => (1.5, -0.4),
        BIG_SMOKE | CLOUD => (2.6, -0.4),
        FLAME | SOUL_FLAME | GREEN_FLAME => (0.6, -0.05),
        DRIP_WATER | DRIP_LAVA => (1.5, 10.0),
        LAVA => (1.2, 9.0),
        CRUMB | SPLASH => (0.6, 12.0),
        ASH | WHITE_ASH => (4.0, 0.0),
        PETAL | LEAF | MAPLE => (4.0, 0.04),
        SWEEP => (0.3, 0.0),
        DAMAGE => (0.6, 4.0),
        t if t >= FIRST_MORE && t < BASE + COUNT => {
            let m = &MORE[(t - FIRST_MORE) as usize];
            (m.3, m.4)
        }
        _ => (1.0, 0.0),
    }
}

/// Les fumees, les vapeurs et les poussieres en l'air : leur rayon a la naissance (m), et ce qu'elles cachent alors. Elles se dessinent
/// en bouffees souples, qui montent, suivent le vent, gonflent et se diluent. `None` : ce n'en est pas une.
pub fn bouffee(tile: shared::blocks::Tile) -> Option<(f32, f32)> {
    static TOUTES: std::sync::OnceLock<Vec<Option<(f32, f32)>>> = std::sync::OnceLock::new();
    if tile == shared::blocks::t::BASALT {
        // La cheminee d'un kikansha.
        return Some((0.22, 0.5));
    }
    if tile == SUIE {
        return Some((0.6, 0.85));
    }
    if tile == FUMEE_GRISE {
        return Some((0.45, 0.5));
    }
    let l = TOUTES.get_or_init(|| {
        NAMES.iter().map(|n| match *n {
            "fumee" => Some((0.07, 0.4)),
            "grande_fumee" => Some((0.16, 0.5)),
            "nuage" | "fumee_blanche" | "bouffee" => Some((0.2, 0.42)),
            "fumee_irori" => Some((0.2, 0.35)),
            "fumee_signal" => Some((0.3, 0.5)),
            "gaz_nocif" | "nuage_nocif" => Some((0.25, 0.3)),
            "geyser_base" | "geyser_bouffee" | "geyser_panache" => Some((0.25, 0.45)),
            "explosion" | "grande_explosion" => Some((0.5, 0.6)),
            "panache_poussiere" => Some((0.15, 0.35)),
            _ => None,
        }).collect()
    });
    tile.checked_sub(BASE).and_then(|k| l.get(k as usize).copied()).flatten()
}

/// Une particule a faire naitre : ou, sa vitesse, sa duree, sa tuile (ou son numero de tsubu), sa pesanteur.
pub struct Puff {
    pub pos: Vec3,
    pub vel: Vec3,
    pub life: f32,
    pub tile: shared::blocks::Tile,
    pub grav: f32,
}

/// L'allure d'une tsubu : sa couleur, sa demi-taille (x, y, z), si elle luit, et si c'est le coeur (tuile) tinte.
pub fn look(tile: shared::blocks::Tile, life: f32) -> Option<([u8; 4], Vec3, bool)> {
    if tile == SUIE {
        return Some(([26, 23, 21, 255], Vec3::splat(0.3), false));
    }
    if tile == FUMEE_GRISE {
        return Some(([172, 168, 160, 255], Vec3::splat(0.25), false));
    }
    if !(BASE..BASE + COUNT).contains(&tile) {
        return None;
    }
    let grow = (1.0 - life.min(2.0) / 2.0).max(0.0);
    Some(match tile {
        SMOKE => ([80, 80, 84, 255], Vec3::splat(0.04 + 0.03 * grow), false),
        BIG_SMOKE => ([62, 62, 66, 255], Vec3::splat(0.09 + 0.08 * grow), false),
        FLAME => ([255, 176, 64, 255], Vec3::splat(0.078 * (0.55 + 0.45 * life.min(1.0))), true),
        SOUL_FLAME => ([110, 210, 255, 255], Vec3::splat(0.078 * (0.55 + 0.45 * life.min(1.0))), true),
        GREEN_FLAME => ([150, 255, 150, 255], Vec3::splat(0.078 * (0.55 + 0.45 * life.min(1.0))), true),
        KI => ([235, 52, 40, 255], Vec3::splat(0.025), true),
        DRIP_WATER => ([70, 120, 255, 255], Vec3::new(0.02, 0.03, 0.02), false),
        DRIP_LAVA => ([255, 120, 24, 255], Vec3::new(0.02, 0.03, 0.02), true),
        LAVA => ([255, 150, 40, 255], Vec3::splat(0.035), true),
        PORTAL => ([196, 96, 255, 255], Vec3::splat(0.03), true),
        GLYPH => ([235, 235, 255, 255], Vec3::new(0.035, 0.035, 0.01), true),
        ASH => ([56, 50, 58, 255], Vec3::splat(0.02), false),
        WHITE_ASH => ([225, 225, 225, 255], Vec3::splat(0.02), false),
        PETAL => ([255, 178, 204, 255], Vec3::new(0.045, 0.008, 0.035), false),
        CLOUD => ([238, 236, 232, 255], Vec3::splat(0.18 + 0.2 * grow), false),
        SWEEP => ([240, 244, 255, 255], Vec3::new(0.55, 0.02, 0.14), true),
        DAMAGE => ([110, 18, 24, 255], Vec3::splat(0.05), false),
        HAPPY => ([120, 255, 130, 255], Vec3::splat(0.03), true),
        SPELL => ([196, 150, 255, 255], Vec3::splat(0.03), false),
        SPLASH => ([190, 215, 255, 255], Vec3::splat(0.02), false),
        CRUMB => ([214, 170, 106, 255], Vec3::splat(0.035), false),
        LEAF => ([86, 150, 64, 255], Vec3::new(0.045, 0.008, 0.035), false),
        MAPLE => ([214, 70, 40, 255], Vec3::new(0.045, 0.008, 0.035), false),
        t if t >= FIRST_MORE => {
            let m = &MORE[(t - FIRST_MORE) as usize];
            ([m.0[0], m.0[1], m.0[2], 255], Vec3::from(m.1), m.2)
        }
        _ => return None,
    })
}

/// Le dessin d'une tsubu (voir `pixels::fx::s`) et s'il garde ses propres couleurs (sinon la couleur de la tsubu le
/// teinte). `None` : elle reste un petit pave (le balayage, les ondes et ce qui est pose a plat).
pub fn sprite(tile: shared::blocks::Tile, life: f32) -> Option<(shared::blocks::Tile, bool)> {
    use crate::pixels::fx::s;
    // La fumee se dissipe : de sa plus grande taille a un point, dans sa derniere seconde et demie.
    let puff = (s::PUFF + ((life / 1.5).clamp(0.0, 1.0) * 7.0).round() as shared::blocks::Tile, false);
    Some(match tile {
        SMOKE | BIG_SMOKE | CLOUD | PORTAL => puff,
        FLAME => (s::FLAME, true),
        SOUL_FLAME => (s::SOUL, true),
        GREEN_FLAME => (s::FLAME_GRAY, false),
        KI | HAPPY => (s::SPARK, false),
        DRIP_WATER | DRIP_LAVA => (s::DRIP, false),
        LAVA => (s::LAVA, true),
        GLYPH => (s::GLYPH, false),
        ASH | WHITE_ASH | CRUMB => (s::ASH, false),
        PETAL => (s::PETAL, false),
        LEAF | MAPLE => (s::LEAF, false),
        SPELL => (s::SWIRL, false),
        SPLASH => (s::SPLASH, false),
        DAMAGE => (s::DARK_HEART, true),
        SWEEP => return None,
        t if t >= FIRST_MORE && t < BASE + COUNT => {
            let m = &MORE[(t - FIRST_MORE) as usize];
            // Ce qui est pose a plat (gouttes au sol, ondes, cris) reste un pave.
            let name = NAMES[t as usize - BASE as usize];
            if (m.1[1] < m.1[0] * 0.4 || m.1[0] < m.1[1] * 0.4) && !name.contains("feuille") {
                return None;
            }
            let has = |k: &[&str]| k.iter().any(|w| name.contains(w));
            if name == "petite_flamme" {
                (s::FLAME, true)
            } else if name == "ame" || name == "ame_bleue" {
                (s::SOUL, true)
            } else if has(&["goutte", "qui_tombe", "stalactite", "pluie"]) {
                (s::DRIP, false)
            } else if has(&["bulle"]) {
                (s::BUBBLE, false)
            } else if name == "coeur" {
                (s::HEART, true)
            } else if name == "note" {
                (s::NOTE, false)
            } else if has(&["feuille"]) {
                (s::LEAF, false)
            } else if name == "flocon" {
                (s::SNOW, false)
            } else if has(&["spore", "compost", "nectar", "sous_eau", "iruka", "coquille", "crachat"]) {
                (s::ASH, false)
            } else if has(&[
                "etincelle", "critique", "coup_enchante", "lueur", "trainee", "baton", "luciole", "cire", "omamori", "detection",
                "presage", "apparition", "lien_coffre", "grattage", "visee", "nautile", "charge", "croissance", "sillage",
            ]) {
                (s::SPARK, false)
            } else if has(&["effet", "sorciere", "souffle"]) {
                (s::SWIRL, false)
            } else {
                puff
            }
        }
        _ => return None,
    })
}

/// Les six faces (ordre des blocs : +x, -x, +y, -y, +z, -z).
const FACES: [[i32; 3]; 6] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];

/// Ce qui entoure la case tiree.
pub struct Around<'a> {
    pub get: &'a dyn Fn(i32, i32, i32) -> (B, u8),
    /// Pleut-il au-dessus de cette case ? (pour l'egouttement des feuillages)
    pub rain_at: &'a dyn Fn(i32, i32, i32) -> bool,
    /// La dimension (1 : Yomi, ou flottent les cendres).
    pub dim: shared::terre::Terre,
    /// G29 : la contree de Yomi d'une colonne (`gen::Yomi` en nombre), pour ses cendres ou ses spores.
    pub yomi: &'a dyn Fn(i32, i32) -> u8,
    /// Ce qui tombe de ce feuillage a cette saison, et combien souvent ; rien, la ou il n'y a pas de saisons.
    pub saison: &'a dyn Fn(IVec3, B) -> Option<(shared::blocks::Tile, f32)>,
}

fn solid(b: B) -> bool {
    b != bk::AIR && bk::opaque(b)
}

/// Combien de temps une goutte qui tombe de `y` met a toucher le sol (on regarde 32 blocs plus bas au plus).
fn fall_time(a: &Around, x: i32, y: i32, z: i32, g: f32) -> f32 {
    let mut h = 0;
    while h < 32 && (a.get)(x, y - h - 1, z).0 == bk::AIR {
        h += 1;
    }
    (2.0 * (h as f32 + 0.9) / g).sqrt()
}

/// Particle(x, y, z, 0, 0, 0) de Minecraft : une direction au hasard, a une vitesse de 0,06 a 0,18, plus 0,1 vers
/// le haut (en blocs par tick).
fn spread(r: &mut dyn FnMut() -> f32) -> Vec3 {
    let d = Vec3::new(r() * 2.0 - 1.0, r() * 2.0 - 1.0, r() * 2.0 - 1.0) * 0.4;
    let speed = (r() + r() + 1.0) * 0.15;
    d.normalize_or(Vec3::Y) * speed * 0.4 + Vec3::Y * 0.1
}

/// Une flamme (FlameParticle, une RisingParticle) nee en `pos` : deplacee d'au plus 0,05 sur chaque axe, elle ne
/// bouge presque pas (sa vitesse est divisee par cent) et vit 12 a 44 ticks, surtout peu ; sa taille (0,1 a 0,2 de
/// demi-cote, qui retrecit de moitie en vivant) se calcule a l'affichage (voir `flame_half`).
pub fn flame(pos: Vec3, tile: shared::blocks::Tile, r: &mut dyn FnMut() -> f32) -> Puff {
    let vel = spread(r) * 0.01 * 20.0;
    let pos = pos + Vec3::new(r() - r(), r() - r(), r() - r()) * 0.05;
    let life = ((8.0 / (r() * 0.8 + 0.2)).floor() + 4.0) / 20.0;
    Puff { pos, vel, life, tile, grav: 0.0 }
}

/// Une fumee (SmokeParticle, une BaseAshSmokeParticle) nee en `pos` : un dixieme de la vitesse au hasard, elle monte
/// de plus en plus vite et vit 8 a 40 ticks.
pub fn smoke(pos: Vec3, r: &mut dyn FnMut() -> f32) -> Puff {
    let vel = spread(r) * 0.1 * 20.0;
    let life = (8.0 / (r() * 0.8 + 0.2)).floor().max(1.0) / 20.0;
    Puff { pos, vel, life, tile: SMOKE, grav: -1.0 }
}

/// Le bout d'une torche et la direction de son baton (voir mesh::torch) : debout, le baton monte tout droit jusqu'a
/// 10 seiziemes ; contre un mur (meta : sa direction), son pied est a 3,5 seiziemes contre le mur et il penche de 22,5
/// degres vers le dehors.
pub fn torch_axis(p: IVec3, m: u8) -> (Vec3, Vec3) {
    let at = shared::signal::attach_of(m);
    let c = p.as_vec3() + Vec3::new(0.5, 0.0, 0.5);
    if at[1] != 0 {
        return (c + Vec3::Y * 0.625, Vec3::Y);
    }
    let a = Vec3::new(at[0] as f32, 0.0, at[2] as f32);
    let axis = Vec3::Y * 22.5f32.to_radians().cos() - a * 22.5f32.to_radians().sin();
    (c + a * 0.5 + Vec3::Y * (3.5 / 16.0) + axis * 0.625, axis)
}

/// La demi-taille d'une flamme a l'ecran (FlameParticle.getQuadSize) : de 0,1 a 0,2 selon `var` (tire a sa naissance),
/// puis `1 - s^2 / 2` ou `s` est la part de sa vie deja passee ; une petite flamme (bougies) moitie moins.
pub fn flame_half(tile: shared::blocks::Tile, var: u8, life: f32, start: f32) -> Option<f32> {
    let k = match tile {
        FLAME | SOUL_FLAME | GREEN_FLAME => 1.0,
        SMALL_FLAME => 0.5,
        _ => return None,
    };
    let s = (1.0 - life / start.max(1e-3)).clamp(0.0, 1.0);
    Some(0.1 * (var as f32 / 255.0 * 0.5 + 0.5) * 2.0 * k * (1.0 - s * s * 0.5))
}

/// Ce que fait la case `p` quand le hasard la tire (`r` donne des nombres de 0 a 1).
pub fn animate(p: IVec3, a: &Around, r: &mut dyn FnMut() -> f32, out: &mut Vec<Puff>) {
    let (b, m) = (a.get)(p.x, p.y, p.z);
    let c = p.as_vec3() + Vec3::splat(0.5);
    let mut puff = |pos: Vec3, vel: Vec3, life: f32, tile: shared::blocks::Tile, grav: f32| out.push(Puff { pos, vel, life, tile, grav });
    match b {
        bk::AIR => {
            // G29 : l'air de chaque contree de Yomi, aux chances de Minecraft (AmbientParticleSettings) : rien dans les
            // landes de braise, des spores rouges chez les higanbana (0,025), des cendres dans la vallee des ames
            // (0,00625), des cendres blanches sur les coulees de basalte (0,118), des spores bleues chez les asagi (0,0143).
            let roll = if a.dim == shared::terre::YOMI { r() } else { 1.0 };
            if roll < 0.12 {
                let spore = |w: &str| BASE + shared::proto::particle::find(w).unwrap_or(11) as shared::blocks::Tile;
                let (tile, chance) = match (a.yomi)(p.x, p.z) {
                    1 => (spore("crimson_spore"), 0.025),
                    2 => (ASH, 0.00625),
                    3 => (WHITE_ASH, 0.118093334),
                    4 => (spore("warped_spore"), 0.01428),
                    _ => (ASH, 0.0),
                };
                if roll < chance {
                    let pos = p.as_vec3() + Vec3::new(r(), r(), r());
                    let vel = if tile == ASH || tile == WHITE_ASH { Vec3::new(r() - 0.5, -0.1, r() - 0.5) * 0.3 } else { Vec3::new(r() - 0.5, -0.4, r() - 0.5) * 0.1 };
                    puff(pos, vel, 4.0 + r() * 3.0, tile, 0.0);
                }
            }
        }
        // Les torches (TorchBlock.animateTick, WallTorchBlock.animateTick) : chaque fois que le hasard tire leur case,
        // une fumee puis une flamme au meme point. Minecraft les fait naitre a 0,7 du sol (0,92 contre un mur, a 0,27 du
        // milieu vers le mur) ; ici au bout meme du baton (voir `torch_axis`), pour que la flamme y soit enfoncee : sa
        // moitie basse reste dans le baton, qui la cache, et elle en sort, penchee comme lui.
        bk::TORCH | bk::COPPER_TORCH | shared::tamashii::TORCH => {
            let (tip, _) = torch_axis(p, m);
            let pos = tip;
            let tile = match b {
                bk::TORCH => FLAME,
                bk::COPPER_TORCH => GREEN_FLAME,
                _ => SOUL_FLAME,
            };
            // La fumee part du haut de la flamme (chez Minecraft, du meme point : elle tachait la flamme de noir).
            for q in [smoke(pos + Vec3::Y * 0.2, r), flame(pos, tile, r)] {
                puff(q.pos, q.vel, q.life, q.tile, q.grav);
            }
        }
        _ if bk::is_candle(b) && m & bk::CANDLE_LIT != 0 => {
            let at = c + Vec3::new((r() - 0.5) * 0.3, 0.05, (r() - 0.5) * 0.3);
            let f = flame(at, SMALL_FLAME, r);
            puff(f.pos, f.vel, f.life, f.tile, f.grav);
            if r() < 0.3 {
                puff(c + Vec3::Y * 0.1, Vec3::ZERO, 0.8, SMOKE, -0.4);
            }
        }
        // Le pied d'une chute : plus elle tombe de haut et plus il y passe d'eau, plus elle leve d'embruns.
        bk::WATER if shared::liquide::filet(b, m).is_some() => {
            let filet = |y: i32| Some((a.get)(p.x, y, p.z)).filter(|c| c.0 == bk::WATER).and_then(|c| shared::liquide::filet(c.0, c.1));
            let haut = (1..40).take_while(|k| filet(p.y + k).is_some()).count() as f32 + 1.0;
            let force = (haut / 12.0).min(1.0) * (filet(p.y).unwrap_or(0) as f32 / 6.0).min(1.0);
            if filet(p.y - 1).is_none() && haut > 2.5 && force > 0.1 {
                for _ in 0..2 + (force * 5.0) as i32 {
                    let d = Vec3::new(r() - 0.5, 0.0, r() - 0.5);
                    puff(c + d * 0.9 - Vec3::Y * 0.3, d * (1.5 + 4.0 * force) + Vec3::Y * (0.4 + 1.6 * r() * force), 0.7 + r() * (0.5 + force), CLOUD, 0.9);
                }
            }
        }
        // Le petrole brule mal : un dixieme de ce qu'il perd part en suie, en gros rouleaux noirs.
        bk::FIRE if (a.get)(p.x, p.y - 1, p.z).0 == shared::liquide::BRUT => {
            for _ in 0..2 {
                puff(p.as_vec3() + Vec3::new(r(), 1.0 + r() * 2.5, r()), Vec3::Y * (1.5 + r()), 6.0 + r() * 5.0, SUIE, -1.4);
            }
        }
        // L'herbe qui brule : une fumee claire, epaisse, et des bouts de paille rouges que le vent emporte.
        bk::FIRE if bk::flammes_d_herbe(m).is_some() => {
            let haut = bk::flammes_d_herbe(m).map_or(1.0, |x| x.0);
            for _ in 0..1 + (r() * haut * 0.6) as i32 {
                puff(p.as_vec3() + Vec3::new(r(), 0.5 + r() * haut * 0.8, r()), Vec3::Y * (0.8 + r()), 4.0 + r() * 4.0, FUMEE_GRISE, -1.0);
            }
            if r() < 0.1 * haut {
                puff(p.as_vec3() + Vec3::new(r(), 0.5 + r() * haut, r()), Vec3::new(r() * 2.0 - 1.0, 2.0 + r() * 2.0, r() * 2.0 - 1.0), 1.5 + r(), LAVA, 1.0);
            }
        }
        // Le bois qui brule : sa fumee monte a un ou deux metres par seconde, avec des etincelles.
        bk::FIRE => {
            for _ in 0..1 + (r() * 1.5) as i32 {
                puff(p.as_vec3() + Vec3::new(r(), 0.9 + r() * 0.6, r()), Vec3::Y * (1.0 + r()), 4.0 + r() * 4.0, FUMEE_GRISE, -1.2);
            }
            if r() < 0.15 {
                puff(p.as_vec3() + Vec3::new(r(), 0.5 + r() * 0.5, r()), Vec3::new(r() * 2.0 - 1.0, 2.0 + r() * 2.0, r() * 2.0 - 1.0), 1.5 + r(), LAVA, 1.0);
            }
        }
        // L'irori allume (le feu de camp) : une colonne de fumee qui monte haut, et parfois une braise ; sur une botte
        // de paille, c'est un signal, sa fumee monte bien plus haut (CampfireBlock.SIGNAL_FIRE).
        _ if shared::tamashii::is_irori(b) && m & 1 == 1 => {
            let signal = (a.get)(p.x, p.y - 1, p.z).0 == bk::WARA;
            let life = if signal { 12.0 + r() * 6.0 } else { 5.0 + r() * 3.0 };
            puff(c + Vec3::new((r() - 0.5) * 0.6, 0.4, (r() - 0.5) * 0.6), Vec3::new(0.0, 1.2, 0.0), life, BIG_SMOKE, -0.05);
            if r() < 0.3 {
                let ember = if b == shared::tamashii::IRORI { SOUL_FLAME } else { LAVA };
                puff(c + Vec3::Y * 0.4, Vec3::new(r() - 0.5, 2.0, r() - 0.5), 1.0, ember, 4.0);
            }
        }
        // L'obsidienne en larmes : une larme violette tombe parfois de son dessous (DRIPPING_OBSIDIAN_TEAR).
        shared::tamashii::NAMIDA if r() < 0.1 && (a.get)(p.x, p.y - 1, p.z).0 == bk::AIR => {
            let life = fall_time(a, p.x, p.y, p.z, 10.0);
            puff(p.as_vec3() + Vec3::new(0.2 + r() * 0.6, -0.05, 0.2 + r() * 0.6), Vec3::ZERO, life, PORTAL, 10.0);
        }
        // Le tōrō de rappel charge : des volutes violettes qui montent (RespawnAnchorBlock.animateTick).
        shared::tamashii::ANCHOR if shared::tamashii::charge(m) > 0 && r() < 0.3 => {
            puff(p.as_vec3() + Vec3::new(r(), 1.0, r()), Vec3::new(0.0, 0.6 + r() * 0.4, 0.0), 1.0 + r(), PORTAL, 0.0);
        }
        // Fourneau, tatara et shichirin allumes : de la fumee et une flamme devant la gueule.
        _ if shared::ro::is_oven(b) && !shared::usa::machines::sans_feu(b) && m & shared::ro::LIT != 0 && r() < 0.6 => {
            let f = FACES[shared::ro::front(m)];
            let pos = c + Vec3::new(f[0] as f32 * 0.52, (r() * 6.0 - 3.0) / 16.0 - 0.15, f[2] as f32 * 0.52) + Vec3::new(f[2] as f32, 0.0, f[0] as f32) * (r() - 0.5) * 0.6;
            puff(pos, Vec3::ZERO, 0.8, SMOKE, -0.4);
            puff(pos, Vec3::ZERO, 0.5, FLAME, -0.05);
        }
        // La stele maudite : fumee et flamme sans arret.
        // G35 : le shakujo celeste laisse flotter des lueurs le long de sa tige, une fois sur cinq (EndRodBlock.animateTick,
        // EndRodParticle : trois secondes, une derive de 0,1 bloc par seconde, a peine de poids).
        shared::shakujo::SHAKUJO => {
            let (j, k, l) = (0.05 - r() * 0.1, 0.05 - r() * 0.1, 0.05 - r() * 0.1);
            let d = 0.4 - (r() + r()) * 0.4;
            if r() < 0.2 {
                let dir = shared::shakujo::pointing(m);
                let pos = c + Vec3::new(j, k, l) + Vec3::new(dir[0] as f32, dir[1] as f32, dir[2] as f32) * d;
                let mut g = || (r() + r() + r() - 1.5) * 0.2;
                let vel = Vec3::new(g(), g(), g());
                let tile = BASE + shared::proto::particle::find("end_rod").unwrap_or(11) as shared::blocks::Tile;
                puff(pos, vel, 3.0 + r() * 0.6, tile, 0.2);
            }
        }
        bk::SPAWNER => {
            puff(p.as_vec3() + Vec3::new(r(), r(), r()), Vec3::ZERO, 0.8, SMOKE, -0.4);
            puff(p.as_vec3() + Vec3::new(r(), r(), r()), Vec3::ZERO, 0.5, FLAME, -0.05);
        }
        bk::ONIBI => {
            puff(c + Vec3::new(r() - 0.5, 0.0, r() - 0.5) * 0.6, Vec3::Y * 0.3, 0.8 + r() * 0.6, SOUL_FLAME, -0.1);
        }
        // Le voile du torii (le portail du Nether) : quatre points violets qui s'en echappent.
        bk::ABYSS_PORTAL if m & 2 != 0 => {
            for _ in 0..4 {
                let pos = p.as_vec3() + Vec3::new(r(), r(), r());
                puff(pos, Vec3::new(r() - 0.5, r() - 0.5, r() - 0.5) * 1.0, 0.6 + r() * 0.8, PORTAL, 0.0);
            }
        }
        // Celui d'un portail entre pays : quatre bribes de son etoffe.
        _ if shared::portail::mene(b).is_some() => {
            if let Some(tile) = shared::portail::tile(b) {
                for _ in 0..4 {
                    let pos = p.as_vec3() + Vec3::new(r(), r(), r());
                    puff(pos, Vec3::new(r() - 0.5, r() - 0.5, r() - 0.5) * 1.0, 0.6 + r() * 0.8, tile, 0.0);
                }
            }
        }
        // Le portail celeste (celui de l'End) : une fumee a sa surface.
        bk::ZENITH_PORTAL => {
            puff(p.as_vec3() + Vec3::new(r(), 0.8, r()), Vec3::ZERO, 0.8, SMOKE, -0.2);
        }
        bk::LAVA => {
            // Une bulle de lave saute de la surface (une fois sur cent).
            if (a.get)(p.x, p.y + 1, p.z).0 == bk::AIR && r() < 0.01 {
                puff(p.as_vec3() + Vec3::new(r(), 1.0, r()), Vec3::new(r() - 0.5, 2.5 + r() * 1.5, r() - 0.5), 1.2, LAVA, 9.0);
            }
            drip(p, a, r, out, DRIP_LAVA);
        }
        bk::WATER => drip(p, a, r, out, DRIP_WATER),
        _ if shared::woods::is_leaves(b) => {
            let below = (a.get)(p.x, p.y - 1, p.z).0;
            if below == bk::AIR || !solid(below) {
                // Sous la pluie, un feuillage s'egoutte (une fois sur quinze).
                if (a.rain_at)(p.x, p.y + 1, p.z) && r() < 1.0 / 15.0 {
                    let life = fall_time(a, p.x, p.y, p.z, 10.0);
                    puff(p.as_vec3() + Vec3::new(r(), -0.05, r()), Vec3::ZERO, life, DRIP_WATER, 10.0);
                }
                // Une feuille tombe (les sakura bien plus souvent, en petales).
                let (tile, part) = (a.saison)(p, b).unwrap_or_else(|| match shared::woods::leaves_of(b) {
                    Some(shared::woods::SAKURA) => (PETAL, 0.1),
                    _ if b == bk::MAPLE_LEAVES => (MAPLE, 0.01),
                    _ => (LEAF, 0.01),
                });
                if r() < part {
                    let life = fall_time(a, p.x, p.y, p.z, 0.5).min(12.0);
                    puff(p.as_vec3() + Vec3::new(r(), -0.05, r()), Vec3::new(r() - 0.5, -0.3, r() - 0.5) * 0.6, life, tile, 0.04);
                }
            }
        }
        _ => {}
    }
}

/// Une goutte sous un plafond : de l'eau ou de la lave posee sur un bloc plein qui surplombe le vide (une fois sur
/// dix).
fn drip(p: IVec3, a: &Around, r: &mut dyn FnMut() -> f32, out: &mut Vec<Puff>, tile: shared::blocks::Tile) {
    if r() >= 0.1 {
        return;
    }
    let roof = (a.get)(p.x, p.y - 1, p.z).0;
    if !solid(roof) || (a.get)(p.x, p.y - 2, p.z).0 != bk::AIR {
        return;
    }
    let g = 10.0;
    let life = fall_time(a, p.x, p.y - 1, p.z, g);
    out.push(Puff { pos: p.as_vec3() + Vec3::new(0.2 + r() * 0.6, -1.05, 0.2 + r() * 0.6), vel: Vec3::ZERO, life, tile, grav: g });
}

/// Le nuage d'une explosion : des volutes blanches qui s'etalent (l'EXPLOSION_EMITTER de Minecraft).
pub fn explosion(at: Vec3, r: &mut dyn FnMut() -> f32, out: &mut Vec<Puff>) {
    for _ in 0..24 {
        let d = Vec3::new(r() - 0.5, r() - 0.5, r() - 0.5);
        out.push(Puff { pos: at + d * 4.0, vel: d * 1.5 + Vec3::Y * 0.3, life: 0.6 + r() * 0.8, tile: CLOUD, grav: -0.2 });
    }
    for _ in 0..12 {
        let d = Vec3::new(r() - 0.5, r() - 0.5, r() - 0.5);
        out.push(Puff { pos: at + d, vel: d * 6.0, life: 0.5 + r() * 0.5, tile: BIG_SMOKE, grav: -0.3 });
    }
}

/// Le croissant d'un balayage, devant celui qui frappe.
pub fn sweep(at: Vec3, out: &mut Vec<Puff>) {
    out.push(Puff { pos: at, vel: Vec3::ZERO, life: 0.3, tile: SWEEP, grav: 0.0 });
}

/// Les coeurs sombres des degats : un pour deux points (au moins un, au plus dix).
pub fn damage(at: Vec3, amount: f32, r: &mut dyn FnMut() -> f32, out: &mut Vec<Puff>) {
    for _ in 0..((amount * 0.5) as usize).clamp(1, 10) {
        out.push(Puff { pos: at + Vec3::new(r() - 0.5, r() * 0.5, r() - 0.5) * 0.8, vel: Vec3::new(r() - 0.5, 1.5, r() - 0.5), life: 0.6, tile: DAMAGE, grav: 4.0 });
    }
}

/// Les miettes d'un repas, devant la bouche.
pub fn crumbs(mouth: Vec3, look: Vec3, tile: shared::blocks::Tile, r: &mut dyn FnMut() -> f32, out: &mut Vec<Puff>) {
    for _ in 0..5 {
        let d = look * 0.4 + Vec3::new(r() - 0.5, r() * 0.3, r() - 0.5) * 0.3;
        out.push(Puff { pos: mouth + look * 0.35, vel: d * 2.0 + Vec3::Y * 1.2, life: 0.5, tile, grav: 12.0 });
    }
}

/// Un eclat du bloc que l'on mine, sur la face frappee.
pub fn crack(p: IVec3, face: IVec3, tile: shared::blocks::Tile, r: &mut dyn FnMut() -> f32, out: &mut Vec<Puff>) {
    let f = face.as_vec3();
    let c = p.as_vec3() + Vec3::splat(0.5) + f * 0.55;
    let spread = (Vec3::ONE - f.abs()) * Vec3::new(r() - 0.5, r() - 0.5, r() - 0.5) * 0.9;
    out.push(Puff { pos: c + spread, vel: f * 0.8 + Vec3::Y * 0.6, life: 0.4 + r() * 0.3, tile, grav: 12.0 });
}

/// Les tourbillons d'un effet autour de soi (de temps en temps, comme les particules d'effet de Minecraft).
pub fn swirl(at: Vec3, r: &mut dyn FnMut() -> f32, out: &mut Vec<Puff>) {
    out.push(Puff { pos: at + Vec3::new(r() - 0.5, r() * 1.8, r() - 0.5) * 0.8, vel: Vec3::Y * 0.4, life: 0.9, tile: SPELL, grav: -0.1 });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn rng() -> impl FnMut() -> f32 {
        let s = Cell::new(0x1234_5678u32);
        move || {
            let mut x = s.get();
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            s.set(x);
            (x >> 8) as f32 / (1u32 << 24) as f32
        }
    }

    /// F4 : les torches fument et flambent, l'eau goutte sous le plafond,
    /// chaque tsubu a son allure.
    #[test]
    fn blocks_smoke_drip_and_glow() {
        let world = |x: i32, y: i32, z: i32| -> (B, u8) {
            match (x, y, z) {
                (0, 70, 0) => (bk::TORCH, 0),
                (5, 70, 0) => (bk::WATER, 0),
                (5, 69, 0) => (bk::STONE, 0),
                (_, y, _) if y < 60 => (bk::STONE, 0),
                _ => (bk::AIR, 0),
            }
        };
        let a = Around { get: &world, rain_at: &|_, _, _| false, dim: 0, yomi: &|_, _| 0, saison: &|_, _| None };
        let mut r = rng();
        let mut out = Vec::new();
        animate(IVec3::new(0, 70, 0), &a, &mut r, &mut out);
        assert_eq!(out.iter().map(|p| p.tile).collect::<Vec<_>>(), vec![SMOKE, FLAME]);
        out.clear();
        for _ in 0..200 {
            animate(IVec3::new(5, 70, 0), &a, &mut r, &mut out);
        }
        assert!(!out.is_empty() && out.iter().all(|p| p.tile == DRIP_WATER && p.pos.y < 69.0), "gouttes : {}", out.len());
        // Elle tombe de 68,95 au sol (59 + 1) en un peu plus de 1,3 s.
        assert!((out[0].life - (2.0f32 * 9.9 / 10.0).sqrt()).abs() < 0.01);
        for t in BASE..BASE + COUNT {
            assert!(look(t, 1.0).is_some(), "tsubu sans allure : {t}");
        }
        assert!(look(bk::t::HEART, 1.0).is_none());
        assert_eq!(NAMES.len(), COUNT as usize);
    }
}
