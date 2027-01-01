//! Commandes du chat : leur table, l'analyse d'une ligne et la completion.
//!
//! Le client s'en sert pour proposer la suite de ce que l'on tape (noms de commandes, puis valeurs
//! possibles de chaque argument) ; le serveur, pour executer. Une ligne qui commence par « / » est
//! une commande, le reste est un message pour tout le monde.
use crate::items::{self, Id};
use crate::mobs as mk;

/// Nature d'un argument : elle dit quelles valeurs proposer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arg {
    Mode,
    Difficulty,
    /// Moment de la journee, ou une heure de 0 a 24.
    Time,
    Player,
    Item,
    Count,
    Mob,
    /// Un effet de statut, ou « retirer ».
    Effect,
    /// Clair, pluie ou orage.
    Weather,
    /// Trois nombres, ou un joueur.
    Place,
    Command,
    /// Texte libre jusqu'au bout de la ligne.
    Text,
    /// Une regle de jeu (voir `gamerules`).
    Rule,
    /// Un bloc.
    Block,
    /// Une coordonnee (un nombre, ou « ~ » pour la sienne).
    Coord,
}

pub struct Spec {
    pub name: &'static str,
    /// Nom anglais, accepte lui aussi.
    pub alias: &'static str,
    /// Arguments, avec « obligatoire ? ».
    pub args: &'static [(Arg, bool)],
    pub help: &'static str,
    /// Reservee aux mondes qui autorisent la triche.
    pub cheat: bool,
}

