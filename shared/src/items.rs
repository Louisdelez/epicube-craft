//! Objets : piles, outils, nourriture, temps de minage et butin des blocs.
//! Les identifiants < 256 sont des blocs, les autres des objets.
use crate::blocks::*;
use crate::util::Rng;
use serde::{Deserialize, Serialize};

use crate::ench::Ench;
pub type Id = u32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stack {
    pub id: Id,
    pub n: u8,
    /// Usure restante des outils (0 pour le reste).
    pub dur: u16,
    /// Enchantements portes.
    pub ench: Ench,
    /// La parure de l'objet : les motifs tisses sur une banniere nobori (voir `nobori`). 0 : aucune.
    pub art: u64,
    /// Son nom donne a l'enclume ou porte par la nafuda (G7, voir `nafuda`) : la cle de ce nom. 0 : aucun.
    pub name: u64,
    /// G11 : ce qu'il permet de casser et ce sur quoi il se pose en aventure (`can_break`, `can_place_on`, voir
    /// `aventure`) : la cle de leur liste. 0 : rien.
    pub rights: u64,
    /// La suite de la parure, quand 64 bits ne suffisent pas (le monde d'un hoi-ban aimante, voir `hoiban`). 0 : aucune.
    pub plus: u32,
}

pub type Slot = Option<Stack>;

impl Stack {
    pub fn new(id: Id, n: u8) -> Stack {
        Stack { id, n, dur: max_dur(id), ench: Ench::NONE, art: 0, name: 0, rights: 0, plus: 0 }
    }
}

/// Deux piles du meme objet, qui peuvent se reunir : meme usure, memes enchantements, meme parure.
pub fn same(a: &Stack, b: &Stack) -> bool {
    a.id == b.id && a.dur == b.dur && a.ench == b.ench && a.art == b.art && a.name == b.name && a.rights == b.rights && a.plus == b.plus
}

/// Un objet s'ecrit en trois champs (objet, nombre, usure), comme il l'a toujours fait : les anciennes
/// sauvegardes se relisent telles quelles. S'il est enchante, le bit fort du nombre l'annonce et ses
/// quinze premiers enchantements suivent ; si le bit fort de ce nombre-la est mis, les autres (et les
/// passages a l'enclume) suivent encore, en deux nombres. S'il porte une parure (les motifs d'une banniere), le
/// bit suivant du nombre l'annonce, et elle vient en dernier ; une pile de 64, qui met ce bit a elle seule, n'en
/// porte jamais (les bannieres vont par seize). S'il porte un nom (G7), le bit fort de l'usure l'annonce (aucune usure
/// n'y atteint) et la cle du nom vient tout a la fin. S'il porte des droits d'aventure (G11), le bit suivant de
/// l'usure l'annonce, et leur cle vient apres celle du nom.
const ENCHANTED: u8 = 0x80;
const NAMED: u16 = 0x8000;
const RIGHTS: u16 = 0x4000;
const ADORNED: u8 = 0x40;
const MORE: u64 = 1 << 63;
/// Un numero d'objet au-dela de 32 767 : le bit fort du premier nombre l'annonce, ses quinze bits du bas y restent, et
/// les autres suivent aussitot dans un nombre de 32 bits. Les numeros d'origine s'ecrivent comme toujours.
const LARGE: u16 = 0x8000;
/// Bit fort de la suite d'un grand numero : la suite de la parure (`plus`) vient juste apres.
const SUITE: u32 = 1 << 31;

/// Le nombre ecrit annonce-t-il une parure : le bit `ADORNED`, et un nombre d'objets a cote.
fn adorned(n: u8) -> bool {
    n & ADORNED != 0 && n & (ADORNED - 1) != 0
}

impl Serialize for Stack {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeTuple;
        let plain = self.ench == Ench::NONE;
        let more = self.ench.1 != 0;
        // Une parure ne s'ecrit que pour une pile de moins de 64 (voir `adorned`).
        let art = self.art != 0 && self.n & (ADORNED - 1) != 0 && self.n < ADORNED;
        let named = self.name != 0;
        let ruled = self.rights != 0;
        let suite = self.plus != 0;
        let large = self.id >= LARGE as Id || suite;
        let mut t = s.serialize_tuple(large as usize + suite as usize + (if plain { 3 } else if more { 6 } else { 4 }) + art as usize + named as usize + ruled as usize)?;
        if large {
            t.serialize_element(&(self.id as u16 | LARGE))?;
            t.serialize_element(&(self.id >> 15 | if suite { SUITE } else { 0 }))?;
            if suite {
                t.serialize_element(&self.plus)?;
            }
        } else {
            t.serialize_element(&(self.id as u16))?;
        }
        t.serialize_element(&(self.n | if plain { 0 } else { ENCHANTED } | if art { ADORNED } else { 0 }))?;
        t.serialize_element(&(self.dur | if named { NAMED } else { 0 } | if ruled { RIGHTS } else { 0 }))?;
        if !plain {
            t.serialize_element(&(self.ench.0 | if more { MORE } else { 0 }))?;
            if more {
                t.serialize_element(&(self.ench.1 as u64))?;
                t.serialize_element(&((self.ench.1 >> 64) as u64))?;
            }
        }
        if art {
            t.serialize_element(&self.art)?;
        }
        if named {
            t.serialize_element(&self.name)?;
        }
        if ruled {
            t.serialize_element(&self.rights)?;
        }
        t.end()
    }
}

impl<'de> Deserialize<'de> for Stack {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Stack, D::Error> {
        struct V;
        impl<'de> serde::de::Visitor<'de> for V {
            type Value = Stack;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("un objet")
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<Stack, A::Error> {
                let missing = || serde::de::Error::custom("objet tronque");
                let court: u16 = seq.next_element()?.ok_or_else(missing)?;
                let mut plus = 0u32;
                let id = if court & LARGE != 0 {
                    let mut reste: u32 = seq.next_element()?.ok_or_else(missing)?;
                    if reste & SUITE != 0 {
                        reste &= !SUITE;
                        plus = seq.next_element()?.ok_or_else(missing)?;
                    }
                    if reste >> 17 != 0 {
                        return Err(serde::de::Error::custom("numero d'objet impossible"));
                    }
                    reste << 15 | (court & !LARGE) as Id
                } else {
                    court as Id
                };
                let n: u8 = seq.next_element()?.ok_or_else(missing)?;
                let dur: u16 = seq.next_element()?.ok_or_else(missing)?;
                let ench = if n & ENCHANTED != 0 {
                    let first: u64 = seq.next_element()?.ok_or_else(missing)?;
                    let rest = if first & MORE != 0 {
                        let lo: u64 = seq.next_element()?.ok_or_else(missing)?;
                        let hi: u64 = seq.next_element()?.ok_or_else(missing)?;
                        lo as u128 | (hi as u128) << 64
                    } else {
                        0
                    };
                    Ench(first & !MORE, rest)
                } else {
                    Ench::NONE
                };
                let count = n & !ENCHANTED;
                let art: u64 = if adorned(count) { seq.next_element()?.ok_or_else(missing)? } else { 0 };
                let name: u64 = if dur & NAMED != 0 { seq.next_element()?.ok_or_else(missing)? } else { 0 };
                let rights: u64 = if dur & RIGHTS != 0 { seq.next_element()?.ok_or_else(missing)? } else { 0 };
                Ok(Stack { id, n: if adorned(count) { count & !ADORNED } else { count }, dur: dur & !(NAMED | RIGHTS), ench, art, name, rights, plus })
            }
        }
        d.deserialize_tuple(11, V)
    }
}

pub const STICK: Id = 256;
pub const COAL: Id = 257;
pub const IRON_INGOT: Id = 258;
pub const GOLD_INGOT: Id = 259;
pub const DIAMOND: Id = 260;
pub const VOLT_DUST: Id = 261;
pub const SEEDS: Id = 262;
pub const WHEAT_ITEM: Id = 263;
pub const BREAD: Id = 264;
pub const CARROT_ITEM: Id = 265;
pub const RAW_MEAT: Id = 266;
pub const COOKED_MEAT: Id = 267;
pub const LEATHER: Id = 268;
pub const FEATHER: Id = 269;
pub const EGG: Id = 270;
pub const STRING: Id = 271;
pub const BONE: Id = 272;
pub const ROTTEN: Id = 273;
pub const SPORE: Id = 274;
pub const PEARL: Id = 275;
pub const EMBER_CRYSTAL: Id = 276;
pub const BUCKET: Id = 277;
pub const WATER_BUCKET: Id = 278;
pub const LAVA_BUCKET: Id = 279;
pub const LIGHTER: Id = 280;
pub const APPLE: Id = 281;
pub const FLINT: Id = 282;
pub const WYRM_HEART: Id = 283;
pub const ARROW: Id = 284;
pub const CART: Id = 285;
/// Acier forge de l'Abime : ameliore un outil de diamant.
pub const TAMAHAGANE: Id = 286;
pub const ITEM_END: Id = 287;

// Cuisine et ferme (les identifiants 300 a 319 sont ceux des outils).
pub const COOKED_RICE: Id = 320;
pub const SOY_BEANS: Id = 321;
pub const EDAMAME: Id = 322;
pub const TOFU: Id = 323;
pub const MISO_SOUP: Id = 324;
pub const NABE: Id = 325;
pub const RAW_BIRD: Id = 326;
pub const YAKITORI: Id = 327;
pub const RAW_FISH: Id = 328;
pub const COOKED_FISH: Id = 329;
pub const FUGU: Id = 330;
pub const SUSHI: Id = 331;
pub const NORI: Id = 332;
pub const TEA_LEAF: Id = 333;
pub const DRIED_TEA: Id = 334;
pub const GREEN_TEA: Id = 335;
pub const KABOCHA_SLICE: Id = 336;
pub const ROAST_KABOCHA: Id = 337;
pub const KABOCHA_SEEDS: Id = 338;
pub const TAMAGOYAKI: Id = 339;
pub const BENTO: Id = 340;
pub const BOWL: Id = 341;
pub const FERTILIZER: Id = 342;
pub const SHEARS: Id = 343;
pub const FISHING_ROD: Id = 344;
pub const MORE_END: Id = 345;
/// Outils : TOOL_BASE + genre * 4 + niveau (bois, pierre, fer, diamant).
pub const TOOL_BASE: Id = 300;
pub const PICK: u8 = 0;
pub const AXE: u8 = 1;
pub const SHOVEL: u8 = 2;
pub const SWORD: u8 = 3;
pub const HOE: u8 = 4;

/// Cinquieme niveau (tamahagane) : TOOL4_BASE + genre.
pub const TOOL4_BASE: Id = 360;
// Armes japonaises.
/// Arc long.
pub const YUMI: Id = 365;
/// Lance : se manie ou se jette.
pub const YARI: Id = 366;
/// Arme d'hast a longue portee, qui fauche tout un groupe.
pub const NAGINATA: Id = 367;
/// Dague tres rapide.
pub const TANTO: Id = 368;
/// Massue cloutee, lente et devastatrice.
pub const TETSUBO: Id = 369;
/// Lame de jet.
pub const KUNAI: Id = 370;
/// Bouclier de bois (tate).
pub const SHIELD: Id = 371;

// Objets des autres mondes.
/// Eclat de tamahagane, tire du sable de fer de Yomi.
pub const TAMA_SHARD: Id = 372;
/// Robe de plumes celeste : dans l'inventaire, elle permet de planer.
pub const HAGOROMO: Id = 373;
/// Peche celeste : la manger transporte a quelques pas de la.
pub const PEACH: Id = 374;
/// Koban : piece d'or ovale, monnaie des villages.
pub const KOBAN: Id = 375;
pub const REALM_END: Id = 376;
/// Ecritoire : le papier washi (de bambou), le livre, et le makimono, rouleau enchante qui garde des
/// enchantements pour l'enclume (le livre enchante de Minecraft).
pub const WASHI: Id = 376;
pub const BOOK: Id = 377;
pub const MAKIMONO: Id = 378;
pub const LORE_END: Id = 379;
/// Remedes : le tokkuri (la fiole vide), les fioles (a boire, eclatante, a brume ; le remede est dans le champ
/// d'usure, voir `potion`), les ya enduites, et les ingredients de l'alambic yakuen.
pub const TOKKURI: Id = 410;
pub const POTION: Id = 411;
pub const SPLASH_POTION: Id = 412;
pub const LINGERING_POTION: Id = 413;
pub const TIPPED_ARROW: Id = 414;
/// Daikon dore (la carotte doree) : vision nocturne.
pub const GOLDEN_DAIKON: Id = 415;
/// Patte d'usagi (la patte de lapin) : saut.
pub const USAGI_FOOT: Id = 416;
/// Creme de braise (la creme de magma) : resistance au feu.
pub const EMBER_CREAM: Id = 417;
/// Kuromitsu, sucre noir (le sucre) : rapidite.
pub const KUROMITSU: Id = 418;
/// Carapace de kappa (le casque de tortue) : un casque de 2 points et 275 coups, fait de cinq ecailles d'umigame ;
/// hors de l'eau, il donne dix secondes de souffle sous l'eau. Il fait aussi le remede du kappa.
pub const KAPPA_SHELL: Id = 419;
/// Kabocha doree (la pasteque scintillante) : soin.
pub const GOLDEN_KABOCHA: Id = 420;
/// Oeil de tsuchigumo (l'oeil d'araignee) : poison ; fermente, il inverse les remedes.
pub const SPIDER_EYE: Id = 421;
pub const FERMENTED_EYE: Id = 422;
/// Larme d'okubi (la larme de ghast) et voile de makura-gaeshi (la membrane de fantome) : regeneration, chute lente.
pub const YUREI_TEAR: Id = 423;
pub const YUREI_VEIL: Id = 424;
/// Mochi (le bloc de slime, pour le suintement).
pub const MOCHI: Id = 425;
/// Souffle de Ryujin (le souffle du dragon) : la fiole laisse une brume.
pub const RYUJIN_BREATH: Id = 426;
pub const ALCHEMY_END: Id = 427;

/// Armures : ARMOR_BASE + matiere * 4 + emplacement.
pub const ARMOR_BASE: Id = 380;
pub const ARMOR_END: Id = ARMOR_BASE + 24;
/// Objets ajoutes apres l'agrandissement de l'atlas : leurs icones sont sur sa troisieme page (ITEM_EXTRA).
pub const EXTRA_BASE: Id = 427;
/// Hachimitsu (la fiole de miel) : un tokkuri de miel. Mitsuro (le rayon de miel) : la cire.
pub const HACHIMITSU: Id = 427;
pub const MITSURO: Id = 428;
/// Le verrou d'une case condamnee de l'artisan karakuri (on ne le tient jamais en main).
pub const LOCKED_SLOT: Id = 429;
/// Boule de neige (yukidama) et fiole d'experience (une fiole de ki qui s'ouvre en orbes).
pub const SNOWBALL: Id = 430;
pub const XP_BOTTLE: Id = 431;
/// Fune : la barque de bois, qu'on pose sur l'eau.
pub const FUNE: Id = 432;
/// Les chariots qui portent un bloc, et la fune a malle (voir `mobs::CHEST_CART` et suivants).
pub const CHEST_CART: Id = 433;
pub const HOPPER_CART: Id = 434;
pub const TNT_CART: Id = 435;
pub const FURNACE_CART: Id = 436;
pub const CHEST_FUNE: Id = 437;
/// La selle (kura) : sur un uma, une roba ou un raba apprivoises, elle permet de les mener ; sur un sanglier, de
/// le monter.
pub const SADDLE: Id = 438;
/// Les bajo, armures d'uma (les armures de cheval) : cuir, fer, or, diamant, tamahagane (BAJO_BASE + matiere - 1).
pub const BAJO_BASE: Id = 439;
pub const BAJO_LEATHER: Id = 439;
pub const BAJO_IRON: Id = 440;
pub const BAJO_GOLD: Id = 441;
pub const BAJO_DIAMOND: Id = 442;
pub const BAJO_TAMAHAGANE: Id = 443;
/// Le daikon au bout d'un baton (la carotte sur un baton) : on mene le sanglier selle, et un coup de baton
/// l'emballe.
pub const DAIKON_STICK: Id = 444;
/// Les hoko (les lances de Minecraft) : bois, pierre, fer, diamant, tamahagane (HOKO_BASE + niveau). Un coup
/// les plante en ligne droite dans tout ce qui se trouve entre 2 et 4,5 blocs ; tenues au clic droit, elles
/// chargent (voir `hoko_stats`).
pub const HOKO_BASE: Id = 445;
pub const HOKO_WOOD: Id = 445;
pub const HOKO_STONE: Id = 446;
pub const HOKO_IRON: Id = 447;
pub const HOKO_DIAMOND: Id = 448;
pub const HOKO_TAMAHAGANE: Id = 449;
/// La tsuna (la laisse de Minecraft) : une corde de chanvre tressee. Elle attache une creature au joueur, a une
/// autre creature, a une barque ou a une palissade (voir `laisse` cote serveur).
pub const TSUNA: Id = 450;
/// Les minerais bruts : ce que rendent les minerais de fer, d'or et d'akagane (le cuivre), a fondre au four.
pub const RAW_IRON: Id = 451;
pub const RAW_GOLD: Id = 452;
pub const RAW_COPPER: Id = 453;
/// Le lingot d'akagane.
pub const COPPER_INGOT: Id = 454;
/// Les pepites de fer, d'or et d'akagane : neuf font un lingot ; le four en tire des outils et armures uses.
pub const IRON_NUGGET: Id = 455;
pub const GOLD_NUGGET: Id = 456;
pub const COPPER_NUGGET: Id = 457;
/// Les outils d'akagane et d'or (niveaux 5 et 6) : base + genre (pioche, hache, pelle, katana, houe).
pub const COPPER_TOOL_BASE: Id = 458;
pub const GOLD_TOOL_BASE: Id = 463;
/// L'armure d'akagane (matiere 6) : base + emplacement (kabuto, do, haidate, suneate).
pub const COPPER_ARMOR_BASE: Id = 468;
/// Les hoko d'akagane et d'or (niveaux 5 et 6).
pub const HOKO_COPPER: Id = 472;
pub const HOKO_GOLD: Id = 473;
/// Le bajo d'akagane (matiere 6 des bajo).
pub const BAJO_COPPER: Id = 474;
/// Les seize teintures (voir `dyes`) : DYE_BASE + couleur.
pub const DYE_BASE: Id = 475;
/// Gunjo (le lapis-lazuli) : le pigment d'outremer, qui donne la teinture bleue.
pub const GUNJO: Id = 491;
/// Boule d'argile (la boule d'argile) : quatre par bloc d'argile nendo, et quatre boules refont le bloc.
pub const NENDO_BALL: Id = 492;
/// Les dix katagami (les motifs de banniere de Minecraft) : des pochoirs de papier, un par motif qui ne se tisse
/// pas sans lui (KATAGAMI + motif - `nobori::FREE`). Le metier hataori ne les use pas.
pub const KATAGAMI: Id = 493;
pub const EXTRA_END: Id = 503;
/// Les barques des autres essences de bois (celles de hinoki sont `FUNE` et `CHEST_FUNE`) : `FUNE_WOODS` + essence
/// pour la fune, + 16 + essence pour la fune a malle.
pub const FUNE_WOODS: Id = 504;
pub const FUNE_WOODS_END: Id = FUNE_WOODS + 32;

/// Les objets ajoutes apres les barques : leurs images sont dans `t::ITEM_LATE`.
pub const LATE_BASE: Id = FUNE_WOODS_END;
/// La poche d'encre sumi (la poche d'encre de Minecraft) : elle eteint l'ecrit qui luit, et donne la teinture
/// noire. L'encre de hotaru-ika (la poche d'encre luisante) : elle fait luire l'ecrit d'un panneau.
pub const INK_SAC: Id = LATE_BASE;
pub const GLOW_INK: Id = LATE_BASE + 1;
/// Le fruit de hozuki (la baie lumineuse de Minecraft) : une lanterne orange qui se mange, et qui plante la liane
/// hozuki sous un plafond.
pub const HOZUKI_MI: Id = LATE_BASE + 2;
/// Kinoko-jiru (le ragout de champignons) : un bol, un shiitake et un beni-tengu-take ; 6 / 7,2.
pub const KINOKO_JIRU: Id = LATE_BASE + 3;
/// La feve de kakao (la feve de cacao) : elle pose la cabosse contre un kusu et donne la teinture brune ; le
/// biscuit au kakao (le cookie).
pub const KAKAO_MAME: Id = LATE_BASE + 4;
pub const KUKKI: Id = LATE_BASE + 5;
/// La brique d'urushi (la brique de resine) : un amas d'urushi cuit au four.
pub const URUSHI_RENGA: Id = LATE_BASE + 6;
/// Le soja noirci (la pomme de terre empoisonnee) : deux fois sur cent, en plus, d'un soja mur ; il empoisonne
/// six fois sur dix.
pub const SOJA_NOIRCI: Id = LATE_BASE + 7;
/// Le kabu (la betterave), ses graines, et le kabu-jiru (la soupe de betteraves) : six kabu et un bol.
pub const KABU_ITEM: Id = LATE_BASE + 8;
pub const KABU_SEEDS: Id = LATE_BASE + 9;
pub const KABU_JIRU: Id = LATE_BASE + 10;
/// La tranche de suika (la tranche de pasteque) et ses graines ; la tarte au kabocha (la tarte a la citrouille) :
/// une kabocha, un kuromitsu et un oeuf.
pub const SUIKA_SLICE: Id = LATE_BASE + 11;
pub const SUIKA_SEEDS: Id = LATE_BASE + 12;
pub const KABOCHA_PAI: Id = LATE_BASE + 13;
/// Les baies de kokemomo (les baies sucrees) : elles se mangent et plantent le buisson.
pub const KOKEMOMO_MI: Id = LATE_BASE + 14;
/// Les graines de kagaribibana et la cosse d'utsubokazura (les graines de torchflower et la cosse de pitcher) : elles
/// plantent les cultures anciennes.
pub const KAGARI_TANE: Id = LATE_BASE + 15;
pub const UTSUBO_SAYA: Id = LATE_BASE + 16;
/// La tuile kawara (la brique de Minecraft) : une boule d'argile cuite ; quatre font un bloc de tuiles kawara.
pub const KAWARA_HEN: Id = LATE_BASE + 17;
/// Le gabarit du tamahagane (le gabarit d'amelioration en netherite) : a la kajiba, il porte une piece de diamant
/// au tamahagane.
pub const TAMA_GABARIT: Id = LATE_BASE + 18;
/// Le cahier et fude (le livre et la plume) et le soshi (le livre signe) : voir `soshi`.
pub const WRITABLE_BOOK: Id = LATE_BASE + 19;
pub const WRITTEN_BOOK: Id = LATE_BASE + 20;
/// Les poissons (D9b) : le saba grille (la morue cuite, 5 / 6) ; le sake cru (le saumon, 2 / 0,4), qui grille en
/// `COOKED_FISH` ; les seaux ou nage un poisson vivant (les seaux a poisson), qui le relachent avec leur eau.
pub const COOKED_SABA: Id = LATE_BASE + 21;
pub const RAW_SAKE: Id = LATE_BASE + 22;
pub const SABA_BUCKET: Id = LATE_BASE + 23;
pub const SAKE_BUCKET: Id = LATE_BASE + 24;
pub const FUGU_BUCKET: Id = LATE_BASE + 25;
/// Le nettaigyo (le poisson tropical, 1 / 0,2 ; il ne se cuit pas) et son seau, qui garde sa robe.
pub const NETTAIGYO: Id = LATE_BASE + 26;
pub const NETTAIGYO_BUCKET: Id = LATE_BASE + 27;
/// L'usagi (le lapin, D9d) : sa chair crue (3 / 1,8), grillee (5 / 6), et sa peau (quatre font un cuir).
pub const RAW_USAGI: Id = LATE_BASE + 28;
pub const COOKED_USAGI: Id = LATE_BASE + 29;
pub const USAGI_HIDE: Id = LATE_BASE + 30;
/// Le seau de lait (D9e) : on trait le cerf et le yagi au seau ; boire le lait chasse tous les effets.
pub const MILK_BUCKET: Id = LATE_BASE + 31;
/// Le horagai, la conque des yamabushi (la corne de chevre) : sa parure est son air (`HORAGAI_TUNES`) ; il sonne a
/// 256 blocs, puis se tait sept secondes.
pub const HORAGAI: Id = LATE_BASE + 32;
/// L'ecaille d'umigame (turtle_scute) : le petit la laisse en grandissant ; cinq font la carapace de kappa.
pub const UMIGAME_UROKO: Id = LATE_BASE + 33;
/// Le seau ou nage un otamajakushi (le seau de tetard).
pub const OTAMA_BUCKET: Id = LATE_BASE + 34;
/// L'ecaille de senzankō (armadillo_scute) : adulte, il en perd une de temps en temps (voir
/// `server::mobs::senzanko`).
pub const SENZANKO_UROKO: Id = LATE_BASE + 35;
/// L'armure d'okami (wolf_armor) : six ecailles de senzankō ; l'okami apprivoise qui la porte n'est plus blesse,
/// elle s'use d'autant (64 points), et une ecaille la repare de 8 (de 16 a l'enclume).
pub const OKAMI_YOROI: Id = LATE_BASE + 36;
/// Le seau ou nage un osanshouo (axolotl_bucket) : il garde sa robe, son age et sa vie.
pub const OSANSHOUO_BUCKET: Id = LATE_BASE + 37;
/// Les armures d'omugai (nautilus_armor) : akagane, fer, or, diamant, tamahagane.
pub const OMUGAI_YOROI_BASE: Id = LATE_BASE + 38;
pub const OMUGAI_YOROI_COPPER: Id = OMUGAI_YOROI_BASE;
pub const OMUGAI_YOROI_IRON: Id = OMUGAI_YOROI_BASE + 1;
pub const OMUGAI_YOROI_GOLD: Id = OMUGAI_YOROI_BASE + 2;
pub const OMUGAI_YOROI_DIAMOND: Id = OMUGAI_YOROI_BASE + 3;
pub const OMUGAI_YOROI_TAMAHAGANE: Id = OMUGAI_YOROI_BASE + 4;
/// La coquille d'omugai (nautilus_shell).
pub const OMUGAI_KARA: Id = LATE_BASE + 43;
/// L'armure de mailles kusari (chainmail) : casque, katabira, hakama et jambieres de mailles ; elle ne se fabrique
/// pas (les monstres la portent, les marchands la vendent).
pub const KUSARI_BASE: Id = LATE_BASE + 44;
/// La matiere des mailles.
pub const KUSARI_TIER: u8 = 8;
/// La kin-ringo, la pomme doree (golden_apple) : huit lingots d'or autour d'une pomme ; elle exorcise le tsukimono.
pub const KIN_RINGO: Id = LATE_BASE + 48;
/// La kin-ringo benie, la pomme doree enchantee (enchanted_golden_apple) : elle ne se fabrique pas, on la trouve.
pub const KIN_RINGO_KAMI: Id = LATE_BASE + 49;
/// Le manche de kama du kamaitachi (breeze_rod) : quatre kazedama.
pub const KAMA_E: Id = LATE_BASE + 50;
/// Le kazedama, une boule de vent (wind_charge) : lancee, elle eclate en rafale qui repousse tout.
pub const KAZEDAMA: Id = LATE_BASE + 51;
/// L'eclat de Ryugu, la pierre du palais englouti (prismarine_shard) : le shachihoko en laisse.
pub const RYUGU_KAKERA: Id = LATE_BASE + 52;
/// La perle de Ryugu, qui luit (prismarine_crystals) : le shachihoko en laisse.
pub const RYUGU_TAMA: Id = LATE_BASE + 53;
/// Le seau d'io-mochi (bucket of sulfur cube) : un gros io-mochi pris au seau, avec le bloc qu'il a avale (dans
/// `art`).
pub const IO_MOCHI_BUCKET: Id = LATE_BASE + 54;
/// Le dokyu, l'arbalete (crossbow) : 465 d'usure ; on le bande en maintenant le clic (1,25 s, un quart de seconde de
/// moins par niveau de Charge rapide), il garde son trait (`dokyu_loaded`), et un clic le tire.
pub const DOKYU: Id = LATE_BASE + 55;
/// L'omamori d'immortalite (totem_of_undying) : tenu en main a l'instant de mourir, il se consume et garde son
/// porteur en vie (un coeur, regeneration II, absorption II, resistance au feu). L'onmyoji le laisse toujours.
pub const OMAMORI: Id = LATE_BASE + 56;
/// La fiole du mauvais presage (ominous_bottle) : bue, elle donne le Mauvais presage (de I a V selon sa parure
/// `art`) pour 100 minutes. Le chef d'une bande qui meurt hors d'un raid la laisse.
pub const OMINOUS_BOTTLE: Id = LATE_BASE + 57;
/// Le reishi au bout d'un baton (le champignon biscornu au bout d'un baton) : il mene le yōgan-gani selle.
pub const REISHI_STICK: Id = LATE_BASE + 58;
/// Le kuro-renga, la brique noire de Yomi (la brique du Nether) : la roche de Yomi cuite. Quatre font le bloc.
pub const KURO_HEN: Id = LATE_BASE + 59;
/// Le cristal reiseki (end_crystal) : pose sur l'obsidienne ou la roche-mere, il devient une entite qui soigne le
/// Ryujin a moins de 32 blocs, et explose (6) au moindre coup. Quatre sur l'autel du retour rappellent le Ryujin.
pub const REISEKI: Id = LATE_BASE + 60;
/// La coquille de sazae (la carapace de shulker), que laisse la sazae-oni.
pub const SAZAE_GARA: Id = LATE_BASE + 61;
/// L'etoile d'Orochi (l'etoile du Nether) : il la laisse en mourant ; elle ne disparait jamais au sol.
pub const OROCHI_HOSHI: Id = LATE_BASE + 62;
/// La peche grillee (le fruit de chorus eclate) : la peche celeste passee au four. Elle ne se mange pas ; quatre
/// font le jade lilas, et le shakujo celeste en demande une.
pub const YAKI_MOMO: Id = LATE_BASE + 63;
/// La fusee hanabi (firework_rocket) : sa duree de vol et ses etoiles dans sa parure (voir `hanabi`).
pub const HANABI: Id = LATE_BASE + 64;
/// L'etoile de hanabi (firework_star) : sa forme, ses couleurs, ses fondus dans sa parure.
pub const HANABI_BOSHI: Id = LATE_BASE + 65;
/// Le hidama, la boule de feu (fire_charge) : il allume comme le briquet, en se consumant ; le lanceur le tire.
pub const HIDAMA: Id = LATE_BASE + 66;
/// Le hōi-ban, la boussole (compass) : il montre le point d'apparition, ou sa jishaku-ishi s'il est aimante (voir
/// `hoiban`).
pub const HOIBAN: Id = LATE_BASE + 67;
/// Le wadokei, l'horloge (clock) : l'heure du jour, a la surface.
pub const WADOKEI: Id = LATE_BASE + 68;
/// La tōmegane, la longue-vue (spyglass) : elle grossit dix fois.
pub const TOMEGANE: Id = LATE_BASE + 69;
/// La boussole des ames (recovery_compass) : le lieu de la derniere mort.
pub const TAMASHII_HOIBAN: Id = LATE_BASE + 70;
/// L'eclat de suisho (amethyst_shard), que rend le cristal de roche.
pub const SUISHO: Id = LATE_BASE + 71;
/// L'eclat de hibiki (echo_shard) : la resonance des profondeurs ; huit font la boussole des ames.
pub const HIBIKI: Id = LATE_BASE + 72;
/// L'ezu vierge (empty_map) : utilise, il devient un ezu dessine (voir `ezu`).
pub const EZU_SHIRO: Id = LATE_BASE + 73;
/// L'ezu dessine (filled_map) : sa parure est le numero de sa carte.
pub const EZU: Id = LATE_BASE + 74;
/// L'umi-no-kokoro, le coeur des mers (heart_of_the_sea) : avec huit coquilles d'omugai, il fait le kanju.
pub const UMI_KOKORO: Id = LATE_BASE + 75;
/// L'iō, le soufre (quatre iō-toge ; neuf font une funki-ishi).
pub const IO: Id = LATE_BASE + 76;
/// Fin (exclue) : apres le mouton et le charbon de bois (G8).
pub const LATE_END: Id = crate::portail::ITEMS_END;
pub use crate::kaseki::{HONOO_BO, HONOO_KONA};
/// La hotaru-ya (la fleche spectrale) : une ya poudree de cristal de braise ; ce qu'elle touche luit dix secondes
/// (SpectralArrow.doPostHurtEffects : 200 ticks de Lueur). Quatre cristaux et une ya en font deux.
pub const HOTARU_YA: Id = crate::yomi::SEKIEI + 1;
/// L'ayashii-jiru, la soupe suspecte (suspicious_stew, voir `ayashi`) : sa parure dit l'effet de sa fleur.
pub const AYASHI_JIRU: Id = HOTARU_YA + 1;
/// La nafuda, l'etiquette de nom (name_tag, voir `nafuda`).
pub const NAFUDA: Id = HOTARU_YA + 2;
/// Le kinchaku, la bourse (bundle), puis ses seize teintes (voir `kinchaku`).
pub const KINCHAKU: Id = HOTARU_YA + 3;
/// Les seize zabuton, les coussins (cushion, voir `zabuton`).
pub const ZABUTON: Id = KINCHAKU + 17;
/// G8 : le mouton cru et grille (mutton, cooked_mutton : 2 / 1,2 et 6 / 9,6), a part de la viande commune.
pub const RAW_MUTTON: Id = ZABUTON + 16;
pub const COOKED_MUTTON: Id = ZABUTON + 17;
/// G8 : le charbon de bois (charcoal), d'un tronc cuit, a part du charbon : il brule autant et vaut le charbon dans
/// les recettes de l'etiquette `#coals` (torches, irori, hidama).
pub const CHARCOAL: Id = ZABUTON + 18;
/// G9 : l'oeuf bleu et l'oeuf brun (blue_egg, brown_egg) que pondent les grues des climats froid et chaud ; lances,
/// ils font eclore une grue de leur climat ; ils valent l'oeuf dans les recettes (`#eggs`).
pub const AO_TAMAGO: Id = ZABUTON + 19;
pub const CHA_TAMAGO: Id = ZABUTON + 20;

