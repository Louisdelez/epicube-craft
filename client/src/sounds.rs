//! Quel son pour quoi : la matiere des blocs, la voix des creatures, les evenements du serveur.
use crate::audio;
use glam::Vec3;
use shared::blocks::*;
use shared::mobs as mk;

/// Tous les bruitages que le jeu demande (un test verifie qu'ils existent dans le dossier audio).
#[cfg(test)]
pub const SFX: &[&str] = &[
    "pas_herbe", "pas_pierre", "pas_bois", "pas_neige", "pas_sable", "pas_eau",
    "coup_pierre", "casse_pierre", "coup_bois", "casse_bois", "coup_terre", "casse_terre", "coup_verre", "casse_verre",
    "coup_metal", "casse_metal", "coup_tissu", "casse_tissu", "pose",
    "frappe", "blessure", "lame", "parade", "tir", "fleche", "explosion",
    "mange", "ramasse", "pieces", "coffre_ouvre", "coffre_ferme", "levier", "bouton", "piston", "distributeur",
    "plouf", "gong", "grincement", "casse_outil",
    "clic", "ouvre", "ferme", "case", "fabrique",
    "cerf", "sanglier", "tanuki", "grue", "oni", "squelette", "araignee", "lanterne", "yurei", "wanyudo", "ryujin", "villageois",
    "abeille",
];

/// Boucles d'ambiance.
#[cfg(test)]
pub const AMBIENCES: &[&str] = &["jour", "nuit", "grotte", "vent", "yomi", "sous_eau", "feu", "eau", "lave", "pluie"];

use shared::proto::sound as kind;

/// Les sons generes avec ElevenLabs (familles des blocs, cris des creatures), ecrits par EpicubeSons/outils/brancher.py.
mod sonotheque {
    use shared::mobs as mk;
    include!("sonotheque.rs");
}

/// Le titre d'une musique ElevenLabs (« plaine_2 » : « ... »).
pub fn titre_musique(nom: &str) -> Option<&'static str> {
    sonotheque::MUSIQUES.iter().find(|(n, _)| *n == nom).map(|(_, t)| *t)
}

/// Le sous-titre d'un son ElevenLabs des blocs (les creatures donnent le leur en jouant).
pub fn sous_titre(nom: &str) -> Option<&'static str> {
    if let Some((_, t)) = sonotheque::SOUS_TITRES.iter().find(|(n, _)| *n == nom) {
        return Some(t);
    }
    let (debut, _) = nom.split_once('_')?;
    Some(match debut {
        "casse" => "Bloc brisé",
        "coup" => "Bloc qui cogne",
        "pose" => "Bloc posé",
        "chute" => "Chute",
        _ => return None,
    })
}

/// Un nom en minuscules et sans accents (les noms s'ecrivent parfois sans : « Echelle de corde »).
fn plat(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'à' | 'â' | 'ā' => 'a',
            'ō' | 'ô' => 'o',
            'ū' | 'û' | 'ù' => 'u',
            'ī' | 'î' | 'ï' => 'i',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

/// `k` apparait-il en mots entiers dans `nom` (deja a plat) ?
fn a_le_mot(nom: &str, k: &str) -> bool {
    nom.match_indices(k).any(|(i, _)| {
        let avant = nom[..i].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
        let apres = nom[i + k.len()..].chars().next().is_none_or(|c| !c.is_alphanumeric());
        avant && apres
    })
}

/// Cherche dans une table (nom, valeur) la premiere entree dont le nom apparait dans celui du bloc ; le resultat se
/// garde par table et par bloc.
fn par_nom(b: B, table: &'static [(&'static str, &'static str)], lieu: u8) -> Option<&'static str> {
    thread_local! {
        static VU: std::cell::RefCell<std::collections::HashMap<(u8, B), Option<&'static str>>> = Default::default();
    }
    if let Some(f) = VU.with(|v| v.borrow().get(&(lieu, b)).copied()) {
        return f;
    }
    let nom = plat(&shared::items::name(b as shared::items::Id));
    let f = table.iter().find(|(k, _)| a_le_mot(&nom, &plat(k))).map(|(_, v)| *v);
    VU.with(|v| v.borrow_mut().insert((lieu, b), f));
    f
}

/// La famille de son ElevenLabs d'un bloc, d'apres son nom (« Marches d'ardoise polie » : « ardoise polie ») ; puis
/// les essences de bois qui ont leur son (le sakura, les bois de Yomi).
fn famille(b: B) -> Option<&'static str> {
    const ESSENCES: &[(&str, &str)] = &[("sakura", "bois_de_sakura"), ("kurenai", "bois_de_yomi"), ("asagi", "bois_de_yomi")];
    par_nom(b, sonotheque::BLOCS, 0).or_else(|| par_nom(b, ESSENCES, 1))
}

/// Le bloc Minecraft dont un mecanisme reprend les sons, d'apres son nom (« Porte de bambou » : bamboo_wood_door) ;
/// les essences sans sons a elles prennent ceux du hinoki.
fn bloc_mc(b: B) -> Option<&'static str> {
    const BOIS: &[(&str, &str)] = &[
        ("plancher rossignol", "wooden_pressure_plate"),
        ("plateau de balance", "metal_pressure_plate"),
        ("age-buta", "wooden_trapdoor"),
        ("kido", "fence_gate"),
        ("fusuma", "wooden_door"),
        ("sceau", "wooden_button"),
        ("kanban suspendu", "hanging_sign"),
        ("kanban", "sign"),
        ("jubako", "shulker_box"),
        ("tansu", "chest"),
    ];
    par_nom(b, sonotheque::MECA, 2).or_else(|| par_nom(b, BOIS, 3))
}

/// Le son d'un evenement Minecraft (« block.barrel.open »), s'il a ete genere.
pub fn mc(id: &str) -> Option<&'static str> {
    let t = sonotheque::EVENEMENTS;
    t.binary_search_by(|(k, _)| (*k).cmp(id)).ok().map(|i| t[i].1).filter(|n| audio::has(n))
}

/// Le son d'un mecanisme (« open », « click_on »...) selon son bloc.
fn meca(b: B, evt: &str) -> Option<&'static str> {
    mc(&format!("block.{}.{evt}", bloc_mc(b)?))
}

/// Le nom Minecraft d'une creature (celui de ses petits s'ils en ont un).
fn entite(kind: shared::mobs::Espece, baby: bool) -> Option<&'static str> {
    let t = sonotheque::MOB_MC;
    t.iter().find(|(k, p, _)| *k == kind && *p == baby).or_else(|| t.iter().find(|(k, p, _)| *k == kind && !*p)).map(|(_, _, e)| *e)
}

/// Le son d'une creature pour un evenement Minecraft (« step », « eat »...) : celui des petits d'abord.
pub fn bete(kind: shared::mobs::Espece, baby: bool, evt: &str) -> Option<&'static str> {
    let essai = |p: bool| entite(kind, p).and_then(|e| mc(&format!("entity.{e}.{evt}")));
    if baby { essai(true).or_else(|| essai(false)) } else { essai(false) }
}

thread_local! {
    /// Le bloc la ou le serveur fait un bruit (voir `lieu`).
    static LIEU: std::cell::Cell<(B, u8)> = const { std::cell::Cell::new((0, 0)) };
}

/// Le bloc (et sa metadonnee) a l'endroit du prochain bruit du serveur : il choisit le son (une porte de bambou, un
/// taru, un jubako...).
pub fn lieu(b: B, m: u8) {
    LIEU.with(|l| l.set((b, m)));
}

fn ici() -> (B, u8) {
    LIEU.with(|l| l.get())
}

