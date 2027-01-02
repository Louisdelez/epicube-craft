//! Naissance et disparition des creatures, comme NaturalSpawner et Mob.checkDespawn de Minecraft 26.3, dans le
//! monde d'en haut (a Yomi, ses monstres seulement, selon sa contree : voir `yomi_monsters`) :
//! - les chunks a portee (17 x 17 autour de chaque joueur) ; plafonds par categorie proportionnes a leur nombre :
//!   70 monstres et 10 animaux pour 289 chunks ;
//! - a chaque tick pour les monstres, tous les 400 ticks pour les animaux : dans chaque chunk, un point au hasard
//!   (une hauteur entre le fond et le dessus de la colonne), trois groupes au plus, chacun d'un genre tire selon
//!   son poids (tsuchigumo, oni, samourai squelette, lanterne hantee 100 ; yurei 10 ; dans les plaines et les
//!   neiges, l'oni 95 et le kusare-uma 5, seul, un oni en selle qui tient un hoko de fer ; tanuki 12, sanglier et
//!   grue 10, cerf 8 ; l'okami 5 dans les forets de cerisiers et d'erables, 8 dans les cedres et les neiges, par
//!   meutes de quatre), en marchant au hasard de 0 a 5 blocs par pas ; jamais a moins de 24 blocs d'un joueur,
//!   quatre au plus par chunk ;
//! - un monstre nait dans le noir : le ciel ne doit pas depasser un tirage de 0 a 31, aucune lumiere de bloc,
//!   et la lumiere de l'instant ne pas depasser un tirage de 0 a 7 ; sur un bloc plein (pas la roche-mere) ;
//! - un animal nait sur l'herbe (l'okami aussi sur la neige), a plus de 8 de lumiere ;
//! - dans les villages, des neko errants (voir `compagnons`) ;
//! - les creatures de l'eau naissent a chaque tick, dans l'eau, cinq au plus pour 289 chunks : l'ika (le calmar)
//!   par 1 a 4 dans les eaux de surface (rivieres et mers, pas les marais), a douze blocs au plus sous la surface,
//!   de l'eau dessus et dessous ; la hotaru-ika (le calmar luisant) par 4 a 6, dans les eaux souterraines, 32 blocs
//!   au moins sous la mer, dans le noir complet ; apres le premier d'un groupe, chacun a une chance sur vingt d'etre
//!   un petit ; elles s'en vont comme les monstres, mais restent en paisible ;
//! - les poissons de meme, vingt au plus pour 289 chunks, dans les eaux de surface : dans les eaux froides (neiges et
//!   Alpes) le saba (15, par 3 a 6) et le sake (15, par 1 a 5) ; dans les eaux chaudes (dunes, bambouseraies, terres
//!   volcaniques) le saba (15), le fugu (5, par 1 a 3) et le nettaigyo (25, par 8, d'une meme robe) ; ailleurs le saba (10) et le sake (5) ; aucun dans les
//!   marais ; ils s'en vont des 64 blocs, sauf ceux qu'un seau a relaches ;
//! - un chunk neuf a une chance sur dix de naitre avec un troupeau ;
//! - un monstre a plus de 128 blocs de tout joueur disparait ; au-dela de 32, une fois reste 600 ticks sans
//!   joueur proche, une chance sur 800 par tick ; les animaux restent. En paisible, les monstres s'en vont.
use super::*;
use crate::pays::vivant;
use shared::blocks::*;
use shared::mobs as mk;

/// Les monstres de Yomi, la ou l'on est (les biomes du Nether de Minecraft 26.3 ; dans une piece de forteresse, ceux de
/// la forteresse) : dans les landes de braise, l'okubi (50, par quatre), le gaki (100, par quatre) et le yurei (1, par
/// quatre) ; dans la vallee des ames, le samourai squelette (20, par cinq), l'okubi (50, par quatre) et le yurei (1, par
/// quatre) ; dans le bois de higanbana, le gaki (1, par 2 a 4) ; dans les coulees de basalte, l'okubi (40, seul) ; dans
/// la forteresse, le wanyudo (10, par 2 ou 3), le gaki (5, par quatre) et le samourai squelette
/// (2, par cinq). Les creatures de Yomi qui manquent encore viendront avec elles.
fn yomi_monsters(seed: shared::gen::Seed, p: [i32; 3]) -> Vec<Entry> {
    use shared::gen::Yomi;
    let e = |kind: shared::mobs::Espece, weight: u32, min: u32, max: u32| Entry { kind, weight, min, max };
    if shared::gen::in_fortress(seed, p) {
        return vec![e(mk::BRAISIER, 10, 2, 3), e(mk::GAKI, 5, 4, 4), e(mk::GASHADOKURO, 8, 5, 5), e(mk::SKELETON, 2, 5, 5), e(mk::YOGAN_NUPPE, 3, 4, 4)];
    }
    match shared::gen::yomi_biome(seed, p[0], p[2]) {
        Yomi::Wastes => vec![e(mk::OKUBI, 50, 4, 4), e(mk::GAKI, 100, 4, 4), e(mk::YOGAN_NUPPE, 2, 4, 4), e(mk::SHADE, 1, 4, 4), e(mk::INOSHISHI_BITO, 15, 4, 4)],
        Yomi::Souls => vec![e(mk::SKELETON, 20, 5, 5), e(mk::OKUBI, 50, 4, 4), e(mk::SHADE, 1, 4, 4)],
        Yomi::Crimson => vec![e(mk::YAMA_INOSHISHI, 9, 3, 4), e(mk::INOSHISHI_BITO, 5, 3, 4), e(mk::GAKI, 1, 2, 4)],
        Yomi::Basalt => vec![e(mk::YOGAN_NUPPE, 100, 2, 5), e(mk::OKUBI, 40, 1, 1)],
        // Le bois d'asagi : seuls les yurei y naissent (les yogan-gani viennent avec les animaux).
        Yomi::Warped => vec![e(mk::SHADE, 1, 4, 4)],
    }
}

/// La vallee des ames (MobSpawnCost) : le samourai squelette, l'okubi et le yurei y portent chacun une charge de 0,7 ; un
/// nouveau n'y nait que si sa charge, fois la somme des charges divisees par leur distance, reste sous 0,15.
const SOUL_CHARGE: f64 = 0.7;
const SOUL_BUDGET: f64 = 0.15;

fn soul_charged(kind: shared::mobs::Espece) -> bool {
    matches!(kind, mk::SKELETON | mk::SHADE | mk::OKUBI)
}

/// Les listes des pays (voir `pays::Vivant`).
fn entrees(v: Vec<crate::mobs::amerique::Naissance>) -> Vec<Entry> {
    v.into_iter().map(|(kind, weight, min, max)| Entry { kind, weight, min, max }).collect()
}

/// Un genre dans la liste d'un biome : poids, taille de groupe.
#[derive(Clone, Copy)]
struct Entry {
    kind: shared::mobs::Espece,
    weight: u32,
    min: u32,
    max: u32,
}

const MONSTERS: &[Entry] = &[
    Entry { kind: mk::SPIDER, weight: 100, min: 4, max: 4 },
    // L'oni (95, par quatre) et le tsukimono (5, seul), comme le zombie et le villageois zombie.
    Entry { kind: mk::ZOMBIE, weight: 95, min: 4, max: 4 },
    Entry { kind: mk::TSUKIMONO, weight: 5, min: 1, max: 1 },
    Entry { kind: mk::SKELETON, weight: 100, min: 4, max: 4 },
    Entry { kind: mk::BOMBYX, weight: 100, min: 4, max: 4 },
    Entry { kind: mk::SHADE, weight: 10, min: 1, max: 4 },
    // Le funayurei des eaux profondes (5, seul), comme le drowned des oceans ; il ne nait que dans l'eau.
    Entry { kind: mk::FUNAYUREI, weight: 5, min: 1, max: 1 },
    // Le nuppeppo (100, par quatre), comme le slime : ses propres regles de naissance (voir `mobs::nuppe`).
    Entry { kind: mk::NUPPEPPO, weight: 100, min: 4, max: 4 },
    // Le yamauba (5, seule), comme la sorciere.
    Entry { kind: mk::YAMAUBA, weight: 5, min: 1, max: 1 },
];

const CREATURES: &[Entry] = &[
    Entry { kind: mk::SHEEP, weight: 12, min: 4, max: 4 },
    Entry { kind: mk::PIG, weight: 10, min: 4, max: 4 },
    Entry { kind: mk::CHICKEN, weight: 10, min: 4, max: 4 },
    Entry { kind: mk::COW, weight: 8, min: 4, max: 4 },
];

/// La plage (beach) : l'umigame seule (5, par 2 a 5), sur le sable.
const BEACH: &[Entry] = &[Entry { kind: mk::UMIGAME, weight: 5, min: 2, max: 5 }];

/// Les animaux d'un biome : ceux de partout, et l'okami dans les forets (5, par quatre), les cedres et les neiges
/// (8, par quatre), comme le loup des forets, de la taiga et de la taiga enneigee ; dans les plaines, l'uma (5, par
/// 2 a 6) et la roba (1, par 1 a 3), comme le cheval et l'ane ; dans les Alpes, la kamoshika (5, par 4 a 6), comme
/// le lama des collines venteuses ; dans les dunes, le rakuda (1, seul), comme le chameau du desert. L'usagi, comme
/// le lapin : dans les neiges (10, par 2 a 3, celui des plaines enneigees), les Alpes (4, par 2 a 3, celui des pentes
/// enneigees), les cedres (4, par 2 a 3, celui de la taiga), les dunes (4, par 2 a 3) et la foret de cerisiers (2,
/// par 2 a 6, celui du bosquet de cerisiers). Le yagi, comme la chevre des pics et des pentes : dans les Alpes (5, par
/// 1 a 3).
fn creatures(biome: shared::gen::Biome) -> Vec<Entry> {
    use shared::gen::Biome;
    let mut list = CREATURES.to_vec();
    match biome {
        Biome::Plains => {
            list.push(Entry { kind: mk::UMA, weight: 5, min: 2, max: 6 });
            list.push(Entry { kind: mk::ROBA, weight: 1, min: 1, max: 3 });
        }
        Biome::Mountain => {
            list.push(Entry { kind: mk::KAMOSHIKA, weight: 5, min: 4, max: 6 });
            list.push(Entry { kind: mk::YAGI, weight: 5, min: 1, max: 3 });
        }
        // Le senzankō des terres seches (celui des badlands, 6, par 1 ou 2, a defaut des savanes et des badlands).
        Biome::Desert => {
            list.push(Entry { kind: mk::RAKUDA, weight: 1, min: 1, max: 1 });
            list.push(Entry { kind: mk::SENZANKO, weight: 6, min: 1, max: 2 });
        }
        // Le panda de la jungle de bambous (80 sur 172 de ses animaux : ici 35 sur 75, la meme part), par 1 ou 2.
        // Le mejiro de la jungle de bambous (le perroquet : 40 sur 172, ici 17 sur 75), par 1 ou 2.
        Biome::Bamboo => {
            list.push(Entry { kind: mk::PANDA, weight: 35, min: 1, max: 2 });
            list.push(Entry { kind: mk::MEJIRO, weight: 17, min: 1, max: 2 });
            // Le yamaneko (l'ocelot : 2 sur 172, ici 1 sur 75), par 1 a 3.
            list.push(Entry { kind: mk::YAMANEKO, weight: 1, min: 1, max: 3 });
        }
        // Le higuma des neiges (l'ours blanc des mers gelees, seul de ses animaux : ici 1, rare), par 1 ou 2.
        // Le kitsune blanc des neiges (le renard de la taiga enneigee, 8, par 2 a 4).
        Biome::Snow => {
            list.push(Entry { kind: mk::HIGUMA, weight: 1, min: 1, max: 2 });
            list.push(Entry { kind: mk::KITSUNE, weight: 8, min: 2, max: 4 });
        }
        // Le kitsune roux des cedres (le renard de la taiga, 8, par 2 a 4).
        Biome::Cedar => list.push(Entry { kind: mk::KITSUNE, weight: 8, min: 2, max: 4 }),
        // Le gama des marais (10 sur 50 : la part du marais de Minecraft), par 2 a 5.
        Biome::Swamp => list.push(Entry { kind: mk::GAMA, weight: 10, min: 2, max: 5 }),
        _ => {}
    }
    let rabbits = match biome {
        Biome::Snow => Some((10, 2, 3)),
        Biome::Mountain | Biome::Cedar | Biome::Desert => Some((4, 2, 3)),
        Biome::Forest => Some((2, 2, 6)),
        _ => None,
    };
    if let Some((weight, min, max)) = rabbits {
        list.push(Entry { kind: mk::USAGI, weight, min, max });
    }
    let wolves = match biome {
        Biome::Cedar | Biome::Snow => 8,
        Biome::Forest | Biome::Maple => 5,
        _ => 0,
    };
    if wolves > 0 {
        list.push(Entry { kind: mk::OKAMI, weight: wolves, min: 4, max: 4 });
    }
    list
}