/// Les trois oeufs de grue (`#eggs`).
pub fn is_egg(id: Id) -> bool {
    matches!(id, EGG | AO_TAMAGO | CHA_TAMAGO)
}

/// La matiere d'une armure d'omugai, au rang des bajo (`bajo`) : fer 2, or 3, diamant 4, tamahagane 5, akagane 6.
pub fn omugai_yoroi(id: Id) -> Option<u8> {
    match id {
        OMUGAI_YOROI_COPPER => Some(6),
        OMUGAI_YOROI_IRON => Some(2),
        OMUGAI_YOROI_GOLD => Some(3),
        OMUGAI_YOROI_DIAMOND => Some(4),
        OMUGAI_YOROI_TAMAHAGANE => Some(5),
        _ => None,
    }
}

/// Les huit airs du horagai (Instruments) : ceux des cornes du yagi (mediter, chanter, chercher, ressentir), puis
/// ceux du yagi qui crie (admirer, appeler, languir, rever).
pub const HORAGAI_TUNES: [&str; 8] = ["Mokusō", "Uta", "Tansaku", "Kanjiru", "Shōsan", "Yobigoe", "Akogare", "Yume"];
/// Le temps de repos du horagai, en secondes (140 ticks).
pub const HORAGAI_REST: f64 = 7.0;

/// Un seau ou nage un poisson : son genre de creature.
pub fn fish_bucket(id: Id) -> Option<crate::mobs::Espece> {
    match id {
        SABA_BUCKET => Some(crate::mobs::SABA),
        SAKE_BUCKET => Some(crate::mobs::SAKE),
        FUGU_BUCKET => Some(crate::mobs::FUGU),
        NETTAIGYO_BUCKET => Some(crate::mobs::NETTAIGYO),
        OTAMA_BUCKET => Some(crate::mobs::OTAMA),
        OSANSHOUO_BUCKET => Some(crate::mobs::OSANSHOUO),
        _ => None,
    }
}

/// Le seau qui prend un poisson de ce genre.
pub fn bucket_of(kind: crate::mobs::Espece) -> Option<Id> {
    match kind {
        crate::mobs::SABA => Some(SABA_BUCKET),
        crate::mobs::SAKE => Some(SAKE_BUCKET),
        crate::mobs::FUGU => Some(FUGU_BUCKET),
        crate::mobs::NETTAIGYO => Some(NETTAIGYO_BUCKET),
        crate::mobs::OTAMA => Some(OTAMA_BUCKET),
        crate::mobs::OSANSHOUO => Some(OSANSHOUO_BUCKET),
        _ => None,
    }
}

/// La fune d'une essence, et sa fune a malle.
pub fn fune(essence: crate::woods::Essence) -> Id {
    if essence == crate::woods::HINOKI {
        FUNE
    } else if essence >= crate::woods::PREMIERE {
        crate::apport::barque_de(essence, false)
    } else {
        FUNE_WOODS + essence as Id
    }
}

pub fn chest_fune(essence: crate::woods::Essence) -> Id {
    if essence == crate::woods::HINOKI {
        CHEST_FUNE
    } else if essence >= crate::woods::PREMIERE {
        crate::apport::barque_de(essence, true)
    } else {
        FUNE_WOODS + 16 + essence as Id
    }
}

/// L'essence d'une barque, et si elle porte une malle ; rien pour un autre objet.
pub fn fune_of(id: Id) -> Option<(crate::woods::Essence, bool)> {
    match id {
        FUNE => Some((crate::woods::HINOKI, false)),
        CHEST_FUNE => Some((crate::woods::HINOKI, true)),
        _ if (FUNE_WOODS..FUNE_WOODS_END).contains(&id) => {
            let k = id - FUNE_WOODS;
            let essence = k % 16;
            (essence != crate::woods::HINOKI && essence < crate::woods::ALL).then_some((essence, k >= 16))
        }
        _ => crate::apport::barque(id),
    }
}

/// Les barques des autres essences que le hinoki : les funes, puis les funes a malle.
pub fn wood_funes() -> impl Iterator<Item = Id> {
    crate::woods::flottantes().skip(1).map(fune).chain(crate::woods::flottantes().skip(1).map(chest_fune))
}

/// Le niveau d'un hoko (0 bois, 1 pierre, 2 fer, 3 diamant, 4 tamahagane, 5 akagane, 6 or).
pub fn hoko(id: Id) -> Option<u8> {
    match id {
        HOKO_COPPER => Some(5),
        HOKO_GOLD => Some(6),
        _ => (HOKO_BASE..HOKO_BASE + 5).contains(&id).then(|| (id - HOKO_BASE) as u8),
    }
}

/// Le hoko de ce niveau.
pub fn hoko_id(tier: u8) -> Id {
    match tier {
        5 => HOKO_COPPER,
        6 => HOKO_GOLD,
        t => HOKO_BASE + t.min(4) as Id,
    }
}

/// Une fenetre de la charge d'un hoko (KineticWeapon.Condition) : jusqu'a `ticks` apres le delai, pourvu que la
/// vitesse (du porteur, ou relative a la cible pour les degats) atteigne `speed` blocs par seconde.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    pub ticks: u32,
    pub speed: f64,
}

/// Ce qui fait un hoko (Item.Properties.spear).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hoko {
    /// Duree d'un coup en secondes (la cadence vaut son inverse).
    pub swing: f64,
    /// Degats par bloc par seconde de vitesse relative pendant la charge.
    pub mult: f64,
    /// Ticks avant que la charge ne porte.
    pub delay: u32,
    /// Desarconner, repousser, blesser.
    pub dismount: Window,
    pub knock: Window,
    pub damage: Window,
}

/// Les hoko de Minecraft (bois, pierre, fer, diamant, netherite, cuivre, or), les durees ramenees en ticks
/// entiers.
pub fn hoko_stats(tier: u8) -> Hoko {
    let w = |secs: f64, speed: f64| Window { ticks: (secs * 20.0) as u32, speed };
    let h = |swing, mult, delay: f64, dis: (f64, f64), kb: (f64, f64), dmg: (f64, f64)| Hoko {
        swing,
        mult,
        delay: (delay * 20.0) as u32,
        dismount: w(dis.0, dis.1),
        knock: w(kb.0, kb.1),
        damage: w(dmg.0, dmg.1),
    };
    match tier {
        0 => h(0.65, 0.7, 0.75, (5.0, 14.0), (10.0, 5.1), (15.0, 4.6)),
        1 => h(0.75, 0.82, 0.7, (4.5, 13.0), (9.0, 5.1), (13.75, 4.6)),
        2 => h(0.95, 0.95, 0.6, (2.5, 11.0), (6.75, 5.1), (11.25, 4.6)),
        3 => h(1.05, 1.075, 0.5, (3.0, 10.0), (6.5, 5.1), (10.0, 4.6)),
        5 => h(0.85, 0.82, 0.65, (4.0, 12.0), (8.25, 5.1), (12.5, 4.6)),
        6 => h(0.95, 0.7, 0.7, (3.5, 13.0), (8.5, 5.1), (13.75, 4.6)),
        _ => h(1.15, 1.2, 0.4, (2.5, 9.0), (5.5, 5.1), (8.75, 4.6)),
    }
}

/// L'allonge d'un coup de hoko (AttackRange) : de 2 a 4,5 blocs, 6,5 en creatif ; la boite des cibles
/// s'elargit de 0,125.
pub const HOKO_REACH: (f64, f64, f64) = (2.0, 4.5, 6.5);
pub const HOKO_MARGIN: f64 = 0.125;
/// Une cible ne prend qu'un coup de charge toutes les 10 ticks.
pub const HOKO_CONTACT: u32 = 10;

/// La matiere d'un bajo (1 cuir, 2 fer, 3 or, 4 diamant, 5 tamahagane, 6 akagane), comme le numero d'armure
/// montre sur l'uma.
pub fn bajo(id: Id) -> Option<u8> {
    if id == BAJO_COPPER {
        return Some(6);
    }
    (BAJO_BASE..BAJO_BASE + 5).contains(&id).then(|| (id - BAJO_BASE) as u8 + 1)
}

/// (armure, robustesse, tenue contre le recul) d'un bajo, comme l'emplacement BODY des matieres de Minecraft :
/// cuir 3, fer 5, or 7, diamant 11 (robustesse 2), netherite 19 (robustesse 3, recul 0,1) pour le tamahagane,
/// cuivre 4 pour l'akagane.
pub fn bajo_defense(tier: u8) -> (f64, f64, f64) {
    match tier {
        1 => (3.0, 0.0, 0.0),
        2 => (5.0, 0.0, 0.0),
        3 => (7.0, 0.0, 0.0),
        4 => (11.0, 2.0, 0.0),
        5 => (19.0, 3.0, 0.1),
        6 => (4.0, 0.0, 0.0),
        _ => (0.0, 0.0, 0.0),
    }
}

/// Ce qui se lance au clic droit : fioles eclatantes et de brume, boules de neige, oeufs, perles d'esprit,
/// fioles d'experience.
pub fn throwable(id: Id) -> bool {
    matches!(id, SPLASH_POTION | LINGERING_POTION | SNOWBALL | EGG | AO_TAMAGO | CHA_TAMAGO | PEARL | XP_BOTTLE | KAZEDAMA)
}

/// Une lame : sabre, hache, lance ou couteau, que le necessaire de soudure repare.
pub fn lame(id: Id) -> bool {
    use crate::apport::{COUTEAU, FER_BALEINE, HACHE_BUCHERON, HARPON, TOMAHAWK};
    matches!(tool(id), Some((SWORD | AXE, t)) if t != 0) || hoko(id).is_some_and(|t| t != 0) || matches!(id, TANTO | NAGINATA | YARI | TOMAHAWK | COUTEAU | HARPON | FER_BALEINE | HACHE_BUCHERON)
}

/// Les armes de jet que l'on tient : le yari, le kunai, et celles des autres pays (le genre de leur projectile est
/// leur numero d'objet).
pub fn jet(id: Id) -> bool {
    matches!(id, YARI | KUNAI | crate::apport::TOMAHAWK | crate::apport::HARPON | crate::apport::FER_BALEINE | crate::apport::BALLE | crate::apport::FER_LANCER | crate::apport::PALET | crate::apport::PIERRE_BERGER)
}

/// Pesanteur d'un projectile (m/s2) : celle de tout ce qui tombe ; aucune pour la boule de feu (genre 1) et la lance qui revient
/// (4), qui ne sont pas de ce monde.
pub fn proj_gravity(kind: crate::mobs::Espece) -> f64 {
    match kind {
        // La boule de feu, la lance qui revient, le kazedama (11), la rafale du kamaitachi (12) et la boule de feu de
        // l'okubi (13) vont droit.
        1 | 4 | 11 | 12 | 13 => 0.0,
        _ => crate::physics::G,
    }
}
/// Emplacements d'equipement.
pub const HEAD: u8 = 0;
pub const BODY: u8 = 1;
pub const LEGS: u8 = 2;
pub const FEET: u8 = 3;
/// Matieres d'armure : cuir, bambou, fer, or, diamant, tamahagane, akagane.
pub const ARMOR_TIERS: u8 = 7;

pub const fn armor_id(slot: u8, tier: u8) -> Id {
    if tier == 6 {
        COPPER_ARMOR_BASE + slot as Id
    } else if tier == KUSARI_TIER {
        KUSARI_BASE + slot as Id
    } else {
        ARMOR_BASE + tier as Id * 4 + slot as Id
    }
}

/// La matiere de la carapace de kappa (le casque de tortue) : un casque seul, sans tenue.
pub const KAPPA_TIER: u8 = 7;

/// (emplacement, matiere) d'une piece d'armure.
pub fn armor(id: Id) -> Option<(u8, u8)> {
    if id == KAPPA_SHELL {
        return Some((HEAD, KAPPA_TIER));
    }
    if (COPPER_ARMOR_BASE..COPPER_ARMOR_BASE + 4).contains(&id) {
        return Some(((id - COPPER_ARMOR_BASE) as u8, 6));
    }
    if (KUSARI_BASE..KUSARI_BASE + 4).contains(&id) {
        return Some(((id - KUSARI_BASE) as u8, KUSARI_TIER));
    }
    (ARMOR_BASE..ARMOR_END).contains(&id).then(|| (((id - ARMOR_BASE) % 4) as u8, ((id - ARMOR_BASE) / 4) as u8))
}

/// Emplacement ou se porte un objet : les armures, et la robe de plumes qui se met sur le torse.
/// La case d'armure ou l'objet se pose : celle des pieces d'armure, et la tete pour la kabocha sculptee et les cranes (qui ne
/// s'enfile pas d'un clic droit : elle se pose comme un bloc).
pub fn armor_slot_of(id: Id) -> Option<u8> {
    wear_slot(id).or((id == crate::blocks::CARVED_KABOCHA as Id || crate::dokuro::is(id as crate::blocks::B)).then_some(HEAD))
}

/// La robe de plumes portee sur le torse, et encore bonne a voler (ElytraItem.isFlyEnabled : il lui reste plus d'un
/// cran ; a un cran, elle ne casse pas mais ne vole plus).
pub fn can_glide(body: Option<Stack>) -> bool {
    body.is_some_and(|st| st.id == HAGOROMO && st.dur > 1)
}

pub fn wear_slot(id: Id) -> Option<u8> {
    if id == HAGOROMO {
        Some(BODY)
    } else {
        armor(id).map(|a| a.0).or_else(|| crate::apport::habit(id).map(|h| h.0))
    }
}

/// Points d'armure d'une piece (un demi-plastron de la barre chacun ; 20 au plus pour une tenue complete).
pub fn armor_points(id: Id) -> f64 {
    const POINTS: [[f64; 4]; 9] = [[1.0, 3.0, 2.0, 1.0], [2.0, 4.0, 3.0, 1.0], [2.0, 6.0, 5.0, 2.0], [2.0, 5.0, 3.0, 1.0], [3.0, 8.0, 6.0, 3.0], [3.0, 8.0, 6.0, 3.0], [2.0, 4.0, 3.0, 1.0], [2.0, 0.0, 0.0, 0.0], [2.0, 5.0, 4.0, 1.0]];
    armor(id).map_or_else(|| crate::apport::habit(id).map_or(0.0, |h| h.1), |(slot, tier)| POINTS[tier as usize][slot as usize])
}

/// Robustesse d'une piece : elle empeche les gros coups de percer l'armure.
pub fn armor_toughness(id: Id) -> f64 {
    armor(id).map_or(0.0, |(_, tier)| [0.0, 0.0, 0.0, 0.0, 2.0, 3.0, 0.0, 0.0, 0.0][tier as usize])
}

/// Part du recul annulee par une piece (le tamahagane seul tient bon).
pub fn armor_steady(id: Id) -> f64 {
    armor(id).map_or(0.0, |(_, tier)| if tier == 5 { 0.1 } else { 0.0 })
}

/// Protection d'une tenue : (points, robustesse, tenue au recul).
pub fn defense(worn: &[Slot]) -> (f64, f64, f64) {
    worn.iter().flatten().fold((0.0, 0.0, 0.0), |a, st| (a.0 + armor_points(st.id), a.1 + armor_toughness(st.id), a.2 + armor_steady(st.id)))
}

/// Degats restants apres l'armure. Chaque point retire 4 %, mais un coup violent en perce une partie,
/// d'autant moins que l'armure est robuste ; elle n'arrete jamais plus de 80 %.
pub fn mitigate(dmg: f64, points: f64, toughness: f64) -> f64 {
    let eff = (points - 4.0 * dmg / (toughness + 8.0)).max(points / 5.0).min(20.0);
    dmg * (1.0 - eff / 25.0)
}

/// Usure que subit chaque piece portee quand un coup de `dmg` est encaisse.
pub fn armor_wear(dmg: f64) -> u16 {
    (dmg / 4.0).floor().max(1.0) as u16
}

pub const fn tool_id(kind: u8, tier: u8) -> Id {
    match tier {
        0..=3 => TOOL_BASE + kind as Id * 4 + tier as Id,
        5 => COPPER_TOOL_BASE + kind as Id,
        6 => GOLD_TOOL_BASE + kind as Id,
        _ => TOOL4_BASE + kind as Id,
    }
}

/// Nombre de matieres d'outils : bois, pierre, fer, diamant, tamahagane, akagane, or.
pub const TOOL_TIERS: u8 = 7;

/// Le niveau de minage d'une matiere d'outil, pour les blocs qui exigent un outil (`can_harvest`) : l'akagane
/// mine comme la pierre, l'or comme le bois (les etiquettes `incorrect_for_copper_tool` et
/// `incorrect_for_gold_tool` de Minecraft).
pub fn harvest_level(tier: u8) -> u8 {
    [0, 1, 2, 3, 4, 1, 0][tier.min(6) as usize]
}

/// Vitesse de minage d'une matiere d'outil sur les blocs qui lui conviennent (ToolMaterial.speed) : l'or est le
/// plus rapide de tous, mais ne dure que 32 coups.
pub fn tool_speed(tier: u8) -> f64 {
    [2.0, 4.0, 6.0, 8.0, 9.0, 5.0, 12.0][tier.min(6) as usize]
}

/// (genre, niveau) si l'objet est un outil. Niveaux : bois, pierre, fer, diamant, tamahagane, akagane, or.
pub fn tool(id: Id) -> Option<(u8, u8)> {
    if crate::mods::is_mod_item(id) {
        // Un outil de mod : son genre (decale d'un cran, 0 voulant dire « pas un outil ») et son niveau.
        return crate::mods::with_item(id, |d| (d.tool, d.tier)).filter(|(k, _)| (1..=5).contains(k)).map(|(k, t)| (k - 1, t.min(4)));
    }
    if let Some(o) = crate::apport::objet_de(id) {
        return o.outil;
    }
    if (TOOL_BASE..TOOL_BASE + 20).contains(&id) {
        let k = id - TOOL_BASE;
        Some(((k / 4) as u8, (k % 4) as u8))
    } else if (TOOL4_BASE..TOOL4_BASE + 5).contains(&id) {
        Some(((id - TOOL4_BASE) as u8, 4))
    } else if (COPPER_TOOL_BASE..COPPER_TOOL_BASE + 5).contains(&id) {
        Some(((id - COPPER_TOOL_BASE) as u8, 5))
    } else if (GOLD_TOOL_BASE..GOLD_TOOL_BASE + 5).contains(&id) {
        Some(((id - GOLD_TOOL_BASE) as u8, 6))
    } else {
        None
    }
}

pub fn max_dur(id: Id) -> u16 {
    if let Some(d) = crate::mods::with_item(id, |d| d.durability) {
        return d;
    }
    if let Some(o) = crate::apport::objet_de(id) {
        return o.usure;
    }
    if let Some((slot, tier)) = armor(id) {
        // Le plastron dure plus que le casque ; le diamant, six fois plus que le cuir ; la carapace de kappa, 275.
        return [11, 16, 15, 13][slot as usize] * [5, 9, 15, 7, 33, 37, 11, 25, 15][tier as usize];
    }
    match tool(id).or_else(|| hoko(id).map(|t| (0, t))) {
        // Comme dans Minecraft : bois 59, pierre 131, fer 250, diamant 1561, tamahagane 2031, akagane 190, or 32
        // coups.
        Some((_, tier)) => [59, 131, 250, 1561, 2031, 190, 32][tier as usize],
        None => match id {
            LIGHTER | FISHING_ROD | crate::hakkutsu::HAKE => 64,
            // Sept crans par coup de baton au sanglier.
            DAIKON_STICK => 25,
            // Un cran par coup de baton au yōgan-gani.
            REISHI_STICK => 100,
            SHEARS => 238,
            YUMI => 384,
            DOKYU => 465,
            YARI | TANTO => 250,
            NAGINATA => 300,
            TETSUBO => 500,
            SHIELD => 336,
            HAGOROMO => 432,
            OKAMI_YOROI => 64,
            _ => 0,
        },
    }
}

/// Caracteristiques d'une arme au corps a corps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weapon {
    /// Degats d'un coup porte a pleine charge.
    pub dmg: f64,
    /// Coups a pleine charge par seconde : plus c'est bas, plus il faut attendre entre deux coups.
    pub speed: f64,
    /// Allonge en plus de celle du bras.
    pub reach: f64,
    /// Recul inflige (1 = normal).
    pub knock: f64,
    /// Usure par coup porte (0 : ce n'est pas une arme).
    pub wear: u16,
}

/// Arme que represente l'objet tenu. Un outil frappe aussi, mais s'use deux fois plus vite qu'une arme.
pub fn weapon(held: Option<Id>) -> Weapon {
    let w = |dmg: f64, speed: f64, reach: f64, knock: f64, wear: u16| Weapon { dmg, speed, reach, knock, wear };
    let Some(id) = held else { return w(1.0, 4.0, 0.0, 1.0, 0) };
    // Une arme de mod : ses degats, a la cadence d'un katana.
    if let Some(dmg) = crate::mods::with_item(id, |d| d.damage as f64).filter(|d| *d > 0.0) {
        return w(dmg, 1.6, 0.0, 1.0, 1);
    }
    if let Some(o) = crate::apport::objet_de(id).filter(|o| o.arme.0 > 0.0) {
        let knock = if matches!(id, crate::apport::BATTE | crate::apport::BATTE_LAQUEE) { 1.5 } else { 1.0 };
        return w(o.arme.0 as f64, o.arme.1 as f64, if matches!(id, crate::apport::HARPON | crate::apport::FER_BALEINE) { 0.7 } else { 0.0 }, knock, 1 + o.outil.is_some() as u16);
    }
    match tool(id) {
        Some((kind, tier)) => {
            let t = tier as usize;
            match kind {
                SWORD => w([4.0, 5.0, 6.0, 7.0, 8.0, 5.0, 4.0][t], 1.6, 0.0, 1.0, 1),
                AXE => w([7.0, 9.0, 9.0, 9.0, 10.0, 9.0, 7.0][t], [0.8, 0.8, 0.9, 1.0, 1.0, 0.8, 1.0][t], 0.0, 1.0, 2),
                PICK => w([2.0, 3.0, 4.0, 5.0, 6.0, 3.0, 2.0][t], 1.2, 0.0, 1.0, 2),
                SHOVEL => w([2.5, 3.5, 4.5, 5.5, 6.5, 3.5, 2.5][t], 1.0, 0.0, 1.0, 2),
                _ => w(1.0, [1.0, 2.0, 3.0, 4.0, 4.0, 2.0, 1.0][t], 0.0, 1.0, 2),
            }
        }
        None => match id {
            // Le hoko : 1 + le bonus de sa matiere, a la cadence de son coup (voir `hoko_stats`).
            _ if hoko(id).is_some() => {
                let t = hoko(id).unwrap_or(0);
                w(1.0 + [0.0, 1.0, 2.0, 3.0, 4.0, 1.0, 0.0][t as usize], 1.0 / hoko_stats(t).swing, 0.0, 1.0, 1)
            }
            TANTO => w(3.5, 2.6, 0.0, 0.6, 1),
            NAGINATA => w(6.0, 1.1, 1.5, 1.0, 1),
            // Comme la masse de Minecraft : 6, et son coup plongeant (`smash_bonus`).
            TETSUBO => w(6.0, 0.6, 0.0, 1.7, 1),
            // Comme le trident : 9 au corps a corps.
            YARI => w(9.0, 1.1, 0.7, 1.0, 1),
            _ => w(1.0, 4.0, 0.0, 1.0, 0),
        },
    }
}

/// Part des degats selon le temps `elapsed` (s) ecoule depuis le coup precedent :
/// 20 % si l'on frappe sans attendre, 100 % une fois l'arme revenue en garde.
pub fn charge(elapsed: f64, speed: f64) -> f64 {
    let t = (elapsed * speed).clamp(0.0, 1.0);
    0.2 + 0.8 * t * t
}

/// Le temps pour bander le dokyu, en secondes : 25 ticks, 5 de moins par niveau de Charge rapide
/// (CrossbowItem.getChargeDuration).
pub fn dokyu_charge(quick: u8) -> f64 {
    (25 - 5 * quick as i32).max(0) as f64 / 20.0
}

/// Le trait que garde un dokyu bande, dans `Stack::art` : 0 s'il est vide ; sinon la fleche (1 simple, 2 enduite,
/// 3 une fusee hanabi, 4 une hotaru-ya), son remede (bits 8 a 23) et le nombre de traits (bits 24 a 31 : trois avec Tir multiple).
/// Une fusee y garde sa duree de vol (bits 8-9) et le haut de sa cle d'etoiles (bits 32 a 63), qui la retrouve au
/// registre des hanabi.
pub fn dokyu_load(arrow: &Stack, n: u8) -> u64 {
    let count = (n.max(1) as u64) << 24;
    if arrow.id == HANABI {
        return 3 | (crate::hanabi::flight(arrow.art) as u64) << 8 | count | (arrow.art >> 32) << 32;
    }
    let kind = match arrow.id {
        TIPPED_ARROW => 2,
        HOTARU_YA => 4,
        _ => 1,
    };
    kind | (if arrow.id == TIPPED_ARROW { arrow.dur as u64 } else { 0 }) << 8 | count
}

/// Le trait d'un dokyu bande : la fleche (une seule, son remede compris) et le nombre de traits.
pub fn dokyu_loaded(st: &Stack) -> Option<(Stack, u8)> {
    if st.id != DOKYU || st.art == 0 {
        return None;
    }
    let n = ((st.art >> 24) & 0xFF).max(1) as u8;
    let arrow = match st.art & 0xFF {
        2 => Stack { dur: ((st.art >> 8) & 0xFFFF) as u16, ..Stack::new(TIPPED_ARROW, 1) },
        4 => Stack::new(HOTARU_YA, 1),
        3 => Stack { art: crate::hanabi::find((st.art >> 32) as u32, ((st.art >> 8) & 3) as u8), ..Stack::new(HANABI, 1) },
        _ => Stack::new(ARROW, 1),
    };
    Some((arrow, n))
}

