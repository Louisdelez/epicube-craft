//! Les ecoregions de la Terre (docs/plan-terre/08-richesses-et-vie.md) : 847 regions ou vivent ensemble les memes
//! plantes et les memes betes (RESOLVE Ecoregions 2017), et les vrais arbres de chacune (EcoregionsTreeFinder).
//!
//! `donnees/ecoregions.bin` : une grille de 1/40 de degre (2,8 km), ligne par ligne depuis 90° N et 180° O, en suites
//! (longueur, numero). Les bords se melent : `melee` ecarte un peu l'endroit demande, au hasard de la place.
use super::contrees::{flore, Flore, Plantes};
use super::milieu::{self as m, Milieu, MILIEUX};
use crate::apport as ap;
use crate::blocks::B;
use crate::trees::{self as tr, ailleurs, Forme};
use crate::woods as w;
use std::sync::OnceLock;

/// Une ecoregion ; 0 : aucune (la mer, un ilot trop petit).
pub type Eco = u16;
pub const COMBIEN: usize = 849;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Royaume {
    Palearctique,
    Nearctique,
    Afrotropical,
    Neotropical,
    Australasie,
    Indomalais,
    Oceanie,
    Antarctique,
    Aucun,
}

#[derive(Clone, Copy, Debug)]
pub struct Fiche {
    pub nom: &'static str,
    pub royaume: Royaume,
    /// Le numero de son biome, de 1 (forets humides des tropiques) a 14 (mangroves).
    pub biome: u8,
}

/// Les quatorze biomes, dans l'ordre de leurs numeros.
pub const BIOMES: [&str; 15] = [
    "",
    "Forêt tropicale humide",
    "Forêt tropicale sèche",
    "Forêt tropicale de conifères",
    "Forêt tempérée de feuillus",
    "Forêt tempérée de conifères",
    "Taïga",
    "Savane",
    "Prairie tempérée",
    "Prairie inondée",
    "Prairie de montagne",
    "Toundra",
    "Forêt et maquis méditerranéens",
    "Désert",
    "Mangrove",
];

struct Grille {
    /// Cases par degre.
    pas: usize,
    /// Ou commence chaque ligne dans `suites`.
    lignes: Vec<u32>,
    /// (la colonne ou la suite finit, l'ecoregion).
    suites: Vec<(u16, Eco)>,
}

fn grille() -> &'static Grille {
    static G: OnceLock<Grille> = OnceLock::new();
    G.get_or_init(|| {
        const F: &[u8] = include_bytes!("../../donnees/ecoregions.bin");
        let n = |k: usize| u32::from_le_bytes([F[k], F[k + 1], F[k + 2], F[k + 3]]) as usize;
        let brut = miniz_oxide::inflate::decompress_to_vec(&F[12..]).unwrap_or_default();
        let pas = n(4);
        let (mut i, mut g) = (0, Grille { pas, lignes: vec![0], suites: Vec::new() });
        let mut lire = || {
            let (mut v, mut s) = (0usize, 0);
            while let Some(&c) = brut.get(i) {
                i += 1;
                v |= ((c & 127) as usize) << s;
                s += 7;
                if c < 128 {
                    break;
                }
            }
            v
        };
        for _ in 0..180 * pas {
            let mut x = 0;
            while x < 360 * pas {
                let l = lire().max(1);
                x += l;
                g.suites.push((x.min(360 * pas) as u16, lire() as Eco));
            }
            g.lignes.push(g.suites.len() as u32);
        }
        g
    })
}

fn case(l: i64, c: i64) -> Eco {
    let g = grille();
    let (h, large) = (180 * g.pas as i64, 360 * g.pas as i64);
    let (l, c) = (l.clamp(0, h - 1) as usize, c.rem_euclid(large) as u16);
    let s = &g.suites[g.lignes[l] as usize..g.lignes[l + 1] as usize];
    s.get(s.partition_point(|x| x.0 <= c)).map_or(0, |x| x.1)
}

