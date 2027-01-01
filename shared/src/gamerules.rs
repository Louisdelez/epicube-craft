//! Les regles de jeu, comme les « game rules » de Minecraft 26.3 : leur nom (francais, et le nom anglais de
//! Minecraft accepte aussi), leur valeur par defaut, et ce qu'elles reglent. On les change avec `/regle`.
//!
//! Certaines attendent encore ce qu'elles reglent (les raids, le gardien, les blocs de commande...) : elles
//! se gardent deja, et prendront effet avec lui.

/// Une regle : un interrupteur, ou un nombre.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Bool,
    Int { min: i32, max: i32 },
    /// L'echelle du temps, en centiemes : « 1.5 » se garde 150 (voir `temps`).
    Echelle,
}

pub struct Def {
    pub key: &'static str,
    /// Le nom de Minecraft.
    pub en: &'static str,
    pub kind: Kind,
    pub default: i32,
    pub help: &'static str,
}

const fn b(key: &'static str, en: &'static str, default: bool, help: &'static str) -> Def {
    Def { key, en, kind: Kind::Bool, default: default as i32, help }
}

const fn n(key: &'static str, en: &'static str, default: i32, min: i32, max: i32, help: &'static str) -> Def {
    Def { key, en, kind: Kind::Int { min, max }, default, help }
}

pub const ADVANCE_TIME: usize = 0;
pub const ADVANCE_WEATHER: usize = 1;
pub const ALLOW_ENTERING_YOMI: usize = 2;
pub const BLOCK_DROPS: usize = 3;
pub const BLOCK_EXPLOSION_DROP_DECAY: usize = 4;
pub const COMMAND_BLOCK_OUTPUT: usize = 5;
pub const COMMAND_BLOCKS_WORK: usize = 6;
pub const DROWNING_DAMAGE: usize = 7;
pub const ELYTRA_MOVEMENT_CHECK: usize = 8;
pub const PEARLS_VANISH_ON_DEATH: usize = 9;
pub const ENTITY_DROPS: usize = 10;
pub const FALL_DAMAGE: usize = 11;
pub const FIRE_DAMAGE: usize = 12;
pub const FIRE_SPREAD_RADIUS: usize = 13;
pub const FORGIVE_DEAD_PLAYERS: usize = 14;
pub const FREEZE_DAMAGE: usize = 15;
pub const GLOBAL_SOUND_EVENTS: usize = 16;
pub const IMMEDIATE_RESPAWN: usize = 17;
pub const KEEP_INVENTORY: usize = 18;
pub const LIMITED_CRAFTING: usize = 19;
pub const LOCATOR_BAR: usize = 20;
pub const LOG_ADMIN_COMMANDS: usize = 21;
pub const MAX_BLOCK_MODIFICATIONS: usize = 22;
pub const MAX_COMMAND_FORKS: usize = 23;
pub const MAX_COMMAND_SEQUENCE: usize = 24;
pub const MAX_ENTITY_CRAMMING: usize = 25;
pub const MAX_MINECART_SPEED: usize = 26;
pub const MAX_SNOW_HEIGHT: usize = 27;
pub const MOB_DROPS: usize = 28;
pub const MOB_EXPLOSION_DROP_DECAY: usize = 29;
pub const MOB_GRIEFING: usize = 30;
pub const NATURAL_REGENERATION: usize = 31;
pub const PLAYER_MOVEMENT_CHECK: usize = 32;
pub const PORTAL_CREATIVE_DELAY: usize = 33;
pub const PORTAL_DEFAULT_DELAY: usize = 34;
pub const SLEEPING_PERCENTAGE: usize = 35;
pub const PROJECTILES_BREAK_BLOCKS: usize = 36;
pub const PVP: usize = 37;
pub const RAIDS: usize = 38;
pub const RANDOM_TICK_SPEED: usize = 39;
pub const REDUCED_DEBUG_INFO: usize = 40;
pub const RESPAWN_RADIUS: usize = 41;
pub const SEND_COMMAND_FEEDBACK: usize = 42;
pub const SHOW_ADVANCEMENT_MESSAGES: usize = 43;
pub const SHOW_DEATH_MESSAGES: usize = 44;
pub const SPAWN_MOBS: usize = 45;
pub const SPAWN_MONSTERS: usize = 46;
pub const SPAWN_PATROLS: usize = 47;
pub const SPAWN_PHANTOMS: usize = 48;
pub const SPAWN_WANDERING_TRADERS: usize = 49;
pub const SPAWN_WARDENS: usize = 50;
pub const SPAWNER_BLOCKS_WORK: usize = 51;
pub const SPECTATORS_GENERATE_CHUNKS: usize = 52;
pub const TNT_EXPLODES: usize = 53;
pub const TNT_EXPLOSION_DROP_DECAY: usize = 54;
pub const UNIVERSAL_ANGER: usize = 55;
pub const SPAWN_CHUNK_RADIUS: usize = 56;
pub const SPREAD_VINES: usize = 57;
/// Epicube : les extensions des joueurs peuvent agir et tricher (`docs/plan-extensions.md`, vague 5).
pub const CLIENT_EXTENSION_ACTIONS: usize = 58;
/// Epicube : les tornades d'Amerique et les avalanches de Suisse cassent aussi ce que les joueurs batissent (`docs/plan-usa/03-terre.md`, `docs/plan-suisse/02-terre.md`).
pub const TEMPETES: usize = 59;
/// Epicube : combien de fois plus vite que le vrai temps le monde va, en centiemes ; 100, le temps reel (`docs/plan-temps.md`).
pub const ECHELLE_DU_TEMPS: usize = 60;
/// Epicube : les cultures suivent les vraies lois du vivant (`docs/plan-science/08-vivant.md`).
pub const VRAI_VIVANT: usize = 61;
/// Epicube : les journees qu'une plante ou une bete vit pendant un jour du monde ; 1, la realite.
pub const RYTHME_DU_VIVANT: usize = 62;
/// Epicube : le corps du joueur suit les vraies lois : energie, eau, vitamines, chaleur.
pub const VRAI_CORPS: usize = 63;
/// Epicube : la viande, le lait, le pain et les fruits se gatent, selon le chaud et le froid.
pub const VIVRES_PERISSABLES: usize = 64;
/// Epicube : le monde vit pendant que la partie est fermee, au temps reel (`docs/plan-temps.md`).
pub const VIE_HORS_JEU: usize = 65;
/// Epicube : le corps du joueur a une vraie place et une vraie force (`docs/plan-portage.md`).
pub const VRAI_SAC: usize = 66;
/// Epicube : les gestes sont vrais : ni tronc ni roche a mains nues, l'arbre coupe tombe entier, tout feu nait d'une flamme et mange son
/// bois, le courant blesse (`docs/plan-realisme.md`).
pub const VRAIS_GESTES: usize = 67;
pub const COUNT: usize = 68;