/// Les animaux du biome au centre de ce chunk.
fn creatures_of(seed: shared::gen::Seed, key: (i32, i32)) -> Vec<Entry> {
    let pays = shared::gen::pays_at(seed, key.0 * 16 + 8, key.1 * 16 + 8);
    if pays.fiche().is_some() {
        return vivant(seed.terre).map_or(vec![], |v| entrees((v.betes)(pays)));
    }
    // Generation 2 : les animaux de chaque pays, comme ceux de son biome dans Minecraft.
    if seed.deep() {
        if let Some(list) = pays_creatures(shared::gen::pays_at(seed, key.0 * 16 + 8, key.1 * 16 + 8)) {
            return list;
        }
    }
    creatures(shared::gen::column(seed, key.0 * 16 + 8, key.1 * 16 + 8).1)
}

/// Les animaux d'un pays de la generation 2 (les `MobSpawnSettings` des biomes de Minecraft 26.3) : (genre, poids,
/// groupe) ; les animaux de ferme (`CREATURES`) la ou le biome les a. None : ceux de sa famille (les terres
/// volcaniques, qui sont a nous).
fn pays_creatures(p: shared::gen::Pays) -> Option<Vec<Entry>> {
    use shared::gen::Pays::*;
    let e = |kind: shared::mobs::Espece, weight: u32, min: u32, max: u32| Entry { kind, weight, min, max };
    let farm = |more: &[Entry]| CREATURES.iter().chain(more).copied().collect::<Vec<Entry>>();
    let taiga = [e(mk::OKAMI, 8, 4, 4), e(mk::USAGI, 4, 2, 3), e(mk::KITSUNE, 8, 2, 4)];
    let savanna = [e(mk::UMA, 1, 2, 6), e(mk::ROBA, 1, 1, 1), e(mk::SENZANKO, 10, 2, 3)];
    Some(match p {
        Plains | SunflowerPlains => farm(&[e(mk::UMA, 5, 2, 6), e(mk::ROBA, 1, 1, 3)]),
        SnowyPlains | IceSpikes => vec![e(mk::USAGI, 10, 2, 3), e(mk::HIGUMA, 1, 1, 2)],
        Desert => vec![e(mk::USAGI, 4, 2, 3), e(mk::RAKUDA, 1, 1, 1)],
        Swamp => farm(&[e(mk::GAMA, 10, 2, 5)]),
        MangroveSwamp => vec![e(mk::GAMA, 10, 2, 5)],
        Forest | DappledForest => farm(&[e(mk::OKAMI, 5, 4, 4)]),
        FlowerForest => farm(&[e(mk::USAGI, 4, 2, 3)]),
        BirchForest | OldGrowthBirchForest | DarkForest => farm(&[]),
        PaleGarden => vec![],
        CherryGrove => vec![e(mk::PIG, 1, 1, 2), e(mk::USAGI, 2, 2, 6), e(mk::SHEEP, 2, 2, 4)],
        Taiga | SnowyTaiga | OldGrowthPineTaiga | OldGrowthSpruceTaiga => farm(&taiga),
        Savanna | WindsweptSavanna => farm(&savanna),
        SavannaPlateau => farm(&[savanna[0], savanna[1], savanna[2], e(mk::KAMOSHIKA, 8, 4, 4)]),
        WindsweptHills | WindsweptGravellyHills | WindsweptForest => farm(&[e(mk::KAMOSHIKA, 5, 4, 6)]),
        Jungle => farm(&[e(mk::MEJIRO, 40, 1, 2), e(mk::PANDA, 1, 1, 2), e(mk::YAMANEKO, 2, 1, 3), e(mk::CHICKEN, 10, 4, 4)]),
        SparseJungle => farm(&[e(mk::OKAMI, 8, 2, 4)]),
        BambooJungle => farm(&[e(mk::MEJIRO, 40, 1, 2), e(mk::PANDA, 80, 1, 2), e(mk::YAMANEKO, 2, 1, 3)]),
        Badlands | ErodedBadlands | WoodedBadlands => farm(&[e(mk::SENZANKO, 6, 1, 2)]),
        Meadow => vec![e(mk::ROBA, 1, 1, 2), e(mk::USAGI, 2, 2, 6), e(mk::SHEEP, 2, 2, 4)],
        Grove => vec![e(mk::OKAMI, 1, 1, 1), e(mk::USAGI, 4, 2, 3), e(mk::KITSUNE, 2, 2, 4)],
        SnowySlopes => vec![e(mk::USAGI, 4, 2, 3), e(mk::YAGI, 5, 1, 3)],
        FrozenPeaks | JaggedPeaks => vec![e(mk::YAGI, 5, 1, 3)],
        StonyPeaks | River | FrozenRiver | SnowyBeach | StonyShore => vec![],
        Beach => BEACH.to_vec(),
        MushroomFields => vec![e(mk::KOKE_SHIKA, 8, 4, 8)],
        // G18 : le vide celeste n'a aucune creature.
        Void => vec![],
        // G9 : le higuma sur la glace des mers gelees (frozen_ocean : polar_bear 1, par 1 ou 2).
        FrozenOcean | DeepFrozenOcean => vec![e(mk::HIGUMA, 1, 1, 2)],
        p if p.is_ocean() => vec![],
        _ => return None,
    })
}

/// Le sol ou nait un animal : l'herbe ; pour l'okami, aussi la neige ; pour la kamoshika, aussi la roche et la
/// neige des Alpes (qui n'ont pas d'herbe) ; pour le rakuda, le sable seul ; pour l'usagi, l'herbe, la neige et le
/// sable.
pub(crate) fn animal_ground(kind: shared::mobs::Espece, b: B) -> bool {
    // Les betes sauvages d'Amerique vont du sable a la neige, et sur les roches de leur pays.
    if shared::usa::faune::sauvage(kind) {
        return matches!(b, GRASS | SNOW | SAND | AKASUNA | ARETSUCHI | FUYODO | STONE | GRAVEL | DORO) || shared::usa::mines::roche_mere(b) || b >= shared::registre::PAYS as B && shared::blocks::opaque(b) && !shared::woods::is_log(b) && !shared::woods::is_leaves(b);
    }
    match mk::base(kind) {
        mk::RAKUDA => b == SAND,
        mk::UMIGAME => matches!(b, SAND | AKASUNA | shared::apport::SABLE_CORAIL),
        mk::USAGI => matches!(b, GRASS | SNOW | SAND),
        mk::KAMOSHIKA => matches!(b, GRASS | STONE | SNOW),
        mk::YAGI => matches!(b, GRASS | STONE | SNOW | GRAVEL),
        mk::OKAMI => matches!(b, GRASS | SNOW),
        mk::HIGUMA => matches!(b, GRASS | SNOW | ICE),
        mk::GAMA => matches!(b, GRASS | DORO | DORO_NE),
        // Le koke-shika : le kinshi de l'ile des shiitake.
        mk::KOKE_SHIKA => matches!(b, GRASS | KINSHI),
        // Le senzankō : l'herbe, le sable rouge, la terre grossiere ; et le sable des dunes.
        mk::SENZANKO => matches!(b, GRASS | AKASUNA | ARETSUCHI | SAND),
        // Le kitsune : l'herbe, la terre grossiere, le podzol, la neige.
        mk::KITSUNE => matches!(b, GRASS | ARETSUCHI | FUYODO | SNOW),
        // Le mejiro : l'herbe, les feuilles, le bois.
        mk::MEJIRO => b == GRASS || shared::woods::is_leaves(b) || shared::woods::is_log(b),
        _ => b == GRASS,
    }
}

/// Les komori des grottes (AMBIENT) : par 8 au plus, 15 pour 289 chunks.
const BAT_CAP: usize = 15;
const BAT_GROUP: usize = 8;

/// Plafonds pour 289 chunks (17 x 17), et chunks par joueur.
const MONSTER_CAP: usize = 70;
const CREATURE_CAP: usize = 10;
const MAGIC: usize = 289;
/// Pas plus de quatre naissances par chunk et par passage.
const CLUSTER: usize = 4;
/// Les monstres d'un biome : ceux de partout, et dans les plaines et les neiges le kusare-uma (5, seul) qui prend sa
/// part a l'oni (95), comme le cheval zombie des plaines (commonSpawnWithZombieHorse, snowySpawns).
fn monsters(biome: shared::gen::Biome) -> Vec<Entry> {
    use shared::gen::Biome;
    let mut list = MONSTERS.to_vec();
    if matches!(biome, Biome::Plains | Biome::Snow) {
        for e in list.iter_mut().filter(|e| e.kind == mk::ZOMBIE) {
            e.weight = 95;
        }
        list.push(Entry { kind: mk::KUSARE_UMA, weight: 5, min: 1, max: 1 });
    }
    // Les dunes : le suna-oni (80, par 4) prend presque toute la part de l'oni (19), comme le husk du desert.
    if biome == Biome::Desert {
        for e in list.iter_mut().filter(|e| e.kind == mk::ZOMBIE) {
            e.weight = 19;
        }
        for e in list.iter_mut().filter(|e| e.kind == mk::TSUKIMONO) {
            e.weight = 1;
        }
        list.push(Entry { kind: mk::SUNA_ONI, weight: 80, min: 4, max: 4 });
    }
    // Le samourai squelette partage sa place : avec le yuki-bushi dans les neiges (20 contre 80, comme le stray des
    // plaines enneigees), le doro-bushi dans les marais (70 contre 30, le bogged), le kare-bushi dans les dunes
    // (50 contre 50, le parched) ; tous par quatre.
    let bushi = match biome {
        Biome::Snow => Some((20, mk::YUKI_BUSHI, 80)),
        Biome::Swamp => Some((70, mk::DORO_BUSHI, 30)),
        Biome::Desert => Some((50, mk::KARE_BUSHI, 50)),
        _ => None,
    };
    if let Some((left, kind, weight)) = bushi {
        for e in list.iter_mut().filter(|e| e.kind == mk::SKELETON) {
            e.weight = left;
        }
        list.push(Entry { kind, weight, min: 4, max: 4 });
    }
    list
}

/// Les monstres d'un paysage souterrain (E3), au point de depart d'une naissance, en generation 2 : aucun dans le
/// gouffre de Kurayami (deep_dark) ; dans les grottes d'iō, l'iō-mochi (100, par 2 a 4) devant les autres
/// (sulfur_caves : creeper, squelette et zombie 50, slime 25, enderman 10, sorciere et villageois zombie 5) ; dans
/// les grottes a concretions, le funayurei des nappes (95) a cote de l'oni (dripstone_caves). Ailleurs, ceux de la
/// surface. `ground` : le haut de la colonne.
fn cave_monsters(seed: shared::gen::Seed, p: [i32; 3], ground: i32) -> Option<Vec<Entry>> {
    use shared::gen::Cavern;
    let e = |kind, weight, min, max| Entry { kind, weight, min, max };
    match shared::gen::cavern_at(seed, p[0], p[1], p[2], ground) {
        Cavern::Kurayami => Some(vec![]),
        Cavern::Io => Some(vec![
            e(mk::IO_MOCHI, 100, 2, 4),
            e(mk::BOMBYX, 50, 4, 4),
            e(mk::SKELETON, 50, 4, 4),
            e(mk::ZOMBIE, 50, 4, 4),
            e(mk::NUPPEPPO, 25, 4, 4),
            e(mk::SHADE, 10, 1, 4),
            e(mk::YAMAUBA, 5, 1, 1),
            e(mk::TSUKIMONO, 5, 1, 1),
        ]),
        Cavern::Dripstone => {
            let mut list = MONSTERS.to_vec();
            for x in list.iter_mut().filter(|x| x.kind == mk::FUNAYUREI) {
                x.weight = 95;
            }
            Some(list)
        }
        _ => None,
    }
}

