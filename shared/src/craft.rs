//! Les familles de matieres, ce que le feu fait de chaque chose, et les combustibles. Rien ne se fabrique ici : tout se batit a
//! l'atelier, cube par cube (voir `modeles` et `ateliers`).
use crate::apport;
use crate::blocks::*;
use crate::items::*;

/// Les familles d'ingredients (les etiquettes d'objets de Minecraft) : dans une recette, le numero d'une famille
/// accepte n'importe lequel de ses membres, que l'on peut meler. Ces numeros sont au-dela de tous les objets.
/// Les planches de toutes les essences (`#planks`).
pub const ANY_PLANKS: Id = 60000;
/// Les troncs de toutes les essences, sous leurs quatre formes (`#logs`).
pub const ANY_LOG: Id = 60001;
/// Les demi-blocs de bois (`#wooden_slabs`).
pub const ANY_WOOD_SLAB: Id = 60002;
/// Les pierres des outils et du four (`#stone_tool_materials`, `#stone_crafting_materials`) : la pierre de
/// muraille, l'ardoise de muraille, le sumi-ishi, et les roches des autres pays.
pub const ANY_STONE: Id = 60003;
/// G8 : le charbon et le charbon de bois (`#coals`).
pub const ANY_COAL: Id = 60004;
/// G9 : les trois oeufs de grue (`#eggs`).
pub const ANY_EGG: Id = 60005;
/// Le tronc d'une essence sous l'une de ses quatre formes, ecorce ou non, tronc ou bois (`#oak_logs` et les
/// autres) : `LOGS_OF` + l'essence.
pub const LOGS_OF: Id = 60016;
/// Les memes familles pour les essences des autres pays, hors des numeros d'objets : autant qu'on veut.
pub const LOGS_NEUFS: Id = 0x7000_0000;
const FAMILIES: [Id; 18] = {
    let mut all = [ANY_PLANKS; 18];
    all[16] = ANY_COAL;
    all[17] = ANY_EGG;
    all[1] = ANY_LOG;
    all[2] = ANY_WOOD_SLAB;
    all[13] = ANY_STONE;
    let mut e = 0;
    while e < crate::woods::COUNT as usize {
        all[3 + e] = LOGS_OF + e as Id;
        e += 1;
    }
    // Les tiges de Yomi.
    all[14] = LOGS_OF + crate::woods::KURENAI as Id;
    all[15] = LOGS_OF + crate::woods::ASAGI as Id;
    all
};

/// Les membres de `ANY_STONE`.
fn stones() -> Vec<Id> {
    use crate::ishi;
    [COBBLE as Id, ishi::block(ishi::ARDOISE_MURAILLE) as Id, ishi::block(ishi::SUMI) as Id].into_iter().chain(crate::terre::NATIONS.iter().flat_map(|n| n.roches).map(|k| ishi::block(*k) as Id)).collect()
}

/// L'essence d'une famille `LOGS_OF`.
fn logs_essence(need: Id) -> Option<crate::woods::Essence> {
    if let Some(e) = need.checked_sub(LOGS_NEUFS) {
        return crate::woods::neuve(e).map(|_| e);
    }
    let e = need.checked_sub(LOGS_OF)?;
    (e < crate::woods::COUNT || crate::woods::is_yomi(e)).then_some(e)
}

/// La famille des troncs d'une essence.
pub fn logs_of(e: crate::woods::Essence) -> Id {
    if e >= crate::woods::PREMIERE { LOGS_NEUFS + e } else { LOGS_OF + e }
}

/// Le numero est-il celui d'une famille ?
pub fn is_family(id: Id) -> bool {
    FAMILIES.contains(&id) || id >= LOGS_NEUFS && logs_essence(id).is_some()
}

/// Toutes les familles, pour qui doit les connaitre d'avance (le client Roblox).
pub fn families() -> &'static [Id] {
    static T: std::sync::OnceLock<Vec<Id>> = std::sync::OnceLock::new();
    T.get_or_init(|| FAMILIES.iter().copied().chain(crate::woods::neuves().map(logs_of)).collect())
}