pub const COMMANDS: &[Spec] = &[
    Spec { name: "aide", alias: "help", args: &[(Arg::Command, false)], help: "Liste les commandes, ou explique celle que l'on nomme", cheat: false },
    Spec { name: "mode", alias: "gamemode", args: &[(Arg::Mode, true), (Arg::Player, false)], help: "Change de mode de jeu", cheat: true },
    Spec { name: "difficulte", alias: "difficulty", args: &[(Arg::Difficulty, true)], help: "Change la difficulté du monde", cheat: true },
    Spec { name: "heure", alias: "time", args: &[(Arg::Time, true), (Arg::Text, false)], help: "Règle, avance ou lit l'heure : /heure midi, /heure fixer 6000, /heure ajouter 1d, /heure lire journee|temps|jour (un jour : 24 000 ticks)", cheat: true },
    Spec { name: "echelle", alias: "timescale", args: &[(Arg::Text, false)], help: "L'allure du temps, que l'hôte choisit : /echelle la dit, /echelle 1 est le temps réel, /echelle 1.5, 2, 3, 4… jusqu'à 1440", cheat: false },
    Spec { name: "tp", alias: "teleport", args: &[(Arg::Place, true), (Arg::Text, false)], help: "Téléporte : /tp x y z, /tp <entité>, /tp <cibles> <entité>, /tp <cibles> x y z [lacet tangage | facing x y z]", cheat: true },
    Spec { name: "terre", alias: "earth", args: &[], help: "Emmène sur la vraie Terre, là où vous l'avez quittée", cheat: false },
    Spec { name: "astral", alias: "astral_plane", args: &[], help: "Passe dans l'Astral, le double de la Terre où vivent les légendes ; de l'Astral, ramène sur la Terre", cheat: false },
    Spec { name: "corps", alias: "body", args: &[], help: "Dit l'état de votre corps : poids, graisse, chaleur, sucre, eau et vitamines", cheat: false },
    Spec { name: "carte", alias: "worldmap", args: &[], help: "Ouvre la carte du monde : on s'y téléporte où l'on veut sur la Terre", cheat: true },
    Spec { name: "donner", alias: "give", args: &[(Arg::Item, true), (Arg::Count, false), (Arg::Player, false)], help: "Donne des objets : /donner diamant 5, /donner @a sabre_de_fer[nom=\"Kusanagi\",enchantements={tranchant:3}] 1", cheat: true },
    Spec { name: "enchanter", alias: "enchant", args: &[(Arg::Text, true)], help: "Enchante l'objet tenu : /enchanter tranchant 3, /enchanter @a solidite", cheat: true },
    Spec { name: "xp", alias: "experience", args: &[(Arg::Count, true), (Arg::Player, false)], help: "Donne des niveaux d'expérience", cheat: true },
    Spec {
        name: "meteo",
        alias: "weather",
        args: &[(Arg::Weather, true), (Arg::Count, false)],
        help: "Change la meteo pour une duree (6000, 300s, 1d ; sinon celle d'une averse, d'un orage ou d'une eclaircie)",
        cheat: true,
    },
    Spec {
        name: "effet",
        alias: "effect",
        args: &[(Arg::Effect, true), (Arg::Count, false), (Arg::Count, false), (Arg::Player, false)],
        help: "Donne un effet (secondes ou infini, niveau) : /effet vitesse 30 2 [cibles], /effet donner @e[type=oni] lenteur infini ; /effet retirer [effet] [cibles]",
        cheat: true,
    },
    Spec { name: "vider", alias: "clear", args: &[(Arg::Player, false), (Arg::Item, false), (Arg::Count, false)], help: "Vide l'inventaire : /vider [cibles] [objet] [nombre] (0 : compter)", cheat: true },
    Spec { name: "tuer", alias: "kill", args: &[(Arg::Player, false)], help: "Tue des entités (soi-même par défaut) : /tuer @e[type=oni,distance=..10]", cheat: true },
    Spec { name: "invoquer", alias: "summon", args: &[(Arg::Mob, true), (Arg::Coord, false), (Arg::Coord, false), (Arg::Coord, false), (Arg::Text, false)], help: "Fait apparaître une créature, devant soi ou à x y z, avec ses données : /invoquer tanuki ~ ~ ~ {CustomName:\"Pon\"}", cheat: true },
    Spec { name: "apparition", alias: "spawnpoint", args: &[(Arg::Player, false), (Arg::Coord, false), (Arg::Coord, false), (Arg::Coord, false), (Arg::Text, false)], help: "Fixe le point de réapparition : /apparition [cibles] [x y z] [angle]", cheat: true },
    Spec { name: "mode_defaut", alias: "defaultgamemode", args: &[(Arg::Mode, true)], help: "Le mode des joueurs qui arrivent pour la première fois", cheat: true },
    Spec { name: "regle", alias: "gamerule", args: &[(Arg::Rule, false), (Arg::Text, false)], help: "Montre ou change une règle de jeu : /regle garder_inventaire vrai", cheat: false },
    Spec { name: "particule", alias: "particle", args: &[(Arg::Text, true)], help: "Fait naitre des particules : /particule flamme ~ ~1 ~ 0.2 0.2 0.2 0.01 20", cheat: true },
    Spec { name: "exploit", alias: "advancement", args: &[(Arg::Text, true)], help: "Donne ou retire des exploits : /exploit donner @s tout, /exploit retirer Ren story/mine_diamond", cheat: true },
    Spec { name: "titre", alias: "title", args: &[(Arg::Player, true), (Arg::Text, true)], help: "Affiche un titre en grand : /titre @a Bienvenue", cheat: true },
    Spec {
        name: "poser",
        alias: "setblock",
        args: &[(Arg::Coord, true), (Arg::Coord, true), (Arg::Coord, true), (Arg::Block, true), (Arg::Text, false)],
        help: "Pose un bloc : /poser ~ ~1 ~ pierre [remplacer|garder|detruire]",
        cheat: true,
    },
    Spec {
        name: "remplir",
        alias: "fill",
        args: &[(Arg::Coord, true), (Arg::Coord, true), (Arg::Coord, true), (Arg::Coord, true), (Arg::Coord, true), (Arg::Coord, true), (Arg::Block, true), (Arg::Text, false)],
        help: "Remplit un pave : /remplir x1 y1 z1 x2 y2 z2 bloc [remplacer|creux|contour|garder|detruire]",
        cheat: true,
    },
    Spec {
        name: "cloner",
        alias: "clone",
        args: &[(Arg::Coord, true), (Arg::Coord, true), (Arg::Coord, true), (Arg::Coord, true), (Arg::Coord, true), (Arg::Coord, true), (Arg::Coord, true), (Arg::Coord, true), (Arg::Coord, true), (Arg::Text, false)],
        help: "Copie un pave : /cloner x1 y1 z1 x2 y2 z2 x y z [masque]",
        cheat: true,
    },
    Spec {
        name: "bordure",
        alias: "worldborder",
        args: &[(Arg::Text, false)],
        help: "La bordure du monde : /bordure voir|fixer <taille> [ticks|10s]|ajouter <n> [ticks|10s]|centre <x> <z>|degats <n>|marge <n>|alerte distance|temps <n>",
        cheat: true,
    },
    Spec { name: "pointmonde", alias: "setworldspawn", args: &[(Arg::Coord, false), (Arg::Coord, false), (Arg::Coord, false), (Arg::Text, false)], help: "Fixe le point d'apparition du monde (ici par défaut) : /pointmonde [x y z] [lacet [tangage]]", cheat: true },
    Spec { name: "tableau", alias: "scoreboard", args: &[(Arg::Text, true)], help: "Tableau des scores : /tableau objectif ajouter|retirer|afficher <nom> ; /tableau score fixer|ajouter|retirer <joueur> <nom> <n> ; /tableau liste", cheat: true },
    Spec { name: "fonction", alias: "function", args: &[(Arg::Text, true)], help: "Lance une fonction de commandes (fonctions/<espace>/<chemin>.mcfunction du monde) : /fonction ma:fonction [{cle:valeur}] ; /fonction #minecraft:tick", cheat: true },
    Spec { name: "retour", alias: "return", args: &[(Arg::Text, true)], help: "Arrête la fonction en cours et rend une valeur : /retour 3 ; /retour echec ; /retour run <commande>", cheat: true },
    Spec { name: "planifier", alias: "schedule", args: &[(Arg::Text, true)], help: "Lance une fonction plus tard : /planifier fonction ma:fonction 5s [ajouter|remplacer] ; /planifier effacer ma:fonction", cheat: true },
    Spec { name: "executer", alias: "execute", args: &[(Arg::Text, true)], help: "Lance une commande depuis d'autres entités, lieux ou conditions : /executer as @e[type=oni] at @s run tuer @s", cheat: true },
    Spec { name: "etiquette", alias: "tag", args: &[(Arg::Player, true), (Arg::Text, true)], help: "Étiquettes des entités : /etiquette @e[type=cerf,limit=1] ajouter garde ; /etiquette @s liste", cheat: true },
    Spec { name: "equipe", alias: "team", args: &[(Arg::Text, true)], help: "Équipes : /equipe ajouter rouges, /equipe rejoindre rouges @p, /equipe modifier rouges couleur rouge|tir_ami faux|nom_visible jamais, /equipe liste", cheat: true },
    Spec { name: "voter", alias: "vote", args: &[(Arg::Count, true)], help: "Donne sa voix à la réunion du village où l'on se trouve : /voter 2", cheat: false },
    Spec { name: "quete", alias: "quest", args: &[(Arg::Text, false)], help: "Montre ses quêtes : /quete, /quete accepter 1", cheat: false },
    Spec { name: "jeu", alias: "game", args: &[(Arg::Text, false)], help: "Les huit jeux des bergers : /jeu, /jeu lutte", cheat: false },
    Spec { name: "carnet", alias: "journal", args: &[], help: "Ouvre le carnet de route", cheat: false },
    Spec { name: "equipe_msg", alias: "teammsg", args: &[(Arg::Text, true)], help: "Message à son équipe seulement", cheat: false },
    Spec { name: "barre", alias: "bossbar", args: &[(Arg::Text, true)], help: "Barres de boss : /barre ajouter b1 Vague, /barre fixer b1 joueurs @a|valeur 40|couleur rouge|style crans_10", cheat: true },
    Spec { name: "texte", alias: "tellraw", args: &[(Arg::Player, true), (Arg::Text, true)], help: "Texte riche : /texte @a [{\"text\":\"Salut \",\"color\":\"or\"},{\"selector\":\"@p\"}]", cheat: true },
    Spec { name: "son", alias: "playsound", args: &[(Arg::Text, true)], help: "Joue un son : /son yurei [categorie] [cibles] [x y z] [volume] [hauteur] [volume_min]", cheat: true },
    Spec { name: "arreter_son", alias: "stopsound", args: &[(Arg::Player, true), (Arg::Text, false)], help: "Arrête des sons : /arreter_son @a [categorie|*] [son]", cheat: true },
    Spec { name: "declencher", alias: "trigger", args: &[(Arg::Text, true)], help: "Change un objectif à déclencher que le tableau permet : /declencher choix [ajouter|fixer <n>]", cheat: false },
    Spec { name: "donnees", alias: "data", args: &[(Arg::Text, true)], help: "Données : /donnees lire entite @s Health, /donnees fusionner entite @e[type=cerf,limit=1] {CustomName:\"Hana\"}, /donnees modifier stockage s a.b set value 3", cheat: true },
    Spec { name: "objet", alias: "item", args: &[(Arg::Text, true)], help: "Emplacements : /objet remplacer entite @s armure.tete avec kabuto_de_fer, /objet remplacer bloc x y z conteneur.0 depuis entite @s main", cheat: true },
    Spec { name: "butin", alias: "loot", args: &[(Arg::Text, true)], help: "Butin : /butin donner @s tuer @e[type=cerf,limit=1], /butin poser ~ ~1 ~ miner ~ ~-1 ~, /butin inserer x y z table maison", cheat: true },
    Spec { name: "sagasu", alias: "locate", args: &[(Arg::Text, true)], help: "Chercher : /sagasu structure village, /sagasu biome foret_de_cerisiers (la plus proche, et sa distance)", cheat: true },
    Spec { name: "batir", alias: "place", args: &[(Arg::Text, true)], help: "Bâtir : /batir arbre sakura [x y z]", cheat: true },
    Spec { name: "garder_charge", alias: "forceload", args: &[(Arg::Text, true)], help: "Chunks gardés chargés : /garder_charge ajouter ~ ~ [x z], retirer <x z>|tout, lire [x z]", cheat: true },
    Spec { name: "rythme", alias: "tick", args: &[(Arg::Text, true)], help: "Rythme du serveur : /rythme lire, rythme 40, geler, reprendre, pas [n], sprint 1d", cheat: true },
    Spec { name: "remplir_biome", alias: "fillbiome", args: &[(Arg::Text, true)], help: "Changer le pays : /remplir_biome x y z x y z <pays> [remplacer <pays>]", cheat: true },
    Spec { name: "disperser", alias: "spreadplayers", args: &[(Arg::Text, true)], help: "Disperser : /disperser 0 0 10 100 faux @a [sous 120]", cheat: true },
    Spec { name: "monter", alias: "ride", args: &[(Arg::Text, true)], help: "Monter : /monter @s monter @e[type=uma,limit=1,sort=nearest], /monter @s descendre", cheat: true },
    Spec { name: "tourner", alias: "rotate", args: &[(Arg::Text, true)], help: "Tourner : /tourner @s 90 0, /tourner @e[type=cerf] facing entity @p", cheat: true },
    Spec { name: "blesser", alias: "damage", args: &[(Arg::Text, true)], help: "Blesser : /blesser @e[type=oni,limit=1] 5 [genre] [by <entité>]", cheat: true },
    Spec { name: "posseder", alias: "spectate", args: &[(Arg::Text, false)], help: "Voir par les yeux (spectateur) : /posseder <cible> [joueur] ; /posseder seul pour revenir", cheat: true },
    Spec { name: "omikuji", alias: "random", args: &[(Arg::Text, true)], help: "Tirage : /omikuji valeur 1..6, /omikuji lancer 1..100 [suite], /omikuji reinit <suite|*>", cheat: false },
    Spec { name: "chrono", alias: "stopwatch", args: &[(Arg::Text, true)], help: "Chronomètre : /chrono creer|interroger|redemarrer|retirer <id> [échelle]", cheat: true },
    Spec { name: "calcul", alias: "compute", args: &[(Arg::Text, true)], help: "Calcul : /calcul (2 + 3) * $Aiko:pts, abs, min, max, racine, plancher, plafond, arrondi", cheat: false },
    Spec { name: "geste", alias: "swing", args: &[(Arg::Text, false)], help: "Geste du bras : /geste [cibles] [main|main_gauche]", cheat: true },
    Spec { name: "dialogue", alias: "dialog", args: &[(Arg::Text, true)], help: "Boîte de dialogue : /dialogue montrer @a {titre:\"…\",texte:[\"…\"],boutons:[{texte:\"Oui\",commande:\"dire oui\"}]}, /dialogue effacer @a, /dialogue actions_rapides {…} (la boîte de la touche G)", cheat: true },
    Spec { name: "repere", alias: "waypoint", args: &[(Arg::Text, true)], help: "Points de passage : /repere liste, /repere modifier <cible> couleur <nom>|hex <RRGGBB>|reinit, /repere modifier <cible> style definir <rond|noeud>|reinit", cheat: true },
    Spec { name: "attribut", alias: "attribute", args: &[(Arg::Text, true)], help: "Attributs : /attribut <cible> <attribut> lire|base lire|base definir <v>|base reinit|modificateur ajouter <nom> <v> <operation>|modificateur retirer <nom>|modificateur valeur lire <nom>", cheat: true },
    Spec { name: "filtre", alias: "posteffect", args: &[(Arg::Text, true)], help: "Effet d'écran : /filtre @s inverser|kappa|jorogumo|flou|aucun", cheat: true },
    Spec { name: "expulser", alias: "kick", args: &[(Arg::Text, true)], help: "Expulser : /expulser <cibles> [raison]", cheat: true },
    Spec { name: "bannir", alias: "ban", args: &[(Arg::Text, true)], help: "Bannir : /bannir <nom> [raison]", cheat: true },
    Spec { name: "bannir_ip", alias: "ban-ip", args: &[(Arg::Text, true)], help: "Bannir une adresse : /bannir_ip <adresse|joueur> [raison]", cheat: true },
    Spec { name: "bannis", alias: "banlist", args: &[(Arg::Text, false)], help: "Les bannis : /bannis [joueurs|ips]", cheat: true },
    Spec { name: "gracier", alias: "pardon", args: &[(Arg::Text, true)], help: "Gracier : /gracier <nom>", cheat: true },
    Spec { name: "gracier_ip", alias: "pardon-ip", args: &[(Arg::Text, true)], help: "Gracier une adresse : /gracier_ip <adresse>", cheat: true },
    Spec { name: "operateur", alias: "op", args: &[(Arg::Text, true)], help: "Opérateur : /operateur <nom> (il lance les commandes de triche)", cheat: true },
    Spec { name: "destituer", alias: "deop", args: &[(Arg::Text, true)], help: "Plus opérateur : /destituer <nom>", cheat: true },
    Spec { name: "liste_blanche", alias: "whitelist", args: &[(Arg::Text, true)], help: "Liste blanche : /liste_blanche ajouter|retirer <nom>, liste, activer, desactiver, recharger", cheat: true },
    Spec { name: "sauver", alias: "save-all", args: &[(Arg::Text, false)], help: "Sauvegarder : /sauver [tout|activer|desactiver]", cheat: true },
    Spec { name: "arreter", alias: "stop", args: &[(Arg::Text, false)], help: "Arrêter le serveur (après une sauvegarde)", cheat: true },
    Spec { name: "inactivite", alias: "setidletimeout", args: &[(Arg::Text, true)], help: "Expulser les inactifs : /inactivite <minutes> (0 : jamais)", cheat: true },
    Spec { name: "transferer", alias: "transfer", args: &[(Arg::Text, true)], help: "Envoyer vers un autre serveur : /transferer <hôte> [port] [cibles]", cheat: true },
    Spec { name: "profil", alias: "fetchprofile", args: &[(Arg::Text, true)], help: "Profil d'un joueur : /profil nom <nom>, /profil id <identifiant>, /profil entite <cible> (copier, donner sa tête, son wara-ningyō)", cheat: true },
    Spec { name: "paquet", alias: "datapack", args: &[(Arg::Text, true)], help: "Les paquets de données (paquets/ du monde) : /paquet liste [disponibles|actifs], activer <paquet> [premier|dernier|avant <paquet>|apres <paquet>], desactiver <paquet>, creer <nom> <description>", cheat: true },
    Spec { name: "epreuve", alias: "test", args: &[(Arg::Text, true)], help: "Les épreuves (shiken) : /epreuve lancer <épreuves> [fois] [jusqu_a_l_echec] [rotation] [par_rangée], lancer_plusieurs, lancer_ici, lancer_proche, lancer_vise, relancer_echecs, verifier, trouver, remettre_proche|ici|vise, effacer_vise|ici|tout [rayon], arreter, pos [nom], creer <nom> [largeur [hauteur profondeur]]", cheat: true },
    Spec { name: "version", alias: "ver", args: &[(Arg::Text, false)], help: "La version du jeu et du protocole", cheat: false },
    Spec { name: "recharger", alias: "reload", args: &[(Arg::Text, false)], help: "Relire les données gardées à part (équipes, barres, bannis, tableau…)", cheat: true },
    Spec { name: "mesure", alias: "perf", args: &[(Arg::Text, false)], help: "Mesures : /mesure, /mesure demarrer, /mesure arreter", cheat: true },
    Spec { name: "graine", alias: "seed", args: &[], help: "Affiche la graine du monde", cheat: false },
    Spec { name: "liste", alias: "list", args: &[], help: "Liste les joueurs connectés", cheat: false },
    Spec { name: "dire", alias: "say", args: &[(Arg::Text, true)], help: "Annonce un message à tous", cheat: false },
    Spec { name: "moi", alias: "me", args: &[(Arg::Text, true)], help: "Décrit une action : « * Joueur ... »", cheat: false },
    Spec { name: "msg", alias: "tell", args: &[(Arg::Player, true), (Arg::Text, true)], help: "Message privé à un joueur", cheat: false },
];

