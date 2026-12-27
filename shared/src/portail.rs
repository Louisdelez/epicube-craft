//! Les portails entre pays (lot P3 du plan) : la pierre de passage dont on dresse leur cadre, le voile de chaque pays et
//! le sceau qui l'ouvre. Un cadre fait comme celui d'un torii, touche du sceau d'un pays, se remplit du voile de ce
//! pays ; quatre secondes dedans, et l'on y est. La paire de chaque portail vit au serveur (`server::portail`).
//!
//! Chaque sceau ne demande que des matieres de tous les pays (une boussole, de l'akagane, et une poignee de plumes, de
//! poudre, de fil ou de terre) : sans quoi on ne pourrait ni y aller la premiere fois, ni en revenir.
use crate::blocks::{Tile, B};
use crate::items::Id;
use crate::terre::{Terre, GLOBE, NATIONS};

/// La pierre de passage, apres le kaseki-ita.
pub const PASSAGE: B = crate::kaseki::END;
/// Le voile vers chaque pays : sa fiche (`terre::Nation`) dit lequel. Meta : bit 0 son axe (0 = X, 1 = Z), bit 1
/// toujours mis, comme le voile d'un torii.
pub const VOILE_JAPON: B = PASSAGE + 1;
pub const VOILE_USA: B = PASSAGE + 2;
pub const VOILE_SUISSE: B = PASSAGE + 3;
/// Vers la Terre a 1:1 (lot S7 de son plan), qui n'est pas un pays : elle a son sceau et son voile, rien de plus.
pub const VOILE_TERRE: B = PASSAGE + 4;
/// Fin (exclue) des blocs.
pub const END: B = PASSAGE + 5;

/// Le sceau de chaque pays, apres la poudre de braise.
pub const SCEAU_JAPON: Id = crate::kaseki::ITEMS_END;
pub const SCEAU_USA: Id = SCEAU_JAPON + 1;
pub const SCEAU_SUISSE: Id = SCEAU_JAPON + 2;
pub const SCEAU_TERRE: Id = SCEAU_JAPON + 3;
/// Fin (exclue) des objets.
pub const ITEMS_END: Id = SCEAU_JAPON + 4;

/// Les couleurs de la Terre : l'ocean, ses vagues, ses nuages.
pub const COULEURS_TERRE: [u32; 3] = [0x1C4F9C, 0x3F8FD8, 0xF2FAFF];

/// Les textures des pays, chargees a la demande (voir `client::pages`) : la pierre, puis les voiles et les sceaux. Un
/// pays de plus les decale : aucun monde ne les enregistre.
pub const TUILE_PASSAGE: Tile = crate::registre::PAYS;
pub const TUILE_VOILES: Tile = TUILE_PASSAGE + 1;
pub const TUILE_SCEAUX: Tile = TUILE_VOILES + (END - VOILE_JAPON);
/// Fin (exclue) des textures.
pub const TUILES_END: Tile = TUILE_SCEAUX + (ITEMS_END - SCEAU_JAPON);

/// Le bit de metadonnee d'un voile leve.
pub const LEVE: u8 = 2;

/// Le pays ou mene ce voile, si c'en est un.
#[inline]
pub fn mene(b: B) -> Option<Terre> {
    if b <= PASSAGE {
        return None;
    }
    if b == VOILE_TERRE {
        return Some(GLOBE);
    }
    NATIONS.iter().find(|n| n.voile == b).map(|n| n.terre)
}

/// Un portail peut-il se dresser dans ce monde ? Dans les pays ; ni a Yomi, ni a Takamagahara, ni sur la vraie Terre, ou
/// rien de magique n'existe.
pub fn relie(d: Terre) -> bool {
    crate::terre::nation(d).is_some()
}

/// Le voile qui mene a ce monde.
pub fn voile_vers(d: Terre) -> Option<B> {
    if d == GLOBE {
        return Some(VOILE_TERRE);
    }
    crate::terre::nation(d).map(|n| n.voile)
}

/// Les couleurs de ce monde : le fond de son voile, ses remous, ses eclats.
pub fn couleurs(d: Terre) -> Option<[u32; 3]> {
    if d == GLOBE {
        return Some(COULEURS_TERRE);
    }
    crate::terre::nation(d).map(|n| n.couleurs)
}

/// Tous les mondes que relient les portails.
pub fn mondes() -> impl Iterator<Item = Terre> {
    NATIONS.iter().map(|n| n.terre)
}

/// Autour du foyer d'un pays, son monde se pose sur la Terre a la meme echelle, par carres de cette taille : deux
/// portails eloignes la-bas le restent ici.
const CARRE: i32 = 16384;

/// Ou mene, dans le monde `vers`, un portail dresse en (x, z) dans `de` : la meme place d'un pays a l'autre ; de la Terre
/// a un pays, et retour, la place comptee depuis le foyer du pays.
pub fn en_face(de: Terre, vers: Terre, x: i32, z: i32) -> (i32, i32) {
    let foyer = |d: Terre| {
        let (lat, lon) = crate::terre::nation(d).map_or((0.0, 0.0), |n| n.foyer);
        let (x, z) = crate::planete::globe::colonne_de(lat, lon);
        (x.floor() as i32, z.floor() as i32)
    };
    let pres = |v: i32| (v + CARRE / 2).rem_euclid(CARRE) - CARRE / 2;
    match (de == GLOBE, vers == GLOBE) {
        (false, true) => {
            let f = foyer(de);
            (f.0 + pres(x), f.1 + pres(z))
        }
        (true, false) => {
            let f = foyer(vers);
            (pres(x - f.0), pres(z - f.1))
        }
        _ => (x, z),
    }
}

