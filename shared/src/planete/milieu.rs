//! Les milieux de la Terre (lot V1 du plan, `docs/plan-terre/05-surface.md`) : a quelle region et a quel climat
//! appartient un lieu, ce qui y pousserait sans l'homme, et la pile de roches sous ses pieds.
//!
//! Ce fichier ne depend de rien d'autre : le terrain (`planete-recette`) et la preparation de l'horizon (`planete-prep`)
//! le lisent aussi. Ce qu'un milieu a de blocs, d'herbes et d'arbres est dans `contrees`.

/// Ce dont une couche est faite. Les numeros voyagent dans les tuiles d'horizon : ils ne changent pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Matiere {
    Mer = 0,
    /// L'eau douce : lacs, rivieres et mares.
    Lac = 1,
    /// La roche sans nom des profondeurs.
    Roche = 2,
    Terre = 3,
    Sable = 4,
    Gravier = 5,
    Neige = 6,
    Glace = 7,
    Herbe = 8,
    Humus = 9,
    Mousse = 10,
    Vase = 11,
    Argile = 12,
    Tourbe = 13,
    TerreRouge = 14,
    TerreAride = 15,
    SableRouge = 16,
    Sel = 17,
    Calcaire = 18,
    CalcaireJaune = 19,
    GresCreme = 20,
    GresRouge = 21,
    Basalte = 22,
    Tuf = 23,
    Andesite = 24,
    Granite = 25,
    GraniteRose = 26,
    Diorite = 27,
    Gneiss = 28,
    ArdoiseNoire = 29,
    ArdoiseBleue = 30,
    Marbre = 31,
    SelGemme = 32,
    Gypse = 33,
    Molasse = 34,
    GlaceBleue = 35,
    /// Des debris de coraux et de coquilles.
    SableCorail = 36,
}
/// Les matieres, a leur rang.
pub const MATIERES: [Matiere; 37] = {
    use Matiere::*;
    [
        Mer, Lac, Roche, Terre, Sable, Gravier, Neige, Glace, Herbe, Humus, Mousse, Vase, Argile, Tourbe, TerreRouge, TerreAride, SableRouge, Sel, Calcaire, CalcaireJaune, GresCreme, GresRouge, Basalte, Tuf, Andesite,
        Granite, GraniteRose, Diorite, Gneiss, ArdoiseNoire, ArdoiseBleue, Marbre, SelGemme, Gypse, Molasse, GlaceBleue, SableCorail,
    ]
};

impl Matiere {
    pub fn eau(self) -> bool {
        matches!(self, Matiere::Mer | Matiere::Lac)
    }
}

/// La ou le sable est fait de debris de coraux et de coquilles, blanc, et non de quartz : les mers chaudes, loin des cotes ou remonte une
/// eau froide et de celles ou les grands fleuves versent le sable et la vase des continents.
pub fn sable_de_corail(lat: f64, lon: f64) -> bool {
    let dans = |a: f64, b: f64, c: f64, d: f64| lat >= a && lat < b && lon >= c && lon < d;
    lat > -27.0 && lat < 30.0
        // Les eaux froides : Perou et Chili, Canaries, Benguela ; et la cote pacifique de l'Amerique centrale.
        && !(dans(-27.0, -2.0, -90.0, -69.0) || dans(8.0, 30.0, -32.0, -8.0) || dans(-27.0, -4.0, 5.0, 20.0))
        && !(dans(-2.0, 30.0, -118.0, -77.0) && lat < 15.9 - 0.6 * (lon + 92.0))
        // Le golfe de Guinee ; l'Amazone et l'Orenoque ; le Bresil du sud ; le Mississippi et la Floride du nord, le golfe du Mexique.
        && !(dans(-15.0, 15.0, -20.0, 15.0) || dans(-5.0, 10.5, -62.0, -44.0) || dans(-27.0, -15.0, -60.0, -38.0))
        && !(dans(26.8, 30.0, -98.5, -79.5) || dans(18.0, 26.8, -98.5, -91.5))
        // L'Inde et le Bengale, l'Irraouaddi, le Mekong et le Vietnam, la Chine du sud, la Sonde, le nord de l'Australie, le Zambeze.
        && !(dans(8.0, 13.7, 74.7, 81.0) || dans(13.7, 30.0, 68.0, 95.0) || dans(14.5, 18.0, 94.5, 98.5))
        && !(dans(8.5, 17.0, 99.5, 109.5) || dans(17.0, 30.0, 105.0, 122.0) || dans(-7.0, 3.5, 103.5, 117.5))
        && !(dans(-18.0, -11.0, 129.0, 142.0) || dans(-10.0, -7.0, 141.0, 146.0) || dans(-21.0, -15.5, 34.0, 41.0))
}