/// Force d'un tir a l'arc pour une corde tenue `held` secondes (0 a 1).
pub fn draw_power(held: f64) -> f64 {
    let t = held.clamp(0.0, 1.0);
    (t * t + 2.0 * t) / 3.0
}

pub fn max_stack(id: Id) -> u8 {
    if let Some(n) = crate::mods::with_item(id, |d| if d.durability > 0 { 1 } else { d.stack.clamp(1, 64) }) {
        return n;
    }
    if let Some(o) = crate::apport::objet_de(id) {
        return o.pile;
    }
    // Les jumeaux vont par deux : une pile, une paire.
    if matches!(id as B, crate::apport::TELEGRAPHE_PORTAILS | crate::apport::MALLE_JUMELLE) {
        return 2;
    }
    // Par seize, comme dans Minecraft : kunai, oeufs, perles, seaux vides.
    if matches!(id, KUNAI | EGG | AO_TAMAGO | CHA_TAMAGO | PEARL | BUCKET | HACHIMITSU | SNOWBALL | WRITTEN_BOOK | crate::yoroikake::YOROI_KAKE) || crate::zabuton::is(id) || id == GOZA as Id || crate::blocks::is_banner(id as B) || crate::woods::is_sign(id as B) {
        // La natte goza aussi (le lit de paille), et les bannieres nobori.
        16
    } else if crate::portail::ouvre(id).is_some() || max_dur(id) > 0 || bajo(id).is_some() || fune_of(id).is_some() || matches!(id, WATER_BUCKET | LAVA_BUCKET | CART | CHEST_CART | HOPPER_CART | TNT_CART | FURNACE_CART | SADDLE | MISO_SOUP | KINOKO_JIRU | KABU_JIRU | AYASHI_JIRU | NABE | GREEN_TEA | MAKIMONO | WRITABLE_BOOK | SABA_BUCKET | SAKE_BUCKET | FUGU_BUCKET | NETTAIGYO_BUCKET | OTAMA_BUCKET | OSANSHOUO_BUCKET | IO_MOCHI_BUCKET | crate::kori::KONAYUKI_BUCKET | OMUGAI_YOROI_COPPER | OMUGAI_YOROI_IRON | OMUGAI_YOROI_GOLD | OMUGAI_YOROI_DIAMOND | OMUGAI_YOROI_TAMAHAGANE | MILK_BUCKET | HORAGAI | OMAMORI | TOMEGANE | POTION | SPLASH_POTION | LINGERING_POTION) || crate::dyes::futon_color(id as B).is_some() || crate::nobori::katagami(id).is_some() || crate::jubako::is_item(id) || crate::kinchaku::is(id) || crate::chikuonki::disc(id).is_some() || crate::momen::is_harness(id) || crate::meirei::icon(id).is_some() || id == crate::kaseki::DENSHO || id == crate::haniwa::HANIWA as Id || id == crate::kagami::KAGAMI as Id {
        1
    } else {
        64
    }
}

/// (faim, saturation) rendues par un aliment. La saturation est une reserve cachee :
/// elle se vide avant la faim, et c'est elle qui fait la valeur d'un vrai repas.
pub fn meal(id: Id) -> Option<(f64, f64)> {
    if crate::mods::is_mod_item(id) {
        return crate::mods::with_item(id, |d| (d.food as f64, d.saturation as f64)).filter(|m| m.0 > 0.0);
    }
    if let Some(o) = crate::apport::objet_de(id) {
        return (o.repas.0 > 0.0).then_some((o.repas.0 as f64, o.repas.1 as f64));
    }
    Some(match id {
        APPLE | PEACH => (4.0, 2.4),
        // La pomme doree, enchantee ou non : 4 points, 9,6 de satiete.
        KIN_RINGO | KIN_RINGO_KAMI => (4.0, 9.6),
        // Le nori, comme le varech seche : un point, vite mange.
        NORI => (1.0, 0.6),
        // Le fruit de hozuki, comme la baie lumineuse : 2 points, 0,4 de satiete.
        HOZUKI_MI => (2.0, 0.4),
        // Le biscuit au kakao, comme le cookie : 2 points, 0,4 de satiete.
        KUKKI => (2.0, 0.4),
        // Le soja noirci, comme la pomme de terre empoisonnee : 2 points, 1,2 de satiete ; le kabu, comme la
        // betterave : 1 point, 1,2.
        SOJA_NOIRCI => (2.0, 1.2),
        KABU_ITEM => (1.0, 1.2),
        // La tranche de suika, comme celle de pasteque : 2 / 1,2 ; la tarte au kabocha, 8 / 4,8.
        SUIKA_SLICE => (2.0, 1.2),
        // Les baies de kokemomo, comme les baies sucrees : 2 / 0,4.
        KOKEMOMO_MI => (2.0, 0.4),
        KABOCHA_PAI => (8.0, 4.8),
        // Le miel, comme la fiole de miel : 6 points, 1,2 de satiete.
        HACHIMITSU => (6.0, 1.2),
        // G7 : le daikon dore, comme la carotte doree (6 / 14,4) ; l'oeil de tsuchigumo, comme celui d'araignee
        // (2 / 3,2) ; l'ayashii-jiru, comme la soupe suspecte (6 / 7,2).
        GOLDEN_DAIKON => (6.0, 14.4),
        SPIDER_EYE => (2.0, 3.2),
        AYASHI_JIRU => (6.0, 7.2),
        BREAD => (5.0, 6.0),
        CARROT_ITEM => (3.0, 3.6),
        RAW_MEAT | RAW_USAGI => (3.0, 1.8),
        RAW_MUTTON => (2.0, 1.2),
        COOKED_MUTTON => (6.0, 9.6),
        COOKED_USAGI => (5.0, 6.0),
        COOKED_MEAT => (8.0, 12.8),
        ROTTEN => (4.0, 0.8),
        COOKED_RICE => (3.0, 3.6),
        SOY_BEANS => (1.0, 0.6),
        EDAMAME => (5.0, 6.0),
        TOFU => (4.0, 4.8),
        MISO_SOUP | KINOKO_JIRU | KABU_JIRU => (6.0, 7.2),
        NABE => (10.0, 12.0),
        RAW_BIRD => (2.0, 1.2),
        YAKITORI => (6.0, 7.2),
        RAW_FISH | RAW_SAKE => (2.0, 0.4),
        COOKED_FISH => (6.0, 9.6),
        COOKED_SABA => (5.0, 6.0),
        FUGU | NETTAIGYO => (1.0, 0.2),
        SUSHI => (5.0, 6.0),
        KABOCHA_SLICE => (2.0, 1.2),
        ROAST_KABOCHA => (5.0, 6.0),
        TAMAGOYAKI => (4.0, 4.8),
        BENTO => (12.0, 14.4),
        GREEN_TEA => (1.0, 1.2),
        // Le lait ne nourrit pas : il se boit ; la fiole du mauvais presage aussi.
        MILK_BUCKET | OMINOUS_BOTTLE => (0.0, 0.0),
        _ => return None,
    })
}
/// Points de faim rendus par un aliment.
pub fn food(id: Id) -> Option<f64> {
    meal(id).map(|m| m.0)
}
/// Effets qu'un aliment donne, avec leur chance (tous ensemble), comme ceux de Minecraft : la chair crue
/// d'oiseau (le poulet) affame une fois sur trois, la chair d'oni (la chair putrefiee) quatre fois sur cinq,
/// le fugu (le poisson-globe) empoisonne a coup sur.
pub fn food_effects(id: Id) -> (Vec<crate::effects::Effect>, f64) {
    use crate::effects::{self as fx, Effect};
    match id {
        ROTTEN => (vec![Effect::new(fx::HUNGER, 0, 600)], 0.8),
        RAW_BIRD => (vec![Effect::new(fx::HUNGER, 0, 600)], 0.3),
        FUGU => (vec![Effect::new(fx::POISON, 1, 1200), Effect::new(fx::HUNGER, 2, 300), Effect::new(fx::NAUSEA, 0, 300)], 1.0),
        // Le soja noirci : poison I pendant 5 secondes, six fois sur dix.
        SOJA_NOIRCI => (vec![Effect::new(fx::POISON, 0, 100)], 0.6),
        // L'oeil de tsuchigumo : poison I pendant 5 secondes, a coup sur (Consumables.SPIDER_EYE).
        SPIDER_EYE => (vec![Effect::new(fx::POISON, 0, 100)], 1.0),
        // La pomme doree : regeneration II 5 s, absorption I 2 min ; l'enchantee : regeneration II 20 s,
        // absorption IV 2 min, resistance et resistance au feu 5 min.
        KIN_RINGO => (vec![Effect::new(fx::REGENERATION, 1, 100), Effect::new(fx::ABSORPTION, 0, 2400)], 1.0),
        KIN_RINGO_KAMI => (vec![Effect::new(fx::REGENERATION, 1, 400), Effect::new(fx::ABSORPTION, 3, 2400), Effect::new(fx::RESISTANCE, 0, 6000), Effect::new(fx::FIRE_RESISTANCE, 0, 6000)], 1.0),
        // Les plats des deux rives : le daifuku rend deux points de vie, les crepes font marcher plus vite deux minutes.
        crate::apport::DAIFUKU => (vec![Effect::new(fx::REGENERATION, 0, 100)], 1.0),
        crate::apport::CREPES_THE => (vec![Effect::new(fx::SPEED, 0, 2400)], 1.0),
        // Le chocolat : de l'elan plus que de quoi nourrir (voir `suisse::cuisine`).
        _ => crate::suisse::cuisine::elan(id).map_or((Vec::new(), 0.0), |t| (vec![Effect::new(fx::SPEED, 0, t as i32)], 1.0)),
    }
}
/// Ce qui se mange meme le ventre plein (le the, la peche celeste, comme le fruit de chorus de Minecraft).
pub fn always_edible(id: Id) -> bool {
    matches!(id, GREEN_TEA | PEACH | MILK_BUCKET | KIN_RINGO | KIN_RINGO_KAMI | OMINOUS_BOTTLE | AYASHI_JIRU | crate::apport::LARMES_SQUONK)
}
/// Duree d'un repas, en secondes (32 ticks dans Minecraft).
pub const EAT_TIME: f64 = 1.6;

/// Duree du repas de cet aliment : 0,8 s pour le nori (16 ticks, comme le varech seche), 1,6 s sinon.
pub fn eat_time(id: Id) -> f64 {
    match id {
        NORI => 0.8,
        // Le miel se boit en 40 ticks.
        HACHIMITSU => 2.0,
        // Les crepes au the vert se degustent.
        crate::apport::CREPES_THE => 3.2,
        _ => EAT_TIME,
    }
}

/// Ce qui reste dans la main apres le repas : le bol des soupes, le tokkuri du miel.
pub fn leftover(id: Id) -> Option<Id> {
    if served_in_bowl(id) {
        Some(BOWL)
    } else if id == HACHIMITSU {
        Some(TOKKURI)
    } else if id == MILK_BUCKET {
        Some(BUCKET)
    } else {
        None
    }
}
/// Le coup plongeant de la massue tetsubo, comme celui de la masse de Minecraft, en tombant de plus d'un
/// bloc et demi : 4 points par bloc sur les 3 premiers, 2 sur les 5 suivants, 1 au-dela.
pub fn smash_bonus(fall: f64) -> f64 {
    if fall <= 1.5 {
        0.0
    } else if fall <= 3.0 {
        4.0 * fall
    } else if fall <= 8.0 {
        12.0 + 2.0 * (fall - 3.0)
    } else {
        22.0 + fall - 8.0
    }
}
/// Les soupes et le the se servent dans un bol, qu'on recupere.
pub fn served_in_bowl(id: Id) -> bool {
    crate::suisse::cuisine::au_bol(id) || matches!(id, crate::apport::SOUPE_TROIS_SOEURS | MISO_SOUP | NABE | GREEN_TEA | KINOKO_JIRU | KABU_JIRU | AYASHI_JIRU)
}
/// Chance qu'un dechet vegetal fasse monter le compost d'un cran (0 = ne se composte pas).
pub fn compost_chance(id: Id) -> f64 {
    if let Some(c) = crate::usa::cultures::compost(id) {
        return c;
    }
    match id {
        SEEDS | KABOCHA_SEEDS | KABU_SEEDS | SUIKA_SEEDS | KOKEMOMO_MI | KAGARI_TANE | UTSUBO_SAYA | NORI | DRIED_TEA | HOZUKI_MI => 0.3,
        TEA_LEAF | KABOCHA_SLICE | SUIKA_SLICE => 0.5,
        WHEAT_ITEM | CARROT_ITEM | SOY_BEANS | KABU_ITEM | APPLE | KAKAO_MAME => 0.65,
        BREAD | EDAMAME | COOKED_RICE | TOFU | ROAST_KABOCHA | KUKKI => 0.85,
        BENTO | KABOCHA_PAI => 1.0,
        _ if crate::blocks::is_block_item(id) => match id as B {
            TALLGRASS | MOSS_CARPET | CACTUS_FLOWER | KOMBU | AMAMO | SASA | HOTARUBUKURO | KARESHIBA | KARE_SUSUKI | HIGENE | FUKI => 0.3,
            KAYA | crate::woods::SATSUKI_HANA_LEAVES => 0.5,
            SATSUKI | AKITABUKI => 0.65,
            SATSUKI_HANA => 0.85,
            WARABI | ZENMAI => 0.65,
            // Les feuillages et les pousses de toutes les essences.
            b if crate::woods::is_leaves(b) || crate::woods::is_sapling(b) => 0.3,
            CACTUS | BAMBOO | SATOKIBI | NORI_BLOCK | TSUTA | HOTARU => 0.5,
            FLOWER | KABOCHA | SUIKA | TEA | LOTUS | SHIITAKE | BENITENGU | SARU | KINOKO_E | MOSS | HAIGOKE => 0.65,
            HAIGOKE_SHIKI | HAIGOKE_TARE | HIRUGI_NE => 0.3,
            ONI_SHIITAKE | ONI_BENITENGU => 0.85,
            // Le kagaribibana et l'utsubokazura, venus de graines anciennes : 85 %.
            crate::flowers::KAGARIBIBANA | crate::flowers::UTSUBOKAZURA => 0.85,
            b if crate::flowers::index(b).is_some() || crate::flowers::tall(b) || b == crate::flowers::KUSUDAMA => 0.65,
            b if crate::blocks::segmented(b) => 0.3,
            WARA | GOZA => 0.85,
            _ => 0.0,
        },
        _ => 0.0,
    }
}
/// La matiere qui repare l'objet a l'enclume (Item.isValidRepairItem) : planches, pierre, fer, diamant,
/// tamahagane, akagane, or pour les outils ; cuir, bambou, fer, or, diamant, tamahagane, akagane pour les
/// armures ; fer pour les armes forgees, planches pour le bouclier, voile de makura-gaeshi pour la robe hagoromo. Les planches
/// sont celles de toutes les essences (la famille `craft::ANY_PLANKS` : on compare avec `craft::fits`).
pub fn repair_item(id: Id) -> Option<Id> {
    if let Some((_, tier)) = armor(id) {
        return [LEATHER, BAMBOO as Id, IRON_INGOT, GOLD_INGOT, DIAMOND, TAMAHAGANE, COPPER_INGOT, UMIGAME_UROKO, IRON_INGOT].get(tier as usize).copied();
    }
    if let Some((_, tier)) = tool(id).or_else(|| hoko(id).map(|t| (0, t))) {
        return [crate::craft::ANY_PLANKS, COBBLE as Id, IRON_INGOT, DIAMOND, TAMAHAGANE, COPPER_INGOT, GOLD_INGOT].get(tier as usize).copied();
    }
    match id {
        TANTO | NAGINATA | TETSUBO => Some(IRON_INGOT),
        SHIELD => Some(crate::craft::ANY_PLANKS),
        // La robe hagoromo se repare au voile du makura-gaeshi (l'elytre, a la membrane de fantome).
        HAGOROMO => Some(YUREI_VEIL),
        OKAMI_YOROI => Some(SENZANKO_UROKO),
        _ if crate::apport::habit(id).is_some() => crate::apport::raccommode(id),
        crate::apport::LASSO => Some(STRING),
        crate::apport::TOMAHAWK | crate::apport::COUTEAU | crate::apport::HARPON => Some(IRON_INGOT),
        crate::apport::BATTE | crate::apport::BATTE_LAQUEE => Some(crate::craft::ANY_PLANKS),
        _ => None,
    }
}

/// Tuile de l'atlas qui represente l'objet dans l'inventaire.
pub fn icon(id: Id) -> Tile {
    if let Some(t) = crate::mods::with_item(id, |d| d.tile) {
        return t;
    }
    if let Some(t) = crate::meirei::icon(id).or_else(|| crate::kaseki::icon(id)).or_else(|| crate::portail::icon(id)) {
        return t;
    }
    if let Some(t) = crate::copper::icon(id as B) {
        return t;
    }
    if let Some(t) = crate::apport::icone(id) {
        return t;
    }
    if let Some((e, chest)) = fune_of(id).filter(|f| f.0 != crate::woods::HINOKI) {
        return t::ITEM_FUNE_WOODS + chest as Tile * 16 + e as Tile;
    }
    // La porte fusuma de chaque essence se tient en main sous sa petite image.
    if let Some((crate::woods::DOOR, e)) = crate::woods::of(id as B) {
        return crate::woods::tile_of(e, crate::woods::T_DOOR_ICON);
    }
    match id as B {
        IRON_DOOR => return t::DOOR_ICONS + 1,
        WIRE => return crate::apport::T_SCIENCE + crate::apport::S_FIL,
        // La concretion se montre dressee.
        STALACTITE => return t::STALAGMITE,
        crate::kanketsu::TOGE => return t::TOGE_ICON,
        crate::haniwa::HANIWA => return t::HANIWA_ICON,
        crate::kagami::KAGAMI => return t::KAGAMI_ICON,
        crate::kekkai::KEKKAI => return t::KEKKAI_ICON,
        crate::kekkai::AKARI => return t::AKARI_ICON,
        crate::hinagata::HINAGATA => return t::HINAGATA + crate::hinagata::DATA as Tile,
        crate::hinagata::KUHAKU => return t::KUHAKU_ICON,
        crate::kumiki::KUMIKI => return t::KUMIKI,
        crate::kensa::KENSA => return t::KENSA,
        crate::kensa::SHIKEN => return t::SHIKEN,
        // Le cristal de roche et les pousses de suishō, dresses.
        CRYSTAL | crate::suisho::BUD_S | crate::suisho::BUD_M | crate::suisho::BUD_L => return t::BUD_ICONS + crate::suisho::stage(id as B).unwrap_or(0) as Tile,
        // Le futon se montre plie, la natte goza roulee, la bougie seule sur sa coupelle.
        GOZA => return t::GOZA_ICON,
        ROSOKU => return t::ROSOKU_ICON,
        b if crate::dyes::futon_color(b).is_some() => return t::FUTON_ICONS + crate::dyes::futon_color(b).unwrap_or(0) as Tile,
        b if crate::dyes::candle_color(b).is_some() => return t::CANDLE_ICONS + crate::dyes::candle_color(b).unwrap_or(0) as Tile,
        // La banniere nobori : sa hampe et son etoffe, de sa couleur (ses motifs se peignent par-dessus).
        b if crate::blocks::is_banner(b) => return t::BANNER_ICONS + crate::dyes::banner_any(b).unwrap_or(0) as Tile,
        // Le kanban sur son pied, l'ema a ses chaines, dans le bois de leur essence.
        b if crate::woods::is_sign(b) => {
            let e = crate::woods::of(b).map_or(0, |f| f.1) as Tile;
            if e >= crate::woods::PREMIERE {
                return crate::woods::tile_of(e, crate::woods::T_SIGN_ICON + crate::woods::is_ema(b) as Tile);
            }
            return t::SIGN_ICONS + crate::woods::is_ema(b) as Tile * 16 + e;
        }
        _ => {}
    }
    if crate::blocks::is_block_item(id) {
        // Les plaques minces se reconnaissent a leur dessus.
        let face = if shape(id as B) == Shape::Thin { 2 } else { 4 };
        // Lanterne allumee, theier bien fourni.
        let meta = match id as B {
            SIGTORCH => 1,
            TEA => 2,
            // La grande fleur par sa fleur, les petales par quatre.
            b if crate::kusa::double(b) => crate::flowers::UPPER,
            b if crate::blocks::segmented(b) => 3,
            _ => 0,
        };
        tile(id as B, meta, face)
    } else if (COOKED_RICE..MORE_END).contains(&id) {
        t::ITEM_MORE + (id - COOKED_RICE)
    } else if let Some((kind, tier)) = tool(id) {
        // Les outils de tamahagane et les armes suivent les vingt outils d'origine ; ceux d'akagane et d'or sont
        // sur la troisieme page, avec les autres objets ajoutes.
        if tier >= 5 {
            t::ITEM_EXTRA + (id - EXTRA_BASE)
        } else if tier == 4 {
            t::ITEM_TOOLS + 20 + kind as Tile
        } else {
            t::ITEM_TOOLS + (id - TOOL_BASE)
        }
    } else if (TAMA_SHARD..REALM_END).contains(&id) {
        t::ITEM_REALM + (id - TAMA_SHARD)
    } else if (WASHI..LORE_END).contains(&id) {
        t::ITEM_LORE[(id - WASHI) as usize]
    } else if (TOKKURI..ALCHEMY_END).contains(&id) {
        t::ITEM_ALCHEMY + (id - TOKKURI)
    } else if (ARMOR_BASE..ARMOR_END).contains(&id) {
        let k = id - ARMOR_BASE;
        t::ITEM_ARMOR[(k / 8) as usize] + k % 8
    } else if (EXTRA_BASE..EXTRA_END).contains(&id) {
        t::ITEM_EXTRA + (id - EXTRA_BASE)
    } else if (LATE_BASE..LATE_END).contains(&id) {
        // Seize places sur la quatrieme page, la suite au rangement de la cinquieme.
        let k = id - LATE_BASE;
        if k < 16 {
            t::ITEM_LATE + k
        } else if id == crate::kori::KONAYUKI_BUCKET {
            t::KONAYUKI_BUCKET_ICON
        } else if id == crate::jingu::RYUJIN_ME {
            t::RYUJIN_ME_ICON
        } else if id == crate::yomi::SEKIEI {
            crate::yomi::SEKIEI_ICON
        } else if id == HOTARU_YA {
            t::HOTARU_YA_ICON
        } else if let Some(c) = crate::zabuton::color(id) {
            // G7 : les seize zabuton, sur la rangee 11 de la troisieme page.
            t::ZABUTON_ICONS + c as Tile
        } else if (RAW_MUTTON..=CHARCOAL).contains(&id) {
            // G8 : le mouton cru, le mouton grille, le charbon de bois.
            t::G8_TILES + 3 + (id - RAW_MUTTON)
        } else if (AO_TAMAGO..=CHA_TAMAGO).contains(&id) {
            // G9 : l'oeuf bleu et l'oeuf brun.
            t::G9_ICONS + (id - AO_TAMAGO)
        } else if crate::momen::is_harness(id) {
            // G10 : les furoshiki, une icone que le client teint de leur couleur.
            t::FUROSHIKI_ICON
        } else if id == crate::momen::EMA {
            t::EMA_ICON
        } else if id >= AYASHI_JIRU {
            // G7 : la soupe suspecte, la nafuda et les bourses, sur la rangee 10 de la troisieme page.
            t::G7_ICONS + (id - AYASHI_JIRU)
        } else if id == crate::shiren::KAGI || id == crate::shiren::KAGI_MAGA {
            t::KAGI_ICON + (id - crate::shiren::KAGI)
        } else if id == crate::yoroikake::YOROI_KAKE {
            // Le yoroi-kake, apres l'icone du kagami-mochi.
            t::YOROI_KAKE_ICON
        } else if crate::ema::kind_of(id).is_some() {
            // Les ema d'invocation : une plaque, peinte aux couleurs de sa creature par le client.
            t::EMA_ICON
        } else if let Some(k) = crate::makie::pattern_of(id) {
            // Les gabarits maki-e, dans une rangee libre de la troisieme page.
            t::MAKIE_ICON + k as Tile
        } else if k >= 100 {
            t::ITEM_LATE7 + (k - 100)
        } else if k >= 77 {
            t::ITEM_LATE6 + (k - 77)
        } else if k >= 72 {
            t::ITEM_LATE5 + (k - 72)
        } else if k >= 56 {
            t::ITEM_LATE4 + (k - 56)
        } else if k >= 40 {
            t::ITEM_LATE3 + (k - 40)
        } else {
            t::ITEM_LATE2 + (k - 16)
        }
    } else if (YUMI..=SHIELD).contains(&id) {
        t::ITEM_TOOLS + 25 + (id - YUMI)
    } else {
        t::ITEM_MISC + (id - 256)
    }
}

/// Ce que le feu et la lave ne brulent pas (Item.Properties.fireResistant) : le tamahagane sous toutes ses formes,
/// ses eclats et le satetsu dont on les tire.
pub fn fireproof(id: Id) -> bool {
    matches!(id, TAMAHAGANE | TAMA_SHARD | BAJO_TAMAHAGANE | HOKO_TAMAHAGANE | OMUGAI_YOROI_TAMAHAGANE)
        || id == SATETSU as Id
        || id == crate::toro::TAMAHAGANE_BLOCK as Id
        || tool(id).is_some_and(|(_, t)| t == 4)
        || armor(id).is_some_and(|(_, t)| t == 5)
}

/// Bloc pose quand on utilise l'objet, s'il y en a un.
pub fn place_block(id: Id) -> Option<B> {
    // Un bloc decrit par ses donnees (pays, mod) n'existe que si la partie l'a.
    if crate::mods::is_mod_block(id) {
        return crate::mods::with(id, |_| id);
    }
    if let Some(b) = crate::usa::cultures::plant(id) {
        return Some(b);
    }
    if crate::apport::culture_de(id) {
        return None;
    }
    match id {
        SEEDS => Some(WHEAT),
        CARROT_ITEM => Some(CARROT),
        STRING => Some(TRIPWIRE),
        SOY_BEANS => Some(SOY),
        KABOCHA_SEEDS => Some(STEM),
        KABU_SEEDS => Some(KABU),
        SUIKA_SEEDS => Some(SUIKA_STEM),
        KOKEMOMO_MI => Some(KOKEMOMO),
        KAGARI_TANE => Some(KAGARI_NAE),
        UTSUBO_SAYA => Some(UTSUBO_NAE),
        // La banniere accrochee a un mur n'est pas un objet : c'est la banniere debout qui s'y pose.
        _ if crate::dyes::wall_banner_color(id as B).is_some() => None,
        // De meme le kanban plaque a un mur et l'ema a sa potence : on pose le kanban, l'ema.
        _ if crate::woods::sign_item(id as B).is_some_and(|item| item != id as B) => None,
        // La pousse de bambou non plus : on plante le bambou.
        _ if id == TAKENOKO as Id => None,
        // Le voile d'un portail ne se tient pas : un sceau le leve.
        _ if crate::portail::mene(id as B).is_some() => None,
        // De meme la liane hozuki : on pose son fruit.
        HOZUKI_MI => Some(HOZUKI),
        // La feve pose la cabosse ; la cabosse n'est pas un objet.
        KAKAO_MAME => Some(KAKAO),
        _ if id == KAKAO as Id => None,
        // Le kagami-mochi a la bougie se fait en piquant la bougie sur le kagami-mochi pose.
        _ if id == crate::kagami::KAGAMI_ROSOKU as Id => None,
        // Le haut d'un tapis de haigoke vient de lui-meme ; on pose le tapis.
        _ if id == HAIGOKE_SHIKI_UE as Id => None,
        // La pousse pendue ne nait que de la poudre d'os sur un feuillage de hirugi.
        _ if id == HIRUGI_TSURI as Id => None,
        // Le corps d'une liane de Yomi vient de lui-meme ; on pose son bout.
        _ if id == crate::yomi::SHIDARE_PLANT as Id || id == crate::yomi::NEJIRE_PLANT as Id => None,
        _ if crate::blocks::is_hozuki(id as B) => None,
        _ if crate::blocks::is_block_item(id) && !matches!(id as B, WATER | LAVA | crate::apport::NAPPE_PETROLE | WHEAT | CARROT | PISTON_HEAD | TRIPWIRE | SOY | KABU | KOKEMOMO | KAGARI_NAE | UTSUBO_NAE | STEM | SUIKA_STEM | FIRE) => Some(id as B),
        _ => None,
    }
}

/// Pipette (clic molette) : l'objet qui pose ce bloc. Le bloc lui-meme s'il est un objet ; sinon la graine de
/// la plante, le kanban d'un kanban au mur, la banniere debout d'une banniere pendue... Rien pour l'air, l'eau.
pub fn pick(b: B) -> Option<Id> {
    if place_block(b as Id) == Some(b) {
        return Some(b as Id);
    }
    if let Some(item) = crate::woods::sign_item(b) {
        return Some(item as Id);
    }
    if let Some(color) = crate::dyes::wall_banner_color(b) {
        return Some(crate::dyes::banner(color) as Id);
    }
    if b == TAKENOKO {
        return Some(BAMBOO as Id);
    }
    static PLANTED: std::sync::OnceLock<std::collections::HashMap<B, Id>> = std::sync::OnceLock::new();
    let map = PLANTED.get_or_init(|| {
        let mut m = std::collections::HashMap::new();
        for id in (1..crate::blocks::HIGH_END).chain(crate::apport::objets()) {
            if let Some(placed) = place_block(id).filter(|p| *p as Id != id) {
                m.entry(placed).or_insert(id);
            }
        }
        m
    });
    map.get(&b).copied()
}

/// Pipette : la case de la barre rapide qui recoit l'objet pris (Inventory.getSuitableHotbarSlot). D'abord une
/// case vide, en partant de celle qu'on tient ; sinon une case sans enchantement ; sinon celle qu'on tient.
pub fn pick_slot(inv: &[Slot], sel: usize) -> usize {
    let order = || (0..9).map(|i| (sel + i) % 9);
    order()
        .find(|k| inv.get(*k).is_some_and(|s| s.is_none()))
        .or_else(|| order().find(|k| inv.get(*k).copied().flatten().is_some_and(|s| s.ench.0 == 0 && s.ench.1 == 0)))
        .unwrap_or(sel)
}

