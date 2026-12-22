//! Les pays de la surface (les biomes de Minecraft 26.3, en nos propres mots et sous des noms japonais) :
//! - en generation 2, le pays d'une colonne se lit dans son climat, comme le constructeur des biomes de la surface :
//!   cinq bandes de temperature et cinq d'humidite, sept d'erosion, la continentalite (ile des shiitake, fosses,
//!   mers, cote, terres proches, moyennes, lointaines) et la bizarrerie en tranches (vallees, basses, moyennes,
//!   hautes terres, pics) ; dans chaque case, le pays du milieu, du plateau, des pentes, des pics ou des terres
//!   battues des vents, et leurs variantes quand la bizarrerie est positive ;
//! - chaque pays se rattache a une famille (`Biome`) qui porte encore le sol, les plantes et les creatures, et a sa
//!   temperature de base (refroidie de 0,00125 par bloc au-dessus de 144, la cote 80 de Minecraft), son humidite et
//!   sa pluie : il neige ou la temperature tombe sous 0,15 ;
//! - en generation 1, le pays d'une colonne est le pays type de sa famille.
use crate::gen::Biome;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum Pays {
    Plains,
    SunflowerPlains,
    SnowyPlains,
    IceSpikes,
    Desert,
    Swamp,
    MangroveSwamp,
    Forest,
    FlowerForest,
    BirchForest,
    OldGrowthBirchForest,
    DarkForest,
    PaleGarden,
    DappledForest,
    CherryGrove,
    Taiga,
    SnowyTaiga,
    OldGrowthPineTaiga,
    OldGrowthSpruceTaiga,
    Savanna,
    SavannaPlateau,
    WindsweptSavanna,
    WindsweptHills,
    WindsweptGravellyHills,
    WindsweptForest,
    Jungle,
    SparseJungle,
    BambooJungle,
    Badlands,
    ErodedBadlands,
    WoodedBadlands,
    Meadow,
    Grove,
    SnowySlopes,
    FrozenPeaks,
    JaggedPeaks,
    StonyPeaks,
    River,
    FrozenRiver,
    Beach,
    SnowyBeach,
    StonyShore,
    Ocean,
    DeepOcean,
    WarmOcean,
    LukewarmOcean,
    DeepLukewarmOcean,
    ColdOcean,
    DeepColdOcean,
    FrozenOcean,
    DeepFrozenOcean,
    MushroomFields,
    /// Les terres volcaniques, a nous : la moitie des pics de pierre.
    Volcano,
    /// G18 : le vide celeste (the_void) : ni pluie, ni creature, ni decor ; le pays du monde tatami du meme nom.
    Void,
    /// Une contree d'un autre pays que le Japon : son numero, a partir de `registre::PAYS`. Sa fiche (`Contree`) est
    /// dans celle de son pays (`terre::Nation::contrees`) : autant de pays et de contrees qu'on veut, sans toucher ici.
    Autre(u32),
}

use Pays::*;

/// La fiche d'une contree : ce que le jeu demande a un pays de la surface. Son sol, ses arbres et ses plantes sont a
/// son pays (`usa::contrees`).
pub struct Contree {
    pub numero: u32,
    /// Le mot des commandes (« foret_de_trembles »).
    pub mot: &'static str,
    pub nom: &'static str,
    /// La famille du Japon la plus proche : elle choisit la musique, les sons et les vieux reglages qui comptent par
    /// famille.
    pub famille: Biome,
    pub temperature: f32,
    pub humidite: f32,
    /// Il y pleut (ou neige).
    pub pluie: bool,
    pub mer: bool,
    pub herbe: u32,
    pub feuillage: u32,
    pub eau: u32,
    /// Le brouillard sous l'eau.
    pub fond: u32,
}

const fn octets(c: u32) -> [u8; 3] {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8]
}

/// Les fiches de toutes les contrees des autres pays, rangees par numero.
fn fiches() -> &'static [Option<&'static Contree>] {
    static T: std::sync::OnceLock<Vec<Option<&'static Contree>>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let toutes = || crate::terre::NATIONS.iter().flat_map(|n| n.contrees).chain(&crate::planete::contrees::CONTREES);
        let n = toutes().map(|c| c.numero - crate::registre::PAYS + 1).max().unwrap_or(0);
        let mut v = vec![None; n as usize];
        for c in toutes() {
            v[(c.numero - crate::registre::PAYS) as usize] = Some(c);
        }
        v
    })
}

/// La fiche de la contree de ce numero.
#[inline]
pub fn contree(numero: u32) -> Option<&'static Contree> {
    fiches().get(numero.checked_sub(crate::registre::PAYS)? as usize).copied().flatten()
}

