//! Le commerce des villageois, comme celui de Minecraft 26.3 (VillagerProfession, VillagerTrades, MerchantOffer,
//! Villager.restock) :
//! - treize metiers, chacun lie a son poste de travail (un bloc) ; le sans-metier prend le premier poste libre a
//!   48 blocs ; le bon-a-rien ne travaille jamais ;
//! - cinq niveaux (minarai, deshi, shokunin, meijin, oyakata), atteints a 10, 70, 150 et 250 points ; chaque
//!   niveau ajoute deux offres tirees parmi celles de son metier a ce niveau ;
//! - chaque offre a ses usages (12 ou 16, 3 pour les objets enchantes), son experience et son multiplicateur de prix
//!   (0,05, ou 0,2 pour les outils, les armes et les armures) ;
//! - la demande monte quand l'offre s'epuise et redescend sinon ; le prix du premier article suit la demande, la
//!   reputation (voir `price`) et le Heros du village ;
//! - la monnaie est le koban.
use crate::blocks::*;
use crate::items::*;
use serde::{Deserialize, Serialize};

/// Le numero d'un metier : ceux du Japon d'abord, puis, a partir de `registre::PAYS`, ceux des autres pays, autant
/// qu'on veut (voir `metiers`).
pub type Metier = u32;

pub const NONE: Metier = 0;
pub const ARMORER: Metier = 1;
pub const BUTCHER: Metier = 2;
pub const CARTOGRAPHER: Metier = 3;
pub const CLERIC: Metier = 4;
pub const FARMER: Metier = 5;
pub const FISHERMAN: Metier = 6;
pub const FLETCHER: Metier = 7;
pub const LEATHERWORKER: Metier = 8;
pub const LIBRARIAN: Metier = 9;
pub const MASON: Metier = 10;
pub const SHEPHERD: Metier = 11;
pub const TOOLSMITH: Metier = 12;
pub const WEAPONSMITH: Metier = 13;
pub const NITWIT: Metier = 14;
pub const PROFESSIONS: Metier = 15;

/// Le nom d'un metier.
pub fn profession_name(p: Metier) -> &'static str {
    match p {
        ARMORER => "Katchushi",
        BUTCHER => "Hochonin",
        CARTOGRAPHER => "Ezushi",
        CLERIC => "Kannushi",
        FARMER => "Hyakusho",
        FISHERMAN => "Ryoshi",
        FLETCHER => "Yumishi",
        LEATHERWORKER => "Kawashi",
        LIBRARIAN => "Shoshi",
        MASON => "Ishiku",
        SHEPHERD => "Hitsujikai",
        TOOLSMITH => "Kajiya",
        WEAPONSMITH => "Tosho",
        NITWIT => "Bonkura",
        _ => crate::metiers::fiche(p).map_or("Mushoku", |f| f.nom),
    }
}

/// L'allure d'un metier chez le tsukimono, qui n'en a que cinq : le paysan (paysan, berger, boucher), le pecheur
/// (pecheur, tanneur), le forgeron (armurier, outilleur, armurier d'armes, tailleur de pierre), le kannushi
/// (pretre, libraire, arpenteur), le marchand (les autres).
pub fn look(p: Metier) -> u8 {
    match p {
        FARMER | SHEPHERD | BUTCHER => 0,
        FISHERMAN | LEATHERWORKER => 1,
        ARMORER | TOOLSMITH | WEAPONSMITH | MASON => 2,
        CLERIC | LIBRARIAN | CARTOGRAPHER => 3,
        _ => crate::metiers::fiche(p).map_or(4, |f| f.allure),
    }
}

/// Le poste de travail d'un metier (le bloc auquel il se lie).
pub fn job_site(p: Metier) -> Option<B> {
    Some(match p {
        ARMORER => ANVIL,
        BUTCHER => SMOKER,
        CLERIC => YAKUEN,
        FARMER => COMPOSTER,
        FISHERMAN => TARU,
        FLETCHER => YUMISHI,
        LEATHERWORKER => KAMA,
        LIBRARIAN => KENDAI,
        MASON => ISHIKIRI,
        SHEPHERD => LOOM,
        TOOLSMITH => KAJIBA,
        WEAPONSMITH => TOISHI,
        CARTOGRAPHER => crate::ezu::EZUDAI,
        _ => return crate::metiers::fiche(p).map(|f| f.poste),
    })
}

/// Le metier qu'un bloc donne a qui le prend pour poste.
pub fn profession_of_site(b: B) -> Option<Metier> {
    if b >= crate::registre::PAYS {
        return crate::metiers::du_poste(b);
    }
    (ARMORER..=WEAPONSMITH).find(|p| job_site(*p) == Some(b))
}

/// Les points d'experience qu'il faut pour chaque niveau (VillagerData.NEXT_LEVEL_XP_THRESHOLDS).
pub const LEVEL_XP: [u32; 5] = [0, 10, 70, 150, 250];
pub const MAX_LEVEL: u8 = 5;

/// Le nom d'un niveau (1 a 5).
pub fn level_name(level: u8) -> &'static str {
    ["Minarai", "Deshi", "Shokunin", "Meijin", "Oyakata"][(level.clamp(1, 5) - 1) as usize]
}

/// Le nom d'un niveau chez ce metier : les metiers d'un autre pays ont les leurs.
pub fn niveau(p: Metier, level: u8) -> &'static str {
    crate::metiers::nation(p).map_or(level_name(level), |n| n.niveaux[(level.clamp(1, 5) - 1) as usize])
}

/// Un metier qui commerce : ni le sans-metier, ni le bon-a-rien.
pub fn commerce(p: Metier) -> bool {
    (ARMORER..=WEAPONSMITH).contains(&p) || crate::metiers::fiche(p).is_some()
}

/// La monnaie de ce metier : celle de son pays.
pub fn monnaie(p: Metier) -> Id {
    crate::metiers::nation(p).map_or(KOBAN, |n| n.monnaie)
}

/// Le niveau atteint avec `xp` points.
pub fn level_for(xp: u32) -> u8 {
    LEVEL_XP.iter().rposition(|t| xp >= *t).unwrap_or(0) as u8 + 1
}

/// Une offre d'un villageois : ce qu'il demande (un ou deux articles), ce qu'il donne, et son etat.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Offer {
    pub cost: Stack,
    pub cost2: Option<Stack>,
    pub out: Stack,
    /// Fois ou elle a servi depuis le dernier reassort, et le plafond.
    pub uses: u8,
    pub max_uses: u8,
    /// Ce qu'elle rapporte au villageois.
    pub xp: u8,
    pub mult: f32,
    /// La demande (MerchantOffer.demand).
    pub demand: i32,
}