/// Les meteos de `/meteo`.
pub const WEATHERS: [&str; 3] = ["clair", "pluie", "orage"];
pub const MODES: [&str; 4] = ["survie", "creatif", "aventure", "spectateur"];
pub const DIFFICULTIES: [&str; 4] = ["paisible", "facile", "normale", "difficile"];
/// Moments de la journee et l'heure correspondante.
pub const TIMES: [(&str, f64); 6] = [("aube", 6.0), ("jour", 8.0), ("midi", 12.0), ("crepuscule", 18.0), ("nuit", 20.0), ("minuit", 0.0)];
/// Creatures que l'on peut invoquer.
pub const MOBS: [(&str, crate::mobs::Espece); 138] = [
    ("cerf", mk::COW),
    ("sanglier", mk::PIG),
    ("tanuki", mk::SHEEP),
    ("grue", mk::CHICKEN),
    ("oni", mk::ZOMBIE),
    ("squelette", mk::SKELETON),
    ("araignee", mk::SPIDER),
    ("lanterne", mk::BOMBYX),
    ("yurei", mk::SHADE),
    ("wanyudo", mk::BRAISIER),
    ("ryujin", mk::WYRM),
    ("villageois", mk::VILLAGER),
    ("mitsubachi", mk::BEE),
    ("chariot", mk::CART),
    ("fune", mk::BOAT),
    ("chariot_malle", mk::CHEST_CART),
    ("chariot_entonnoir", mk::HOPPER_CART),
    ("chariot_poudre", mk::TNT_CART),
    ("kikansha", mk::FURNACE_CART),
    ("meirei_guruma", mk::GURUMA),
    ("shirushi", mk::SHIRUSHI),
    ("sawari", mk::SAWARI),
    ("kazari_bloc", mk::KAZARI_BAN),
    ("kazari_objet", mk::KAZARI_MONO),
    ("kazari_texte", mk::KAZARI_MOJI),
    ("daidarabotchi", mk::DAIDARABOTCHI),
    ("kitsune_tsuki", mk::KITSUNE_TSUKI),
    ("noroi_guruma", mk::NOROI_GURUMA),
    ("wara_ningyo", mk::WARA_NINGYO),
    ("kakejiku", mk::KAKEJIKU_E),
    ("tokonoma", mk::TOKONOMA_E),
    ("hotaru_tokonoma", mk::HOTARU_E),
    ("fune_malle", mk::CHEST_BOAT),
    ("canoe", mk::CANOE),
    ("chariot_bache", mk::CHARIOT),
    ("brouette", mk::BROUETTE),
    ("charrette", mk::CHARRETTE),
    ("bateau_a_aubes", mk::VAPEUR),
    ("locomotive", mk::LOCOMOTIVE),
    ("voiture_de_train", mk::VOITURE),
    ("montgolfiere", mk::MONTGOLFIERE),
    ("canoe_laque", mk::CANOE_LAQUE),
    ("luge", mk::LUGE),
    ("diligence_postale", mk::POSTALE),
    ("telesiege", mk::TELESIEGE),
    ("cabine", mk::CABINE),
    ("locomotive_a_cremaillere", mk::CREMAILLERE),
    ("bob_a_quatre", mk::BOB),
    ("express_des_cimes", mk::EXPRESS_CIMES),
    ("grande_cabine", mk::GRANDE_CABINE),
    ("motrice_du_japon", mk::RAMES[0][0]),
    ("rame_du_japon", mk::RAMES[0][1]),
    ("motrice_des_usa", mk::RAMES[1][0]),
    ("rame_des_usa", mk::RAMES[1][1]),
    ("motrice_de_suisse", mk::RAMES[2][0]),
    ("rame_de_suisse", mk::RAMES[2][1]),
    ("motrice_du_shinkansen", mk::RAMES[3][0]),
    ("rame_du_shinkansen", mk::RAMES[3][1]),
    ("wagon_salon", mk::WAGON_SALON),
    ("locomotive_du_pacifique", mk::LOCO_PACIFIQUE),
    ("okami", mk::OKAMI),
    ("neko", mk::NEKO),
    ("uma", mk::UMA),
    ("roba", mk::ROBA),
    ("raba", mk::RABA),
    ("kamoshika", mk::KAMOSHIKA),
    ("rakuda", mk::RAKUDA),
    ("hone-uma", mk::HONE_UMA),
    ("kusare-uma", mk::KUSARE_UMA),
    ("karakuri", mk::KARAKURI),
    ("ika", mk::IKA),
    ("hotaru-ika", mk::HOTARU_IKA),
    ("saba", mk::SABA),
    ("sake", mk::SAKE),
    ("fugu", mk::FUGU),
    ("nettaigyo", mk::NETTAIGYO),
    ("usagi", mk::USAGI),
    ("yagi", mk::YAGI),
    ("umigame", mk::UMIGAME),
    ("panda", mk::PANDA),
    ("higuma", mk::HIGUMA),
    ("gama", mk::GAMA),
    ("otamajakushi", mk::OTAMA),
    ("komori", mk::KOMORI),
    ("koke-shika", mk::KOKE_SHIKA),
    ("baku", mk::BAKU),
    ("senzanko", mk::SENZANKO),
    ("kitsune", mk::KITSUNE),
    ("mejiro", mk::MEJIRO),
    ("yamaneko", mk::YAMANEKO),
    ("iruka", mk::IRUKA),
    ("osanshouo", mk::OSANSHOUO),
    ("omugai", mk::OMUGAI),
    ("kesaran", mk::KESARAN),
    ("suna-oni", mk::SUNA_ONI),
    ("funayurei", mk::FUNAYUREI),
    ("yuki-bushi", mk::YUKI_BUSHI),
    ("doro-bushi", mk::DORO_BUSHI),
    ("kare-bushi", mk::KARE_BUSHI),
    ("jorogumo", mk::JOROGUMO),
    ("nuppeppo", mk::NUPPEPPO),
    ("yamauba", mk::YAMAUBA),
    ("ishi-mushi", mk::ISHI_MUSHI),
    ("makura-gaeshi", mk::MAKURA),
    ("tsukimono", mk::TSUKIMONO),
    ("kodama", mk::KODAMA_MOB),
    ("kamaitachi", mk::KAMAITACHI),
    ("kusare-omugai", mk::KUSARE_OMUGAI),
    ("sango-omugai", mk::SANGO_OMUGAI),
    ("miira-rakuda", mk::MIIRA_RAKUDA),
    ("shachihoko", mk::SHACHIHOKO),
    ("o-shachihoko", mk::O_SHACHIHOKO),
    ("io-mochi", mk::IO_MOCHI),
    ("nio", mk::NIO),
    ("yuki-daruma", mk::YUKI_DARUMA),
    ("gyoshonin", mk::GYOSHONIN),
    ("nobushi", mk::NOBUSHI),
    ("sanzoku", mk::SANZOKU),
    ("onmyoji", mk::ONMYOJI),
    ("shikigami", mk::SHIKIGAMI),
    ("ushi-oni", mk::USHI_ONI),
    ("gaki", mk::GAKI),
    ("okubi", mk::OKUBI),
    ("yogan-nuppeppo", mk::YOGAN_NUPPE),
    ("gashadokuro", mk::GASHADOKURO),
    ("yama-inoshishi", mk::YAMA_INOSHISHI),
    ("tatari-gami", mk::TATARIGAMI),
    ("inoshishi-bito", mk::INOSHISHI_BITO),
    ("inoshishi-musha", mk::INOSHISHI_MUSHA),
    ("yogan-gani", mk::YOGAN_GANI),
    ("tama-mushi", mk::TAMA_MUSHI),
    ("reiseki", mk::REISEKI),
    ("sazae-oni", mk::SAZAE_ONI),
    ("orochi", mk::OROCHI),
    ("kuraoni", mk::KURAONI),
    ("yoroi-kake", mk::YOROI_KAKE),
    ("zabuton", mk::ZABUTON),
    ("ittan-momen", mk::ITTAN_MOMEN),
];

