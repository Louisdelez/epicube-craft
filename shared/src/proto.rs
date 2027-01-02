//! Protocole reseau : messages binaires prefixes par leur longueur (u32 LE).
use crate::items::Slot;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::io::{self, Read, Write};

/// 52 : les chunks voyagent compresses (`chunk::wire`).
/// 53 : les lots de chunks et leurs accuses (`ServerMsg::ChunkBatch`, `ClientMsg::ChunkAck`), les chunks oublies
/// ensemble (`ServerMsg::UnloadMany`).
/// 54 : l'anneau lointain (`ServerMsg::FarChunk`).
/// 55 : la vie des creatures (`ServerMsg::MobHealth`), que lisent les extensions.
/// 56 : la saturation et l'epuisement du joueur (`ServerMsg::Satiety`), que lisent les extensions.
/// Bit du genre d'un projectile (`ServerMsg::ProjSpawn`) deja fiche dans un bloc.
pub const PLANTED: u32 = 1 << 31;

/// 60 : les bisons, les cordes et l'atlas des USA (`ServerMsg::Corde`, `ServerMsg::Page`, `ServerMsg::Bearings`).
/// 63 : lot C4 du plan de la Terre, les mondes cubiques (`ServerMsg::Cube`, `ServerMsg::CubesOublies`,
/// `ServerMsg::Toit`).
/// 64 : lot C8, le toit voyage emballe (`cube::toit_emballer`).
/// 65 : lot S6, les tuiles d'horizon (`ClientMsg::Horizon`, `ServerMsg::Horizon`).
/// 66 : lot V1, les milieux de la Terre dans `ServerMsg::Toit`, et des tuiles d'horizon qui disent leur sol.
/// 67 : etape 7, les cartes de la Terre disent leur lieu (`ServerMsg::Ezu`), la carte du monde (`ServerMsg::CarteDuMonde`,
/// `ClientMsg::Naitre`).
/// 73 : les engins (`ServerMsg::Engin`, `ServerMsg::EnginPos`, `ClientMsg::Engin`), les courroies.
/// 75 : les ouvrages et leurs machines (`ateliers`).
/// 76 : la bibliotheque de schemas quitte le serveur du monde : elle est mondiale (`annuaire/src/schemas.rs`).
/// 81 : la hauteur des liquides dans leurs metadonnees (`liquide`), les vrais gestes (`ServerMsg::VraisGestes`).
/// 82 : les objets par terre disent combien ils sont (`ServerMsg::DropSpawn`).
pub const PROTOCOL_VERSION: u32 = 82;

/// Nature d'une ligne de chat.
/// La plateforme d'ou joue quelqu'un : un petit logo l'indique a cote de son pseudo.
pub mod platform {
    pub const PC: u8 = 0;
    pub const MOBILE: u8 = 1;
    pub const WEB: u8 = 2;
    pub const TV: u8 = 3;
    pub const ROBLOX: u8 = 4;

    /// La plateforme de ce programme. Les autres numeros restent ceux des versions en pause (web, mobile,
    /// television, Roblox) : le serveur les reconnait toujours.
    pub fn here() -> u8 {
        PC
    }

    pub fn name(p: u8) -> &'static str {
        match p {
            MOBILE => "mobile",
            WEB => "navigateur",
            TV => "télévision",
            ROBLOX => "Roblox",
            _ => "ordinateur",
        }
    }
}

pub mod chat {
    /// Message d'un joueur.
    pub const SAY: u8 = 0;
    /// Annonce du jeu ou reponse a une commande.
    pub const INFO: u8 = 1;
    /// Commande refusee ou mal ecrite.
    pub const ERROR: u8 = 2;
    /// Message prive.
    pub const WHISPER: u8 = 3;
    /// G12 : texte de commande (`/texte`), blanc et sans bruit, avec ses couleurs.
    pub const RAW: u8 = 4;
}

/// Touches d'un passager qui conduit (`ClientMsg::Steer`) : avancer, reculer, tourner a gauche, a droite.
pub mod steer {
    pub const FORWARD: u8 = 1;
    pub const BACK: u8 = 2;
    pub const LEFT: u8 = 4;
    pub const RIGHT: u8 = 8;
    /// Le cavalier court (le rakuda prend alors 0,1 de vitesse).
    pub const SPRINT: u8 = 16;
    /// G10 : la touche de saut tenue : l'ittan-momen monte.
    pub const UP: u8 = 32;
}