impl Offer {
    pub fn sold_out(&self) -> bool {
        self.uses >= self.max_uses
    }

    /// Le prix du premier article (MerchantOffer.getCostA) : `rep` la reputation du joueur aupres du villageois,
    /// `hero` le niveau de son Heros du village (0 : aucun).
    pub fn price(&self, rep: i32, hero: u8) -> u8 {
        let base = self.cost.n as i32;
        let demand = ((base as f32 * self.demand as f32 * self.mult).floor() as i32).max(0);
        let mut special = -((rep as f32 * self.mult).floor() as i32);
        if hero > 0 {
            let k = 0.3 + 0.0625 * (hero as f32 - 1.0);
            special -= ((k * base as f32).floor() as i32).max(1);
        }
        (base + demand + special).clamp(1, max_stack(self.cost.id) as i32) as u8
    }

    /// Le meme prix quand le grain vaut `cours` fois son prix d'une annee ordinaire : l'habitant paie un koban pour d'autant
    /// moins de grain, et vend son pain d'autant plus cher. Ce qui n'est pas du grain ne bouge pas.
    pub fn price_au_cours(&self, rep: i32, hero: u8, cours: f64) -> u8 {
        let p = self.price(rep, hero) as f64;
        let k = match (crate::aliments::cereale(self.cost.id), crate::aliments::cereale(self.out.id)) {
            (true, false) => 1.0 / cours,
            (false, true) => cours,
            _ => return p as u8,
        };
        (p * k).round().clamp(1.0, max_stack(self.cost.id) as f64) as u8
    }

    /// Le reassort : la demande suit ce qui a ete pris, les usages repartent a zero (MerchantOffer.updateDemand,
    /// resetUses).
    pub fn restock(&mut self) {
        self.demand += self.uses as i32 - (self.max_uses as i32 - self.uses as i32);
        self.uses = 0;
    }
}

/// Une offre telle que le joueur la voit : le prix du jour (et celui d'origine, barre s'il differe), epuisee ou
/// non.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shown {
    pub cost: Stack,
    pub cost2: Option<Stack>,
    pub out: Stack,
    pub base: u8,
    pub sold_out: bool,
}

/// Ce qu'une offre de la table donne, avant tirage.
#[derive(Clone, Copy, Debug)]
pub enum Gen {
    /// `n` d'un article contre un koban.
    Buy(Id, u8),
    /// L'un de ces articles au hasard, `n` contre un koban.
    BuyOne(Pick, u8),
    /// `n` d'un article pour `price` koban.
    Sell(u8, Id, u8),
    /// L'un de ces articles au hasard, `n` pour `price` koban.
    SellOne(u8, Pick, u8),
    /// `price` koban et `n` d'un article, contre `k` d'un autre (cuire du poisson, tailler du silex...).
    Swap(u8, Id, u8, Id, u8),
    /// Un objet enchante (EnchantedItemForEmeralds) : son prix de base, plus le niveau de l'enchantement (5 a 19).
    Enchanted(u8, Id),
    /// Un makimono enchante, contre un livre et des koban (EnchantBookForEmeralds).
    Book,
    /// Des ya enduites : `price` koban et `n` ya, contre `n` ya enduites d'un remede au hasard.
    Tipped(u8, u8),
    /// Une piece de cuir teinte (DyedArmorForEmeralds) : d'une a trois teintures au hasard.
    Dyed(u8, Id),
    /// `n` d'un article contre `price` koban (ce que rachete le gyoshonin).
    Pay(Id, u8, u8),
    /// Un remede pour `price` koban.
    Brew(u8, u16),
    /// G7 : un ezu d'explorateur de ce genre, pour `price` koban et un hōi-ban (le cartographe).
    Map(u8, u8),
    /// G22 : une ayashii-jiru pour `price` koban, a l'effet tire parmi ceux du fermier (SetStewEffectFunction).
    Stew(u8),
}

/// G22 : les effets de la soupe du fermier et leur duree en ticks (secondes x 20, la satiete instantanee).
pub const STEW_EFFECTS: [(crate::effects::Kind, u32); 6] = [
    (crate::effects::NIGHT_VISION, 100),
    (crate::effects::JUMP_BOOST, 160),
    (crate::effects::WEAKNESS, 140),
    (crate::effects::BLINDNESS, 120),
    (crate::effects::POISON, 280),
    (crate::effects::SATURATION, 7),
];

/// Le type d'un villageois, selon le pays ou il nait (VillagerType.byBiome) : il decide des cartes que vend le
/// cartographe.
pub const VT_PLAINS: u8 = 0;
pub const VT_DESERT: u8 = 1;
pub const VT_JUNGLE: u8 = 2;
pub const VT_SAVANNA: u8 = 3;
pub const VT_SNOW: u8 = 4;
pub const VT_SWAMP: u8 = 5;
pub const VT_TAIGA: u8 = 6;

pub fn villager_type(p: crate::pays::Pays) -> u8 {
    use crate::pays::Pays::*;
    match p {
        Desert | Badlands | ErodedBadlands | WoodedBadlands => VT_DESERT,
        Jungle | SparseJungle | BambooJungle => VT_JUNGLE,
        Savanna | SavannaPlateau | WindsweptSavanna => VT_SAVANNA,
        SnowyPlains | IceSpikes | SnowyTaiga | Grove | SnowySlopes | FrozenPeaks | JaggedPeaks | FrozenRiver | SnowyBeach | FrozenOcean | DeepFrozenOcean => VT_SNOW,
        Swamp | MangroveSwamp => VT_SWAMP,
        Taiga | OldGrowthPineTaiga | OldGrowthSpruceTaiga | WindsweptHills | WindsweptGravellyHills | WindsweptForest => VT_TAIGA,
        _ => VT_PLAINS,
    }
}