/// Longueur maximale d'un message.
pub const MAX_LEN: usize = 120;

pub fn find(name: &str) -> Option<&'static Spec> {
    let name = plain(name);
    COMMANDS.iter().find(|c| c.name == name || c.alias == name)
}

/// Mode d'emploi d'une commande : « /mode <mode> [joueur] ».
pub fn usage(spec: &Spec) -> String {
    let mut out = format!("/{}", spec.name);
    for (arg, required) in spec.args {
        let word = match arg {
            Arg::Mode => "mode",
            Arg::Difficulty => "difficulté",
            Arg::Time => "moment ou heure",
            Arg::Player => "joueur",
            Arg::Item => "objet",
            Arg::Count => "quantité",
            Arg::Mob => "créature",
            Arg::Effect => "effet ou retirer",
            Arg::Weather => "clair, pluie ou orage",
            Arg::Place => "x y z ou joueur",
            Arg::Command => "commande",
            Arg::Text => "texte",
            Arg::Rule => "règle",
            Arg::Block => "bloc",
            Arg::Coord => "coordonnée",
        };
        out += &if *required { format!(" <{word}>") } else { format!(" [{word}]") };
    }
    out
}

/// Minuscules sans accents : « Créatif » et « creatif » se valent.
pub fn plain(s: &str) -> String {
    s.chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'à' | 'â' | 'ä' | 'ā' => 'a',
            'é' | 'è' | 'ê' | 'ë' | 'ē' => 'e',
            'î' | 'ï' | 'ī' => 'i',
            // Les voyelles longues du japonais (kikyō, gunjō, ryūjin) s'ecrivent sans leur trait.
            'ô' | 'ö' | 'ō' => 'o',
            'ù' | 'û' | 'ü' | 'ū' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

/// Nom d'un objet dans une commande : son nom affiche, en minuscules, les espaces en tirets bas.
pub fn item_word(id: Id) -> String {
    mot(&items::name(id))
}

/// Le mot d'un nom affiche : « Tronc de sugi » s'ecrit « tronc_de_sugi ».
pub fn mot(nom: &str) -> String {
    let mut out = String::new();
    for c in plain(nom).chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('_') && !out.is_empty() {
            out.push('_');
        }
    }
    out.trim_end_matches('_').to_string()
}