/// Le nom ElevenLabs d'une ancienne matiere, quand ses sons existent (la terre sonne comme le gravier, comme dans
/// Minecraft ; le verre est la paroi shoji ; le tissu, la fourrure).
fn nouvelle(m: &'static str) -> &'static str {
    match m {
        "terre" => "gravier",
        "verre" => "shoji",
        "tissu" => "fourrure",
        m => m,
    }
}

/// Matiere d'un bloc : (son des pas, son des coups). Les coups donnent aussi "casse_<matiere>" et "pose_<matiere>".
/// Le son propre a la famille du bloc s'il a ete genere, sinon celui de sa matiere d'autrefois.
pub fn material(b: B) -> (&'static str, &'static str) {
    let (pas, coup) = ancienne_matiere(b);
    let f = famille(b);
    let pas = f.filter(|f| audio::has(&format!("pas_{f}"))).unwrap_or(pas);
    let complet = |f: &str| audio::has(&format!("coup_{f}")) && audio::has(&format!("casse_{f}"));
    let coup = f.filter(|f| complet(f)).or_else(|| Some(nouvelle(coup)).filter(|n| complet(n))).unwrap_or(coup);
    (pas, coup)
}

/// Le bruit d'un bloc qui casse (« casse_<famille> ») : celui de sa famille s'il existe, meme sans bruit de coup.
fn casse(b: B) -> String {
    famille(b).map(|f| format!("casse_{f}")).filter(|n| audio::has(n)).unwrap_or_else(|| format!("casse_{}", material(b).1))
}

/// Les anciennes matieres : cinq sons de pas, sept de coups.
pub fn ancienne_matiere(b: B) -> (&'static str, &'static str) {
    match b {
        GRASS | DIRT | FARMLAND | MOSS | GLOW_MOSS | CRIMSON_MOSS | LEAVES | CEDAR_LEAVES | MAPLE_LEAVES | SAPLING | WHEAT | CARROT
        | TALLGRASS | FLOWER | CACTUS | SOY | KABU | KOKEMOMO | KAGARI_NAE | UTSUBO_NAE | TEA | STEM | SUIKA_STEM | KABOCHA | SUIKA | CARVED_KABOCHA | KABOCHA_LANTERN | LOTUS | SATOKIBI | SHIITAKE | BENITENGU | CACTUS_FLOWER | KOMBU | AMAMO | NORI_BLOCK | WARA
        | TAKENOKO | TSUTA | HOZUKI | HOZUKI_PLANT | MOSS_CARPET | HOTARU | WARABI | KAYA | ZENMAI | KAREKI | SASA | KARESHIBA | KARE_SUSUKI | HOTARUBUKURO
        | SATSUKI | SATSUKI_HANA | NE_TSUCHI | HIGENE | FUKI | AKITABUKI | AKITABUKI_E | OCHIBA
        | HAIGOKE | HAIGOKE_SHIKI | HAIGOKE_SHIKI_UE | HAIGOKE_TARE | URUSHI_KAI | URUSHI | HIRUGI_TSURI => ("herbe", "terre"),
        // La boue, la boue tassee et les racines boueuses : de la terre mouillee.
        DORO | DORO_KATAME | DORO_NE => ("sable", "terre"),
        ARETSUCHI | FUYODO | KINSHI | shared::tsuika::MICHI | shared::tsuika::DODAN => ("herbe", "terre"),
        // Les gama-tōrō sonnent comme une lumiere de grenouille, un peu de verre mou.
        _ if shared::tsuika::is_froglight(b) => ("pierre", "verre"),
        HIRUGI_NE => ("bois", "bois"),
        BEE_NEST | BEEHIVE | WAX_BLOCK => ("bois", "bois"),
        SAND | AKASUNA | GRAVEL | SOUL_SAND | shared::hakkutsu::HORI_SUNA | shared::hakkutsu::HORI_JARI => ("sable", "terre"),
        SNOW | SNOW_LAYER | shared::kori::KONAYUKI => ("neige", "terre"),
        PLANKS | LOG | CRAFT | CHEST | BAMBOO | COMPOSTER | NOTE | TARGET | DOOR | TRAPDOOR | LEVER | TORCH | COPPER_TORCH | shared::tamashii::TORCH | shared::tamashii::IRORI | SIGTORCH | SUNDIAL | VERMILION | BOOKSHELF | EXPLOSIVE
        | BONE_BLOCK | HOOK | TRAPPED_CHEST | WOOD_BUTTON | ONI_SHIITAKE | ONI_BENITENGU | KINOKO_E | KAKAO | SARU | KODAMA => ("bois", "bois"),
        GLASS | ICE | shared::kori::ASSHUKU | shared::kori::AOGORI | LAMP | CRYSTAL | ONIBI | ABYSS_PORTAL | ZENITH_PORTAL | GATEWAY => ("pierre", "verre"),
        _ if shared::portail::mene(b).is_some() => ("pierre", "verre"),
        IRON_BLOCK | VOLT_BLOCK | SATETSU | ANVIL | PISTON | STICKY_PISTON | PISTON_HEAD | DROPPER | HOPPER | OBSERVER | RAIL | POWERED_RAIL | ACTIVATOR_RAIL
        | DETECTOR_RAIL | SPAWNER | REPEATER | COMPARATOR | BUTTON | PLATE | LIGHT_PLATE | HEAVY_PLATE | IRON_DOOR | IRON_TRAPDOOR | KAMA | GOLD_BLOCK | DIAMOND_BLOCK
        | IRON_BARS | IRON_CHAIN | LANTERN | shared::tamashii::TORO => ("pierre", "metal"),
        WOOL | COBWEB | TRIPWIRE | WIRE => ("sable", "tissu"),
        // Le futon est d'etoffe ; la natte goza, de paille ; la bougie se pose comme un petit objet de bois.
        GOZA => ("herbe", "terre"),
        _ if is_bed(b) => ("sable", "tissu"),
        _ if is_candle(b) => ("bois", "bois"),
        // Le kagami-mochi s'ecrase comme l'etoffe (le gateau de Minecraft sonne la laine).
        _ if shared::kagami::is(b) => ("sable", "tissu"),
        // La glycine celeste : un sarment, du bois (comme le chorus).
        _ if shared::glycine::is(b) => ("bois", "bois"),
        // La banniere nobori (sa hampe) et le metier hataori sonnent le bois.
        LOOM => ("bois", "bois"),
        _ if is_banner(b) => ("bois", "bois"),
        _ if shared::dyes::wool_any(b).or(shared::dyes::carpet_color(b)).is_some() => ("sable", "tissu"),
        _ if shared::dyes::is_glass(b) || shared::dyes::is_pane(b) => ("pierre", "verre"),
        // L'argile nendo et la poudre de shikkui crissent comme le gravier et le sable.
        NENDO => ("sable", "terre"),
        _ if shared::dyes::powder_color(b).is_some() => ("sable", "terre"),
        _ if shared::flowers::any(b) => ("herbe", "terre"),
        // Les essences de bois : le feuillage et la pousse bruissent, le tronc et les planches sonnent le bois.
        _ if shared::woods::is_leaves(b) || shared::woods::is_sapling(b) => ("herbe", "terre"),
        _ if shared::woods::of(b).is_some() => ("bois", "bois"),
        // Yomi : la mousse, la terre des ames, les champignons, les racines, les pousses et les lianes, la terre et
        // l'herbe ; les blocs de reishi et le chōchin-take, un bois tendre.
        _ if shared::yomi::is_nylium(b) || shared::yomi::is_floor_plant(b) || shared::yomi::is_vine(b) => ("herbe", "terre"),
        shared::yomi::TAMA_TSUCHI => ("sable", "terre"),
        shared::yomi::KOBU | shared::yomi::KOBU_ASAGI | shared::yomi::CHOCHIN => ("herbe", "bois"),
        // Les blocs des autres pays, d'apres leur sorte et l'outil qui les casse.
        shared::apport::BALLE_COTON => ("sable", "tissu"),
        shared::apport::BOTTE_BLE => ("herbe", "terre"),
        shared::apport::RONDINS => ("bois", "bois"),
        _ if shared::ishi::of(b).is_some_and(|(f, _)| f == shared::ishi::TOLE_ONDULEE) => ("pierre", "metal"),
        _ if shared::ishi::of(b).is_some_and(|(f, _)| f == shared::ishi::BARDEAUX || (shared::ishi::CLIN..shared::ishi::CLIN + 16).contains(&f)) => ("bois", "bois"),
        _ if shared::apport::genre(b).is_some() => {
            use shared::apport::Genre as G;
            match (shared::apport::genre(b), shared::apport::neuf(b).map_or(0, |n| n.outil)) {
                _ if matches!(b, shared::apport::VITRAIL_ROSE | shared::apport::VITRAIL_BLEU | shared::apport::VITRAIL_DORE) => ("pierre", "verre"),
                (Some(G::Meuble | G::Cloture), shared::props::T_HACHE) => ("bois", "bois"),
                (Some(G::Meuble | G::Machine | G::Vitre | G::Cloture), _) => ("pierre", "metal"),
                (Some(G::Sable), _) => ("sable", "terre"),
                (Some(G::Terre), _) | (Some(G::Plante | G::Haute | G::Seche | G::Pendante | G::Culture | G::Cactus | G::Baies | G::Fruit | G::Lacustre | G::Grimpante), _) => ("herbe", "terre"),
                (Some(G::Cube), shared::props::T_HACHE) => ("bois", "bois"),
                (Some(G::Cube), shared::props::T_PELLE) => ("sable", "terre"),
                (Some(G::Lit), _) => ("bois", "tissu"),
                (Some(G::Cloche), _) => ("pierre", "metal"),
                (Some(G::Poste), shared::props::T_HACHE) => ("bois", "bois"),
                _ => ("pierre", "pierre"),
            }
        }
        // L'akagane ouvrage sonne le metal.
        _ if shared::copper::of(b).is_some() => ("pierre", "metal"),
        _ => ("pierre", "pierre"),
    }
}

/// Bloc qui fait du bruit en continu : 0 = feu, 1 = eau, 2 = lave.
pub fn emitter(b: B, m: u8) -> Option<usize> {
    match b {
        TORCH | COPPER_TORCH | shared::tamashii::TORCH | EMBER | ONIBI => Some(0),
        IRORI | shared::tamashii::IRORI if m & 1 == 1 => Some(0),
        FURNACE | SMOKER | TATARA if m & 1 == 1 => Some(0),
        WATER => Some(1),
        LAVA => Some(2),
        _ => None,
    }
}

/// Les bruits que font les blocs d'eux-memes, ecoutes deux fois par seconde autour de soi (l'animateTick de
/// Minecraft) : le kamado, la tatara et l'irori allumes, le shichirin, la lave a l'air libre, les gouttes au bout des
/// shonyu, les su-bako pleins, le toro de rappel charge, le coeur de kodama, l'autel des epreuves et le coffre
/// scelle, le rouleau d'ittan-momen, le haut des colonnes de bulles. `pres(dy)` : le bloc `dy` crans plus haut.
pub fn anime(b: B, m: u8, at: Vec3, pres: &dyn Fn(i32) -> (B, u8)) {
    thread_local! {
        static GRAIN: std::cell::Cell<u32> = const { std::cell::Cell::new(0x9e37_79b9) };
    }
    let hasard = || {
        GRAIN.with(|g| {
            let mut x = g.get();
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            g.set(x);
            (x >> 8) as f32 / (1u32 << 24) as f32
        })
    };
    // (evenement, chance a chaque ecoute, volume)
    let (id, chance, vol): (&str, f32, f32) = match b {
        FURNACE if m & shared::ro::LIT != 0 => ("block.furnace.fire_crackle", 0.06, 0.6),
        _ if shared::apport::machine_de(b) && !shared::usa::machines::sans_feu(b) && m & shared::ro::LIT != 0 => ("block.smoker.smoke", 0.06, 0.6),
        TATARA if m & shared::ro::LIT != 0 => ("block.blastfurnace.fire_crackle", 0.06, 0.6),
        SMOKER if m & shared::ro::LIT != 0 => ("block.smoker.smoke", 0.06, 0.6),
        IRORI | shared::tamashii::IRORI if m & 1 != 0 => ("block.campfire.crackle", 0.12, 0.7),
        LAVA if pres(1).0 == AIR => ("block.lava.pop", 0.01, 0.6),
        BEEHIVE | BEE_NEST if (m >> 2) & 7 >= 5 => ("block.beehive.drip", 0.03, 0.4),
        BEEHIVE | BEE_NEST if (m >> 2) & 7 > 0 => ("block.beehive.work", 0.02, 0.4),
        shared::tamashii::ANCHOR if m & 7 > 0 => ("block.respawn_anchor.ambient", 0.03, 0.6),
        KODAMA => ("block.creaking_heart.idle", 0.02, 0.6),
        shared::shiren::SHIREN => ("block.trial_spawner.ambient", 0.03, 0.5),
        shared::shiren::HOKO => ("block.vault.ambient", 0.02, 0.5),
        shared::momen::HOSHI_MOMEN => (if pres(1).0 == WATER || pres(-1).0 == WATER { "block.dried_ghast.ambient_water" } else { "block.dried_ghast.ambient" }, 0.02, 0.5),
        // Le haut d'une colonne de bulles eclate.
        WATER if matches!(m, shared::awa::UP | shared::awa::DOWN) && pres(1).0 != WATER => ("block.bubble_column.bubble_pop", 0.05, 0.4),
        // Une goutte au bout d'une pointe de shonyu pendante, d'eau ou de lave selon ce qui est au-dessus du shonyu.
        _ if shared::shonyu::is_tip((b, m), true) && m & shared::shonyu::DOWN != 0 => {
            let dessus = (1..12).map(|dy| pres(dy).0).find(|x| !shared::shonyu::is_spike(*x) && *x != shared::shonyu::SHONYU);
            match dessus {
                Some(WATER) => ("block.pointed_dripstone.drip_water", 0.04, 0.4),
                Some(LAVA) => ("block.pointed_dripstone.drip_lava", 0.04, 0.4),
                _ => return,
            }
        }
        _ => return,
    };
    if hasard() < chance {
        if let Some(n) = mc(id) {
            audio::play_tuned(n, Some(at), vol, 0.9 + hasard() * 0.2, 16.0);
        }
    }
}

/// Voix d'une creature, et la hauteur a laquelle elle la pousse.
pub fn voice(kind: shared::mobs::Espece, baby: bool) -> Option<(&'static str, f32)> {
    let (name, pitch) = match kind {
        mk::COW => ("cerf", 0.9),
        mk::PIG => ("sanglier", 1.0),
        mk::SHEEP => ("tanuki", 1.1),
        mk::CHICKEN => ("grue", 1.25),
        mk::ZOMBIE => ("oni", 0.8),
        mk::SKELETON => ("squelette", 1.0),
        mk::SPIDER => ("araignee", 1.0),
        mk::BOMBYX => ("lanterne", 1.0),
        mk::SHADE => ("yurei", 0.9),
        mk::BRAISIER => ("wanyudo", 0.85),
        mk::WYRM => ("ryujin", 0.7),
        mk::VILLAGER => ("villageois", 1.0),
        mk::BEE => ("abeille", 1.0),
        // Pas de voix a eux encore : celle du tanuki, plus grave pour l'okami, aigue pour le neko.
        mk::OKAMI => ("tanuki", 0.75),
        mk::NEKO => ("tanuki", 1.6),
        // L'uma, la roba et le raba : la voix du cerf, plus grave pour l'ane et le mulet.
        mk::UMA => ("cerf", 0.8),
        mk::ROBA => ("cerf", 0.62),
        mk::RABA => ("cerf", 0.7),
        mk::KAMOSHIKA => ("cerf", 1.15),
        mk::RAKUDA => ("cerf", 0.5),
        mk::MIIRA_RAKUDA => ("oni", 0.45),
        mk::SHACHIHOKO => ("plouf", 0.7),
        mk::O_SHACHIHOKO => ("plouf", 0.45),
        mk::IO_MOCHI => ("coup_tissu", 0.7),
        // Le hone-uma claque des os ; le kusare-uma rale comme l'oni.
        mk::HONE_UMA => ("squelette", 0.7),
        mk::KUSARE_UMA => ("oni", 0.6),
        // Le karakuri tinte : de l'akagane qui cliquette.
        mk::KARAKURI => ("coup_metal", 1.7),
        // Le Nio gronde comme du fer qu'on frappe, grave.
        mk::NIO => ("coup_metal", 0.5),
        // Le yuki-daruma crisse comme la neige.
        mk::YUKI_DARUMA => ("pas_neige", 1.1),
        // Le gyoshonin : la voix du villageois, un peu plus grave.
        mk::GYOSHONIN => ("villageois", 0.85),
        // Le nobushi grogne, plus grave encore.
        mk::NOBUSHI => ("villageois", 0.62),
        // Le sanzoku grogne plus bas encore ; l'onmyoji marmonne, aigu ; le shikigami froisse son papier.
        mk::SANZOKU => ("villageois", 0.55),
        mk::ONMYOJI => ("villageois", 0.75),
        mk::SHIKIGAMI => ("coup_tissu", 1.8),
        // L'ushi-oni mugit, profond.
        mk::USHI_ONI => ("cerf", 0.45),
        // Le gaki grogne, rauque et affame.
        mk::GAKI => ("sanglier", 0.6),
        // L'okubi gemit, une plainte grave.
        mk::OKUBI => ("yurei", 0.5),
        // Le yogan-nuppeppo : un bouillonnement sourd.
        mk::YOGAN_NUPPE => ("plouf", 0.8),
        // Le gashadokuro : la voix du samourai squelette, bien plus grave.
        mk::GASHADOKURO => ("squelette", 0.6),
        // Les sangliers de Yomi : un grognement enorme ; le tatari-gami, plus rauque.
        mk::YAMA_INOSHISHI => ("sanglier", 0.5),
        mk::TATARIGAMI => ("sanglier", 0.4),
        // Le peuple sanglier : un grognement plus vif ; le musha, plus grave.
        mk::INOSHISHI_BITO => ("sanglier", 1.05),
        mk::INOSHISHI_MUSHA => ("sanglier", 0.75),
        // Le yōgan-gani : un cliquetis de pinces, un gargouillis de lave.
        mk::YOGAN_GANI => ("clic", 0.8),
        // Les calmars : un remous, plus clair pour la hotaru-ika.
        mk::IKA => ("plouf", 1.5),
        mk::HOTARU_IKA => ("plouf", 1.8),
        // Les poissons : un petit remous, tres clair.
        mk::SABA | mk::SAKE | mk::FUGU | mk::NETTAIGYO => ("plouf", 2.2),
        // L'usagi : un petit cri, tres aigu.
        mk::USAGI => ("tanuki", 2.1),
        // Le yagi : un belement, la voix du cerf plus aigue.
        mk::YAGI => ("cerf", 1.45),
        // L'umigame : un souffle grave, comme un remous.
        mk::UMIGAME => ("plouf", 0.7),
        // Le panda : un grognement doux, la voix du tanuki plus grave.
        mk::PANDA => ("tanuki", 0.7),
        // Le higuma : un grognement profond, la voix du sanglier tres grave.
        mk::HIGUMA => ("sanglier", 0.55),
        // Le gama : un coassement, la voix de la grue tres grave.
        mk::GAMA => ("grue", 0.5),
        // La komori : un petit cri suraigu.
        mk::KOMORI => ("grue", 2.6),
        // Le koke-shika : la voix du cerf.
        mk::KOKE_SHIKA => ("cerf", 0.95),
        // Le baku : un grognement de trompe, la voix du sanglier grave et douce.
        mk::BAKU => ("sanglier", 0.6),
        // Le senzankō : un petit grognement aigu.
        mk::SENZANKO => ("sanglier", 1.7),
        // Le kitsune : un jappement, la voix du tanuki aigue.
        mk::KITSUNE => ("tanuki", 1.25),
        // Le mejiro : un gazouillis, la voix de la grue tres aigue.
        mk::MEJIRO => ("grue", 2.2),
        // Le yamaneko : un miaulement, la voix du neko un peu plus grave.
        mk::YAMANEKO => ("tanuki", 1.45),
        mk::IRUKA => ("grue", 1.7),
        mk::OSANSHOUO => ("grue", 2.8),
        mk::OMUGAI => ("coup_bois", 1.6),
        // Le nautile mort-vivant : le meme claquement, plus sourd.
        mk::KUSARE_OMUGAI | mk::SANGO_OMUGAI => ("coup_bois", 1.1),
        // Le kesaran-pasaran : un tintement, la voix de la grue tres aigue.
        mk::KESARAN => ("grue", 3.2),
        // L'ittan-momen : un roucoulement doux et flute, la voix du yurei tres aigue.
        mk::ITTAN_MOMEN => ("yurei", 1.9),
        // Le suna-oni : la voix de l'oni, plus sourde et plus seche.
        mk::SUNA_ONI => ("oni", 0.65),
        // Le funayurei : un gargouillis, la voix de l'oni noyee.
        mk::FUNAYUREI => ("plouf", 0.7),
        // Les samourais des neiges, des marais, des dunes : la voix du samourai squelette, plus grave ou plus seche.
        mk::YUKI_BUSHI => ("squelette", 0.85),
        mk::DORO_BUSHI => ("squelette", 0.75),
        mk::KARE_BUSHI => ("squelette", 1.15),
        // La jorogumo : la voix de la tsuchigumo, plus aigue.
        mk::JOROGUMO => ("araignee", 1.5),
        // Le nuppeppo : un gargouillis mou.
        mk::NUPPEPPO => ("plouf", 1.3),
        // Le yamauba : un ricanement, la voix du villageois tres grave.
        mk::YAMAUBA => ("villageois", 0.6),
        // L'ishi-mushi : un crissement, la voix de la tsuchigumo tres aigue.
        mk::ISHI_MUSHI => ("araignee", 2.2),
        mk::TAMA_MUSHI => ("araignee", 2.6),
        mk::SAZAE_ONI => ("coffre_ferme", 1.2),
        // Orochi : un grondement profond, la voix du Ryujin tres grave.
        mk::OROCHI => ("ryujin", 0.45),
        mk::KURAONI => ("ryujin", 0.35),
        // Le makura-gaeshi : un cri d'oiseau de nuit, grave.
        mk::MAKURA => ("grue", 0.7),
        // Le tsukimono : la voix du villageois, rauque et grave.
        mk::TSUKIMONO => ("villageois", 0.6),
        // Le kodama : un craquement de bois sec.
        mk::KODAMA_MOB => ("grincement", 0.6),
        // Le kamaitachi : un sifflement de lame.
        mk::KAMAITACHI => ("lame", 1.5),
        _ => return None,
    };
    Some((name, if baby { pitch * 1.45 } else { pitch }))
}

/// Le son d'un geste d'une bete d'Amerique, quand il est genere (`docs/sons-usa.md`) ; sinon, le plus proche du jeu.
fn geste_usa(pitch: u8) -> Option<&'static str> {
    use shared::proto::sound as kind;
    let nom = match pitch {
        kind::BETE_GRONDE => "usa_grondement",
        kind::BETE_SONNETTE => "usa_sonnette",
        kind::BETE_SIFFLE => "usa_sifflement",
        kind::BETE_JET => "usa_jet",
        kind::BETE_COQUILLAGE => "usa_coquillage",
        kind::BETE_SOUFFLE => "usa_souffle",
        kind::BETE_RONGE => "usa_ronge",
        kind::BETE_PLEURE => "usa_pleure",
        kind::BETE_CRI => "usa_cri_lointain",
        kind::BETE_GALOP => "usa_galop",
        kind::BETE_VAPEUR => "usa_vapeur",
        kind::BETE_MARTEAU => "usa_marteau",
        kind::BETE_GEANTE => "usa_geante",
        kind::BETE_AUTOMATE => "usa_automate",
        kind::BETE_MIAULE => "usa_miaule",
        kind::BETE_BEC => "usa_bec",
        kind::BETE_FEND => "usa_fend",
        _ => return None,
    };
    Some(nom).filter(|n| audio::has(n))
}

/// La voix a elle d'une bete de pays, si elle est generee : `<pays>_<mot>_<cri, blesse, mort>`, comme
/// `usa_bison_cri` ou `suisse_vouivre_mort` (voir `docs/sons-usa.md` et `docs/sons-suisse.md`).
fn voix_du_pays(e: shared::mobs::Espece, quoi: &str) -> Option<String> {
    let (mot, pays) = (shared::betes::fiche(e)?.mot, shared::betes::nation(e)?.mot);
    Some(format!("{pays}_{mot}_{quoi}")).filter(|n| audio::has(n))
}

/// La cloche au cou d'une bete des alpages : grave pour une vache, claire pour une chevre ou un mouton.
fn cloche(e: shared::mobs::Espece, at: Vec3) {
    use shared::suisse::betes::*;
    let (nom, ton) = match e {
        VACHE_BRUNE | VACHE_TACHETEE | VACHE_D_HERENS => ("suisse_cloche_grave", 0.55),
        CHEVRE_COL_NOIR | NEZ_NOIR => ("suisse_cloche_aigue", 1.1),
        _ => return,
    };
    let (nom, ton) = if audio::has(nom) { (nom, 1.0) } else if let Some(n) = mc("block.note_block.cow_bell") { (n, ton) } else { return };
    audio::play_tuned(nom, Some(at), 0.5, ton, 40.0);
}