/// G61 : les monstres de chaque pays de Minecraft 26.3 : le kusare-uma des seules plaines (plains, sunflower_plains,
/// snowy_plains, ice_spikes : commonSpawnWithZombieHorse, snowySpawns), le yuki-bushi des seuls champs de neige et de
/// la foret de juhyō (G15), le suna-oni et le kare-bushi du seul desert (les terres battues des badlands ont la liste
/// commune), le doro-bushi et le nuppeppo seul (1, comme le slime des marais) dans les deux marais. Ailleurs, la liste
/// commune : les savanes, les prairies, les rivieres, les plages et les mers n'ont plus de kusare-uma.
fn pays_monsters(p: shared::gen::Pays) -> Vec<Entry> {
    use shared::gen::{Biome, Pays::*};
    let mut list = monsters(match p {
        Plains | SunflowerPlains => Biome::Plains,
        SnowyPlains | IceSpikes => Biome::Snow,
        Desert => Biome::Desert,
        Swamp | MangroveSwamp => Biome::Swamp,
        _ => Biome::Cedar,
    });
    if matches!(p, Swamp | MangroveSwamp) {
        list.push(Entry { kind: mk::NUPPEPPO, weight: 1, min: 1, max: 1 });
    }
    list
}

fn monsters_of(seed: shared::gen::Seed, key: (i32, i32)) -> Vec<Entry> {
    // L'ile des shiitake : aucun monstre (MushroomFields n'en a pas).
    let pays = shared::gen::pays_at(seed, key.0 * 16 + 8, key.1 * 16 + 8);
    if pays.fiche().is_some() {
        return vivant(seed.terre).map_or(vec![], |v| entrees((v.monstres)(pays)));
    }
    if seed.deep() && pays == shared::gen::Pays::MushroomFields {
        return vec![];
    }
    // G18 : le vide celeste non plus.
    if pays == shared::gen::Pays::Void {
        return vec![];
    }
    // G15, G61 : en generation 3, les monstres de chaque pays, et non plus de sa famille.
    let mut list = if seed.mc() { pays_monsters(pays) } else { monsters(shared::gen::column(seed, key.0 * 16 + 8, key.1 * 16 + 8).1) };
    // G15 : dans les mers, le funayurei (95, seul) prend la place de l'oni (les oceans : drowned au poids du zombie).
    if seed.mc() && pays.is_ocean() {
        list.retain(|e| e.kind != mk::FUNAYUREI);
        for e in list.iter_mut().filter(|e| e.kind == mk::ZOMBIE) {
            *e = Entry { kind: mk::FUNAYUREI, weight: 95, min: 1, max: 1 };
        }
    }
    // G9 : les rivieres ont leurs funayurei, au poids 100 (river : drowned 100).
    if matches!(pays, shared::gen::Pays::River | shared::gen::Pays::FrozenRiver) {
        for x in list.iter_mut().filter(|x| x.kind == mk::FUNAYUREI) {
            x.weight = 100;
        }
    }
    list
}

/// Les creatures de l'eau de surface (WATER_CREATURE) et des eaux souterraines (UNDERGROUND_WATER_CREATURE), et
/// leurs plafonds pour 289 chunks.
/// Et l'iruka, comme le dauphin de l'ocean (1, par 1 ou 2), qui partage la place de l'ika.
const WARM_WATER_LIFE: &[Entry] = &[Entry { kind: mk::IKA, weight: 1, min: 1, max: 4 }, Entry { kind: mk::IRUKA, weight: 1, min: 1, max: 2 }, Entry { kind: mk::OMUGAI, weight: 1, min: 1, max: 3 }];
/// Les mers des neiges : l'ika et l'omugai, a parts egales (cold_ocean, frozen_ocean).
const COLD_WATER_LIFE: &[Entry] = &[Entry { kind: mk::IKA, weight: 1, min: 1, max: 4 }, Entry { kind: mk::OMUGAI, weight: 1, min: 1, max: 3 }];
const DEEP_LIFE: &[Entry] = &[Entry { kind: mk::HOTARU_IKA, weight: 10, min: 4, max: 6 }];
const WATER_CAP: usize = 5;
const DEEP_CAP: usize = 5;
/// Les osanshouo (la categorie AXOLOTLS) : leur plafond, et leur groupe de 4 a 6.
const AXOLOTL_CAP: usize = 5;
/// Les poissons (WATER_AMBIENT), et leur plafond.
const FISH_CAP: usize = 20;

/// Les poissons des eaux de surface du chunk : ceux des mers froides, des mers tiedes, ou de la mer et des
/// rivieres (cold_ocean, lukewarm_ocean, ocean et river).
fn fish_of(seed: shared::gen::Seed, key: (i32, i32)) -> Vec<Entry> {
    use shared::gen::Biome;
    let e = |kind, weight, min, max| Entry { kind, weight, min, max };
    // Generation 2 : les poissons de chaque mer (chaudes, tiedes, froides et gelees, rivieres).
    if seed.deep() {
        use shared::gen::Pays::*;
        return match shared::gen::pays_at(seed, key.0 * 16 + 8, key.1 * 16 + 8) {
            Swamp => vec![],
            WarmOcean | MangroveSwamp => vec![e(mk::FUGU, 15, 1, 3), e(mk::NETTAIGYO, 25, 8, 8)],
            LukewarmOcean | DeepLukewarmOcean => vec![e(mk::SABA, 15, 3, 6), e(mk::FUGU, 5, 1, 3), e(mk::NETTAIGYO, 25, 8, 8)],
            ColdOcean | DeepColdOcean => vec![e(mk::SABA, 15, 3, 6), e(mk::SAKE, 15, 1, 5)],
            FrozenOcean | DeepFrozenOcean | FrozenRiver => vec![e(mk::SAKE, 15, 1, 5)],
            River => vec![e(mk::SAKE, 5, 1, 5)],
            _ => vec![e(mk::SABA, 10, 3, 6), e(mk::SAKE, 5, 1, 5)],
        };
    }
    match shared::gen::column(seed, key.0 * 16 + 8, key.1 * 16 + 8).1 {
        Biome::Swamp => vec![],
        Biome::Snow | Biome::Mountain => vec![e(mk::SABA, 15, 3, 6), e(mk::SAKE, 15, 1, 5)],
        Biome::Desert | Biome::Bamboo | Biome::Volcano => vec![e(mk::SABA, 15, 3, 6), e(mk::FUGU, 5, 1, 3), e(mk::NETTAIGYO, 25, 8, 8)],
        _ => vec![e(mk::SABA, 10, 3, 6), e(mk::SAKE, 5, 1, 5)],
    }
}

/// La vie des eaux de surface du chunk : aucune dans les marais (le marais de Minecraft n'a pas de calmars).
fn water_life_of(seed: shared::gen::Seed, key: (i32, i32)) -> &'static [Entry] {
    if seed.deep() {
        use shared::gen::Pays::*;
        return match shared::gen::pays_at(seed, key.0 * 16 + 8, key.1 * 16 + 8) {
            Swamp | MangroveSwamp => &[],
            ColdOcean | DeepColdOcean | FrozenOcean | DeepFrozenOcean | FrozenRiver | River => COLD_WATER_LIFE,
            _ => WARM_WATER_LIFE,
        };
    }
    match shared::gen::column(seed, key.0 * 16 + 8, key.1 * 16 + 8).1 {
        shared::gen::Biome::Swamp => &[],
        // L'iruka ne vient pas dans les mers froides.
        shared::gen::Biome::Snow => COLD_WATER_LIFE,
        _ => WARM_WATER_LIFE,
    }
}

/// Mesures de lumiere par tick au plus (le reste attend le tick suivant).
const LIGHT_BUDGET: usize = 24;

/// Les animaux ne disparaissent pas ; les monstres, si (sauf le Ryujin et la sazae-oni).
pub(crate) fn despawns(kind: shared::mobs::Espece) -> bool {
    // La sazae-oni reste, comme un golem (AbstractGolem.removeWhenFarAway).
    (mk::hostile(kind) && !matches!(kind, mk::WYRM | mk::SAZAE_ONI | mk::OROCHI | mk::KURAONI)) || mk::aquatic(kind) || matches!(kind, mk::KOMORI | mk::IO_MOCHI)
}

/// Categorie de naissance : monstre (le kusare-uma en est un), animal, ou aucune (villageois, chariots, abeilles des
/// ruches...).
fn is_monster(kind: shared::mobs::Espece) -> bool {
    (mk::hostile(kind) && kind != mk::WYRM) || matches!(kind, mk::KUSARE_UMA | mk::MIIRA_RAKUDA) || mk::kusare_omugai(kind)
}

pub(crate) fn is_creature(kind: shared::mobs::Espece) -> bool {
    matches!(kind, mk::COW | mk::PIG | mk::SHEEP | mk::CHICKEN | mk::BEE | mk::OKAMI | mk::NEKO | mk::UMA | mk::ROBA | mk::RABA | mk::KAMOSHIKA | mk::RAKUDA | mk::HONE_UMA | mk::USAGI | mk::YAGI | mk::UMIGAME | mk::PANDA | mk::HIGUMA | mk::GAMA | mk::KOKE_SHIKA | mk::BAKU | mk::SENZANKO | mk::KITSUNE | mk::MEJIRO | mk::YAMANEKO | mk::KESARAN | mk::YOGAN_GANI)
}