/// Les objets du jeu, sans les blocs : objets, outils, armes et armures.
fn plain_items() -> impl Iterator<Item = Id> {
    (256..items::ITEM_END)
        .chain(items::TOOL_BASE..items::TOOL_BASE + 20)
        .chain(items::COOKED_RICE..items::MORE_END)
        .chain(items::TOOL4_BASE..=items::SHIELD)
        .chain(items::TAMA_SHARD..items::REALM_END)
        .chain(items::WASHI..items::LORE_END)
        .chain(items::TOKKURI..items::ALCHEMY_END)
        .chain(items::ARMOR_BASE..items::ARMOR_END)
        // Le verrou de l'artisan karakuri n'est pas un objet a donner.
        .chain((items::EXTRA_BASE..items::EXTRA_END).filter(|id| *id != items::LOCKED_SLOT))
        .chain(items::wood_funes())
        .chain(items::LATE_BASE..items::LATE_END)
        // Ceux des pays (voir `apport`).
        .chain(crate::apport::objets())
}

/// Ce que le jeu lui-meme donne a tenir, sans les mods : ses blocs posables, puis ses objets.
pub(crate) fn du_jeu() -> impl Iterator<Item = Id> {
    game_items()
}
fn game_items() -> impl Iterator<Item = Id> {
    crate::blocks::base_ids().filter(|id| items::place_block(*id) == Some(*id)).chain(plain_items())
}