/// Les cartes d'explorateur du cartographe a ce niveau, selon son type (les `merchant_predicate` de Minecraft).
fn cartographer_maps(level: u8, vtype: u8) -> Vec<Deal> {
    use crate::ezu as z;
    let map = |kind: u8, price: u8, xp: u8| g(Gen::Map(price, kind), 12, xp);
    match level {
        2 => [
            (z::JUNGLE, &[VT_SWAMP, VT_SAVANNA, VT_DESERT][..]),
            (z::SWAMP, &[VT_TAIGA, VT_SNOW, VT_JUNGLE][..]),
            (z::VILLAGE_DESERT, &[VT_SAVANNA, VT_JUNGLE][..]),
            (z::VILLAGE_PLAINS, &[VT_TAIGA, VT_SNOW, VT_SAVANNA, VT_DESERT][..]),
            (z::VILLAGE_SAVANNA, &[VT_PLAINS, VT_JUNGLE, VT_DESERT][..]),
            (z::VILLAGE_SNOWY, &[VT_TAIGA, VT_SWAMP][..]),
            (z::VILLAGE_TAIGA, &[VT_SWAMP, VT_SNOW, VT_PLAINS][..]),
        ]
        .into_iter()
        .filter(|(_, types)| types.contains(&vtype))
        .map(|(kind, _)| map(kind, 8, 5))
        .collect(),
        3 => vec![map(z::TRIAL, 12, 10), map(z::MONUMENT, 13, 10)],
        // G22 : les bannieres du cartographe, aux couleurs du pays du marchand (createCartographerBannerSell).
        4 => {
            use crate::dyes::*;
            [
                (WHITE, &[VT_SNOW, VT_PLAINS][..]),
                (ORANGE, &[VT_SAVANNA, VT_DESERT][..]),
                (MAGENTA, &[VT_SAVANNA][..]),
                (BLUE, &[VT_SNOW, VT_TAIGA][..]),
                (LIGHT_BLUE, &[VT_SNOW, VT_SWAMP][..]),
                (YELLOW, &[VT_PLAINS, VT_JUNGLE][..]),
                (LIME, &[VT_DESERT, VT_TAIGA][..]),
                (PINK, &[VT_TAIGA, VT_PLAINS][..]),
                (GRAY, &[VT_DESERT][..]),
                (CYAN, &[VT_DESERT, VT_SNOW][..]),
                (PURPLE, &[VT_TAIGA, VT_SWAMP][..]),
                (BROWN, &[VT_PLAINS, VT_JUNGLE][..]),
                (GREEN, &[VT_DESERT, VT_SAVANNA, VT_JUNGLE][..]),
                (RED, &[VT_SNOW, VT_SAVANNA][..]),
                (BLACK, &[VT_SWAMP][..]),
            ]
            .into_iter()
            .filter(|(_, types)| types.contains(&vtype))
            .map(|(c, _)| d(Gen::Sell(2, banner(c) as Id, 1), 12, 15))
            .collect()
        }
        5 => vec![map(z::MANSION, 14, 30)],
        _ => Vec::new(),
    }
}

/// Une ligne de la table : ce qu'elle donne, ses usages, son experience, son multiplicateur.
#[derive(Clone, Copy, Debug)]
pub struct Deal {
    pub gen: Gen,
    pub uses: u8,
    pub xp: u8,
    pub mult: f32,
}

pub(crate) const fn d(gen: Gen, uses: u8, xp: u8) -> Deal {
    Deal { gen, uses, xp, mult: 0.05 }
}
pub(crate) const fn g(gen: Gen, uses: u8, xp: u8) -> Deal {
    Deal { gen, uses, xp, mult: 0.2 }
}