/// La voix et les pas d'une espece : ceux de quelle creature du jeu, et a quelle hauteur (0 : elle se tait).
fn comme(e: shared::mobs::Espece) -> (shared::mobs::Espece, f32) {
    // Une vraie espece : le chant de l'oiseau le plus proche, plus grave s'il est grand ; les insectes et les poissons se
    // taisent.
    if let Some(s) = shared::planete::especes::de(e) {
        use shared::planete::especes::Forme;
        let k = s.famille.taille;
        return match s.famille.forme {
            Forme::Comme(x) => {
                let (b, h) = comme(x);
                (b, h / k.clamp(0.6, 1.6))
            }
            Forme::Oiseau { .. } => (mk::MEJIRO, (1.1 / k).clamp(0.45, 1.6)),
            Forme::Petit { .. } => (mk::USAGI, (1.1 / k).clamp(0.6, 1.6)),
            Forme::ChauveSouris => (mk::KOMORI, 1.1),
            Forme::Grenouille => (mk::GAMA, 1.0 / k),
            Forme::Mouche => (mk::BEE, 1.1),
            _ => (mk::USAGI, 0.0),
        };
    }
    use shared::planete::faune as mo;
    use shared::suisse::{betes as sb, faune as sf};
    use shared::usa::betes::*;
    match e {
        ANTILOPE => (mk::YAGI, 1.2),
        MOUFLON => (mk::YAGI, 0.8),
        CERF_DE_VIRGINIE => (mk::COW, 1.0),
        WAPITI => (mk::COW, 1.35),
        ORIGNAL => (mk::COW, 0.6),
        OURS_NOIR => (mk::HIGUMA, 1.15),
        GRIZZLY => (mk::HIGUMA, 0.85),
        COYOTE => (mk::OKAMI, 1.35),
        PUMA => (mk::YAMANEKO, 0.6),
        RATON => (mk::KITSUNE, 1.3),
        CHIEN_DE_PRAIRIE => (mk::USAGI, 1.2),
        DINDON_SAUVAGE => (mk::CHICKEN, 0.75),
        GEOCOUCOU => (mk::CHICKEN, 1.4),
        ALLIGATOR => (mk::HIGUMA, 0.6),
        OTARIE => (mk::IRUKA, 0.6),
        LAMANTIN => (mk::IRUKA, 0.5),
        BALEINE => (mk::IRUKA, 0.3),
        LOUTRE => (mk::KITSUNE, 1.6),
        PYGARGUE => (mk::MEJIRO, 0.6),
        OPOSSUM | MOUFETTE | TATOU => (mk::USAGI, 0.0),
        // Les creatures de legende : le son le plus proche, en attendant les leurs (voir `docs/sons-usa.md`).
        JACKALOPE => (mk::USAGI, 1.1),
        SQUONK => (mk::PIG, 1.5),
        SPLINTERCAT => (mk::YAMANEKO, 0.75),
        CHAT_CACTUS => (mk::YAMANEKO, 1.2),
        WAMPUS => (mk::YAMANEKO, 0.5),
        HUGAG => (mk::COW, 0.5),
        HIDEBEHIND => (mk::OKAMI, 0.5),
        CAVALIER => (mk::UMA, 0.7),
        DIABLE_JERSEY => (mk::YAGI, 0.6),
        SNALLYGASTER => (mk::MEJIRO, 0.4),
        // Celles de la Suisse, de meme (voir `docs/sons-suisse.md`).
        sb::VOUIVRE => (mk::KOMORI, 0.45),
        sb::BASILIC => (mk::CHICKEN, 0.55),
        sb::DAHU => (mk::KAMOSHIKA, 1.1),
        sb::ROLLIBOCK => (mk::YAGI, 0.35),
        sb::DRAGON_DU_PILATE => (mk::HIGUMA, 0.45),
        sb::AUTOMATE_HORLOGER => (mk::NIO, 0.9),
        sb::CREATURE_DU_GLACIER => (mk::HIGUMA, 0.6),
        sb::DIABLE_DU_PONT | sb::NAIN | sb::SERVAN | sb::PROCESSION | sb::SERVANTE => (mk::USAGI, 0.0),
        // Sa faune : sans ces lignes, l'ours et l'ecureuil meugleraient.
        sf::MARMOTTE => (mk::MEJIRO, 1.5),
        sf::HERMINE | sf::ECUREUIL => (mk::USAGI, 1.3),
        sf::AIGLE_ROYAL => (mk::MEJIRO, 0.6),
        sf::GYPAETE => (mk::MEJIRO, 0.5),
        sf::CERF_ELAPHE => (mk::COW, 1.1),
        sf::CHEVREUIL => (mk::KITSUNE, 0.8),
        sf::LYNX => (mk::YAMANEKO, 0.8),
        sf::OURS_BRUN => (mk::HIGUMA, 0.95),
        sf::BLAIREAU => (mk::PIG, 1.3),
        sf::GRAND_TETRAS => (mk::CHICKEN, 0.7),
        sf::CASSENOIX => (mk::CHICKEN, 1.3),
        sf::SANGLIER => (mk::PIG, 0.75),
        sf::CYGNE => (mk::CHICKEN, 0.6),
        sf::GREBE => (mk::CHICKEN, 0.85),
        sf::CIGOGNE => (mk::CHICKEN, 0.8),
        sf::SALAMANDRE | sf::APOLLON | sf::ECREVISSE | sf::VIPERE => (mk::USAGI, 0.0),
        BIGFOOT => (mk::HIGUMA, 0.75),
        AUTOMATE | MARTEAU_VAPEUR => (mk::NIO, 0.7),
        HOMME_PAPILLON => (mk::USAGI, 0.0),
        BALEINE_BLANCHE => (mk::IRUKA, 0.25),
        PIRATE => (mk::FUNAYUREI, 1.0),
        CROTALE | TORTUE_DU_DESERT | TORTUE_HAPPEUSE | CASTOR | HOMARD | CRABE_BLEU | CONDOR | LUCIOLE | MONARQUE | COLIBRI => (mk::USAGI, 0.0),
        // Celles du reste du monde (lot J1 du plan de la Terre).
        mo::LION => (mk::YAMANEKO, 0.42),
        mo::TIGRE => (mk::YAMANEKO, 0.45),
        mo::JAGUAR => (mk::YAMANEKO, 0.55),
        mo::ELEPHANT => (mk::COW, 0.4),
        mo::RHINOCEROS => (mk::PIG, 0.5),
        mo::HIPPOPOTAME => (mk::PIG, 0.42),
        mo::GORILLE => (mk::HIGUMA, 0.9),
        mo::OURS_BLANC => (mk::HIGUMA, 0.8),
        mo::ZEBRE => (mk::ROBA, 1.2),
        mo::GNOU | mo::YACK => (mk::COW, 0.75),
        mo::GAZELLE | mo::BOUQUETIN => (mk::YAGI, 1.15),
        mo::CERF_ELAPHE => (mk::COW, 0.85),
        mo::RENNE => (mk::COW, 1.15),
        mo::CHAMEAU => (mk::RAKUDA, 0.95),
        mo::VIGOGNE => (mk::KAMOSHIKA, 1.3),
        mo::CAPYBARA => (mk::USAGI, 0.9),
        mo::TAPIR => (mk::PIG, 1.4),
        mo::AUTRUCHE | mo::EMEU => (mk::CHICKEN, 0.5),
        mo::NANDOU => (mk::CHICKEN, 0.6),
        mo::KIWI => (mk::CHICKEN, 1.5),
        mo::MANCHOT => (mk::CHICKEN, 0.7),
        mo::ARA => (mk::MEJIRO, 0.8),
        mo::PHOQUE => (mk::IRUKA, 0.7),
        mo::CROCODILE => (mk::HIGUMA, 0.55),
        mo::KOALA => (mk::PIG, 0.8),
        mo::GIRAFE | mo::KANGOUROU => (mk::USAGI, 0.0),
        mo::GUEPARD => (mk::YAMANEKO, 1.1),
        mo::LEOPARD | mo::PANTHERE_DES_NEIGES => (mk::YAMANEKO, 0.6),
        mo::FOSSA => (mk::YAMANEKO, 1.4),
        mo::HYENE => (mk::OKAMI, 1.5),
        mo::LYCAON => (mk::OKAMI, 1.3),
        mo::LOUP_A_CRINIERE => (mk::OKAMI, 0.8),
        mo::FENNEC | mo::RENARD_POLAIRE => (mk::KITSUNE, 1.25),
        mo::BUFFLE | mo::BISON_D_EUROPE | mo::BOEUF_MUSQUE => (mk::COW, 0.6),
        mo::PHACOCHERE => (mk::PIG, 0.9),
        mo::SPRINGBOK | mo::SAIGA | mo::ORYX | mo::ORYX_D_ARABIE | mo::ADDAX => (mk::YAGI, 1.0),
        mo::NILGAUT | mo::AXIS => (mk::COW, 1.2),
        mo::GUANACO => (mk::KAMOSHIKA, 1.1),
        mo::CHEVAL_DE_PRZEWALSKI => (mk::UMA, 1.0),
        mo::ONAGRE => (mk::ROBA, 1.05),
        mo::BABOUIN | mo::GELADA | mo::MANDRILL | mo::CHIMPANZE | mo::ORANG_OUTAN | mo::SINGE_HURLEUR => (mk::OKAMI, 0.7),
        mo::MACAQUE | mo::ENTELLE | mo::GIBBON | mo::RHINOPITHEQUE | mo::MAKI | mo::SIFAKA => (mk::KITSUNE, 1.5),
        mo::ELEPHANT_D_ASIE => (mk::COW, 0.42),
        mo::RHINOCEROS_INDIEN => (mk::PIG, 0.5),
        mo::OURS_LIPPU | mo::OURS_A_LUNETTES => (mk::HIGUMA, 1.1),
        mo::GLOUTON | mo::DIABLE_DE_TASMANIE => (mk::HIGUMA, 1.5),
        mo::WOMBAT | mo::TAMANOIR => (mk::PIG, 0.8),
        mo::DRAGON_DE_KOMODO | mo::GAVIAL => (mk::HIGUMA, 0.55),
        mo::FLAMANT | mo::PAON | mo::SERPENTAIRE | mo::CASOAR => (mk::CHICKEN, 0.6),
        mo::MANCHOT_DU_CAP | mo::MANCHOT_DE_MAGELLAN | mo::MANCHOT_ADELIE | mo::MACAREUX => (mk::CHICKEN, 0.85),
        mo::KOOKABURRA | mo::TOUCAN | mo::CACATOES | mo::PARADISIER | mo::KEA | mo::CALAO => (mk::MEJIRO, 0.75),
        mo::GOELAND | mo::ALBATROS => (mk::MEJIRO, 0.65),
        mo::CORBEAU | mo::HARFANG => (mk::MEJIRO, 0.5),
        mo::MORSE | mo::ELEPHANT_DE_MER | mo::PHOQUE_DU_BAIKAL => (mk::IRUKA, 0.5),
        mo::ORQUE | mo::BOTO | mo::NARVAL => (mk::IRUKA, 0.8),
        mo::BALEINE_BLEUE | mo::CACHALOT => (mk::IRUKA, 0.25),
        // Les autres du monde se taisent.
        e if (mo::DEBUT..mo::DEBUT + 0x1000).contains(&e) => (mk::USAGI, 0.0),
        e => (mk::base(e), 1.0),
    }
}