/// Sons que le serveur fait jouer (`ServerMsg::Sound`, champ `kind`).
pub mod sound {
    /// Tambour taiko ; `pitch` de 0 a 24 demi-tons.
    pub const DRUM: u8 = 0;
    pub const EXPLOSION: u8 = 1;
    pub const LEVER: u8 = 2;
    pub const BUTTON: u8 = 3;
    /// `pitch` 0 = le piston sort, 1 = il rentre.
    pub const PISTON: u8 = 4;
    pub const DROPPER: u8 = 5;
    /// Un coup pare au bouclier.
    pub const PARRY: u8 = 6;
    pub const CHEST_OPEN: u8 = 7;
    pub const CHEST_CLOSE: u8 = 8;
    /// Un bouclier abattu par une hache.
    pub const SHIELD_DOWN: u8 = 9;
    pub const ENCHANT: u8 = 10;
    pub const ANVIL: u8 = 11;
    /// De l'experience gagnee.
    pub const XP: u8 = 12;
    /// De l'eau versee ou puisee (seau, kama).
    pub const SPLASH: u8 = 13;
    /// Une meche qui s'allume (explosif, daihachi a poudre).
    pub const FUSE: u8 = 14;
    /// La tsuna : `pitch` 0 nouee, 1 detachee, 2 cassee, 3 coupee aux ciseaux.
    pub const LEASH: u8 = 15;
    /// L'akagane ouvrage : `pitch` 0 cire posee (rayon de miel), 1 cire retiree, 2 patine grattee (hache).
    pub const COPPER: u8 = 16;
    /// L'ampoule d'akagane : `pitch` 1 elle s'allume, 0 elle s'eteint.
    pub const BULB: u8 = 17;
    /// Une porte ou une trappe : `pitch` bit 0 ouverte (sinon fermee), bits 1-2 la matiere (0 bois, 1 fer,
    /// 2 akagane), bit 3 une trappe.
    pub const DOOR: u8 = 18;
    /// Le karakuri : `pitch` 0 il s'eveille (ou est ranime), 1 il prend, 2 rien a prendre, 3 il range, 4 pas de
    /// place, 5 son tour de tete, 6 il se fige en statue, 7 la statue change de pose.
    pub const KARAKURI: u8 = 19;
    /// Une bougie rosoku : `pitch` 1 elle s'allume, 0 on la mouche.
    pub const CANDLE: u8 = 20;
    /// Le metier hataori : une banniere tissee.
    pub const LOOM: u8 = 21;
    /// Un tronc ou un bois ecorce a la hache.
    pub const STRIP: u8 = 22;
    /// Un panneau : `pitch` 0 une teinture, 1 l'encre qui luit, 2 la poche d'encre, 3 la cire, 4 un panneau cire
    /// que l'on ne peut plus ecrire.
    pub const SIGN: u8 = 23;
    /// Un tana : `pitch` 0 un objet pose, 1 repris, 2 echange, 3 une rangee echangee avec la barre, 4 le ki arrive,
    /// 5 il s'en va.
    pub const SHELF: u8 = 24;
    /// L'ishikiri-dai : une pierre taillee (la scie qui mord la pierre).
    pub const SAW: u8 = 25;
    /// La kajiba : une piece forgee (le marteau sur l'enclume).
    pub const SMITH: u8 = 26;
    /// Un livre pose sur le kendai.
    pub const BOOK: u8 = 27;
    /// Un calmar crache son encre : `pitch` 0 l'ika, 1 la hotaru-ika.
    pub const INK: u8 = 28;
    /// Un poisson : `pitch` 0 il fretille, 1 le fugu se gonfle, 2 il se degonfle, 3 pris au seau.
    pub const FISH: u8 = 29;
    /// Un usagi bondit.
    pub const HOP: u8 = 30;
    /// Le yagi : `pitch` 0 il baisse la tete, 1 il frappe, 2 une corne se brise, 3 il saute, 4 on le trait (ou le
    /// cerf).
    pub const YAGI: u8 = 31;
    /// Le tambour taiko joue un autre instrument selon le bloc qui le porte : NOTE + instrument (0 a 19).
    pub const NOTE: u8 = 32;
    /// Le horagai : `pitch` son air (0 a 7). (Apres les vingt instruments du taiko.)
    pub const HORN: u8 = 52;
    /// L'umigame et ses oeufs : `pitch` 0 elle pond, 1 un oeuf se fend, 2 il eclot, 3 il s'ecrase, 4 elle creuse.
    pub const UMIGAME: u8 = 53;
    /// Le panda : `pitch` 0 il mange, 1 il eternue, 2 il gemit dans l'orage, 3 il mord.
    pub const PANDA: u8 = 54;
    /// Le higuma : `pitch` 0 il se dresse et gronde.
    pub const HIGUMA: u8 = 55;
    /// Le gama et son frai : `pitch` 0 il pond, 1 le frai eclot, 2 l'otamajakushi devient gama, 3 il saute.
    pub const GAMA: u8 = 56;
    /// La komori : `pitch` 0 elle s'envole.
    pub const KOMORI: u8 = 57;
    /// Le koke-shika : `pitch` 0 on le tond, 1 le bol s'emplit, 2 la foudre change sa couleur.
    pub const KOKE: u8 = 58;
    /// Le baku : `pitch` 0 il renifle, 1 il fouille, 2 il deterre une graine, 3 il se releve content, 4 il
    /// mange, 5 il pond, 6 l'oeuf se fend, 7 l'oeuf eclot.
    pub const BAKU: u8 = 59;
    /// Le senzankō : `pitch` 0 il se roule, 1 il se deroule, 2 il perd une ecaille.
    pub const SENZANKO: u8 = 60;
    /// L'armure d'okami : `pitch` 0 posee, 1 otee, 2 reparee, 3 fendue un peu plus, 4 brisee.
    pub const YOROI: u8 = 61;
    /// Le kitsune : `pitch` 0 il glapit, 1 il ronfle, 2 il mord, 3 il mange, 4 il crache ce qu'il tenait, 5 il
    /// cueille des baies, 6 il crie dans la nuit, 7 il bondit.
    pub const KITSUNE: u8 = 62;
    /// Le mejiro : `pitch` 0 il chante, 1 il mange, 2 il bat des ailes, 3 il s'envole d'une epaule, 4 il se pose
    /// sur une epaule, 5 le biscuit au kakao le tue ; 16 + genre : il imite la voix de ce monstre.
    pub const MEJIRO: u8 = 63;
    /// Le yamaneko : `pitch` 0 il feule, 1 il se mefie encore (fumee), 2 il fait confiance.
    pub const YAMANEKO: u8 = 64;
    /// L'iruka : `pitch` 0 il siffle, 1 il mange, 2 il mord, 3 il saute, 4 il joue avec un objet, 5 il s'asseche.
    pub const IRUKA: u8 = 65;
    pub const OSANSHOUO: u8 = 66;
    pub const OMUGAI: u8 = 67;
    /// Le kesaran-pasaran : `pitch` 0 il chante en tenant un objet, 1 les mains vides, 2 il prend un objet, 3 on le lui
    /// reprend, 4 il lance son sac.
    pub const KESARAN: u8 = 68;
    /// L'oni : `pitch` 0 il frappe une porte en bois, 1 la porte cede, 2 il pietine des oeufs d'umigame, 3 le suna-oni
    /// noye devient oni, 4 l'oni noye devient funayurei.
    pub const ONI: u8 = 69;
    /// Le nuppeppo qui saute : `pitch` sa taille.
    pub const NUPPE: u8 = 70;
    /// Le yamauba : `pitch` 0 elle boit, 1 elle jette une fiole.
    pub const YAMAUBA: u8 = 71;
    /// Le makura-gaeshi : `pitch` 1 il pique, 2 il mord.
    pub const MAKURA: u8 = 72;
    /// Le tsukimono : `pitch` 0 l'exorcisme commence, 1 il est gueri, 2 un villageois est possede.
    pub const TSUKI: u8 = 73;
    /// La lanterne hantee : `pitch` 0 sa meche s'allume, 1 le briquet l'allume.
    pub const CHOCHIN: u8 = 74;
    /// Le kodama : `pitch` 0 il nait du coeur, 1 frappe, l'urushi suinte, 2 il tombe en poussiere.
    pub const KODAMA: u8 = 75;
    /// Le kamaitachi : `pitch` 0 il inspire avant de souffler, 1 il souffle, 2 il bondit, 3 il retombe.
    pub const KAMAITACHI: u8 = 76;
    /// Une rafale eclate : `pitch` 0 un kazedama, 1 la rafale d'un kamaitachi.
    pub const WIND: u8 = 77;
    /// Le shachihoko : `pitch` 0 il charge son rayon, 1 ses epines piquent, 2 il se debat hors de l'eau, 3 l'aine
    /// maudit (la fatigue).
    pub const SHACHI: u8 = 78;
    /// L'io-mochi : `pitch` 0 il avale un bloc, 1 il le rend (les cisailles, le seau), 2 il saute.
    pub const IO_MOCHI: u8 = 79;
    /// Un villageois : `pitch` 0 il secoue la tete, 1 il monte de niveau, 2 il prend un metier, 3 il se
    /// reassortit a son poste, 4 un echange conclu.
    pub const FOLK: u8 = 80;
    /// Le bonsho sonne.
    pub const BONSHO: u8 = 81;
    /// Le Nio : 0 son coup, 1 sa reparation, 2 son eveil.
    pub const NIO: u8 = 82;
    /// Le yuki-daruma : 0 son lancer, 1 sa kabocha otee, 2 son eveil.
    pub const YUKI_DARUMA: u8 = 83;
    /// Le gyoshonin : 0 il boit son remede, 1 son lait, 2 un echange, 3 il refuse.
    pub const GYOSHONIN: u8 = 84;
    /// Le dokyu : 0 on commence a le bander, 1 il est bande, 2 il tire.
    pub const DOKYU: u8 = 85;
    /// Le nobushi : 0 il grogne en bandant son dokyu, 1 il se rejouit.
    pub const NOBUSHI: u8 = 86;
    /// L'onmyoji : 0 il prepare un sort, 1 il appelle les shikigami, 2 les kiba, 3 le tanuki rougit, 4 il grogne.
    pub const ONMYOJI: u8 = 87;
    /// Le shikigami : 0 il fond sur sa proie, 1 il se defait.
    pub const SHIKIGAMI: u8 = 88;
    /// Les kiba mordent.
    pub const KIBA: u8 = 89;
    /// L'omamori d'immortalite sauve son porteur.
    pub const OMAMORI: u8 = 90;
    /// Le sanzoku : 0 il grogne, 1 il frappe.
    pub const SANZOKU: u8 = 91;
    /// L'ushi-oni : 0 il rugit, 1 il frappe, 2 il est etourdi.
    pub const USHI_ONI: u8 = 92;
    /// Le raid : 0 la conque des assaillants (une vague arrive), 1 le bonsho resonne (des assaillants a portee),
    /// 2 les assaillants fetent leur victoire, 3 les villageois fetent la leur.
    pub const RAID: u8 = 93;
    /// Le gaki : 0 il se fache, 1 il grogne.
    pub const GAKI: u8 = 94;
    /// L'okubi : 0 il va cracher, 1 il crache.
    pub const OKUBI: u8 = 95;
    /// Le yogan-nuppeppo bondit (la hauteur est sa taille).
    pub const YOGAN_NUPPE: u8 = 96;
    /// Le wanyudo : 0 il s'embrase, 1 il crache une boule de feu.
    pub const WANYUDO: u8 = 97;
    /// Le gashadokuro : 0 il frappe, 1 il fait claquer ses os.
    pub const GASHADOKURO: u8 = 98;
    /// Les sangliers de Yomi : 0 le yama-inoshishi charge, 1 le tatari-gami charge, 2 le yama-inoshishi devient
    /// tatari-gami.
    pub const INOSHISHI: u8 = 99;
    /// Le peuple sanglier : 0 il admire l'or, 1 il jette ce qu'il troque, 2 il se fache, 3 il devient gaki.
    pub const HITO: u8 = 100;
    /// Le yōgan-gani : 0 il s'emballe, 1 il se met a grelotter, 2 il retrouve la lave.
    pub const GANI: u8 = 101;
    /// Le Ryujin : 0 il crache son souffle, 1 il rugit sur l'autel, 2 il souffle sa brume, 3 sa tama saute ailleurs.
    pub const RYU: u8 = 102;
    /// La sazae-oni : 0 elle s'ouvre, 1 elle se ferme, 2 elle tire, 3 elle se teleporte, 4 sa balle eclate.
    pub const SAZAE: u8 = 103;
    /// Orochi : 0 il gronde, 1 il est blesse, 2 il meurt, 3 il crache un crane, 4 il s'eveille (entendu de partout),
    /// 5 il brise les blocs autour de lui.
    pub const OROCHI: u8 = 104;
    /// Le phare tōrō : 0 il s'allume, 1 il s'eteint, 2 il bourdonne, 3 un pouvoir choisi.
    pub const TORO: u8 = 105;
    /// Le mimi-goke : 0 ses vrilles claquent (il s'eveille), 1 elles se replient.
    pub const MIMI: u8 = 106;
    /// Le sakebi-goke : 0 il hurle ; 1 a 3 la profondeur gronde, de plus en plus pres ; 4 elle ecoute, en colere.
    pub const SAKEBI: u8 = 107;
    /// Kuraoni sort de terre (0), y rentre (1), rugit (2), flaire (3), charge son cri (4), crie (5), entend (6), son
    /// coeur bat (7).
    pub const KURAONI: u8 = 108;
    /// Les hanabi (0 depart, 1 eclat, 2 gros eclat, 3 scintillement) ; 4 le hidama qui allume.
    pub const HANABI: u8 = 109;
    /// Le bouton de glycine celeste pousse (0) ou fane (1).
    pub const GLYCINE: u8 = 110;
    /// Le hōi-ban s'aimante a la jishaku-ishi (0) ; la tōmegane se leve (1), se baisse (2).
    pub const HOIBAN: u8 = 111;
    /// Un ezu vierge devient un ezu dessine.
    pub const EZU: u8 = 112;
    /// Le kaimen boit l'eau (0) ; le kaimen gorge d'eau seche a Yomi (1).
    pub const KAIMEN: u8 = 113;
    /// Le kanju s'eveille (0), s'endort (1), frappe (2), bat (3).
    pub const KANJU: u8 = 114;
    /// Le suishō carillonne sous une fleche (0) ; une pousse grandit (1).
    pub const SUISHO: u8 = 115;
    /// La sasayaki-goke s'etend (0) ; une haha-goke eclot (1) ; une pousse nait de la mousse (2).
    pub const GOKE: u8 = 116;
    /// Une funki-ishi jaillit (0) ; le jet sans fin gronde (1).
    pub const KANKETSU: u8 = 117;
    /// Un objet se pose dans une tokonoma (0), y tourne (1), en tombe (2) ; un kakejiku s'accroche (3), se
    /// decroche (4).
    pub const TOKONOMA: u8 = 118;
    /// Un chikuonki commence la rekōdo `k` (k + 1) ou se tait (0).
    pub const CHIKUONKI: u8 = 119;
    /// Le hake brosse le sable (0) ou le gravier (1) a fouiller ; l'objet en sort (2, 3) ; il brosse un senzankō (4).
    pub const HAKE: u8 = 120;
    /// La jarre haniwa refuse (0), prend un objet, sa pile remplie de 1 a 64 sur 64 (1 a 64) ; elle eclate (65).
    pub const HANIWA: u8 = 121;
    /// Une bougie se pique dans un kagami-mochi (0).
    pub const KAGAMI: u8 = 122;
    /// Le yoroi-kake se pose (0), tressaille (1), se brise (2), prend ou rend une piece (3).
    pub const YOROI_KAKE: u8 = 123;
    /// L'Œil de Ryūjin se loge dans un daiza (0) ; la porte de lune s'ouvre (1, entendu partout) ; un oeil s'envole (2),
    /// se brise (3), retombe (4).
    pub const JINGU: u8 = 124;
    /// L'autel des épreuves et le coffre scellé : eveil (0), lot rendu (1), autel maudit (2), sommeil (3), naissance (4),
    /// ofuda qui lache (5), clé tournee (6), lot du coffre (7), refus (8).
    pub const SHIREN: u8 = 125;
    /// Les blocs des âmes : un irori s'allume (0), s'eteint (1) ; le tōrō de rappel se charge (2), garde le point de
    /// reapparition (3), en perd une charge (4).
    pub const TAMASHII: u8 = 126;
    /// La bourse kinchaku : un objet y entre (0), en sort (1), n'y entre pas (2), elle se vide au sol (3).
    pub const KINCHAKU: u8 = 127;
    /// Le zabuton : pose (0), on s'y assied (1), il se defait (2).
    pub const ZABUTON: u8 = 128;
    /// G8 : un taiko coiffe d'une tete joue la voix de sa creature ; `pitch` : la sorte de creature.
    pub const HEAD_VOICE: u8 = 129;
    /// G10 : le hoshi-momen se pose (0), se pose dans l'eau (1), se regonfle d'un degre (2), eclot (3) ; l'ittan-momen
    /// prend son furoshiki (4), baisse ses lunettes (5), les releve (6), mange une boule de neige (7).
    pub const ITTAN: u8 = 130;
    /// G40 : le gekka bijin s'ouvre au tick du hasard (0), s'ouvre a la suite d'un voisin (1), se ferme (2, 3),
    /// murmure sur la haigoke (4).
    pub const GEKKA: u8 = 131;
    /// G41 : la colonne de bulles : on entre dans une colonne montante (0), dans un remous (1) ; elle bouillonne (2),
    /// tourbillonne (3) ; la barque qui s'y balance clapote (4).
    pub const AWA: u8 = 132;
    /// Les creatures (voir les constantes `BETE_*`).
    pub const BETE: u8 = 133;
    /// Les blocs (voir les constantes `BLOC_*`) ; le client choisit le son d'apres le bloc la ou il sonne.
    pub const BLOC: u8 = 134;