fn place(lat: f64, lon: f64) -> (i64, i64) {
    let p = grille().pas as f64;
    (((90.0 - lat) * p).floor() as i64, ((lon + 180.0) * p).floor() as i64)
}

/// L'ecoregion d'un endroit, ou celle de la cote la plus proche, jusqu'a une dizaine de kilometres.
pub fn en(lat: f64, lon: f64) -> Eco {
    let (l, c) = place(lat, lon);
    let ici = case(l, c);
    if ici != 0 {
        return ici;
    }
    // Vers le nord, un degre de longitude raccourcit : on cherche plus large.
    let kx = (1.0 / lat.to_radians().cos().max(0.05)).min(8.0);
    for r in 1..=4i64 {
        for k in 0..8 * r {
            let (dl, dc) = match k / (2 * r) {
                0 => (-r, k - r),
                1 => (k - 3 * r, r),
                2 => (r, 5 * r - k),
                _ => (7 * r - k, -r),
            };
            let e = case(l + dl, c + (dc as f64 * kx) as i64);
            if e != 0 {
                return e;
            }
        }
    }
    0
}

/// L'ecoregion de ce point meme ; 0 en mer.
pub fn point(lat: f64, lon: f64) -> Eco {
    let (l, c) = place(lat, lon);
    case(l, c)
}

/// La mer est-elle a quelques kilometres ?
pub fn cote(lat: f64, lon: f64) -> bool {
    let (l, c) = place(lat, lon);
    (-2..=2).any(|a| (-2..=2).any(|b| case(l + a, c + b) == 0))
}

/// La meme, avec des bords fondus sur quelques kilometres ; `n` : un nombre au hasard, tire de la place.
pub fn melee(lat: f64, lon: f64, n: u32) -> Eco {
    let f = |v: u32| (v % 1024) as f64 / 1023.0 - 0.5;
    let (a, b) = (f(n) * f(n >> 20).abs() * 0.16, f(n >> 10) * f(n >> 21).abs() * 0.16);
    en(lat + a, lon + b / lat.to_radians().cos().max(0.05))
}

pub fn fiche(e: Eco) -> Option<&'static Fiche> {
    static T: OnceLock<Vec<Option<Fiche>>> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = vec![None; COMBIEN];
        for l in include_str!("../../donnees/ecoregions.txt").lines() {
            let v: Vec<&'static str> = l.splitn(4, ';').collect();
            let [k, r, b, nom] = v[..] else { continue };
            use Royaume::*;
            let royaume = [Palearctique, Nearctique, Afrotropical, Neotropical, Australasie, Indomalais, Oceanie, Antarctique, Aucun][r.parse::<usize>().unwrap_or(8).min(8)];
            t[k.parse::<usize>().unwrap_or(0)] = Some(Fiche { nom, royaume, biome: b.parse().unwrap_or(0) });
        }
        t
    })
    .get(e as usize)?
    .as_ref()
}

/// L'arbre que nomme `donnees/arbres.txt` : une essence des autres pays (« epicea », « epicea.1 »), ou un arbre du Japon.
fn arbre(mot: &str) -> Option<Forme> {
    Some(match mot {
        "hinoki" => tr::HINOKI,
        "sugi" => tr::SUGI,
        "sugi_fin" => tr::SLIM_SUGI,
        "kusu" => tr::KUSU,
        "kusu_buisson" => tr::KUSU_BUSH,
        "keyaki" => tr::KEYAKI,
        "sakura" => tr::SAKURA,
        "shirakaba" => tr::SHIRAKABA,
        "kaede" => tr::KAEDE,
        "kaede_or" => tr::KAEDE_GOLD,
        "matsu" => tr::MATSU,
        "yanagi" => tr::YANAGI,
        _ => {
            let (mot, v) = mot.split_once('.').unwrap_or((mot, "0"));
            ailleurs(w::PREMIERE + w::NEUVES.iter().position(|n| n.mot == mot)? as w::Essence, v.parse().ok()?)
        }
    })
}