/// Ou trouver l'objet `id` : la premiere case qui le tient (barre rapide d'abord, puis le sac).
pub fn find_slot(inv: &[Slot], id: Id) -> Option<usize> {
    inv.iter().take(36).position(|s| s.is_some_and(|s| s.id == id))
}

/// Blocs qui disparaissent quand leur support est retire.
pub fn needs_support(b: B) -> bool {
    // Des panneaux, l'ema a sa potence reste en place quand son mur s'en va (WallHangingSignBlock).
    matches!(shape(b), Shape::Cross | Shape::Flat | Shape::Thin | Shape::Ladder | Shape::Mat | Shape::Candle | Shape::Banner | Shape::Bamboo)
        || matches!(b, CACTUS | SATSUKI | SATSUKI_HANA | AKITABUKI | AKITABUKI_E | KAKAO | SARU | HAIGOKE_SHIKI | HAIGOKE_SHIKI_UE | crate::umihotaru::UMIHOTARU)
        || crate::suisho::is_crystal(b)
        || crate::tokonoma::is(b)
        || b == crate::kakejiku::KAKEJIKU
        || crate::kagami::is(b)
        || crate::blocks::is_lantern(b)
        || (crate::woods::is_sign(b) && crate::woods::form(b) != Some(crate::woods::WALL_EMA))
}

/// Un appui en son milieu, de quoi pendre un tsuri-doro ou un ema, ou porter une bougie : un bloc plein, une
/// cloison, des barreaux, une palissade, une chaine ou un hiraishin (BlockState.isFaceSturdy, SupportType.CENTER).
fn center_support(b: B) -> bool {
    opaque(b) || crate::dyes::is_glass(b) || matches!(shape(b), Shape::Pane | Shape::Fence | Shape::Wall) || crate::blocks::is_chain(b) || crate::copper::is_rod(b)
}
/// Direction du bloc qui porte `b` : le sol, sauf pour ce qui s'accroche aux murs.
pub fn support_dir(b: B, m: u8) -> [i32; 3] {
    match b {
        LEVER | SIGTORCH | HOOK | ROPE_LADDER | TORCH | COPPER_TORCH | crate::tamashii::TORCH => crate::signal::attach_of(m),
        _ if is_button(b) => crate::signal::attach_of(m),
        // La stalactite tient au plafond.
        STALACTITE | crate::kanketsu::TOGE if m & 1 == 1 => [0, 1, 0],
        // Les pousses de suishō et le cristal, a la face qu'ils touchent.
        _ if crate::suisho::is_crystal(b) => crate::suisho::support(m),
        // La tokonoma, a la face qu'elle a dans le dos.
        _ if crate::tokonoma::is(b) => crate::tokonoma::support(m),
        crate::kakejiku::KAKEJIKU => crate::signal::neg(crate::kakejiku::face(m)),
        crate::flowers::KUSUDAMA | HOZUKI | HOZUKI_PLANT | HIGENE | HAIGOKE_TARE | HIRUGI_TSURI | crate::yomi::SHIDARE | crate::yomi::SHIDARE_PLANT => [0, 1, 0],
        // La cabosse tient au tronc qu'elle touche.
        KAKAO => crate::signal::DIRS4[crate::kakao::dir(m) as usize],
        // Le saru-no-koshikake tient au flanc qu'il touche.
        SARU => crate::signal::DIRS4[crate::saru::dir(m) as usize],
        // Le tsuri-doro pendu tient au bloc du dessus.
        _ if crate::blocks::is_lantern(b) && m & 1 == 1 => [0, 1, 0],
        // La banniere accrochee tient au mur qu'elle a dans le dos.
        _ if crate::dyes::wall_banner_color(b).is_some() => crate::signal::neg(crate::signal::DIRS4[(m & 3) as usize]),
        // Le kanban plaque tient au mur qu'il a dans le dos, l'ema pendu au bloc du dessus.
        _ if crate::woods::form(b) == Some(crate::woods::WALL_SIGN) => crate::signal::neg(crate::signal::DIRS4[(m & 3) as usize]),
        _ if crate::woods::form(b) == Some(crate::woods::EMA) => [0, 1, 0],
        // L'eventail de corail au mur tient au mur qu'il a dans le dos.
        crate::apport::MOUSSE_ESPAGNOLE => [0, 1, 0],
        _ if crate::apport::genre(b) == Some(crate::apport::Genre::Fruit) => [0, 1, 0],
        _ if crate::sango::is(b) && (1..=4).contains(&m) && b >= crate::sango::START + 20 => crate::signal::neg(crate::signal::DIRS4[(m - 1) as usize]),
        _ => [0, -1, 0],
    }
}

/// Le bloc `b` peut-il tenir sur `below` ?
pub fn support_ok(b: B, below: B) -> bool {
    // Sous ses cendres, la terre brulee est une terre comme une autre.
    let below = if below == crate::apport::HERBE_BRULEE { DIRT } else { below };
    if let Some(g) = crate::apport::genre(b) {
        return crate::usa::contrees::tient(b, g, below);
    }
    match b {
        WHEAT | CARROT | SOY | KABU | STEM | SUIKA_STEM | KAGARI_NAE => below == FARMLAND,
        // Le haut de la pousse d'utsubokazura tient sur son bas.
        UTSUBO_NAE => below == FARMLAND || below == UTSUBO_NAE,
        // Le buisson de kokemomo : sur la terre et ce qui en tient lieu, ou la terre labouree (BushBlock.mayPlaceOn).
        KOKEMOMO => crate::blocks::is_dirt(below) || below == FARMLAND,
        FLOWER | TALLGRASS | TEA => matches!(below, GRASS | DIRT | MOSS | NE_TSUCHI | DORO | DORO_NE | ARETSUCHI | FUYODO | KINSHI | CRIMSON_MOSS),
        // Les pousses : sur la terre, l'herbe, la mousse ou un champ laboure (BushBlock.mayPlaceOn) ; celle du hirugi
        // aussi sur l'argile (MangrovePropaguleBlock.mayPlaceOn).
        _ if crate::woods::is_sapling(b) => matches!(below, GRASS | DIRT | MOSS | NE_TSUCHI | DORO | DORO_NE | ARETSUCHI | FUYODO | KINSHI | FARMLAND) || (below == NENDO && crate::woods::sapling_of(b) == Some(crate::woods::HIRUGI)),
        // Le lycoris noir tient aussi sur les sols de Yomi (WitherRoseBlock.mayPlaceOn).
        crate::flowers::KURO_HIGANBANA => matches!(below, GRASS | DIRT | MOSS | NE_TSUCHI | DORO | DORO_NE | ARETSUCHI | FUYODO | KINSHI | CRIMSON_MOSS | SOUL_SAND | ABYSS_ROCK),
        // Les fleurs tiennent aussi sur la terre labouree (BushBlock.mayPlaceOn), ou s'ouvre le kagaribibana.
        _ if crate::flowers::index(b).is_some() || crate::flowers::petals(b) => matches!(below, GRASS | DIRT | MOSS | NE_TSUCHI | DORO | DORO_NE | ARETSUCHI | FUYODO | KINSHI | CRIMSON_MOSS | FARMLAND),
        // Le kusudama pend sous un appui en son milieu (SporeBlossomBlock.canSurvive).
        crate::flowers::KUSUDAMA => center_support(below),
        HOZUKI | HOZUKI_PLANT => crate::blocks::is_hozuki(below) || crate::tsuta::full_face(below, 0, [0, -1, 0]),
        // Les racines higene pendent sous une face pleine (HangingRootsBlock.canSurvive).
        HIGENE => crate::tsuta::full_face(below, 0, [0, -1, 0]),
        // Le satsuki : sur la terre et ce qui en tient lieu, un champ laboure ou l'argile (AzaleaBlock.mayPlaceOn).
        SATSUKI | SATSUKI_HANA => matches!(below, GRASS | DIRT | MOSS | NE_TSUCHI | DORO | DORO_NE | ARETSUCHI | FUYODO | KINSHI | SNOW | FARMLAND | NENDO),
        // Le fuki sur l'argile ou la mousse (sa moitie haute sur la basse) ; l'akita-buki sur son sol ou sur sa tige
        // (le serveur verifie aussi que la tige porte quelque chose).
        FUKI => crate::fuki::small_placeable(below) || below == FUKI,
        AKITABUKI => crate::fuki::head_holds(below),
        AKITABUKI_E => below == AKITABUKI_E || crate::fuki::placeable(below),
        // La litiere sur un dessus plein (LeafLitterBlock.canSurvive).
        OCHIBA => crate::blocks::sturdy_up(below, 0),
        // Le tapis de haigoke sur tout sauf l'air, celui du haut sur celui du bas ; la pendante sous une face pleine ou
        // sous sa pareille (MossyCarpetBlock et HangingMossBlock.canSurvive).
        HAIGOKE_SHIKI => below != AIR,
        HAIGOKE_SHIKI_UE => below == HAIGOKE_SHIKI,
        HAIGOKE_TARE => crate::haigoke::hangs_under(below),
        // La pousse pendue sous un feuillage de hirugi (MangrovePropaguleBlock.canSurvive, hanging).
        HIRUGI_TSURI => below == crate::woods::leaves(crate::woods::HIRUGI),
        // La cabosse contre un tronc de kusu (CocoaBlock.canSurvive).
        KAKAO => crate::kakao::holds(below),
        SARU => opaque(below),
        // La moitie haute d'une grande fleur tient sur la basse (verifie par le serveur).
        _ if crate::flowers::tall(b) => matches!(below, GRASS | DIRT | MOSS | NE_TSUCHI | DORO | DORO_NE | ARETSUCHI | FUYODO | KINSHI | CRIMSON_MOSS | FARMLAND) || below == b,
        _ if crate::kusa::any(b) => crate::kusa::holds(b, below),
        ONIBI | REISHI => below == SOUL_SAND,
        // Les champignons, racines et pousses de Yomi (FungusBlock, RootsBlock, NetherSproutsBlock.mayPlaceOn) ; les
        // lianes sous (ou sur) une face pleine ou leur pareille.
        _ if crate::yomi::is_floor_plant(b) => crate::yomi::plant_soil(below),
        _ if crate::yomi::is_vine(b) => crate::yomi::vine_holds(b, below, 0),
        STALACTITE => opaque(below) || below == STALACTITE,
        crate::kanketsu::TOGE => opaque(below) || below == b,
        LOTUS => below == WATER,
        // Le frai de gama, sur une source d'eau (FrogspawnBlock.mayPlaceOn ; la source, verifiee par le serveur).
        GAMA_TAMAGO => below == WATER,
        // Le bambou se plante en terre (ou il devient pousse) et s'allonge sur lui-meme ou sur sa pousse.
        BAMBOO => crate::blocks::bamboo_ground(below) || matches!(below, BAMBOO | TAKENOKO),
        TAKENOKO => crate::blocks::bamboo_ground(below),
        CACTUS => matches!(below, SAND | AKASUNA | CACTUS),
        // L'eau voisine du pied, la lumiere des champignons : le serveur les verifie (voir `croissance`).
        SATOKIBI => matches!(below, SATOKIBI | GRASS | DIRT | SNOW | MOSS | SAND | AKASUNA),
        SHIITAKE | BENITENGU => opaque(below),
        // Sur un saboten, un champ laboure ou un appui en son milieu (CactusFlowerBlock.mayPlaceOn).
        CACTUS_FLOWER => matches!(below, CACTUS | FARMLAND) || center_support(below),
        // Une couche pleine sous la neige, verifiee par le serveur ; jamais sur la glace.
        // Le kombu se pose dans une source d'eau, sur un bloc plein ou un autre kombu (verifie par le serveur).
        KOMBU => opaque(below) || below == WATER,
        // L'amamo, sur le dessus plein d'un bloc (SeagrassBlock.mayPlaceOn ; verifie par le serveur).
        AMAMO => opaque(below),
        UMIGAME_TAMAGO => opaque(below),
        SNOW_LAYER => below != ICE && (opaque(below) || matches!(below, SOUL_SAND | SNOW_LAYER) || crate::blocks::foliage(below)),
        ROPE_LADDER => opaque(below),
        TATAMI => solid(below, 0),
        // Le mosen tient sur tout ce qui n'est pas de l'air (CarpetBlock.canSurvive).
        _ if crate::dyes::carpet_color(b).is_some() || b == MOSS_CARPET => below != AIR,
        // Les torches tiennent aussi sur un appui en son milieu : palissade, muret, cloison (TorchBlock.canSurvive,
        // canSupportCenter) ; contre un mur, la pose demande un bloc plein (voir le serveur).
        TORCH | COPPER_TORCH | crate::tamashii::TORCH | SIGTORCH => center_support(below),
        LEVER | WIRE | crate::apport::TRINGLERIE | REPEATER | COMPARATOR | HOOK | RAIL | POWERED_RAIL | DETECTOR_RAIL | ACTIVATOR_RAIL => opaque(below) || crate::dyes::is_glass(below),
        _ if is_button(b) || is_plate(b) => opaque(below) || crate::dyes::is_glass(below),
        // Le tsuri-doro veut un appui en son milieu : un bloc plein, une cloison, des barreaux, une palissade, une
        // chaine ou un hiraishin (LanternBlock.canSurvive) ; les bougies aussi (CandleBlock.canSurvive).
        _ if crate::blocks::is_lantern(b) || crate::blocks::is_candle(b) => center_support(below),
        // L'ema pend d'un appui en son milieu, ou d'un autre ema (CeilingHangingSignBlock.canSurvive).
        _ if crate::woods::form(b) == Some(crate::woods::EMA) => center_support(below) || crate::woods::is_ema(below),
        // Le kanban, debout ou plaque, veut un bloc massif (SignBlock.canSurvive, isSolid) ; l'ema a sa potence ne
        // demande rien une fois pose.
        _ if matches!(crate::woods::form(b), Some(crate::woods::SIGN | crate::woods::WALL_SIGN)) => crate::blocks::massive(below, 0),
        // La banniere nobori, debout ou accrochee, veut un bloc massif (BannerBlock.canSurvive, isSolid).
        _ if crate::blocks::is_banner(b) => crate::blocks::massive(below, 0),
        _ => true,
    }
}

/// Comme `support_ok`, en comptant l'etat du bloc qui porte : une chaine couchee ne porte pas de banniere.
pub fn support_ok_at(b: B, below: B, bm: u8) -> bool {
    // La liane hozuki pend sous une face pleine ou sous sa pareille (GrowingPlantBlock.canSurvive).
    if crate::blocks::is_hozuki(b) {
        return crate::blocks::is_hozuki(below) || crate::tsuta::full_face(below, bm, [0, -1, 0]);
    }
    // Le saru-no-koshikake tient a un flanc plein (le serveur regarde la face exacte a la pose).
    if b == SARU {
        return crate::blocks::massive(below, bm);
    }
    // Les pousses de suishō et le cristal de roche, contre une face pleine (AmethystClusterBlock.canSurvive).
    if crate::suisho::is_crystal(b) {
        return opaque(below);
    }
    // La tokonoma, contre un bloc plein (HangingEntity.survives).
    if crate::tokonoma::is(b) || b == crate::kakejiku::KAKEJIKU {
        return opaque(below);
    }
    // Les umi-hotaru, sur un dessus qui les porte (SeaPickleBlock.mayPlaceOn).
    if b == crate::umihotaru::UMIHOTARU {
        return crate::blocks::solid(below, bm);
    }
    // Le kagami-mochi, sur un bloc massif (CakeBlock.canSurvive, isSolid).
    if crate::kagami::is(b) {
        return crate::blocks::massive(below, bm);
    }
    // Le corail et l'eventail tiennent sur une face pleine (BaseCoralPlantTypeBlock.canSurvive).
    if crate::sango::is(b) {
        return crate::blocks::massive(below, bm);
    }
    if crate::blocks::is_banner(b) || matches!(crate::woods::form(b), Some(crate::woods::SIGN | crate::woods::WALL_SIGN)) {
        crate::blocks::massive(below, bm)
    } else {
        support_ok(b, below)
    }
}

pub fn replaceable(b: B) -> bool {
    matches!(b, AIR | WATER | LAVA | crate::apport::NAPPE_PETROLE | SNOW_LAYER | crate::apport::HERBE_BISON | crate::apport::BARBON | crate::apport::SPARTINE | crate::apport::ARMOISE | TALLGRASS | TSUTA | crate::apport::KUZU | HOTARU | WARABI | KAYA | ZENMAI | KAREKI | SASA | KARESHIBA | KARE_SUSUKI | HIGENE | OCHIBA | crate::tsuika::DODAN) || b == crate::goke::SUJI || b == crate::kekkai::AKARI || b == crate::hinagata::KUHAKU
}

/// Durete : < 0 incassable, 0 instantane.
pub fn hardness(b: B) -> f64 {
    if let Some(h) = crate::mods::with(b, |d| d.hardness as f64) {
        return h;
    }
    // La fiche du bloc (valeurs de Minecraft, voir `props`).
    crate::props::props(b).map_or(-1.0, |p| p.hardness as f64)
}

/// Durete du bloc dans cet etat : les minerais pris dans l'ardoise (meta 1) resistent comme ceux de
/// l'ardoise des abimes de Minecraft, 4,5.
pub fn hardness_at(b: B, m: u8) -> f64 {
    if deep_ore(b, m) {
        4.5
    } else if b == ZENITH_PORTAL && m & crate::ryujin::OPENED != 0 {
        // G48 : la porte de lune ouverte par les yeux ou par la mort du Ryūjin est incassable, comme le portail de
        // l'End ; seule celle que la generation 1 fabrique a l'etabli garde sa durete.
        -1.0
    } else {
        hardness(b)
    }
}

/// Un minerai pris dans l'ardoise.
fn deep_ore(b: B, m: u8) -> bool {
    matches!(b, COAL_ORE | IRON_ORE | GOLD_ORE | DIAMOND_ORE | VOLT_ORE | COPPER_ORE | GUNJO_ORE | crate::maizokin::MAIZOKIN) && m & 1 == 1
}

/// Genre d'outil qui accelere le minage du bloc.
pub fn best_tool(b: B) -> Option<u8> {
    use crate::props as pr;
    if crate::mods::is_mod_block(b) {
        return match crate::mods::with(b, |d| d.tool)? {
            crate::mods::tool::PICK => Some(PICK),
            crate::mods::tool::AXE => Some(AXE),
            crate::mods::tool::SHOVEL => Some(SHOVEL),
            _ => None,
        };
    }
    match pr::props(b)?.tool {
        pr::T_PIOCHE => Some(PICK),
        pr::T_HACHE => Some(AXE),
        pr::T_PELLE => Some(SHOVEL),
        pr::T_HOUE => Some(HOE),
        pr::T_EPEE => Some(SWORD),
        _ => None,
    }
}

/// Niveau de pioche minimal pour que le bloc donne quelque chose (0 : bois), pour les blocs qui
/// l'exigent.
pub fn min_pick(b: B) -> Option<u8> {
    let p = crate::props::props(b)?;
    (p.needs_tool && p.tool == crate::props::T_PIOCHE).then(|| p.tier.saturating_sub(1))
}

/// Le bloc laissera-t-il quelque chose s'il est casse avec `held` ? Comme dans Minecraft, certains blocs
/// exigent le bon outil, et d'un niveau suffisant : la pierre une pioche, la neige tassee une pelle, la
/// toile un sabre ou une cisaille...
pub fn can_harvest(b: B, held: Option<Id>) -> bool {
    can_harvest_at(b, 0, held)
}

/// `can_harvest` pour le bloc dans l'etat `m` : l'or de l'Abime (meta 2), comme le minerai d'or du Nether,
/// se contente d'une pioche de bois.
pub fn can_harvest_at(b: B, m: u8, held: Option<Id>) -> bool {
    use crate::props as pr;
    let Some(p) = pr::props(b).filter(|p| p.needs_tool) else { return true };
    if b == COBWEB && held == Some(SHEARS) {
        return true;
    }
    let need = if b == GOLD_ORE && m & 2 != 0 { 0 } else { p.tier.saturating_sub(1) };
    match (held.and_then(tool), best_tool(b)) {
        (Some((kind, tier)), Some(best)) => kind == best && harvest_level(tier) >= need,
        _ => false,
    }
}

/// Ce qu'une main nue peut defaire : la terre, le sable, le gravier, les feuilles, ce qu'on a pose sans l'attacher ; ni un tronc, ni la
/// roche, ni le metal.
pub fn a_mains_nues(b: B, m: u8) -> bool {
    !crate::woods::is_log(b) && can_harvest_at(b, m, None)
}
/// Cet outil vient-il a bout de ce bloc ? (La regle `vrais_gestes`.) Un tronc veut une hache ; la roche, une pioche assez dure.
pub fn vient_a_bout(b: B, m: u8, held: Option<Id>) -> bool {
    a_mains_nues(b, m) || if crate::woods::is_log(b) { held.and_then(tool).is_some_and(|t| t.0 == AXE) } else { can_harvest_at(b, m, held) }
}

/// Ce que trouve qui fouille le sol a mains nues : des pierres grosses comme le poing, de quoi tailler son premier outil. Il y en a
/// toujours dans le gravier, parfois dans la terre ; qui creuse a la pelle les laisse dans son tas.
pub fn cailloux(b: B, rng: &mut crate::util::Rng) -> Option<Stack> {
    let part = match b {
        GRAVEL => 1.0,
        DIRT | GRASS => 0.3,
        _ => return None,
    };
    rng.chance(part).then(|| crate::sortes::en_chute(COBBLE as Id, 0.8 + 1.2 * rng.f() as f64)).flatten()
}

pub fn break_time(b: B, held: Option<Id>) -> Option<f64> {
    break_time_with(b, held, 0)
}

/// Ce qui ralentit ou accelere le minage autour de l'outil, comme dans Minecraft : les effets (hate,
/// fatigue, voir `effects::Effects::dig_factor`), et 5 fois plus lent en l'air ou la tete sous l'eau.
pub fn dig_factor(effects: f64, on_ground: bool, eye_in_water: bool) -> f64 {
    effects * if on_ground { 1.0 } else { 0.2 } * if eye_in_water { 0.2 } else { 1.0 }
}

/// G22 : `dig_factor` avec les attributs du joueur : `submerged` (minage sous l'eau, 0,2 ; cinq fois plus avec
/// l'Affinite aquatique) la tete sous l'eau, et `speed` (vitesse de minage) sur le tout.
pub fn dig_factor_attr(effects: f64, on_ground: bool, eye_in_water: bool, aqua: bool, submerged: f64, speed: f64) -> f64 {
    effects * if on_ground { 1.0 } else { 0.2 } * if eye_in_water { submerged * if aqua { 5.0 } else { 1.0 } } else { 1.0 } * speed
}

/// Les feuillages, que la cisaille coupe net et que le sabre tranche un peu plus vite.
fn foliage(b: B) -> bool {
    crate::blocks::foliage(b)
}

/// Temps de minage avec un outil enchante d'Efficacite au niveau `efficiency`. Comme dans Minecraft : la
/// duree vaut 1,5 x la durete divisee par la vitesse de l'outil (5 x sans l'outil exige), et
/// l'Efficacite ajoute (niveau^2 + 1) a la vitesse du bon outil.
pub fn break_time_with(b: B, held: Option<Id>, efficiency: u8) -> Option<f64> {
    break_time_at(b, 0, held, efficiency)
}

/// `break_time_with` pour le bloc dans l'etat `m` (minerais de l'ardoise, or de l'Abime).
pub fn break_time_at(b: B, m: u8, held: Option<Id>, efficiency: u8) -> Option<f64> {
    break_time_attr(b, m, held, efficiency, 0.0)
}

/// G22 : `break_time_at` avec l'attribut d'efficacite de minage du joueur (`bonus`), ajoute comme l'Efficacite a
/// toute vitesse d'outil superieure a 1 (Player.getDestroySpeed, MINING_EFFICIENCY).
pub fn break_time_attr(b: B, m: u8, held: Option<Id>, efficiency: u8, bonus: f64) -> Option<f64> {
    let h = hardness_at(b, m);
    if h < 0.0 {
        return None;
    }
    let kind = held.and_then(tool).map(|t| t.0);
    // Le sabre fend le bambou d'un coup.
    if kind == Some(SWORD) && matches!(b, BAMBOO | TAKENOKO) {
        return Some(0.0);
    }
    let speed = match (held.and_then(tool), best_tool(b)) {
        // Regles propres a la cisaille et au sabre, avant la regle generale.
        _ if held == Some(SHEARS) && (foliage(b) || b == COBWEB) => 15.0,
        _ if held == Some(SHEARS) && crate::dyes::wool_color(b).is_some() => 5.0,
        // La liane, deux fois plus vite aux ciseaux (la regle `vine` de leur outil).
        _ if held == Some(SHEARS) && matches!(b, TSUTA | HOTARU | crate::apport::KUZU) => 2.0,
        (Some((SWORD, _)), _) if b == COBWEB => 15.0,
        (Some((k, tier)), Some(best)) if k == best => tool_speed(tier),
        (Some((SWORD, _)), _) if foliage(b) || matches!(b, KABOCHA | SUIKA) => 1.5,
        _ => 1.0,
    };
    let right = speed > 1.0;
    let _ = kind;
    let speed = speed + if right && efficiency > 0 { (efficiency as f64).powi(2) + 1.0 } else { 0.0 } + if right { bonus } else { 0.0 };
    Some(if can_harvest_at(b, m, held) { h * 1.5 / speed } else { h * 5.0 / speed })
}

/// Objets laisses par un bloc casse avec un outil enchante : le Toucher de soie rend le bloc tel quel,
/// la Fortune multiplie ce que donnent les minerais.
pub fn drops_with(b: B, m: u8, rng: &mut Rng, ench: Ench) -> Vec<Stack> {
    use crate::ench as e;
    let silky = crate::dyes::is_glass(b) || crate::dyes::is_pane(b) || foliage(b) || crate::kori::is_ice(b) || matches!(b, STONE | SLATE | GRASS | GLASS | ICE | SNOW | SNOW_LAYER | SNOW_BLOCK | COAL_ORE | DIAMOND_ORE | VOLT_ORE | GOLD_ORE | IRON_ORE | COPPER_ORE | GUNJO_ORE | crate::maizokin::MAIZOKIN | CRYSTAL | GLOW_MOSS | BOOKSHELF | COBWEB | BEE_NEST | NENDO | FUYODO | KINSHI | SUIKA | ONI_SHIITAKE | ONI_BENITENGU | KINOKO_E | SASA | KARESHIBA | KARE_SUSUKI | HIGENE | HAIGOKE_TARE | KODAMA | CRIMSON_MOSS | crate::yomi::ASAGI_KOKE | crate::yomi::SEKIEI_ORE | crate::yomi::ME | IRORI | crate::tamashii::IRORI)
        || crate::mods::with(b, |_| ()).is_some();
    // Les oeufs d'umigame ne se prennent qu'au Toucher de soie, tous ensemble.
    if b == UMIGAME_TAMAGO {
        return if ench.level(e::SILK_TOUCH) > 0 { vec![Stack::new(b as Id, crate::umigame::eggs(m))] } else { vec![] };
    }
    // La famille de la sasayaki-goke : elle-meme au Toucher de soie, rien sinon (de l'experience, `block_xp`).
    if crate::sasayaki::is(b) {
        return if ench.level(e::SILK_TOUCH) > 0 { vec![Stack::new(b as Id, 1)] } else { vec![] };
    }
    // Le hachi : son pot, et sa plante.
    if b == crate::hachi::HACHI {
        return std::iter::once(Stack::new(b as Id, 1)).chain(crate::hachi::plant(m).map(|p| Stack::new(p as Id, 1))).collect();
    }
    // La sasayaki-suji : une piece par face, au Toucher de soie seulement.
    if b == crate::goke::SUJI {
        return if ench.level(e::SILK_TOUCH) > 0 { vec![Stack::new(b as Id, crate::hotaru::count(m).max(1) as u8)] } else { vec![] };
    }
    // Le shinbitsu : lui-meme au Toucher de soie, huit obsidiennes sinon.
    if b == crate::shinbitsu::SHINBITSU && ench.level(e::SILK_TOUCH) > 0 {
        return vec![Stack::new(b as Id, 1)];
    }
    // Une pierre a ishi-mushi : sa pierre hote au Toucher de soie, rien sinon (le ver en sort, voir le serveur).
    if let Some(h) = crate::mushi::host(b) {
        return if ench.level(e::SILK_TOUCH) > 0 { vec![Stack::new(h as Id, 1)] } else { vec![] };
    }
    if ench.level(e::SILK_TOUCH) > 0 && silky {
        return vec![Stack::new(b as Id, 1)];
    }
    // Les lianes de Yomi : leur bout au Toucher de soie ; sinon une chance sur trois, plus avec la Fortune.
    if crate::yomi::is_vine(b) {
        let head = vec![Stack::new(crate::yomi::vine_head(b) as Id, 1)];
        let fortune = ench.level(e::FORTUNE);
        return if ench.level(e::SILK_TOUCH) > 0 || rng.chance(crate::yomi::vine_drop_chance(fortune)) { head } else { vec![] };
    }
    // La liane tsuta ne se recolte qu'aux ciseaux, Toucher de soie ou non (`drops_by`).
    if matches!(b, TSUTA | HOTARU | HIGENE | HAIGOKE_TARE) {
        // V7 : parmi les lianes du Japon, il se cache des graines de kuzu.
        if b == TSUTA && rng.chance(0.04) {
            return vec![Stack::new(crate::apport::GRAINES_KUZU, 1)];
        }
        return vec![];
    }
    let fortune = ench.level(e::FORTUNE) as i32;
    // Le sumi-ishi dore : 2 a 5 pepites d'or une fois sur dix (1/7, 1/4, toujours, selon la Fortune), sinon lui-meme.
    if b == crate::ishi::block(crate::ishi::SUMI_DORE) {
        let chance = [0.1, 0.142_857_15, 0.25, 1.0][fortune.clamp(0, 3) as usize];
        return if rng.chance(chance) { vec![Stack::new(GOLD_NUGGET, rng.range(2, 6) as u8)] } else { vec![Stack::new(b as Id, 1)] };
    }
    // G8 : le gravier, un silex une fois sur dix (1/7, 1/4, toujours, selon la Fortune : table_bonus) ; le bloc de
    // braise (2 a 4 cristaux) et la blende (4 ou 5 poudres) gagnent 0 a niveau de plus (uniform_bonus_count), la
    // braise plafonnee a 4 ; au Toucher de soie, eux-memes (la blende qui luit rend le minerai).
    if matches!(b, GRAVEL | EMBER | VOLT_ORE_LIT) && ench.level(e::SILK_TOUCH) > 0 {
        return vec![Stack::new(if b == VOLT_ORE_LIT { VOLT_ORE } else { b } as Id, 1)];
    }
    if b == GRAVEL {
        let chance = [0.1, 0.142_857_15, 0.25, 1.0][fortune.clamp(0, 3) as usize];
        // (Le gravier reste du gravier : le silex est en plus.)
        return std::iter::once(Stack::new(GRAVEL as Id, 1)).chain(rng.chance(chance).then(|| Stack::new(FLINT, 1))).collect();
    }
    if matches!(b, EMBER | VOLT_ORE | VOLT_ORE_LIT) {
        let mut out = drops(b, m, rng);
        for st in out.iter_mut() {
            let n = st.n as i32 + rng.range(0, fortune.max(0) + 1);
            st.n = if b == EMBER { n.clamp(1, 4) } else { n } as u8;
        }
        return out;
    }
    // Le coeur de kodama : 1 a 3 amas d'urushi, un de plus au plus par niveau de Fortune.
    if b == KODAMA {
        return vec![Stack::new(URUSHI_KAI as Id, crate::kodama::resin(rng, fortune))];
    }
    // Les feuillages d'arbre : la Fortune y change les chances, pas les comptes.
    if let Some(essence) = crate::woods::leaves_of(b) {
        return leaf_drops(b, essence, rng, fortune as usize);
    }
    if crate::apport::neuf(b).is_some() && !crate::apport::culture_de(b) {
        return crate::usa::mines::rend(b, m, rng, fortune);
    }
    if crate::mods::with(b, |_| ()).is_none() {
        if let Some(v) = crop_drops(b, m, rng, fortune) {
            return v;
        }
    }
    // G45 : les graines des herbes et des fougeres gagnent de 0 a deux fois le niveau de Fortune
    // (uniform_bonus_count, bonusMultiplier 2).
    if matches!(b, TALLGRASS | KAYA | WARABI | ZENMAI) {
        let mut out = drops(b, m, rng);
        for st in out.iter_mut() {
            st.n = (st.n as i32 + rng.range(0, 2 * fortune.max(0) + 1)) as u8;
        }
        return out;
    }
    let mut out = drops(b, m, rng);
    if fortune > 0 {
        // Les boules de neige et d'argile gardent leur compte (leurs tables n'ont pas de prime de Fortune).
        for st in out.iter_mut().filter(|st| !crate::blocks::is_block_item(st.id) && max_stack(st.id) > 1 && !matches!(st.id, SNOWBALL | NENDO_BALL)) {
            // Un tirage sur (niveau + 2) : les deux premiers ne donnent rien de plus.
            let times = (rng.range(0, fortune + 2) - 1).max(0) + 1;
            st.n = (st.n as i32 * times).min(64) as u8;
        }
    }
    out
}