/// Toutes les contrees du jeu : celles du Japon, puis celles des autres pays.
pub fn toutes() -> impl Iterator<Item = Pays> {
    ALL.into_iter().chain(fiches().iter().flatten().map(|c| Autre(c.numero)))
}

pub const ALL: [Pays; 54] = [
    Plains,
    SunflowerPlains,
    SnowyPlains,
    IceSpikes,
    Desert,
    Swamp,
    MangroveSwamp,
    Forest,
    FlowerForest,
    BirchForest,
    OldGrowthBirchForest,
    DarkForest,
    PaleGarden,
    DappledForest,
    CherryGrove,
    Taiga,
    SnowyTaiga,
    OldGrowthPineTaiga,
    OldGrowthSpruceTaiga,
    Savanna,
    SavannaPlateau,
    WindsweptSavanna,
    WindsweptHills,
    WindsweptGravellyHills,
    WindsweptForest,
    Jungle,
    SparseJungle,
    BambooJungle,
    Badlands,
    ErodedBadlands,
    WoodedBadlands,
    Meadow,
    Grove,
    SnowySlopes,
    FrozenPeaks,
    JaggedPeaks,
    StonyPeaks,
    River,
    FrozenRiver,
    Beach,
    SnowyBeach,
    StonyShore,
    Ocean,
    DeepOcean,
    WarmOcean,
    LukewarmOcean,
    DeepLukewarmOcean,
    ColdOcean,
    DeepColdOcean,
    FrozenOcean,
    DeepFrozenOcean,
    MushroomFields,
    Volcano,
    Void,
];

/// La hauteur au-dessus de laquelle l'air se refroidit (la cote 80 de Minecraft, decalee de 64).
pub const COOLING_Y: i32 = 144;
/// Sous cette temperature, il neige et l'eau gele.
pub const FREEZING: f32 = 0.15;

impl Pays {
    /// Son numero, le meme pour toujours : son rang dans `ALL` pour le Japon, celui de sa fiche ailleurs.
    pub fn numero(self) -> u32 {
        match self {
            Autre(n) => n,
            p => ALL.iter().position(|q| *q == p).unwrap_or(0) as u32,
        }
    }

    /// La contree de ce numero.
    pub fn du_numero(n: u32) -> Option<Pays> {
        ALL.get(n as usize).copied().or_else(|| contree(n).map(|c| Autre(c.numero)))
    }