/// Ce qu'on voit de loin en un point (un octet dans les tuiles d'horizon) : une matiere, ou l'herbe d'un milieu, ou sa
/// foret. Les autres milieux donnent la meme matiere partout.
pub type Aspect = u8;
/// Le premier aspect d'un milieu : deux chacun, son herbe et sa foret.
pub const ASPECTS: u8 = 40;
pub const fn herbe(m: Milieu) -> Aspect {
    ASPECTS + m * 2
}
pub const fn foret(m: Milieu) -> Aspect {
    ASPECTS + m * 2 + 1
}

/// Un milieu : une region et son climat. Son numero voyage : on en ajoute a la fin.
pub type Milieu = u8;
macro_rules! milieux {
    ($($nom:ident)*) => { milieux!(@ 0u8; $($nom)*); };
    (@ $k:expr; $nom:ident $($reste:ident)*) => { pub const $nom: Milieu = $k; milieux!(@ $k + 1; $($reste)*); };
    (@ $k:expr;) => { pub const MILIEUX: usize = $k as usize; };
}
milieux! {
    MER_POLAIRE MER_FROIDE MER_TEMPEREE MER_CHAUDE
    AMAZONIE CONGO JUNGLE_ASIE
    CERRADO SAVANE MOUSSON SAVANE_AUSTRALE
    SAHARA KALAHARI OUTBACK SONORA GRAND_BASSIN PLATEAU_ROUGE ATACAMA GOBI
    SAHEL STEPPE GRANDES_PLAINES PATAGONIE BUSH DECCAN
    MEDITERRANEE CALIFORNIE
    EUROPE_OUEST EUROPE_EST ALPES_MONTAGNE ALPES_SUBALPINES
    JAPON_SUD JAPON_NORD CHINE MANDCHOURIE
    AMERIQUE_EST SUD_ETATS_UNIS COTE_PACIFIQUE ROCHEUSES
    EUCALYPTUS NOUVELLE_ZELANDE VALDIVIE PAMPA MATA HAUTS_PLATEAUX
    TAIGA_SIBERIE TAIGA_EUROPE TAIGA_CANADA
    TOUNDRA ISLANDE ALPAGE TIBET PUNA ALPINE_ROCHEUSES ILES_AUSTRALES
    GLACES
}

/// Les grandes regions, pour savoir quelles especes y vivent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Region {
    AmeriqueNord,
    AmeriqueSud,
    Afrique,
    Europe,
    AsieNord,
    AsieSud,
    Japon,
    Oceanie,
    Islande,
    Austral,
}

pub fn region(lat: f64, lon: f64) -> Region {
    use Region::*;
    if lat < -44.5 && !(-76.0..=-65.0).contains(&lon) && !(165.0..=175.0).contains(&lon) {
        return Austral;
    }
    if lon < -28.0 && (lat < 60.0 || lon < -73.0) || lon < -168.0 {
        // Les tropiques d'Amerique commencent au sud du Mexique.
        return if lat > 23.5 || (lat > 18.5 && lon < -98.0) { AmeriqueNord } else { AmeriqueSud };
    }
    if (62.0..67.5).contains(&lat) && (-26.0..-12.0).contains(&lon) {
        return Islande;
    }
    if lon < -12.0 && lat > 58.0 {
        return AmeriqueNord; // le Groenland
    }
    // Le Japon, sans la Coree ni l'Oural d'en face.
    if (24.0..46.0).contains(&lat) && (128.6..149.0).contains(&lon) && (lon > 129.8 || lat < 34.5) && lat < 34.6 + (lon - 129.8) * 1.25 {
        return Japon;
    }
    if lat < -10.5 && lon > 110.0 {
        return Oceanie;
    }
    let europe = lat > 36.0 && lon < 60.0 && !(lat < 37.6 && lon < 11.5 && lon > -1.0) && !(lat < 41.0 && lon > 45.0);
    if europe {
        return Europe;
    }
    if lon < 60.0 && lat < 38.0 {
        return Afrique;
    }
    if lat > 40.0 || (lat > 34.0 && lon < 112.0) {
        return AsieNord;
    }
    AsieSud
}

