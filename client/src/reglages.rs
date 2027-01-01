//! Les reglages d'une partie : la page sous la roue dentee de l'ecran Jouer, a cote du « + ». Tout ce que l'hote
//! choisit avant d'ouvrir une partie, en interrupteurs, nombres et choix (comme les reglages d'un serveur Discord) :
//! - le monde : graine, type, pays, couches d'un tatami, bordure ;
//! - la partie : nom, annonce, places, mode de jeu, difficulte, extreme, inactivite ;
//! - les permissions : triche, vol, difficulte, construction, protection du point d'apparition, liste blanche,
//!   operateurs, et chaque commande de triche donnee a tous, une par une ;
//! - les 60 regles du jeu de Minecraft, rangees par theme ;
//! - les reglages du mode de jeu (et, en survie et en creatif, ceux des mods installes), declares dans leur mod.json.
//!
//! Chaque mode garde les siens dans `saves/.reglages/<mode>/` (les memes fichiers qu'un monde) ; ils s'ecrivent dans
//! le monde d'une partie neuve juste avant qu'elle demarre (`apply`), ou le serveur les lit comme les siens.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use shared::gamerules::{self, GameRules, Kind};
use shared::permissions::Perms;
use shared::rules::Rules;
use shared::temps;

use crate::modes::Mode;

/// Les reglages choisis pour les parties d'un mode.
#[derive(Clone, Debug, PartialEq)]
pub struct Reglages {
    pub name: String,
    pub seed: String,
    /// Le type d'un monde neuf (`shared::sekai`), pour les modes qui gardent leur monde.
    pub kind: u8,
    /// Le pays ou la partie commence ; None : tire au hasard parmi ceux ou l'on peut vivre.
    pub depart: Option<shared::terre::Terre>,
    /// Une partie qui commence sur la Terre a 1:1 : chacun y choisit son lieu sur la carte du monde, ou nait au hasard.
    pub lieu: u8,
    /// G15 : la contree du monde d'un seul biome (rang dans `shared::pays::ALL`).
    pub pays: u8,
    /// G71 : le texte des couches d'un monde tatami personnalise (vide : le prereglage tel quel).
    pub flat: String,
    /// La largeur de la bordure du monde, en blocs ; 0 : celle d'origine (immense).
    pub border: u32,
    /// Places ; 0 : celles que propose le mode.
    pub places: u16,
    /// Minutes d'inactivite avant l'expulsion ; 0 : jamais.
    pub idle: u32,
    pub rules: Rules,
    pub game: GameRules,
    pub perms: Perms,
    pub whitelist_on: bool,
    /// Les noms, separes par des virgules.
    pub whitelist: String,
    pub ops: String,
    /// Par mod, ses reglages changes (cle, valeur) ; une valeur absente est celle par defaut.
    pub mods: BTreeMap<String, BTreeMap<String, String>>,
}

/// Les rubriques de la page, dans l'ordre de la colonne de gauche. Les mods suivent.
pub const CATS: [&str; 10] = ["Monde", "Partie", "Permissions", "Commandes pour tous", "Joueurs", "Dégâts", "Créatures", "Monde vivant", "Butin et explosions", "Commandes et contrôles"];
const WORLD: usize = 0;
const PARTY: usize = 1;
const PERMS: usize = 2;
const COMMANDS: usize = 3;

