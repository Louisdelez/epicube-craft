//! Creatures : intelligence, combat, elevage, apparitions et projectiles.
use shared::apport::{HARPON, TOMAHAWK};
use super::*;
use crate::world::MobSave;
use shared::blocks::*;
use shared::mobs as mk;
use shared::physics::d::{move_body, overlaps};

pub(crate) mod abeilles;
pub(crate) mod compagnons;
pub(crate) mod hoko;
pub(crate) mod kusuri;
pub(crate) mod karakuri;
pub(crate) mod tobira;
pub(crate) mod laisse;
pub(crate) mod mer;
pub(crate) mod montures;
pub(crate) mod usagi;
pub(crate) mod yagi;
pub(crate) mod umigame;
pub(crate) mod gama;
pub(crate) mod higuma;
pub(crate) mod koke;
pub(crate) mod baku;
pub(crate) mod senzanko;
pub(crate) mod yoroikake;
pub(crate) mod zabuton;
pub(crate) mod kitsune;
pub(crate) mod mejiro;
pub(crate) mod yamaneko;
pub(crate) mod iruka;
pub(crate) mod osanshouo;
pub(crate) mod omugai;
pub(crate) mod kesaran;
pub(crate) mod oni;
pub(crate) mod funayurei;
pub(crate) mod bushi;
pub(crate) mod kumo;
pub(crate) mod nuppe;
pub(crate) mod yamauba;
pub(crate) mod mushi;
pub(crate) mod makura;
pub(crate) mod tsukimono;
pub(crate) mod chochin;
pub(crate) mod yurei;
pub(crate) mod kodama;
pub(crate) mod kamaitachi;
pub(crate) mod miira;
pub(crate) mod shachihoko;
pub(crate) mod iomochi;
pub(crate) mod nio;
pub(crate) mod yukidaruma;
pub(crate) mod gyoshonin;
pub(crate) mod amerique;
pub(crate) mod suisse_ferme;
pub(crate) mod suisse_nuits;
pub(crate) mod suisse_faune;
pub(crate) mod faune;
pub(crate) mod legendes;
pub(crate) mod boss_usa;
pub(crate) mod suisse_legendes;
pub(crate) mod boss_suisse;
pub(crate) mod gestes;
pub(crate) mod nobushi;
pub(crate) mod onmyoji;
pub(crate) mod kitsunetsuki;
pub(crate) mod sanzoku;
pub(crate) mod ushioni;
pub(crate) mod gaki;
pub(crate) mod okubi;
pub(crate) mod gashadokuro;
pub(crate) mod wanyudo;
pub(crate) mod inoshishi;
pub(crate) mod inoshishibito;
pub(crate) mod yogangani;
pub(crate) mod tamamushi;
pub(crate) mod sazae;
pub(crate) mod orochi;
pub(crate) mod kuraoni;
pub(crate) mod ryujin;
pub(crate) mod raid;
pub(crate) mod komori;
pub(crate) mod panda;
pub(crate) mod konayuki;
pub(crate) mod climat;
pub(crate) mod ittan;
pub(crate) mod neutres;
#[cfg(test)]
mod creatures9;

pub struct Mob {
    /// Dernier joueur a l'avoir frappee, et le niveau de Butin de son arme : a sa mort, il recoit
    /// l'experience et le butin en plus.
    pub slayer: Option<(u32, u8)>,
    pub id: u32,
    pub kind: shared::mobs::Espece,
    /// Creature de mod dont elle a l'apparence et les caracteristiques (0 : aucune).
    pub skin: u32,
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f64,
    pub hp: f64,
    /// La vie et la vie maximale deja dites aux joueurs (`ServerMsg::MobHealth`) ; NaN : rien encore.
    pub(crate) told_hp: [f32; 2],
    pub(crate) on_ground: bool,
    /// Le chemin marche depuis son dernier pas qui fait vibrer ; un coup recu ce tick (voir `sasayaki`).
    stride: f64,
    pub(crate) shaken: bool,
    /// Direction de promenade et temps avant d'en changer.
    wander: Vec3,
    timer: f64,
    atk_cd: f64,
    pub(crate) hurt_cd: f64,
    /// Fuite apres un coup (animaux).
    pub(crate) panic: f64,
    flee_from: Vec3,
    /// Envie de se reproduire, puis repos.
    pub(crate) love: f64,
    pub(crate) breed_cd: f64,
    /// Secondes passees pres d'un partenaire, lui aussi pret.
    mate: f64,
    /// Ticks passes sans joueur a 32 blocs (Mob.noActionTime) : un monstre finit par s'en aller.
    quiet: u32,
    /// Negatif tant que l'animal est un petit.
    pub age: f64,
    /// Un petit que la tanpopo doree garde petit (AgeableMob.AGE_LOCKED), et les secondes avant qu'elle puisse
    /// resservir. Enregistre dans l'age : un petit garde petit a un age sous celui d'un nouveau-ne.
    pub(crate) age_lock: bool,
    lock_cd: f64,
    pub(crate) egg: f64,
    /// Tondu (positif) : la fourrure repousse quand il broute.
    pub(crate) shorn: f64,
    /// Ce que fait une abeille (voir `abeilles`).
    pub(crate) bee: abeilles::Bee,
    /// Ou la creature est apparue : un villageois ne s'en eloigne pas.
    home: Vec3,
    fuse: f64,
    burn_t: f64,
    /// Ticks de feu (Aura de feu, Flamme) et secondes de lenteur IV (Fleau des arthropodes).
    pub(crate) fire: i32,
    /// Si les joueurs la voient en flammes (envoye a chaque changement, `MobFire`).
    fire_shown: bool,
    /// Ses effets durables (voir `kusuri`).
    pub(crate) fx: shared::effects::Effects,
    /// G20 : ses attributs et l'aspect de son point de passage.
    pub(crate) attrs: shared::zokusei::Attrs,
    pub(crate) icon: shared::repere::Icon,
    tp_cd: f64,
    sent: Vec3,
    sent_yaw: f64,
    pub(crate) dead: bool,
    /// Wyrm : 0 = tourne autour de l'ile, 1 = pique sur un joueur.
    phase: u8,
    phase_t: f64,
    /// Joueur pris en chasse, et ticks depuis qu'il n'a plus ete vu (perdu au-dela de 60).
    pub(crate) target: Option<u32>,
    unseen: u32,
    /// Chemin a suivre (positions des pieds), sa destination, et ticks avant de le recalculer.
    pub(crate) path: Vec<Vec3>,
    path_goal: Vec3,
    path_cd: i32,
    /// Secondes sans avancer alors qu'elle le voudrait : le chemin est refait.
    stuck: f64,
    /// Le prochain pas monte : il faut sauter.
    leap: bool,
    /// Ce que porte un vehicule : ses passagers ; pour la barque, son elan, son etat dans l'eau ; son usure.
    pub(crate) ride: crate::bateau::Ride,
    /// Le vehicule ou la creature est assise.
    pub(crate) seat: Option<u32>,
    /// Ce qui fait d'un okami ou d'un neko un compagnon (voir `compagnons`).
    pub(crate) pet: compagnons::Pet,
    /// Le nom que lui a donne une nafuda (voir `nafuda`) : il se lit au-dessus d'elle, et elle ne s'en va plus.
    pub(crate) name: Option<String>,
    /// Le samourai squelette fuit un okami, la lanterne hantee un neko.
    afraid: bool,
    /// Ce qui fait d'un equide ou d'un sanglier une monture (voir `montures`).
    pub(crate) steed: montures::Steed,
    /// Ce que tient et porte la creature (sa main, sa tete) : le hoko de fer de l'oni cavalier, le kabuto de fer des
    /// cavaliers du piege ; ce qui en a ete montre aux joueurs.
    pub(crate) hand: Option<Stack>,
    pub(crate) head: Option<Stack>,
    /// Le reste de son armure : torse, jambes, pieds (l'oni et le samourai squelette en naissent parfois vetus).
    pub(crate) wear: [Option<Stack>; 3],
    /// G35 : ce que lui a donne un autel maudit ne tombe jamais (slot_drop_chances 0).
    pub(crate) trial_gear: bool,
    /// Le droit de ramasser, et ce qu'elle a ramasse (voir `oni`).
    pub(crate) loot: oni::Loot,
    /// Ce que l'oni tient de sa naissance pour la horde : renforts, chef, portee (voir `oni`).
    pub(crate) horde: oni::Horde,
    /// La poule d'un jockey (Chicken.isChickenJockey) : elle ne pond pas, s'en va comme un monstre, rapporte 10 points.
    pub(crate) jockey: bool,
    /// Ce que porte et fait le funayurei (voir `funayurei`).
    pub(crate) funa: funayurei::Funa,
    /// La taille d'un nuppeppo (1, 2 ou 4 ; 0 pour les autres), voir `nuppe`.
    pub(crate) size: u8,
    /// Les ticks avant son prochain bond.
    pub(crate) hop: i32,
    /// Le yamauba : ses fioles et ses effets (voir `yamauba`).
    pub(crate) yama: yamauba::Yama,
    /// L'ishi-mushi : le reveil de ses freres (voir `mushi`).
    pub(crate) mushi: mushi::Mushi,
    /// Le vol du makura-gaeshi (voir `makura`).
    pub(crate) makura: makura::Makura,
    /// Le tsukimono : son exorcisme ; la faiblesse de toute creature (voir `tsukimono`).
    pub(crate) tsuki: tsukimono::Tsuki,
    /// Le villageois que chasse un oni (voir `tsukimono`).
    pub(crate) hunt: Option<u32>,
    /// G22 : les portes qu'elle a ouvertes et refermera (voir `tobira`).
    pub(crate) doors: Vec<[i32; 3]>,
    /// La meche de la lanterne hantee (voir `chochin`).
    pub(crate) chochin: chochin::Chochin,
    /// Ce que fait le yurei de sa proie (voir `yurei`).
    pub(crate) yurei: yurei::Yurei,
    /// Le kodama et son coeur (voir `kodama`).
    pub(crate) kodama: kodama::Kodama,
    /// Le froid de la neige poudreuse (voir `konayuki`).
    pub(crate) chill: konayuki::Chill,
    /// Ce que fait le kamaitachi (voir `kamaitachi`).
    pub(crate) kama: kamaitachi::Kama,
    /// Ce que fait le shachihoko (voir `shachihoko`).
    pub(crate) shachi: shachihoko::Shachi,
    /// Ce que porte l'io-mochi (voir `iomochi`).
    pub(crate) io: iomochi::Io,
    /// Ce que fait un Nio, gardien de fer (voir `nio`).
    pub(crate) nio: nio::Nio,
    /// Ce que fait un yuki-daruma (voir `yukidaruma`).
    pub(crate) daruma: yukidaruma::Daruma,
    /// Ce que fait un gyoshonin, ou une de ses kamoshika (voir `gyoshonin`).
    pub(crate) peddle: gyoshonin::Peddler,
    /// Ce que fait un nobushi (voir `nobushi`).
    pub(crate) nob: nobushi::Nobushi,
    /// Ce que fait une creature des USA (voir `amerique`).
    pub(crate) am: amerique::Amerique,
    /// Ce que font les creatures de la nuit suisse (voir `suisse_nuits`).
    pub(crate) nuit: suisse_nuits::Nuit,
    /// Le sanzoku, l'onmyoji, ses shikigami et ses kiba (voir `onmyoji`).
    pub(crate) ill: onmyoji::Ill,
    /// L'ushi-oni (voir `ushioni`).
    pub(crate) ushi: ushioni::Ushi,
    /// Le gaki : sa colere (voir `gaki`).
    pub(crate) gaki: gaki::Gaki,
    /// L'okubi : sa charge, sa flanerie (voir `okubi`).
    pub(crate) okubi: okubi::Okubi,
    /// Le wanyudo : sa salve, sa hauteur (voir `wanyudo`).
    pub(crate) wanyudo: wanyudo::Wanyudo,
    /// Les sangliers de Yomi : leur conversion, leur coup, le portail qu'ils fuient (voir `inoshishi`).
    pub(crate) ino: inoshishi::Inoshishi,
    /// Le peuple sanglier : sa colere, l'or qu'il admire, sa chasse (voir `inoshishibito`).
    pub(crate) hito: inoshishibito::Hito,
    /// Le yōgan-gani : grelotte-t-il, la lave qu'il rejoint (voir `yogangani`).
    pub(crate) gani: yogangani::Gani,
    /// La tama-mushi : sa vie ; le yurei qui la chasse : son temps entre deux coups (voir `tamamushi`).
    pub(crate) tama: tamamushi::Tama,
    /// La sazae-oni : son ouverture, ses tirs (voir `sazae`).
    pub(crate) sazae: sazae::Sazae,
    /// Orochi : son eveil, ses tetes, ses tirs (voir `orochi`).
    pub(crate) orochi: orochi::Orochi,
    /// Kuraoni : sa colere, ses oreilles, son cri (voir `kuraoni`).
    pub(crate) kuraoni: kuraoni::Kuraoni,
    /// Le Ryujin : sa phase, ses cibles, son cristal (voir `ryujin`).
    pub(crate) ryu: ryujin::Ryu,
    /// Le raid dont il est (voir `raid`).
    pub(crate) raid: Option<u32>,
    shown_gear: (shared::items::Id, shared::items::Id, [shared::items::Id; 3]),
    /// Les garnitures maki-e annoncees de ce qu'elle porte (`makie::code`).
    shown_trims: [u16; 4],
    /// Les couleurs annoncees de son cuir teint, de son armure d'okami ou de son bajo (`somekawa::code`).
    shown_tints: [u32; 4],
    /// La charge d'une creature armee d'un hoko (SpearUseGoal), les cibles qu'elle a touchees recemment, et si les
    /// joueurs la voient charger.
    pub(crate) spear: Option<hoko::SpearUse>,
    pub(crate) stabbed: Vec<(hoko::Cible, u64)>,
    shown_charge: bool,
    /// Sa laisse et sa place dans une caravane (voir `laisse`).
    pub(crate) leash: laisse::Leash,
    /// Ce qui fait d'un karakuri un rangeur d'akagane (voir `karakuri`).
    pub(crate) karakuri: karakuri::Karakuri,
    /// Ce qui fait nager un calmar (voir `mer`).
    pub(crate) swim: mer::Swim,
    /// Ce qui fait d'un usagi un lapin (voir `usagi`).
    pub(crate) usagi: usagi::Usagi,
    /// Ce qui fait d'un yagi une chevre (voir `yagi`).
    pub(crate) yagi: yagi::Yagi,
    /// Ce qui fait d'une umigame une tortue (voir `umigame`).
    pub(crate) umigame: umigame::Umigame,
    /// Ce qui fait d'un panda un panda (voir `panda`).
    pub(crate) panda: panda::Panda,
    /// Ce qui fait d'un higuma un higuma (voir `higuma`).
    pub(crate) higuma: higuma::Higuma,
    /// Ce qui fait d'un gama un gama (voir `gama`).
    pub(crate) gama: gama::Gama,
    /// Ce qui fait d'une komori une komori (voir `komori`).
    pub(crate) komori: komori::Komori,
    /// Ce qui fait d'un koke-shika un koke-shika (voir `koke`).
    pub(crate) koke: koke::Koke,
    /// Ce qui fait d'un baku un baku (voir `baku`).
    pub(crate) baku: baku::Baku,
    /// Ce qui fait d'un senzankō un senzankō (voir `senzanko`).
    pub(crate) senzanko: senzanko::Senzanko,
    /// Ce qui fait d'un kitsune un kitsune (voir `kitsune`).
    pub(crate) kitsune: kitsune::Kitsune,
    /// Ce qui fait d'un mejiro un mejiro (voir `mejiro`).
    pub(crate) mejiro: mejiro::Mejiro,
    /// Ce qui fait d'un yamaneko un yamaneko (voir `yamaneko`).
    pub(crate) yamaneko: yamaneko::Yamaneko,
    /// Ce qui fait d'un iruka un iruka (voir `iruka`).
    pub(crate) iruka: iruka::Iruka,
    /// Ce qui fait d'un osanshouo un osanshouo (voir `osanshouo`).
    pub(crate) osanshouo: osanshouo::Osanshouo,
    /// Ce qui fait d'un omugai un omugai (voir `omugai`).
    pub(crate) omugai: omugai::Omugai,
    /// Ce qui fait d'un kesaran un kesaran (voir `kesaran`).
    pub(crate) kesaran: kesaran::Kesaran,
    /// Ce qui fait d'un ittan-momen un ittan-momen (voir `ittan`).
    pub(crate) ittan: ittan::Ittan,
    /// G11 : le joueur mort a qui elle en veut encore (sans `pardon_des_morts`), et sa colere contre tous les joueurs
    /// (`colere_universelle`), en ticks.
    pub(crate) grudge: Option<u32>,
    pub(crate) anger_all: u32,
    /// G12 : ses etiquettes (`/etiquette`) et son equipe (`/equipe`).
    pub(crate) tags: Vec<String>,
    pub(crate) team: Option<String>,
    /// La vie d'un villageois, que garde le tsukimono (voir `village`).
    pub(crate) folk: crate::village::Folk,
    /// Qui l'a nourri pour qu'il s'accouple (la confiance du petit kitsune).
    pub(crate) love_by: Option<String>,
    /// Ce qui fait vivre une bete de la ferme selon les vraies lois (voir `etable`).
    pub(crate) ferme: Option<Box<crate::etable::Etat>>,
    /// Le temps qu'elle a vecu, et le petit qu'elle porte (voir `portees`).
    pub(crate) vie: crate::portees::Vie,
    /// Ce qui vient d'arriver a l'armure d'okami (fendue, brisee), a faire entendre.
    pub(crate) yoroi_event: Option<u8>,
    /// Tuee par l'explosion d'un chōchin charge : elle laisse sa tete (voir `dokuro`).
    pub(crate) beheaded: bool,
    /// La rekōdo qu'elle laissera, selon le coup qui l'a tuee : 1, celles d'un chōchin tue par la fleche d'un
    /// samourai squelette ; 2, « Namida », l'okubi tue par sa boule renvoyee (voir `chikuonki`).
    pub(crate) record: u8,
    /// G17 : la commande du meirei-guruma, sa reponse, ses reussites.
    pub(crate) meirei: Option<Box<shared::meirei::Data>>,
    /// G17 : ce que montre une entite technique (voir `kazari`).
    pub(crate) kazari: Option<Box<shared::kazari::Data>>,
    /// G23 : l'allure du yoroi-kake, sa main gauche (voir `yoroikake`).
    pub(crate) stand: Option<Box<yoroikake::Stand>>,
}

impl Mob {
    /// Tout ce dont elle se souvient d'un lieu, relu dans une autre grille de la Terre (voir `coutures`).
    pub(crate) fn suivre(&mut self, c: &crate::coutures::Couture) {
        macro_rules! suivent {
            ($($f:ident),+) => { $(crate::coutures::Suit::suit(&mut self.$f, c);)+ };
        }
        suivent!(wander, flee_from, home, sent, path, path_goal, doors, bee, ride, pet, steed, horde, funa, makura, kodama, kama, shachi, peddle, nob, am, nuit, ill);
        suivent!(okubi, ino, hito, gani, orochi, kuraoni, ryu, spear, leash, karakuri, swim, usagi, yagi, umigame, panda, gama, komori, baku, kitsune, mejiro);
        suivent!(yamaneko, iruka, osanshouo, omugai, kesaran, ittan, folk);
    }

    /// Elle vient de passer dans un autre monde, en `pos`, avec le groupe `avec` : elle garde sa vie, sa charge, son
    /// humeur, et oublie ce qu'elle visait et les lieux de l'autre monde.
    pub(crate) fn arriver_ailleurs(&mut self, pos: Vec3, avec: &std::collections::HashSet<u32>) {
        (self.pos, self.sent, self.home) = (pos, pos, pos);
        self.path.clear();
        (self.path_goal, self.path_cd, self.stuck) = (pos, 0, 0.0);
        self.doors.clear();
        (self.target, self.unseen, self.raid) = (None, 0, None);
        self.hunt = self.hunt.filter(|h| avec.contains(h));
        (self.pet.prey, self.pet.perch, self.pet.bait) = (None, None, None);
        (self.bee.hive, self.bee.flower, self.bee.goal) = (None, None, None);
    }

    /// G22 : la part du recul qu'elle encaisse, 1 - resistance au recul (l'attribut, sa base selon l'espece).
    /// G22 : jusqu'ou l'appat la tente (TEMPT_RANGE, 10 blocs).
    pub(crate) fn tempt_range(&self) -> f64 {
        self.attrs.value(shared::zokusei::TEMPT_RANGE, mk::TEMPT_RANGE)
    }

    /// G22 : la part du recul qu'elle encaisse, 1 - resistance au recul (l'attribut, sa base selon l'espece).
    pub(crate) fn knock_k(&self) -> f64 {
        (1.0 - self.attrs.value(shared::zokusei::KNOCKBACK_RESISTANCE, 1.0 - higuma::knock_taken(self.kind))).max(0.0)
    }

    /// Tond un tanuki adulte qui ne l'est pas deja : la fourrure de sa couleur, s'il en avait.
    pub(crate) fn shear_wool(&mut self) -> Option<B> {
        if self.kind == mk::SHEEP && self.age >= 0.0 && self.shorn <= 0.0 {
            self.shorn = 1.0;
            Some(self.fleece())
        } else {
            None
        }
    }

    /// Le bois d'une barque : l'essence de sa fune, garde dans `steed.temper` (une barque n'a pas d'humeur).
    pub fn essence(&self) -> shared::woods::Essence {
        self.steed.temper.max(0) as shared::woods::Essence
    }

    /// La fourrure d'un tanuki, a sa couleur (gardee dans `pet.variant`).
    pub(crate) fn fleece(&self) -> B {
        // Une bete de pays dont la toison est un objet a elle (la laine du nez-noir) le donne, quelle que soit sa couleur.
        shared::ferme::toison(self.skin).unwrap_or_else(|| shared::dyes::wool(self.pet.variant & 15))
    }

    /// Ce que les joueurs voient d'un tanuki : sa couleur, et s'il est tondu (bit 4) ; d'une barque : le bois de
    /// son essence ; d'un usagi : sa robe.
    fn fleece_state(&self) -> Option<i16> {
        if mk::is_boat(self.kind) {
            return Some(self.essence() as i16);
        }
        // La robe d'un usagi.
        if self.kind == mk::USAGI {
            return Some(self.pet.variant as i16);
        }
        // Le doro-bushi tondu a perdu ses champignons (bit 4).
        if self.kind == mk::DORO_BUSHI {
            return Some(if self.shorn > 0.0 { 16 } else { 0 });
        }
        (self.kind == mk::SHEEP).then(|| (self.pet.variant & 15) as i16 | if self.shorn > 0.0 { 16 } else { 0 })
    }
}

/// Le bit qui distingue, parmi les corps qu'une fleche a perfores, les joueurs des creatures.
const PIERCED_PLAYER: u32 = 1 << 31;

pub struct Proj {
    pub(crate) id: u32,
    pub(crate) pos: Vec3,
    pub(crate) vel: Vec3,
    age: f64,
    /// 0 = fleche, 1 = boule de feu, 2 = lance, 3 = kunai.
    pub(crate) kind: shared::mobs::Espece,
    /// Degats ; pour une fleche, ses degats de base (2, plus la Puissance) : elle blesse de
    /// vitesse (en blocs par tick) x base, arrondi au-dessus, comme dans Minecraft.
    dmg: f64,
    /// Fleche tiree a pleine tension : un bonus critique de 0 a (degats / 2 + 1).
    crit: bool,
    /// Joueur qui a tire : son projectile blesse les creatures, pas lui.
    pub(crate) owner: Option<u32>,
    /// Objet a laisser au sol la ou le projectile s'arrete.
    pub(crate) stack: Option<Stack>,
    /// Enchantements de l'arc ou de la lance qui l'a lance (Frappe, Flamme, Loyaute, Canalisation).
    ench: shared::ench::Ench,
    /// Le remede d'une ya enduite.
    tip: Option<u16>,
    /// La creature qui a tire (le crachat d'une kamoshika) : il ne la touche pas, mais touche les autres.
    pub(crate) by: Option<u32>,
    /// Le nom de la creature qui a tire, pris au depart du coup : elle peut mourir avant qu'il n'arrive. Aucun pour un
    /// joueur (`owner`) ni pour un lanceur.
    tireur: Option<crate::sommeil::Auteur>,
    /// Perforation : combien de corps la fleche traverse encore, et ceux deja touches (les joueurs marques du bit
    /// fort).
    pub(crate) pierce: u8,
    pierced: Vec<u32>,
    /// Les creatures que ce trait a abattues (pour les exploits du dokyu).
    slain: Vec<shared::mobs::Espece>,
    /// Un carreau de dokyu.
    pub(crate) bolt: bool,
    /// La course d'une balle de sazae-oni vers sa proie (voir `sazae`).
    aim: Option<sazae::Homing>,
    /// Plantee dans un bloc : depuis combien de temps, et ce bloc (AbstractArrow.inGround). Elle s'y voit, se
    /// ramasse, et retombe si le bloc s'en va.
    pub(crate) planted: Option<(f64, [i32; 3])>,
}
impl Proj {
    /// Il passe dans une autre grille de la Terre (voir `coutures`).
    pub(crate) fn changer_de_grille(&mut self, t: &shared::planete::globe::Passage) {
        let c = crate::coutures::Couture::de(t);
        (self.pos, self.vel) = (t.pos, t.m * self.vel);
        crate::coutures::Suit::suit(&mut self.aim, &c);
        crate::coutures::Suit::suit(&mut self.planted, &c);
    }
}

/// Le bit d'une course de projectile qui le dit plante (le client le fige, ses fleches ne tombent plus).
pub(crate) const PLANTED: shared::mobs::Espece = shared::proto::PLANTED;

/// La « pointe » d'une hotaru-ya : ce qu'elle touche luit dix secondes.
pub(crate) const HOTARU_TIP: u16 = u16::MAX;

/// Effets decides pendant la mise a jour des creatures, appliques ensuite.
enum Act {
    /// Coup sur un joueur : (joueur, degats, recul, creature qui frappe).
    Hurt(u32, f64, Vec3, u32),
    /// La lanterne hantee saute : (ou, puissance).
    Explode(Vec3, f64),
    /// La prochaine explosion est celle d'un chōchin charge : la premiere creature qu'elle tue y laisse sa tete.
    Charged,
    /// Un tir : depart, vitesse, genre, qui tire.
    Shoot(Vec3, Vec3, shared::mobs::Espece, u32),
    /// La fleche d'un samourai squelette : depart, vitesse, base de degats, effet (voir `bushi`), tireur.
    Arrow(Vec3, Vec3, f64, Option<u16>, u32, shared::ench::Ench),
    /// Le nuppeppo qui meurt se divise (voir `nuppe`).
    Split(shared::mobs::Espece, Vec3, u8, Option<u32>),
    /// Un gros io-mochi meurt : deux petits.
    Bud(Vec3),
    /// Une creature blessee sous Mushi-tsuki lache des ishi-mushi : (d'ou, son lacet).
    Infested(Vec3, f64),
    /// Ce que laisse la mort d'une creature sous effets (voir `kusuri`).
    DeathFx(Box<kusuri::DeathFx>),
    /// La rafale d'un kamaitachi : depart, vitesse, qui la souffle (voir `kamaitachi`).
    Gust(Vec3, Vec3, u32),
    /// La fiole eclatante que jette un yamauba : depart, vitesse, remede, qui la jette.
    Brew(Vec3, Vec3, u16, u32),
    Drop(Vec3, Stack),
    Send(ServerMsg),
    /// Piqure d'abeille : (joueur, abeille).
    Sting(u32, u32),
    /// Un poisson en rejoint un autre, son chef de banc : (poisson, chef).
    School(u32, u32),
    /// Le fugu gonfle pique un joueur : (joueur, degats, ticks de poison).
    Puff(u32, f64, i32),
    /// G9 : la piqure du fugu gonfle sur une creature : (victime, degats, ticks de poison, fugu).
    PuffMob(u32, f64, i32, u32),
    /// Le vehicule fait descendre ses passagers.
    Eject(u32),
    /// G17 : le meirei-guruma lance sa commande.
    Guruma(u32),
    /// Les passagers de la barque encaissent une chute : (barque, degats).
    RiderFall(u32, f64),
    /// Le vehicule disparu lache son contenu, la ou il etait.
    Spill(u32, Vec3),
    /// Le daihachi a poudre saute : (ou, puissance).
    Blast(Vec3, f64),
    /// Morsure d'okami sur une creature : (victime, degats, direction, okami).
    Bite(u32, f64, Vec3, u32),
    /// G23 : l'io-mochi chaud brule d'un point qui le touche (sulfur_cube_hot) : un joueur, ou une creature (mob vrai).
    Scald(u32, bool, u32),
    /// La monture menee retombe : (monture, hauteur de chute).
    MountFall(u32, f64, f64),
    /// Le cavalier mene sa monture (Mob.getNavigation de la monture) : (monture, vitesse voulue en part de la sienne,
    /// ou regarder).
    Lead(u32, Vec3, Option<Vec3>),
    /// La charge d'une creature armee d'un hoko, ce tick.
    Charge(u32),
    /// Le piege du hone-uma se declenche.
    Trap(u32),
    /// Coup de tete d'un yagi sur une creature : (victime, degats, recul, yagi).
    Ram(u32, f64, Vec3, u32),
    /// Crachat de kamoshika : (d'ou, vitesse, kamoshika).
    Spit(Vec3, Vec3, u32),
    /// Un petit panda eternue la : les adultes alentour sursautent.
    Startle(Vec3),
    /// Un iruka frappe par ce joueur : sa bande le mord (voir `iruka`).
    Pod(Vec3, u32),
    /// Un joueur a tue cette creature : les osanshouo qui la combattaient le soignent (voir `osanshouo`).
    Support(u32, u32),
    /// Le joueur a tue cette creature (ou, et si c'etait un chef de bande) : son emaki l'apprend.
    Slain(u32, shared::mobs::Espece, Vec3, bool),
    /// Le funayurei lance son yari : (d'ou, vitesse, qui).
    Lance(Vec3, Vec3, u32),
    /// Un ishi-mushi entre dans cette pierre (voir `mushi`).
    Infest([i32; 3]),
    /// Un ishi-mushi frappe reveille ses freres autour de cette case.
    Wake([i32; 3]),
    /// Coup d'un oni sur un villageois : (victime, degats, direction, oni), voir `tsukimono`.
    Strike(u32, f64, Vec3, u32),
    /// Le tsukimono exorcise redevient villageois : (ou, lacet, metier, ce qu'il portait).
    Cured(Vec3, f64, Box<crate::village::Folk>, Vec<Stack>, Option<u32>),
    /// Un villageois tue par ce joueur : les temoins s'en souviennent (voir `village`).
    Murdered(Vec3, u32),
    /// Le coup d'un Nio sur une creature : (victime, degats, recul, Nio), voir `nio`.
    Smash(u32, f64, Vec3, u32),
    /// G22 : le Nio pose son lycoris sur l'antenne de ce karakuri.
    Gift(u32),
    /// Le trait d'un nobushi : depart, vitesse, qui le tire (il blesse aussi les creatures).
    Bolt(Vec3, Vec3, u32),
    /// Le coup d'un sanzoku ou d'un shikigami sur une creature : (victime, degats, recul, qui frappe).
    Hack(u32, f64, Vec3, u32),
    /// La morsure des kiba : (qui, onmyoji).
    Fang(compagnons::Foe, u32),
    /// Le tanuki bleu que l'onmyoji fait rouge.
    Wololo(u32),
    /// L'ushi-oni rugit.
    Roar(u32),
    /// Un gaki rappelle sa bande : (lui, ou, sa portee, sa proie).
    GakiAlert(u32, Vec3, f64, u32),
    /// La petite boule de feu d'un wanyudo : (d'ou, vitesse, wanyudo).
    Ember(Vec3, Vec3, u32),
    /// La boule de feu d'un okubi : (d'ou, vitesse, okubi).
    Fireball(Vec3, Vec3, u32),
    /// La balle d'une sazae-oni : (d'ou, sazae-oni, sa proie).
    SazaeShot(Vec3, u32, u32),
    /// Une sazae-oni dedoublee : sa soeur nait ici, de sa teinture.
    SazaeBud(Vec3, u8),
    /// Un feuillage que brise l'ushi-oni.
    Crush([i32; 3]),
    /// La boule de neige d'un yuki-daruma : (d'ou, vitesse, yuki-daruma).
    Snowball(Vec3, Vec3, u32),
    /// Un inoshishi-bito lance une chasse : les siens alentour n'en lanceront plus de sitot (voir `inoshishibito`).
    Hunted(Vec3, u32),
    /// G23 : un petit inoshishi-bito monte sur un marcassin (petit, monture).
    HitoRide(u32, u32),
    /// Le souffle du Ryujin : une brume (position, rayon, croissance par tick, duree).
    Breath(Vec3, f64, f64, u32),
    /// G22 : la brume des effets d'une lanterne hantee qui eclate.
    EffectCloud(Vec3, Vec<shared::effects::Effect>),
    /// Orochi : l'explosion de son eveil ; un crane (d'ou, vers ou, Orochi, bleu) ; les blocs qu'il brise autour de lui.
    OrochiWake(Vec3),
    /// L'obscurite de Kuraoni : (centre, rayon).
    Darkness(Vec3, f64),
    /// Le cri de Kuraoni touche un joueur : (joueur, depart, arrivee, Kuraoni).
    KuraoniSonic(u32, Vec3, Vec3, u32),
    OrochiSkull(Vec3, Vec3, u32, bool),
    OrochiBreak(Vec3),
}

fn cell(p: Vec3) -> [i32; 3] {
    [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32]
}

/// Mene une creature vers `goal` en suivant un chemin (voir `shared::path`), refait comme dans Minecraft :
/// tous les 4 a 10 ticks quand la cible a bouge d'un bloc (plus rarement de loin), ou quand elle est
/// coincee. Renvoie la vitesse voulue ; `m.leap` dit s'il faut sauter.
/// Calculs de chemin permis par tick, pour tout le serveur : les autres attendent le tick suivant.
const PATHS_PER_TICK: u32 = 8;

/// Ce que les tours d'une part de la liste partagent, dans l'ordre de la liste (voir `tour`).
struct Lane {
    /// Les recherches de chemin qui restent a cette part.
    paths: u32,
    /// n° 121 : le budget mis de cote pendant le tour d'une creature lointaine.
    saved_paths: Option<u32>,
    acts: Vec<Act>,
    /// Les postes de travail deja pris (voir `village`).
    held: crate::village::Held,
    wyrm_dead: bool,
    /// Ce que les tours de cette part ont deja change (voir `tour::Part`).
    part: crate::tour::Part,
    /// Pour chaque tour, dans l'ordre : la creature (sa place dans la liste), ses effets et ses changements.
    marks: Vec<(u32, u32, u32)>,
    later: Vec<crate::tour::Plus>,
}

/// Moins de creatures vivantes que cela, la boucle reste d'une piece : la partager couterait plus qu'elle ne rapporte
/// (comme `MIN_TICKING` chez Horizon).
const MIN_TICKING: usize = 256;
/// Les parts de la boucle, quand elle se partage : autant que de fils au plus, toujours autant quel que soit le nombre
/// de fils de la machine (le resultat ne doit pas en dependre).
const PARTS: usize = 8;
/// L'elan d'une bete qui franchit un bloc (m/s) : un metre et vingt centimetres.
pub(crate) const BOND: f64 = 4.9;

pub(crate) fn steer(world: &World, m: &mut Mob, goal: Vec3, speed: f64, difficulty: u8, rng: &mut Rng, budget: &mut u32) -> Vec3 {
    let (hw, h) = m.dims();
    // Le villageois cherche son chemin a 48 blocs (Villager : setRequiredPathLength), son poste et son lit y sont.
    let range = if m.kind == mk::VILLAGER { m.follow_range().max(48.0) } else { m.follow_range() };
    m.path_cd -= 1;
    if ((m.path_cd <= 0 && (m.path.is_empty() || goal.distance(m.path_goal) > 1.0)) || m.stuck > 2.0) && *budget > 0 {
        *budget -= 1;
        let d = m.pos.distance(goal);
        m.path_cd = 4 + rng.range(0, 7) + if d > 32.0 { 10 } else if d > 16.0 { 5 } else { 0 };
        // La chute acceptee : 3 blocs, plus ce que la creature peut sacrifier de vie face a sa cible.
        let max = m.max_hp();
        let spare = (m.hp - max * 0.33 - (3.0 - difficulty as f64) * 4.0).max(0.0) as i32;
        let q = shared::path::Query { hw, h, max_nodes: (range * 16.0) as usize, max_fall: 3 + spare, max_len: range, reach: 1, doors: m.horde.doors, powder: shared::path::powder_malus(m.kind), opens: tobira::opener(m.kind) };
        m.path = shared::path::find(world, &q, m.pos, goal).unwrap_or_default();
        m.path_goal = goal;
        m.stuck = 0.0;
    }
    // Les etapes atteintes tombent (a une demi-largeur pres, comme `maxDistanceToWaypoint`) ; en selle, le cavalier
    // est assis plus haut que les pieds de sa monture (sur le rakuda, 1,4 bloc) : c'est elle qui marche.
    let close = if 2.0 * hw > 0.75 { hw } else { 0.75 - hw };
    let lift = if m.seat.is_some() { 2.5 } else { 1.0 };
    while let Some(p) = m.path.first() {
        if Vec3::new(p.x - m.pos.x, 0.0, p.z - m.pos.z).length() < close && (p.y - m.pos.y).abs() < lift {
            m.path.remove(0);
        } else {
            break;
        }
    }
    let next = m.path.first().copied().unwrap_or(goal);
    m.leap = next.y > m.pos.y + 0.6;
    Vec3::new(next.x - m.pos.x, 0.0, next.z - m.pos.z).normalize_or_zero() * speed
}

/// Les degats que prend vraiment une creature : le senzankō roule n'en prend que la moitie moins un ; l'armure de
/// l'okami les retient tous (voir `compagnons::yoroi_soak` ; le bruit de sa fente se joue au tick suivant).
pub(crate) fn taken(m: &mut Mob, d: f64) -> f64 {
    // Sur l'epaule de son maitre, le mejiro est hors d'atteinte.
    if m.mejiro.perch.is_some() {
        return 0.0;
    }
    // Lie a son coeur, le kodama ne craint rien.
    if kodama::invulnerable(m) {
        return 0.0;
    }
    // Un bloc dans le ventre, l'io-mochi ne craint que le feu.
    if iomochi::armored(m) {
        return 0.0;
    }
    // Orochi qui s'eveille ne craint rien ; blesse, il s'en souvient (voir `orochi`).
    if orochi::waking(m) {
        return 0.0;
    }
    if m.kind == mk::OROCHI && d > 0.0 {
        m.orochi.struck = true;
    }
    // Kuraoni qui sort de terre ou y rentre ne craint rien ; blesse, il enrage (voir `kuraoni`).
    if kuraoni::invulnerable(m) {
        return 0.0;
    }
    if m.kind == mk::KURAONI && d > 0.0 {
        m.kuraoni.struck = true;
    }
    m.shaken |= d > 0.0;
    // Le Ryujin ne prend que le quart hors de la tete (voir `ryujin::share`).
    let d = ryujin::share(m, d);
    // La resistance retient 20 % par niveau.
    let d = d * m.fx.resistance_keep();
    let d = senzanko::shell(m, d);
    let (d, event) = compagnons::yoroi_soak(m, d);
    if event.is_some() {
        m.yoroi_event = event;
    }
    d
}

/// Les garnitures maki-e de ce qu'elle porte, annoncees quand elles changent.
fn trims_change(m: &mut Mob, acts: &mut Vec<Act>) {
    let trims = [m.head, m.wear[0], m.wear[1], m.wear[2]].map(shared::makie::code);
    if trims != m.shown_trims {
        m.shown_trims = trims;
        acts.push(Act::Send(ServerMsg::Trims { id: m.id, mob: true, trims }));
    }
}

/// Les couleurs du cuir teint d'une creature, quand elles changent : son armure, et dans la case du torse son armure
/// d'okami ou son bajo (`bajo`).
fn tints_change(m: &mut Mob, bajo: Option<Stack>, acts: &mut Vec<Act>) {
    let mut tints = [m.head, m.wear[0], m.wear[1], m.wear[2]].map(shared::somekawa::code);
    if tints[1] == 0 {
        tints[1] = shared::somekawa::code(m.pet.yoroi.or(bajo));
    }
    if tints != m.shown_tints {
        m.shown_tints = tints;
        acts.push(Act::Send(ServerMsg::Tints { id: m.id, mob: true, tints }));
    }
}

fn loot(kind: shared::mobs::Espece, rng: &mut Rng) -> Vec<Stack> {
    let some = |id: shared::items::Id, lo: i32, hi: i32, rng: &mut Rng| {
        let n = rng.range(lo, hi + 1);
        (n > 0).then(|| Stack::new(id, n as u8))
    };
    let list = match kind {
        mk::COW | mk::KOKE_SHIKA => vec![some(items::RAW_MEAT, 1, 3, rng), some(items::LEATHER, 0, 2, rng)],
        mk::PIG => vec![some(items::RAW_MEAT, 1, 3, rng)],
        // Le yōgan-gani : 2 a 5 ficelles.
        mk::YOGAN_GANI => vec![some(items::STRING, 2, 5, rng)],
        mk::UMA | mk::ROBA | mk::RABA | mk::KAMOSHIKA => vec![some(items::LEATHER, 0, 2, rng)],
        // Le hone-uma laisse 0 a 2 os, le kusare-uma 2 a 3 chairs putrides.
        mk::HONE_UMA => vec![some(items::BONE, 0, 2, rng)],
        mk::KUSARE_UMA | mk::MIIRA_RAKUDA => vec![some(items::ROTTEN, 2, 3, rng)],
        // Le tanuki : sa fourrure (une, a sa couleur : voir la mort des creatures), sa viande, et parfois sa patte.
        mk::SHEEP => vec![Some(Stack::new(WOOL as shared::items::Id, 1)), some(items::RAW_MUTTON, 1, 2, rng)],
        mk::CHICKEN => vec![some(items::RAW_BIRD, 1, 1, rng), some(items::FEATHER, 0, 2, rng)],
        mk::MEJIRO => vec![some(items::FEATHER, 1, 2, rng)],
        mk::ZOMBIE | mk::SUNA_ONI | mk::FUNAYUREI | mk::TSUKIMONO => vec![some(items::ROTTEN, 0, 2, rng)],
        k if mk::bone_kind(k) => vec![some(items::BONE, 0, 2, rng), some(items::ARROW, 0, 2, rng)],
        k if mk::spider_kind(k) => vec![some(items::STRING, 0, 2, rng)],
        mk::BOMBYX => vec![some(items::SPORE, 0, 2, rng)],
        mk::SHADE => vec![some(items::PEARL, 0, 1, rng)],
        mk::KARAKURI => vec![some(items::COPPER_INGOT, 1, 3, rng)],
        // L'ika laisse son encre sumi, la hotaru-ika son encre qui luit.
        mk::IKA => vec![some(items::INK_SAC, 1, 3, rng)],
        mk::HOTARU_IKA => vec![some(items::GLOW_INK, 1, 3, rng)],
        _ => vec![],
    };
    list.into_iter().flatten().collect()
}

impl Server {
    /// Un trait (fleche, yari, kunai) qui croise une boule de feu d'okubi ou une rafale de kamaitachi la renvoie dans
    /// sa propre direction, a un bloc par tick, et la fait sienne ; il brise la balle d'une sazae-oni. Dans les deux
    /// cas il s'y perd (AbstractHurtingProjectile.hurtServer, ShulkerBullet.hurtServer, AbstractArrow.onHitEntity).
    fn shots_meet(&mut self) {
        let shots: Vec<(u32, Vec3, Vec3, Option<u32>)> = self.projs.iter().filter(|p| (matches!(p.kind, 0 | 2 | 3) || items::jet(p.kind)) && p.planted.is_none()).map(|p| (p.id, p.pos, p.vel, p.owner)).collect();
        if shots.is_empty() {
            return;
        }
        // La plus courte distance entre la cible et le trajet du trait pendant ce tick.
        let near = |at: Vec3, pos: Vec3, vel: Vec3| {
            let from = pos - vel * DT;
            let d = pos - from;
            let t = if d.length_squared() > 0.0 { ((at - from).dot(d) / d.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
            (from + d * t).distance(at)
        };
        let (mut spent, mut popped, mut sent) = (Vec::new(), Vec::new(), Vec::new());
        for p in self.projs.iter_mut().filter(|p| matches!(p.kind, okubi::FIREBALL | kamaitachi::GUST | sazae::BULLET)) {
            let reach = if p.kind == sazae::BULLET { 0.45 } else { 0.75 };
            let Some(&(id, _, vel, owner)) = shots.iter().find(|s| !spent.contains(&s.0) && near(p.pos, s.1, s.2) < reach) else { continue };
            spent.push(id);
            if p.kind == sazae::BULLET {
                popped.push((p.id, p.pos));
                continue;
            }
            p.vel = vel.normalize_or_zero() * 20.0;
            p.owner = owner;
            p.by = None;
            p.age = 0.0;
            sent.push(ServerMsg::ProjSpawn { id: p.id, pos: p.pos.to_array(), vel: p.vel.to_array(), kind: p.kind });
        }
        if spent.is_empty() {
            return;
        }
        self.projs.retain(|p| !spent.contains(&p.id) && !popped.iter().any(|q: &(u32, Vec3)| q.0 == p.id));
        for m in sent {
            self.broadcast(m, None);
        }
        for id in spent {
            self.broadcast(ServerMsg::ProjRemove { id }, None);
        }
        for (id, at) in popped {
            self.broadcast(ServerMsg::ProjRemove { id }, None);
            self.sound(cell(at), shared::proto::sound::SAZAE, 4);
        }
    }

    /// Les fleches et les lances plantees se ramassent en passant tout pres, sept ticks apres s'etre plantees
    /// (AbstractArrow.playerTouch, shakeTime) : celle d'un tir ordinaire rend son objet ; celle d'une creature ou d'un
    /// arc a l'Infinite ne rend rien, et seul un joueur en mode creatif l'enleve.
    fn pick_planted(&mut self) {
        let dim = self.dim;
        let mut taken: Vec<u32> = Vec::new();
        for p in self.projs.iter_mut() {
            let Some((t, _)) = p.planted else { continue };
            if t < 0.35 {
                continue;
            }
            for c in self.clients.values_mut() {
                if !c.ready || c.dead || c.dim != dim || !shared::rules::touches(c.mode) {
                    continue;
                }
                let d = p.pos - Vec3::from(c.pos);
                if d.x.abs() >= 1.55 || d.z.abs() >= 1.55 || d.y <= -0.75 || d.y >= 2.55 {
                    continue;
                }
                match p.stack {
                    Some(st) => {
                        if c.add_item(st).is_some() {
                            continue;
                        }
                        c.inv_dirty = true;
                        c.kiroku.item(st.id, shared::kiroku::PICKED_UP, st.n as u32);
                    }
                    None if p.owner.is_some() && c.mode == shared::rules::CREATIVE => {}
                    None => continue,
                }
                p.stack = None;
                taken.push(p.id);
                break;
            }
        }
        if taken.is_empty() {
            return;
        }
        self.projs.retain(|p| !taken.contains(&p.id));
        for id in taken {
            self.broadcast(ServerMsg::ProjRemove { id }, None);
        }
    }

    /// La vie d'une creature, pour les extensions des joueurs ; rien pour les vehicules et les entites techniques.
    fn health_msg(m: &Mob) -> Option<ServerMsg> {
        let quiet = mk::vehicle(m.kind) || shared::kakeru::is(m.kind) || shared::kazari::is(m.kind);
        (!quiet).then(|| ServerMsg::MobHealth { id: m.id, hp: Self::tenth(m.hp), max: Self::tenth(m.max_hp()) })
    }

    /// Au dixieme de point : une vie qui remonte peu a peu ne se redit pas a chaque tick.
    fn tenth(v: f64) -> f32 {
        ((v * 10.0).round() / 10.0) as f32
    }

    /// Dit aux joueurs proches la vie des creatures qui a change depuis la derniere fois.
    fn sync_mob_health(&mut self) {
        let mut out = Vec::new();
        for m in self.mobs.iter_mut() {
            let Some(msg) = Self::health_msg(m) else { continue };
            let ServerMsg::MobHealth { hp, max, .. } = msg else { continue };
            // NaN ne vaut rien, pas meme lui-meme : une creature neuve est toujours dite.
            if m.told_hp != [hp, max] {
                m.told_hp = [hp, max];
                out.push((msg, m.pos.to_array()));
            }
        }
        for (msg, pos) in out {
            self.broadcast_near(msg, pos);
        }
    }

    fn mob_msg(m: &Mob) -> ServerMsg {
        ServerMsg::MobSpawn { id: m.id, kind: m.kind, skin: m.skin, pos: m.pos.to_array(), yaw: m.yaw, baby: m.age < 0.0 }
    }

    /// Ce qu'un nouveau venu doit savoir des creatures : leur naissance, et l'etat visible des vehicules (le
    /// kikansha allume, la meche du daihachi a poudre).
    pub(crate) fn mob_msgs(&self) -> Vec<ServerMsg> {
        self.mobs.iter().flat_map(|m| self.mob_msgs_de(m)).collect()
    }

    /// De meme, pour une seule creature.
    pub(crate) fn mob_msgs_de(&self, m: &Mob) -> impl Iterator<Item = ServerMsg> + use<> {
        let state = m.ride.convoi.as_ref().map(|c| c.etat())
            .or_else(|| faune::shown_state(m))
            .or_else(|| crate::wagons::shown_state(m))
            .or_else(|| compagnons::shown_state(m))
            .or_else(|| montures::shown_state(m, &self.world))
            .or_else(|| karakuri::shown_state(m))
            .or_else(|| kodama::shown_state(m))
            .or_else(|| kamaitachi::shown_state(m))
            .or_else(|| shachihoko::shown_state(m))
            .or_else(|| iomochi::shown_state(m))
            .or_else(|| crate::village::shown_state(m))
            .or_else(|| nio::shown_state(m).filter(|s| *s > 0))
            .or_else(|| yukidaruma::shown_state(m).filter(|s| *s > 0))
            .or_else(|| gyoshonin::shown_state(m).filter(|s| *s > 0))
            .or_else(|| nobushi::shown_state(m).filter(|s| *s > 0))
            .or_else(|| mer::shown_state(m))
            .or_else(|| yagi::shown_state(m))
            .or_else(|| umigame::shown_state(m))
            .or_else(|| panda::shown_state(m, self.panda_scared(m)))
            .or_else(|| higuma::shown_state(m))
            .or_else(|| gama::shown_state(m))
            .or_else(|| climat::shown_state(m))
            .or_else(|| ittan::shown_state(m))
            .or_else(|| kumo::shown_state(m))
            .or_else(|| komori::shown_state(m))
            .or_else(|| koke::shown_state(m))
            .or_else(|| baku::shown_state(m))
            .or_else(|| senzanko::shown_state(m))
            .or_else(|| kitsune::shown_state(m))
            .or_else(|| mejiro::shown_state(m))
            .or_else(|| osanshouo::shown_state(m))
            .or_else(|| (m.kind == mk::TSUKIMONO && m.tsuki.cure > 0).then_some(1))
            .or_else(|| chochin::shown_state(m))
            .or_else(|| sazae::shown_state(m))
            .or_else(|| orochi::shown_state(m))
            .or_else(|| kuraoni::shown_state(m))
            .or_else(|| (m.kind == mk::KITSUNE_TSUKI && m.nob.shown > 0).then_some(m.nob.shown))
            .or_else(|| m.fleece_state())
            .or_else(|| nuppe::shown_state(m))
            .or_else(|| m.shown_charge.then_some(1))
            .or_else(|| (mk::piglin_kind(m.kind) && m.hito.party > 0 && m.hito.dance).then_some(1))
            .filter(|s| *s > 0)
            .map(|state| ServerMsg::MobState { id: m.id, state, metier: m.folk.metier_de_pays() });
        let gear = (m.shown_gear != (0, 0, [0; 3])).then(|| ServerMsg::MobGear { id: m.id, hand: m.shown_gear.0, head: m.shown_gear.1, wear: m.shown_gear.2 });
        let gear = gear.into_iter().chain((m.shown_trims != [0; 4]).then(|| ServerMsg::Trims { id: m.id, mob: true, trims: m.shown_trims })).chain((m.shown_tints != [0; 4]).then(|| ServerMsg::Tints { id: m.id, mob: true, tints: m.shown_tints }));
        let leash = m.leash.shown.map(|t| ServerMsg::Leash { id: m.id, to: Some(t) });
        let beam = shachihoko::shown_beam(m);
        let name = m.name.clone().map(|n| ServerMsg::MobName { id: m.id, name: Some(n) });
        let kazari = Self::kazari_msg(m);
        let stand = yoroikake::stand_msg(m);
        let health = Self::health_msg(m);
        std::iter::once(Self::mob_msg(m)).chain(state).chain(gear).chain(leash).chain(beam).chain(name).chain(kazari).chain(stand).chain(health)
    }

    /// Fait naitre une creature du jeu. Une part d'entre elles prend la forme d'une creature de mod
    /// batie sur ce genre, selon la rarete que le mod a fixee.
    pub(crate) fn spawn_mob(&mut self, kind: shared::mobs::Espece, pos: Vec3, age: f64, hp: f64) {
        // Une creature de pays : son genre, sous sa forme a elle.
        if let Some(b) = shared::betes::fiche(kind) {
            let id = self.next_drop;
            self.spawn_skin(b.base, kind, pos, age, hp);
            // L'habitant d'un pays sait d'ou il vient : ses metiers et ses offres en dependent.
            if b.base == mk::VILLAGER {
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                    m.folk.set_corps(kind);
                }
            }
            return;
        }
        let content = shared::mods::content();
        for d in content.mobs.iter().filter(|d| d.base == kind && d.rarity > 0.0) {
            if self.rng.d() < d.rarity as f64 {
                return self.spawn_skin(kind, d.id, pos, age, d.hp as f64);
            }
        }
        self.spawn_skin(kind, 0, pos, age, hp);
    }

    /// Fait naitre la creature de mod de ce nom complet.
    pub(crate) fn spawn_mod_mob(&mut self, key: &str, pos: Vec3) -> bool {
        let content = shared::mods::content();
        let Some(d) = content.mobs.iter().find(|d| d.key == key) else { return false };
        self.spawn_skin(d.base, d.id, pos, 0.0, d.hp as f64);
        true
    }

    pub(crate) fn spawn_skin(&mut self, kind: shared::mobs::Espece, skin: u32, pos: Vec3, age: f64, hp: f64) {
        // Rien d'invente ne nait sur la Terre, par aucun chemin ; rien d'autre ne nait dans l'Astral.
        if !shared::fictif::permis(self.dim, if shared::betes::fiche(skin).is_some() { skin } else { kind }) {
            return;
        }
        // Paisible : aucune creature hostile ne nait (le Ryujin, lui, garde son ciel).
        if self.rules.difficulty == shared::rules::PEACEFUL && mk::hostile(kind) && kind != mk::WYRM {
            return;
        }
        let id = self.next_drop;
        self.next_drop += 1;
        let mut variant = self.pet_variant(kind, pos);
        // Le sake nait petit, moyen ou grand.
        if kind == mk::SAKE {
            variant = mer::salmon_size(&mut self.rng);
        }
        // Le nettaigyo nait d'une robe commune ou tiree au hasard (son banc la lui donne ensuite).
        let fish_robe = if kind == mk::NETTAIGYO { shared::nettaigyo::spawn_robe(|n| self.rng.range(0, n as i32) as u32) } else { 0 };
        // G9 : le cerf, le sanglier et la grue naissent du climat de leur pays (voir `climat`).
        if climat::farm(kind) {
            variant = self.farm_climate(pos);
        }
        // Le mouton : blanc quatre fois sur cinq, sinon gris, brun ou noir.
        if skin == shared::usa::betes::MOUTON {
            variant = [shared::dyes::WHITE; 16].get(self.rng.range(0, 20) as usize).copied().unwrap_or([shared::dyes::GRAY, shared::dyes::BROWN, shared::dyes::BLACK][self.rng.range(0, 3) as usize]);
        }
        // L'usagi nait de la robe de son pays (son groupe la lui donne ensuite).
        if kind == mk::USAGI {
            variant = usagi::birth_robe(self, pos);
        }
        // Le yagi nait avec ses deux cornes, et parfois criard ; il ne charge ni ne saute tout de suite.
        if kind == mk::YAGI {
            variant = yagi::birth_state(&mut self.rng);
        }
        // Le panda nait de deux genes tires au sort.
        if kind == mk::PANDA {
            variant = panda::birth_genes(&mut self.rng);
        }
        // Le gama prend la robe du climat ou il nait.
        if kind == mk::GAMA {
            let c = cell(pos);
            variant = gama::climate(self.world.graine(), c[0], c[2]);
        }
        // Un kitsune adulte sur cinq nait avec quelque chose en gueule.
        let fox_item = if kind == mk::KITSUNE && age >= 0.0 { kitsune::birth_item(&mut self.rng) } else { None };
        // Le faible n'a que 10 PV.
        let hp = if kind == mk::PANDA && shared::panda::shown(shared::panda::main(variant), shared::panda::hidden(variant)) == shared::panda::WEAK { hp.min(10.0) } else { hp };
        let goat = if kind == mk::YAGI { yagi::Yagi::new(self.rng.range(600, 6001), self.rng.range(600, 1201)) } else { yagi::Yagi::default() };
        let (steed, robe) = self.steed_birth(kind);
        let hp = if mk::equine(kind) { steed.stats[0] } else { hp };
        if mk::equine(kind) {
            variant = robe;
        }
        let m = Mob {
            id,
            kind,
            skin,
            pos,
            vel: Vec3::ZERO,
            yaw: self.rng.d() * 6.28,
            hp,
            told_hp: [f32::NAN; 2],
            on_ground: false,
            stride: 0.0,
            shaken: false,
            wander: Vec3::ZERO,
            timer: 0.0,
            atk_cd: 1.0,
            hurt_cd: 0.0,
            slayer: None,
            panic: 0.0,
            flee_from: Vec3::ZERO,
            love: 0.0,
            breed_cd: 0.0,
            mate: 0.0,
            quiet: 0,
            age,
            age_lock: false,
            lock_cd: 0.0,
            // Comme la poule : un oeuf toutes les 6000 a 12 000 ticks.
            egg: 0.2 + self.rng.d(),
            shorn: 0.0,
            bee: Default::default(),
            home: pos,
            fuse: 0.0,
            burn_t: 0.0,
            fire: 0,
            fire_shown: false,
            fx: Default::default(),
            attrs: Default::default(),
            icon: Default::default(),
            tp_cd: 3.0,
            sent: pos,
            sent_yaw: 0.0,
            dead: false,
            phase: 0,
            // Le wanyudo s'embrase des qu'il voit sa cible ; le Ryujin tourne d'abord six secondes.
            phase_t: if kind == mk::BRAISIER { 0.0 } else { 6.0 },
            target: None,
            unseen: 0,
            path: Vec::new(),
            path_goal: Vec3::ZERO,
            path_cd: 0,
            stuck: 0.0,
            leap: false,
            ride: Default::default(),
            seat: None,
            pet: compagnons::Pet { variant, ..Default::default() },
            afraid: false,
            steed,
            hand: fox_item,
            head: None,
            wear: [None; 3],
            trial_gear: false,
            loot: oni::Loot::default(),
            horde: oni::Horde::default(),
            jockey: false,
            funa: funayurei::Funa::default(),
            size: 0,
            hop: 0,
            yama: yamauba::Yama::default(),
            mushi: mushi::Mushi::default(),
            makura: makura::Makura::default(),
            tsuki: tsukimono::Tsuki::default(),
            hunt: None,
            doors: Vec::new(),
            chochin: chochin::Chochin::default(),
            yurei: yurei::Yurei::default(),
            kodama: kodama::Kodama::default(),
            chill: konayuki::Chill::default(),
            kama: kamaitachi::Kama::default(),
            shachi: shachihoko::Shachi::default(),
            io: iomochi::Io::default(),
            nio: nio::Nio::default(),
            daruma: yukidaruma::Daruma::default(),
            peddle: gyoshonin::Peddler::default(),
            nob: nobushi::Nobushi::default(),
            am: amerique::Amerique::default(),
            nuit: suisse_nuits::Nuit::default(),
            ill: onmyoji::Ill::default(),
            ushi: ushioni::Ushi::default(),
            gaki: gaki::Gaki::default(),
            okubi: okubi::Okubi::default(),
            wanyudo: wanyudo::Wanyudo::default(),
            ino: inoshishi::Inoshishi::default(),
            hito: inoshishibito::Hito::default(),
            gani: yogangani::Gani::default(),
            tama: tamamushi::Tama::default(),
            sazae: sazae::Sazae::default(),
            orochi: orochi::Orochi::default(),
            kuraoni: kuraoni::Kuraoni::default(),
            ryu: ryujin::Ryu::default(),
            raid: None,
            shown_gear: (0, 0, [0; 3]),
            shown_trims: [0; 4],
            shown_tints: [0; 4],
            spear: None,
            stabbed: Vec::new(),
            shown_charge: false,
            leash: Default::default(),
            karakuri: karakuri::Karakuri::new(&mut self.rng),
            swim: mer::Swim::with_robe(fish_robe),
            usagi: usagi::Usagi::default(),
            yagi: goat,
            umigame: umigame::Umigame::at_home(pos),
            panda: panda::Panda::default(),
            higuma: higuma::Higuma::default(),
            gama: gama::Gama::default(),
            komori: komori::Komori::default(),
            koke: koke::Koke::default(),
            baku: baku::Baku::default(),
            senzanko: senzanko::Senzanko::default(),
            kitsune: kitsune::Kitsune::default(),
            mejiro: mejiro::Mejiro::default(),
            yamaneko: yamaneko::Yamaneko::default(),
            iruka: iruka::Iruka::default(),
            osanshouo: osanshouo::Osanshouo::default(),
            omugai: omugai::Omugai::default(),
            kesaran: kesaran::Kesaran::default(),
            ittan: ittan::Ittan::default(),
            grudge: None,
            anger_all: 0,
            tags: Vec::new(),
            team: None,
            folk: crate::village::Folk::default(),
            love_by: None,
            ferme: None,
            vie: Default::default(),
            yoroi_event: None,
            beheaded: false,
            record: 0,
            meirei: None,
            kazari: None,
            stand: None,
            name: None,
        };
        let mut m = m;
        if kind == mk::NOBUSHI {
            nobushi::arm(&mut m, &mut self.rng);
            m.nob.captain &= skin == 0;
        }
        if kind == mk::SANZOKU {
            sanzoku::arm(&mut m);
        }
        // Le reitre de fer nait cuirasse, hallebarde au poing (voir `suisse_nuits`).
        suisse_nuits::equiper(&mut m);
        // G105 : une entite accrochee nait dans sa case, tournee vers le sud (voir `kakeru`).
        Self::hang_defaults(&mut m);
        self.broadcast(Self::mob_msg(&m), None);
        self.mobs.push(m);
        // Un vehicule a coffre nait vide.
        let n = mk::cargo_slots(kind);
        if n > 0 {
            self.world.cargo.insert(id, vec![None; n]);
        }
    }

    pub(crate) fn restore_mob(&mut self, mut s: MobSave) {
        if !s.pos.iter().all(|v| v.is_finite()) {
            return;
        }
        // Une creature d'un pays ou d'un mod : celle du jeu dont elle a le comportement, sous sa forme a elle.
        let skin = if s.kind >= shared::registre::PAYS { s.kind } else { 0 };
        if skin != 0 {
            let Some(base) = shared::mods::with_mob(skin, |d| d.base) else { return };
            s.kind = base;
        }
        let id = self.next_drop;
        // Telle qu'elle etait : sans tirer a nouveau l'habit d'un mod.
        self.spawn_skin(s.kind, skin, Vec3::from(s.pos), s.age, s.hp);
        self.world.restored.push(id);
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) else { return };
        // Un monstre : son equipement, ce qu'il a ramasse, s'il doit rester.
        if mk::hostile(s.kind) && s.gear.len() == 5 {
            for (k, g) in s.gear.iter().enumerate() {
                m.set_gear(k, *g);
            }
            m.loot.picked = (s.temper & 31) as u8;
            m.loot.can_pick = s.temper & (1 << 8) != 0;
            m.pet.kept |= s.temper & (1 << 9) != 0;
            m.yaw = if s.yaw.is_finite() { s.yaw } else { m.yaw };
        }
        // La laisse se renoue au premier tick (voir `laisse::relink`).
        m.leash.saved = s.leash.clone();
        // Son nom, s'il en porte un : il reste.
        if let Some(n) = s.name.clone().filter(|n| !n.is_empty()) {
            m.name = Some(n);
            m.pet.kept = true;
        }
        // Le metier d'un villageois, que garde le tsukimono.
        if let Some(f) = s.folk.clone() {
            m.folk = f;
            // Le gyoshonin et ses kamoshika : leur delai, leur but, l'invisibilite.
            gyoshonin::restore(m);
        }
        // Un petit garde petit par la tanpopo doree.
        if s.age < -mk::BABY_TIME - 0.5 && mk::age_lockable(s.kind) {
            m.age_lock = true;
            m.age = -mk::BABY_TIME;
        }
        if skin == shared::usa::betes::BISON {
            m.pet.kept |= s.fuel == 1;
        }
        // La couleur d'un tanuki.
        if s.kind == mk::SHEEP {
            m.pet.variant = s.variant & 15;
        }
        // Un poisson : la taille du sake, et s'il vient d'un seau.
        if mk::is_fish(s.kind) {
            m.pet.variant = s.variant.min(2);
            m.pet.kept = s.fuel == 1;
            if s.kind == mk::NETTAIGYO && s.stats[0].is_finite() {
                m.swim.robe = (s.stats[0].max(0.0) as u16) & 0x0FFF;
            }
        }
        // La plage natale d'une umigame, et si elle porte ses oeufs.
        if s.kind == mk::UMIGAME {
            if s.stats.iter().all(|v| v.is_finite()) && s.stats != [0.0; 3] {
                m.umigame.home = Vec3::from(s.stats);
            }
            m.umigame.egg = s.fuel == 1;
        }
        // La confiance d'un yamaneko.
        if s.kind == mk::YAMANEKO {
            m.yamaneko.trusting = s.fuel == 1;
        }
        // Le metier d'un tsukimono, et son exorcisme.
        if s.kind == mk::TSUKIMONO {
            m.pet.variant = s.variant.min(4);
            // Avant que tous les monstres soient gardes, seul le tsukimono qui devait rester l'etait.
            m.pet.kept = s.gear.len() != 5 || s.temper & (1 << 9) != 0;
            m.tsuki.cure = s.fuel.max(0);
        }
        // La couleur d'un koke-shika ; la robe d'un osanshouo ; celle que le climat donne au cerf, au sanglier, a la grue.
        if s.kind == mk::KOKE_SHIKA {
            m.pet.variant = s.variant.min(1);
        }
        if s.kind == mk::OSANSHOUO {
            m.pet.variant = s.variant.min(mk::osanshouo::BLUE);
        }
        if climat::farm(mk::base(s.kind)) {
            m.pet.variant = s.variant.min(climat::COLD);
        }
        // La robe d'un gama, et s'il porte son frai.
        if s.kind == mk::GAMA {
            m.pet.variant = s.variant.min(2);
            m.gama.pregnant = s.fuel == 1;
        }
        if s.kind == mk::KOKE_SHIKA {
            m.koke.stew = shared::ayashi::effect(s.fuel.max(0) as u64).map_or(0, |_| s.fuel as u64);
        }
        // Ce que porte le yoroi-kake : sa tete, son torse, ses jambes, ses pieds ; G23 : ce qu'il tient, et son allure.
        if s.kind == mk::YOROI_KAKE {
            m.head = s.gear.first().copied().flatten();
            for k in 0..3 {
                m.wear[k] = s.gear.get(k + 1).copied().flatten();
            }
            m.hand = s.gear.get(4).copied().flatten();
            let look = s.owner.as_deref().map(shared::yoroikake::Look::decode).unwrap_or_default();
            m.stand = Some(Box::new(yoroikake::Stand { look, off: s.gear.get(5).copied().flatten(), shown: None }));
        }
        // Les genes d'un panda, et ce qu'il tient en gueule.
        if s.kind == mk::PANDA {
            m.pet.variant = s.variant & 63;
            m.hand = s.gear.first().copied().flatten();
        }
        // G17 : la commande du meirei-guruma.
        if s.kind == mk::GURUMA {
            m.meirei = Some(Box::new(shared::meirei::Data::decode(s.owner.as_deref().unwrap_or(""))));
        }
        // G17 : ce que montre une entite technique.
        // G19 : ce que fait naitre la stele du noroi-guruma.
        if s.kind == mk::NOROI_GURUMA {
            m.pet.variant = s.variant;
        }
        if shared::kazari::carries(s.kind) {
            m.kazari = s.owner.as_deref().map(|o| Box::new(shared::kazari::Data::decode(o)));
        }
        // G105 : l'objet expose dans une tokonoma.
        if shared::kakeru::frame(s.kind) {
            m.hand = s.gear.first().copied().flatten();
        }
        // La robe d'un kitsune, ce qu'il tient en gueule, et ceux en qui il a confiance.
        if s.kind == mk::KITSUNE {
            m.pet.variant = s.variant.min(1);
            m.hand = s.gear.first().copied().flatten();
            m.kitsune.trusted = s.owner.as_deref().map(|o| o.split('\n').filter(|k| !k.is_empty()).take(2).map(str::to_string).collect()).unwrap_or_default();
        }
        // Les cornes et le cri d'un yagi.
        if s.kind == mk::YAGI {
            m.pet.variant = s.variant & 7;
        }
        // La robe d'un usagi, et son envie de daikon.
        if s.kind == mk::USAGI {
            m.pet.variant = if s.variant == mk::USAGI_KILLER { mk::USAGI_KILLER } else { s.variant.min(5) };
            m.usagi.carrot = s.fuel.max(0);
        }
        // Le bois d'une barque.
        if mk::is_boat(s.kind) {
            // Les barques d'avant l'ont dans leur robe.
            m.steed.temper = mk::flotte(if s.temper > 0 { s.temper as u32 } else { s.variant as u32 }) as i32;
        }
        // L'omugai : son maitre, sa selle et son armure.
        if mk::omugai_kind(s.kind) {
            m.pet.owner = s.owner.clone().filter(|k| !k.is_empty());
            m.pet.kept = true;
            let mut gear = s.cargo.clone();
            gear.resize(2, None);
            if gear.iter().any(|g| g.is_some()) {
                self.world.cargo.insert(id, gear);
            }
        }
        // Le kesaran : ce qu'il tient, son sac, et celui qu'il aime.
        if s.kind == mk::KESARAN {
            m.hand = s.gear.first().copied().flatten();
            m.kesaran.bag = s.gear.get(1).copied().flatten();
            m.kesaran.liked = s.owner.clone().filter(|k| !k.is_empty());
        }
        // L'armure d'un okami.
        if s.kind == mk::OKAMI {
            m.pet.yoroi = s.gear.first().copied().flatten().filter(|st| st.id == items::OKAMI_YOROI);
        }
        // Le furoshiki d'un ittan-momen.
        if s.kind == mk::ITTAN_MOMEN {
            m.ittan.harness = s.gear.first().copied().flatten().filter(|st| shared::momen::is_harness(st.id));
        }
        // Le Nio, oeuvre d'un joueur ou gardien du village.
        if s.kind == mk::NIO {
            m.pet.variant = s.variant.min(1);
            m.nio.made = m.pet.variant == 1;
        }
        // Le yuki-daruma sans sa kabocha.
        if s.kind == mk::YUKI_DARUMA {
            m.pet.variant = s.variant.min(1);
            m.daruma.bare = m.pet.variant == 1;
        }
        if s.kind == mk::KARAKURI {
            let k = &mut m.karakuri;
            k.age = s.variant.min(3);
            let w = s.stats[0];
            k.weather = if !w.is_finite() || w < karakuri::WAXED as f64 || (w == 0.0 && k.age < 3) { karakuri::UNSET } else { w as i64 };
            k.flower = s.stats[1] == 1.0;
            m.hand = s.gear.first().copied().flatten();
        }
        if s.yaw.is_finite() && mk::vehicle(s.kind) {
            m.yaw = s.yaw;
            m.ride.fuel = s.fuel.max(0);
            m.ride.push = Vec3::new(s.push[0], 0.0, s.push[1]);
            m.ride.fuse = s.fuse;
            m.ride.off = s.off;
        }
        if mk::tamable(s.kind) {
            m.pet.owner = s.owner.clone().filter(|k| !k.is_empty());
            m.pet.sitting = s.sitting && m.pet.owner.is_some();
            m.pet.collar = s.collar.min(15);
            m.pet.variant = s.variant.min(15);
            m.pet.kept = true;
            m.hp = s.hp.min(m.max_hp());
        }
        // Une monture : son maitre, sa robe, sa confiance, ses qualites ; son harnachement et sa malle.
        if mk::equine(s.kind) || mk::stick_steed(s.kind) {
            if mk::equine(s.kind) {
                m.pet.owner = s.owner.filter(|k| !k.is_empty());
                m.pet.variant = s.variant;
                m.steed.temper = s.temper.clamp(0, mk::max_temper(s.kind));
                if s.stats.iter().all(|v| v.is_finite()) && s.stats[0] > 0.0 {
                    m.steed.stats = s.stats;
                }
                // La force de la kamoshika est gardee dans `fuel`, la posture du rakuda dans `sitting`.
                if s.kind == mk::KAMOSHIKA {
                    m.steed.strength = s.fuel.clamp(1, 5) as u8;
                }
                if mk::camel_kind(s.kind) && s.sitting {
                    m.steed.sit = true;
                    m.steed.pose = mk::SIT_DOWN;
                }
                // Les sacoches de la selle aux deux etriers sont au bout ; le reste, c'est la malle.
                let sacoches = if s.gear.first().copied().flatten().is_some_and(|g| g.id == shared::apport::SELLE_ETRIERS) { montures::SACOCHES } else { 0 };
                m.steed.chest = mk::chested(s.kind) && s.cargo.len() > sacoches;
                m.hp = s.hp.min(m.max_hp());
                // Une monture enregistree reste (le kusare-uma ne s'en va plus).
                m.pet.kept = true;
            }
            let chest = m.steed.chest;
            let slots = montures::gear_slots(s.kind, chest, m.steed.strength);
            let mut gear = s.gear;
            gear.resize(2, None);
            let slots = if slots >= 2 { montures::gear_total(&m, &gear) } else { slots };
            if slots > 2 {
                gear.extend(s.cargo);
            }
            gear.resize(if slots > 2 { slots.max(gear.len()) } else { slots }, None);
            if gear.iter().any(|g| g.is_some()) {
                self.world.cargo.insert(id, gear);
            }
            return;
        }
        let n = mk::cargo_slots(s.kind);
        if n > 0 {
            let mut cargo = s.cargo;
            cargo.resize(n.max(cargo.len()), None);
            self.world.cargo.insert(id, cargo);
        }
    }

    /// Les creatures survivent aux redemarrages, avec leur chunk comme dans Minecraft : animaux, vehicules, et
    /// monstres (leur equipement, ce qu'ils ont ramasse, et s'ils doivent rester) ; ceux qui peuvent partir partent
    /// ensuite selon les regles habituelles (`Mob.checkDespawn`).
    /// Le butin de mort d'une creature (ses tables de butin : MobLootTables), sans ce qu'elle porte ; ce qui tombe a
    /// part s'ajoute a `acts`. Sert a sa mort et a `/butin ... tuer` (G12).
    #[allow(clippy::too_many_arguments)]
    fn death_loot(&mut self, m: &mut Mob, looting: i32, drops: bool, mount: Option<shared::mobs::Espece>, acts: &mut Vec<Act>) -> Vec<Stack> {
        death_loot(&mut self.rng, m, looting, drops, mount, acts)
    }

    /// G12 : `/butin ... tuer` : ce que laisserait cette creature si `killer` la tuait, sans la tuer ni lui prendre
    /// ce qu'elle porte.
    pub(crate) fn kill_loot(&mut self, mob_id: u32, killer: Option<u32>) -> Vec<Stack> {
        let Some(i) = self.mobs.iter().position(|m| m.id == mob_id) else { return Vec::new() };
        let mut m = self.mobs.remove(i);
        let keep = (m.hand, m.kesaran.bag, m.ittan.harness, m.slayer, m.pet.yoroi, m.io.block);
        m.slayer = killer.map(|k| (k, 0));
        let mut acts = Vec::new();
        let mut out = self.death_loot(&mut m, 0, true, None, &mut acts);
        (m.hand, m.kesaran.bag, m.ittan.harness, m.slayer, m.pet.yoroi, m.io.block) = keep;
        self.mobs.insert(i, m);
        out.extend(acts.into_iter().filter_map(|a| if let Act::Drop(_, st) = a { Some(st) } else { None }));
        out
    }

    /// Une creature qui se garde avec le monde (voir `mob_saves`).
    fn kept_on_save(m: &Mob) -> bool {
        // Une bete de la Terre que personne n'a gardee : elle renait de sa region (voir `naissance_terre`).
        if m.am.passage && !m.pet.kept && m.name.is_none() && m.leash.to.is_none() {
            return false;
        }
        let reborn = |k: shared::mobs::Espece| matches!(k, mk::WYRM | mk::REISEKI | mk::KODAMA_MOB | mk::SHIKIGAMI | mk::LOCOMOTIVE | mk::VOITURE | mk::CREMAILLERE | mk::TELESIEGE | mk::CABINE | mk::GRANDE_CABINE) || mk::rame(k).is_some();
        (!mk::spectral(m.kind) || shared::kazari::is(m.kind)) && !reborn(m.kind) && m.raid.is_none() && m.hp > 0.0 && !montures::fleeting(m) && !m.jockey
    }

    /// G12 : les etiquettes et l'equipe des creatures gardees, par leur rang dans `mob_saves`.
    pub(crate) fn mob_marks(&self) -> Vec<(u32, Vec<String>, Option<String>)> {
        self.mobs.iter().filter(|m| Self::kept_on_save(m)).enumerate().filter(|(_, m)| !m.tags.is_empty() || m.team.is_some()).map(|(k, m)| (k as u32, m.tags.clone(), m.team.clone())).collect()
    }

    /// G20 : les attributs et le point de passage des creatures gardees, par leur rang dans `mob_saves`.
    pub(crate) fn mob_traits(&self) -> Vec<(u32, String)> {
        self.mobs
            .iter()
            .filter(|m| Self::kept_on_save(m))
            .enumerate()
            .map(|(k, m)| (k as u32, shared::zokusei::Traits { attrs: m.attrs.clone(), icon: m.icon.clone(), corps: Vec::new(), vie: m.vie.en_nombres(m.breed_cd), petit: m.vie.petit(), ferme: m.ferme.as_deref().map(|f| f.en_nombres()).unwrap_or_default() }.encode()))
            .filter(|(_, t)| !t.is_empty())
            .collect()
    }

    /// Rend leurs etiquettes et leur equipe aux creatures relues.
    pub(crate) fn restore_marks(&mut self) {
        for (rank, tags, team) in std::mem::take(&mut self.world.mob_marks) {
            let Some(id) = self.world.restored.get(rank as usize).copied() else { continue };
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                (m.tags, m.team) = (tags, team);
            }
        }
        let maintenant = self.horloge_jours();
        for (rank, traits) in std::mem::take(&mut self.world.mob_traits) {
            let Some(id) = self.world.restored.get(rank as usize).copied() else { continue };
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                let t = shared::zokusei::Traits::decode(&traits);
                (m.attrs, m.icon) = (t.attrs, t.icon);
                m.ferme = crate::etable::Etat::de_nombres(&t.ferme, maintenant).map(Box::new);
                (m.vie, m.breed_cd) = crate::portees::Vie::de(&t.vie, &t.petit);
            }
        }
    }

    pub(crate) fn mob_saves(&self) -> Vec<MobSave> {
        // Une creature d'un pays ou d'un mod se garde sous son numero a elle ; son mod parti, elle part avec lui.
        // Le kusare-uma sauvage s'en irait comme un monstre ; le hone-uma du piege pas encore declenche, de meme.
        // Ne sont pas gardes non plus : le Ryujin et ses cristaux (son combat les fait renaitre), le kodama ne de son
        // coeur (le coeur le rappelle), le shikigami qui ne vit que quelques secondes, les assaillants d'un raid.
        let kept = |m: &&Mob| Self::kept_on_save(m);
        // Le rang de chacune, pour renouer les laisses d'une creature a l'autre.
        let rank: HashMap<u32, u32> = self.mobs.iter().filter(kept).enumerate().map(|(k, m)| (m.id, k as u32)).collect();
        self.mobs
            .iter()
            .filter(kept)
            .map(|m| self.mob_save(m, &rank))
            .collect()
    }

    /// Une creature, telle qu'on la garde.
    pub(crate) fn mob_save(&self, m: &Mob, rank: &HashMap<u32, u32>) -> MobSave {
        let mut s = MobSave {
            leash: self.leash_save(m, rank),
            folk: matches!(m.kind, mk::VILLAGER | mk::TSUKIMONO).then(|| m.folk.clone()).or_else(|| gyoshonin::keep(m)),
            kind: if m.skin != 0 { m.skin } else { m.kind },
            pos: m.pos.to_array(),
            hp: m.hp,
            age: if m.age_lock { -mk::BABY_TIME - 1.0 } else { m.age },
            yaw: m.yaw,
            cargo: self.world.cargo.get(&m.id).cloned().unwrap_or_default(),
            // Un poisson relache d'un seau ne s'en va plus : `fuel` le dit.
            fuel: if m.skin == shared::usa::betes::BISON {
                m.pet.kept as i32
            } else if m.kind == mk::KAMOSHIKA {
                m.steed.strength as i32
            } else if mk::is_fish(m.kind) {
                m.pet.kept as i32
            } else if m.kind == mk::USAGI {
                m.usagi.carrot
            } else if m.kind == mk::UMIGAME {
                m.umigame.egg as i32
            } else if m.kind == mk::GAMA {
                m.gama.pregnant as i32
            } else if m.kind == mk::KOKE_SHIKA {
                // La fleur qu'il a mangee (la parure de sa soupe).
                m.koke.stew as i32
            } else if m.kind == mk::YAMANEKO {
                m.yamaneko.trusting as i32
            } else if m.kind == mk::TSUKIMONO {
                m.tsuki.cure
            } else {
                m.ride.fuel
            },
            push: [m.ride.push.x, m.ride.push.z],
            fuse: m.ride.fuse,
            off: m.ride.off,
            owner: if m.kind == mk::KITSUNE {
                (!m.kitsune.trusted.is_empty()).then(|| m.kitsune.trusted.join("\n"))
            } else if m.kind == mk::KESARAN {
                m.kesaran.liked.clone()
            } else if m.kind == mk::GURUMA {
                m.meirei.as_ref().map(|d| d.encode())
            } else if shared::kazari::carries(m.kind) {
                m.kazari.as_ref().map(|d| d.encode())
            } else if m.kind == mk::YOROI_KAKE {
                m.stand.as_ref().map(|s| s.look.encode())
            } else {
                m.pet.owner.clone()
            },
            sitting: m.pet.sitting || (mk::camel_kind(m.kind) && m.steed.sit),
            collar: m.pet.collar,
            // Le karakuri garde sa patine dans `variant`, sa prochaine patine (ou sa cire) dans `stats`, et ce
            // qu'il porte dans `gear`.
            variant: if m.kind == mk::KARAKURI { m.karakuri.age } else { m.pet.variant },
            // Le nettaigyo garde sa robe dans `stats`.
            stats: match m.kind {
                mk::KARAKURI => [m.karakuri.weather as f64, m.karakuri.flower as u8 as f64, 0.0],
                mk::NETTAIGYO => [m.swim.robe as f64, 0.0, 0.0],
                // L'umigame garde sa plage natale dans `stats`.
                mk::UMIGAME => m.umigame.home.to_array(),
                _ => m.steed.stats,
            },
            gear: if matches!(m.kind, mk::KARAKURI | mk::PANDA | mk::KITSUNE) || shared::kakeru::frame(m.kind) {
                vec![m.hand]
            } else if m.kind == mk::KESARAN {
                vec![m.hand, m.kesaran.bag]
            } else if m.kind == mk::YOROI_KAKE {
                vec![m.head, m.wear[0], m.wear[1], m.wear[2], m.hand, m.stand.as_ref().and_then(|s| s.off)]
            } else if m.kind == mk::OKAMI && m.pet.yoroi.is_some() {
                vec![m.pet.yoroi]
            } else if m.kind == mk::ITTAN_MOMEN && m.ittan.harness.is_some() {
                vec![m.ittan.harness]
            } else if mk::hostile(m.kind) {
                (0..5).map(|k| m.gear(k)).collect()
            } else {
                Vec::new()
            },
            // Un monstre : ce qu'il a ramasse (5 bits), s'il ramasse (bit 8), s'il doit rester (bit 9).
            temper: if mk::hostile(m.kind) { m.loot.picked as i32 | (m.loot.can_pick as i32) << 8 | (m.pet.kept as i32) << 9 } else { m.steed.temper },
            name: m.name.clone(),
            ..Default::default()
        };
        // Le harnachement d'une monture : la selle et le bajo a part, la malle dans `cargo`.
        if mk::equine(s.kind) || mk::stick_steed(s.kind) {
            let mut all = std::mem::take(&mut s.cargo);
            let rest = if all.len() > 2 { all.split_off(2) } else { Vec::new() };
            s.gear = all;
            s.cargo = rest;
        }
        s
    }

    /// Bloc plein le plus haut de la colonne.
    /// Le yurei s'eclipse (EnderMan.teleport) : un point tire a 32 blocs alentour et 32 de haut, puis le sol en
    /// dessous ; seize essais.
    pub(crate) fn shade_blink(&mut self, m: &mut Mob) {
        shade_blink(&self.world, &mut self.rng, m);
    }

    pub(crate) fn top_solid(&self, x: i32, z: i32) -> Option<i32> {
        self.world.column_find(x, z, |b, m| blocks::foliage(b) || blocks::solid(b, m))
    }

    pub(crate) fn fits(&self, kind: shared::mobs::Espece, pos: Vec3) -> bool {
        let (hw, h) = mk::size(kind);
        let c = cell(pos);
        self.world.get(c).is_some_and(|(b, _)| b == AIR) && !overlaps(&self.world, pos, hw, h)
    }

    /// G29 : les chunks ou les creatures vivent : la distance de simulation de chaque joueur (sans depasser ce qu'il
    /// voit), et les chunks gardes charges, comme les entites de Minecraft ; None sans joueur dans la dimension, ou
    /// tout ce qui est charge vit.
    pub(crate) fn simulated(&self) -> Option<rustc_hash::FxHashSet<(i32, i32)>> {
        let near: Vec<((i32, i32), i32)> = self.clients.values().filter(|c| c.ready && c.dim == self.dim).map(|c| (c.chunk(), c.sim.min(c.view.max(5)))).collect();
        (!near.is_empty()).then(|| {
            let mut keys = rustc_hash::FxHashSet::default();
            for ((cx, cz), r) in near {
                for dz in -r..=r {
                    for dx in -r..=r {
                        keys.insert((cx + dx, cz + dz));
                    }
                }
            }
            let dim = self.dim;
            keys.extend(self.ordres.forced.iter().filter(|f| f.0 == dim).map(|f| (f.1, f.2)));
            keys
        })
    }

    /// La creature vit-elle ce tick (voir `simulated`) ?
    pub(crate) fn lives_in(sim: &Option<rustc_hash::FxHashSet<(i32, i32)>>, pos: Vec3) -> bool {
        sim.as_ref().is_none_or(|k| k.contains(&((pos.x.floor() as i32) >> 4, (pos.z.floor() as i32) >> 4)))
    }

    pub(crate) fn tick_mobs(&mut self) {
        // n° 126 : les cases examinees par une recherche de chemin servent aux autres pendant ce tick.
        let _paths = shared::path::SharedTick::begin();
        // Le rappel du Ryujin en cours (voir `ryujin`).
        if self.dim == shared::terre::TAKAMA && self.world.recall.is_some() {
            self.recall_tick();
        }
        let day = self.is_day();
        // (id, position, objet tenu, vole)
        let players: Vec<(u32, Vec3, Option<shared::items::Id>, bool)> = self
            .clients
            .iter()
            .filter(|(_, c)| c.ready && !c.dead && c.dim == self.dim)
            .map(|(id, c)| (*id, Vec3::from(c.pos), c.held(), shared::rules::invulnerable(c.mode)))
            .collect();
        // n° 125 : les joueurs en grille, pour le plus proche de chaque creature.
        let near = crate::grille::Grille::new(16.0, players.iter().enumerate().map(|(k, p)| (k, p.1)));
        // Ou regardent les joueurs (le yurei se fache qu'on le fixe) : leur oeil et leur regard.
        let gazes: HashMap<u32, (Vec3, Vec3)> = self
            .clients
            .iter()
            .filter(|(_, c)| c.ready && !c.dead && c.dim == self.dim && !yurei::masked(c))
            .map(|(id, c)| (*id, (c.eye(), Vec3::new(c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos()))))
            .collect();
        // Le conducteur de chaque vehicule (son premier passager, s'il est un joueur) : son regard et ses touches.
        let drivers: HashMap<u32, (Vec3, u8)> = self
            .mobs
            .iter()
            .filter(|m| mk::vehicle(m.kind))
            .filter_map(|m| match m.ride.seats.first() {
                Some(crate::bateau::Seat::Player(p)) => self
                    .clients
                    .get(p)
                    .filter(|c| c.ready && !c.dead && c.dim == self.dim && c.riding == Some(m.id))
                    .map(|c| (m.id, (Vec3::new(c.yaw.sin(), 0.0, c.yaw.cos()), c.steer))),
                _ => None,
            })
            .collect();
        // Les cavaliers des montures vivantes.
        let riders = self.steed_riders();
        // Les creatures qui menent une monture (son premier passager) : (monture, son genre, sa vitesse).
        let mounts: HashMap<u32, (u32, shared::mobs::Espece, Vec3)> = self
            .mobs
            .iter()
            .filter(|v| (mk::equine(v.kind) || matches!(v.kind, mk::CHICKEN | mk::YOGAN_GANI) || mk::omugai_kind(v.kind)) && v.hp > 0.0)
            .filter_map(|v| match v.ride.seats.first() {
                Some(crate::bateau::Seat::Mob(x)) => Some((*x, (v.id, v.kind, v.vel))),
                _ => None,
            })
            .collect();
        // Les joueurs en vie, hors spectateurs : le piege du hone-uma se declenche a 10 blocs de l'un d'eux.
        let watchers: Vec<Vec3> = self.clients.values().filter(|c| c.ready && !c.dead && c.dim == self.dim && c.mode != shared::rules::SPECTATOR).map(|c| Vec3::from(c.pos)).collect();
        // Ce que les joueurs tiennent dans l'autre main (un animal suit aussi celle-la).
        // En bredzon, le betail vous suit de plus loin (voir `suisse::habits`).
        let appels: HashMap<u32, f64> = self.clients.iter().map(|(id, c)| (*id, shared::suisse::habits::appel(&c.armor))).filter(|a| a.1 > 1.0).collect();
        let offhands: HashMap<u32, shared::items::Id> = self.clients.iter().filter_map(|(id, c)| c.offhand.map(|st| (*id, st.id))).collect();
        // Les animaux prets a se reproduire : (id, genre, position).
        // Un compagnon ne s'accouple qu'apprivoise et debout.
        let lovers: Vec<(u32, shared::mobs::Espece, Vec3)> = self.mobs.iter().filter(|m| m.love > 0.0 && m.age >= 0.0 && (!mk::hostile(m.kind) || m.kind == mk::YAMA_INOSHISHI) && m.can_mate()).map(|m| (m.id, m.espece(), m.pos)).collect();
        // Les adultes, pour les petits qui suivent leurs parents.
        let adults: Vec<(shared::mobs::Espece, Vec3)> = self.mobs.iter().filter(|m| m.age >= 0.0 && (!mk::hostile(m.kind) || m.kind == mk::YAMA_INOSHISHI)).map(|m| (m.espece(), m.pos)).collect();
        // Le milieu des troupeaux de bisons (voir `amerique`).
        let herds = amerique::troupeaux(&self.mobs);
        // Les betes de pays, les unes pour les autres (voir `faune`).
        let voisines: faune::Voisines = if shared::terre::sol(self.dim).is_some() || self.mobs.iter().any(|m| faune::shown_state(m).is_some()) { self.mobs.iter().filter(|m| (m.de_pays() || mk::hostile(m.kind)) && m.hp > 0.0).map(|m| (m.id, m.espece(), m.pos, m.age < 0.0)).collect() } else { Vec::new() };
        // Accroupis : on les repere de moins loin.
        let sneakers: HashSet<u32> = self.clients.iter().filter(|(_, c)| c.sneaking).map(|(id, _)| *id).collect();
        // Coiffes d'un crane de gashadokuro : les gashadokuro les voient deux fois moins loin.
        let skulled: HashMap<u32, shared::blocks::B> = self.clients.iter().filter_map(|(id, c)| c.armor[items::HEAD as usize].filter(|st| shared::dokuro::is(st.id as shared::blocks::B)).map(|st| (*id, st.id as shared::blocks::B))).collect();
        // Invisibles : de bien moins loin, 0,7 x la part d'armure portee (un dixieme au moins), comme
        // LivingEntity.getVisibilityPercent.
        let veiled: HashMap<u32, f64> = self
            .clients
            .iter()
            .filter(|(_, c)| c.effects.has(shared::effects::INVISIBILITY))
            .map(|(id, c)| (*id, 0.7 * (c.armor.iter().flatten().count() as f64 / 4.0).max(0.1)))
            .collect();
        let difficulty = self.rules.difficulty;
        // Ce que les compagnons consultent : maitres, joueurs, autres creatures.
        self.mejiro_shoulders();
        crate::chrono::mark("avant : debut");
        let scene = self.pet_scene();
        crate::chrono::mark("avant : pet_scene");
        // Les coffres que tiennent ouverts les karakuri : un autre y fait la queue.
        let golem_busy: Vec<(u32, [i32; 3])> = self.mobs.iter().filter_map(|m| m.karakuri.opened.map(|t| (m.id, t))).collect();
        // Les poissons les uns pour les autres (leurs bancs), et les corps qui font gonfler le fugu.
        let shoal = mer::shoal(&self.mobs);
        crate::chrono::mark("avant : shoal");
        let bodies: Vec<(shared::mobs::Espece, Vec3)> = self.mobs.iter().filter(|m| !mk::vehicle(m.kind) && !mk::spectral(m.kind) && m.hp > 0.0).map(|m| (m.kind, m.pos)).collect();
        // Ou se tiennent les creatures : la sazae-oni ne s'y teleporte pas.
        let spots: Vec<Vec3> = self.mobs.iter().filter(|m| m.hp > 0.0).map(|m| m.pos).collect();
        // Les postes des villageois, leurs bavardages, ce qu'ils ramassent, leurs petits (voir `village`, `nouka`).
        self.folk_chat();
        self.folk_pickup();
        self.folk_love();
        crate::chrono::mark("avant : folk");
        let held = self.held();
        self.folk_see_nio();
        let grudges = self.grudges();
        crate::chrono::mark("avant : held grudges");
        // Le marchand ambulant : qui commerce avec lui (et d'ou), le delai de chacun pour ses kamoshika.
        self.trader_spawner();
        // Les bandes de nobushi (voir `nobushi`).
        self.patrol_spawner();
        crate::chrono::mark("avant : spawners");
        let buyers: HashMap<u32, Vec3> = self.clients.values().filter_map(|c| self.trade_partner(c).map(|m| (m, Vec3::from(c.pos)))).collect();
        let peddlers: HashMap<u32, i64> = self.mobs.iter().filter(|m| m.kind == mk::GYOSHONIN && m.hp > 0.0).map(|m| (m.id, m.peddle.left)).collect();
        // La cible de chaque onmyoji, que prennent ses shikigami.
        // G9 : les assaillants blesses d'un raid, que soignent les yamauba (voir `yamauba`).
        let hurt_raiders: Vec<(u32, Vec3, f64)> = self.mobs.iter().filter(|m| m.raid.is_some() && m.kind != mk::YAMAUBA && m.hp > 0.0 && m.hp < m.max_hp()).map(|m| (m.id, m.pos, m.hp)).collect();
        let ill_foes: HashMap<u32, compagnons::Foe> = self.mobs.iter().filter(|m| mk::raider(m.kind) && m.hp > 0.0).filter_map(|m| m.nob.foe.map(|f| (m.id, f))).collect();
        // Ce que vise Orochi : ce qui vit et n'est pas un mort-vivant (WitherBoss.LIVING_ENTITY_SELECTOR).
        let quarry: Vec<(u32, Vec3, f64)> = if self.mobs.iter().any(|m| m.kind == mk::OROCHI) {
            self.mobs.iter().filter(|m| m.hp > 0.0 && !crate::undead(m.kind) && !mk::vehicle(m.kind) && !mk::spectral(m.kind) && m.kind != mk::REISEKI).map(|m| (m.id, m.pos, m.dims().1)).collect()
        } else {
            Vec::new()
        };
        // Les gama chassent les petits nuppeppo (voir `gama`).
        self.gama_hunt();
        crate::chrono::mark("avant : raids quarry gama");
        let mut mobs = std::mem::take(&mut self.mobs);
        // Les poules des jockeys : le petit tue sur elle laisse « Yōgan-dori » (voir `chikuonki`).
        let hens: Vec<u32> = mobs.iter().filter(|m| m.kind == mk::CHICKEN && m.jockey && m.hp > 0.0).map(|m| m.id).collect();
        // Les cristaux reiseki, que le Ryujin voit (voir `ryujin`).
        let crystals: Vec<(u32, Vec3)> = mobs.iter().filter(|m| m.kind == mk::REISEKI && m.hp > 0.0).map(|m| (m.id, m.pos)).collect();
        let sim = self.simulated();

        // n° 121 : le budget de recherches de chemin, mis de cote pendant le tour d'une creature lointaine.
        if crate::chrono::on() && self.tick % 200 == 0 {
            let inside = sim.as_ref().map_or(mobs.len(), |k| mobs.iter().filter(|m| k.contains(&((m.pos.x.floor() as i32) >> 4, (m.pos.z.floor() as i32) >> 4))).count());
            eprintln!("creatures : {} dont {inside} dans la distance de simulation", mobs.len());
        }
        crate::chrono::mark("creatures : avant la boucle");
        let turn = |ile: &mut crate::tour::Tour, m: &mut Mob, lane: &mut Lane| {
            if let Some(p) = lane.saved_paths.take() {
                lane.paths = p;
            }
            let c = cell(m.pos);
            // Sur la Terre, il fait jour ici et nuit ailleurs.
            let day = if shared::terre::globe(ile.srv.dim) { ile.srv.jour_en(m.pos) } else { day };
            // La patine du karakuri passe avec le temps du monde, meme loin des joueurs.
            if m.kind == mk::KARAKURI {
                ile.karakuri_weather(m);
            }
            // G9 : le tsukimono ne naturellement prend le type du pays ou il se trouve (le villageois, voir `village`).
            if m.kind == mk::TSUKIMONO && !m.folk.typed() {
                m.folk.set_vtype(shared::trade::villager_type(ile.pays_here(m.pos)));
            }
            // G17 : les entites techniques ne vivent pas ; seul /tuer les defait (voir `kazari`).
            if shared::kazari::is(m.kind) {
                if m.hp <= 0.0 {
                    m.dead = true;
                }
                m.vel = Vec3::ZERO;
                return;
            }
            // Hors des chunks charges, tout est fige, sauf le Wyrm qui vole au-dessus du vide. Un monstre qui peut
            // s'en aller s'en va (comme de loin) : sans cela, chaque monstre laisse derriere soi (teleportation,
            // retour au lit) restait a jamais dans la liste, la memoire et les plafonds d'apparition.
            if m.kind != mk::WYRM && !ile.srv.world.chunks.contains_key(&(c[0] >> 4, c[2] >> 4)) {
                if crate::naissance::despawns(m.kind) && m.leash.to.is_none() && m.raid.is_none() && m.name.is_none() && !m.pet.kept && !m.jockey && m.steed.trap.is_none() {
                    m.dead = true;
                }
                return;
            }
            // Hors de la distance de simulation, la creature ne vit pas, mais elle peut encore s'en aller
            // (ServerLevel.tick : checkDespawn passe pour toute entite chargee).
            if m.kind != mk::WYRM && sim.as_ref().is_some_and(|k| !k.contains(&(c[0] >> 4, c[2] >> 4))) {
                let monster = crate::naissance::despawns(m.kind);
                let hostile = mk::hostile(m.kind) && !shared::kyojin::mindless(m.kind);
                // Orochi aussi s'en va en paisible (WitherBoss.checkDespawn).
                if ((monster && hostile) || m.kind == mk::OROCHI) && difficulty == shared::rules::PEACEFUL {
                    m.dead = true;
                } else if m.leash.to.is_none() && m.raid.is_none() && m.name.is_none() && monster && !m.pet.kept && !m.jockey && m.steed.trap.is_none() {
                    let gone = if mk::is_fish(m.kind) { 64.0 } else { 128.0 };
                    let d = near.nearest(m.pos, 128.0).unwrap_or(f64::INFINITY);
                    if d.is_finite() && d > gone {
                        m.dead = true;
                    } else if d.is_finite() && d > 32.0 && !(m.kind == mk::NOBUSHI && m.nob.patrolling) {
                        m.quiet += 1;
                        if m.quiet > 600 && ile.rng.range(0, 800) == 0 {
                            m.dead = true;
                        }
                    }
                }
                return;
            }
            // n° 121 : loin des joueurs (plus de 12 blocs), une creature ne cherche un chemin qu'un tick sur 1 a 20
            // selon la distance ; entre-temps elle suit celui qu'elle a, comme quand le budget du tick est epuise.
            let far = near.nearest(m.pos, 128.0).unwrap_or(f64::INFINITY);
            let every = if far.is_finite() && far > 12.0 { (((far - 12.0) / 6.0) as u64 + 1).min(20) } else { 1 };
            if every > 1 && (ile.srv.tick + m.id as u64) % every != 0 {
                lane.saved_paths = Some(lane.paths);
                lane.paths = 0;
            }
            // Le cristal reiseki ne bouge pas (voir `ryujin`).
            if m.kind == mk::REISEKI {
                ile.crystal_tick(m);
                return;
            }
            // Les kiba sortent, mordent, rentrent (voir `onmyoji`).
            if m.kind == mk::KIBA {
                ile.kiba_step(m, &players, &scene, &mut lane.acts);
                return;
            }
            // Le yoroi-kake ne fait que tomber et bruler (voir `yoroikake`).
            if m.kind == mk::YOROI_KAKE {
                ile.yoroi_step(m, &mut lane.acts);
                return;
            }
            // Le zabuton ne bouge pas ; le feu, un coup ou un appui qui manque le defont (voir `zabuton`).
            if m.kind == mk::ZABUTON {
                ile.zabuton_step(m, &mut lane.acts);
                return;
            }
            if mk::is_cart(m.kind) {
                // Ni faim ni peur : un chariot ne fait que rouler (voir `rails` et `wagons`).
                if m.hp <= 0.0 || m.pos.y < shared::terre::sous_tout(ile.srv.dim, 10.0) {
                    m.dead = true;
                    return;
                }
                m.ride.damage = (m.ride.damage - 1.0).max(0.0);
                // Le conducteur le pousse du pied dans le sens de ses touches : en avant, c'est la ou il regarde.
                let push = drivers.get(&m.id).map(|&(look, k)| {
                    use shared::proto::steer::*;
                    let axis = |a: u8, b: u8| (k & a != 0) as i32 as f64 - (k & b != 0) as i32 as f64;
                    look * axis(FORWARD, BACK) + Vec3::new(look.z, 0.0, -look.x) * axis(LEFT, RIGHT)
                });
                let ev = crate::wagons::cart_tick(&ile.srv.world, m, push.filter(|p| p.length_squared() > 0.01), ile.srv.game.get(shared::gamerules::MAX_MINECART_SPEED) as f64, &mut ile.rng);
                if ev.eject {
                    lane.acts.push(Act::Eject(m.id));
                }
                if ev.command {
                    lane.acts.push(Act::Guruma(m.id));
                }
                if ev.patine && ile.srv.tick >= m.ride.dit {
                    m.ride.dit = ile.srv.tick + 1200;
                    let p = m.pos;
                    let quoi = if m.kind == mk::EXPRESS_CIMES { "Trop lourd pour sa machine : allège ses wagons." } else { "Ses roues patinent : une telle pente veut une crémaillère." };
                    ile.plus(move |s| s.dire_pres(p, &shared::usa::dits::dit(quoi, &[])));
                }
                if ev.primed {
                    lane.acts.push(Act::Send(ServerMsg::Sound { pos: cell(m.pos), kind: shared::proto::sound::FUSE, pitch: 0 }));
                }
                if let Some(power) = ev.blast {
                    // Il saute avec tout ce qu'il porte.
                    m.dead = true;
                    lane.acts.push(Act::Blast(m.pos, power));
                    return;
                }
                if let Some(state) = crate::wagons::state_change(m) {
                    lane.acts.push(Act::Send(ServerMsg::MobState { id: m.id, state, metier: 0 }));
                }
                if m.pos.distance_squared(m.sent) > 0.0009 || (m.yaw - m.sent_yaw).abs() > 0.05 {
                    m.sent = m.pos;
                    m.sent_yaw = m.yaw;
                    lane.acts.push(Act::Send(ServerMsg::MobPos { id: m.id, pos: m.pos.to_array(), yaw: m.yaw }));
                }
                return;
            }
            // Le chariot bache, les betes qui le tirent, le train et le bateau a aubes (voir `attelage`, `horaires`).
            if mk::d_amerique(m.kind) && !mk::is_boat(m.kind) || m.leash.attele.is_some() && m.hp > 0.0 {
                if m.kind == mk::CHARIOT {
                    if m.hp <= 0.0 || m.pos.y < shared::terre::sous_tout(ile.srv.dim, 10.0) {
                        m.dead = true;
                        return;
                    }
                    m.ride.damage = (m.ride.damage - 1.0).max(0.0);
                    let trop_lourd = crate::attelage::pas(&ile.srv.world, m, drivers.get(&m.id).map(|d| d.1));
                    if let (true, Some(crate::bateau::Seat::Player(qui))) = (trop_lourd && ile.srv.tick >= m.ride.dit, m.ride.seats.first().copied()) {
                        m.ride.dit = ile.srv.tick + 200;
                        ile.plus(move |s| s.info(qui, &shared::usa::dits::dit("Trop lourd pour elles sur ce sol : allège le chariot, attelle une bête de plus, ou passe par un chemin.", &[])));
                    }
                }
                if mk::a_bras(m.kind) {
                    if m.hp <= 0.0 || m.pos.y < shared::terre::sous_tout(ile.srv.dim, 10.0) {
                        m.dead = true;
                        return;
                    }
                    m.ride.damage = (m.ride.damage - 1.0).max(0.0);
                    crate::brancards::pas(&ile.srv.world, m);
                    if m.ride.tenu != (m.ride.shown == 1) {
                        m.ride.shown = m.ride.tenu as i16;
                        lane.acts.push(Act::Send(ServerMsg::MobState { id: m.id, state: m.ride.shown, metier: 0 }));
                    }
                }
                // La montgolfiere monte quand on chauffe, et derive.
                if m.kind == mk::MONTGOLFIERE {
                    if m.hp <= 0.0 || m.pos.y < shared::terre::sous_tout(ile.srv.dim, 10.0) {
                        m.dead = true;
                        return;
                    }
                    m.ride.damage = (m.ride.damage - 1.0).max(0.0);
                    let keys = drivers.get(&m.id).map(|d| d.1);
                    crate::croisees::ballon(&ile.srv.world, m, keys, crate::croisees::vent_d_ici(ile.srv, m.pos));
                    let feu = keys.is_some_and(|k| k & shared::proto::steer::UP != 0) as i16;
                    if feu != m.ride.shown {
                        m.ride.shown = feu;
                        lane.acts.push(Act::Send(ServerMsg::MobState { id: m.id, state: feu, metier: 0 }));
                    }
                }
                if m.pos.distance_squared(m.sent) > 0.0009 || (m.yaw - m.sent_yaw).abs() > 0.01 {
                    m.sent = m.pos;
                    m.sent_yaw = m.yaw;
                    lane.acts.push(Act::Send(ServerMsg::MobPos { id: m.id, pos: m.pos.to_array(), yaw: m.yaw }));
                }
                return;
            }
            if mk::is_boat(m.kind) {
                // La barque flotte, glisse, se conduit (voir `bateau`).
                if m.hp <= 0.0 || m.pos.y < shared::terre::sous_tout(ile.srv.dim, 10.0) {
                    m.dead = true;
                    return;
                }
                m.ride.damage = (m.ride.damage - 1.0).max(0.0);
                let keys = drivers.get(&m.id).map(|d| d.1);
                // Le canoe d'ecorce est plus leger que la fune.
                let elan = match m.kind {
                    mk::CANOE => 0.056,
                    mk::CANOE_LAQUE => 0.066,
                    mk::LUGE => 0.05,
                    mk::BOB => 0.066,
                    _ => 0.04,
                };
                m.ride.luge = matches!(m.kind, mk::LUGE | mk::BOB);
                // Vide, elle est comme a l'amarre : ni la mer ni le vent ne l'emportent.
                let menee = !m.ride.seats.is_empty();
                m.ride.mer = if menee { ile.srv.courant_marin(m.pos) } else { [0.0; 2] };
                m.ride.coque = if shared::terre::globe(ile.srv.dim) {
                    let fret = if m.kind == mk::CHEST_BOAT { ile.srv.world.cargo.get(&m.id).map_or(0.0, |l| shared::rangement::kilos(l)) } else { 0.0 };
                    let radeau = m.steed.temper == shared::woods::TAKE as i32 && matches!(m.kind, mk::BOAT | mk::CHEST_BOAT);
                    crate::bateau::Coque::de(m.kind, radeau, m.ride.seats.len(), fret, if menee { ile.srv.vent_en(m.pos) } else { [0.0; 2] })
                } else {
                    None
                };
                let (fall, eject) = crate::bateau::boat_step(&ile.srv.world, &mut m.pos, &mut m.vel, &mut m.yaw, &mut m.ride, keys, elan);
                if eject {
                    lane.acts.push(Act::Eject(m.id));
                }
                // G41 : au-dessus d'une colonne de bulles, hors de l'eau, elle clapote une fois sur cent par tick.
                if m.ride.above_awa && !matches!(m.ride.status, crate::bateau::Status::UnderWater | crate::bateau::Status::UnderFlowing) && ile.rng.range(0, 100) == 0 {
                    let at = [m.pos.x.floor() as i32, m.pos.y.floor() as i32, m.pos.z.floor() as i32];
                    lane.acts.push(Act::Send(ServerMsg::Sound { pos: at, kind: shared::proto::sound::AWA, pitch: 4 }));
                }
                if fall > 0.0 {
                    lane.acts.push(Act::RiderFall(m.id, fall));
                }
                if m.pos.distance_squared(m.sent) > 0.0009 || (m.yaw - m.sent_yaw).abs() > 0.02 {
                    m.sent = m.pos;
                    m.sent_yaw = m.yaw;
                    lane.acts.push(Act::Send(ServerMsg::MobPos { id: m.id, pos: m.pos.to_array(), yaw: m.yaw }));
                }
                return;
            }
            let near = players
                .iter()
                .map(|p| (p, p.1.distance(m.pos)))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            // G19 : le daidarabotchi n'a pas d'IA (voir `kyojin`).
            let hostile = mk::hostile(m.kind) && !shared::kyojin::mindless(m.kind);
            // Ceux qui volent, et ceux qui nagent : ils ne marchent pas.
            let flying = matches!(m.kind, mk::WYRM | mk::BEE | mk::KOMORI | mk::MEJIRO | mk::KESARAN | mk::MAKURA | mk::SHIKIGAMI | mk::OKUBI | mk::SAZAE_ONI | mk::OROCHI | mk::ITTAN_MOMEN) || mk::aquatic(m.kind) || mk::shachi_kind(m.kind) || m.kind == mk::IO_MOCHI;
            if m.kind != mk::WYRM && m.pos.y < shared::terre::sous_tout(ile.srv.dim, 10.0) {
                m.dead = true;
                return;
            }
            // Mob.checkDespawn : en paisible les monstres s'en vont ; a plus de 128 blocs de tout joueur, tout de
            // suite ; au-dela de 32, apres 600 ticks sans joueur proche, une chance sur 800 par tick.
            // Un neko errant s'en va passe 2400 ticks (Cat.removeWhenFarAway), s'il n'a ni maitre ni poisson recu.
            let stray = (m.kind == mk::NEKO && m.pet.owner.is_none() && !m.pet.kept && m.pet.lived > 2400) || (m.kind == mk::YAMANEKO && !m.yamaneko.trusting && m.yamaneko.lived > 2400);
            // Le kusare-uma sauvage s'en va comme un monstre (ZombieHorse.removeWhenFarAway), sauf en paisible ; un monstre
            // qui doit rester (les cavaliers du piege, setPersistenceRequired) ne part qu'en paisible.
            let passing = (montures::fleeting(m) && m.steed.trap.is_none()) || m.jockey;
            let monster = crate::naissance::despawns(m.kind);
            if monster && hostile && difficulty == shared::rules::PEACEFUL {
                m.dead = true;
                return;
            }
            // Une creature en laisse reste (requiresCustomPersistence).
            // Un assaillant du raid ne s'en va pas (Raider.removeWhenFarAway).
            // Une creature nommee non plus (setPersistenceRequired).
            if m.leash.to.is_none() && m.raid.is_none() && m.name.is_none() && ((monster && !m.pet.kept) || stray || passing) {
                // Un poisson s'en va des 64 blocs (WATER_AMBIENT).
                let gone = if mk::is_fish(m.kind) { 64.0 } else { 128.0 };
                if let Some((_, d)) = near {
                    if d > gone {
                        m.dead = true;
                        return;
                    }
                    // Un nobushi en marche ne s'en va qu'a 128 blocs (PatrollingMonster.removeWhenFarAway).
                    if d > 32.0 && !(m.kind == mk::NOBUSHI && m.nob.patrolling) {
                        m.quiet += 1;
                        if m.quiet > 600 && ile.rng.range(0, 800) == 0 {
                            m.dead = true;
                            return;
                        }
                    } else {
                        m.quiet = 0;
                    }
                }
            }
            // Le hone-uma du piege (SkeletonHorse.aiStep, SkeletonTrapGoal) : il s'en va passe 18 000 ticks ; un joueur
            // a 10 blocs le declenche.
            if let Some(t) = m.steed.trap {
                if t >= 18_000 && !m.pet.kept {
                    m.dead = true;
                    return;
                }
                m.steed.trap = Some(t + 1);
                if watchers.iter().any(|p| p.distance(m.pos) <= 10.0) {
                    m.steed.trap = None;
                    lane.acts.push(Act::Trap(m.id));
                }
            }
            m.atk_cd -= DT;
            m.hurt_cd -= DT;
            m.tp_cd -= DT;
            let (hw, h) = m.dims();
            ile.neutral_rules(m, &players);
            ile.faune_tour(m, &mut lane.acts);
            if shared::usa::faune::volante(m.skin) {
                ile.vol_step(m, &players, &voisines, day, &mut lane.acts);
            } else if m.skin == shared::usa::betes::BALEINE_BLANCHE {
                ile.baleine_blanche_step(m, &players, day, &mut lane.acts);
            } else if shared::usa::faune::nageuse(m.skin) {
                ile.nage_step(m, &players, &voisines, &lovers, day, &mut lane.acts);
                ile.aquatic_growth(m, &mut lane.acts);
            } else if m.kind == mk::WYRM {
                ile.wyrm_step(m, &players, &crystals, &mut lane.acts);
            } else if m.kind == mk::MAKURA {
                ile.makura_step(m, &players, day, &mut lane.acts);
            } else if m.kind == mk::OKUBI {
                ile.okubi_step(m, &players, &mut lane.acts);
            } else if m.kind == mk::SAZAE_ONI {
                ile.sazae_step(m, &players, &spots, &mut lane.acts);
            } else if m.kind == mk::OROCHI {
                ile.orochi_step(m, &players, &quarry, &mut lane.acts);
            } else if m.skin == shared::usa::betes::FEU_DES_MARAIS {
                ile.feu_des_marais_step(m, &players, day);
            } else if m.kind == mk::SHIKIGAMI {
                ile.shikigami_step(m, &scene, &players, &ill_foes, &mut lane.acts);
            } else if m.kind == mk::BEE {
                ile.bee_step(m, &players, &lovers, &mut lane.acts);
            } else if m.kind == mk::KOMORI {
                ile.komori_step(m, &players);
            } else if m.kind == mk::MEJIRO {
                ile.mejiro_step(m, &scene);
            } else if m.kind == mk::KESARAN {
                ile.kesaran_step(m, &scene);
            } else if m.kind == mk::ITTAN_MOMEN {
                ile.ittan_step(m, &scene, riders.get(&m.id), &mut lane.acts);
            } else if mk::is_fish(m.kind) {
                ile.fish_step(m, &players, &shoal, &bodies, &scene, &mut lane.acts);
                ile.aquatic_growth(m, &mut lane.acts);
            } else if m.kind == mk::IRUKA {
                ile.iruka_step(m, &players, &mut lane.acts);
                ile.aquatic_growth(m, &mut lane.acts);
            } else if m.kind == mk::OSANSHOUO {
                ile.osanshouo_step(m, &scene, &players, &mut lane.acts);
                ile.aquatic_growth(m, &mut lane.acts);
            } else if mk::omugai_kind(m.kind) {
                m.love -= DT;
                ile.omugai_step(m, &scene, &players, riders.get(&m.id), &mut lane.acts);
                ile.aquatic_growth(m, &mut lane.acts);
            } else if mk::shachi_kind(m.kind) {
                ile.shachi_step(m, &players, &scene, &mut lane.acts);
            } else if m.kind == mk::IO_MOCHI {
                ile.io_step(m, &players, &mut lane.acts);
            } else if mk::aquatic(m.kind) {
                ile.squid_step(m, &players, &mut lane.acts);
                ile.aquatic_growth(m, &mut lane.acts);
            }
            if !flying {
            // Le pas au modificateur 1 (voir `mk::ground`) ; ce qui change l'attribut le change au carre (`mk::pace`) :
            // vitesse et lenteur (+20 % et -15 % par niveau, voir `kusuri`), le petit oni (+50 %), le petit
            // inoshishi-bito (+20 %), le yōgan-gani qui grelotte (-34 %).
            let attr_k = m.fx.speed_factor() * if (mk::oni_kind(m.kind) || m.kind == mk::GAKI) && m.age < 0.0 { 1.5 } else if m.kind == mk::INOSHISHI_BITO && m.age < 0.0 { 1.2 } else { 1.0 } * if m.kind == mk::YOGAN_GANI && m.gani.cold { 0.66 } else { 1.0 };
            // G20 : l'attribut de vitesse change le pas comme un effet (au carre, voir `mk::pace`).
            let attr_k = attr_k * m.attrs.factor(shared::zokusei::MOVEMENT_SPEED, shared::zokusei::mob_base(m.kind, shared::zokusei::MOVEMENT_SPEED));
            // G22 : ceux qui volent suivent aussi leur vitesse de vol (FlyingMoveControl, FLYING_SPEED).
            let attr_k = attr_k * if matches!(m.kind, mk::WYRM | mk::BEE | mk::KOMORI | mk::MEJIRO | mk::KESARAN | mk::MAKURA | mk::SHIKIGAMI | mk::OKUBI | mk::SAZAE_ONI | mk::OROCHI | mk::ITTAN_MOMEN) { m.attrs.factor(shared::zokusei::FLYING_SPEED, 0.4) } else { 1.0 };
            let speed = mk::speed(m.espece()) * mk::pace(attr_k);
            let goals = mk::goals(m.kind);
            // L'ishi-mushi reveille ses freres, ou se glisse dans la pierre (voir `mushi`).
            ile.mushi_step(m, &mut lane.acts);
            // Le tsukimono qu'on exorcise (voir `tsukimono`).
            ile.tsuki_step(m, &mut lane.acts);
            // Le yamauba boit, plus lente en buvant, plus vive sous la rapidite (voir `yamauba`).
            if m.kind == mk::YAMAUBA {
                ile.yama_heal(m, &hurt_raiders, &mut lane.acts);
            }
            let speed = if m.kind == mk::YAMAUBA {
                let prey = m.target.and_then(|t| players.iter().find(|p| p.0 == t)).map(|p| p.1);
                speed * ile.yama_step(m, prey)
            } else {
                speed
            };
            // Le yurei fache va une fois et demie plus vite ; il emporte et repose des blocs (voir `yurei`).
            let speed = if m.kind == mk::SHADE && m.target.is_some() { speed * yurei::ANGRY_SPEED } else { speed };
            ile.yurei_blocks(m);
            let mut want = Vec3::ZERO;
            let mut face: Option<Vec3> = None;

            // Promenade au hasard, partagee par tous quand il n'y a rien d'autre a faire.
            m.timer -= DT;
            if m.timer <= 0.0 {
                m.timer = 2.0 + ile.rng.d() * 4.0;
                m.wander = if ile.rng.chance(0.4) {
                    Vec3::ZERO
                } else {
                    let a = ile.rng.d() * std::f64::consts::TAU;
                    Vec3::new(a.sin(), 0.0, a.cos())
                };
            }

            // Le regard et la memoire, comme dans Minecraft : une fois sur dix ticks, une creature hostile
            // choisit le plus proche des joueurs qu'elle voit dans sa portee de suivi (un cinquieme de moins
            // pour qui est accroupi). Elle le garde tant qu'il reste a portee et qu'elle ne l'a pas perdu de
            // vue plus de trois secondes. Une tsuchigumo ne chasse pas en plein jour a ciel ouvert.
            if hostile {
                let range = m.follow_range();
                let eye = m.pos + Vec3::Y * h * 0.85;
                if let Some(t) = m.target {
                    match players.iter().find(|p| p.0 == t) {
                        // Le funayurei, de jour, lache qui sort de l'eau.
                        Some(p) if !p.3 && p.1.distance(m.pos) <= range && (m.kind != mk::FUNAYUREI || ile.funa_ok(day, p.1)) => {
                            if shared::path::sees(&ile.srv.world, eye, p.1 + Vec3::Y * 1.62) {
                                m.unseen = 0;
                            } else {
                                m.unseen += 1;
                            }
                            if m.unseen > 60 {
                                m.target = None;
                            }
                        }
                        _ => m.target = None,
                    }
                    if m.target.is_none() {
                        m.path.clear();
                    }
                }
                // La tsuchigumo ne chasse pas a la lumiere (12 ou plus a l'instant), et y lache parfois sa proie.
                let shy = mk::spider_kind(m.kind) && (m.target.is_none() || ile.rng.range(0, 100) == 0) && ile.bright_now(c, 12);
                if shy {
                    m.target = None;
                }
                // Le yurei, comme l'enderman, ne s'en prend qu'a qui le fixe (le regard sur sa tete, a 64 blocs,
                // sans obstacle).
                if m.kind == mk::SHADE && m.target.is_none() && ile.rng.range(0, 5) == 0 {
                    let head = m.pos + Vec3::Y * (h - 0.35);
                    m.target = gazes
                        .iter()
                        .filter(|(id, _)| players.iter().any(|p| p.0 == **id && !p.3))
                        .filter(|(_, (eye, look))| eye.distance(head) < 64.0 && yurei::stares(&ile.srv.world, *eye, *look, head))
                        .map(|(id, _)| *id)
                        .next();
                    if m.target.is_some() {
                        (m.unseen, m.path_cd) = (0, 0);
                    }
                }
                if m.target.is_none() && !shy && !matches!(m.kind, mk::SHADE | mk::GAKI | mk::KURAONI) && !inoshishi::boar(m.kind) && !mk::piglin_kind(m.kind) && !mk::raider_friend(m.kind) && ile.rng.range(0, 10) == 0 {
                    m.target = players
                        .iter()
                        .filter(|p| !p.3 && p.1.distance(m.pos) <= range * if sneakers.contains(&p.0) { 0.8 } else { 1.0 } * veiled.get(&p.0).copied().unwrap_or(1.0) * if skulled.get(&p.0).is_some_and(|h| shared::dokuro::fools(*h, m.kind)) { 0.5 } else { 1.0 })
                        .filter(|p| shared::path::sees(&ile.srv.world, eye, p.1 + Vec3::Y * 1.62))
                        .filter(|p| m.kind != mk::FUNAYUREI || ile.funa_ok(day, p.1))
                        .min_by(|a, b| a.1.distance(m.pos).total_cmp(&b.1.distance(m.pos)))
                        .map(|p| p.0);
                    (m.unseen, m.path_cd) = (0, 0);
                }
                // Le gaki, neutre, ne chasse que qui l'a fache (voir `gaki`).
                if m.kind == mk::GAKI {
                    ile.gaki_step(m, &players, &mut lane.acts);
                }
                // Kuraoni, aveugle, ne chasse que qui l'a fache (voir `kuraoni`).
                if m.kind == mk::KURAONI {
                    ile.kuraoni_step(m, &players, &scene, &mut lane.acts);
                }
                // Le wanyudo monte vers les yeux de sa cible (voir `wanyudo`).
                if m.kind == mk::BRAISIER {
                    ile.wanyudo_rise(m, &players);
                }
            }
            m.leap = false;
            // Les compagnons : assis, au pied de leur maitre, a la chasse (voir `compagnons`).
            let pet = if mk::tamable(m.kind) && m.seat.is_none() && m.am.faune.mene <= 0 { ile.pet_step(m, &scene, &players, speed, &mut lane.paths, &mut lane.acts) } else { None };
            // Le karakuri range les coffres, ou se repose (voir `karakuri`).
            let pet = if m.kind == mk::KARAKURI && m.seat.is_none() { ile.karakuri_step(m, &players, &golem_busy, speed, &mut lane.paths) } else { pet };
            // Le villageois va a son poste, y travaille, monte de niveau (voir `village`).
            let pet = if m.kind == mk::VILLAGER && m.seat.is_none() { ile.folk_step(m, speed, &mut lane.paths, &mut lane.held) } else { pet };
            // Le Nio garde le village, frappe les monstres et ceux que le village deteste (voir `nio`).
            // Le yuki-daruma fond, seme sa neige, bombarde les monstres (voir `yukidaruma`).
            let pet = if m.kind == mk::YUKI_DARUMA && m.seat.is_none() { ile.daruma_step(m, &scene, speed, &mut lane.paths, &mut lane.acts) } else { pet };
            // Le gyoshonin boit, commerce, fuit, garde son but ; ses kamoshika partent avec lui (voir `gyoshonin`).
            let pet = if m.kind == mk::GYOSHONIN && m.seat.is_none() { ile.trader_step(m, &scene, &buyers, speed, &mut lane.paths, &mut lane.acts) } else { pet };
            ile.trader_llama_step(m, &peddlers);
            // Le nobushi bande son dokyu et tire, ou marche avec sa bande (voir `nobushi`).
            // Les assaillants agissent aussi du dos de l'ushi-oni.
            let pet = if m.kind == mk::NOBUSHI && (m.seat.is_none() || m.raid.is_some()) { ile.nobushi_step(m, &scene, &players, speed, &mut lane.paths, &mut lane.acts) } else { pet };
            // Le sanzoku court frapper de sa hache ; l'onmyoji jette ses sorts et fuit (voir `sanzoku`, `onmyoji`).
            let pet = if m.kind == mk::SANZOKU && (m.seat.is_none() || m.raid.is_some()) { ile.sanzoku_step(m, &scene, &players, speed, &mut lane.paths, &mut lane.acts) } else { pet };
            let pet = if m.kind == mk::ONMYOJI && (m.seat.is_none() || m.raid.is_some()) { ile.onmyoji_step(m, &scene, &players, speed, &mut lane.paths, &mut lane.acts) } else { pet };
            // G19 : le kitsune-tsuki jette ses sorts et tire (voir `kitsunetsuki`).
            let pet = if m.kind == mk::KITSUNE_TSUKI && m.seat.is_none() { ile.kitsune_tsuki_step(m, &scene, &players, speed, &mut lane.paths, &mut lane.acts) } else { pet };
            // L'ushi-oni charge, se fige, rugit (voir `ushioni`).
            // Monte, il prend la cible de son cavalier.
            let rider_foe = m.ride.seats.iter().find_map(|s| if let crate::bateau::Seat::Mob(x) = s { ill_foes.get(x).copied() } else { None });
            let pet = if m.kind == mk::USHI_ONI && m.seat.is_none() { ile.ushi_step(m, &scene, &players, rider_foe, speed, &mut lane.paths, &mut lane.acts) } else { pet };
            // Le yamauba d'un raid, sans cible, va au village (voir `raid`).
            let pet = if m.kind == mk::YAMAUBA && m.target.is_none() && m.raid.is_some() && m.seat.is_none() { ile.raid_walk(m, speed, &mut lane.paths) } else { pet };
            // Kuraoni calme va voir d'ou vient le bruit (voir `kuraoni`).
            let pet = if m.kind == mk::KURAONI && m.seat.is_none() { ile.kuraoni_walk(m, speed, &mut lane.paths).or(pet) } else { pet };
            // Le troupeau vient au cor des Alpes (voir `cordee`).
            let pet = ile.appel_du_cor(m, speed).or(pet);
            let pet = if m.skin == shared::usa::betes::BISON { ile.bison_step(m, &players, &herds, speed, day, &mut lane.acts) } else { pet };
            // Les creatures de legende ont leurs facons a elles (voir `legendes`, `boss_usa`).
            let legende = ile.legende_step(m, &players, speed, day, difficulty, &mut lane.paths, &mut lane.acts);
            if m.dead {
                return;
            }
            let pet = if legende.is_some() { None } else if shared::usa::faune::sauvage(m.skin) { ile.faune_step(m, &players, &voisines, speed, day, &mut lane.paths, &mut lane.acts).or(pet) } else { pet };
            // Les sangliers de Yomi chargent, fuient le portail, changent hors de Yomi (voir `inoshishi`).
            let pet = if inoshishi::boar(m.kind) && m.seat.is_none() { ile.boar_step(m, &scene, &players, speed, &mut lane.paths, &mut lane.acts) } else { pet };
            // La tama-mushi s'en va passe sa vie (voir `tamamushi`).
            if m.kind == mk::TAMA_MUSHI {
                m.tama.life += 1;
                if m.tama.life >= tamamushi::LIFE && !m.pet.kept {
                    m.dead = true;
                    return;
                }
            }
            // Le yōgan-gani a-t-il chaud ? Son petit, assis sur lui, a chaud comme lui (voir `yogangani`).
            if m.kind == mk::YOGAN_GANI {
                let carrier = m.seat.map(|_| yogangani::warm(&ile.srv.world, m.pos - Vec3::Y * 0.95));
                ile.gani_tick(m, carrier);
            }
            // Le peuple sanglier : l'or, la colere, la chasse, la fuite (voir `inoshishibito`).
            let pet = if mk::piglin_kind(m.kind) && m.seat.is_none() { ile.hito_step(m, &scene, &players, speed, &mut lane.paths, &mut lane.acts) } else { pet };
            if mk::piglin_kind(m.kind) && m.seat.is_some() {
                ile.hito_seated(m);
            }
            let pet = if m.kind == mk::NIO && m.seat.is_none() { ile.nio_step(m, &scene, &players, &grudges, speed, &mut lane.paths, &mut lane.acts) } else { pet };
            // Les montures : cabrees, qui broutent, sauvages qui ruent, menees (voir `montures`).
            let lead = if (mk::equine(m.kind) || mk::stick_steed(m.kind) || (matches!(m.kind, mk::CHICKEN | mk::SPIDER) && !m.ride.seats.is_empty())) && m.seat.is_none() { ile.steed_step(m, riders.get(&m.id), &scene, speed, &mut lane.acts) } else { montures::Lead::Free };
            // AvoidEntityGoal : a 6 blocs d'un okami (d'un neko), le samourai squelette (la lanterne hantee) s'enfuit
            // jusqu'a 12 ; il cesse de tirer, mais la meche deja allumee de la lanterne brule toujours.
            let feared = match m.kind {
                k if mk::bone_kind(k) || k == mk::GASHADOKURO => Some(mk::OKAMI),
                mk::BOMBYX => Some(mk::NEKO),
                _ => None,
            };
            let fear = feared.and_then(|k| scene.nearest(k, m.pos, if m.afraid { 12.0 } else { 6.0 }).or_else(|| (k == mk::NEKO).then(|| scene.nearest(mk::YAMANEKO, m.pos, if m.afraid { 12.0 } else { 6.0 })).flatten())).filter(|_| m.kind != mk::BOMBYX || m.chochin.swell <= 0);
            // L'epouvantail : fige le jour, il fuit le feu (voir `amerique`).
            let (paille, fear) = if m.skin == shared::usa::betes::EPOUVANTAIL { ile.epouvantail_step(m, &players, day) } else { (false, fear) };
            if ile.s_efface(m, day) {
                m.dead = true;
                return;
            }
            // Les creatures de la nuit suisse : le bonhomme d'hiver regarde se fige, le cristallier fuit le feu (voir
            // `suisse_nuits`).
            let (fige, fear) = ile.nuit_suisse_step(m, &players, &gazes, day, fear, &mut lane.acts);
            if m.dead {
                return;
            }
            m.afraid = fear.is_some();
            let target = m.target.and_then(|t| players.iter().find(|p| p.0 == t)).map(|p| (p, p.1.distance(m.pos)));
            // La meche de la lanterne hantee (voir `chochin`) : tant qu'elle brule, elle ne bouge plus.
            let burning = ile.chochin_step(m, target.map(|(p, d)| (p.1, d)), &mut lane.acts);
            // Le yurei fixe se fige, ou s'eclipse de trop pres ; loin de sa proie, il s'en rapproche (voir `yurei`).
            let frozen = if m.kind == mk::SHADE {
                let head = m.pos + Vec3::Y * (h - 0.35);
                let prey = target.map(|(p, _)| (p.1, gazes.get(&p.0).is_some_and(|(eye, look)| yurei::stares(&ile.srv.world, *eye, *look, head))));
                ile.yurei_step(m, prey)
            } else {
                false
            };
            // Le kodama regarde se fige ; loin de son coeur, il tombe en poussiere (voir `kodama`).
            let frozen = ile.kodama_step(m, &mut lane.acts) || frozen;
            // Kuraoni qui sort, rentre, rugit, flaire ou crie ne bouge pas (voir `kuraoni`).
            let frozen = frozen || kuraoni::busy(m) || paille || fige;
            // Le mineur fantome frappe la roche (voir `amerique`).
            let frozen = frozen || m.skin == shared::usa::betes::MINEUR_FANTOME && ile.mineur_step(m, target.map(|(p, d)| (p.0, p.1, d)));
            if m.dead {
                return;
            }
            // Le kamaitachi souffle, bondit, glisse (voir `kamaitachi`).
            let kama = ile.kama_step(m, target.map(|(p, d)| (p.1, d)), speed, difficulty, &mut lane.paths, &mut lane.acts);
            // Sans joueur a chasser, l'oni s'en prend aux villageois (voir `tsukimono`).
            // G22 : Kuraoni chasse la creature qui l'a fache (voir `kuraoni`).
            let hunt = if m.kind == mk::KURAONI {
                m.hunt.and_then(|id| scene.body(id)).map(|b| (b.id, b.pos))
            } else if target.is_none() && fear.is_none() && m.seat.is_none() {
                ile.oni_hunt(m, &scene, day)
            } else {
                m.hunt = None;
                None
            };
            // Sans cible ni hoko, la charge s'arrete (SpearUseGoal.stop).
            let lancer = m.hand.is_some_and(|st| items::hoko(st.id).is_some());
            if target.is_none() || fear.is_some() || !lancer {
                m.spear = None;
            }
            if let Some((w, f)) = legende {
                (want, face) = (w, f);
            } else if let Some(from) = fear {
                let away = Vec3::new(m.pos.x - from.x, 0.0, m.pos.z - from.z).normalize_or_zero();
                // AvoidEntityGoal : 1,0, et 1,2 a moins de 7 blocs.
                want = away * speed * if from.distance(m.pos) < 7.0 { mk::pace(1.2) } else { 1.0 };
                face = Some(away);
                if mk::bone_kind(m.kind) {
                    m.fuse = 0.0;
                }
            } else if let Some(((pid, ppos, _, _), dist)) = target {
                let to = Vec3::new(ppos.x - m.pos.x, 0.0, ppos.z - m.pos.z);
                let flat = to.length();
                let dir = to.normalize_or_zero();
                face = Some(dir);
                match m.kind {
                    k if mk::bone_kind(k) && bushi::has_bow(m) => {
                        // Comme RangedBowAttackGoal : a 15 blocs, il tourne autour de sa cible (il change de sens trois
                        // fois sur dix par seconde), recule sous 11,25 blocs ; il bande l'arc une seconde, tire, puis
                        // attend une seconde en difficile, deux sinon.
                        let seen = m.unseen == 0;
                        const RANGE: f64 = 15.0;
                        if flat > RANGE || !seen {
                            want = steer(&ile.srv.world, m, *ppos, speed, difficulty, &mut ile.rng, &mut lane.paths);
                        } else {
                            m.phase_t -= DT;
                            if m.phase_t <= 0.0 {
                                m.phase_t = 1.0;
                                if ile.rng.d() < 0.3 {
                                    m.phase ^= 1;
                                }
                            }
                            let side = Vec3::new(dir.z, 0.0, -dir.x) * if m.phase == 0 { 1.0 } else { -1.0 };
                            let back = if flat < RANGE * 0.75 { -dir } else { Vec3::ZERO };
                            // Le pas de cote (MoveControl.strafe) : une entree de 0,5 et 0,5 sans le carre du but,
                            // soit 44,05 × attribut × 0,707.
                            let strafe = mk::attr(m.kind).map_or(speed * 0.5, |a| 44.05 * a * attr_k * 0.5f64.hypot(0.5));
                            let way = (back + side * 0.5).normalize_or_zero();
                            // Ou le pas de cote mene, il faut un sol ou marcher (MoveControl.isWalkable) ; sinon il avance
                            // vers sa cible.
                            let ahead = m.pos + way * 0.8;
                            let floor = ile.srv.world.get(cell(ahead - Vec3::Y * 0.5)).is_some_and(|(b, bm)| blocks::solid(b, bm));
                            let free = ile.srv.world.get(cell(ahead + Vec3::Y * 0.1)).is_some_and(|(b, bm)| !blocks::solid(b, bm));
                            want = if floor && free { way * strafe } else { dir * speed };
                        }
                        if seen && dist < RANGE {
                            // Il ne bande l'arc qu'une fois reposé (RangedBowAttackGoal : startUsingItem quand
                            // attackTime est ecoule).
                            if m.atk_cd <= 0.0 {
                                m.fuse += DT;
                            }
                            if m.fuse >= 1.0 && m.atk_cd <= 0.0 {
                                m.fuse = 0.0;
                                m.atk_cd = bushi::interval(m.kind, difficulty >= shared::rules::HARD);
                                // Vise le tiers de la hauteur, plus haut de loin, avec un jeu de 14 - 4 x difficulte.
                                let from = m.pos + Vec3::Y * 1.5;
                                let aim = shared::jet::vise(0, from, *ppos + Vec3::Y * 0.6, 32.0);
                                let spread = 0.0172275 * (14.0 - difficulty as f64 * 4.0).max(0.0);
                                let noise = Vec3::new(ile.rng.d() - ile.rng.d(), ile.rng.d() - ile.rng.d(), ile.rng.d() - ile.rng.d()) * spread;
                                // G35 : l'arc qu'il tient donne ses enchantements a la fleche (ProjectileUtil.getMobArrow) :
                                // Puissance ajoute 0,5 par niveau et 0,5, Frappe la pousse.
                                let bow = m.hand.map_or(shared::ench::Ench::NONE, |st| st.ench);
                                let base = bushi::arrow_base(&mut ile.rng, difficulty)
                                    + match bow.level(shared::ench::POWER) {
                                        0 => 0.0,
                                        l => 0.5 * l as f64 + 0.5,
                                    };
                                lane.acts.push(Act::Arrow(from, (aim + noise).normalize_or_zero() * 32.0, base, bushi::tip_of(m.kind), m.id, bow));
                            }
                        } else {
                            m.fuse = 0.0;
                        }
                    }
                    // La lanterne hantee marche sur sa cible tant que sa meche ne brule pas (voir `chochin`).
                    mk::BOMBYX => {
                        if !burning {
                            want = steer(&ile.srv.world, m, *ppos, speed, difficulty, &mut ile.rng, &mut lane.paths);
                        }
                    }
                    // Le wanyudo frappe au contact, ou tire ses salves (voir `wanyudo`).
                    mk::BRAISIER => want = ile.wanyudo_fight(m, *pid, *ppos, speed, difficulty, &mut lane.paths, &mut lane.acts),
                    // Le nuppeppo chasse en sautant (voir plus bas, `nuppe`).
                    mk::NUPPEPPO | mk::YOGAN_NUPPE => {}
                    // Le kamaitachi ne frappe pas : il souffle (voir `kama_step`).
                    mk::KAMAITACHI => {}
                    // Le yamauba jette ses fioles (voir `yamauba`).
                    mk::YAMAUBA => want = ile.yama_throw(m, *pid, *ppos, speed, difficulty, &mut lane.paths, &mut lane.acts),
                    // Le funayurei arme d'un yari le lance (voir `funayurei`).
                    mk::FUNAYUREI if m.hand.is_some_and(|st| st.id == items::YARI) => {
                        want = ile.funa_throw(m, *ppos, speed, difficulty, &mut lane.paths, &mut lane.acts);
                    }
                    // L'oni arme d'un hoko charge au lieu de frapper (voir `hoko::spear_step`).
                    _ if lancer => {
                        let mount = mounts.get(&m.id).copied();
                        want = hoko::spear_step(&ile.srv.world, m, *ppos, speed, mount, difficulty, &mut ile.rng, &mut lane.paths);
                    }
                    _ => {
                        // Le funayurei nage vers qui est dans l'eau.
                        // Le gashadokuro court sur sa proie (MeleeAttackGoal, 1,2).
                        // Kuraoni aussi (WardenAi, 1,2).
                        let speed = speed * mk::pace(goals.attack);
                        if m.kind == mk::FUNAYUREI {
                            want = ile.funa_move(m, *ppos, speed, &mut lane.paths);
                        } else if flat > (hw + 0.3).max(0.8) {
                            // (Au contact, il ne pousse pas plus loin.)
                            want = steer(&ile.srv.world, m, *ppos, speed, difficulty, &mut ile.rng, &mut lane.paths);
                        }
                        // La tsuchigumo et l'okami bondissent sur leur proie a 2 a 4 blocs (LeapAtTargetGoal, 0,4 bloc par tick).
                        if (mk::spider_kind(m.kind) || m.kind == mk::OKAMI) && m.on_ground && (2.0..4.0).contains(&flat) && ile.rng.range(0, 5) == 0 {
                            m.vel = dir * 5.5 + Vec3::new(m.vel.x, 0.0, m.vel.z) * 0.2 + Vec3::Y * 4.0;
                        }
                        let reach = (ppos.y - m.pos.y).abs() < 1.8 && flat < hw + 1.0;
                        if reach && m.atk_cd <= 0.0 && !kuraoni::busy(m) {
                            m.atk_cd = 1.0;
                            // Kuraoni frappe toutes les 18 ticks, et son coup repousse son cri (Warden.doHurtTarget).
                            if m.kind == mk::KURAONI {
                                m.atk_cd = 0.9;
                                m.kuraoni.sonic_rest = kuraoni::SONIC_REST;
                            }
                            let dmg = shared::mods::with_mob(m.skin, |d| d.damage as f64).filter(|d| *d > 0.0).unwrap_or_else(|| m.melee());
                            // L'arme tenue s'ajoute a son poing, et son tranchant.
                            let dmg = dmg + m.hand.map_or(0.0, |st| oni::weapon_bonus(&st));
                            // Le tsukimono qu'on exorcise frappe plus fort (force I).
                            let dmg = dmg + if m.tsuki.cure > 0 { tsukimono::CURE_STRENGTH } else { 0.0 };
                            lane.acts.push(Act::Hurt(*pid, dmg, dir * 7.0 + Vec3::Y * 4.5, m.id));
                        }
                    }
                }
            } else if let Some((vid, vpos)) = hunt {
                let (w, d) = ile.oni_hunt_step(m, vid, vpos, speed, difficulty, &mut lane.paths, &mut lane.acts);
                want = w;
                face = Some(d);
            // Le senzankō frappe se roule en boule au lieu de fuir (voir `senzanko`).
            } else if m.panic > 0.0 && !senzanko::rolls_instead(&ile.srv.world, m) {
                m.panic -= DT;
                m.baku.stop();
                m.kitsune.sleeping = false;
                m.kitsune.sitting = 0;
                let away = Vec3::new(m.pos.x - m.flee_from.x, 0.0, m.pos.z - m.flee_from.z).normalize_or_zero();
                // PanicGoal, au modificateur de chacun (le karakuri : CopperGolemAi, 1,5).
                want = away * speed * mk::pace(goals.panic);
            } else if let Some((w, f)) = pet {
                want = w;
                face = f;
            } else {
                // Comme Minecraft, par ordre : rejoindre un partenaire pret (a 8 blocs), suivre le joueur qui tient
                // sa nourriture (a 10 blocs, dans l'une ou l'autre main), suivre un parent (un petit, qui cherche dans
                // une boite de 8 blocs de cote et 4 de haut, et le suit entre 3 et 16 blocs), flaner.
                // Le yama-inoshishi, un monstre, s'accouple pourtant (Hoglin est un Animal).
                let tame_beast = !hostile || m.kind == mk::YAMA_INOSHISHI;
                let partner = if tame_beast && m.love > 0.0 && m.age >= 0.0 && m.can_mate() {
                    lovers
                        .iter()
                        .filter(|(id, kind, pos)| *id != m.id && mk::mates(*kind, m.espece()) && pos.distance(m.pos) < mk::MATE_RANGE)
                        .min_by(|a, b| a.2.distance(m.pos).total_cmp(&b.2.distance(m.pos)))
                        .map(|l| l.2)
                } else {
                    None
                };
                let lured = near.filter(|((pid, _, held, _), d)| {
                    let eats = |h: Option<shared::items::Id>| h.is_some_and(|h| mk::tempts(m.espece(), h));
                    // Seul le neko sauvage se laisse tenter, et a sa facon (voir `compagnons`).
                    tame_beast && *d < m.tempt_range() * appels.get(pid).copied().unwrap_or(1.0) && (eats(*held) || eats(offhands.get(pid).copied())) && (!mk::tamable(m.kind) || m.pet.tempted)
                });
                let parent = if tame_beast && m.age < 0.0 && !mk::tamable(m.kind) {
                    adults
                        .iter()
                        .filter(|(kind, pos)| *kind == m.espece() && (pos.x - m.pos.x).abs() <= 8.0 && (pos.z - m.pos.z).abs() <= 8.0 && (pos.y - m.pos.y).abs() <= 4.0)
                        .min_by(|a, b| a.1.distance(m.pos).total_cmp(&b.1.distance(m.pos)))
                        .map(|a| a.1)
                } else {
                    None
                };
                // L'usagi fuit ou va grignoter un daikon (voir `usagi`).
                let bunny = if m.kind == mk::USAGI && partner.is_none() && lured.is_none() { ile.usagi_step(m, &scene, &players, speed, &mut lane.paths, &mut lane.acts) } else { None };
                // Le yagi charge ou saute (voir `yagi`) ; un partenaire ou la nourriture tenue arretent sa charge.
                let goat = if m.kind == mk::YAGI { ile.yagi_step(m, &scene, &players, speed, &mut lane.paths, &mut lane.acts, partner.is_some() || lured.is_some()) } else { None };
                // L'umigame rentre pondre, cherche l'eau ou y file (voir `umigame`).
                let turtle = if m.kind == mk::UMIGAME { ile.umigame_step(m, speed, &mut lane.paths, partner.is_some() || lured.is_some()) } else { None };
                // Le panda mange, se couche, roule, eternue, fuit ou riposte (voir `panda`) ; le paresseux couche
                // ne suit pas le bambou tenu.
                let bear = if m.kind == mk::PANDA { ile.panda_step(m, &scene, &players, speed, &mut lane.paths, &mut lane.acts, partner.is_some() || (lured.is_some() && !m.panda_lying())) } else { None };
                // Le higuma defend ses oursons, se dresse et frappe (voir `higuma`).
                let ursa = if m.kind == mk::HIGUMA { ile.higuma_step(m, &scene, &players, speed, &mut lane.paths, &mut lane.acts) } else { None };
                // Le gama saute, ou va pondre son frai (voir `gama`).
                let frog = if m.kind == mk::GAMA { ile.gama_step(m, speed, &mut lane.paths, partner.is_some() || lured.is_some()) } else { None };
                // Le baku cherche, renifle et fouille la terre (voir `baku`).
                // Le senzankō se roule en boule face au danger, et perd ses ecailles (voir `senzanko`).
                let ball = if m.kind == mk::SENZANKO { ile.senzanko_step(m, &bodies) } else { None };
                // Le kitsune dort, fuit, chasse, cueille et ramasse (voir `kitsune`).
                let fox = if m.kind == mk::KITSUNE { ile.kitsune_step(m, &scene, speed, &mut lane.paths, &mut lane.acts, partner.is_some()) } else { None };
                // Le yamaneko chasse, approche qui tient du poisson sans bouger, fuit les autres (voir `yamaneko`).
                let wildcat = if m.kind == mk::YAMANEKO { ile.yamaneko_step(m, &scene, &players, &offhands, speed, &mut lane.paths, &mut lane.acts, partner.is_some()) } else { None };
                // L'oni va pietiner les oeufs d'umigame (voir `oni`).
                // Le funayurei retourne a l'eau de jour (avant les oeufs), va a la plage la nuit (apres) (voir `funayurei`).
                let raid = if m.kind == mk::FUNAYUREI && day { ile.funa_idle(m, speed, day, &mut lane.paths) } else { None };
                let raid = if raid.is_none() && mk::oni_kind(m.kind) { ile.oni_egg_step(m, speed, &mut lane.paths) } else { raid };
                let raid = if raid.is_none() && m.kind == mk::FUNAYUREI && !day { ile.funa_idle(m, speed, day, &mut lane.paths) } else { raid };
                // Le yōgan-gani qui grelotte retourne a la lave (voir `yogangani`).
                let lava = if m.kind == mk::YOGAN_GANI && partner.is_none() && lured.is_none() { ile.gani_seek(m, speed) } else { None };
                // Le yurei chasse la tama-mushi (voir `tamamushi`).
                let mite = if m.kind == mk::SHADE { ile.yurei_hunt(m, &scene, speed, &mut lane.paths, &mut lane.acts) } else { None };
                let snout = if m.kind == mk::BAKU { ile.baku_step(m, speed, &mut lane.paths, partner.is_some() || lured.is_some()) } else { None };
                match (partner, lured, parent) {
                    _ if raid.is_some() => (want, face) = raid.unwrap_or_default(),
                    _ if lava.is_some() => (want, face) = lava.unwrap_or_default(),
                    _ if mite.is_some() => (want, face) = mite.unwrap_or_default(),
                    _ if ball.is_some() => (want, face) = ball.unwrap_or_default(),
                    _ if snout.is_some() => (want, face) = snout.unwrap_or_default(),
                    _ if fox.is_some() => (want, face) = fox.unwrap_or_default(),
                    _ if wildcat.is_some() => (want, face) = wildcat.unwrap_or_default(),
                    _ if frog.is_some() => (want, face) = frog.unwrap_or_default(),
                    _ if ursa.is_some() => (want, face) = ursa.unwrap_or_default(),
                    _ if bear.is_some() => (want, face) = bear.unwrap_or_default(),
                    _ if goat.is_some() => (want, face) = goat.unwrap_or_default(),
                    _ if turtle.is_some() => (want, face) = turtle.unwrap_or_default(),
                    (None, None, _) if bunny.is_some() => (want, face) = bunny.unwrap_or_default(),
                    (Some(to), _, _) => {
                        let dir = Vec3::new(to.x - m.pos.x, 0.0, to.z - m.pos.z).normalize_or_zero();
                        face = Some(dir);
                        if to.distance(m.pos) > 1.5 {
                            want = dir * speed * mk::pace(goals.mate);
                        }
                    }
                    (None, Some(((_, ppos, _, _), d)), _) => {
                        let dir = Vec3::new(ppos.x - m.pos.x, 0.0, ppos.z - m.pos.z).normalize_or_zero();
                        face = Some(dir);
                        if d > 2.5 {
                            want = dir * speed * mk::pace(goals.tempt);
                        }
                    }
                    // En laisse lache, elle marche vers ce qui la tient (la laisse passe avant la promenade et le parent).
                    (None, None, _) if m.leash.toward.is_some() => {
                        let (to, pace) = m.leash.toward.unwrap_or((m.pos, 1.0));
                        (want, face) = laisse::follow(&ile.srv.world, m, to, pace, speed, difficulty, &mut ile.rng, &mut lane.paths);
                    }
                    (None, None, Some(to)) if m.leash.head.is_none() && (3.0..16.0).contains(&to.distance(m.pos)) => {
                        let dir = Vec3::new(to.x - m.pos.x, 0.0, to.z - m.pos.z).normalize_or_zero();
                        face = Some(dir);
                        want = dir * speed * mk::pace(goals.parent);
                    }
                    _ => want = m.wander * speed * mk::pace(goals.wander),
                }
            }

            // La monture l'emporte sur tout le reste.
            let reins = match lead {
                montures::Lead::Free => None,
                montures::Lead::Still => {
                    (want, face) = (Vec3::ZERO, None);
                    None
                }
                montures::Lead::Crazy(w) => {
                    (want, face) = (w, None);
                    None
                }
                montures::Lead::Aim(w, f) => {
                    (want, face) = (w, (f.length_squared() > 0.01).then_some(f));
                    None
                }
                montures::Lead::Reins { yaw, keys } => {
                    (want, face) = (Vec3::ZERO, None);
                    Some((yaw, keys))
                }
            };
            // La caravane des kamoshika passe avant la fuite, le tir, l'amour et la promenade (LlamaFollowCaravanGoal,
            // priorite 2), pas avant son cavalier.
            if let Some((to, pace)) = m.leash.trail.filter(|_| reins.is_none() && m.seat.is_none() && !matches!(lead, montures::Lead::Crazy(_))) {
                (want, face) = laisse::follow(&ile.srv.world, m, to, pace, speed, difficulty, &mut ile.rng, &mut lane.paths);
            }
            // Le cavalier d'une monture la mene : elle prend sa vitesse voulue, en part de la sienne.
            if let Some(&(v, _, _)) = mounts.get(&m.id).filter(|_| m.seat.is_some()) {
                let pace = if speed > 0.0 { want / speed } else { Vec3::ZERO };
                lane.acts.push(Act::Lead(v, pace, face));
            }
            // La charge au hoko frappe a chaque tick (KineticWeapon.damageEntities) ; on la voit.
            let charging = m.spear.as_ref().is_some_and(|s| s.using);
            if charging {
                lane.acts.push(Act::Charge(m.id));
            }
            if charging != m.shown_charge {
                m.shown_charge = charging;
                lane.acts.push(Act::Send(ServerMsg::MobState { id: m.id, state: charging as i16, metier: 0 }));
            }

            // Oni, samourais squelettes et kusare-uma brulent au soleil (isSunBurnTick) : de jour, a ciel ouvert, hors de
            // l'eau et de la pluie, une chance de (1 - 0,4) x 2 sur 30 par tick de prendre feu pour 8 s. Un kabuto les
            // abrite (et s'use de 0 ou 1 cran) ; le bajo abrite le kusare-uma (sunProtectionSlot).
            let head = [c[0], (m.pos.y + h * 0.85).floor() as i32, c[2]];
            if day && !shared::terre::fige(ile.srv.dim) && !m.de_pays() && matches!(m.kind, mk::ZOMBIE | mk::FUNAYUREI | mk::TSUKIMONO | mk::SKELETON | mk::YUKI_BUSHI | mk::DORO_BUSHI | mk::KUSARE_UMA) && ile.precip_at(c) != crate::meteo::Precip::Rain && ile.srv.world.get(head).is_none_or(|(b, _)| b != WATER) {
                if ile.top_solid(c[0], c[2]).is_none_or(|top| top < head[1]) && ile.rng.d() * 30.0 < 1.2 {
                    if m.kind == mk::KUSARE_UMA {
                        if montures::armor_tier(&ile.srv.world, m.id) == 0 {
                            m.fire = m.fire.max(160);
                        }
                    } else if let Some(st) = m.head.as_mut() {
                        let wear = ile.rng.range(0, 2) as u16;
                        if items::max_dur(st.id) > 0 {
                            if st.dur <= wear {
                                m.head = None;
                            } else {
                                st.dur -= wear;
                            }
                        }
                    } else {
                        m.fire = m.fire.max(160);
                    }
                }
            }
            // Ceux qui ont le droit de ramasser prennent ce qu'ils touchent (voir `oni`).
            ile.monster_pick_up(m, &mut lane.acts);
            // G22 : le villageois, le karakuri et le peuple sanglier poussent les portes (voir `tobira`).
            if tobira::opener(m.kind) {
                ile.door_open_step(m);
            }
            // L'oni qui en a le droit enfonce les portes en bois de son chemin (voir `oni`).
            if matches!(m.kind, mk::SANZOKU | mk::GAKI) {
                ile.oni_door_step(m);
            }
            if mk::oni_kind(m.kind) {
                ile.oni_door_step(m);
                // Le suna-oni redevient oni sous l'eau (voir `oni`).
                if !m.de_pays() {
                    ile.oni_drown_step(m, &mut lane.acts);
                }
            }
            // Le yurei craint l'eau (1 point par demi-seconde dans l'eau ou sous la pluie) et s'enfuit en se teleportant ;
            // de jour, au soleil, il oublie sa proie et s'eclipse de meme.
            // Le wanyudo aussi craint l'eau et la pluie (isSensitiveToWater).
            if matches!(m.kind, mk::SHADE | mk::BRAISIER | mk::YOGAN_GANI) {
                let wet = ile.srv.world.water(head) || ile.srv.world.water(c) || ile.precip_at(head) == crate::meteo::Precip::Rain;
                if wet && m.hurt_cd <= 0.0 {
                    m.hp -= 1.0;
                    m.hurt_cd = 0.5;
                    lane.acts.push(Act::Send(ServerMsg::MobHurt { id: m.id }));
                    if m.kind == mk::SHADE {
                        ile.shade_blink(m);
                    }
                } else if m.kind == mk::SHADE && day && ile.top_solid(c[0], c[2]).is_none_or(|top| top < head[1]) && ile.rng.d() * 30.0 < 1.2 && m.tp_cd <= 0.0 && m.yurei.held >= 600 {
                    m.target = None;
                    ile.shade_blink(m);
                }
            }

            // Le nuppeppo ne va que par bonds, et frappe qui le touche (voir `nuppe`).
            if mk::nuppe_kind(m.kind) && reins.is_none() && m.seat.is_none() && m.hp > 0.0 {
                let prey = m.target.and_then(|t| players.iter().find(|p| p.0 == t)).map(|p| (p.0, p.1));
                ile.nuppe_hop(m, prey, &mut want, &mut face, &mut lane.acts);
            }
            // L'usagi ne va que par bonds.
            if m.kind == mk::USAGI && reins.is_none() && m.seat.is_none() {
                let panic = m.panic > 0.0;
                ile.usagi_hop(m, &mut want, panic);
            }
            if let Some(w) = kama {
                want = w;
            }
            // La lanterne hantee qui brule, le yurei qu'on fixe ne bougent plus.
            if burning || frozen || shared::kyojin::mindless(m.kind) {
                want = Vec3::ZERO;
            }
            // Le wara-ningyo immobile ne bouge meme pas sous les coups (Mannequin.isImmobile).
            if m.kind == mk::WARA_NINGYO && m.kazari.as_ref().is_some_and(|d| d.immovable) {
                (m.vel.x, m.vel.z) = (0.0, 0.0);
            }
            // Physique.
            let mi = [c[0], (m.pos.y + h * 0.5).floor() as i32, c[2]];
            let body = match ile.srv.world.liquid(mi).map(|x| x.0).unwrap_or(AIR) {
                // Un liquide compte a sa vraie hauteur.
                b if shared::liquide::liquide(b) => ile.srv.world.bain([m.pos.x, m.pos.y + h * 0.5, m.pos.z]).unwrap_or(AIR),
                b => b,
            };
            let k = (8.0 * DT).min(1.0);
            // Le courant les emporte comme les joueurs : 0,014 bloc par tick a chaque tick, sous le frein de l'eau
            // (0,8 par tick), soit 0,07 bloc par tick de plus vers l'aval (Entity.updateFluidHeightAndDoFluidPushing).
            if body == WATER || ile.srv.world.water(cell(m.pos + Vec3::Y * 0.1)) {
                let flow = shared::physics::fluid_flow(&ile.srv.world, c[0], (m.pos.y + 0.1).floor() as i32, c[2]);
                want += Vec3::new(flow.x, 0.0, flow.z) * (0.014 / 0.2 * 20.0);
            }
            if reins.is_none() {
                m.vel.x += (want.x - m.vel.x) * k;
                m.vel.z += (want.z - m.vel.z) * k;
                // Le rakuda assis (ou qui s'assied, se releve) ne glisse pas (Camel.travel).
                if m.on_ground && montures::settled(m) {
                    (m.vel.x, m.vel.z) = (0.0, 0.0);
                }
                // Les pieds dans l'eau, le funayurei qui veut monter nage encore (il se hisse ainsi sur la rive).
                let wading = ile.srv.world.water(cell(m.pos + Vec3::Y * 0.1));
                if wading && m.kind == mk::FUNAYUREI && want.y > 1e-6 {
                    m.vel.y += (want.y - m.vel.y) * k;
                } else if body == WATER && m.kind == mk::UMIGAME {
                    // L'umigame nage ou elle veut : elle ne remonte pas, et coule doucement quand elle flane.
                    let goal = if want.y.abs() > 1e-6 { want.y } else { -0.4 };
                    m.vel.y += (goal - m.vel.y) * k;
                } else if body == WATER && m.kind == mk::HONE_UMA {
                    // Le hone-uma n'a pas de quoi nager (aucun FloatGoal) : il coule et marche au fond.
                    m.vel.y = m.vel.y * 0.8 - 0.1;
                } else if body == WATER && mk::oni_kind(m.kind) {
                    // Les oni non plus (Zombie n'a pas de FloatGoal) : ils coulent ; le funayurei nage ou il veut.
                    if m.kind == mk::FUNAYUREI && want.y.abs() > 1e-6 {
                        m.vel.y += (want.y - m.vel.y) * k;
                    } else {
                        m.vel.y = m.vel.y * 0.8 - 0.1;
                    }
                } else if matches!(body, WATER | shared::liquide::BRUT) {
                    m.vel.y = (m.vel.y + 14.0 * DT).min(2.0);
                } else if body == LAVA && m.kind == mk::YOGAN_GANI {
                    // Le yōgan-gani remonte a la surface de la lave (Strider.floatStrider : 0,5 de son elan, plus 0,05).
                    m.vel.y = m.vel.y * 0.5 + 1.0;
                } else if body == LAVA && m.kind == mk::YOGAN_NUPPE {
                    // Le yogan-nuppeppo nage dans la lave : il s'y hisse, quatre ticks sur cinq (FloatGoal, jumpInLiquid).
                    if ile.rng.d() < 0.8 {
                        m.vel.y = 4.4 + m.size.max(1) as f64;
                    } else {
                        m.vel.y = (m.vel.y - shared::physics::G * DT).max(-50.0);
                    }
                } else {
                    m.vel.y = kusuri::fall(m, m.vel.y);
                }
            }
            // Les colonnes de bulles portent les creatures comme les joueurs (Entity.onInsideBubbleColumn : 0,06 par
            // tick vers le haut, 0,03 vers le bas ; au sommet, sous l'air, onAboveBubbleColumn qui jette hors de l'eau).
            if reins.is_none() && m.seat.is_none() {
                let at = [c[0], (m.pos.y + 0.1).floor() as i32, c[2]];
                if let Some(up) = ile.srv.world.get(at).and_then(|(b, bm)| shared::awa::column(b, bm)) {
                    let top = ile.srv.world.get([at[0], at[1] + 1, at[2]]).is_some_and(|(b, _)| b == AIR);
                    let goal = shared::awa::push(up, top) as f64;
                    m.vel.y = if up { (m.vel.y + 2.0).min(goal) } else { (m.vel.y - 0.6).max(goal) };
                }
            }
            // Le wanyudo et le gaki ne craignent pas la lave.
            if body == LAVA && !kusuri::fireproof(m) {
                m.burn_t += DT * 4.0;
                m.hp -= 6.0 * DT;
            }
            // Les pieds dans un kama : l'eau eteint, la lave brule.
            if let Some((_, km)) = ile.in_kama(m.pos) {
                if crate::chaudron::kama_kind(km) == crate::chaudron::KAMA_LAVA && !kusuri::fireproof(m) {
                    m.burn_t += DT * 4.0;
                    m.hp -= 6.0 * DT;
                } else {
                    m.fire = 0;
                }
            }
            // Le cactus pique : un point par demi-seconde.
            if ile.touches_cactus(m.pos, hw, h) {
                m.hp -= 2.0 * DT;
            }
            // Les epines du kokemomo : de meme, a qui y bouge, sauf l'abeille ; elles le retiennent (0,8 du pas).
            if m.kind != mk::BEE && ile.in_thorns(m.pos, hw, h) {
                m.vel.x *= 0.8;
                m.vel.z *= 0.8;
                if m.vel.x.abs().max(m.vel.z.abs()) * DT >= 0.003 {
                    m.hp -= 2.0 * DT;
                }
            }
            // Dans le feu : un point par demi-seconde (le wanyudo, esprit de feu, n'en souffre pas).
            let feet = ile.srv.world.get(c).map_or(AIR, |x| x.0);
            let au_feu = body == FIRE || feet == FIRE || ile.srv.world.petrole_en_feu(m.pos.into(), h);
            if au_feu && !kusuri::fireproof(m) {
                m.hp -= 2.0 * DT;
                // Le yurei s'en echappe neuf fois sur dix.
                if m.kind == mk::SHADE && m.hp > 0.0 && m.tp_cd <= 0.0 && ile.rng.range(0, 10) != 0 {
                    ile.shade_blink(m);
                }
            }
            // La roche ardente brule qui y marche (MagmaBlock.stepOn) : un point par demi-seconde, sauf aux creatures du
            // feu et a qui porte des bottes de Semelle de givre.
            let floor = ile.srv.world.get([c[0], (m.pos.y - 0.5).floor() as i32, c[2]]).map_or(AIR, |x| x.0);
            if floor == shared::awa::ARDENT && m.on_ground && !kusuri::fireproof(m) && m.wear[2].is_none_or(|st| st.ench.level(shared::ench::FROST_WALKER) == 0) {
                m.hp -= 2.0 * DT;
            }
            // En feu (Aura de feu, Flamme) : un point par seconde ; l'eau et la pluie l'eteignent.
            if m.fire > 0 {
                m.fire -= 1;
                if body == WATER || ile.precip_at(c) == crate::meteo::Precip::Rain {
                    m.fire = 0;
                } else if m.fire % 20 == 0 && !kusuri::fireproof(m) {
                    // Le feu blesse l'io-mochi meme plein (voir `iomochi`).
                    let d = if iomochi::armored(m) { 1.0 } else { taken(m, 1.0) };
                    m.hp -= d;
                    lane.acts.push(Act::Send(ServerMsg::MobHurt { id: m.id }));
                    // Le yurei que le feu blesse s'eclipse neuf fois sur dix.
                    if m.kind == mk::SHADE && m.hp > 0.0 && ile.rng.range(0, 10) != 0 {
                        ile.shade_blink(m);
                    }
                }
            }
            // Les joueurs la voient en flammes tant qu'elle brule (feu, lave, Aura de feu).
            let lit = (m.fire > 0 || au_feu || body == LAVA) && !kusuri::fireproof(m);
            if lit != m.fire_shown {
                m.fire_shown = lit;
                lane.acts.push(Act::Send(ServerMsg::MobFire { id: m.id, on: lit }));
            }
            // La neige poudreuse : le froid, le feu eteint (voir `konayuki`) ; qui n'y a pas le pied leger s'y enfonce
            // lentement, a petits pas, sans elan (makeStuckInBlock 0,9 ; 2,35 blocs par seconde vers le bas).
            let walker = shared::kori::light_foot(m.kind) || shared::kori::boots_walk(m.wear[2]);
            if ile.powder_step(m, hw, h, &mut lane.acts) && !walker && reins.is_none() && m.seat.is_none() {
                let keep = if m.on_ground { 0.42 } else { 0.08 };
                (m.vel.x, m.vel.z) = (m.vel.x * keep, m.vel.z * keep);
                m.vel.y = -2.35;
            }
            // La toile retient (CobwebBlock.entityInside, makeStuckInBlock 0,25 et 0,05) : sans elan, chaque pas ne
            // vaut que le quart de la poussee, et l'on y tombe a 0,08 bloc par seconde ; les tsuchigumo y courent.
            if !mk::spider_kind(m.kind) && reins.is_none() && m.seat.is_none() && ile.touches_block(m.pos, hw, h, COBWEB) {
                let keep = if m.on_ground { 0.25 * 0.454 } else { 0.25 * 0.09 };
                (m.vel.x, m.vel.z) = (m.vel.x * keep, m.vel.z * keep);
                m.vel.y = if m.vel.y > 0.0 { m.vel.y * 0.05 } else { -0.08 };
            }
            let before = m.pos;
            // La grue retombe doucement en battant des ailes, le wanyudo en flottant (sa chute ralentit de 40 % par tick).
            if matches!(m.kind, mk::CHICKEN | mk::BRAISIER) && !m.on_ground && m.vel.y < 0.0 {
                m.vel.y *= 0.6;
            }
            let r = if m.seat.is_some() {
                // Assise dans un vehicule : elle le suit (voir `bateau::tick_seats`).
                m.vel = Vec3::ZERO;
                shared::physics::d::MoveResult { on_ground: true, hit_wall: false }
            } else if let Some((yaw, keys)) = reins {
                // Menee : son cavalier la dirige (voir `montures::ridden_step`).
                let (on_ground, hit_wall, landed) = montures::ridden_step(&ile.srv.world, m, yaw, keys, body == WATER);
                if let Some((fall, floor)) = landed {
                    lane.acts.push(Act::MountFall(m.id, fall, montures::fall_modifier(floor)));
                }
                shared::physics::d::MoveResult { on_ground, hit_wall }
            } else {
                // L'equide gravit un bloc entier sans sauter, le rakuda un bloc et demi.
                let step = match m.kind {
                    k if mk::camel_kind(k) => 1.5,
                    // Le karakuri aussi monte un bloc entier d'un pas.
                    k if mk::equine(k) || k == mk::KARAKURI => 1.0,
                    _ => shared::physics::STEP,
                };
                if walker {
                    move_body(&shared::physics::PowderWalker(&ile.srv.world), &mut m.pos, &mut m.vel, hw, h, step, DT)
                } else {
                    move_body(&ile.srv.world, &mut m.pos, &mut m.vel, hw, h, step, DT)
                }
            };
            // La lave porte le yōgan-gani (voir `yogangani`).
            let r = if m.kind == mk::YOGAN_GANI && m.seat.is_none() && yogangani::stand(&ile.srv.world, m) { shared::physics::d::MoveResult { on_ground: true, hit_wall: r.hit_wall } } else { r };
            // Qui se pose sur des oeufs d'umigame, ou s'y tient, peut en ecraser un.
            if r.on_ground && m.kind != mk::UMIGAME && m.seat.is_none() {
                let under = cell(m.pos + Vec3::Y * 0.05);
                if ile.srv.world.get(under).is_some_and(|(b, _)| b == UMIGAME_TAMAGO) {
                    ile.step_on_eggs(under, !m.on_ground, false);
                }
            }
            m.on_ground = r.on_ground;
            if mk::spider_kind(m.kind) && r.hit_wall && want.length_squared() > 0.01 {
                // La tsuchigumo grimpe aux murs (0,2 bloc par tick).
                m.vel.y = 4.0;
            } else if m.on_ground && want.length_squared() > 0.01 && (r.hit_wall || m.leap) {
                // De quoi franchir un bloc, et pas plus.
                m.vel.y = BOND;
            } else if (body == WATER || ile.srv.world.water(cell(m.pos + Vec3::Y * 0.1))) && r.hit_wall && want.length_squared() > 0.01 && !overlaps(&ile.srv.world, m.pos + Vec3::new(want.x, 0.0, want.z).normalize_or_zero() * 0.1 + Vec3::Y * 0.6, hw, h) {
                // Dans l'eau, contre un bord qu'il peut franchir, il s'en hisse.
                m.vel.y = BOND;
            }
            // Coincee : elle veut avancer mais ne bouge pas.
            let moved = Vec3::new(m.pos.x - before.x, 0.0, m.pos.z - before.z).length();
            // Ses pas font vibrer, sauf sur de la fourrure ou un mosen ; sur un mimi-goke ou un sakebi-goke, il
            // les eveille (voir `sasayaki`).
            if m.on_ground && m.seat.is_none() && !mk::vehicle(m.kind) {
                m.stride += moved;
                let under = cell(m.pos - Vec3::Y * 0.2);
                let ub = ile.srv.world.get(under).map_or(AIR, |x| x.0);
                if m.stride >= 1.0 / 0.6 {
                    m.stride = 0.0;
                    // Kuraoni ne fait pas de bruit (Warden.dampensVibrations).
                    if !shared::sasayaki::dampens(ub) && m.kind != mk::KURAONI {
                        ile.vibrate(m.pos, shared::sasayaki::STEP, Some(crate::sasayaki::Who::Mob(m.id)));
                    }
                }
                if shared::sasayaki::is_sensor(ub) {
                    ile.step_on_sasayaki(under, crate::sasayaki::Who::Mob(m.id));
                }
            }
            if want.length_squared() > 0.01 && moved < want.length() * DT * 0.2 {
                m.stuck += DT;
            } else {
                m.stuck = 0.0;
            }
            if let Some(dir) = face.or((want.length_squared() > 0.01).then(|| want.normalize())) {
                m.yaw = dir.x.atan2(dir.z);
            }

            }

            // Vie des animaux : grandir, pondre.
            if !hostile {
                m.love -= DT;
                // Un villageois qui s'egare reprend le chemin de sa maison.
                if m.kind == mk::VILLAGER && m.pos.distance(m.home) > 14.0 {
                    m.wander = Vec3::new(m.home.x - m.pos.x, 0.0, m.home.z - m.pos.z).normalize_or_zero();
                    m.timer = m.timer.max(2.0);
                }
                // Le tanuki broute (EatBlockGoal) : une chance sur 1000 par tick, sur 50 pour un petit. Il mange
                // l'herbe haute a ses pieds, sinon l'herbe du sol (qui redevient terre, si la regle des degats des
                // creatures le permet). Sa fourrure, elle, repousse en quatre mois (voir `portees`).
                if m.kind == mk::SHEEP && ile.rng.range(0, if m.age < 0.0 { 50 } else { 1000 }) == 0 {
                    let feet = cell(m.pos + Vec3::Y * 0.1);
                    let under = cell(m.pos - Vec3::Y * 0.5);
                    let tall = ile.srv.world.get(feet).is_some_and(|x| x.0 == TALLGRASS);
                    let lawn = ile.srv.world.get(under).is_some_and(|x| x.0 == GRASS);
                    if tall || lawn {
                        if ile.srv.game.on(shared::gamerules::MOB_GRIEFING) {
                            if tall {
                                ile.poser(feet, AIR, 0);
                            } else {
                                ile.poser(under, DIRT, 0);
                            }
                        }
                    }
                }
                // La chevre mange le kuzu qu'elle touche, et rien d'autre ne l'arrete (lot V7 des USA).
                if m.kind == mk::YAGI && ile.rng.range(0, 120) == 0 && ile.srv.game.on(shared::gamerules::MOB_GRIEFING) {
                    let p = cell(m.pos + Vec3::Y * 0.1);
                    let vu = [[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1]].iter().flat_map(|d| [0, 1].map(|h| [p[0] + d[0], p[1] + h, p[2] + d[1]])).find(|q| ile.srv.world.get(*q).is_some_and(|x| x.0 == shared::apport::KUZU));
                    if let Some(q) = vu {
                        ile.poser(q, AIR, 0);
                        m.hp = (m.hp + 1.0).min(m.max_hp());
                    }
                }
                m.lock_cd = (m.lock_cd - DT).max(0.0);
                if m.age < 0.0 && !m.age_lock {
                    m.age += std::mem::take(&mut m.vie.du);
                    if m.age >= 0.0 {
                        lane.acts.push(Act::Send(Server::mob_msg(m)));
                        // La petite umigame qui grandit laisse une ecaille.
                        if m.kind == mk::UMIGAME && ile.srv.game.on(shared::gamerules::MOB_DROPS) {
                            lane.acts.push(Act::Drop(m.pos + Vec3::Y * 0.2, Stack::new(items::UMIGAME_UROKO, 1)));
                        }
                    }
                }
                if m.kind == mk::CHICKEN && m.age >= 0.0 && !m.jockey {
                    // (`egg` compte en pontes, d'un jour chacune ou presque ; voir `portees`.)
                    if m.egg <= 0.0 {
                        m.egg = 0.7 + ile.rng.d() * 0.6;
                        // G9 : l'oeuf de son climat (ChickenVariant : blanc, brun, bleu).
                        lane.acts.push(Act::Drop(m.pos + Vec3::Y * 0.3, Stack::new(climat::egg_of(m.pet.variant), 1)));
                        lane.acts.push(Act::Send(ServerMsg::Sound { pos: cell(m.pos), kind: shared::proto::sound::BETE, pitch: shared::proto::sound::BETE_GRUE_POND }));
                    }
                }
            }

            // L'armure d'okami s'est fendue un peu plus, ou brisee.
            if let Some(e) = m.yoroi_event.take() {
                ile.sound(cell(m.pos), shared::proto::sound::YOROI, e);
            }
            // La couleur et la tonte d'un tanuki ; `pet.shown` lui sert, comme aux compagnons.
            let scared = ile.panda_scared(m);
            let fleece = m.fleece_state().filter(|s| *s != m.pet.shown).inspect(|s| m.pet.shown = *s);
            if let Some(state) = compagnons::state_change(m).or_else(|| montures::state_change(m, &ile.srv.world)).or_else(|| karakuri::state_change(m)).or_else(|| mer::state_change(m)).or_else(|| yagi::state_change(m)).or_else(|| umigame::state_change(m)).or_else(|| panda::state_change(m, scared)).or_else(|| higuma::state_change(m)).or_else(|| gama::state_change(m)).or_else(|| climat::state_change(m)).or_else(|| ittan::state_change(m)).or_else(|| kumo::state_change(m)).or_else(|| komori::state_change(m)).or_else(|| koke::state_change(m)).or_else(|| baku::state_change(m)).or_else(|| senzanko::state_change(m)).or_else(|| kitsune::state_change(m)).or_else(|| mejiro::state_change(m)).or_else(|| osanshouo::state_change(m)).or_else(|| nuppe::state_change(m)).or_else(|| okubi::state_change(m)).or_else(|| wanyudo::state_change(m)).or_else(|| sazae::state_change(m)).or_else(|| orochi::state_change(m)).or_else(|| kuraoni::state_change(m)).or(fleece) {
                lane.acts.push(Act::Send(ServerMsg::MobState { id: m.id, state, metier: 0 }));
            }
            let gear = (m.hand.map_or(0, |st| st.id), m.head.map_or(0, |st| st.id), m.wear.map(|w| w.map_or(0, |st| st.id)));
            if gear != m.shown_gear {
                m.shown_gear = gear;
                lane.acts.push(Act::Send(ServerMsg::MobGear { id: m.id, hand: gear.0, head: gear.1, wear: gear.2 }));
            }
            trims_change(m, &mut lane.acts);
            let bajo = ile.srv.world.cargo.get(&m.id).and_then(|s| s.get(montures::ARMOR_SLOT)).copied().flatten();
            tints_change(m, bajo, &mut lane.acts);
            // Ses effets agissent et s'usent (voir `kusuri`).
            ile.kusuri_step(m, &mut lane.acts);
            if m.hp <= 0.0 && kodama::invulnerable(m) {
                m.hp = m.max_hp();
            }
            // Un coup recu fait vibrer (ENTITY_DAMAGE), au nom de qui l'a porte s'il est connu.
            if std::mem::take(&mut m.shaken) {
                // Sous Mushi-tsuki, une blessure sur dix lache un ou deux ishi-mushi (voir `kusuri`).
                if m.fx.has(shared::effects::INFESTED) && ile.rng.d() < 0.1 {
                    lane.acts.push(Act::Infested(m.pos + Vec3::Y * m.dims().1 / 2.0, m.yaw));
                }
                let who = m.slayer.map_or(crate::sasayaki::Who::Mob(m.id), |s| crate::sasayaki::Who::Player(s.0));
                ile.vibrate(m.pos, shared::sasayaki::DAMAGE, Some(who));
            }
            if m.hp <= 0.0 && !ryujin::dying(m) {
                m.dead = true;
                // Charge de vent, Tissage, Suintement : ce que laisse sa mort (voir `kusuri`).
                if let Some(d) = kusuri::DeathFx::of(&m.fx, m.pos, m.dims().1, false) {
                    lane.acts.push(Act::DeathFx(Box::new(d)));
                }
                if m.kind != mk::KURAONI {
                    ile.vibrate(m.pos, shared::sasayaki::DIE, Some(crate::sasayaki::Who::Mob(m.id)));
                }
                if m.tame() {
                    ile.pet_died(m);
                }
                lane.wyrm_dead |= m.kind == mk::WYRM;
                if mk::nuppe_kind(m.kind) && m.size > 1 {
                    lane.acts.push(Act::Split(m.kind, m.pos, m.size, m.target));
                }
                // Le gros io-mochi qui n'a pas saute laisse deux petits (voir `iomochi`).
                if m.kind == mk::IO_MOCHI && m.age >= 0.0 && !m.io.blown {
                    lane.acts.push(Act::Bud(m.pos));
                }
                let dead = (ile.srv.dim, m.kind, m.skin, m.pos);
                if shared::usa::faune::boss(m.skin) {
                    let (e, at) = (m.skin, m.pos);
                    ile.plus(move |s| s.boss_vaincu(e, at));
                }
                ile.plus(move |s| s.mod_deaths.push(dead));
                // Le couteau de chasse depece : deux rangs de butin de plus sur une bete.
                let depece = !mk::hostile(m.espece()) && m.slayer.is_some_and(|s| ile.srv.clients.get(&s.0).is_some_and(|c| c.held() == Some(shared::apport::COUTEAU)));
                let looting = m.slayer.map_or(0, |s| s.1 as i32) + if depece { 2 } else { 0 };
                let drops = ile.srv.game.on(shared::gamerules::MOB_DROPS);
                if m.beheaded && drops {
                    if let Some(h) = shared::dokuro::head_of(m.kind) {
                        lane.acts.push(Act::Drop(m.pos + Vec3::Y * 0.4, Stack::new(h as shared::items::Id, 1)));
                    }
                }
                // Une rekōdo : celle d'un chōchin tue d'une fleche, « Namida », « Yōgan-dori » (voir `chikuonki`).
                if drops {
                    use shared::chikuonki as ck;
                    let disc = match m.record {
                        1 => Some(ile.rng.range(0, ck::STRUCK_BY_ARROW as i32) as usize),
                        2 => Some(ck::NAMIDA),
                        _ => m.seat.filter(|s| hens.contains(s)).map(|_| ck::YOGAN_DORI),
                    };
                    if let Some(k) = disc {
                        lane.acts.push(Act::Drop(m.pos + Vec3::Y * 0.4, Stack::new(ck::id(k), 1)));
                    }
                }
                if let Some((who, _)) = m.slayer {
                    // Le carnet du tueur : une creature de plus, et laquelle.
                    let kind = m.espece();
                    if kind == shared::usa::betes::BISON {
                        let at = m.pos;
                        ile.plus(move |s| s.bison_tue(who, at));
                    }
                    // Une bete sauvage de moins dans la region (voir `gibier`) ; celles d'un eleveur ou d'un maitre n'en sont pas.
                    if crate::naissance::is_creature(m.kind) && !m.pet.kept && m.ferme.as_deref().is_none_or(|f| !f.tenue) {
                        let at = m.pos;
                        ile.plus(move |s| s.gibier_tue(who, kind, at));
                    }
                    ile.plus(move |s| {
                        if let Some(c) = s.clients.get_mut(&who) {
                            c.kiroku.add(shared::kiroku::MOB_KILLS, 1);
                            c.kiroku.mob(kind, false);
                        }
                    });
                    lane.acts.push(Act::Support(m.id, who));
                    lane.acts.push(Act::Slain(who, m.espece(), m.pos, m.kind == mk::NOBUSHI && m.nob.captain));
                    if m.kind == mk::VILLAGER {
                        lane.acts.push(Act::Murdered(m.pos, who));
                    }
                }
                if let Some((who, _)) = m.slayer.filter(|_| drops) {
                    // Comme Minecraft : un monstre rapporte 5 points (le wanyudo, comme le blaze, 10), un animal 1 a
                    // 3, un petit rien.
                    let xp = match m.kind {
                        // Le Ryujin seme la sienne en mourant (voir `ryujin`).
                        mk::WYRM => 0,
                        mk::BRAISIER | mk::KAMAITACHI | mk::SHACHIHOKO | mk::O_SHACHIHOKO | mk::ONMYOJI => 10,
                        // Le shikigami : 3, et son tanto (1 a 3).
                        mk::SHIKIGAMI => 3 + ile.rng.range(1, 4) as u32,
                        mk::USHI_ONI => 20,
                        mk::OROCHI => 50,
                        // Le kesaran ne rapporte rien.
                        mk::KESARAN => 0,
                        // Le Nio non plus.
                        mk::NIO | mk::YUKI_DARUMA => 0,
                        // La poule d'un jockey : 10. Le nuppeppo : sa taille.
                        mk::CHICKEN if m.jockey => 10,
                        mk::NUPPEPPO | mk::YOGAN_NUPPE => m.size.max(1) as u32,
                        // L'io-mochi : 1 a 2, le petit rien.
                        mk::IO_MOCHI if m.age < 0.0 => 0,
                        mk::IO_MOCHI => ile.rng.range(1, 3) as u32,
                        // Le petit oni : deux fois et demie l'adulte.
                        k if (mk::oni_kind(k) || k == mk::GAKI) && m.age < 0.0 => 12,
                        // Les petits sangliers de Yomi : rien.
                        k if inoshishi::boar(k) && m.age < 0.0 => 0,
                        // L'inoshishi-musha : 20.
                        mk::INOSHISHI_MUSHA => 20,
                        // La tama-mushi : 3.
                        mk::TAMA_MUSHI => 3,
                        k if mk::hostile(k) => 5,
                        _ if m.age < 0.0 => 0,
                        _ => ile.rng.range(1, 4) as u32,
                    };
                    let _ = who;
                    // Chaque piece d'equipement de naissance rapporte 1 a 3 points de plus (Mob.getExperienceReward).
                    let natural = (0..5).filter(|k| m.gear(*k).is_some() && m.loot.picked & (1 << k) == 0).count();
                    let xp = if xp > 0 { xp + (0..natural).map(|_| ile.rng.range(1, 4) as u32).sum::<u32>() } else { xp };
                    let at = m.pos;
                    ile.plus(move |s| s.xp_due.push((at, xp)));
                }
                // Une vraie bete laisse ce que donne son poids, et le Butin n'y ajoute rien (voir `depouille`).
                let srv = ile.srv;
                let pesee = m.slayer.filter(|_| drops && srv.vrai_vivant()).and_then(|s| Some((s.0, srv.clients.get(&s.0)?)));
                let pesee = pesee.and_then(|(who, c)| Some((who, crate::depouille::de(m, c, &mut ile.rng)?)));
                let au_poids = pesee.is_some();
                let stacks = match pesee {
                    Some((who, (l, sans_lame))) => {
                        if sans_lame {
                            ile.plus(move |s| s.il_faut_une_lame(who));
                        }
                        l
                    }
                    None => ile.death_loot(m, looting, drops, mounts.get(&m.id).map(|x| x.1), &mut lane.acts),
                };
                // Ce que tenait ou portait la creature tombe une fois sur 12 environ quand un joueur l'abat (8,5 %, et
                // 1 % par niveau de Butin), bien use (Mob.dropCustomDeathLoot).
                // Ce qu'un karakuri porte tombe toujours, intact.
                if m.kind == mk::KARAKURI && drops {
                    if let Some(st) = m.hand.take() {
                        lane.acts.push(Act::Drop(m.pos + Vec3::Y * 0.4, st));
                    }
                    // G22 : le lycoris de son antenne aussi (setGuaranteedDrop).
                    if std::mem::take(&mut m.karakuri.flower) {
                        lane.acts.push(Act::Drop(m.pos + Vec3::Y * 0.9, Stack::new(blocks::FLOWER as shared::items::Id, 1)));
                    }
                }
                // Le bloc qu'emportait le yurei tombe toujours.
                if m.kind == mk::SHADE && drops {
                    if let Some(st) = m.hand.take() {
                        lane.acts.push(Act::Drop(m.pos + Vec3::Y * 0.4, st));
                    }
                }
                // L'or que gardait un inoshishi-bito tombe toujours ; son arme reprend sa main s'il admirait.
                if mk::piglin_kind(m.kind) {
                    for st in inoshishibito::death_drops(m).into_iter().filter(|_| drops) {
                        lane.acts.push(Act::Drop(m.pos + Vec3::Y * 0.4, st));
                    }
                }
                // L'armure d'un okami tombe toujours.
                if let Some(st) = m.pet.yoroi.take().filter(|_| drops) {
                    lane.acts.push(Act::Drop(m.pos + Vec3::Y * 0.4, st));
                }
                // Ce qu'elle a ramasse tombe toujours, tel quel.
                for k in 0..5 {
                    if m.loot.picked & (1 << k) != 0 {
                        if let Some(st) = m.gear(k).filter(|_| drops) {
                            lane.acts.push(Act::Drop(m.pos + Vec3::Y * 0.4, st));
                        }
                        m.set_gear(k, None);
                    }
                }
                // Le chef d'une bande : sa hata (le nobushi la laisse deja), et, hors d'un raid, sa fiole du mauvais
                // presage (Raider.dropCustomDeathLoot).
                if matches!(m.kind, mk::NOBUSHI | mk::SANZOKU | mk::ONMYOJI) && m.nob.captain && drops {
                    if m.kind != mk::NOBUSHI {
                        lane.acts.push(Act::Drop(m.pos + Vec3::Y * 0.4, shared::nobori::omen_stack()));
                    }
                    if m.raid.is_none() {
                        let bottle = ile.captain_bottle();
                        lane.acts.push(Act::Drop(m.pos + Vec3::Y * 0.4, bottle));
                    }
                }
                // Un assaillant tue par un joueur : ce joueur sera heros du village.
                if let (Some(raid), Some((who, _))) = (m.raid, m.slayer) {
                    ile.plus(move |s| s.raids.add_hero(raid, who));
                }
                if m.slayer.is_some() && drops && !m.trial_gear {
                    for st in [m.hand, m.head, m.wear[0], m.wear[1], m.wear[2]].into_iter().flatten() {
                        if ile.rng.d() < oni::NATURAL_DROP + 0.01 * looting as f64 {
                            let max = items::max_dur(st.id) as i32;
                            let inner = ile.rng.range(0, (max - 3).max(1));
                            let dur = if max > 0 { ile.rng.range(0, 1 + inner).max(1) as u16 } else { 0 };
                            lane.acts.push(Act::Drop(m.pos + Vec3::Y * 0.4, Stack { dur, ..st }));
                        }
                    }
                }
                // Butin : jusqu'a un objet de plus par niveau, pour chaque sorte de butin.
                // La fourrure du tanuki n'en profite pas : elle est d'une piece, a sa couleur.
                // Le poisson non plus : il tombe seul (pas de Butin dans sa table).
                let fleece = m.kind == mk::SHEEP;
                // L'usagi et l'umigame ont deja le leur ; le bambou du panda n'en a pas.
                let looting = if au_poids || mk::is_fish(m.kind) || matches!(m.kind, mk::USAGI | mk::UMIGAME | mk::PANDA | mk::KESARAN | mk::SAZAE_ONI) { 0 } else { looting };
                let stacks: Vec<Stack> = stacks
                    .into_iter()
                    .map(|st: Stack| if fleece && st.id == WOOL as shared::items::Id { Stack::new(m.fleece(), 1) } else { Stack { n: (st.n as i32 + ile.rng.range(0, looting + 1)).min(64) as u8, ..st } })
                    .collect();
                for st in stacks.into_iter().filter(|_| drops) {
                    // Un animal tondu n'a plus de fourrure a donner.
                    if !(m.shorn > 0.0 && shared::dyes::wool_color(st.id as B).is_some()) {
                        lane.acts.push(Act::Drop(m.pos + Vec3::Y * 0.4, st));
                    }
                }
            } else if m.pos.distance_squared(m.sent) > 0.0009 || (m.yaw - m.sent_yaw).abs() > 0.05 {
                m.sent = m.pos;
                m.sent_yaw = m.yaw;
                lane.acts.push(Act::Send(ServerMsg::MobPos { id: m.id, pos: m.pos.to_array(), yaw: m.yaw }));
            }
        };
        // n° 120 : la boucle en parts (voir `parts`), chacune d'un seul tenant dans l'ordre de la liste, sur un ou
        // plusieurs fils selon le reglage (voir `partage`) ; le resultat est le meme.
        let living = mobs.iter().filter(|m| m.kind == mk::WYRM || Self::lives_in(&sim, m.pos)).count();
        let k = if living >= MIN_TICKING { PARTS } else { 1 };
        let plan = parts(&mobs, &sim, k);
        let mut weight = vec![0usize; k];
        for (m, p) in mobs.iter().zip(&plan) {
            if m.kind == mk::WYRM || Self::lives_in(&sim, m.pos) {
                weight[*p as usize] += 1;
            }
        }
        // Les recherches de chemin du tick, partagees selon ce que chaque part a de creatures vivantes.
        let budget = |p: usize| if k == 1 { PATHS_PER_TICK } else { ((PATHS_PER_TICK as usize * weight[p]).div_ceil(living.max(1)) as u32).max(1) };
        let mut work: Vec<(Lane, Vec<(u32, &mut Mob)>)> = (0..k)
            .map(|p| (Lane { paths: budget(p), saved_paths: None, acts: Vec::new(), held: held.clone(), wyrm_dead: false, part: Default::default(), marks: Vec::new(), later: Vec::new() }, Vec::new()))
            .collect();
        for (i, (m, p)) in mobs.iter_mut().zip(&plan).enumerate() {
            work[*p as usize].1.push((i as u32, m));
        }
        let threads = if k > 1 && crate::partage::partage() { crate::partage::fils().min(k) } else { 1 };
        if crate::chrono::on() && self.tick % 200 == 0 {
            eprintln!("creatures : {living} vivantes, {k} parts {weight:?}, {threads} fils");
        }
        // L'hote des mods (seul a ne pas pouvoir passer d'un fil a l'autre) sort du serveur le temps de la boucle :
        // aucun tour ne s'en sert.
        self.tours += 1;
        let mods = self.mods.take();
        let lanes: Vec<Lane> = {
            let srv = crate::tour::Partage::new(self);
            let run = |lane: &mut Lane, bucket: Vec<(u32, &mut Mob)>| {
                for (i, m) in bucket {
                    let mut t = crate::tour::Tour::new(srv.get(), m.id);
                    t.part = std::mem::take(&mut lane.part);
                    let a = lane.acts.len();
                    turn(&mut t, m, lane);
                    lane.part = std::mem::take(&mut t.part);
                    lane.marks.push((i, (lane.acts.len() - a) as u32, t.later.len() as u32));
                    lane.later.append(&mut t.later);
                }
            };
            if threads <= 1 {
                work.into_iter().map(|(mut lane, bucket)| {
                    run(&mut lane, bucket);
                    lane
                }).collect()
            } else {
                // Les parts p, p + fils, ... sur le meme fil ; chaque fil garde son cache des chemins.
                let mut groups: Vec<Vec<(usize, Lane, Vec<(u32, &mut Mob)>)>> = (0..threads).map(|_| Vec::new()).collect();
                for (p, (lane, bucket)) in work.into_iter().enumerate() {
                    groups[p % threads].push((p, lane, bucket));
                }
                let done: Vec<std::sync::Mutex<Vec<(usize, Lane)>>> = (0..threads).map(|_| std::sync::Mutex::new(Vec::new())).collect();
                let run = &run;
                let tasks: Vec<Box<dyn FnOnce() + Send + '_>> = groups
                    .into_iter()
                    .zip(&done)
                    .enumerate()
                    .map(|(g, (group, out))| {
                        Box::new(move || {
                            let _cache = (g > 0).then(shared::path::SharedTick::begin);
                            let mut lanes = Vec::new();
                            for (p, mut lane, bucket) in group {
                                run(&mut lane, bucket);
                                lanes.push((p, lane));
                            }
                            *out.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = lanes;
                        }) as Box<dyn FnOnce() + Send + '_>
                    })
                    .collect();
                crate::partage::faire(tasks);
                let mut all: Vec<(usize, Lane)> = done.into_iter().flat_map(|m| m.into_inner().unwrap_or_else(std::sync::PoisonError::into_inner)).collect();
                all.sort_by_key(|x| x.0);
                all.into_iter().map(|x| x.1).collect()
            }
        };
        self.mods = mods;
        // Les effets et les changements de chaque tour, dans l'ordre de la liste.
        let mut acts: Vec<Act> = Vec::new();
        let mut later: Vec<crate::tour::Plus> = Vec::new();
        let mut wyrm_dead = false;
        let mut each: Vec<_> = lanes
            .into_iter()
            .map(|l| {
                wyrm_dead |= l.wyrm_dead;
                (l.marks.into_iter().peekable(), l.acts.into_iter(), l.later.into_iter())
            })
            .collect();
        while let Some(p) = (0..each.len()).filter_map(|p| each[p].0.peek().map(|x| (x.0, p))).min().map(|x| x.1) {
            let Some((_, na, nl)) = each[p].0.next() else { break };
            acts.extend(each[p].1.by_ref().take(na as usize));
            later.extend(each[p].2.by_ref().take(nl as usize));
        }

        crate::chrono::mark("creatures : la boucle");
        // Le gyoshonin qui s'en va emmene les kamoshika qu'il tient.
        let gone: Vec<u32> = mobs.iter().filter(|m| m.dead && m.kind == mk::GYOSHONIN && m.hp > 0.0).map(|m| m.id).collect();
        for m in mobs.iter_mut().filter(|m| m.peddle.llama && matches!(m.leash.to, Some(shared::proto::Tether::Mob(t)) if gone.contains(&t))) {
            m.dead = true;
        }
        for m in mobs.iter().filter(|m| m.dead) {
            acts.push(Act::Send(ServerMsg::MobRemove { id: m.id }));
            // Sa laisse tombe a terre (celle d'une barque brisee toujours, celle d'une creature selon la regle) ; pas
            // celle de la kamoshika qui s'en va avec son marchand.
            let leaving = m.peddle.llama && m.hp > 0.0;
            if m.leash.to.is_some() && !leaving && (mk::vehicle(m.kind) || self.game.on(shared::gamerules::ENTITY_DROPS)) {
                acts.push(Act::Drop(m.pos + Vec3::Y * 0.1, Stack::new(items::TSUNA, 1)));
            }
            // Un vehicule ou une monture qui disparait depose ses passagers et laisse tomber ce qu'il porte (la
            // monture, sa selle, son bajo, sa malle et ce qu'elle contient).
            if mk::rideable(m.kind) {
                acts.push(Act::Eject(m.id));
                acts.push(Act::Spill(m.id, m.pos));
            }
            if m.steed.chest && m.hp <= 0.0 && self.game.on(shared::gamerules::MOB_DROPS) {
                acts.push(Act::Drop(m.pos + Vec3::Y * 0.4, Stack::new(CHEST as shared::items::Id, 1)));
            }
        }
        mobs.retain(|m| !m.dead);
        mobs.append(&mut self.mobs);
        self.mobs = mobs;
        // Ce que les tours ont change dans le serveur, dans l'ordre de la liste (voir `tour`).
        for p in later {
            p(self);
        }
        // Les tansu a clochette que les karakuri ont ouverts ou refermes.
        let opened: Vec<[i32; 3]> = self.mobs.iter().filter_map(|m| m.karakuri.opened).chain(golem_busy.iter().map(|x| x.1)).collect();
        for p in opened {
            self.trapped_viewers(p);
        }

        for act in acts {
            match act {
                Act::Hurt(id, dmg, knock, mob) => {
                    // Une creature nommee se nomme ; son arme nommee aussi (death.attack.mob.item).
                    self.blame = self.auteur(mob);
                    self.blame_with = self.mobs.iter().find(|m| m.id == mob).and_then(|m| m.hand).and_then(|st| self.names.get(&st.name).cloned());
                    // Une hache tenue abat le bouclier qui la pare (Mob.doHurtTarget, canDisableShield).
                    // Kuraoni aussi (Warden.canDisableShield).
                    let axe = self.mobs.iter().find(|m| m.id == mob).is_some_and(|m| m.kind == mk::KURAONI || m.hand.is_some_and(|st| matches!(items::tool(st.id), Some((items::AXE, _)))));
                    // La force et la faiblesse de la creature (l'attribut attack_damage).
                    let bonus = self.mobs.iter().find(|m| m.id == mob).map_or(0.0, |m| m.fx.melee_bonus());
                    let dmg = if dmg > 0.0 { (dmg + bonus).max(0.0) } else { dmg };
                    let dmg = shared::rules::scale_damage(dmg, self.rules.difficulty);
                    let kg = self.mobs.iter().find(|m| m.id == mob).filter(|_| self.vrais_chocs()).map(|m| crate::gibier::poids(m.espece()) * if m.age < 0.0 { shared::masse::PETIT } else { 1.0 });
                    let knock = kg.map_or(knock, |kg| knock * shared::physics::choc(kg, shared::physics::HOMME));
                    let struck = if dmg > 0.0 { self.strike(id, dmg, knock, axe, shared::proto::blow::PLAIN) } else { Struck::Missed };
                    // L'ushi-oni pare au bouclier (voir `ushioni`).
                    if struck == Struck::Blocked {
                        self.ushi_blocked(mob, id);
                    }
                    // L'oni en feu, les mains vides, met le feu a qui il frappe ; le suna-oni l'affame.
                    self.oni_touch(mob, id);
                    // La jorogumo empoisonne (voir `kumo`).
                    self.jorogumo_bite(mob, id);
                    // Le gashadokuro fletrit (voir `gashadokuro`).
                    self.gasha_wither(mob, id);
                    // Les epines renvoient le coup a la creature.
                    let back = self.thorns_reply(id);
                    if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob).filter(|_| back > 0.0) {
                        m.hp -= back;
                        self.broadcast(ServerMsg::MobHurt { id: mob }, None);
                    }
                    // Ses okami le defendent, et les kitsune qui ont confiance en lui.
                    self.pets_rally(id, compagnons::Foe::Mob(mob));
                    self.kitsune_defend(id, mob);
                }
                Act::Bite(victim, dmg, dir, biter) => self.mob_bite(victim, dmg, dir, biter),
                Act::Scald(id, mob, by) => {
                    if mob {
                        // Les creatures du feu n'y craignent rien ; un demi-tick d'invulnerabilite comme pour les coups.
                        if let Some(v) = self.mobs.iter_mut().find(|v| v.id == id && v.hp > 0.0 && v.hurt_cd <= 0.0 && !kusuri::fireproof(v)) {
                            v.hp -= 1.0;
                            v.hurt_cd = 0.5;
                            let id = v.id;
                            self.broadcast(ServerMsg::MobHurt { id }, None);
                        }
                    } else {
                        self.blame = self.auteur(by);
                        let dmg = shared::rules::scale_damage(1.0, self.rules.difficulty);
                        if dmg > 0.0 {
                            self.blame_msg = Some("sulfurCubeHot");
                            self.hurt(id, dmg, crate::blessure::Dmg::HotFloor, Vec3::ZERO, false, shared::proto::blow::PLAIN);
                        }
                    }
                }
                Act::Ram(victim, dmg, knock, by) => self.mob_rammed(victim, dmg, knock, by),
                Act::Smash(victim, dmg, knock, by) => self.nio_smash(victim, dmg, knock, by),
                Act::Gift(id) => {
                    if let Some(k) = self.mobs.iter_mut().find(|k| k.id == id && k.kind == mk::KARAKURI && k.hp > 0.0) {
                        k.karakuri.flower = true;
                    }
                }
                Act::Hack(victim, dmg, knock, by) => self.raider_hack(victim, dmg, knock, by),
                Act::Fang(foe, owner) => self.kiba_bite(foe, owner),
                Act::Roar(mob) => self.ushi_roar(mob),
                Act::GakiAlert(by, at, range, p) => self.gaki_alert(by, at, range, p),
                Act::Hunted(at, by) => self.hito_hunted(at, by),
                Act::HitoRide(rider, base) => self.hito_mount(rider, base),
                Act::Fireball(pos, vel, by) => self.okubi_fireball(pos, vel, by),
                Act::SazaeShot(pos, by, target) => self.sazae_bullet(pos, by, target),
                Act::SazaeBud(at, variant) => self.sazae_bud(at, variant),
                Act::OrochiWake(at) => self.orochi_wake(at),
                Act::Darkness(at, r) => self.darkness_around(at, r),
                Act::KuraoniSonic(id, from, to, by) => self.kuraoni_sonic(id, from, to, by),
                Act::OrochiSkull(from, to, by, blue) => self.orochi_skull(from, to, by, blue),
                Act::OrochiBreak(at) => self.orochi_break(at),
                Act::Ember(pos, vel, by) => self.wanyudo_ember(pos, vel, by),
                Act::Crush(p) => {
                    if self.world.get(p).is_some_and(|(b, _)| blocks::foliage(b)) {
                        self.break_block(p, true);
                    }
                }
                Act::Wololo(sheep) => {
                    if let Some(m) = self.mobs.iter_mut().find(|m| m.id == sheep && m.kind == mk::SHEEP && m.hp > 0.0) {
                        m.pet.variant = (m.pet.variant & !15) | shared::dyes::RED;
                    }
                }
                Act::Bolt(from, vel, by) => {
                    self.spawn_shot(from, vel, 0, 2.0, None, None);
                    self.signe_le_tir(by);
                }
                Act::Snowball(pos, vel, by) => {
                    let id = self.next_drop;
                    self.next_drop += 1;
                    self.broadcast(ServerMsg::ProjSpawn { id, pos: pos.to_array(), vel: vel.to_array(), kind: 6 }, None);
                    let tireur = self.auteur(by);
                    self.projs.push(Proj { id, pos, vel, age: 0.0, kind: 6, dmg: 0.0, crit: false, owner: None, stack: None, ench: shared::ench::Ench::NONE, tip: None, planted: None, pierce: 0, pierced: Vec::new(), slain: Vec::new(), bolt: false, aim: None, by: Some(by), tireur });
                }
                Act::Explode(at, r) => {
                    self.blast = 2;
                    self.explode(at, r);
                    self.charged = false;
                }
                Act::Charged => self.charged = true,
                Act::Breath(at, radius, grow, life) => self.breath_cloud(at, radius, grow, life),
                Act::EffectCloud(at, list) => self.effect_cloud(at, list),
                Act::Shoot(pos, vel, kind, qui) => {
                    let id = self.next_drop;
                    self.next_drop += 1;
                    self.broadcast(ServerMsg::ProjSpawn { id, pos: pos.to_array(), vel: vel.to_array(), kind }, None);
                    // La boule de feu blesse de 5 ; la fleche, de sa vitesse x 2 (voir `Proj`). La boule du Ryujin touche
                    // aussi les creatures (autres que lui).
                    let dmg = if kind == 1 { 5.0 } else { 2.0 };
                    let by = (kind == ryujin::RYU_FIREBALL).then(|| self.mobs.iter().find(|m| m.kind == mk::WYRM).map(|m| m.id)).flatten();
                    let tireur = self.auteur(qui);
                    self.projs.push(Proj { id, pos, vel, age: 0.0, kind, dmg, crit: false, owner: None, stack: None, ench: shared::ench::Ench::NONE, tip: None, planted: None, pierce: 0, pierced: Vec::new(), slain: Vec::new(), bolt: false, aim: None, by, tireur });
                }
                Act::Startle(at) => self.panda_startle(at),
                Act::Pod(at, who) => self.iruka_pod(at, who),
                Act::Support(victim, who) => self.osanshouo_support(victim, who),
                Act::Slain(who, kind, at, captain) => self.emaki_slain(who, kind, at, captain),
                // Le yari d'un funayurei : 8 de degats, il ne se ramasse pas.
                Act::Lance(from, vel, qui) => {
                    self.spawn_shot(from, vel, 2, 8.0, None, None);
                    let tireur = self.auteur(qui);
                    if let Some(p) = self.projs.last_mut() {
                        p.tireur = tireur;
                    }
                }
                Act::Infest(p) => self.mushi_merge(p),
                Act::Wake(p) => self.mushi_wake(p),
                Act::Strike(victim, dmg, dir, by) => self.oni_strike(victim, dmg, dir, by),
                Act::Cured(at, yaw, folk, gear, by) => self.tsuki_cured(at, yaw, folk, gear, by),
                Act::Murdered(at, by) => self.villager_murdered(at, by),
                Act::Split(kind, at, size, target) => self.nuppe_split(kind, at, size, target),
                Act::Bud(at) => self.io_split(at),
                Act::Infested(at, yaw) => self.kusuri_hurt(at, yaw),
                Act::DeathFx(d) => self.death_fx(*d),
                Act::Gust(from, vel, by) => {
                    self.spawn_shot(from, vel, kamaitachi::GUST, 1.0, None, None);
                    self.signe_le_tir(by);
                }
                Act::Brew(from, vel, potion, by) => {
                    self.spawn_shot(from, vel, 5, 0.0, None, Some(shared::potion::stack(items::SPLASH_POTION, potion)));
                    self.signe_le_tir(by);
                }
                Act::Arrow(from, vel, base, tip, by, ench) => {
                    self.spawn_shot(from, vel, 0, base, None, None);
                    // Elle touche aussi les creatures, sauf son tireur (un chōchin qu'elle tue laisse une rekōdo).
                    self.signe_le_tir(by);
                    if let Some(p) = self.projs.last_mut() {
                        p.ench = ench;
                    }
                    if let Some(t) = tip {
                        self.tip_last_proj(t);
                    }
                }
                Act::Spit(pos, vel, by) => {
                    let id = self.next_drop;
                    self.next_drop += 1;
                    let kind = montures::SPIT;
                    self.broadcast(ServerMsg::ProjSpawn { id, pos: pos.to_array(), vel: vel.to_array(), kind }, None);
                    let tireur = self.auteur(by);
                    self.projs.push(Proj { id, pos, vel, age: 0.0, kind, dmg: 1.0, crit: false, owner: None, stack: None, ench: shared::ench::Ench::NONE, tip: None, planted: None, pierce: 0, pierced: Vec::new(), slain: Vec::new(), bolt: false, aim: None, by: Some(by), tireur });
                }
                Act::Drop(pos, st) => {
                    let vel = Vec3::new(self.rng.d() - 0.5, 2.5, self.rng.d() - 0.5);
                    self.spawn_drop(pos, vel, st, 0.5);
                }
                // Un pas de creature ne va qu'a ceux qui ont son chunk : les autres le recevront avec le chunk.
                Act::Send(ServerMsg::MobPos { id, pos, yaw }) => self.broadcast_near(ServerMsg::MobPos { id, pos, yaw }, pos),
                Act::Send(msg) => self.broadcast(msg, None),
                Act::Eject(v) => self.unseat_all(v),
                Act::Guruma(v) => self.guruma_fire(v),
                Act::Spill(v, at) => self.spill_cargo(v, at),
                Act::Lead(v, pace, face) => {
                    if let Some(m) = self.mobs.iter_mut().find(|m| m.id == v) {
                        m.steed.led = Some((pace, face));
                    }
                }
                Act::Charge(id) => self.mob_charge(id),
                Act::Trap(id) => self.spring_trap(id),
                Act::Blast(at, power) => {
                    self.blast = 1;
                    self.spare_rails = true;
                    self.explode(at + Vec3::Y * 0.35, power);
                }
                // La barque qui touche le sol apres une chute : ses passagers l'encaissent.
                Act::RiderFall(v, dmg) => {
                    let players: Vec<u32> = self.clients.iter().filter(|(_, c)| c.riding == Some(v)).map(|(id, _)| *id).collect();
                    for p in players {
                        self.hurt_player_as(p, dmg, Vec3::ZERO, crate::blessure::Dmg::Fall);
                    }
                    for o in self.mobs.iter_mut().filter(|o| o.seat == Some(v)) {
                        o.hp -= dmg;
                    }
                }
                // La monture menee retombe (AbstractHorse.causeFallDamage) : elle encaisse sa chute, puis son cavalier
                // la sienne (au-dela de 3 blocs) ; l'equide n'en transmet rien tant qu'il n'a pas de mal.
                Act::MountFall(v, fall, k) => {
                    let Some(m) = self.mobs.iter_mut().find(|m| m.id == v) else { continue };
                    let dmg = montures::fall_damage(m.kind, fall, k);
                    if dmg <= 0.0 && mk::equine(m.kind) {
                        continue;
                    }
                    if dmg > 0.0 {
                        m.hp -= dmg;
                        self.broadcast(ServerMsg::MobHurt { id: v }, None);
                    }
                    let players: Vec<u32> = self.clients.iter().filter(|(_, c)| c.riding == Some(v)).map(|(id, _)| *id).collect();
                    for p in players {
                        let bonus = self.clients.get(&p).map_or(0.0, |c| c.effects.safe_fall_bonus());
                        let dmg = ((fall + 1e-6 - 3.0 - bonus) * k).floor();
                        if dmg > 0.0 {
                            self.fall_hurt(p, dmg);
                        }
                    }
                }
                // Deux bancs fondes au meme tick ne se suivent pas l'un l'autre : un chef ne suit personne, un
                // poisson suivi ne rejoint personne.
                Act::School(fish, chief) => {
                    let chief_free = self.mobs.iter().any(|f| f.id == chief && f.swim.leader.is_none());
                    let followed = self.mobs.iter().any(|f| f.swim.leader == Some(fish));
                    if let Some(f) = self.mobs.iter_mut().find(|f| f.id == fish && f.swim.leader.is_none()).filter(|_| chief_free && !followed && fish != chief) {
                        f.swim.leader = Some(chief);
                    }
                }
                // La piqure du fugu : ses degats, et le poison s'ils portent (pas en paisible).
                Act::Puff(id, dmg, ticks) => {
                    self.blame = Some(crate::sommeil::Auteur::espece(mk::FUGU));
                    let dmg = shared::rules::scale_damage(dmg, self.rules.difficulty);
                    if dmg > 0.0 && matches!(self.hurt(id, dmg, crate::blessure::Dmg::Attack, Vec3::ZERO, false, shared::proto::blow::PLAIN), Struck::Hurt) {
                        self.give_effect(id, shared::effects::Effect::new(shared::effects::POISON, 0, ticks));
                        if let Some(p) = self.clients.get(&id).map(|c| Vec3::from(c.pos)) {
                            self.sound(cell(p), shared::proto::sound::BETE, shared::proto::sound::BETE_FUGU_PIQUE);
                        }
                    }
                }
                // G9 : la piqure du fugu sur une creature (Pufferfish.touch) : ses degats, et le poison s'ils portent.
                Act::PuffMob(victim, dmg, ticks, fugu) => {
                    let Some(m) = self.mobs.iter_mut().find(|m| m.id == victim && m.hp > 0.0 && m.hurt_cd <= 0.0) else { continue };
                    let d = taken(m, items::mitigate(dmg, m.armor_pts(), m.attrs.value(shared::zokusei::ARMOR_TOUGHNESS, 0.0)));
                    m.hp -= d;
                    m.hurt_cd = 0.5;
                    if !mk::hostile(m.kind) {
                        m.panic = 4.0;
                    }
                    let _ = fugu;
                    self.broadcast(ServerMsg::MobHurt { id: victim }, None);
                    if d > 0.0 {
                        self.mob_take_effect(victim, shared::effects::Effect::new(shared::effects::POISON, 0, ticks));
                    }
                }
                // La piqure : 2 points, et le poison 10 s en normal, 18 s en difficile.
                Act::Sting(id, mob) => {
                    self.blame = self.auteur(mob).or_else(|| Some(crate::sommeil::Auteur::espece(mk::BEE)));
                    self.blame_msg = Some("sting");
                    self.hurt_player(id, 2.0, Vec3::ZERO);
                    let secs = match self.rules.difficulty {
                        shared::rules::NORMAL => 10,
                        d if d > shared::rules::NORMAL => 18,
                        _ => 0,
                    };
                    if secs > 0 {
                        self.give_effect(id, shared::effects::Effect::new(shared::effects::POISON, 0, secs * 20));
                    }
                }
            }
        }
        if wyrm_dead {
            self.ryujin_slain();
        }
        self.sync_mob_health();
    }

    pub(crate) fn tick_projs(&mut self) {
        self.orochi_skulls();
        let mut hits = Vec::new();
        // Chaque kesaran et le joueur qu'il aime, s'il est la : ses tirs ne le blessent pas.
        // Les betes du parc : les tirs des joueurs ne les touchent pas (voir `pays::Vivant::parc`).
        let au_parc: HashSet<u32> = self.mobs.iter().filter(|m| !mk::hostile(m.kind) && m.pet.owner.is_none() && self.protege(m.pos)).map(|m| m.id).collect();
        let friends: Vec<(u32, u32)> = self.mobs.iter().filter(|m| m.kind == mk::KESARAN).flat_map(|m| self.clients.keys().filter(|p| self.kesaran_spares(m, **p)).map(move |p| (m.id, *p))).collect();
        // Effets des enchantements a l'impact : feu (Flamme) et foudre (Canalisation) ; lances qui reviennent.
        let mut burn_players: Vec<u32> = Vec::new();
        let mut bolts: Vec<Vec3> = Vec::new();
        let mut homing: Vec<(Vec3, u32, Stack, u8)> = Vec::new();
        // Fioles qui eclatent (ou, quoi, ce qu'elles ont touche de plein fouet) ; ya enduites qui touchent.
        let mut shattered: Vec<(Vec3, Stack, Option<(bool, u32)>)> = Vec::new();
        let mut tipped: Vec<(u16, Option<u32>, Option<u32>)> = Vec::new();
        // Les gaki blesses par une creature, et qui les a blesses.
        let mut gaki_calls: Vec<(u32, u32)> = Vec::new();
        // Yurei qui esquivent un tir : (yurei, tireur).
        let mut blinks: Vec<(u32, Option<u32>)> = Vec::new();
        // Kodama touches par le tir d'un joueur.
        let mut creaks: Vec<u32> = Vec::new();
        // Rafales qui eclatent : (ou, celle d'un kamaitachi).
        let mut bursts: Vec<(Vec3, bool)> = Vec::new();
        // Boules de feu d'okubi qui explosent.
        let mut blasts: Vec<Vec3> = Vec::new();
        // Les boules du Ryujin eclatees en brume, les cristaux touches et qui les a touches (voir `ryujin`).
        let mut breaths: Vec<Vec3> = Vec::new();
        let mut shards: Vec<(u32, Option<u32>)> = Vec::new();
        // Les yoroi-kake qu'une fleche ou un yari brise (voir `yoroikake`).
        let mut stands: Vec<u32> = Vec::new();
        // Lancers qui retombent (boule de neige, oeuf, perle, fiole d'experience) : (genre, point, lanceur).
        let mut landed: Vec<(shared::mobs::Espece, Vec3, Option<u32>, Option<shared::items::Id>)> = Vec::new();
        let mut gone = Vec::new();
        // Blocs touches par une fleche : (case, point d'impact).
        let mut struck: Vec<([i32; 3], Vec3, Option<u32>, bool)> = Vec::new();
        let mut hurt: Vec<u32> = Vec::new();
        // Creatures touchees par le tir d'un joueur : (creature, tireur) ; par un crachat : (creature, kamoshika).
        let mut pet_hits: Vec<(u32, u32)> = Vec::new();
        let mut spat: Vec<(u32, u32)> = Vec::new();
        // Les samourais squelettes : un chōchin tue par leur fleche laisse une rekōdo.
        let archers: Vec<u32> = self.mobs.iter().filter(|m| mk::bone_kind(m.kind)).map(|m| m.id).collect();
        // Objets a laisser au sol : (position, pile).
        let mut left: Vec<(Vec3, Stack)> = Vec::new();
        let luck = self.rng.chance(0.5);
        let mut fires: Vec<[i32; 3]> = Vec::new();
        // Bougies touchees par un tir qui brule (fleche de Flamme, boule de feu) : elles s'allument.
        let mut kindled: Vec<[i32; 3]> = Vec::new();
        // Tirages du bonus critique des fleches (une fleche n'en tire qu'un).
        let mut crits = (0..8).map(|_| self.rng.d()).collect::<Vec<f64>>().into_iter();
        // Degats a l'impact : une fleche blesse de sa vitesse (blocs par tick) x ses degats de base, arrondi
        // au-dessus, plus le bonus critique ; les autres projectiles, de leurs degats.
        let impact = |p: &Proj, crits: &mut std::vec::IntoIter<f64>| -> f64 {
            if p.kind != 0 {
                return p.dmg;
            }
            let base = (p.vel.length() / 20.0 * p.dmg).ceil();
            let bonus = if p.crit { (crits.next().unwrap_or(0.0) * (base / 2.0 + 2.0).floor()).floor() } else { 0.0 };
            base + bonus
        };
        let owners: HashMap<u32, Vec3> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == self.dim).map(|(id, c)| (*id, c.eye())).collect();
        let storm = self.weather.rain && self.weather.thunder;
        let griefing = self.game.on(shared::gamerules::MOB_GRIEFING);
        // Les balles des sazae-oni : ou sont leurs proies (leurs pieds), ce qu'il faut redire de leur course, ou elles
        // eclatent, les joueurs qu'elles touchent (et leur recul).
        let marks: HashMap<u32, Vec3> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == self.dim && c.mode != shared::rules::SPECTATOR).map(|(id, c)| (*id, Vec3::from(c.pos))).collect();
        let peaceful = self.rules.difficulty == shared::rules::PEACEFUL;
        let mut courses: Vec<(u32, Vec3, Vec3)> = Vec::new();
        let mut pops: Vec<Vec3> = Vec::new();
        let mut bullet_hits: Vec<(u32, Vec3)> = Vec::new();
        let mut replant: Vec<(u32, Vec3, Vec3, shared::mobs::Espece)> = Vec::new();
        // G105 : les boites des entites accrochees, et celles qu'un tir touche (voir `kakeru`).
        let hung: Vec<(u32, [f64; 6])> = self.mobs.iter().filter(|m| shared::kakeru::is(m.kind) && !m.dead).filter_map(|m| Some((m.id, shared::kakeru::bounds(m.kind, m.kazari.as_deref()?)))).collect();
        let mut hung_hits: Vec<u32> = Vec::new();
        // Ce que les harpons ont accroche (voir `gestes`).
        let mut prises: Vec<(u32, gestes::Prise)> = Vec::new();
        // Une fleche pese trente grammes : elle perce, elle ne pousse pas.
        let trait_k = if self.vrais_chocs() { 0.02 } else { shared::physics::ELAN };
        for p in self.projs.iter_mut() {
            // Les cranes d'Orochi vont a part (voir `orochi`).
            if orochi::is_skull(p.kind) {
                continue;
            }
            // Plantee : elle attend qu'on la ramasse ; au bout d'une minute elle tombe a terre, ou elle reste comme tout ce qu'on y laisse. Le
            // bloc parti, elle retombe.
            if let Some((t, b)) = p.planted.as_mut() {
                *t += DT;
                if *t > 60.0 {
                    gone.push(p.id);
                    left.extend(p.stack.take().filter(|_| shared::terre::globe(self.dim)).map(|st| (p.pos, st)));
                    continue;
                }
                if self.world.get(*b).is_none_or(|(bl, m)| blocks::solid(bl, m)) {
                    continue;
                }
                p.planted = None;
                p.age = 0.0;
                p.vel = Vec3::new(self.rng.d() - 0.5, 0.0, self.rng.d() - 0.5) * 0.2;
                replant.push((p.id, p.pos, p.vel, p.kind));
                continue;
            }
            p.age += DT;
            // La balle de la sazae-oni suit sa proie (voir `sazae`) ; en paisible elle s'en va.
            if p.kind == sazae::BULLET {
                if peaceful {
                    gone.push(p.id);
                    continue;
                }
                if let Some(aim) = p.aim.as_mut() {
                    let goal = aim.target.and_then(|t| marks.get(&t).copied());
                    sazae::steer(&self.world, &mut self.rng, p.pos, &mut p.vel, aim, goal);
                    courses.push((p.id, p.pos, p.vel));
                }
            }
            // La lance qui revient (Loyaute) : droit vers son lanceur, a travers tout.
            if p.kind == 4 {
                let Some(&eye) = p.owner.and_then(|o| owners.get(&o)) else {
                    gone.push(p.id);
                    if let Some(st) = p.stack.take() {
                        left.push((p.pos, st));
                    }
                    continue;
                };
                let to = eye - p.pos;
                if to.length() < 1.2 || p.age > 30.0 {
                    gone.push(p.id);
                    if let (Some(st), Some(o)) = (p.stack.take(), p.owner) {
                        homing.push((p.pos, o, st, 0));
                    }
                    continue;
                }
                let speed = 10.0 + 8.0 * p.ench.level(shared::ench::LOYALTY) as f64;
                p.vel = to.normalize() * speed;
                p.pos += p.vel * DT;
                continue;
            }
            let mut wet = false;
            // La boule de feu de l'okubi prend de l'elan dans sa direction, et en perd 5 % par tick ; celle du Ryujin aussi.
            if matches!(p.kind, 1 | okubi::FIREBALL | ryujin::RYU_FIREBALL) {
                let u = p.vel.normalize_or_zero();
                p.vel = (p.vel + u * okubi::ACCEL) * okubi::INERTIA;
            }
            if !matches!(p.kind, 1 | kamaitachi::KAZEDAMA | kamaitachi::GUST | okubi::FIREBALL | ryujin::RYU_FIREBALL | sazae::BULLET) {
                // La pesanteur, et l'air ou l'eau qui freine comme le carre de la vitesse (voir `shared::jet`).
                wet = self.world.water(cell(p.pos));
                p.vel = shared::jet::pas(p.kind, p.vel, shared::physics::G * shared::planete::profondeur::pesanteur(self.dim, p.pos), wet, DT);
            }
            // De petits pas, pour ne traverser ni un joueur ni un mur : une fleche fait trois metres par tick. Le crachat se perd dans l'eau.
            // La balle de la sazae-oni vole tant qu'elle n'a rien touche.
            let bonds = (p.vel.length() * DT / 0.4).ceil().clamp(2.0, 16.0);
            let mut done = (p.kind != sazae::BULLET && p.age > shared::jet::VOL) || (wet && p.kind == montures::SPIT);
            let mut in_flesh = false;
            let mut plant_at: Option<[i32; 3]> = None;
            for _ in 0..bonds as u32 {
                if done {
                    break;
                }
                let before = p.pos;
                p.pos += p.vel * DT / bonds;
                let c = cell(p.pos);
                if self.world.get(c).is_none_or(|(b, m)| blocks::solid(b, m)) {
                    // Tout projectile touche le bloc (la cible, le bonsho, l'akita-buki) ; fleche et lance comptent
                    // comme des fleches.
                    struck.push((c, p.pos, p.owner, matches!(p.kind, 0 | 2)));
                    if let Some(o) = p.owner.filter(|_| p.kind == HARPON) {
                        prises.push((o, gestes::Prise::Bloc));
                    }
                    if p.kind == 1 || (p.kind == 0 && p.ench.level(shared::ench::FLAME) > 0) {
                        kindled.push(c);
                    }
                    // La boule de feu allume un feu contre le bloc qu'elle touche (celle d'une creature, si les creatures
                    // touchent au monde).
                    if p.kind == 1 && (p.owner.is_some() || griefing) {
                        fires.push(cell(before));
                    }
                    if (6..=9).contains(&p.kind) {
                        landed.push((p.kind, before, p.owner, p.stack.map(|st| st.id)));
                    }
                    // La rafale eclate contre le bloc ; la boule de l'okubi y explose.
                    if matches!(p.kind, kamaitachi::KAZEDAMA | kamaitachi::GUST) {
                        bursts.push((before, p.kind == kamaitachi::GUST));
                    }
                    if p.kind == okubi::FIREBALL {
                        blasts.push(before);
                    }
                    if p.kind == ryujin::RYU_FIREBALL {
                        breaths.push(before);
                    }
                    // La fleche et la lance se plantent : leur pointe s'enfonce, la hampe depasse (on cherche le bord
                    // du bloc par petits pas). Le reste s'arrete juste devant.
                    if p.kind == 0 || p.kind == TOMAHAWK || (p.kind == 2 && p.ench.level(shared::ench::LOYALTY) == 0) {
                        let d = p.pos - before;
                        let mut edge = before;
                        for i in 1..=16 {
                            let q = before + d * (i as f64 / 16.0);
                            if self.world.get(cell(q)).is_none_or(|(b, m)| blocks::solid(b, m)) {
                                plant_at = Some(cell(q));
                                break;
                            }
                            edge = q;
                        }
                        p.pos = edge;
                    } else {
                        p.pos = before;
                    }
                    done = true;
                    break;
                }
                for (id, cl) in self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == self.dim) {
                    if p.owner == Some(*id) || p.pierced.contains(&(*id | PIERCED_PLAYER)) {
                        continue;
                    }
                    let f = Vec3::from(cl.pos);
                    let d = p.pos - f;
                    let k = cl.scale();
                    if d.x.abs() < 0.3 * k + 0.1 && d.z.abs() < 0.3 * k + 0.1 && d.y > -0.1 && d.y < 1.8 * k + 0.1 {
                        if let Some(o) = p.owner.filter(|_| p.kind == HARPON) {
                            prises.push((o, gestes::Prise::Joueur(*id)));
                        }
                        let dmg = impact(p, &mut crits);
                        // Frappe : 0,6 bloc par tick de recul de plus par niveau.
                        let punch = Vec3::new(p.vel.x, 0.0, p.vel.z).normalize_or_zero() * 12.0 * p.ench.level(shared::ench::PUNCH) as f64;
                        if p.kind == 5 {
                            if let Some(st) = p.stack.take() {
                                shattered.push((p.pos, st, Some((true, *id))));
                            }
                            done = true;
                            break;
                        }
                        // La boule du Ryujin eclate en brume sans blesser elle-meme.
                        if p.kind == ryujin::RYU_FIREBALL {
                            breaths.push(p.pos);
                            done = true;
                            break;
                        }
                        // La balle de la sazae-oni : 4 de degats et la Levitation.
                        if p.kind == sazae::BULLET {
                            bullet_hits.push((*id, p.vel.normalize_or_zero() * 5.0 + Vec3::Y * 3.0));
                            done = true;
                            break;
                        }
                        // La rafale blesse d'un point et eclate.
                        if matches!(p.kind, kamaitachi::KAZEDAMA | kamaitachi::GUST) {
                            hits.push((*id, 1.0, Vec3::ZERO, p.tireur.clone(), p.kind, p.owner));
                            bursts.push((p.pos, p.kind == kamaitachi::GUST));
                            done = true;
                            break;
                        }
                        // Un lancer touche sans blesser (il repousse un peu) et retombe la.
                        if (6..=9).contains(&p.kind) {
                            landed.push((p.kind, p.pos, p.owner, p.stack.map(|st| st.id)));
                            if p.kind != 9 {
                                hits.push((*id, 0.0, p.vel.normalize_or_zero() * 5.0 + Vec3::Y * 3.0, p.tireur.clone(), p.kind, p.owner));
                            }
                            done = true;
                            break;
                        }
                        hits.push((*id, dmg, p.vel.normalize_or_zero() * 5.0 + Vec3::Y * 3.0 + punch, p.tireur.clone(), p.kind, p.owner));
                        if p.kind == okubi::FIREBALL {
                            blasts.push(p.pos);
                        }
                        if let Some(t) = p.tip {
                            tipped.push((t, Some(*id), None));
                        }
                        if p.ench.level(shared::ench::FLAME) > 0 {
                            burn_players.push(*id);
                        }
                        if p.ench.level(shared::ench::CHANNELING) > 0 && storm {
                            bolts.push(f);
                        }
                        // Perforation : la fleche traverse et poursuit sa course.
                        if p.pierce > 0 && p.kind == 0 {
                            p.pierce -= 1;
                            p.pierced.push(*id | PIERCED_PLAYER);
                            continue;
                        }
                        done = true;
                        in_flesh = true;
                        break;
                    }
                }
                // G105 : un tir fait tomber l'entite accrochee qu'il touche (sa boite, elargie de 0,3).
                if !done && (p.owner.is_some() || p.by.is_some()) {
                    let q = p.pos;
                    if let Some((id, _)) = hung.iter().find(|(_, b)| q.x > b[0] - 0.3 && q.x < b[3] + 0.3 && q.y > b[1] - 0.3 && q.y < b[4] + 0.3 && q.z > b[2] - 0.3 && q.z < b[5] + 0.3) {
                        hung_hits.push(*id);
                        done = true;
                        in_flesh = true;
                    }
                }
                // Les tirs d'un joueur blessent les creatures ; le crachat d'une kamoshika aussi, sauf elle.
                if !done && (p.owner.is_some() || p.by.is_some()) {
                    for m in self.mobs.iter_mut().filter(|m| !mk::vehicle(m.kind) && !mk::spectral(m.kind) && m.hp > 0.0 && Some(m.id) != p.by) {
                        let (hw, h) = m.dims();
                        let d = p.pos - m.pos;
                        // Sa boite, elargie de 0,3 de chaque cote (ProjectileUtil.getEntityHitResult).
                        if d.x.abs() < hw + 0.3 && d.z.abs() < hw + 0.3 && d.y > -0.3 && d.y < h + 0.3 {
                            if p.pierced.contains(&m.id) {
                                continue;
                            }
                            if p.kind == 5 {
                                if let Some(st) = p.stack.take() {
                                    shattered.push((p.pos, st, Some((false, m.id))));
                                }
                                done = true;
                                break;
                            }
                            // Le cristal reiseki eclate au moindre tir, meme d'une boule de neige (voir `ryujin`).
                            if m.kind == mk::REISEKI {
                                shards.push((m.id, p.owner));
                                done = true;
                                break;
                            }
                            // Le yoroi-kake : la fleche, le yari, le kunai le brisent ; le reste s'y arrete.
                            if m.kind == mk::YOROI_KAKE {
                                if matches!(p.kind, 0 | 2 | 3) {
                                    stands.push(m.id);
                                }
                                done = true;
                                break;
                            }
                            // La sazae-oni fermee : fleches, kunai et lances rebondissent (Shulker.hurt, AbstractArrow).
                            // Orochi sous son armure aussi (WitherBoss.hurtServer).
                            if (sazae::shut(m) || orochi::armored(m)) && matches!(p.kind, 0 | 2 | 3) {
                                p.vel *= -0.1;
                                p.pierced.push(m.id);
                                break;
                            }
                            // Touchee d'une balle, elle se dedoublera peut-etre (voir `sazae`).
                            if p.kind == sazae::BULLET && m.kind == mk::SAZAE_ONI {
                                m.sazae.struck = true;
                            }
                            // Les autres s'envolent dix secondes (ShulkerBullet.onHitEntity : la Levitation).
                            if p.kind == sazae::BULLET && m.kind != mk::SAZAE_ONI && kusuri::can_take(m.kind, shared::effects::LEVITATION) {
                                m.fx.add(shared::effects::Effect::new(shared::effects::LEVITATION, 0, sazae::LEVITATE));
                            }
                            // La boule du Ryujin eclate en brume sur ce qu'elle touche.
                            if p.kind == ryujin::RYU_FIREBALL {
                                breaths.push(p.pos);
                                done = true;
                                break;
                            }
                            // Pose sur l'autel, le Ryujin laisse rebondir les tirs (EnderDragon : isSitting).
                            if ryujin::sitting(m) {
                                done = true;
                                break;
                            }
                            // Un lancer touche sans blesser (sauf la boule de neige, 3 points au wanyudo, esprit de feu).
                            if (6..=9).contains(&p.kind) {
                                landed.push((p.kind, p.pos, p.owner, p.stack.map(|st| st.id)));
                                if p.kind == 6 && m.kind == mk::BRAISIER {
                                    m.hp -= 3.0;
                                    hurt.push(m.id);
                                }
                                // Le monstre bombarde par un yuki-daruma s'en prend a lui (HurtByTargetGoal) ; le gaki
                                // appelle ses freres.
                                if let Some(by) = p.by.filter(|_| p.kind == 6 && tsukimono::hunter(m.kind) && m.target.is_none()) {
                                    m.hunt = Some(by);
                                    if m.kind == mk::GAKI {
                                        gaki_calls.push((m.id, by));
                                    }
                                }
                                // Le nobushi aussi.
                                if let Some(by) = p.by.filter(|_| p.kind == 6 && mk::raider(m.kind) && m.nob.foe.is_none()) {
                                    m.nob.foe = Some(compagnons::Foe::Mob(by));
                                }
                                if p.kind != 9 {
                                    m.vel += (Vec3::new(p.vel.x, 0.0, p.vel.z).normalize_or_zero() * 5.0 + Vec3::Y * 3.0) * trait_k;
                                }
                                done = true;
                                break;
                            }
                            // Le kesaran ne craint pas les tirs de celui qu'il aime : le tir le traverse.
                            if m.kind == mk::KESARAN && p.owner.is_some_and(|o| friends.contains(&(m.id, o))) {
                                continue;
                            }
                            // Le yurei esquive les tirs en se teleportant ; le tir poursuit sa course.
                            if m.kind == mk::SHADE {
                                blinks.push((m.id, p.owner));
                                continue;
                            }
                            if au_parc.contains(&m.id) && p.owner.is_some_and(|o| self.clients.contains_key(&o)) {
                                done = true;
                                break;
                            }
                            // Le kodama lie a son coeur arrete le tir sans rien prendre ; tire par un joueur, il tressaille.
                            if kodama::invulnerable(m) {
                                if p.owner.is_some_and(|o| self.clients.contains_key(&o)) {
                                    creaks.push(m.id);
                                }
                                done = true;
                                break;
                            }
                            // Le tir rebondit sur le kamaitachi, a moitie de sa vitesse, et peut toucher qui l'a tire.
                            if kamaitachi::deflects(m, p.kind) {
                                p.vel *= -0.5;
                                p.by = Some(m.id);
                                p.owner = None;
                                break;
                            }
                            // La rafale blesse d'un point et eclate.
                            if matches!(p.kind, kamaitachi::KAZEDAMA | kamaitachi::GUST) {
                                let d = taken(m, 1.0);
                                m.hp -= d;
                                m.hurt_cd = 0.35;
                                // Sa propre rafale, renvoyee par un joueur, l'abat : exploit « blowback ».
                                if m.hp <= 0.0 && p.kind == kamaitachi::GUST && m.kind == mk::KAMAITACHI {
                                    if let Some(o) = p.owner.filter(|o| self.clients.contains_key(o)) {
                                        self.emaki_due.push((o, shared::emaki::ev::BLOWBACK));
                                    }
                                }
                                hurt.push(m.id);
                                bursts.push((p.pos, p.kind == kamaitachi::GUST));
                                done = true;
                                break;
                            }
                            // La petite boule de feu s'eteint sur qui ne craint pas le feu.
                            if p.kind == 1 && mk::fire_immune(m.kind) {
                                done = true;
                                break;
                            }
                            if let Some(t) = p.tip {
                                tipped.push((t, None, Some(m.id)));
                            }
                            let (armor, tough) = montures::defense(&self.world, m);
                            // La boule renvoyee par un joueur tue l'okubi ; elle explose sur ce qu'elle touche.
                            let raw = if p.kind == okubi::FIREBALL && m.kind == mk::OKUBI && p.owner.is_some() { okubi::RETURNED } else { impact(p, &mut crits) };
                            // Le yari lance porte son Empalement.
                            let raw = raw + if p.kind == 2 { crate::bonus_vs(p.ench, m.kind) } else { 0.0 };
                            ryujin::aim_head(m, p.pos - p.vel * DT, p.vel);
                            let d = taken(m, items::mitigate(raw, armor, tough));
                            m.hp -= d;
                            m.hurt_cd = 0.35;
                            // G9 : le gaki que blesse le tir d'une creature s'en prend a elle (voir `gaki`).
                            if let Some(by) = p.by.filter(|_| m.kind == mk::GAKI && p.owner.is_none()) {
                                gaki_calls.push((m.id, by));
                            }
                            // Le coup qui tue decide de la rekōdo (voir `chikuonki`).
                            if m.hp <= 0.0 && m.kind == mk::BOMBYX && p.kind == 0 && p.by.is_some_and(|b| archers.contains(&b)) {
                                m.record = 1;
                            } else if m.hp <= 0.0 && p.kind == okubi::FIREBALL && m.kind == mk::OKUBI && p.owner.is_some() {
                                m.record = 2;
                            }
                            if p.kind == okubi::FIREBALL {
                                blasts.push(p.pos);
                            }
                            // Le tir d'un joueur : la creature lui revient s'il l'abat (lastHurtByPlayer).
                            if let Some(o) = p.owner.filter(|o| self.clients.contains_key(o)) {
                                m.slayer = Some((o, 0));
                                // L'emaki : le trait qui touche, celui qui abat (de loin, a plusieurs, la boule
                                // rendue).
                                use shared::emaki::ev;
                                if p.kind == 0 {
                                    self.emaki_due.push((o, ev::SHOOT_ARROW));
                                }
                                if m.hp <= 0.0 {
                                    if p.kind == okubi::FIREBALL && m.kind == mk::OKUBI {
                                        self.emaki_due.push((o, ev::RETURN_TO_SENDER));
                                    }
                                    if p.kind == 0 {
                                        p.slain.push(m.kind);
                                        let far = self.clients.get(&o).is_some_and(|c| (Vec3::from(c.pos) - m.pos).length() >= 50.0);
                                        if far && mk::bone_kind(m.kind) {
                                            self.emaki_due.push((o, ev::SNIPER_DUEL));
                                        }
                                    }
                                    if p.bolt {
                                        if m.kind == mk::NOBUSHI {
                                            self.emaki_due.push((o, ev::WHO_PILLAGER));
                                        }
                                        if p.slain.iter().filter(|k| **k == mk::MAKURA).count() >= 2 {
                                            self.emaki_due.push((o, ev::TWO_BIRDS));
                                        }
                                        let mut kinds = p.slain.clone();
                                        kinds.sort_unstable();
                                        kinds.dedup();
                                        if kinds.len() >= 5 {
                                            self.emaki_due.push((o, ev::ARBALISTIC));
                                        }
                                    }
                                }
                            }
                            // L'okami ne fuit pas : il se fache (voir `compagnons`).
                            if m.kind != mk::OKAMI && !mk::hostile(m.kind) {
                                m.panic = 4.0;
                                m.flee_from = p.pos - p.vel.normalize_or_zero() * 4.0;
                            }
                            if let Some(o) = p.owner {
                                pet_hits.push((m.id, o));
                            }
                            if let Some(by) = p.by {
                                spat.push((m.id, by));
                            }
                            if let (mk::BEE, Some(owner)) = (m.kind, p.owner) {
                                Self::provoke_bee(m, owner, (m.id as f64 * 0.618).fract());
                            }
                            let push = 5.0 + 12.0 * p.ench.level(shared::ench::PUNCH) as f64;
                            m.vel += (Vec3::new(p.vel.x, 0.0, p.vel.z).normalize_or_zero() * push + Vec3::Y * 3.0) * trait_k;
                            // Flamme : la cible brule cinq secondes ; Canalisation : la foudre tombe sur elle pendant l'orage.
                            if (p.ench.level(shared::ench::FLAME) > 0 || p.kind == 1) && !mk::fire_immune(m.kind) {
                                m.fire = m.fire.max(100);
                            }
                            if p.ench.level(shared::ench::CHANNELING) > 0 && storm {
                                bolts.push(m.pos);
                                // Le villageois foudroye par son yari : exploit (ChanneledLightningTrigger).
                                if m.kind == mk::VILLAGER {
                                    if let Some(o) = p.owner.filter(|o| self.clients.contains_key(o)) {
                                        self.emaki_due.push((o, shared::emaki::ev::VERY_FRIGHTENING));
                                    }
                                }
                            }
                            hurt.push(m.id);
                            if let Some(o) = p.owner.filter(|_| p.kind == HARPON) {
                                prises.push((o, gestes::Prise::Bete(m.id)));
                            }
                            if p.pierce > 0 && p.kind == 0 {
                                p.pierce -= 1;
                                p.pierced.push(m.id);
                                continue;
                            }
                            done = true;
                            in_flesh = true;
                            break;
                        }
                    }
                }
            }
            if let Some(b) = plant_at.filter(|_| done && !in_flesh && p.age <= shared::jet::VOL) {
                p.planted = Some((0.0, b));
                p.vel = p.vel.normalize_or_zero() * 0.01;
                p.crit = false;
                replant.push((p.id, p.pos, p.vel, p.kind | PLANTED));
                continue;
            }
            if done {
                gone.push(p.id);
                if p.kind == sazae::BULLET {
                    pops.push(p.pos);
                    continue;
                }
                if (6..=9).contains(&p.kind) || matches!(p.kind, kamaitachi::KAZEDAMA | kamaitachi::GUST) {
                    continue;
                }
                // Une fiole eclate la ou elle s'arrete.
                if p.kind == 5 {
                    if let Some(st) = p.stack.take() {
                        shattered.push((p.pos, st, None));
                    }
                    continue;
                }
                // Une fleche qui touche est perdue, un kunai une fois sur deux ; la lance se recupere toujours,
                // et revient seule a son lanceur avec la Loyaute.
                let keep = !in_flesh || p.kind == 2 || p.kind == TOMAHAWK || (p.kind == 3 && luck);
                let loyal = p.kind == 2 && p.ench.level(shared::ench::LOYALTY) > 0;
                if let Some(st) = p.stack.take().filter(|_| keep && (p.age <= shared::jet::VOL || loyal)) {
                    match p.owner.filter(|_| loyal) {
                        Some(o) => homing.push((p.pos, o, st, p.ench.level(shared::ench::LOYALTY))),
                        None => left.push((p.pos, st)),
                    }
                }
            }
        }
        self.projs.retain(|p| !gone.contains(&p.id));
        for (id, prise) in prises {
            self.harpon_tire(id, prise);
        }
        self.shots_meet();
        for (id, pos, vel, kind) in replant {
            self.broadcast(ServerMsg::ProjSpawn { id, pos: pos.to_array(), vel: vel.to_array(), kind }, None);
        }
        self.pick_planted();
        for (id, pos, vel) in courses.into_iter().filter(|c| !gone.contains(&c.0)) {
            self.broadcast(ServerMsg::ProjSpawn { id, pos: pos.to_array(), vel: vel.to_array(), kind: sazae::BULLET }, None);
        }
        for id in gone {
            self.broadcast(ServerMsg::ProjRemove { id }, None);
        }
        for at in pops {
            self.sound(cell(at), shared::proto::sound::SAZAE, 4);
        }
        for (id, knock) in bullet_hits {
            self.bullet_hits_player(id, knock);
        }
        // Comme dans Minecraft, la difficulte ne regle que les projectiles des creatures, pas ceux des joueurs.
        let leger = if self.vrais_chocs() { 0.04 } else { 1.0 };
        for (id, dmg, knock, tireur, kind, owner) in hits {
            let knock = knock * leger;
            // Le tir d'un coequipier, sans tir ami, ne blesse pas (G12).
            if owner.is_some_and(|o| self.friendly_spared(o, id)) {
                continue;
            }
            // Qui a tire : un joueur, une creature, ou personne (un lanceur).
            // L'arc ou le dokyu nomme du tireur (death.attack.arrow.item).
            self.blame_with = owner.and_then(|o| self.clients.get(&o)).and_then(|c| c.inv[c.sel]).and_then(|st| self.names.get(&st.name).cloned());
            self.blame = match owner {
                Some(o) => self.clients.get(&o).map(|c| crate::sommeil::Auteur::joueur(&c.name)),
                None => tireur,
            };
            // G24 : le message du projectile (arrow, fireball, trident ; le crachat et la rafale sont des coups).
            self.blame_msg = match kind {
                1 => Some("fireball"),
                k if k == okubi::FIREBALL => Some("fireball"),
                2 => Some("trident"),
                k if k == montures::SPIT || k == kamaitachi::GUST => Some("mob"),
                _ => None,
            };
            // La boule de feu met le feu cinq secondes.
            if kind == 1 {
                if let Some(c) = self.clients.get_mut(&id) {
                    c.set_fire(100);
                }
            }
            if owner.is_none() {
                self.hurt_player_as(id, dmg, knock, crate::blessure::Dmg::Projectile);
            } else {
                self.hurt(id, dmg, crate::blessure::Dmg::Projectile, knock, false, shared::proto::blow::PLAIN);
                // Les okami de chacun s'en melent.
                if let Some(o) = owner {
                    self.pets_rally(id, compagnons::Foe::Player(o));
                    self.pets_rally(o, compagnons::Foe::Player(id));
                }
            }
        }
        for (c, at, owner, arrow) in struck {
            self.vibrate(at, shared::sasayaki::LAND, owner.map(crate::sasayaki::Who::Shot));
            self.hit_target_by(c, at, arrow);
            // L'emaki : le centre d'une cible, de trente blocs au moins (bullseye).
            if let Some(o) = owner.filter(|_| self.world.get(c) == Some((shared::blocks::TARGET, 15))) {
                if self.clients.get(&o).is_some_and(|p| (Vec3::from(p.pos) - at).length() >= 30.0) {
                    self.emaki_event(o, shared::emaki::ev::BULLSEYE);
                }
            }
            self.trait_sur_la_pomme(c, owner);
            // Le bonsho sonne sous la fleche qui le frappe la ou il le faut (BellBlock.onProjectileHit).
            if let Some((_, m)) = self.world.get(c).filter(|(b, _)| shared::bonsho::est(*b)) {
                let local = [at.x - c[0] as f64, at.y - c[1] as f64, at.z - c[2] as f64];
                let n = shared::signal::DIRS6[shared::signal::index6([local[0] - 0.5, local[1] - 0.5, local[2] - 0.5]) as usize];
                if shared::bonsho::proper_hit(m, n, local[1]) {
                    self.ring_bell_from(c, Some(n));
                }
            }
            // Le suishō carillonne sous la fleche (AmethystBlock.onProjectileHit).
            if self.world.get(c).is_some_and(|(b, _)| matches!(b, shared::suisho::SUISHO_BLOCK | shared::suisho::BUDDING)) {
                self.sound(c, shared::proto::sound::SUISHO, 0);
            }
            // Une fleche brise la jarre haniwa qu'elle touche (DecoratedPotBlock.onProjectileHit), si la regle
            // `projectiles_casseurs` le permet (Projectile.mayBreak).
            let may_break = self.game.on(shared::gamerules::PROJECTILES_BREAK_BLOCKS);
            if may_break && self.world.get(c).is_some_and(|(b, _)| b == shared::haniwa::HANIWA) {
                self.haniwa_shatter(c);
            }
            // Une fleche casse le bouton de glycine celeste qu'elle touche (ChorusFlowerBlock.onProjectileHit).
            if may_break && self.world.get(c).is_some_and(|(b, _)| b == shared::glycine::BUD) {
                self.break_block(c, true);
            }
        }
        for (id, by) in shards {
            self.crystal_struck(id, by, false);
        }
        for id in hung_hits {
            self.hang_shot(id);
        }
        for id in stands {
            self.yoroi_break(id, true, true);
        }
        // La boule du Ryujin : une brume de 3 blocs qui gagne jusqu'a 7 en 600 ticks (DragonFireball.onHit).
        for at in breaths {
            self.breath_cloud(at, 3.0, 4.0 / 600.0, 600);
        }
        // L'explosion des boules d'okubi : puissance 1, du feu si les creatures touchent au monde (LargeFireball.onHit).
        for at in blasts {
            self.blast = 2;
            let fire = self.game.on(shared::gamerules::MOB_GRIEFING);
            self.explode_with(at, okubi::POWER, fire);
        }
        for f in fires {
            self.ignite(f);
        }
        for c in kindled {
            self.light_candle(c);
        }
        for id in hurt {
            self.broadcast(ServerMsg::MobHurt { id }, None);
        }
        // Un okami touche se fache ; ceux du tireur s'en prennent a sa cible.
        for (mob, shooter) in pet_hits {
            self.pet_struck(mob, compagnons::Foe::Player(shooter));
            self.pets_rally(shooter, compagnons::Foe::Mob(mob));
            self.steed_struck(mob, compagnons::Foe::Player(shooter));
            self.monster_struck(mob, shooter);
        }
        // Les creatures touchees par un crachat de kamoshika : l'okami se fache, la kamoshika riposte.
        for (mob, by) in spat {
            self.pet_struck(mob, compagnons::Foe::Mob(by));
            self.steed_struck(mob, compagnons::Foe::Mob(by));
            self.nio_struck(mob, compagnons::Foe::Mob(by));
            self.trader_struck(mob, compagnons::Foe::Mob(by));
            self.nobushi_struck(mob, compagnons::Foe::Mob(by));
        }
        for (pos, st) in left {
            self.spawn_drop(pos, Vec3::ZERO, st, 0.6);
        }
        for (g, by) in gaki_calls {
            self.gaki_mob_struck(g, by);
        }
        for (kind, at, owner, item) in landed {
            self.vibrate(at, shared::sasayaki::LAND, owner.map(crate::sasayaki::Who::Shot));
            match kind {
                // L'oeuf : un petit une fois sur huit, quatre une fois sur 32 de ces fois-la, du climat de l'oeuf.
                7 if self.rng.range(0, 8) == 0 => {
                    let n = if self.rng.range(0, 32) == 0 { 4 } else { 1 };
                    for _ in 0..n {
                        self.hatch(at, item.unwrap_or(items::EGG));
                    }
                }
                // La perle : son lanceur y est transporte, et le choc lui coute 5 points.
                8 => {
                    if let Some(o) = owner {
                        let dim = self.dim;
                        // Une fois sur vingt, une tama-mushi nait la ou il se tenait (voir `tamamushi`).
                        if let Some(from) = self.clients.get(&o).filter(|c| c.ready && !c.dead && c.dim == dim).map(|c| Vec3::from(c.pos)) {
                            self.pearl_mite(from);
                        }
                        if let Some(c) = self.clients.get_mut(&o).filter(|c| c.ready && !c.dead && c.dim == dim) {
                            c.pos = at.to_array();
                            c.fall_peak = at.y;
                            c.send(ServerMsg::Teleport { pos: c.pos });
                            self.hurt(o, 5.0, crate::blessure::Dmg::Fall, Vec3::ZERO, false, shared::proto::blow::PLAIN);
                        }
                    }
                }
                // La fiole d'experience : 3 a 11 points en orbes.
                9 => {
                    let n = 3 + self.rng.range(0, 5) as u32 + self.rng.range(0, 5) as u32;
                    self.spawn_xp(at, n);
                }
                _ => {}
            }
        }
        for id in creaks {
            self.kodama_struck(id);
        }
        for (at, gust) in bursts {
            self.wind_burst(at, gust);
        }
        for (id, owner) in blinks {
            if let Some(i) = self.mobs.iter().position(|m| m.id == id) {
                let mut m = self.mobs.swap_remove(i);
                self.shade_blink(&mut m);
                if owner.is_some() {
                    m.target = owner;
                }
                self.mobs.push(m);
            }
        }
        for (at, st, direct) in shattered {
            self.shatter(at, st, direct);
        }
        for (potion, player, mob) in tipped {
            if potion == HOTARU_TIP {
                let glow = shared::effects::Effect::new(shared::effects::GLOWING, 0, 200);
                if let Some(id) = player {
                    self.apply_effect(id, glow.clone(), 1.0);
                }
                if let Some(id) = mob {
                    self.mob_effect(id, glow, 1.0);
                }
                continue;
            }
            // L'effet entier d'une fleche de samourai.
            if let Some(e) = bushi::own_effect(potion) {
                if let Some(id) = player {
                    self.apply_effect(id, e.clone(), 1.0);
                }
                if let Some(id) = mob {
                    self.mob_effect(id, e, 1.0);
                }
                continue;
            }
            let st = shared::potion::stack(items::TIPPED_ARROW, potion);
            self.tipped_hit(&st, player, mob);
        }
        for id in burn_players {
            if let Some(c) = self.clients.get_mut(&id) {
                c.set_fire(100);
            }
        }
        for at in bolts {
            let cell = [at.x.floor() as i32, at.y.floor() as i32, at.z.floor() as i32];
            if self.precip_at(cell) == crate::meteo::Precip::Rain {
                self.lightning(cell);
            }
        }
        for (pos, owner, st, loyalty) in homing {
            if loyalty == 0 {
                // Revenue : elle retourne dans l'inventaire de son lanceur (ou tombe a ses pieds).
                self.give(owner, st);
                continue;
            }
            let id = self.next_drop;
            self.next_drop += 1;
            self.broadcast(ServerMsg::ProjSpawn { id, pos: pos.to_array(), vel: [0.0; 3], kind: 4 }, None);
            let ench = st.ench;
            self.projs.push(Proj { id, pos, vel: Vec3::ZERO, age: 0.0, kind: 4, dmg: 0.0, crit: false, owner: Some(owner), stack: Some(st), ench, tip: None, planted: None, pierce: 0, pierced: Vec::new(), slain: Vec::new(), bolt: false, aim: None, by: None, tireur: None });
        }
        // Les lances qui reviennent : leur cap change, les joueurs le suivent.
        if self.tick % 4 == 0 {
            let msgs: Vec<ServerMsg> = self.projs.iter().filter(|p| p.kind == 4).map(|p| ServerMsg::ProjSpawn { id: p.id, pos: p.pos.to_array(), vel: p.vel.to_array(), kind: 4 }).collect();
            for m in msgs {
                self.broadcast(m, None);
            }
        }
    }

    /// Blesse un joueur (avec une courte invulnerabilite) et le repousse : coup de creature, projectile de
    /// creature, explosion. La difficulte en regle la force (comme dans Minecraft, ou elle ne touche pas les
    /// coups des joueurs).
    pub(crate) fn hurt_player(&mut self, id: u32, dmg: f64, knock: Vec3) {
        self.hurt_player_as(id, dmg, knock, crate::blessure::Dmg::Attack);
    }

    /// Comme `hurt_player`, avec le genre du degat (fleche, explosion...).
    pub(crate) fn hurt_player_as(&mut self, id: u32, dmg: f64, knock: Vec3, kind: crate::blessure::Dmg) {
        let dmg = shared::rules::scale_damage(dmg, self.rules.difficulty);
        if dmg > 0.0 {
            self.hurt(id, dmg, kind, knock, false, shared::proto::blow::PLAIN);
        }
    }

    /// Porte un coup a un joueur. `axe` : une hache abat le bouclier qui la pare ; `kind` : le genre
    /// du coup, montre aux autres joueurs (voir `shared::proto::blow`).
    pub(crate) fn strike(&mut self, id: u32, dmg: f64, knock: Vec3, axe: bool, kind: u8) -> Struck {
        self.hurt(id, dmg, crate::blessure::Dmg::Attack, knock, axe, kind)
    }

    /// Detruit les blocs fragiles dans le rayon et blesse ce qui s'y trouve.
    /// Lance un projectile. `owner` : le joueur qui tire ; `stack` : ce qui restera au sol.
    pub(crate) fn spawn_shot(&mut self, pos: Vec3, vel: Vec3, kind: shared::mobs::Espece, dmg: f64, owner: Option<u32>, stack: Option<Stack>) {
        self.spawn_shot_crit(pos, vel, kind, dmg, false, owner, stack);
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn spawn_shot_crit(&mut self, pos: Vec3, vel: Vec3, kind: shared::mobs::Espece, dmg: f64, crit: bool, owner: Option<u32>, stack: Option<Stack>) {
        let id = self.next_drop;
        self.next_drop += 1;
        self.broadcast(ServerMsg::ProjSpawn { id, pos: pos.to_array(), vel: vel.to_array(), kind }, None);
        // Le tir fait vibrer (PROJECTILE_SHOOT), sauf celui d'un joueur accroupi.
        if !owner.is_some_and(|o| self.clients.get(&o).is_some_and(|c| c.sneaking)) {
            self.vibrate(pos, shared::sasayaki::SHOOT, owner.map(crate::sasayaki::Who::Player));
        }
        self.projs.push(Proj { id, pos, vel, age: 0.0, kind, dmg, crit, owner, stack, ench: shared::ench::Ench::NONE, tip: None, planted: None, pierce: 0, pierced: Vec::new(), slain: Vec::new(), bolt: false, aim: None, by: None, tireur: None });
    }

    /// Qui est cette creature, pour le message de mort et le carnet.
    pub(crate) fn auteur(&self, id: u32) -> Option<crate::sommeil::Auteur> {
        self.mobs.iter().find(|m| m.id == id).map(crate::sommeil::Auteur::creature)
    }

    /// Le dernier projectile lance l'est par cette creature : il ne la touche pas, et porte son nom.
    fn signe_le_tir(&mut self, by: u32) {
        let tireur = self.auteur(by);
        if let Some(p) = self.projs.last_mut() {
            p.by = Some(by);
            p.tireur = tireur;
        }
    }

    /// Le dernier projectile lance est une ya enduite de ce remede.
    pub(crate) fn tip_last_proj(&mut self, potion: u16) {
        if let Some(p) = self.projs.last_mut() {
            p.tip = Some(potion);
        }
    }

    /// Donne au dernier projectile lance les enchantements de l'arme.
    pub(crate) fn enchant_last_proj(&mut self, ench: shared::ench::Ench) {
        if let Some(p) = self.projs.last_mut() {
            p.ench = ench;
        }
    }

    pub(crate) fn explode(&mut self, at: Vec3, r: f64) {
        self.explode_with(at, r, false);
    }

    /// Une explosion de puissance `r`, comme celle de Minecraft (ServerExplosion) :
    /// - 1 352 rayons partent du centre ; chacun a une force de r x (0,7 a 1,3) et perd, a chaque pas de
    ///   0,3 bloc, (resistance du bloc + 0,3) x 0,3, plus 0,225 ; un bloc traverse avec encore de la force
    ///   saute. Dans l'eau (resistance 100), rien ne saute ;
    /// - ce qui est a moins de 2r est blesse selon sa distance et la part de son corps a decouvert :
    ///   i = (1 - distance / 2r) x decouvert, degats ((i^2 + i) / 2) x 7 x 2r + 1, recul i ;
    /// - un bloc saute en laissant son objet une fois sur r ; l'explosif touche s'amorce (mèche de 0,5 a
    ///   1,5 s) ; avec `fire`, un bloc d'air sur trois au-dessus d'un sol prend feu.
    pub(crate) fn explode_with(&mut self, at: Vec3, r: f64, fire: bool) {
        let c = cell(at);
        self.vibrate(at, shared::sasayaki::DIE, None);
        // L'explosion d'Orochi ou de ses cranes : il ne la craint pas ; celle du crane bleu brise presque tout.
        let skull = std::mem::take(&mut self.blast_skull);
        self.io_chain(at, r);
        self.sound(c, shared::proto::sound::EXPLOSION, 0);
        let resistance = |b: B| -> f64 {
            if shared::mods::is_mod_block(b) {
                return items::hardness(b).max(0.0);
            }
            let r = shared::props::props(b).map_or(0.0, |p| p.resistance as f64);
            if skull == 2 && !orochi::immune(b) { r.min(0.8) } else { r }
        };
        let mut blown: Vec<[i32; 3]> = Vec::new();
        let mut seen: HashSet<[i32; 3]> = HashSet::new();
        // Le daihachi a poudre : les rails et les blocs qui les portent ne retiennent rien et ne sautent pas.
        let spare = std::mem::take(&mut self.spare_rails);
        let railed = |w: &World, q: [i32; 3]| {
            let rail = |p: [i32; 3]| w.get(p).is_some_and(|(b, _)| shared::signal::is_rail(b));
            rail(q) || rail([q[0], q[1] + 1, q[2]])
        };
        for i in 0..16 {
            for j in 0..16 {
                for k in 0..16 {
                    if !(i == 0 || i == 15 || j == 0 || j == 15 || k == 0 || k == 15) {
                        continue;
                    }
                    let dir = Vec3::new(i as f64 / 15.0 * 2.0 - 1.0, j as f64 / 15.0 * 2.0 - 1.0, k as f64 / 15.0 * 2.0 - 1.0).normalize();
                    let mut power = r * (0.7 + self.rng.d() * 0.6);
                    let mut p = at;
                    while power > 0.0 {
                        let q = cell(p);
                        let Some((b, _)) = self.world.get(q) else { break };
                        if b != AIR {
                            let kept = spare && railed(&self.world, q);
                            power -= (if kept { 0.0 } else { resistance(b) } + 0.3) * 0.3;
                            if power > 0.0 && !kept && seen.insert(q) {
                                blown.push(q);
                            }
                        }
                        p += dir * 0.3;
                        power -= 0.225_000_01;
                    }
                }
            }
        }
        // Les blessures, avant que les blocs ne sautent (ils abritent encore).
        let diameter = 2.0 * r;
        let exposure = |world: &World, centre: Vec3, pos: Vec3, hw: f64, h: f64| -> f64 {
            let (sx, sy) = (1.0 / (hw * 2.0 * 2.0 + 1.0), 1.0 / (h * 2.0 + 1.0));
            let (ox, oz) = ((1.0 - (1.0 / sx).floor() * sx) / 2.0, (1.0 - (1.0 / sx).floor() * sx) / 2.0);
            let (mut hits, mut total) = (0, 0);
            let mut x = 0.0;
            while x <= 1.0 {
                let mut y = 0.0;
                while y <= 1.0 {
                    let mut z = 0.0;
                    while z <= 1.0 {
                        let pt = Vec3::new(pos.x - hw + x * hw * 2.0 + ox, pos.y + y * h, pos.z - hw + z * hw * 2.0 + oz);
                        if shared::path::sees(world, pt, centre) {
                            hits += 1;
                        }
                        total += 1;
                        z += sx;
                    }
                    y += sy;
                }
                x += sx;
            }
            if total == 0 { 0.0 } else { hits as f64 / total as f64 }
        };
        let victims: Vec<(u32, Vec3, f64)> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == self.dim).map(|(id, c)| (*id, Vec3::from(c.pos), c.scale())).collect();
        let mut roses = Vec::new();
        // Sur la Terre, chacun est souffle dans sa propre grille : une couture n'abrite personne.
        let globe = shared::terre::globe(self.dim);
        let centre = at;
        let vu = |p: Vec3| if globe { crate::coutures::lu_de(centre, p) } else { centre };
        for (id, p, k) in victims {
            let at = vu(p);
            let dist = p.distance(at) / diameter;
            if dist > 1.0 {
                continue;
            }
            let impact = (1.0 - dist) * exposure(&self.world, at, p, 0.3 * k, 1.8 * k);
            let dmg = (impact * impact + impact) / 2.0 * 7.0 * diameter + 1.0;
            let dir = (p + Vec3::Y * (1.62 * k) - at).normalize_or_zero();
            // La Protection contre les explosions retient 15 % du recul par niveau porte.
            let steady = self.clients.get(&id).map_or(0.0, |c| 0.15 * c.worn(shared::ench::BLAST_PROTECTION) as f64 + c.attrs.value(shared::zokusei::EXPLOSION_KNOCKBACK_RESISTANCE, 0.0));
            // G24 : le futon qui saute hors de la surface (bad_respawn_point).
            if self.blast == 0 {
                self.blame_msg = Some("badRespawnPoint");
            }
            self.hurt_player_as(id, dmg, dir * impact * 20.0 * (1.0 - steady).max(0.0), crate::blessure::Dmg::Explosion);
            // G22 : tue par le souffle d'un crane d'Orochi, il laisse un kuro-higanbana (LivingEntity.createWitherRose).
            if skull > 0 && self.clients.get(&id).is_some_and(|c| c.dead) {
                roses.push(p);
            }
        }
        let mut hurt_mobs = Vec::new();
        let mut hurt_vehicles = Vec::new();
        let mut shards = Vec::new();
        let mut stands = Vec::new();
        let mut blasts = Vec::new();
        let mut charged = self.charged;
        for i in 0..self.mobs.len() {
            let (pos, kind) = (self.mobs[i].pos, self.mobs[i].kind);
            let at = vu(pos);
            let dist = pos.distance(at) / diameter;
            if dist > 1.0 {
                continue;
            }
            // G105 : l'entite accrochee tombe, son objet avec elle (voir `kakeru`).
            if shared::kakeru::is(kind) {
                blasts.push(self.mobs[i].id);
                continue;
            }
            if shared::kazari::is(kind) {
                continue;
            }
            // Un cristal souffle disparait sans eclater a son tour (voir `ryujin`).
            if kind == mk::REISEKI {
                if self.mobs[i].hp > 0.0 {
                    shards.push(self.mobs[i].id);
                }
                continue;
            }
            // Le Ryujin mourant ne craint plus rien.
            if ryujin::dying(&self.mobs[i]) {
                continue;
            }
            if skull > 0 && kind == mk::OROCHI {
                continue;
            }
            let (hw, h) = mk::size(kind);
            let impact = (1.0 - dist) * exposure(&self.world, at, pos, hw, h);
            // Le yoroi-kake souffle se brise, sans rendre l'objet (ArmorStand.hurtServer, IS_EXPLOSION).
            if kind == mk::YOROI_KAKE {
                if impact > 0.0 && self.mobs[i].hp > 0.0 {
                    stands.push(self.mobs[i].id);
                }
                continue;
            }
            if mk::vehicle(kind) {
                hurt_vehicles.push((self.mobs[i].id, (impact * impact + impact) / 2.0 * 7.0 * diameter + 1.0));
                continue;
            }
            let m = &mut self.mobs[i];
            let d = taken(m, (impact * impact + impact) / 2.0 * 7.0 * diameter + 1.0);
            let alive = m.hp > 0.0;
            m.hp -= d;
            if skull > 0 && alive && m.hp <= 0.0 {
                roses.push(pos);
            }
            // Le chōchin charge decapite la premiere creature a tete qu'il tue.
            if charged && m.hp <= 0.0 && shared::dokuro::head_of(m.kind).is_some() {
                m.beheaded = true;
                charged = false;
            }
            // G22 : la resistance au souffle retient sa part (ServerExplosion : EXPLOSION_KNOCKBACK_RESISTANCE).
            let brace = (1.0 - m.attrs.value(shared::zokusei::EXPLOSION_KNOCKBACK_RESISTANCE, 0.0)).max(0.0);
            m.vel += (pos + Vec3::Y * h * 0.85 - at).normalize_or_zero() * impact * 20.0 * brace * shared::physics::ELAN;
            hurt_mobs.push(m.id);
        }
        for at in roses {
            self.kuro_higanbana(at);
        }
        // Les charges amorcees sont soufflees, depuis leur base (ServerExplosion.hurtEntities : PrimedTnt).
        let pushes: Vec<(usize, Vec3)> = self
            .world
            .falling
            .iter()
            .enumerate()
            .map(|(i, f)| (i, f, vu(f.pos)))
            .filter(|(_, f, at)| f.fuse.is_some() && f.pos.distance(*at) < diameter)
            .map(|(i, f, at)| (i, (f.pos - at).normalize_or_zero() * (1.0 - f.pos.distance(at) / diameter) * exposure(&self.world, at, f.pos, 0.49, 0.98) * 20.0))
            .collect();
        for (i, push) in pushes {
            self.world.falling[i].vel += push;
        }
        // Les objets au sol a portee et a decouvert sautent, sauf l'etoile d'Orochi (ItemEntity.hurtServer).
        let burst: Vec<u32> = self
            .drops
            .iter()
            .filter(|d| d.stack.id != items::OROCHI_HOSHI && d.pos.distance(at) < diameter && exposure(&self.world, at, d.pos, 0.125, 0.25) > 0.0)
            .map(|d| d.id)
            .collect();
        if !burst.is_empty() {
            self.drops.retain(|d| !burst.contains(&d.id));
            for id in burst {
                self.broadcast(ServerMsg::DropRemove { id }, None);
            }
        }
        for id in hurt_mobs {
            self.broadcast(ServerMsg::MobHurt { id }, None);
        }
        for (id, dmg) in hurt_vehicles {
            self.hurt_vehicle(id, dmg, false, true);
        }
        for id in shards {
            self.crystal_struck(id, None, true);
        }
        for id in blasts {
            self.hang_blast(id);
        }
        for id in stands {
            self.yoroi_break(id, false, true);
        }
        // Les blocs sautent, dans le desordre.
        for k in (1..blown.len()).rev() {
            blown.swap(k, self.rng.range(0, k as i32 + 1) as usize);
        }
        // Le genre de l'explosion : un explosif ne perd rien de son butin (sauf regle), une creature n'abime rien
        // sans la regle degats_des_creatures.
        let kind = std::mem::take(&mut self.blast);
        let (decay, breaks) = match kind {
            1 => (self.game.on(shared::gamerules::TNT_EXPLOSION_DROP_DECAY), true),
            2 => (self.game.on(shared::gamerules::MOB_EXPLOSION_DROP_DECAY), self.game.on(shared::gamerules::MOB_GRIEFING)),
            // Le souffle du rappel du Ryujin n'abime rien (ExplosionInteraction.NONE).
            3 => (false, false),
            _ => (self.game.on(shared::gamerules::BLOCK_EXPLOSION_DROP_DECAY), true),
        };
        if !breaks || self.world.fige() {
            blown.clear();
        }
        for p in &blown {
            let Some((b, bm)) = self.world.get(*p) else { continue };
            if b == AIR {
                continue;
            }
            // L'explosif souffle s'amorce d'une meche courte : 10 a 29 ticks (TntBlock.wasExploded).
            if b == EXPLOSIVE {
                let fuse = self.rng.range(10, 30) as f64 / 20.0;
                self.prime(*p, fuse);
                continue;
            }
            // Le pied d'un futon ne rend rien lui-meme ; son chevet, reste seul, se defait aussitot et rend le futon
            // entier, quoi qu'il en soit du butin de l'explosion.
            let foot = blocks::is_bed(b) && bm & (blocks::BED_PAIR | blocks::BED_HEAD) == blocks::BED_PAIR;
            // Une pierre a ishi-mushi soufflee libere toujours son ver (elle ne rend rien d'autre).
            // Le jūbako tombe toujours entier.
            let keep = foot || shared::mushi::is(b) || shared::jubako::is(b) || shared::tokonoma::is(b) || b == shared::kakejiku::KAKEJIKU || !decay || self.rng.chance(1.0 / r.max(1.0));
            self.break_block(*p, keep);
        }
        if fire {
            for p in &blown {
                let below = [p[0], p[1] - 1, p[2]];
                let air = self.world.get(*p).is_some_and(|x| x.0 == AIR);
                let floor = self.world.get(below).is_some_and(|(b, m)| blocks::solid(b, m));
                if air && floor && self.rng.range(0, 3) == 0 {
                    self.ignite(*p);
                }
            }
        }
    }

    /// Coup porte par un joueur.
    #[cfg(test)]
    pub(crate) fn attack(&mut self, id: u32, mob_id: u32) {
        self.attack_with(id, mob_id, false);
    }

    /// Coup porte par un joueur a une creature. `sprint` : porte en courant.
    pub(crate) fn attack_with(&mut self, id: u32, mob_id: u32, sprint: bool) {
        // G17 : le sawari retient le coup, sans en souffrir ; les autres entites techniques ne se frappent pas.
        if self.kazari_touch(id, mob_id, true) {
            return;
        }
        // Dans le parc d'un pays, rien ne se chasse (voir `pays::Vivant::parc`).
        if self.mobs.iter().any(|m| m.id == mob_id && !mk::hostile(m.kind) && m.pet.owner.is_none() && self.protege(m.pos)) {
            self.info(id, crate::pays::PARC);
            return;
        }
        let now = Instant::now();
        let Some(c) = self.clients.get_mut(&id) else { return };
        // Temps ecoule depuis le coup precedent : il fixe la force de celui-ci.
        let elapsed = now.duration_since(c.last_hit).as_secs_f64();
        if c.dead || c.blocking || elapsed < 0.1 {
            return;
        }
        // Les kiba ne se frappent pas.
        if self.mobs.iter().any(|m| m.id == mob_id && mk::spectral(m.kind)) {
            return;
        }
        // Le cristal reiseki eclate au premier coup (voir `ryujin`) ; le Ryujin mourant ne se frappe plus.
        if let Some(at) = self.mobs.iter().find(|m| m.id == mob_id && m.kind == mk::REISEKI && m.hp > 0.0).map(|m| m.pos + Vec3::Y) {
            if c.eye().distance(at) <= 6.5 {
                c.last_hit = now;
                self.crystal_struck(mob_id, Some(id), false);
            }
            return;
        }
        if self.mobs.iter().any(|m| m.id == mob_id && ryujin::dying(m)) {
            return;
        }
        // Le yoroi-kake tressaille, ou se brise (voir `yoroikake`).
        if self.mobs.iter().any(|m| m.id == mob_id && m.kind == mk::YOROI_KAKE) {
            return self.yoroi_hit(id, mob_id);
        }
        // Le zabuton se defait d'un coup (voir `zabuton`).
        if self.mobs.iter().any(|m| m.id == mob_id && m.kind == mk::ZABUTON) {
            return self.zabuton_hit(id, mob_id);
        }
        // Un vehicule s'use sous les coups (dix fois leurs degats) et se brise au-dela de 40 : il redevient un objet.
        if let Some(m) = self.mobs.iter().find(|m| m.id == mob_id && mk::vehicle(m.kind) && m.hp > 0.0) {
            if c.eye().distance(m.pos) > 6.5 {
                return;
            }
            let w = c.weapon();
            let power = items::charge(elapsed, c.effects.attack_speed(w.speed + c.attrs.delta(shared::zokusei::ATTACK_SPEED, 4.0)));
            let falling = !c.on_ground && !c.fly && c.fall_peak - c.pos[1] > 0.05;
            let amount = (w.dmg + c.effects.melee_bonus() + c.attrs.delta(shared::zokusei::ATTACK_DAMAGE, 1.0)).max(0.0) * power * if falling && power > 0.85 { 1.5 } else { 1.0 };
            let creative = c.mode == shared::rules::CREATIVE;
            c.last_hit = now;
            return self.hurt_vehicle(mob_id, amount, creative, false);
        }
        // On ne frappe pas la monture que l'on mene.
        if c.riding == Some(mob_id) {
            return;
        }
        // Ni le kesaran qui nous aime.
        if self.mobs.iter().any(|m| m.id == mob_id && self.kesaran_spares(m, id)) {
            return;
        }
        let chocs = self.vrais_chocs();
        let Some(c) = self.clients.get_mut(&id) else { return };
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) else { return };
        let (reach, h) = m.dims();
        let held = c.held();
        let w = c.weapon();
        let eye = c.eye();
        if eye.distance(m.pos + Vec3::Y * h * 0.5) > 5.5 + reach + w.reach || m.hurt_cd > 0.0 {
            return;
        }
        // Le kodama lie a son coeur tressaille, sans rien prendre ; l'urushi suinte (voir `kodama`).
        if kodama::invulnerable(m) {
            m.hurt_cd = 0.35;
            c.last_hit = now;
            return self.kodama_struck(mob_id);
        }
        let power = items::charge(elapsed, c.effects.attack_speed(w.speed + c.attrs.delta(shared::zokusei::ATTACK_SPEED, 4.0)));
        let ready = power > 0.85;
        // En courant, l'arme en garde : le coup repousse loin, mais n'est ni critique ni fauchant.
        let sprint = sprint && ready;
        // Coup critique : porte en retombant, l'arme revenue en garde.
        let drop = c.fall_peak - c.pos[1];
        let falling = !c.on_ground && !c.fly && drop > 0.05;
        let ench = c.inv[c.sel].map_or(shared::ench::Ench::NONE, |st| st.ench);
        let t = ((power - 0.2) / 0.8).max(0.0).sqrt();
        let base = (w.dmg + c.effects.melee_bonus() + c.attrs.delta(shared::zokusei::ATTACK_DAMAGE, 1.0)).max(0.0);
        // La massue en tombant : le coup plongeant s'ajoute a l'arme avant le critique, et le coup amortit la chute.
        // La Densite y ajoute un demi-point par bloc de chute et par niveau.
        let smash = if held == Some(items::TETSUBO) && falling { crate::smash(drop, ench) } else { 0.0 };
        if smash > 0.0 {
            c.fall_peak = c.pos[1];
        }
        let crit = falling && ready && !sprint;
        let magic = (crate::sharp(ench) + crate::bonus_vs(ench, m.kind)) * t > 0.0;
        let dmg = (base * power + smash) * if crit { 1.5 } else { 1.0 } + (crate::sharp(ench) + crate::bonus_vs(ench, m.kind)) * t;
        let sweeping = ready && !sprint && c.on_ground && (matches!(held.and_then(items::tool), Some((items::SWORD, _))) || held == Some(items::NAGINATA));
        c.last_hit = now;
        c.exhaustion += 0.1;
        // L'io-mochi plein ne prend rien : il part comme un ballon (voir `iomochi`).
        if iomochi::armored(m) {
            let kb = ench.level(shared::ench::KNOCKBACK) as f64 + c.attrs.value(shared::zokusei::ATTACK_KNOCKBACK, 0.0) + if sprint { 1.0 } else { 0.0 };
            iomochi::launch(m, Vec3::from(c.pos), dmg, kb);
            m.hurt_cd = 0.35;
            let at = cell(m.pos);
            // Le coup sonne selon ce qu'il a avale (16 + sa famille, voir `shared::iomochi::Arch`).
            let arch = m.io.block.and_then(shared::iomochi::arch).map_or(shared::iomochi::Arch::Regular as u8, |a| a as u8);
            self.sound(at, shared::proto::sound::IO_MOCHI, 16 + arch);
            return;
        }
        // L'armure de la creature (l'oni en a 2, l'uma celle de son bajo), comme celle des joueurs.
        let (armor, tough) = montures::defense(&self.world, m);
        ryujin::aim_head(m, eye, Vec3::new(c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos()));
        let d = taken(m, items::mitigate(dmg, armor, tough));
        m.hp -= d;
        c.kiroku.add(shared::kiroku::DAMAGE_DEALT, (d.max(0.0) * 10.0).round() as u64);
        // L'emaki : cinquante coeurs d'un seul coup de tetsubo (overoverkill).
        if smash > 0.0 && d >= 100.0 {
            self.emaki_due.push((id, shared::emaki::ev::OVEROVERKILL));
        }
        // Un equide frappe se cabre une fois sur trois (pas le rakuda).
        if mk::rears(m.kind) && self.rng.range(0, 3) == 0 {
            m.steed.rear = 20;
            m.steed.eat = 0;
        }
        m.hurt_cd = 0.35;
        let from = Vec3::from(c.pos);
        let away = Vec3::new(m.pos.x - from.x, 0.0, m.pos.z - from.z).normalize_or_zero();
        // G22 : le recul des coups de l'attribut (ATTACK_KNOCKBACK) compte comme des niveaux de Recul.
        let kb = ench.level(shared::ench::KNOCKBACK) as f64 + c.attrs.value(shared::zokusei::ATTACK_KNOCKBACK, 0.0);
        let choc = |e: shared::mobs::Espece| shared::physics::ELAN * if chocs { shared::physics::choc(shared::physics::BRAS, crate::gibier::poids(e)) } else { 1.0 };
        m.vel += (away * (if sprint { 12.5 } else { 7.0 } + 6.0 * kb) + Vec3::Y * 5.0) * w.knock * m.knock_k() * (1.0 - m.horde.steady) * choc(m.espece());
        m.slayer = Some((id, ench.level(shared::ench::LOOTING)));
        // L'okami ne fuit pas : il se fache (voir `compagnons`) ; le panda non plus : il riposte (voir `panda`).
        // Un monstre ne fuit pas non plus : il s'en prend a qui l'a frappe (voir `oni::monster_struck`).
        if m.kind != mk::OKAMI && m.kind != mk::PANDA && !(m.kind == mk::HIGUMA && m.age >= 0.0) && !mk::hostile(m.kind) {
            m.panic = 4.0;
            m.flee_from = from;
        }
        // Une neutre frappee, sous la colere universelle, en veut a tous (G11).
        if neutres::neutral(m.kind) && self.game.on(shared::gamerules::UNIVERSAL_ANGER) {
            m.anger_all = neutres::anger_all_ticks(m.id);
        }
        // Une abeille frappee se venge ; le yurei aussi.
        if m.kind == mk::BEE {
            Self::provoke_bee(m, id, (m.id as f64 * 0.618).fract());
        }
        if m.kind == mk::SHADE {
            m.target = Some(id);
        }
        // Aura de feu : 4 secondes de feu par niveau. Fleau des arthropodes : lenteur IV de 1 a 1 + 0,5 x niveau secondes.
        let fire = ench.level(shared::ench::FIRE_ASPECT) as i32;
        if fire > 0 && !mk::fire_immune(m.kind) {
            m.fire = m.fire.max(80 * fire);
        }
        let bane = ench.level(shared::ench::BANE_OF_ARTHROPODS) as f64;
        if bane > 0.0 && crate::arthropod(m.kind) {
            m.fx.add(shared::effects::Effect::new(shared::effects::SLOWNESS, 3, (20.0 * (1.5 + self.rng.d() * 0.5 * (bane - 1.0))) as i32));
        }
        let hit_at = m.pos;
        // Une arme s'use a chaque coup, un outil deux fois plus vite.
        let roll = self.rng.d();
        c.wear(w.wear, roll);
        let mut swept = Vec::new();
        if sweeping {
            // Fauchage : le katana effleure les voisins de la cible, la naginata les frappe a mi-force sur un large arc.
            let (radius, side) = if held == Some(items::NAGINATA) { (2.6, dmg * 0.5) } else { (1.6, crate::swept(ench, dmg, c.attrs.value(shared::zokusei::SWEEPING_DAMAGE_RATIO, 0.0))) };
            for o in self.mobs.iter_mut() {
                if o.id != mob_id && !mk::vehicle(o.kind) && !mk::spectral(o.kind) && o.hurt_cd <= 0.0 && o.pos.distance(hit_at) < radius && o.pos.distance(from) < 6.0 {
                    let d = taken(o, side);
                    o.hp -= d;
                    o.hurt_cd = 0.35;
                    o.vel += (Vec3::new(o.pos.x - from.x, 0.0, o.pos.z - from.z).normalize_or_zero() * 4.0 + Vec3::Y * 3.0) * choc(o.espece());
                    swept.push(o.id);
                }
            }
        }
        for id in swept {
            self.broadcast(ServerMsg::MobHurt { id }, None);
        }
        // Comme Minecraft : les etincelles du coup critique, les bleues du coup enchante, autour de la cible
        // (Player.crit, Player.magicCrit).
        let mid = [hit_at.x, hit_at.y + h * 0.5, hit_at.z];
        let spread = [(reach * 0.5).max(0.2) as f32, (h * 0.5) as f32, (reach * 0.5).max(0.2) as f32];
        if crit {
            self.puffs("critique", mid, spread, 0.2, 48);
        }
        if magic {
            self.puffs("coup_enchante", mid, spread, 0.2, 48);
        }
        self.after_blow(id, held, ench, smash > 0.0, ready);
        if !self.mobs.iter().any(|m| m.id == mob_id) {
            return;
        }
        self.broadcast(ServerMsg::MobHurt { id: mob_id }, None);
        self.villager_hurt(mob_id, id);
        self.nio_struck(mob_id, compagnons::Foe::Player(id));
        self.trader_struck(mob_id, compagnons::Foe::Player(id));
        // Un okami frappe se fache ; ceux du joueur s'en prennent a ce qu'il frappe. La kamoshika lui crache dessus.
        self.pet_struck(mob_id, compagnons::Foe::Player(id));
        self.pets_rally(id, compagnons::Foe::Mob(mob_id));
        self.steed_struck(mob_id, compagnons::Foe::Player(id));
        self.panda_struck(mob_id, id);
        self.higuma_struck(mob_id, id);
        self.monster_struck(mob_id, id);
        // Les epines du shachihoko immobile piquent qui le frappe (voir `shachihoko`).
        self.shachi_spikes(mob_id, id);
    }

    /// Clic droit sur une creature : nourrir un animal adulte le met en mode reproduction.
    pub(crate) fn interact(&mut self, id: u32, mob_id: u32) {
        if self.kazari_touch(id, mob_id, false) {
            return;
        }
        // La tsuna passe avant tout le reste (Mob.interact appelle Entity.interact d'abord).
        if self.leash_interact(id, mob_id) {
            return;
        }
        // La sonnaille se passe au cou d'une bete de l'alpage ; ailleurs, elle sonne.
        if self.clients.get(&id).is_some_and(|c| c.held() == Some(shared::apport::SONNAILLE)) && self.alpage_interact(id, mob_id) {
            return;
        }
        // Le lasso, la batte et le sac servent aussi quand une bete est sous le curseur.
        if self.geste(id, None) {
            return;
        }
        // Puis la nafuda (Mob.checkAndHandleImportantInteractions).
        if self.name_tag(id, mob_id) {
            return;
        }
        // Le yoroi-kake : la piece tenue s'y pose, la main vide la reprend (voir `yoroikake`).
        if self.yoroi_use(id, mob_id) {
            return;
        }
        // Le zabuton : on s'y assied (voir `zabuton`).
        if self.zabuton_use(id, mob_id) {
            return;
        }
        // Un ema de son genre : un petit parait (voir `ema`).
        if self.ema_on_mob(id, mob_id) {
            return;
        }
        // L'ittan-momen : la boule de neige, le furoshiki, les cisailles, y monter, en descendre (voir `ittan`).
        if self.ittan_interact(id, mob_id) {
            return;
        }
        // Un vehicule : on y monte, ou l'on en descend.
        if self.mobs.iter().any(|m| m.id == mob_id && mk::vehicle(m.kind)) {
            return self.vehicle_use(id, mob_id);
        }
        if self.golden_dandelion(id, mob_id) {
            return;
        }
        // La lanterne hantee : le briquet l'allume (voir `chochin`).
        if self.chochin_ignite(id, mob_id) {
            return;
        }
        // Le tsukimono affaibli : la kin-ringo l'exorcise (voir `tsukimono`).
        if self.tsuki_cure(id, mob_id) {
            return;
        }
        // Un equide, un sanglier : l'apprivoiser, le nourrir, le harnacher, le monter (voir `montures`).
        if self.steed_interact(id, mob_id) {
            return;
        }
        // L'io-mochi : le seau, les cisailles, le briquet, le mochi, un bloc (voir `iomochi`).
        if self.daruma_shear(id, mob_id) {
            return;
        }
        if self.nio_repair(id, mob_id) {
            return;
        }
        if self.io_interact(id, mob_id) {
            return;
        }
        // Un poisson : le seau d'eau le prend (voir `mer`).
        if self.fish_bucket_interact(id, mob_id) {
            return;
        }
        // Les vraies betes de la ferme : on les regarde de pres, on les nourrit (voir `etable`).
        if self.regarder_la_bete(id, mob_id) || self.nourrir_la_bete(id, mob_id) {
            return;
        }
        // Les betes de ferme de Suisse : la sonnaille, le foin, la neige (voir `suisse_alpage`).
        if self.alpage_interact(id, mob_id) {
            return;
        }
        // Les creatures de legende de la Suisse (voir `suisse_legendes`).
        if self.rare_interact(id, mob_id) {
            return;
        }
        // Le cerf, le yagi : le seau s'emplit de lait (voir `yagi`).
        if self.milk_interact(id, mob_id) {
            return;
        }
        // Le koke-shika : le bol, les ciseaux (voir `koke`).
        if self.koke_interact(id, mob_id) {
            return;
        }
        // L'inoshishi-bito : le lingot d'or qu'on lui tend (voir `inoshishibito`).
        if self.hito_interact(id, mob_id) {
            return;
        }
        // Le hake brosse une ecaille au senzankō (voir `hakkutsu`).
        if self.hakkutsu_scute(id, mob_id) {
            return;
        }
        // Le kesaran : lui tendre un objet, le lui reprendre (voir `kesaran`).
        if self.kesaran_interact(id, mob_id) {
            return;
        }
        // L'omugai : l'apprivoiser, le nourrir, le harnacher, le monter (voir `omugai`).
        if self.omugai_interact(id, mob_id) {
            return;
        }
        // L'osanshouo : le seau de nettaigyo (voir `osanshouo`).
        if self.osanshouo_interact(id, mob_id) {
            return;
        }
        // L'iruka : le poisson cru (voir `iruka`).
        if self.iruka_interact(id, mob_id) {
            return;
        }
        // Le yamaneko mefiant : le poisson donne de pres (voir `yamaneko`).
        if self.yamaneko_interact(id, mob_id) {
            return;
        }
        // Un okami, un neko : l'apprivoiser, le soigner, le faire asseoir (voir `compagnons`).
        if self.pet_interact(id, mob_id) {
            return;
        }
        // Un karakuri : lui reprendre ce qu'il tient, le cirer, le gratter (voir `karakuri`).
        if self.karakuri_interact(id, mob_id) {
            return;
        }
        // Des ciseaux sur un doro-bushi (voir `bushi`).
        if self.doro_shear(id, mob_id) {
            return;
        }
        let (graine, dim) = (self.world.graine(), self.dim);
        let Some(c) = self.clients.get_mut(&id) else { return };
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) else { return };
        if matches!(m.kind, mk::VILLAGER | mk::GYOSHONIN) {
            if c.dead || c.eye().distance(m.pos) > 6.0 {
                return;
            }
            // Les gens d'Amerique : une quete, des bonbons, sinon le commerce (voir `contes`, `fetes`).
            if self.parler(id, mob_id) || self.quemander(id, mob_id) {
                return;
            }
            return self.open_trade(id, mob_id);
        }
        let Some(st) = c.inv[c.sel] else { return };
        if c.dead || c.eye().distance(m.pos) > 6.0 {
            return;
        }
        // Ciseaux : on tond le tanuki sans lui faire de mal.
        if st.id == items::SHEARS && m.kind == mk::SHEEP {
            // La vraie laine, au kilo (voir `etable`).
            let (at, wool) = (m.pos + Vec3::Y * 0.6, m.fleece());
            if let Some(kilos) = self.mobs.iter().position(|m| m.id == mob_id).and_then(|i| self.tondre(i)) {
                if kilos > 0 {
                    self.spawn_drop(at, Vec3::Y * 2.5, Stack::new(wool as shared::items::Id, kilos), 0.5);
                    self.wear_held(id);
                }
                return;
            }
            let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) else { return };
            let Some(wool) = m.shear_wool() else { return };
            let (at, n) = (m.pos + Vec3::Y * 0.6, self.rng.range(1, 4) as u8);
            self.spawn_drop(at, Vec3::Y * 2.5, Stack::new(wool as shared::items::Id, n), 0.5);
            self.wear_held(id);
            return;
        }
        // Une teinture sur un tanuki qui a sa fourrure, d'une autre couleur : il la prend (DyeItem).
        if let Some(color) = shared::dyes::dye_color(st.id).filter(|c| m.kind == mk::SHEEP && m.shorn <= 0.0 && m.hp > 0.0 && *c != m.pet.variant & 15) {
            m.pet.variant = color;
            if c.mode != shared::rules::CREATIVE {
                c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
                c.inv_dirty = true;
            }
            return;
        }
        // G40 : la mitsubachi nourrie d'un kuro-higanbana se fane, d'un gekka bijin eclos s'empoisonne, au lieu de
        // s'eprendre (Bee.mobInteract, FlowerBlock.getBeeInteractionEffect).
        let bee_fx = match st.id {
            x if m.kind == mk::BEE && x == shared::flowers::KURO_HIGANBANA as shared::items::Id => Some(shared::effects::Effect::new(shared::effects::WITHER, 0, 40)),
            x if m.kind == mk::BEE && x == shared::flowers::GEKKA as shared::items::Id => Some(shared::effects::Effect::new(shared::effects::POISON, 0, 25)),
            _ => None,
        };
        if let Some(e) = bee_fx {
            if c.mode != shared::rules::CREATIVE {
                c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
                c.inv_dirty = true;
            }
            let mid = m.id;
            self.mob_take_effect(mid, e);
            return;
        }
        if !mk::food(m.espece(), st.id) {
            return;
        }
        // Nourrir un petit des contes le fait grandir plus vite : un dixieme du temps restant en moins ; pas s'il est garde petit.
        if m.age < 0.0 {
            if m.age_lock {
                return;
            }
            m.mange_et_grandit();
            c.inv[c.sel] = if st.n > 1 { Some(Stack { n: st.n - 1, ..st }) } else { None };
            c.inv_dirty = true;
            if m.kind == mk::BAKU {
                self.emaki_due.push((id, shared::emaki::ev::FEED_SNIFFLET));
            }
            return;
        }
        // Une bete sauvage qu'on nourrit ne s'en ira plus ; hors de son climat, elle mange, sans faire de petits.
        if m.de_pays() {
            m.pet.kept = true;
            if m.love <= 0.0 && m.breed_cd <= 0.0 {
                let pays = shared::gen::pays_at(graine, m.pos.x.floor() as i32, m.pos.z.floor() as i32);
                let ennui = shared::terre::meteo(dim).then(|| shared::usa::faune::s_y_plait(m.skin, pays)).and_then(Result::err);
                if let Some(pourquoi) = ennui {
                    m.breed_cd = 10.0;
                    c.inv[c.sel] = if st.n > 1 { Some(Stack { n: st.n - 1, ..st }) } else { None };
                    c.inv_dirty = true;
                    c.send(ServerMsg::Info { text: pourquoi.to_string() });
                    return;
                }
            }
        }
        if m.love > 0.0 || m.breed_cd > 0.0 {
            return;
        }
        m.love = mk::LOVE_TIME;
        m.love_by = Some(compagnons::owner_key(&c.account));
        c.inv[c.sel] = if st.n > 1 { Some(Stack { n: st.n - 1, ..st }) } else { None };
        c.inv_dirty = true;
        c.send(ServerMsg::Info { text: "L'animal est pret a se reproduire".to_string() });
    }

    /// La tanpopo doree sur un petit (AgeableMob.canUseGoldenDandelion) : il cesse de grandir, ou reprend ; dans les
    /// deux cas son age revient a celui d'un nouveau-ne. Elle est prise (sauf en creatif) ; deux secondes avant de
    /// pouvoir resservir sur lui.
    fn golden_dandelion(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(c) = self.clients.get_mut(&id) else { return false };
        let Some(st) = c.inv[c.sel].filter(|s| s.id == shared::flowers::KIN_TANPOPO as shared::items::Id) else { return false };
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) else { return false };
        if c.dead || c.eye().distance(m.pos) > 6.0 || m.age >= 0.0 || m.lock_cd > 0.0 || !mk::age_lockable(m.kind) {
            return false;
        }
        m.age_lock = !m.age_lock;
        m.age = -mk::BABY_TIME;
        m.lock_cd = 2.0;
        if c.mode != shared::rules::CREATIVE {
            c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
            c.inv_dirty = true;
        }
        let text = if m.age_lock { "Le petit ne grandit plus" } else { "Le petit grandit de nouveau" };
        c.send(ServerMsg::Info { text: text.to_string() });
        true
    }

    /// Une fois par seconde : deux animaux du meme genre, prets, restes 3 s a moins de 3 blocs l'un de l'autre,
    /// donnent un petit : la mere le porte (voir `portees`), le pere se repose un jour.
    pub(crate) fn breed_cycle(&mut self) {
        let mut born = Vec::new();
        let mut close = vec![false; self.mobs.len()];
        for i in 0..self.mobs.len() {
            if self.mobs[i].love <= 0.0 || self.mobs[i].age < 0.0 || !self.mobs[i].can_mate() {
                continue;
            }
            for j in i + 1..self.mobs.len() {
                if self.mobs[j].love > 0.0 && self.mobs[i].kind == self.mobs[j].kind && !self.couple_possible(i, j) {
                    continue;
                }
                let (a, b) = (&self.mobs[i], &self.mobs[j]);
                // Les pandas ne s'accouplent qu'avec du bambou alentour (PandaBreedGoal.canFindBamboo).
                let bamboo = a.kind != mk::PANDA || (self.panda_has_bamboo(a.pos) && self.panda_has_bamboo(b.pos));
                if b.love > 0.0 && b.age >= 0.0 && b.can_mate() && mk::mates(a.espece(), b.espece()) && a.pos.distance(b.pos) < mk::MATE_CLOSE && bamboo {
                    close[i] = true;
                    close[j] = true;
                    self.mobs[i].mate += 1.0;
                    self.mobs[j].mate += 1.0;
                    if self.mobs[i].mate >= mk::MATE_TIME && self.mobs[j].mate >= mk::MATE_TIME {
                        born.push((mk::offspring(self.mobs[i].espece(), self.mobs[j].espece()), (self.mobs[i].pos + self.mobs[j].pos) * 0.5, i, j));
                        for k in [i, j] {
                            self.mobs[k].love = 0.0;
                            self.mobs[k].mate = 0.0;
                            self.mobs[k].breed_cd = shared::temps::JOUR;
                        }
                    }
                    break;
                }
            }
        }
        for (m, near) in self.mobs.iter_mut().zip(close) {
            if !near {
                m.mate = 0.0;
            }
        }
        for (kind, pos, i, j) in born {
            // Les vraies betes de la ferme portent leur petit le temps qu'il faut (voir `etable`).
            if self.saillie(i, j) {
                continue;
            }
            // Le carnet de qui les a nourris : un elevage de plus.
            let by = self.mobs[i].love_by.clone().or_else(|| self.mobs[j].love_by.clone());
            let mut breeder = None;
            if let Some((cid, c)) = by.and_then(|key| self.clients.iter_mut().find(|(_, c)| compagnons::owner_key(&c.account) == key)) {
                c.kiroku.add(shared::kiroku::ANIMALS_BRED, 1);
                breeder = Some(*cid);
            }
            if let Some(cid) = breeder {
                self.emaki_breed(cid, kind);
                self.cabri_ne(cid, kind);
            }
            // Les umigame n'ont pas de petit : l'une des deux porte ses oeufs (TurtleBreedGoal).
            // Les gama non plus : l'un des deux porte son frai.
            // Les baku pondent un oeuf, a terre (voir `baku`).
            if kind == mk::BAKU {
                self.baku_lays(pos);
                let xp = self.rng.range(1, 8) as u32;
                self.spawn_xp(pos, xp);
                continue;
            }
            if kind == mk::GAMA {
                self.mobs[i].gama.pregnant = true;
                let xp = self.rng.range(1, 8) as u32;
                self.spawn_xp(pos, xp);
                continue;
            }
            if kind == mk::UMIGAME {
                self.mobs[i].umigame.egg = true;
                let xp = self.rng.range(1, 8) as u32;
                self.spawn_xp(pos, xp);
                let _ = j;
                continue;
            }
            // Le petit de deux compagnons a le maitre du premier, le collier et la robe de l'un ou l'autre.
            let (c, v) = (self.rng.chance(0.5), self.rng.chance(0.5));
            let pet = mk::tamable(kind).then(|| {
                let (a, b) = (&self.mobs[i].pet, &self.mobs[j].pet);
                compagnons::Pet { owner: a.owner.clone(), collar: if c { a.collar } else { b.collar }, variant: if v { a.variant } else { b.variant }, kept: true, ..Default::default() }
            });
            // Le petit tanuki prend le melange des couleurs de ses parents s'il y en a un, sinon celle de l'un d'eux.
            let fleece = (mk::base(kind) == mk::SHEEP).then(|| {
                let (a, b) = (self.mobs[i].pet.variant & 15, self.mobs[j].pet.variant & 15);
                shared::dyes::mix(a, b).unwrap_or(if self.rng.chance(0.5) { a } else { b })
            });
            // Le poulain prend les qualites de ses parents ; il nait sauvage.
            let foal = mk::equine(kind).then(|| self.foal(i, j));
            let id = self.next_drop;
            self.spawn_mob(kind, pos, -mk::BABY_TIME, mk::max_hp(kind));
            if let (Some(pet), Some(m)) = (pet, self.mobs.iter_mut().find(|m| m.id == id)) {
                m.pet = pet;
                m.hp = m.max_hp();
            }
            if let (Some(color), Some(m)) = (fleece, self.mobs.iter_mut().find(|m| m.id == id)) {
                m.pet.variant = color;
            }
            // Le petit kitsune prend la robe d'un parent, et la confiance de qui les a nourris.
            if kind == mk::KITSUNE {
                self.kitsune_born(id, i, j);
            }
            if kind == mk::OSANSHOUO {
                self.osanshouo_born(id, i, j);
            }
            // Le petit koke-shika prend la couleur de l'un de ses parents (rarement l'autre).
            if kind == mk::KOKE_SHIKA {
                let v = koke::child(self.mobs[i].pet.variant, self.mobs[j].pet.variant, &mut self.rng);
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                    m.pet.variant = v;
                }
            }
            // Le petit panda prend un gene de chaque parent.
            if kind == mk::PANDA {
                let (a, b) = (self.mobs[i].pet.variant, self.mobs[j].pet.variant);
                let genes = shared::panda::child(a, b, |n| self.rng.range(0, n as i32) as u32);
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                    m.pet.variant = genes;
                    m.hp = m.max_hp();
                }
            }
            // G9 : le petit cerf, sanglier ou grue prend le climat de l'un de ses parents.
            // Un bison ne a l'elevage ne charge pas, et ramene les troupeaux la ou on le relache (voir `amerique`).
            if kind == shared::usa::betes::BISON {
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                    m.pet.kept = true;
                }
            }
            if climat::farm(mk::base(kind)) {
                let robe = if self.rng.chance(0.5) { self.mobs[i].pet.variant } else { self.mobs[j].pet.variant };
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                    m.pet.variant = robe;
                }
            }
            // Le petit usagi prend la robe de l'un de ses parents, une fois sur vingt celle de son pays.
            if kind == mk::USAGI && self.rng.range(0, 20) != 0 {
                let robe = if self.rng.chance(0.5) { self.mobs[i].pet.variant } else { self.mobs[j].pet.variant };
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                    m.pet.variant = robe;
                }
            }
            if let (Some((_, steed, variant)), Some(m)) = (foal, self.mobs.iter_mut().find(|m| m.id == id)) {
                m.steed = steed;
                m.pet.variant = variant;
                m.hp = m.max_hp();
            }
            self.porter(i, id);
            // Comme Minecraft : une naissance donne 1 a 7 points.
            let xp = self.rng.range(1, 8) as u32;
            self.spawn_xp(pos, xp);
        }
    }

    /// Une fois par seconde : monstres dans le noir, animaux sur l'herbe.
    /// Steles maudites : tant qu'un joueur rode a moins de 16 blocs, des oni surgissent autour, quatre au plus. La
    /// meta d'une stele dit sa creature (celle du trone de la forteresse de Yomi : le wanyudo).
    fn spawn_from_steles(&mut self) {
        let mut steles: Vec<([i32; 3], shared::mobs::Espece)> = self.world.signal.iter().filter_map(|p| self.world.get(*p).filter(|x| x.0 == SPAWNER).map(|x| (*p, if x.1 != 0 { x.1 as shared::mobs::Espece } else { self.world.art(*p) as shared::mobs::Espece }))).collect();
        // G19 : la stele du noroi-guruma agit la ou le chariot se trouve.
        steles.extend(self.mobs.iter().filter(|m| m.kind == mk::NOROI_GURUMA && !m.dead && m.hp > 0.0).map(|m| (cell(m.pos), m.pet.variant as shared::mobs::Espece)));
        for (p, meta) in steles {
            let at = Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5);
            let watched = self.clients.values().any(|c| c.ready && !c.dead && c.dim == self.dim && Vec3::from(c.pos).distance(at) < 16.0);
            let gardien = |d, k| shared::betes::gardien(d, u8::try_from(k).ok()?).filter(|e| mk::hostile(*e));
            // Des oni a la surface, des samourais squelettes a Yomi, des yurei a Takamagahara.
            let kind = match (meta, self.dim) {
                // Dans un pays, la stele dit le rang de sa creature dans la table du pays (voir `betes::stele`).
                (k, d) if gardien(d, k).is_some() => gardien(d, k).unwrap_or(mk::ZOMBIE),
                (k, _) if k != 0 && mk::hostile(k) => k,
                (_, shared::terre::YOMI) => mk::SKELETON,
                (_, shared::terre::TAKAMA) => mk::SHADE,
                _ => mk::ZOMBIE,
            };
            let crowd = self.mobs.iter().filter(|m| m.kind == kind && m.pos.distance(at) < 9.0).count();
            if watched && crowd < 4 && self.rng.chance(0.15) {
                let pos = at + Vec3::new(self.rng.range(-3, 4) as f64, 0.0, self.rng.range(-3, 4) as f64);
                if self.fits(kind, pos) {
                    self.spawn_mob(kind, pos, 0.0, mk::max_hp(kind));
                }
            }
        }
    }

    pub(crate) fn spawn_cycle(&mut self) {
        // Une partie peut couper la naissance naturelle des creatures (une arene, un Bed Wars).
        if !self.spawning {
            return;
        }
        self.settle_villagers();
        self.settle_nio();
        self.settle_guards();
        if self.game.on(shared::gamerules::SPAWNER_BLOCKS_WORK) {
            self.spawn_from_steles();
        }
        // Les regles apparition_des_creatures et apparition_des_monstres.
        if !self.game.on(shared::gamerules::SPAWN_MOBS) {
            return;
        }
        let players: Vec<Vec3> = self
            .clients
            .values()
            .filter(|c| c.ready && !c.dead && c.dim == self.dim)
            .map(|c| Vec3::from(c.pos))
            .collect();
        // Le monde d'en haut a ses naissances a chaque tick (voir `naissance`).
        // Yomi aussi (voir `naissance`).
        if self.dim == shared::terre::TAKAMA {
            self.spawn_zenith(&players);
        }
    }

    /// Zenith : le Wyrm tant qu'il n'a pas ete vaincu, et des Ombres sur l'ile.
    fn spawn_zenith(&mut self, players: &[Vec3]) {
        if players.is_empty() {
            return;
        }
        // Le Ryujin s'eveille au-dessus de l'autel (EndDragonFight.createNewDragon) ; ses cristaux le soignent (voir
        // `ryujin`).
        if (!self.world.boss_dead || self.world.recalled) && self.world.recall.is_none() && !self.mobs.iter().any(|m| m.kind == mk::WYRM) {
            let pod = gen::podium(self.world.graine());
            self.spawn_mob(mk::WYRM, Vec3::new(0.5, pod[1] as f64 + 40.0, 0.5), 0.0, mk::WYRM_HP);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.kind == mk::WYRM) {
                m.ryu.last = mk::WYRM_HP;
            }
            self.broadcast(ServerMsg::Info { text: "Ryujin, le dragon de Takamagahara, s'eveille...".to_string() }, None);
        }
        let hp = self.mobs.iter().find(|m| m.kind == mk::WYRM).map(|m| (m.hp / mk::WYRM_HP).clamp(0.0, 1.0));
        self.broadcast(ServerMsg::Boss { hp, kind: mk::WYRM }, None);
        for p in players {
            if self.mobs.iter().filter(|m| m.kind == mk::SHADE && m.pos.distance(*p) < 64.0).count() >= 4 {
                continue;
            }
            let a = self.rng.d() * std::f64::consts::TAU;
            let d = 12.0 + self.rng.d() * 20.0;
            let (x, z) = ((p.x + a.sin() * d).floor() as i32, (p.z + a.cos() * d).floor() as i32);
            let Some(top) = self.top_solid(x, z) else { continue };
            let pos = Vec3::new(x as f64 + 0.5, top as f64 + 1.0, z as f64 + 0.5);
            if self.rng.chance(0.3) && self.fits(mk::SHADE, pos) {
                self.spawn_mob(mk::SHADE, pos, 0.0, mk::max_hp(mk::SHADE));
            }
        }
    }
}

/// L'ombre se teleporte : seize essais dans un cube de 64 blocs, sur un sol sec ou elle tient.
fn shade_blink(world: &World, rng: &mut Rng, m: &mut Mob) {
    let (hw, h) = m.dims();
    for _ in 0..16 {
        let x = m.pos.x + (rng.d() - 0.5) * 64.0;
        let mut y = (m.pos.y + rng.range(0, 64) as f64 - 32.0).floor();
        let z = m.pos.z + (rng.d() - 0.5) * 64.0;
        let col = |y: f64| [x.floor() as i32, y as i32 - 1, z.floor() as i32];
        let mut steps = 0;
        while steps < 64 && world.get(col(y)).is_some_and(|(b, bm)| !blocks::solid(b, bm) && b != WATER && b != LAVA) {
            y -= 1.0;
            steps += 1;
        }
        let below = world.get(col(y));
        if !below.is_some_and(|(b, bm)| blocks::solid(b, bm)) {
            continue;
        }
        let dest = Vec3::new(x.floor() + 0.5, y, z.floor() + 0.5);
        let dry = (0..3).all(|dy| world.get([dest.x.floor() as i32, y as i32 + dy, dest.z.floor() as i32]).is_some_and(|(b, _)| b != WATER && b != LAVA));
        if dry && !overlaps(world, dest, hw, h) {
            m.pos = dest;
            m.vel = Vec3::ZERO;
            m.path.clear();
            m.tp_cd = 1.0;
            // Qui se teleporte quitte son vehicule.
            m.seat = None;
            return;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn death_loot(rng: &mut Rng, m: &mut Mob, looting: i32, drops: bool, mount: Option<shared::mobs::Espece>, acts: &mut Vec<Act>) -> Vec<Stack> {
            // Une creature de pays, celui de sa fiche (voir `amerique`).
            if let Some(mut v) = amerique::butin(m, if m.slayer.is_some() { looting } else { 0 }, rng) {
                // Le raton rend ce qu'il a vole.
                v.extend(m.am.faune.vol.take());
                return if drops { v } else { Vec::new() };
            }
            // Une creature de mod laisse le butin que son mod a choisi.
            let own = shared::mods::with_mob(m.skin, |d| d.loot.clone());
            match own {
                Some(list) => list.into_iter().filter_map(|(item, lo, hi)| {
                    let n = rng.range(lo as i32, hi.max(lo) as i32 + 1);
                    (n > 0).then(|| Stack::new(item, n.min(64) as u8))
                }).collect(),
                None if mk::is_fish(m.kind) => mer::fish_loot(m.kind, m.fire > 0, rng),
                None if m.kind == mk::USAGI => usagi::loot(m.fire > 0, looting, rng),
                // La proie qu'un gama avale (voir `gama`).
                None if m.gama.eaten_by.is_some() => gama::eaten_loot(m.kind, m.gama.eaten_by.unwrap_or(0)),
                None if m.kind == mk::NUPPEPPO => nuppe::loot(m.size.max(1), looting, rng),
                None if m.kind == mk::YOGAN_NUPPE => nuppe::magma_loot(m.size.max(1), looting, rng),
                None if m.kind == mk::YAMAUBA => yamauba::loot(looting, rng),
                None if m.kind == mk::UMIGAME => umigame::loot(looting, rng),
                // Le panda : un bambou, et ce qu'il tenait en gueule.
                None if m.kind == mk::PANDA => [Some(Stack::new(BAMBOO, 1)), m.hand.take()].into_iter().flatten().collect(),
                // Le kitsune : ce qu'il tenait en gueule.
                None if m.kind == mk::KITSUNE => m.hand.take().into_iter().collect(),
                // Le kesaran : ce qu'il tenait, et son sac.
                None if m.kind == mk::KESARAN => [m.hand.take(), m.kesaran.bag.take()].into_iter().flatten().collect(),
                // Le higuma : du poisson ; l'ourson, rien.
                None if m.kind == mk::HIGUMA && m.age < 0.0 => Vec::new(),
                None if m.kind == mk::HIGUMA => higuma::loot(m.fire > 0, rng),
                // L'iruka : 0 ou 1 saba cru, grille s'il brulait ; le petit, rien.
                None if m.kind == mk::IRUKA && m.age < 0.0 => Vec::new(),
                // L'osanshouo : rien.
                None if m.kind == mk::OSANSHOUO => Vec::new(),
                // L'omugai : sa coquille une fois sur vingt (plus 1 % par niveau de butin), tue par un joueur.
                None if mk::kusare_omugai(m.kind) => omugai::kusare_loot(m.slayer.is_some() && drops, looting, rng),
                None if m.kind == mk::OMUGAI => (m.slayer.is_some() && rng.d() < 0.05 + 0.01 * looting as f64).then(|| Stack::new(items::OMUGAI_KARA, 1)).into_iter().collect(),
                // Le makura-gaeshi : son voile, tue par un joueur (voir `makura`).
                // L'io-mochi : son bloc, s'il n'a pas saute.
                None if m.kind == mk::IO_MOCHI => m.io.block.filter(|_| drops && !m.io.blown).map(|b| Stack::new(b as shared::items::Id, 1)).into_iter().collect(),
                // Le Nio : 3 a 5 lingots de fer, 0 a 2 lycoris (voir `nio`).
                None if m.kind == mk::NIO => nio::loot(rng),
                None if m.kind == mk::YUKI_DARUMA => yukidaruma::loot(rng),
                None if m.kind == mk::NOBUSHI => nobushi::loot(m, if m.slayer.is_some() { looting } else { 0 }, rng),
                None if m.kind == mk::SANZOKU => sanzoku::loot(m.slayer.is_some(), looting, rng),
                None if m.kind == mk::ONMYOJI => onmyoji::loot(m.slayer.is_some(), looting, rng),
                None if m.kind == mk::SHIKIGAMI => Vec::new(),
                // L'ushi-oni : sa selle.
                None if m.kind == mk::USHI_ONI => vec![Stack::new(items::SADDLE, 1)],
                None if m.kind == mk::GAKI => gaki::loot(m.slayer.is_some(), looting, rng),
                None if m.kind == mk::OKUBI => okubi::loot(looting, rng),
                None if m.kind == mk::SAZAE_ONI => sazae::loot(looting, rng),
                // L'ittan-momen : son furoshiki.
                None if m.kind == mk::ITTAN_MOMEN => m.ittan.harness.take().into_iter().collect(),
                // Orochi : son etoile, toujours.
                None if m.kind == mk::OROCHI => vec![Stack::new(items::OROCHI_HOSHI, 1)],
                // Kuraoni : une haha-goke.
                None if m.kind == mk::KURAONI => vec![Stack::new(shared::sasayaki::HAHA as shared::items::Id, 1)],
                None if m.kind == mk::BRAISIER => wanyudo::loot(m.slayer.is_some(), looting, rng),
                None if m.kind == mk::GASHADOKURO => gashadokuro::loot(m.slayer.is_some(), looting, rng),
                None if inoshishi::boar(m.kind) && m.age < 0.0 => Vec::new(),
                None if inoshishi::boar(m.kind) => inoshishi::loot(m.kind, m.fire > 0, looting, rng),
                // Le peuple sanglier ne laisse que ce qu'il porte (voir plus bas) et l'or qu'il gardait.
                None if mk::piglin_kind(m.kind) => Vec::new(),
                None if mk::shachi_kind(m.kind) => shachihoko::loot(m.kind, m.slayer.is_some() && drops, m.fire > 0, looting, rng),
                None if m.kind == mk::KAMAITACHI => kamaitachi::loot(m.slayer.is_some() && drops, looting, rng),
                None if m.kind == mk::MAKURA => makura::loot(m.slayer.is_some() && drops, looting, rng),
                None if m.kind == mk::IRUKA => (rng.range(0, 2) == 1).then(|| Stack::new(if m.fire > 0 { items::COOKED_FISH } else { items::RAW_FISH }, 1)).into_iter().collect(),
                None => {
                    let mut list = loot(m.kind, rng);
                    // En feu, la viande tombe cuite (furnace_smelt des tables de butin, is_on_fire).
                    if m.fire > 0 {
                        for st in list.iter_mut() {
                            if let Some(cooked) = shared::craft::smelt(st.id).filter(|r| items::meal(*r).is_some() && items::meal(st.id).is_some()) {
                                st.id = cooked;
                            }
                        }
                    }
                    // L'oni abattu par un joueur : 2,5 % (plus 1 % par niveau de Butin) de laisser un lingot de fer,
                    // un daikon ou des graines de soja (des edamame s'il brulait).
                    // Elle tombe seule : le Butin n'en ajoute pas.
                    // Le funayurei : un lingot d'akagane a 11 % (plus 2 % par niveau de Butin), et sa coquille toujours.
                    if m.kind == mk::FUNAYUREI && m.slayer.is_some() && drops && rng.d() < 0.11 + 0.02 * looting as f64 {
                        acts.push(Act::Drop(m.pos + Vec3::Y * 0.4, Stack::new(items::COPPER_INGOT, 1)));
                    }
                    // Les ya enduites du yuki-bushi, du doro-bushi, du kare-bushi (voir `bushi`).
                    if m.slayer.is_some() && drops {
                        list.extend(bushi::tipped_loot(m.kind, looting, rng));
                    }
                    // L'oeil d'araignee, tuee par un joueur (voir `kumo`).
                    if mk::spider_kind(m.kind) && m.slayer.is_some() && drops {
                        list.extend(kumo::spider_eye(looting, rng));
                    }
                    if m.kind == mk::FUNAYUREI && m.funa.shell && drops {
                        acts.push(Act::Drop(m.pos + Vec3::Y * 0.4, Stack::new(items::OMUGAI_KARA, 1)));
                    }
                    if matches!(m.kind, mk::ZOMBIE | mk::SUNA_ONI | mk::TSUKIMONO) && m.slayer.is_some() && drops && rng.d() < 0.025 + 0.01 * looting as f64 {
                        let rare = Stack::new(
                            match rng.range(0, 3) {
                                0 => items::IRON_INGOT,
                                1 => items::CARROT_ITEM,
                                _ if m.fire > 0 => items::EDAMAME,
                                _ => items::SOY_BEANS,
                            },
                            1,
                        );
                        acts.push(Act::Drop(m.pos + Vec3::Y * 0.4, rare));
                    }
                    // L'oni tombe de son kusare-uma avec 0 ou 1 beni-tengu-take.
                    if m.kind == mk::ZOMBIE && mount == Some(mk::KUSARE_UMA) && rng.range(0, 2) == 1 {
                        list.push(Stack::new(BENITENGU as shared::items::Id, 1));
                    }
                    list
                }
            }
}

/// n° 120 : la boucle des creatures en parts, comme les ilots d'Horizon (`mob_islands`). Deux creatures qui peuvent
/// toucher la meme chose pendant leur tour (un tas a terre, un coffre, une ruche, l'epaule d'un joueur : a quelques
/// blocs) sont toujours de la meme part ; deux villageois qui peuvent prendre le meme poste ou le meme futon (a 48
/// blocs chacun) aussi. Les ilots, dans l'ordre de leur premiere creature, vont chacun dans la part qui a le moins a
/// faire. Le plan ne depend que des creatures et de `k`, jamais du nombre de fils.
fn parts(mobs: &[Mob], sim: &Option<rustc_hash::FxHashSet<(i32, i32)>>, k: usize) -> Vec<u8> {
    let n = mobs.len();
    if k <= 1 {
        return vec![0; n];
    }
    // Les cases de 8 blocs (et 104 pour les villageois) : deux creatures a moins d'une case l'une de l'autre sont dans
    // la meme case ou dans deux cases voisines.
    const NEAR: i32 = 3;
    const FOLK: f64 = 104.0;
    let mut up: Vec<u32> = (0..n as u32).collect();
    fn root(up: &mut [u32], mut i: u32) -> u32 {
        while up[i as usize] != i {
            let next = up[up[i as usize] as usize];
            up[i as usize] = next;
            i = next;
        }
        i
    }
    let join = |up: &mut Vec<u32>, a: u32, b: u32| {
        let (ra, rb) = (root(up, a), root(up, b));
        if ra != rb {
            // La plus petite racine reste : le plan ne depend pas de l'ordre des unions.
            let (lo, hi) = (ra.min(rb), ra.max(rb));
            up[hi as usize] = lo;
        }
    };
    let lives = |m: &Mob| m.kind == mk::WYRM || Server::lives_in(sim, m.pos);
    let mut near: rustc_hash::FxHashMap<(i32, i32), u32> = Default::default();
    let mut folk: rustc_hash::FxHashMap<(i32, i32), u32> = Default::default();
    for (i, m) in mobs.iter().enumerate().filter(|(_, m)| lives(m)) {
        let i = i as u32;
        let c = ((m.pos.x.floor() as i32) >> NEAR, (m.pos.z.floor() as i32) >> NEAR);
        match near.get(&c) {
            Some(&j) => join(&mut up, i, j),
            None => {
                near.insert(c, i);
            }
        }
        if matches!(m.kind, mk::VILLAGER | mk::TSUKIMONO) {
            let c = ((m.pos.x / FOLK).floor() as i32, (m.pos.z / FOLK).floor() as i32);
            match folk.get(&c) {
                Some(&j) => join(&mut up, i, j),
                None => {
                    folk.insert(c, i);
                }
            }
        }
    }
    for cells in [&near, &folk] {
        for (&(x, z), &i) in cells.iter() {
            for d in [(1, 0), (1, 1), (0, 1), (-1, 1)] {
                if let Some(&j) = cells.get(&(x + d.0, z + d.1)) {
                    join(&mut up, i, j);
                }
            }
        }
    }
    // Les ilots dans l'ordre de leur premiere creature, chacun dans la part la moins chargee.
    let mut load = vec![0usize; k];
    let mut island: rustc_hash::FxHashMap<u32, u8> = Default::default();
    let mut size: rustc_hash::FxHashMap<u32, usize> = Default::default();
    for i in 0..n as u32 {
        if lives(&mobs[i as usize]) {
            *size.entry(root(&mut up, i)).or_insert(0) += 1;
        }
    }
    let mut out = vec![0u8; n];
    let mut idle = 0usize;
    for i in 0..n {
        if !lives(&mobs[i]) {
            // Celle qui ne vit pas ce tick ne touche a rien : a tour de role.
            out[i] = (idle % k) as u8;
            idle += 1;
            continue;
        }
        let r = root(&mut up, i as u32);
        out[i] = *island.entry(r).or_insert_with(|| {
            let p = (0..k).min_by_key(|p| (load[*p], *p)).unwrap_or(0);
            load[p] += size[&r];
            p as u8
        });
    }
    out
}

#[cfg(test)]
mod elevage_tests {
    use super::*;
    use std::sync::mpsc;

    /// Une prairie d'herbe a l'air libre, 21 x 21, en altitude.
    fn meadow() -> (Server, Vec3) {
        let mut srv = Server::new(7, None);
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -10..=10 {
            for dx in -10..=10 {
                srv.world.set([8 + dx, 300, 8 + dz], GRASS, 0);
                for dy in 1..=8 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, Vec3::new(8.5, 301.0, 8.5))
    }

    fn mob(srv: &Server, id: u32) -> &Mob {
        srv.mobs.iter().find(|m| m.id == id).unwrap()
    }

    #[test]
    fn lovers_meet_and_animals_follow_food_and_parents() {
        let (mut srv, c) = meadow();
        // Deux sangliers prets, a 6 blocs l'un de l'autre : ils se rejoignent et font un petit.
        srv.spawn_mob(mk::PIG, c + Vec3::X * 3.0, 0.0, 10.0);
        srv.spawn_mob(mk::PIG, c - Vec3::X * 3.0, 0.0, 10.0);
        for m in srv.mobs.iter_mut() {
            m.love = mk::LOVE_TIME;
        }
        for t in 0..20 * 20 {
            srv.tick_mobs();
            if t % 20 == 0 {
                srv.breed_cycle();
            }
        }
        srv.mettre_bas();
        assert_eq!(srv.mobs.len(), 3, "les deux se sont trouves");
        // Le petit suit un parent.
        let baby = srv.mobs.iter().find(|m| m.age < 0.0).unwrap().id;
        // (Un parent ramene au centre : le petit ne cherche les siens qu'a 8 blocs.)
        srv.mobs.iter_mut().find(|m| m.age >= 0.0).unwrap().pos = c;
        srv.mobs.iter_mut().find(|m| m.id == baby).unwrap().pos = c + Vec3::new(0.0, 0.0, 7.0);
        let start = srv.mobs.iter().filter(|m| m.age >= 0.0).map(|m| m.pos.distance(c + Vec3::Z * 7.0)).fold(f64::MAX, f64::min);
        for _ in 0..60 {
            srv.tick_mobs();
        }
        let after = srv.mobs.iter().filter(|m| m.age >= 0.0).map(|m| m.pos.distance(mob(&srv, baby).pos)).fold(f64::MAX, f64::min);
        assert!(after < start, "le petit se rapproche ({start} -> {after})");

        // Une grue suit le joueur qui tient des graines de kabocha dans l'autre main, a 9 blocs.
        let (mut srv, c) = meadow();
        srv.spawn_mob(mk::CHICKEN, c + Vec3::X * 9.0, 0.0, 4.0);
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, c.to_array());
        cl.ready = true;
        cl.offhand = Some(Stack::new(items::KABOCHA_SEEDS, 1));
        srv.clients.insert(1, cl);
        let id = srv.mobs[0].id;
        for _ in 0..80 {
            srv.tick_mobs();
        }
        assert!(mob(&srv, id).pos.distance(c) < 6.0, "attiree : {}", mob(&srv, id).pos.distance(c));
    }

    /// La tanpopo doree garde un petit petit (il ne grandit plus, la nourriture n'y fait rien), le relache la seconde
    /// fois (deux secondes plus tard au moins) ; jamais un adulte. Garde petit, il le reste a la sauvegarde.
    /// G1 : les monstres sont gardes d'une session a l'autre, avec leur equipement, ce qu'ils ont ramasse et s'ils
    /// doivent rester ; le Ryujin et le shikigami ne le sont pas.
    #[test]
    fn monsters_survive_a_restart() {
        let (mut srv, c) = meadow();
        srv.rules.difficulty = shared::rules::NORMAL;
        srv.spawn_mob(mk::ZOMBIE, c + Vec3::X * 3.0, 0.0, 20.0);
        let picker = srv.mobs.last().unwrap().id;
        srv.spawn_mob(mk::ZOMBIE, c + Vec3::Z * 3.0, 0.0, 14.0);
        let plain = srv.mobs.last().unwrap().id;
        srv.spawn_mob(mk::SHIKIGAMI, c + Vec3::Y * 3.0, 0.0, 14.0);
        {
            let m = srv.mobs.iter_mut().find(|m| m.id == picker).unwrap();
            m.set_gear(0, Some(Stack::new(items::tool_id(items::SWORD, 2), 1)));
            m.set_gear(1, None);
            m.loot.picked = 1;
            m.loot.can_pick = true;
            m.pet.kept = true;
        }
        {
            let m = srv.mobs.iter_mut().find(|m| m.id == plain).unwrap();
            m.set_gear(0, None);
            m.set_gear(1, Some(Stack::new(items::armor_id(items::HEAD, 1), 1)));
        }
        let saves = srv.mob_saves();
        assert!(saves.iter().all(|s| s.kind != mk::SHIKIGAMI), "le shikigami ne se garde pas");
        let (mut other, _) = meadow();
        other.rules.difficulty = shared::rules::NORMAL;
        let before = other.mobs.len();
        for s in saves.into_iter().filter(|s| s.kind == mk::ZOMBIE) {
            other.restore_mob(s);
        }
        let back: Vec<&Mob> = other.mobs[before..].iter().collect();
        assert_eq!(back.len(), 2);
        let sword = back.iter().find(|m| m.hand.is_some()).expect("le sabre ramasse revient");
        assert_eq!((sword.hand.map(|s| s.id), sword.loot.picked, sword.loot.can_pick, sword.pet.kept, sword.hp), (Some(items::tool_id(items::SWORD, 2)), 1, true, true, 20.0));
        let helm = back.iter().find(|m| m.hand.is_none()).unwrap();
        assert_eq!((helm.head.map(|s| s.id), helm.pet.kept, helm.hp), (Some(items::armor_id(items::HEAD, 1)), false, 14.0));
    }

    #[test]
    fn a_golden_tanpopo_keeps_a_baby_small() {
        let (mut srv, c) = meadow();
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, c.to_array());
        cl.ready = true;
        cl.inv[0] = Some(Stack::new(shared::flowers::KIN_TANPOPO, 3));
        cl.inv[1] = Some(Stack::new(items::WHEAT_ITEM, 5));
        srv.clients.insert(1, cl);
        srv.spawn_mob(mk::COW, c + Vec3::X * 2.0, -600.0, 10.0);
        let baby = srv.mobs.last().unwrap().id;
        srv.spawn_mob(mk::COW, c + Vec3::Z * 2.0, 0.0, 10.0);
        let adult = srv.mobs.last().unwrap().id;
        let held = |srv: &Server, slot: usize| srv.clients[&1].inv[slot].map_or(0, |s| s.n);
        srv.interact(1, adult);
        assert_eq!(held(&srv, 0), 3, "rien sur un adulte");
        srv.interact(1, baby);
        assert!(mob(&srv, baby).age_lock);
        assert_eq!((mob(&srv, baby).age, held(&srv, 0)), (-mk::BABY_TIME, 2), "il redevient un nouveau-ne");
        for _ in 0..100 {
            srv.tick_mobs();
        }
        assert_eq!(mob(&srv, baby).age, -mk::BABY_TIME, "il ne grandit plus");
        srv.clients.get_mut(&1).unwrap().sel = 1;
        srv.interact(1, baby);
        assert_eq!((mob(&srv, baby).age, held(&srv, 1)), (-mk::BABY_TIME, 5), "le ble n'y fait rien");
        // Enregistre, il revient garde petit.
        let save = srv.mob_saves().into_iter().find(|s| s.kind == mk::COW && s.age < 0.0).unwrap();
        let (mut other, _) = meadow();
        other.restore_mob(save);
        assert!(other.mobs[0].age_lock && other.mobs[0].age == -mk::BABY_TIME);
        // La seconde fois, il grandit de nouveau ; aussitot apres, la fleur ne sert pas.
        srv.clients.get_mut(&1).unwrap().sel = 0;
        srv.interact(1, baby);
        assert!(!mob(&srv, baby).age_lock);
        assert_eq!(held(&srv, 0), 1);
        srv.interact(1, baby);
        assert!(!mob(&srv, baby).age_lock && held(&srv, 0) == 1, "deux secondes entre deux usages");
        srv.vieillir();
        srv.ecouler(shared::temps::JOUR);
        srv.vieillir();
        srv.tick_mobs();
        assert!(mob(&srv, baby).age > -mk::BABY_TIME, "il grandit");
    }

    /// V7 : la chevre degage le kuzu autour d'elle.
    #[test]
    fn la_chevre_mange_le_kuzu() {
        let (mut srv, c) = meadow();
        srv.spawn_mob(mk::YAGI, c, 0.0, 10.0);
        let p = [c.x.floor() as i32, c.y.floor() as i32, c.z.floor() as i32];
        let kuzu = [p[0] + 1, p[1], p[2]];
        srv.world.set([kuzu[0] + 1, p[1], p[2]], STONE, 0);
        srv.world.set(kuzu, shared::apport::KUZU, 63);
        srv.world.updates.clear();
        for _ in 0..3000 {
            srv.mobs[0].pos = c;
            srv.tick_mobs();
        }
        assert_eq!(srv.world.get(kuzu).unwrap().0, AIR);
    }

    #[test]
    fn tanuki_grazes_and_regrows_and_cranes_lay() {
        let (mut srv, c) = meadow();
        srv.spawn_mob(mk::SHEEP, c, 0.0, 8.0);
        let id = srv.mobs[0].id;
        srv.mobs[0].shorn = 1.0;
        // Une chance sur 1000 par tick : en 20 000 ticks, il a broute.
        for _ in 0..20_000 {
            srv.mobs[0].pos = c;
            srv.tick_mobs();
            if (-1..=1).any(|dz| (-1..=1).any(|dx| srv.world.get([8 + dx, 300, 8 + dz]).is_some_and(|x| x.0 == DIRT))) {
                break;
            }
        }
        // La fourrure met quatre mois a revenir.
        srv.vieillir();
        srv.ecouler(2.0 * shared::temps::MOIS);
        srv.vieillir();
        assert!((0.4..0.6).contains(&mob(&srv, id).shorn), "a moitie");
        srv.ecouler(2.1 * shared::temps::MOIS);
        srv.vieillir();
        assert_eq!(mob(&srv, id).shorn, 0.0, "repoussee");
        let eaten = (-1..=1).any(|dz| (-1..=1).any(|dx| srv.world.get([8 + dx, 300, 8 + dz]).is_some_and(|x| x.0 == DIRT)));
        assert!(eaten, "l'herbe broutee redevient terre");
        // La grue pond une fois par jour ou presque.
        let (mut srv, c) = meadow();
        srv.spawn_mob(mk::CHICKEN, c, 0.0, 4.0);
        assert!((0.2..=1.2).contains(&srv.mobs[0].egg));
    }
}

#[cfg(test)]
mod especes_tests {
    use super::*;
    use std::sync::mpsc;

    /// Une dalle de pierre a l'air libre, en altitude, a midi par beau temps.
    fn field() -> (Server, Vec3) {
        let mut srv = Server::new(7, None);
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -12..=12 {
            for dx in -12..=12 {
                srv.world.set([8 + dx, 300, 8 + dz], STONE, 0);
                for dy in 1..=12 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.time = 0.25;
        srv.weather = crate::meteo::Weather::default();
        srv.rules.difficulty = shared::rules::NORMAL;
        srv.spawning = false;
        srv.world.updates.clear();
        (srv, Vec3::new(8.5, 301.0, 8.5))
    }

    fn join(srv: &mut Server, at: Vec3, yaw: f64, pitch: f64) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, at.to_array());
        c.ready = true;
        c.yaw = yaw;
        c.pitch = pitch;
        srv.clients.insert(1, c);
        rx
    }

    #[test]
    fn sheets_follow_minecraft() {
        let s = mk::sheet(mk::SHADE);
        assert_eq!((s.hp, s.melee, s.follow, s.size.1), (40.0, 7.0, 64.0, 2.9), "le yurei comme l'enderman");
        assert_eq!(mk::armor(mk::ZOMBIE), 2.0);
        assert_eq!((mk::max_hp(mk::BRAISIER), mk::melee(mk::BRAISIER)), (20.0, 6.0));
        assert_eq!(mk::size(mk::SPIDER), (0.7, 0.9));
    }

    #[test]
    fn undead_catch_fire_in_the_sun() {
        let (mut srv, c) = field();
        let _rx = join(&mut srv, c + Vec3::new(10.0, 0.0, 10.0), 0.0, 0.0);
        srv.spawn_mob(mk::ZOMBIE, c, 0.0, 20.0);
        let mut lit = false;
        for _ in 0..200 {
            srv.tick_mobs();
            lit |= srv.mobs[0].fire > 0;
        }
        assert!(lit, "l'oni prend feu au soleil");
        // Sous un toit, jamais.
        let (mut srv, c) = field();
        let _rx = join(&mut srv, c + Vec3::new(10.0, 0.0, 10.0), 0.0, 0.0);
        for dz in -12..=12 {
            for dx in -12..=12 {
                srv.world.set([8 + dx, 305, 8 + dz], STONE, 0);
            }
        }
        srv.spawn_mob(mk::ZOMBIE, c, 0.0, 20.0);
        for _ in 0..200 {
            srv.tick_mobs();
        }
        assert_eq!(srv.mobs[0].fire, 0);
    }

    #[test]
    fn skeleton_rhythm_and_haunted_lantern_fuse() {
        // En normal : une seconde a bander, deux de repos, soit une fleche toutes les trois secondes.
        let (mut srv, c) = field();
        let _rx = join(&mut srv, c + Vec3::new(10.0, 0.0, 0.0), 0.0, 0.0);
        for dz in -12..=12 {
            for dx in -12..=12 {
                srv.world.set([8 + dx, 305, 8 + dz], STONE, 0);
            }
        }
        srv.spawn_mob(mk::SKELETON, c, 0.0, 20.0);
        let mut shots = 0;
        for _ in 0..(10 * 20) {
            srv.tick_mobs();
            shots += srv.projs.len();
            srv.projs.clear();
        }
        assert!((3..=4).contains(&shots), "{shots} fleches en 10 s");
        // La lanterne hantee : allumee a 3 blocs, elle brule encore quand on recule a 5, et saute.
        let (mut srv, c) = field();
        let _rx = join(&mut srv, c + Vec3::new(2.5, 0.0, 0.0), 0.0, 0.0);
        srv.spawn_mob(mk::BOMBYX, c, 0.0, 20.0);
        srv.mobs[0].target = Some(1);
        srv.tick_mobs();
        srv.clients.get_mut(&1).unwrap().pos = (c + Vec3::new(5.0, 0.0, 0.0)).to_array();
        for _ in 0..40 {
            srv.tick_mobs();
        }
        assert!(srv.mobs.is_empty(), "elle a saute");
    }

    #[test]
    fn shade_is_neutral_until_stared_at_and_dodges_arrows() {
        let (mut srv, c) = field();
        // Le joueur a 6 blocs a l'est, regardant ailleurs (vers +Z).
        let me = c + Vec3::new(6.0, 0.0, 0.0);
        let _rx = join(&mut srv, me, 0.0, 0.0);
        srv.time = 0.75;
        srv.spawn_mob(mk::SHADE, c, 0.0, 40.0);
        for _ in 0..100 {
            srv.tick_mobs();
        }
        assert!(srv.mobs[0].target.is_none(), "on ne le regarde pas : il nous ignore");
        // On le fixe (il s'est arrete de flaner, revenu au milieu du champ) : il se fache.
        srv.mobs[0].pos = c;
        srv.mobs[0].wander = Vec3::ZERO;
        srv.mobs[0].timer = 1000.0;
        srv.mobs[0].vel = Vec3::ZERO;
        let head = srv.mobs[0].pos + Vec3::Y * (2.9 - 0.35);
        let eye = me + Vec3::Y * 1.62;
        let to = (head - eye).normalize();
        let c2 = srv.clients.get_mut(&1).unwrap();
        c2.yaw = to.x.atan2(to.z);
        c2.pitch = to.y.asin();
        for _ in 0..40 {
            srv.tick_mobs();
        }
        assert_eq!(srv.mobs[0].target, Some(1), "fixe, il se fache");
        // Une fleche : il s'eclipse sans etre blesse.
        let at = srv.mobs[0].pos;
        srv.spawn_shot(at + Vec3::new(-2.0, 1.0, 0.0), Vec3::new(30.0, 0.0, 0.0), 0, 2.0, Some(1), None);
        for _ in 0..5 {
            srv.tick_projs();
        }
        assert_eq!(srv.mobs[0].hp, 40.0);
        assert!(srv.mobs[0].pos.distance(at) > 1.0, "il s'est teleporte");
    }

    #[test]
    fn spider_shuns_light_and_braisier_fires_bursts() {
        let (mut srv, c) = field();
        let _rx = join(&mut srv, c + Vec3::new(6.0, 0.0, 0.0), 0.0, 0.0);
        srv.spawn_mob(mk::SPIDER, c, 0.0, 16.0);
        for _ in 0..60 {
            srv.tick_mobs();
        }
        assert!(srv.mobs[0].target.is_none(), "au grand jour, la tsuchigumo laisse passer");
        srv.time = 0.75;
        for _ in 0..60 {
            srv.tick_mobs();
        }
        assert_eq!(srv.mobs[0].target, Some(1), "la nuit, elle chasse");
        // Le wanyudo : 3 s de braise, puis trois boules de feu rapprochees.
        let (mut srv, c) = field();
        let _rx = join(&mut srv, c + Vec3::new(10.0, 0.0, 0.0), 0.0, 0.0);
        srv.spawn_mob(mk::BRAISIER, c + Vec3::Y * 3.0, 0.0, 20.0);
        let mut times = Vec::new();
        for t in 0..(6 * 20) {
            srv.tick_mobs();
            for _ in 0..srv.projs.len() {
                times.push(t);
            }
            srv.projs.clear();
        }
        assert_eq!(times.len(), 3, "{times:?}");
        assert!(times[0] >= 55 && times[2] - times[0] <= 14, "{times:?}");
    }
}

impl crate::tour::Tour<'_> {
    fn death_loot(&mut self, m: &mut Mob, looting: i32, drops: bool, mount: Option<shared::mobs::Espece>, acts: &mut Vec<Act>) -> Vec<Stack> {
        death_loot(&mut self.rng, m, looting, drops, mount, acts)
    }

    pub(crate) fn shade_blink(&mut self, m: &mut Mob) {
        shade_blink(&self.srv.world, &mut self.rng, m);
    }

    /// Un petit de l'eau grandit (les creatures de l'eau ne passent pas par la vie des animaux de la terre) ;
    /// l'otamajakushi qui grandit devient gama.
    fn aquatic_growth(&mut self, m: &mut Mob, acts: &mut Vec<Act>) {
        if m.age >= 0.0 || m.age_lock {
            return;
        }
        m.age += std::mem::take(&mut m.vie.du);
        if m.age >= 0.0 {
            if m.kind == mk::OTAMA {
                acts.push(Act::Send(ServerMsg::MobRemove { id: m.id }));
                self.otama_grows_up(m);
            }
            acts.push(Act::Send(Server::mob_msg(m)));
        }
    }
}