/// G46 : la rarete d'un objet (Item.Properties.rarity) : 0 commun, 1 peu commun, 2 rare, 3 epique ; la couleur de
/// son nom en depend.
pub fn rarity(id: Id) -> u8 {
    use crate::{chikuonki, dokuro, hakkutsu, kekkai, kensa, makie, meirei};
    let b = id as B;
    // Les blocs et objets des maitres du monde, l'œuf du dragon, le cœur de fer, l'hagoromo, le tetsubō, la tete de
    // Ryūjin : epiques.
    if meirei::is(b) || kekkai::is(b) || crate::hinagata::is(b) || kensa::is(b) || b == crate::kumiki::KUMIKI || b == RYU_TAMA || b == crate::shiren::KAKU || b == dokuro::RYUJIN {
        return 3;
    }
    if matches!(id, HAGOROMO | TETSUBO | meirei::GURUMA | meirei::SHIRABE_BO | crate::kaseki::DENSHO) || id == makie::template(makie::SILENCE) {
        return 3;
    }
    // Le phare tōrō, la kin-ringo benie, le crane de gashadokuro, l'etoile d'Orochi, le makimono, la lance yari : rares.
    if b == crate::toro::TORO || b == dokuro::GASHA || matches!(id, KIN_RINGO_KAMI | OROCHI_HOSHI | MAKIMONO | YARI) {
        return 2;
    }
    if [makie::WARD, makie::EYE, makie::VEX, makie::SPIRE].iter().any(|k| id == makie::template(*k)) {
        return 2;
    }
    // Les rekōdo : Pigstep, otherside, Creator et Lava Chicken sont rares, les autres peu communes.
    if let Some(k) = chikuonki::disc(id) {
        return if matches!(k, 12 | 13 | 17 | 20) { 2 } else { 1 };
    }
    // Les katagami : crane, mitsudomoe, uzumaki et kaze rares ; lanterne hantee et sanglier peu communs.
    if (KATAGAMI..KATAGAMI + 10).contains(&id) {
        return match id - KATAGAMI {
            3 | 5 | 8 | 9 => 2,
            2 | 7 => 1,
            _ => 0,
        };
    }
    // Les autres tetes, l'œuf de baku, le kanju, les mailles kusari, la boussole des ames, la fiole d'experience, le
    // souffle de Ryūjin, l'omamori, l'eclat de rekōdo, la coquille d'ōmugai, l'umi-no-kokoro, le horagai, l'eclat de
    // hibiki, les gabarits, les tessons, la fiole du mauvais presage : peu communs.
    if dokuro::is(b) || b == BAKU_TAMAGO || b == crate::kanju::KANJU || makie::pattern_of(id).is_some() || hakkutsu::motif(id).is_some() {
        return 1;
    }
    if (KUSARI_BASE..KUSARI_BASE + 4).contains(&id)
        || crate::portail::ouvre(id).is_some()
        || matches!(id, TAMASHII_HOIBAN | XP_BOTTLE | RYUJIN_BREATH | OMAMORI | chikuonki::KAKERA | OMUGAI_KARA | UMI_KOKORO | HORAGAI | HIBIKI | TAMA_GABARIT | OMINOUS_BOTTLE)
    {
        return 1;
    }
    0
}

/// G46 : la rarete d'une pile : enchantee, elle monte d'un cran (commune ou peu commune : rare ; rare : epique) ; pas
/// le makimono, dont les enchantements sont gardes pour l'enclume (ItemStack.getRarity).
pub fn rarity_of(st: &Stack) -> u8 {
    let r = rarity(st.id);
    if st.ench.is_empty() || st.id == MAKIMONO {
        r
    } else {
        r.max(1) + 1
    }
    .min(3)
}

/// Ce que laisse le bloc casse avec l'objet `held` : la cisaille rend les feuillages tels quels (les tables de
/// butin de Minecraft : `shears` ou Toucher de soie) ; pour le reste, `drops_with`.
pub fn drops_by(b: B, m: u8, rng: &mut Rng, ench: Ench, held: Option<Id>) -> Vec<Stack> {
    // Un pont suspendu se reprend d'un seul geste ; une planche seule ne vaut rien. Un banquet entame ne se remporte pas.
    if b == crate::apport::TABLIER || b == crate::apport::BANQUET && m >> 2 != 0 {
        return vec![];
    }
    if held == Some(SHEARS) && crate::apport::plante_de(b) {
        return if crate::apport::haute(b) && m & DOOR_UPPER != 0 { vec![] } else { vec![Stack::new(b as Id, 1)] };
    }
    if held == Some(SHEARS) && (foliage(b) || b == TSUTA || b == crate::apport::KUZU) {
        return vec![Stack::new(b as Id, 1)];
    }
    // Les herbes aux ciseaux : elles-memes, deux pieces pour les hautes herbes et la grande fougere.
    if held == Some(SHEARS) && matches!(b, TALLGRASS | WARABI | KAREKI | SASA | KARESHIBA | KARE_SUSUKI) {
        return vec![Stack::new(b as Id, 1)];
    }
    if held == Some(SHEARS) && matches!(b, KAYA | ZENMAI) && m & DOOR_UPPER == 0 {
        return vec![Stack::new(if b == KAYA { TALLGRASS } else { WARABI } as Id, 2)];
    }
    // Les racines higene ne se recoltent qu'aux ciseaux.
    if held == Some(SHEARS) && b == FUKI {
        return if m & DOOR_UPPER == 0 { vec![Stack::new(b as Id, 1)] } else { vec![] };
    }
    if held == Some(SHEARS) && matches!(b, HIGENE | HAIGOKE_TARE) {
        return vec![Stack::new(b as Id, 1)];
    }
    // Les pousses de Yomi et les lianes de Yomi (leur bout) aux ciseaux.
    if held == Some(SHEARS) && (b == crate::yomi::ME || crate::yomi::is_vine(b)) {
        let item = if b == crate::yomi::ME { b } else { crate::yomi::vine_head(b) };
        return vec![Stack::new(item as Id, 1)];
    }
    // Le sable et le gravier a fouiller ne rendent rien (leur objet ne sort qu'au hake).
    if crate::hakkutsu::is(b) {
        return vec![];
    }
    // Le kagami-mochi ne rend rien ; a la bougie, sa bougie.
    if crate::kagami::is(b) {
        return crate::kagami::drops(b, m).map(|c| Stack::new(c, 1)).into_iter().collect();
    }
    // La roche-mere de suishō ne rend rien ; une pousse, elle-meme au Toucher de soie seulement ; le kage-shōji,
    // toujours lui-meme.
    if b == crate::suisho::BUDDING || (matches!(b, crate::suisho::BUD_S | crate::suisho::BUD_M | crate::suisho::BUD_L) && ench.level(crate::ench::SILK_TOUCH) == 0) {
        return vec![];
    }
    // Les umi-hotaru : leur nombre.
    if let Some((n, _)) = crate::umihotaru::of(b, m) {
        return vec![Stack::new(crate::umihotaru::UMIHOTARU as Id, n)];
    }
    // La lanterne de Ryugu : deux ou trois perles (voir `crate::ryugu`).
    if b == crate::ryugu::TORO && ench.level(crate::ench::SILK_TOUCH) == 0 {
        return vec![Stack::new(RYUGU_TAMA, crate::ryugu::lantern_pearls(rng, ench.level(crate::ench::FORTUNE) as i32))];
    }
    // Les coraux (voir `crate::sango::drops`) : le bloc a la pioche, blanchi sans Toucher de soie.
    if let Some(c) = crate::sango::of(b, m) {
        let pick = held.and_then(tool).is_some_and(|(k, _)| k == PICK);
        return crate::sango::drops(c, pick, ench.level(crate::ench::SILK_TOUCH) > 0).map(|x| Stack::new(x as Id, 1)).into_iter().collect();
    }
    // L'amamo ne se recolte qu'aux ciseaux : un brin, deux pour le grand (dont seul le bas compte).
    if b == AMAMO {
        let n = match m {
            crate::blocks::AMAMO_LOW => 2,
            crate::blocks::AMAMO_HIGH => 0,
            _ => 1,
        };
        return if held == Some(SHEARS) && n > 0 { vec![Stack::new(AMAMO, n)] } else { vec![] };
    }
    // Le lichen hotaru : une piece par face, aux ciseaux seulement.
    if held == Some(SHEARS) && b == HOTARU {
        return vec![Stack::new(b as Id, crate::hotaru::count(m).max(1) as u8)];
    }
    // Le cristal de roche (amethyst_cluster) : quatre eclats de suishō a la pioche (la Fortune les multiplie), deux
    // sinon ; lui-meme au Toucher de soie.
    if b == CRYSTAL && ench.level(crate::ench::SILK_TOUCH) == 0 {
        if held.and_then(tool).is_some_and(|(k, _)| k == PICK) {
            let fortune = ench.level(crate::ench::FORTUNE) as i32;
            let times = if fortune > 0 { (rng.range(0, fortune + 2) - 1).max(0) + 1 } else { 1 };
            return vec![Stack::new(SUISHO, (4 * times).min(64) as u8)];
        }
        return vec![Stack::new(SUISHO, 2)];
    }
    drops_with(b, m, rng, ench)
}

/// Ce que laisse le feuillage d'un arbre (les tables `blocks/*_leaves` de Minecraft), a la Fortune `fortune` : la
/// pousse de son essence, 1 fois sur 20 (puis sur 16, 12 et 10) ; celle du kusu 1 fois sur 40 (puis sur 36, 32, 24
/// et 10) ; jamais celle du hirugi, qui pend a ses branches. Un ou deux batons, 1 fois sur 50 (puis sur 45, 40, 30
/// et 10). Une pomme pour le hinoki et le keyaki, 1 fois sur 200 (puis sur 180, 160, 120 et 40).
pub fn leaf_drops(b: B, essence: crate::woods::Essence, rng: &mut Rng, fortune: usize) -> Vec<Stack> {
    use crate::woods as w;
    let at = |table: &[f64]| table[fortune.min(table.len() - 1)];
    let mut v = Vec::new();
    let sapling = match essence {
        w::HIRUGI => 0.0,
        w::KUSU => at(&[0.025, 0.027777778, 0.03125, 0.041666668, 0.1]),
        _ => at(&[0.05, 0.0625, 0.083333336, 0.1]),
    };
    // Les feuillages du satsuki lachent son buisson, simple ou en fleurs.
    let satsuki = match b {
        w::SATSUKI_LEAVES => Some(SATSUKI),
        w::SATSUKI_HANA_LEAVES => Some(SATSUKI_HANA),
        _ => None,
    };
    if rng.chance(sapling) {
        v.push(Stack::new(satsuki.unwrap_or(w::sapling(essence)) as Id, 1));
    }
    // Un metre cube de feuillage tient toujours quelques branches.
    if rng.chance(at(&[0.35, 0.4, 0.45, 0.5, 0.6])) {
        v.push(Stack::new(STICK, rng.range(1, 3) as u8));
    }
    // V7 : le mikan se cache parmi les kusu, les arbres du Japon chaud.
    if essence == w::KUSU && rng.chance(0.004) {
        v.push(Stack::new(w::sapling(w::MIKAN) as Id, 1));
    }
    if matches!(essence, w::HINOKI | w::KEYAKI) && satsuki.is_none() && rng.chance(at(&[0.005, 0.0055555557, 0.00625, 0.008333334, 0.025])) {
        v.push(Stack::new(APPLE, 1));
    }
    v
}

/// Experience que donne un bloc mine (les minerais qui lachent leur gemme ; ceux qui rendent un minerai brut
/// la gardent pour le four).
pub fn block_xp(b: B, m: u8, rng: &mut Rng) -> u32 {
    match b {
        COAL_ORE => rng.range(0, 3) as u32,
        // L'or de l'Abime, comme le minerai d'or du Nether : 0 ou 1.
        GOLD_ORE if m & 2 != 0 => rng.range(0, 2) as u32,
        VOLT_ORE | VOLT_ORE_LIT => rng.range(1, 6) as u32,
        DIAMOND_ORE => rng.range(3, 8) as u32,
        // Le gunjo, comme le lapis-lazuli : 2 a 5.
        GUNJO_ORE => rng.range(2, 6) as u32,
        // Le sekiei, comme le quartz du Nether : 2 a 5.
        crate::yomi::SEKIEI_ORE => rng.range(2, 6) as u32,
        // Le maizōkin, comme le minerai d'emeraude : 3 a 7.
        crate::maizokin::MAIZOKIN => rng.range(3, 8) as u32,
        SPAWNER => rng.range(15, 44) as u32,
        // La sasayaki-goke : 1 ; ses mimi-goke, son sakebi-goke, sa haha-goke : 5.
        crate::sasayaki::GOKE => 1,
        _ if crate::sasayaki::is(b) => 5,
        // Le coeur de kodama ne dans un arbre : 20 a 24.
        KODAMA if m & crate::kodama::NATURAL != 0 => rng.range(20, 25) as u32,
        _ => 0,
    }
}

/// Ce que rend une culture cassee, a la Fortune `fortune` (les tables `blocks/wheat`, `carrots`, `potatoes`,
/// `beetroots`, `pumpkin_stem` de Minecraft) ; None pour ce qui n'en est pas une. Mure, elle rend :
/// - le riz : une gerbe, et 1 graine plus 3 essais a 4 chances sur 7 ;
/// - le daikon et le soja : 2, plus ces 3 essais ; le soja, deux fois sur cent, un soja noirci en plus ;
/// - le kabu : un kabu, et ses graines comme le riz.
/// La Fortune ajoute un essai par niveau, aux graines seulement. Pas mure, elle rend sa graine (ou son daikon, son
/// soja). La tige rend 0 a 3 graines, d'autant plus qu'elle est vieille ((age + 1) / 15 chacune), sans Fortune ;
/// accrochee a son fruit, comme a l'age 7. La suika rend 3 a 7 tranches, la Fortune en ajoute 0 a son niveau, neuf
/// au plus (le Toucher de soie la rend entiere, `drops_with`). Le buisson de kokemomo, voir son bras.
pub fn crop_drops(b: B, m: u8, rng: &mut Rng, fortune: i32) -> Option<Vec<Stack>> {
    let tries = |rng: &mut Rng| (0..3 + fortune.max(0)).filter(|_| rng.chance(0.5714286)).count() as u8;
    let ripe = crop_stage(m) == CROP_RIPE;
    Some(match b {
        WHEAT if ripe => vec![Stack::new(WHEAT_ITEM, 1), Stack::new(SEEDS, 1 + tries(rng))],
        WHEAT => vec![Stack::new(SEEDS, 1)],
        CARROT => vec![Stack::new(CARROT_ITEM, if ripe { 2 + tries(rng) } else { 1 })],
        SOY => {
            let mut v = vec![Stack::new(SOY_BEANS, if ripe { 2 + tries(rng) } else { 1 })];
            if ripe && rng.chance(0.02) {
                v.push(Stack::new(SOJA_NOIRCI, 1));
            }
            v
        }
        KABU if crop_stage(m) >= KABU_RIPE => vec![Stack::new(KABU_ITEM, 1), Stack::new(KABU_SEEDS, 1 + tries(rng))],
        KABU => vec![Stack::new(KABU_SEEDS, 1)],
        STEM | SUIKA_STEM => {
            let age = crop_stage(m) as f64;
            match (0..3).filter(|_| rng.chance((age + 1.0) / 15.0)).count() as u8 {
                0 => vec![],
                n => vec![Stack::new(if b == STEM { KABOCHA_SEEDS } else { SUIKA_SEEDS }, n)],
            }
        }
        SUIKA => vec![Stack::new(SUIKA_SLICE, (rng.range(3, 8) + rng.range(0, fortune.max(0) + 1)).min(9) as u8)],
        // Le buisson de kokemomo casse : 1 a 2 baies a l'age 2, 2 a 3 a l'age 3, et 0 a son niveau de Fortune de plus ;
        // rien plus jeune.
        KOKEMOMO if m >= 2 => vec![Stack::new(KOKEMOMO_MI, (rng.range(m as i32 - 1, m as i32 + 1) + rng.range(0, fortune.max(0) + 1)) as u8)],
        KOKEMOMO => vec![],
        // Les cultures anciennes : leur graine ; la pousse d'utsubokazura mure rend la plante, son haut rien.
        KAGARI_NAE => vec![Stack::new(KAGARI_TANE, 1)],
        UTSUBO_NAE if m & DOOR_UPPER != 0 => vec![],
        UTSUBO_NAE if m & 7 >= UTSUBO_RIPE => vec![Stack::new(crate::flowers::UTSUBOKAZURA as Id, 1)],
        UTSUBO_NAE => vec![Stack::new(UTSUBO_SAYA, 1)],
        _ => return None,
    })
}

/// Objets laisses par un bloc casse.
pub fn drops(b: B, m: u8, rng: &mut Rng) -> Vec<Stack> {
    let one = |id: Id, n: i32| vec![Stack::new(id, n as u8)];
    // La pierre a ishi-mushi ne rend rien.
    if crate::mushi::is(b) {
        return vec![];
    }
    // Bloc de mod : lui-meme, l'objet que le mod a choisi, ou rien.
    match crate::mods::with(b, |d| d.drop) {
        Some(crate::mods::DROP_NOTHING) => return vec![],
        Some(0) | None => {}
        Some(id) => return one(id, 1),
    }
    if let Some(v) = crop_drops(b, m, rng, 0) {
        return v;
    }
    if crate::apport::neuf(b).is_some() {
        return crate::usa::mines::rend(b, m, rng, 0);
    }
    match b {
        AIR | WATER | LAVA | crate::apport::NAPPE_PETROLE | BEDROCK | GLASS | ICE | PISTON_HEAD | SPAWNER | ONIBI | GATEWAY | FIRE | AMAMO | UMIGAME_TAMAGO | GAMA_TAMAGO | crate::kekkai::KEKKAI | crate::kekkai::AKARI | crate::hinagata::HINAGATA | crate::meirei::MEIREI | crate::meirei::MEIREI_KURI | crate::meirei::MEIREI_RENSA | crate::hinagata::KUHAKU | crate::kumiki::KUMIKI | crate::kensa::KENSA | crate::kensa::SHIKEN | crate::kori::ASSHUKU | crate::kori::AOGORI | crate::kori::KONAYUKI | crate::kurayami::FUIN | crate::shiren::SHIREN | crate::shiren::HOKO => vec![],
        // Les parois et les cloisons shoji, teintes ou non, se dechirent : il faut le Toucher de soie (le verre et
        // les vitres de Minecraft).
        _ if crate::dyes::is_glass(b) || crate::dyes::is_pane(b) => vec![],
        _ if crate::portail::voile(b, m) => vec![],
        CRIMSON_MOSS | crate::yomi::ASAGI_KOKE => one(ABYSS_ROCK as Id, 1),
        crate::yomi::SEKIEI_ORE => one(crate::yomi::SEKIEI, 1),
        // Les pousses de Yomi ne se prennent qu'a la cisaille ; les lianes, une fois sur trois (leur bout).
        crate::yomi::ME => vec![],
        _ if crate::yomi::is_vine(b) => {
            if rng.chance(crate::yomi::vine_drop_chance(0)) {
                one(crate::yomi::vine_head(b) as Id, 1)
            } else {
                vec![]
            }
        }
        crate::shinbitsu::SHINBITSU => one(OBSIDIAN as Id, 8),
        // Le foyer irori rend deux charbons, celui d'onibi sa terre des âmes (CampfireBlock : sauf au Toucher de soie).
        IRORI => one(COAL, 2),
        crate::tamashii::IRORI => one(crate::yomi::TAMA_TSUCHI as Id, 1),
        // La tige de glycine celeste donne une peche une fois sur deux (0 ou 1, comme le chorus).
        WISTERIA => {
            if rng.chance(0.5) {
                one(PEACH, 1)
            } else {
                vec![]
            }
        }
        COBWEB => one(STRING, 1),
        // La statue de karakuri se rend elle-meme, dans sa pose.
        _ if crate::copper::form(b) == Some(crate::copper::STATUE) => vec![Stack { dur: ((m >> 2) & 3) as u16, ..Stack::new(b as Id, 1) }],
        // Le reishi mur rend 2 a 4 champignons (comme la verrue du Nether), sinon un seul.
        REISHI => one(REISHI as Id, if m >= 3 { rng.range(2, 5) } else { 1 }),
        // Comme Minecraft : une bibliotheque rend trois livres (elle-meme au Toucher de soie).
        BOOKSHELF => one(BOOK, 3),
        // Les feuillages d'arbre laissent parfois une pousse, une branche ou une pomme.
        _ if crate::woods::is_leaves(b) => leaf_drops(b, crate::woods::leaves_of(b).unwrap_or(0), rng, 0),
        STONE => one(COBBLE as Id, 1),
        // L'ardoise rend son ardoise de muraille, sauf au Toucher de soie.
        SLATE => one(crate::ishi::block(crate::ishi::ARDOISE_MURAILLE) as Id, 1),
        // L'herbe, l'humus fuyodo et le kinshi rendent de la terre, sauf au Toucher de soie.
        GRASS | FARMLAND | SNOW | FUYODO | KINSHI | crate::tsuika::MICHI => one(DIRT as Id, 1),
        COAL_ORE => one(COAL, 1),
        DIAMOND_ORE => one(DIAMOND, 1),
        // Les minerais de metal rendent leur minerai brut ; l'akagane 2 a 5 morceaux, l'or de l'Abime 2 a 6
        // pepites (la Fortune les multiplie tous).
        IRON_ORE => one(RAW_IRON, 1),
        GOLD_ORE if m & 2 != 0 => one(GOLD_NUGGET, rng.range(2, 7)),
        GOLD_ORE => one(RAW_GOLD, 1),
        COPPER_ORE => one(RAW_COPPER, rng.range(2, 6)),
        // Le gunjo, comme le lapis-lazuli : 4 a 9.
        GUNJO_ORE => one(GUNJO, rng.range(4, 10)),
        crate::maizokin::MAIZOKIN => one(KOBAN, 1),
        // L'argile nendo rend ses quatre boules.
        NENDO => one(NENDO_BALL, 4),
        // La blende luit quand on la frotte ; c'est du minerai de zinc, qu'il faut encore griller et distiller.
        VOLT_ORE | VOLT_ORE_LIT => one(crate::apport::ZINC_BRUT, 1),
        // Autant de neige que de couches (les boules de neige viendront avec les projectiles).
        SNOW_LAYER => one(SNOWBALL, (m & 7) as i32 + 1),
        // Le bloc de neige rend ses quatre boules.
        SNOW_BLOCK => one(SNOWBALL, 4),
        // Le nid ne se ramasse qu'au Toucher de soie.
        BEE_NEST => vec![],
        EMBER => one(EMBER_CRYSTAL, rng.range(2, 5)),
        TRIPWIRE => one(STRING, 1),
        // La fougere et les hautes herbes : une graine de riz une fois sur huit (les ciseaux les rendent, `drops_by`).
        WARABI | KAYA | ZENMAI => {
            if rng.f() < 0.125 {
                one(SEEDS, 1)
            } else {
                vec![]
            }
        }
        // Le buisson mort : de 0 a 2 batons ; le sasa et les herbes seches ne se ramassent qu'aux ciseaux ou au
        // Toucher de soie ; le hotarubukuro se rend lui-meme.
        KAREKI => match rng.range(0, 3) {
            0 => vec![],
            n => one(STICK, n),
        },
        SASA | KARESHIBA | KARE_SUSUKI => vec![],
        TALLGRASS => {
            // Les herbes folles cachent des graines de riz une fois sur huit, comme les graines de ble de
            // Minecraft ; G45 : rien d'autre, soja et daikon venant des champs des villages et du butin des oni,
            // les graines de kabocha des kabocha sauvages et des coffres, comme dans Minecraft.
            if rng.f() < 0.125 {
                one(SEEDS, 1)
            } else {
                vec![]
            }
        }
        TEA => {
            let mut v = one(TEA as Id, 1);
            if m >= 3 {
                v.push(Stack::new(TEA_LEAF, rng.range(2, 4) as u8));
            }
            v
        }
        // Le silex se trouve dans le gravier ; il ne le remplace pas.
        GRAVEL => {
            let mut v = one(GRAVEL as Id, 1);
            if rng.chance(0.1) {
                v.push(Stack::new(FLINT, 1));
            }
            v
        }
        // La porte et la grande fleur se ramassent par leur moitie basse.
        _ if (shape(b) == Shape::Door || crate::kusa::double(b) || crate::usa::meubles::double(b)) && m & DOOR_UPPER != 0 => vec![],
        // Le futon et la natte goza se ramassent par leur chevet (ou par leur seule case, pour un futon d'avant).
        _ if crate::blocks::is_bed(b) && m & (BED_PAIR | BED_HEAD) == BED_PAIR => vec![],
        // Autant de bougies que la case en portait.
        _ if crate::blocks::is_candle(b) => one(b as Id, crate::blocks::candle_count(m) as i32),
        // La banniere accrochee rend la banniere debout de sa couleur (ses motifs, le serveur les lui rend).
        _ if crate::dyes::wall_banner_color(b).is_some() => one(crate::dyes::banner(crate::dyes::wall_banner_color(b).unwrap_or(0)) as Id, 1),
        // La pousse de bambou rend une tige.
        TAKENOKO => one(BAMBOO as Id, 1),
        // La liane hozuki ne rend que ses lanternes mures.
        HOZUKI | HOZUKI_PLANT if m & crate::blocks::HOZUKI_LIT != 0 => one(HOZUKI_MI, 1),
        KAKAO => one(KAKAO_MAME, crate::kakao::beans(m) as i32),
        // Le saru-no-koshikake se rend lui-meme, deux fois une fois grand.
        SARU => one(SARU as Id, crate::saru::count(m)),
        // Le haut d'un tapis de haigoke ne rend rien ; la pendante, qu'aux ciseaux (`drops_by`).
        HAIGOKE_SHIKI_UE | HAIGOKE_TARE => vec![],
        // La pousse pendue ne rend sa pousse que mure (age 4).
        HIRUGI_TSURI if m < crate::hirugi::RIPE => vec![],
        HIRUGI_TSURI => one(crate::woods::sapling(crate::woods::HIRUGI) as Id, 1),
        // L'amas d'urushi : une piece par face ; le coeur de kodama, sa resine.
        URUSHI_KAI => one(URUSHI_KAI as Id, crate::hotaru::count(m).max(1) as i32),
        KODAMA => one(URUSHI_KAI as Id, crate::kodama::resin(rng, 0) as i32),
        // Un chapeau de champignon geant : un tirage de -6 a 2 champignons, rien sous 1 (sept fois sur neuf) ; le
        // pied ne rend rien sans le Toucher de soie.
        ONI_SHIITAKE | ONI_BENITENGU => match rng.range(-6, 3) {
            n if n > 0 => one(if b == ONI_SHIITAKE { SHIITAKE } else { BENITENGU } as Id, n),
            _ => vec![],
        },
        KINOKO_E => vec![],
        HOZUKI | HOZUKI_PLANT => vec![],
        // Le fuki ne se ramasse qu'aux ciseaux (`drops_by`) ; chaque piece de l'akita-buki rend un akita-buki.
        FUKI => vec![],
        AKITABUKI_E => one(AKITABUKI as Id, 1),
        // Le kanban plaque rend le kanban, l'ema a sa potence rend l'ema.
        _ if crate::woods::sign_item(b).is_some() => one(crate::woods::sign_item(b).unwrap_or(b) as Id, 1),
        // Autant de petales que le bloc en portait.
        b if crate::blocks::segmented(b) => one(b as Id, crate::flowers::petal_count(m) as i32),
        // Un demi-bloc double rend ses deux moities.
        _ if shape(b) == Shape::Slab && m & 3 == 2 => one(b as Id, 2),
        _ => one(b as Id, 1),
    }
}