/// L'essence que nomme un arbre de `donnees/arbres.txt`.
pub fn essence(mot: &str) -> Option<w::Essence> {
    Some(match mot {
        "hinoki" => w::HINOKI,
        "sugi" => w::SUGI,
        "kusu" => w::KUSU,
        "keyaki" => w::KEYAKI,
        "sakura" => w::SAKURA,
        "shirakaba" => w::SHIRAKABA,
        "kaede" => w::KAEDE,
        "matsu" => w::MATSU,
        "yanagi" => w::YANAGI,
        _ => w::PREMIERE + w::NEUVES.iter().position(|n| n.mot == mot)? as w::Essence,
    })
}

/// Les arbres observes dans une ecoregion, et leur part.
pub fn arbres(e: Eco) -> &'static [(Forme, u32)] {
    static T: OnceLock<Vec<Vec<(Forme, u32)>>> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = vec![Vec::new(); COMBIEN];
        for l in include_str!("../../donnees/arbres.txt").lines() {
            let Some((k, v)) = l.split_once(';') else { continue };
            t[k.parse::<usize>().unwrap_or(0)] = v.split(',').filter_map(|x| x.split_once(':')).filter_map(|(a, n)| Some((arbre(a)?, n.parse().ok()?))).collect();
        }
        t
    })
    .get(e as usize)
    .map_or(&[], |v| v)
}

/// La plante que nomme `donnees/flore.txt` : une plante d'un pays ou de la vraie Terre, ou une fleur du Japon.
pub fn plante(mot: &str) -> Option<B> {
    use crate::flowers::*;
    Some(match mot {
        "tanpopo" => TANPOPO,
        "azami" => AZAMI,
        "nazuna" => NAZUNA,
        "nadeshiko" => NADESHIKO,
        "kikyo" => KIKYO,
        "suzuran" => SUZURAN,
        "shirayuri" => SHIRAYURI,
        "nojigiku" => NOJIGIKU,
        "kakitsubata" => KAKITSUBATA,
        "tsutsuji" => TSUTSUJI,
        "fougere" => crate::blocks::WARABI,
        "zenmai" => crate::blocks::ZENMAI,
        "cactus" => crate::blocks::CACTUS,
        _ => ap::BLOCS + ap::NEUFS.iter().position(|n| n.mot == mot)? as B,
    })
}

/// Les plantes observees dans une ecoregion, et leur part.
pub fn plantes(e: Eco) -> &'static [(B, u32)] {
    static T: OnceLock<Vec<Vec<(B, u32)>>> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = vec![Vec::new(); COMBIEN];
        for l in include_str!("../../donnees/flore.txt").lines() {
            let Some((k, v)) = l.split_once(';') else { continue };
            t[k.parse::<usize>().unwrap_or(0)] = v.split(',').filter_map(|x| x.split_once(':')).filter_map(|(a, n)| Some((plante(a)?, n.parse().ok()?))).collect();
        }
        t
    })
    .get(e as usize)
    .map_or(&[], |v| v)
}

/// Ou pousse une plante : les lettres de `donnees/plantes.txt`.
fn lieux(b: B) -> &'static str {
    static T: OnceLock<Vec<(B, &'static str)>> = OnceLock::new();
    T.get_or_init(|| include_str!("../../donnees/plantes.txt").lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once(';')).filter_map(|(m, o)| Some((plante(m)?, o))).collect()).iter().find(|x| x.0 == b).map_or("", |x| x.1)
}

/// Les plantes d'un milieu dans une ecoregion ; et celles de ses marais.
pub struct Herbier(pub Flore, pub Plantes);

/// Les herbes et les fougeres : le fond d'un tapis de plantes, dont les fleurs se detachent.
pub fn herbe(b: B) -> bool {
    use crate::blocks::*;
    matches!(b, TALLGRASS | WARABI | ZENMAI | KARESHIBA | KAREKI) || [KAYA, KARE_SUSUKI, SASA, ap::HERBE_BISON, ap::BARBON, ap::ARMOISE].contains(&b)
}

