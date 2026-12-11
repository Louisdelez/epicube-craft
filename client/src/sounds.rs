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

/// La famille de son ElevenLabs d'un bloc, d'apres son nom (« Marches d'ardoise polie » : « ardoise polie »).
fn famille(b: B) -> Option<&'static str> {
    thread_local! {
        static VU: std::cell::RefCell<std::collections::HashMap<B, Option<&'static str>>> = Default::default();
    }
    if let Some(f) = VU.with(|v| v.borrow().get(&b).copied()) {
        return f;
    }
    // Les noms s'ecrivent parfois sans accents (« Echelle de corde ») : on compare sans eux.
    let plat = |s: &str| -> String {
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
    };
    let nom = plat(&shared::items::name(b as shared::items::Id));
    let mot = |k: &str| {
        nom.match_indices(k).any(|(i, _)| {
            let avant = nom[..i].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
            let apres = nom[i + k.len()..].chars().next().is_none_or(|c| !c.is_alphanumeric());
            avant && apres
        })
    };
    // Les familles nommees d'abord, puis les essences de bois qui ont leur son (le sakura, les bois de Yomi).
    const ESSENCES: &[(&str, &str)] = &[("sakura", "bois_de_sakura"), ("kurenai", "bois_de_yomi"), ("asagi", "bois_de_yomi")];
    let f = sonotheque::BLOCS.iter().chain(ESSENCES).find(|(k, _)| mot(&plat(k))).map(|(_, v)| *v);
    VU.with(|v| v.borrow_mut().insert(b, f));
    f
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