/// Le nom d'une pile : celui de son objet, ou « Bouclier tate rouge » quand une banniere le pare (ShieldItem.getName).
pub fn label(st: &Stack) -> String {
    if crate::nobori::is_omen(st) {
        return "Hata des nobushi".to_string();
    }
    // La fiole du mauvais presage dit la force du presage qu'elle donne.
    if st.id == OMINOUS_BOTTLE {
        return format!("{} {}", name(st.id), crate::effects::roman(st.art.min(4) as u8));
    }
    // Le hōi-ban aimante a une jishaku-ishi.
    if st.id == HOIBAN && crate::hoiban::lodestone_of(st.art, st.plus).is_some() {
        return "Hōi-ban aimanté".to_string();
    }
    // G7 : l'ezu d'explorateur, pas encore trace, dit deja ce qu'il cherche.
    if st.id == EZU_SHIRO && st.art & crate::ezu::TREASURE != 0 {
        return crate::ezu::explorer_name(crate::ezu::kind_of(st.art)).to_string();
    }
    // La bourse teinte dit sa couleur.
    if let Some(c) = crate::kinchaku::color(st.id) {
        return format!("Kinchaku {}", crate::dyes::MASC[c as usize]);
    }
    if let Some(c) = crate::zabuton::color(st.id) {
        return format!("Zabuton {}", crate::dyes::MASC[c as usize]);
    }
    // L'ezu dessine dit son numero (« Map #3 »).
    if st.id == EZU {
        return format!("Ezu n° {}", st.art as u32);
    }
    match crate::nobori::shield_base(st.art).filter(|_| st.id == SHIELD) {
        Some(color) => format!("{} {}", name(st.id), crate::dyes::MASC[color as usize]),
        None => name(st.id),
    }
}

pub fn name(id: Id) -> String {
    if let Some(n) = crate::mods::with_item(id, |d| d.name.clone()) {
        return n;
    }
    if crate::blocks::is_block_item(id) {
        if let Some(n) = crate::mods::with(id as B, |d| d.name.clone()) {
            return n;
        }
    }
    if let Some(n) = crate::chikuonki::name(id).or_else(|| crate::hakkutsu::name(id)).or_else(|| crate::yoroikake::name(id)).or_else(|| crate::makie::name(id)).or_else(|| crate::ema::name(id)) {
        return n;
    }
    if let Some(n) = crate::copper::name(id).or_else(|| crate::apport::nom(id)) {
        return n;
    }
    if let Some(n) = crate::woods::name(id as B) {
        return n;
    }
    if let Some(n) = crate::blocks::is_block_item(id).then(|| crate::yomi::name(id as B)).flatten() {
        return n.to_string();
    }
    if let Some(n) = crate::blocks::is_block_item(id).then(|| crate::tamashii::name(id as B)).flatten() {
        return n.to_string();
    }
    if let Some(n) = crate::blocks::is_block_item(id).then(|| crate::tsuika::name(id as B)).flatten() {
        return n.to_string();
    }
    if let Some(n) = crate::zabuton::name(id) {
        return n;
    }
    if let Some(n) = crate::momen::name(id) {
        return n;
    }
    if let Some(n) = crate::meirei::name(id).or_else(|| crate::kaseki::name(id)).or_else(|| crate::portail::name(id)) {
        return n.to_string();
    }
    if let Some(n) = crate::mushi::name(id as B) {
        return n.to_string();
    }
    if let Some(n) = crate::ishi::name(id as B) {
        return n;
    }
    if let Some(n) = crate::blocks::is_block_item(id).then(|| crate::sango::name(id as B)).flatten() {
        return n;
    }
    // La barque d'une autre essence que le hinoki porte le nom de son bois.
    if let Some((e, chest)) = fune_of(id).filter(|f| f.0 != crate::woods::HINOKI) {
        // Le bambou ne fait pas de barque creuse mais un radeau, l'ikada (le radeau de bambou de Minecraft).
        if e == crate::woods::TAKE {
            return if chest { "Ikada a malle" } else { "Ikada" }.to_string();
        }
        return format!("Fune{} de {}", if chest { " a malle" } else { "" }, crate::woods::NAMES[e as usize]);
    }
    if let Some((kind, tier)) = tool(id) {
        // Un katana de bois est un sabre d'entrainement.
        if (kind, tier) == (SWORD, 0) {
            return "Bokken".to_string();
        }
        let k = ["Pioche", "Hache ono", "Pelle", "Katana", "Houe kuwa"][kind as usize];
        let m = ["en bois", "en pierre", "en fer", "en diamant", "de tamahagane", "d'akagane", "en or"][tier as usize];
        return format!("{k} {m}");
    }
    if let Some((slot, tier)) = armor(id).filter(|a| a.1 != KAPPA_TIER) {
        // La tenue de cuir est celle du voyageur ; les autres sont de vraies armures.
        if tier == 0 {
            return ["Chapeau kasa", "Veste de cuir", "Hakama de cuir", "Sandales waraji"][slot as usize].to_string();
        }
        let k = ["Casque kabuto", "Cuirasse do", "Cuissards haidate", "Jambieres suneate"][slot as usize];
        let m = ["", "de bambou", "de fer", "d'or", "de diamant", "de tamahagane", "d'akagane", "", "de mailles"][tier as usize];
        return format!("{k} {m}");
    }
    let s = match id {
        STICK => "Baton",
        COAL => "Charbon",
        IRON_INGOT => "Lingot de fer",
        GOLD_INGOT => "Lingot d'or",
        DIAMOND => "Diamant",
        VOLT_DUST => "Poudre de zinc",
        SEEDS => "Grains de riz",
        WHEAT_ITEM => "Gerbe de riz",
        BREAD => "Onigiri",
        CARROT_ITEM => "Daikon",
        RAW_MEAT => "Viande crue",
        COOKED_MEAT => "Viande cuite",
        RAW_MUTTON => "Mouton cru",
        COOKED_MUTTON => "Mouton grillé",
        CHARCOAL => "Charbon de bois sumi",
        AO_TAMAGO => "Œuf bleu",
        CHA_TAMAGO => "Œuf brun",
        LEATHER => "Cuir",
        FEATHER => "Plume",
        EGG => "Oeuf",
        STRING => "Corde shimenawa",
        BONE => "Os",
        ROTTEN => "Chair d'oni",
        SPORE => "Poudre de lanterne",
        PEARL => "Perle d'esprit",
        EMBER_CRYSTAL => "Cristal de braise",
        BUCKET => "Seau",
        WATER_BUCKET => "Seau d'eau",
        LAVA_BUCKET => "Seau de lave",
        LIGHTER => "Briquet",
        APPLE => "Pomme",
        FLINT => "Silex",
        WYRM_HEART => "Perle du Ryujin",
        ARROW => "Fleche",
        CART => "Chariot daihachi",
        TAMAHAGANE => "Lingot de tamahagane",
        TAMA_SHARD => "Eclat de tamahagane",
        HAGOROMO => "Robe de plumes hagoromo",
        PEACH => "Peche celeste",
        KOBAN => "Koban",
        WASHI => "Papier washi",
        BOOK => "Livre",
        MAKIMONO => "Makimono enchante",
        TOKKURI => "Tokkuri",
        POTION => "Remede",
        SPLASH_POTION => "Fiole eclatante",
        LINGERING_POTION => "Fiole de brume",
        TIPPED_ARROW => "Ya enduite",
        HOTARU_YA => "Hotaru-ya",
        AYASHI_JIRU => "Ayashii-jiru",
        NAFUDA => "Nafuda",
        KINCHAKU => "Kinchaku",
        GOLDEN_DAIKON => "Daikon dore",
        USAGI_FOOT => "Patte d'usagi",
        EMBER_CREAM => "Creme de braise",
        KUROMITSU => "Kuromitsu",
        HACHIMITSU => "Hachimitsu",
        MITSURO => "Mitsuro (rayon de cire)",
        LOCKED_SLOT => "Case condamnee",
        SNOWBALL => "Boule de neige",
        XP_BOTTLE => "Fiole d'experience",
        FUNE => "Fune",
        CHEST_CART => "Daihachi a malle",
        HOPPER_CART => "Daihachi-entonnoir",
        TNT_CART => "Daihachi a poudre",
        FURNACE_CART => "Kikansha (locomotive a charbon)",
        CHEST_FUNE => "Fune a malle",
        SADDLE => "Selle",
        BAJO_LEATHER => "Bajo de cuir",
        BAJO_IRON => "Bajo de fer",
        BAJO_GOLD => "Bajo d'or",
        BAJO_COPPER => "Bajo d'akagane",
        _ if crate::dyes::dye_color(id).is_some() => crate::dyes::DYE_NAMES[crate::dyes::dye_color(id).unwrap_or(0) as usize],
        HOKO_COPPER => "Hoko d'akagane",
        HOKO_GOLD => "Hoko d'or",
        BAJO_DIAMOND => "Bajo de diamant",
        BAJO_TAMAHAGANE => "Bajo de tamahagane",
        DAIKON_STICK => "Daikon au bout d'un baton",
        REISHI_STICK => "Reishi au bout d'un baton",
        HOKO_WOOD => "Hoko de bois",
        HOKO_STONE => "Hoko de pierre",
        HOKO_IRON => "Hoko de fer",
        HOKO_DIAMOND => "Hoko de diamant",
        HOKO_TAMAHAGANE => "Hoko de tamahagane",
        TSUNA => "Tsuna",
        RAW_IRON => "Fer brut",
        RAW_GOLD => "Or brut",
        RAW_COPPER => "Akagane brut",
        COPPER_INGOT => "Lingot d'akagane",
        IRON_NUGGET => "Pepite de fer",
        GOLD_NUGGET => "Pepite d'or",
        COPPER_NUGGET => "Pepite d'akagane",
        GUNJO => "Gunjō",
        NENDO_BALL => "Boule d'argile",
        INK_SAC => "Poche d'encre sumi",
        HOZUKI_MI => "Fruit de hozuki",
        KAKAO_MAME => "Fève de kakao",
        KUKKI => "Biscuit au kakao",
        URUSHI_RENGA => "Brique d'urushi",
        KAWARA_HEN => "Tuile kawara",
        KURO_HEN => "Kuro-renga",
        REISEKI => "Cristal reiseki",
        SAZAE_GARA => "Coquille de sazae",
        OROCHI_HOSHI => "Étoile d'Orochi",
        YAKI_MOMO => "Pêche grillée",
        HANABI => "Fusée hanabi",
        HANABI_BOSHI => "Étoile de hanabi",
        HIDAMA => "Hidama",
        HOIBAN => "Hōi-ban",
        WADOKEI => "Wadokei",
        TOMEGANE => "Tōmegane",
        TAMASHII_HOIBAN => "Boussole des âmes",
        SUISHO => "Éclat de suishō",
        HIBIKI => "Éclat de hibiki",
        EZU_SHIRO => "Ezu vierge",
        EZU => "Ezu",
        TAMA_GABARIT => "Gabarit du tamahagane",
        WRITABLE_BOOK => "Cahier et fude",
        WRITTEN_BOOK => "Soshi",
        SOJA_NOIRCI => "Soja noirci",
        KABU_ITEM => "Kabu",
        KABU_SEEDS => "Graines de kabu",
        KABU_JIRU => "Kabu-jiru",
        SUIKA_SLICE => "Tranche de suika",
        SUIKA_SEEDS => "Graines de suika",
        KABOCHA_PAI => "Tarte au kabocha",
        KOKEMOMO_MI => "Baies de kokemomo",
        KAGARI_TANE => "Graines de kagaribibana",
        UTSUBO_SAYA => "Cosse d'utsubokazura",
        KINOKO_JIRU => "Kinoko-jiru",
        GLOW_INK => "Encre de hotaru-ika",
        _ if crate::nobori::katagami(id).is_some() => crate::nobori::KATAGAMI_NAMES[(id - KATAGAMI) as usize],
        KAPPA_SHELL => "Carapace de kappa",
        GOLDEN_KABOCHA => "Suika dorée",
        SPIDER_EYE => "Oeil de tsuchigumo",
        FERMENTED_EYE => "Oeil de tsuchigumo fermente",
        YUREI_TEAR => "Larme d'ōkubi",
        YUREI_VEIL => "Voile de makura-gaeshi",
        MOCHI => "Mochi",
        RYUJIN_BREATH => "Souffle de Ryujin",
        YUMI => "Arc yumi",
        YARI => "Lance yari",
        NAGINATA => "Naginata",
        TANTO => "Dague tanto",
        TETSUBO => "Massue tetsubo",
        KUNAI => "Kunai",
        SHIELD => "Bouclier tate",
        COOKED_RICE => "Riz cuit",
        SOY_BEANS => "Graines de soja",
        EDAMAME => "Edamame",
        TOFU => "Tofu",
        MISO_SOUP => "Soupe miso",
        NABE => "Marmite nabe",
        RAW_BIRD => "Volaille crue",
        YAKITORI => "Yakitori",
        RAW_FISH => "Saba cru",
        COOKED_FISH => "Sake grillé",
        COOKED_SABA => "Saba grillé",
        RAW_SAKE => "Sake cru",
        SABA_BUCKET => "Seau de saba",
        OTAMA_BUCKET => "Seau d'otamajakushi",
        OSANSHOUO_BUCKET => "Seau d'ōsanshōuo",
        OMUGAI_YOROI_COPPER => "Armure d'ōmugai en akagane",
        OMUGAI_YOROI_IRON => "Armure d'ōmugai en fer",
        OMUGAI_YOROI_GOLD => "Armure d'ōmugai en or",
        OMUGAI_YOROI_DIAMOND => "Armure d'ōmugai en diamant",
        OMUGAI_YOROI_TAMAHAGANE => "Armure d'ōmugai en tamahagane",
        OMUGAI_KARA => "Coquille d'ōmugai",
        KIN_RINGO => "Kin-ringo",
        KAMA_E => "Manche de kama",
        KAZEDAMA => "Kazedama",
        RYUGU_KAKERA => "Éclat de Ryūgū",
        RYUGU_TAMA => "Perle de Ryūgū",
        UMI_KOKORO => "Umi-no-kokoro",
        IO => "Iō",
        IO_MOCHI_BUCKET => "Seau d'iō-mochi",
        crate::kori::KONAYUKI_BUCKET => "Seau de konayuki",
        crate::jingu::RYUJIN_ME => "Œil de Ryūjin",
        crate::shiren::KAGI => "Clé du dōjō",
        crate::shiren::KAGI_MAGA => "Clé du dōjō maudite",
        crate::yomi::SEKIEI => "Éclat de sekiei",
        DOKYU => "Arbalète dōkyū",
        OMAMORI => "Omamori d'immortalité",
        OMINOUS_BOTTLE => "Fiole du mauvais présage",
        KIN_RINGO_KAMI => "Kin-ringo bénie",
        SAKE_BUCKET => "Seau de sake",
        FUGU_BUCKET => "Seau de fugu",
        NETTAIGYO => "Nettaigyo",
        NETTAIGYO_BUCKET => "Seau de nettaigyo",
        RAW_USAGI => "Usagi cru",
        COOKED_USAGI => "Usagi grillé",
        USAGI_HIDE => "Peau d'usagi",
        MILK_BUCKET => "Seau de lait",
        HORAGAI => "Horagai",
        UMIGAME_UROKO => "Écaille d'umigame",
        SENZANKO_UROKO => "Écaille de senzankō",
        OKAMI_YOROI => "Armure d'okami",
        FUGU => "Fugu",
        SUSHI => "Sushi",
        NORI => "Algue nori",
        TEA_LEAF => "Feuilles de the",
        DRIED_TEA => "The seche",
        GREEN_TEA => "The vert",
        KABOCHA_SLICE => "Tranche de kabocha",
        ROAST_KABOCHA => "Kabocha roti",
        KABOCHA_SEEDS => "Graines de kabocha",
        TAMAGOYAKI => "Tamagoyaki",
        BENTO => "Bento",
        BOWL => "Bol",
        FERTILIZER => "Engrais",
        SHEARS => "Ciseaux",
        FISHING_ROD => "Canne a peche",
        _ if crate::blocks::is_block_item(id) => match id as B {
            STONE => "Pierre",
            GRASS => "Herbe",
            DIRT => "Terre",
            COBBLE => "Pierre de muraille",
            BEDROCK => "Roche-mere",
            SAND => "Sable",
            AKASUNA => "Sable rouge",
            GRAVEL => "Gravier",
            GOLD_ORE => "Minerai d'or",
            IRON_ORE => "Minerai de fer",
            COAL_ORE => "Minerai de charbon",
            GLASS => "Paroi shoji",
            DIAMOND_ORE => "Minerai de diamant",
            VOLT_ORE => "Blende",
            SNOW => "Neige",
            ICE => "Glace",
            CRAFT => "Etabli",
            FURNACE => "Four de terre",
            CHEST => "Coffre tansu",
            OBSIDIAN => "Obsidienne",
            FARMLAND => "Terre labouree",
            TORCH => "Lanterne de papier",
            COPPER_TORCH => "Bonbori d'akagane",
            IRON_BARS => "Koshi de fer",
            IRON_CHAIN => "Kusari de fer",
            LANTERN => "Tsuri-doro",
            TRAPDOOR => "Age-buta",
            CARVED_KABOCHA => "Kabocha sculptee",
            KABOCHA_LANTERN => "Kabocha-chochin",
            IRON_TRAPDOOR => "Trappe de kura",
            LEVER => "Levier de bambou",
            WIRE => "Fil de cuivre",
            SIGTORCH => "Voyant",
            LAMP => "Lanterne andon",
            EXPLOSIVE => "Feux d'artifice",
            ROSOKU => "Bougie rōsoku",
            GOZA => "Natte goza",
            LOOM => "Métier hataori",
            WOOL => "Fourrure blanche",
            _ if crate::dyes::wool_color(id as B).is_some() => crate::dyes::WOOL_NAMES[crate::dyes::wool_color(id as B).unwrap_or(0) as usize],
            _ if crate::dyes::of(id as B).is_some() => return crate::dyes::name(id as B).unwrap_or_default(),
            _ if crate::jubako::is_item(id) => return crate::jubako::name(id as B),
            _ if id == crate::dokuro::GASHA as Id => "Crâne de gashadokuro",
            _ if id == crate::toro::KOBAN_BLOCK as Id => "Bloc de koban",
            _ if id == crate::toro::TAMAHAGANE_BLOCK as Id => "Bloc de tamahagane",
            _ if id == crate::toro::TORO as Id => "Phare tōrō",
            _ if id == crate::sasayaki::GOKE as Id => "Sasayaki-goke",
            _ if id == crate::sasayaki::MIMI as Id => "Mimi-goke",
            _ if id == crate::sasayaki::MIMI_CHOSEI as Id => "Mimi-goke accordé",
            _ if id == crate::sasayaki::SAKEBI as Id => "Sakebi-goke",
            _ if id == crate::sasayaki::HAHA as Id => "Haha-goke",
            _ if id == crate::shinbitsu::SHINBITSU as Id => "Shinbitsu",
            _ if id == crate::shakujo::SHAKUJO as Id => "Shakujō céleste",
            _ if id == crate::glycine::BUD as Id => "Bouton de glycine céleste",
            _ if id == crate::hoiban::JISHAKU as Id => "Jishaku-ishi",
            _ if id == crate::ezu::EZUDAI as Id => "Ezu-dai",
            _ if id == crate::ryugu::TORO as Id => "Lanterne de Ryūgū",
            _ if id == crate::kaimen::KAIMEN as Id => "Kaimen",
            _ if id == crate::kanju::KANJU as Id => "Kanju",
            _ if id == crate::umihotaru::UMIHOTARU as Id => "Umi-hotaru",
            _ if id == crate::awa::ARDENT as Id => "Roche ardente",
            _ if id == crate::shonyu::SHONYU as Id => "Roche de shōnyū",
            _ if id == crate::suisho::SUISHO_BLOCK as Id => "Bloc de suishō",
            _ if id == crate::suisho::BUDDING as Id => "Roche-mère de suishō",
            _ if id == crate::suisho::BUD_S as Id => "Petite pousse de suishō",
            _ if id == crate::suisho::BUD_M as Id => "Pousse de suishō",
            _ if id == crate::suisho::BUD_L as Id => "Grande pousse de suishō",
            _ if id == crate::suisho::KAGE_SHOJI as Id => "Kage-shōji",
            _ if id == crate::goke::SUJI as Id => "Sasayaki-suji",
            _ if id == crate::kanketsu::TOGE as Id => "Iō-toge",
            _ if id == crate::kanketsu::FUNKI as Id => "Funki-ishi",
            _ if id == crate::hachi::HACHI as Id => "Hachi",
            _ if id == crate::ashiba::ASHIBA as Id => "Ashiba",
            _ if id == crate::dokuro::HONE as Id => "Crâne de samouraï squelette",
            _ if id == crate::dokuro::ONI as Id => "Tête d'oni",
            _ if id == crate::dokuro::HITO as Id => "Tête de joueur",
            _ if id == crate::dokuro::CHOCHIN as Id => "Tête de chōchin-obake",
            _ if id == crate::dokuro::RYUJIN as Id => "Tête de Ryūjin",
            _ if id == crate::dokuro::INOSHISHI as Id => "Tête d'inoshishi-bito",
            _ if id == crate::tokonoma::TOKONOMA as Id => "Tokonoma",
            _ if id == crate::tokonoma::HOTARU as Id => "Hotaru-tokonoma",
            _ if id == crate::kakejiku::KAKEJIKU as Id => "Kakejiku",
            _ if id == crate::chikuonki::CHIKUONKI as Id => "Chikuonki",
            _ if id == crate::hakkutsu::HORI_SUNA as Id => "Sable à fouiller",
            _ if id == crate::hakkutsu::HORI_JARI as Id => "Gravier à fouiller",
            _ if id == crate::haniwa::HANIWA as Id => "Jarre haniwa",
            _ if id == crate::kagami::KAGAMI as Id => "Kagami-mochi",
            _ if id == crate::kagami::KAGAMI_ROSOKU as Id => "Kagami-mochi à la bougie",
            _ if id == crate::kekkai::KEKKAI as Id => "Kekkai",
            _ if id == crate::kekkai::AKARI as Id => "Akari",
            _ if id == crate::hinagata::HINAGATA as Id => "Hinagata",
            _ if id == crate::hinagata::KUHAKU as Id => "Kūhaku",
            _ if id == crate::kumiki::KUMIKI as Id => "Kumiki",
            _ if id == crate::kensa::KENSA as Id => "Kensa",
            _ if id == crate::kensa::SHIKEN as Id => "Shiken",
            _ if id == crate::kori::ASSHUKU as Id => "Glace tassée",
            _ if id == crate::kori::AOGORI as Id => "Glace bleue aogōri",
            _ if id == crate::kori::KONAYUKI as Id => "Neige poudreuse konayuki",
            _ if id == crate::maizokin::MAIZOKIN as Id => "Maizōkin",
            _ if id == crate::jingu::DAIZA as Id => "Daiza du sanctuaire",
            _ if id == crate::kurayami::FUIN as Id => "Ardoise scellée",
            _ if id == crate::shiren::SHIREN as Id => "Autel des épreuves",
            _ if id == crate::shiren::HOKO as Id => "Coffre scellé",
            _ if id == crate::shiren::KAKU as Id => "Cœur de fer",
            _ if id == crate::kaimen::NURE as Id => "Kaimen gorgé d'eau",
            ABYSS_ROCK => "Roche de Yomi",
            EMBER => "Bloc de braise",
            ABYSS_PORTAL => "Voile de torii",
            ZENITH_STONE => "Pierre celeste",
            ZENITH_PORTAL => "Porte de lune",
            BRICK => "Tuiles kawara",
            TALLGRASS => "Herbes susuki",
            FLOWER => "Lycoris rouge",
            _ if crate::flowers::index(id as B).is_some() => crate::flowers::NAMES[crate::flowers::index(id as B).unwrap_or(0)],
            _ if crate::flowers::tall(id as B) => crate::flowers::TALL_NAMES[crate::flowers::tall_index(id as B).unwrap_or(0)],
            crate::flowers::HANABIRA => "Pétales de sakura",
            crate::flowers::NOBANA => "Nobana",
            crate::flowers::KUSUDAMA => "Kusudama",
            GUNJO_ORE => "Minerai de gunjō",
            GUNJO_BLOCK => "Bloc de gunjō",
            NENDO => "Argile nendo",
            SUYAKI => "Terre cuite suyaki",
            CACTUS => "Cactus",
            IRON_BLOCK => "Bloc de fer",
            DOOR => "Porte fusuma",
            REPEATER => "Relais",
            COMPARATOR => "Relais à contact de repos",
            BUTTON => "Sceau hanko",
            PLATE => "Plancher rossignol",
            PISTON => "Poussoir karakuri",
            STICKY_PISTON => "Poussoir karakuri gluant",
            OBSERVER => "Daruma",
            VOLT_BLOCK => "Batterie au plomb",
            SUNDIAL => "Panneau solaire",
            DROPPER => "Distributeur karakuri",
            DISPENSER => "Lanceur karakuri",
            ARTISAN => "Artisan karakuri",
            SNOW_BLOCK => "Bloc de neige",
            WARA => "Botte de wara",
            COPPER_ORE => "Minerai d'akagane",
            RAW_IRON_BLOCK => "Bloc de fer brut",
            RAW_GOLD_BLOCK => "Bloc d'or brut",
            RAW_COPPER_BLOCK => "Bloc d'akagane brut",
            GOLD_BLOCK => "Bloc d'or",
            DIAMOND_BLOCK => "Bloc de diamant",
            COAL_BLOCK => "Bloc de charbon",
            ACTIVATOR_RAIL => "Rail d'eveil",
            HOPPER => "Tremie masu",
            NOTE => "Tambour taiko",
            RAIL => "Rail",
            POWERED_RAIL => "Rail électrique",
            DETECTOR_RAIL => "Rail guetteur",
            HOOK => "Piquet de shimenawa",
            TARGET => "Cible de kyudo",
            TEA => "Theier",
            MOSS => "Mousse",
            MOSS_CARPET => "Tapis de mousse",
            GLOW_MOSS => "Mousse lumineuse",
            STALACTITE => "Concretion",
            SLATE => "Ardoise",
            CRYSTAL => "Cristal de roche",
            BASALT => "Basalte",
            COBWEB => "Toile de tsuchigumo",
            LOTUS => "Lotus",
            SPAWNER => "Stele maudite",
            CRIMSON_MOSS => "Mousse pourpre",
            SOUL_SAND => "Sable des ames",
            ONIBI => "Onibi",
            FIRE => "Feu",
            BONE_BLOCK => "Bloc d'ossements",
            SATETSU => "Sable de fer satetsu",
            WISTERIA => "Tige de glycine céleste",
            GATEWAY => "Porte celeste",
            VERMILION => "Bois laque vermillon",
            ENCHANT_TABLE => "Bac de trempe",
            BOOKSHELF => "Bibliotheque",
            ANVIL => "Enclume",
            TOISHI => "Meule toishi",
            YAKUEN => "Alambic yakuen",
            MOCHI_BLOCK => "Bloc de mochi",
            MIZUAME_BLOCK => "Bloc de mizuame",
            WOOD_BUTTON => "Sceau de kiri",
            STONE_PLATE => "Dalle de sanctuaire",
            LIGHT_PLATE => "Plateau de balance leger",
            HEAVY_PLATE => "Plateau de balance lourd",
            TRAPPED_CHEST => "Tansu a clochette",
            TARU => "Taru",
            TATARA => "Tatara",
            ISHIKIRI => "Ishikiri-dai",
            KAJIBA => "Kajiba",
            SHODANA => "Shodana",
            YUMISHI => "Yumi-shi dai",
            KENDAI => "Kendai",
            AMAMO => "Amamo",
            UMIGAME_TAMAGO => "Œufs d'umigame",
            GAMA_TAMAGO => "Frai de gama",
            BAKU_TAMAGO => "Œuf de baku",
            BONSHO => "Bonshō",
            IRON_DOOR => "Porte de kura",
            VOLT_ORE_LIT => "Blende qui luit",
            SATOKIBI => "Satokibi",
            SHIITAKE => "Shiitake",
            BENITENGU => "Beni-tengu-take",
            CACTUS_FLOWER => "Fleur de saboten",
            SNOW_LAYER => "Neige",
            KAMA => "Kama",
            BEE_NEST => "Nid de mitsubachi",
            BEEHIVE => "Su-bako",
            WAX_BLOCK => "Bloc de cire",
            KOMBU => "Kombu",
            NORI_BLOCK => "Bloc de nori",
            REISHI => "Reishi",
            PLANK_SLAB => "Demi-plancher de hinoki",
            STONE_SLAB => "Dalle de pierre",
            COBBLE_SLAB => "Demi-muraille",
            KAWARA_SLAB => "Demi-tuiles kawara",
            VERMILION_SLAB => "Demi-bloc laque vermillon",
            PLANK_STAIRS => "Marches de hinoki",
            STONE_STAIRS => "Marches de sanctuaire",
            COBBLE_STAIRS => "Marches de muraille",
            KAWARA_STAIRS => "Pente de toit kawara",
            VERMILION_STAIRS => "Marches laquees vermillon",
            PALISADE => "Palissade de bambou",
            KURO_FENCE => "Palissade de kuro-renga",
            RYU_TAMA => "Tama du Ryūjin",
            SHOJI => "Cloison shoji",
            ROPE_LADDER => "Echelle de corde",
            TSUTA => "Liane tsuta",
            HOTARU => "Lichen hotaru",
            WARABI => "Fougère warabi",
            KAYA => "Hautes herbes kaya",
            ZENMAI => "Grande fougère zenmai",
            KAREKI => "Buisson mort kareki",
            SASA => "Buisson sasa",
            KARESHIBA => "Herbe sèche kareshiba",
            KARE_SUSUKI => "Haute herbe sèche",
            HOTARUBUKURO => "Buisson hotarubukuro",
            SATSUKI => "Satsuki",
            SATSUKI_HANA => "Satsuki en fleurs",
            NE_TSUCHI => "Terre nebari",
            HIGENE => "Racines higene",
            FUKI => "Fuki",
            AKITABUKI => "Akita-buki",
            KAKAO => "Cabosse de kakao",
            SARU => "Saru-no-koshikake",
            OCHIBA => "Litière ochiba",
            HAIGOKE => "Haigoke",
            HAIGOKE_SHIKI => "Tapis de haigoke",
            HAIGOKE_SHIKI_UE => "Haut de tapis de haigoke",
            HAIGOKE_TARE => "Haigoke pendante",
            URUSHI_KAI => "Amas d'urushi",
            URUSHI => "Bloc d'urushi",
            DORO => "Boue",
            DORO_KATAME => "Boue tassee",
            HIRUGI_NE => "Racines de hirugi",
            DORO_NE => "Racines boueuses",
            HIRUGI_TSURI => "Pousse pendue de hirugi",
            ARETSUCHI => "Terre aretsuchi",
            FUYODO => "Humus fuyodo",
            KINSHI => "Kinshi",
            KODAMA => "Cœur de kodama",
            AKITABUKI_E => "Tige d'akita-buki",
            ONI_SHIITAKE => "Chapeau de shiitake géant",
            ONI_BENITENGU => "Chapeau de beni-tengu-take géant",
            KINOKO_E => "Pied de champignon",
            HOZUKI | HOZUKI_PLANT => "Liane hozuki",
            TATAMI => "Tatami",
            KABOCHA => "Kabocha",
            SUIKA => "Suika",
            KOKEMOMO => "Buisson de kokemomo",
            KAGARI_NAE => "Pousse de kagaribibana",
            UTSUBO_NAE => "Pousse d'utsubokazura",
            SUIKA_STEM => "Tige de suika",
            KABU => "Kabu",
            BAMBOO => "Bambou",
            COMPOSTER => "Bac a compost",
            SMOKER => "Gril à braises",
            IRORI => "Foyer irori",
            _ => "Bloc",
        },
        _ => "Objet",
    };
    s.to_string()
}

