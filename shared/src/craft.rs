//! Recettes d'artisanat, cuisson et combustibles.
use crate::blocks::*;
use crate::items::*;
use std::collections::HashMap;
use std::sync::OnceLock;

pub struct Recipe {
    pub w: usize,
    pub h: usize,
    /// w * h cases, 0 = vide.
    pub cells: Vec<Id>,
    pub out: Id,
    pub n: u8,
    /// Sans forme (crafting_shapeless) : les ingredients se posent n'importe ou dans la grille ; `cells` en
    /// donne la liste, sur une rangee.
    pub shapeless: bool,
    /// Les variantes d'une meme recette (teindre une fourrure de n'importe quelle couleur) partagent un groupe
    /// (0 : aucun) ; la liste des recettes n'en montre qu'une.
    pub group: u32,
}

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

pub(crate) fn add(v: &mut Vec<Recipe>, rows: &[&str], map: &[(char, Id)], out: Id, n: u8) {
    let w = rows[0].len();
    let cells = rows
        .iter()
        .flat_map(|r| r.chars())
        .map(|ch| map.iter().find(|(c, _)| *c == ch).map(|(_, id)| *id).unwrap_or(0))
        .collect();
    v.push(Recipe { w, h: rows.len(), cells, out, n, shapeless: false, group: 0 });
}

/// Une recette sans forme : ces ingredients, ou qu'ils soient dans la grille.
pub(crate) fn add_any(v: &mut Vec<Recipe>, ingredients: &[Id], out: Id, n: u8) {
    v.push(Recipe { w: ingredients.len(), h: 1, cells: ingredients.to_vec(), out, n, shapeless: true, group: 0 });
}

/// Une variante sans forme d'une recette de groupe.
fn add_variant(v: &mut Vec<Recipe>, ingredients: &[Id], out: Id, n: u8, group: u32) {
    v.push(Recipe { w: ingredients.len(), h: 1, cells: ingredients.to_vec(), out, n, shapeless: true, group });
}

/// Les teintures : leurs sources, leurs melanges (comme Minecraft), et la fourrure qu'elles teignent.
fn dye_recipes(v: &mut Vec<Recipe>) {
    use crate::dyes::{self, dye, wool};
    // Les sources : la poudre d'os, et chaque fleur (le lycoris, le coquelicot, en rouge ; la fleur de saboten en
    // rose ; les fleurs des champs).
    add_any(v, &[FERTILIZER], dye(dyes::WHITE), 1);
    // Le gunjo (le lapis-lazuli) : la teinture bleue.
    add_any(v, &[GUNJO], dye(dyes::BLUE), 1);
    let tall = crate::flowers::TALL;
    for b in std::iter::once(FLOWER).chain(crate::flowers::START..crate::flowers::START + crate::flowers::COUNT as B).chain(tall).chain([CACTUS_FLOWER, crate::flowers::HANABIRA, crate::flowers::NOBANA]) {
        if let Some(c) = crate::flowers::dye(b) {
            add_any(v, &[b as Id], dye(c), crate::flowers::dye_count(b));
        }
    }
    // La tanpopo doree : huit pepites d'or autour d'une tanpopo.
    add(v, &["NNN", "NTN", "NNN"], &[('N', GOLD_NUGGET), ('T', crate::flowers::TANPOPO as Id)], crate::flowers::KIN_TANPOPO as Id, 1);
    // La poche d'encre sumi donne la teinture noire.
    add_any(v, &[INK_SAC], dye(dyes::BLACK), 1);
    // La feve de kakao donne la teinture brune.
    add_any(v, &[KAKAO_MAME], dye(dyes::BROWN), 1);
    // Le kabu donne la teinture rouge.
    add_any(v, &[KABU_ITEM], dye(dyes::RED), 1);
    // Les melanges.
    let d = dye;
    add_any(v, &[d(dyes::RED), d(dyes::YELLOW)], d(dyes::ORANGE), 2);
    add_any(v, &[d(dyes::PURPLE), d(dyes::PINK)], d(dyes::MAGENTA), 2);
    add_any(v, &[d(dyes::BLUE), d(dyes::RED), d(dyes::PINK)], d(dyes::MAGENTA), 3);
    add_any(v, &[d(dyes::BLUE), d(dyes::RED), d(dyes::RED), d(dyes::WHITE)], d(dyes::MAGENTA), 4);
    add_any(v, &[d(dyes::BLUE), d(dyes::WHITE)], d(dyes::LIGHT_BLUE), 2);
    add_any(v, &[d(dyes::GREEN), d(dyes::WHITE)], d(dyes::LIME), 2);
    add_any(v, &[d(dyes::RED), d(dyes::WHITE)], d(dyes::PINK), 2);
    add_any(v, &[d(dyes::BLACK), d(dyes::WHITE)], d(dyes::GRAY), 2);
    add_any(v, &[d(dyes::GRAY), d(dyes::WHITE)], d(dyes::LIGHT_GRAY), 2);
    add_any(v, &[d(dyes::BLACK), d(dyes::WHITE), d(dyes::WHITE)], d(dyes::LIGHT_GRAY), 3);
    add_any(v, &[d(dyes::BLUE), d(dyes::GREEN)], d(dyes::CYAN), 2);
    add_any(v, &[d(dyes::BLUE), d(dyes::RED)], d(dyes::PURPLE), 2);
    // Une teinture et une fourrure d'une autre couleur : une fourrure de sa couleur (dye_*_wool). La liste des
    // recettes montre d'abord celle qui part de la fourrure blanche (de la grise claire pour la blanche).
    for c in 0..dyes::COUNT {
        let first = if c == dyes::WHITE { dyes::LIGHT_GRAY } else { dyes::WHITE };
        for w in std::iter::once(first).chain((0..dyes::COUNT).filter(|w| *w != c && *w != first)) {
            add_variant(v, &[dye(c), wool(w) as Id], wool(c) as Id, 1, 1 + c as u32);
        }
    }
    // Le mosen (les tapis) : deux fourrures cote a cote en font trois ; une teinture et un mosen d'une autre couleur,
    // un mosen de sa couleur (dye_*_carpet).
    for c in 0..dyes::COUNT {
        add(v, &["FF"], &[('F', wool(c) as Id)], dyes::carpet(c) as Id, 3);
        let first = if c == dyes::WHITE { dyes::LIGHT_GRAY } else { dyes::WHITE };
        for w in std::iter::once(first).chain((0..dyes::COUNT).filter(|w| *w != c && *w != first)) {
            add_variant(v, &[dye(c), dyes::carpet(w) as Id], dyes::carpet(c) as Id, 1, 17 + c as u32);
        }
    }
    // Les parois shoji teintes (le verre teinte) : huit parois autour d'une teinture. Les cloisons teintes (les
    // vitres) : six parois teintes en font seize, ou huit cloisons nues autour d'une teinture.
    for c in 0..dyes::COUNT {
        add(v, &["GGG", "GTG", "GGG"], &[('G', GLASS as Id), ('T', dye(c))], dyes::glass(c) as Id, 8);
        add(v, &["GGG", "GGG"], &[('G', dyes::glass(c) as Id)], dyes::pane(c) as Id, 16);
        add(v, &["CCC", "CTC", "CCC"], &[('C', SHOJI as Id), ('T', dye(c))], dyes::pane(c) as Id, 8);
    }
    // Le raku (la terre cuite teinte) : huit terres cuites suyaki autour d'une teinture. La poudre de shikkui (la
    // poudre de beton) : une teinture, quatre sables et quatre graviers, n'importe ou dans la grille, en font huit.
    // Le shikkui durci se taille en demi-blocs (trois en ligne, six) et en marches (six en escalier, quatre).
    for c in 0..dyes::COUNT {
        add(v, &["SSS", "STS", "SSS"], &[('S', SUYAKI as Id), ('T', dye(c))], dyes::terracotta(c) as Id, 8);
        let (sand, gravel) = (SAND as Id, GRAVEL as Id);
        add_any(v, &[dye(c), sand, sand, sand, sand, gravel, gravel, gravel, gravel], dyes::powder(c) as Id, 8);
        let m = [('M', dyes::concrete(c) as Id)];
        add(v, &["MMM"], &m, dyes::concrete_slab(c) as Id, 6);
        add(v, &["M  ", "MM ", "MMM"], &m, dyes::concrete_stairs(c) as Id, 4);
        // G7 : la fourrure se taille de meme (woolen_slab, woolen_stairs).
        let f = [('F', wool(c) as Id)];
        add(v, &["FFF"], &f, dyes::wool_slab(c) as Id, 6);
        add(v, &["F  ", "FF ", "FFF"], &f, dyes::wool_stairs(c) as Id, 4);
    }
    // Quatre boules d'argile refont un bloc d'argile nendo.
    add(v, &["BB", "BB"], &[('B', NENDO_BALL)], NENDO as Id, 1);
    // Le jūbako : un tansu entre deux coquilles de sazae ; une teinture et un jūbako d'une autre couleur (ou nu), un
    // jūbako de sa couleur, qui garde son contenu (voir `result`).
    add(v, &["S", "C", "S"], &[('S', SAZAE_GARA), ('C', CHEST as Id)], crate::jubako::START as Id, 1);
    for c in 0..dyes::COUNT {
        let target = crate::jubako::block(Some(c));
        for w in std::iter::once(None).chain((0..dyes::COUNT).filter(|w| *w != c).map(Some)) {
            add_variant(v, &[dye(c), crate::jubako::block(w) as Id], target as Id, 1, 49 + c as u32);
        }
    }
    // G7 : le kinchaku, une ficelle sur un cuir ; une teinture et une bourse d'une autre couleur (ou nue), une bourse
    // de sa couleur, qui garde son contenu (voir `result`).
    add(v, &["S", "L"], &[('S', STRING), ('L', LEATHER)], crate::kinchaku::KINCHAKU, 1);
    for c in 0..dyes::COUNT {
        let target = crate::kinchaku::of_color(c);
        for w in std::iter::once(crate::kinchaku::KINCHAKU).chain((0..dyes::COUNT).filter(|w| *w != c).map(crate::kinchaku::of_color)) {
            add_variant(v, &[dye(c), w], target, 1, 65 + c as u32);
        }
    }
    // G7 : une teinture et un demi-bloc (ou des marches) de fourrure d'une autre couleur (dye_*_wool_slab).
    for c in 0..dyes::COUNT {
        for w in (0..dyes::COUNT).filter(|w| *w != c) {
            add_variant(v, &[dye(c), dyes::wool_slab(w) as Id], dyes::wool_slab(c) as Id, 1, 82 + c as u32);
            add_variant(v, &[dye(c), dyes::wool_stairs(w) as Id], dyes::wool_stairs(c) as Id, 1, 98 + c as u32);
        }
    }
    // G7 : le zabuton, trois demi-blocs de fourrure en ligne (cushion) ; une teinture et un zabuton d'une autre
    // couleur, un zabuton de la sienne (dye_*_cushion).
    for c in 0..dyes::COUNT {
        add(v, &["FFF"], &[('F', dyes::wool_slab(c) as Id)], crate::zabuton::of_color(c), 1);
        for w in (0..dyes::COUNT).filter(|w| *w != c) {
            add_variant(v, &[dye(c), crate::zabuton::of_color(w)], crate::zabuton::of_color(c), 1, 114 + c as u32);
        }
    }
    // G10 : le furoshiki, trois cuirs sur une fourrure entre deux parois shoji (*_harness) ; une teinture et un
    // furoshiki d'une autre couleur, un furoshiki de la sienne (dye_*_harness) ; le hoshi-momen, huit larmes d'okubi
    // autour d'un sable des ames (dried_ghast).
    for c in 0..dyes::COUNT {
        add(v, &["LLL", "GWG"], &[('L', LEATHER), ('G', GLASS as Id), ('W', dyes::wool(c) as Id)], crate::momen::harness(c), 1);
        for w in (0..dyes::COUNT).filter(|w| *w != c) {
            add_variant(v, &[dye(c), crate::momen::harness(w)], crate::momen::harness(c), 1, 130 + c as u32);
        }
    }
    add(v, &["TTT", "TST", "TTT"], &[('T', YUREI_TEAR), ('S', SOUL_SAND as Id)], crate::momen::HOSHI_MOMEN as Id, 1);
    // Une teinture et un futon d'une autre couleur : un futon de sa couleur (dye_*_bed).
    for c in 0..dyes::COUNT {
        let first = if c == dyes::WHITE { dyes::LIGHT_GRAY } else { dyes::WHITE };
        for w in std::iter::once(first).chain((0..dyes::COUNT).filter(|w| *w != c && *w != first)) {
            add_variant(v, &[dye(c), dyes::futon(w) as Id], dyes::futon(c) as Id, 1, 33 + c as u32);
        }
    }
    // La natte goza (le lit de paille) : trois bottes de wara en ligne en font quatre.
    add(v, &["WWW"], &[('W', WARA as Id)], GOZA as Id, 4);
    // La bougie rosoku : une corde sur un rayon de cire. Une bougie de cire nue et une teinture : une bougie
    // teinte (une bougie deja teinte ne se reteint pas).
    add(v, &["C", "M"], &[('C', STRING), ('M', MITSURO)], ROSOKU as Id, 1);
    for c in 0..dyes::COUNT {
        add_any(v, &[ROSOKU as Id, dye(c)], dyes::candle(c) as Id, 1);
    }
    // La banniere nobori : six fourrures d'une couleur sur un baton. Le metier hataori : deux cordes sur deux
    // planches.
    for c in 0..dyes::COUNT {
        add(v, &["WWW", "WWW", " S "], &[('W', wool(c) as Id), ('S', STICK)], dyes::banner(c) as Id, 1);
    }
    add(v, &["SS", "PP"], &[('S', STRING), ('P', ANY_PLANKS)], LOOM as Id, 1);
    // Les katagami (les motifs de banniere) : une feuille de washi et ce qui donne son dessin. Ceux dont
    // l'ingredient n'existe pas encore ne se fabriquent pas.
    add_any(v, &[WASHI, crate::blocks::TSUTA as Id], crate::nobori::katagami_of(crate::nobori::YAMAGATA).unwrap_or(KATAGAMI), 1);
    add_any(v, &[WASHI, BRICK as Id], crate::nobori::katagami_of(crate::nobori::ISHIGAKI).unwrap_or(KATAGAMI), 1);
    add_any(v, &[WASHI, crate::flowers::NOJIGIKU as Id], crate::nobori::katagami_of(crate::nobori::KIKU).unwrap_or(KATAGAMI), 1);
    // G8 : la lanterne hantee (la tete de chochin-obake), le crane dokuro (le crane de gashadokuro), le mitsudomoe
    // (la kin-ringo enchantee) ; le globe se vend chez l'ezushi.
    add_any(v, &[WASHI, crate::dokuro::CHOCHIN as Id], crate::nobori::katagami_of(crate::nobori::CHOCHIN).unwrap_or(KATAGAMI), 1);
    add_any(v, &[WASHI, crate::dokuro::GASHA as Id], crate::nobori::katagami_of(crate::nobori::DOKURO).unwrap_or(KATAGAMI), 1);
    add_any(v, &[WASHI, KIN_RINGO_KAMI], crate::nobori::katagami_of(crate::nobori::TOMOE).unwrap_or(KATAGAMI), 1);
}

/// Recettes du jeu suivies de celles des mods de la partie. Remplacees a chaque changement de mods ;
/// l'ancienne liste reste en memoire (quelques centaines d'octets), car on a pu en garder des references.
static ALL: std::sync::RwLock<Option<&'static [Recipe]>> = std::sync::RwLock::new(None);

/// Toutes les recettes : celles du jeu, puis celles des mods. Leur rang sert a les designer sur le reseau.
pub fn recipes() -> &'static [Recipe] {
    ALL.read().ok().and_then(|a| *a).unwrap_or_else(builtin)
}

/// Ajoute les recettes des mods a la suite de celles du jeu.
pub fn set_mod_recipes(defs: &[crate::mods::RecipeDef]) {
    let mut all: Vec<Recipe> = builtin().iter().map(|r| Recipe { w: r.w, h: r.h, cells: r.cells.clone(), out: r.out, n: r.n, shapeless: r.shapeless, group: r.group }).collect();
    for d in defs {
        let (w, h) = (d.w as usize, d.h as usize);
        if (1..=3).contains(&w) && (1..=3).contains(&h) && d.cells.len() == w * h && d.out != 0 && d.n > 0 {
            all.push(Recipe { w, h, cells: d.cells.clone(), out: d.out, n: d.n, shapeless: false, group: 0 });
        }
    }
    if let Ok(mut slot) = ALL.write() {
        // Sans recette de mod, on revient simplement a la liste du jeu.
        *slot = if defs.is_empty() { None } else { Some(Box::leak(all.into_boxed_slice())) };
    }
}