/// Un choix au hasard parmi plusieurs articles.
#[derive(Clone, Copy, Debug)]
pub enum Pick {
    /// Ces couleurs d'une forme teinte (`dyes`).
    Colors(u8, &'static [u8]),
    /// Toutes les couleurs d'une forme teinte.
    AnyColor(u8),
    /// Ces teintures.
    Dyes(&'static [u8]),
    /// Le bloc plein de ces familles de pierre (`ishi`).
    Stones(&'static [usize]),
}

impl Pick {
    fn list(self) -> Vec<Id> {
        use crate::dyes;
        match self {
            Pick::Colors(form, cs) => cs.iter().map(|c| dyes::id(form, *c) as Id).collect(),
            Pick::AnyColor(form) => (0..16).map(|c| dyes::id(form, c) as Id).collect(),
            Pick::Dyes(cs) => cs.iter().map(|c| dyes::dye(*c)).collect(),
            Pick::Stones(fams) => fams.iter().map(|f| crate::ishi::block(*f) as Id).collect(),
        }
    }
}

const WOOL_PICK: Pick = Pick::Colors(crate::dyes::WOOL_FORM, &[0, 12, 15, 7]);
// Personne n'achete du noir : un sac de charbon broye en donne plus de cent pots.
pub(crate) const DYES_A: Pick = Pick::Dyes(&[7, 5, 3, 0]);
pub(crate) const DYES_J: Pick = Pick::Dyes(&[4, 8, 1, 14, 6]);
pub(crate) const DYES_E: Pick = Pick::Dyes(&[12, 10, 11, 13, 2, 9]);
pub(crate) const ANY_WOOL: Pick = Pick::AnyColor(crate::dyes::WOOL_FORM);
const ANY_CARPET: Pick = Pick::AnyColor(crate::dyes::CARPET_FORM);
const ANY_FUTON: Pick = Pick::AnyColor(crate::dyes::FUTON_FORM);
pub(crate) const ANY_BANNER: Pick = Pick::AnyColor(crate::dyes::BANNER_FORM);
const ANY_TERRACOTTA: Pick = Pick::AnyColor(crate::dyes::TERRACOTTA_FORM);
const ANY_GLAZED: Pick = Pick::AnyColor(crate::dyes::GLAZED_FORM);
const STONES: Pick = Pick::Stones(&[crate::ishi::MIKAGE, crate::ishi::SENRYOKU, crate::ishi::ANZAN]);
const POLISHED: Pick = Pick::Stones(&[crate::ishi::MIKAGE_POLI, crate::ishi::SENRYOKU_POLI, crate::ishi::ANZAN_POLI]);

pub(crate) const fn tool(kind: u8, tier: u8) -> Id {
    TOOL_BASE + kind as Id * 4 + tier as Id
}
pub(crate) const fn worn(slot: u8, tier: u8) -> Id {
    ARMOR_BASE + tier as Id * 4 + slot as Id
}
const fn kusari(slot: u8) -> Id {
    KUSARI_BASE + slot as Id
}

/// Les offres possibles d'un metier a un niveau (1 a 5), dans l'ordre de Minecraft. Les articles qui n'existent
/// pas encore (la carte, la boussole, l'horloge, le gateau, le quartz, le tableau, l'etiquette, l'arbalete) sont
/// laisses de cote : voir docs/monde.md.
pub fn deals(p: Metier, level: u8) -> Vec<Deal> {
    use Gen::*;
    if let Some(f) = crate::metiers::fiche(p) {
        return (f.offres)(level);
    }
    match (p, level) {
        (FARMER, 1) => vec![d(Buy(WHEAT_ITEM, 20), 16, 2), d(Buy(SOY_BEANS, 26), 16, 2), d(Buy(CARROT_ITEM, 22), 16, 2), d(Buy(KABU_ITEM, 15), 16, 2), d(Sell(1, BREAD, 6), 16, 1)],
        (FARMER, 2) => vec![d(Buy(KABOCHA as Id, 6), 12, 10), d(Sell(1, KABOCHA_PAI, 4), 12, 5), d(Sell(1, APPLE, 4), 16, 5)],
        (FARMER, 3) => vec![d(Sell(3, KUKKI, 18), 12, 10), d(Buy(SUIKA as Id, 4), 12, 20)],
        (FARMER, 4) => vec![d(Sell(3, crate::kagami::KAGAMI as Id, 1), 12, 15), d(Stew(1), 12, 15)],
        (FARMER, 5) => vec![d(Sell(3, GOLDEN_DAIKON, 3), 12, 30), d(Sell(4, GOLDEN_KABOCHA, 3), 12, 30)],

        (FISHERMAN, 1) => vec![d(Buy(STRING, 20), 16, 2), d(Buy(COAL, 10), 16, 2), d(Swap(1, RAW_FISH, 6, COOKED_SABA, 6), 16, 1), d(Sell(3, SABA_BUCKET, 1), 16, 1)],
        (FISHERMAN, 2) => vec![d(Buy(RAW_FISH, 15), 16, 10), d(Swap(1, RAW_SAKE, 6, COOKED_FISH, 6), 16, 5), d(Sell(2, IRORI as Id, 1), 12, 5)],
        (FISHERMAN, 3) => vec![d(Buy(RAW_SAKE, 13), 16, 20), g(Enchanted(3, FISHING_ROD), 3, 10)],
        (FISHERMAN, 4) => vec![d(Buy(NETTAIGYO, 6), 12, 30)],
        (FISHERMAN, 5) => vec![d(Buy(FUGU, 4), 12, 30), d(Buy(FUNE, 1), 12, 30)],

        (SHEPHERD, 1) => vec![d(BuyOne(WOOL_PICK, 18), 16, 2), d(Sell(2, SHEARS, 1), 12, 1)],
        (SHEPHERD, 2) => vec![d(BuyOne(DYES_A, 12), 16, 10), d(SellOne(1, ANY_WOOL, 1), 16, 5), d(SellOne(1, ANY_CARPET, 4), 16, 5)],
        (SHEPHERD, 3) => vec![d(BuyOne(DYES_J, 12), 16, 20), d(SellOne(3, ANY_FUTON, 1), 12, 10)],
        (SHEPHERD, 4) => vec![d(BuyOne(DYES_E, 12), 16, 30), d(SellOne(3, ANY_BANNER, 1), 12, 15)],
        (SHEPHERD, 5) => vec![d(Sell(2, crate::kakejiku::KAKEJIKU as Id, 3), 12, 30)],

        // Du bois en grume : au kilo, une planche donne des centaines de batons, et trente-deux batons pour un koban videraient sa caisse.
        (FLETCHER, 1) => vec![d(Buy(LOG as Id, 16), 16, 2), d(Sell(1, ARROW, 16), 12, 1), d(Swap(1, GRAVEL as Id, 10, FLINT, 10), 12, 1)],
        (FLETCHER, 2) => vec![d(Buy(FLINT, 26), 12, 10), d(Sell(2, YUMI, 1), 12, 5)],
        (FLETCHER, 3) => vec![d(Buy(STRING, 14), 16, 20), d(Sell(3, DOKYU, 1), 12, 10)],
        (FLETCHER, 4) => vec![d(Buy(FEATHER, 24), 16, 30), d(Enchanted(2, YUMI), 3, 15)],
        (FLETCHER, 5) => vec![d(Buy(HOOK as Id, 8), 12, 30), d(Enchanted(3, DOKYU), 3, 15), d(Tipped(2, 5), 12, 30)],

        (LIBRARIAN, 1) => vec![d(Buy(WASHI, 24), 16, 2), g(Book, 12, 1), d(Sell(9, BOOKSHELF as Id, 1), 12, 1)],
        (LIBRARIAN, 2) => vec![d(Buy(BOOK, 4), 12, 10), g(Book, 12, 5), d(Sell(1, LANTERN as Id, 1), 12, 5)],
        // Des plumes a tailler, un parchemin, des yeux : ni l'encre, ni le verre, que l'atelier tire au kilo d'un seul bloc.
        (LIBRARIAN, 3) => vec![d(Buy(FEATHER, 24), 12, 20), g(Book, 12, 10), d(Sell(1, GLASS as Id, 4), 12, 10)],
        (LIBRARIAN, 4) => vec![d(Buy(WRITABLE_BOOK, 2), 12, 30), g(Book, 12, 15), d(Sell(5, WADOKEI, 1), 12, 15), d(Sell(4, HOIBAN, 1), 12, 15)],
        (LIBRARIAN, 5) => vec![d(Sell(3, crate::dyes::candle(crate::dyes::YELLOW) as Id, 1), 12, 30), d(Sell(3, crate::dyes::candle(crate::dyes::RED) as Id, 1), 12, 30)],

        (CARTOGRAPHER, 1) => vec![d(Buy(WASHI, 24), 16, 2), d(Sell(7, EZU_SHIRO, 1), 12, 1)],
        (CARTOGRAPHER, 2) => vec![d(Buy(LEATHER, 6), 16, 10)],
        (CARTOGRAPHER, 3) => vec![d(Buy(HOIBAN, 1), 12, 20)],
        (CARTOGRAPHER, 4) => vec![d(Sell(7, crate::tokonoma::TOKONOMA as Id, 1), 12, 15)],
        (CARTOGRAPHER, 5) => crate::nobori::katagami_of(crate::nobori::GLOBE).map(|k| d(Sell(8, k, 1), 12, 30)).into_iter().collect(),

        (CLERIC, 1) => vec![d(Buy(ROTTEN, 32), 16, 2), d(Sell(1, VOLT_DUST, 2), 12, 1)],
        (CLERIC, 2) => vec![d(Buy(GOLD_INGOT, 3), 12, 10), d(Sell(1, GUNJO, 1), 12, 5)],
        (CLERIC, 3) => vec![d(Buy(USAGI_FOOT, 2), 12, 20), d(Sell(4, ONIBI as Id, 1), 12, 10)],
        (CLERIC, 4) => vec![d(Buy(UMIGAME_UROKO, 4), 12, 30), d(Buy(SPIDER_EYE, 9), 12, 30), d(Sell(5, PEARL, 1), 12, 15)],
        (CLERIC, 5) => vec![d(Buy(REISHI as Id, 22), 12, 30), d(Sell(3, XP_BOTTLE, 1), 12, 30)],

        (ARMORER, 1) => vec![d(Buy(COAL, 15), 16, 2), g(Sell(5, worn(HEAD, 2), 1), 12, 1), g(Sell(9, worn(BODY, 2), 1), 12, 1), g(Sell(7, worn(LEGS, 2), 1), 12, 1), g(Sell(4, worn(FEET, 2), 1), 12, 1)],
        (ARMORER, 2) => vec![d(Buy(IRON_INGOT, 4), 12, 10), g(Sell(36, BONSHO as Id, 1), 12, 5), g(Sell(3, kusari(LEGS), 1), 12, 5), g(Sell(1, kusari(FEET), 1), 12, 5)],
        (ARMORER, 3) => vec![d(Buy(LAVA_BUCKET, 1), 12, 20), d(Buy(DIAMOND, 1), 12, 20), g(Sell(1, kusari(HEAD), 1), 12, 10), g(Sell(4, kusari(BODY), 1), 12, 10), g(Sell(5, SHIELD, 1), 12, 10)],
        (ARMORER, 4) => vec![g(Enchanted(14, worn(LEGS, 4)), 3, 15), g(Enchanted(8, worn(FEET, 4)), 3, 15)],
        (ARMORER, 5) => vec![g(Enchanted(8, worn(HEAD, 4)), 3, 30), g(Enchanted(16, worn(BODY, 4)), 3, 30)],

        (BUTCHER, 1) => vec![d(Buy(RAW_BIRD, 14), 16, 2), d(Buy(RAW_USAGI, 4), 16, 2), d(Buy(RAW_MEAT, 7), 16, 2), d(Sell(1, NABE, 1), 12, 1)],
        (BUTCHER, 2) => vec![d(Buy(COAL, 15), 16, 2), d(Sell(1, COOKED_MEAT, 5), 16, 5), d(Sell(1, YAKITORI, 8), 16, 5)],
        (BUTCHER, 3) => vec![d(Buy(RAW_MUTTON, 7), 16, 20), d(Buy(RAW_MEAT, 10), 16, 20)],
        (BUTCHER, 4) => vec![d(Buy(NORI_BLOCK as Id, 10), 12, 30)],
        (BUTCHER, 5) => vec![d(Buy(KOKEMOMO_MI, 10), 12, 30)],

        (LEATHERWORKER, 1) => vec![d(Buy(LEATHER, 6), 16, 2), g(Dyed(3, worn(LEGS, 0)), 12, 1), g(Dyed(7, worn(BODY, 0)), 12, 1)],
        (LEATHERWORKER, 2) => vec![d(Buy(FLINT, 26), 12, 10), g(Dyed(5, worn(HEAD, 0)), 12, 5), g(Dyed(4, worn(FEET, 0)), 12, 5)],
        (LEATHERWORKER, 3) => vec![d(Buy(USAGI_HIDE, 9), 12, 20), g(Dyed(7, worn(BODY, 0)), 12, 10)],
        (LEATHERWORKER, 4) => vec![d(Buy(UMIGAME_UROKO, 4), 12, 30), g(Dyed(6, BAJO_LEATHER), 12, 15)],
        (LEATHERWORKER, 5) => vec![g(Sell(6, SADDLE, 1), 12, 30), g(Dyed(5, worn(HEAD, 0)), 12, 30)],

        (MASON, 1) => vec![d(Buy(NENDO_BALL, 10), 16, 2), d(Sell(1, KAWARA_HEN, 10), 16, 1)],
        (MASON, 2) => vec![d(Buy(STONE as Id, 20), 16, 10), d(SellOne(1, Pick::Stones(&[crate::ishi::ISHIGAKI_SCULPTE]), 4), 16, 5)],
        (MASON, 3) => vec![d(BuyOne(STONES, 16), 16, 20), d(SellOne(1, POLISHED, 4), 16, 10), d(Sell(1, crate::shonyu::SHONYU as Id, 4), 16, 10)],
        (MASON, 4) => vec![d(Buy(crate::yomi::SEKIEI, 12), 12, 30), d(SellOne(1, ANY_TERRACOTTA, 1), 12, 15), d(SellOne(1, ANY_GLAZED, 1), 12, 15)],
        (MASON, 5) => vec![d(Sell(1, crate::ishi::block(crate::ishi::SEKIEI_PILIER) as Id, 1), 12, 30), d(Sell(1, crate::ishi::block(crate::ishi::SEKIEI) as Id, 1), 12, 30)],

        (TOOLSMITH, 1) => vec![d(Buy(COAL, 15), 16, 2), g(Sell(1, tool(AXE, 1), 1), 12, 1), g(Sell(1, tool(SHOVEL, 1), 1), 12, 1), g(Sell(1, tool(PICK, 1), 1), 12, 1), g(Sell(1, tool(HOE, 1), 1), 12, 1)],
        (TOOLSMITH, 2) => vec![d(Buy(IRON_INGOT, 4), 12, 10), g(Sell(36, BONSHO as Id, 1), 12, 5)],
        (TOOLSMITH, 3) => vec![d(Buy(FLINT, 30), 12, 20), g(Enchanted(1, tool(AXE, 2)), 3, 10), g(Enchanted(2, tool(SHOVEL, 2)), 3, 10), g(Enchanted(3, tool(PICK, 2)), 3, 10), g(Sell(4, tool(HOE, 3), 1), 3, 10)],
        (TOOLSMITH, 4) => vec![d(Buy(DIAMOND, 1), 12, 30), g(Enchanted(12, tool(AXE, 3)), 3, 15), g(Enchanted(5, tool(SHOVEL, 3)), 3, 15)],
        (TOOLSMITH, 5) => vec![g(Enchanted(13, tool(PICK, 3)), 3, 30)],

        (WEAPONSMITH, 1) => vec![d(Buy(COAL, 15), 16, 2), g(Sell(3, tool(AXE, 2), 1), 12, 1), g(Enchanted(2, tool(SWORD, 2)), 12, 1)],
        (WEAPONSMITH, 2) => vec![d(Buy(IRON_INGOT, 4), 12, 10), g(Sell(36, BONSHO as Id, 1), 12, 5)],
        (WEAPONSMITH, 3) => vec![d(Buy(FLINT, 24), 12, 20)],
        (WEAPONSMITH, 4) => vec![d(Buy(DIAMOND, 1), 12, 30), g(Enchanted(12, tool(AXE, 3)), 3, 15)],
        (WEAPONSMITH, 5) => vec![g(Enchanted(8, tool(SWORD, 3)), 3, 30)],
        _ => vec![],
    }
}

/// Un petit generateur pour tirer les offres (le villageois garde la graine qu'on lui donne).
struct Dice(u64);
impl Dice {
    fn below(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) as u32) % n.max(1)
    }
}

/// Tire une offre concrete d'une ligne de la table.
pub fn roll(deal: &Deal, seed: u64) -> Offer {
    roll_en(deal, seed, KOBAN)
}

/// De meme, payee dans cette monnaie (« koban », dans la table, veut dire la monnaie du metier).
pub fn roll_en(deal: &Deal, seed: u64, monnaie: Id) -> Offer {
    use Gen::*;
    let mut dice = Dice(seed ^ 0x9E37_79B9_7F4A_7C15);
    let st = |id: Id, n: u8| Stack::new(id, n.min(max_stack(id)));
    let koban = |n: u8| Stack::new(monnaie, n);
    let (cost, cost2, out) = match deal.gen {
        Buy(id, n) => (st(id, n), None, koban(1)),
        BuyOne(pick, n) => {
            let list = pick.list();
            (st(list[dice.below(list.len() as u32) as usize], n), None, koban(1))
        }
        Sell(price, id, n) => (koban(price), None, st(id, n)),
        SellOne(price, pick, n) => {
            let list = pick.list();
            (koban(price), None, st(list[dice.below(list.len() as u32) as usize], n))
        }
        Swap(price, id, n, out, k) => (koban(price), Some(st(id, n)), st(out, k)),
        Enchanted(base, id) => {
            let level = 5 + dice.below(15);
            let ench = crate::ench::traded(id, level, dice.0);
            let mut s = Stack::new(id, 1);
            s.ench = ench;
            (koban((base as u32 + level).min(64) as u8), None, s)
        }
        Book => {
            let (e, level) = crate::ench::tradeable_book(dice.0);
            let lvl = level as u32;
            let mut price = 2 + dice.below(5 + lvl * 10) + 3 * lvl;
            if crate::ench::is_treasure(e) {
                price *= 2;
            }
            let mut s = Stack::new(MAKIMONO, 1);
            s.ench = crate::ench::Ench::NONE.with(e, level);
            (koban(price.min(64) as u8), Some(Stack::new(BOOK, 1)), s)
        }
        Tipped(price, n) => {
            let pool: Vec<u16> = (crate::potion::NIGHT_VISION..crate::potion::COUNT).filter(|p| *p != crate::potion::LUCK).collect();
            let potion = pool[dice.below(pool.len() as u32) as usize];
            (koban(price), Some(Stack::new(ARROW, n)), Stack { n, ..crate::potion::stack(TIPPED_ARROW, potion) })
        }
        Dyed(price, id) => {
            // Une a trois teintures au hasard (set_random_dyes : 1 + binomiale(2 ; 0,75)).
            let n = 1 + (dice.below(4) < 3) as usize + (dice.below(4) < 3) as usize;
            let dyes: Vec<u8> = (0..n).map(|_| dice.below(16) as u8).collect();
            (koban(price), None, crate::somekawa::with_color(st(id, 1), crate::somekawa::mix(None, &dyes)))
        }
        Pay(id, n, price) => (st(id, n), None, koban(price)),
        Brew(price, potion) => (koban(price), None, crate::potion::stack(POTION, potion)),
        Map(price, kind) => (koban(price), Some(Stack::new(HOIBAN, 1)), crate::ezu::explorer(kind)),
        Stew(price) => {
            let (k, t) = STEW_EFFECTS[dice.below(STEW_EFFECTS.len() as u32) as usize];
            (koban(price), None, Stack { art: (k as u64 + 1) | (t as u64) << 8, ..Stack::new(AYASHI_JIRU, 1) })
        }
    };
    let out = if max_dur(out.id) > 0 && out.dur == 0 { Stack { dur: max_dur(out.id), ..out } } else { out };
    Offer { cost, cost2, out, uses: 0, max_uses: deal.uses, xp: deal.xp, mult: deal.mult, demand: 0 }
}

/// Les deux offres qu'un villageois de ce metier gagne en atteignant `level` (VillagerTrades : deux au hasard
/// parmi celles du niveau, toutes s'il n'y en a pas plus).
pub fn new_offers(p: Metier, level: u8, seed: u64) -> Vec<Offer> {
    new_offers_of(p, level, seed, VT_PLAINS)
}

/// De meme, pour un villageois de ce type (`villager_type`).
pub fn new_offers_of(p: Metier, level: u8, seed: u64, vtype: u8) -> Vec<Offer> {
    let mut pool = deals(p, level);
    if p == CARTOGRAPHER {
        pool.extend(cartographer_maps(level, vtype));
    }
    let mut dice = Dice(seed.wrapping_add((level as u64).wrapping_mul(0x5851_F42D_4C95_7F2D)));
    let mut out = Vec::new();
    while out.len() < 2 && !pool.is_empty() {
        let k = dice.below(pool.len() as u32) as usize;
        let deal = pool.remove(k);
        out.push(roll_en(&deal, dice.0 ^ k as u64, monnaie(p)));
    }
    out.iter_mut().for_each(par_charretee);
    out
}

/// Le plus qu'un marchand prend d'un coup de ce qu'aucun sac ne porte : une charretee (kg).
const CHARRETEE: f64 = 500.0;
/// Une offre qui demande des tonnes n'en demande qu'une charretee.
pub fn par_charretee(o: &mut Offer) {
    for s in [Some(&mut o.cost), o.cost2.as_mut()].into_iter().flatten().filter(|s| crate::portage::lourd(s)) {
        s.n = s.n.min((CHARRETEE / crate::pesee::kilos(&Stack { n: 1, ..*s }).max(1.0)).clamp(1.0, 64.0) as u8);
    }
}
/// Les trois reserves du gyoshonin, le marchand ambulant (WanderingTrader, VillagerTrades.WANDERING_TRADER_TRADES) :
/// ce qu'il rachete, ses articles rares, ses articles ordinaires ; il tire deux offres des deux premieres et cinq de
/// la troisieme, chacune avec sa reserve (ses usages), sans experience ni reassort.
pub fn trader_pools() -> [Vec<Deal>; 3] {
    use crate::{dyes, flowers, woods};
    use Gen::*;
    let t = |gen: Gen, uses: u8| Deal { gen, uses, xp: 1, mult: 0.05 };
    let buys = vec![
        t(Pay(WARA as Id, 1, 1), 2),
        t(Pay(ROAST_KABOCHA, 4, 1), 2),
        t(Pay(MILK_BUCKET, 1, 2), 2),
        t(Pay(WATER_BUCKET, 1, 2), 2),
        t(Pay(FERMENTED_EYE, 1, 3), 2),
        // G9 : la fiole d'eau, un koban, deux fois (water_bottle_emerald).
        t(Pay(POTION, 1, 1), 2),
    ];
    // G9 : la glace tassee (un koban) et la glace bleue (six), six fois ; trois humus fuyodo pour trois koban.
    let mut rare = vec![
        t(Sell(1, crate::kori::ASSHUKU as Id, 1), 6),
        t(Sell(6, crate::kori::AOGORI as Id, 1), 6),
        t(Sell(3, crate::blocks::FUYODO as Id, 3), 6), t(Sell(1, SPORE, 4), 2), t(Brew(5, crate::potion::LONG_INVISIBILITY), 1), t(Enchanted(1, tool(PICK, 2)), 1)];
    rare.extend((0..woods::COUNT).map(|e| t(Sell(1, woods::id(woods::LOG, e) as Id, 8), 4)));
    let mut common = vec![
        t(Sell(1, WARABI as Id, 1), 12),
        t(Sell(1, SATOKIBI as Id, 1), 8),
        t(Sell(1, KABOCHA as Id, 1), 4),
        t(Sell(1, FLOWER as Id, 1), 12),
    ];
    // Les fleurs de la plage (sans le gekka bijin ferme, ni le kuro-higanbana, ni le kagaribibana, que Minecraft ne vend
    // pas) : 7 pour le suzuran et le gekka bijin, 8 pour la kakitsubata ; la tanpopo doree coute deux koban (G23).
    for i in (0..flowers::COUNT - 1).filter(|&i| flowers::START + i as B != flowers::KURO_HIGANBANA && flowers::START + i as B != flowers::KAGARIBIBANA) {
        let uses = match i {
            11 | 14 => 7,
            2 => 8,
            _ => 12,
        };
        let cost = if flowers::START + i as B == flowers::KIN_TANPOPO { 2 } else { 1 };
        common.push(t(Sell(cost, flowers::START + i as B, 1), uses));
    }
    for seed in [SEEDS, KABU_SEEDS, KABOCHA_SEEDS, SUIKA_SEEDS] {
        common.push(t(Sell(1, seed, 1), 12));
    }
    common.extend((0..dyes::COUNT).map(|c| t(Sell(1, dyes::dye(c), 3), 12)));
    common.extend([
        t(Sell(1, TSUTA as Id, 3), 4),
        t(Sell(1, SHIITAKE as Id, 3), 4),
        t(Sell(1, BENITENGU as Id, 3), 4),
        t(Sell(1, LOTUS as Id, 5), 2),
        t(Sell(1, SAND as Id, 8), 8),
        t(Sell(1, AKASUNA as Id, 4), 6),
        t(Sell(1, STALACTITE as Id, 2), 5),
        t(Sell(1, NE_TSUCHI as Id, 2), 5),
        t(Sell(1, MOSS as Id, 2), 5),
        // G23 : le kombu et le cactus coutent trois koban piece (emerald_kelp, emerald_cactus).
        t(Sell(3, KOMBU as Id, 1), 12),
        t(Sell(3, CACTUS as Id, 1), 8),
        t(Sell(3, NETTAIGYO_BUCKET, 1), 4),
        t(Sell(3, FUGU_BUCKET, 1), 4),
        // Lot V7 : la pousse de mikan et les graines de kuzu.
        t(Sell(5, crate::woods::sapling(crate::woods::MIKAN) as Id, 1), 5),
        t(Sell(2, crate::apport::GRAINES_KUZU, 1), 6),
    ]);
    common.extend((0..woods::COUNT).map(|e| t(Sell(5, woods::id(woods::SAPLING, e) as Id, 1), 8)));
    // G7 : la nafuda, une pour un koban, cinq fois (emerald_name_tag).
    common.push(t(Sell(1, NAFUDA, 1), 5));
    // G9 : les cinq blocs de corail (trois koban, huit fois) et l'umihotaru (deux koban, cinq fois).
    common.extend((0..crate::sango::COLORS).map(|c| t(Sell(3, crate::sango::block(crate::sango::Form::Block, c, false) as Id, 1), 8)));
    common.push(t(Sell(2, crate::umihotaru::UMIHOTARU as Id, 1), 5));
    // G23 : ce qui manquait encore (wandering_trader/common) : le mochi (boule de slime), le bloc de braise (pierre
    // lumineuse), la coquille d'omugai, le fuki (petite feuille-goutte), l'io-toge, la haigoke et sa pendante, les
    // nobana, la haute herbe seche, le hotarubukuro et le saru-no-koshikake.
    common.extend([
        t(Sell(4, MOCHI, 1), 5),
        t(Sell(2, EMBER as Id, 1), 5),
        t(Sell(5, OMUGAI_KARA, 1), 5),
        t(Sell(1, FUKI as Id, 2), 5),
        t(Sell(1, crate::kanketsu::TOGE as Id, 2), 5),
        t(Sell(1, HAIGOKE as Id, 2), 5),
        t(Sell(1, HAIGOKE_TARE as Id, 3), 4),
        t(Sell(1, crate::flowers::NOBANA as Id, 1), 12),
        t(Sell(1, KARE_SUSUKI as Id, 1), 12),
        t(Sell(3, HOTARUBUKURO as Id, 1), 12),
        t(Sell(1, SARU as Id, 3), 12),
    ]);
    [buys, rare, common]
}

/// Les neuf offres d'un gyoshonin : deux rachats, deux articles rares, cinq ordinaires, dans cet ordre.
pub fn trader_offers(seed: u64) -> Vec<Offer> {
    let mut dice = Dice(seed ^ 0xA076_1D64_78BD_642F);
    let mut out = Vec::new();
    for (mut pool, n) in trader_pools().into_iter().zip([2, 2, 5]) {
        for _ in 0..n {
            if pool.is_empty() {
                break;
            }
            let k = dice.below(pool.len() as u32) as usize;
            let deal = pool.remove(k);
            out.push(roll(&deal, dice.0 ^ k as u64));
        }
    }
    out.iter_mut().for_each(par_charretee);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// G22 : les offres de Minecraft qui manquaient : gateau, soupe suspecte, horloge, hoi-ban, bougies, tableau,
    /// nabe, sekiei, et les bons multiplicateurs et usages.
    #[test]
    fn the_missing_minecraft_deals() {
        for seed in 0..40u64 {
            let o = roll(&d(Gen::Stew(1), 12, 15), seed);
            assert_eq!(o.out.id, AYASHI_JIRU);
            let e = crate::ayashi::effect(o.out.art).expect("un effet");
            assert!(STEW_EFFECTS.iter().any(|(k, t)| *k == e.kind && *t as i32 == e.ticks));
        }
        let has = |p: Metier, lv: u8, id: Id| deals(p, lv).iter().any(|x| matches!(x.gen, Gen::Sell(_, i, _) if i == id));
        assert!(has(FARMER, 4, crate::kagami::KAGAMI as Id) && has(FARMER, 5, GOLDEN_KABOCHA));
        assert!(has(LIBRARIAN, 4, WADOKEI) && has(LIBRARIAN, 4, HOIBAN) && deals(LIBRARIAN, 5).len() == 2);
        assert!(has(SHEPHERD, 5, crate::kakejiku::KAKEJIKU as Id) && has(BUTCHER, 1, NABE));
        assert!(deals(FLETCHER, 4).iter().all(|x| x.mult == 0.05));
        assert!(deals(LEATHERWORKER, 1).iter().filter(|x| matches!(x.gen, Gen::Dyed(..))).all(|x| x.mult == 0.2));
        assert!(deals(WEAPONSMITH, 1).iter().any(|x| matches!(x.gen, Gen::Enchanted(..)) && x.uses == 12));
        assert_eq!(deals(MASON, 5).len(), 2);
        // Les bannieres du cartographe suivent le pays : un marchand des marais n'a ni blanche ni rouge.
        let swamp = cartographer_maps(4, VT_SWAMP);
        assert_eq!(swamp.len(), 3);
        assert!(swamp.iter().all(|x| !matches!(x.gen, Gen::Sell(_, i, _) if i == crate::dyes::banner(crate::dyes::WHITE) as Id)));
    }

    /// G23 : les articles du marchand ambulant de Minecraft, aux memes prix.
    #[test]
    fn the_trader_sells_what_minecraft_sells() {
        let [_, rare, common] = trader_pools();
        let sells = |pool: &[Deal], cost: u8, id: Id, n: u8| pool.iter().any(|x| matches!(x.gen, Gen::Sell(c, i, k) if c == cost && i == id && k == n));
        assert!(sells(&common, 4, MOCHI, 1) && sells(&common, 2, EMBER as Id, 1) && sells(&common, 5, OMUGAI_KARA, 1));
        assert!(sells(&common, 1, FUKI as Id, 2) && sells(&common, 1, crate::kanketsu::TOGE as Id, 2) && sells(&common, 3, HOTARUBUKURO as Id, 1));
        assert!(sells(&common, 3, KOMBU as Id, 1) && sells(&common, 3, CACTUS as Id, 1) && sells(&common, 2, crate::flowers::KIN_TANPOPO as Id, 1));
        assert!(!common.iter().any(|x| matches!(x.gen, Gen::Sell(_, i, _) if i == crate::flowers::KURO_HIGANBANA as Id || i == crate::flowers::KAGARIBIBANA as Id)));
        assert!(rare.iter().any(|x| matches!(x.gen, Gen::Brew(5, p) if p == crate::potion::LONG_INVISIBILITY)));
    }

    /// Le gyoshonin : neuf offres, deux rachats d'abord ; toutes ses lignes se tirent.
    #[test]
    fn the_trader_has_nine_offers() {
        let o = trader_offers(42);
        assert_eq!(o.len(), 9);
        assert!(o[..2].iter().all(|x| x.out.id == KOBAN));
        assert!(o[2..].iter().all(|x| x.cost.id == KOBAN));
        for pool in trader_pools() {
            for deal in pool {
                let x = roll(&deal, 5);
                assert!(x.cost.n >= 1 && x.out.n >= 1 && x.max_uses >= 1, "{x:?}");
            }
        }
    }

    /// G7 : le cartographe vend les cartes d'explorateur que permet son type, contre des koban et un hōi-ban.
    #[test]
    fn the_cartographer_sells_explorer_maps() {
        use crate::ezu as z;
        let kinds = |vt: u8| cartographer_maps(2, vt).iter().map(|d| match d.gen { Gen::Map(_, k) => k, _ => 99 }).collect::<Vec<_>>();
        assert_eq!(kinds(VT_PLAINS), vec![z::VILLAGE_SAVANNA, z::VILLAGE_TAIGA]);
        assert_eq!(kinds(VT_DESERT), vec![z::JUNGLE, z::VILLAGE_PLAINS, z::VILLAGE_SAVANNA]);
        assert_eq!(villager_type(crate::pays::Pays::SnowyTaiga), VT_SNOW);
        let o = roll(&cartographer_maps(3, VT_PLAINS)[1], 4);
        assert_eq!((o.cost, o.cost2.map(|c| c.id)), (Stack::new(KOBAN, 13), Some(HOIBAN)));
        assert_eq!((o.out.id, z::kind_of(o.out.art)), (EZU_SHIRO, z::MONUMENT));
        assert_eq!(label(&o.out), "Ezu du Ryūgū-jō");
        let all: Vec<Offer> = (1..=5).flat_map(|l| new_offers_of(CARTOGRAPHER, l, 9, VT_SNOW)).collect();
        assert!(all.len() >= 8);
    }

    /// G7 : le kawashi vend son cuir teint d'une a trois teintures.
    #[test]
    fn the_leatherworker_sells_dyed_leather() {
        for seed in 0..20 {
            let o = roll(&deals(LEATHERWORKER, 1)[1], seed);
            assert!(crate::somekawa::color(&o.out).is_some(), "{o:?}");
        }
        let bajo = roll(&deals(LEATHERWORKER, 4)[1], 3);
        assert!(crate::somekawa::color(&bajo.out).is_some());
    }

    #[test]
    fn every_profession_has_offers_and_a_site() {
        for p in ARMORER..=WEAPONSMITH {
            let first = new_offers(p, 1, 7);
            assert!(!first.is_empty(), "{}", profession_name(p));
            for level in 1..=5 {
                for deal in deals(p, level) {
                    let o = roll(&deal, 3);
                    assert!(o.cost.n >= 1 && o.cost.n <= max_stack(o.cost.id), "{} {o:?}", profession_name(p));
                    assert!(o.out.n >= 1 && o.out.n <= max_stack(o.out.id), "{} {o:?}", profession_name(p));
                    assert!(o.max_uses >= 3 && o.xp >= 1);
                }
            }
            assert_eq!(profession_of_site(job_site(p).unwrap()), Some(p));
        }
        assert_eq!((level_for(0), level_for(9), level_for(10), level_for(249), level_for(250)), (1, 1, 2, 4, 5));
    }

    /// Le prix suit la demande, la reputation et le Heros du village, sans descendre sous 1.
    #[test]
    fn prices_follow_demand_and_reputation() {
        let mut o = roll(&d(Gen::Sell(5, SHIELD, 1), 12, 10), 1);
        o.mult = 0.2;
        assert_eq!(o.price(0, 0), 5);
        o.uses = 12;
        o.restock();
        assert_eq!((o.uses, o.demand), (0, 12));
        assert_eq!(o.price(0, 0), 5 + 12);
        o.demand = -12;
        assert_eq!(o.price(0, 0), 5);
        assert_eq!(o.price(10, 0), 3, "la reputation fait baisser");
        assert_eq!(o.price(-10, 0), 7, "la mauvaise la fait monter");
        assert_eq!(o.price(0, 1), 4, "le Heros : 30 %, un koban au moins");
        assert_eq!(o.price(100, 5), 1);
    }
}