    pub const BETE_DORO_TONDU: u8 = 0;
    pub const BETE_GRUE_POND: u8 = 1;
    pub const BETE_FUNAYUREI_LANCE: u8 = 2;
    pub const BETE_KAMOSHIKA_CRACHE: u8 = 3;
    pub const BETE_GYOSHONIN_PART: u8 = 4;
    pub const BETE_FUGU_PIQUE: u8 = 5;
    pub const BETE_MUSHA_FACHE: u8 = 6;
    pub const BETE_MUSHA_GAKI: u8 = 7;
    pub const BETE_BAKU_HUME: u8 = 8;
    pub const BETE_BAKU_CHERCHE: u8 = 9;
    pub const BETE_TRAITE_CERF: u8 = 10;
    pub const BETE_TRAITE_KOKE: u8 = 11;
    /// Les betes d'Amerique : elle gronde avant de charger, le crotale sonne, le chien de prairie siffle, la moufette
    /// asperge, la loutre casse un coquillage, la baleine souffle, le castor ronge, l'alligator claque.
    pub const BETE_GRONDE: u8 = 12;
    pub const BETE_SONNETTE: u8 = 13;
    pub const BETE_SIFFLE: u8 = 14;
    pub const BETE_JET: u8 = 15;
    pub const BETE_COQUILLAGE: u8 = 16;
    pub const BETE_SOUFFLE: u8 = 17;
    pub const BETE_RONGE: u8 = 18;
    /// Les creatures de legende : le squonk pleure, le Diable crie, le cheval du Cavalier galope, la machine crache sa
    /// vapeur, un grand coup de marteau, la Baleine blanche crève la surface, l'automate s'eveille, un grand chat feule,
    /// le bec de fer claque, un arbre se fend.
    pub const BETE_PLEURE: u8 = 19;
    pub const BETE_CRI: u8 = 20;
    pub const BETE_GALOP: u8 = 21;
    pub const BETE_VAPEUR: u8 = 22;
    pub const BETE_MARTEAU: u8 = 23;
    pub const BETE_GEANTE: u8 = 24;
    pub const BETE_AUTOMATE: u8 = 25;
    pub const BETE_MIAULE: u8 = 26;
    pub const BETE_BEC: u8 = 27;
    pub const BETE_FEND: u8 = 28;

    pub const BLOC_BALANCE: u8 = 0;
    pub const BLOC_SHIMENAWA_TENDUE: u8 = 1;
    pub const BLOC_SHIMENAWA_RELACHEE: u8 = 2;
    pub const BLOC_SHIMENAWA_ATTACHE: u8 = 3;
    pub const BLOC_SHIMENAWA_DETACHE: u8 = 4;
    pub const BLOC_COMPOST_RATE: u8 = 5;
    pub const BLOC_COMPOST_COUCHE: u8 = 6;
    pub const BLOC_COMPOST_PRET: u8 = 7;
    pub const BLOC_COMPOST_VIDE: u8 = 8;
    pub const BLOC_RUCHE_ENTREE: u8 = 9;
    pub const BLOC_RUCHE_SORTIE: u8 = 10;
    pub const BLOC_RUCHE_RECOLTE: u8 = 11;
    pub const BLOC_CUEILLETTE: u8 = 12;
    pub const BLOC_HITODAMA_ETEINTE: u8 = 13;
    pub const BLOC_AKITABUKI_BASCULE: u8 = 14;
    pub const BLOC_AKITABUKI_REDRESSE: u8 = 15;
    pub const BLOC_PORTE_CELESTE: u8 = 16;
    pub const BLOC_PORTE_CELESTE_VOYAGE: u8 = 17;
    pub const BLOC_FEU_ETEINT: u8 = 18;
    pub const BLOC_LAVE_ETEINTE: u8 = 19;
    pub const BLOC_SHONYU_TOMBE: u8 = 20;
    pub const BLOC_IO_TOGE_TOMBE: u8 = 21;
    pub const BLOC_GOUTTE_EAU_KAMA: u8 = 22;
    pub const BLOC_GOUTTE_LAVE_KAMA: u8 = 23;
    pub const BLOC_GOZA_QUITTEE: u8 = 24;
    pub const BLOC_HOKO_EVEIL: u8 = 25;
    pub const BLOC_HOKO_SOMMEIL: u8 = 26;
    pub const BLOC_SHODANA_RANGE_MAKIMONO: u8 = 27;
    pub const BLOC_SHODANA_RETIRE_MAKIMONO: u8 = 28;
    pub const BLOC_TORII_ENTREE: u8 = 29;
    pub const BLOC_TORII_VOYAGE: u8 = 30;
    pub const BLOC_HOKO_DEJA_PRIS: u8 = 31;
    pub const BLOC_HOKO_OUVRE: u8 = 32;
    pub const BLOC_HOKO_FERME: u8 = 33;
    pub const BLOC_SHIREN_OUVRE: u8 = 34;
    pub const BLOC_SHIREN_PRESAGE: u8 = 35;
    pub const BLOC_SHIREN_OFUDA_APPEL: u8 = 36;
}
/// Taille maximale d'un skin envoye au serveur, en octets (une image PNG de 128 x 128, plus fine que celles de
/// Minecraft : 64 Ko de pixels, que la compression rend bien plus petits).
pub const MAX_SKIN: usize = 80 << 10;

/// Gestes et postures d'un joueur, montres aux autres.
pub mod act {
    /// Un coup de bras : frapper, miner, poser.
    pub const SWING: u8 = 0;
    pub const GUARD_UP: u8 = 1;
    pub const GUARD_DOWN: u8 = 2;
    /// Tend l'arc, puis le relache.
    pub const AIM: u8 = 3;
    pub const RELEASE: u8 = 4;
    pub const SNEAK: u8 = 5;
    pub const STAND: u8 = 6;
    /// Se couche dans un futon, puis se releve.
    pub const SLEEP: u8 = 7;
    pub const WAKE: u8 = 8;
    /// Invisible (le remede kakure-mino), puis visible de nouveau : on ne voit plus que son armure et ce qu'il
    /// tient.
    pub const VEIL: u8 = 9;
    pub const UNVEIL: u8 = 10;
    /// Lueur : on le voit a travers les murs.
    pub const GLOW: u8 = 11;
    pub const UNGLOW: u8 = 12;
    /// Abaisse son hoko pour charger, puis le releve.
    pub const CHARGE: u8 = 13;
    pub const UNCHARGE: u8 = 14;
    /// G26 : mange ce qu'il tient, puis cesse.
    pub const EAT: u8 = 15;
    pub const UNEAT: u8 = 16;
}

/// Genres de coup recus par un joueur.
pub mod blow {
    pub const PLAIN: u8 = 0;
    /// Coup critique, porte en retombant.
    pub const CRIT: u8 = 1;
    /// Effleure par le fauchage d'une lame.
    pub const SWEEP: u8 = 2;
    /// Coup porte en courant : il repousse loin.
    pub const SPRINT: u8 = 3;
}
pub const MAX_FRAME: usize = 4 << 20;

/// Case visee par un clic dans une fenetre.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotRef {
    /// Inventaire du joueur : 0..9 barre rapide, 9..36 sac.
    Inv(u8),
    /// Les cases de travail d'une fenetre (l'enclume, la meule, le metier, la kajiba...).
    Craft(u8),
    CraftOut,
    /// Equipement porte : 0 tete, 1 torse, 2 jambes, 3 pieds.
    Armor(u8),
    /// Conteneur ouvert. Four : 0 entree, 1 combustible, 2 sortie. Coffre : 0..27.
    Cont(u8),
    /// La main secondaire (la gauche), comme celle de Minecraft.
    Offhand,
}