pub(crate) fn du_jeu() -> &'static [Recipe] {
    builtin()
}
fn builtin() -> &'static [Recipe] {
    static R: OnceLock<Vec<Recipe>> = OnceLock::new();
    R.get_or_init(|| {
        let mut v = Vec::new();
        // Les planches de n'importe quelle essence font l'affaire partout ou Minecraft demande `#planks`.
        let (p, c, s) = (ANY_PLANKS, COBBLE as Id, STICK);
        // Le four et les outils de pierre acceptent toutes les pierres de muraille.
        let stone = ANY_STONE;
        // Un tronc donne quatre planches de son essence, ecorce ou non, tronc ou bois. Quatre troncs en carre
        // donnent trois bois, a l'ecorce sur six faces ; quatre troncs ecorces, trois bois ecorces.
        // Les tiges de Yomi comme les troncs : quatre planches, trois hyphes.
        for e in (0..crate::woods::COUNT).chain([crate::woods::KURENAI, crate::woods::ASAGI]).chain(crate::woods::neuves()) {
            use crate::woods as w;
            add(&mut v, &["L"], &[('L', logs_of(e))], w::planks(e) as Id, 4);
            add(&mut v, &["LL", "LL"], &[('L', w::log(e) as Id)], w::wood(e) as Id, 3);
            add(&mut v, &["LL", "LL"], &[('L', w::stripped_log(e) as Id)], w::stripped_wood(e) as Id, 3);
        }
        // Le bambou : neuf tiges en carre, une botte ; une botte, ecorcee ou non, deux planches de bambou.
        {
            use crate::woods as w;
            add(&mut v, &["BBB", "BBB", "BBB"], &[('B', BAMBOO as Id)], w::log(w::TAKE) as Id, 1);
            add(&mut v, &["L"], &[('L', w::log(w::TAKE) as Id)], w::planks(w::TAKE) as Id, 2);
            add(&mut v, &["L"], &[('L', w::stripped_log(w::TAKE) as Id)], w::planks(w::TAKE) as Id, 2);
        }
        add(&mut v, &["P", "P"], &[('P', p)], STICK, 4);
        add(&mut v, &["PP", "PP"], &[('P', p)], CRAFT as Id, 1);
        add(&mut v, &["C", "S"], &[('C', ANY_COAL), ('S', s)], TORCH as Id, 4);
        add(&mut v, &["N", "C", "S"], &[('N', COPPER_NUGGET), ('C', ANY_COAL), ('S', s)], COPPER_TORCH as Id, 4);
        add(&mut v, &["CCC", "C C", "CCC"], &[('C', stone)], FURNACE as Id, 1);
        add(&mut v, &["PPP", "P P", "PPP"], &[('P', p)], CHEST as Id, 1);
        // Le taru : six planches et deux demi-blocs de bois.
        add(&mut v, &["PHP", "P P", "PHP"], &[('P', p), ('H', ANY_WOOD_SLAB)], TARU as Id, 1);
        for (tier, mat) in [(0, p), (1, stone), (2, IRON_INGOT), (3, DIAMOND), (5, COPPER_INGOT), (6, GOLD_INGOT)] {
            let m = [('X', mat), ('S', s)];
            add(&mut v, &["XXX", " S ", " S "], &m, tool_id(PICK, tier), 1);
            add(&mut v, &["XX", "XS", " S"], &m, tool_id(AXE, tier), 1);
            add(&mut v, &["X", "S", "S"], &m, tool_id(SHOVEL, tier), 1);
            add(&mut v, &["X", "X", "S"], &m, tool_id(SWORD, tier), 1);
            add(&mut v, &["XX", " S", " S"], &m, tool_id(HOE, tier), 1);
            add(&mut v, &["  X", " S ", "S  "], &m, hoko_id(tier), 1);
        }
        // Armures : casque, cuirasse, cuissards et jambieres, dans la matiere choisie.
        for (tier, mat) in [(0, LEATHER), (1, BAMBOO as Id), (2, IRON_INGOT), (3, GOLD_INGOT), (4, DIAMOND), (6, COPPER_INGOT)] {
            let m = [('X', mat)];
            add(&mut v, &["XXX", "X X"], &m, armor_id(HEAD, tier), 1);
            add(&mut v, &["X X", "XXX", "XXX"], &m, armor_id(BODY, tier), 1);
            add(&mut v, &["XXX", "X X", "X X"], &m, armor_id(LEGS, tier), 1);
            add(&mut v, &["X X", "X X"], &m, armor_id(FEET, tier), 1);
        }
        // Les montures : la selle (trois cuirs sur un lingot de fer), le bajo de cuir (sept cuirs), le bajo de
        // tamahagane forge sur celui de diamant ; le daikon au bout d'un baton (la canne et le daikon en
        // diagonale). Les bajo de fer, d'or, de diamant et d'akagane ne se trouvent que dans les coffres.
        add(&mut v, &[" X ", "XIX"], &[('X', LEATHER), ('I', IRON_INGOT)], SADDLE, 1);
        add(&mut v, &["X X", "XXX", "X X"], &[('X', LEATHER)], BAJO_LEATHER, 1);
        add(&mut v, &["R ", " D"], &[('R', FISHING_ROD), ('D', CARROT_ITEM)], DAIKON_STICK, 1);
        add(&mut v, &["R ", " D"], &[('R', FISHING_ROD), ('D', crate::blocks::REISHI as Id)], REISHI_STICK, 1);
        // Cuisine : le riz se cuit d'abord, puis se faconne.
        // L'onigiri, de trois gerbes comme le pain de trois bles (G8).
        add(&mut v, &["RRR"], &[('R', WHEAT_ITEM)], BREAD, 1);
        add(&mut v, &["F", "R"], &[('F', RAW_FISH), ('R', COOKED_RICE)], SUSHI, 2);
        add(&mut v, &["SSS"], &[('S', SOY_BEANS)], TOFU, 1);
        add(&mut v, &["P P", " P "], &[('P', p)], BOWL, 4);
        add(&mut v, &["TN", "SB"], &[('T', TOFU), ('N', NORI), ('S', SOY_BEANS), ('B', BOWL)], MISO_SOUP, 1);
        // Le kinoko-jiru (mushroom_stew) : sans forme, un bol et deux champignons, pareils ou non (shiitake, benitengu,
        // saru-no-koshikake).
        {
            use crate::blocks::{BENITENGU, SARU, SHIITAKE};
            let k = [SHIITAKE as Id, BENITENGU as Id, SARU as Id];
            for i in 0..3 {
                for j in i..3 {
                    add_any(&mut v, &[BOWL, k[i], k[j]], KINOKO_JIRU, 1);
                }
            }
        }
        // G7 : l'ayashii-jiru (suspicious_stew), sans forme : un bol, deux champignons et une petite fleur.
        {
            use crate::blocks::{BENITENGU, SARU, SHIITAKE};
            let k = [SHIITAKE as Id, BENITENGU as Id, SARU as Id];
            let flowers = std::iter::once(FLOWER).chain(crate::flowers::START..crate::flowers::START + crate::flowers::COUNT as B).filter(|b| crate::ayashi::flower_effect(*b).is_some());
            for f in flowers {
                for i in 0..3 {
                    for j in i..3 {
                        add_variant(&mut v, &[BOWL, k[i], k[j], f as Id], AYASHI_JIRU, 1, 81);
                    }
                }
            }
        }
        // La nafuda (name_tag) : un washi et une pepite en biais.
        for nugget in [IRON_NUGGET, GOLD_NUGGET, COPPER_NUGGET] {
            add(&mut v, &[" N", "W "], &[('N', nugget), ('W', WASHI)], NAFUDA, 1);
        }
        // Le kabu-jiru, comme la soupe de betteraves : six kabu sur un bol.
        add(&mut v, &["KKK", "KKK", " B "], &[('K', KABU_ITEM), ('B', BOWL)], KABU_JIRU, 1);
        // Le biscuit au kakao : une feve entre deux gerbes de riz, huit biscuits (le cookie).
        add(&mut v, &["RKR"], &[('R', WHEAT_ITEM), ('K', KAKAO_MAME)], KUKKI, 8);
        // Deux mousses, trois tapis de mousse.
        add(&mut v, &["MM"], &[('M', crate::blocks::MOSS as Id)], crate::blocks::MOSS_CARPET as Id, 3);
        add(&mut v, &["MM"], &[('M', crate::blocks::HAIGOKE as Id)], crate::blocks::HAIGOKE_SHIKI as Id, 3);
        // Neuf amas d'urushi font un bloc, qui les rend ; un bloc d'urushi entre deux buches de yanagi fait un coeur.
        add(&mut v, &["UUU", "UUU", "UUU"], &[('U', URUSHI_KAI as Id)], URUSHI as Id, 1);
        add_any(&mut v, &[URUSHI as Id], URUSHI_KAI as Id, 9);
        add(&mut v, &["L", "U", "L"], &[('L', crate::woods::log(crate::woods::YANAGI) as Id), ('U', URUSHI as Id)], KODAMA as Id, 1);
        // La boue et une gerbe de riz font la boue tassee ; la boue et les racines du hirugi, les racines boueuses.
        add_any(&mut v, &[crate::blocks::DORO as Id, WHEAT_ITEM], crate::blocks::DORO_KATAME as Id, 1);
        add_any(&mut v, &[crate::blocks::DORO as Id, crate::blocks::HIRUGI_NE as Id], crate::blocks::DORO_NE as Id, 1);
        add(&mut v, &["MD", "TB"], &[('M', COOKED_MEAT), ('D', CARROT_ITEM), ('T', TOFU), ('B', BOWL)], NABE, 1);
        // Le nabe d'usagi (le ragout de lapin) : l'usagi grille, le daikon, l'edamame (la pomme de terre cuite), un
        // champignon des deux et un bol.
        for kinoko in [crate::blocks::SHIITAKE as Id, crate::blocks::BENITENGU as Id] {
            add(&mut v, &[" U ", "DEK", " B "], &[('U', COOKED_USAGI), ('D', CARROT_ITEM), ('E', EDAMAME), ('K', kinoko), ('B', BOWL)], NABE, 1);
        }
        // Quatre peaux d'usagi font un cuir.
        add(&mut v, &["UU", "UU"], &[('U', USAGI_HIDE)], LEATHER, 1);
        // La carapace de kappa : cinq ecailles d'umigame, en casque.
        add(&mut v, &["SSS", "S S"], &[('S', UMIGAME_UROKO)], KAPPA_SHELL, 1);
        // L'armure d'okami : six ecailles de senzankō.
        add(&mut v, &["S  ", "SSS", "S S"], &[('S', SENZANKO_UROKO)], OKAMI_YOROI, 1);
        add(&mut v, &["D", "B"], &[('D', DRIED_TEA), ('B', BOWL)], GREEN_TEA, 1);
        add(&mut v, &["OY", "FD"], &[('O', BREAD), ('Y', TAMAGOYAKI), ('F', COOKED_FISH), ('D', CARROT_ITEM)], BENTO, 1);
        // Une kabocha donne quatre graines, comme la citrouille ; une tranche de suika, une graine ; neuf tranches,
        // la suika entiere ; la tarte : une kabocha, un kuromitsu et un oeuf.
        add(&mut v, &["K"], &[('K', KABOCHA as Id)], KABOCHA_SEEDS, 4);
        add(&mut v, &["L"], &[('L', SUIKA_SLICE)], SUIKA_SEEDS, 1);
        add(&mut v, &["LLL", "LLL", "LLL"], &[('L', SUIKA_SLICE)], crate::blocks::SUIKA as Id, 1);
        add_any(&mut v, &[KABOCHA as Id, KUROMITSU, EGG], KABOCHA_PAI, 1);
        add(&mut v, &["L"], &[('L', KABOCHA_SLICE)], KABOCHA_SEEDS, 1);
        // Ferme.
        add(&mut v, &["B"], &[('B', BONE)], FERTILIZER, 3);
        // Le composteur : sept demi-blocs de bois (`#wooden_slabs`). Le gril et le foyer : des troncs de n'importe
        // quelle essence (`#logs`).
        add(&mut v, &["H H", "H H", "HHH"], &[('H', ANY_WOOD_SLAB)], COMPOSTER as Id, 1);
        add(&mut v, &[" L ", "LFL", " L "], &[('L', ANY_LOG), ('F', FURNACE as Id)], SMOKER as Id, 1);
        // L'ishikiri-dai : un lingot de fer sur trois pierres. Sans elle, quatre moellons se dressent au burin en trois pierres.
        add(&mut v, &["CC", "CC"], &[('C', c)], STONE as Id, 3);
        add(&mut v, &[" I ", "SSS"], &[('I', IRON_INGOT), ('S', stone)], crate::blocks::ISHIKIRI as Id, 1);
        add(&mut v, &[" S ", "SCS", "LLL"], &[('S', s), ('C', ANY_COAL), ('L', ANY_LOG)], IRORI as Id, 1);
        add(&mut v, &[" I", "I "], &[('I', IRON_INGOT)], SHEARS, 1);
        add(&mut v, &["  S", " ST", "S T"], &[('S', s), ('T', STRING)], FISHING_ROD, 1);
        add(&mut v, &["B", "B"], &[('B', BAMBOO as Id)], STICK, 1);
        add(&mut v, &["SS", "SS"], &[('S', STRING)], WOOL as Id, 1);
        // Le futon : trois fourrures d'une couleur sur trois planches (les lits de chaque couleur).
        for c in 0..crate::dyes::COUNT {
            add(&mut v, &["WWW", "PPP"], &[('W', crate::dyes::wool(c) as Id), ('P', p)], crate::dyes::futon(c) as Id, 1);
        }
        dye_recipes(&mut v);
        // Armes.
        let iron = IRON_INGOT;
        add(&mut v, &["I", "S"], &[('I', iron), ('S', s)], TANTO, 1);
        // Le yari (le trident) ne se forge pas : il vient des funayurei et des coffres scelles (G8).
        add(&mut v, &[" II", " S ", "S  "], &[('I', iron), ('S', s)], NAGINATA, 1);
        add(&mut v, &[" I ", "III", " S "], &[('I', iron), ('S', s)], TETSUBO, 1);
        // Le tetsubō de la generation 2 : le cœur de fer sur un manche de kama (mace).
        add(&mut v, &["C", "R"], &[('C', crate::shiren::KAKU as Id), ('R', KAMA_E)], TETSUBO, 1);
        add(&mut v, &[" BT", "B T", " BT"], &[('B', BAMBOO as Id), ('T', STRING)], YUMI, 1);
        // Le dokyu : trois batons, un lingot de fer, deux fils et un crochet.
        add(&mut v, &["SIS", "THT", " S "], &[('S', STICK), ('I', IRON_INGOT), ('T', STRING), ('H', crate::blocks::HOOK as Id)], DOKYU, 1);
        // La tsuna (la laisse) : cinq fils, deux carres et un en bas a droite, donnent deux tsuna.
        // Quatre fils noues autour d'un mochi (la laisse : une boule de slime).
        add(&mut v, &["TT ", "TG ", "  T"], &[('T', STRING), ('G', MOCHI)], TSUNA, 2);
        add(&mut v, &["F", "S", "E"], &[('F', FLINT), ('S', s), ('E', FEATHER)], ARROW, 4);
        add(&mut v, &["I", "T"], &[('I', iron), ('T', STRING)], KUNAI, 4);
        add(&mut v, &["PIP", "PPP", " P "], &[('P', p), ('I', iron)], SHIELD, 1);
        // Tamahagane : quatre eclats d'acier de sable de fer, soudes a la forge (il n'y entre pas d'or).
        add(&mut v, &["TT", "TT"], &[('T', TAMA_SHARD)], TAMAHAGANE, 1);
        add(&mut v, &["B"], &[('B', BONE_BLOCK as Id)], FERTILIZER, 9);
        // Bois laque : des planches teintes a la fleur de higanbana.
        add(&mut v, &["PPP", "PFP", "PPP"], &[('P', p), ('F', FLOWER as Id)], VERMILION as Id, 8);
        // Enchantements : l'autel, ses bibliotheques, et l'enclume.
        add(&mut v, &[" L ", "DOD", "OOO"], &[('L', BOOK), ('D', DIAMOND), ('O', OBSIDIAN as Id)], ENCHANT_TABLE as Id, 1);
        // Comme Minecraft : trois roseaux (ici du bambou) font trois feuilles de papier washi, trois feuilles
        // et un cuir un livre, trois livres et six planches une bibliotheque.
        add(&mut v, &["BBB"], &[('B', SATOKIBI as Id)], WASHI, 3);
        add_any(&mut v, &[WASHI, WASHI, WASHI, LEATHER], BOOK, 1);
        add_any(&mut v, &[BOOK, INK_SAC, FEATHER], WRITABLE_BOOK, 1);
        // Le shodana : planches, demi-blocs de bois, planches ; la table du yumi-shi : deux silex sur quatre planches.
        add(&mut v, &["PPP", "SSS", "PPP"], &[('P', p), ('S', ANY_WOOD_SLAB)], crate::blocks::SHODANA as Id, 1);
        add(&mut v, &["FF", "PP", "PP"], &[('F', FLINT), ('P', p)], crate::blocks::YUMISHI as Id, 1);
        // Le kendai : trois demi-blocs de bois, une bibliotheque, un demi-bloc dessous.
        add(&mut v, &["SSS", " B ", " S "], &[('S', ANY_WOOD_SLAB), ('B', BOOKSHELF as Id)], crate::blocks::KENDAI as Id, 1);
        add(&mut v, &["PPP", "LLL", "PPP"], &[('P', p), ('L', BOOK)], BOOKSHELF as Id, 1);
        add(&mut v, &["BBB", " I ", "III"], &[('B', IRON_BLOCK as Id), ('I', IRON_INGOT)], ANVIL as Id, 1);
        // Remedes : le tokkuri (trois verres font trois fioles), l'alambic yakuen (un baton de braise sur
        // trois pierres), et les ingredients ; G47 : le baton de braise donne deux poudres.
        add(&mut v, &["G G", " G "], &[('G', GLASS as Id)], TOKKURI, 3);
        add(&mut v, &[" E ", "CCC"], &[('E', HONOO_BO), ('C', COBBLE as Id)], YAKUEN as Id, 1);
        add(&mut v, &["B"], &[('B', HONOO_BO)], HONOO_KONA, 2);
        // Huit pepites d'or autour d'un daikon ou d'une tranche de kabocha (la carotte et la pasteque dorees).
        add(&mut v, &["GGG", "GDG", "GGG"], &[('G', GOLD_NUGGET), ('D', CARROT_ITEM)], GOLDEN_DAIKON, 1);
        // La kin-ringo : huit lingots d'or autour d'une pomme.
        add(&mut v, &["GGG", "GAG", "GGG"], &[('G', GOLD_INGOT), ('A', APPLE)], KIN_RINGO, 1);
        // Le manche de kama du kamaitachi : quatre kazedama.
        add(&mut v, &["R"], &[('R', KAMA_E)], KAZEDAMA, 4);
        add(&mut v, &["GGG", "GKG", "GGG"], &[('G', GOLD_NUGGET), ('K', SUIKA_SLICE)], GOLDEN_KABOCHA, 1);
        add(&mut v, &["B"], &[('B', SATOKIBI as Id)], KUROMITSU, 1);
        add(&mut v, &["RR"], &[('R', COOKED_RICE)], MOCHI, 1);
        // Neuf mochi font un bloc de mochi (et inversement) ; quatre kuromitsu, un bloc de mizuame.
        add(&mut v, &["MMM", "MMM", "MMM"], &[('M', MOCHI)], MOCHI_BLOCK as Id, 1);
        add(&mut v, &["M"], &[('M', MOCHI_BLOCK as Id)], MOCHI, 9);
        // Comme le bloc de miel : quatre hachimitsu ; et le miel donne trois kuromitsu (le sucre).
        add(&mut v, &["HH", "HH"], &[('H', HACHIMITSU)], MIZUAME_BLOCK as Id, 1);
        add(&mut v, &[" T ", "TMT", " T "], &[('M', MIZUAME_BLOCK as Id), ('T', TOKKURI)], HACHIMITSU, 4);
        add(&mut v, &["H"], &[('H', HACHIMITSU)], KUROMITSU, 3);
        // La su-bako : six planches et trois mitsuro ; quatre mitsuro, un bloc de cire.
        add(&mut v, &["PPP", "MMM", "PPP"], &[('P', p), ('M', MITSURO)], BEEHIVE as Id, 1);
        add(&mut v, &["MM", "MM"], &[('M', MITSURO)], WAX_BLOCK as Id, 1);
        // La neige : quatre boules font un bloc, trois blocs six couches.
        add(&mut v, &["SS", "SS"], &[('S', SNOWBALL)], SNOW_BLOCK as Id, 1);
        add(&mut v, &["BBB"], &[('B', SNOW_BLOCK as Id)], SNOW_LAYER as Id, 6);
        add_any(&mut v, &[HONOO_KONA, MOCHI], EMBER_CREAM, 1);
        add(&mut v, &["SKR"], &[('S', SPIDER_EYE), ('K', KUROMITSU), ('R', SHIITAKE as Id)], FERMENTED_EYE, 1);
        // Huit fleches autour d'une fiole de brume : huit ya enduites de son remede.
        add(&mut v, &["AAA", "ALA", "AAA"], &[('A', ARROW), ('L', LINGERING_POTION)], TIPPED_ARROW, 8);
        // La hotaru-ya : une ya entre quatre cristaux de braise, deux de faites.
        add(&mut v, &[" E ", "EAE", " E "], &[('E', EMBER_CRYSTAL), ('A', ARROW)], HOTARU_YA, 2);
        // La meule toishi : deux batons, une dalle de pierre, deux planches.
        add(&mut v, &["SLS", "P P"], &[('S', s), ('L', STONE_SLAB as Id), ('P', p)], TOISHI as Id, 1);
        // Le tamahagane se forge a la kajiba (voir `kajiba`) ; l'etabli recopie son gabarit : sept diamants autour,
        // de la roche de Yomi dessous.
        add(&mut v, &["DTD", "DRD", "DDD"], &[('D', DIAMOND), ('T', TAMA_GABARIT), ('R', ABYSS_ROCK as Id)], TAMA_GABARIT, 2);
        // Les gabarits maki-e se recopient de meme, chacun sur son bloc.
        for k in 0..crate::makie::PATTERNS {
            let tp = crate::makie::template(k);
            add(&mut v, &["DTD", "DRD", "DDD"], &[('D', DIAMOND), ('T', tp), ('R', crate::makie::base(k))], tp, 2);
        }
        // L'ezu-dai : deux washi sur quatre planches.
        add(&mut v, &["WW", "PP", "PP"], &[('W', WASHI), ('P', p)], crate::ezu::EZUDAI as Id, 1);
        // La kajiba : deux lingots de fer sur quatre planches.
        add(&mut v, &["II", "PP", "PP"], &[('I', IRON_INGOT), ('P', p)], crate::blocks::KAJIBA as Id, 1);
        add(&mut v, &["I I", " I "], &[('I', IRON_INGOT)], BUCKET, 1);
        add(&mut v, &["I ", " F"], &[('I', IRON_INGOT), ('F', FLINT)], LIGHTER, 1);
        add(&mut v, &["III", "III", "III"], &[('I', IRON_INGOT)], IRON_BLOCK as Id, 1);
        // Neuf glaces font une glace tassee, neuf glaces tassees une glace bleue.
        add(&mut v, &["III", "III", "III"], &[('I', ICE as Id)], crate::kori::ASSHUKU as Id, 1);
        add(&mut v, &["III", "III", "III"], &[('I', crate::kori::ASSHUKU as Id)], crate::kori::AOGORI as Id, 1);
        // Le phare tōrō : trois verres, l'etoile d'Orochi entre deux, trois obsidiennes dessous.
        add(&mut v, &["GGG", "GSG", "OOO"], &[('G', crate::blocks::GLASS as Id), ('S', OROCHI_HOSHI), ('O', crate::blocks::OBSIDIAN as Id)], crate::toro::TORO as Id, 1);
        // Le shinbitsu : huit obsidiennes autour d'une perle d'esprit (l'oeil de Ryujin viendra avec E7).
        add(&mut v, &["OOO", "OPO", "OOO"], &[('O', crate::blocks::OBSIDIAN as Id), ('P', crate::jingu::RYUJIN_ME)], crate::shinbitsu::SHINBITSU as Id, 1);
        add(&mut v, &["B"], &[('B', IRON_BLOCK as Id)], IRON_INGOT, 9);
        // Les autres blocs de stockage, et les pepites : neuf pour un, un pour neuf.
        for (small, big) in [
            (GOLD_INGOT, GOLD_BLOCK as Id),
            (DIAMOND, DIAMOND_BLOCK as Id),
            (COAL, COAL_BLOCK as Id),
            (RAW_IRON, RAW_IRON_BLOCK as Id),
            (RAW_GOLD, RAW_GOLD_BLOCK as Id),
            (RAW_COPPER, RAW_COPPER_BLOCK as Id),
            (IRON_NUGGET, IRON_INGOT),
            (GOLD_NUGGET, GOLD_INGOT),
            (COPPER_NUGGET, COPPER_INGOT),
            (COPPER_INGOT, COPPER_BLOCK as Id),
            (GUNJO, GUNJO_BLOCK as Id),
            (KOBAN, crate::toro::KOBAN_BLOCK as Id),
            (TAMAHAGANE, crate::toro::TAMAHAGANE_BLOCK as Id),
        ] {
            add(&mut v, &["XXX", "XXX", "XXX"], &[('X', small)], big, 1);
            add(&mut v, &["X"], &[('X', big)], small, 9);
        }
        // L'akagane ouvrage. Le bloc cire rend lui aussi ses neuf lingots. Pour chaque patine, cire ou non : quatre
        // blocs en carre font quatre akagane tailles ; trois tailles, six demi-blocs ; six en escalier, quatre
        // marches ; deux demi-blocs l'un sur l'autre, l'akagane cisele ; quatre blocs en losange, quatre grilles ;
        // trois blocs autour d'un verre, sur un fil, quatre ampoules. Le rayon de miel
        // (mitsuro) cire chaque variante.
        {
            use crate::copper::{self as cu, id as cid};
            add(&mut v, &["X"], &[('X', cid(cu::BLOCK, 0, true) as Id)], COPPER_INGOT, 9);
            for waxed in [false, true] {
                for age in 0..cu::AGES {
                    let k = |form: u8| cid(form, age, waxed) as Id;
                    add(&mut v, &["MM", "MM"], &[('M', k(cu::BLOCK))], k(cu::CUT), 4);
                    add(&mut v, &["MMM"], &[('M', k(cu::CUT))], k(cu::SLAB), 6);
                    add(&mut v, &["M  ", "MM ", "MMM"], &[('M', k(cu::CUT))], k(cu::STAIRS), 4);
                    add(&mut v, &["H", "H"], &[('H', k(cu::SLAB))], k(cu::CHISELED), 1);
                    add(&mut v, &[" M ", "M M", " M "], &[('M', k(cu::BLOCK))], k(cu::GRATE), 4);
                    add(&mut v, &[" C ", "CGC", " W "], &[('C', k(cu::BLOCK)), ('G', GLASS as Id), ('W', WIRE as Id)], k(cu::BULB), 4);
                }
            }
            for form in 0..cu::FORMS {
                for age in 0..cu::AGES {
                    add_any(&mut v, &[cid(form, age, false) as Id, MITSURO], cid(form, age, true) as Id, 1);
                }
            }
        }
        // Koshi, kusari, tsuri-doro et hiraishin : de fer, ou d'akagane neuf (il verdit ensuite). Six lingots en deux
        // rangees font deux grilles de trois kilos ; une pepite, un lingot, une pepite, une chaine ; huit pepites autour d'une
        // lanterne de papier, un tsuri-doro ; trois lingots d'akagane debout, un hiraishin. La pepite d'akagane
        // sur un charbon et un baton donne quatre bonbori a flamme verte.
        add(&mut v, &["III", "III"], &[('I', IRON_INGOT)], IRON_BARS as Id, 2);
        add(&mut v, &["III", "III"], &[('I', COPPER_INGOT)], COPPER_BARS as Id, 2);
        add(&mut v, &["N", "I", "N"], &[('N', IRON_NUGGET), ('I', IRON_INGOT)], IRON_CHAIN as Id, 1);
        add(&mut v, &["N", "I", "N"], &[('N', COPPER_NUGGET), ('I', COPPER_INGOT)], COPPER_CHAIN as Id, 1);
        add(&mut v, &["NNN", "NTN", "NNN"], &[('N', IRON_NUGGET), ('T', TORCH as Id)], LANTERN as Id, 1);
        add(&mut v, &["NNN", "NTN", "NNN"], &[('N', COPPER_NUGGET), ('T', COPPER_TORCH as Id)], COPPER_LANTERN as Id, 1);
        // Les blocs des âmes (G4) : la lanterne d'onibi (le charbon et le baton sur le sable ou la terre des âmes), son
        // tsuri-dōrō, l'irori d'onibi ; le tōrō de rappel (six obsidiennes en larmes autour de trois blocs de braise).
        for soul in [SOUL_SAND as Id, crate::yomi::TAMA_TSUCHI as Id] {
            add(&mut v, &["C", "S", "A"], &[('C', ANY_COAL), ('S', s), ('A', soul)], crate::tamashii::TORCH as Id, 4);
            add(&mut v, &[" S ", "SAS", "LLL"], &[('S', s), ('A', soul), ('L', ANY_LOG)], crate::tamashii::IRORI as Id, 1);
        }
        add(&mut v, &["NNN", "NTN", "NNN"], &[('N', IRON_NUGGET), ('T', crate::tamashii::TORCH as Id)], crate::tamashii::TORO as Id, 1);
        add(&mut v, &["CCC", "GGG", "CCC"], &[('C', crate::tamashii::NAMIDA as Id), ('G', EMBER as Id)], crate::tamashii::ANCHOR as Id, 1);
        add(&mut v, &["I", "I", "I"], &[('I', COPPER_INGOT)], LIGHTNING_ROD as Id, 1);
        // Trappes et porte de metal : quatre lingots de fer ou d'akagane en carre, une trappe ; six lingots
        // d'akagane, une porte. Celles de bois sont plus bas, avec la menuiserie de chaque essence.
        add(&mut v, &["II", "II"], &[('I', IRON_INGOT)], IRON_TRAPDOOR as Id, 1);
        add(&mut v, &["II", "II"], &[('I', COPPER_INGOT)], COPPER_TRAPDOOR as Id, 1);
        add(&mut v, &["II", "II", "II"], &[('I', COPPER_INGOT)], COPPER_DOOR as Id, 1);
        // Le tansu d'akagane : un tansu entoure de huit lingots d'akagane ; la kabocha-chochin : une kabocha
        // sculptee sur une lanterne de papier.
        add(&mut v, &["III", "ICI", "III"], &[('I', COPPER_INGOT), ('C', CHEST as Id)], COPPER_CHEST as Id, 1);
        add(&mut v, &["K", "T"], &[('K', CARVED_KABOCHA as Id), ('T', TORCH as Id)], KABOCHA_LANTERN as Id, 1);
        add(&mut v, &["S", "C"], &[('S', s), ('C', c)], LEVER as Id, 1);
        // Le vrai courant (docs/plan-science.md) : du cuivre etire en fil, un voyant, une lampe a filament de
        // bambou, comme celle d'Edison. L'atelier : un marbre de pierre sur un etabli, le metal vient apres.
        // Dix millimetres carres, comme le compte le noyau : quatre-vingt-dix grammes par metre.
        add(&mut v, &["CC"], &[('C', COPPER_INGOT)], WIRE as Id, 24);
        add(&mut v, &["G", "W"], &[('G', GLASS as Id), ('W', WIRE as Id)], SIGTORCH as Id, 2);
        add(&mut v, &["G", "W", "B"], &[('G', GLASS as Id), ('W', WIRE as Id), ('B', BAMBOO as Id)], LAMP as Id, 2);
        add(&mut v, &["SSS", " T "], &[('S', stone), ('T', CRAFT as Id)], crate::apport::ATELIER as Id, 1);
        add(&mut v, &["WGW", "III"], &[('I', IRON_INGOT), ('W', WIRE as Id), ('G', GLASS as Id)], crate::apport::MULTIMETRE, 1);
        add(&mut v, &["WGW", "CIC"], &[('I', IRON_INGOT), ('C', COPPER_INGOT), ('W', WIRE as Id), ('G', GLASS as Id)], crate::apport::ANALYSEUR, 1);
        add(&mut v, &["WGG", "CIC"], &[('I', IRON_INGOT), ('C', COPPER_INGOT), ('W', WIRE as Id), ('G', GLASS as Id)], crate::apport::OSCILLOSCOPE, 1);
        // La cle qui detache un engin du monde ; une courroie de cuir d'une poulie a l'autre.
        add(&mut v, &["I I", "III", " I "], &[('I', IRON_INGOT)], crate::apport::CLE_MECANICIEN, 1);
        add(&mut v, &["CCC", "C C", "CCC"], &[('C', LEATHER)], crate::apport::COURROIE, 4);
        // Les machines de l'atelier (`ateliers`) : chacune se fait de celles qui la precedent.
        {
            use crate::apport as ap;
            let (i, g, w) = (('I', IRON_INGOT), ('G', GLASS as Id), ('W', WIRE as Id));
            let (c, k) = (('C', ap::CHASSIS as Id), ('K', IRON_BLOCK as Id));
            add(&mut v, &["I I", " I ", "I I"], &[i], ap::CHASSIS as Id, 2);
            add(&mut v, &["GWI", "IBI", " T "], &[i, g, w, ('B', COPPER_INGOT), ('T', CRAFT as Id)], ap::TOUR_HORLOGER as Id, 1);
            add(&mut v, &["GWG", "KTK", "CCC"], &[g, w, k, c, ('T', ap::TOUR_HORLOGER as Id)], ap::CENTRE_USINAGE as Id, 1);
            add(&mut v, &["GWG", "BTB", "ICI"], &[g, w, i, c, ('B', COPPER_INGOT), ('T', ap::TOUR_HORLOGER as Id)], ap::GRAVEUSE_CARTES as Id, 1);
            // Une lampe a mercure, des lentilles de quartz.
            add(&mut v, &["GMG", "WVW", "CCC"], &[('G', ap::CRISTAL_ROCHE), ('M', ap::MERCURE), w, c, ('V', ap::GRAVEUSE_CARTES as Id)], ap::ALIGNEUR as Id, 1);
            // A 193 nanometres, les lentilles sont en fluorine.
            add(&mut v, &["FMF", "WAW", "CVC"], &[('F', ap::FLUORITE), ('M', WATER_BUCKET), w, c, ('A', ap::ALIGNEUR as Id), ('V', ap::CENTRE_USINAGE as Id)], ap::SCANNER_DUV as Id, 1);
            // De l'etain que frappe un laser, des miroirs de molybdene et de silicium.
            add(&mut v, &["MSM", "EDE", "CVC"], &[('M', ap::LINGOT_MOLYBDENE), ('S', crate::yomi::SEKIEI), ('E', ap::LINGOT_ETAIN), c, ('D', ap::SCANNER_DUV as Id), ('V', ap::CENTRE_USINAGE as Id)], ap::SCANNER_EUV as Id, 1);
            add(&mut v, &["KKK", "WVW", "CCC"], &[k, w, c, ('V', ap::CENTRE_USINAGE as Id)], ap::PRESSE_PNEUS as Id, 1);
            // Deux electrodes de graphite, un creuset de briques.
            add(&mut v, &["GWG", "BKB", "CCC"], &[('G', ap::GRAPHITE), w, ('B', BRICK as Id), k, c], ap::FONDERIE as Id, 1);
            add(&mut v, &["KCK", "WVW", "CFC"], &[k, w, c, ('V', ap::CENTRE_USINAGE as Id), ('F', ap::FONDERIE as Id)], ap::CHANTIER_NAVAL as Id, 1);
        }
        add(&mut v, &["XSX", "SXS", "XSX"], &[('X', SPORE), ('S', SAND as Id)], EXPLOSIVE as Id, 1);
        // Les relais : une bobine de fil sur du fer, un contact. Un moteur, un electroaimant : du fil aussi.
        let (st, d) = (STONE as Id, WIRE as Id);
        add(&mut v, &["VIV", "SSS"], &[('I', IRON_INGOT), ('V', d), ('S', st)], REPEATER as Id, 1);
        add(&mut v, &["IVI", "SSS"], &[('I', IRON_INGOT), ('V', d), ('S', st)], COMPARATOR as Id, 1);
        add(&mut v, &["S"], &[('S', st)], BUTTON as Id, 1);
        // Les dalles de pierre, d'or et de fer ; le plancher rossignol et le sceau de bois sont avec la menuiserie.
        add(&mut v, &["SS"], &[('S', STONE as Id)], STONE_PLATE as Id, 1);
        add(&mut v, &["GG"], &[('G', GOLD_INGOT)], LIGHT_PLATE as Id, 1);
        add(&mut v, &["II"], &[('I', IRON_INGOT)], HEAVY_PLATE as Id, 1);
        add(&mut v, &["NNN", "NNN", "NNN"], &[('N', NORI)], NORI_BLOCK as Id, 1);
        add(&mut v, &["B"], &[('B', NORI_BLOCK as Id)], NORI, 9);
        // La botte de wara : neuf bottes de riz (le ble), qu'elle rend.
        add(&mut v, &["RRR", "RRR", "RRR"], &[('R', WHEAT_ITEM)], WARA as Id, 1);
        add(&mut v, &["B"], &[('B', WARA as Id)], WHEAT_ITEM, 9);
        add(&mut v, &["I I", "I I", "III"], &[('I', IRON_INGOT)], KAMA as Id, 1);
        add(&mut v, &["II", "II", "II"], &[('I', IRON_INGOT)], IRON_DOOR as Id, 1);
        add(&mut v, &["PPP", "CIC", "CVC"], &[('P', p), ('C', c), ('I', IRON_INGOT), ('V', d)], PISTON as Id, 1);
        // Le riz colle : un onigiri rend le poussoir gluant.
        // Un mochi sur le poussoir (la boule de slime sur le piston).
        add(&mut v, &["O", "K"], &[('O', MOCHI), ('K', PISTON as Id)], STICKY_PISTON as Id, 1);
        // La batterie : six plaques de plomb dans de l'eau et du soufre brule, l'acide des accumulateurs.
        add(&mut v, &["LWL", "LSL", "LEL"], &[('L', crate::apport::LINGOT_PLOMB), ('W', d), ('S', IO), ('E', WATER_BUCKET)], VOLT_BLOCK as Id, 1);
        // Le panneau solaire : trois parois, trois quartz (du silicium), trois fils.
        add(&mut v, &["GGG", "EEE", "VVV"], &[('G', GLASS as Id), ('E', crate::yomi::SEKIEI), ('V', d)], SUNDIAL as Id, 1);
        add(&mut v, &["CCC", "C C", "CVC"], &[('C', c), ('V', d)], DROPPER as Id, 1);
        // Le lanceur : le distributeur, un yumi au milieu.
        add(&mut v, &["CCC", "CYC", "CVC"], &[('C', c), ('Y', YUMI), ('V', d)], DISPENSER as Id, 1);
        // L'artisan : cinq lingots de fer, un etabli, deux bobines de fil, un distributeur.
        add(&mut v, &["III", "ITI", "VDV"], &[('I', IRON_INGOT), ('T', CRAFT as Id), ('V', d), ('D', DROPPER as Id)], ARTISAN as Id, 1);
        let iron = IRON_INGOT;
        add(&mut v, &["I I", "IKI", " I "], &[('I', iron), ('K', CHEST as Id)], HOPPER as Id, 1);
        // Le taiko : huit planches autour d'un electroaimant (note_block, G8).
        add(&mut v, &["PPP", "PVP", "PPP"], &[('P', p), ('V', d)], NOTE as Id, 1);
        // Menuiserie et maconnerie : trois blocs en ligne font six demi-blocs, six en escalier quatre marches.
        // Tuiles kawara : quatre tuiles cuites (des boules d'argile passees au four).
        add(&mut v, &["KK", "KK"], &[('K', KAWARA_HEN)], BRICK as Id, 1);
        for (mat, slab, stairs) in [(STONE, STONE_SLAB, STONE_STAIRS), (COBBLE, COBBLE_SLAB, COBBLE_STAIRS), (BRICK, KAWARA_SLAB, KAWARA_STAIRS), (VERMILION, VERMILION_SLAB, VERMILION_STAIRS)] {
            let m = [('M', mat as Id)];
            add(&mut v, &["MMM"], &m, slab as Id, 6);
            add(&mut v, &["M  ", "MM ", "MMM"], &m, stairs as Id, 4);
            // Deux demi-blocs l'un sur l'autre redonnent le bloc plein.
            add(&mut v, &["H", "H"], &[('H', slab as Id)], mat as Id, 1);
        }
        stone_recipes(&mut v);
        for n in crate::terre::NATIONS {
            (n.recettes)(&mut v);
        }
        crate::planete::richesses::recettes(&mut v);
        // La menuiserie de chaque essence, taillee dans ses seules planches : le demi-plancher et les marches ; le
        // kakine (quatre planches autour de deux batons en donnent trois) ; le kido (quatre batons autour de deux
        // planches).
        // Le bambou n'a pas de kakine : ses planches et deux batons font la palissade de bambou ; ses deux
        // demi-planchers l'un sur l'autre, la mosaique, qui a son demi-plancher et ses marches.
        for e in crate::woods::toutes() {
            use crate::woods as w;
            let m = [('W', w::planks(e) as Id), ('#', s)];
            add(&mut v, &["WWW"], &m, w::slab(e) as Id, 6);
            add(&mut v, &["W  ", "WW ", "WWW"], &m, w::stairs(e) as Id, 4);
            if e == w::TAKE {
                add(&mut v, &["W#W", "W#W"], &m, PALISADE as Id, 3);
                add(&mut v, &["H", "H"], &[('H', w::slab(e) as Id)], w::mosaic(w::MOSAIC) as Id, 1);
                let k = [('M', w::mosaic(w::MOSAIC) as Id)];
                add(&mut v, &["MMM"], &k, w::mosaic(w::MOSAIC_SLAB) as Id, 6);
                add(&mut v, &["M  ", "MM ", "MMM"], &k, w::mosaic(w::MOSAIC_STAIRS) as Id, 4);
            } else {
                add(&mut v, &["W#W", "W#W"], &m, w::fence(e) as Id, 3);
                add(&mut v, &["H", "H"], &[('H', w::slab(e) as Id)], w::planks(e) as Id, 1);
            }
            add(&mut v, &["#W#", "#W#"], &m, w::gate(e) as Id, 1);
            // Six planches debout, trois fusuma ; six couchees, deux age-buta ; deux cote a cote, un plancher
            // rossignol ; une seule, un sceau.
            add(&mut v, &["WW", "WW", "WW"], &m, w::door(e) as Id, 3);
            add(&mut v, &["WWW", "WWW"], &m, w::trapdoor(e) as Id, 2);
            add(&mut v, &["WW"], &m, w::plate(e) as Id, 1);
            add(&mut v, &["W"], &m, w::button(e) as Id, 1);
            // Six planches sur un baton, trois kanban ; six troncs ecorces sous deux chaines, six ema.
            add(&mut v, &["WWW", "WWW", " # "], &m, w::sign(e) as Id, 3);
            add(&mut v, &["C C", "LLL", "LLL"], &[('C', IRON_CHAIN as Id), ('L', w::stripped_log(e) as Id)], w::ema(e) as Id, 6);
            // Six troncs ecorces en deux rangees, six tanas.
            add(&mut v, &["LLL", "   ", "LLL"], &[('L', w::stripped_log(e) as Id)], w::shelf(e) as Id, 6);
        }
        add(&mut v, &["GGG", "GGG"], &[('G', GLASS as Id)], SHOJI as Id, 16);
        // L'echelle : sept batons (ladder, G8).
        add(&mut v, &["S S", "SSS", "S S"], &[('S', s)], ROPE_LADDER as Id, 3);
        add(&mut v, &["WWW", "WWW"], &[('W', WHEAT_ITEM)], TATAMI as Id, 2);
        // Des rails de mine : du fer plat, trois kilos au metre, sur une traverse. L'electrique a son troisieme rail, de cuivre.
        add(&mut v, &["I I", "ISI", "I I"], &[('I', iron), ('S', ANY_WOOD_SLAB)], RAIL as Id, 2);
        add(&mut v, &["I I", "ISI", "ICI"], &[('I', iron), ('S', ANY_WOOD_SLAB), ('C', COPPER_INGOT)], POWERED_RAIL as Id, 2);
        add(&mut v, &["I I", "IDI", "IVI"], &[('I', iron), ('D', STONE_PLATE as Id), ('V', d)], DETECTOR_RAIL as Id, 2);
        // Le rail d'eveil : six lingots de fer, deux batons, une lanterne hitodama.
        add(&mut v, &["ISI", "ILI", "ISI"], &[('I', iron), ('S', s), ('L', SIGTORCH as Id)], ACTIVATOR_RAIL as Id, 2);
        add(&mut v, &["I", "S", "P"], &[('I', iron), ('S', s), ('P', p)], HOOK as Id, 2);
        add_any(&mut v, &[CHEST as Id, HOOK as Id], TRAPPED_CHEST as Id, 1);
        // La cible : quatre contacts autour d'une botte de paille (target, G8).
        add(&mut v, &[" V ", "VWV", " V "], &[('V', d), ('W', WARA as Id)], TARGET as Id, 1);
        add(&mut v, &["I I", "III"], &[('I', iron)], CART, 1);
        // La fune : cinq planches d'une essence en creux, comme la barque de Minecraft ; avec une malle, n'importe
        // ou, la fune a malle de la meme essence.
        for e in crate::woods::flottantes() {
            add(&mut v, &["P P", "PPP"], &[('P', crate::woods::planks(e) as Id)], fune(e), 1);
            add_any(&mut v, &[CHEST as Id, fune(e)], chest_fune(e), 1);
        }
        // Les chariots qui portent un bloc, et la fune a malle : le bloc et le vehicule, n'importe ou.
        add_any(&mut v, &[CHEST as Id, CART], CHEST_CART, 1);
        add_any(&mut v, &[HOPPER as Id, CART], HOPPER_CART, 1);
        add_any(&mut v, &[EXPLOSIVE as Id, CART], TNT_CART, 1);
        add_any(&mut v, &[FURNACE as Id, CART], FURNACE_CART, 1);
        // L'Œil de Ryūjin : une perle et une poudre de braise, n'importe ou.
        add_any(&mut v, &[PEARL, HONOO_KONA], crate::jingu::RYUJIN_ME, 1);
        add(
            &mut v,
            &["PEP", "EDE", "PEP"],
            &[('P', PEARL), ('E', HONOO_KONA), ('D', DIAMOND)],
            ZENITH_PORTAL as Id,
            1,
        );
        v
    })
}