    /// La fiche d'une contree d'un autre pays que le Japon.
    #[inline]
    pub fn fiche(self) -> Option<&'static Contree> {
        match self {
            Autre(n) => contree(n),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Autre(_) => self.fiche().map_or("Contrée inconnue", |c| c.nom),
            Plains => "Plaine de susuki",
            SunflowerPlains => "Plaine de himawari",
            SnowyPlains => "Champs de neige",
            IceSpikes => "Forêt de juhyō",
            Desert => "Dunes",
            Swamp => "Marais de lotus",
            MangroveSwamp => "Mangrove d'Iriomote",
            Forest => "Forêt mêlée",
            FlowerForest => "Jardin de Hitachi",
            BirchForest => "Forêt de shirakaba",
            OldGrowthBirchForest => "Vieille forêt de shirakaba",
            DarkForest => "Aokigahara",
            PaleGarden => "Jardin pâle de yanagi",
            DappledForest => "Érablière rouge",
            CherryGrove => "Bois de sakura",
            Taiga => "Forêt de cèdres",
            SnowyTaiga => "Forêt de sugi enneigée",
            OldGrowthPineTaiga => "Forêt de Yakusugi",
            OldGrowthSpruceTaiga => "Futaie de Yakusugi",
            Savanna => "Prairies d'Aso",
            SavannaPlateau => "Caldera d'Aso",
            WindsweptSavanna => "Hautes terres d'Aso",
            WindsweptHills => "Monts battus des vents",
            WindsweptGravellyHills => "Éboulis de Kamikōchi",
            WindsweptForest => "Crêtes de pins tordus",
            Jungle => "Forêt de Yanbaru",
            SparseJungle => "Lisière de Yanbaru",
            BambooJungle => "Bambouseraie",
            Badlands => "Canyon de Shigaraki",
            ErodedBadlands => "Canyon de Shigaraki érodé",
            WoodedBadlands => "Plateau de Shigaraki boisé",
            Meadow => "Alpage de Kirigamine",
            Grove => "Bosquet de Hakkōda",
            SnowySlopes => "Pentes de Hakuba",
            FrozenPeaks => "Sommets gelés",
            JaggedPeaks => "Pics dentelés",
            StonyPeaks => "Pics de pierre",
            River => "Rivière",
            FrozenRiver => "Rivière gelée",
            Beach => "Plage",
            SnowyBeach => "Plage enneigée",
            StonyShore => "Falaises de Tōjinbō",
            Ocean => "Mer intérieure de Seto",
            DeepOcean => "Fosse du Japon",
            WarmOcean => "Récifs d'Okinawa",
            LukewarmOcean => "Mer du Kuroshio",
            DeepLukewarmOcean => "Fosse du Kuroshio",
            ColdOcean => "Mer du Japon",
            DeepColdOcean => "Fosse du Japon nord",
            FrozenOcean => "Mer d'Okhotsk",
            DeepFrozenOcean => "Fosse d'Okhotsk",
            MushroomFields => "Île des shiitake",
            Volcano => "Terres volcaniques",
            Void => "Vide céleste",
        }
    }

    /// La famille qui porte encore le sol, les plantes et les creatures.
    pub fn family(self) -> Biome {
        match self {
            Autre(_) => self.fiche().map_or(Biome::Plains, |c| c.famille),
            Plains | SunflowerPlains | Meadow | Savanna | SavannaPlateau | WindsweptSavanna | River | Beach | Ocean | DeepOcean | WarmOcean | LukewarmOcean | DeepLukewarmOcean | ColdOcean | DeepColdOcean | MushroomFields | Void => Biome::Plains,
            Forest | FlowerForest | BirchForest | OldGrowthBirchForest | DarkForest | PaleGarden | CherryGrove => Biome::Forest,
            DappledForest => Biome::Maple,
            Taiga | OldGrowthPineTaiga | OldGrowthSpruceTaiga | WindsweptForest => Biome::Cedar,
            SnowyPlains | IceSpikes | SnowyTaiga | Grove | SnowySlopes | FrozenRiver | SnowyBeach | FrozenOcean | DeepFrozenOcean => Biome::Snow,
            WindsweptHills | WindsweptGravellyHills | FrozenPeaks | JaggedPeaks | StonyPeaks | StonyShore => Biome::Mountain,
            Volcano => Biome::Volcano,
            Desert | Badlands | ErodedBadlands | WoodedBadlands => Biome::Desert,
            Jungle | SparseJungle | BambooJungle => Biome::Bamboo,
            Swamp | MangroveSwamp => Biome::Swamp,
        }
    }

    /// Le pays type d'une famille (la generation 1).
    pub fn of_family(b: Biome) -> Pays {
        match b {
            Biome::Plains => Plains,
            Biome::Forest => Forest,
            Biome::Desert => Desert,
            Biome::Snow => SnowyPlains,
            Biome::Mountain => WindsweptHills,
            Biome::Cedar => Taiga,
            Biome::Maple => DappledForest,
            Biome::Bamboo => BambooJungle,
            Biome::Swamp => Swamp,
            Biome::Volcano => Volcano,
        }
    }

    /// G60 : la couleur du ciel de jour (OverworldBiomes.calculateSkyColor) : teinte 0,622 moins un vingtieme du
    /// tiers de la temperature, saturation 0,5 plus un dixieme, pleine valeur ; plus mauve dans le froid, plus
    /// turquoise dans le chaud.
    pub fn sky_color(self) -> [f32; 3] {
        let f = (self.temperature() / 3.0).clamp(-1.0, 1.0);
        hsv(0.622_222_24 - f * 0.05, 0.5 + f * 0.1, 1.0)
    }

    /// G60 : la couleur du brouillard sous l'eau (water_fog_color des biomes de Minecraft) : bleu nuit presque partout,
    /// plus vert dans les mers chaudes et tiedes, brun au marais, vert d'eau a la mangrove, azur au cerisier, gris
    /// bleute au jardin pale.
    pub fn water_fog(self) -> u32 {
        match self {
            Autre(_) => self.fiche().map_or(0x050533, |c| c.fond),
            WarmOcean => 0x041F33,
            LukewarmOcean | DeepLukewarmOcean => 0x041633,
            Swamp => 0x232317,
            MangroveSwamp => 0x4D7A60,
            CherryGrove => 0x5DB7EF,
            PaleGarden => 0x556980,
            _ => 0x050533,
        }
    }

    /// La temperature de base.
    pub fn temperature(self) -> f32 {
        match self {
            Autre(_) => self.fiche().map_or(0.8, |c| c.temperature),
            Desert | Savanna | SavannaPlateau | WindsweptSavanna | Badlands | ErodedBadlands | WoodedBadlands | Volcano => 2.0,
            StonyPeaks => 1.0,
            Jungle | SparseJungle | BambooJungle => 0.95,
            MushroomFields => 0.9,
            Plains | SunflowerPlains | Swamp | MangroveSwamp | Beach => 0.8,
            Forest | FlowerForest | DarkForest | PaleGarden => 0.7,
            BirchForest | OldGrowthBirchForest | DappledForest => 0.6,
            CherryGrove | Meadow | River | Ocean | DeepOcean | WarmOcean | LukewarmOcean | DeepLukewarmOcean | ColdOcean | DeepColdOcean | Void => 0.5,
            OldGrowthPineTaiga => 0.3,
            Taiga | OldGrowthSpruceTaiga => 0.25,
            WindsweptHills | WindsweptGravellyHills | WindsweptForest | StonyShore => 0.2,
            SnowyBeach => 0.05,
            SnowyPlains | IceSpikes | FrozenRiver | FrozenOcean | DeepFrozenOcean => 0.0,
            Grove => -0.2,
            SnowySlopes => -0.3,
            SnowyTaiga => -0.5,
            FrozenPeaks | JaggedPeaks => -0.7,
        }
    }

    /// L'humidite (downfall).
    pub fn downfall(self) -> f32 {
        match self {
            Autre(_) => self.fiche().map_or(0.4, |c| c.humidite),
            Desert | Savanna | SavannaPlateau | WindsweptSavanna | Badlands | ErodedBadlands | WoodedBadlands | Volcano => 0.0,
            MushroomFields => 1.0,
            Swamp | MangroveSwamp | Jungle | SnowySlopes | FrozenPeaks | JaggedPeaks => 0.9,
            Forest | FlowerForest | DarkForest | PaleGarden | DappledForest | Taiga | OldGrowthPineTaiga | OldGrowthSpruceTaiga | SparseJungle | BambooJungle | Meadow | Grove | CherryGrove => 0.8,
            BirchForest | OldGrowthBirchForest => 0.6,
            SnowyPlains | IceSpikes | River | FrozenRiver | Ocean | DeepOcean | WarmOcean | LukewarmOcean | DeepLukewarmOcean | ColdOcean | DeepColdOcean | FrozenOcean | DeepFrozenOcean | Void => 0.5,
            Plains | SunflowerPlains | Beach | SnowyTaiga => 0.4,
            StonyPeaks | WindsweptHills | WindsweptGravellyHills | WindsweptForest | SnowyBeach | StonyShore => 0.3,
        }
    }

    /// Il pleut (ou neige) dans ce pays.
    pub fn rains(self) -> bool {
        if let Some(c) = self.fiche() {
            return c.pluie;
        }
        !matches!(self, Desert | Savanna | SavannaPlateau | WindsweptSavanna | Badlands | ErodedBadlands | WoodedBadlands | Volcano | Void)
    }

    /// La temperature a la hauteur `y` : l'air se refroidit au-dessus de 144.
    pub fn temperature_at(self, y: i32) -> f32 {
        self.temperature() - (y - COOLING_Y).max(0) as f32 * 0.00125
    }

    /// Ce qui tombe du ciel quand il pleut : 0 rien, 1 la pluie, 2 la neige.
    pub fn precipitation(self, y: i32) -> u8 {
        if !self.rains() {
            0
        } else if self.temperature_at(y) < FREEZING {
            2
        } else {
            1
        }
    }

    /// La couleur de l'herbe : un triangle de couleurs, du froid bleute au chaud sec jaune et au chaud humide
    /// vert vif, lu par la temperature et l'humidite ; quelques pays ont la leur.
    pub fn grass_color(self) -> [u8; 3] {
        match self {
            Autre(_) => self.fiche().map_or([0x91, 0xbd, 0x59], |c| octets(c.herbe)),
            Swamp => [0x6a, 0x70, 0x39],
            MangroveSwamp => [0x6a, 0x70, 0x39],
            Badlands | ErodedBadlands | WoodedBadlands => [0x90, 0x81, 0x4d],
            DarkForest => [0x50, 0x7a, 0x32],
            CherryGrove => [0xb6, 0xdb, 0x61],
            PaleGarden => [0x77, 0x82, 0x72],
            // G82 : les teintes de la foret tachetee de Minecraft (grass_color #df6827, foliage_color #e68e30).
            DappledForest => [0xdf, 0x68, 0x27],
            _ => self.triangle([[0x80, 0xb4, 0x97], [0xbf, 0xb7, 0x55], [0x47, 0xcd, 0x33]]),
        }
    }

    /// La couleur du feuillage (des hinoki, kusu, matsu, keyaki, hirugi et des lianes tsuta).
    pub fn foliage_color(self) -> [u8; 3] {
        match self {
            Autre(_) => self.fiche().map_or([0x77, 0xab, 0x2f], |c| octets(c.feuillage)),
            Swamp => [0x6a, 0x70, 0x39],
            MangroveSwamp => [0x8d, 0xb1, 0x27],
            Badlands | ErodedBadlands | WoodedBadlands => [0x9e, 0x81, 0x4d],
            CherryGrove => [0xb6, 0xdb, 0x61],
            PaleGarden => [0x87, 0x8d, 0x76],
            DappledForest => [0xe6, 0x8e, 0x30],
            _ => self.triangle([[0x60, 0xa1, 0x7b], [0xae, 0xa4, 0x2a], [0x1a, 0xbf, 0x00]]),
        }
    }

    /// La couleur de l'eau.
    pub fn water_color(self) -> [u8; 3] {
        match self {
            Autre(_) => self.fiche().map_or([0x3f, 0x76, 0xe4], |c| octets(c.eau)),
            WarmOcean => [0x43, 0xd5, 0xee],
            LukewarmOcean | DeepLukewarmOcean => [0x45, 0xad, 0xf2],
            ColdOcean | DeepColdOcean | SnowyTaiga | SnowyBeach => [0x3d, 0x57, 0xd6],
            FrozenOcean | DeepFrozenOcean | FrozenRiver => [0x39, 0x38, 0xc9],
            Swamp => [0x61, 0x7b, 0x64],
            MangroveSwamp => [0x3a, 0x7a, 0x6a],
            CherryGrove => [0x5d, 0xb7, 0xef],
            Meadow => [0x0e, 0x4e, 0xcf],
            PaleGarden => [0x76, 0x88, 0x9d],
            _ => [0x3f, 0x76, 0xe4],
        }
    }

    /// Le melange des trois coins (froid, chaud sec, chaud humide) : la temperature et l'humidite bornees a 0..1,
    /// l'humidite comptee dans la chaleur.
    fn triangle(self, corners: [[u8; 3]; 3]) -> [u8; 3] {
        let t = self.temperature().clamp(0.0, 1.0);
        let d = self.downfall().clamp(0.0, 1.0) * t;
        let w = [1.0 - t, t - d, d];
        let mut out = [0u8; 3];
        for (k, o) in out.iter_mut().enumerate() {
            *o = (0..3).map(|c| corners[c][k] as f32 * w[c]).sum::<f32>().round().clamp(0.0, 255.0) as u8;
        }
        out
    }

    pub fn is_ocean(self) -> bool {
        self.fiche().is_some_and(|c| c.mer) || matches!(self, Ocean | DeepOcean | WarmOcean | LukewarmOcean | DeepLukewarmOcean | ColdOcean | DeepColdOcean | FrozenOcean | DeepFrozenOcean)
    }
}