/// Une creature donne de la voix. `stress` : 0 au repos, 1 blessee, 2 mourante.
/// Le son ElevenLabs d'une creature : 0 son cri, 1 sa blessure, 2 sa mort ; celui des petits s'ils en ont un.
fn cri(kind: shared::mobs::Espece, baby: bool, stress: u8, wet: bool) -> Option<(&'static str, f32)> {
    let i = stress.min(2) as usize;
    // Dans l'eau, ceux qui ont une voix noyee (le funayurei, le hone-uma).
    if wet {
        if let Some(n) = bete(kind, baby, ["ambient_water", "hurt_water", "death_water"][i]) {
            return Some((n, 1.0));
        }
    }
    let trouve = |t: &[(shared::mobs::Espece, [&'static str; 4])]| t.iter().find(|(k, _)| *k == kind).map(|(_, s)| s[i]).filter(|n| !n.is_empty() && audio::has(n));
    if baby {
        if let Some(n) = trouve(sonotheque::PETITS) {
            return Some((n, 1.0));
        }
    }
    trouve(sonotheque::MOBS).map(|n| (n, if baby { 1.35 } else { 1.0 }))
}

pub fn speak(kind: shared::mobs::Espece, baby: bool, at: Vec3, stress: u8) {
    speak_in(kind, baby, at, stress, false);
}

/// Les pas d'une creature : un par demi-balancement de sa marche (`walk`), dans l'eau sa nage, a moins de 16 blocs.
pub fn pas_bete(kind: shared::mobs::Espece, baby: bool, at: Vec3, ear: Vec3, wet: bool) {
    let (kind, _) = comme(kind);
    if at.distance_squared(ear) > 16.0 * 16.0 {
        return;
    }
    let mouille = || ["swim", "step_water", "gallop_water"].iter().find_map(|e| bete(kind, baby, e));
    let nom = if wet { mouille() } else { None }.or_else(|| bete(kind, baby, "step"));
    if let Some(nom) = nom {
        let cat = if shared::mobs::hostile(kind) { audio::Cat::Hostile } else { audio::Cat::Neutral };
        audio::play_as(nom, at, 0.35, 1.0, 16.0, cat, "Pas".to_string());
    }
}

/// Un son du joueur lui-meme, par son evenement Minecraft (le rebond sur un saru-no-koshikake...).
pub fn evenement(id: &str, volume: f32) {
    if let Some(n) = mc(id) {
        audio::play(n, volume);
    }
}

/// On glisse contre un bloc de mizuame : son frottement, pas plus de trois fois par seconde.
pub fn glisse() {
    thread_local! {
        static DERNIER: std::cell::Cell<Option<std::time::Instant>> = const { std::cell::Cell::new(None) };
    }
    let maintenant = std::time::Instant::now();
    if DERNIER.with(|d| d.get()).is_none_or(|t| maintenant.duration_since(t).as_secs_f32() > 0.33) {
        DERNIER.with(|d| d.set(Some(maintenant)));
        evenement("block.honey_block.slide", 0.6);
    }
}

/// On retombe d'une chute qui fait mal : le bruit du bloc ou l'on atterrit (`vitesse` : celle de la chute).
pub fn atterrit(b: B, vitesse: f32) {
    if let Some(n) = famille(b).map(|f| format!("chute_{f}")).filter(|n| audio::has(n)) {
        audio::play(&n, (0.4 + vitesse.abs() * 0.03).min(1.0));
    }
}

/// Une note du tambour taiko : l'echantillon de son instrument (l'ordre de Minecraft), accorde de -12 a +12 demi-tons.
fn note_taiko(instrument: u8, pitch: u8, at: Vec3) -> bool {
    const INST: [&str; 20] = [
        "harp", "basedrum", "snare", "hat", "bass", "flute", "bell", "guitar", "chime", "xylophone", "iron_xylophone", "cow_bell", "didgeridoo", "bit", "banjo",
        "pling", "trumpet", "trumpet_exposed", "trumpet_weathered", "trumpet_oxidized",
    ];
    let Some(n) = INST.get(instrument as usize).and_then(|i| mc(&format!("block.note_block.{i}"))) else { return false };
    audio::play_tuned(n, Some(at), 1.0, 2f32.powf((pitch.min(24) as f32 - 12.0) / 12.0), 48.0);
    true
}

/// La tete posee sur le taiko imite sa creature (le son « imitate » de Minecraft), sinon sa voix.
fn imite(kind: shared::mobs::Espece, at: Vec3) {
    match entite(kind, false).and_then(|e| mc(&format!("block.note_block.imitate.{e}"))) {
        Some(n) => audio::play_tuned(n, Some(at), 1.0, 1.0, 48.0),
        None => speak(kind, false, at, 0),
    }
}

/// Comme `speak`, en sachant si la creature est dans l'eau.
pub fn speak_in(espece: shared::mobs::Espece, baby: bool, at: Vec3, stress: u8, wet: bool) {
    // Une bete de pays emprunte la voix d'une bete du jeu, a sa hauteur ; celles qui se taisent se taisent.
    let (mut kind, mut haut) = comme(espece);
    if stress == 0 {
        cloche(espece, at);
    }
    let sienne = voix_du_pays(espece, ["cri", "blesse", "mort"][stress.min(2) as usize]);
    if sienne.is_some() {
        (kind, haut) = (shared::mobs::base(espece), 1.0);
    }
    if haut <= 0.0 {
        return;
    }
    if let Some((name, pitch)) = sienne.as_deref().map(|n| (n, if baby { 1.35 } else { 1.0 })).or_else(|| cri(kind, baby, stress, wet).map(|(n, p)| (n, p * haut))) {
        let (vol, range) = match stress {
            0 => (0.7, 18.0),
            1 => (0.9, 24.0),
            _ => (1.0, 28.0),
        };
        let range = if kind == mk::WYRM { 90.0 } else { range };
        let cat = if shared::mobs::hostile(kind) { audio::Cat::Hostile } else { audio::Cat::Neutral };
        let mut who = shared::mobs::label(espece);
        if let Some(c) = who.get(..1) {
            who = c.to_uppercase() + &who[1..];
        }
        let sub = format!("{who} {}", match stress {
            0 if cat == audio::Cat::Hostile => "grogne",
            0 => "crie",
            1 => "est blessé",
            _ => "meurt",
        });
        audio::play_as(name, at, vol, pitch, range, cat, sub);
        return;
    }
    if let Some((name, pitch)) = voice(kind, baby).map(|(n, p)| (n, p * haut)) {
        let (vol, bend, range) = match stress {
            0 => (0.55, 1.0, 18.0),
            1 => (0.9, 1.18, 24.0),
            _ => (1.0, 0.72, 28.0),
        };
        // Le dragon s'entend de tres loin.
        let range = if kind == mk::WYRM { 90.0 } else { range };
        let cat = if shared::mobs::hostile(kind) { audio::Cat::Hostile } else { audio::Cat::Neutral };
        let mut who = shared::mobs::label(espece);
        if let Some(c) = who.get(..1) {
            who = c.to_uppercase() + &who[1..];
        }
        let sub = format!("{who} {}", if cat == audio::Cat::Hostile { "grogne" } else { "crie" });
        audio::play_as(name, at, vol, pitch * bend, range, cat, sub);
    }
}

/// Un bloc vient de changer en `at` (centre du bloc) : bruit de casse ou de pose.
pub fn block_changed(old: B, new: B, at: Vec3) {
    let quiet = |b: B| matches!(b, AIR | WATER | LAVA | PISTON_HEAD | WIRE | TRIPWIRE);
    if !quiet(old) && quiet(new) {
        audio::play_at(&casse(old), at, 0.9);
    } else if quiet(old) && !quiet(new) {
        let m = material(new).1;
        if audio::has(&format!("pose_{m}")) {
            audio::play_at(&format!("pose_{m}"), at, 0.85);
        } else if m == "pierre" || m == "bois" {
            audio::play_at("pose", at, 0.8);
        } else {
            audio::play_tuned(&format!("coup_{m}"), Some(at), 0.8, 0.8, audio::RANGE);
        }
    }
}

/// Le bruit du karakuri pour chaque `pitch` de `sound::KARAKURI` : (son, volume, hauteur).
pub fn karakuri_sound(pitch: u8) -> (&'static str, f32, f32) {
    match pitch {
        0 => ("coup_metal", 0.9, 1.2),
        1 => ("clic", 0.7, 1.4),
        2 => ("clic", 0.6, 0.7),
        3 => ("clic", 0.7, 1.2),
        4 => ("clic", 0.6, 0.6),
        5 => ("clic", 0.4, 1.8),
        6 => ("coup_metal", 0.9, 0.6),
        _ => ("coup_metal", 0.5, 1.3),
    }
}

/// Son demande par le serveur.
/// Les sons ElevenLabs d'un bruit du serveur, quand ils ont ete generes : (nom, volume, portee), joues ensemble.
/// Chacun est cherche par son evenement Minecraft (`mc`) ou d'apres le bloc la ou il sonne (`meca`, `lieu`) ; un
/// evenement pas encore genere garde l'ancien son.
fn neufs(kind: u8, pitch: u8) -> Vec<(&'static str, f32, f32)> {
    let r = audio::RANGE;
    let (b, _) = ici();
    let shape = shared::blocks::shape(b);
    let o = |open: bool| if open { "open" } else { "close" };
    let un = |n: Option<&'static str>| n.into_iter().collect::<Vec<_>>();
    let m = |id: &str| mc(id);
    // Le premier evenement genere d'une liste.
    let l = |ids: &[&str]| ids.iter().find_map(|i| mc(i));
    let (sons, vol, range): (Vec<&'static str>, f32, f32) = match kind {
        kind::DOOR => {
            let open = pitch & 1 == 1;
            let defaut = match ((pitch >> 1) & 3, pitch & 8 != 0, pitch & 16 != 0) {
                (0, _, true) => "fence_gate",
                (0, true, _) => "wooden_trapdoor",
                (0, ..) => "wooden_door",
                (1, true, _) => "iron_trapdoor",
                (1, ..) => "iron_door",
                (_, true, _) => "copper_trapdoor",
                _ => "copper_door",
            };
            let par_bloc = matches!(shape, shared::blocks::Shape::Door | shared::blocks::Shape::Trapdoor | shared::blocks::Shape::Gate).then(|| meca(b, o(open))).flatten();
            (un(par_bloc.or_else(|| m(&format!("block.{defaut}.{}", o(open))))), 0.8, r)
        }
        // Le levier (le meme bruit sert a la selle d'une monture et a la charge de vent : l'ancien son pour eux).
        kind::LEVER => (un(if b == LEVER { m("block.lever.click") } else { None }), 0.8, r),
        // Un sceau ou un plancher enfonce (0) ou relache (1) ; ailleurs, un lanceur karakuri vide qui claque.
        kind::BUTTON => {
            let evt = if pitch == 1 { "click_off" } else { "click_on" };
            let n = match bloc_mc(b) {
                _ if b == ARTISAN => m("block.crafter.fail"),
                Some("dispenser") | Some("dropper") => m("block.dispenser.fail"),
                Some(id) if id.ends_with("button") || id.ends_with("pressure_plate") => meca(b, evt),
                _ if shared::blocks::is_button(b) => m(&format!("block.wooden_button.{evt}")),
                _ if matches!(b, STONE_PLATE) => m(&format!("block.stone_pressure_plate.{evt}")),
                _ if matches!(b, LIGHT_PLATE | HEAVY_PLATE) => m(&format!("block.metal_pressure_plate.{evt}")),
                _ => None,
            };
            (un(n), 0.8, r)
        }
        kind::PISTON => (un(m(if pitch == 0 { "block.piston.extend" } else { "block.piston.contract" })), 0.9, r),
        // Le lanceur karakuri lance (0) ; l'artisan karakuri fabrique (1).
        kind::DROPPER => (un(if b == ARTISAN { m("block.crafter.craft") } else { m("block.dispenser.dispense") }), 0.8, r),
        kind::CHEST_OPEN | kind::CHEST_CLOSE => {
            let e = o(kind == kind::CHEST_OPEN);
            // Le tansu d'akagane selon sa patine (1 a 4) ; sinon le coffre la ou il sonne (taru, jubako, shinbitsu...).
            let n = match pitch {
                0 => meca(b, e).or_else(|| m(&format!("block.chest.{e}"))),
                1 | 2 => m(&format!("block.copper_chest.{e}")),
                3 => m(&format!("block.copper_chest_weathered.{e}")),
                _ => m(&format!("block.copper_chest_oxidized.{e}")),
            };
            (un(n), 0.8, r)
        }
        kind::BULB => (un(m(if pitch == 1 { "block.copper_bulb.turn_on" } else { "block.copper_bulb.turn_off" })), 0.7, r),
        // L'autel d'enchantement (0) ; l'alambic yakuen qui finit d'infuser (1).
        kind::ENCHANT => (un(m(if pitch == 1 { "block.brewing_stand.brew" } else { "block.enchantment_table.use" })), 0.9, r),
        // L'enclume : on s'en sert (0), elle se brise (1, ou plus de bloc), elle tombe (2) ; la meule toishi.
        kind::ANVIL => {
            let n = match (pitch, bloc_mc(b)) {
                (2, _) => m("block.anvil.land"),
                (_, Some("grindstone")) => m("block.grindstone.use"),
                (1, _) => m("block.anvil.destroy"),
                _ if b == shared::blocks::AIR => m("block.anvil.destroy"),
                _ => m("block.anvil.use"),
            };
            (un(n), 0.9, r)
        }
        kind::SMITH => (un(meca(b, "use").or_else(|| m("block.smithing_table.use"))), 0.9, r),
        kind::SAW => (un(m("ui.stonecutter.take_result")), 0.8, r),
        kind::LOOM => (un(m("ui.loom.take_result")), 0.8, r),
        kind::STRIP => (un(m("item.axe.strip")), 0.8, r),
        kind::BOOK => (un(m(if pitch == 0 { "item.book.put" } else { "item.book.page_turn" })), 0.7, r),
        kind::COPPER => (un(m(["item.honeycomb.wax_on", "item.axe.wax_off", "item.axe.scrape"][pitch.min(2) as usize])), 0.8, r),
        kind::CANDLE => (un(if pitch == 0 { m("block.candle.extinguish") } else { m("item.flintandsteel.use") }), 0.6, r),
        // Le panneau : teinture, encre qui luit ou s'eteint, cire, et le refus du panneau cire (suspendu ou non).
        kind::SIGN => {
            let n = match pitch {
                0 => m("item.dye.use"),
                1 => m("item.glow_ink_sac.use"),
                2 => m("item.ink_sac.use"),
                3 => m("item.honeycomb.wax_on"),
                _ => meca(b, "waxed_interact_fail").or_else(|| m("block.sign.waxed_interact_fail")),
            };
            (un(n), 0.7, r)
        }
        // Le tana (pose, prend, echange, rangee, lie, delie) ; le shodana (un livre range ou repris).
        kind::SHELF => {
            let n = if bloc_mc(b) == Some("chiseled_bookshelf") {
                m(if pitch == 0 { "block.chiseled_bookshelf.insert" } else { "block.chiseled_bookshelf.pickup" })
            } else {
                m(["block.shelf.place_item", "block.shelf.take_item", "block.shelf.single_swap", "block.shelf.multi_swap", "block.shelf.activate", "block.shelf.deactivate"][pitch.min(5) as usize])
            };
            (un(n), 0.6, r)
        }
        kind::KARAKURI => (un(karakuri_neuf(pitch)), 0.8, r),
        kind::EXPLOSION => (un(m("entity.generic.explode")), 1.0, 72.0),
        kind::INK => (un(m(if pitch == 1 { "entity.glow_squid.squirt" } else { "entity.squid.squirt" })), 0.8, r),
        // Un poisson qui fretille, le fugu qui se gonfle ou se degonfle, pris au seau ; le fugu pique (4).
        kind::FISH => (un(match pitch {
            0 => m("entity.puffer_fish.flop"),
            1 => m("entity.puffer_fish.blow_up"),
            2 => m("entity.puffer_fish.blow_out"),
            4 => m("entity.puffer_fish.sting"),
            _ => m("item.bucket.fill_fish"),
        }), 0.6, r),
        kind::HOP => (un(m("entity.rabbit.jump")), 0.4, r),
        kind::YAGI => (un(m(["entity.goat.prepare_ram", "entity.goat.ram_impact", "entity.goat.horn_break", "entity.goat.long_jump", "entity.goat.milk"][pitch.min(4) as usize])), 0.8, r),
        kind::UMIGAME => (un(m(["entity.turtle.lay_egg", "block.turtle_egg.crack", "block.turtle_egg.hatch", "block.turtle_egg.break", "entity.turtle.shamble"][pitch.min(4) as usize])), 0.8, r),
        kind::PANDA => (un(m(["entity.panda.eat", "entity.panda.sneeze", "entity.panda.worried_ambient", "entity.panda.bite"][pitch.min(3) as usize])), 0.8, r),
        // Le gama pond, son frai eclot, l'otamajakushi grandit, sa langue part, il avale, il saute.
        kind::GAMA => (un(match pitch {
            0 => m("entity.frog.lay_spawn"),
            1 => m("block.frogspawn.hatch"),
            2 => m("entity.tadpole.grow_up"),
            4 => m("entity.frog.tongue"),
            5 => m("entity.frog.eat"),
            _ => m("entity.frog.long_jump"),
        }), 0.6, r),
        // Le baku : il renifle, fouille, deterre une graine, se releve content (la fouille finit), mange, pond ; son
        // oeuf se fend, eclot ; il hume l'air (8) et cherche (9).
        kind::BAKU => {
            let v: Vec<&'static str> = match pitch {
                0 => un(m("entity.sniffer.sniffing")),
                1 => un(m("entity.sniffer.digging")),
                2 => un(m("entity.sniffer.drop_seed")),
                3 => m("entity.sniffer.digging_stop").into_iter().chain(m("entity.sniffer.happy")).collect(),
                4 => un(m("entity.sniffer.eat")),
                5 => un(m("block.sniffer_egg.plop")),
                6 => un(m("block.sniffer_egg.crack")),
                7 => un(m("block.sniffer_egg.hatch")),
                8 => un(m("entity.sniffer.scenting")),
                _ => un(m("entity.sniffer.searching")),
            };
            (v, 0.7, r)
        }
        kind::YOROI => (un(m(["item.armor.equip_wolf", "item.armor.unequip_wolf", "item.wolf_armor.repair", "item.wolf_armor.crack", "item.wolf_armor.break"][pitch.min(4) as usize])), 0.7, r),
        // Le hoshi-momen pose (a sec, dans l'eau), qui se regonfle, eclot ; l'ittan-momen : harnais, lunettes, il mange.
        kind::ITTAN => (un(match pitch {
            0 => m("block.dried_ghast.place"),
            1 => m("block.dried_ghast.place_in_water"),
            2 => m("block.dried_ghast.transition"),
            3 => l(&["entity.ghastling.spawn", "block.dried_ghast.transition"]),
            4 => m("entity.happy_ghast.equip"),
            5 => m("entity.happy_ghast.harness_goggles_down"),
            6 => m("entity.happy_ghast.harness_goggles_up"),
            _ => m("entity.happy_ghast.eat"),
        }), 0.7, r),
        // Le gekka bijin : se ferme lentement (0), se ferme (1), s'ouvre lentement (2), s'ouvre (3), murmure (4).
        kind::GEKKA => (un(m(["block.eyeblossom.close_long", "block.eyeblossom.close", "block.eyeblossom.open_long", "block.eyeblossom.open", "block.eyeblossom.idle"][pitch.min(4) as usize])), 0.7, r),
        // La colonne de bulles : on y monte (0), on y est aspire (1), elle bouillonne (2) ou tourbillonne (3).
        kind::AWA => (un(match pitch {
            0 => m("block.bubble_column.upwards_inside"),
            1 => m("block.bubble_column.whirlpool_inside"),
            2 => l(&["block.bubble_column.upwards_ambient", "block.bubble_column.bubble_pop"]),
            3 => l(&["block.bubble_column.whirlpool_ambient", "block.bubble_column.bubble_pop"]),
            _ => m("block.bubble_column.bubble_pop"),
        }), 0.5, r),
        kind::KESARAN => (un(match pitch {
            0 => m("entity.allay.ambient_with_item"),
            1 => m("entity.allay.ambient_without_item"),
            2 => m("entity.allay.item_given"),
            3 => m("entity.allay.item_taken"),
            5 => m("block.amethyst_block.chime"),
            _ => m("entity.allay.item_thrown"),
        }), 0.6, r),
        kind::ONI => (un(m(["entity.zombie.attack_wooden_door", "entity.zombie.break_wooden_door", "entity.zombie.destroy_egg", "entity.husk.converted_to_zombie", "entity.zombie.converted_to_drowned"][pitch.min(4) as usize])), 0.9, r),
        kind::CHOCHIN => (un(if pitch == 0 { m("entity.creeper.primed") } else { m("item.flintandsteel.use") }), 0.8, r),
        kind::KODAMA => (un(match pitch {
            0 => l(&["block.creaking_heart.spawn", "entity.creaking.spawn"]),
            1 => l(&["block.creaking_heart.hurt", "entity.creaking.sway"]),
            _ => m("entity.creaking.death"),
        }), 0.9, r),
        kind::KAMAITACHI => (un(m(["entity.breeze.inhale", "entity.breeze.shoot", "entity.breeze.jump", "entity.breeze.land"][pitch.min(3) as usize])), 0.8, r),
        kind::SHACHI => (un(m(["entity.guardian.attack", "enchant.thorns.hit", "entity.guardian.flop", "entity.elder_guardian.curse"][pitch.min(3) as usize])), 0.8, r),
        kind::FOLK => (un(match pitch {
            0 | 5 => m("entity.villager.no"),
            1 | 6 => m("entity.villager.celebrate"),
            4 => m("entity.villager.trade"),
            7 => m("entity.villager.work_farmer"),
            _ => m("entity.villager.yes"),
        }), 0.8, r),
        kind::BONSHO => (un(m("block.bell.use")), 1.0, r * 2.0),
        // Le gyoshonin boit son remede (0), son lait (1), echange (2), refuse (3), disparait (4).
        kind::GYOSHONIN => (un(m(["entity.wandering_trader.drink_potion", "entity.wandering_trader.drink_milk", "entity.wandering_trader.trade", "entity.wandering_trader.no", "entity.wandering_trader.disappeared"][pitch.min(4) as usize])), 0.8, r),
        kind::DOKYU => (un(m(["item.crossbow.loading_start", "item.crossbow.loading_end", "item.crossbow.shoot"][pitch.min(2) as usize])), 0.8, r),
        kind::ONMYOJI => (un(m(["entity.evoker.prepare_attack", "entity.evoker.prepare_summon", "entity.evoker.cast_spell", "entity.evoker.prepare_wololo"][pitch.min(3) as usize])), 0.8, r),
        kind::SHIKIGAMI => (un(m("entity.vex.death")), 0.8, r),
        kind::KIBA => (un(m("entity.evoker_fangs.attack")), 0.8, r),
        kind::OMAMORI => (un(m("item.totem.use")), 1.0, r),
        kind::RAID => (un(match pitch {
            0 => m("event.raid.horn"),
            1 => l(&["block.bell.resonate", "block.bell.use"]),
            2 => m("entity.pillager.celebrate"),
            _ => m("entity.villager.celebrate"),
        }), 1.0, if pitch == 0 { 64.0 } else { r * 2.0 }),
        kind::USHI_ONI => (un(m(["entity.ravager.roar", "entity.ravager.attack", "entity.ravager.stunned"][pitch.min(2) as usize])), 0.9, r),
        kind::INOSHISHI => (un(m(["entity.hoglin.angry", "entity.hoglin.attack", "entity.hoglin.converted_to_zombified"][pitch.min(2) as usize])), 0.9, r),
        // Le peuple sanglier : admire l'or (0), jette son troc (1, l'ancien son), se fache (2), devient gaki (3),
        // fete (4), jaloux (5), fuit (6) ; le musha se fache (7), devient gaki (8).
        kind::HITO => (un(match pitch {
            0 => m("entity.piglin.admiring_item"),
            1 => None,
            2 => m("entity.piglin.angry"),
            3 => m("entity.piglin.converted_to_zombified"),
            4 => m("entity.piglin.celebrate"),
            5 => m("entity.piglin.jealous"),
            6 => m("entity.piglin.retreat"),
            7 => m("entity.piglin_brute.angry"),
            _ => m("entity.piglin_brute.converted_to_zombified"),
        }), 0.9, r),
        kind::GAKI => (un(if pitch == 0 { m("entity.zombified_piglin.angry") } else { m("entity.zombified_piglin.ambient") }), 0.9, r),
        kind::RYU => (un(m(["entity.ender_dragon.shoot", "entity.ender_dragon.growl", "entity.dragon_fireball.explode", "entity.enderman.teleport"][pitch.min(3) as usize])), 1.0, 96.0),
        kind::SAZAE => (un(m(["entity.shulker.open", "entity.shulker.close", "entity.shulker.shoot", "entity.shulker.teleport", "entity.shulker_bullet.hit"][pitch.min(4) as usize])), 0.8, r),
        kind::OROCHI => (un(m(["entity.wither.ambient", "entity.wither.hurt", "entity.wither.death", "entity.wither.shoot", "entity.wither.spawn", "entity.wither.break_block"][pitch.min(5) as usize])), 1.0, 64.0),
        kind::TORO => (un(m(["block.beacon.activate", "block.beacon.deactivate", "block.beacon.ambient", "block.beacon.power_select"][pitch.min(3) as usize])), 0.8, r),
        kind::KURAONI => (un(m(["entity.warden.emerge", "entity.warden.dig", "entity.warden.roar", "entity.warden.sniff", "entity.warden.sonic_charge", "entity.warden.sonic_boom", "entity.warden.listening", "entity.warden.heartbeat"][pitch.min(7) as usize])), 1.0, r * 2.0),
        kind::HANABI => (un(m(["entity.firework_rocket.launch", "entity.firework_rocket.blast", "entity.firework_rocket.large_blast", "entity.firework_rocket.twinkle", "item.firecharge.use"][pitch.min(4) as usize])), 0.9, r * 4.0),
        kind::GLYCINE => (un(m(if pitch == 0 { "block.chorus_flower.grow" } else { "block.chorus_flower.death" })), 0.7, r),
        kind::HOIBAN => (un(m(["item.lodestone_compass.lock", "item.spyglass.use", "item.spyglass.stop_using"][pitch.min(2) as usize])), 0.7, r),
        kind::EZU => (un(m("ui.cartography_table.take_result")), 0.7, r),
        kind::KANJU => (un(match pitch {
            0 => m("block.conduit.activate"),
            1 => m("block.conduit.deactivate"),
            2 => m("block.conduit.attack.target"),
            _ => l(&["block.conduit.ambient.short", "block.conduit.ambient"]),
        }), 0.7, r),
        kind::SUISHO => (un(m(if pitch == 0 { "block.amethyst_block.chime" } else { "block.amethyst_block.resonate" })), 0.6, r),
        kind::KANKETSU => (un(m(if pitch == 0 { "block.potent_sulfur.geyser_eruption" } else { "block.potent_sulfur.geyser_eruption_active" })), 0.9, r * 1.5),
        kind::HAKE => (un(m(["item.brush.brushing.sand", "item.brush.brushing.gravel", "item.brush.brushing.sand.complete", "item.brush.brushing.gravel.complete", "entity.armadillo.brush"][pitch.min(4) as usize])), 0.6, r),
        kind::HANIWA => (un(match pitch {
            0 => m("block.decorated_pot.insert_fail"),
            65 => m("block.decorated_pot.shatter"),
            _ => m("block.decorated_pot.insert"),
        }), 0.7, r * 0.6),
        kind::YOROI_KAKE => (un(m(["entity.armor_stand.place", "entity.armor_stand.hit", "entity.armor_stand.break", "entity.armor_stand.fall"][pitch.min(3) as usize])), 0.8, r),
        kind::JINGU => (un(match pitch {
            0 => m("block.end_portal_frame.fill"),
            1 => m("block.end_portal.spawn"),
            2 => m("entity.ender_eye.launch"),
            3 => m("entity.ender_eye.death"),
            _ => m("entity.ender_eye.death"),
        }), 1.0, if pitch == 1 { r * 4.0 } else { r }),
        kind::SHIREN => (un(shiren_neuf(pitch)), 0.8, r),
        // Les blocs des ames : l'irori s'allume (0) ou s'eteint (1) ; le toro de rappel se charge (2), lie (3), s'epuise (4).
        kind::TAMASHII => (un(match pitch {
            0 => m("item.flintandsteel.use"),
            1 => m("block.fire.extinguish"),
            2 => m("block.respawn_anchor.charge"),
            3 => m("block.respawn_anchor.set_spawn"),
            _ => m("block.respawn_anchor.deplete"),
        }), 0.8, r),
        kind::KAGAMI => (un(m("block.cake.add_candle")), 0.6, r * 0.6),
        kind::TOKONOMA => (un(m(["entity.item_frame.add_item", "entity.item_frame.rotate_item", "entity.item_frame.remove_item", "entity.item_frame.place", "entity.item_frame.break"][pitch.min(4) as usize])), 0.7, r),
        kind::GOKE => (un(m(["block.sculk.spread", "block.sculk_catalyst.bloom", "block.sculk.charge"][pitch.min(2) as usize])), 0.6, r),
        kind::KAIMEN => (un(m(if pitch == 0 { "block.sponge.absorb" } else { "block.wet_sponge.dries" })), 0.8, r),
        kind::MIMI => (un(m(if pitch == 0 { "block.sculk_sensor.clicking" } else { "block.sculk_sensor.clicking_stop" })), 0.7, r),
        kind::SAKEBI => (un(if pitch < 4 { m("block.sculk_shrieker.shriek") } else { m("entity.warden.nearby_closest") }), if pitch == 0 { 0.9 } else { 0.5 }, r * 2.0),
        kind::GANI => (un(m(["entity.strider.retreat", "entity.strider.ambient", "entity.strider.happy"][pitch.min(2) as usize])), 0.8, r),
        kind::WANYUDO => (un(m(if pitch == 0 { "entity.blaze.burn" } else { "entity.blaze.shoot" })), 0.9, r),
        kind::GASHADOKURO => (un(if pitch == 0 { m("entity.wither_skeleton.ambient") } else { m("entity.wither_skeleton.step") }), 0.8, r),
        kind::OKUBI => (un(m(if pitch == 0 { "entity.ghast.warn" } else { "entity.ghast.shoot" })), 1.0, 48.0),
        kind::SANZOKU => (un(m(if pitch == 0 { "entity.vindicator.ambient" } else { "entity.vindicator.celebrate" })), 0.9, r),
        kind::NOBUSHI => (un(m(if pitch == 0 { "entity.pillager.ambient" } else { "entity.pillager.celebrate" })), 0.9, r),
        kind::YUKI_DARUMA => (un(m(["entity.snow_golem.shoot", "entity.snow_golem.shear", "entity.snow_golem.ambient"][pitch.min(2) as usize])), 0.8, r),
        kind::NIO => (un(m(["entity.iron_golem.attack", "entity.iron_golem.repair", "entity.iron_golem.step"][pitch.min(2) as usize])), 0.9, r),
        kind::IO_MOCHI => (iomochi_neuf(pitch), 0.8, r),
        kind::WIND => (un(m(if pitch == 0 { "entity.wind_charge.wind_burst" } else { "entity.breeze.wind_burst" })), 0.9, r),
        kind::TSUKI => (un(m(["entity.zombie_villager.cure", "entity.zombie_villager.converted", "entity.zombie.infect"][pitch.min(2) as usize])), 0.9, r),
        kind::MAKURA => (un(m(if pitch == 2 { "entity.silverfish.ambient" } else { "entity.silverfish.step" })), 0.7, r),
        kind::YAMAUBA => (un(m(if pitch == 0 { "entity.witch.drink" } else { "entity.witch.throw" })), 0.8, r),
        kind::NUPPE => (un(m(if pitch <= 1 { "entity.slime.jump_small" } else { "entity.slime.jump" })), 0.6, r),
        kind::YOGAN_NUPPE => (un(m(if pitch <= 1 { "entity.magma_cube.jump" } else { "entity.magma_cube.squish" })), 0.6, r),
        kind::IRUKA => (un(m(["entity.dolphin.ambient_water", "entity.dolphin.eat", "entity.dolphin.attack", "entity.dolphin.jump", "entity.dolphin.play", "entity.dolphin.swim"][pitch.min(5) as usize])), 0.7, r),
        kind::OSANSHOUO => (un(m(["entity.axolotl.idle_air", "entity.axolotl.attack", "entity.axolotl.idle_water", "entity.axolotl.splash"][pitch.min(3) as usize])), 0.6, r),
        kind::YAMANEKO => (un(m(["entity.cat.hiss", "entity.ocelot.ambient", "entity.cat.purreow"][pitch.min(2) as usize])), 0.6, r),
        kind::MEJIRO => (un(match pitch {
            p if p >= 16 => entite((p - 16) as shared::mobs::Espece, false).and_then(|e| mc(&format!("entity.parrot.imitate.{e}"))),
            1 => m("entity.parrot.eat"),
            2 | 3 => m("entity.parrot.fly"),
            5 => m("entity.parrot.death"),
            _ => m("entity.parrot.ambient"),
        }), 0.6, r),
        kind::KITSUNE => (un(m(["entity.fox.aggro", "entity.fox.sleep", "entity.fox.bite", "entity.fox.eat", "entity.fox.spit", "entity.fox.sniff", "entity.fox.screech", "entity.fox.teleport"][pitch.min(7) as usize])), 0.7, r),
        kind::SENZANKO => (un(m(["entity.armadillo.roll", "entity.armadillo.unroll_finish", "entity.armadillo.scute_drop"][pitch.min(2) as usize])), 0.6, r),
        kind::KOKE => (un(m(["entity.mooshroom.shear", "entity.mooshroom.milk", "entity.mooshroom.convert", "entity.mooshroom.eat", "entity.mooshroom.suspicious_milk", "entity.mooshroom.convert"][pitch.min(5) as usize])), 0.7, r),
        kind::KINCHAKU => (un(m(["item.bundle.insert", "item.bundle.remove_one", "item.bundle.insert_fail", "item.bundle.drop_contents"][pitch.min(3) as usize])), 0.6, r),
        kind::KOMORI => (un(m("entity.bat.takeoff")), 0.4, r),
        kind::HIGUMA => (un(m("entity.polar_bear.warning")), 1.0, r),
        kind::HORN => (un(m(&format!("item.goat_horn.sound.{}", pitch & 7))), 1.0, 256.0),
        kind::PARRY => (un(m("item.shield.block")), 1.0, r),
        kind::SHIELD_DOWN => (un(m("item.shield.break")), 1.0, r),
        kind::XP => (un(m(if pitch == 0 { "entity.experience_orb.pickup" } else { "entity.player.levelup" })), if pitch == 0 { 0.35 } else { pitch as f32 / 100.0 }, r),
        kind::SPLASH => (un(m("entity.generic.splash")), 0.6, r),
        kind::FUSE => (un(m("entity.tnt.primed")), 0.8, r),
        // La tsuna nouee, detachee, cassee, coupee ; la kabocha sculptee aux cisailles.
        kind::LEASH => (un(if pitch == 3 && matches!(b, KABOCHA | CARVED_KABOCHA) {
            m("block.pumpkin.carve")
        } else {
            m(["entity.leash_knot.place", "item.lead.untied", "item.lead.break", "item.lead.untied"][pitch.min(3) as usize])
        }), 0.8, r),
        kind::BETE if geste_usa(pitch).is_some() => (un(geste_usa(pitch)), 0.9, r),
        kind::BETE => (un(m(match pitch {
            kind::BETE_DORO_TONDU => "entity.bogged.shear",
            kind::BETE_GRUE_POND => "entity.chicken.egg",
            kind::BETE_FUNAYUREI_LANCE => "entity.drowned.shoot",
            kind::BETE_KAMOSHIKA_CRACHE => "entity.llama.spit",
            kind::BETE_GYOSHONIN_PART => "entity.wandering_trader.disappeared",
            kind::BETE_FUGU_PIQUE => "entity.puffer_fish.sting",
            kind::BETE_MUSHA_FACHE => "entity.piglin_brute.angry",
            kind::BETE_MUSHA_GAKI => "entity.piglin_brute.converted_to_zombified",
            kind::BETE_BAKU_HUME => "entity.sniffer.scenting",
            kind::BETE_BAKU_CHERCHE => "entity.sniffer.searching",
            kind::BETE_TRAITE_CERF => "entity.cow.milk",
            kind::BETE_TRAITE_KOKE => "entity.mooshroom.milk",
            kind::BETE_GRONDE => "entity.polar_bear.warning",
            kind::BETE_SONNETTE => "entity.silverfish.ambient",
            kind::BETE_SIFFLE => "entity.parrot.ambient",
            kind::BETE_JET => "entity.llama.spit",
            kind::BETE_COQUILLAGE => "entity.turtle.egg_crack",
            kind::BETE_SOUFFLE => "entity.dolphin.splash",
            kind::BETE_RONGE => "item.axe.strip",
            kind::BETE_PLEURE => "entity.panda.sneeze",
            kind::BETE_CRI => "entity.goat.screaming.ambient",
            kind::BETE_GALOP => "entity.horse.gallop",
            kind::BETE_VAPEUR => "block.fire.extinguish",
            kind::BETE_MARTEAU => "block.anvil.land",
            kind::BETE_GEANTE => "entity.dolphin.splash",
            kind::BETE_AUTOMATE => "entity.iron_golem.repair",
            kind::BETE_MIAULE => "entity.ocelot.ambient",
            kind::BETE_BEC => "entity.phantom.swoop",
            kind::BETE_FEND => "entity.zombie.break_wooden_door",
            _ => return Vec::new(),
        })), 0.8, r),
        kind::BLOC => (un(match pitch {
            kind::BLOC_CUEILLETTE if b == KOKEMOMO => m("block.sweet_berry_bush.pick_berries"),
            p => m(match p {
                kind::BLOC_BALANCE => "block.comparator.click",
                kind::BLOC_SHIMENAWA_TENDUE => "block.tripwire.click_on",
                kind::BLOC_SHIMENAWA_RELACHEE => "block.tripwire.click_off",
                kind::BLOC_SHIMENAWA_ATTACHE => "block.tripwire.attach",
                kind::BLOC_SHIMENAWA_DETACHE => "block.tripwire.detach",
                kind::BLOC_COMPOST_RATE => "block.composter.fill",
                kind::BLOC_COMPOST_COUCHE => "block.composter.fill_success",
                kind::BLOC_COMPOST_PRET => "block.composter.ready",
                kind::BLOC_COMPOST_VIDE => "block.composter.empty",
                kind::BLOC_RUCHE_ENTREE => "block.beehive.enter",
                kind::BLOC_RUCHE_SORTIE => "block.beehive.exit",
                kind::BLOC_RUCHE_RECOLTE => "block.beehive.shear",
                kind::BLOC_CUEILLETTE => "block.cave_vines.pick_berries",
                kind::BLOC_HITODAMA_ETEINTE => "block.redstone_torch.burnout",
                kind::BLOC_AKITABUKI_BASCULE => "block.big_dripleaf.tilt_down",
                kind::BLOC_AKITABUKI_REDRESSE => "block.big_dripleaf.tilt_up",
                kind::BLOC_PORTE_CELESTE | kind::BLOC_PORTE_CELESTE_VOYAGE => "block.end_gateway.spawn",
                kind::BLOC_FEU_ETEINT => "block.fire.extinguish",
                kind::BLOC_LAVE_ETEINTE => "block.lava.extinguish",
                kind::BLOC_SHONYU_TOMBE => "block.pointed_dripstone.land",
                kind::BLOC_IO_TOGE_TOMBE => "block.sulfur_spike.land",
                kind::BLOC_GOUTTE_EAU_KAMA => "block.pointed_dripstone.drip_water_into_cauldron",
                kind::BLOC_GOUTTE_LAVE_KAMA => "block.pointed_dripstone.drip_lava_into_cauldron",
                kind::BLOC_GOZA_QUITTEE => "block.straw_bed.break_leave",
                kind::BLOC_HOKO_EVEIL => "block.vault.activate",
                kind::BLOC_HOKO_SOMMEIL => "block.vault.deactivate",
                kind::BLOC_SHODANA_RANGE_MAKIMONO => "block.chiseled_bookshelf.insert.enchanted",
                kind::BLOC_SHODANA_RETIRE_MAKIMONO => "block.chiseled_bookshelf.pickup.enchanted",
                kind::BLOC_TORII_ENTREE => "block.portal.trigger",
                kind::BLOC_TORII_VOYAGE => "block.portal.travel",
                kind::BLOC_HOKO_DEJA_PRIS => "block.vault.reject_rewarded_player",
                kind::BLOC_HOKO_OUVRE => "block.vault.open_shutter",
                kind::BLOC_HOKO_FERME => "block.vault.close_shutter",
                kind::BLOC_SHIREN_OUVRE => "block.trial_spawner.open_shutter",
                kind::BLOC_SHIREN_PRESAGE => "block.trial_spawner.about_to_spawn_item",
                kind::BLOC_SHIREN_OFUDA_APPEL => "block.trial_spawner.spawn_item_begin",
                _ => return Vec::new(),
            }),
        }), 0.8, if matches!(pitch, kind::BLOC_TORII_ENTREE | kind::BLOC_TORII_VOYAGE) { r * 0.5 } else { r }),
        kind::ZABUTON => (un(m(["block.wool.place", "block.wool.step", "block.wool.break"][pitch.min(2) as usize])), 0.6, r),
        _ => return Vec::new(),
    };
    sons.into_iter().map(|n| (n, vol, range)).collect()
}

/// Le karakuri (le golem d'akagane) : son eveil (0), il prend (1) ou ne prend pas (2), depose (3) ou ne depose pas
/// (4), tourne la tete (5), devient statue (6) ; la statue qui change de pose (7) garde l'ancien son.
fn karakuri_neuf(pitch: u8) -> Option<&'static str> {
    let id = ["entity.copper_golem.spawn", "entity.copper_golem.no_item_get", "entity.copper_golem.no_item_no_get", "entity.copper_golem.item_drop", "entity.copper_golem.item_no_drop", "entity.copper_golem.spin", "entity.copper_golem_become_statue"].get(pitch as usize)?;
    mc(id)
}

/// L'autel des epreuves et le coffre scelle (voir server/src/shiren.rs).
fn shiren_neuf(pitch: u8) -> Option<&'static str> {
    // L'autel s'eveille (0), rend un lot (1), devient maudit (2), a tout rendu (3), invoque (4), lache un ofuda (5) ;
    // le coffre scelle prend la cle (6), rend un lot (7), refuse (8).
    mc(["block.trial_spawner.detect_player", "block.trial_spawner.eject_item", "block.trial_spawner.ominous_activate", "block.trial_spawner.close_shutter", "block.trial_spawner.spawn_mob", "block.trial_spawner.spawn_item", "block.vault.insert_item", "block.vault.eject_item", "block.vault.insert_item_fail"][pitch.min(8) as usize])
}