/// La limite des arbres a cette latitude, en metres : 4 200 m sous les tropiques, 2 300 m dans les Alpes, le niveau de la
/// mer au bout de la Siberie.
pub fn limite_des_arbres(lat: f64) -> f64 {
    let a = lat.abs();
    if a < 25.0 {
        4200.0
    } else if a < 46.0 {
        4200.0 - (a - 25.0) * (1900.0 / 21.0)
    } else {
        (2300.0 - (a - 46.0) * (2100.0 / 25.0)).max(0.0)
    }
}

/// Le milieu d'un lieu. `climat` : la classe de Koppen-Geiger (1 a 30 ; 0 en mer).
pub fn milieu(lat: f64, lon: f64, climat: u8, altitude: f64) -> Milieu {
    use Region::*;
    let r = region(lat, lon);
    let tropiques = lat.abs() < 30.0;
    match climat {
        // Au bord de la mer, la grille des climats laisse des trous : le climat le plus courant a cette latitude.
        0 => {
            let c = match lat.abs() as u32 {
                0..=14 => 1,
                15..=24 => 3,
                25..=34 => 14,
                35..=57 => 15,
                58..=66 => 27,
                _ => 29,
            };
            milieu(lat, lon, c, altitude)
        }
        1 | 2 => match r {
            // Les Antilles, l'Amerique centrale, et la cote du Bresil.
            AmeriqueNord => MATA,
            AmeriqueSud if lat > 12.0 || (lat < -8.0 && lon > -42.0) => MATA,
            AmeriqueSud => AMAZONIE,
            Afrique => CONGO,
            _ => JUNGLE_ASIE,
        },
        3 => match r {
            AmeriqueSud | AmeriqueNord => CERRADO,
            Afrique => SAVANE,
            Oceanie => SAVANE_AUSTRALE,
            _ => MOUSSON,
        },
        4 | 5 => match r {
            AmeriqueNord if (34.8..39.6).contains(&lat) && (-113.8..-107.0).contains(&lon) => PLATEAU_ROUGE,
            AmeriqueNord if climat == 4 => SONORA,
            AmeriqueNord => GRAND_BASSIN,
            AmeriqueSud if lat < -37.0 => PATAGONIE,
            AmeriqueSud => ATACAMA,
            Afrique if lat < 0.0 => KALAHARI,
            Oceanie => OUTBACK,
            AsieNord => GOBI,
            Europe | AsieSud if climat == 5 => GOBI,
            _ => SAHARA,
        },
        6 | 7 => match r {
            AmeriqueNord if (34.8..39.6).contains(&lat) && (-113.8..-107.0).contains(&lon) => PLATEAU_ROUGE,
            AmeriqueNord if lon < -112.0 => GRAND_BASSIN,
            AmeriqueNord => GRANDES_PLAINES,
            AmeriqueSud if lat < -30.0 => PATAGONIE,
            AmeriqueSud if altitude > 2500.0 => PUNA,
            AmeriqueSud => CERRADO,
            Afrique if lat > 27.0 => MEDITERRANEE,
            Afrique => SAHEL,
            Oceanie => BUSH,
            Europe if lat < 41.5 => MEDITERRANEE,
            Europe | AsieNord => STEPPE,
            _ if altitude > 3000.0 => TIBET,
            _ => DECCAN,
        },
        8..=10 => match r {
            AmeriqueNord if lat > 41.5 => COTE_PACIFIQUE,
            AmeriqueNord => CALIFORNIE,
            AmeriqueSud if lat < -37.5 => VALDIVIE,
            AmeriqueSud => CALIFORNIE,
            Oceanie => EUCALYPTUS,
            Europe if lat > 45.5 => EUROPE_OUEST,
            Japon => JAPON_SUD,
            _ => MEDITERRANEE,
        },
        11..=16 => match r {
            Europe => alpes(lat, lon, altitude).unwrap_or(EUROPE_OUEST),
            Japon => JAPON_SUD,
            Islande => ISLANDE,
            Oceanie if lon > 160.0 => NOUVELLE_ZELANDE,
            Oceanie => EUCALYPTUS,
            Afrique if tropiques => HAUTS_PLATEAUX,
            Afrique => MEDITERRANEE,
            AmeriqueSud if lat < -37.0 => VALDIVIE,
            AmeriqueSud if climat == 14 && lat < -28.5 => PAMPA,
            AmeriqueSud if climat == 15 && lat < -35.0 => PAMPA,
            AmeriqueSud => MATA,
            AmeriqueNord if lon < -115.0 => COTE_PACIFIQUE,
            AmeriqueNord if lat < 25.0 => MATA,
            AmeriqueNord if lat < 35.5 => SUD_ETATS_UNIS,
            AmeriqueNord => AMERIQUE_EST,
            Austral => ILES_AUSTRALES,
            AsieNord => MANDCHOURIE,
            AsieSud => CHINE,
        },
        17..=28 => {
            let boreal = matches!(climat, 19 | 20 | 23 | 24 | 27 | 28);
            match r {
                AmeriqueNord if lon < -102.0 && lat < 60.0 && altitude > 900.0 => ROCHEUSES,
                AmeriqueNord if boreal || lat > 50.0 => TAIGA_CANADA,
                AmeriqueNord if lon < -115.0 => ROCHEUSES,
                AmeriqueNord if lon < -96.5 => GRANDES_PLAINES,
                AmeriqueNord => AMERIQUE_EST,
                Islande => ISLANDE,
                Europe if boreal && lat > 55.0 => TAIGA_EUROPE,
                Europe => alpes(lat, lon, altitude).unwrap_or(EUROPE_EST),
                Japon => JAPON_NORD,
                AsieNord if boreal || lon < 110.0 && lat > 46.0 => TAIGA_SIBERIE,
                AsieNord | AsieSud if lon < 100.0 && lat < 40.0 => TIBET,
                AsieNord if lon < 105.0 => TAIGA_SIBERIE,
                AsieNord | AsieSud => MANDCHOURIE,
                Oceanie => NOUVELLE_ZELANDE,
                AmeriqueSud => VALDIVIE,
                Afrique => HAUTS_PLATEAUX,
                Austral => ILES_AUSTRALES,
            }
        }
        29 => match r {
            Islande => ISLANDE,
            AmeriqueSud => PUNA,
            Europe if lat < 60.0 => ALPAGE,
            Afrique => PUNA,
            Oceanie => ALPAGE,
            Japon => ALPAGE,
            AmeriqueNord if lat < 58.0 && lon < -95.0 => ALPINE_ROCHEUSES,
            AsieNord | AsieSud if lat < 47.0 => TIBET,
            Austral => ILES_AUSTRALES,
            _ if lat < 0.0 => ILES_AUSTRALES,
            _ => TOUNDRA,
        },
        _ => GLACES,
    }
}