/// Les regles du jeu : leur rubrique, leur nom et ce qu'elles font, par cle.
const GAME: [(&str, usize, &str, &str); gamerules::COUNT] = [
    ("cycle_du_jour", 7, "Cycle du jour et de la nuit", "Le soleil avance ; sinon l'heure reste figée."),
    ("cycle_meteo", 7, "Météo qui change", "La pluie et l'orage vont et viennent d'eux-mêmes."),
    ("entree_dans_yomi", 7, "Les torii mènent au Yomi", "Passer un torii allumé emmène dans le Yomi."),
    ("butin_des_blocs", 8, "Les blocs cassés donnent leur objet", "Un bloc cassé laisse tomber ce qu'il donne."),
    ("perte_explosion_blocs", 8, "Explosions de blocs : butin perdu", "Une partie de ce qu'un bloc fait exploser se perd."),
    ("sortie_blocs_de_commande", 9, "Les blocs de commande parlent", "Ils écrivent dans le chat ce qu'ils font."),
    ("blocs_de_commande_actifs", 9, "Blocs de commande actifs", "Les blocs de commande obéissent au courant."),
    ("degats_de_noyade", 5, "Noyade", "Rester sous l'eau sans air fait perdre de la vie."),
    ("controle_du_vol_plane", 9, "Contrôle du vol plané", "Le serveur vérifie la vitesse en robe de plumes."),
    ("perles_perdues_a_la_mort", 4, "Perles lancées perdues à la mort", "Les perles encore en vol disparaissent quand on meurt."),
    ("butin_des_entites", 8, "Les objets posés donnent leur objet", "Chariots, cadres, bateaux… laissent leur objet."),
    ("degats_de_chute", 5, "Chutes", "Tomber de haut fait perdre de la vie."),
    ("degats_du_feu", 5, "Feu et lave", "Brûler fait perdre de la vie."),
    ("rayon_du_feu", 7, "Rayon où le feu se propage", "Autour des joueurs ; -1, partout ; 0, nulle part."),
    ("pardon_des_morts", 6, "Les créatures pardonnent aux morts", "Une créature en colère oublie un joueur mort."),
    ("degats_du_gel", 5, "Gel", "La neige poudreuse fait geler et perdre de la vie."),
    ("sons_pour_tous", 7, "Certains sons s'entendent partout", "Les grands événements s'entendent de tout le monde."),
    ("reapparition_immediate", 4, "Réapparition immédiate", "On revient aussitôt, sans l'écran de mort."),
    ("garder_inventaire", 4, "Garder son inventaire à la mort", "On garde ses objets et son expérience en mourant."),
    ("fabrication_limitee", 4, "Fabriquer selon les schémas", "Seuls les objets du jeu se fabriquent, d'après leur schéma : pas de formes libres."),
    ("barre_de_reperage", 4, "Barre de repérage", "La barre qui montre la direction des autres joueurs."),
    ("journal_des_commandes", 9, "Annoncer les commandes aux opérateurs", "Les opérateurs voient les commandes des autres."),
    ("blocs_par_commande", 9, "Blocs changés par commande", "Le plus de blocs qu'une commande peut changer."),
    ("embranchements_max", 9, "Embranchements d'une commande", "Le plus de branches qu'une commande peut ouvrir."),
    ("longueur_max_commandes", 9, "Longueur d'une suite de commandes", "Le plus de commandes enchaînées d'un coup."),
    ("entassement_max", 6, "Entassement avant d'étouffer", "Créatures serrées au même endroit avant d'avoir mal."),
    ("vitesse_max_chariot", 7, "Vitesse des chariots", "La vitesse la plus haute d'un chariot sur rails."),
    ("hauteur_max_neige", 7, "Hauteur de la neige", "Couches de neige que la neige qui tombe empile."),
    ("butin_des_creatures", 8, "Les créatures donnent leur butin", "Une créature tuée laisse tomber son butin."),
    ("perte_explosion_creatures", 8, "Explosions de créatures : butin perdu", "Une partie de ce qu'une créature fait exploser se perd."),
    ("degats_des_creatures", 6, "Les créatures abîment le monde", "Explosions, portes cassées, cultures piétinées…"),
    ("regeneration_naturelle", 4, "La vie remonte toute seule", "Rassasié, on retrouve sa vie peu à peu."),
    ("controle_des_deplacements", 9, "Contrôle des déplacements", "Le serveur vérifie que personne ne va trop vite."),
    ("delai_torii_creatif", 7, "Attente au torii en créatif", "Ticks à passer dans un torii avant de le franchir."),
    ("delai_torii", 7, "Attente au torii", "Ticks à passer dans un torii avant de le franchir."),
    ("pourcentage_dormeurs", 4, "Dormeurs pour passer la nuit", "La part des joueurs qui doivent dormir."),
    ("projectiles_casseurs", 7, "Les projectiles cassent des blocs", "Flèches et boules de feu brisent ce qu'elles touchent."),
    ("combat_entre_joueurs", 4, "Combat entre joueurs", "Les joueurs peuvent se blesser entre eux."),
    ("raids", 6, "Raids", "Les pillards attaquent les villages."),
    ("vitesse_des_ticks_au_hasard", 7, "Vitesse de pousse", "Ticks au hasard par section : plantes, feu, glace…"),
    ("informations_reduites", 4, "Écran F3 réduit", "L'écran de débogage cache les coordonnées."),
    ("rayon_apparition", 4, "Rayon d'apparition", "Les joueurs apparaissent à cette distance du point du monde."),
    ("retour_des_commandes", 9, "Les commandes répondent", "Une commande dit dans le chat ce qu'elle a fait."),
    ("messages_de_progres", 4, "Annoncer les exploits", "Le chat dit quand quelqu'un réussit un exploit."),
    ("messages_de_mort", 4, "Annoncer les morts", "Le chat dit qui est mort, et comment."),
    ("apparition_des_creatures", 6, "Les créatures apparaissent", "Animaux et monstres naissent d'eux-mêmes."),
    ("apparition_des_monstres", 6, "Les monstres apparaissent", "Les monstres naissent dans le noir."),
    ("apparition_des_patrouilles", 6, "Patrouilles", "Des patrouilles de pillards parcourent le monde."),
    ("apparition_des_fantomes", 6, "Fantômes des nuits blanches", "Ils viennent harceler ceux qui ne dorment pas."),
    ("apparition_des_marchands", 6, "Marchands ambulants", "Un marchand passe de temps en temps."),
    ("apparition_des_gardiens", 6, "Gardiens des profondeurs", "Le gardien sort des sols sombres qu'on réveille."),
    ("steles_actives", 6, "Les stèles font naître des créatures", "Les stèles d'apparition fonctionnent."),
    ("spectateurs_explorent", 7, "Les spectateurs génèrent le monde", "Un spectateur fait naître les terres qu'il survole."),
    ("explosifs_actifs", 8, "Les explosifs explosent", "Un explosif allumé explose ; sinon il fait long feu."),
    ("perte_explosion_explosifs", 8, "Explosifs : butin perdu", "Une partie de ce qu'un explosif fait sauter se perd."),
    ("colere_universelle", 6, "Colère contre tous", "Une créature en colère s'en prend à tous les joueurs."),
    ("rayon_des_chunks_d_apparition", 7, "Chunks gardés au point d'apparition", "Chunks toujours chargés autour du point du monde."),
    ("pousse_lianes", 7, "Les lianes poussent", "Les lianes s'étendent d'elles-mêmes."),
    ("extensions_agissantes", 4, "Extensions qui agissent", "Les extensions des joueurs peuvent trier, poser, pêcher à leur place ; sinon, elles et celles qui trichent sont coupées."),
    ("tempetes_destructrices", 7, "Les tornades cassent les maisons", "En Amérique, une tornade abîme aussi ce que les joueurs ont bâti ; sinon, elle n'arrache que l'herbe et les feuilles."),
    ("echelle_du_temps", 7, "Échelle du temps", "×1 est le temps réel : un jour dure vingt-quatre heures, une pluie des heures, un blé des mois. ×2 va deux fois plus vite, et ainsi de suite pour le soleil, les saisons, les plantes, les bêtes et les fours. Se change aussi en jeu, dans le menu Pause."),
    ("vrai_vivant", 7, "Les vraies lois du vivant", "Les cultures vivent leurs journées : la vraie terre, le vrai climat, l'azote, l'eau ; la houe en dit l'état. Sinon, elles avancent d'un stade au hasard comme avant."),
    ("rythme_du_vivant", 7, "Le rythme du vivant", "Les journées que les plantes et les bêtes vivent en un jour du monde : 1, la réalité (un blé mûrit en cent dix jours) ; 10, dix fois plus vite."),
    ("vrai_corps", 7, "Le vrai corps", "La faim, la soif, les vitamines, le chaud et le froid d'un vrai corps : il faut boire, varier ses repas et se couvrir. Sinon, la faim d'avant."),
    ("vivres_perissables", 7, "Les vivres se gâtent", "La viande, le lait, le pain et les fruits se perdent avec le temps, moins vite au froid : une cave, la neige, un coffre contre de la glace. Sec, salé ou gelé, cela se garde."),
    ("vie_hors_jeu", 7, "Le monde vit sans vous", "La partie fermée, le temps passe quand même, au temps réel : on retrouve ses champs plus hauts et ses fromages plus vieux. Ni les bêtes ni les joueurs n'ont faim pendant ce temps."),
    ("vrai_sac", 7, "Le vrai sac", "Trente-cinq kilos dans le sac, soixante sur soi : ce qui est trop lourd se porte par morceaux, à la brouette ou à la charrette. Sinon, tout tient dans la poche."),
    ("vrais_gestes", 7, "Les vrais gestes", "Un tronc veut une hache et la roche une pioche ; l'arbre coupé tombe en entier ; un feu s'allume avec une flamme et mange son bois ; le courant électrique blesse. Sinon, comme avant."),
];