/// Les bornes des bandes de temperature, d'humidite et d'erosion.
const TEMPS: [f32; 4] = [-0.45, -0.15, 0.2, 0.55];
const HUMID: [f32; 4] = [-0.35, -0.1, 0.1, 0.3];
const EROS: [f32; 6] = [-0.78, -0.375, -0.2225, 0.05, 0.45, 0.55];

fn band(v: f32, bounds: &[f32]) -> usize {
    bounds.iter().take_while(|b| v >= **b).count()
}

/// Les pays du milieu, par temperature (lignes) et humidite (colonnes), et leurs variantes (bizarrerie positive).
const MIDDLE: [[Pays; 5]; 5] = [
    [SnowyPlains, SnowyPlains, SnowyPlains, SnowyTaiga, Taiga],
    [Plains, Plains, Forest, Taiga, OldGrowthSpruceTaiga],
    [FlowerForest, Plains, Forest, BirchForest, DarkForest],
    [Savanna, Savanna, Forest, Jungle, Jungle],
    [Desert, Desert, Desert, Desert, Desert],
];
const MIDDLE_VARIANT: [[Option<Pays>; 5]; 5] = [
    [Some(IceSpikes), None, Some(SnowyTaiga), None, None],
    [Some(DappledForest), None, None, None, Some(OldGrowthPineTaiga)],
    [Some(SunflowerPlains), None, None, Some(OldGrowthBirchForest), Some(PaleGarden)],
    [None, None, Some(Plains), Some(SparseJungle), Some(BambooJungle)],
    [None, None, None, None, None],
];
const PLATEAU: [[Pays; 5]; 5] = [
    [SnowyPlains, SnowyPlains, SnowyPlains, SnowyTaiga, SnowyTaiga],
    [Meadow, Meadow, Forest, Taiga, OldGrowthSpruceTaiga],
    [Meadow, Meadow, Meadow, Meadow, DarkForest],
    [SavannaPlateau, SavannaPlateau, Forest, Forest, Jungle],
    [Badlands, Badlands, Badlands, WoodedBadlands, WoodedBadlands],
];
const PLATEAU_VARIANT: [[Option<Pays>; 5]; 5] = [
    [Some(IceSpikes), None, None, None, None],
    [Some(CherryGrove), None, Some(Meadow), Some(Meadow), Some(OldGrowthPineTaiga)],
    [Some(CherryGrove), Some(CherryGrove), Some(Forest), Some(BirchForest), None],
    [None, None, None, None, None],
    [Some(ErodedBadlands), Some(ErodedBadlands), None, None, None],
];
const SHATTERED: [[Option<Pays>; 5]; 5] = [
    [Some(WindsweptGravellyHills), Some(WindsweptGravellyHills), Some(WindsweptHills), Some(WindsweptForest), Some(WindsweptForest)],
    [Some(WindsweptGravellyHills), Some(WindsweptGravellyHills), Some(WindsweptHills), Some(WindsweptForest), Some(WindsweptForest)],
    [Some(WindsweptHills), Some(WindsweptHills), Some(WindsweptHills), Some(WindsweptForest), Some(WindsweptForest)],
    [None, None, None, None, None],
    [None, None, None, None, None],
];
const OCEANS: [[Pays; 5]; 2] = [[DeepFrozenOcean, DeepColdOcean, DeepOcean, DeepLukewarmOcean, WarmOcean], [FrozenOcean, ColdOcean, Ocean, LukewarmOcean, WarmOcean]];