/// Les index de la liste des recettes : une grille, un objet tenu ou voulu trouvent leurs recettes sans parcourir la
/// liste, qu'elle en compte mille ou cent mille.
struct Index {
    /// Les recettes ou chaque objet (ou famille) est ingredient.
    avec: HashMap<Id, Vec<u32>>,
    /// Celles que chaque ingredient fait trouver : l'ingredient le plus rare de chacune.
    par: HashMap<Id, Vec<u32>>,
    /// Celles qui donnent chaque objet.
    donne: HashMap<Id, Vec<u32>>,
}

impl Index {
    fn new(all: &[Recipe]) -> Index {
        let mut avec: HashMap<Id, Vec<u32>> = HashMap::new();
        let mut donne: HashMap<Id, Vec<u32>> = HashMap::new();
        for (i, r) in all.iter().enumerate() {
            donne.entry(r.out).or_default().push(i as u32);
            for &c in r.cells.iter().filter(|c| **c != 0) {
                let v = avec.entry(c).or_default();
                if v.last() != Some(&(i as u32)) {
                    v.push(i as u32);
                }
            }
        }
        let mut par: HashMap<Id, Vec<u32>> = HashMap::new();
        for (i, r) in all.iter().enumerate() {
            if let Some(c) = r.cells.iter().filter(|c| **c != 0).min_by_key(|c| avec[*c].len()) {
                par.entry(*c).or_default().push(i as u32);
            }
        }
        Index { avec, par, donne }
    }
}