/// Les montagnes d'Europe, par etage : la foret de montagne, puis les melezes et les aroles.
fn alpes(lat: f64, lon: f64, altitude: f64) -> Option<Milieu> {
    let ici = (43.4..49.0).contains(&lat) && (4.8..17.5).contains(&lon) || (42.0..50.0).contains(&lat) && (17.5..27.0).contains(&lon) || (42.0..43.5).contains(&lat) && (-2.0..3.0).contains(&lon);
    match altitude as i32 {
        _ if !ici => None,
        ..=749 => None,
        750..=1549 => Some(ALPES_MONTAGNE),
        _ => Some(ALPES_SUBALPINES),
    }
}

/// La mer d'un lieu.
pub fn mer(lat: f64) -> Milieu {
    match lat.abs() as u32 {
        0..=27 => MER_CHAUDE,
        28..=46 => MER_TEMPEREE,
        47..=64 => MER_FROIDE,
        _ => MER_POLAIRE,
    }
}

/// Ce qui couvre le sol d'une colonne.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Couvert {
    /// Rien : l'eau, la neige, la roche nue.
    Rien,
    Foret,
    Fourre,
    Herbe,
    /// Le sol nu ou presque.
    Nu,
    Marais,
    Mangrove,
    Toundra,
    Plage,
}

