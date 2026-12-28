//! Les creatures de tous les pays (lot F2 du plan de la Suisse). Chaque pays apporte sa table (`usa::betes::BETES`) ; le
//! reste du jeu demande ici la fiche d'un numero, sans savoir de quel pays elle est.
use crate::items::Id;
use crate::mobs::Espece;
#[cfg(test)]
use crate::mobs as mk;
use crate::mods::MobDef;
use crate::terre::{Nation, Table, Terre};
use std::collections::HashMap;
use std::sync::OnceLock;

/// Une creature de pays. Chaque pays a sa table (`terre::Nation::betes`), qui ne fait que s'allonger : le rang y fait le
/// numero.
pub struct Bete {
    /// Le mot de `/invoquer`.
    pub mot: &'static str,
    /// Son nom, avec son article.
    pub nom: &'static str,
    pub base: Espece,
    pub hp: f64,
    /// Son coup (0 : celui de sa base).
    pub degats: f64,
    /// Son pas par rapport a celui de sa base.
    pub pas: f64,
    /// Demi-largeur et hauteur de son corps.
    pub taille: (f64, f64),
    /// Ce qu'elle laisse : (objet, minimum, maximum).
    pub butin: &'static [(Id, u8, u8)],
    /// Ce qu'elle mange en plus de ce que mange sa base.
    pub mange: &'static [Id],
}

fn table() -> &'static Table<Bete> {
    static T: OnceLock<Table<Bete>> = OnceLock::new();
    T.get_or_init(|| Table::de(|n| n.betes))
}

/// Les gens d'un pays : le corps d'un villageois, dans les habits de chez eux.
pub fn habitant(e: Espece) -> bool {
    matches!(e, crate::usa::betes::HABITANT | crate::suisse::betes::HABITANT)
}

/// La fiche d'une creature de pays.
#[inline]
pub fn fiche(e: Espece) -> Option<&'static Bete> {
    if e >= crate::planete::especes::DEBUT {
        return crate::planete::especes::de(e).map(|s| &s.bete);
    }
    table().ligne(e)
}

/// Le pays d'une creature de pays.
pub fn nation(e: Espece) -> Option<&'static Nation> {
    table().nation(e)
}

/// Les numeros des creatures de pays.
pub fn toutes() -> impl Iterator<Item = Espece> {
    table().numeros()
}

/// Celles de ce pays, dans l'ordre de sa table.
pub fn de(terre: Terre) -> impl Iterator<Item = Espece> {
    crate::terre::nation(terre).into_iter().flat_map(|n| n.betes).flat_map(|(debut, l)| (0..l.len() as u32).map(move |k| debut + k))
}

/// Les creatures d'un pays que gardent aussi les steles des autres : le mineur fantome hante toutes les vieilles mines.
/// Leur meta se compte a partir de la fin. On en ajoute a la fin.
const PARTOUT: &[Espece] = &[crate::usa::betes::MINEUR_FANTOME];

/// Le meta d'une stele qui garde, dans ce pays, une creature qui n'est pas d'ici.
pub fn stele_d_ailleurs(e: Espece) -> u8 {
    PARTOUT.iter().position(|x| *x == e).map_or(0, |k| u8::MAX - k as u8)
}

/// Le meta d'une stele maudite : le rang de la creature dans la table de son pays, un de plus (0 : une stele ordinaire).
pub fn stele(e: Espece) -> u8 {
    nation(e).and_then(|n| de(n.terre).position(|x| x == e)).and_then(|k| u8::try_from(k + 1).ok()).unwrap_or(0)
}

/// La creature que garde une stele dressee dans ce pays.
pub fn gardien(terre: Terre, meta: u8) -> Option<Espece> {
    de(terre).nth((meta as usize).checked_sub(1)?).or_else(|| PARTOUT.get((u8::MAX - meta) as usize).copied())
}

/// La meme, comme une creature de mod : ce que le serveur et l'ecran savent deja faire vivre.
pub fn def(e: Espece) -> Option<&'static MobDef> {
    static DEFS: OnceLock<HashMap<Espece, MobDef>> = OnceLock::new();
    if e < crate::registre::PAYS {
        return None;
    }
    if let Some(s) = crate::planete::especes::de(e) {
        return Some(s.def.get_or_init(|| faire_def(e, &s.bete)));
    }
    DEFS.get_or_init(|| {
        toutes()
            .filter_map(|id| Some((id, fiche(id)?)))
            .map(|(id, b)| (id, faire_def(id, b)))
            .collect()
    })
    .get(&e)
}

fn faire_def(id: Espece, b: &Bete) -> MobDef {
    MobDef { id, key: b.mot.to_string(), name: b.nom.to_string(), base: b.base, hp: b.hp as f32, damage: b.degats as f32, scale: 1.0, color: [255; 3], rarity: 0.0, loot: b.butin.to_vec(), model: String::new() }
}

/// L'espece qu'est une creature : la sienne si c'est une creature de pays, sinon son genre.
pub fn espece(kind: Espece, skin: u32) -> Espece {
    if fiche(skin).is_some() {
        skin
    } else {
        kind
    }
}

/// Ce qu'elle mange (et qui l'attire) en plus de ce que mange sa base.
pub fn mange(e: Espece, id: Id) -> bool {
    fiche(e).is_some_and(|b| b.mange.contains(&id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_bete_a_sa_fiche() {
        let mut mots = std::collections::HashSet::new();
        for e in toutes() {
            let (b, d) = (fiche(e).unwrap(), def(e).unwrap());
            assert!(mots.insert(b.mot) && !b.mot.contains(' '));
            assert_eq!((d.id, d.base), (e, b.base));
            assert_eq!((mk::max_hp(e), mk::size(e), mk::label(e).as_str()), (b.hp, b.taille, b.nom));
            assert_eq!(mk::hostile(e), mk::hostile(b.base));
            assert_eq!(crate::commands::mob_from(b.mot), Some(e));
            assert_eq!(crate::commands::mob_word(e), b.mot);
            assert_eq!(crate::mods::with_mob(e, |d| d.base), Some(b.base));
            // Une stele garde la creature, dans son pays.
            assert_eq!(gardien(nation(e).unwrap().terre, stele(e)), Some(e));
        }
        assert!(fiche(0).is_none() && fiche(crate::registre::PAYS + 0x8000).is_none() && espece(mk::COW, 0) == mk::COW);
    }
}