/// Les membres d'une famille, celui que l'on montre en tete ; un objet seul est sa propre famille.
pub fn members(need: Id) -> Vec<Id> {
    use crate::woods;
    match need {
        ANY_PLANKS => woods::toutes().map(|e| woods::planks(e) as Id).collect(),
        ANY_LOG => (0..4).flat_map(|form| (0..woods::COUNT).chain([woods::KURENAI, woods::ASAGI]).chain(woods::neuves()).map(move |e| woods::log_forms(e)[form] as Id)).collect(),
        ANY_WOOD_SLAB => woods::toutes().map(|e| woods::slab(e) as Id).collect(),
        ANY_STONE => stones(),
        ANY_COAL => vec![COAL, CHARCOAL],
        ANY_EGG => vec![crate::items::EGG, crate::items::AO_TAMAGO, crate::items::CHA_TAMAGO],
        _ => match logs_essence(need) {
            Some(e) => woods::log_forms(e).iter().map(|b| *b as Id).collect(),
            None => vec![need],
        },
    }
}

/// L'objet `have` convient-il la ou une recette demande `need` ?
pub fn fits(need: Id, have: Id) -> bool {
    need == have
        || match need {
            ANY_PLANKS => crate::woods::is_planks(have as B),
            ANY_LOG => crate::woods::is_log(have as B) || crate::woods::is_stem(have as B),
            ANY_WOOD_SLAB => crate::woods::is_slab(have as B),
            ANY_STONE => stones().contains(&have),
            ANY_COAL => matches!(have, COAL | CHARCOAL),
            ANY_EGG => crate::items::is_egg(have),
            _ => logs_essence(need).is_some_and(|e| crate::woods::log_of(have as B) == Some(e) || (crate::woods::is_stem(have as B) && crate::woods::of(have as B).map(|x| x.1) == Some(e))),
        }
}

/// Le nom d'un ingredient : celui de l'objet, ou celui de sa famille.
pub fn need_name(need: Id) -> String {
    match need {
        ANY_PLANKS => "Planches (toutes essences)".to_string(),
        ANY_LOG => "Tronc ou bois (toutes essences)".to_string(),
        ANY_WOOD_SLAB => "Demi-bloc de bois".to_string(),
        ANY_STONE => "Pierre de muraille (ou ardoise de muraille, sumi-ishi, roche d'Amérique)".to_string(),
        ANY_COAL => "Charbon ou charbon de bois".to_string(),
        ANY_EGG => "Oeuf (blanc, bleu ou brun)".to_string(),
        _ => match logs_essence(need) {
            Some(e) if crate::woods::is_yomi(e) => format!("Tige ou hyphes de {}", crate::woods::essence_name(e)),
            Some(e) => format!("Tronc ou bois de {}", crate::woods::essence_name(e)),
            None => name(need),
        },
    }
}

/// Ce que l'inventaire a de l'ingredient `need` (tous les membres d'une famille comptent).
pub fn have(inv: &[Slot], need: Id) -> u32 {
    inv.iter().flatten().filter(|s| fits(need, s.id)).map(|s| s.n as u32).sum()
}

/// Ce qu'une matiere employee laisse (Item.getCraftingRemainder) : le seau vide d'un seau plein, le tokkuri
/// vide du miel.
pub fn remainder(id: Id) -> Option<Id> {
    match id {
        MILK_BUCKET | WATER_BUCKET | LAVA_BUCKET | IO_MOCHI_BUCKET | crate::kori::KONAYUKI_BUCKET => Some(BUCKET),
        HACHIMITSU => Some(TOKKURI),
        // La seve, le lait de chaque etage et ce lait empresure, un poisson dans son eau.
        apport::SEAU_SEVE | apport::LAIT_PLAINE | apport::LAIT_MONTAGNE | apport::LAIT_ALPAGE => Some(BUCKET),
        apport::EMPRESURE_PLAINE | apport::EMPRESURE_MONTAGNE | apport::EMPRESURE_ALPAGE => Some(BUCKET),
        _ if fish_bucket(id).is_some() => Some(BUCKET),
        _ => None,
    }
}