/// Ajoute une pile dans une rangee de cases ; renvoie ce qui n'a pas pu entrer.
pub fn add_to(slots: &mut [Slot], mut st: Stack) -> Option<Stack> {
    let max = max_stack(st.id);
    if max > 1 {
        for s in slots.iter_mut().flatten() {
            if same(s, &st) && s.n < max {
                let mv = (max - s.n).min(st.n);
                s.n += mv;
                st.n -= mv;
                if st.n == 0 {
                    return None;
                }
            }
        }
    }
    for s in slots.iter_mut() {
        if s.is_none() {
            let mv = st.n.min(max);
            *s = Some(Stack { n: mv, ..st });
            st.n -= mv;
            if st.n == 0 {
                return None;
            }
        }
    }
    Some(st)
}

pub fn count(slots: &[Slot], id: Id) -> u32 {
    slots.iter().flatten().filter(|s| s.id == id).map(|s| s.n as u32).sum()
}

/// Retire `n` objets ; suppose que `count` a ete verifie.
pub fn remove(slots: &mut [Slot], id: Id, mut n: u32) {
    for s in slots.iter_mut() {
        if n == 0 {
            break;
        }
        if let Some(st) = s {
            if st.id == id {
                let mv = (st.n as u32).min(n);
                st.n -= mv as u8;
                n -= mv;
                if st.n == 0 {
                    *s = None;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lot F6 : la pipette prend l'objet qui pose le bloc, et choisit sa case comme Minecraft.
    #[test]
    fn the_pick_block_finds_the_item() {
        assert_eq!(pick(crate::blocks::STONE), Some(crate::blocks::STONE as Id));
        assert_eq!(pick(WHEAT), Some(SEEDS));
        assert_eq!(pick(CARROT), Some(CARROT_ITEM));
        assert_eq!(pick(WIRE), Some(WIRE as Id));
        assert_eq!(pick(crate::blocks::AIR), None);
        assert_eq!(pick(crate::blocks::WATER), None);
        let red = 14;
        assert_eq!(pick(crate::dyes::wall_banner(red)), Some(crate::dyes::banner(red) as Id));
        // Chaque bloc pris donne un objet qui le pose (ou sa forme debout).
        for b in crate::blocks::base_ids() {
            if let Some(item) = pick(b) {
                assert!(place_block(item).is_some(), "le bloc {b} donne {item}, qui ne pose rien");
            }
        }
        // La case : la premiere vide depuis celle qu'on tient, puis une sans enchantement, sinon celle qu'on tient.
        let full = |enchanted: bool| {
            let mut st = Stack::new(crate::blocks::STONE as Id, 1);
            if enchanted {
                st.ench.0 = 1;
            }
            st
        };
        let mut inv: Vec<Slot> = vec![Some(full(false)); 36];
        inv[2] = None;
        inv[7] = None;
        assert_eq!(pick_slot(&inv, 4), 7);
        assert_eq!(pick_slot(&inv, 8), 2);
        let mut inv: Vec<Slot> = vec![Some(full(true)); 36];
        inv[5] = Some(full(false));
        assert_eq!(pick_slot(&inv, 6), 5);
        let inv: Vec<Slot> = vec![Some(full(true)); 36];
        assert_eq!(pick_slot(&inv, 3), 3);
        let mut inv: Vec<Slot> = vec![None; 36];
        inv[20] = Some(Stack::new(SEEDS, 3));
        assert_eq!((find_slot(&inv, SEEDS), find_slot(&inv, CARROT_ITEM)), (Some(20), None));
    }

    /// Lot D5h : les bannieres nobori, debout et accrochees, le metier hataori et les katagami.
    #[test]
    fn banners_loom_and_stencils() {
        use crate::blocks::{boxes, is_banner, massive, opaque, shape, solid, tile, Shape};
        use crate::{dyes, nobori};
        let air = |_: i32, _: i32| AIR;
        let (red, wall) = (dyes::banner(dyes::RED), dyes::wall_banner(dyes::RED));
        assert!(is_banner(red) && is_banner(wall) && !is_banner(WOOL) && !is_banner(LOOM));
        assert!(shape(red) == Shape::Banner && shape(wall) == Shape::Banner && !opaque(red) && !solid(red, 0) && !solid(wall, 0));
        // On les traverse ; on les vise par la hampe, ou par la traverse plaquee au mur qu'elles ont dans le dos.
        assert!(boxes(red, 3, true, air).is_empty() && boxes(wall, 2, true, air).is_empty());
        assert_eq!(boxes(red, 3, false, air), vec![[0.25, 0.0, 0.25, 0.75, 1.0, 0.75]]);
        assert_eq!(boxes(wall, 2, false, air), vec![[0.0, 0.0, 0.0, 1.0, 0.78125, 0.125]]);
        assert_eq!(boxes(wall, 3, false, air), vec![[0.0, 0.0, 0.875, 1.0, 0.78125, 1.0]]);
        assert_eq!(boxes(wall, 0, false, air), vec![[0.0, 0.0, 0.0, 0.125, 0.78125, 1.0]]);
        // Debout, elle tient sur un bloc massif ; accrochee, au mur derriere elle.
        assert!(needs_support(red) && needs_support(wall));
        assert_eq!((support_dir(red, 9), support_dir(wall, 0), support_dir(wall, 3)), ([0, -1, 0], [-1, 0, 0], [0, 0, 1]));
        for (below, holds) in [(STONE, true), (AIR, false), (WATER, false), (PALISADE, true), (PLANK_SLAB, true), (TRAPDOOR, true), (CHEST, true), (PLATE, true), (red, true), (GLASS, true), (LEAVES, true), (TORCH, false), (ROPE_LADDER, false), (LANTERN, false), (ROSOKU, false), (dyes::carpet(dyes::RED), false)] {
            assert_eq!(support_ok(red, below), holds, "une banniere sur le bloc {below}");
            assert_eq!(support_ok(wall, below), holds, "une banniere contre le bloc {below}");
        }
        // Une chaine dressee la porte, une chaine couchee non.
        assert!(massive(IRON_CHAIN, 0) && !massive(IRON_CHAIN, 1) && support_ok_at(red, IRON_CHAIN, 0) && !support_ok_at(red, IRON_CHAIN, 1));
        assert!(support_ok_at(TORCH, STONE, 5) && !support_ok_at(TORCH, AIR, 0));
        // Seule la banniere debout est un objet : par seize ; la banniere accrochee la rend.
        let mut rng = Rng::new(3);
        assert_eq!((place_block(red as Id), place_block(wall as Id)), (Some(red), None));
        assert_eq!((drops(red, 7, &mut rng), drops(wall, 1, &mut rng)), (vec![Stack::new(red as Id, 1)], vec![Stack::new(red as Id, 1)]));
        assert_eq!((max_stack(red as Id), icon(red as Id), icon(wall as Id)), (16, t::BANNER_ICONS + dyes::RED as Tile, t::BANNER_ICONS + dyes::RED as Tile));
        assert_eq!((name(red as Id), name(dyes::banner(dyes::WHITE) as Id), name(LOOM as Id)), ("Nobori rouge".to_string(), "Nobori blanc".to_string(), "Métier hataori".to_string()));
        assert_eq!((hardness(red), hardness(wall), hardness(LOOM)), (1.0, 1.0, 2.5));
        assert!(crate::craft::fuel(red as Id) > 0.0 && crate::craft::fuel(LOOM as Id) > crate::craft::fuel(red as Id) && crate::craft::fuel(wall as Id) == 0.0);
        // Le metier : un cube, sa navette sur la face que regarde son sens.
        assert!(shape(LOOM) == Shape::Cube && opaque(LOOM) && place_block(LOOM as Id) == Some(LOOM));
        assert_eq!((tile(LOOM, 2, 2), tile(LOOM, 2, 3), tile(LOOM, 2, 4), tile(LOOM, 2, 5), tile(LOOM, 0, 0), tile(LOOM, 0, 4)), (t::LOOM_TOP, t::PLANKS, t::LOOM_FRONT, t::LOOM_SIDE, t::LOOM_FRONT, t::LOOM_SIDE));
        // Les dix katagami : un par motif a pochoir, jamais empiles.
        assert_eq!(EXTRA_END - KATAGAMI, (nobori::PATTERNS - nobori::FREE) as Id);
        for k in 0..10 {
            let id = KATAGAMI + k;
            assert_eq!((nobori::katagami(id), max_stack(id), icon(id)), (Some(nobori::FREE + k as u8), 1, t::ITEM_EXTRA + (id - EXTRA_BASE)));
            assert_eq!(name(id), nobori::KATAGAMI_NAMES[k as usize]);
        }
        assert_eq!((nobori::katagami(NENDO_BALL), nobori::katagami(EXTRA_END)), (None, None));
        // Une banniere a motifs ne s'empile qu'avec ses pareilles.
        let art = nobori::pack(&[(nobori::CIRCLE, dyes::WHITE)]);
        let mut inv: Vec<Slot> = vec![None; 3];
        assert!(add_to(&mut inv, Stack::new(red as Id, 4)).is_none());
        assert!(add_to(&mut inv, Stack { art, ..Stack::new(red as Id, 2) }).is_none());
        assert!(add_to(&mut inv, Stack { art, ..Stack::new(red as Id, 3) }).is_none());
        assert!(add_to(&mut inv, Stack::new(red as Id, 1)).is_none());
        assert_eq!(inv.iter().map(|s| s.map(|st| (st.n, st.art))).collect::<Vec<_>>(), vec![Some((5, 0)), Some((5, art)), None]);
        // Les motifs suivent l'objet sur le reseau et sur le disque ; un objet sans parure s'ecrit comme avant.
        let st = Stack { art, ..Stack::new(red as Id, 16) };
        let bytes = bincode::serialize(&st).unwrap();
        assert_eq!(bincode::deserialize::<Stack>(&bytes).unwrap(), st);
        let plain = Stack::new(red as Id, 16);
        assert_eq!(bincode::serialize(&plain).unwrap().len() + 8, bytes.len());
        let full = Stack::new(STONE as Id, 64);
        assert_eq!(bincode::deserialize::<Stack>(&bincode::serialize(&full).unwrap()).unwrap(), full);
    }

    /// Lot D5g : les futons de couleur en deux moities, la natte goza, les bougies rosoku.
    #[test]
    fn futons_goza_and_candles() {
        use crate::blocks::*;
        use crate::dyes;
        let air = |_: i32, _: i32| AIR;
        let red = dyes::futon(dyes::RED);
        assert!(is_bed(BED) && is_bed(red) && is_bed(GOZA) && !is_bed(WOOL));
        assert!(shape(red) == Shape::Bed && shape(GOZA) == Shape::Bed && !opaque(red) && solid(red, 0));
        // Le futon arrete a neuf seiziemes ; la natte a quatre, et a cinq sous son oreiller, au bout du chevet
        // (vers +z pour le sens 2, vers +x pour le sens 0).
        assert_eq!(boxes(red, bed_meta(0, true), true, air), vec![[0.0, 0.0, 0.0, 1.0, 0.5625, 1.0]]);
        assert_eq!(boxes(GOZA, bed_meta(2, false), true, air), vec![[0.0, 0.0, 0.0, 1.0, 0.25, 1.0]]);
        assert_eq!(boxes(GOZA, bed_meta(2, true), true, air)[1], [0.0, 0.0, 0.5, 1.0, 0.3125, 1.0]);
        assert_eq!(boxes(GOZA, bed_meta(0, true), true, air)[1], [0.5, 0.0, 0.0, 1.0, 0.3125, 1.0]);
        // L'autre moitie : devant le pied, derriere le chevet.
        assert_eq!((bed_other(bed_meta(0, false)), bed_other(bed_meta(0, true))), ([1, 0, 0], [-1, 0, 0]));
        assert_eq!((bed_other(bed_meta(3, false)), bed_other(bed_meta(3, true))), ([0, 0, -1], [0, 0, 1]));
        // Le dessin : le pied porte le matelas et la couette ; le chevet y ajoute le col et l'oreiller.
        assert_eq!((parts(red, bed_meta(2, false)).len(), parts(red, bed_meta(2, true)).len(), parts(BED, 0).len()), (2, 4, 4));
        assert_eq!((parts(GOZA, bed_meta(1, false)).len(), parts(GOZA, bed_meta(1, true)).len()), (1, 2));
        assert_eq!(parts(red, bed_meta(2, false))[1].1[2], t::FUTON_QUILT + dyes::RED as Tile);
        // Le futon ne tombe que de son chevet (ou d'un futon d'avant, d'une seule case) ; il ne s'empile pas, la
        // natte par seize ; la natte se composte et brule, pas le futon.
        let mut rng = Rng::new(3);
        assert!(drops(red, bed_meta(0, false), &mut rng).is_empty());
        assert_eq!(drops(red, bed_meta(0, true), &mut rng), vec![Stack::new(red as Id, 1)]);
        assert_eq!(drops(BED, 0, &mut rng), vec![Stack::new(BED as Id, 1)]);
        assert_eq!(drops(GOZA, bed_meta(1, true) | BED_OCCUPIED, &mut rng), vec![Stack::new(GOZA as Id, 1)]);
        assert_eq!((max_stack(red as Id), max_stack(BED as Id), max_stack(GOZA as Id)), (1, 1, 16));
        assert_eq!((compost_chance(GOZA as Id), compost_chance(red as Id)), (0.85, 0.0));
        assert_eq!((name(BED as Id), name(red as Id), name(GOZA as Id)), ("Futon blanc".to_string(), "Futon rouge".to_string(), "Natte goza".to_string()));
        // Les bougies : une a quatre par case, trois de lumiere chacune une fois allumees, une boite autour d'elles.
        let blue = dyes::candle(dyes::BLUE);
        assert!(is_candle(ROSOKU) && is_candle(blue) && shape(blue) == Shape::Candle && !opaque(blue) && solid(blue, 0));
        assert_eq!((candle_count(0), candle_count(3 | CANDLE_LIT)), (1, 4));
        assert_eq!((emit(blue, 3), emit(blue, CANDLE_LIT), emit(blue, 1 | CANDLE_LIT), emit(ROSOKU, 3 | CANDLE_LIT)), (0, 3, 6, 12));
        assert_eq!(boxes(ROSOKU, 0, true, air), vec![[0.4375, 0.0, 0.4375, 0.5625, 0.375, 0.5625]]);
        assert_eq!(boxes(ROSOKU, 3, true, air), vec![[0.3125, 0.0, 0.3125, 0.6875, 0.375, 0.625]]);
        assert_eq!(parts(ROSOKU, 3).len(), 8, "quatre colonnes de cire, quatre meches");
        assert!(parts(ROSOKU, 0).iter().any(|p| p.2 && p.1[0] == t::CANDLE_WICK));
        assert!(parts(blue, CANDLE_LIT).iter().any(|p| p.2 && p.1[0] == t::CANDLE_FLAME));
        assert_eq!(parts(blue, 0)[0].1[0], t::CANDLES + dyes::BLUE as Tile);
        // Cassees, elles rendent autant de bougies ; il leur faut un appui dessous.
        assert_eq!(drops(blue, 2 | CANDLE_LIT, &mut rng), vec![Stack::new(blue as Id, 3)]);
        assert!(needs_support(ROSOKU) && needs_support(blue) && !needs_support(red));
        assert_eq!((name(ROSOKU as Id), name(blue as Id)), ("Bougie rōsoku".to_string(), "Bougie rōsoku bleue".to_string()));
        // Leurs icones sont des tuiles a elles.
        assert_eq!((icon(red as Id), icon(GOZA as Id), icon(ROSOKU as Id), icon(blue as Id)), (t::FUTON_ICONS + dyes::RED as Tile, t::GOZA_ICON, t::ROSOKU_ICON, t::CANDLE_ICONS + dyes::BLUE as Tile));
    }

    #[test]
    fn stacking() {
        let mut inv: Vec<Slot> = vec![None; 2];
        assert!(add_to(&mut inv, Stack::new(DIRT as Id, 60)).is_none());
        assert!(add_to(&mut inv, Stack::new(DIRT as Id, 10)).is_none());
        assert_eq!(count(&inv, DIRT as Id), 70);
        let left = add_to(&mut inv, Stack::new(DIRT as Id, 64)).unwrap();
        assert_eq!(left.n, 6);
        remove(&mut inv, DIRT as Id, 100);
        assert_eq!(count(&inv, DIRT as Id), 28);
    }

    #[test]
    fn mining_rules() {
        assert!(break_time(BEDROCK, None).is_none());
        assert!(!can_harvest(DIAMOND_ORE, Some(tool_id(PICK, 1))));
        assert!(can_harvest(DIAMOND_ORE, Some(tool_id(PICK, 2))));
        let hand = break_time(STONE, None).unwrap();
        let pick = break_time(STONE, Some(tool_id(PICK, 0))).unwrap();
        assert!(pick < hand);
    }
    #[test]
    /// Les durees de minage de Minecraft 26.3 (en secondes, sans l'arrondi au tick).
    fn mining_times_follow_minecraft() {
        let t = |b: B, held: Option<Id>| break_time(b, held).unwrap();
        let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
        assert!(near(t(STONE, None), 7.5), "pierre a la main : 1,5 x 5");
        assert!(near(t(STONE, Some(tool_id(PICK, 0))), 1.125), "pierre, pioche de bois");
        assert!(near(t(IRON_ORE, Some(tool_id(PICK, 0))), 7.5), "fer, pioche de bois : rien, 3 x 5 / 2");
        assert!(near(t(OBSIDIAN, Some(tool_id(PICK, 3))), 9.375), "obsidienne, diamant");
        assert!(near(t(COBWEB, None), 20.0) && near(t(COBWEB, Some(tool_id(SWORD, 0))), 0.4), "toile");
        assert!(near(t(LEAVES, Some(SHEARS)), 0.02) && near(t(WOOL, Some(SHEARS)), 0.24), "cisaille");
        assert_eq!(t(BAMBOO, Some(tool_id(SWORD, 1))), 0.0, "le sabre fend le bambou");
        // La toile exige un sabre ou une cisaille ; la pierre une pioche.
        assert!(!can_harvest(COBWEB, None) && can_harvest(COBWEB, Some(SHEARS)) && can_harvest(COBWEB, Some(tool_id(SWORD, 0))));
        assert!(!can_harvest(STONE, Some(tool_id(AXE, 3))) && can_harvest(STONE, Some(tool_id(PICK, 0))));
    }

    #[test]
    fn armor_protects_like_it_should() {
        // Chaque piece connait sa place et sa matiere.
        for tier in 0..ARMOR_TIERS {
            for slot in 0..4 {
                let id = armor_id(slot, tier);
                assert_eq!(armor(id), Some((slot, tier)));
                assert_eq!(wear_slot(id), Some(slot));
                assert_eq!(max_stack(id), 1);
                assert!(max_dur(id) > 0 && !name(id).is_empty());
            }
        }
        assert_eq!(wear_slot(HAGOROMO), Some(BODY));
        assert_eq!(wear_slot(STICK), None);
        let suit = |tier: u8| -> Vec<Slot> { (0..4).map(|s| Some(Stack::new(armor_id(s, tier), 1))).collect() };
        // Totaux : cuir 7, bambou 10, fer 15, or 11, diamant et tamahagane 20, akagane 10.
        let totals: Vec<f64> = (0..ARMOR_TIERS).map(|t| defense(&suit(t)).0).collect();
        assert_eq!(totals, [7.0, 10.0, 15.0, 11.0, 20.0, 20.0, 10.0]);
        assert_eq!(defense(&suit(4)).1, 8.0);
        assert!((defense(&suit(5)).2 - 0.4).abs() < 1e-9);
        // Sans armure, rien n'est retire ; le fer arrete un peu plus de la moitie d'un coup faible.
        assert_eq!(mitigate(6.0, 0.0, 0.0), 6.0);
        assert!((mitigate(2.0, 15.0, 0.0) - 2.0 * (1.0 - 14.0 / 25.0)).abs() < 1e-9);
        // Un coup violent perce : l'armure de fer n'en retire plus que le plancher (3 points sur 15).
        assert!((mitigate(40.0, 15.0, 0.0) - 40.0 * (1.0 - 3.0 / 25.0)).abs() < 1e-9);
        // A points egaux, la robustesse du tamahagane protege mieux d'un gros coup que le diamant.
        assert!(mitigate(12.0, 20.0, 12.0) < mitigate(12.0, 20.0, 8.0));
        assert!(mitigate(12.0, 20.0, 8.0) < mitigate(12.0, 15.0, 0.0));
        // Jamais plus de 80 % d'arrete.
        assert!((mitigate(1.0, 30.0, 20.0) - 0.2).abs() < 1e-9);
        // Le plastron de diamant dure bien plus que le casque de cuir.
        assert_eq!(max_dur(armor_id(HEAD, 0)), 55);
        assert_eq!(max_dur(armor_id(BODY, 4)), 528);
        assert_eq!(armor_wear(3.0), 1);
        assert_eq!(armor_wear(9.0), 2);
    }

    #[test]
    fn tiers_and_weapons() {
        // Le cinquieme niveau prolonge les quatre premiers.
        let best = tool_id(PICK, 4);
        assert_eq!(tool(best), Some((PICK, 4)));
        assert!(max_dur(best) > max_dur(tool_id(PICK, 3)));
        assert!(break_time(STONE, Some(best)).unwrap() < break_time(STONE, Some(tool_id(PICK, 3))).unwrap());
        assert!(can_harvest(OBSIDIAN, Some(best)));
        // Chaque objet a sa propre icone.
        let mut seen = std::collections::HashSet::new();
        for id in (256..ITEM_END).chain(TOOL_BASE..TOOL_BASE + 20).chain(TOOL4_BASE..=SHIELD).chain(COOKED_RICE..MORE_END).chain(TAMA_SHARD..REALM_END).chain(WASHI..LORE_END).chain(TOKKURI..ALCHEMY_END).chain(ARMOR_BASE..ARMOR_END) {
            assert!(seen.insert(icon(id)), "icone partagee par l'objet {id}");
            // Les icones d'objets ont leurs plages reservees, a l'ecart des textures de blocs.
            let tile = icon(id);
            assert!((t::ITEM_TOOLS..128).contains(&tile) || (t::ITEM_MORE..t::CEDAR_LEAVES).contains(&tile) || (t::ITEM_REALM..t::ITEM_REALM + 12).contains(&tile) || t::ITEM_ARMOR.iter().any(|r| (*r..*r + 8).contains(&tile)) || t::ITEM_LORE.contains(&tile) || (t::ITEM_ALCHEMY..t::ITEM_ALCHEMY + 17).contains(&tile), "l'objet {id} deborde sur la tuile {tile}");
        }
        // La hache frappe plus fort que le katana, mais bien plus lentement.
        let (axe, katana) = (weapon(Some(tool_id(AXE, 2))), weapon(Some(tool_id(SWORD, 2))));
        assert!(axe.dmg > katana.dmg && axe.speed < katana.speed);
        assert!(axe.dmg * axe.speed < katana.dmg * katana.speed, "a la longue, le katana fait plus de degats");
        // Frapper sans attendre ne fait qu'un cinquieme des degats.
        assert!((charge(0.0, 1.6) - 0.2).abs() < 1e-6);
        assert!((charge(1.0, 1.6) - 1.0).abs() < 1e-6);
        assert!((draw_power(1.0) - 1.0).abs() < 1e-6 && draw_power(0.2) < 0.2);
        assert_eq!(max_stack(KUNAI), 16);
        assert_eq!(max_stack(YUMI), 1);
    }

    /// G46 : la rarete de Minecraft : communs, peu communs, rares, epiques ; l'enchantement monte d'un cran.
    #[test]
    fn rarities() {
        use crate::{chikuonki, dokuro, makie};
        assert_eq!([rarity(STONE as Id), rarity(dokuro::ONI as Id), rarity(dokuro::GASHA as Id), rarity(dokuro::RYUJIN as Id)], [0, 1, 2, 3]);
        assert_eq!([rarity(chikuonki::id(0)), rarity(chikuonki::id(12)), rarity(makie::template(makie::SILENCE)), rarity(makie::template(makie::SENTRY))], [1, 2, 3, 1]);
        assert_eq!([rarity(KATAGAMI), rarity(KATAGAMI + 3), rarity(KATAGAMI + 7)], [0, 2, 1]);
        assert_eq!(crate::nobori::KATAGAMI_NAMES.len(), 10);
        let sword = Stack::new(tool_id(SWORD, 2), 1);
        let shiny = Stack { ench: crate::ench::Ench::NONE.with(crate::ench::SHARPNESS, 1), ..sword };
        assert_eq!((rarity_of(&sword), rarity_of(&shiny)), (0, 2));
        let yari = Stack { ench: crate::ench::Ench::NONE.with(crate::ench::SHARPNESS, 1), ..Stack::new(YARI, 1) };
        assert_eq!(rarity_of(&yari), 3);
        let book = Stack { ench: crate::ench::Ench::NONE.with(crate::ench::SHARPNESS, 1), ..Stack::new(MAKIMONO, 1) };
        assert_eq!(rarity_of(&book), 2);
    }

    /// G45 : les herbes ne cachent que des graines de riz, une fois sur huit, la Fortune en ajoutant jusqu'a deux par
    /// niveau.
    #[test]
    fn grass_hides_only_rice_seeds() {
        let mut rng = Rng::new(5);
        let (mut found, mut most) = (0, 0);
        for _ in 0..4000 {
            for st in drops(TALLGRASS, 0, &mut rng) {
                assert_eq!((st.id, st.n), (SEEDS, 1));
                found += 1;
            }
            let lucky = drops_with(TALLGRASS, 0, &mut rng, Ench::NONE.with(crate::ench::FORTUNE, 3));
            most = most.max(lucky.iter().map(|s| s.n).max().unwrap_or(0));
        }
        assert!((400..600).contains(&found), "une fois sur huit : {found}");
        assert_eq!(most, 7, "Fortune III : jusqu'a 1 + 6");
    }

    #[test]
    /// D5e : le mosen (les tapis) est une natte que l'eau emporte et qui tient sur tout sauf l'air ; les parois et les
    /// cloisons shoji teintes (le verre et les vitres) laissent passer la lumiere et ne se ramassent qu'au Toucher de
    /// soie, comme la cloison nue ; une cloison s'attache a une paroi.
    fn mosen_and_dyed_shoji() {
        use crate::blocks::{links_to, opacity, washed_away};
        use crate::dyes::{self, carpet, glass, pane};
        let mut rng = Rng::new(3);
        let silk = Ench::NONE.with(crate::ench::SILK_TOUCH, 1);
        let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
        for c in 0..dyes::COUNT {
            let (m, g, p) = (carpet(c), glass(c), pane(c));
            assert_eq!((shape(m), shape(g), shape(p)), (Shape::Mat, Shape::Cube, Shape::Pane));
            assert!(!opaque(g) && opacity(g) == 0 && washed_away(m) && !washed_away(g) && !washed_away(p));
            assert_eq!(drops(m, 0, &mut rng), vec![Stack::new(m as Id, 1)]);
            assert!(drops(g, 0, &mut rng).is_empty() && drops(p, 0, &mut rng).is_empty());
            assert_eq!(drops_with(g, 0, &mut rng, silk), vec![Stack::new(g as Id, 1)]);
            assert_eq!(drops_with(p, 0, &mut rng, silk), vec![Stack::new(p as Id, 1)]);
            assert!(near(hardness(m), 0.1) && near(hardness(g), 0.3) && near(hardness(p), 0.3));
            assert!(support_ok(m, STONE) && support_ok(m, WATER) && support_ok(m, p) && !support_ok(m, AIR));
            assert!(links_to(p, g) && links_to(p, GLASS) && links_to(p, SHOJI) && links_to(SHOJI, g) && links_to(p, STONE) && !links_to(p, m));
            assert_eq!(place_block(m as Id), Some(m));
        }
        assert!(drops(SHOJI, 0, &mut rng).is_empty(), "la cloison nue aussi");
        assert_eq!(drops_with(SHOJI, 0, &mut rng, silk), vec![Stack::new(SHOJI as Id, 1)]);
        assert_eq!((name(carpet(dyes::RED) as Id).as_str(), name(glass(dyes::WHITE) as Id).as_str()), ("Mōsen rouge", "Paroi shoji blanche"));
        assert_eq!(crate::commands::item_word(carpet(dyes::LIGHT_BLUE) as Id), "mosen_bleu_clair");
        // La lanterne tient sur la paroi et sur la vitre fine, comme la torche sur un panneau de verre.
        assert!(support_ok(TORCH, glass(dyes::RED)) && support_ok(TORCH, GLASS) && support_ok(TORCH, pane(dyes::RED)));
    }

    #[test]
    /// D6g : les recoltes comptent comme celles de Minecraft (le daikon et le soja murs : 2 a 5 ; le riz et le kabu :
    /// une gerbe ou un kabu et 1 a 4 graines), la Fortune ajoute un essai aux graines seulement ; le soja mur rend un
    /// soja noirci deux fois sur cent, qui empoisonne six fois sur dix ; le kabu ne se pose que sur la terre labouree.
    fn crops_count_like_minecraft() {
        use crate::blocks::{crop_meta, CROP_RIPE, KABU, KABU_RIPE};
        let mut rng = Rng::new(11);
        let ripe = crop_meta(CROP_RIPE);
        let count = |v: &[Stack], id: Id| v.iter().filter(|s| s.id == id).map(|s| s.n as u32).sum::<u32>();
        let fortune = Ench::NONE.with(crate::ench::FORTUNE, 3);
        let (mut lo, mut hi, mut black, mut seeds, mut seeds_f) = (99, 0, 0, 0, 0);
        let n = 20000;
        for _ in 0..n {
            let v = drops(SOY, ripe, &mut rng);
            let c = count(&v, SOY_BEANS);
            (lo, hi) = (lo.min(c), hi.max(c));
            black += count(&v, SOJA_NOIRCI);
            let k = drops(KABU, crop_meta(KABU_RIPE), &mut rng);
            assert_eq!(count(&k, KABU_ITEM), 1);
            seeds += count(&k, KABU_SEEDS);
            let f = drops_with(KABU, crop_meta(KABU_RIPE), &mut rng, fortune);
            assert_eq!(count(&f, KABU_ITEM), 1, "la Fortune ne double pas le kabu");
            seeds_f += count(&f, KABU_SEEDS);
            let s = drops_with(SOY, ripe, &mut rng, fortune);
            assert!(count(&s, SOJA_NOIRCI) <= 1 && (2..=8).contains(&count(&s, SOY_BEANS)));
        }
        assert_eq!((lo, hi), (2, 5));
        assert!(black > n / 50 - 80 && black < n / 50 + 80, "{black}");
        // 1 + 3 x 4/7 = 2,71 graines ; avec Fortune III, 1 + 6 x 4/7 = 4,43.
        let (avg, avg_f) = (seeds as f64 / n as f64, seeds_f as f64 / n as f64);
        assert!((avg - 2.714).abs() < 0.05 && (avg_f - 4.429).abs() < 0.05, "{avg} {avg_f}");
        // Pas mures : une graine, un daikon, un soja.
        assert_eq!(drops(KABU, crop_meta(2), &mut rng), vec![Stack::new(KABU_SEEDS, 1)]);
        assert_eq!(drops(CARROT, crop_meta(5), &mut rng), vec![Stack::new(CARROT_ITEM, 1)]);
        assert_eq!(drops_with(WHEAT, crop_meta(3), &mut rng, fortune), vec![Stack::new(SEEDS, 1)]);
        assert_eq!((meal(SOJA_NOIRCI), meal(KABU_ITEM), meal(KABU_JIRU)), (Some((2.0, 1.2)), Some((1.0, 1.2)), Some((6.0, 7.2))));
        let (fx, chance) = food_effects(SOJA_NOIRCI);
        assert!(chance == 0.6 && fx.len() == 1 && fx[0].kind == crate::effects::POISON && fx[0].amp == 0 && fx[0].ticks == 100);
        assert!(compost_chance(SOJA_NOIRCI) == 0.0 && compost_chance(KABU_SEEDS) == 0.3 && compost_chance(KABU_ITEM) == 0.65);
        assert!(place_block(SOJA_NOIRCI).is_none() && place_block(KABU_SEEDS) == Some(KABU) && served_in_bowl(KABU_JIRU));
        assert!(support_ok(KABU, FARMLAND) && !support_ok(KABU, DIRT));
        // La suika : 3 a 7 tranches ; a la Fortune III, jusqu'a 9 ; entiere au Toucher de soie.
        use crate::blocks::{attached_meta, stem_dir, SUIKA, SUIKA_STEM};
        let (mut plain, mut lucky) = ([0; 10], [0; 10]);
        for _ in 0..4000 {
            plain[count(&drops(SUIKA, 0, &mut rng), SUIKA_SLICE) as usize] += 1;
            lucky[count(&drops_with(SUIKA, 0, &mut rng, fortune), SUIKA_SLICE) as usize] += 1;
        }
        assert!(plain[..3].iter().all(|n| *n == 0) && plain[8..].iter().all(|n| *n == 0) && (3..8).all(|k| plain[k] > 600), "{plain:?}");
        assert!(lucky[..3].iter().all(|n| *n == 0) && lucky[9] > 450 && lucky[9] < 750, "{lucky:?}");
        let silk = Ench::NONE.with(crate::ench::SILK_TOUCH, 1);
        assert_eq!(drops_with(SUIKA, 0, &mut rng, silk), vec![Stack::new(SUIKA as Id, 1)]);
        // La tige accrochee rend ses graines comme a l'age 7 : 3 essais a 8 chances sur 15.
        let m = attached_meta(2);
        assert_eq!((stem_dir(m), crop_stage(m), stem_dir(crop_meta(7))), (Some(2), 7, None));
        let seeds: u32 = (0..3000).map(|_| count(&drops(SUIKA_STEM, m, &mut rng), SUIKA_SEEDS)).sum();
        assert!((seeds as f64 / 3000.0 - 1.6).abs() < 0.08, "{seeds}");
        assert!(place_block(SUIKA_SEEDS) == Some(SUIKA_STEM) && meal(SUIKA_SLICE) == Some((2.0, 1.2)) && meal(KABOCHA_PAI) == Some((8.0, 4.8)));
        assert!(compost_chance(SUIKA_SLICE) == 0.5 && compost_chance(SUIKA as Id) == 0.65 && compost_chance(KABOCHA_PAI) == 1.0);
        // Le buisson de kokemomo casse : rien avant l'age 2, puis 1-2 et 2-3 baies, la Fortune en ajoute.
        use crate::blocks::KOKEMOMO;
        for _ in 0..200 {
            assert!(drops(KOKEMOMO, 1, &mut rng).is_empty());
            assert!((1..=2).contains(&count(&drops(KOKEMOMO, 2, &mut rng), KOKEMOMO_MI)));
            assert!((2..=3).contains(&count(&drops(KOKEMOMO, 3, &mut rng), KOKEMOMO_MI)));
            assert!((2..=6).contains(&count(&drops_with(KOKEMOMO, 3, &mut rng, fortune), KOKEMOMO_MI)));
        }
        assert!(place_block(KOKEMOMO_MI) == Some(KOKEMOMO) && support_ok(KOKEMOMO, GRASS) && support_ok(KOKEMOMO, FARMLAND) && !support_ok(KOKEMOMO, STONE));
        assert!(meal(KOKEMOMO_MI) == Some((2.0, 0.4)) && compost_chance(KOKEMOMO_MI) == 0.3);
        // Les cultures anciennes : leur graine ; mure, la plante ; le haut, rien.
        use crate::blocks::{KAGARI_NAE, UTSUBO_NAE, UTSUBO_RIPE};
        assert_eq!(drops(KAGARI_NAE, 1, &mut rng), vec![Stack::new(KAGARI_TANE, 1)]);
        assert_eq!(drops(UTSUBO_NAE, 3, &mut rng), vec![Stack::new(UTSUBO_SAYA, 1)]);
        assert_eq!(drops(UTSUBO_NAE, UTSUBO_RIPE, &mut rng), vec![Stack::new(crate::flowers::UTSUBOKAZURA as Id, 1)]);
        assert!(drops(UTSUBO_NAE, UTSUBO_RIPE | DOOR_UPPER, &mut rng).is_empty());
        assert!(place_block(KAGARI_TANE) == Some(KAGARI_NAE) && place_block(UTSUBO_SAYA) == Some(UTSUBO_NAE) && compost_chance(UTSUBO_SAYA) == 0.3);
        assert!(support_ok(crate::flowers::KAGARIBIBANA, FARMLAND) && support_ok(UTSUBO_NAE, FARMLAND) && !support_ok(KAGARI_NAE, GRASS));
    }

    #[test]
    /// D5f : l'argile nendo rend quatre boules (ni plus a la Fortune, ni moins), le bloc au Toucher de soie ; la terre
    /// cuite suyaki, le raku, le carreau d'Arita et le shikkui demandent une pioche, la poudre de shikkui non ; le
    /// demi-bloc et les marches de shikkui ont la matiere et l'image du shikkui de leur couleur.
    fn clay_terracotta_and_shikkui() {
        use crate::blocks::{material, tile};
        use crate::dyes::{self, concrete, concrete_slab, concrete_stairs, glazed, powder, terracotta};
        let mut rng = Rng::new(5);
        let silk = Ench::NONE.with(crate::ench::SILK_TOUCH, 1);
        let fortune = Ench::NONE.with(crate::ench::FORTUNE, 3);
        let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
        for _ in 0..40 {
            assert_eq!(drops(NENDO, 0, &mut rng), vec![Stack::new(NENDO_BALL, 4)]);
            assert_eq!(drops_with(NENDO, 0, &mut rng, fortune), vec![Stack::new(NENDO_BALL, 4)], "pas de prime de Fortune");
            assert_eq!(drops_with(SNOW_BLOCK, 0, &mut rng, fortune), vec![Stack::new(SNOWBALL, 4)], "ni pour la neige");
        }
        assert_eq!(drops_with(NENDO, 0, &mut rng, silk), vec![Stack::new(NENDO as Id, 1)]);
        let (wood, shovel) = (Some(tool_id(PICK, 0)), Some(tool_id(SHOVEL, 0)));
        assert!(can_harvest(NENDO, None) && near(hardness(NENDO), 0.6) && !can_harvest(SUYAKI, None) && can_harvest(SUYAKI, wood) && near(hardness(SUYAKI), 1.25));
        assert!(break_time(NENDO, shovel).unwrap() < break_time(NENDO, None).unwrap(), "l'argile se prend a la pelle");
        for c in 0..dyes::COUNT {
            let (r, g, p, k, slab, stairs) = (terracotta(c), glazed(c), powder(c), concrete(c), concrete_slab(c), concrete_stairs(c));
            for b in [r, g, k, slab, stairs] {
                assert!(!can_harvest(b, None) && can_harvest(b, wood), "bloc {b} : une pioche");
            }
            assert!(can_harvest(p, None) && break_time(p, shovel).unwrap() < break_time(p, None).unwrap());
            assert!(near(hardness(r), 1.25) && near(hardness(g), 1.4) && near(hardness(p), 0.5) && near(hardness(k), 1.8) && near(hardness(slab), 1.8) && near(hardness(stairs), 1.8));
            assert_eq!((shape(r), shape(g), shape(p), shape(k), shape(slab), shape(stairs)), (Shape::Cube, Shape::Cube, Shape::Cube, Shape::Cube, Shape::Slab, Shape::Stairs));
            assert!(opaque(r) && opaque(g) && opaque(p) && opaque(k));
            assert_eq!((material(slab), material(stairs), material(k)), (k, k, k));
            assert_eq!([tile(r, 0, 2), tile(g, 0, 2), tile(p, 0, 2), tile(k, 0, 2), tile(slab, 0, 4), tile(stairs, 0, 0)], [t::RAKU + c as Tile, t::ARITA + c as Tile, t::SHIKKUI_POWDER + c as Tile, t::SHIKKUI + c as Tile, t::SHIKKUI + c as Tile, t::SHIKKUI + c as Tile]);
            for b in [r, g, p, k, stairs] {
                assert_eq!(drops(b, 0, &mut rng), vec![Stack::new(b as Id, 1)]);
                assert_eq!(place_block(b as Id), Some(b));
            }
            // Un demi-bloc double rend ses deux moities.
            assert_eq!((drops(slab, 0, &mut rng), drops(slab, 2, &mut rng)), (vec![Stack::new(slab as Id, 1)], vec![Stack::new(slab as Id, 2)]));
        }
        assert_eq!((name(NENDO as Id).as_str(), name(SUYAKI as Id).as_str(), name(NENDO_BALL).as_str()), ("Argile nendo", "Terre cuite suyaki", "Boule d'argile"));
        assert_eq!((name(terracotta(dyes::RED) as Id).as_str(), name(concrete(dyes::WHITE) as Id).as_str()), ("Raku rouge", "Shikkui blanc"));
        assert_eq!((crate::commands::item_word(powder(dyes::LIGHT_BLUE) as Id), crate::commands::item_word(glazed(dyes::GRAY) as Id)), ("poudre_de_shikkui_bleu_clair".to_string(), "carreau_d_arita_gris".to_string()));
        assert_eq!((max_stack(NENDO_BALL), icon(NENDO_BALL)), (64, t::ITEM_EXTRA + (NENDO_BALL - EXTRA_BASE)));
        assert_eq!((tile(NENDO, 0, 0), tile(SUYAKI, 0, 2)), (t::NENDO, t::SUYAKI));
    }

    #[test]
    /// D5d : le minerai de gunjo rend 4 a 9 gunjo et 2 a 5 points d'experience, comme le lapis-lazuli ; il lui faut
    /// une pioche de pierre ; le cristal de roche ne donne plus d'experience.
    fn gunjo_ore_gives_gunjo() {
        let mut rng = Rng::new(11);
        let ns: Vec<u8> = (0..600).map(|_| drops(GUNJO_ORE, 1, &mut rng)[0]).inspect(|st| assert_eq!(st.id, GUNJO)).map(|st| st.n).collect();
        assert_eq!((ns.iter().min(), ns.iter().max()), (Some(&4), Some(&9)));
        let xp: Vec<u32> = (0..400).map(|_| block_xp(GUNJO_ORE, 0, &mut rng)).collect();
        assert_eq!((xp.iter().min(), xp.iter().max()), (Some(&2), Some(&5)));
        assert_eq!(block_xp(CRYSTAL, 0, &mut rng), 0);
        assert_eq!(drops_with(GUNJO_ORE, 1, &mut rng, Ench::NONE.with(crate::ench::SILK_TOUCH, 1)), vec![Stack::new(GUNJO_ORE as Id, 1)]);
        let rich: u32 = (0..2000).map(|_| drops_with(GUNJO_ORE, 0, &mut rng, Ench::NONE.with(crate::ench::FORTUNE, 3))[0].n as u32).sum();
        // Fortune III : en moyenne 2,2 fois plus, soit 14,3 gunjo.
        assert!((27000..30500).contains(&rich), "Fortune III sur le gunjo : {rich} pour 2000");
        let (wood, stone) = (Some(tool_id(PICK, 0)), Some(tool_id(PICK, 1)));
        assert!(!can_harvest(GUNJO_ORE, wood) && can_harvest(GUNJO_ORE, stone) && !can_harvest(GUNJO_BLOCK, wood) && can_harvest(GUNJO_BLOCK, stone));
        let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
        assert!(near(hardness_at(GUNJO_ORE, 0), 3.0) && near(hardness_at(GUNJO_ORE, 1), 4.5) && near(hardness(GUNJO_BLOCK), 3.0));
        assert_eq!((name(GUNJO).as_str(), max_stack(GUNJO), icon(GUNJO)), ("Gunjō", 64, t::ITEM_EXTRA + (GUNJO - EXTRA_BASE)));
    }

    #[test]
    /// D4a : les minerais de metal rendent leur minerai brut, l'akagane 2 a 5 morceaux, l'or de l'Abime des
    /// pepites a la pioche de bois ; la Fortune multiplie, le Toucher de soie rend le minerai.
    fn raw_ores_and_nuggets() {
        let mut rng = Rng::new(7);
        assert_eq!(drops(IRON_ORE, 0, &mut rng), vec![Stack::new(RAW_IRON, 1)]);
        assert_eq!(drops(GOLD_ORE, 1, &mut rng), vec![Stack::new(RAW_GOLD, 1)]);
        let (mut lo, mut hi) = (99, 0);
        for _ in 0..400 {
            let n = drops(COPPER_ORE, 0, &mut rng)[0].n;
            assert_eq!(drops(COPPER_ORE, 1, &mut rng)[0].id, RAW_COPPER);
            (lo, hi) = (lo.min(n), hi.max(n));
        }
        assert_eq!((lo, hi), (2, 5), "akagane : 2 a 5 morceaux");
        let nug: Vec<u8> = (0..400).map(|_| drops(GOLD_ORE, 2, &mut rng)[0]).inspect(|st| assert_eq!(st.id, GOLD_NUGGET)).map(|st| st.n).collect();
        assert_eq!((nug.iter().min(), nug.iter().max()), (Some(&2), Some(&6)), "or de l'Abime : 2 a 6 pepites");
        // Fortune III : en moyenne 2,2 fois plus ((1 + 1 + 2 + 3 + 4) / 5).
        let rich: u32 = (0..2000).map(|_| drops_with(IRON_ORE, 0, &mut rng, Ench::NONE.with(crate::ench::FORTUNE, 3))[0].n as u32).sum();
        assert!((4000..4800).contains(&rich), "Fortune III sur le fer : {rich} pour 2000");
        assert_eq!(drops_with(COPPER_ORE, 0, &mut rng, Ench::NONE.with(crate::ench::SILK_TOUCH, 1)), vec![Stack::new(COPPER_ORE as Id, 1)]);
        // Experience : rien pour les minerais bruts (elle vient du four), 0 ou 1 pour l'or de l'Abime.
        assert!((0..50).all(|_| block_xp(IRON_ORE, 0, &mut rng) == 0 && block_xp(COPPER_ORE, 0, &mut rng) == 0 && block_xp(GOLD_ORE, 0, &mut rng) == 0));
        let xp: Vec<u32> = (0..200).map(|_| block_xp(GOLD_ORE, 2, &mut rng)).collect();
        assert!(xp.contains(&0) && xp.contains(&1) && xp.iter().all(|x| *x <= 1));
        // Outils exiges : pierre pour l'akagane et le fer brut, fer pour l'or brut et les blocs d'or et de diamant,
        // n'importe quelle pioche pour l'or de l'Abime et le charbon.
        let (wood, stone, iron) = (Some(tool_id(PICK, 0)), Some(tool_id(PICK, 1)), Some(tool_id(PICK, 2)));
        assert!(!can_harvest(COPPER_ORE, wood) && can_harvest(COPPER_ORE, stone));
        assert!(!can_harvest(RAW_IRON_BLOCK, wood) && can_harvest(RAW_IRON_BLOCK, stone) && can_harvest(RAW_COPPER_BLOCK, stone));
        for b in [RAW_GOLD_BLOCK, GOLD_BLOCK, DIAMOND_BLOCK] {
            assert!(!can_harvest(b, stone) && can_harvest(b, iron), "bloc {b}");
        }
        assert!(!can_harvest_at(GOLD_ORE, 0, stone) && can_harvest_at(GOLD_ORE, 2, wood) && !can_harvest_at(GOLD_ORE, 2, None));
        assert!(can_harvest(COAL_BLOCK, wood) && !can_harvest(COAL_BLOCK, None));
        // Duretes : 4,5 dans l'ardoise, 3 pour le bloc d'or, 5 pour les autres.
        let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
        assert!(near(hardness_at(COPPER_ORE, 1), 4.5) && near(hardness_at(COPPER_ORE, 0), 3.0) && near(hardness_at(IRON_ORE, 1), 4.5) && near(hardness_at(GOLD_ORE, 2), 3.0));
        assert!(near(hardness(GOLD_BLOCK), 3.0) && near(hardness(DIAMOND_BLOCK), 5.0) && near(hardness(RAW_GOLD_BLOCK), 5.0) && near(hardness(COAL_BLOCK), 5.0));
        // Pioche de pierre sur l'akagane de l'ardoise : 4,5 x 1,5 / 4.
        assert!(near(break_time_at(COPPER_ORE, 1, stone, 0).unwrap(), 4.5 * 1.5 / 4.0));
        for id in [RAW_IRON, RAW_GOLD, RAW_COPPER, COPPER_INGOT, IRON_NUGGET, GOLD_NUGGET, COPPER_NUGGET] {
            assert_eq!(max_stack(id), 64);
            assert!(!name(id).is_empty());
        }
    }

    #[test]
    /// D4b : outils, hoko, armure et bajo d'akagane (cuivre) et d'or, aux chiffres de ToolMaterial, ArmorMaterials
    /// et Items de Minecraft.
    fn copper_and_gold_gear() {
        let mut seen = std::collections::HashSet::new();
        for kind in [PICK, AXE, SHOVEL, SWORD, HOE] {
            for tier in 0..TOOL_TIERS {
                let id = tool_id(kind, tier);
                assert_eq!(tool(id), Some((kind, tier)), "outil {kind} {tier}");
                assert!(seen.insert(icon(id)), "icone partagee : {id}");
                assert!(!name(id).is_empty());
            }
        }
        for id in (COPPER_TOOL_BASE..GOLD_TOOL_BASE + 5).chain(COPPER_ARMOR_BASE..EXTRA_END) {
            assert_eq!(icon(id), t::ITEM_EXTRA + (id - EXTRA_BASE), "l'objet {id} a son icone sur la troisieme page");
        }
        // Durees : akagane 190, or 32 ; armure d'akagane x 11 (121, 176, 165, 143).
        assert_eq!((max_dur(tool_id(PICK, 5)), max_dur(tool_id(SWORD, 6)), max_dur(HOKO_COPPER), max_dur(HOKO_GOLD)), (190, 32, 190, 32));
        assert_eq!((0..4).map(|s| max_dur(armor_id(s, 6))).collect::<Vec<_>>(), vec![121, 176, 165, 143]);
        // L'armure d'akagane : 2, 4, 3, 1 (10 en tout), sans robustesse.
        let suit: Vec<Slot> = (0..4).map(|s| Some(Stack::new(armor_id(s, 6), 1))).collect();
        assert_eq!(defense(&suit), (10.0, 0.0, 0.0));
        for slot in 0..4 {
            assert_eq!(armor(armor_id(slot, 6)), Some((slot, 6)));
            assert_eq!(wear_slot(armor_id(slot, 6)), Some(slot));
        }
        // Coups : katana 5 et 4, hache 9 (0,8) et 7 (1), pioche 3 et 2, pelle 3,5 et 2,5, houe 2 et 1 coups par seconde.
        let w = |kind, tier| weapon(Some(tool_id(kind, tier)));
        assert_eq!((w(SWORD, 5).dmg, w(SWORD, 6).dmg, w(SWORD, 6).speed), (5.0, 4.0, 1.6));
        assert_eq!((w(AXE, 5).dmg, w(AXE, 5).speed, w(AXE, 6).dmg, w(AXE, 6).speed), (9.0, 0.8, 7.0, 1.0));
        assert_eq!((w(PICK, 5).dmg, w(PICK, 6).dmg, w(SHOVEL, 5).dmg, w(SHOVEL, 6).dmg), (3.0, 2.0, 3.5, 2.5));
        assert_eq!((w(HOE, 5).speed, w(HOE, 6).speed, w(HOE, 5).dmg), (2.0, 1.0, 1.0));
        // Minage : l'akagane comme la pierre (le fer, pas le diamant), l'or comme le bois mais a la vitesse 12.
        let (copper, gold) = (Some(tool_id(PICK, 5)), Some(tool_id(PICK, 6)));
        assert!(can_harvest(IRON_ORE, copper) && can_harvest(COPPER_ORE, copper) && !can_harvest(DIAMOND_ORE, copper) && !can_harvest(GOLD_ORE, copper));
        assert!(can_harvest(STONE, gold) && can_harvest(COAL_ORE, gold) && !can_harvest(IRON_ORE, gold) && !can_harvest(COPPER_ORE, gold));
        let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
        assert!(near(break_time(STONE, gold).unwrap(), 1.5 * 1.5 / 12.0) && near(break_time(STONE, copper).unwrap(), 1.5 * 1.5 / 5.0));
        // L'or ne recolte pas le fer : il le casse lentement, comme a mains nues.
        assert!(near(break_time(IRON_ORE, gold).unwrap(), 3.0 * 5.0 / 12.0));
        // Hoko : 1 + 1 pour l'akagane, 1 pour l'or ; leurs cadences de Minecraft.
        assert_eq!((hoko(HOKO_COPPER), hoko(HOKO_GOLD), hoko_id(5), hoko_id(6)), (Some(5), Some(6), HOKO_COPPER, HOKO_GOLD));
        assert_eq!((weapon(Some(HOKO_COPPER)).dmg, weapon(Some(HOKO_GOLD)).dmg), (2.0, 1.0));
        assert!(near(hoko_stats(5).swing, 0.85) && near(hoko_stats(6).mult, 0.7) && hoko_stats(6).damage.ticks == 275);
        // Le bajo d'akagane : 4 points.
        assert_eq!((bajo(BAJO_COPPER), bajo_defense(6)), (Some(6), (4.0, 0.0, 0.0)));
        assert_eq!(max_stack(BAJO_COPPER), 1);
        // Reparation et enchantabilite.
        assert_eq!((repair_item(tool_id(AXE, 5)), repair_item(tool_id(AXE, 6)), repair_item(armor_id(HEAD, 6)), repair_item(HOKO_GOLD)), (Some(COPPER_INGOT), Some(GOLD_INGOT), Some(COPPER_INGOT), Some(GOLD_INGOT)));
        use crate::ench::enchantability;
        assert_eq!((enchantability(tool_id(PICK, 5)), enchantability(tool_id(PICK, 6)), enchantability(armor_id(BODY, 6)), enchantability(HOKO_GOLD)), (13, 22, 8, 22));
    }

    /// D6f : le satsuki et ce qui va avec.
    #[test]
    fn satsuki_leaves_roots_and_bushes() {
        use crate::woods::{SATSUKI_HANA_LEAVES, SATSUKI_LEAVES};
        let mut rng = Rng::new(4);
        let mut seen = std::collections::HashMap::new();
        for _ in 0..20000 {
            for st in drops(SATSUKI_LEAVES, crate::woods::LEAF_WILD, &mut rng).into_iter().chain(drops(SATSUKI_HANA_LEAVES, 0, &mut rng)) {
                *seen.entry(st.id).or_insert(0) += 1;
            }
        }
        // Un buisson cinq fois sur cent, des branches deux fois, jamais de pousse de hinoki ni de pomme.
        let n = |id: Id| seen.get(&id).copied().unwrap_or(0);
        assert!((800..1200).contains(&n(SATSUKI as Id)) && (800..1200).contains(&n(SATSUKI_HANA as Id)), "{seen:?}");
        assert!(n(STICK) > 500 && n(APPLE) == 0 && n(crate::woods::sapling(crate::woods::HINOKI) as Id) == 0);
        assert_eq!(crate::woods::leaves_of(SATSUKI_HANA_LEAVES), Some(crate::woods::HINOKI));
        assert!(crate::woods::is_leaves(SATSUKI_LEAVES) && crate::blocks::foliage(SATSUKI_HANA_LEAVES));
        // Les racines higene : aux ciseaux seulement ; elles pendent sous une face pleine.
        assert!(drops_with(HIGENE, 0, &mut rng, Ench::NONE).is_empty());
        assert_eq!(drops_by(HIGENE, 0, &mut rng, Ench::NONE, Some(SHEARS)), vec![Stack::new(HIGENE as Id, 1)]);
        assert_eq!(support_dir(HIGENE, 0), [0, 1, 0]);
        assert!(support_ok(HIGENE, NE_TSUCHI) && !support_ok(HIGENE, AIR) && replaceable(HIGENE));
        // Le satsuki : sur la terre, la mousse, la terre nebari, l'argile ; pas sur la pierre ; il tombe sans appui.
        assert!([GRASS, MOSS, NE_TSUCHI, NENDO, FARMLAND].iter().all(|b| support_ok(SATSUKI, *b)) && !support_ok(SATSUKI_HANA, STONE));
        assert!(needs_support(SATSUKI) && support_ok(FLOWER, NE_TSUCHI) && crate::kusa::soil(NE_TSUCHI));
        // Le compost : 65 % et 85 % les buissons, 30 % et 50 % les feuillages, 30 % les racines.
        let c = |b: B| compost_chance(b as Id);
        assert_eq!((c(SATSUKI), c(SATSUKI_HANA), c(SATSUKI_LEAVES), c(SATSUKI_HANA_LEAVES), c(HIGENE), c(NE_TSUCHI)), (0.65, 0.85, 0.3, 0.5, 0.3, 0.0));
        assert_eq!(drops(NE_TSUCHI, 0, &mut rng), vec![Stack::new(NE_TSUCHI as Id, 1)]);
        // Le pave et la tige arretent les corps.
        assert_eq!(crate::blocks::shape(SATSUKI), Shape::Bush);
        assert_eq!(crate::blocks::boxes_in(SATSUKI, 0, true, |_, _| (AIR, 0)).len(), 2);
    }
}