/// Une rangee de la page : quoi, ou, et son reglage.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub cat: usize,
    pub key: Key,
    pub label: String,
    pub help: String,
    pub ctl: Ctl,
    /// Le reglage n'est plus celui par defaut (un trait dore le signale).
    pub changed: bool,
}

/// Ce qu'une rangee regle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Key {
    Seed,
    Kind,
    Depart,
    Lieu,
    Pays,
    Flat,
    Border,
    Name,
    Visibility,
    Places,
    Mode,
    Difficulty,
    Hardcore,
    Locked,
    Idle,
    Cheats,
    Fly,
    DifficultyAll,
    GuestsBuild,
    Protection,
    WhitelistOn,
    Whitelist,
    Ops,
    Game(usize),
    Command(&'static str),
    /// Un reglage de mod : le mod et la cle.
    Mod(String, String),
}

/// La commande d'une rangee et sa valeur.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ctl {
    Switch(bool),
    Number { v: i64, min: i64, max: i64, step: i64, unit: String },
    Choice { v: usize, names: Vec<String> },
    Text { v: String, hint: String, max: usize },
}

impl Ctl {
    /// Le pas d'un nombre : celui qui est donne, sinon un pas a la mesure de la valeur (1, 10, 100…).
    pub fn step(v: i64, step: i64) -> i64 {
        if step > 0 {
            return step;
        }
        let mut s = 1;
        while v.abs() >= s * 100 {
            s *= 10;
        }
        s
    }
}

/// Les noms des annonces d'une partie (`HostForm::visibility`).
pub const VISIBILITY: [&str; 2] = ["Publique", "Privée"];

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

fn text(v: &str, hint: &str, max: usize) -> Ctl {
    Ctl::Text { v: v.to_string(), hint: hint.to_string(), max }
}

fn number(v: i64, min: i64, max: i64, step: i64, unit: &str) -> Ctl {
    Ctl::Number { v, min, max, step, unit: unit.to_string() }
}

/// Les lieux de naissance sur la Terre : le mot du fichier (voir `terre::NAISSANCE_CHOISIE`), et ce qu'on en lit.
fn lieux_de_naissance() -> impl Iterator<Item = (&'static str, String)> {
    use shared::terre::{NAITRE_CARTE, NAITRE_VILLAGE, NATIONS};
    [("hasard", "N'importe où"), (NAITRE_CARTE, "Sur la carte du monde"), (NAITRE_VILLAGE, "Un village au hasard")].into_iter().map(|(m, n)| (m, n.to_string())).chain(NATIONS.iter().map(|n| (n.mot, format!("Un village : {}", n.nom))))
}

impl Reglages {
    /// Les reglages d'origine d'un mode : ses regles, celles du jeu de Minecraft, aucune permission en plus.
    pub fn fresh(mode: &Mode) -> Reglages {
        Reglages {
            name: String::new(),
            seed: String::new(),
            kind: 0,
            depart: Some(shared::terre::GLOBE),
            lieu: 2,
            pays: 0,
            flat: String::new(),
            border: 0,
            places: 0,
            idle: 0,
            rules: mode.rules,
            game: GameRules::default(),
            perms: Perms::default(),
            whitelist_on: false,
            whitelist: String::new(),
            ops: String::new(),
            mods: BTreeMap::new(),
        }
    }