/// L'io-mochi : il avale (0), rend son bloc (1), saute (2), rebondit (3), est frappe (4 : 16 + famille, voir
/// `shared::iomochi::Arch`), le petit mange (5) ou atterrit (6), saute (7).
fn iomochi_neuf(pitch: u8) -> Vec<&'static str> {
    const ARCH: [&str; 12] = ["bouncy", "fast_flat", "fast_sliding", "high_resistance", "explosive", "light", "regular", "slow_bouncy", "slow_flat", "slow_sliding", "sticky", "hot"];
    let un = |id: &str| mc(id).into_iter().collect::<Vec<_>>();
    match pitch {
        0 => un("entity.sulfur_cube.absorb"),
        1 => un("entity.sulfur_cube.eject"),
        2 => un("entity.sulfur_cube.jump"),
        3 => un("entity.sulfur_cube.bounce"),
        5 => un("entity.small_sulfur_cube.eat"),
        6 => un("entity.small_sulfur_cube.squish"),
        7 => un("entity.small_sulfur_cube.jump"),
        p if p >= 16 => {
            let a = ARCH.get((p - 16) as usize).copied().unwrap_or("regular");
            mc(&format!("entity.sulfur_cube.{a}.hit")).into_iter().chain(mc(&format!("entity.sulfur_cube.{a}.push"))).collect()
        }
        _ => un("entity.sulfur_cube.jump"),
    }
}