/// Une case du constructeur : temperature, humidite, et la bizarrerie negative (pas de variante).
#[derive(Clone, Copy)]
struct Cell {
    t: usize,
    h: usize,
    neg: bool,
}

impl Cell {
    fn middle(self) -> Pays {
        if self.neg {
            MIDDLE[self.t][self.h]
        } else {
            MIDDLE_VARIANT[self.t][self.h].unwrap_or(MIDDLE[self.t][self.h])
        }
    }
    fn badlands(self) -> Pays {
        if self.h < 2 {
            if self.neg {
                Badlands
            } else {
                ErodedBadlands
            }
        } else if self.h < 3 {
            Badlands
        } else {
            WoodedBadlands
        }
    }
    fn middle_or_badlands(self) -> Pays {
        if self.t == 4 {
            self.badlands()
        } else {
            self.middle()
        }
    }
    fn middle_or_badlands_or_slope(self) -> Pays {
        if self.t == 0 {
            self.slope()
        } else {
            self.middle_or_badlands()
        }
    }
    fn plateau(self) -> Pays {
        match PLATEAU_VARIANT[self.t][self.h] {
            Some(v) if !self.neg => v,
            _ => PLATEAU[self.t][self.h],
        }
    }
    fn slope(self) -> Pays {
        if self.t >= 3 {
            self.plateau()
        } else if self.h <= 1 {
            SnowySlopes
        } else {
            Grove
        }
    }
    fn peak(self) -> Pays {
        if self.t <= 2 {
            if self.neg {
                JaggedPeaks
            } else {
                FrozenPeaks
            }
        } else if self.t == 3 {
            StonyPeaks
        } else {
            self.badlands()
        }
    }
    fn shattered(self) -> Pays {
        SHATTERED[self.t][self.h].unwrap_or_else(|| self.middle())
    }
    fn windswept_savanna(self, under: Pays) -> Pays {
        if self.t > 1 && self.h < 4 && !self.neg {
            WindsweptSavanna
        } else {
            under
        }
    }
    fn beach(self) -> Pays {
        match self.t {
            0 => SnowyBeach,
            4 => Desert,
            _ => Beach,
        }
    }
    fn shattered_coast(self) -> Pays {
        let under = if self.neg { self.beach() } else { self.middle() };
        self.windswept_savanna(under)
    }
    fn river(self) -> Pays {
        if self.t == 0 {
            FrozenRiver
        } else {
            River
        }
    }
    /// Les eaux basses de l'erosion la plus forte : marais, mangrove, ou le pays du milieu dans le froid.
    fn wetland(self, cold: Pays) -> Pays {
        match self.t {
            0 => cold,
            1 | 2 => Swamp,
            _ => MangroveSwamp,
        }
    }
}