pub const DEFS: [Def; COUNT] = [
    b("cycle_du_jour", "advance_time", true, "Le soleil avance"),
    b("cycle_meteo", "advance_weather", true, "La meteo change d'elle-meme"),
    b("entree_dans_yomi", "allow_entering_nether_using_portals", true, "Les torii menent a Yomi"),
    b("butin_des_blocs", "block_drops", true, "Un bloc casse laisse son objet"),
    b("perte_explosion_blocs", "block_explosion_drop_decay", true, "Une explosion de bloc (futon hors de la surface) perd une part de son butin"),
    b("sortie_blocs_de_commande", "command_block_output", true, "Les blocs de commande disent ce qu'ils font"),
    b("blocs_de_commande_actifs", "command_blocks_work", true, "Les blocs de commande obeissent"),
    b("degats_de_noyade", "drowning_damage", true, "On se noie"),
    b("controle_du_vol_plane", "elytra_movement_check", true, "Le serveur surveille le vol de la robe hagoromo"),
    b("perles_perdues_a_la_mort", "ender_pearls_vanish_on_death", true, "Les perles lancees disparaissent quand leur lanceur meurt"),
    b("butin_des_entites", "entity_drops", true, "Chariots et objets d'entites tombent quand on les casse"),
    b("degats_de_chute", "fall_damage", true, "Les chutes blessent"),
    b("degats_du_feu", "fire_damage", true, "Le feu et la lave brulent"),
    n("rayon_du_feu", "fire_spread_radius_around_player", 128, -1, 4096, "Le feu ne se propage qu'a ce nombre de blocs d'un joueur (-1 : partout)"),
    b("pardon_des_morts", "forgive_dead_players", true, "Les creatures oublient un joueur mort"),
    b("degats_du_gel", "freeze_damage", true, "Le gel blesse"),
    b("sons_pour_tous", "global_sound_events", true, "Certains sons s'entendent de partout"),
    b("reapparition_immediate", "immediate_respawn", false, "On reapparait sans attendre"),
    b("garder_inventaire", "keep_inventory", false, "On garde ses objets et son experience a la mort"),
    b("fabrication_limitee", "limited_crafting", false, "On ne fabrique que les objets du jeu, d'après leur schéma"),
    b("barre_de_reperage", "locator_bar", true, "La barre de reperage montre les autres joueurs"),
    b("journal_des_commandes", "log_admin_commands", true, "Les commandes des administrateurs sont notees"),
    n("blocs_par_commande", "max_block_modifications", 32768, 1, 1_000_000, "Blocs qu'une commande (/remplir, /cloner) change au plus"),
    n("embranchements_max", "max_command_forks", 65536, 0, 1_000_000, "Embranchements d'une fonction de commandes"),
    n("longueur_max_commandes", "max_command_sequence_length", 65536, 0, 1_000_000, "Commandes d'une fonction"),
    n("entassement_max", "max_entity_cramming", 24, 0, 1000, "Creatures entassees au-dela desquelles elles s'etouffent"),
    n("vitesse_max_chariot", "max_minecart_speed", 8, 1, 1000, "Vitesse du chariot daihachi, en blocs par seconde"),
    n("hauteur_max_neige", "max_snow_accumulation_height", 1, 0, 8, "Couches de neige qu'une averse empile"),
    b("butin_des_creatures", "mob_drops", true, "Les creatures laissent leur butin"),
    b("perte_explosion_creatures", "mob_explosion_drop_decay", true, "Une explosion de creature perd une part de son butin"),
    b("degats_des_creatures", "mob_griefing", true, "Les creatures abiment le monde (explosions, oni qui ramassent...)"),
    b("regeneration_naturelle", "natural_health_regeneration", true, "On regagne de la vie le ventre plein"),
    b("controle_des_deplacements", "player_movement_check", true, "Le serveur surveille les deplacements"),
    n("delai_torii_creatif", "players_nether_portal_creative_delay", 0, 0, 1_000_000, "Ticks dans un torii avant le voyage, en creatif"),
    n("delai_torii", "players_nether_portal_default_delay", 80, 0, 1_000_000, "Ticks dans un torii avant le voyage"),
    n("pourcentage_dormeurs", "players_sleeping_percentage", 100, 0, 101, "Part des joueurs qui doivent dormir pour que la nuit passe (101 : la nuit ne passe jamais)"),
    b("projectiles_casseurs", "projectiles_can_break_blocks", true, "Les projectiles cassent ce qui est fragile"),
    b("combat_entre_joueurs", "pvp", true, "Les joueurs peuvent se battre"),
    b("raids", "raids", true, "Les raids peuvent avoir lieu"),
    n("vitesse_des_ticks_au_hasard", "random_tick_speed", 3, 0, 4096, "Ticks au hasard par section de 16 blocs et par tick"),
    b("informations_reduites", "reduced_debug_info", false, "L'ecran d'informations (F3) en dit moins"),
    n("rayon_apparition", "respawn_radius", 10, 0, 1000, "Rayon autour du point d'apparition ou l'on reapparait"),
    b("retour_des_commandes", "send_command_feedback", true, "Les commandes disent ce qu'elles ont fait"),
    b("messages_de_progres", "show_advancement_messages", true, "Les progres s'annoncent dans le chat"),
    b("messages_de_mort", "show_death_messages", true, "Les morts s'annoncent dans le chat"),
    b("apparition_des_creatures", "spawn_mobs", true, "Les creatures apparaissent d'elles-memes"),
    b("apparition_des_monstres", "spawn_monsters", true, "Les monstres apparaissent d'eux-memes"),
    b("apparition_des_patrouilles", "spawn_patrols", true, "Des patrouilles parcourent le pays"),
    b("apparition_des_fantomes", "spawn_phantoms", true, "Les fantomes visitent qui ne dort pas"),
    b("apparition_des_marchands", "spawn_wandering_traders", true, "Des marchands ambulants passent"),
    b("apparition_des_gardiens", "spawn_wardens", true, "Le gardien des profondeurs peut surgir"),
    b("steles_actives", "spawner_blocks_work", true, "Les steles maudites font surgir leurs creatures"),
    b("spectateurs_explorent", "spectators_generate_chunks", true, "Les spectateurs font naitre le terrain"),
    b("explosifs_actifs", "tnt_explodes", true, "Les explosifs explosent"),
    b("perte_explosion_explosifs", "tnt_explosion_drop_decay", false, "Une explosion d'explosif perd une part de son butin"),
    b("colere_universelle", "universal_anger", false, "Une creature provoquee s'en prend a tous les joueurs"),
    n("rayon_des_chunks_d_apparition", "spawn_chunk_radius", 2, 0, 32, "Chunks gardes charges autour du point d'apparition"),
    b("pousse_lianes", "spread_vines", true, "Les lianes tsuta s'etendent d'elles-memes"),
    b("extensions_agissantes", "client_extension_actions", true, "Les extensions des joueurs peuvent agir (trier, poser, pecher...) et celles qui trichent marchent"),
    b("tempetes_destructrices", "destructive_storms", false, "Les tornades d'Amerique et les avalanches de Suisse cassent aussi ce que les joueurs batissent"),
    Def { key: "echelle_du_temps", en: "time_scale", kind: Kind::Echelle, default: crate::temps::REEL, help: "Combien de fois plus vite que le vrai temps va le monde : 1, le temps reel ; 1.5, 2, 3, 4... jusqu'a 1440" },
    b("vrai_vivant", "real_biology", true, "Les cultures poussent selon la vraie terre, le vrai climat et les vraies lois du vivant"),
    n("rythme_du_vivant", "growth_days_per_day", 1, 1, 30, "Les journees que les plantes et les betes vivent en un jour du monde (1 : la realite)"),
    b("vrai_corps", "real_body", true, "Le corps du joueur suit les vraies lois : la faim, la soif, les vitamines, le chaud et le froid"),
    b("vivres_perissables", "food_spoilage", true, "Les vivres se gatent, d'autant plus vite qu'il fait chaud"),
    b("vie_hors_jeu", "world_lives_when_closed", true, "Le monde vit pendant que la partie est fermee : a la reouverture, le vrai temps a passe"),
    b("vrai_sac", "real_bag", true, "Le sac a une vraie place et un vrai poids : ce qui est trop lourd se porte par morceaux"),
    b("vrais_gestes", "real_gestures", true, "Ni tronc ni roche a mains nues, l'arbre coupe tombe entier, tout feu nait d'une flamme et mange son bois, le courant blesse"),
];