pub fn server(kind: u8, pitch: u8, at: Vec3) {
    let sons = neufs(kind, pitch);
    if !sons.is_empty() {
        for (nom, vol, range) in sons {
            audio::play_tuned(nom, Some(at), vol, 1.0, range);
        }
        return;
    }
    match kind {
        kind::DRUM => audio::drum(pitch, at),
        k if (kind::NOTE..kind::NOTE + 20).contains(&k) => {
            if !note_taiko(k - kind::NOTE, pitch, at) {
                audio::note(k - kind::NOTE, pitch, at)
            }
        }
        // L'akagane : la cire posee (un frottement doux), retiree, la patine grattee (un crissement de metal).
        kind::COPPER => match pitch {
            0 => audio::play_tuned("coup_tissu", Some(at), 0.8, 1.4, audio::RANGE),
            1 => audio::play_tuned("coup_tissu", Some(at), 0.8, 0.9, audio::RANGE),
            _ => audio::play_tuned("coup_metal", Some(at), 0.7, 1.5, audio::RANGE),
        },
        // La bougie : le briquet qui claque, ou la flamme que l'on mouche (un souffle).
        kind::CANDLE => {
            if pitch == 1 {
                audio::play_tuned("clic", Some(at), 0.5, 1.7, audio::RANGE)
            } else {
                audio::play_tuned("coup_tissu", Some(at), 0.5, 1.6, audio::RANGE)
            }
        }
        // Un tronc ecorce a la hache : le fer mord le bois, l'ecorce se dechire.
        kind::STRIP => {
            audio::play_tuned("coup_bois", Some(at), 0.8, 0.8, audio::RANGE);
            audio::play_tuned("coup_tissu", Some(at), 0.5, 0.7, audio::RANGE);
        }
        // Le kendai : un livre pose (le bois, puis le papier), un livre repris.
        kind::BOOK => {
            audio::play_tuned("coup_bois", Some(at), 0.5, if pitch == 0 { 1.2 } else { 1.4 }, audio::RANGE);
            audio::play_tuned("coup_tissu", Some(at), 0.5, 1.5, audio::RANGE);
        }
        // La kajiba : le marteau frappe le metal sur l'enclume, deux coups clairs.
        kind::SMITH => {
            audio::play_tuned("coup_metal", Some(at), 0.8, 1.1, audio::RANGE);
            audio::play_tuned("frappe", Some(at), 0.4, 1.3, audio::RANGE);
        }
        // L'ishikiri-dai : la scie mord la pierre (une lame, un tintement de fer).
        kind::SAW => {
            audio::play_tuned("lame", Some(at), 0.7, 0.75, audio::RANGE);
            audio::play_tuned("coup_metal", Some(at), 0.4, 1.6, audio::RANGE);
        }
        // Le metier hataori : le peigne bat la trame, la navette file (un coup de bois, un froissement d'etoffe).
        kind::LOOM => {
            audio::play_tuned("coup_bois", Some(at), 0.7, 1.25, audio::RANGE);
            audio::play_tuned("coup_tissu", Some(at), 0.6, 1.1, audio::RANGE);
        }
        // Le panneau : la teinture qu'on y passe (un pinceau doux), l'encre qui luit (plus claire), celle qui
        // l'eteint, la cire qui le fige, et le refus sourd du panneau cire.
        kind::SIGN => match pitch {
            0 => audio::play_tuned("coup_tissu", Some(at), 0.7, 1.2, audio::RANGE),
            1 => audio::play_tuned("coup_tissu", Some(at), 0.7, 1.7, audio::RANGE),
            2 => audio::play_tuned("coup_tissu", Some(at), 0.7, 0.9, audio::RANGE),
            3 => audio::play_tuned("coup_tissu", Some(at), 0.8, 1.4, audio::RANGE),
            _ => audio::play_tuned("coup_bois", Some(at), 0.5, 0.7, audio::RANGE),
        },
        // Le tana : un objet pose (un petit coup de bois clair), repris, echange, toute une rangee echangee (plus
        // grave et plus fort), le ki qui arrive et qui s'en va (un declic).
        kind::SHELF => match pitch {
            0 => audio::play_tuned("coup_bois", Some(at), 0.5, 1.4, audio::RANGE),
            1 => audio::play_tuned("coup_bois", Some(at), 0.5, 1.15, audio::RANGE),
            2 => audio::play_tuned("coup_bois", Some(at), 0.55, 1.25, audio::RANGE),
            3 => audio::play_tuned("coup_bois", Some(at), 0.8, 0.85, audio::RANGE),
            4 => audio::play_tuned("clic", Some(at), 0.5, 1.2, audio::RANGE),
            _ => audio::play_tuned("clic", Some(at), 0.5, 0.85, audio::RANGE),
        },
        // L'ampoule d'akagane qui s'allume (plus aigu) ou s'eteint.
        kind::BULB => audio::play_tuned("clic", Some(at), 0.7, if pitch == 1 { 1.3 } else { 0.8 }, audio::RANGE),
        // Portes et trappes : le bois grince comme un coffre, le fer et l'akagane sonnent ; la trappe plus aigue, le
        // kido plus encore (un loquet leger).
        kind::DOOR => {
            let open = pitch & 1 == 1;
            let tune = if pitch & 16 != 0 {
                1.4
            } else if pitch & 8 != 0 {
                1.15
            } else {
                0.9
            };
            match (pitch >> 1) & 3 {
                0 => audio::play_tuned(if open { "coffre_ouvre" } else { "coffre_ferme" }, Some(at), 0.8, tune, audio::RANGE),
                m => audio::play_tuned("coup_metal", Some(at), 0.7, tune * if m == 1 { 0.6 } else { 0.8 } * if open { 1.0 } else { 0.9 }, audio::RANGE),
            }
        }
        // Le karakuri : son eveil, ce qu'il prend ou range (ou non), son tour de tete, la statue.
        kind::KARAKURI => {
            let (name, vol, tune) = karakuri_sound(pitch);
            audio::play_tuned(name, Some(at), vol, tune, audio::RANGE);
        }
        kind::EXPLOSION => audio::play_tuned("explosion", Some(at), 1.0, 1.0, 72.0),
        // Le jet d'encre d'un calmar.
        kind::INK => audio::play_tuned("plouf", Some(at), 0.8, if pitch == 1 { 1.25 } else { 0.7 }, audio::RANGE),
        // Un poisson : il fretille, le fugu se gonfle ou se degonfle, on le prend au seau.
        kind::FISH => match pitch {
            0 => audio::play_tuned("plouf", Some(at), 0.35, 1.9, audio::RANGE),
            1 => audio::play_tuned("ouvre", Some(at), 0.6, 1.5, audio::RANGE),
            2 => audio::play_tuned("ferme", Some(at), 0.6, 1.3, audio::RANGE),
            _ => audio::play_tuned("plouf", Some(at), 0.8, 1.3, audio::RANGE),
        },
        // Le bond d'un usagi : un pas leger dans l'herbe.
        kind::HOP => audio::play_tuned("pas_herbe", Some(at), 0.3, 1.5, audio::RANGE),
        // Le yagi : il baisse la tete, il frappe, une corne se brise, il saute, on le trait.
        kind::YAGI => match pitch {
            0 => audio::play_tuned("cerf", Some(at), 0.6, 1.7, audio::RANGE),
            1 => audio::play_tuned("frappe", Some(at), 1.0, 0.8, audio::RANGE),
            2 => audio::play_tuned("casse_pierre", Some(at), 1.0, 1.3, audio::RANGE),
            3 => audio::play_tuned("pas_pierre", Some(at), 0.7, 0.8, audio::RANGE),
            _ => audio::play_tuned("plouf", Some(at), 0.6, 1.6, audio::RANGE),
        },
        // L'umigame et ses oeufs : elle pond, un oeuf se fend, il eclot, il s'ecrase ; elle creuse le sable.
        kind::UMIGAME => match pitch {
            0 => audio::play_tuned("pas_sable", Some(at), 0.8, 0.8, audio::RANGE),
            1 => audio::play_tuned("casse_pierre", Some(at), 0.5, 1.9, audio::RANGE),
            2 => audio::play_tuned("casse_pierre", Some(at), 0.8, 1.6, audio::RANGE),
            3 => audio::play_tuned("frappe", Some(at), 0.7, 1.8, audio::RANGE),
            _ => audio::play_tuned("pas_sable", Some(at), 0.5, 1.2, audio::RANGE),
        },
        // Le panda : il mache son bambou, il eternue, il gemit de peur, il mord.
        kind::PANDA => match pitch {
            0 => audio::play_tuned("mange", Some(at), 0.6, 0.8, audio::RANGE),
            1 => audio::play_tuned("tanuki", Some(at), 1.0, 1.6, audio::RANGE),
            2 => audio::play_tuned("tanuki", Some(at), 0.6, 1.3, audio::RANGE),
            _ => audio::play_tuned("frappe", Some(at), 0.9, 0.9, audio::RANGE),
        },
        // Le gama pond, son frai eclot, l'otamajakushi devient gama, il saute.
        kind::GAMA => match pitch {
            0 => audio::play_tuned("plouf", Some(at), 0.4, 1.4, audio::RANGE),
            1 => audio::play_tuned("plouf", Some(at), 0.6, 1.8, audio::RANGE),
            2 => audio::play_tuned("grue", Some(at), 0.3, 0.9, audio::RANGE),
            // La langue qui part, la proie avalee.
            4 => audio::play_tuned("grincement", Some(at), 0.3, 2.2, audio::RANGE),
            5 => audio::play_tuned("mange", Some(at), 0.5, 1.4, audio::RANGE),
            _ => audio::play_tuned("pas_herbe", Some(at), 0.3, 1.3, audio::RANGE),
        },
        // Le baku : il renifle, il fouille, il deterre une graine, il se releve content, il mange, il pond ; son
        // oeuf se fend, eclot.
        kind::BAKU => match pitch {
            0 => audio::play_tuned("sanglier", Some(at), 0.4, 1.3, audio::RANGE),
            1 => audio::play_tuned("pas_herbe", Some(at), 0.6, 0.7, audio::RANGE),
            2 => audio::play_tuned("pas_sable", Some(at), 0.6, 1.4, audio::RANGE),
            3 => audio::play_tuned("sanglier", Some(at), 0.5, 0.9, audio::RANGE),
            4 => audio::play_tuned("mange", Some(at), 0.6, 0.8, audio::RANGE),
            5 => audio::play_tuned("plouf", Some(at), 0.5, 0.6, audio::RANGE),
            6 => audio::play_tuned("casse_pierre", Some(at), 0.4, 1.6, audio::RANGE),
            _ => audio::play_tuned("casse_pierre", Some(at), 0.6, 1.2, audio::RANGE),
        },
        // L'armure d'okami : posee, otee, reparee, fendue, brisee.
        kind::YOROI => match pitch {
            0 => audio::play_tuned("coup_bois", Some(at), 0.6, 0.9, audio::RANGE),
            1 => audio::play_tuned("coup_tissu", Some(at), 0.6, 1.1, audio::RANGE),
            2 => audio::play_tuned("coup_bois", Some(at), 0.5, 1.3, audio::RANGE),
            3 => audio::play_tuned("casse_pierre", Some(at), 0.4, 1.5, audio::RANGE),
            _ => audio::play_tuned("casse_pierre", Some(at), 0.7, 1.0, audio::RANGE),
        },
        // Le kesaran-pasaran : il chante (un objet en main, ou les mains vides), prend un objet, on le lui reprend, il
        // lance son sac.
        // G10 : le hoshi-momen pose (a sec, dans l'eau), il se regonfle, il eclot ; l'ittan-momen prend son
        // furoshiki, baisse et releve ses lunettes, mange une boule de neige.
        kind::ITTAN => match pitch {
            0 => audio::play_tuned("coup_tissu", Some(at), 0.7, 0.8, audio::RANGE),
            1 => audio::play_tuned("plouf", Some(at), 0.6, 1.2, audio::RANGE),
            2 => audio::play_tuned("coup_tissu", Some(at), 0.6, 1.4, audio::RANGE),
            3 => audio::play_tuned("yurei", Some(at), 0.8, 2.2, audio::RANGE),
            4 => audio::play_tuned("coup_tissu", Some(at), 0.8, 1.0, audio::RANGE),
            5 => audio::play_tuned("clic", Some(at), 0.6, 0.8, audio::RANGE),
            6 => audio::play_tuned("clic", Some(at), 0.6, 1.1, audio::RANGE),
            _ => audio::play_tuned("mange", Some(at), 0.6, 1.3, audio::RANGE),
        },
        // G40 : le gekka bijin s'ouvre (un froissement de petales), se ferme, murmure comme un esprit sur la haigoke.
        kind::GEKKA => match pitch {
            0 => audio::play_tuned("pas_herbe", Some(at), 0.8, 1.5, audio::RANGE),
            1 => audio::play_tuned("pas_herbe", Some(at), 0.5, 1.7, audio::RANGE),
            2 => audio::play_tuned("pas_herbe", Some(at), 0.8, 0.9, audio::RANGE),
            3 => audio::play_tuned("pas_herbe", Some(at), 0.5, 1.1, audio::RANGE),
            _ => audio::play_tuned("yurei", Some(at), 0.3, 1.9, audio::RANGE),
        },
        // G41 : la colonne de bulles : on y entre (des bulles qui montent, un remous qui aspire), elle bouillonne ou
        // tourbillonne doucement, la barque qui s'y balance clapote.
        kind::AWA => {
            let r = (at.x * 12.9898 + at.z * 78.233 + at.y * 37.719).sin().fract().abs();
            match pitch {
                0 => audio::play_tuned("plouf", Some(at), 0.9, 1.6, audio::RANGE),
                1 => audio::play_tuned("plouf", Some(at), 0.9, 0.6, audio::RANGE),
                2 => audio::play_tuned("plouf", Some(at), 0.2 + r * 0.2, 1.4 + r * 0.15, audio::RANGE),
                3 => audio::play_tuned("plouf", Some(at), 0.2 + r * 0.2, 0.55 + r * 0.15, audio::RANGE),
                _ => audio::play_tuned("plouf", Some(at), 0.8, 0.8 + r * 0.4, audio::RANGE),
            }
        }
        kind::KESARAN => match pitch {
            0 => audio::play_tuned("grue", Some(at), 0.3, 3.4, audio::RANGE),
            1 => audio::play_tuned("grue", Some(at), 0.3, 3.0, audio::RANGE),
            2 => audio::play_tuned("coup_metal", Some(at), 0.4, 2.4, audio::RANGE),
            3 => audio::play_tuned("coup_metal", Some(at), 0.4, 1.8, audio::RANGE),
            // Il se dedouble : le carillon du suishō.
            5 => audio::play_tuned("gong", Some(at), 0.8, 2.8, audio::RANGE),
            _ => audio::play_tuned("coup_tissu", Some(at), 0.5, 1.6, audio::RANGE),
        },
        // L'oni : il frappe une porte en bois, la porte cede, il pietine des oeufs d'umigame ; le suna-oni noye devient
        // oni.
        kind::ONI => match pitch {
            0 => audio::play_tuned("coup_bois", Some(at), 0.9, 0.7, audio::RANGE),
            1 => audio::play_tuned("casse_bois", Some(at), 1.0, 0.8, audio::RANGE),
            2 => audio::play_tuned("coup_terre", Some(at), 0.5, 1.4, audio::RANGE),
            3 => audio::play_tuned("oni", Some(at), 0.8, 1.1, audio::RANGE),
            _ => audio::play_tuned("plouf", Some(at), 0.9, 0.6, audio::RANGE),
        },
        // Le yamauba boit une fiole, ou en jette une.
        // Le makura-gaeshi pique (1) ou mord (2).
        // Le tsukimono : l'exorcisme commence (un souffle de yurei), il est gueri (le villageois revient), un
        // villageois est possede (le grondement de l'oni).
        // La lanterne hantee : sa meche siffle (0), le briquet l'allume (1).
        kind::CHOCHIN => match pitch {
            0 => audio::play_tuned("lame", Some(at), 0.8, 0.5, audio::RANGE),
            _ => audio::play_tuned("clic", Some(at), 0.8, 0.8, audio::RANGE),
        },
        // Le kodama : il nait d'un craquement, tressaille sous les coups, tombe en poussiere.
        kind::KODAMA => match pitch {
            0 => audio::play_tuned("casse_bois", Some(at), 0.9, 0.5, audio::RANGE),
            1 => audio::play_tuned("coup_bois", Some(at), 0.9, 0.7, audio::RANGE),
            _ => audio::play_tuned("casse_bois", Some(at), 1.0, 0.8, audio::RANGE),
        },
        // Le kamaitachi : il inspire (0), souffle (1), bondit (2), retombe (3).
        kind::KAMAITACHI => match pitch {
            0 => audio::play_tuned("yurei", Some(at), 0.6, 1.8, audio::RANGE),
            1 => audio::play_tuned("lame", Some(at), 0.9, 0.6, audio::RANGE),
            2 => audio::play_tuned("lame", Some(at), 0.7, 1.3, audio::RANGE),
            _ => audio::play_tuned("coup_tissu", Some(at), 0.6, 0.8, audio::RANGE),
        },
        // Le shachihoko : il charge son rayon (0), ses epines piquent (1), il se debat hors de l'eau (2), l'aine
        // maudit (3).
        kind::SHACHI => match pitch {
            0 => audio::play_tuned("yurei", Some(at), 0.7, 0.6, audio::RANGE),
            1 => audio::play_tuned("frappe", Some(at), 0.8, 1.4, audio::RANGE),
            2 => audio::play_tuned("plouf", Some(at), 0.6, 1.2, audio::RANGE),
            _ => audio::play_tuned("yurei", None, 1.0, 0.35, audio::RANGE),
        },
        // Un villageois : il secoue la tete (0), monte de niveau (1), prend un metier (2), se reassortit (3), conclut
        // un echange (4), se fache (5), a un petit (6), travaille la terre ou le composteur (7).
        kind::FOLK => match pitch {
            5 => audio::play_tuned("villageois", Some(at), 0.9, 0.55, audio::RANGE),
            6 => audio::play_tuned("villageois", Some(at), 1.0, 1.6, audio::RANGE),
            7 => audio::play_tuned("casse_terre", Some(at), 0.6, 1.1, audio::RANGE),
            0 => audio::play_tuned("villageois", Some(at), 0.8, 0.7, audio::RANGE),
            1 => audio::play_tuned("villageois", Some(at), 1.0, 1.4, audio::RANGE),
            2 => audio::play_tuned("fabrique", Some(at), 0.8, 1.0, audio::RANGE),
            3 => audio::play_tuned("coffre_ferme", Some(at), 0.6, 1.2, audio::RANGE),
            _ => audio::play_tuned("villageois", Some(at), 0.8, 1.1, audio::RANGE),
        },
        // Le bonsho sonne : un coup de gong grave, qui porte loin.
        kind::BONSHO => audio::play_tuned("gong", Some(at), 1.0, 0.8, audio::RANGE * 2.0),
        // Le gyoshonin : il boit son remede (0), son lait (1), un echange (2), il refuse (3).
        kind::GYOSHONIN => match pitch {
            0 | 1 => audio::play_tuned("mange", Some(at), 0.7, if pitch == 0 { 1.3 } else { 0.9 }, audio::RANGE),
            2 => audio::play_tuned("villageois", Some(at), 1.0, 1.1, audio::RANGE),
            _ => audio::play_tuned("villageois", Some(at), 0.8, 0.6, audio::RANGE),
        },
        // Le dokyu : on le bande (0), il est bande (1), il tire (2).
        kind::DOKYU => match pitch {
            0 => audio::play_tuned("levier", Some(at), 0.5, 0.7, audio::RANGE),
            1 => audio::play_tuned("clic", Some(at), 0.8, 0.8, audio::RANGE),
            _ => audio::play_tuned("tir", Some(at), 0.9, 0.75, audio::RANGE),
        },
        // L'onmyoji : il prepare (0), appelle les shikigami (1), les kiba (2), le tanuki rougit (3).
        kind::ONMYOJI => match pitch {
            0 => audio::play_tuned("yurei", Some(at), 0.6, 1.4, audio::RANGE),
            1 => audio::play_tuned("gong", Some(at), 0.7, 1.6, audio::RANGE),
            2 => audio::play_tuned("yurei", Some(at), 0.8, 0.8, audio::RANGE),
            _ => audio::play_tuned("villageois", Some(at), 0.9, 1.3, audio::RANGE),
        },
        // Le shikigami fond (0) ; les kiba claquent ; l'omamori sauve son porteur ; le sanzoku grogne (0) ou frappe.
        kind::SHIKIGAMI => audio::play_tuned("coup_tissu", Some(at), 0.8, 1.9, audio::RANGE),
        kind::KIBA => audio::play_tuned("casse_pierre", Some(at), 0.7, 1.3, audio::RANGE),
        kind::OMAMORI => audio::play_tuned("gong", Some(at), 1.0, 1.25, audio::RANGE),
        // L'ushi-oni : il rugit (0), frappe (1), est etourdi (2).
        // Le raid : la conque des assaillants, le bonsho qui resonne, la fete des assaillants, celle des villageois.
        kind::RAID => match pitch {
            0 => audio::play_tuned("yurei", Some(at), 1.0, 0.5, 64.0),
            1 => audio::play_tuned("gong", Some(at), 0.8, 0.6, audio::RANGE * 2.0),
            2 => audio::play_tuned("villageois", Some(at), 1.0, 0.6, audio::RANGE),
            _ => audio::play_tuned("villageois", Some(at), 1.0, 1.3, audio::RANGE),
        },
        kind::USHI_ONI => match pitch {
            0 => audio::play_tuned("explosion", Some(at), 0.6, 0.5, audio::RANGE),
            1 => audio::play_tuned("coup_bois", Some(at), 1.0, 0.5, audio::RANGE),
            _ => audio::play_tuned("cerf", Some(at), 0.8, 0.7, audio::RANGE),
        },
        // Le gaki se fache (0) ou grogne.
        // Les sangliers de Yomi chargent (0, 1) ; le yama-inoshishi devient tatari-gami (2).
        kind::INOSHISHI => match pitch {
            0 => audio::play_tuned("sanglier", Some(at), 1.0, 0.55, audio::RANGE),
            1 => audio::play_tuned("sanglier", Some(at), 1.0, 0.42, audio::RANGE),
            _ => audio::play_tuned("yurei", Some(at), 0.9, 0.5, audio::RANGE),
        },
        // Le peuple sanglier admire l'or (0), jette ce qu'il troque (1), se fache (2), devient gaki (3).
        kind::HITO => match pitch {
            0 => audio::play_tuned("sanglier", Some(at), 0.8, 1.3, audio::RANGE),
            1 => audio::play_tuned("sanglier", Some(at), 0.9, 1.1, audio::RANGE),
            2 => audio::play_tuned("sanglier", Some(at), 1.0, 0.8, audio::RANGE),
            // G23 : il fete la chute de sa cible.
            4 => audio::play_tuned("sanglier", Some(at), 1.0, 1.5, audio::RANGE),
            _ => audio::play_tuned("yurei", Some(at), 0.9, 0.7, audio::RANGE),
        },
        // Le Ryujin crache sa boule (0), rugit (1), souffle sa brume (2).
        kind::RYU => match pitch {
            0 => audio::play_tuned("wanyudo", Some(at), 1.0, 0.5, 96.0),
            1 => audio::play_tuned("ryujin", Some(at), 1.0, 0.6, 128.0),
            2 => audio::play_tuned("wanyudo", Some(at), 0.8, 0.35, 64.0),
            // La tama du Ryujin saute ailleurs.
            _ => audio::play_tuned("yurei", Some(at), 0.6, 1.8, audio::RANGE),
        },
        // La sazae-oni s'ouvre (0), se ferme (1), tire (2), se teleporte (3) ; sa balle eclate (4).
        kind::SAZAE => match pitch {
            0 => audio::play_tuned("coffre_ouvre", Some(at), 0.7, 0.8, audio::RANGE),
            1 => audio::play_tuned("coffre_ferme", Some(at), 0.7, 0.8, audio::RANGE),
            2 => audio::play_tuned("tir", Some(at), 0.7, 1.6, audio::RANGE),
            3 => audio::play_tuned("yurei", Some(at), 0.7, 1.5, audio::RANGE),
            _ => audio::play_tuned("casse_verre", Some(at), 0.6, 1.4, audio::RANGE),
        },
        // Orochi gronde (0), est blesse (1), meurt (2), crache un crane (3), s'eveille (4, de partout), brise les blocs
        // (5).
        kind::OROCHI => match pitch {
            0 => audio::play_tuned("ryujin", Some(at), 0.8, 0.45, 64.0),
            1 => audio::play_tuned("ryujin", Some(at), 0.9, 0.6, 64.0),
            2 => audio::play_tuned("ryujin", Some(at), 1.0, 0.35, 128.0),
            3 => audio::play_tuned("wanyudo", Some(at), 0.8, 0.55, 64.0),
            4 => audio::play_tuned("ryujin", None, 1.0, 0.4, audio::RANGE),
            _ => audio::play_tuned("casse_terre", Some(at), 1.0, 0.5, 64.0),
        },
        // Le phare tōrō s'allume (0), s'eteint (1), bourdonne (2), prend un pouvoir (3).
        kind::TORO => match pitch {
            0 => audio::play_tuned("gong", Some(at), 0.9, 1.9, audio::RANGE),
            1 => audio::play_tuned("gong", Some(at), 0.8, 0.9, audio::RANGE),
            2 => audio::play_tuned("gong", Some(at), 0.25, 1.5, audio::RANGE * 0.6),
            _ => audio::play_tuned("gong", Some(at), 0.9, 2.2, audio::RANGE),
        },
        // Kuraoni sort de terre (0), y rentre (1), rugit (2), flaire (3), charge son cri (4), crie (5), entend (6), son
        // coeur bat (7).
        kind::KURAONI => match pitch {
            0 | 1 => audio::play_tuned("casse_terre", Some(at), 1.0, 0.45, audio::RANGE),
            2 => audio::play_tuned("ryujin", Some(at), 1.0, 0.4, audio::RANGE * 2.0),
            3 => audio::play_tuned("sanglier", Some(at), 0.6, 0.5, audio::RANGE),
            4 => audio::play_tuned("ryujin", Some(at), 0.7, 1.8, audio::RANGE * 1.5),
            5 => audio::play_tuned("explosion", Some(at), 1.0, 1.6, audio::RANGE * 2.0),
            6 => audio::play_tuned("clic", Some(at), 0.9, 0.6, audio::RANGE),
            _ => audio::play_tuned("gong", Some(at), 0.35, 0.3, audio::RANGE * 0.5),
        },
        // Les hanabi : le depart (0), l'eclat (1), le gros eclat (2), le scintillement (3) ; le hidama qui allume (4).
        kind::HANABI => match pitch {
            0 => audio::play_tuned("tir", Some(at), 0.8, 0.55, audio::RANGE),
            1 => audio::play_tuned("explosion", Some(at), 0.7, 1.5, audio::RANGE * 6.0),
            2 => audio::play_tuned("explosion", Some(at), 1.0, 1.1, audio::RANGE * 6.0),
            3 => audio::play_tuned("casse_verre", Some(at), 0.6, 1.8, audio::RANGE * 4.0),
            _ => audio::play_tuned("wanyudo", Some(at), 0.7, 1.2, audio::RANGE),
        },
        // Le bouton de glycine celeste pousse (0, un froissement clair) ou fane (1, un craquement sourd).
        // Le hōi-ban s'aimante (0, un tintement de metal) ; la tōmegane se leve (1) ou se baisse (2).
        kind::HOIBAN => match pitch {
            0 => audio::play_tuned("coup_metal", Some(at), 0.8, 1.6, audio::RANGE),
            1 => audio::play_tuned("ouvre", Some(at), 0.4, 1.5, audio::RANGE),
            _ => audio::play_tuned("ferme", Some(at), 0.4, 1.5, audio::RANGE),
        },
        // Un ezu vierge devient une carte : le papier qu'on deplie et trace.
        kind::EZU => audio::play_tuned("fabrique", Some(at), 0.7, 1.3, audio::RANGE),
        // Le kanju s'eveille (0, un gong clair), s'endort (1, un gong sourd), frappe (2), bat comme un coeur (3).
        kind::KANJU => match pitch {
            0 => audio::play_tuned("gong", Some(at), 0.6, 1.6, audio::RANGE),
            1 => audio::play_tuned("gong", Some(at), 0.6, 0.8, audio::RANGE),
            2 => audio::play_tuned("lame", Some(at), 0.8, 0.7, audio::RANGE),
            _ => audio::play_tuned("gong", Some(at), 0.25, 2.2, audio::RANGE),
        },
        // Le suishō carillonne (0, un tintement de cristal) ; une pousse grandit (1, un tintement plus doux).
        kind::SUISHO => match pitch {
            0 => audio::play_tuned("gong", Some(at), 0.5, 2.8, audio::RANGE),
            _ => audio::play_tuned("gong", Some(at), 0.2, 3.2, audio::RANGE * 0.5),
        },
        // La sasayaki-goke s'etend (0, un froissement mouille) ; la haha-goke eclot (1, un souffle grave) ; une
        // pousse nait (2).
        // La funki-ishi jaillit (0, un grand jet d'eau) ; le jet sans fin gronde (1).
        kind::KANKETSU => match pitch {
            0 => audio::play_tuned("plouf", Some(at), 1.0, 0.5, audio::RANGE * 1.5),
            _ => audio::play_tuned("plouf", Some(at), 0.5, 0.4, audio::RANGE),
        },
        // Le hake brosse le sable (0) ou le gravier (1) a fouiller : un frottement sec ; l'objet en sort (2, 3) ; il
        // brosse un senzankō (4).
        kind::HAKE => match pitch {
            0 => audio::play_tuned("pas_sable", Some(at), 0.35, 1.5, audio::RANGE * 0.5),
            1 => audio::play_tuned("pas_sable", Some(at), 0.35, 1.1, audio::RANGE * 0.5),
            2 => audio::play_tuned("casse_terre", Some(at), 0.6, 1.2, audio::RANGE),
            3 => audio::play_tuned("casse_terre", Some(at), 0.6, 0.9, audio::RANGE),
            _ => audio::play_tuned("pose", Some(at), 0.5, 1.6, audio::RANGE * 0.6),
        },
        // La jarre haniwa refuse (0, un toc sourd), prend un objet (plus aigu a mesure qu'elle s'emplit), eclate (65).
        kind::HANIWA => match pitch {
            0 => audio::play_tuned("pose", Some(at), 0.5, 0.8, audio::RANGE * 0.6),
            65 => audio::play_tuned("casse_verre", Some(at), 0.8, 0.7, audio::RANGE),
            p => audio::play_tuned("pose", Some(at), 0.6, 0.7 + 0.5 * (p - 1) as f32 / 63.0, audio::RANGE * 0.6),
        },
        // Le yoroi-kake se pose (0), tressaille (1), se brise (2), prend ou rend une piece (3).
        kind::YOROI_KAKE => match pitch {
            0 => audio::play_tuned("pose", Some(at), 0.8, 0.9, audio::RANGE),
            1 => audio::play_tuned("pose", Some(at), 0.6, 1.15, audio::RANGE * 0.6),
            2 => audio::play_tuned("casse_bois", Some(at), 0.9, 1.0, audio::RANGE),
            _ => audio::play_tuned("pose", Some(at), 0.6, 1.5, audio::RANGE * 0.6),
        },
        // L'Œil de Ryūjin se loge (0, un clic de pierre), la porte de lune s'ouvre (1, un gong grave qu'on entend de
        // partout), un oeil s'envole (2), se brise (3), retombe (4).
        kind::JINGU => match pitch {
            0 => audio::play_tuned("pose", Some(at), 0.8, 1.4, audio::RANGE),
            1 => audio::play_tuned("gong", None, 1.0, 0.4, audio::RANGE),
            2 => audio::play_tuned("tir", Some(at), 0.5, 0.8, audio::RANGE),
            3 => audio::play_tuned("casse_verre", Some(at), 0.8, 1.2, audio::RANGE),
            _ => audio::play_tuned("pose", Some(at), 0.4, 1.6, audio::RANGE * 0.6),
        },
        kind::SHIREN => match pitch {
            0 => audio::play_tuned("gong", Some(at), 0.6, 1.6, audio::RANGE),
            1 => audio::play_tuned("pose", Some(at), 0.6, 1.5, audio::RANGE),
            2 => audio::play_tuned("gong", Some(at), 0.9, 0.6, audio::RANGE),
            3 => audio::play_tuned("gong", Some(at), 0.5, 0.8, audio::RANGE),
            4 => audio::play_tuned("tir", Some(at), 0.4, 0.6, audio::RANGE),
            5 => audio::play_tuned("tir", Some(at), 0.4, 1.3, audio::RANGE),
            6 => audio::play_tuned("pose", Some(at), 0.8, 0.7, audio::RANGE),
            7 => audio::play_tuned("pose", Some(at), 0.6, 1.2, audio::RANGE),
            _ => audio::play_tuned("pose", Some(at), 0.5, 0.5, audio::RANGE * 0.6),
        },
        // Les blocs des âmes : l'irori s'allume (0, un souffle de flamme) ou s'eteint (1, un gresillement) ; le tōrō de
        // rappel se charge (2, un gong qui monte), garde le point (3, un gong grave), perd une charge (4).
        kind::TAMASHII => match pitch {
            0 => audio::play_tuned("wanyudo", Some(at), 0.6, 1.1, audio::RANGE),
            1 => audio::play_tuned("lame", Some(at), 0.6, 1.7, audio::RANGE),
            2 => audio::play_tuned("gong", Some(at), 0.7, 1.2, audio::RANGE),
            3 => audio::play_tuned("gong", Some(at), 0.8, 0.7, audio::RANGE),
            _ => audio::play_tuned("gong", Some(at), 0.6, 0.9, audio::RANGE),
        },
        // Une bougie se pique dans un kagami-mochi (0) : un petit bruit mou.
        kind::KAGAMI => audio::play_tuned("pose", Some(at), 0.6, 1.3, audio::RANGE * 0.6),
        // Un objet se pose dans une tokonoma (0), y tourne (1), en tombe (2).
        // G105 : une entite accrochee s'accroche (3), se decroche (4).
        kind::TOKONOMA => match pitch {
            0 => audio::play_tuned("pose", Some(at), 0.6, 1.2, audio::RANGE),
            1 => audio::play_tuned("pose", Some(at), 0.4, 1.7, audio::RANGE * 0.6),
            3 => audio::play_tuned("pose", Some(at), 0.7, 0.9, audio::RANGE),
            _ => audio::play_tuned("casse_bois", Some(at), 0.5, 1.5, audio::RANGE),
        },
        kind::GOKE => match pitch {
            0 => audio::play_tuned("plouf", Some(at), 0.25, 0.7, audio::RANGE * 0.5),
            1 => audio::play_tuned("gong", Some(at), 0.5, 0.45, audio::RANGE),
            _ => audio::play_tuned("plouf", Some(at), 0.4, 1.1, audio::RANGE),
        },
        // Le kaimen boit l'eau (0, un gargouillis grave) ; gorge d'eau, il seche a Yomi (1, un sifflement).
        kind::KAIMEN => match pitch {
            0 => audio::play_tuned("plouf", Some(at), 0.9, 0.6, audio::RANGE),
            _ => audio::play_tuned("lame", Some(at), 0.7, 1.6, audio::RANGE),
        },
        kind::GLYCINE => match pitch {
            0 => audio::play_tuned("pose", Some(at), 0.6, 1.4, audio::RANGE),
            _ => audio::play_tuned("casse_bois", Some(at), 0.6, 0.6, audio::RANGE),
        },
        // Le mimi-goke s'eveille (0, un cliquetis de vrilles) ou se rendort (1).
        kind::MIMI => match pitch {
            0 => audio::play_tuned("clic", Some(at), 0.8, 0.7, audio::RANGE),
            _ => audio::play_tuned("clic", Some(at), 0.5, 0.5, audio::RANGE),
        },
        // Le sakebi-goke hurle (0), les autres lui repondent (1 a 3), il appelle Kuraoni (4).
        kind::SAKEBI => match pitch {
            0 => audio::play_tuned("ryujin", Some(at), 0.9, 1.6, audio::RANGE * 2.0),
            1..=3 => audio::play_tuned("ryujin", Some(at), 0.5, 1.4 + pitch as f32 * 0.1, audio::RANGE * 2.0),
            _ => audio::play_tuned("ryujin", Some(at), 1.0, 0.7, audio::RANGE * 2.0),
        },
        // Le yōgan-gani s'emballe (0), grelotte (1), retrouve la lave (2).
        kind::GANI => match pitch {
            0 => audio::play_tuned("clic", Some(at), 1.0, 1.3, audio::RANGE),
            1 => audio::play_tuned("clic", Some(at), 0.7, 0.6, audio::RANGE),
            _ => audio::play_tuned("plouf", Some(at), 0.8, 0.6, audio::RANGE),
        },
        // Le wanyudo s'embrase (0), il crache (1).
        kind::WANYUDO => match pitch {
            0 => audio::play_tuned("wanyudo", Some(at), 1.0, 1.1, audio::RANGE),
            _ => audio::play_tuned("tir", Some(at), 0.7, 0.6, audio::RANGE),
        },
        // Le gashadokuro fletrit (0), ou fait claquer ses os (1).
        kind::GASHADOKURO => match pitch {
            0 => audio::play_tuned("squelette", Some(at), 0.9, 0.5, audio::RANGE),
            _ => audio::play_tuned("clic", Some(at), 0.7, 0.6, audio::RANGE),
        },
        // L'okubi va cracher (0), il crache (1).
        kind::OKUBI => match pitch {
            0 => audio::play_tuned("yurei", Some(at), 1.0, 0.7, 48.0),
            _ => audio::play_tuned("wanyudo", Some(at), 1.0, 0.6, 48.0),
        },
        kind::GAKI => match pitch {
            0 => audio::play_tuned("sanglier", Some(at), 1.0, 0.45, audio::RANGE),
            _ => audio::play_tuned("sanglier", Some(at), 0.8, 0.6, audio::RANGE),
        },
        kind::SANZOKU => match pitch {
            0 => audio::play_tuned("villageois", Some(at), 0.9, 0.5, audio::RANGE),
            _ => audio::play_tuned("lame", Some(at), 0.9, 0.7, audio::RANGE),
        },
        // Le nobushi : il grogne (0), il se rejouit (1).
        kind::NOBUSHI => audio::play_tuned("villageois", Some(at), 0.9, if pitch == 0 { 0.6 } else { 0.8 }, audio::RANGE),
        // Le yuki-daruma : son lancer (0), sa kabocha otee (1), son eveil (2).
        kind::YUKI_DARUMA => match pitch {
            0 => audio::play_tuned("tir", Some(at), 0.5, 1.6, audio::RANGE),
            1 => audio::play_tuned("coup_tissu", Some(at), 0.8, 1.2, audio::RANGE),
            _ => audio::play_tuned("pas_neige", Some(at), 1.0, 0.7, audio::RANGE),
        },
        // Le Nio : son coup (0), sa reparation (1), son eveil (2).
        kind::NIO => match pitch {
            0 => audio::play_tuned("coup_metal", Some(at), 1.0, 0.55, audio::RANGE),
            1 => audio::play_tuned("coup_metal", Some(at), 0.8, 1.0, audio::RANGE),
            _ => audio::play_tuned("gong", Some(at), 0.8, 1.3, audio::RANGE),
        },
        // L'io-mochi : il avale un bloc (0), le rend (1), saute ou part comme un ballon (2).
        kind::IO_MOCHI => match pitch {
            0 => audio::play_tuned("mange", Some(at), 0.7, 0.7, audio::RANGE),
            1 => audio::play_tuned("pose", Some(at), 0.8, 1.2, audio::RANGE),
            _ => audio::play_tuned("coup_tissu", Some(at), 0.7, 0.8, audio::RANGE),
        },
        // Une rafale eclate : celle d'un kazedama (0), celle d'un kamaitachi (1).
        kind::WIND => match pitch {
            0 => audio::play_tuned("lame", Some(at), 0.9, 0.45, audio::RANGE),
            _ => audio::play_tuned("explosion", Some(at), 0.5, 1.6, audio::RANGE),
        },
        kind::TSUKI => match pitch {
            0 => audio::play_tuned("yurei", Some(at), 0.8, 1.3, audio::RANGE),
            1 => audio::play_tuned("villageois", Some(at), 0.9, 1.15, audio::RANGE),
            _ => audio::play_tuned("oni", Some(at), 0.9, 0.7, audio::RANGE),
        },
        kind::MAKURA => match pitch {
            2 => audio::play_tuned("mange", Some(at), 0.6, 0.8, audio::RANGE),
            _ => audio::play_tuned("coup_tissu", Some(at), 0.7, 0.6, audio::RANGE),
        },
        kind::YAMAUBA => match pitch {
            0 => audio::play_tuned("mange", Some(at), 0.6, 1.3, audio::RANGE),
            _ => audio::play_tuned("villageois", Some(at), 0.7, 0.5, audio::RANGE),
        },
        // Le nuppeppo saute : un flop mou, plus grave a mesure qu'il est grand (`pitch` : sa taille).
        // Le yogan-nuppeppo bondit : un choc mou et grave, une croute qui craque.
        kind::YOGAN_NUPPE => audio::play_tuned("casse_pierre", Some(at), 0.25 + 0.08 * pitch.min(4) as f32, 1.1 / (pitch.max(1) as f32).sqrt(), audio::RANGE),
        kind::NUPPE => audio::play_tuned("coup_tissu", Some(at), 0.3 + 0.1 * pitch.min(4) as f32, 1.6 / (pitch.max(1) as f32).sqrt(), audio::RANGE),
        // L'omugai : il claque, mange, se rue, sa ruee est prete, il fait confiance.
        kind::OMUGAI => match pitch {
            0 => audio::play_tuned("coup_bois", Some(at), 0.4, 1.7, audio::RANGE),
            1 => audio::play_tuned("mange", Some(at), 0.5, 1.1, audio::RANGE),
            2 => audio::play_tuned("plouf", Some(at), 0.7, 0.8, audio::RANGE),
            3 => audio::play_tuned("clic", Some(at), 0.4, 1.6, audio::RANGE),
            _ => audio::play_tuned("coup_bois", Some(at), 0.5, 2.1, audio::RANGE),
        },
        // L'osanshouo : il pepie, mord, fait le mort, mange.
        kind::OSANSHOUO => match pitch {
            0 => audio::play_tuned("grue", Some(at), 0.35, 3.0, audio::RANGE),
            1 => audio::play_tuned("coup_tissu", Some(at), 0.5, 1.8, audio::RANGE),
            2 => audio::play_tuned("grue", Some(at), 0.4, 1.6, audio::RANGE),
            _ => audio::play_tuned("mange", Some(at), 0.5, 1.6, audio::RANGE),
        },
        // L'iruka : il siffle, mange, mord, saute, joue, seche.
        kind::IRUKA => match pitch {
            0 => audio::play_tuned("grue", Some(at), 0.5, 2.3, audio::RANGE),
            1 => audio::play_tuned("mange", Some(at), 0.5, 1.2, audio::RANGE),
            2 => audio::play_tuned("coup_tissu", Some(at), 0.6, 1.4, audio::RANGE),
            3 => audio::play_tuned("plouf", Some(at), 0.6, 1.2, audio::RANGE),
            4 => audio::play_tuned("grue", Some(at), 0.5, 2.6, audio::RANGE),
            _ => audio::play_tuned("grue", Some(at), 0.4, 1.4, audio::RANGE),
        },
        // Le yamaneko : il feule, se mefie encore, fait confiance.
        kind::YAMANEKO => match pitch {
            0 => audio::play_tuned("tanuki", Some(at), 0.5, 1.9, audio::RANGE),
            1 => audio::play_tuned("coup_tissu", Some(at), 0.4, 0.7, audio::RANGE),
            _ => audio::play_tuned("tanuki", Some(at), 0.5, 1.6, audio::RANGE),
        },
        // Le mejiro : il mange, bat des ailes, quitte une epaule, s'y pose, meurt du biscuit ; il imite un monstre.
        kind::MEJIRO => match pitch {
            p if p >= 16 => {
                if let Some((name, tone)) = voice((p - 16) as shared::mobs::Espece, false) {
                    audio::play_tuned(name, Some(at), 0.7, tone * 1.1, audio::RANGE);
                }
            }
            1 => audio::play_tuned("mange", Some(at), 0.5, 1.8, audio::RANGE),
            2 => audio::play_tuned("coup_tissu", Some(at), 0.15, 2.0, audio::RANGE),
            3 => audio::play_tuned("coup_tissu", Some(at), 0.4, 1.7, audio::RANGE),
            4 => audio::play_tuned("grue", Some(at), 0.4, 2.4, audio::RANGE),
            5 => audio::play_tuned("grue", Some(at), 0.7, 1.6, audio::RANGE),
            _ => audio::play_tuned("grue", Some(at), 0.5, 2.2, audio::RANGE),
        },
        // Le kitsune : il jappe, ronfle, mord, mange, crache, cueille, crie la nuit, bondit.
        kind::KITSUNE => match pitch {
            0 => audio::play_tuned("tanuki", Some(at), 0.6, 1.25, audio::RANGE),
            1 => audio::play_tuned("coup_tissu", Some(at), 0.25, 0.5, audio::RANGE),
            2 => audio::play_tuned("frappe", Some(at), 0.6, 1.3, audio::RANGE),
            3 => audio::play_tuned("mange", Some(at), 0.6, 1.3, audio::RANGE),
            4 => audio::play_tuned("clic", Some(at), 0.5, 0.7, audio::RANGE),
            5 => audio::play_tuned("pas_herbe", Some(at), 0.6, 1.4, audio::RANGE),
            6 => audio::play_tuned("tanuki", Some(at), 0.8, 1.9, audio::RANGE),
            _ => audio::play_tuned("coup_tissu", Some(at), 0.6, 1.5, audio::RANGE),
        },
        // Le senzankō : il se roule (un cliquetis de plaques), se deroule, perd une ecaille.
        kind::SENZANKO => match pitch {
            0 => audio::play_tuned("coup_bois", Some(at), 0.5, 1.5, audio::RANGE),
            1 => audio::play_tuned("coup_bois", Some(at), 0.4, 1.2, audio::RANGE),
            _ => audio::play_tuned("clic", Some(at), 0.5, 0.8, audio::RANGE),
        },
        // Le koke-shika : on le tond, le bol s'emplit, la foudre change sa couleur.
        kind::KOKE => match pitch {
            0 => audio::play_tuned("coup_tissu", Some(at), 0.8, 1.2, audio::RANGE),
            1 => audio::play_tuned("plouf", Some(at), 0.5, 1.6, audio::RANGE),
            // G7 : il mange une fleur ; il en a deja une, il fume.
            3 => audio::play_tuned("mange", Some(at), 0.6, 0.9, audio::RANGE),
            4 => audio::play_tuned("grincement", Some(at), 0.3, 1.9, audio::RANGE),
            _ => audio::play_tuned("explosion", Some(at), 0.3, 1.8, audio::RANGE),
        },
        // G7 : le kinchaku : un objet y entre, en sort, n'y tient plus ; il se vide devant soi.
        kind::KINCHAKU => match pitch {
            0 => audio::play_tuned("coup_tissu", Some(at), 0.6, 1.3, audio::RANGE),
            1 => audio::play_tuned("coup_tissu", Some(at), 0.6, 0.9, audio::RANGE),
            2 => audio::play_tuned("clic", Some(at), 0.4, 0.6, audio::RANGE),
            _ => audio::play_tuned("coup_tissu", Some(at), 0.5, 1.6, audio::RANGE),
        },
        // G8 : la tete posee sur le taiko lui prete la voix de sa creature.
        kind::HEAD_VOICE => imite(pitch as shared::mobs::Espece, at),
        // G7 : le zabuton se pose, on s'y assied (un souffle d'etoffe), il se defait.
        kind::ZABUTON => match pitch {
            0 => audio::play_tuned("coup_tissu", Some(at), 0.6, 0.8, audio::RANGE),
            1 => audio::play_tuned("coup_tissu", Some(at), 0.5, 0.6, audio::RANGE),
            _ => audio::play_tuned("coup_tissu", Some(at), 0.8, 1.1, audio::RANGE),
        },
        // La komori s'envole : un battement d'ailes.
        kind::KOMORI => audio::play_tuned("coup_tissu", Some(at), 0.3, 1.6, audio::RANGE),
        // Le higuma se dresse et gronde.
        kind::HIGUMA => audio::play_tuned("sanglier", Some(at), 1.0, 0.45, audio::RANGE),
        // Le horagai : son air, entendu de tres loin.
        kind::HORN => audio::play_tuned("yurei", Some(at), 1.0, [0.62, 0.7, 0.78, 0.86, 0.95, 1.05, 1.15, 1.3][(pitch & 7) as usize], 256.0),
        kind::LEVER => audio::play_at("levier", at, 0.8),
        kind::BUTTON => audio::play_at("bouton", at, 0.8),
        kind::PISTON => audio::play_tuned("piston", Some(at), 0.9, if pitch == 0 { 1.0 } else { 0.8 }, audio::RANGE),
        kind::DROPPER => audio::play_at("distributeur", at, 0.8),
        kind::PARRY => audio::play_at("parade", at, 1.0),
        kind::SHIELD_DOWN => audio::play_tuned("parade", Some(at), 1.0, 0.6, audio::RANGE),
        // Le tansu d'akagane (pitch 1 a 4 selon sa patine) grince plus grave et tinte du metal.
        kind::CHEST_OPEN | kind::CHEST_CLOSE => {
            let name = if kind == kind::CHEST_OPEN { "coffre_ouvre" } else { "coffre_ferme" };
            if pitch == 0 {
                audio::play_at(name, at, 0.8);
            } else {
                audio::play_tuned(name, Some(at), 0.8, 0.9 - 0.06 * pitch as f32, audio::RANGE);
                audio::play_tuned("coup_metal", Some(at), 0.35, 1.5 - 0.1 * pitch as f32, audio::RANGE);
            }
        }
        kind::ENCHANT => audio::play_tuned("pieces", Some(at), 1.0, 0.7, audio::RANGE),
        kind::ANVIL => audio::play_tuned("parade", Some(at), 1.0, 0.8, audio::RANGE),
        kind::XP if pitch == 0 => audio::play_tuned("pieces", Some(at), 0.35, 1.6, audio::RANGE),
        // G22 : le gong du palier de cinq niveaux (son volume en centiemes).
        kind::XP => audio::play_tuned("gong", Some(at), pitch as f32 / 100.0, 1.2, audio::RANGE),
        kind::SPLASH => audio::play_at("plouf", at, 0.6),
        kind::FUSE => audio::play_tuned("grincement", Some(at), 0.8, 1.8, audio::RANGE),
        // La tsuna : nouee, detachee, cassee, coupee.
        kind::LEASH => match pitch {
            0 => audio::play_tuned("coup_tissu", Some(at), 0.8, 1.3, audio::RANGE),
            1 => audio::play_tuned("coup_tissu", Some(at), 0.7, 0.9, audio::RANGE),
            2 => audio::play_tuned("casse_tissu", Some(at), 1.0, 1.1, audio::RANGE),
            _ => audio::play_tuned("lame", Some(at), 0.6, 1.7, audio::RANGE),
        },
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_find_their_elevenlabs_family() {
        assert_eq!(famille(SLATE), Some("ardoise"));
        assert_eq!(famille(GRAVEL), Some("gravier"));
        assert_eq!(famille(BAMBOO), Some("bambou"));
        assert_eq!(famille(ROPE_LADDER), Some("echelle_corde"), "les noms sans accents trouvent leur famille");
        // Plus de quatre cents blocs ont leur famille ; les autres gardent le son de leur matiere.
        assert!(shared::blocks::base_ids().filter(|b| famille(*b).is_some()).count() > 400);
    }

    #[test]
    fn every_material_and_voice_has_its_sounds() {
        for b in 1..=ANVIL {
            let (step, hit) = material(b);
            for name in [format!("pas_{step}"), format!("coup_{hit}"), format!("casse_{hit}")] {
                assert!(SFX.contains(&name.as_str()), "{name} n'est pas dans la liste des bruitages");
            }
        }
        for kind in 0..=mk::VILLAGER {
            if let Some((name, _)) = voice(kind, false) {
                assert!(SFX.contains(&name));
            }
        }
        assert_eq!(material(SNOW).0, "neige");
        assert_eq!(material(PLANKS), ("bois", "bois"));
        // La banniere nobori, debout ou au mur, et le metier hataori : du bois.
        assert_eq!((material(shared::dyes::banner(3)), material(shared::dyes::wall_banner(15)), material(LOOM)), (("bois", "bois"), ("bois", "bois"), ("bois", "bois")));
        assert!(voice(mk::CART, false).is_none());
    }

    /// M16 : la liste des sons de la Suisse nomme chaque bete qui a une voix, ses cloches et chaque musique du pays.
    #[test]
    fn aucun_son_de_la_suisse_ne_manque_a_la_liste() {
        let liste = include_str!("../../docs/sons-suisse.md");
        let mut noms: Vec<String> = ["suisse_cloche_grave", "suisse_cloche_aigue", "suisse_boss"].map(String::from).to_vec();
        for e in shared::betes::de(shared::terre::SUISSE).filter(|e| comme(*e).1 > 0.0 && !shared::mobs::is_fish(shared::mobs::base(*e))) {
            let mot = shared::betes::fiche(e).unwrap().mot;
            noms.extend(["cri", "blesse", "mort"].map(|q| format!("suisse_{mot}_{q}")));
        }
        for k in 0..100 {
            for l in -20..20 {
                noms.push(shared::suisse::contrees::theme(shared::gen::Seed::current(2026), k * 256 - 12_800, l * 320).to_string());
            }
        }
        noms.sort();
        noms.dedup();
        let manque: Vec<&String> = noms.iter().filter(|n| !liste.contains(&format!("`{n}`"))).collect();
        assert!(noms.len() > 60 && manque.is_empty(), "{manque:?}");
    }
}