/// La continentalite des terres : la cote, les terres proches, moyennes et lointaines.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Land {
    Coast,
    Near,
    Mid,
    Far,
}

/// Le pays d'un climat (continentalite, erosion, bizarrerie, temperature, humidite).
pub fn pick(c: f32, e: f32, w: f32, t: f32, h: f32) -> Pays {
    let ti = band(t, &TEMPS);
    if c < -1.05 {
        return MushroomFields;
    }
    if c < -0.19 {
        return OCEANS[(c >= -0.455) as usize][ti];
    }
    let land = if c < -0.11 {
        Land::Coast
    } else if c < 0.03 {
        Land::Near
    } else if c < 0.3 {
        Land::Mid
    } else {
        Land::Far
    };
    let k = Cell { t: ti, h: band(h, &HUMID), neg: w < 0.0 };
    let ei = band(e, &EROS);
    let a = w.abs();
    let inland = land != Land::Coast;
    let deep = matches!(land, Land::Mid | Land::Far);
    use Land::*;
    if a < 0.05 {
        // Les vallees : rivieres partout, marais au bas des terres rabotees, et les terres hautes qui restent.
        return match (land, ei) {
            (Mid | Far, 0 | 1) => k.middle_or_badlands(),
            (_, 6) if inland => k.wetland(FrozenRiver),
            _ => k.river(),
        };
    }
    if a < 0.26666668 {
        // Les basses terres.
        return match (land, ei) {
            (Coast, 0..=2) => StonyShore,
            (_, 6) if inland => k.wetland(k.middle()),
            (Coast, 3 | 4) => k.beach(),
            (Near, 0 | 1) => k.middle_or_badlands(),
            (_, 0 | 1) => k.middle_or_badlands_or_slope(),
            (Near, 2 | 3) => k.middle(),
            (_, 2 | 3) => k.middle_or_badlands(),
            (_, 4) => k.middle(),
            (Coast, 5) => k.shattered_coast(),
            (Near, 5) => k.windswept_savanna(k.middle()),
            (_, 5) => k.middle(),
            _ => k.beach(),
        };
    }
    if a < 0.4 || a >= 0.93333334 {
        // Les terres moyennes.
        return match (land, ei) {
            (Coast, 0..=2) => StonyShore,
            (_, 6) if inland => k.wetland(k.middle()),
            (_, 0) => k.slope(),
            (Near | Mid, 1) => k.middle_or_badlands_or_slope(),
            (Far, 1) => {
                if k.t == 0 {
                    k.slope()
                } else {
                    k.plateau()
                }
            }
            (Near, 2) => k.middle(),
            (Mid, 2) => k.middle_or_badlands(),
            (Far, 2) => k.plateau(),
            (Coast | Near, 3) => k.middle(),
            (_, 3) => k.middle_or_badlands(),
            (Coast, 4) if k.neg => k.beach(),
            (_, 4) => k.middle(),
            (Coast, 5) => k.shattered_coast(),
            (Near, 5) => k.windswept_savanna(k.shattered()),
            (_, 5) => k.shattered(),
            _ => {
                if k.neg {
                    k.beach()
                } else {
                    k.middle()
                }
            }
        };
    }
    let peaks = (0.56666666..0.7666667).contains(&a);
    // Les hautes terres et les pics.
    match (land, ei) {
        (Coast, 0) if !peaks => k.middle(),
        (Near, 0) if !peaks => k.slope(),
        (_, 0) => k.peak(),
        (Coast, 1) if !peaks => k.middle(),
        (Coast | Near, 1) => k.middle_or_badlands_or_slope(),
        (_, 1) => {
            if peaks {
                k.peak()
            } else {
                k.slope()
            }
        }
        (Coast | Near, 2 | 3) => k.middle(),
        (_, 2) => k.plateau(),
        (Mid, 3) => k.middle_or_badlands(),
        (_, 3) => k.plateau(),
        (_, 5) if deep => k.shattered(),
        (_, 5) => k.windswept_savanna(k.shattered()),
        _ => k.middle(),
    }
}