/// Une regle par son nom francais, son nom de Minecraft, ou l'ancien nom de Minecraft en chameau.
pub fn find(word: &str) -> Option<usize> {
    let w = word.to_ascii_lowercase();
    DEFS.iter().position(|d| d.key == w || d.en == w || d.en.replace('_', "") == w.replace('_', ""))
}

/// Les valeurs de toutes les regles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameRules(pub [i32; COUNT]);

impl Default for GameRules {
    fn default() -> Self {
        GameRules(std::array::from_fn(|i| DEFS[i].default))
    }
}

impl GameRules {
    pub fn on(&self, rule: usize) -> bool {
        self.0[rule] != 0
    }

    pub fn get(&self, rule: usize) -> i32 {
        self.0[rule]
    }

    /// Change une regle d'apres un mot (« vrai », « faux », un nombre). Renvoie la valeur retenue.
    pub fn set(&mut self, rule: usize, word: &str) -> Result<i32, String> {
        let d = &DEFS[rule];
        let v = match d.kind {
            Kind::Bool => match word.to_ascii_lowercase().as_str() {
                "vrai" | "true" | "oui" | "1" => 1,
                "faux" | "false" | "non" | "0" => 0,
                _ => return Err(format!("{} attend vrai ou faux", d.key)),
            },
            Kind::Int { min, max } => {
                let n: i32 = word.parse().map_err(|_| format!("{} attend un nombre", d.key))?;
                if !(min..=max).contains(&n) {
                    return Err(format!("{} va de {min} a {max}", d.key));
                }
                n
            }
            Kind::Echelle => crate::temps::lire(word).ok_or_else(|| format!("{} attend un nombre de 1 a 1440 (1 : le temps reel ; 1.5, 2, 3, 4...)", d.key))?,
        };
        self.0[rule] = v;
        Ok(v)
    }