/// Touche `SlotKey` qui vise la main secondaire (les touches 0 a 8 visent la barre rapide).
pub const KEY_OFFHAND: u8 = 40;

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowKind {
    None,
    Inventory,
    Chest,
    /// Echange avec un villageois.
    Trade,
    /// Distributeur ou lanceur karakuri : neuf cases en carre.
    Dispenser,
    /// Tremie : cinq cases en rang.
    Hopper,
    /// Artisan karakuri : la grille de 3 x 3 (cases condamnees comprises) et le resultat qu'elle donnerait.
    Crafter,
    /// Harnachement d'un uma : la selle (conteneur 0) et le bajo (1).
    Mount,
    /// Harnachement d'une roba ou d'un raba : la selle (0) et, s'il porte sa malle, quinze cases (2 a 16).
    Pack,
    /// Harnachement d'une kamoshika : sa parure (1) et, si elle porte sa malle, trois cases par point de force,
    /// en autant de colonnes (2 et suivantes).
    Llama,
    /// Harnachement d'un rakuda : sa selle (0).
    Camel,
    /// Metier hataori : la banniere (case d'artisanat 0), la teinture (1), le katagami (2), la banniere tissee en
    /// sortie.
    Loom,
    /// Tansu double : cinquante-quatre cases, la moitie de gauche puis celle de droite (vues de face).
    BigChest,
    /// Phare tōrō : le paiement (case d'artisanat 0), et les pouvoirs a choisir (`ServerMsg::ToroState`).
    Beacon,
    /// Ezu-dai : l'ezu dessine et ce qu'on y ajoute (cases d'artisanat 0 et 1), l'ezu obtenu en sortie.
    Cartography,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum ClientMsg {
    /// `account` : jeton remis par le launcher, pour un joueur connecte a son compte.
    /// `platform` : d'ou il joue (voir le module `platform`).
    Hello { version: u32, name: String, view: u8, account: Option<String>, platform: u8 },
    /// Reponse au defi du serveur : la signature du nombre recu et de l'adresse composee par le joueur.
    Proof { address: String, sig: Vec<u8> },
    Pos { pos: [f64; 3], yaw: f64, pitch: f64, on_ground: bool },
    SetFly(bool),
    /// Nouvelle distance de vue, en chunks.
    SetView(u8),
    /// Le joueur a fini de casser ce bloc.
    Dig { pos: [i32; 3] },
    /// Clic droit : (bloc vise, case voisine ou poser), ou None dans le vide ; `hit`, le point vise dans le
    /// bloc (0 a 255 sur chaque axe), pour les demi-blocs, marches, trappes et charnieres de portes.
    Use { target: Option<([i32; 3], [i32; 3])>, hit: [u8; 3] },
    /// Un geste sur un tas (`portage::PRENDRE`...) : (bloc vise, case du tas), et le point vise.
    Tas { target: ([i32; 3], [i32; 3]), hit: [u8; 3], geste: u8 },
    Select(u8),
    OpenInventory,
    CloseWindow,
    Click { slot: SlotRef, right: bool, shift: bool },
    /// Porte `n` de ce que tient `de` (255 : tout) jusqu'a `vers` ; sans `vers`, la ou cela va de soi : du sac au coffre, du coffre au sac.
    /// Ce qui n'y entre pas reste ou c'etait ; ce qui y etait vient a sa place.
    Porter { de: SlotRef, vers: Option<SlotRef>, n: u8 },
    /// Echange l'objet tenu et celui de la main secondaire (touche F).
    SwapHands,
    /// Se relever du futon.
    LeaveBed,
    /// Dans une fenetre, une touche sur une case : 0 a 8 l'echange avec la barre rapide, `KEY_OFFHAND` avec
    /// la main secondaire.
    SlotKey { slot: SlotRef, key: u8 },
    /// Double-clic : le curseur rassemble ce qui lui ressemble dans la fenetre.
    Collect { slot: SlotRef },
    /// Jette depuis une case de la fenetre (touche Q) : un objet, ou toute la pile.
    ThrowSlot { slot: SlotRef, all: bool },
    /// Glisser la pile du curseur sur des cases : 0 partage egal (clic gauche), 1 un par case (clic droit),
    /// 2 une pile pleine par case (molette, en creatif).
    Spread { slots: Vec<SlotRef>, mode: u8 },
    /// Clic molette en creatif : une pile pleine de l'objet de la case, sur le curseur.
    CloneSlot { slot: SlotRef },
    DropItem { all: bool },
    /// Coup porte a une creature. `sprint` : porte en courant, il repousse plus loin.
    Attack { id: u32, sprint: bool },
    /// Coup porte a un autre joueur (si la partie autorise le combat entre joueurs).
    Hit { id: u32, sprint: bool },
    /// Coup dans le vide ou sur un bloc : l'arme doit quand meme revenir en garde.
    /// `miss` : dans le vide ; sinon ce n'est qu'un geste (miner, poser), que les autres voient.
    Swing { miss: bool },
    /// Tend ou relache la corde de l'arc : les autres joueurs voient le geste.
    Aim(bool),
    /// S'accroupit ou se releve.
    Sneak(bool),
    /// Se met a courir ou s'arrete : courir affame, marcher non.
    Sprint(bool),
    /// Vient de sauter (la faim en tient compte).
    Jump,
    /// Le skin du joueur : une image PNG de 64 x 64, que les autres joueurs recoivent.
    Skin { data: Vec<u8> },
    /// Clic droit sur une creature (la nourrir).
    Interact { id: u32 },
    /// Les touches de deplacement d'un passager, qui conduit son vehicule : voir `steer`.
    Steer { keys: u8 },
    Respawn,
    /// Voix captee par le micro : des tranches compressees (voir `shared::voice`).
    Voice { data: Vec<u8> },
    /// Ligne tapee dans le chat : un message, ou une commande si elle commence par « / ».
    Chat { text: String },
    /// Change de mode de jeu (si le monde l'autorise).
    SetMode(u8),
    /// Change la difficulte du monde (sauf en mode extreme).
    SetDifficulty(u8),
    /// Mode creatif : prend une pile de cet objet sur le curseur ; 0 jette ce que tient le curseur.
    Pick { id: crate::items::Id },
    /// Tire a l'arc (`charge` : secondes de tension, 0 a 1) ou jette l'arme de jet tenue.
    Shoot { charge: f64 },
    /// Leve ou baisse le bouclier.
    Block(bool),
    /// Estoc du hoko tenu (clic gauche) : le serveur cherche lui-meme ce qui est dans la ligne.
    Stab,
    /// Commence ou cesse de charger avec le hoko tenu (clic droit maintenu).
    Charge(bool),
    /// Deploie ou replie la robe de plumes hagoromo.
    Glide(bool),
    /// Accepte l'offre numero `index` du villageois avec qui l'on commerce.
    Trade { index: u8 },
    /// Le client s'est trop eloigne de son origine d'affichage : il demande a tout recevoir de nouveau.
    Rebase,
    /// Lot S6 du plan de la Terre : les tuiles d'horizon qui manquent, les plus utiles d'abord.
    Horizon { list: Vec<crate::planete::horizon::Tuile> },
    /// Le lieu choisi sur la carte du monde (`ServerMsg::CarteDuMonde`), latitude et longitude ; None : au hasard.
    Naitre { lieu: Option<[f64; 2]> },
    /// Mesure du delai reseau : le serveur renvoie `t` tel quel, aussitot recu.
    Ping { t: u64 },    /// Demande un morceau d'un mod du serveur, a partir de l'octet `offset`.
    ModWant { hash: crate::mods::Hash, offset: u32 },
    /// Le joueur a tous les mods annonces : il peut entrer dans la partie.
    ModsReady,
    /// Message du script client d'un mod a son script serveur.
    ModMsg { mod_id: String, name: String, data: String },
    /// Le cavalier lache la touche de saut apres l'avoir tenue : sa preparation, de 0 a 100 (voir `ride_jump`).
    RideJump { power: u8 },
    /// Le motif choisi au metier hataori (voir `nobori`).
    Loom { pattern: u8 },
    /// Le joueur a fini d'ecrire la face d'un panneau que le serveur lui a ouverte (`ServerMsg::EditSign`) : ses
    /// quatre lignes.
    SignText { pos: [i32; 3], back: bool, lines: [String; 4] },
    /// Le joueur referme le cahier et fude qu'il tient (`ServerMsg::OpenBook`) : ses pages, et le titre s'il le
    /// signe (voir `soshi`).
    BookEdit { pages: Vec<String>, title: Option<String> },
    /// Au kendai ouvert (`ServerMsg::OpenBook` avec son pupitre) : la page tournee, ou le livre pris.
    LecternPage { page: u16 },
    LecternTake,
    /// Les pouvoirs choisis au phare tōrō ouvert (voir `toro::meta`) : l'effet premier, le second pouvoir.
    Toro { primary: Option<u8>, secondary: u8 },
    /// L'ecran d'un hinagata : son mode, ses champs (`hinagata::Data::encode`), et ce qu'on lui demande (0 rien de
    /// plus, 1 garder, 2 charger, 3 detecter).
    Hinagata { pos: [i32; 3], mode: u8, data: String, action: u8 },
    /// L'ecran d'un kumiki : ses champs (`kumiki::Joint::encode`), et « Generer » (niveaux, garder les kumiki).
    Kumiki { pos: [i32; 3], data: String, generate: Option<(u8, bool)> },
    /// L'ecran d'un kensa : son mode et son message.
    Kensa { pos: [i32; 3], mode: u8, message: String },
    /// L'ecran d'un shiken : son epreuve (`kensa::Trial::encode`), et ce qu'on lui demande (0 rien de plus, 1 la
    /// remettre, 2 la lancer).
    Shiken { pos: [i32; 3], data: String, action: u8 },
    /// La reponse au pouls (`ServerMsg::Ping`).
    Pong { n: u32 },
    /// Le joueur ouvre son carnet du pelerin (ses statistiques).
    AskStats,
    /// Le joueur ouvre son emaki des exploits.
    AskEmaki,
    /// Pipette (clic molette sur un bloc) : l'objet voulu dans la case tenue. Le joueur a deja choisi la case
    /// (`items::pick_slot`) ; le serveur y met l'objet pris dans le sac, ou, en creatif, une pile neuve.
    PickItem { id: crate::items::Id },
    /// Le joueur regarde dans sa tōmegane, ou cesse (les exploits « observer au tōmegane »).
    Scope(bool),
    /// Le nom tape a l'enclume ouverte (G7, voir `nafuda`).
    AnvilName { name: String },
    /// Le kinchaku tenu, clic droit maintenu : il en sort un objet devant soi (voir `kinchaku`).
    Unbag,
    /// L'objet choisi (survole) dans l'infobulle de la bourse de cette case (-1 : aucun).
    BagPick { slot: SlotRef, index: i16 },
    /// G12 : le bouton choisi dans la boite de `/dialogue` (255 : fermee sans choisir).
    DialogChoice { button: u8 },
    /// G16 : en creatif, une case de la barre rapide recoit cette pile (une barre sauvegardee qu'on recharge, X).
    CreativeSlot { slot: u8, stack: Option<crate::items::Stack> },
    /// G16 : un clic hors de la fenetre jette la pile du curseur (`all` : toute, clic gauche ; sinon une, clic droit).
    ThrowCursor { all: bool },
    /// G17 : l'ecran d'un bloc de commande (`pos`) ou d'un meirei-guruma (`cart`) : le mode, conditionnel, toujours
    /// actif, suivre la reponse, la commande.
    Meirei { pos: Option<[i32; 3]>, cart: Option<u32>, mode: u8, cond: bool, auto: bool, track: bool, command: String },
    /// G21 : la distance de simulation du joueur (5 a 32 chunks) : autour de lui, les chunks vivent.
    SimDistance(u8),
    /// G21 : la barre du spectateur : rejoindre ce joueur.
    SpectatorTp(u32),
    /// G21 : la touche des actions rapides (G).
    QuickActions,
    /// G24 : inventaire creatif, onglet des barres gardees : la pile prise (curseur vide) ; curseur plein, il se vide.
    CreativeCursor { stack: Option<crate::items::Stack> },
    /// G26 : on commence ou on cesse de manger (les autres voient les eclats de l'aliment).
    Eating(bool),
    /// G107 : un joueur signale (voir `signalement`), pour ce motif.
    Report { name: String, reason: u8 },
    /// G111 : une ligne du chat signee de la cle de session (`shared::shuin`) : l'heure (ms), le sel, le rang du
    /// message dans la session et la signature.
    SignedChat { text: String, time: u64, salt: u64, index: u32, sig: Vec<u8> },
    /// n° 84 : la fenetre est dans le meme programme que le serveur (le jeton de `solo::jeton`) : ses chunks
    /// passeront par la memoire. Seulement vers le serveur local (le meme programme, donc la meme version).
    SameProcess { token: u64 },
    /// n° 135 de l'audit Horizon : la reponse a un lot de chunks (`ServerMsg::ChunkBatch`), une fois ses chunks
    /// ranges : combien de chunks par tick le client peut prendre (selon ce qu'il lui reste a mailler).
    ChunkAck { per_tick: u16 },
    /// Le multimetre tenu vise ce bloc : quatre fois par seconde.
    Mesure { pos: [i32; 3] },
    /// Les touches que ce joueur tient enfoncees sur le clavier d'une piece, une par bit ; `fini` : il en retire les mains.
    Touches { pos: [i32; 3], bits: u64, fini: bool },
    /// Clic sur la piece d'un engin : ou il la touche, dans la grille de l'engin, et la face ; `coup` : le clic gauche.
    Engin { id: u32, piece: [i32; 3], face: [i32; 3], ou: [f32; 3], coup: bool },
    /// Ce que l'on demande a la machine ouverte a cette place.
    Ouvrage { pos: [i32; 3], ordre: crate::ateliers::Ordre },
    /// Un geste devant le poste ouvert a cette place.
    Poste { pos: [i32; 3], geste: crate::postes::Geste },
    /// L'allure du temps que l'hote ou un operateur choisit, en centiemes (voir `temps`).
    SetEchelle(i32),
}

/// Ou en est un engin : son centre de gravite, son orientation (w, x, y, z), ses vitesses (m/s, rad/s, dans le monde), et de chaque
/// groupe qui tourne, son angle et sa vitesse.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct PoseVue {
    pub ou: [f64; 3],
    pub q: [f32; 4],
    pub v: [f32; 3],
    pub w: [f32; 3],
    pub angles: Vec<[f32; 2]>,
    /// Le vent qu'il fait la ou il est (m/s) : ses toiles s'y creusent.
    pub vent: [f32; 3],
    /// De chacune de ses poches d'air chaud : ce qu'elle a de gonfle (0 a 1), et ce que son air pese de moins que celui du dehors (kg/m3).
    pub poches: Vec<[f32; 2]>,
}

/// Un engin : ses pieces dans sa grille et ce qui y tourne (`science::engin`).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct EnginVu {
    pub id: u32,
    /// Ou, la parure, et le groupe (0 : le chassis).
    pub pieces: Vec<([i32; 3], u64, u16)>,
    /// Les autres blocs : une batterie, un levier, une lampe.
    pub blocs: Vec<([i32; 3], crate::blocks::B, u8, u16)>,
    /// Le cote d'une de ses pieces (m) : un, sauf s'il sort d'un atelier plus fin. Tout le reste se compte en pieces.
    pub cote: f32,
    /// Son centre de gravite dans sa grille.
    pub centre: [f32; 3],
    /// De chaque groupe qui tourne : le groupe qui porte son palier, son axe, un point de l'axe.
    pub groupes: Vec<(u16, u8, [f32; 3])>,
    pub courroies: Vec<([i32; 3], [i32; 3], bool)>,
    /// Ce que tient le pilote (`science::commande`).
    pub commandes: Vec<([i32; 3], u8)>,
    /// Qui y est assis, ou, et vers ou il regarde.
    pub gens: Vec<(u32, [f32; 3], [i32; 3])>,
    /// Ses enveloppes de toile : le milieu de leur bouche, et ce qu'elles tiennent d'air (m3). Leur etat est dans la pose, au meme rang.
    pub poches: Vec<([f32; 3], f32)>,
    /// Les cases que sa coque garde au sec.
    pub seches: Vec<[i32; 3]>,
    pub pose: PoseVue,
}