/// L'index de la liste du moment, refait quand elle change (les mods, les pays).
fn index() -> std::sync::Arc<Index> {
    type Garde = Option<(usize, std::sync::Arc<Index>)>;
    static INDEX: std::sync::RwLock<Garde> = std::sync::RwLock::new(None);
    let all = recipes();
    let of = all.as_ptr() as usize;
    if let Some((_, i)) = INDEX.read().unwrap_or_else(|e| e.into_inner()).as_ref().filter(|(o, _)| *o == of) {
        return i.clone();
    }
    let i = std::sync::Arc::new(Index::new(all));
    *INDEX.write().unwrap_or_else(|e| e.into_inner()) = Some((of, i.clone()));
    i
}

/// Cet objet et les familles dont il est : tout ce qu'une recette peut nommer pour le prendre.
fn noms_de(id: Id) -> impl Iterator<Item = Id> {
    std::iter::once(id).chain(families().iter().copied().filter(move |f| *f != id && fits(*f, id)))
}

/// Les rangs des recettes que `table` range sous l'un de ces objets, dans l'ordre de la liste.
fn rangs(table: &HashMap<Id, Vec<u32>>, ids: &[Id]) -> Vec<u32> {
    let mut v: Vec<u32> = ids.iter().filter(|id| **id != 0).flat_map(|id| noms_de(*id)).filter_map(|n| table.get(&n)).flatten().copied().collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// Les recettes ou cet objet entre.
pub fn avec(id: Id) -> Vec<usize> {
    rangs(&index().avec, &[id]).into_iter().map(|i| i as usize).collect()
}

/// Les recettes que ces objets peuvent faire trouver : aucune autre n'est faisable avec eux seuls.
pub fn possibles(ids: &[Id]) -> Vec<usize> {
    rangs(&index().par, ids).into_iter().map(|i| i as usize).collect()
}

/// Les recettes qui donnent cet objet.
pub fn pour(out: Id) -> Vec<usize> {
    index().donne.get(&out).map_or(Vec::new(), |v| v.iter().map(|i| *i as usize).collect())
}

/// Cherche la recette posee dans une grille 3x3 (9 cases), a n'importe quelle position, miroir compris.
pub fn match_grid(grid: &[Slot]) -> Option<&'static Recipe> {
    let id = |x: usize, y: usize| grid[y * 3 + x].map(|s| s.id).unwrap_or(0);
    let (mut x0, mut y0, mut x1, mut y1) = (3, 3, 0, 0);
    for y in 0..3 {
        for x in 0..3 {
            if id(x, y) != 0 {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
    }
    if x0 > x1 {
        return None;
    }
    let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
    let laid: Vec<Id> = grid.iter().flatten().map(|s| s.id).collect();
    let all = recipes();
    possibles(&laid).into_iter().map(|i| &all[i]).find(|r| {
        if r.shapeless {
            return same_set(&r.cells, &laid);
        }
        r.w == w
            && r.h == h
            && [false, true].into_iter().any(|mirror| {
                (0..h).all(|y| {
                    (0..w).all(|x| {
                        let rx = if mirror { w - 1 - x } else { x };
                        fits(r.cells[y * w + rx], id(x0 + x, y0 + y))
                    })
                })
            })
    })
}

/// Les objets poses sont-ils exactement les ingredients d'une recette sans forme ? Ceux qu'elle nomme d'abord,
/// puis ses familles, qui prennent n'importe lequel de leurs membres parmi ce qui reste.
fn same_set(need: &[Id], laid: &[Id]) -> bool {
    if need.len() != laid.len() {
        return false;
    }
    let mut left = laid.to_vec();
    let mut needs = need.to_vec();
    needs.sort_by_key(|n| is_family(*n));
    needs.iter().all(|n| match left.iter().position(|have| fits(*n, *have)) {
        Some(k) => {
            left.swap_remove(k);
            true
        }
        None => false,
    })
}

/// Ce que donne la grille dans un monde de cette generation : dans la generation 2 (E7a), la porte de lune ne se
/// fabrique plus, elle s'ouvre dans le Chika-jingū (voir `jingu`).
pub fn result_in(grid: &[Slot], deep: bool) -> Option<Stack> {
    // Dans la generation 2, la porte de lune ne se fabrique plus, et le tetsubō veut le cœur de fer (la masse).
    let core = grid.iter().flatten().any(|s| s.id == crate::shiren::KAKU as Id);
    result(grid).filter(|st| !(deep && (st.id == ZENITH_PORTAL as Id || (st.id == TETSUBO && !core))))
}

/// Ce que laisse sur la grille un lot qu'on vient de forger : la matiere de trop.
pub fn chute(grid: &[Slot]) -> Option<Stack> {
    a_forger(grid).and_then(|f| f.1)
}
/// Un lot seul sur la grille, ou du metal natif : ce que le marteau en tire, si aucune recette n'en veut (voir `lots::forger`).
fn a_forger(grid: &[Slot]) -> Option<(Stack, Option<Stack>)> {
    let mut l = grid.iter().flatten();
    let (Some(seul), None) = (l.next(), l.next()) else { return None };
    crate::lots::forger(seul)
}

/// Ce que donne la grille d'un etabli ouvert par `poste` (None : un etabli ordinaire, l'inventaire, l'artisan
/// karakuri) : ce qui ne se fait que sur un poste a lui (les montres, sur l'etabli d'horloger) n'en sort pas ailleurs.
pub fn result_at(grid: &[Slot], deep: bool, poste: Option<crate::blocks::B>) -> Option<Stack> {
    result_in(grid, deep).filter(|st| crate::apport::poste_requis(st.id).is_none_or(|p| poste == Some(p))).or_else(|| a_forger(grid).map(|f| f.0))
}

/// Ce que donne la grille : une recette, ou la reparation de deux outils identiques uses,
/// dont les durabilites s'additionnent avec un bonus de 5 %.
pub fn result(grid: &[Slot]) -> Option<Stack> {
    let used: Vec<Stack> = grid.iter().flatten().copied().collect();
    if let [a, b] = used[..] {
        let max = max_dur(a.id);
        if a.id == b.id && max > 0 && a.n == 1 && b.n == 1 {
            let dur = (a.dur as u32 + b.dur as u32 + max as u32 / 20).min(max as u32) as u16;
            return Some(Stack { id: a.id, n: 1, dur, ench: crate::ench::Ench::NONE, art: 0, name: 0, rights: 0, plus: 0 });
        }
    }
    // Une banniere a motifs et une banniere nue de la meme couleur : la copie.
    if let Some((copy, _)) = crate::nobori::duplicate(grid) {
        return Some(copy);
    }
    // Un soshi et des cahiers : ses copies.
    if let Some((copy, _)) = crate::soshi::copy(grid) {
        return Some(copy);
    }
    // Un bouclier et une banniere : le bouclier pare.
    if let Some(shield) = crate::nobori::decorate(grid) {
        return Some(shield);
    }
    // L'ezu dessine : ses copies, son agrandissement.
    if let Some(map) = crate::ezu::craft(grid) {
        return Some(map);
    }
    // Le cuir teint : une piece de cuir et des teintures (voir `somekawa`).
    if let Some(dyed) = crate::somekawa::craft(grid) {
        return Some(dyed);
    }
    // La jarre haniwa : quatre tuiles ou tessons en croix, qui l'ornent.
    if let Some(pot) = crate::haniwa::craft(grid) {
        return Some(pot);
    }
    match_grid(grid).map(|r| {
        let mut st = Stack::new(r.out, r.n);
        // Le jūbako teint garde son contenu (ShulkerBoxColoring) ; la bourse teinte aussi, et son nom (BundleColoring).
        if crate::jubako::is_item(r.out) {
            st.art = used.iter().find(|s| crate::jubako::is_item(s.id)).map_or(0, |s| s.art);
        }
        if crate::kinchaku::is(r.out) {
            if let Some(bag) = used.iter().find(|s| crate::kinchaku::is(s.id)) {
                (st.art, st.name) = (bag.art, bag.name);
            }
        }
        // L'ayashii-jiru prend l'effet de sa fleur.
        if r.out == AYASHI_JIRU {
            st.art = used.iter().find_map(|s| crate::ayashi::art_of(s.id as B)).unwrap_or(0);
        }
        // Les ya enduites prennent le remede de la fiole de brume.
        if r.out == TIPPED_ARROW {
            st.dur = used.iter().find(|s| s.id == LINGERING_POTION).map_or(0, |s| s.dur);
        }
        st
    })
    // Les hanabi : l'etoile, son fondu, la fusee (des recettes sans forme, a quantites libres).
    .or_else(|| crate::hanabi::craft(grid))
}

/// La case de la grille que la fabrication ne vide pas : la banniere a motifs ou le soshi que l'on copie reste a
/// sa place (BannerDuplicateRecipe.getRemainingItems, BookCloningRecipe.getRemainingItems).
pub fn kept(grid: &[Slot]) -> Option<usize> {
    crate::nobori::duplicate(grid).or_else(|| crate::soshi::copy(grid)).map(|(_, at)| at)
}

/// Ce qu'un ingredient laisse dans la grille (Item.getCraftingRemainder) : le seau vide d'un seau plein, le tokkuri
/// vide du miel.
pub fn remainder(id: Id) -> Option<Id> {
    match id {
        MILK_BUCKET | WATER_BUCKET | LAVA_BUCKET => Some(BUCKET),
        HACHIMITSU => Some(TOKKURI),
        _ => None,
    }
}

/// Ingredients regroupes par objet.
pub fn ingredients(r: &Recipe) -> Vec<(Id, u32)> {
    let mut out: Vec<(Id, u32)> = Vec::new();
    for &c in r.cells.iter().filter(|&&c| c != 0) {
        match out.iter_mut().find(|(id, _)| *id == c) {
            Some(e) => e.1 += 1,
            None => out.push((c, 1)),
        }
    }
    out
}

pub fn can_craft(r: &Recipe, inv: &[Slot]) -> bool {
    take(r, &mut inv.to_vec())
}

/// Retire de `inv` les ingredients de la recette : d'abord ceux qu'elle nomme, puis ceux de ses familles, pris
/// parmi leurs membres dans l'ordre des cases. Faux s'il en manque (et `inv` est alors a moitie vide : on
/// verifie d'abord avec `can_craft`).
pub fn take(r: &Recipe, inv: &mut [Slot]) -> bool {
    let mut needs = ingredients(r);
    needs.sort_by_key(|(id, _)| is_family(*id));
    for (id, mut n) in needs {
        for slot in inv.iter_mut() {
            let Some(st) = slot.as_mut().filter(|st| n > 0 && fits(id, st.id)) else { continue };
            let moved = (st.n as u32).min(n);
            st.n -= moved as u8;
            n -= moved;
            if st.n == 0 {
                *slot = None;
            }
        }
        if n > 0 {
            return false;
        }
    }
    true
}

/// Resultat de la cuisson d'un objet au four.
/// La maconnerie des familles de pierre (voir `ishi`), comme dans Minecraft : trois blocs en ligne font six
/// demi-blocs, six en escalier quatre marches, six sur deux rangees six murets ; quatre en carre polissent ou font des
/// briques ; deux demi-blocs l'un sur l'autre font le bloc sculpte ; la mousse ou une liane couvrent la muraille et
/// l'ishigaki. Le granite et la diorite, qui demandent du quartz, attendent l'Abime (D12).
fn stone_recipes(v: &mut Vec<Recipe>) {
    use crate::ishi::{self, *};
    for k in 0..FAMS.len() {
        let Some(mat) = ishi::id(k, BLOCK) else { continue };
        let m = [('M', mat as Id)];
        // Les demi-blocs et marches des blocs d'avant ont deja leur recette.
        if FAMS[k].legacy[SLAB as usize] == 0 {
            if let Some(s) = ishi::id(k, SLAB) {
                add(v, &["MMM"], &m, s as Id, 6);
            }
        }
        if FAMS[k].legacy[STAIRS as usize] == 0 {
            if let Some(s) = ishi::id(k, STAIRS) {
                add(v, &["M  ", "MM ", "MMM"], &m, s as Id, 4);
            }
        }
        if let Some(w) = ishi::id(k, WALL) {
            add(v, &["MMM", "MMM"], &m, w as Id, 6);
        }
    }
    let b = |k: usize| ishi::block(k) as Id;
    let square = |v: &mut Vec<Recipe>, from: Id, to: Id, n: u8| add(v, &["MM", "MM"], &[('M', from)], to, n);
    square(v, STONE as Id, b(ISHIGAKI), 4);
    square(v, b(MIKAGE), b(MIKAGE_POLI), 4);
    square(v, b(SENRYOKU), b(SENRYOKU_POLI), 4);
    square(v, b(ANZAN), b(ANZAN_POLI), 4);
    square(v, b(OYA), b(OYA_POLI), 4);
    square(v, b(OYA_POLI), b(OYA_BRIQUES), 4);
    square(v, SAND as Id, b(SAGAN), 1);
    square(v, b(SAGAN), b(SAGAN_TAILLE), 4);
    square(v, AKASUNA as Id, b(AKASAGAN), 1);
    square(v, b(AKASAGAN), b(AKASAGAN_TAILLE), 4);
    square(v, DORO_KATAME as Id, b(DORO_BRIQUES), 4);
    square(v, URUSHI_RENGA, b(URUSHI_BRIQUES), 1);
    square(v, b(ARDOISE_MURAILLE), b(ARDOISE_POLIE), 4);
    square(v, b(ARDOISE_POLIE), b(ARDOISE_BRIQUES), 4);
    square(v, b(ARDOISE_BRIQUES), b(ARDOISE_CARREAUX), 4);
    square(v, b(IO), b(IO_POLI), 4);
    square(v, b(IO_POLI), b(IO_BRIQUES), 4);
    square(v, b(SHINSHA), b(SHINSHA_POLI), 4);
    square(v, b(SHINSHA_POLI), b(SHINSHA_BRIQUES), 4);
    // Les kuro-renga : quatre briques noires (de la roche de Yomi cuite) ; la palissade (deux briques entre quatre
    // blocs, six) ; les beni-renga (deux briques et deux reishi en croix).
    square(v, KURO_HEN, b(KURO), 1);
    add(v, &["M#M", "M#M"], &[('M', b(KURO)), ('#', KURO_HEN)], KURO_FENCE as Id, 6);
    add(v, &["RK", "KR"], &[('R', REISHI as Id), ('K', KURO_HEN)], b(BENI), 1);
    // Yomi (E8a) : neuf reishi, un bloc de reishi ; quatre eclats de sekiei, un sekiei ; deux sekiei debout, deux
    // piliers ; deux demi-blocs, le sekiei sculpte ; quatre en carre, quatre briques ; quatre basaltes, quatre polis.
    add(v, &["RRR", "RRR", "RRR"], &[('R', REISHI as Id)], crate::yomi::KOBU as Id, 1);
    square(v, crate::yomi::SEKIEI, b(SEKIEI), 1);
    add(v, &["M", "M"], &[('M', b(SEKIEI))], b(SEKIEI_PILIER), 2);
    add(v, &["H", "H"], &[('H', ishi::id(SEKIEI, SLAB).unwrap_or(0) as Id)], b(SEKIEI_SCULPTE), 1);
    square(v, b(SEKIEI), b(SEKIEI_BRIQUES), 4);
    square(v, BASALT as Id, b(BASALTE_POLI), 4);
    // Le cristal reiseki : sept verres autour d'une perle de kitsune, une larme d'okubi dessous.
    add(v, &["GGG", "GPG", "GTG"], &[('G', GLASS as Id), ('P', PEARL), ('T', YUREI_TEAR)], REISEKI, 1);
    // Le sumi-ishi : poli par quatre, en briques par quatre polis.
    square(v, b(SUMI), b(SUMI_POLI), 4);
    square(v, b(SUMI_POLI), b(SUMI_BRIQUES), 4);
    // Le sceau et la dalle de sumi-ishi poli (polished_blackstone_button, _pressure_plate).
    add(v, &["S"], &[('S', b(SUMI_POLI))], crate::tsuika::SUMI_BUTTON as Id, 1);
    add(v, &["SS"], &[('S', b(SUMI_POLI))], crate::tsuika::SUMI_PLATE as Id, 1);
    // Les briques celestes : quatre pierres celestes ; le jade lilas : quatre peches grillees ; le shakujo celeste :
    // un baton de braise sur une peche grillee, quatre.
    square(v, ZENITH_STONE as Id, b(CELESTE), 4);
    square(v, YAKI_MOMO, b(JADE), 4);
    add(v, &["B", "P"], &[('B', HONOO_BO), ('P', YAKI_MOMO)], crate::shakujo::SHAKUJO as Id, 4);
    // L'orientation (D14a) : le hōi-ban et le wadokei (quatre lingots autour d'une poudre de volt), la tōmegane
    // (un eclat de suishō sur deux lingots d'akagane), la boussole des ames (huit eclats de hibiki autour d'un
    // hōi-ban), la jishaku-ishi (huit pierres d'ishigaki sculptees autour d'un lingot de fer).
    // La boussole : un verre, une aiguille de fer aimantee, un fond de cuivre. L'horloge : quatre lingots de laiton, un ressort.
    add(v, &["G", "N", "C"], &[('G', GLASS as Id), ('N', IRON_NUGGET), ('C', COPPER_NUGGET)], HOIBAN, 1);
    add(v, &[" I ", "IRI", " I "], &[('I', COPPER_INGOT), ('R', IRON_NUGGET)], WADOKEI, 1);
    add(v, &["S", "C", "C"], &[('S', SUISHO), ('C', COPPER_INGOT)], TOMEGANE, 1);
    add(v, &["EEE", "ECE", "EEE"], &[('E', HIBIKI), ('C', HOIBAN)], TAMASHII_HOIBAN, 1);
    // Les portails entre pays : la pierre de passage, et le sceau de chaque pays.
    add(v, &["APA", "PRP", "APA"], &[('A', COPPER_INGOT), ('P', crate::ishi::block(crate::ishi::LISSE) as Id), ('R', VOLT_DUST)], crate::portail::PASSAGE as Id, 4);
    add(v, &["FAF", "AHA", "FAF"], &[('F', FEATHER), ('A', COPPER_INGOT), ('H', HOIBAN)], crate::portail::SCEAU_USA, 1);
    add(v, &["RAR", "AHA", "RAR"], &[('R', VOLT_DUST), ('A', COPPER_INGOT), ('H', HOIBAN)], crate::portail::SCEAU_JAPON, 1);
    add(v, &["SAS", "AHA", "SAS"], &[('S', STRING), ('A', COPPER_INGOT), ('H', HOIBAN)], crate::portail::SCEAU_SUISSE, 1);
    add(v, &["SSS", "SIS", "SSS"], &[('S', crate::ishi::block(crate::ishi::ISHIGAKI_SCULPTE) as Id), ('I', IRON_INGOT)], crate::hoiban::JISHAKU as Id, 1);
    // Le palais de Ryugu (D15b) : quatre eclats en carre, neuf, huit autour d'une teinture noire ; la lanterne.
    square(v, RYUGU_KAKERA, b(RYUGU), 1);
    add(v, &["KKK", "KKK", "KKK"], &[('K', RYUGU_KAKERA)], b(RYUGU_BRIQUES), 1);
    add(v, &["KKK", "KDK", "KKK"], &[('K', RYUGU_KAKERA), ('D', crate::dyes::dye(crate::dyes::BLACK))], b(RYUGU_SOMBRE), 1);
    add(v, &["KTK", "TTT", "KTK"], &[('K', RYUGU_KAKERA), ('T', RYUGU_TAMA)], crate::ryugu::TORO as Id, 1);
    // La roche ardente : quatre cremes de braise.
    square(v, EMBER_CREAM, crate::awa::ARDENT as Id, 1);
    square(v, STALACTITE as Id, crate::shonyu::SHONYU as Id, 1);
    // L'ashiba (D16b) : six tiges de bambou et une ficelle, six.
    add(v, &["BSB", "B B", "B B"], &[('B', BAMBOO as Id), ('S', STRING)], crate::ashiba::ASHIBA as Id, 6);
    // Le kakejiku (D16e) : huit baguettes autour d'une fourrure de toute couleur.
    for c in 0..16 {
        add(v, &["SSS", "SWS", "SSS"], &[('S', STICK), ('W', crate::dyes::wool(c) as Id)], crate::kakejiku::KAKEJIKU as Id, 1);
    }
    // Le chikuonki (D16g) : huit planches de toute essence autour d'un diamant ; neuf eclats font la rekōdo « Go ».
    add(v, &["PPP", "PDP", "PPP"], &[('P', ANY_PLANKS), ('D', crate::items::DIAMOND)], crate::chikuonki::CHIKUONKI as Id, 1);
    add_any(v, &[crate::chikuonki::KAKERA; 9], crate::chikuonki::id(crate::chikuonki::GO), 1);
    // La jarre haniwa nue (D16j) : quatre tuiles en croix (pour le livre de recettes ; les tessons passent par
    // `haniwa::craft`).
    add(v, &[" K ", "K K", " K "], &[('K', crate::items::KAWARA_HEN)], crate::haniwa::HANIWA as Id, 1);
    // Le yoroi-kake (D16l) : six baguettes autour d'un demi-bloc de pierre lisse.
    add(v, &["SSS", " S ", "SLS"], &[('S', STICK), ('L', crate::ishi::id(crate::ishi::LISSE, crate::ishi::SLAB).unwrap_or(0) as Id)], crate::yoroikake::YOROI_KAKE, 1);
    // Le kagami-mochi (D16k) : trois seaux de lait, deux de kuromitsu autour d'un oeuf, trois de ble (les seaux vides
    // restent, voir `remainder`).
    add(v, &["MMM", "SES", "WWW"], &[('M', crate::items::MILK_BUCKET), ('S', crate::items::KUROMITSU), ('E', ANY_EGG), ('W', crate::items::WHEAT_ITEM)], crate::kagami::KAGAMI as Id, 1);
    // Le hake (D16i) : une plume, un lingot d'akagane, un baton, l'un sur l'autre.
    add(v, &["F", "C", "S"], &[('F', crate::items::FEATHER), ('C', crate::items::COPPER_INGOT), ('S', crate::items::STICK)], crate::hakkutsu::HAKE, 1);
    // La tokonoma (D16d) : huit baguettes autour d'un cuir ; avec une encre de hotaru-ika, la hotaru-tokonoma.
    add(v, &["SSS", "SLS", "SSS"], &[('S', STICK), ('L', LEATHER)], crate::tokonoma::TOKONOMA as Id, 1);
    add_any(v, &[crate::tokonoma::TOKONOMA as Id, crate::items::GLOW_INK], crate::tokonoma::HOTARU as Id, 1);
    // Le hachi (D16a) : trois tuiles kawara en V.
    add(v, &["K K", " K "], &[('K', KAWARA_HEN)], crate::hachi::HACHI as Id, 1);
    // Le soufre (D15i) : quatre iō-toge font un iō, neuf iō une funki-ishi.
    square(v, crate::kanketsu::TOGE as Id, crate::items::IO, 1);
    add(v, &["SSS", "SSS", "SSS"], &[('S', crate::items::IO)], crate::kanketsu::FUNKI as Id, 1);
    // Le suishō (D15g) : quatre eclats en bloc ; quatre eclats autour d'une paroi shōji, deux kage-shōji.
    square(v, SUISHO, crate::suisho::SUISHO_BLOCK as Id, 1);
    add(v, &[" S ", "SGS", " S "], &[('S', SUISHO), ('G', GLASS as Id)], crate::suisho::KAGE_SHOJI as Id, 2);
    // Le mimi-goke accorde (D15h) : trois eclats de suishō autour d'un mimi-goke.
    add(v, &[" S ", "SMS"], &[('S', SUISHO), ('M', crate::sasayaki::MIMI as Id)], crate::sasayaki::MIMI_CHOSEI as Id, 1);
    // Le kanju : huit coquilles d'omugai autour d'un umi-no-kokoro.
    add(v, &["SSS", "SHS", "SSS"], &[('S', OMUGAI_KARA), ('H', UMI_KOKORO)], crate::kanju::KANJU as Id, 1);
    // L'ezu vierge : huit washi autour d'un hōi-ban.
    add(v, &["PPP", "PCP", "PPP"], &[('P', WASHI), ('C', HOIBAN)], EZU_SHIRO, 1);
    // Le hidama : une poudre de braise, un charbon, une poudre de lanterne ; trois.
    add_any(v, &[HONOO_KONA, ANY_COAL, SPORE], HIDAMA, 3);
    // Le bloc sculpte : deux demi-blocs l'un sur l'autre.
    for (from, to) in [(ISHIGAKI, ISHIGAKI_SCULPTE), (OYA, OYA_SCULPTE), (OYA_BRIQUES, OYA_BRIQUES_SCULPTEES), (SAGAN, SAGAN_SCULPTE), (AKASAGAN, AKASAGAN_SCULPTE), (URUSHI_BRIQUES, URUSHI_SCULPTEES), (ARDOISE_MURAILLE, ARDOISE_SCULPTEE), (IO, IO_SCULPTE), (SHINSHA, SHINSHA_SCULPTE), (KURO, KURO_SCULPTE), (SUMI_POLI, SUMI_SCULPTE), (JADE, JADE_PILIER)] {
        if let Some(s) = ishi::id(from, SLAB) {
            add(v, &["H", "H"], &[('H', s as Id)], b(to), 1);
        }
    }
    // La mousse ou la liane tsuta sur la muraille et l'ishigaki.
    for green in [MOSS as Id, TSUTA as Id] {
        add_any(v, &[COBBLE as Id, green], b(MURAILLE_MOUSSUE), 1);
        add_any(v, &[b(ISHIGAKI), green], b(ISHIGAKI_MOUSSU), 1);
    }
    // L'anzan-gan : un senryoku-gan et une pierre de muraille en font deux.
    add_any(v, &[b(SENRYOKU), COBBLE as Id], b(ANZAN), 2);
    // Le sekiei : deux eclats et deux pierres de muraille en damier font deux senryoku-gan ; un senryoku-gan et un
    // eclat, un mikage-ishi.
    add(v, &["CQ", "QC"], &[('C', COBBLE as Id), ('Q', crate::yomi::SEKIEI)], b(SENRYOKU), 2);
    add_any(v, &[b(SENRYOKU), crate::yomi::SEKIEI], b(MIKAGE), 1);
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
const FOYER: f64 = 119e3;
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

    fn grid(cells: [Id; 9]) -> Vec<Slot> {
        cells.iter().map(|&id| if id == 0 { None } else { Some(Stack::new(id, 1)) }).collect()
    }

    /// G8 : les recettes recalees sur Minecraft, le charbon de bois et le mouton a part.
    #[test]
    fn g8_recipes_like_minecraft() {
        let out = |cells: [Id; 9]| match_grid(&grid(cells)).map(|r| (r.out, r.n));
        let (d, s, p) = (WIRE as Id, STICK, PLANKS as Id);
        assert_eq!(out([GLASS as Id, 0, 0, d, 0, 0, BAMBOO as Id, 0, 0]), Some((LAMP as Id, 2)));
        assert_eq!(out([COPPER_INGOT, COPPER_INGOT, 0, 0, 0, 0, 0, 0, 0]), Some((d, 24)));
        assert_eq!(out([p, p, p, p, d, p, p, p, p]), Some((NOTE as Id, 1)));
        assert_eq!(out([s, 0, s, s, s, s, s, 0, s]), Some((ROPE_LADDER as Id, 3)));
        assert_eq!(out([0, d, 0, d, WARA as Id, d, 0, d, 0]), Some((TARGET as Id, 1)));
        assert_eq!(out([WHEAT_ITEM, WHEAT_ITEM, WHEAT_ITEM, 0, 0, 0, 0, 0, 0]), Some((BREAD, 1)));
        let o = crate::blocks::OBSIDIAN as Id;
        assert_eq!(out([o, o, o, o, crate::jingu::RYUJIN_ME, o, o, o, o]), Some((crate::shinbitsu::SHINBITSU as Id, 1)));
        assert!(!recipes().iter().any(|r| r.out == YARI), "le yari ne se forge pas");
        // Le charbon de bois : d'un tronc cuit, il brule et eclaire comme le charbon.
        assert_eq!((smelt(LOG as Id), smelt(RAW_MUTTON)), (Some(CHARCOAL), Some(COOKED_MUTTON)));
        assert_eq!(out([CHARCOAL, 0, 0, s, 0, 0, 0, 0, 0]), Some((TORCH as Id, 4)));
        assert_eq!(out([COAL, 0, 0, s, 0, 0, 0, 0, 0]), Some((TORCH as Id, 4)));
        assert_eq!((meal(RAW_MUTTON), meal(COOKED_MUTTON)), (Some((2.0, 1.2)), Some((6.0, 9.6))));
        // Les katagami : la lanterne hantee, le crane, le mitsudomoe.
        assert_eq!(out([WASHI, crate::dokuro::CHOCHIN as Id, 0, 0, 0, 0, 0, 0, 0]), crate::nobori::katagami_of(crate::nobori::CHOCHIN).map(|k| (k, 1)));
        assert_eq!(out([WASHI, KIN_RINGO_KAMI, 0, 0, 0, 0, 0, 0, 0]), crate::nobori::katagami_of(crate::nobori::TOMOE).map(|k| (k, 1)));
    }

    #[test]
    fn matches_anywhere_and_mirrored() {
        let (p, s) = (PLANKS as Id, STICK);
        // Planches -> batons, decale dans la grille.
        let g = grid([0, 0, 0, 0, 0, p, 0, 0, p]);
        assert_eq!(match_grid(&g).unwrap().out, STICK);
        // Hache en miroir.
        let g = grid([p, p, 0, s, p, 0, s, 0, 0]);
        assert_eq!(match_grid(&g).unwrap().out, tool_id(AXE, 0));
        // Deux pioches usees se fondent en une, avec 5 % de bonus ; jamais au-dela du neuf.
        let pick = tool_id(PICK, 2);
        let mut g: Vec<Slot> = vec![None; 9];
        g[1] = Some(Stack { id: pick, n: 1, dur: 100, ench: crate::ench::Ench::NONE, art: 0, name: 0, rights: 0, plus: 0 });
        g[7] = Some(Stack { id: pick, n: 1, dur: 60, ench: crate::ench::Ench::NONE, art: 0, name: 0, rights: 0, plus: 0 });
        assert_eq!(result(&g), Some(Stack { id: pick, n: 1, dur: 100 + 60 + 250 / 20, ench: crate::ench::Ench::NONE, art: 0, name: 0, rights: 0, plus: 0 }));
        g[7] = Some(Stack { id: pick, n: 1, dur: 240, ench: crate::ench::Ench::NONE, art: 0, name: 0, rights: 0, plus: 0 });
        assert_eq!(result(&g).map(|s| s.dur), Some(250));
        // Le lingot de tamahagane : quatre eclats d'acier soudes, et rien d'autre.
        let g = grid([0, TAMA_SHARD, TAMA_SHARD, 0, TAMA_SHARD, TAMA_SHARD, 0, 0, 0]);
        assert_eq!(result(&g).map(|s| s.id), Some(TAMAHAGANE));
        // Rien de valide.
        let g = grid([p, 0, 0, 0, 0, 0, 0, 0, s]);
        assert!(match_grid(&g).is_none());
    }

    /// Chaque bloc de construction a sa recette, et deux recettes ne se marchent pas dessus.
    #[test]
    fn building_blocks_are_craftable_and_recipes_unique() {
        for b in PLANK_SLAB..=TATAMI {
            assert!(recipes().iter().any(|r| r.out == b as Id), "pas de recette pour {}", crate::items::name(b as Id));
        }
        let mut seen = std::collections::HashSet::new();
        for r in recipes() {
            assert!(seen.insert((r.w, r.h, r.cells.clone())), "deux recettes identiques (dont {})", crate::items::name(r.out));
        }
        // Trois planches en ligne : six demi-planchers.
        let g = grid([PLANKS as Id, PLANKS as Id, PLANKS as Id, 0, 0, 0, 0, 0, 0]);
        assert_eq!(match_grid(&g).map(|r| (r.out, r.n)), Some((PLANK_SLAB as Id, 6)));
    }

    /// D6c : la menuiserie de chaque essence se taille dans ses seules planches (demi-plancher, marches, kakine,
    /// kido) ; des planches melees ne donnent rien ; tout cela chauffe le four comme dans Minecraft.
    #[test]
    fn each_wood_has_its_joinery() {
        use crate::woods as w;
        let out = |cells: [Id; 9]| match_grid(&grid(cells)).map(|r| (r.out, r.n));
        let s = STICK;
        for e in 0..w::COUNT {
            let (p, other) = (w::planks(e) as Id, w::planks((e + 1) % w::COUNT) as Id);
            let (slab, stairs, fence, gate) = (w::slab(e) as Id, w::stairs(e) as Id, w::fence(e) as Id, w::gate(e) as Id);
            assert_eq!(out([0, 0, 0, p, p, p, 0, 0, 0]), Some((slab, 6)), "{}", name(slab));
            assert_eq!(out([p, 0, 0, p, p, 0, p, p, p]), Some((stairs, 4)), "{}", name(stairs));
            assert_eq!(out([p, s, p, p, s, p, 0, 0, 0]), Some((fence, 3)), "{}", name(fence));
            assert_eq!(out([0, 0, 0, s, p, s, s, p, s]), Some((gate, 1)), "{}", name(gate));
            assert_eq!(out([0, slab, 0, 0, slab, 0, 0, 0, 0]), Some((p, 1)), "deux demi-planchers redonnent des planches");
            // Une planche d'une autre essence dans la recette : rien.
            assert!(out([0, 0, 0, p, other, p, 0, 0, 0]).is_none() && out([p, s, other, p, s, p, 0, 0, 0]).is_none() && out([0, 0, 0, s, p, s, s, other, s]).is_none());
            assert!(out([p, 0, 0, p, other, 0, p, p, p]).is_none());
            // Chaque chose donne la chaleur de son bois.
            let feu = |id: Id| fuel(id) / crate::pesee::fiche(id).unwrap().kg;
            assert!(fuel(p) == 0.0 && crate::woods::is_yomi(e) || [slab, stairs, fence, gate].iter().all(|x| (feu(*x) - feu(p)).abs() < 1e-6 && fuel(*x) > 10.0) && (fuel(slab) - fuel(p) / 2.0).abs() < 1e-6, "{}", name(p));
            // La porte, la trappe, le plancher rossignol et le sceau, dans les planches de l'essence seulement.
            let (door, trap, plate, button) = (w::door(e) as Id, w::trapdoor(e) as Id, w::plate(e) as Id, w::button(e) as Id);
            assert_eq!(out([p, p, 0, p, p, 0, p, p, 0]), Some((door, 3)), "{}", name(door));
            assert_eq!(out([p, p, p, p, p, p, 0, 0, 0]), Some((trap, 2)), "{}", name(trap));
            assert_eq!(out([0, 0, 0, p, p, 0, 0, 0, 0]), Some((plate, 1)), "{}", name(plate));
            assert_eq!(out([0, 0, 0, 0, p, 0, 0, 0, 0]), Some((button, 1)), "{}", name(button));
            assert!(out([p, p, 0, p, other, 0, p, p, 0]).is_none() && out([p, p, p, p, other, p, 0, 0, 0]).is_none() && out([0, 0, 0, p, other, 0, 0, 0, 0]).is_none());
            assert!(crate::woods::is_yomi(e) || fuel(door) > fuel(trap) && fuel(trap) > fuel(plate) && fuel(plate) > fuel(button) && fuel(button) > 0.0, "{}", name(door));
            assert!(fits(ANY_WOOD_SLAB, slab) && !fits(ANY_WOOD_SLAB, stairs) && !fits(ANY_WOOD_SLAB, p));
            // Le kanban : six planches de l'essence sur un baton, trois ; l'ema : six troncs ecorces sous deux
            // chaines, six. Par seize ; 10 s et 40 s au four.
            let (sign, ema, bare, chain) = (w::sign(e) as Id, w::ema(e) as Id, w::stripped_log(e) as Id, IRON_CHAIN as Id);
            assert_eq!(out([p, p, p, p, p, p, 0, s, 0]), Some((sign, 3)), "{}", name(sign));
            assert_eq!(out([chain, 0, chain, bare, bare, bare, bare, bare, bare]), Some((ema, 6)), "{}", name(ema));
            assert!(out([p, p, p, p, other, p, 0, s, 0]).is_none() && out([chain, 0, chain, bare, bare, bare, bare, bare, w::log(e) as Id]).is_none());
            assert_eq!((fuel(sign) > 0.0, fuel(ema) > 0.0, max_stack(sign), max_stack(ema)), (!w::is_yomi(e), !w::is_yomi(e), 16, 16), "{}", name(sign));
            assert_eq!((0.0, place_block(w::wall_sign(e) as Id), place_block(w::wall_ema(e) as Id), place_block(sign)), (0.0, None, None, Some(sign as B)));
            // Le tana : six troncs ecorces en deux rangees, six ; par 64, 15 s au four.
            let shelf = w::shelf(e) as Id;
            assert_eq!(out([bare, bare, bare, 0, 0, 0, bare, bare, bare]), Some((shelf, 6)), "{}", name(shelf));
            assert!(out([bare, bare, bare, bare, bare, bare, 0, 0, 0]).is_none());
            assert_eq!((fuel(shelf) > 0.0, max_stack(shelf), place_block(shelf)), (!w::is_yomi(e), 64, Some(shelf as B)));
            // La fune de l'essence : cinq planches en creux ; avec une malle, la fune a malle du meme bois.
            let (boat, chest_boat) = (fune(e), chest_fune(e));
            assert_eq!(out([0, 0, 0, p, 0, p, p, p, p]), Some((boat, 1)), "{}", name(boat));
            assert!(out([0, 0, 0, p, 0, other, p, p, p]).is_none(), "deux essences ne font pas une barque");
            assert_eq!(out([0, 0, 0, 0, CHEST as Id, boat, 0, 0, 0]), Some((chest_boat, 1)), "{}", name(chest_boat));
            assert_eq!((fune_of(boat), fune_of(chest_boat)), (Some((e, false)), Some((e, true))));
            assert!(fuel(boat) > 0.0 && fuel(chest_boat) > fuel(boat));
            assert_eq!((max_stack(boat), max_stack(chest_boat)), (1, 1));
            use crate::mobs as mk;
            assert_eq!((mk::vehicle_of_item(boat), mk::vehicle_of_item(chest_boat)), (Some(mk::BOAT), Some(mk::CHEST_BOAT)));
            assert_eq!((mk::boat_item(mk::BOAT, e), mk::boat_item(mk::CHEST_BOAT, e)), (Some(boat), Some(chest_boat)));
            assert!(name(boat).starts_with("Fune") && name(chest_boat).starts_with("Fune a malle"));
            assert!(e == w::HINOKI || name(boat).ends_with(w::NAMES[e as usize]));
        }
        // Le hinoki garde la fune d'avant ; les autres bois ont leurs numeros a part, sans trou ni doublon.
        assert_eq!((fune(w::HINOKI), chest_fune(w::HINOKI)), (FUNE, CHEST_FUNE));
        assert_eq!(wood_funes().count(), 20 + 2 * w::neuves().count());
        assert!(wood_funes().all(|id| ((FUNE_WOODS..FUNE_WOODS_END).contains(&id) || crate::apport::barque(id).is_some()) && icon(id) >= crate::blocks::t::ITEM_FUNE_WOODS));
        assert_eq!((fune_of(FUNE_WOODS), fune_of(FUNE_WOODS + 11), fune_of(STICK)), (None, None, None));
        // Le bambou : neuf tiges, une botte ; une botte, deux planches ; deux demi-planchers, une mosaique ; ses
        // planches et deux batons, la palissade ; cinq planches, l'ikada. Pas de charbon de bois de la botte.
        let (b, botte, nue, pl, sl) = (BAMBOO as Id, w::log(w::TAKE) as Id, w::stripped_log(w::TAKE) as Id, w::planks(w::TAKE) as Id, w::slab(w::TAKE) as Id);
        let mo = w::mosaic(w::MOSAIC) as Id;
        assert_eq!(out([b; 9]), Some((botte, 1)));
        assert_eq!((out([botte, 0, 0, 0, 0, 0, 0, 0, 0]), out([nue, 0, 0, 0, 0, 0, 0, 0, 0])), (Some((pl, 2)), Some((pl, 2))));
        assert_eq!(out([sl, 0, 0, sl, 0, 0, 0, 0, 0]), Some((mo, 1)));
        assert_eq!(out([mo, mo, mo, 0, 0, 0, 0, 0, 0]), Some((w::mosaic(w::MOSAIC_SLAB) as Id, 6)));
        assert_eq!(out([pl, STICK, pl, pl, STICK, pl, 0, 0, 0]), Some((PALISADE as Id, 3)));
        assert_eq!(out([pl, 0, pl, pl, pl, pl, 0, 0, 0]), Some((fune(w::TAKE), 1)));
        assert_eq!((name(fune(w::TAKE)).as_str(), name(chest_fune(w::TAKE)).as_str()), ("Ikada", "Ikada a malle"));
        assert!([botte, mo, w::mosaic(w::MOSAIC_SLAB) as Id, w::mosaic(w::MOSAIC_STAIRS) as Id].iter().all(|x| fuel(*x) > 0.0) && smelt(botte).is_none());
        // La poche d'encre sumi : une teinture noire.
        assert_eq!(out([0, 0, 0, 0, INK_SAC, 0, 0, 0, 0]), Some((crate::dyes::dye(crate::dyes::BLACK), 1)));
        assert_eq!(out([0, 0, 0, 0, KAKAO_MAME, 0, 0, 0, 0]), Some((crate::dyes::dye(crate::dyes::BROWN), 1)));
        assert_eq!(out([0, 0, 0, WHEAT_ITEM, KAKAO_MAME, WHEAT_ITEM, 0, 0, 0]), Some((KUKKI, 8)));
        assert_eq!((name(INK_SAC).as_str(), name(GLOW_INK).as_str(), icon(GLOW_INK)), ("Poche d'encre sumi", "Encre de hotaru-ika", crate::blocks::t::ITEM_LATE + 1));
        // Les demi-planchers de toutes les essences se valent ; ceux de pierre, non.
        assert_eq!((members(ANY_WOOD_SLAB).len(), members(ANY_WOOD_SLAB)[0]), (13 + w::neuves().count(), PLANK_SLAB as Id));
        assert!(!fits(ANY_WOOD_SLAB, STONE_SLAB as Id));
        let (q, f) = (crate::yomi::SEKIEI, WIRE as Id);
        assert_eq!(out([GLASS as Id, GLASS as Id, GLASS as Id, q, q, q, f, f, f]), Some((SUNDIAL as Id, 1)));
        let p = crate::apport::LINGOT_PLOMB;
        assert_eq!(out([p, WIRE as Id, p, p, IO, p, p, WATER_BUCKET, p]), Some((VOLT_BLOCK as Id, 1)));
        // La palissade de bambou garde sa recette et sa chaleur.
        // La palissade de bambou, la cloture de bambou de Minecraft : des planches de bambou, plus des tiges.
        assert!(out([BAMBOO as Id, s, BAMBOO as Id, BAMBOO as Id, s, BAMBOO as Id, 0, 0, 0]).is_none());
    }

    #[test]
    /// Le kamado ne fond ni minerai, ni metal, ni sable ; neuf pour un, un pour neuf ; le daikon et la kabocha dores
    /// prennent huit pepites.
    fn ores_nuggets_and_storage() {
        for id in [RAW_IRON, RAW_GOLD, RAW_COPPER, COPPER_ORE as Id, DIAMOND_ORE as Id, COAL_ORE as Id, VOLT_ORE as Id, GUNJO_ORE as Id, SATETSU as Id, SAND as Id, COBBLE as Id, STONE as Id, tool_id(PICK, 2), tool_id(PICK, 3), HOKO_IRON, armor_id(BODY, 2), armor_id(HEAD, 3), BAJO_GOLD] {
            assert_eq!(smelt(id), None, "four : {}", crate::items::name(id));
        }
        for (small, big) in [(GOLD_INGOT, GOLD_BLOCK as Id), (DIAMOND, DIAMOND_BLOCK as Id), (COAL, COAL_BLOCK as Id), (RAW_COPPER, RAW_COPPER_BLOCK as Id), (COPPER_NUGGET, COPPER_INGOT), (IRON_NUGGET, IRON_INGOT), (GOLD_NUGGET, GOLD_INGOT), (GUNJO, GUNJO_BLOCK as Id)] {
            assert_eq!(match_grid(&grid([small; 9])).map(|r| (r.out, r.n)), Some((big, 1)));
            assert_eq!(match_grid(&grid([0, 0, 0, 0, big, 0, 0, 0, 0])).map(|r| (r.out, r.n)), Some((small, 9)));
        }
        let g = GOLD_NUGGET;
        assert_eq!(match_grid(&grid([g, g, g, g, CARROT_ITEM, g, g, g, g])).map(|r| r.out), Some(GOLDEN_DAIKON));
        assert_eq!(match_grid(&grid([g, g, g, g, SUIKA_SLICE, g, g, g, g])).map(|r| r.out), Some(GOLDEN_KABOCHA));
        // La kabocha donne quatre graines ; neuf tranches de suika, la suika ; une tranche, une graine ; la tarte.
        let (kb, sl) = (crate::blocks::KABOCHA as Id, SUIKA_SLICE);
        assert_eq!(match_grid(&grid([0, 0, 0, 0, kb, 0, 0, 0, 0])).map(|r| (r.out, r.n)), Some((KABOCHA_SEEDS, 4)));
        assert_eq!(match_grid(&grid([sl; 9])).map(|r| (r.out, r.n)), Some((crate::blocks::SUIKA as Id, 1)));
        assert_eq!(match_grid(&grid([sl, 0, 0, 0, 0, 0, 0, 0, 0])).map(|r| (r.out, r.n)), Some((SUIKA_SEEDS, 1)));
        assert_eq!(match_grid(&grid([EGG, 0, kb, 0, 0, 0, 0, KUROMITSU, 0])).map(|r| (r.out, r.n)), Some((KABOCHA_PAI, 1)));
        assert!(match_grid(&grid([0, GOLD_INGOT, 0, 0, CARROT_ITEM, 0, 0, 0, 0])).is_none(), "plus de lingot sur le daikon");
        // Un combustible dure ce que valent ses kilos.
        let (houille, sumi, tronc, planche) = (fuel(COAL), fuel(CHARCOAL), fuel(LOG as Id), fuel(PLANKS as Id));
        assert!((fuel(COAL_BLOCK as Id) / houille - 9.0).abs() < 1e-6 && (tronc / planche - 4.0).abs() < 1e-6, "{houille} {tronc} {planche}");
        // Un tronc de six cents kilos tient un four de potier presque un jour ; un sac de houille, dix heures.
        let h = crate::temps::HEURE;
        assert!((3.0..3.5).contains(&(sumi / h)) && (9.0..10.5).contains(&(houille / h)) && (20.0..24.0).contains(&(tronc / h)) && fuel(STICK) < 150.0, "{sumi} {houille} {tronc}");
        assert!(fuel(STONE as Id) == 0.0 && fuel(IRON_INGOT) == 0.0 && fuel(RAW_IRON) == 0.0);
    }

    #[test]
    /// D4b : les outils, hoko et armures d'akagane et d'or se forgent comme les autres.
    fn copper_and_gold_recipes() {
        let (cu, au, s) = (COPPER_INGOT, GOLD_INGOT, STICK);
        assert_eq!(match_grid(&grid([cu, cu, cu, 0, s, 0, 0, s, 0])).map(|r| r.out), Some(tool_id(PICK, 5)));
        assert_eq!(match_grid(&grid([au, 0, 0, au, 0, 0, s, 0, 0])).map(|r| r.out), Some(tool_id(SWORD, 6)));
        assert_eq!(match_grid(&grid([0, 0, cu, 0, s, 0, s, 0, 0])).map(|r| r.out), Some(HOKO_COPPER));
        assert_eq!(match_grid(&grid([0, 0, au, 0, s, 0, s, 0, 0])).map(|r| r.out), Some(HOKO_GOLD));
        assert_eq!(match_grid(&grid([cu, cu, cu, cu, 0, cu, 0, 0, 0])).map(|r| r.out), Some(armor_id(HEAD, 6)));
        assert_eq!(match_grid(&grid([cu, 0, cu, cu, cu, cu, cu, cu, cu])).map(|r| r.out), Some(armor_id(BODY, 6)));
        // Pas d'armure d'or nouvelle : le lingot d'or donne toujours l'armure d'or.
        assert_eq!(match_grid(&grid([au, au, au, au, 0, au, 0, 0, 0])).map(|r| r.out), Some(armor_id(HEAD, 3)));
    }
    #[test]
    /// D4c : l'akagane ouvrage, pour chaque patine, cire ou non, et la cire du rayon de miel.
    fn worked_copper_recipes() {
        use crate::copper::{self as cu, id as cid};
        let ing = COPPER_INGOT;
        assert_eq!(match_grid(&grid([ing; 9])).map(|r| (r.out, r.n)), Some((COPPER_BLOCK as Id, 1)));
        let waxed_block = cid(cu::BLOCK, 0, true) as Id;
        assert_eq!(match_grid(&grid([0, 0, 0, 0, waxed_block, 0, 0, 0, 0])).map(|r| (r.out, r.n)), Some((ing, 9)));
        for waxed in [false, true] {
            for age in 0..cu::AGES {
                let k = |f: u8| cid(f, age, waxed) as Id;
                let (b, c, h) = (k(cu::BLOCK), k(cu::CUT), k(cu::SLAB));
                assert_eq!(match_grid(&grid([b, b, 0, b, b, 0, 0, 0, 0])).map(|r| (r.out, r.n)), Some((c, 4)));
                assert_eq!(match_grid(&grid([c, c, c, 0, 0, 0, 0, 0, 0])).map(|r| (r.out, r.n)), Some((h, 6)));
                assert_eq!(match_grid(&grid([c, 0, 0, c, c, 0, c, c, c])).map(|r| (r.out, r.n)), Some((k(cu::STAIRS), 4)));
                assert_eq!(match_grid(&grid([h, 0, 0, h, 0, 0, 0, 0, 0])).map(|r| (r.out, r.n)), Some((k(cu::CHISELED), 1)));
                assert_eq!(match_grid(&grid([0, b, 0, b, 0, b, 0, b, 0])).map(|r| (r.out, r.n)), Some((k(cu::GRATE), 4)));
                assert_eq!(match_grid(&grid([0, b, 0, b, GLASS as Id, b, 0, WIRE as Id, 0])).map(|r| (r.out, r.n)), Some((k(cu::BULB), 4)));
                assert!(match_grid(&grid([0, b, 0, b, EMBER_CRYSTAL, b, 0, WIRE as Id, 0])).is_none());
                let e = EMBER_CRYSTAL;
                assert_eq!(match_grid(&grid([0, e, 0, e, ARROW, e, 0, e, 0])).map(|r| (r.out, r.n)), Some((HOTARU_YA, 2)));
            }
        }
        // Koshi, kusari, tsuri-doro, hiraishin et bonbori, de fer ou d'akagane neuf.
        let ii = IRON_INGOT;
        assert_eq!(match_grid(&grid([ii, ii, ii, ii, ii, ii, 0, 0, 0])).map(|r| (r.out, r.n)), Some((IRON_BARS as Id, 2)));
        let ci = COPPER_INGOT;
        assert_eq!(match_grid(&grid([0, 0, 0, ci, ci, ci, ci, ci, ci])).map(|r| (r.out, r.n)), Some((COPPER_BARS as Id, 2)));
        assert_eq!(match_grid(&grid([0, COPPER_NUGGET, 0, 0, ci, 0, 0, COPPER_NUGGET, 0])).map(|r| r.out), Some(COPPER_CHAIN as Id));
        assert_eq!(match_grid(&grid([IRON_NUGGET, 0, 0, ii, 0, 0, IRON_NUGGET, 0, 0])).map(|r| r.out), Some(IRON_CHAIN as Id));
        let n = IRON_NUGGET;
        assert_eq!(match_grid(&grid([n, n, n, n, TORCH as Id, n, n, n, n])).map(|r| r.out), Some(LANTERN as Id));
        let n = COPPER_NUGGET;
        assert_eq!(match_grid(&grid([n, n, n, n, COPPER_TORCH as Id, n, n, n, n])).map(|r| r.out), Some(COPPER_LANTERN as Id));
        assert_eq!(match_grid(&grid([0, ci, 0, 0, ci, 0, 0, ci, 0])).map(|r| r.out), Some(LIGHTNING_ROD as Id));
        assert_eq!(match_grid(&grid([0, 0, n, 0, 0, COAL, 0, 0, STICK])).map(|r| (r.out, r.n)), Some((COPPER_TORCH as Id, 4)));
        // Les blocs des âmes.
        let soul = crate::yomi::TAMA_TSUCHI as Id;
        assert_eq!(match_grid(&grid([COAL, 0, 0, STICK, 0, 0, soul, 0, 0])).map(|r| (r.out, r.n)), Some((crate::tamashii::TORCH as Id, 4)));
        assert_eq!(match_grid(&grid([COAL, 0, 0, STICK, 0, 0, SOUL_SAND as Id, 0, 0])).map(|r| r.out), Some(crate::tamashii::TORCH as Id));
        let t = crate::tamashii::TORCH as Id;
        let n = IRON_NUGGET;
        assert_eq!(match_grid(&grid([n, n, n, n, t, n, n, n, n])).map(|r| r.out), Some(crate::tamashii::TORO as Id));
        let (c, g) = (crate::tamashii::NAMIDA as Id, EMBER as Id);
        assert_eq!(match_grid(&grid([c, c, c, g, g, g, c, c, c])).map(|r| r.out), Some(crate::tamashii::ANCHOR as Id));
        let pl = PLANKS as Id;
        assert_eq!(match_grid(&grid([pl, pl, pl, pl, pl, pl, 0, 0, 0])).map(|r| (r.out, r.n)), Some((TRAPDOOR as Id, 2)));
        assert_eq!(match_grid(&grid([ii, ii, 0, ii, ii, 0, 0, 0, 0])).map(|r| r.out), Some(IRON_TRAPDOOR as Id));
        assert_eq!(match_grid(&grid([0, ci, ci, 0, ci, ci, 0, 0, 0])).map(|r| r.out), Some(COPPER_TRAPDOOR as Id));
        assert_eq!(match_grid(&grid([ci, ci, 0, ci, ci, 0, ci, ci, 0])).map(|r| (r.out, r.n)), Some((COPPER_DOOR as Id, 1)));
        let ch = CHEST as Id;
        assert_eq!(match_grid(&grid([ci, ci, ci, ci, ch, ci, ci, ci, ci])).map(|r| r.out), Some(COPPER_CHEST as Id));
        let (kb, to) = (CARVED_KABOCHA as Id, TORCH as Id);
        assert_eq!(match_grid(&grid([0, kb, 0, 0, to, 0, 0, 0, 0])).map(|r| r.out), Some(KABOCHA_LANTERN as Id));
        // Seul le bloc neuf (cire ou non) rend ses lingots ; le rayon de miel cire toutes les variantes.
        assert!(match_grid(&grid([0, 0, 0, 0, cid(cu::BLOCK, 1, false) as Id, 0, 0, 0, 0])).is_none());
        for form in 0..cu::FORMS {
            for age in 0..cu::AGES {
                let raw = cid(form, age, false) as Id;
                assert_eq!(match_grid(&grid([MITSURO, 0, 0, 0, 0, 0, 0, 0, raw])).map(|r| r.out), Some(cid(form, age, true) as Id));
            }
        }
    }

    /// Les teintures : leurs sources, leurs melanges, et la fourrure teinte depuis n'importe quelle autre couleur.
    #[test]
    fn dyes_mix_and_colour_wool() {
        use crate::dyes::{self, dye, wool};
        let out = |cells: [Id; 9]| match_grid(&grid(cells)).map(|r| (r.out, r.n));
        assert_eq!(out([0, 0, 0, 0, FLOWER as Id, 0, 0, 0, 0]), Some((dye(dyes::RED), 1)));
        assert_eq!(out([FERTILIZER, 0, 0, 0, 0, 0, 0, 0, 0]), Some((dye(dyes::WHITE), 1)));
        assert_eq!(out([dye(dyes::WHITE), 0, 0, 0, 0, 0, 0, 0, dye(dyes::RED)]), Some((dye(dyes::PINK), 2)));
        assert_eq!(out([dye(dyes::BLACK), dye(dyes::WHITE), dye(dyes::WHITE), 0, 0, 0, 0, 0, 0]), Some((dye(dyes::LIGHT_GRAY), 3)));
        assert_eq!(out([dye(dyes::BLUE), dye(dyes::RED), dye(dyes::RED), dye(dyes::WHITE), 0, 0, 0, 0, 0]), Some((dye(dyes::MAGENTA), 4)));
        assert_eq!(out([0, 0, 0, 0, crate::flowers::KIKYO as Id, 0, 0, 0, 0]), Some((dye(dyes::BLUE), 1)));
        assert_eq!(out([0, 0, 0, 0, GUNJO, 0, 0, 0, 0]), Some((dye(dyes::BLUE), 1)));
        // L'autel d'enchantement, comme la table de Minecraft : un livre, deux diamants, quatre obsidiennes.
        let o = OBSIDIAN as Id;
        assert_eq!(out([0, BOOK, 0, DIAMOND, o, DIAMOND, o, o, o]), Some((ENCHANT_TABLE as Id, 1)));
        assert_eq!(out([0, 0, 0, 0, crate::flowers::SUZURAN as Id, 0, 0, 0, 0]), Some((dye(dyes::WHITE), 1)));
        assert_eq!(out([crate::flowers::TANPOPO as Id, 0, 0, 0, 0, 0, 0, 0, 0]), Some((dye(dyes::YELLOW), 1)));
        assert_eq!(out([0, 0, 0, 0, crate::flowers::HIMAWARI as Id, 0, 0, 0, 0]), Some((dye(dyes::YELLOW), 2)));
        assert_eq!(out([0, 0, 0, 0, crate::flowers::HANABIRA as Id, 0, 0, 0, 0]), Some((dye(dyes::PINK), 1)));
        let n = GOLD_NUGGET;
        assert_eq!(out([n, n, n, n, crate::flowers::TANPOPO as Id, n, n, n, n]), Some((crate::flowers::KIN_TANPOPO as Id, 1)));
        assert_eq!(smelt(CACTUS as Id), Some(dye(dyes::GREEN)));
        assert_eq!(smelt_xp(CACTUS as Id), 1.0);
        // Toute fourrure d'une autre couleur prend la teinture ; la meme non.
        for c in 0..dyes::COUNT {
            for w in 0..dyes::COUNT {
                let got = out([0, dye(c), 0, 0, wool(w) as Id, 0, 0, 0, 0]);
                assert_eq!(got, (c != w).then_some((wool(c) as Id, 1)), "teinture {c} sur fourrure {w}");
            }
        }
        // Une recette par couleur dans le livre : les variantes partagent leur groupe.
        let groups: std::collections::HashSet<u32> = recipes().iter().filter(|r| r.group != 0).map(|r| r.group).collect();
        assert_eq!(groups.len(), 145, "seize fourrures, seize mosen, seize futons, seize jūbako, seize kinchaku, l'ayashii-jiru, seize demi-blocs et seize marches de fourrure, seize zabuton, seize furoshiki");
        // G10 : le furoshiki et le hoshi-momen.
        assert_eq!(out([LEATHER, LEATHER, LEATHER, GLASS as Id, wool(dyes::RED) as Id, GLASS as Id, 0, 0, 0]), Some((crate::momen::harness(dyes::RED), 1)));
        let t = YUREI_TEAR;
        assert_eq!(out([t, t, t, t, SOUL_SAND as Id, t, t, t, t]), Some((crate::momen::HOSHI_MOMEN as Id, 1)));
        // D13e : le jūbako, et sa teinture qui garde son contenu.
        let jb = crate::jubako::START as Id;
        assert_eq!(out([0, SAZAE_GARA, 0, 0, CHEST as Id, 0, 0, SAZAE_GARA, 0]), Some((jb, 1)));
        let mut g: Vec<Slot> = vec![None; 9];
        g[0] = Some(Stack { art: 77, ..Stack::new(jb, 1) });
        g[4] = Some(Stack::new(dye(dyes::RED), 1));
        assert_eq!(result(&g), Some(Stack { art: 77, ..Stack::new(crate::jubako::block(Some(dyes::RED)) as Id, 1) }));
        assert!(recipes().iter().filter(|r| r.group == 33 + dyes::RED as u32).all(|r| r.out == dyes::futon(dyes::RED) as Id));
        assert!(recipes().iter().filter(|r| r.group == 1 + dyes::RED as u32).all(|r| r.out == wool(dyes::RED) as Id));
        assert!(recipes().iter().filter(|r| r.group == 17 + dyes::RED as u32).all(|r| r.out == dyes::carpet(dyes::RED) as Id));
        // D5e : le mosen (2 fourrures → 3, reteint un par un), les parois shoji teintes (8 autour d'une teinture → 8)
        // et les cloisons teintes (6 parois teintes → 16, ou 8 cloisons autour d'une teinture → 8).
        let (red, blue) = (dyes::RED, dyes::BLUE);
        let w = wool(red) as Id;
        assert_eq!(out([w, w, 0, 0, 0, 0, 0, 0, 0]), Some((dyes::carpet(red) as Id, 3)));
        assert_eq!(out([WOOL as Id, WOOL as Id, 0, 0, 0, 0, 0, 0, 0]), Some((dyes::carpet(dyes::WHITE) as Id, 3)));
        assert!(out([w, wool(blue) as Id, 0, 0, 0, 0, 0, 0, 0]).is_none(), "deux fourrures de la meme couleur");
        assert_eq!(out([dye(blue), dyes::carpet(red) as Id, 0, 0, 0, 0, 0, 0, 0]), Some((dyes::carpet(blue) as Id, 1)));
        assert!(out([dye(blue), dyes::carpet(blue) as Id, 0, 0, 0, 0, 0, 0, 0]).is_none(), "deja de cette couleur");
        let (g, t, p) = (GLASS as Id, dye(red), SHOJI as Id);
        assert_eq!(out([g, g, g, g, t, g, g, g, g]), Some((dyes::glass(red) as Id, 8)));
        let sg = dyes::glass(red) as Id;
        assert_eq!(out([sg, sg, sg, sg, sg, sg, 0, 0, 0]), Some((dyes::pane(red) as Id, 16)));
        assert_eq!(out([p, p, p, p, t, p, p, p, p]), Some((dyes::pane(red) as Id, 8)));
        assert!(fuel(w) > 0.0 && (fuel(w) - fuel(WOOL as Id)).abs() < 0.2 * fuel(w) && fuel(dyes::carpet(red) as Id) < fuel(w));
        // D5f : l'argile (4 boules → un bloc ; cuite, la terre cuite suyaki, 0,35), le raku (8 suyaki autour d'une
        // teinture → 8 ; cuit, le carreau d'Arita, 0,1), la poudre de shikkui (une teinture, 4 sables, 4 graviers,
        // sans forme → 8), les demi-blocs (3 → 6) et les marches (6 → 4) de shikkui.
        let ball = NENDO_BALL;
        assert_eq!(out([ball, ball, 0, ball, ball, 0, 0, 0, 0]), Some((NENDO as Id, 1)));
        assert_eq!((smelt(NENDO as Id), smelt_xp(NENDO as Id)), (Some(SUYAKI as Id), 0.35));
        let y = SUYAKI as Id;
        assert_eq!(out([y, y, y, y, t, y, y, y, y]), Some((dyes::terracotta(red) as Id, 8)));
        for c in 0..dyes::COUNT {
            assert_eq!((smelt(dyes::terracotta(c) as Id), smelt_xp(dyes::terracotta(c) as Id)), (Some(dyes::glazed(c) as Id), 0.1), "raku {c}");
        }
        assert!(smelt(SUYAKI as Id).is_none() && smelt(dyes::glazed(red) as Id).is_none() && smelt(dyes::powder(red) as Id).is_none());
        let (sa, gr) = (SAND as Id, GRAVEL as Id);
        assert_eq!(out([sa, gr, sa, gr, dye(blue), gr, sa, gr, sa]), Some((dyes::powder(blue) as Id, 8)));
        assert_eq!(out([dye(blue), sa, sa, sa, sa, gr, gr, gr, gr]), Some((dyes::powder(blue) as Id, 8)), "sans forme");
        assert!(out([dye(blue), sa, sa, sa, sa, sa, gr, gr, gr]).is_none(), "quatre sables et quatre graviers, pas cinq et trois");
        let k = dyes::concrete(red) as Id;
        assert_eq!(out([k, k, k, 0, 0, 0, 0, 0, 0]), Some((dyes::concrete_slab(red) as Id, 6)));
        assert_eq!(out([k, 0, 0, k, k, 0, k, k, k]), Some((dyes::concrete_stairs(red) as Id, 4)));
        assert_eq!(out([0, 0, k, 0, k, k, k, k, k]), Some((dyes::concrete_stairs(red) as Id, 4)), "en miroir");
        // Le shikkui ne se fabrique pas : il faut mouiller la poudre.
        assert!(recipes().iter().all(|r| dyes::concrete_color(r.out as B).is_none()));
        // D5g : le futon de chaque couleur (3 fourrures sur 3 planches), reteint d'une teinture ; la natte goza (3
        // bottes de wara → 4) ; la bougie rosoku (une corde sur un rayon de cire), teinte une fois pour toutes.
        let pl = PLANKS as Id;
        for c in 0..dyes::COUNT {
            let f = wool(c) as Id;
            assert_eq!(out([f, f, f, pl, pl, pl, 0, 0, 0]), Some((dyes::futon(c) as Id, 1)), "futon {c}");
            for w in 0..dyes::COUNT {
                assert_eq!(out([0, dye(c), 0, 0, dyes::futon(w) as Id, 0, 0, 0, 0]), (c != w).then_some((dyes::futon(c) as Id, 1)), "teinture {c} sur futon {w}");
            }
            assert_eq!(out([0, 0, 0, dye(c), ROSOKU as Id, 0, 0, 0, 0]), Some((dyes::candle(c) as Id, 1)));
            assert!(out([0, 0, 0, dye(blue), dyes::candle(c) as Id, 0, 0, 0, 0]).is_none(), "une bougie teinte ne se reteint pas");
        }
        assert_eq!(dyes::futon(dyes::WHITE), BED);
        let (f1, f2) = (wool(red) as Id, wool(blue) as Id);
        assert!(out([f1, f2, f1, pl, pl, pl, 0, 0, 0]).is_none(), "trois fourrures de la meme couleur");
        let (wa, st, mi) = (WARA as Id, STRING, MITSURO);
        assert_eq!(out([wa, wa, wa, 0, 0, 0, 0, 0, 0]), Some((GOZA as Id, 4)));
        assert_eq!(out([0, st, 0, 0, mi, 0, 0, 0, 0]), Some((ROSOKU as Id, 1)));
        assert!(out([0, mi, 0, 0, st, 0, 0, 0, 0]).is_none(), "la corde au-dessus du rayon");
        // D5h : la banniere nobori de chaque couleur (six fourrures sur un baton), le metier hataori (deux cordes sur
        // deux planches), les katagami de washi.
        for c in 0..dyes::COUNT {
            let f = wool(c) as Id;
            assert_eq!(out([f, f, f, f, f, f, 0, STICK, 0]), Some((dyes::banner(c) as Id, 1)), "banniere {c}");
        }
        assert!(out([f1, f1, f1, f1, f2, f1, 0, STICK, 0]).is_none(), "six fourrures de la meme couleur");
        assert!(out([f1, f1, f1, f1, f1, f1, STICK, 0, 0]).is_none(), "le baton au milieu");
        assert_eq!(out([st, st, 0, pl, pl, 0, 0, 0, 0]), Some((LOOM as Id, 1)));
        assert!(out([pl, pl, 0, st, st, 0, 0, 0, 0]).is_none(), "les cordes au-dessus des planches");
        use crate::nobori;
        assert_eq!(out([0, 0, 0, 0, WASHI, BRICK as Id, 0, 0, 0]), nobori::katagami_of(nobori::ISHIGAKI).map(|k| (k, 1)));
        assert_eq!(out([crate::flowers::NOJIGIKU as Id, 0, 0, 0, 0, 0, 0, 0, WASHI]), nobori::katagami_of(nobori::KIKU).map(|k| (k, 1)));
        assert!((KATAGAMI..EXTRA_END).filter(|k| recipes().iter().any(|r| r.out == *k)).eq([KATAGAMI, KATAGAMI + 1, KATAGAMI + 2, KATAGAMI + 3, KATAGAMI + 4, KATAGAMI + 5]), "le globe se vend, les trois derniers se trouvent");
        assert_eq!(out([0, crate::blocks::TSUTA as Id, 0, 0, WASHI, 0, 0, 0, 0]), nobori::katagami_of(nobori::YAMAGATA).map(|k| (k, 1)));
        // Le kinoko-jiru : un bol et les deux champignons, ou qu'ils soient.
        assert_eq!(out([0, crate::blocks::BENITENGU as Id, 0, 0, 0, BOWL, crate::blocks::SHIITAKE as Id, 0, 0]), Some((KINOKO_JIRU, 1)));
        let saru = crate::blocks::SARU as Id;
        assert_eq!(out([saru, 0, 0, 0, BOWL, 0, 0, 0, saru]), Some((KINOKO_JIRU, 1)));
        assert_eq!(out([saru, 0, 0, 0, BOWL, 0, 0, 0, crate::blocks::SHIITAKE as Id]), Some((KINOKO_JIRU, 1)));
        assert_eq!(out([saru, 0, 0, 0, BOWL, 0, 0, 0, 0]), None);
        // Le kabu-jiru : six kabu sur un bol ; un kabu, la teinture rouge.
        let k = KABU_ITEM;
        assert_eq!(out([k, k, k, k, k, k, 0, BOWL, 0]), Some((KABU_JIRU, 1)));
        assert!(out([k, k, k, k, k, 0, 0, BOWL, 0]).is_none());
        assert_eq!(out([0, 0, 0, 0, k, 0, 0, 0, 0]), Some((dyes::dye(dyes::RED), 1)));
        assert_eq!(out([0, 0, 0, 0, crate::blocks::MOSS as Id, crate::blocks::MOSS as Id, 0, 0, 0]), Some((crate::blocks::MOSS_CARPET as Id, 3)));
        // Une banniere a motifs et une banniere nue de la meme couleur : la copie, et la premiere reste dans la grille.
        let art = nobori::pack(&[(nobori::BORDER, dyes::BLACK), (nobori::CIRCLE, red)]);
        let white = dyes::banner(dyes::WHITE) as Id;
        let mut g = grid([0, white, 0, 0, 0, 0, white, 0, 0]);
        assert!(result(&g).is_none() && kept(&g).is_none(), "deux bannieres nues ne donnent rien");
        g[6] = Some(Stack { art, ..Stack::new(white, 1) });
        assert_eq!((result(&g), kept(&g)), (Some(Stack { art, ..Stack::new(white, 1) }), Some(6)));
        g[1] = Some(Stack::new(dyes::banner(red) as Id, 1));
        assert!(result(&g).is_none() && kept(&g).is_none(), "deux couleurs");
        assert!(fuel(white) > 0.0 && fuel(LOOM as Id) > fuel(white));
        // D5i : un bouclier et une banniere, le bouclier pare ; rien ne reste dans la grille. Deux boucliers uses
        // se reparent comme avant, sans parure.
        let mut g = grid([0, 0, 0, SHIELD, 0, 0, 0, 0, 0]);
        g[8] = Some(Stack { art, ..Stack::new(white, 2) });
        let adorned = result(&g).expect("un bouclier pare");
        assert_eq!((adorned.id, adorned.n, nobori::shield_base(adorned.art), nobori::layers(adorned.art), kept(&g)), (SHIELD, 1, Some(dyes::WHITE), art, None));
        g[8] = Some(Stack { dur: 10, ..adorned });
        g[3] = Some(Stack { dur: 20, ..Stack::new(SHIELD, 1) });
        assert_eq!(result(&g).map(|s| (s.id, s.art)), Some((SHIELD, 0)));
    }

    /// D6 : les familles d'ingredients et les recettes du bois. Un tronc donne quatre planches de son essence sous
    /// ses quatre formes (tronc, tronc ecorce, bois, bois ecorce) ; quatre troncs en carre, trois bois ; quatre
    /// troncs ecorces, trois bois ecorces ; les quatre formes chauffent le four et s'y carbonisent pareil.
    #[test]
    fn wood_families_and_recipes() {
        use crate::woods as w;
        let out = |cells: [Id; 9]| match_grid(&grid(cells)).map(|r| (r.out, r.n));
        for e in 0..w::COUNT {
            let forms = w::log_forms(e).map(|b| b as Id);
            let [log, bare, wood, bare_wood] = forms;
            let (own, other) = (LOGS_OF + e as Id, LOGS_OF + ((e + 1) % w::COUNT) as Id);
            for form in forms {
                assert_eq!(out([0, 0, 0, 0, form, 0, 0, 0, 0]), Some((w::planks(e) as Id, 4)), "{}", name(form));
                assert_eq!((smelt(form), smelt_xp(form)), (Some(CHARCOAL), 0.15), "{}", name(form));
                // Six cents kilos de bois : presque un jour de four.
                assert!((16.0..24.0).contains(&(fuel(form) / crate::temps::HEURE)), "{} : {}", name(form), fuel(form));
                assert!(fits(ANY_LOG, form) && fits(own, form) && !fits(other, form) && !fits(ANY_PLANKS, form), "{}", name(form));
            }
            assert_eq!(out([log, log, 0, log, log, 0, 0, 0, 0]), Some((wood, 3)));
            assert_eq!(out([0, 0, 0, 0, bare, bare, 0, bare, bare]), Some((bare_wood, 3)));
            assert!(out([wood, wood, 0, wood, wood, 0, 0, 0, 0]).is_none(), "le bois ne se remet pas en carre");
            assert!(out([log, bare, 0, log, log, 0, 0, 0, 0]).is_none(), "ecorce et non ecorce ne se melent pas");
            assert!(!fits(own, w::planks(e) as Id) && !fits(ANY_LOG, w::leaves(e) as Id));
            assert_eq!((members(own), need_name(own)), (forms.to_vec(), format!("Tronc ou bois de {}", w::NAMES[e as usize])));
        }
        // Les essences des autres pays s'y ajoutent : une famille, quatre troncs, une planche chacune.
        let n = w::neuves().count();
        // Seize familles (avec les tiges de Yomi) ; celle des troncs a quarante-huit membres, le tronc de hinoki en tete.
        assert_eq!((families().len(), members(ANY_LOG).len(), members(ANY_LOG)[0], members(ANY_PLANKS).len()), (18 + n, 48 + 4 * n, LOG as Id, 13 + n));
        // Le four et la pioche de pierre se font de sumi-ishi comme de pierre de muraille.
        let su = crate::ishi::block(crate::ishi::SUMI) as Id;
        assert_eq!(out([su, su, su, su, 0, su, su, su, su]), Some((FURNACE as Id, 1)));
        assert!(fits(ANY_STONE, COBBLE as Id) && !fits(ANY_STONE, STONE as Id));
        // La botte de bambou n'est pas un tronc : elle n'entre pas dans la famille des troncs.
        assert!(!fits(ANY_LOG, w::log(w::TAKE) as Id) && fits(ANY_PLANKS, w::planks(w::TAKE) as Id) && fits(ANY_WOOD_SLAB, w::slab(w::TAKE) as Id));
        assert!(families().iter().all(|f| is_family(*f)) && !is_family(LOGS_OF + w::COUNT as Id) && !is_family(LOG as Id));
        assert_eq!(members(STICK), [STICK]);
        // Des planches melees font un etabli ; l'inventaire paie une recette avec les membres de la famille, et
        // eux seuls.
        let (a, b) = (w::planks(w::SUGI) as Id, w::planks(w::SAKURA) as Id);
        assert_eq!(out([a, b, 0, b, a, 0, 0, 0, 0]), Some((CRAFT as Id, 1)));
        let planks = recipes().iter().find(|r| r.out == a).unwrap();
        let mut inv: Vec<Slot> = vec![Some(Stack::new(w::stripped_wood(w::KUSU) as Id, 5)), Some(Stack::new(w::stripped_wood(w::SUGI) as Id, 2)), None];
        assert_eq!((have(&inv, LOGS_OF + w::SUGI as Id), have(&inv, ANY_LOG)), (2, 7));
        assert!(can_craft(planks, &inv) && take(planks, &mut inv));
        assert_eq!((inv[0].map(|s| s.n), inv[1].map(|s| s.n)), (Some(5), Some(1)), "le kusu ne paie pas pour le sugi");
    }
}