    /// Le mot du lieu de naissance, tel que le lit le serveur.
    pub fn mot_du_lieu(&self) -> &'static str {
        lieux_de_naissance().nth(self.lieu as usize).map_or("hasard", |l| l.0)
    }

    /// Le dossier des reglages d'un mode.
    pub fn dir(mode_id: &str) -> PathBuf {
        PathBuf::from("saves").join(".reglages").join(mode_id)
    }

    /// Les reglages gardes pour ce mode, sinon ceux d'origine.
    pub fn load(mode: &Mode) -> Reglages {
        Reglages::load_from(&Reglages::dir(&mode.id), mode, &packs(mode))
    }

    pub fn load_from(dir: &Path, mode: &Mode, packs: &[shared::mods::Pack]) -> Reglages {
        let mut r = Reglages::fresh(mode);
        let read = |f: &str| std::fs::read_to_string(dir.join(f)).ok();
        if let Some(t) = read("regles.txt") {
            r.rules = Rules::parse(&t);
        }
        if let Some(t) = read("regles_du_jeu.txt") {
            r.game = GameRules::from_text(&t);
        }
        if let Some(t) = read("permissions.txt") {
            r.perms = Perms::parse(&t);
        }
        if let Some(t) = read("partie.txt") {
            for line in t.lines() {
                let Some((k, v)) = line.split_once('=') else { continue };
                let v = v.trim();
                match k.trim() {
                    "nom" => r.name = v.to_string(),
                    "graine" => r.seed = v.to_string(),
                    "type" => r.kind = v.parse::<u8>().unwrap_or(0).min(shared::sekai::COUNT - 1),
                    "depart" => r.depart = shared::terre::depart(v),
                    "lieu" => r.lieu = lieux_de_naissance().position(|l| l.0 == v).unwrap_or(0) as u8,
                    "pays" => r.pays = v.parse::<u8>().unwrap_or(0) % shared::pays::ALL.len() as u8,
                    "couches" => r.flat = v.to_string(),
                    "bordure" => r.border = v.parse::<u32>().unwrap_or(0).min(MAX_BORDER),
                    "places" => r.places = v.parse::<u16>().unwrap_or(0).min(100),
                    "inactivite" => r.idle = v.parse::<u32>().unwrap_or(0).min(MAX_IDLE),
                    "liste_blanche_active" => r.whitelist_on = v == "1" || v == "oui",
                    "liste_blanche" => r.whitelist = v.to_string(),
                    "operateurs" => r.ops = v.to_string(),
                    _ => {}
                }
            }
        }
        for pack in packs {
            let id = &pack.manifest.id;
            let Some(t) = read(&format!("mods/{id}.json")) else { continue };
            let map: BTreeMap<String, String> = serde_json::from_str(&t).unwrap_or_default();
            let mut kept = BTreeMap::new();
            for (k, v) in map {
                if let Some(s) = pack.manifest.settings.iter().find(|s| s.key == k) {
                    kept.insert(k, s.clean(&v));
                }
            }
            if !kept.is_empty() {
                r.mods.insert(id.clone(), kept);
            }
        }
        r
    }

    /// Garde les reglages de ce mode.
    pub fn save(&self, mode: &Mode) {
        self.save_to(&Reglages::dir(&mode.id));
    }

    pub fn save_to(&self, dir: &Path) {
        // Les reglages des mods se recrivent en entier : ceux revenus a leur valeur par defaut s'effacent.
        let _ = std::fs::remove_dir_all(dir.join("mods"));
        let _ = std::fs::create_dir_all(dir.join("mods"));
        let _ = std::fs::write(dir.join("partie.txt"), self.party_text());
        self.write_rules(dir);
        for (id, m) in self.mods.iter().filter(|(_, m)| !m.is_empty()) {
            let _ = std::fs::write(dir.join("mods").join(format!("{id}.json")), serde_json::to_string_pretty(m).unwrap_or_default());
        }
    }

    fn party_text(&self) -> String {
        format!(
            "nom={}\ngraine={}\ntype={}\ndepart={}\nlieu={}\npays={}\ncouches={}\nbordure={}\nplaces={}\ninactivite={}\nliste_blanche_active={}\nliste_blanche={}\noperateurs={}\n",
            one_line(&self.name),
            one_line(&self.seed),
            self.kind,
            self.depart.and_then(shared::terre::mot_depart).unwrap_or("hasard"),
            self.mot_du_lieu(),
            self.pays,
            one_line(&self.flat),
            self.border,
            self.places,
            self.idle,
            self.whitelist_on as u8,
            one_line(&self.whitelist),
            one_line(&self.ops)
        )
    }

    fn write_rules(&self, dir: &Path) {
        let _ = std::fs::write(dir.join("regles.txt"), self.rules.checked().to_text());
        let _ = std::fs::write(dir.join("regles_du_jeu.txt"), self.game.to_text());
        let _ = std::fs::write(dir.join("permissions.txt"), self.perms.to_text());
    }

    /// Ecrit les reglages dans le monde neuf d'une partie, avant que son serveur ne le lise : regles, regles du jeu,
    /// permissions, operateurs et liste blanche (`ordres.json`), bordure, reglages des mods (dans la memoire de chaque
    /// mod, sous `reglage.<cle>`). La graine et le type de monde, `Shell::host_party` les ecrit lui-meme.
    pub fn apply(&self, dir: &Path) {
        let _ = std::fs::create_dir_all(dir.join("mods"));
        self.write_rules(dir);
        let list = |t: &str| -> Vec<String> { t.split([',', ' ', ';']).map(str::trim).filter(|n| !n.is_empty()).map(String::from).collect() };
        let ordres = serde_json::json!({
            "ops": list(&self.ops),
            "whitelist": list(&self.whitelist),
            "whitelist_on": self.whitelist_on,
            "idle_minutes": self.idle,
        });
        let _ = std::fs::write(dir.join("ordres.json"), ordres.to_string());
        if self.border > 0 {
            let b = shared::kyokai::Border::default();
            let size = self.border as f64;
            let line = format!("0 0 {size} {size} 0 0 {} {} {} {}\n", b.damage, b.buffer, b.warn_dist, b.warn_time);
            let _ = std::fs::write(dir.join("bordure.txt"), line);
        }
        for (id, values) in &self.mods {
            let file = dir.join("mods").join(format!("{id}.json"));
            let mut store: BTreeMap<String, String> = std::fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
            for (k, v) in values {
                store.insert(format!("{}{k}", shared::mods::SETTING_PREFIX), v.clone());
            }
            let _ = std::fs::write(&file, serde_json::to_string(&store).unwrap_or_default());
        }
    }

    /// Les rubriques : les dix de la partie, puis une par mod qui a des reglages.
    pub fn categories(packs: &[shared::mods::Pack]) -> Vec<String> {
        let mut out: Vec<String> = CATS.iter().map(|c| c.to_string()).collect();
        for p in packs {
            if !p.manifest.settings.is_empty() {
                out.push(p.manifest.mode.as_ref().map_or(p.manifest.name.clone(), |m| m.name.clone()));
            }
        }
        out
    }

    /// Toutes les rangees de la page, rubrique par rubrique.
    pub fn rows(&self, mode: &Mode, packs: &[shared::mods::Pack], visibility: u8) -> Vec<Row> {
        let mut out = self.raw_rows(mode, packs, visibility);
        let base = Reglages::fresh(mode).raw_rows(mode, packs, 0);
        for r in &mut out {
            r.changed = match base.iter().find(|b| b.key == r.key) {
                Some(b) => b.ctl != r.ctl,
                None => false,
            };
        }
        out
    }

    fn raw_rows(&self, mode: &Mode, packs: &[shared::mods::Pack], visibility: u8) -> Vec<Row> {
        let mut out = Vec::new();
        let mut push = |cat: usize, key: Key, label: &str, help: &str, ctl: Ctl| out.push(Row { cat, key, label: label.to_string(), help: help.to_string(), ctl, changed: false });
        // Le monde.
        push(WORLD, Key::Seed, "Graine", "Le même texte ou nombre donne le même monde. Vide : au hasard.", text(&self.seed, "Au hasard", 32));
        if mode.keep_world {
            // Chaque pays de la liste (`terre::NATIONS`) ; celui qui est encore en chantier le dit.
            let pays = std::iter::once("Aléatoire".to_string()).chain(shared::terre::NATIONS.iter().map(|n| if n.pret { n.nom.to_string() } else { format!("{} (en chantier)", n.nom) })).chain(["La Terre à 1:1".to_string()]).collect();
            let v = self.depart.map_or(0, |d| shared::terre::NATIONS.iter().position(|n| n.terre == d).unwrap_or(shared::terre::NATIONS.len()) + 1);
            push(WORLD, Key::Depart, "Pays de départ", "Là où tout le monde commence, et renaît sans futon. La Terre porte le Japon, les États-Unis et la Suisse à leur vraie place ; les autres choix sont les anciens mondes.", Ctl::Choice { v, names: pays });
            if self.depart == Some(shared::terre::GLOBE) {
                push(WORLD, Key::Lieu, "Lieu de naissance", "Dans un vrai village, n'importe où sur une terre tempérée, ou là où chacun pointe la carte du monde.", Ctl::Choice { v: self.lieu as usize, names: lieux_de_naissance().map(|l| l.1).collect() });
            }
            let kinds: Vec<String> = (0..shared::sekai::COUNT).map(|k| shared::sekai::name(k).to_string()).collect();
            push(WORLD, Key::Kind, "Type de monde", "Ordinaire, grand archipel, kami, tatami, un seul biome…", Ctl::Choice { v: self.kind as usize, names: kinds });
            if self.kind == shared::sekai::SEUL_PAYS {
                let all: Vec<String> = shared::pays::ALL.iter().map(|p| p.name().to_string()).collect();
                push(WORLD, Key::Pays, "Biome", "La seule contrée de ce monde.", Ctl::Choice { v: self.pays as usize % all.len(), names: all });
            }
            if let Some(f) = shared::sekai::flat(self.kind) {
                let hint = shared::sekai::flat_text(f);
                push(WORLD, Key::Flat, "Couches du tatami", "Du bas vers le haut (« 3*terre »), un point-virgule, le pays.", Ctl::Text { v: self.flat.clone(), hint, max: 400 });
            }
        }
        push(WORLD, Key::Border, "Bordure du monde", "Largeur du monde jouable, en blocs. 0 : sans limite.", number(self.border as i64, 0, MAX_BORDER as i64, 0, "blocs"));
        // La partie.
        push(PARTY, Key::Name, "Nom de la partie", "Comme on la voit dans la liste des parties.", text(&self.name, "Partie de …", 40));
        push(PARTY, Key::Visibility, "Qui la voit", "Publique : tout le monde entre. Privée : vos amis demandent à rejoindre, ou vous les invitez.", Ctl::Choice { v: visibility.min(1) as usize, names: names(&VISIBILITY) });
        let places = if self.places == 0 { mode.players } else { self.places };
        push(PARTY, Key::Places, "Places", "Le nombre de joueurs à la fois, vous compris.", number(places as i64, 1, 100, 1, "joueurs"));
        push(PARTY, Key::Mode, "Mode de jeu", "Celui des joueurs qui arrivent pour la première fois.", Ctl::Choice { v: self.rules.mode as usize, names: (0..4).map(|m| shared::rules::mode_name(m).to_string()).collect() });
        push(PARTY, Key::Difficulty, "Difficulté", "La force des monstres et la faim.", Ctl::Choice { v: self.rules.difficulty as usize, names: (0..4).map(|d| shared::rules::difficulty_name(d).to_string()).collect() });
        push(PARTY, Key::Hardcore, "Extrême", "Une seule vie, difficulté difficile, pas de triche.", Ctl::Switch(self.rules.hardcore));
        push(PARTY, Key::Locked, "Difficulté verrouillée", "Plus personne ne la change en cours de partie.", Ctl::Switch(self.rules.locked));
        push(PARTY, Key::Idle, "Expulser les inactifs", "Après tant de minutes sans bouger. 0 : jamais.", number(self.idle as i64, 0, MAX_IDLE as i64, 5, "min"));
        // Les permissions.
        push(PERMS, Key::Cheats, "Triche pour tous", "Toutes les commandes et le changement de mode de jeu, pour tout le monde.", Ctl::Switch(self.rules.cheats));
        push(PERMS, Key::Fly, "Voler", "Deux appuis sur Espace pour s'envoler, même en survie.", Ctl::Switch(self.rules.fly));
        push(PERMS, Key::DifficultyAll, "Tout le monde change la difficulté", "Sinon, l'hôte et les opérateurs seulement.", Ctl::Switch(self.perms.difficulty_all));
        push(PERMS, Key::GuestsBuild, "Les joueurs construisent", "Casser et poser des blocs. L'hôte et les opérateurs le peuvent toujours.", Ctl::Switch(self.perms.guests_build));
        push(PERMS, Key::Protection, "Protection du point d'apparition", "Rayon où seuls l'hôte et les opérateurs construisent. 0 : aucune.", number(self.perms.spawn_protection as i64, 0, shared::permissions::MAX_PROTECTION as i64, 1, "blocs"));
        push(PERMS, Key::WhitelistOn, "Liste blanche", "Seuls les joueurs de la liste (et les opérateurs) entrent.", Ctl::Switch(self.whitelist_on));
        push(PERMS, Key::Whitelist, "Joueurs de la liste blanche", "Leurs pseudos, séparés par des virgules.", text(&self.whitelist, "Pseudo, pseudo…", 400));
        push(PERMS, Key::Ops, "Opérateurs", "Ils ont toutes les commandes et l'administration. Pseudos séparés par des virgules.", text(&self.ops, "Pseudo, pseudo…", 400));
        // Chaque commande de triche, donnee a tous.
        for spec in shared::commands::COMMANDS.iter().filter(|c| c.cheat) {
            let on = self.rules.cheats || self.perms.commands.contains(spec.name);
            push(COMMANDS, Key::Command(spec.name), &format!("/{}", spec.name), spec.help, Ctl::Switch(on));
        }
        // Les regles du jeu.
        for (k, (key, cat, label, about)) in GAME.iter().enumerate() {
            let rule = gamerules::find(key).unwrap_or(k);
            let ctl = match gamerules::DEFS[rule].kind {
                Kind::Bool => Ctl::Switch(self.game.on(rule)),
                Kind::Int { min, max } => {
                    let unit = match *key {
                        "pourcentage_dormeurs" => "%",
                        "delai_torii" | "delai_torii_creatif" => "ticks",
                        "rayon_du_feu" | "rayon_apparition" | "vitesse_max_chariot" => "blocs",
                        "rayon_des_chunks_d_apparition" => "chunks",
                        "hauteur_max_neige" => "couches",
                        _ => "",
                    };
                    number(self.game.get(rule) as i64, min as i64, max as i64, 0, unit)
                }
                Kind::Echelle => {
                    let v = self.game.get(rule);
                    let names = temps::CRANS.iter().map(|c| format!("{} (jour de {})", temps::ecrire(*c), temps::jour_dure(*c))).collect();
                    Ctl::Choice { v: temps::CRANS.iter().position(|c| *c >= v).unwrap_or(temps::CRANS.len() - 1), names }
                }
            };
            push(*cat, Key::Game(rule), label, about, ctl);
        }
        // Les reglages des mods.
        for (n, pack) in packs.iter().filter(|p| !p.manifest.settings.is_empty()).enumerate() {
            let cat = CATS.len() + n;
            let id = &pack.manifest.id;
            for s in &pack.manifest.settings {
                let v = self.mods.get(id).and_then(|m| m.get(&s.key)).cloned().unwrap_or_else(|| s.clean(&s.default));
                let ctl = if s.is_switch() {
                    Ctl::Switch(v == "oui")
                } else if s.is_number() {
                    number(v.parse().unwrap_or(0), s.min.unwrap_or(0), s.max.unwrap_or(1_000_000), s.step.unwrap_or(0), &s.unit)
                } else if s.is_choice() {
                    Ctl::Choice { v: s.choices.iter().position(|c| *c == v).unwrap_or(0), names: s.choices.clone() }
                } else {
                    text(&v, "", 200)
                };
                push(cat, Key::Mod(id.clone(), s.key.clone()), &s.name, &s.about, ctl);
            }
        }
        out
    }

    /// Change un reglage. Renvoie la nouvelle annonce de la partie quand c'est elle qui change.
    pub fn set(&mut self, mode: &Mode, packs: &[shared::mods::Pack], key: &Key, ctl: &Ctl) -> Option<u8> {
        let on = matches!(ctl, Ctl::Switch(true));
        let num = match ctl {
            Ctl::Number { v, min, max, .. } => (*v).clamp(*min, *max),
            Ctl::Choice { v, .. } => *v as i64,
            _ => 0,
        };
        let txt = match ctl {
            Ctl::Text { v, max, .. } => v.chars().filter(|c| *c != '\n').take(*max).collect::<String>(),
            _ => String::new(),
        };
        match key {
            Key::Seed => self.seed = txt,
            Key::Kind => {
                self.kind = (num as u8).min(shared::sekai::COUNT - 1);
                self.flat.clear();
            }
            Key::Depart => self.depart = (num as usize).checked_sub(1).map(|k| shared::terre::NATIONS.get(k).map_or(shared::terre::GLOBE, |n| n.terre)),
            Key::Lieu => self.lieu = num as u8,
            Key::Pays => self.pays = (num as usize % shared::pays::ALL.len()) as u8,
            Key::Flat => self.flat = txt,
            Key::Border => self.border = num as u32,
            Key::Name => self.name = txt,
            Key::Visibility => return Some(num.clamp(0, 1) as u8),
            Key::Places => self.places = if num as u16 == mode.players { 0 } else { num as u16 },
            Key::Mode => self.rules.mode = num as u8,
            Key::Difficulty => self.rules.difficulty = num as u8,
            Key::Hardcore => self.rules.hardcore = on,
            Key::Locked => self.rules.locked = on,
            Key::Idle => self.idle = num as u32,
            Key::Cheats => self.rules.cheats = on,
            Key::Fly => self.rules.fly = on,
            Key::DifficultyAll => self.perms.difficulty_all = on,
            Key::GuestsBuild => self.perms.guests_build = on,
            Key::Protection => self.perms.spawn_protection = num as u16,
            Key::WhitelistOn => self.whitelist_on = on,
            Key::Whitelist => self.whitelist = txt,
            Key::Ops => self.ops = txt,
            Key::Command(name) => {
                if on {
                    self.perms.commands.insert(name.to_string());
                } else {
                    self.perms.commands.remove(*name);
                }
            }
            Key::Game(rule) => {
                let word = match ctl {
                    Ctl::Switch(b) => if *b { "vrai" } else { "faux" }.to_string(),
                    Ctl::Choice { v, .. } => temps::nombre(temps::CRANS[(*v).min(temps::CRANS.len() - 1)]),
                    _ => num.to_string(),
                };
                let _ = self.game.set(*rule, &word);
            }
            Key::Mod(id, k) => {
                let Some(s) = packs.iter().find(|p| p.manifest.id == *id).and_then(|p| p.manifest.settings.iter().find(|s| s.key == *k).cloned()) else { return None };
                let v = match ctl {
                    Ctl::Switch(b) => if *b { "oui" } else { "non" }.to_string(),
                    Ctl::Number { .. } => num.to_string(),
                    Ctl::Choice { v, names } => names.get(*v).cloned().unwrap_or_default(),
                    Ctl::Text { .. } => txt,
                };
                let v = s.clean(&v);
                let m = self.mods.entry(id.clone()).or_default();
                if v == s.clean(&s.default) {
                    m.remove(k);
                } else {
                    m.insert(k.clone(), v);
                }
                if m.is_empty() {
                    self.mods.remove(id);
                }
            }
        }
        // Extreme : difficile, survie, sans triche (Rules::checked).
        self.rules = self.rules.checked();
        None
    }

    /// Remet une rubrique (ou tout, avec None) comme a l'origine.
    pub fn reset(&mut self, mode: &Mode, packs: &[shared::mods::Pack], cat: Option<usize>) {
        let base = Reglages::fresh(mode);
        let Some(cat) = cat else {
            *self = base;
            return;
        };
        for row in base.raw_rows(mode, packs, 0).into_iter().filter(|r| r.cat == cat && r.key != Key::Visibility) {
            self.set(mode, packs, &row.key, &row.ctl);
        }
        if cat == COMMANDS {
            self.perms.commands.clear();
        }
    }
}