/// Les vraies plantes de l'endroit, parmi les herbes du milieu ; `None` : pas de donnees.
pub fn herbier(e: Eco, mil: Milieu) -> Option<&'static Herbier> {
    static T: OnceLock<Vec<OnceLock<Option<Herbier>>>> = OnceLock::new();
    let t = T.get_or_init(|| (0..COMBIEN * MILIEUX).map(|_| OnceLock::new()).collect());
    t.get(e as usize * MILIEUX + mil as usize)?
        .get_or_init(|| {
            use crate::blocks::*;
            let vraies = plantes(e);
            if vraies.is_empty() {
                return None;
            }
            let gele = matches!(mil, m::ALPAGE | m::TOUNDRA | m::ISLANDE | m::ALPINE_ROCHEUSES | m::TIBET | m::PUNA | m::TAIGA_SIBERIE | m::TAIGA_EUROPE | m::TAIGA_CANADA | m::ALPES_SUBALPINES | m::ILES_AUSTRALES);
            // Les herbes et les fougeres du milieu restent le fond ; ses fleurs laissent la place aux vraies.
            let meler = |(part, liste): Plantes, lieu: char, sol: B, pour_cent: u32, de_plus: u32| -> Plantes {
                let ici: Vec<(B, u32)> = vraies
                    .iter()
                    .copied()
                    .filter(|p| {
                        let l = lieux(p.0);
                        l.contains(lieu) && !(l.contains('c') && !m::chaud(mil)) && !(l.contains('f') && !gele) && crate::items::support_ok(p.0, sol)
                    })
                    .collect();
                if part == 0 || ici.is_empty() {
                    return (part, liste);
                }
                let mut v: Vec<(B, u32)> = liste.iter().filter(|p| herbe(p.0)).map(|&(b, n)| (b, n * 1000)).collect();
                let (herbes, fleurs) = (v.iter().map(|x| x.1).sum::<u32>().max(1000), ici.iter().map(|x| x.1).sum::<u32>().max(1));
                // Tant pour cent du tout.
                let total = herbes as u64 * pour_cent as u64 / (100 - pour_cent) as u64;
                v.extend(ici.iter().map(|&(b, n)| (b, (total * n as u64 / fleurs as u64) as u32)).filter(|x| x.1 > 0));
                (part + de_plus, Box::leak(v.into_boxed_slice()))
            };
            let f = flore(mil);
            let marais = meler((520, &[(TALLGRASS, 6), (ap::QUENOUILLE, 4), (KAYA, 3)]), 'm', GRASS, 35, 0);
            let neuf = Flore { foret: f.foret, fourre: f.fourre, isoles: f.isoles, sousbois: meler(f.sousbois, 's', GRASS, 28, 10), buissons: meler(f.buissons, 'b', GRASS, 26, 0), pre: meler(f.pre, 'p', GRASS, 18, 0), sec: meler(f.sec, 'd', SAND, 60, 6) };
            Some(Herbier(neuf, if gele { (0, &[]) } else { marais }))
        })
        .as_ref()
}