/// Tous les objets que l'on peut tenir : blocs posables, puis objets, outils, armes et armures.
pub fn all_items() -> Vec<Id> {
    crate::blocks::all_ids().filter(|id| items::place_block(*id) == Some(*id)).chain(plain_items()).chain(crate::mods::content().items.iter().map(|d| d.id)).collect()
}

/// Objet designe par ce mot (son nom, ou son numero).
/// Mot qui designe un enchantement dans une commande : « toucher_de_soie ».
pub fn ench_word(e: u8) -> String {
    plain(crate::ench::DEFS[e as usize].name).replace(' ', "_")
}

pub fn ench_from(word: &str) -> Option<u8> {
    let word = plain(word);
    (0..crate::ench::COUNT).find(|e| ench_word(*e) == word)
}

pub fn item_from(word: &str) -> Option<Id> {
    let word = plain(word);
    if let Ok(n) = word.parse::<Id>() {
        // Un bloc se tient s'il se pose ; un objet, s'il est de la liste.
        let bloc = crate::blocks::is_block_item(n) && items::place_block(n) == Some(n);
        return (bloc || crate::mods::with_item(n, |_| ()).is_some() || (n < crate::registre::PAYS && plain_items().any(|i| i == n))).then_some(n);
    }
    if let Some(id) = game_words().0.get(&word) {
        // Ce qu'un pays apporte ne prend pas son mot a un mod, qui a pu l'avoir avant lui.
        return if *id < crate::registre::PAYS { Some(*id) } else { crate::mods::item_by_word(&word).or(Some(*id)) };
    }
    crate::mods::item_by_word(&word).or_else(|| old_word(&word)).or_else(|| crate::apport::par_mot_nu(&word))
}

/// Le bloc du jeu designe par ce mot, posable ou non (l'eau, le feu) ; pas ceux des mods.
pub fn block_from(word: &str) -> Option<crate::blocks::B> {
    let word = plain(word);
    game_words().1.get(&word).copied().or_else(|| old_word(&word)).or_else(|| crate::apport::par_mot_nu(&word).filter(|b| crate::blocks::is_block_item(*b)))
}

/// Le mot de chaque objet et de chaque bloc du jeu, calcule une fois : chercher par son nom ne relit pas tout le
/// catalogue a chaque fois (une ligne de commande, un coffre que garnit un mode). Quand deux objets portent le
/// meme mot, le premier de la liste le garde, comme avant.
fn game_words() -> &'static (std::collections::HashMap<String, Id>, std::collections::HashMap<String, crate::blocks::B>) {
    static WORDS: std::sync::OnceLock<(std::collections::HashMap<String, Id>, std::collections::HashMap<String, crate::blocks::B>)> = std::sync::OnceLock::new();
    WORDS.get_or_init(|| {
        let (mut held, mut blocks) = (std::collections::HashMap::new(), std::collections::HashMap::new());
        for id in game_items() {
            held.entry(item_word(id)).or_insert(id);
        }
        for b in crate::blocks::base_ids() {
            blocks.entry(item_word(b)).or_insert(b);
        }
        (held, blocks)
    })
}

/// Les anciens mots, que les modes et les scripts deja ecrits gardent : la fourrure etait toute blanche, le futon
/// aussi ; les bois n'avaient pas encore leurs essences.
pub fn old_word(word: &str) -> Option<Id> {
    match plain(word).as_str() {
        "fourrure" => Some(crate::blocks::WOOL as Id),
        "futon" => Some(crate::blocks::BED as Id),
        // Les bois d'avant les essences.
        "tronc_de_cedre" => Some(crate::blocks::LOG as Id),
        "feuilles" => Some(crate::blocks::LEAVES as Id),
        "jeune_cerisier" => Some(crate::blocks::SAPLING as Id),
        "feuillage_de_cedre" => Some(crate::blocks::CEDAR_LEAVES as Id),
        "feuillage_d_erable" => Some(crate::blocks::MAPLE_LEAVES as Id),
        // Les postes d'avant les vraies interfaces (docs/plan-postes.md).
        "fourneau_kamado" => Some(crate::blocks::FURNACE as Id),
        "gril_shichirin" => Some(crate::blocks::SMOKER as Id),
        "autel_d_enchantement" => Some(crate::blocks::ENCHANT_TABLE as Id),
        // Les circuits d'avant le vrai courant (docs/plan-science.md).
        "minerai_de_reiseki" => Some(crate::blocks::VOLT_ORE as Id),
        "minerai_de_reiseki_allume" => Some(crate::blocks::VOLT_ORE_LIT as Id),
        "poudre_de_reiseki" => Some(items::VOLT_DUST),
        "fil_de_reiseki" => Some(crate::blocks::WIRE as Id),
        "bloc_de_reiseki" => Some(crate::blocks::VOLT_BLOCK as Id),
        "rail_de_reiseki" => Some(crate::blocks::POWERED_RAIL as Id),
        "lanterne_hitodama" => Some(crate::blocks::SIGTORCH as Id),
        "relais_ofuda" => Some(crate::blocks::REPEATER as Id),
        "balance_onmyo" => Some(crate::blocks::COMPARATOR as Id),
        "daruma_guetteur" => Some(crate::blocks::OBSERVER as Id),
        "cadran_solaire" => Some(crate::blocks::SUNDIAL as Id),
        _ => None,
    }
}