/// Ce que le kamado fait de cet objet. C'est un feu de cuisine et de potier : il cuit, seche, emaille, fait eclater la
/// maconnerie et charbonner le bois. Il ne fond ni minerai, ni metal, ni verre : cela, c'est l'affaire d'un vrai four
/// (docs/plan-science/03-chimie.md), et une pierre se lisse a la tailleuse.
pub fn smelt(id: Id) -> Option<Id> {
    if let Some(out) = crate::mods::smelt_of(id) {
        return Some(out);
    }
    if let Some(r) = crate::terre::NATIONS.iter().find_map(|n| (n.cuit)(id)).or_else(|| crate::planete::richesses::cuit(id)) {
        return Some(r);
    }
    Some(match id {
        // Le kaimen gorge d'eau seche au four.
        x if x == crate::kaimen::NURE as Id => crate::kaimen::KAIMEN as Id,
        // L'argile nendo cuit en terre cuite suyaki ; un raku cuit en carreau d'Arita de sa couleur.
        x if x == NENDO as Id => SUYAKI as Id,
        NENDO_BALL => KAWARA_HEN,
        // La roche de Yomi cuit en kuro-renga.
        x if x == ABYSS_ROCK as Id => KURO_HEN,
        x if crate::dyes::terracotta_color(x as B).is_some() => crate::dyes::glazed(crate::dyes::terracotta_color(x as B).unwrap_or(0)) as Id,
        // La maconnerie qui se fend au feu (voir `ishi::smelt`).
        x if crate::ishi::smelt(x as B).is_some() => crate::ishi::smelt(x as B).unwrap_or(0) as Id,
        // Un tronc de n'importe quelle essence donne du charbon de bois (`#logs_that_burn`).
        x if crate::woods::is_log(x as B) => CHARCOAL,
        // La peche celeste eclate au four (popped_chorus_fruit).
        PEACH => YAKI_MOMO,
        RAW_MEAT => COOKED_MEAT,
        RAW_MUTTON => COOKED_MUTTON,
        WHEAT_ITEM => COOKED_RICE,
        SOY_BEANS => EDAMAME,
        RAW_BIRD => YAKITORI,
        RAW_FISH => COOKED_SABA,
        RAW_SAKE => COOKED_FISH,
        RAW_USAGI => COOKED_USAGI,
        TEA_LEAF => DRIED_TEA,
        // Un feuillage, de n'importe quelle essence, seche en litiere ochiba.
        x if crate::woods::is_leaves(x as B) => crate::blocks::OCHIBA as Id,
        // L'amas d'urushi durcit en brique.
        x if x == URUSHI_KAI as Id => URUSHI_RENGA,
        x if x == KOMBU as Id => NORI,
        // Le saboten cuit donne la teinture verte.
        x if x == CACTUS as Id => crate::dyes::dye(crate::dyes::GREEN),
        // L'umi-hotaru cuit donne la teinture vert clair (lime_dye_from_smelting).
        x if x == crate::umihotaru::UMIHOTARU as Id => crate::dyes::dye(crate::dyes::LIME),
        KABOCHA_SLICE => ROAST_KABOCHA,
        EGG | AO_TAMAGO | CHA_TAMAGO => TAMAGOYAKI,
        _ => return None,
    })
}

/// L'experience d'une cuisson : la cuisine 0,35, la terre cuite autant, le charbon de bois 0,15, le reste 0,1.
pub fn smelt_xp(input: Id) -> f64 {
    match input {
        x if x == CACTUS as Id => 1.0,
        // La terre cuite : 0,35 ; l'emaillage d'un raku : 0,1.
        x if x == NENDO as Id => 0.35,
        NENDO_BALL => 0.3,
        x if crate::woods::is_log(x as B) => 0.15,
        x if x == crate::kaimen::NURE as Id => 0.15,
        TEA_LEAF => 0.1,
        x if smelt(x).is_some_and(|r| crate::items::meal(r).is_some()) => 0.35,
        _ => 0.1,
    }
}