/// Ce que fait une piece posee (voir `science`).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PieceVue {
    pub pos: [i32; 3],
    /// Son rotor : l'axe (0, 1, 2), un point de l'axe depuis le coin de la piece, l'angle (rad) et la vitesse (rad/s).
    pub rotor: Option<(u8, [f32; 3], f32, f32)>,
    /// La temperature de chaque morceau (K) ; 0 : il a cede.
    pub chaud: Vec<u16>,
    /// Les morceaux qui coulissent : lequel, l'axe du monde (0, 1, 2), de combien (m), a quelle vitesse (m/s).
    pub glisses: Vec<(u16, u8, f32, f32)>,
    /// L'eau de ses creux : une case de chacun (dans le sens du monde), et sa hauteur au-dessus du bas du bloc (m).
    pub eaux: Vec<(u16, f32)>,
    /// Les tas de ses creux.
    pub tas: Vec<TasVu>,
    /// Ce qui y cuit : chaque objet, et combien.
    pub mets: Vec<(u32, u8)>,
}

/// Ce qu'un creux tient de solide et de fondu : une de ses cases, la hauteur des morceaux et celle du bain (m), la temperature
/// (K), la substance de l'un et de l'autre (son rang, plus un ; 0 : rien), et s'il brule.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TasVu {
    pub case: u16,
    pub morceaux: f32,
    pub bain: f32,
    pub t: u16,
    pub solide: u8,
    pub fondu: u8,
    pub feu: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum ServerMsg {
    /// `gen` : la version de generation du monde (voir `gen::Seed`).
    Welcome { id: u32, seed: u32, spawn: [f64; 3], time: f64, dim: crate::terre::Terre, gen: u8 },
    Refused { reason: String },
    /// Defi lance a un joueur qui presente un compte : il doit le signer avec sa cle de session.
    Challenge { nonce: [u8; 32] },
    Chunk { cx: i32, cz: i32, data: Vec<u8> },
    Unload { cx: i32, cz: i32 },
    /// `account` : identifiant de compte du joueur (voir `shared::account`).
    PlayerJoin { id: u32, name: String, account: [u8; 16], platform: u8 },
    PlayerPos { id: u32, pos: [f64; 3], yaw: f64, pitch: f64 },
    PlayerLeave { id: u32 },
    /// L'heure (fraction du jour) et le nombre de jours ecoules (la phase de la lune en depend) ; combien de secondes du monde
    /// passent en une vraie seconde (voir `temps`), et si le soleil avance.
    Time { time: f64, day: u64, echelle: f32, court: bool },
    BlockChange { pos: [i32; 3], b: crate::blocks::B, m: u8 },
    /// `armor` : les quatre pieces portees (tete, torse, jambes, pieds).
    Inventory { inv: Vec<Slot>, armor: Vec<Slot>, cursor: Slot, craft: Vec<Slot>, craft_out: Slot, offhand: Slot },
    /// Voix d'un joueur proche.
    Voice { id: u32, data: Vec<u8> },
    /// Ligne a afficher dans le chat ; `kind` est l'une des constantes du module `chat`.
    Chat { text: String, kind: u8 },
    /// Arrivee (true) ou depart d'un joueur, pour tenir la liste des noms que le chat propose.
    Roster { name: String, here: bool },
    /// Mode de jeu du joueur et regles du monde ; envoye a l'arrivee et a chaque changement.
    Rules { mode: u8, rules: crate::rules::Rules },
    /// Tenue d'un joueur, pour que les autres le voient en armure, et l'objet qu'il tient (0 = rien).
    /// `off` : ce que tient la main secondaire. `art` : les motifs de ce que tiennent la main droite puis la
    /// gauche (une banniere), 0 sans.
    /// G49 : `head`, le profil de la tete de joueur portee (`dokuro::profile_key`), 0 sans.
    Gear { id: u32, armor: [crate::items::Id; 4], held: crate::items::Id, off: crate::items::Id, art: [u64; 2], head: u64 },
    /// La fenetre qui s'ouvre : devant quel bloc (zero : aucun), et quelle bete ou quel vehicule (zero : aucun).
    Window { kind: WindowKind, bloc: crate::blocks::B, mob: u32 },
    /// Contenu du conteneur ouvert ; `progress` = (flamme, cuisson) du four, de 0 a 1.
    /// `creux` : la place et la charge de ce qui range (`rangement`).
    Container { slots: Vec<Slot>, creux: Option<crate::rangement::Dedans> },
    /// `air` : bulles de souffle restantes sous l'eau (10 = plein, une bulle par seconde et demie).
    /// `absorb` : coeurs dores en plus de la vie (effet d'absorption) ; `fire` : le joueur brule ; `frozen` : ses ticks
    /// de froid (voir `kori`).
    Stats { hp: f64, hunger: f64, air: f64, absorb: f64, fire: bool, frozen: u16 },
    Teleport { pos: [f64; 3] },
    /// Des objets par terre, ou ce qu'ils sont devenus : ou ils sont, ou ils vont, combien ils sont ; `art` : leurs motifs (une banniere), 0 sans.
    DropSpawn { id: u32, pos: [f64; 3], vel: [f64; 3], item: crate::items::Id, art: u64, n: u8 },
    DropRemove { id: u32 },
    /// Une orbe d'experience (voir `shared::orb`) : ou elle est, sa vitesse, sa valeur.
    OrbSpawn { id: u32, pos: [f64; 3], vel: [f64; 3], value: u32 },
    /// Elle change de cap (elle suit un joueur) : sa place et sa vitesse.
    OrbMove { id: u32, pos: [f64; 3], vel: [f64; 3] },
    OrbRemove { id: u32 },
    /// Une brume de remede (voir `shared::potion`) : ou, son rayon, sa couleur ; puis son rayon qui change.
    CloudSpawn { id: u32, pos: [f64; 3], radius: f64, color: u32 },
    CloudSize { id: u32, radius: f64 },
    CloudRemove { id: u32 },
    /// Le joueur est couche dans un futon (ou il se tient), ou s'en releve (None).
    Sleep { bed: Option<[f64; 3]> },
    /// Un titre en grand au milieu de l'ecran (commande /titre) : 0,5 s pour apparaitre, 3,5 s, 1 s pour partir.
    Title { text: String },
    /// Le tableau des scores affiche sur le cote (titre, et lignes « nom : score ») ; vide pour le retirer.
    Sidebar { title: String, lines: Vec<(String, i32)> },
    Info { text: String },
    /// `skin` : numero de la creature de mod (0 : une creature du jeu, de genre `kind`).
    MobSpawn { id: u32, kind: crate::mobs::Espece, skin: u32, pos: [f64; 3], yaw: f64, baby: bool },
    MobPos { id: u32, pos: [f64; 3], yaw: f64 },
    MobHurt { id: u32 },
    MobRemove { id: u32 },
    /// Projectile simule aussi par le client (gravite simple).
    /// `kind` : 0 = fleche (gravite), 1 = boule de feu (ligne droite).
    ProjSpawn { id: u32, pos: [f64; 3], vel: [f64; 3], kind: u32 },
    ProjRemove { id: u32 },
    /// Recul applique au joueur.
    Knock { vel: [f64; 3] },
    /// Changement de dimension : le client oublie tout le monde charge.
    Dimension { dim: crate::terre::Terre, pos: [f64; 3] },
    /// Ce joueur n'est plus dans la meme dimension.
    PlayerHide { id: u32 },
    /// Vie du boss de 0 a 1, ou None s'il n'y en a pas ; `kind` : son genre (le Ryujin, Orochi), pour son titre.
    Boss { hp: Option<f64>, kind: crate::mobs::Espece },
    /// Le joueur monte dans ce chariot, ou en descend (None).
    Ride { id: Option<u32> },
    /// Le joueur `id` est assis dans le vehicule `vehicle` (ou en descend), a la place `seat` (0 : devant), sur
    /// `of` passagers.
    Seat { id: u32, vehicle: Option<u32>, seat: u8, of: u8 },
    /// Reponse a un Ping, avec la cadence reelle du serveur (ticks par seconde) et le temps moyen d'un tick (ms).
    Pong { t: u64, tps: f64, mspt: f64 },
    /// Offres du villageois dont la fenetre vient de s'ouvrir (et a chaque echange) : son metier et son niveau,
    /// son experience (points, seuil du niveau, seuil du suivant), et ses offres a leur prix.
    Trades { title: String, level: u8, xp: [u32; 3], offers: Vec<crate::trade::Shown> },
    /// Son joue a cet endroit ; `kind` est l'une des constantes du module `sound`.
    Sound { pos: [i32; 3], kind: u8, pitch: u8 },    /// Mods de la partie, annonces avant l'entree du joueur : il telecharge ceux qu'il n'a pas,
    /// puis repond `ModsReady`. `content` : ce que les mods ajoutent au jeu ; `tiles` : leurs textures.
    Mods { mods: Vec<crate::mods::Info>, content: crate::mods::Content, tiles: Vec<crate::mods::TileDef> },
    /// Un morceau de l'archive d'un mod ; `total` est la taille de l'archive entiere.
    ModPart { hash: crate::mods::Hash, offset: u32, total: u32, data: Vec<u8> },
    /// Message du script serveur d'un mod a son script client.
    ModMsg { mod_id: String, name: String, data: String },    /// Bruitage demande par un mod : un son du jeu, ou « mod:fichier ». `pos` : l'endroit d'ou il vient,
    /// ou None s'il s'entend partout.
    Play { name: String, pos: Option<[f64; 3]>, volume: f32 },
    /// Un joueur vient d'encaisser un coup ; `kind` est l'une des constantes du module `blow`.
    PlayerHurt { id: u32, kind: u8 },
    /// Le bouclier du joueur est abattu par une hache : il ne pare plus pendant `secs` secondes.
    ShieldDown { secs: f32 },
    /// Geste ou posture d'un autre joueur ; `act` est l'une des constantes du module `act`.
    PlayerAct { id: u32, act: u8 },
    /// Le skin d'un autre joueur (une image PNG de 64 x 64).
    PlayerSkin { id: u32, data: Vec<u8> },
    /// Experience du joueur : son niveau, et la part du suivant deja acquise (0 a 1).
    Xp { level: u32, progress: f32 },
    /// Les effets portes par le joueur : (genre, niveau, ticks restants, -1 sans fin). Envoye a chaque
    /// changement ; le client decompte de lui-meme entre deux.
    Effects { list: Vec<(u8, u8, i32)> },
    /// Un bloc part en chute libre (le client le fait tomber de lui-meme), puis s'arrete.
    FallingSpawn { id: u32, pos: [f64; 3], b: crate::blocks::B, m: u8 },
    FallingRemove { id: u32 },
    /// La meteo : pluie (ou neige selon le biome), orage.
    Weather { rain: bool, thunder: bool },
    /// La foudre tombe la.
    Lightning { pos: [f64; 3] },
    /// Le flotteur d'un pecheur : ou il est (None : la ligne est remontee), et s'il plonge (une touche).
    Hook { id: u32, pos: Option<[f64; 3]>, bite: bool },
    /// L'etat visible d'un vehicule : le kikansha qui a du charbon (1) ou non (0) ; le daihachi a poudre amorce,
    /// les ticks qui restent a sa meche (-1 : eteinte). Le client decompte de lui-meme entre deux. Celui d'un
    /// compagnon (`mobs::pet`) ou d'une monture (`mobs::steed`, le sanglier selle compris). Celui d'une creature
    /// armee d'un hoko : 1 quand elle charge.
    MobState {
        id: u32,
        state: i16,
        /// Le metier d'un villageois d'un autre pays (`trade::Metier`), 0 sinon.
        #[serde(with = "crate::registre::court")]
        metier: u32,
    },
    /// La vie de la monture du joueur (vie, maximum), quand elle change ; None quand il en descend.
    Steed { hp: Option<[f32; 2]> },
    /// Ce que tient une creature dans sa main et porte sur la tete (0 : rien) : le hoko de l'oni cavalier, le
    /// kabuto de fer des cavaliers du piege.
    /// Ce que tient et porte une creature : sa main, sa tete, son torse, ses jambes, ses pieds.
    MobGear { id: u32, hand: crate::items::Id, head: crate::items::Id, wear: [crate::items::Id; 3] },
    /// La corde du harpon `id` (un projectile), que tient `joueur`.
    Corde { id: u32, joueur: u32 },
    /// La page ou s'ouvre l'atlas que l'on tient : le numero de sa carte.
    Page { carte: Option<u32> },
    /// La laisse d'une creature ou d'une barque : a qui elle est attachee (None : plus de laisse).
    Leash { id: u32, to: Option<Tether> },
    /// La parure d'un bloc pose (les motifs d'une banniere nobori, voir `nobori`) ; 0 : il n'en a plus.
    Art { pos: [i32; 3], art: u64 },
    /// Le motif que le metier hataori tient pour choisi (None : aucun).
    LoomPick { pattern: Option<u8> },
    /// L'ecrit d'un bloc pose (le texte d'un panneau, voir `kanban::Sign::encode`) ; vide : il n'en a plus.
    Text { pos: [i32; 3], text: String },
    /// Le joueur peut ecrire ce panneau : sa face de devant, ou celle de derriere (`back`).
    EditSign { pos: [i32; 3], back: bool },
    /// Ouvre un livre (voir `soshi`) : celui qu'on tient (cahier a ecrire, ou soshi a lire), ou celui d'un pupitre
    /// (`lectern`), a sa page `page`.
    OpenBook { book: crate::soshi::Book, written: bool, generation: u8, lectern: Option<[i32; 3]>, page: u16 },
    /// Le titre et l'auteur du soshi de cle `key`, pour nommer les objets qui le portent.
    BookTitle { key: u64, title: String, author: String },
    /// Le rayon d'un shachihoko : sur qui il le charge (None : il l'eteint). Le client compte la charge de lui-meme.
    Beam { id: u32, to: Option<Tether> },
    /// La barre du raid ou se tient le joueur : son avancement (0 a 1) et son titre (None : il n'en voit plus).
    RaidBar { bar: Option<(f32, String)> },
    /// Une creature luit a travers les murs (l'effet Surbrillance, le bonsho qui resonne) pendant tant de ticks.
    MobGlow { id: u32, ticks: u16 },
    /// Le phare tōrō ouvert : le niveau de sa pyramide et ses pouvoirs (sa meta, voir `toro`).
    ToroState { levels: u8, meta: u8 },
    /// Une fusee hanabi eclate en `pos` : ses etoiles (`hanabi::Star::code`), une gerbe chacune.
    Hanabi { pos: [f64; 3], stars: Vec<u64> },
    /// Ce que montrent les aiguilles : le point d'apparition du monde, le lieu de la derniere mort (x, y, z, monde),
    /// le portail entre pays le plus proche dans ce monde.
    Bearings { spawn: [i32; 3], terre: crate::terre::Terre, death: Option<[i32; 4]>, rive: Option<[i32; 3]> },
    /// Une fusee attachee a la robe de `who` la pousse encore tant de ticks.
    HanabiBoost { who: u32, ticks: u16 },
    /// Des motifs de fusees (cle, etoiles), pour les decrire.
    HanabiDesigns { list: Vec<(u64, Vec<u64>)> },
    /// Des colonnes de la carte ezu `id` (`x0`, `w` de large, toutes les lignes ; voir `ezu::pack`), son echelle et si
    /// elle est figee ; `lieu` : la latitude et la longitude de son centre, pour une carte de la Terre.
    Ezu { id: u32, scale: u8, locked: bool, lieu: Option<[f64; 2]>, x0: u8, w: u8, data: Vec<u8> },
    /// Les marques de la carte ezu `id` (genre, x, z, rotation ; voir `ezu::mark`).
    EzuMarks { id: u32, marks: Vec<[u8; 4]> },
    /// Les garnitures maki-e que porte un joueur (`mob` faux) ou une creature : tete, torse, jambes, pieds (voir
    /// `makie::code`, 0 : aucune).
    Trims { id: u32, mob: bool, trims: [u16; 4] },
    /// Ouvre l'ecran du hinagata pose en `pos` (ses champs sont l'ecrit de sa case).
    EditHinagata { pos: [i32; 3] },
    /// Ouvre l'ecran du kumiki pose en `pos`.
    EditKumiki { pos: [i32; 3] },
    /// Ouvre l'ecran du kensa, du shiken, pose en `pos`.
    EditKensa { pos: [i32; 3] },
    EditShiken { pos: [i32; 3] },
    /// La bordure reglable du monde, a l'echelle de la dimension du joueur (voir `kyokai`) ; le client fait avancer
    /// son mur de lui-meme.
    Border { b: crate::kyokai::Border },
    /// Le pouls : le client repond `Pong` avec le meme numero, d'ou sa latence.
    Ping { n: u32 },
    /// La liste des joueurs (`Tab`) : nom, plateforme, latence en ms (-1 : inconnue), mode de jeu.
    Tab { players: Vec<(String, u8, i32, u8, crate::terre::Terre)> },
    /// Titres de /titre : genre (voir `titles`), texte, et pour `TIMES` les durees (apparition, maintien, depart)
    /// en ticks.
    Titles { kind: u8, text: String, times: [u16; 3] },
    /// La mort du joueur : ce qui l'a emporte et son score (les points d'experience ramasses depuis l'apparition).
    Died { message: String, score: u32 },
    /// Des tsubu (/particule) : le genre (voir `particle::NAMES`), le lieu, l'ecart (le tirage se fait autour du lieu,
    /// dans cet ecart), la vitesse, le nombre.
    Particles { kind: u8, pos: [f64; 3], delta: [f32; 3], speed: f32, count: u16 },
    /// Le carnet du pelerin du joueur (ses statistiques), a sa demande.
    Kiroku { stats: crate::kiroku::Stats },
    /// L'emaki des exploits du joueur, a sa demande.
    Emaki { progress: crate::emaki::Progress },
    /// Un exploit vient de tomber pour ce joueur (son rouleau glisse a l'ecran).
    Exploit { key: String },
    /// Un poussoir vient de deplacer ce bloc d'une case dans le sens `d` : il glisse en deux ticks jusqu'a `pos`.
    Slide { pos: [i32; 3], d: [i32; 3], b: crate::blocks::B, m: u8 },
    /// Le nom de cle `key` que portent des objets (voir `nafuda`).
    ItemName { key: u64, name: String },
    /// Le contenu d'une bourse de cle `key` (voir `kinchaku`).
    Bag { key: u64, items: Vec<crate::items::Stack> },
    /// Le nom donne a une creature par une nafuda (None : elle n'en a plus).
    MobName { id: u32, name: Option<String> },
    /// Les couleurs du cuir teint que porte un joueur ou une creature (`somekawa::code`, 0 : aucune) : tete, torse,
    /// jambes, pieds ; l'armure d'okami ou le bajo dans la case du torse.
    Tints { id: u32, mob: bool, tints: [u32; 4] },
    /// G11 : la regle `informations_reduites` (reducedDebugInfo) : l'ecran F3 cache le lieu.
    DebugInfo { reduced: bool },
    /// G12 : le regard que donne une commande (`/tp ... <lacet> <tangage>`, `/tourner`), en radians, comme `Pos`.
    Look { yaw: f64, pitch: f64 },
    /// G12 : comment montrer chaque joueur (`/equipe`, `/tableau objectif afficher liste|dessous`) : son nom, son nom
    /// dans la liste des joueurs, au-dessus de sa tete (texte riche ; vide : cache) et la ligne sous son nom.
    Decor { names: Vec<(String, String, String, String)> },
    /// G12 : les barres de `/barre` que voit ce joueur : nom (texte riche), avancement, couleur (rose, bleu, rouge,
    /// vert, jaune, violet, blanc), style (0 plein, puis 6, 10, 12, 20 crans).
    BossBars { bars: Vec<(String, f32, u8, u8)> },
    /// G12 : `/son` : un bruit nomme, a un lieu, son volume, sa hauteur, sa categorie (voir `sound_cat`), sa portee.
    PlaySound { name: String, pos: [f64; 3], volume: f32, pitch: f32, cat: u8, range: f32 },
    /// G12 : `/arreter_son` : une categorie (255 : toutes) et un nom (vide : tous).
    StopSound { cat: u8, name: String },
    /// G12 : `/remplir_biome` : des cases de 4 x 4 colonnes de la surface changent de pays (rang dans `pays::ALL`,
    /// 255 : rendu a la graine) ; `reset` : oublier d'abord tout ce qui avait change.
    Biomes { cells: Vec<(i32, i32, u32)>, reset: bool },
    /// G12 : `/posseder` : voir par les yeux d'une creature (vrai) ou d'un joueur (faux) ; None : revenir a soi.
    Spectate { target: Option<(bool, u32)> },
    /// G12 : `/dialogue` : une boite (titre, lignes et boutons en texte riche) ; un titre vide la ferme.
    Dialog { title: String, lines: Vec<String>, buttons: Vec<String> },
    /// G12 : `/filtre` : l'effet d'ecran (0 aucun, puis `FILTERS`).
    PostEffect { kind: u8 },
    /// G12 : `/transferer` : aller jouer sur un autre serveur.
    Transfer { host: String, port: u16 },
    /// G14 : la graine entiere de 64 bits (celle que l'on a saisie), dont se nourrissent les bruits de la generation 3.
    Seed64 { full: u64 },
    /// G15 : le pays du monde d'un seul pays (rang dans `pays::ALL`).
    WorldPays { pays: u8 },
    /// G16 : le joueur n'a plus de saturation (ses onigiris tremblent), ou en a de nouveau.
    Starving { empty: bool },
    /// G16 : le serveur enregistre le monde (l'indicateur de sauvegarde tourne un instant).
    Saving,
    /// G17 : ouvrir l'ecran d'un bloc de commande ou d'un meirei-guruma (`data` : `meirei::Data` encodee).
    EditMeirei { pos: Option<[i32; 3]>, cart: Option<u32>, data: String, mode: u8, cond: bool },
    /// G17 : ce que montre un kazari ou la boite d'un sawari (`kazari::Data` encodee).
    Kazari { id: u32, data: String },
    /// G20 : les attributs d'un joueur ou d'une créature qui s'écartent de son espèce (numéro, valeur).
    Attributes { id: u32, mob: bool, list: Vec<(u8, f64)> },
    /// G20 : les points de passage de la barre de repérage.
    Waypoints { list: Vec<crate::repere::Waypoint> },
    /// G21 : le generique de fin, la premiere fois que l'on quitte Takamagahara par son torii (WinScreen).
    Credits,
    /// G23 : l'objet qu'un dōjō maudit va laisser tomber, qui flotte la ou il tombera, `ticks` avant sa chute
    /// (ominous_item_spawner).
    Omen { pos: [f64; 3], item: crate::items::Id, ticks: u16 },
    /// G23 : l'allure d'un yoroi-kake (voir `yoroikake::Look`) : ses drapeaux (bras, petit, sans socle, invisible),
    /// sa pose (six membres, en degres) et ce que tient sa main gauche.
    Yoroi { id: u32, flags: u8, pose: [[i16; 3]; 6], off: crate::items::Id },
    /// G25 : des tsubu qui ont des options (/particule poussiere{...}, bloc{...}, vibration{...}...) : comme
    /// `Particles`, et ce qu'elles demandent en plus.
    ParticlesWith { kind: u8, pos: [f64; 3], delta: [f32; 3], speed: f32, count: u16, arg: particle::Arg },
    /// G26 : les couleurs des effets d'un joueur (`mob` faux) ou d'une creature, pour les tourbillons qui l'entourent
    /// (LivingEntity, DATA_EFFECT_PARTICLES) ; vide : plus rien.
    Swirls { id: u32, mob: bool, colors: Vec<u32> },
    /// G34 : les equipes qui ont des joueurs en ligne (nom, nom affiche, membres en ligne, regle des poussees), pour la barre du
    /// spectateur (TeleportToTeamMenu) et pour savoir qui se pousse (voir `foule`).
    Teams { list: Vec<(String, String, Vec<String>, u8)> },
    /// G71 : le texte du monde tatami personnalise (voir `sekai::flat_text`).
    WorldFlat { text: String },
    /// G111 : la session de chat d'un joueur : son jeton, signe du service de comptes, qui porte sa cle publique.
    ChatSession { name: String, token: String },
    /// G111 : le message signe d'un joueur : la ligne montree, l'auteur, le texte signe, son heure, son sel, son rang
    /// et sa signature, que chaque client verifie.
    PlayerChat { line: String, name: String, text: String, time: u64, salt: u64, index: u32, sig: Vec<u8> },
    /// Une creature brule (feu, lave, Aura de feu) ou s'eteint : les joueurs la voient en flammes.
    MobFire { id: u32, on: bool },
    /// n° 84 : un chunk depose en memoire (`solo::deposer`), pour la fenetre du meme programme.
    ChunkShared { cx: i32, cz: i32, ticket: u64 },
    /// n° 135 : la fin d'un lot de `n` chunks ; le client y repond (`ClientMsg::ChunkAck`).
    ChunkBatch { n: u16 },
    /// n° 32 : des chunks a oublier, tous ceux d'un tick (une teleportation en oublie des centaines).
    UnloadMany { list: Vec<(i32, i32)> },
    /// n° 46 de l'audit Horizon, l'anneau lointain : un chunk sauve (que le monde a change), au-dela de la vue, pour
    /// le terrain lointain seulement (jamais simule, jamais dessine en vrai). Compresse (`chunk::wire`), en
    /// coordonnees du monde.
    FarChunk { cx: i32, cz: i32, data: Vec<u8> },
    /// La vie d'une creature et sa vie maximale : a sa naissance, quand elle change, et a qui arrive. Le jeu ne
    /// s'en sert pas ; les extensions la montrent (barres de vie, ce que l'on vise).
    MobHealth { id: u32, hp: f32, max: f32 },
    /// La saturation et l'epuisement du joueur, au dixieme pres, quand ils changent (au plus quatre fois par
    /// seconde). Le jeu ne s'en sert pas (Minecraft ne les envoie pas) ; les extensions les montrent (faim detaillee).
    Satiety { saturation: f32, exhaustion: f32 },
    /// Vague 5 des extensions : le serveur permet-il aux extensions de ses joueurs d'agir (trier, poser, pecher) et
    /// celles marquees « triche » ? La regle `extensions_agissantes`.
    ExtPolicy { actions: bool },
    /// Le carnet de route s'ouvre : les lignes deja ecrites (leur rang dans le carnet du pays, voir `carnet::ouvert`).
    Carnet { pays: crate::terre::Terre, lignes: Vec<u16> },
    /// Une tornade prise au lasso de Pecos Bill (`usa::ciel::Tornade::grain`) : elle n'existe plus.
    TornadeDomptee { grain: u32 },
    /// Lot C4 du plan de la Terre : un cube d'un monde cubique (`cube::emballer`), en coordonnees de cubes.
    Cube { cx: i32, cy: i32, cz: i32, data: Vec<u8> },
    /// Des cubes a oublier, tous ceux d'un tick.
    CubesOublies { list: Vec<(i32, i32, i32)> },
    /// Le toit d'une colonne d'un monde cubique : pour chaque case (z * 16 + x), la plus haute qui n'est pas de l'air ;
    /// au-dessus, le plein ciel. Il arrive avant les cubes de la colonne, et de nouveau quand il change. Emballe par
    /// `cube::toit_emballer`. `milieux` : sur la Terre, le milieu de chaque case de 4 x 4 (seize) ; vide ailleurs.
    Toit { cx: i32, cz: i32, toit: Vec<u8>, milieux: Vec<u8> },
    /// Lot S6 du plan de la Terre : des tuiles d'horizon demandees (`planete::horizon::Donnees::deballer`).
    Horizon { list: Vec<(crate::planete::horizon::Tuile, Vec<u8>)> },
    /// La carte du monde s'ouvre (lot J4), sur la latitude et la longitude ou l'on est ; y choisir un lieu repond par
    /// `ClientMsg::Naitre`.
    CarteDuMonde { ici: [f64; 2] },
    /// Lot J7 : ou prendre soi-meme les tuiles d'horizon, en HTTP (`<url>/horizon/<niveau>/<face>/<x>/<z>`).
    AdresseHorizon { url: String },
    /// Lot M10 du plan de la Suisse : les cables tendus dans ce monde (`crate::cables`) ; la liste remplace la precedente.
    Cables { portees: Vec<crate::cables::Portee> },
    /// Les plans de pieces que ce client ne connait pas (`science::Plan::ecrire`).
    Plans { list: Vec<Vec<u8>> },
    /// Ce que font les pieces des alentours : leur rotation, leur chaleur.
    Pieces { list: Vec<PieceVue> },
    /// L'atelier de montage s'ouvre.
    Atelier { pos: [i32; 3] },
    /// Le poste ouvert, tel qu'il est (voir `postes`) ; rien : il se ferme.
    Poste(Option<crate::postes::Poste>),
    /// Ce que lit le multimetre : des lignes toutes faites, et la tension et le courant de la courbe.
    Mesures { pos: [i32; 3], lignes: Vec<String>, trace: [f32; 2] },
    /// Les compositions de lots que ce client ne connait pas : leur cle, et la part de chaque substance (`lots`).
    Lots { list: Vec<(u64, Vec<(u8, f64)>)> },
    /// Ce que voit l'oscilloscope : des lignes toutes faites, la duree d'un tour (s ; zero : rien ne se repete), et la tension a
    /// chaque instant (s, V).
    Courbe { pos: [i32; 3], lignes: Vec<String>, periode: f32, points: Vec<[f32; 2]> },
    /// Ce que chante une membrane, tant qu'elle chante (redit deux fois par seconde ; vide : elle s'est tue) : la hauteur (Hz ; 0,
    /// un souffle ; -1, un coup sec) et le niveau a un metre (dB).
    Sons { pos: [f64; 3], list: Vec<[f32; 2]> },
    /// Ce que montre l'ecran d'une piece : ses mots, serres (`science::informatique::paquet`) ; vide, il est eteint.
    Ecran { pos: [i32; 3], mots: Vec<u8> },
    /// La voix d'un joueur, rendue par une membrane : de combien de decibels plus fort qu'a un metre de sa bouche.
    VoixRelais { id: u32, pos: [f64; 3], gain: f32, data: Vec<u8> },
    /// Un engin qui parait, ou qui a change.
    Engin(Box<EnginVu>),
    /// Il a bouge.
    EnginPos { id: u32, pose: PoseVue },
    /// Il n'est plus la.
    EnginParti { id: u32 },
    /// Les courroies tendues entre des poulies du monde : la liste remplace la precedente ; croisees ou non.
    Courroies { list: Vec<([i32; 3], [i32; 3], bool)> },
    /// Le vrai corps du joueur : son eau (0 a 20, comme la faim ; negatif : pas de vrai corps) et la chaleur de son coeur.
    Corps { eau: f64, coeur: f64 },
    /// Les ouvrages que ce client ne connait pas (`science::ouvrage::Ouvrage::ecrire`).
    Ouvrages { list: Vec<Vec<u8>> },
    /// Ce que fait la machine ouverte (`ateliers::EtatMachine`).
    Machine(crate::ateliers::EtatMachine),
    /// Les tas qui ont change autour de soi : de quoi, combien de kilos ; rien s'il n'y en a plus.
    #[allow(clippy::type_complexity)]
    Tas { list: Vec<([i32; 3], Option<(crate::items::Stack, f32)>)> },
    /// Ce que l'atelier trouve autour de soi : les tas, les coffres, les charrettes.
    Autour { list: Vec<crate::items::Stack> },
    /// Les choses a leur facon dont on porte des morceaux (`portage::facons`).
    /// Ce que l'on tient par les brancards : une brouette, une charrette.
    /// Le vrai sac ne compte pas ici (la regle `vrai_sac`, un mini-jeu) : on porte ce que l'on veut.
    SacLibre { on: bool },
    /// La regle `vrais_gestes` : ce que l'on casse veut son outil.
    VraisGestes { on: bool },
    Brancards { id: Option<u32> },
    /// Ce que porte une brouette ou une charrette : de quoi surtout, et combien pese le tout.
    Chargement { id: u32, de: Option<crate::items::Stack>, kg: f32 },
    Facons { list: Vec<crate::items::Stack> },
    /// Interne au serveur (n° 133 de l'audit Horizon) : un message deja encode, sa longueur devant, partage entre
    /// tous les joueurs qui le recoivent. Il part tel quel ; il ne passe jamais par serde. Toujours la derniere :
    /// serde ne la compte pas en lisant, mais la compte en ecrivant (une variante apres elle serait mal relue).
    #[serde(skip)]
    Encoded(std::sync::Arc<Vec<u8>>),
}