pub fn index_of(list: &[&str], word: &str) -> Option<u8> {
    let word = plain(word);
    // Le numero est accepte aussi, comme le debut du mot s'il n'y a pas d'ambiguite.
    if let Ok(n) = word.parse::<usize>() {
        return (n < list.len()).then_some(n as u8);
    }
    let hits: Vec<usize> = (0..list.len()).filter(|i| list[*i].starts_with(&word)).collect();
    list.iter().position(|w| *w == word).or((hits.len() == 1 && !word.is_empty()).then(|| hits[0])).map(|i| i as u8)
}

/// Heure du jour (0 a 24) designee par ce mot.
pub fn hour_from(word: &str) -> Option<f64> {
    let word = plain(word);
    TIMES.iter().find(|t| t.0 == word).map(|t| t.1).or_else(|| word.parse::<f64>().ok().filter(|h| (0.0..=24.0).contains(h)))
}

/// Le mot d'une creature (celui de `/invoquer`), ou « creature ».
pub fn mob_word(kind: crate::mobs::Espece) -> &'static str {
    MOBS.iter().find(|m| m.1 == kind).map(|m| m.0).or_else(|| crate::betes::fiche(kind).map(|b| b.mot)).unwrap_or("creature")
}

/// La creature que nomme un mot : une bete du jeu, ou une vraie espece par son nom savant (« passer_domesticus »).
pub fn mob_from(word: &str) -> Option<crate::mobs::Espece> {
    mob_du_jeu(word).or_else(|| crate::planete::especes::du_nom(word))
}

/// Les betes que le jeu nomme lui-meme.
pub(crate) fn mob_du_jeu(word: &str) -> Option<crate::mobs::Espece> {
    let word = plain(word);
    MOBS.iter().find(|m| m.0 == word).map(|m| m.1).or_else(|| crate::betes::toutes().find(|e| crate::betes::fiche(*e).is_some_and(|b| b.mot == word))).or(match word.as_str() {
        // G17 : les entites techniques gardent aussi leur nom de Minecraft, que les cartes ecrivent partout.
        "marker" => Some(mk::SHIRUSHI),
        "interaction" => Some(mk::SAWARI),
        "block_display" => Some(mk::KAZARI_BAN),
        "item_display" => Some(mk::KAZARI_MONO),
        "text_display" => Some(mk::KAZARI_MOJI),
        // G19 : les creatures de commande aussi.
        "giant" => Some(mk::DAIDARABOTCHI),
        "illusioner" => Some(mk::KITSUNE_TSUKI),
        "spawner_minecart" => Some(mk::NOROI_GURUMA),
        "mannequin" => Some(mk::WARA_NINGYO),
        // G105 : les entités accrochées.
        "painting" => Some(mk::KAKEJIKU_E),
        "item_frame" => Some(mk::TOKONOMA_E),
        "glow_item_frame" => Some(mk::HOTARU_E),
        _ => None,
    })
}

/// Valeurs possibles d'un argument.
fn options(arg: Arg, players: &[String]) -> Vec<String> {
    let own = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    match arg {
        Arg::Mode => own(&MODES),
        Arg::Difficulty => own(&DIFFICULTIES),
        Arg::Time => TIMES.iter().map(|t| t.0.to_string()).collect(),
        // Les selecteurs de Minecraft : le plus proche, tous, un au hasard, soi-meme.
        Arg::Player => ["@p", "@a", "@r", "@s"].iter().map(|s| s.to_string()).chain(players.iter().cloned()).collect(),
        Arg::Item => crate::creatif::catalogue().iter().map(|o| o.mot.clone()).collect(),
        Arg::Block => crate::blocks::all_ids().filter(|id| items::place_block(*id) == Some(*id)).map(item_word).collect(),
        Arg::Rule => crate::gamerules::DEFS.iter().map(|d| d.key.to_string()).collect(),
        Arg::Coord => vec!["~".to_string()],
        Arg::Mob => MOBS.iter().map(|m| m.0.to_string()).chain(crate::betes::toutes().filter_map(crate::betes::fiche).map(|b| b.mot.to_string())).collect(),
        Arg::Weather => own(&WEATHERS),
        Arg::Effect => std::iter::once("retirer".to_string()).chain(crate::effects::DEFS.iter().map(|d| d.key.to_string())).collect(),
        Arg::Place => players.to_vec(),
        Arg::Command => COMMANDS.iter().map(|c| c.name.to_string()).collect(),
        Arg::Count | Arg::Text => Vec::new(),
    }
}

/// Ce que l'on peut taper a la place du dernier mot de `input` : noms de commandes apres le « / »,
/// puis valeurs de l'argument en cours. Vide si la ligne n'est pas une commande ou si rien ne convient.
pub fn suggest(input: &str, players: &[String], cheats: bool) -> Vec<String> {
    let Some(rest) = input.strip_prefix('/') else { return Vec::new() };
    let words: Vec<&str> = rest.split(' ').collect();
    let last = plain(words.last().copied().unwrap_or(""));
    let pool = if words.len() <= 1 {
        // Les commandes de triche ne sont proposees que si le monde les permet.
        let mods = crate::mods::content();
        COMMANDS.iter().filter(|c| cheats || !c.cheat).map(|c| c.name.to_string()).chain(mods.commands.iter().map(|c| c.0.clone())).collect()
    } else {
        let Some(spec) = find(words[0]) else { return Vec::new() };
        match spec.args.get(words.len() - 2) {
            Some((arg, _)) => options(*arg, players),
            None => Vec::new(),
        }
    };
    // D'abord ce qui commence par ce qui est tape, puis ce qui le contient.
    let mut out: Vec<String> = pool.iter().filter(|w| plain(w).starts_with(&last)).cloned().collect();
    if !last.is_empty() {
        out.extend(pool.iter().filter(|w| !plain(w).starts_with(&last) && plain(w).contains(&last)).cloned());
    }
    out.dedup();
    // Un seul choix, deja tape en entier : il n'y a plus rien a proposer.
    if out.len() == 1 && plain(&out[0]) == last {
        out.clear();
    }
    out
}

