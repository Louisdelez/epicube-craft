//! G9 : les robes que donne le pays (Minecraft 26.3 : CowVariant, PigVariant, ChickenVariant, WolfVariant,
//! VillagerType) :
//! - le cerf, le sanglier et la grue naissent tempérés, chauds ou froids selon le pays (les étiquettes
//!   `spawns_warm_variant_farm_animals` et `spawns_cold_variant_farm_animals`) : chauds dans le désert, les jungles,
//!   les savanes, les badlands, la mangrove, les mers chaudes et tièdes et tout Yomi ; froids dans les neiges, les
//!   taïgas, les collines venteuses, les pics, les mers froides et gelées, le bosquet, la forêt tachetée et tout
//!   Takamagahara ; tempérés ailleurs ;
//! - le petit prend la robe de l'un de ses parents ; la grue pond l'œuf de son climat (blanc, bleu au froid, brun au
//!   chaud), et l'œuf lancé fait éclore une grue de ce climat ;
//! - l'ōkami prend l'une des neuf robes de son pays (WolfVariant : pâle par défaut, des bois en forêt, cendrée en
//!   taïga enneigée, noire en vieille taïga de pins, châtaigne en vieille taïga d'épicéas, rousse en jungle, tachetée
//!   en savane, rayée dans les badlands, neigeuse au bosquet) ;
//! - le villageois porte la tenue de son pays (VillagerType, `shared::trade::villager_type` : désert, jungle,
//!   plaines, savane, neige, marais, taïga), qu'il garde ; son petit prend celle du pays où il naît une fois sur
//!   deux, sinon celle d'un parent (voir `nouka`).
use super::*;
use shared::gen::Pays::{self, *};

/// Les trois climats des animaux de ferme.
pub(crate) const TEMPERATE: u8 = 0;
pub(crate) const WARM: u8 = 1;
pub(crate) const COLD: u8 = 2;

/// Les animaux qui ont une robe de climat.
pub(crate) fn farm(kind: shared::mobs::Espece) -> bool {
    matches!(kind, mk::COW | mk::PIG | mk::CHICKEN)
}

/// Le climat d'un pays pour les animaux de ferme.
pub(crate) fn climate_of(dim: shared::terre::Terre, pays: Pays) -> u8 {
    match dim {
        shared::gen::ABYSS => return WARM,
        shared::gen::ZENITH => return COLD,
        _ => {}
    }
    match pays {
        Desert | WarmOcean | Jungle | SparseJungle | BambooJungle | Savanna | SavannaPlateau | WindsweptSavanna | Badlands | ErodedBadlands | WoodedBadlands | MangroveSwamp | LukewarmOcean | DeepLukewarmOcean | Volcano => WARM,
        SnowyPlains | IceSpikes | FrozenPeaks | JaggedPeaks | SnowySlopes | FrozenOcean | DeepFrozenOcean | Grove | FrozenRiver | SnowyTaiga | SnowyBeach | ColdOcean | DeepColdOcean | OldGrowthPineTaiga | OldGrowthSpruceTaiga | Taiga | WindsweptForest | WindsweptGravellyHills | WindsweptHills | StonyPeaks | DappledForest => COLD,
        _ => TEMPERATE,
    }
}

/// L'œuf que pond une grue de ce climat.
pub(crate) fn egg_of(climate: u8) -> shared::items::Id {
    match climate {
        WARM => items::CHA_TAMAGO,
        COLD => items::AO_TAMAGO,
        _ => items::EGG,
    }
}

/// Le climat de la grue qui éclôt de cet œuf.
pub(crate) fn hatched_from(egg: shared::items::Id) -> u8 {
    match egg {
        items::CHA_TAMAGO => WARM,
        items::AO_TAMAGO => COLD,
        _ => TEMPERATE,
    }
}

/// La robe d'ōkami d'un pays (`shared::mobs::okami_robe` en donne les noms).
pub(crate) fn okami_robe(pays: Pays) -> u8 {
    use mk::okami_robe::*;
    match pays {
        Forest => WOODS,
        SnowyTaiga => ASHEN,
        OldGrowthPineTaiga => BLACK,
        OldGrowthSpruceTaiga => CHESTNUT,
        Jungle | SparseJungle | BambooJungle => RUSTY,
        Savanna | SavannaPlateau | WindsweptSavanna => SPOTTED,
        Badlands | ErodedBadlands | WoodedBadlands => STRIPED,
        Grove => SNOWY,
        _ => PALE,
    }
}

impl Server {
    /// Le pays sous ce point (la Surface seulement ; Yomi et Takamagahara n'en ont qu'un).
    pub(crate) fn pays_here(&self, pos: Vec3) -> Pays {
        shared::gen::pays_at(self.world.graine(), pos.x.floor() as i32, pos.z.floor() as i32)
    }

    /// Le climat des animaux de ferme en ce point.
    pub(crate) fn farm_climate(&self, pos: Vec3) -> u8 {
        climate_of(self.dim, self.pays_here(pos))
    }

    /// Une grue éclôt d'un œuf : petite, du climat de l'œuf.
    pub(crate) fn hatch(&mut self, at: Vec3, egg: shared::items::Id) {
        let id = self.next_drop;
        // Chaque pays a son oiseau : une poule aux USA.
        let kind = shared::terre::nation(self.ici_de(at).pays.unwrap_or(self.dim)).map_or(mk::CHICKEN, |n| n.nature.oeuf);
        self.spawn_mob(kind, at, -mk::BABY_TIME, mk::max_hp(kind));
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id && m.kind == mk::CHICKEN) {
            m.pet.variant = hatched_from(egg);
        }
    }
}

/// Ce que les joueurs voient du cerf et de la grue : leur climat (le sanglier le montre par sa robe de monture).
pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    // Les betes sauvages d'un pays montrent leurs gestes a la place (voir `faune`).
    (matches!(m.kind, mk::COW | mk::CHICKEN) && !shared::usa::faune::propre(m.skin)).then(|| m.pet.variant.min(COLD) as i16)
}

/// Le cerf et la grue n'ont pas d'état propre : on garde ce qu'on en a montré dans celui du gama.
pub(super) fn state_change(m: &mut Mob) -> Option<i16> {
    let s = shown_state(m)?;
    (s != m.gama.shown).then(|| {
        m.gama.shown = s;
        s
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_land_gives_its_robes() {
        assert_eq!(climate_of(0, Desert), WARM);
        assert_eq!(climate_of(0, Taiga), COLD);
        assert_eq!(climate_of(0, Plains), TEMPERATE);
        assert_eq!(climate_of(shared::gen::ABYSS, Plains), WARM);
        assert_eq!(climate_of(shared::gen::ZENITH, Plains), COLD);
        assert_eq!((egg_of(COLD), egg_of(WARM), egg_of(TEMPERATE)), (items::AO_TAMAGO, items::CHA_TAMAGO, items::EGG));
        for c in [TEMPERATE, WARM, COLD] {
            assert_eq!(hatched_from(egg_of(c)), c);
        }
        use mk::okami_robe::*;
        assert_eq!((okami_robe(Forest), okami_robe(Grove), okami_robe(Plains)), (WOODS, SNOWY, PALE));
    }
}