/// La part de foret (sur 100) que le climat donnerait aux champs et aux villes, rendus a la nature ; le reste est en
/// herbe, ou en fourre (`fourre`).
pub fn foret_naturelle(m: Milieu) -> (u8, u8) {
    match m {
        AMAZONIE | CONGO | JUNGLE_ASIE | MATA => (95, 5),
        MOUSSON | CHINE | JAPON_SUD | JAPON_NORD | EUROPE_OUEST | EUROPE_EST | AMERIQUE_EST | SUD_ETATS_UNIS | COTE_PACIFIQUE | VALDIVIE | NOUVELLE_ZELANDE | ALPES_MONTAGNE => (80, 8),
        MANDCHOURIE | TAIGA_SIBERIE | TAIGA_EUROPE | TAIGA_CANADA | ROCHEUSES | EUCALYPTUS | ALPES_SUBALPINES => (72, 10),
        HAUTS_PLATEAUX => (35, 25),
        MEDITERRANEE | CALIFORNIE => (40, 35),
        CERRADO | SAVANE_AUSTRALE | DECCAN => (22, 28),
        SAVANE => (12, 20),
        BUSH | SAHEL => (6, 40),
        PAMPA | GRANDES_PLAINES | STEPPE | PATAGONIE => (2, 8),
        SAHARA | KALAHARI | OUTBACK | SONORA | GRAND_BASSIN | PLATEAU_ROUGE | ATACAMA | GOBI => (0, 35),
        _ => (0, 10),
    }
}

/// Un milieu ou presque rien ne pousse faute d'eau.
pub fn desert(m: Milieu) -> bool {
    matches!(m, SAHARA | KALAHARI | OUTBACK | SONORA | GRAND_BASSIN | PLATEAU_ROUGE | ATACAMA | GOBI)
}

/// Un milieu chaud toute l'annee.
pub fn chaud(m: Milieu) -> bool {
    matches!(m, MER_CHAUDE | AMAZONIE | CONGO | JUNGLE_ASIE | CERRADO | SAVANE | MOUSSON | SAVANE_AUSTRALE | SAHEL | DECCAN | MATA)
}

/// Un milieu froid : ses marais sont des tourbieres.
pub fn froid(m: Milieu) -> bool {
    matches!(m, TAIGA_SIBERIE | TAIGA_EUROPE | TAIGA_CANADA | TOUNDRA | ISLANDE | ALPAGE | TIBET | PUNA | ALPINE_ROCHEUSES | ILES_AUSTRALES | GLACES | MER_POLAIRE | ROCHEUSES | ALPES_SUBALPINES)
}

/// Le houppier d'une foret pleine, vu de loin : la part du sol qu'il couvre (sur 100) et sa hauteur moyenne, en metres.
pub fn houppiers(m: Milieu) -> (u8, u8) {
    match m {
        AMAZONIE | CONGO | JUNGLE_ASIE => (92, 14),
        MATA | CHINE | COTE_PACIFIQUE | JAPON_SUD => (85, 13),
        SAVANE | CERRADO | SAHEL | DECCAN | SAVANE_AUSTRALE | BUSH => (40, 7),
        MEDITERRANEE | CALIFORNIE => (55, 6),
        TAIGA_SIBERIE | TAIGA_CANADA | TAIGA_EUROPE | ROCHEUSES | ALPES_SUBALPINES => (62, 11),
        SAHARA | SONORA | KALAHARI | OUTBACK | GRAND_BASSIN | PLATEAU_ROUGE | ATACAMA | GOBI => (20, 4),
        TOUNDRA | ISLANDE | ALPAGE | TIBET | PUNA | GLACES | ILES_AUSTRALES | ALPINE_ROCHEUSES => (20, 5),
        _ => (75, 10),
    }
}