    /// La valeur telle qu'on l'ecrit.
    pub fn show(&self, rule: usize) -> String {
        match DEFS[rule].kind {
            Kind::Bool => if self.on(rule) { "vrai" } else { "faux" }.to_string(),
            Kind::Int { .. } => self.0[rule].to_string(),
            Kind::Echelle => crate::temps::nombre(self.0[rule]),
        }
    }

    /// Combien de secondes du monde passent en une vraie seconde.
    pub fn echelle(&self) -> f64 {
        self.0[ECHELLE_DU_TEMPS].clamp(crate::temps::REEL, crate::temps::PLUS_VITE) as f64 / 100.0
    }

    /// Les regles qui ne sont pas a leur valeur par defaut, une par ligne (« cle=valeur »).
    pub fn to_text(&self) -> String {
        (0..COUNT).filter(|i| self.0[*i] != DEFS[*i].default).map(|i| {
            let v = if matches!(DEFS[i].kind, Kind::Echelle) { self.show(i) } else { self.0[i].to_string() };
            format!("{}={v}\n", DEFS[i].key)
        }).collect()
    }

    pub fn from_text(text: &str) -> GameRules {
        let mut r = GameRules::default();
        for line in text.lines() {
            if let Some((k, v)) = line.split_once('=') {
                let (k, v) = (k.trim(), v.trim());
                // Un monde d'avant l'echelle disait les minutes de son jour.
                if let (true, Ok(m)) = (matches!(k, "duree_du_jour" | "day_length_minutes"), v.parse::<i32>()) {
                    r.0[ECHELLE_DU_TEMPS] = crate::temps::PLUS_VITE / m.clamp(1, 1440);
                    continue;
                }
                match find(k) {
                    Some(i) if matches!(DEFS[i].kind, Kind::Echelle) => r.0[i] = crate::temps::lire(v).unwrap_or(DEFS[i].default),
                    Some(i) => r.0[i] = v.parse::<i32>().unwrap_or(r.0[i]),
                    None => {}
                }
            }
        }
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sixty_rules_with_minecraft_defaults() {
        assert_eq!(DEFS.len(), 68);
        assert!(GameRules::default().on(VRAI_SAC) && find("real_bag") == Some(VRAI_SAC));
        assert!(GameRules::default().on(VRAI_CORPS) && find("vrai_corps") == Some(VRAI_CORPS));
        assert!(GameRules::default().get(RYTHME_DU_VIVANT) == 1 && find("rythme_du_vivant") == Some(RYTHME_DU_VIVANT), "la realite, sauf demande");
        assert!(GameRules::default().on(SPREAD_VINES) && find("spread_vines") == Some(SPREAD_VINES));
        assert!(GameRules::default().on(VRAI_VIVANT) && find("vrai_vivant") == Some(VRAI_VIVANT) && find("real_biology") == Some(VRAI_VIVANT));
        let r = GameRules::default();
        assert!(r.on(ADVANCE_TIME) && !r.on(KEEP_INVENTORY) && r.on(PVP));
        assert_eq!((r.get(RANDOM_TICK_SPEED), r.get(SLEEPING_PERCENTAGE), r.get(RESPAWN_RADIUS), r.get(FIRE_SPREAD_RADIUS)), (3, 100, 10, 128));
        assert_eq!(find("keepInventory"), Some(KEEP_INVENTORY));
        assert_eq!(find("keep_inventory"), Some(KEEP_INVENTORY));
        assert_eq!(find("garder_inventaire"), Some(KEEP_INVENTORY));
        let mut r = r;
        assert_eq!(r.set(KEEP_INVENTORY, "vrai"), Ok(1));
        assert!(r.set(SLEEPING_PERCENTAGE, "150").is_err());
        assert_eq!(GameRules::from_text(&r.to_text()), r);
        // L'echelle du temps : le reel sans rien dire, des demis, et les vieux mondes qui comptaient les minutes d'un jour.
        assert_eq!((GameRules::default().echelle(), GameRules::default().on(VIE_HORS_JEU)), (1.0, true));
        assert_eq!((r.set(ECHELLE_DU_TEMPS, "x1,5"), r.echelle(), r.show(ECHELLE_DU_TEMPS)), (Ok(150), 1.5, "1.5".to_string()));
        assert!(r.set(ECHELLE_DU_TEMPS, "0.5").is_err() && r.to_text().contains("echelle_du_temps=1.5"));
        assert_eq!(GameRules::from_text(&r.to_text()), r);
        for (vieux, e) in [("duree_du_jour=10", 144.0), ("duree_du_jour=1440", 1.0), ("duree_du_jour=20", 72.0), ("cycle_du_jour=1", 1.0)] {
            assert_eq!(GameRules::from_text(vieux).echelle(), e, "{vieux}");
        }
        // Les noms sont tous differents, en francais comme en anglais.
        let keys: std::collections::HashSet<&str> = DEFS.iter().map(|d| d.key).collect();
        let ens: std::collections::HashSet<&str> = DEFS.iter().map(|d| d.en).collect();
        assert_eq!((keys.len(), ens.len()), (COUNT, COUNT));
    }
}