/// Ce qui se cuit sur un gril shichirin ou un foyer irori : la cuisine, pas les minerais.
pub fn grills(id: Id) -> bool {
    smelt(id).is_some_and(|r| meal(r).is_some() || r == DRIED_TEA)
}
/// Ce qu'un kamado bien mene brule (W) : un charbon de bois (44 kilos) y tient trois heures, un tronc un peu moins d'un jour, un
/// baton une minute.
pub const FOYER: f64 = 119e3;
fn secondes(joules: f64) -> f64 {
    joules / FOYER
}
/// Un objet de mod ou de conte compte en secondes de l'ancien rythme, ou le jour durait dix minutes.
const CONTE: f64 = 144.0;
/// Duree de combustion en secondes du monde (0 = pas un combustible) : la chaleur que donnent vraiment ses kilos.
pub fn fuel(id: Id) -> f64 {
    if let Some(f) = crate::mods::with_item(id, |d| d.fuel as f64 * CONTE) {
        return f;
    }
    // Ce que la table des matieres ne connait pas (l'huile, la laine), avec ses kilos et sa chaleur ; et ce qui n'existe que
    // dans les contes.
    let kg = |mj: f64| secondes(crate::pesee::fiche(id).map_or(0.0, |f| f.kg) * mj * 1e6);
    match id {
        // Le bois des tiges de Yomi ne brule pas.
        x if crate::woods::of(x as B).is_some_and(|(_, e)| crate::woods::is_yomi(e)) => 0.0,
        // G47 : le baton de braise du wanyūdō.
        HONOO_BO => 120.0 * CONTE,
        // Un seau de lave n'a que sa chaleur a donner : de quoi tiedir le four.
        LAVA_BUCKET => kg(1.3),
        crate::apport::PETROLE => kg(43.0),
        crate::apport::GAZ_NATUREL => kg(50.0),
        crate::apport::ASPHALTE => kg(40.0),
        x if x == crate::apport::TOURBE as Id => kg(5.0),
        x if x == NORI_BLOCK as Id => kg(12.0),
        x if [crate::dyes::wool_color(x as B), crate::dyes::carpet_color(x as B)].iter().any(|c| c.is_some())
            || crate::zabuton::is(x)
            || crate::nobori::banner(x).is_some()
            || crate::dyes::of(x as B).is_some_and(|(f, _)| f == crate::dyes::WOOL_STAIRS_FORM || f == crate::dyes::WOOL_SLAB_FORM) =>
        {
            kg(20.0)
        }
        _ => crate::pesee::fiche(id).filter(|f| f.metal() < 0.05 * f.kg).map_or(0.0, |f| {
            let j = crate::pesee::chaleur(f);
            // Un minerai, une brique tachee de suie ne sont pas des combustibles.
            if j > 5e6 * f.kg { secondes(j) } else { 0.0 }
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dyes;
    use crate::woods as w;

    /// Les familles de bois : les quatre formes d'un tronc, et les planches de toutes les essences.
    #[test]
    fn les_familles_de_matieres() {
        for e in 0..w::COUNT {
            let forms = w::log_forms(e).map(|b| b as Id);
            let (own, other) = (LOGS_OF + e as Id, LOGS_OF + ((e + 1) % w::COUNT) as Id);
            for form in forms {
                assert_eq!((smelt(form), smelt_xp(form)), (Some(CHARCOAL), 0.15), "{}", name(form));
                // Six cents kilos de bois : presque un jour de four.
                assert!((16.0..24.0).contains(&(fuel(form) / crate::temps::HEURE)), "{} : {}", name(form), fuel(form));
                assert!(fits(ANY_LOG, form) && fits(own, form) && !fits(other, form) && !fits(ANY_PLANKS, form), "{}", name(form));
            }
            assert!(!fits(own, w::planks(e) as Id) && !fits(ANY_LOG, w::leaves(e) as Id));
            assert_eq!((members(own), need_name(own)), (forms.to_vec(), format!("Tronc ou bois de {}", w::NAMES[e as usize])));
            let (slab, stairs) = (w::slab(e) as Id, w::stairs(e) as Id);
            assert!(fits(ANY_WOOD_SLAB, slab) && !fits(ANY_WOOD_SLAB, stairs) && !fits(ANY_WOOD_SLAB, w::planks(e) as Id));
        }
        let n = w::neuves().count();
        assert_eq!((families().len(), members(ANY_LOG).len(), members(ANY_LOG)[0], members(ANY_PLANKS).len()), (18 + n, 48 + 4 * n, LOG as Id, 13 + n));
        assert_eq!((members(ANY_WOOD_SLAB).len(), members(ANY_WOOD_SLAB)[0]), (13 + n, PLANK_SLAB as Id));
        assert!(fits(ANY_STONE, COBBLE as Id) && !fits(ANY_STONE, STONE as Id) && !fits(ANY_WOOD_SLAB, STONE_SLAB as Id));
        // La botte de bambou n'est pas un tronc.
        assert!(!fits(ANY_LOG, w::log(w::TAKE) as Id) && fits(ANY_PLANKS, w::planks(w::TAKE) as Id) && fits(ANY_WOOD_SLAB, w::slab(w::TAKE) as Id));
        assert!(families().iter().all(|f| is_family(*f)) && !is_family(LOGS_OF + w::COUNT as Id) && !is_family(LOG as Id));
        assert_eq!(members(STICK), [STICK]);
    }

    /// Un combustible dure ce que valent ses kilos.
    #[test]
    fn ce_qui_brule_donne_la_chaleur_de_ses_kilos() {
        let (houille, sumi, tronc, planche) = (fuel(COAL), fuel(CHARCOAL), fuel(LOG as Id), fuel(PLANKS as Id));
        // Un bloc vaut les huit sacs que l'on y taille.
        assert!((8.0..10.0).contains(&(fuel(COAL_BLOCK as Id) / houille)), "{houille}");
        // Un tronc de six cents kilos tient un four de potier presque un jour ; un sac de houille, neuf heures.
        let h = crate::temps::HEURE;
        assert!((3.0..3.5).contains(&(sumi / h)) && (8.5..10.5).contains(&(houille / h)) && (20.0..24.0).contains(&(tronc / h)) && fuel(STICK) < 150.0, "{sumi} {houille} {tronc}");
        assert!(fuel(STONE as Id) == 0.0 && fuel(IRON_INGOT) == 0.0 && fuel(RAW_IRON) == 0.0 && planche > 0.0);
        for e in (0..w::COUNT).chain([w::KURENAI]) {
            // Chaque chose d'un bois donne la chaleur de son bois.
            let feu = |id: Id| fuel(id) / crate::pesee::fiche(id).unwrap().kg;
            let p = w::planks(e) as Id;
            for x in [w::slab(e), w::stairs(e), w::fence(e), w::gate(e), w::door(e), w::trapdoor(e)].map(|b| b as Id) {
                assert!(w::is_yomi(e) && fuel(x) == 0.0 || (feu(x) - feu(p)).abs() < 0.12 * feu(p) && fuel(x) > 10.0, "{} : {} et {}", name(x), feu(x), feu(p));
            }
        }
        let red = dyes::wool(dyes::RED) as Id;
        assert!((fuel(red) - fuel(WOOL as Id)).abs() < 0.2 * fuel(red) && fuel(dyes::carpet(dyes::RED) as Id) < fuel(red));
    }

    /// Le feu cuit, seche, emaille et charbonne ; il ne fond ni minerai ni verre.
    #[test]
    fn ce_que_le_feu_fait() {
        assert_eq!((smelt(LOG as Id), smelt(RAW_MUTTON)), (Some(CHARCOAL), Some(COOKED_MUTTON)));
        assert_eq!((meal(RAW_MUTTON), meal(COOKED_MUTTON)), (Some((2.0, 1.2)), Some((6.0, 9.6))));
        assert_eq!((smelt(CACTUS as Id), smelt_xp(CACTUS as Id)), (Some(dyes::dye(dyes::GREEN)), 1.0));
        assert_eq!((smelt(NENDO as Id), smelt_xp(NENDO as Id)), (Some(SUYAKI as Id), 0.35));
        for c in 0..dyes::COUNT {
            assert_eq!((smelt(dyes::terracotta(c) as Id), smelt_xp(dyes::terracotta(c) as Id)), (Some(dyes::glazed(c) as Id), 0.1), "raku {c}");
        }
        for id in [SUYAKI as Id, dyes::glazed(dyes::RED) as Id, dyes::powder(dyes::RED) as Id, RAW_IRON, RAW_COPPER, RAW_GOLD, SAND as Id, IRON_INGOT] {
            assert_eq!(smelt(id), None, "four : {}", name(id));
        }
    }
}