impl Server {
    /// Un tick de naissances naturelles (monde d'en haut).
    pub(crate) fn natural_spawn(&mut self) {
        // La vraie Terre a ses regles : les betes de chaque region, et aucun monstre (voir `naissance_terre`).
        if shared::terre::globe(self.dim) {
            return self.naissances_de_la_terre();
        }
        if !self.spawning || shared::terre::vide(self.dim) || !self.game.on(shared::gamerules::SPAWN_MOBS) {
            return;
        }
        // Les chunks neufs : un troupeau une fois sur dix.
        for key in std::mem::take(&mut self.world.new_chunks) {
            if self.rng.d() < 0.1 {
                self.herd_for_chunk(key);
            }
        }
        if self.dim == shared::terre::JAPON {
            self.cat_spawner();
            self.makura_spawner();
        }
        if let Some(v) = vivant(self.dim) {
            (v.suivi)(self);
        }
        let players: Vec<Vec3> = self.clients.values().filter(|c| c.ready && !c.dead && c.dim == self.dim && c.mode != shared::rules::SPECTATOR).map(|c| Vec3::from(c.pos)).collect();
        if players.is_empty() {
            return;
        }
        let mut at: Vec<(i32, i32)> = players.iter().map(|p| (p.x.floor() as i32 >> 4, p.z.floor() as i32 >> 4)).collect();
        at.sort_unstable();
        at.dedup();
        if self.spawn_area.0 != at || self.spawn_area.1 != self.world.chunks.len() {
            let mut list: Vec<(i32, i32)> = Vec::new();
            let mut seen = HashSet::new();
            for &(cx, cz) in &at {
                for dz in -8..=8 {
                    for dx in -8..=8 {
                        let k = (cx + dx, cz + dz);
                        if self.world.chunks.contains_key(&k) && seen.insert(k) {
                            list.push(k);
                        }
                    }
                }
            }
            self.spawn_area = (at, self.world.chunks.len(), list);
        }
        let mut chunks = self.spawn_area.2.clone();
        let seen: HashSet<(i32, i32)> = chunks.iter().copied().collect();
        let n = chunks.len();
        // Les monstres sortent plus nombreux la nuit d'Halloween (voir `fetes`).
        let monster_cap = MONSTER_CAP * n / MAGIC * if self.halloween() { 3 } else { 2 } / 2;
        let creature_cap = CREATURE_CAP * n / MAGIC;
        // Seules comptent les creatures des chunks ou l'on fait naitre (autour des joueurs), comme dans Minecraft :
        // un troupeau laisse a l'autre bout du monde n'empeche plus les naissances ici.
        let near: Vec<&crate::mobs::Mob> = self.mobs.iter().filter(|m| seen.contains(&(m.pos.x.floor() as i32 >> 4, m.pos.z.floor() as i32 >> 4))).collect();
        let mut monsters = near.iter().filter(|m| is_monster(m.kind)).count();
        let mut creatures = near.iter().filter(|m| is_creature(m.kind)).count();
        let mut swimmers = near.iter().filter(|m| matches!(m.kind, mk::IKA | mk::IRUKA) || (m.kind == mk::OMUGAI && !m.pet.kept)).count();
        let mut deep = near.iter().filter(|m| m.kind == mk::HOTARU_IKA).count();
        let mut axolotls = near.iter().filter(|m| m.kind == mk::OSANSHOUO && !m.pet.kept).count();
        let axolotl_cap = AXOLOTL_CAP * n / MAGIC;
        let (water_cap, deep_cap) = (WATER_CAP * n / MAGIC, DEEP_CAP * n / MAGIC);
        let mut fish = near.iter().filter(|m| mk::is_fish(m.kind) && m.kind != mk::OTAMA && !m.pet.kept).count();
        let fish_cap = FISH_CAP * n / MAGIC;
        let mut bats = near.iter().filter(|m| m.kind == mk::KOMORI).count();
        drop(near);
        let bat_cap = BAT_CAP * n / MAGIC;
        let hostile_on = self.game.on(shared::gamerules::SPAWN_MONSTERS) && self.rules.difficulty != shared::rules::PEACEFUL;
        let friendly = self.tick % 400 == 0;
        // Les chunks dans un ordre tire au hasard.
        for i in (1..chunks.len()).rev() {
            let j = self.rng.range(0, i as i32 + 1) as usize;
            chunks.swap(i, j);
        }
        let mut budget = LIGHT_BUDGET;
        // Yomi : ses monstres (voir `yomi_monsters`), et les yōgan-gani avec les animaux (voir `mobs::yogangani`).
        if self.dim == shared::terre::YOMI {
            for key in chunks {
                if hostile_on && monsters < monster_cap {
                    monsters += self.spawn_in_chunk(key, &[], true, &players, &mut budget);
                }
                if friendly && creatures < creature_cap {
                    creatures += self.spawn_striders(key, &players, &mut budget);
                }
            }
            return;
        }
        // Un pays a ses betes et ses creatures a lui (voir `pays`).
        if shared::terre::sol(self.dim).is_some() {
            for key in chunks {
                if hostile_on && monsters < monster_cap {
                    let list = monsters_of(self.world.graine(), key);
                    monsters += self.spawn_in_chunk(key, &list, true, &players, &mut budget);
                }
                if friendly && creatures < creature_cap {
                    let list = self.betes_du_chunk(key);
                    creatures += self.spawn_in_chunk(key, &list, false, &players, &mut budget);
                }
                // Ses eaux, puis ses airs.
                let pays = shared::gen::pays_at(self.world.graine(), key.0 * 16 + 8, key.1 * 16 + 8);
                if let Some(v) = vivant(self.dim).filter(|_| swimmers < water_cap || fish < fish_cap) {
                    let (nageuses, poissons) = (v.eaux)(pays);
                    if swimmers < water_cap {
                        swimmers += self.spawn_in_water(key, &entrees(nageuses), &players, &mut budget);
                    }
                    if fish < fish_cap {
                        fish += self.spawn_in_water(key, &entrees(poissons), &players, &mut budget);
                    }
                }
                if bats < bat_cap && self.rng.range(0, 40) == 0 {
                    bats += self.spawn_volantes(key, pays, &players);
                }
            }
            return;
        }
        for key in chunks {
            if hostile_on && monsters < monster_cap {
                let list = monsters_of(self.world.graine(), key);
                monsters += self.spawn_in_chunk(key, &list, true, &players, &mut budget);
            }
            if friendly && creatures < creature_cap {
                let list = creatures_of(self.world.graine(), key);
                creatures += self.spawn_in_chunk(key, &list, false, &players, &mut budget);
            }
            if swimmers < water_cap {
                let list = water_life_of(self.world.graine(), key);
                swimmers += self.spawn_in_water(key, list, &players, &mut budget);
            }
            if fish < fish_cap {
                let list = fish_of(self.world.graine(), key);
                fish += self.spawn_in_water(key, &list, &players, &mut budget);
            }
            if deep < deep_cap {
                deep += self.spawn_in_water(key, DEEP_LIFE, &players, &mut budget);
            }
            if axolotls < axolotl_cap {
                axolotls += self.spawn_axolotls(key, &players, &mut budget);
            }
            if bats < bat_cap {
                bats += self.spawn_bats(key, &players, &mut budget);
            }
        }
    }

    /// Celles qui volent sous le ciel d'un pays : les lucioles la nuit, les papillons et les oiseaux le jour.
    fn spawn_volantes(&mut self, key: (i32, i32), pays: shared::gen::Pays, players: &[Vec3]) -> usize {
        if self.weather.rain {
            return 0;
        }
        let list = vivant(self.dim).map_or(vec![], |v| (v.volantes)(pays, self.is_day()));
        let mut born = 0;
        for (espece, part, groupe, haut) in list {
            if !self.rng.chance(part) {
                continue;
            }
            let (x, z) = (key.0 * 16 + self.rng.range(0, 16), key.1 * 16 + self.rng.range(0, 16));
            let Some(sol) = self.world.column_find(x, z, |b, _| b != AIR) else { continue };
            let n = 1 + self.rng.range(0, groupe);
            for _ in 0..n {
                let pos = Vec3::new(x as f64 + 0.5 + self.rng.d() * 8.0 - 4.0, sol as f64 + 1.0 + haut * (0.6 + self.rng.d() * 0.6), z as f64 + 0.5 + self.rng.d() * 8.0 - 4.0);
                let pres = players.iter().map(|p| p.distance(pos)).fold(f64::MAX, f64::min);
                if !(12.0..96.0).contains(&pres) || !self.fits(espece, pos) {
                    continue;
                }
                self.spawn_mob(espece, pos, 0.0, mk::max_hp(espece));
                born += 1;
            }
        }
        born
    }

    /// Des komori dans le noir d'une grotte du chunk : par 8 au plus, a plus de 24 blocs des joueurs.
    fn spawn_bats(&mut self, key: (i32, i32), players: &[Vec3], budget: &mut usize) -> usize {
        let x = key.0 * 16 + self.rng.range(0, 16);
        let z = key.1 * 16 + self.rng.range(0, 16);
        let Some(top) = self.world.column_find(x, z, |b, _| b != AIR) else { return 0 };
        let y = self.rng.range(1, top + 1);
        let mut born = 0;
        let (mut px, mut pz) = (x, z);
        for _ in 0..BAT_GROUP {
            px += self.rng.range(0, 6) - self.rng.range(0, 6);
            pz += self.rng.range(0, 6) - self.rng.range(0, 6);
            let pos = Vec3::new(px as f64 + 0.5, y as f64, pz as f64 + 0.5);
            let near = players.iter().map(|p| p.distance(pos)).fold(f64::MAX, f64::min);
            if near <= 24.0 || near > 128.0 || *budget == 0 {
                continue;
            }
            *budget -= 1;
            if !self.bat_spot([px, y, pz]) {
                continue;
            }
            self.spawn_mob(mk::KOMORI, pos, 0.0, mk::max_hp(mk::KOMORI));
            born += 1;
        }
        born
    }

    /// Des osanshouo dans l'eau d'une grotte moussue du chunk, au-dessus de l'argile (a moins de 5 blocs dessous),
    /// a l'abri du ciel, par 4 a 6, a plus de 24 blocs des joueurs (Axolotl.checkAxolotlSpawnRules).
    fn spawn_axolotls(&mut self, key: (i32, i32), players: &[Vec3], budget: &mut usize) -> usize {
        let x = key.0 * 16 + self.rng.range(0, 16);
        let z = key.1 * 16 + self.rng.range(0, 16);
        let seed = self.world.graine();
        if !seed.deep() && shared::gen::cavern(seed, x, z) != shared::gen::Cavern::Mossy {
            return 0;
        }
        let Some(top) = self.world.column_find(x, z, |b, _| b != AIR) else { return 0 };
        let y = self.rng.range(1, top + 1);
        if seed.deep() && shared::gen::cavern_at(seed, x, y, z, top) != shared::gen::Cavern::Mossy {
            return 0;
        }
        let group = self.rng.range(4, 7);
        let mut born = 0;
        let (mut px, mut pz) = (x, z);
        for _ in 0..group {
            px += self.rng.range(0, 6) - self.rng.range(0, 6);
            pz += self.rng.range(0, 6) - self.rng.range(0, 6);
            let pos = Vec3::new(px as f64 + 0.5, y as f64 + 0.1, pz as f64 + 0.5);
            let near = players.iter().map(|p| p.distance(pos)).fold(f64::MAX, f64::min);
            if near <= 24.0 || near > 128.0 || *budget == 0 {
                continue;
            }
            *budget -= 1;
            if !self.axolotl_spot([px, y, pz]) {
                continue;
            }
            let id = self.next_drop;
            self.spawn_mob(mk::OSANSHOUO, pos, 0.0, mk::max_hp(mk::OSANSHOUO));
            born += self.mobs.iter().any(|m| m.id == id) as usize;
        }
        born
    }

    /// Une case d'eau a l'abri du ciel, de l'argile a moins de 5 blocs dessous.
    pub(crate) fn axolotl_spot(&mut self, p: [i32; 3]) -> bool {
        if !self.world.get(p).is_some_and(|(b, _)| b == WATER) {
            return false;
        }
        if !(1..5).any(|d| self.world.get([p[0], p[1] - d, p[2]]).is_some_and(|(b, _)| b == shared::blocks::NENDO)) {
            return false;
        }
        self.light_levels(p, true, 0).0 < 15
    }

    /// Un genre tire au sort selon les poids.
    fn pick(&mut self, list: &[Entry]) -> usize {
        let total: u32 = list.iter().map(|e| e.weight).sum();
        let mut roll = self.rng.range(0, total as i32) as u32;
        for (i, e) in list.iter().enumerate() {
            if roll < e.weight {
                return i;
            }
            roll -= e.weight;
        }
        0
    }