/// Remplace le dernier mot de `input` par `choice`.
pub fn complete(input: &str, choice: &str) -> String {
    let cut = input.rfind(' ').map_or(1.min(input.len()), |i| i + 1);
    format!("{}{} ", &input[..cut], choice)
}

/// Mode d'emploi de la commande en cours de frappe, s'il y en a une de reconnue.
pub fn hint(input: &str) -> Option<String> {
    let rest = input.strip_prefix('/')?;
    let name = rest.split(' ').next()?;
    if !rest.contains(' ') {
        return None;
    }
    find(name).map(|s| format!("{} - {}", usage(s), s.help)).or_else(|| {
        // Une commande de mod : son nom et l'aide que le mod a donnee.
        let (mods, name) = (crate::mods::content(), plain(name));
        mods.commands.iter().find(|c| c.0 == name).map(|c| if c.1.is_empty() { format!("/{}", c.0) } else { format!("/{} - {}", c.0, c.1) })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un pays ne prend pas le mot d'une chose qui existait avant lui : les modes et les commandes s'en servent.
    #[test]
    fn un_pays_ne_vole_pas_un_mot() {
        let mut vus: std::collections::HashMap<String, Id> = std::collections::HashMap::new();
        for id in game_items() {
            let mot = item_word(id);
            let neuf = id >= crate::registre::PAYS;
            if let Some(avant) = vus.get(&mot).copied().or_else(|| old_word(&mot).filter(|a| *a != id)) {
                assert!(!neuf || avant == id, "{mot} est deja le mot de {}", items::name(avant));
            }
            vus.entry(mot).or_insert(id);
        }
    }

    #[test]
    fn commands_are_found_by_either_name() {
        assert_eq!(find("mode").map(|c| c.name), Some("mode"));
        assert_eq!(find("GAMEMODE").map(|c| c.name), Some("mode"));
        assert_eq!(find("Difficulté").map(|c| c.name), Some("difficulte"));
        assert!(find("abracadabra").is_none());
        assert_eq!(usage(find("donner").unwrap()), "/donner <objet> [quantité] [joueur]");
        // Pas de doublon entre noms et alias.
        let mut seen = std::collections::HashSet::new();
        for c in COMMANDS {
            assert!(seen.insert(c.name) && seen.insert(c.alias), "nom en double : {}", c.name);
        }
    }

    #[test]
    fn words_name_modes_items_and_times() {
        assert_eq!(index_of(&MODES, "créatif"), Some(1));
        assert_eq!(index_of(&MODES, "spec"), Some(3), "un debut sans ambiguite suffit");
        assert_eq!(index_of(&MODES, "s"), None, "survie ou spectateur ?");
        assert_eq!(index_of(&MODES, "2"), Some(2));
        assert_eq!(index_of(&DIFFICULTIES, "paisible"), Some(0));
        assert_eq!(hour_from("midi"), Some(12.0));
        assert_eq!(hour_from("17.5"), Some(17.5));
        assert_eq!(hour_from("99"), None);
        assert_eq!(mob_from("Oni"), Some(mk::ZOMBIE));
        // Chaque objet a un mot qui le retrouve.
        assert_eq!(item_word(items::DIAMOND), "diamant");
        assert_eq!(item_from("diamant"), Some(items::DIAMOND));
        assert_eq!(item_from("lingot_d_or"), Some(items::GOLD_INGOT));
        // Les voyelles longues du japonais se tapent sans leur trait.
        assert_eq!((item_word(items::GUNJO), item_word(crate::flowers::KIKYO as Id)), ("gunjo".to_string(), "kikyo".to_string()));
        assert_eq!((item_from("gunjo"), item_from("Gunjō"), item_from("bloc_de_gunjo")), (Some(items::GUNJO), Some(items::GUNJO), Some(crate::blocks::GUNJO_BLOCK as Id)));
        assert_eq!(item_from(&items::DIAMOND.to_string()), Some(items::DIAMOND));
        assert_eq!(item_from("licorne"), None);
        for id in all_items() {
            let word = item_word(id);
            assert!(!word.is_empty() && !word.contains(' '), "mot invalide pour l'objet {id}");
            assert!(item_from(&word).is_some());
        }
    }

    #[test]
    fn suggestions_follow_what_is_typed() {
        let players = vec!["Aiko".to_string(), "Ren".to_string()];
        // Pas une commande : rien.
        assert!(suggest("bonjour", &players, true).is_empty());
        // Juste « / » : toutes les commandes ; sans triche, seulement les autres.
        assert_eq!(suggest("/", &players, true).len(), COMMANDS.len());
        let free = suggest("/", &players, false);
        assert!(free.contains(&"aide".to_string()) && !free.contains(&"donner".to_string()));
        assert_eq!(suggest("/di", &players, true), ["difficulte", "disperser", "dialogue", "dire"]);
        // Apres la commande : les valeurs de l'argument.
        assert_eq!(suggest("/mode ", &players, true), MODES);
        assert_eq!(suggest("/mode cr", &players, true), ["creatif"]);
        // Les selecteurs de Minecraft, puis les joueurs.
        let mut all = vec!["@p".to_string(), "@a".to_string(), "@r".to_string(), "@s".to_string()];
        all.extend(players.iter().cloned());
        assert_eq!(suggest("/mode creatif ", &players, true), all);
        assert_eq!(suggest("/mode creatif a", &players, true), ["Aiko", "@a"]);
        assert!(suggest("/mode creatif", &players, true).is_empty(), "deja complet");
        assert!(suggest("/donner katana", &players, true).iter().all(|w| w.contains("katana")));
        assert!(suggest("/donner katana", &players, true).len() >= 4);
        assert!(suggest("/graine ", &players, true).is_empty());
        // La completion remplace le mot en cours.
        assert_eq!(complete("/mo", "mode"), "/mode ");
        assert_eq!(complete("/mode cr", "creatif"), "/mode creatif ");
        assert_eq!(complete("/mode ", "survie"), "/mode survie ");
        assert!(hint("/mode ").unwrap().starts_with("/mode <mode> [joueur]"));
        assert!(hint("/mo").is_none());
    }
}