/// La plus grande bordure qu'on regle ici.
pub const MAX_BORDER: u32 = 1_000_000;
/// La plus longue inactivite.
pub const MAX_IDLE: u32 = 1440;

fn one_line(s: &str) -> String {
    s.replace(['\n', '\r'], " ")
}

/// Les mods d'un mode : le sien, ou en survie et en creatif les mods installes.
pub fn packs(mode: &Mode) -> Vec<shared::mods::Pack> {
    match &mode.pack {
        Some(p) => vec![p.clone()],
        None if cfg!(test) => Vec::new(),
        None => crate::modes::extras(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn survie() -> Mode {
        crate::modes::available().into_iter().find(|m| m.id == "survie").unwrap()
    }

    #[test]
    fn every_game_rule_has_a_row() {
        for (k, (key, cat, ..)) in GAME.iter().enumerate() {
            assert_eq!(gamerules::DEFS[k].key, *key, "regle {k}");
            assert!((4..CATS.len()).contains(cat));
        }
        let m = survie();
        let rows = Reglages::fresh(&m).rows(&m, &[], 0);
        assert!(rows.iter().all(|r| !r.changed), "rien n'a change au depart");
        assert_eq!(rows.iter().filter(|r| matches!(r.key, Key::Game(_))).count(), gamerules::COUNT);
        assert!(rows.iter().any(|r| r.key == Key::Command("tp")));
    }

    /// Les choix du reglage « Pays de départ ».
    fn rows_depart(r: &Reglages, m: &Mode) -> Vec<String> {
        r.rows(m, &[], 0).into_iter().find_map(|x| if let (Key::Depart, Ctl::Choice { names, .. }) = (x.key, x.ctl) { Some(names) } else { None }).unwrap_or_default()
    }

    #[test]
    fn settings_change_and_survive_the_files() {
        let m = survie();
        let mut r = Reglages::fresh(&m);
        r.set(&m, &[], &Key::Fly, &Ctl::Switch(true));
        r.set(&m, &[], &Key::Game(gamerules::KEEP_INVENTORY), &Ctl::Switch(true));
        r.set(&m, &[], &Key::Game(gamerules::find("vitesse_des_ticks_au_hasard").unwrap()), &number(30, 0, 4096, 0, ""));
        r.set(&m, &[], &Key::Command("tp"), &Ctl::Switch(true));
        r.set(&m, &[], &Key::Protection, &number(16, 0, 512, 1, ""));
        r.set(&m, &[], &Key::Ops, &text("Ren, Aki", "", 400));
        r.set(&m, &[], &Key::Kind, &Ctl::Choice { v: shared::sekai::SEUL_PAYS as usize, names: vec![] });
        assert!(rows_depart(&r, &m).len() > shared::terre::NATIONS.len() && r.depart == Some(shared::terre::GLOBE), "sur la Terre, sauf si l'on choisit");
        r.set(&m, &[], &Key::Depart, &Ctl::Choice { v: 2, names: vec![] });
        assert_eq!(r.depart, Some(shared::terre::NATIONS[1].terre));
        // La Terre, en dernier : son lieu de naissance se regle alors.
        let mut t = r.clone();
        assert!(!t.rows(&m, &[], 0).iter().any(|x| x.key == Key::Lieu));
        t.set(&m, &[], &Key::Depart, &Ctl::Choice { v: rows_depart(&r, &m).len() - 1, names: vec![] });
        t.set(&m, &[], &Key::Lieu, &Ctl::Choice { v: 1, names: vec![] });
        assert!(t.depart == Some(shared::terre::GLOBE) && t.lieu == 1 && t.rows(&m, &[], 0).iter().any(|x| x.key == Key::Lieu));
        r.set(&m, &[], &Key::Border, &number(2000, 0, 1_000_000, 0, ""));
        assert_eq!(r.set(&m, &[], &Key::Visibility, &Ctl::Choice { v: 1, names: vec![] }), Some(1));
        let rows = r.rows(&m, &[], 0);
        assert!(rows.iter().any(|x| x.key == Key::Pays), "la contree se montre pour un monde d'un seul biome");
        assert!(rows.iter().find(|x| x.key == Key::Fly).unwrap().changed);
        // Extreme : la triche s'eteint.
        let mut hard = r.clone();
        hard.set(&m, &[], &Key::Cheats, &Ctl::Switch(true));
        hard.set(&m, &[], &Key::Hardcore, &Ctl::Switch(true));
        assert!(!hard.rules.cheats && hard.rules.difficulty == shared::rules::HARD);
        // Dans un dossier, puis relus.
        let dir = std::env::temp_dir().join(format!("epicube-reglages-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        r.save_to(&dir);
        assert_eq!(Reglages::load_from(&dir, &m, &[]), r);
        // Dans un monde : le serveur les lit comme les siens.
        let world = dir.join("monde");
        r.apply(&world);
        assert!(Rules::parse(&std::fs::read_to_string(world.join("regles.txt")).unwrap()).fly);
        assert!(GameRules::from_text(&std::fs::read_to_string(world.join("regles_du_jeu.txt")).unwrap()).on(gamerules::KEEP_INVENTORY));
        let p = Perms::parse(&std::fs::read_to_string(world.join("permissions.txt")).unwrap());
        assert!(p.commands.contains("tp") && p.spawn_protection == 16);
        let ordres: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(world.join("ordres.json")).unwrap()).unwrap();
        assert_eq!(ordres["ops"], serde_json::json!(["Ren", "Aki"]));
        assert!(std::fs::read_to_string(world.join("bordure.txt")).unwrap().starts_with("0 0 2000 2000 "));
        // Remis a zero.
        r.reset(&m, &[], Some(PERMS));
        assert!(!r.rules.fly && r.ops.is_empty());
        r.reset(&m, &[], None);
        assert_eq!(r, Reglages::fresh(&m));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn mod_settings_reach_the_store() {
        let dir = std::env::temp_dir().join(format!("epicube-reglages-mod-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let pack_dir = dir.join("pack");
        std::fs::create_dir_all(&pack_dir).unwrap();
        std::fs::write(
            pack_dir.join("mod.json"),
            r#"{"id":"essai","name":"Essai","version":"1","mode":{"name":"Essai"},
                "reglages":[{"cle":"paix","nom":"Paix","type":"nombre","defaut":90,"min":0,"max":600,"pas":10,"unite":"s"},
                            {"cle":"kit","nom":"Kit","type":"choix","defaut":"fer","choix":["aucun","fer"]},
                            {"cle":"pomme","nom":"Pomme","type":"interrupteur","defaut":true}]}"#,
        )
        .unwrap();
        let pack = shared::mods::Pack::from_dir(&pack_dir).unwrap();
        let m = crate::modes::from_pack(pack).unwrap();
        let packs = packs(&m);
        let mut r = Reglages::fresh(&m);
        assert_eq!(Reglages::categories(&packs).last().map(String::as_str), Some("Essai"));
        let rows = r.rows(&m, &packs, 0);
        assert_eq!(rows.iter().filter(|x| matches!(x.key, Key::Mod(..))).count(), 3);
        r.set(&m, &packs, &Key::Mod("essai".into(), "paix".into()), &number(9999, 0, 600, 10, "s"));
        r.set(&m, &packs, &Key::Mod("essai".into(), "pomme".into()), &Ctl::Switch(false));
        r.set(&m, &packs, &Key::Mod("essai".into(), "kit".into()), &Ctl::Choice { v: 1, names: names(&["aucun", "fer"]) });
        let world = dir.join("monde");
        r.apply(&world);
        let store: BTreeMap<String, String> = serde_json::from_str(&std::fs::read_to_string(world.join("mods/essai.json")).unwrap()).unwrap();
        assert_eq!(store.get("reglage.paix").map(String::as_str), Some("600"), "borne");
        assert_eq!(store.get("reglage.pomme").map(String::as_str), Some("non"));
        assert!(!store.contains_key("reglage.kit"), "la valeur par defaut ne s'ecrit pas");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