/// Le pays qu'ouvre ce sceau, si c'en est un.
pub fn ouvre(id: Id) -> Option<Terre> {
    if id == SCEAU_TERRE {
        return Some(GLOBE);
    }
    NATIONS.iter().find(|n| n.sceau == id).map(|n| n.terre)
}

/// Un voile que l'on traverse : celui d'un torii allume ou celui d'un portail.
#[inline]
pub fn voile(b: B, m: u8) -> bool {
    (b == crate::blocks::ABYSS_PORTAL && m & LEVE != 0) || mene(b).is_some()
}

/// La texture d'un bloc des portails.
pub fn tile(b: B) -> Option<Tile> {
    (PASSAGE..END).contains(&b).then(|| TUILE_PASSAGE + (b - PASSAGE))
}

/// L'image d'un sceau.
pub fn icon(id: Id) -> Option<Tile> {
    (SCEAU_JAPON..ITEMS_END).contains(&id).then(|| TUILE_SCEAUX + (id - SCEAU_JAPON))
}

pub fn name(id: Id) -> Option<&'static str> {
    Some(match id {
        x if x == PASSAGE as Id => "Pierre de passage",
        x if x == VOILE_JAPON as Id => "Voile du Japon",
        x if x == VOILE_USA as Id => "Voile des USA",
        x if x == VOILE_SUISSE as Id => "Voile de la Suisse",
        x if x == VOILE_TERRE as Id => "Voile de la Terre",
        SCEAU_JAPON => "Sceau japonais",
        SCEAU_USA => "Sceau américain",
        SCEAU_SUISSE => "Sceau suisse",
        SCEAU_TERRE => "Sceau de la Terre",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::{self as it, Stack};

    #[test]
    fn chaque_pays_a_son_sceau_et_son_voile() {
        let mut vus = std::collections::BTreeSet::new();
        for (terre, voile, sceau) in NATIONS.iter().map(|n| (n.terre, n.voile, n.sceau)).chain([(GLOBE, VOILE_TERRE, SCEAU_TERRE)]) {
            assert_eq!((mene(voile), ouvre(sceau), voile_vers(terre)), (Some(terre), Some(terre), Some(voile)));
            assert!(relie(terre) == (terre != GLOBE) && couleurs(terre).is_some() && mondes().any(|d| d == terre) == (terre != GLOBE));
            assert!(vus.insert(voile) && vus.insert(sceau), "un voile et un sceau a lui");
            // Le voile se traverse, luit, ne se mine pas, ne se pousse pas et ne se tient pas.
            let p = crate::props::props(voile).expect("sa fiche");
            assert!(!crate::blocks::solid(voile, LEVE) && !crate::blocks::opaque(voile) && crate::blocks::emit(voile, LEVE) == 11);
            assert!(p.hardness < 0.0 && it::place_block(voile).is_none());
            assert!(!matches!(crate::signal::push_kind(voile, LEVE), crate::signal::Push::Move));
            assert_eq!(it::max_stack(sceau), 1);
            assert!(crate::commands::all_items().contains(&sceau));
        }
        assert!(!relie(crate::terre::YOMI) && !relie(crate::terre::TAKAMA));
        assert!(voile(crate::blocks::ABYSS_PORTAL, 2) && !voile(crate::blocks::ABYSS_PORTAL, 0) && !voile(PASSAGE, 2));
        assert!(crate::blocks::opaque(PASSAGE) && it::place_block(PASSAGE) == Some(PASSAGE));
    }

    /// Lot S7 : chaque pays a sa place sur la Terre, loin d'une arete, et l'aller-retour ramene d'ou l'on vient.
    #[test]
    fn chaque_pays_a_son_foyer_sur_la_terre() {
        use crate::planete::globe;
        for n in NATIONS {
            let (x, z) = en_face(n.terre, GLOBE, 0, 0);
            let (lat, lon) = globe::latlon_de(x as f64, z as f64);
            assert!((lat - n.foyer.0).abs() < 1e-4 && (lon - n.foyer.1).abs() < 1e-4, "{}", n.nom);
            assert_ne!(n.foyer, (0.0, 0.0), "{}", n.nom);
            for (px, pz) in [(0, 0), (160, 192), (-3000, 8191), (-8192, 12)] {
                let t = en_face(n.terre, GLOBE, px, pz);
                assert_eq!(globe::bloc([t.0, 5, t.1]), Some([t.0, 5, t.1]), "sur sa face, pas au-dela d'une arete");
                assert_eq!(en_face(GLOBE, n.terre, t.0, t.1), (px, pz));
            }
            assert_eq!(en_face(n.terre, NATIONS[0].terre, 12345, -99999), (12345, -99999));
        }
    }

    #[test]
    fn leurs_recettes() {
        let g = |c: [it::Id; 9]| crate::craft::result(&c.map(|id| (id != 0).then(|| Stack::new(id, 1)))).map(|s| (s.id, s.n));
        let (p, a, r) = (crate::ishi::block(crate::ishi::LISSE) as Id, it::COPPER_INGOT, it::VOLT_DUST);
        assert_eq!(g([a, p, a, p, r, p, a, p, a]), Some((PASSAGE as Id, 4)));
        let (b, f) = (it::HOIBAN, it::FEATHER);
        assert_eq!(g([f, a, f, a, b, a, f, a, f]), Some((SCEAU_USA, 1)));
        assert_eq!(g([r, a, r, a, b, a, r, a, r]), Some((SCEAU_JAPON, 1)));
        let s = it::STRING;
        assert_eq!(g([s, a, s, a, b, a, s, a, s]), Some((SCEAU_SUISSE, 1)));
        // Aucun portail ne mene a la Terre : son sceau ne se fabrique plus.
        let t = crate::blocks::DIRT as Id;
        assert_eq!(g([t, a, t, a, b, a, t, a, t]), None);
    }
}