/// Cet arbre supporte-t-il ce climat ? Les listes viennent de regions entieres, de la plaine aux cimes.
fn convient(f: Forme, m: Milieu) -> bool {
    use w::*;
    let e = tr::essence(f);
    let gele = matches!(m, m::ALPES_SUBALPINES | m::ALPAGE | m::TAIGA_EUROPE | m::TAIGA_SIBERIE | m::TAIGA_CANADA | m::TOUNDRA | m::ISLANDE | m::ALPINE_ROCHEUSES | m::TIBET);
    let doux = m::chaud(m) || m::desert(m) || matches!(m, m::MEDITERRANEE | m::CALIFORNIE | m::PAMPA | m::CHINE | m::JAPON_SUD | m::SUD_ETATS_UNIS | m::NOUVELLE_ZELANDE | m::VALDIVIE | m::BUSH | m::EUCALYPTUS | m::HAUTS_PLATEAUX | m::DECCAN | m::SAHEL);
    match e {
        PALMIER | BAOBAB | FROMAGER | MERANTI | TECK | ACAJOU | EBENIER | DRAGONNIER => m::chaud(m) || m::desert(m) || matches!(m, m::SAHEL | m::DECCAN | m::HAUTS_PLATEAUX | m::CHINE | m::MEDITERRANEE | m::SUD_ETATS_UNIS | m::CALIFORNIE | m::NOUVELLE_ZELANDE) && e == PALMIER,
        JACARANDA | FOUGERE_ARBORESCENTE | KAURI | EUCALYPTUS | OLIVIER | MIKAN | AVOCATIER => doux,
        KUSU => doux,
        ACACIA | MESQUITE => doux && !matches!(m, m::VALDIVIE | m::NOUVELLE_ZELANDE),
        EPICEA | SAPIN_BLANC | MELEZE | AROLE => !m::chaud(m) && !m::desert(m),
        CHENE_BLANC | HETRE | FRENE | TILLEUL | SYCOMORE | CHATAIGNIER | NOYER | HICKORY | KEYAKI | KAEDE | CERISIER | POMMIER | SAKURA => !gele,
        _ => true,
    }
}

/// Un petit arbre ou un buisson : il pousse aussi dans les fourres et loin des forets.
fn bas(f: Forme) -> bool {
    use w::*;
    f == tr::KUSU_BUSH || matches!(tr::essence(f), ACACIA | GENEVRIER | OLIVIER | MESQUITE | TAMARIS | SAXAOUL | AULNE | YANAGI | EBENIER | DRAGONNIER | CORNOUILLER | POMMIER | CERISIER | PALMIER)
}

fn geant(f: Forme) -> bool {
    use w::*;
    matches!(tr::essence(f), MERANTI | FROMAGER | KAURI | SEQUOIA | SEQUOIA_COTIER | DOUGLAS | ARAUCARIA)
}

/// Les arbres d'une ecoregion dans un milieu : ceux de la foret, ceux des fourres, ceux qui poussent isoles.
pub struct Peuplement {
    pub foret: Vec<(Forme, u32)>,
    pub fourre: Vec<(Forme, u32)>,
    pub isoles: Vec<(Forme, u32)>,
}