/// La couleur du brouillard de jour a la surface (fog_color des biomes de Minecraft, 0xC0D8FF).
pub const FOG: [f32; 3] = [192.0 / 255.0, 216.0 / 255.0, 1.0];

/// Une couleur teinte-saturation-valeur en rouge-vert-bleu (Mth.hsvToRgb).
pub fn hsv(h: f32, s: f32, v: f32) -> [f32; 3] {
    let i = ((h * 6.0) as i32).rem_euclid(6);
    let f = h * 6.0 - (h * 6.0).floor();
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - f * s), v * (1.0 - (1.0 - f) * s));
    match i {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// G60 : les ciels de Minecraft : la plaine 0x78A7FF, le desert 0x6EB1FF, les champs de neige 0x7FA1FF.
    #[test]
    fn sky_follows_temperature() {
        let rgb = |c: [f32; 3]| c.map(|x| (x * 255.0) as u32);
        assert_eq!(rgb(Plains.sky_color()), [0x78, 0xA7, 0xFF]);
        assert_eq!(rgb(Desert.sky_color()), [0x6E, 0xB1, 0xFF]);
        assert_eq!(rgb(SnowyPlains.sky_color()), [0x7F, 0xA1, 0xFF]);
    }

    /// E2a : le constructeur des pays, case par case.
    #[test]
    fn each_climate_has_its_pays() {
        // Mers, fosses, ile des shiitake.
        assert_eq!(pick(-1.1, 0.0, 0.3, 0.0, 0.0), MushroomFields);
        assert_eq!(pick(-0.6, 0.0, 0.3, -0.8, 0.0), DeepFrozenOcean);
        assert_eq!(pick(-0.3, 0.0, 0.3, 0.8, 0.0), WarmOcean);
        assert_eq!(pick(-0.3, 0.0, 0.3, 0.3, 0.0), LukewarmOcean);
        // Rivieres et marais au fond des vallees.
        assert_eq!(pick(0.1, 0.0, 0.01, -0.6, 0.0), FrozenRiver);
        assert_eq!(pick(0.1, 0.0, -0.01, 0.0, 0.0), River);
        assert_eq!(pick(0.1, 0.7, 0.01, 0.0, 0.0), Swamp);
        assert_eq!(pick(0.1, 0.7, 0.1, 0.6, 0.0), MangroveSwamp);
        // Cotes : falaises, plages.
        assert_eq!(pick(-0.15, -0.5, 0.1, 0.0, 0.0), StonyShore);
        assert_eq!(pick(-0.15, 0.2, 0.1, 0.0, 0.0), Beach);
        assert_eq!(pick(-0.15, 0.2, -0.1, -0.6, 0.0), SnowyBeach);
        // Le milieu et ses variantes.
        assert_eq!(pick(0.1, 0.2, -0.3, 0.0, -0.5), FlowerForest);
        assert_eq!(pick(0.1, 0.2, 0.3, 0.0, -0.5), SunflowerPlains);
        assert_eq!(pick(0.1, 0.2, 0.3, -0.3, -0.5), DappledForest);
        assert_eq!(pick(0.1, 0.2, 0.3, 0.0, 0.5), PaleGarden);
        assert_eq!(pick(0.1, 0.2, -0.3, 0.0, 0.5), DarkForest);
        assert_eq!(pick(0.1, 0.2, -0.3, 0.8, 0.0), Desert);
        // Pics, pentes, plateaux, terres battues des vents.
        assert_eq!(pick(0.5, -0.9, -0.6, 0.0, 0.0), JaggedPeaks);
        assert_eq!(pick(0.5, -0.9, 0.6, 0.0, 0.0), FrozenPeaks);
        assert_eq!(pick(0.5, -0.9, 0.6, 0.3, 0.0), StonyPeaks);
        assert_eq!(pick(0.5, -0.9, 0.6, 0.8, -0.5), ErodedBadlands);
        assert_eq!(pick(0.0, -0.9, 0.45, 0.0, -0.5), SnowySlopes);
        assert_eq!(pick(0.0, -0.9, 0.45, 0.0, 0.5), Grove);
        assert_eq!(pick(0.5, -0.3, 0.45, -0.3, -0.5), CherryGrove);
        assert_eq!(pick(0.5, -0.3, -0.45, -0.3, -0.5), Meadow);
        assert_eq!(pick(0.5, 0.5, -0.45, -0.3, -0.5), WindsweptGravellyHills);
        assert_eq!(pick(0.0, 0.5, 0.45, 0.3, 0.0), WindsweptSavanna);
        // Chaque pays a son nom, sa famille ; il neige en altitude.
        assert!(ALL.iter().all(|p| !p.name().is_empty() && Pays::of_family(p.family()).family() == p.family()));
        assert_eq!((Plains.precipitation(130), Plains.precipitation(900), Desert.precipitation(130), Taiga.precipitation(230)), (1, 2, 0, 2));
        // Les couleurs : la plaine d'un vert doux, la jungle plus vive, le froid bleute, le desert jaune.
        let g = |p: Pays| p.grass_color();
        assert!(g(Jungle)[1] > g(Plains)[1] && g(SnowyPlains)[2] > g(Plains)[2] && g(Desert)[0] > g(Plains)[0]);
        assert_eq!((Swamp.water_color(), Plains.water_color()), ([0x61, 0x7b, 0x64], [0x3f, 0x76, 0xe4]));
    }
}