    /// Les essais de naissance d'un chunk pour une categorie. Renvoie le nombre de nes.
    fn spawn_in_chunk(&mut self, key: (i32, i32), list: &[Entry], monster: bool, players: &[Vec3], budget: &mut usize) -> usize {
        let x = key.0 * 16 + self.rng.range(0, 16);
        let z = key.1 * 16 + self.rng.range(0, 16);
        let Some(top) = self.world.column_find(x, z, |b, _| b != AIR) else { return 0 };
        let y = self.rng.range(1, top + 2);
        if self.world.get([x, y, z]).is_none_or(|(b, _)| opaque(b)) {
            return 0;
        }
        // A Yomi, la liste est celle du point de depart : sa contree, ou la forteresse.
        let yomi = if self.dim == shared::terre::YOMI { yomi_monsters(self.world.graine(), [x, y, z]) } else { Vec::new() };
        let list = if self.dim == shared::terre::YOMI { &yomi[..] } else { list };
        // Sous terre, en generation 2 : la liste du paysage souterrain du point de depart.
        let seed = self.world.graine();
        let cave = (self.dim == shared::terre::JAPON && monster && seed.deep()).then(|| cave_monsters(seed, [x, y, z], top)).flatten();
        let list = cave.as_deref().unwrap_or(list);
        // Sous terre, ailleurs : ceux du fond de ce pays.
        let fond = vivant(self.dim).filter(|_| monster && y < top - 8).map(|v| entrees((v.fond)()));
        let list = fond.as_deref().unwrap_or(list);
        // Dans la cabane de la yamauba, seule la yamauba nait (spawn_overrides de la cabane de la sorciere).
        let witch = [Entry { kind: mk::YAMAUBA, weight: 1, min: 1, max: 1 }];
        let list = if self.dim == shared::terre::JAPON && monster && shared::structures::in_hut(seed, x, y, z) { &witch[..] } else { list };
        // Dans la boite d'une yagura des ronin, seul le nobushi nait, seul a la fois (spawn_overrides de l'avant-poste).
        let bandit = [Entry { kind: mk::NOBUSHI, weight: 1, min: 1, max: 1 }];
        let outpost = self.dim == shared::terre::JAPON && monster && shared::structures::in_outpost(seed, x, y, z);
        let list = if outpost { &bandit[..] } else { list };
        // Dans la boite d'un Ryūgū-jō, seul le shachihoko nait, par deux a quatre, dans l'eau (spawn_overrides du
        // monument).
        let guard = [Entry { kind: mk::SHACHIHOKO, weight: 1, min: 2, max: 4 }];
        let monument = self.dim == shared::terre::JAPON && monster && shared::structures::in_monument(seed, x, y, z);
        let list = if monument { &guard[..] } else { list };
        // Sous la voute d'une Cite de Kurayami, rien ne nait (le gouffre).
        let list = if self.dim == shared::terre::JAPON && monster && shared::structures::in_city(seed, x, y, z) { &[][..] } else { list };
        if list.is_empty() {
            return 0;
        }
        let mut born = 0;
        for _ in 0..3 {
            let (mut px, mut pz) = (x, z);
            let mut entry: Option<usize> = None;
            let mut list = list;
            // Une harde d'uma ou de kamoshika partage sa robe.
            let mut robe = None;
            // Le second higuma d'un groupe est un ourson.
            let mut cub = false;
            // Un seul miira-rakuda par groupe de suna-oni.
            let mut camel = false;
            let mut size = (self.rng.d() * 4.0).ceil().max(1.0) as u32;
            let mut tries = 0;
            while tries < size {
                tries += 1;
                px += self.rng.range(0, 6) - self.rng.range(0, 6);
                pz += self.rng.range(0, 6) - self.rng.range(0, 6);
                let pos = Vec3::new(px as f64 + 0.5, y as f64, pz as f64 + 0.5);
                let near = players.iter().map(|p| p.distance(pos)).fold(f64::MAX, f64::min);
                if near <= 24.0 || (monster && near > 128.0) {
                    continue;
                }
                // Le genre se tire au premier point assez loin ; la taille du groupe vient avec lui.
                let neuve = entry.is_none();
                let e = match entry {
                    Some(e) => e,
                    None => {
                        // Le sable au bord de la mer est une plage : les umigame y naissent.
                        if !monster && self.beach([px, y - 1, pz]) {
                            list = BEACH;
                        }
                        let e = self.pick(list);
                        size = list[e].min + self.rng.range(0, (list[e].max - list[e].min + 1) as i32) as u32;
                        entry = Some(e);
                        e
                    }
                };
                let kind = list[e].kind;
                // La chasse a pu vider la region (voir `gibier`).
                if !monster && neuve && !self.gibier_nait(kind, pos.x, pos.z) {
                    break;
                }
                if outpost && !shared::structures::in_outpost(seed, px, y, pz) {
                    continue;
                }
                // Le shachihoko du Ryūgū-jō : dans l'eau sur de l'eau, une fois sur vingt sous le ciel
                // (Guardian.checkGuardianSpawnRules).
                if monument {
                    if *budget == 0 || !shared::structures::in_monument(seed, px, y, pz) || !self.shachi_spawn_rule([px, y, pz]) {
                        continue;
                    }
                    *budget -= 1;
                    let id = self.next_drop;
                    self.spawn_mob(kind, pos, 0.0, mk::max_hp(kind));
                    self.monster_finalize(id);
                    born += 1;
                    if born >= CLUSTER {
                        return born;
                    }
                    continue;
                }
                // Le funayurei nait dans l'eau profonde et noire, une fois sur quarante (voir `mobs::funayurei`).
                if kind == mk::FUNAYUREI {
                    if *budget == 0 || !self.funa_spawn_rule([px, y, pz]) {
                        continue;
                    }
                    *budget -= 1;
                    let id = self.next_drop;
                    self.spawn_mob(kind, pos, 0.0, mk::max_hp(kind));
                    self.monster_finalize(id);
                    // Arme d'un yari, il monte parfois un kusare-omugai (voir `mobs::omugai`).
                    self.funa_jockey(id);
                    born += 1;
                    if born >= CLUSTER {
                        return born;
                    }
                    continue;
                }
                if !self.place_de_naitre(kind, pos) {
                    continue;
                }
                let floor = [px, y - 1, pz];
                let Some((fb, fm)) = self.world.get(floor) else { continue };
                if self.world.get([px, y, pz]).is_some_and(|(b, _)| shared::liquide::liquide(b)) {
                    continue;
                }
                let ok = if monster {
                    let ground = blocks::solid(fb, fm) && shape(fb) == Shape::Cube && fb != BEDROCK && !blocks::foliage(fb) && !shared::dyes::is_glass(fb);
                    // Le suna-oni ne nait qu'a ciel ouvert (Husk.checkHuskSpawnRules : canSeeSky).
                    // Le yuki-bushi et le kare-bushi aussi (Stray, Parched : canSeeSky).
                    let sky = !matches!(kind, mk::SUNA_ONI | mk::YUKI_BUSHI | mk::KARE_BUSHI) || self.top_solid(px, pz).is_none_or(|top| top < y);
                    if !ground || !sky {
                        false
                    } else if self.dim == shared::terre::YOMI {
                        self.yomi_rule(kind, [px, y, pz], budget)
                    } else if *budget == 0 {
                        false
                    } else {
                        *budget -= 1;
                        // Le nuppeppo ne demande pas le noir : les marais au clair de lune, ou les chunks a nuppeppo.
                        // Le nobushi de la yagura : 8 au plus de lumiere des blocs, le ciel n'y fait rien
                        // (PatrollingMonster.checkPatrollingMonsterSpawnRules).
                        if outpost {
                            self.light_levels([px, y, pz], false, 0).1 <= 8
                        } else if kind == mk::NUPPEPPO {
                            let swamp = shared::gen::column(self.world.graine(), px, pz).1 == shared::gen::Biome::Swamp;
                            self.nuppe_spawn_rule([px, y, pz], swamp)
                        } else {
                            self.dark_enough([px, y, pz])
                        }
                    }
                } else if !animal_ground(kind, fb) {
                    false
                } else if *budget == 0 {
                    false
                } else {
                    *budget -= 1;
                    self.bright([px, y, pz], 9)
                };
                if !ok {
                    continue;
                }
                let id = self.next_drop;
                // Une umigame, un panda sur vingt nait petit.
                let age = if matches!(kind, mk::UMIGAME | mk::PANDA) && self.rng.range(0, 20) == 0 { -mk::BABY_TIME } else { 0.0 };
                let age = if kind == mk::HIGUMA && std::mem::replace(&mut cub, true) { -mk::BABY_TIME } else { age };
                self.spawn_mob(kind, pos, age, mk::max_hp(kind));
                self.herd_robe(id, &mut robe);
                // L'oni et le samourai squelette naissent parfois armes et vetus (voir `mobs::oni`).
                self.monster_finalize(id);
                if kind == mk::KUSARE_UMA {
                    self.zombie_jockey(id);
                }
                // Le suna-oni monte parfois un miira-rakuda (voir `mobs::miira`).
                if kind == mk::SUNA_ONI && !camel && self.rng.d() < crate::mobs::miira::JOCKEY_CHANCE {
                    camel = self.camel_husk_jockey(id);
                }
                born += 1;
                if born >= CLUSTER {
                    return born;
                }
            }
        }
        born
    }