impl ServerMsg {
    /// Ou se passe ce message, s'il parle d'un lieu precis : sa place, puis la vitesse et le lacet qu'il porte. Sur la
    /// Terre, le serveur les traduit dans la grille de celui qui le recoit (`docs/plan-terre/07-jeu-et-service.md`, J1).
    #[allow(clippy::type_complexity)]
    pub fn lieu(&mut self) -> Option<(&mut [f64; 3], Option<&mut [f64; 3]>, Option<&mut f64>)> {
        use ServerMsg::*;
        Some(match self {
            PlayerPos { pos, yaw, .. } | MobSpawn { pos, yaw, .. } | MobPos { pos, yaw, .. } => (pos, None, Some(yaw)),
            DropSpawn { pos, vel, .. } | OrbSpawn { pos, vel, .. } | OrbMove { pos, vel, .. } | ProjSpawn { pos, vel, .. } => (pos, Some(vel), None),
            CloudSpawn { pos, .. } | FallingSpawn { pos, .. } | Lightning { pos } | Hanabi { pos, .. } | Particles { pos, .. } | ParticlesWith { pos, .. } | PlaySound { pos, .. } | Omen { pos, .. } | Sons { pos, .. } | VoixRelais { pos, .. } => (pos, None, None),
            Play { pos: Some(pos), .. } | Hook { pos: Some(pos), .. } => (pos, None, None),
            _ => return None,
        })
    }
}