/// Les vrais arbres de l'endroit ; `None` : pas de donnees, la liste du milieu fait foi.
pub fn peuplement(e: Eco, mil: Milieu) -> Option<&'static Peuplement> {
    static T: OnceLock<Vec<OnceLock<Option<Peuplement>>>> = OnceLock::new();
    let t = T.get_or_init(|| (0..COMBIEN * MILIEUX).map(|_| OnceLock::new()).collect());
    t.get(e as usize * MILIEUX + mil as usize)?
        .get_or_init(|| {
            let f = flore(mil);
            // Une liste dit qui est la, pas qui domine : ce que le milieu met deja en avant compte trois fois.
            let vrais: Vec<(Forme, u32)> = arbres(e).iter().filter(|a| convient(a.0, mil)).map(|&(a, n)| (a, n * if f.foret.1.iter().any(|x| x.0 == a) { 3 } else { 1 })).collect();
            if vrais.iter().map(|a| a.1).sum::<u32>() < 20 {
                return None;
            }
            // Les arbres dont une seule forme se compte : on y mele la grande.
            let mut foret = vrais.clone();
            for (petit, grand, part) in [(tr::KUSU, tr::GIANT_KUSU, 5), (ailleurs(w::CHENE_BLANC, 0), ailleurs(w::CHENE_BLANC, 1), 4), (ailleurs(w::EPICEA, 0), ailleurs(w::EPICEA, 1), 4), (ailleurs(w::DOUGLAS, 0), ailleurs(w::DOUGLAS, 2), 4), (ailleurs(w::SEQUOIA_COTIER, 0), ailleurs(w::SEQUOIA_COTIER, 2), 2), (tr::SHIRAKABA, tr::TALL_SHIRAKABA, 4)] {
                if petit == tr::KUSU && !m::chaud(mil) {
                    continue;
                }
                if let Some(n) = vrais.iter().find(|a| a.0 == petit).map(|a| a.1 / part).filter(|n| *n > 0) {
                    foret.push((grand, n));
                }
            }
            let petits = |autres: u32| -> Vec<(Forme, u32)> { vrais.iter().filter(|a| !geant(a.0)).map(|&(a, n)| (a, if bas(a) { n * 4 } else { n * autres })).filter(|a| a.1 > 0).collect() };
            let (fourre, isoles) = (petits(1), petits(3));
            Some(Peuplement { foret, fourre: if fourre.is_empty() { vrais.clone() } else { fourre }, isoles: if isoles.is_empty() { vrais.clone() } else { isoles } })
        })
        .as_ref()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_lieu_a_son_ecoregion() {
        for (nom, lat, lon) in [
            ("Prairies volcaniques du Serengeti", -2.8875, 36.8125), ("Taïga de Sibérie orientale", 62.0, 125.0), ("Cerrado", -14.0, -47.5),
            ("Forêt calédonienne d'Écosse", 57.2, -4.6), ("Forêts sèches caducifoliées de Madagascar", -17.0, 45.0),
        ] {
            let f = fiche(en(lat, lon));
            assert_eq!(f.map(|f| f.nom), Some(nom), "{lat} {lon}");
        }
        assert_eq!(en(0.0, -30.0), 0, "l'Atlantique");
        assert_eq!(fiche(en(-13.45, 48.3)).map(|f| f.royaume), Some(Royaume::Afrotropical), "Nosy Be");
        assert_eq!(fiche(en(-17.6, -149.5)).map(|f| f.royaume), Some(Royaume::Oceanie), "Tahiti");
        assert!((1..COMBIEN as Eco).filter(|e| fiche(*e).is_some()).count() == 847);
        assert!((0..COMBIEN as Eco).filter_map(fiche).all(|f| (1..15).contains(&f.biome) && !f.nom.is_empty()));
    }

    /// Chaque mot du fichier est un arbre du jeu, et les grands noms sont chez eux.
    #[test]
    fn les_vrais_arbres_de_chaque_region() {
        for l in include_str!("../../donnees/arbres.txt").lines() {
            for a in l.split_once(';').unwrap().1.split(',') {
                assert!(arbre(a.split_once(':').unwrap().0).is_some(), "{a} n'est pas un arbre");
            }
        }
        let foret = |lat, lon, mil| peuplement(en(lat, lon), mil).unwrap().foret.iter().map(|a| tr::essence(a.0)).collect::<Vec<_>>();
        assert!(foret(41.5, -124.0, m::COTE_PACIFIQUE).contains(&w::SEQUOIA_COTIER), "le nord de la Californie");
        assert!(foret(-35.5, 173.6, m::NOUVELLE_ZELANDE).contains(&w::KAURI), "Northland");
        assert!(foret(1.0, 114.0, m::JUNGLE_ASIE).contains(&w::MERANTI), "Borneo");
        assert!(foret(62.0, 125.0, m::TAIGA_SIBERIE).contains(&w::MELEZE), "la Iakoutie");
        assert!(foret(-54.0, -71.0, m::VALDIVIE).contains(&w::LENGA), "la Terre de Feu");
        assert!(!foret(-3.0, -60.0, m::AMAZONIE).contains(&w::EPICEA));
        assert!(peuplement(0, m::AMAZONIE).is_none());
    }

    #[test]
    fn les_bords_se_melent_sans_aller_loin() {
        let ici = en(48.0, 2.0);
        let autres = (0..500u32).filter(|k| melee(48.0, 2.0, crate::util::hash(*k as i32, 1, 2, 3)) != ici).count();
        assert!(autres < 100, "{autres}");
    }
}