/// Voix d'une creature, et la hauteur a laquelle elle la pousse.
pub fn voice(kind: u8, baby: bool) -> Option<(&'static str, f32)> {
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

/// Une creature donne de la voix. `stress` : 0 au repos, 1 blessee, 2 mourante.
/// Le son ElevenLabs d'une creature : 0 son cri, 1 sa blessure, 2 sa mort ; celui des petits s'ils en ont un.
fn cri(kind: u8, baby: bool, stress: u8) -> Option<(&'static str, f32)> {
    let i = stress.min(2) as usize;
    let trouve = |t: &[(u8, [&'static str; 4])]| t.iter().find(|(k, _)| *k == kind).map(|(_, s)| s[i]).filter(|n| !n.is_empty() && audio::has(n));
    if baby {
        if let Some(n) = trouve(sonotheque::PETITS) {
            return Some((n, 1.0));
        }
    }
    trouve(sonotheque::MOBS).map(|n| (n, if baby { 1.35 } else { 1.0 }))
}

pub fn speak(kind: u8, baby: bool, at: Vec3, stress: u8) {
    if let Some((name, pitch)) = cri(kind, baby, stress) {
        let (vol, range) = match stress {
            0 => (0.7, 18.0),
            1 => (0.9, 24.0),
            _ => (1.0, 28.0),
        };
        let range = if kind == mk::WYRM { 90.0 } else { range };
        let cat = if shared::mobs::hostile(kind) { audio::Cat::Hostile } else { audio::Cat::Neutral };
        let mut who = shared::mobs::label(kind);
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
    if let Some((name, pitch)) = voice(kind, baby) {
        let (vol, bend, range) = match stress {
            0 => (0.55, 1.0, 18.0),
            1 => (0.9, 1.18, 24.0),
            _ => (1.0, 0.72, 28.0),
        };
        // Le dragon s'entend de tres loin.
        let range = if kind == mk::WYRM { 90.0 } else { range };
        let cat = if shared::mobs::hostile(kind) { audio::Cat::Hostile } else { audio::Cat::Neutral };
        let mut who = shared::mobs::label(kind);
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
/// Le son ElevenLabs d'un bruit du serveur, quand il a ete genere : (nom, volume, portee).
fn mecanisme(kind: u8, pitch: u8) -> Option<(String, f32, f32)> {
    let r = audio::RANGE;
    let (nom, vol, range): (String, f32, f32) = match kind {
        kind::DOOR => {
            let o = if pitch & 1 == 1 { "ouvre" } else { "ferme" };
            let (trappe, kido) = (pitch & 8 != 0, pitch & 16 != 0);
            let nom = match ((pitch >> 1) & 3, trappe, kido) {
                (0, _, true) => format!("kido_hinoki_{o}"),
                (0, true, _) => format!("agebuta_hinoki_{o}"),
                (0, ..) => format!("fusuma_{o}"),
                (1, true, _) => format!("trappe_kura_{o}"),
                (1, ..) => format!("porte_kura_{o}"),
                (_, true, _) => format!("trappe_akagane_{o}"),
                _ => format!("porte_akagane_{o}"),
            };
            (nom, 0.8, r)
        }
        kind::LEVER => ("levier_bambou_clic".into(), 0.8, r),
        kind::BUTTON => ("sceau_hinoki_enfonce".into(), 0.8, r),
        kind::PISTON => (if pitch == 0 { "poussoir_karakuri_pousse" } else { "poussoir_karakuri_rentre" }.into(), 0.9, r),
        kind::DROPPER => ("lanceur_karakuri_ejecte".into(), 0.8, r),
        kind::CHEST_OPEN | kind::CHEST_CLOSE => {
            let o = if kind == kind::CHEST_OPEN { "ouvre" } else { "ferme" };
            // Le tansu d'akagane selon sa patine (1 a 4).
            let nom = match pitch {
                0 => format!("tansu_{o}"),
                1 | 2 => format!("tansu_akagane_{o}"),
                3 => format!("tansu_akagane_patine_{o}"),
                _ => format!("tansu_akagane_vert_{o}"),
            };
            (nom, 0.8, r)
        }
        kind::BULB => (if pitch == 1 { "ampoule_akagane_allume" } else { "ampoule_akagane_eteint" }.into(), 0.7, r),
        kind::ENCHANT => ("autel_enchante".into(), 0.9, r),
        kind::ANVIL => ("enclume_forge".into(), 0.9, r),
        kind::BONSHO => ("bonsho_frappe".into(), 1.0, r * 2.0),
        kind::SUISHO if pitch == 0 => ("suisho_carillonne".into(), 0.6, r),
        kind::KAIMEN => (if pitch == 0 { "kaimen_absorbe" } else { "kaimen_seche" }.into(), 0.8, r),
        kind::GLYCINE => (if pitch == 0 { "glycine_pousse" } else { "glycine_fane" }.into(), 0.7, r),
        kind::MIMI => (if pitch == 0 { "mimi_goke_tressaille" } else { "mimi_goke_se_calme" }.into(), 0.7, r),
        kind::SAKEBI if pitch < 4 => ("sakebi_goke_hurle".into(), if pitch == 0 { 0.9 } else { 0.5 }, r * 2.0),
        kind::GOKE if pitch < 2 => (if pitch == 0 { "sasayaki_goke_s_etend" } else { "haha_goke_eclot" }.into(), 0.6, r),
        kind::KANJU => (["kanju_eveil", "kanju_sommeil", "kanju_frappe", "kanju_pulse_courte"][pitch.min(3) as usize].into(), 0.7, r),
        kind::HANIWA => (match pitch {
            0 => "haniwa_pleine",
            65 => "haniwa_brisee",
            _ => "haniwa_remplie",
        }
        .into(), 0.7, r * 0.6),
        kind::TAMASHII if (2..=4).contains(&pitch) => (["toro_rappel_charge", "toro_rappel_lie", "toro_rappel_epuise"][pitch as usize - 2].into(), 0.8, r),
        _ => return None,
    };
    audio::has(&nom).then_some((nom, vol, range))
}

pub fn server(kind: u8, pitch: u8, at: Vec3) {
    if let Some((nom, vol, range)) = mecanisme(kind, pitch) {
        audio::play_tuned(&nom, Some(at), vol, 1.0, range);
        return;
    }
    match kind {
        kind::DRUM => audio::drum(pitch, at),
        k if (kind::NOTE..kind::NOTE + 20).contains(&k) => audio::note(k - kind::NOTE, pitch, at),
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
                if let Some((name, tone)) = voice(p - 16, false) {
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
        kind::HEAD_VOICE => speak(pitch, false, at, 0),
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
}