    /// Les regles de naissance de Yomi : la charge de la vallee des ames ; le gaki, le wanyudo et l'okubi (une fois
    /// sur vingt) naissent a toute lumiere (ZombifiedPiglin.checkZombifiedPiglinSpawnRules, Monster.checkAnyLightMonsterSpawnRules) ; les autres
    /// dans le noir de Yomi, 7 au plus de lumiere des blocs (le Nether n'a pas de ciel).
    fn yomi_rule(&mut self, kind: shared::mobs::Espece, p: [i32; 3], budget: &mut usize) -> bool {
        let pos = Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5);
        if !self.soul_room(kind, pos) {
            return false;
        }
        if matches!(kind, mk::GAKI | mk::BRAISIER | mk::YOGAN_NUPPE | mk::YAMA_INOSHISHI | mk::INOSHISHI_BITO) {
            return true;
        }
        // L'okubi, une fois sur vingt (Ghast.checkGhastSpawnRules).
        if kind == mk::OKUBI {
            return self.rng.range(0, 20) == 0;
        }
        if *budget == 0 {
            return false;
        }
        *budget -= 1;
        self.light_levels(p, false, 0).1 <= 7
    }

    /// La charge de la vallee des ames : vrai si `kind` peut naitre en `pos` (voir `SOUL_CHARGE`).
    pub(crate) fn soul_room(&self, kind: shared::mobs::Espece, pos: Vec3) -> bool {
        let seed = self.world.graine();
        let souls = |p: Vec3| shared::gen::yomi_biome(seed, p.x.floor() as i32, p.z.floor() as i32) == shared::gen::Yomi::Souls;
        if self.dim != shared::terre::YOMI || !soul_charged(kind) || !souls(pos) {
            return true;
        }
        let at = |p: Vec3| Vec3::new(p.x.floor(), p.y.floor(), p.z.floor());
        let mut sum = 0.0;
        for m in self.mobs.iter().filter(|m| m.hp > 0.0 && soul_charged(m.kind) && souls(m.pos)) {
            let d = at(m.pos).distance(at(pos));
            if d == 0.0 {
                return false;
            }
            sum += SOUL_CHARGE / d;
        }
        sum * SOUL_CHARGE <= SOUL_BUDGET
    }

    /// Une plage : du sable a trois blocs au plus au-dessus de la mer, la mer a huit blocs.
    fn beach(&self, floor: [i32; 3]) -> bool {
        let sea = self.world.graine().sea();
        if self.dim != shared::terre::JAPON || floor[1] > sea + 2 || floor[1] < sea - 1 || self.world.get(floor).is_none_or(|(b, _)| !matches!(b, SAND | AKASUNA)) {
            return false;
        }
        [(8, 0), (-8, 0), (0, 8), (0, -8), (4, 0), (-4, 0), (0, 4), (0, -4), (6, 6), (-6, 6), (6, -6), (-6, -6)].iter().any(|&(dx, dz)| self.world.get([floor[0] + dx, sea, floor[2] + dz]).is_some_and(|(b, _)| b == WATER))
    }

    /// Les essais de naissance d'un chunk pour une categorie de l'eau (SpawnPlacementTypes.IN_WATER : de l'eau, et
    /// dessus rien de plein). Renvoie le nombre de nes.
    fn spawn_in_water(&mut self, key: (i32, i32), list: &[Entry], players: &[Vec3], budget: &mut usize) -> usize {
        if list.is_empty() {
            return 0;
        }
        let x = key.0 * 16 + self.rng.range(0, 16);
        let z = key.1 * 16 + self.rng.range(0, 16);
        let Some(top) = self.world.column_find(x, z, |b, _| b != AIR) else { return 0 };
        let y = self.rng.range(1, top + 2);
        if self.world.get([x, y, z]).is_none_or(|(b, _)| b != WATER) {
            return 0;
        }
        let mut born = 0;
        for _ in 0..3 {
            let (mut px, mut pz) = (x, z);
            let mut entry: Option<usize> = None;
            let mut size = (self.rng.d() * 4.0).ceil().max(1.0) as u32;
            let mut tries = 0;
            // Le premier du groupe est un adulte ; les suivants, une fois sur vingt, des petits (AgeableMobGroupData).
            let mut first = true;
            // Un banc de nettaigyo partage sa robe (TropicalFishGroupData).
            let mut robe: Option<u16> = None;
            while tries < size {
                tries += 1;
                px += self.rng.range(0, 6) - self.rng.range(0, 6);
                pz += self.rng.range(0, 6) - self.rng.range(0, 6);
                let pos = Vec3::new(px as f64 + 0.5, y as f64, pz as f64 + 0.5);
                let near = players.iter().map(|p| p.distance(pos)).fold(f64::MAX, f64::min);
                // Un poisson ne nait pas la ou il s'en irait aussitot (64 blocs).
                let gone = if list.iter().any(|e| mk::is_fish(e.kind)) { 64.0 } else { 128.0 };
                if near <= 24.0 || near > gone {
                    continue;
                }
                let e = match entry {
                    Some(e) => e,
                    None => {
                        let e = self.pick(list);
                        size = list[e].min + self.rng.range(0, (list[e].max - list[e].min + 1) as i32) as u32;
                        entry = Some(e);
                        e
                    }
                };
                let kind = list[e].kind;
                if !self.water_fits(kind, [px, y, pz], pos) || !self.water_rule(kind, [px, y, pz], budget) {
                    continue;
                }
                // Un iruka sur dix nait petit.
                let age = if kind == mk::IRUKA { if self.rng.d() < 0.1 { -mk::BABY_TIME } else { 0.0 } } else if !first && !mk::is_fish(kind) && self.rng.d() < 0.05 { -mk::BABY_TIME } else { 0.0 };
                first = false;
                let id = self.next_drop;
                self.spawn_mob(kind, pos, age, mk::max_hp(kind));
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id && m.kind == mk::NETTAIGYO) {
                    m.swim.robe = *robe.get_or_insert(m.swim.robe);
                }
                born += 1;
                if born >= CLUSTER {
                    return born;
                }
            }
        }
        born
    }

    /// De l'eau ou nager, rien de plein dessus, et la place pour le corps.
    fn water_fits(&self, kind: shared::mobs::Espece, p: [i32; 3], pos: Vec3) -> bool {
        let (hw, h) = mk::size(kind);
        self.world.get(p).is_some_and(|(b, _)| b == WATER)
            && self.world.get([p[0], p[1] + 1, p[2]]).is_some_and(|(b, _)| !opaque(b))
            && !shared::physics::d::overlaps(&self.world, pos, hw, h)
    }

    /// La regle de naissance d'une creature de l'eau : l'ika entre douze blocs sous la surface et la surface, de
    /// l'eau dessous et dessus (WaterAnimal.checkSurfaceWaterAnimalSpawnRules : la mer de Minecraft monte a 62, son
    /// niveau est 63) ; la hotaru-ika 32 blocs au moins sous la mer, ou ne vient aucune lumiere
    /// (GlowSquid.checkGlowSquidSpawnRules).
    fn water_rule(&mut self, kind: shared::mobs::Espece, p: [i32; 3], budget: &mut usize) -> bool {
        let sea = self.world.graine().sea();
        let wet = |q: [i32; 3]| self.world.get(q).is_some_and(|(b, _)| b == WATER);
        match kind {
            // Les betes d'un pays : dans n'importe quelle eau a leur taille ; la baleine veut la pleine mer.
            shared::usa::betes::BALEINE => (-9..=9).step_by(3).all(|d| (0..9).all(|k| wet([p[0] + d, sea - 1 - k, p[2]]) && wet([p[0], sea - 1 - k, p[2] + d]))),
            k if shared::usa::faune::propre(k) => p[1] > sea - 24,
            // L'omugai, entre 5 et 25 blocs sous la surface (de 38 a 58 dans Minecraft).
            mk::OMUGAI => (sea - 25..=sea - 5).contains(&p[1]) && wet([p[0], p[1] - 1, p[2]]) && wet([p[0], p[1] + 1, p[2]]),
            k if k == mk::IKA || k == mk::IRUKA || mk::is_fish(k) => (sea - 12..=sea - 1).contains(&p[1]) && wet([p[0], p[1] - 1, p[2]]) && wet([p[0], p[1] + 1, p[2]]),
            mk::HOTARU_IKA => {
                if p[1] > sea - 32 || *budget == 0 {
                    return false;
                }
                *budget -= 1;
                !self.bright(p, 1)
            }
            _ => false,
        }
    }

    /// Monster.isDarkEnoughToSpawn : le ciel au plus un tirage de 0 a 31, aucune lumiere de bloc, et la lumiere de
    /// l'instant (le ciel assombri, 10 crans sous l'orage) au plus un tirage de 0 a 7.
    pub(crate) fn dark_enough(&mut self, p: [i32; 3]) -> bool {
        let roll_sky = self.rng.range(0, 32) as u8;
        let roll = self.rng.range(0, 8) as u8;
        let (sky, block) = self.light_levels(p, true, 0);
        if sky > roll_sky || block > 0 {
            return false;
        }
        let darken = if self.weather.rain && self.weather.thunder { 10 } else { self.sky_darken() };
        sky.saturating_sub(darken).max(block) <= roll
    }

    /// La place de naitre : une case vide, ou, aux USA, les herbes qu'on traverse. La prairie en est couverte : sans elles,
    /// presque rien n'y naitrait.
    fn place_de_naitre(&self, kind: shared::mobs::Espece, pos: Vec3) -> bool {
        if shared::terre::sol(self.dim).is_none() {
            return self.fits(kind, pos);
        }
        let (hw, h) = mk::size(kind);
        let herbe = |b: B, m: u8| b == AIR || shape(b) == Shape::Cross && !blocks::solid(b, m);
        self.world.get([pos.x.floor() as i32, pos.y.floor() as i32, pos.z.floor() as i32]).is_some_and(|(b, m)| herbe(b, m)) && !shared::physics::d::overlaps(&self.world, pos, hw, h)
    }

    /// Les animaux d'un chunk : sans ceux qu'on y a trop chasses.
    fn betes_du_chunk(&self, key: (i32, i32)) -> Vec<Entry> {
        let mut list = creatures_of(self.world.graine(), key);
        if let Some(v) = vivant(self.dim) {
            let ici = Vec3::new(key.0 as f64 * 16.0 + 8.0, 0.0, key.1 as f64 * 16.0 + 8.0);
            list.retain(|e| !(v.partie)(self, e.kind, ici));
        }
        list
    }

    /// Un troupeau a la naissance d'un chunk : un genre tire au sort, quatre betes sur l'herbe a ciel ouvert.
    fn herd_for_chunk(&mut self, key: (i32, i32)) {
        let list = self.betes_du_chunk(key);
        if list.is_empty() {
            return;
        }
        let e = self.pick(&list);
        let kind = list[e].kind;
        let (x0, z0) = (key.0 * 16 + self.rng.range(0, 16), key.1 * 16 + self.rng.range(0, 16));
        let mut robe = None;
        let (lo, hi) = (list[e].min, list[e].max);
        let n = if lo == hi { hi } else { lo + self.rng.range(0, (hi - lo + 1) as i32) as u32 };
        for _ in 0..n {
            let x = (x0 + self.rng.range(0, 5) - self.rng.range(0, 5)).clamp(key.0 * 16, key.0 * 16 + 15);
            let z = (z0 + self.rng.range(0, 5) - self.rng.range(0, 5)).clamp(key.1 * 16, key.1 * 16 + 15);
            let Some(top) = self.top_solid(x, z) else { continue };
            if self.world.get([x, top, z]).is_none_or(|(b, _)| !animal_ground(kind, b)) {
                continue;
            }
            let pos = Vec3::new(x as f64 + 0.5, top as f64 + 1.0, z as f64 + 0.5);
            if self.place_de_naitre(kind, pos) {
                let id = self.next_drop;
                self.spawn_mob(kind, pos, 0.0, mk::max_hp(kind));
                self.herd_robe(id, &mut robe);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    /// E2c : en generation 2, les naissances suivent le pays : l'ile des shiitake sans monstres et avec ses koke-shika,
    /// le canyon de Shigaraki avec ses senzankō, les mers sans animaux de terre, les poissons des mers chaudes.
    #[test]
    fn births_follow_the_pays() {
        use shared::gen::{pays_at, Pays, Seed};
        let seed = Seed::current(7);
        let find = |want: Pays| (0..400).flat_map(|r: i32| (-r..=r).flat_map(move |a| [(a, -r), (a, r), (-r, a), (r, a)])).find(|&(cx, cz)| pays_at(seed, cx * 16 + 8, cz * 16 + 8) == want).unwrap();
        let isle = find(Pays::MushroomFields);
        assert!(monsters_of(seed, isle).is_empty() && creatures_of(seed, isle).iter().all(|e| e.kind == mk::KOKE_SHIKA));
        assert!(creatures_of(seed, find(Pays::Badlands)).iter().any(|e| e.kind == mk::SENZANKO));
        // E2f : chaque pays a les animaux de son biome.
        let kinds = |p: Pays| creatures_of(seed, find(p)).iter().map(|e| e.kind).collect::<Vec<shared::mobs::Espece>>();
        assert_eq!(kinds(Pays::SnowySlopes), vec![mk::USAGI, mk::YAGI]);
        assert!(kinds(Pays::SavannaPlateau).contains(&mk::KAMOSHIKA) && kinds(Pays::Meadow) == vec![mk::ROBA, mk::USAGI, mk::SHEEP]);
        assert!(kinds(Pays::Desert) == vec![mk::USAGI, mk::RAKUDA] && kinds(Pays::StonyPeaks).is_empty() && kinds(Pays::PaleGarden).is_empty());
        for p in shared::pays::ALL {
            assert!(pays_creatures(p).is_some() || p == Pays::Volcano, "{p:?}");
        }
        assert!(creatures_of(seed, find(Pays::DeepOcean)).is_empty());
        assert!(fish_of(seed, find(Pays::WarmOcean)).iter().any(|e| e.kind == mk::NETTAIGYO));
        assert!(!monsters_of(seed, find(Pays::Plains)).is_empty());
        // G15 : les monstres de chaque pays.
        if seed.mc() {
            let ocean = monsters_of(seed, find(Pays::Ocean));
            assert!(ocean.iter().any(|e| e.kind == mk::FUNAYUREI && e.weight == 95) && ocean.iter().all(|e| e.kind != mk::ZOMBIE));
            assert!(monsters_of(seed, find(Pays::SnowyPlains)).iter().any(|e| e.kind == mk::YUKI_BUSHI));
            assert!(monsters_of(seed, find(Pays::SnowyTaiga)).iter().all(|e| e.kind != mk::YUKI_BUSHI));
        }
        // E3 : sous terre, les monstres du paysage souterrain : aucun a Kurayami, l'iō-mochi dans les grottes d'iō.
        use shared::gen::{cave_kind, Cavern};
        let under = |want: Cavern, depth: f32| (0..20000).map(|k: i32| ((k % 141) * 40, (k / 141) * 40)).find(|&(x, z)| cave_kind(&shared::chikei::climate(seed, x, z), depth) == want).unwrap();
        // Kurayami : en generation 3, la ou le fond est assez loin sous la surface preliminaire.
        let (x, z) = (0..20000).map(|k: i32| ((k % 141) * 40, (k / 141) * 40)).find(|&(x, z)| shared::gen::cavern_at(seed, x, 20, z, 20 + 154) == Cavern::Kurayami).unwrap();
        assert_eq!(cave_monsters(seed, [x, 20, z], 20 + 154).map(|l| l.len()), Some(0));
        // En generation 3, la profondeur se lit sous la surface preliminaire : on cherche le paysage a la cote 60, et
        // la surface est celle du climat.
        let under = |want: Cavern, depth: f32| {
            if seed.mc() {
                (0..20000).map(|k: i32| ((k % 141) * 40, (k / 141) * 40)).find(|&(x, z)| shared::gen::cavern_at(seed, x, 60, z, 60 + 64) == want).unwrap()
            } else {
                under(want, depth)
            }
        };
        let surface = |x: i32, z: i32| if seed.mc() { shared::chikei::preliminary(&shared::chikei::shape_of(seed, &shared::chikei::climate(seed, x, z))) } else { 62 };
        let (x, z) = under(Cavern::Io, 0.5);
        assert!(cave_monsters(seed, [x, 60, z], 60 + 64).is_some_and(|l| l[0].kind == mk::IO_MOCHI && l[0].min == 2));
        let (x, z) = under(Cavern::Dripstone, 0.5);
        assert!(cave_monsters(seed, [x, 60, z], 60 + 64).is_some_and(|l| l.iter().any(|e| e.kind == mk::FUNAYUREI && e.weight == 95)));
        let top = surface(x, z);
        assert!(cave_monsters(seed, [x, top - 2, z], top).is_none(), "pres du sol, la liste de la surface");
    }

    use super::*;
    use std::sync::mpsc;

    fn join(srv: &mut Server, at: [f64; 3]) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, at);
        c.ready = true;
        srv.clients.insert(1, c);
        rx
    }

    /// E6d : la yagura des ronin nait avec le Nio de sa cage (pas fabrique : il n'aime pas les joueurs pour autant) ; dans sa
    /// boite, en plein jour, seul le nobushi nait, un a la fois.
    #[test]
    fn only_nobushi_are_born_at_the_yagura() {
        use shared::structures as st;
        let seed = shared::gen::Seed::current(20251);
        let l = st::sites_in(seed, &[shared::haichi::OUTPOSTS], 0, 0, 16000).into_iter().find(|l| l.pieces.iter().any(|p| p.t == st::P_ORI)).expect("une yagura a cage");
        let mut srv = Server::new(seed.n, None);
        let (lo, hi) = l.bounds();
        for cz in (lo[1] - 40).div_euclid(16)..=(hi[1] + 40).div_euclid(16) {
            for cx in (lo[0] - 40).div_euclid(16)..=(hi[0] + 40).div_euclid(16) {
                srv.world.ensure((cx, cz));
            }
        }
        srv.settle_guards();
        let nio: Vec<&mobs::Mob> = srv.mobs.iter().filter(|m| m.kind == mk::NIO).collect();
        assert!(!nio.is_empty() && nio.iter().all(|m| !m.nio.made && m.pet.kept), "le Nio de la cage");
        srv.mobs.clear();
        let (px, pz) = (hi[0] + 30, l.site.z);
        let py = (1..H as i32).rev().find(|&y| srv.world.get([px, y, pz]).is_some_and(|(b, _)| b != AIR && b != WATER)).unwrap() + 1;
        let _rx = join(&mut srv, [px as f64 + 0.5, py as f64, pz as f64 + 0.5]);
        srv.rules.difficulty = shared::rules::NORMAL;
        srv.time = 0.25;
        // Ceux qui naissent ailleurs (la cale sombre d'une epave echouee, a cote) s'en vont, pour ne pas remplir le plafond.
        let far = |m: &mobs::Mob| mk::hostile(m.kind) && !st::in_outpost(seed, m.pos.x.floor() as i32, m.pos.y as i32, m.pos.z.floor() as i32);
        for t in 0..1500 {
            srv.tick = t;
            srv.natural_spawn();
            srv.mobs.retain(|m| !far(m));
        }
        let hostile: Vec<&mobs::Mob> = srv.mobs.iter().filter(|m| mk::hostile(m.kind)).collect();
        let inside = |m: &&&mobs::Mob| st::in_outpost(seed, m.pos.x.floor() as i32, m.pos.y as i32, m.pos.z.floor() as i32);
        assert!(hostile.iter().filter(inside).count() >= 2, "des nobushi naissent a la yagura : {:?}", hostile.iter().map(|m| m.kind).collect::<Vec<_>>());
        assert!(hostile.iter().filter(inside).all(|m| m.kind == mk::NOBUSHI));
    }

    /// E7c : sous la voute d'une Cite de Kurayami, aucun monstre ne nait, meme dans le noir.
    #[test]
    fn nothing_is_born_in_the_city_of_kurayami() {
        use shared::structures as st;
        let seed = shared::gen::Seed::current(20251);
        let l = st::sites_in(seed, &[shared::haichi::ANCIENT_CITIES], 0, 0, 20000).into_iter().next().expect("une cite");
        let mut srv = Server::new(seed.n, None);
        let (lo, hi) = l.bounds();
        for cz in (lo[1] - 40).div_euclid(16)..=(hi[1] + 40).div_euclid(16) {
            for cx in (lo[0] - 40).div_euclid(16)..=(hi[0] + 40).div_euclid(16) {
                srv.world.ensure((cx, cz));
            }
        }
        let _rx = join(&mut srv, [l.site.x as f64 + 0.5, l.site.y as f64 + 3.0, l.site.z as f64 + 0.5]);
        srv.rules.difficulty = shared::rules::NORMAL;
        srv.time = 0.75;
        for t in 0..1500 {
            srv.tick = t;
            srv.natural_spawn();
        }
        let inside = |m: &&mobs::Mob| st::in_city(seed, m.pos.x.floor() as i32, m.pos.y as i32, m.pos.z.floor() as i32);
        let born: Vec<shared::mobs::Espece> = srv.mobs.iter().filter(|m| mk::hostile(m.kind)).filter(inside).map(|m| m.kind).collect();
        assert!(born.is_empty(), "{born:?}");
    }

    /// E7b : au Ryūgū-jō, les trois o-shachihoko sont la des que le palais existe ; seul le shachihoko y nait, dans
    /// l'eau, par petits groupes.
    #[test]
    fn only_shachihoko_are_born_at_the_ryugu_jo() {
        use shared::structures as st;
        let seed = shared::gen::Seed::current(20251);
        let l = st::sites_in(seed, &[shared::haichi::MONUMENTS], 0, 0, 16000).into_iter().next().expect("un Ryūgū-jō");
        let mut srv = Server::new(seed.n, None);
        let (lo, hi) = l.bounds();
        for cz in (lo[1] - 40).div_euclid(16)..=(hi[1] + 40).div_euclid(16) {
            for cx in (lo[0] - 40).div_euclid(16)..=(hi[0] + 40).div_euclid(16) {
                srv.world.ensure((cx, cz));
            }
        }
        srv.settle_guards();
        assert_eq!(srv.mobs.iter().filter(|m| m.kind == mk::O_SHACHIHOKO).count(), 3, "les trois o-shachihoko");
        srv.mobs.clear();
        let (px, pz) = (hi[0] + 30, l.site.z);
        let _rx = join(&mut srv, [px as f64 + 0.5, (seed.sea() + 1) as f64, pz as f64 + 0.5]);
        srv.rules.difficulty = shared::rules::NORMAL;
        srv.time = 0.25;
        for t in 0..1500 {
            srv.tick = t;
            srv.natural_spawn();
        }
        let inside = |m: &&mobs::Mob| st::in_monument(seed, m.pos.x.floor() as i32, m.pos.y as i32, m.pos.z.floor() as i32);
        let born: Vec<&mobs::Mob> = srv.mobs.iter().filter(|m| mk::hostile(m.kind)).filter(inside).collect();
        assert!(born.len() >= 2, "des shachihoko naissent au palais : {:?}", born.iter().map(|m| m.kind).collect::<Vec<_>>());
        assert!(born.iter().all(|m| m.kind == mk::SHACHIHOKO));
    }

    /// Une grande salle de pierre close, dans le noir, en altitude.
    fn cave(srv: &mut Server) -> [i32; 3] {
        for dz in -3..=3 {
            for dx in -3..=3 {
                srv.world.ensure((dx, dz));
            }
        }
        for y in 290..=296 {
            for z in -40i32..=40 {
                for x in -40i32..=40 {
                    let wall = y == 290 || y == 296 || x == -40 || x == 40 || z == -40 || z == 40;
                    srv.world.set([x, y, z], if wall { STONE } else { AIR }, 0);
                }
            }
        }
        srv.world.updates.clear();
        [0, 291, 0]
    }

    #[test]
    fn darkness_rule_of_minecraft() {
        let mut srv = Server::new(7, None);
        let c = cave(&mut srv);
        let p = [c[0] + 10, c[1], c[2]];
        assert!((0..50).all(|_| srv.dark_enough(p)), "dans le noir complet, toujours");
        srv.world.set([p[0] + 3, p[1], p[2]], TORCH, 0);
        assert!((0..50).all(|_| !srv.dark_enough(p)), "une lanterne a trois blocs : jamais");
        // A ciel ouvert : jamais a midi, parfois a minuit (le ciel sous un tirage de 32, puis 4 sous un tirage de 8).
        let sky = [p[0], 300, p[2]];
        srv.time = 0.25;
        assert!((0..200).all(|_| !srv.dark_enough(sky)));
        srv.time = 0.75;
        let yes = (0..2000).filter(|_| srv.dark_enough(sky)).count();
        assert!((300..700).contains(&yes), "environ un quart des tirages : {yes}");
    }

    #[test]
    fn monsters_spawn_in_the_dark_far_from_players_and_despawn() {
        let mut srv = Server::new(7, None);
        let c = cave(&mut srv);
        let _rx = join(&mut srv, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]);
        srv.rules.difficulty = shared::rules::NORMAL;
        srv.mobs.clear();
        for t in 0..400 {
            srv.tick = t;
            srv.natural_spawn();
        }
        let monsters: Vec<Vec3> = srv.mobs.iter().filter(|m| mk::hostile(m.kind)).map(|m| m.pos).collect();
        assert!(!monsters.is_empty(), "des monstres naissent dans le noir");
        let me = Vec3::new(c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5);
        assert!(monsters.iter().all(|p| p.distance(me) > 24.0), "jamais a moins de 24 blocs");
        // 49 chunks a portee : 70 x 49 / 289 = 11 monstres ; comme dans Minecraft, le dernier passage peut finir
        // son groupe (quatre au plus par chunk).
        assert!(monsters.len() < 70 * 49 / 289 + CLUSTER, "{} monstres", monsters.len());
        // Le joueur s'en va a 200 blocs : ils disparaissent.
        srv.clients.get_mut(&1).unwrap().pos = [200.5, 291.0, 0.5];
        srv.tick_mobs();
        assert!(srv.mobs.iter().all(|m| !mk::hostile(m.kind)), "a plus de 128 blocs, tout de suite");
        // En paisible, ceux qui restent s'en vont aussi.
        srv.clients.get_mut(&1).unwrap().pos = [0.5, 291.0, 0.5];
        srv.spawn_mob(mk::ZOMBIE, Vec3::new(30.5, 291.0, 0.5), 0.0, 20.0);
        srv.rules.difficulty = shared::rules::PEACEFUL;
        srv.tick_mobs();
        assert!(srv.mobs.iter().all(|m| !mk::hostile(m.kind)));
    }

    #[test]
    fn new_chunks_may_bring_a_herd() {
        let mut srv = Server::new(7, None);
        // Un tronçon de plaine, ou vivent les animaux de ferme.
        let seed = srv.world.graine();
        let key = (0..400).flat_map(|r: i32| (-r..=r).flat_map(move |a| [(a, -r), (a, r), (-r, a), (r, a)])).find(|&(cx, cz)| shared::gen::pays_at(seed, cx * 16 + 8, cz * 16 + 8) == shared::gen::Pays::Plains).unwrap();
        srv.world.ensure(key);
        for dz in 0..16 {
            for dx in 0..16 {
                let (x, z) = (key.0 * 16 + dx, key.1 * 16 + dz);
                srv.world.set([x, 300, z], GRASS, 0);
                for dy in 1..=6 {
                    srv.world.set([x, 300 + dy, z], AIR, 0);
                }
            }
        }
        for _ in 0..20 {
            srv.herd_for_chunk(key);
        }
        assert!(srv.mobs.iter().any(|m| matches!(m.kind, mk::COW | mk::PIG | mk::SHEEP | mk::CHICKEN)));
        assert!(srv.mobs.iter().all(|m| m.age >= 0.0));
    }

    /// V10 a V13 : sur la vraie terre d'Amerique, chaque contree se peuple de ses betes, au sol, dans l'eau et dans l'air.
    #[test]
    fn l_amerique_se_peuple() {
        use shared::usa::{betes::*, contrees as c};
        for (pays, attendues) in [
            (c::HERBES_HAUTES, vec![BISON, ANTILOPE, CHIEN_DE_PRAIRIE]),
            (c::GEYSERS, vec![WAPITI]),
            (c::BAYOU, vec![ALLIGATOR, SILURE, PERCHE_NOIRE]),
            (c::PACIFIQUE, vec![OTARIE, LOUTRE, SAUMON_DES_LACS]),
            (c::SONORA, vec![CROTALE, GEOCOUCOU]),
        ] {
            let mut srv = Server::new(7, None);
            let graine = shared::terre::graine(srv.world.graine(), shared::terre::USA);
            let (x, z) = (0..60_000).map(|k: i32| (-((k * 37) % 12_288), (k / 64) * 48 - 9000)).find(|(x, z)| [(-64, -64), (64, 64), (64, -64), (-64, 64), (0, 0)].iter().all(|d| shared::gen::pays_at(graine, x + d.0, z + d.1) == pays)).expect("la contree");
            srv.enter(shared::terre::USA);
            for (a, b) in (-8..=8).flat_map(|a| (-8..=8).map(move |b| (a, b))) {
                srv.world.ensure(((x >> 4) + a, (z >> 4) + b));
            }
            srv.time = 0.25;
            let sol = srv.top_solid_any(x, z).unwrap() as f64 + 2.0;
            let _rx = join(&mut srv, [x as f64, sol, z as f64]);
            srv.clients.get_mut(&1).unwrap().dim = shared::terre::USA;
            for t in 0..8000 {
                srv.tick = t;
                srv.natural_spawn();
            }
            let mut n: std::collections::BTreeMap<String, usize> = Default::default();
            for m in &srv.mobs {
                *n.entry(mk::label(m.espece())).or_default() += 1;
            }
            println!("{} : {n:?}", pays.name());
            // Le plafond des betes peut laisser une espece de cote : pas la plupart.
            let la = attendues.iter().filter(|e| n.contains_key(&mk::label(**e))).count();
            assert!(la * 2 >= attendues.len(), "{} : {n:?}", pays.name());
        }
    }

    /// Plaines et neiges : un kusare-uma (poids 5) parmi les oni (95) ; ailleurs, les oni seuls (poids 100).
    #[test]
    fn plains_breed_kusare_uma() {
        use shared::gen::Biome;
        let plains = monsters(Biome::Plains);
        let weight = |l: &[Entry], k: shared::mobs::Espece| l.iter().filter(|e| e.kind == k).map(|e| e.weight).sum::<u32>();
        assert_eq!((weight(&plains, mk::ZOMBIE), weight(&plains, mk::KUSARE_UMA)), (95, 5));
        assert_eq!(weight(&monsters(Biome::Snow), mk::KUSARE_UMA), 5);
        let forest = monsters(Biome::Forest);
        assert_eq!((weight(&forest, mk::ZOMBIE), weight(&forest, mk::TSUKIMONO), weight(&forest, mk::KUSARE_UMA)), (95, 5, 0));
        assert!(is_monster(mk::KUSARE_UMA) && is_creature(mk::HONE_UMA));
        // Les dunes : le suna-oni (80) et l'oni (19).
        let dunes = monsters(Biome::Desert);
        assert_eq!((weight(&dunes, mk::ZOMBIE), weight(&dunes, mk::TSUKIMONO), weight(&dunes, mk::SUNA_ONI)), (19, 1, 80));
        assert!(is_monster(mk::SUNA_ONI) && despawns(mk::SUNA_ONI));
        // Les samourais des neiges, des marais et des dunes.
        assert_eq!((weight(&dunes, mk::SKELETON), weight(&dunes, mk::KARE_BUSHI)), (50, 50));
        let snow = monsters(shared::gen::Biome::Snow);
        assert_eq!((weight(&snow, mk::SKELETON), weight(&snow, mk::YUKI_BUSHI)), (20, 80));
        let swamp = monsters(shared::gen::Biome::Swamp);
        assert_eq!((weight(&swamp, mk::SKELETON), weight(&swamp, mk::DORO_BUSHI)), (70, 30));
        assert_eq!(weight(&monsters(shared::gen::Biome::Plains), mk::SKELETON), 100);
        assert!(is_monster(mk::DORO_BUSHI) && despawns(mk::YUKI_BUSHI));
        assert_eq!(weight(&monsters(shared::gen::Biome::Forest), mk::NUPPEPPO), 100);
    }

    /// G61 : les monstres de chaque pays, comme Minecraft.
    #[test]
    fn monsters_follow_each_pays() {
        use shared::gen::Pays::*;
        let w = |p, k| pays_monsters(p).iter().filter(|e| e.kind == k).map(|e| e.weight).sum::<u32>();
        assert_eq!((w(Plains, mk::KUSARE_UMA), w(IceSpikes, mk::KUSARE_UMA), w(Savanna, mk::KUSARE_UMA), w(River, mk::KUSARE_UMA)), (5, 5, 0, 0));
        assert_eq!((w(Desert, mk::SUNA_ONI), w(Badlands, mk::SUNA_ONI), w(Badlands, mk::ZOMBIE), w(Badlands, mk::SKELETON)), (80, 0, 95, 100));
        assert_eq!((w(MangroveSwamp, mk::DORO_BUSHI), w(MangroveSwamp, mk::NUPPEPPO), w(Forest, mk::NUPPEPPO)), (30, 101, 100));
        assert_eq!((w(SnowyTaiga, mk::YUKI_BUSHI), w(SnowyPlains, mk::YUKI_BUSHI), w(Meadow, mk::ZOMBIE)), (0, 80, 95));
    }

    /// D9a : l'ika nait dans les eaux de surface, la hotaru-ika dans les eaux noires des profondeurs, jamais a
    /// l'air ni trop pres d'un joueur.
    #[test]
    fn squids_are_born_in_their_waters() {
        let mut srv = Server::new(7, None);
        let at = crate::mobs::mer::tests::pool(&mut srv);
        let sea = shared::chunk::SEA;
        let mut budget = usize::MAX;
        assert!(srv.water_rule(mk::IKA, [8, sea - 4, 8], &mut budget));
        assert!(!srv.water_rule(mk::IKA, [8, sea, 8], &mut budget), "sous la surface, de l'eau dessus");
        assert!(!srv.water_rule(mk::HOTARU_IKA, [8, sea - 4, 8], &mut budget), "trop haut pour elle");
        assert!(srv.water_fits(mk::IKA, [8, sea - 4, 8], at) && !srv.water_fits(mk::IKA, [8, sea + 2, 8], at + Vec3::Y * 6.0));
        // Une poche d'eau noire, 40 blocs sous la mer.
        let deep = [8, sea - 40, 8];
        for y in -2i32..=2 {
            for z in -2i32..=2 {
                for x in -2i32..=2 {
                    let inside = x.abs() < 2 && z.abs() < 2 && y.abs() < 2;
                    srv.world.set([deep[0] + x, deep[1] + y, deep[2] + z], if inside { WATER } else { STONE }, 0);
                }
            }
        }
        assert!(srv.water_rule(mk::HOTARU_IKA, deep, &mut budget));
        // Des groupes naissent dans le bassin, loin du joueur ; jamais pres de lui.
        const SQUIDS: &[Entry] = &[Entry { kind: mk::IKA, weight: 1, min: 1, max: 4 }];
        let far = [Vec3::new(8.5, sea as f64, 60.0)];
        let mut born = 0;
        for _ in 0..3000 {
            born += srv.spawn_in_water((0, 0), SQUIDS, &far, &mut budget);
        }
        assert!(born > 0 && srv.mobs.iter().all(|m| m.kind == mk::IKA && srv.world.get([m.pos.x.floor() as i32, m.pos.y.floor() as i32, m.pos.z.floor() as i32]).is_some_and(|(b, _)| b == WATER)));
        srv.mobs.clear();
        let near = [at];
        for _ in 0..200 {
            srv.spawn_in_water((0, 0), SQUIDS, &near, &mut budget);
        }
        assert!(srv.mobs.is_empty());
    }

    /// D12a : Yomi a ses monstres : les listes de ses contrees et de la forteresse, la charge de la vallee des ames, et
    /// des naissances qui n'en sortent pas.
    #[test]
    fn yomi_breeds_by_its_lands() {
        use shared::gen::{yomi_biome, Yomi};
        const SEED: shared::gen::Seed = shared::gen::Seed::current(7);
        let find = |want: Yomi| (0..400).flat_map(|i| (0..400).map(move |j| (i * 8, j * 8))).find(|&(x, z)| yomi_biome(SEED, x, z) == want).unwrap();
        let kinds = |l: Vec<Entry>| l.iter().map(|e| (e.kind, e.weight, e.min, e.max)).collect::<Vec<_>>();
        let w = find(Yomi::Wastes);
        // La forteresse : dans son carrefour de depart, et pas a cote de l'ouvrage.
        let fort = (-6..6).flat_map(|i| (-6..6).map(move |j| (i, j))).find_map(|(i, j)| shared::toride::fortress(SEED, i, j)).unwrap();
        let s = fort.pieces[0].bb;
        let in_fort = [s.x0 + 9, s.y0 + 5, s.z0 + 9];
        assert!(shared::gen::in_fortress(SEED, in_fort) && shared::gen::in_fortress(SEED, [s.x0 + 9, s.y0 + 5, s.z0 + 1]));
        assert!(!shared::gen::in_fortress(SEED, [fort.bb.x1 + 30, s.y0 + 5, s.z0 + 9]));
        assert_eq!(kinds(yomi_monsters(SEED, in_fort)), vec![(mk::BRAISIER, 10, 2, 3), (mk::GAKI, 5, 4, 4), (mk::GASHADOKURO, 8, 5, 5), (mk::SKELETON, 2, 5, 5), (mk::YOGAN_NUPPE, 3, 4, 4)]);
        if !shared::gen::in_fortress(SEED, [w.0, 70, w.1]) {
            assert_eq!(kinds(yomi_monsters(SEED, [w.0, 70, w.1])), vec![(mk::OKUBI, 50, 4, 4), (mk::GAKI, 100, 4, 4), (mk::YOGAN_NUPPE, 2, 4, 4), (mk::SHADE, 1, 4, 4), (mk::INOSHISHI_BITO, 15, 4, 4)]);
        }
        let b = find(Yomi::Basalt);
        if !shared::gen::in_fortress(SEED, [b.0, 70, b.1]) {
            assert_eq!(kinds(yomi_monsters(SEED, [b.0, 70, b.1])), vec![(mk::YOGAN_NUPPE, 100, 2, 5), (mk::OKUBI, 40, 1, 1)]);
        }
        // La vallee des ames : un samourai squelette a 3 blocs en empeche un second (0,7 x 0,7 / 3 > 0,15), pas a 4.
        let mut srv = Server::new(SEED.n, None);
        srv.dim = 1;
        let s = find(Yomi::Souls);
        let at = |dx: f64| Vec3::new(s.0 as f64 + 0.5 + dx, 70.0, s.1 as f64 + 0.5);
        srv.spawn_mob(mk::SKELETON, at(0.0), 0.0, 20.0);
        let near_souls = |dx: f64| yomi_biome(SEED, (s.0 as f64 + dx).floor() as i32, s.1) == Yomi::Souls;
        if near_souls(3.0) && near_souls(4.0) {
            assert!(!srv.soul_room(mk::SKELETON, at(3.0)));
            assert!(srv.soul_room(mk::SKELETON, at(4.0)));
            assert!(srv.soul_room(mk::GAKI, at(1.0)), "le gaki n'a pas de charge");
        }
        // Des naissances autour d'un joueur des landes : rien que des monstres de Yomi, jamais a moins de 24 blocs.
        let mut srv = Server::new(SEED.n, None);
        srv.rules.difficulty = shared::rules::NORMAL;
        srv.enter(1);
        let _rx = join(&mut srv, [w.0 as f64 + 0.5, 70.0, w.1 as f64 + 0.5]);
        srv.clients.get_mut(&1).unwrap().dim = 1;
        for dz in -4..=4 {
            for dx in -4..=4 {
                srv.world.ensure(((w.0 >> 4) + dx, (w.1 >> 4) + dz));
            }
        }
        for _ in 0..600 {
            srv.tick += 1;
            srv.natural_spawn();
        }
        assert!(srv.mobs.iter().any(|m| m.kind == mk::GAKI), "{:?}", srv.mobs.iter().map(|m| m.kind).collect::<Vec<_>>());
        for m in &srv.mobs {
            assert!(matches!(m.kind, mk::GAKI | mk::OKUBI | mk::SHADE | mk::SKELETON | mk::BRAISIER | mk::YOGAN_NUPPE | mk::GASHADOKURO | mk::YAMA_INOSHISHI | mk::INOSHISHI_BITO | mk::YOGAN_GANI | mk::CHICKEN), "{}", m.kind);
            let c = [m.pos.x.floor() as i32, m.pos.y.floor() as i32, m.pos.z.floor() as i32];
            assert!(m.kind != mk::BRAISIER || shared::gen::in_fortress(SEED, c));
        }
        assert!(srv.mobs.iter().filter(|m| m.kind != mk::CHICKEN).count() <= 70 * 81 / 289 + 4);
    }
}