/// G12 : les effets d'ecran de `/filtre` (les post_effect de Minecraft), a partir de 1 : nom, nom anglais.
pub const FILTERS: [(&str, &str); 4] = [("inverser", "invert"), ("kappa", "creeper"), ("jorogumo", "spider"), ("flou", "blur")];

/// G12 : les categories de son de `/son` et `/arreter_son`, dans l'ordre (SoundSource), avec leur nom francais.
pub const SOUND_CATS: [(&str, &str); 10] = [
    ("master", "tout"),
    ("music", "musique"),
    ("record", "disques"),
    ("weather", "meteo"),
    ("block", "blocs"),
    ("hostile", "hostiles"),
    ("neutral", "neutres"),
    ("player", "joueurs"),
    ("ambient", "ambiance"),
    ("voice", "voix"),
];

/// Les genres de `ServerMsg::Particles` : les tsubu courantes du client, dans l'ordre.
pub mod particle {
    use serde::{Deserialize, Serialize};

    /// Le nombre de genres de tsubu.
    pub const COUNT: usize = 131;

    /// Les genres de tsubu, dans l'ordre de leurs numeros (`ServerMsg::Particles`).
    pub const NAMES: [&str; COUNT] = [
        "fumee", "grande_fumee", "flamme", "flamme_bleue", "flamme_verte", "ki", "goutte_eau", "goutte_lave", "lave", "portail",
        "glyphe", "cendre", "cendre_blanche", "petale", "nuage", "balayage", "degats", "content", "effet", "eclaboussure",
        "miette", "feuille", "feuille_erable", "colere", "bloc", "marque_bloc", "bulle", "bulle_soufre", "gaz_nocif", "nuage_nocif",
        "geyser", "geyser_base", "geyser_bouffee", "geyser_panache", "critique", "lave_qui_tombe", "lave_au_sol", "eau_qui_tombe", "poussiere", "poussiere_changeante",
        "souffle_orochi", "visage_ancien", "coup_enchante", "baton_lumineux", "effet_colore", "grande_explosion", "explosion", "rafale", "petite_rafale", "rafales",
        "petites_rafales", "onde", "poussiere_qui_tombe", "etincelle", "sillage", "infeste", "feuille_pale", "feuille_orange", "feuille_jaune", "feuille_teintee",
        "ame_bleue", "charge", "charge_eclate", "ame", "eclair", "compost", "coeur", "effet_instantane", "objet", "trainee",
        "pause_croissance", "reprise_croissance", "boule_gluante", "toile", "boule_de_neige", "spore_mycelium", "note", "bouffee", "pluie", "fumee_blanche",
        "eternuement", "crachat", "encre", "omamori", "sous_eau", "sorciere", "bulle_eclate", "courant_bas", "colonne_bulles", "nautile",
        "iruka", "fumee_irori", "fumee_signal", "goutte_miel", "miel_qui_tombe", "miel_au_sol", "nectar", "spore_qui_tombe", "spore_rouge", "spore_bleue",
        "spore_dans_l_air", "goutte_larme", "larme_qui_tombe", "larme_au_sol", "portail_inverse", "petite_flamme", "flocon", "goutte_stalactite_lave", "lave_stalactite", "goutte_stalactite",
        "eau_stalactite", "encre_luisante", "lueur", "cire", "cire_otee", "etincelle_electrique", "grattage", "cri", "coquille", "panache_poussiere",
        "detection_epreuve", "detection_sinistre", "lien_coffre", "pilier_poussiere", "apparition_sinistre", "presage_raid", "presage_epreuve", "bloc_effrite", "luciole", "glu_soufre",
        "visee",
    ];