/// Une pile de roches : ses couches, qui se repetent de bas en haut, chacune et son epaisseur en metres.
pub type Pile = u8;
pub const MEUBLE: Pile = 0;
pub const GRES: Pile = 1;
pub const CANYON: Pile = 2;
pub const MIXTE: Pile = 3;
pub const CARBONATES: Pile = 4;
pub const BASALTES: Pile = 5;
pub const ANDESITES: Pile = 6;
pub const RHYOLITES: Pile = 7;
pub const GABBROS: Pile = 8;
pub const GRANITES: Pile = 9;
pub const DIORITES: Pile = 10;
pub const GNEISS: Pile = 11;
pub const EVAPORITES: Pile = 12;
pub const FOND_MARIN: Pile = 13;
pub const ROUGE: Pile = 14;

pub static PILES: [&[(Matiere, i32)]; 15] = {
    use Matiere::*;
    [
        &[(Molasse, 26), (GresCreme, 14), (Argile, 5)],
        &[(GresCreme, 34), (ArdoiseBleue, 16), (Molasse, 28)],
        // Du fond du Grand Canyon au plateau : schistes, gres rouges, calcaires clairs.
        &[(GresRouge, 46), (GresCreme, 22), (GresRouge, 30), (CalcaireJaune, 18), (GresRouge, 38), (ArdoiseNoire, 9), (GresCreme, 28)],
        &[(Calcaire, 30), (ArdoiseNoire, 14), (Molasse, 26), (CalcaireJaune, 12)],
        &[(Calcaire, 42), (CalcaireJaune, 26), (Calcaire, 30), (Argile, 4)],
        &[(Basalte, 48), (Tuf, 5), (Basalte, 30)],
        &[(Andesite, 44), (Tuf, 9), (Basalte, 12)],
        &[(Tuf, 40), (Andesite, 14)],
        &[(Diorite, 30), (Basalte, 40)],
        &[(Granite, 160), (GraniteRose, 60)],
        &[(Diorite, 80), (Granite, 60)],
        &[(Gneiss, 64), (ArdoiseNoire, 14), (Gneiss, 50), (Marbre, 8)],
        &[(Gypse, 14), (SelGemme, 26), (Argile, 8), (Gypse, 10)],
        &[(Basalte, 80)],
        &[(GresRouge, 70), (GresCreme, 8)],
    ]
};

/// La pile de roches d'un lieu, selon la classe GLiM (1 a 16) et le milieu.
pub fn pile(roche: u8, m: Milieu) -> Pile {
    match (roche, m) {
        (1 | 3 | 5 | 6, PLATEAU_ROUGE) => CANYON,
        (1 | 3, OUTBACK | KALAHARI) => ROUGE,
        (1, _) => MEUBLE,
        (2, _) => BASALTES,
        (3, _) => GRES,
        (4, _) => GABBROS,
        (5, _) => MIXTE,
        (6, _) => CARBONATES,
        (7 | 12, _) => RHYOLITES,
        (8, _) => GNEISS,
        (9, _) => GRANITES,
        (10, _) => ANDESITES,
        (13, _) => DIORITES,
        (14, _) => EVAPORITES,
        // Pas de donnee : une ile en mer est presque toujours un volcan ; ailleurs, le vieux socle.
        (_, ISLANDE | ILES_AUSTRALES) => BASALTES,
        (_, JAPON_SUD | JAPON_NORD | JUNGLE_ASIE | NOUVELLE_ZELANDE) => ANDESITES,
        (_, MER_POLAIRE | MER_FROIDE | MER_TEMPEREE | MER_CHAUDE) => FOND_MARIN,
        (_, MEDITERRANEE) => CARBONATES,
        _ => GNEISS,
    }
}