    /// Le genre de Minecraft 26.3 de chacun (ParticleTypes), vide pour ceux qui sont a Epicube seulement : /particule
    /// comprend l'un et l'autre nom.
    pub const MC: [&str; COUNT] = [
        "smoke", "large_smoke", "flame", "soul_fire_flame", "copper_fire_flame", "", "dripping_water", "dripping_lava", "lava", "portal",
        "enchant", "ash", "white_ash", "cherry_leaves", "cloud", "sweep_attack", "damage_indicator", "happy_villager", "effect", "splash",
        "", "", "red_poplar_leaves", "angry_villager", "block", "block_marker", "bubble", "sulfur_bubbles", "noxious_gas", "noxious_gas_cloud",
        "geyser", "geyser_base", "geyser_poof", "geyser_plume", "crit", "falling_lava", "landing_lava", "falling_water", "dust", "dust_color_transition",
        "dragon_breath", "elder_guardian", "enchanted_hit", "end_rod", "entity_effect", "explosion_emitter", "explosion", "gust", "small_gust", "gust_emitter_large",
        "gust_emitter_small", "sonic_boom", "falling_dust", "firework", "fishing", "infested", "pale_oak_leaves", "orange_poplar_leaves", "yellow_poplar_leaves", "tinted_leaves",
        "sculk_soul", "sculk_charge", "sculk_charge_pop", "soul", "flash", "composter", "heart", "instant_effect", "item", "trail",
        "pause_mob_growth", "reset_mob_growth", "item_slime", "item_cobweb", "item_snowball", "mycelium", "note", "poof", "rain", "white_smoke",
        "sneeze", "spit", "squid_ink", "totem_of_undying", "underwater", "witch", "bubble_pop", "current_down", "bubble_column_up", "nautilus",
        "dolphin", "campfire_cosy_smoke", "campfire_signal_smoke", "dripping_honey", "falling_honey", "landing_honey", "falling_nectar", "falling_spore_blossom", "crimson_spore", "warped_spore",
        "spore_blossom_air", "dripping_obsidian_tear", "falling_obsidian_tear", "landing_obsidian_tear", "reverse_portal", "small_flame", "snowflake", "dripping_dripstone_lava", "falling_dripstone_lava", "dripping_dripstone_water",
        "falling_dripstone_water", "glow_squid_ink", "glow", "wax_on", "wax_off", "electric_spark", "scrape", "shriek", "egg_crack", "dust_plume",
        "trial_spawner_detection", "trial_spawner_detection_ominous", "vault_connection", "dust_pillar", "ominous_spawning", "raid_omen", "trial_omen", "block_crumble", "firefly", "sulfur_cube_goo",
        "vibration",
    ];

    /// Ce qu'un genre demande en plus de son nom (ParticleOptions).
    pub const PLAIN: u8 = 0;
    pub const COLOR: u8 = 1;
    pub const FADE: u8 = 2;
    pub const BLOCK: u8 = 3;
    pub const ITEM: u8 = 4;
    pub const TOWARD: u8 = 5;
    pub const TRAIL: u8 = 6;
    pub const DELAY: u8 = 7;

    /// Ce que demande le genre `kind`.
    pub fn takes(kind: u8) -> u8 {
        match MC.get(kind as usize).copied().unwrap_or("") {
            "dust" | "entity_effect" | "tinted_leaves" | "instant_effect" => COLOR,
            "dust_color_transition" => FADE,
            "block" | "block_marker" | "falling_dust" | "dust_pillar" | "block_crumble" => BLOCK,
            "item" => ITEM,
            "vibration" => TOWARD,
            "trail" => TRAIL,
            "shriek" => DELAY,
            _ => PLAIN,
        }
    }

    /// Le genre nomme `word` (notre nom ou celui de Minecraft, avec ou sans « minecraft: »).
    pub fn find(word: &str) -> Option<u8> {
        let w = word.trim_start_matches("minecraft:");
        NAMES.iter().position(|n| *n == w).or_else(|| MC.iter().position(|n| !n.is_empty() && *n == w)).map(|i| i as u8)
    }

    /// Les options d'une tsubu (`ServerMsg::ParticlesWith`).
    #[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
    pub enum Arg {
        /// Une couleur (rgba) et une taille (poussiere, effet colore, feuille teintee, effet instantane).
        Color([u8; 4], f32),
        /// D'une couleur vers l'autre, et la taille (poussiere changeante).
        Fade([u8; 4], [u8; 4], f32),
        /// Un bloc et sa meta, dont la tsubu prend l'image (bloc, marque, poussiere qui tombe, pilier, effritement).
        Block(crate::blocks::B, u8),
        /// Un objet, dont elle prend l'image.
        Item(crate::items::Id),
        /// Vers un point, en tant de secondes, de cette couleur (vibration, trainee).
        Toward([f64; 3], f32, [u8; 4]),
        /// Une attente avant de paraitre, en secondes (cri).
        Delay(f32),
    }
}

/// Les genres de `ServerMsg::Titles` (les actions de /title).
pub mod titles {
    pub const TITLE: u8 = 0;
    pub const SUBTITLE: u8 = 1;
    pub const ACTIONBAR: u8 = 2;
    pub const CLEAR: u8 = 3;
    pub const RESET: u8 = 4;
    pub const TIMES: u8 = 5;
}

/// Ce qui tient une laisse (Leashable.LeashData.leashHolder) : un joueur, une creature ou une barque, ou le noeud
/// pose sur une palissade (LeashFenceKnotEntity).
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tether {
    Player(u32),
    Mob(u32),
    Knot([i32; 3]),
}

/// La preparation d'un saut a cheval (LocalPlayer.jumpRidingScale) apres `ticks` ticks de touche tenue : un dixieme
/// par tick jusqu'au plein a 10 ticks, puis elle retombe vers 0,8 (0,8 + 0,2 / (ticks - 9)).
pub fn ride_jump(ticks: u32) -> f32 {
    if ticks < 10 {
        ticks as f32 * 0.1
    } else {
        0.8 + 2.0 / (ticks as f32 - 9.0) * 0.1
    }
}

pub fn write_msg<W: Write, T: Serialize>(w: &mut W, msg: &T) -> io::Result<()> {
    queue_msg(w, msg)?;
    w.flush()
}

/// Ecrit un message sans vider le tampon : plusieurs messages partent alors ensemble, en un seul envoi, au
/// prochain `flush`.
pub fn queue_msg<W: Write, T: Serialize>(w: &mut W, msg: &T) -> io::Result<()> {
    let data = bincode::serialize(msg).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    w.write_all(&(data.len() as u32).to_le_bytes())?;
    w.write_all(&data)
}

pub fn read_msg<R: Read, T: DeserializeOwned>(r: &mut R) -> io::Result<T> {
    let mut len = [0u8; 4];
    r.read_exact(&mut len)?;
    let len = u32::from_le_bytes(len) as usize;
    if len > MAX_FRAME {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "message trop grand"));
    }
    let mut buf = vec![0u8; len];
    r.read_exact(&mut buf)?;
    bincode::deserialize(&buf).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La derniere variante envoyee se relit : `Encoded`, que serde ne compte pas en lisant, reste apres elle.
    #[test]
    fn derniere_variante_relue() {
        let mut f = Vec::new();
        queue_msg(&mut f, &ServerMsg::ChunkShared { cx: -3, cz: 7, ticket: 99 }).expect("ecrit");
        let back: ServerMsg = read_msg(&mut f.as_slice()).expect("relu");
        assert!(matches!(back, ServerMsg::ChunkShared { cx: -3, cz: 7, ticket: 99 }));
        let mut f = Vec::new();
        queue_msg(&mut f, &ClientMsg::SameProcess { token: 5 }).expect("ecrit");
        let back: ClientMsg = read_msg(&mut f.as_slice()).expect("relu");
        assert!(matches!(back, ClientMsg::SameProcess { token: 5 }));
    }
}