/// La roche d'une pile a une altitude ; `pli` : de combien les couches sont soulevees ici.
#[inline]
pub fn strate(p: Pile, y: i32, pli: i32) -> Matiere {
    let c = PILES[p as usize];
    if c.len() == 1 {
        return c[0].0;
    }
    let total: i32 = c.iter().map(|k| k.1).sum();
    let mut h = (y - pli).rem_euclid(total);
    for k in c {
        if h < k.1 {
            return k.0;
        }
        h -= k.1;
    }
    Matiere::Roche
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_matieres_sont_a_leur_rang() {
        assert!(MATIERES.iter().enumerate().all(|(k, m)| *m as usize == k));
        assert!(MATIERES.len() <= ASPECTS as usize);
        assert!(ASPECTS as usize + MILIEUX * 2 <= 256);
    }

    /// Chaque climat, partout, a un milieu, et les especes d'une region restent chez elle.
    #[test]
    fn chaque_lieu_a_son_milieu() {
        for la in -89..90 {
            for lo in -180..180 {
                for c in 0..=30 {
                    let m = milieu(la as f64 + 0.5, lo as f64 + 0.5, c, 300.0);
                    assert!((m as usize) < MILIEUX && m > MER_CHAUDE, "{la} {lo} {c} : {m}");
                }
            }
        }
        for (nom, lat, lon, c, alt, m) in [
            ("Manaus", -3.1, -60.0, 1, 50.0, AMAZONIE),
            ("Serengeti", -2.3, 34.8, 3, 1500.0, SAVANE),
            ("Sahara", 25.0, 10.0, 4, 800.0, SAHARA),
            ("Tamanrasset", 22.8, 5.5, 4, 1300.0, SAHARA),
            ("Riyad", 24.7, 46.7, 4, 600.0, SAHARA),
            ("Uluru", -25.3, 131.0, 4, 515.0, OUTBACK),
            ("Grand Canyon", 36.1, -112.1, 7, 2100.0, PLATEAU_ROUGE),
            ("Iakoutsk", 62.0, 129.7, 28, 100.0, TAIGA_SIBERIE),
            ("Reykjavik", 64.1, -21.9, 16, 20.0, ISLANDE),
            ("Paris", 48.8, 2.3, 15, 60.0, EUROPE_OUEST),
            ("Zermatt", 46.0, 7.75, 27, 1700.0, ALPES_SUBALPINES),
            ("Tokyo", 35.7, 139.7, 14, 20.0, JAPON_SUD),
            ("Sapporo", 43.1, 141.3, 26, 20.0, JAPON_NORD),
            ("Seoul", 37.5, 127.0, 21, 40.0, MANDCHOURIE),
            ("Vladivostok", 43.1, 131.9, 22, 40.0, MANDCHOURIE),
            ("Lhassa", 29.6, 91.1, 29, 4500.0, TIBET),
            ("Sydney", -33.8, 151.0, 14, 40.0, EUCALYPTUS),
            ("Athenes", 38.0, 23.7, 8, 100.0, MEDITERRANEE),
            ("Alger", 36.6, 3.0, 8, 100.0, MEDITERRANEE),
            ("Winnipeg", 49.9, -97.1, 26, 240.0, GRANDES_PLAINES),
            ("Boston", 42.3, -71.3, 26, 40.0, AMERIQUE_EST),
            ("Nuuk", 64.2, -51.5, 29, 50.0, TOUNDRA),
        ] {
            assert_eq!(milieu(lat, lon, c, alt), m, "{nom}");
        }
    }

    #[test]
    fn les_strates_se_suivent() {
        assert_eq!(strate(CARBONATES, 0, 0), Matiere::Calcaire);
        assert_eq!(strate(CARBONATES, 50, 0), Matiere::CalcaireJaune);
        assert_eq!(strate(CARBONATES, 50, 50), Matiere::Calcaire);
        for p in 0..PILES.len() as u8 {
            assert!((-5000..5000).all(|y| strate(p, y, 17) != Matiere::Roche));
        }
        assert_eq!((pile(2, ISLANDE), pile(6, ALPES_MONTAGNE)), (BASALTES, CARBONATES));
    }
}
