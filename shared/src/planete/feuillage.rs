//! Les plantes au fil de l'annee (`docs/plan-realisme.md`) : quand les feuilles sortent, se colorent et tombent, en un lieu et a une altitude,
//! dans une annee ordinaire. Le froid les fait tomber, ou la soif ; les autres arbres restent verts. Les seuils viennent des carnets de
//! ceux qui notent ces jours-la chaque annee (MeteoSuisse, l'Agence japonaise, les jardins botaniques).
use super::air::GRADIENT;
use super::neige::{Annee, PAS};
use crate::blocks::B;
use crate::util::hash;
use crate::woods::{self, Essence};
use std::f64::consts::TAU;
use std::sync::OnceLock;

/// Ce qui fait tomber les feuilles d'un arbre. Froid : de combien de degres il le supporte mieux que les autres.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Chute {
    Froid(f32),
    Soif,
}

/// Ce que les arbres sentent d'un lieu, un jour de l'annee.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Arbres {
    /// La temperature ordinaire de ce jour, celle du jour le plus froid et du plus chaud (au niveau de la mer) ; et si elle monte.
    jour: f32,
    froid: f32,
    chaud: f32,
    monte: bool,
    /// L'eau que le sol garde encore (0 a 1), et ce qu'il en a repris depuis son plus sec.
    eau: f32,
    reprise: f32,
    /// Les jours passes depuis le plus chaud de l'annee.
    depuis: i32,
}

fn doux(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Arbres {
    pub fn en(lat: f64, lon: f64, quand: usize) -> Arbres {
        Arbres::de(&Annee::en(lat, lon), lat, quand)
    }

    pub fn de(a: &Annee, lat: f64, quand: usize) -> Arbres {
        let rang = |vers: f64| (0..PAS).max_by(|i, j| (a.degres[*i] * vers).total_cmp(&(a.degres[*j] * vers))).unwrap_or(0);
        let (creux, sommet) = (rang(-1.0), rang(1.0));
        // Le sol est une reserve de quinze centimetres d'eau : la pluie l'emplit, la chaleur et les plantes la vident (Oudin, 2005).
        let (mut eau, mut creux_d_eau) = (75.0f64, 75.0f64);
        for k in 0..PAS + quand + 1 {
            let avant = eau;
            let k = k % PAS;
            let jour = (k as f64 + 0.5) / PAS as f64;
            let soleil = rayons(lat, jour);
            let seche = (soleil / 2.45 * (a.degres(a.sol, k) + 5.0) / 100.0).max(0.0) * 365.25 / PAS as f64;
            eau = (eau + a.eau[k] - seche * (eau / 75.0).min(1.0)).clamp(0.0, 150.0);
            if eau < avant {
                creux_d_eau = eau;
            }
        }
        Arbres {
            jour: a.degres[quand] as f32,
            froid: a.degres[creux] as f32,
            chaud: a.degres[sommet] as f32,
            monte: (quand + PAS - creux) % PAS < (sommet + PAS - creux) % PAS,
            eau: (eau / 150.0) as f32,
            reprise: ((eau - creux_d_eau) / 150.0) as f32,
            depuis: ((quand + PAS - sommet) % PAS * 365 / PAS) as i32,
        }
    }

    /// A l'altitude `y` : la part de ses feuilles que porte un arbre (0 a 1), et jusqu'ou elles ont jauni (0 a 1).
    pub fn feuilles(&self, y: f32, c: Chute) -> (f32, f32) {
        let Chute::Froid(rustique) = c else { return (doux(0.05, 0.2, self.eau), 1.0 - doux(0.12, 0.35, self.eau)) };
        let (t, froid, chaud) = (self.jour - GRADIENT * y, self.froid - GRADIENT * y, self.chaud - GRADIENT * y);
        let ample = chaud - froid;
        let (part, jaune) = if self.monte {
            let sort = Arbres::sortie(froid, chaud, rustique);
            (doux(sort - 1.5, sort + 2.5, t), 0.0)
        } else {
            let fin = 6.5f32.min(chaud - 8.5).max(froid + 0.08 * ample) - rustique;
            (doux(fin, fin + 3.0, t), 1.0 - doux(fin + 2.5, fin + 6.0, t))
        };
        // La ou l'annee n'a pas d'hiver, rien ne tombe.
        let hiver = Arbres::hiver(froid, chaud);
        (1.0 - (1.0 - part) * hiver, jaune * hiver)
    }

    /// Y a-t-il un hiver (0 a 1) ? Il faut des saisons : les hauts de l'equateur sont froids, mais pareils toute l'annee.
    fn hiver(froid: f32, chaud: f32) -> f32 {
        doux(5.0, 8.0, chaud - froid).max(doux(-10.0, -7.0, -froid) * doux(3.0, 5.0, chaud - froid))
    }

    /// Ce qui fait tomber d'ordinaire les feuilles de ce pays : le froid s'il a un hiver, sinon la soif.
    pub fn d_ici(&self) -> Chute {
        if self.froid < 16.0 && Arbres::hiver(self.froid, self.chaud) > 0.5 { Chute::Froid(0.5) } else { Chute::Soif }
    }
}

impl Arbres {
    /// La temperature ou les feuilles sortent, entre le plus froid et le plus chaud de l'annee.
    fn sortie(froid: f32, chaud: f32, rustique: f32) -> f32 {
        (10.0 + 0.4 * (chaud - 20.0).max(0.0)).min(chaud - 6.0).max(froid + 0.12 * (chaud - froid)) - rustique * 0.5
    }

    /// La part des fleurs d'un arbre qui fleurit, a l'altitude `y` : elles s'ouvrent sur les branches nues, juste avant les feuilles ; aux
    /// premieres pluies, la ou c'est la soif qui les a fait tomber.
    pub fn fleurs(&self, y: f32, c: Chute) -> f32 {
        if c == Chute::Soif {
            return doux(0.01, 0.03, self.reprise) * (1.0 - doux(0.15, 0.21, self.reprise));
        }
        let d = GRADIENT * y;
        let (t, sort) = (self.jour - d, Arbres::sortie(self.froid - d, self.chaud - d, 0.0));
        if self.monte { doux(sort - 2.5, sort - 1.5, t) * (1.0 - doux(sort, sort + 1.0, t)) } else { 0.0 }
    }

    /// Ce que le gel, puis la soif, ont fane de l'herbe a l'altitude `y` (0 : verte ; 1 : de la paille). Sous cinq degres, elle ne pousse plus.
    pub fn herbe(&self, y: f32) -> [f32; 2] {
        [1.0 - doux(-4.0, 5.0, self.jour - GRADIENT * y), 1.0 - doux(0.08, 0.3, self.eau)]
    }

    /// L'age que montre le fruit `b`, quand ses jours l'ont mene a `m` (0 a 3) : il ne murit qu'a sa saison. None : elle est passee, la branche
    /// est nue. (Un buisson garde son bois ; la ou l'annee n'a pas de saisons, il y en a toujours.)
    pub fn fruit(&self, b: B, m: u8) -> Option<u8> {
        let Some((_, [fleurs, verts, murs, fin])) = FRUITS.iter().find(|f| f.0 == b) else { return Some(m) };
        if self.chaud - self.froid < 3.0 {
            return Some(m);
        }
        let buisson = matches!(crate::apport::genre(b), None | Some(crate::apport::Genre::Baies));
        let jour = (self.depuis - fleurs).rem_euclid(365) + fleurs;
        let vu = match jour {
            j if j < *verts => if b == crate::blocks::KOKEMOMO { 1 } else if buisson { 2 } else { 0 },
            j if j < *murs => if buisson || 2 * j < verts + murs { 1 } else { 2 },
            j if j < *fin => 3,
            _ if buisson => 1,
            _ => return None,
        };
        Some((m & 3).min(vu))
    }

    /// L'age de chaque fruit, a cette saison.
    pub fn fruits(&self) -> [Option<u8>; FRUITS.len()] {
        FRUITS.map(|f| self.fruit(f.0, 3))
    }
}

/// L'annee de chaque fruit, en jours comptes du plus chaud de l'ete : ses fleurs, ses fruits verts, ses fruits murs, puis leur fin.
/// (Les calendriers des recoltes de Suisse, du Japon et des Etats-Unis. L'avocat attend des mois sur sa branche : il n'en est pas.)
const FRUITS: [(B, [i32; 4]); 12] = [
    (crate::blocks::KOKEMOMO, [-60, -30, 28, 90]),
    (crate::apport::MYRTILLIER, [-72, -40, -10, 60]),
    (crate::apport::CANNEBERGIER, [-31, -6, 60, 112]),
    (crate::apport::FIGUIER, [-78, -38, 22, 97]),
    (crate::apport::POMMES_BRANCHE, [-88, -60, 28, 108]),
    (crate::apport::PECANS_BRANCHE, [-100, -80, 73, 140]),
    (crate::apport::MIKANS_BRANCHE, [-100, -80, 62, 160]),
    (crate::apport::PLANT_MANOOMIN, [-63, -32, 35, 70]),
    (crate::apport::CERISES_BRANCHE, [-103, -83, -36, 15]),
    (crate::apport::ABRICOTS_BRANCHE, [-114, -98, -25, 35]),
    (crate::apport::NOIX_BRANCHE, [-83, -63, 60, 108]),
    (crate::apport::CHATAIGNES_BRANCHE, [-36, -10, 70, 122]),
];

/// Ce qu'une plante a fleurs montre, a sa saison.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Port {
    Fleurie,
    /// Ses feuilles seules : une touffe, ou un petit buisson qui reste vert.
    Touffe,
    Buisson,
    /// Ce que le gel ou la soif en laissent : des tiges.
    Seche,
    /// Rien : ses petales sont tombes, son bouton n'est pas la.
    Rien,
}

/// L'annee de chaque fleur, en jours comptes du plus chaud de l'ete : les premieres s'ouvrent, les dernieres fanent. Ce sont les mois que
/// donnent les flores de la plaine suisse ; `Arbres::floraison` les accorde a la belle saison d'ailleurs. (Un debut apres la fin : tout
/// l'hiver.)
const FLEURS: [(B, [i32; 2]); 57] = {
    use crate::{apport::*, flowers::*};
    [
        (crate::blocks::FLOWER, [24, 40]),
        (TANPOPO, [-104, -48]),
        (KIN_TANPOPO, [-104, -48]),
        (KAKITSUBATA, [-72, -35]),
        (AZAMI, [-48, 45]),
        (NAZUNA, [-138, -40]),
        (TSUBAKI, [87, -85]),
        (ONIYURI, [-30, 22]),
        (SHIRAYURI, [-45, 10]),
        (NADESHIKO, [-45, 48]),
        (NOJIGIKU, [55, 105]),
        (KIKYO, [-42, 45]),
        (SUZURAN, [-80, -45]),
        (HIMAWARI, [-18, 50]),
        (HAGI, [0, 50]),
        (TSUTSUJI, [-85, -45]),
        (SHAKUYAKU, [-72, -45]),
        (HANABIRA, [-95, -72]),
        (NOBANA, [-108, 58]),
        (crate::blocks::CACTUS_FLOWER, [-72, -28]),
        (LUPIN, [-99, -42]),
        (RUDBECKIE, [-35, 72]),
        (CASTILLEJA, [-75, 45]),
        (ECHINACEE, [-32, 45]),
        (PAVOT, [-112, -50]),
        (TRILLE, [-103, -58]),
        (RHODODENDRON, [-62, 0]),
        (ANCOLIE, [-69, 12]),
        (EDELWEISS, [-32, 85]),
        (GENTIANE_BLEUE, [-112, 18]),
        (NARCISSE, [-112, -55]),
        (COQUELICOT, [-69, 5]),
        (BLEUET, [-54, 42]),
        (MARGUERITE, [-69, 42]),
        (TREFLE, [-74, 72]),
        (BOUTON_D_OR, [-88, 20]),
        (BRUYERE, [10, 80]),
        (LAVANDE, [-35, 25]),
        (CISTE, [-75, -25]),
        (SAUGE, [-70, 25]),
        (DIGITALE, [-43, 18]),
        (EPILOBE, [-26, 42]),
        (PRIMEVERE, [-130, -78]),
        (VIOLETTE, [-135, -82]),
        (ANEMONE, [-130, -80]),
        (TULIPE_SAUVAGE, [-112, -60]),
        (ORCHIDEE, [-70, 0]),
        (SAXIFRAGE, [-75, 40]),
        (LINAIGRETTE, [-75, 45]),
        (DRYADE, [-75, 35]),
        (SILENE, [-70, 50]),
        (ASPHODELE, [-112, -55]),
        (VERGE_D_OR, [5, 85]),
        (ASTER_SAUVAGE, [25, 103]),
        (ASCLEPIADE, [-40, 22]),
        (AIL_SAUVAGE, [-99, -20]),
        (IMMORTELLE, [-38, 35]),
    ]
};

/// Une fleur qui n'est pas ouverte toute l'annee.
pub fn a_sa_saison(b: B) -> bool {
    FLEURS.iter().any(|f| f.0 == b)
}

impl Arbres {
    /// La part des fleurs `b` ouvertes ce jour-la, a l'altitude `y` (0 a 1 ; 1 pour ce qui n'a pas de saison). La belle saison, plus courte
    /// en montagne et au nord, resserre leurs dates autour de l'ete ; plus longue au midi, elle les etale. Sans hiver, elles suivent les pluies.
    pub fn floraison(&self, y: f32, b: B) -> f32 {
        let Some((_, [debut, fin])) = FLEURS.iter().find(|f| f.0 == b) else { return 1.0 };
        let ample = self.chaud - self.froid;
        if ample < 3.0 {
            return 1.0;
        }
        if self.froid >= 16.0 || ample < 5.0 {
            return doux(0.08, 0.3, self.eau);
        }
        // Les jours de plus de cinq degres : deux cent cinquante sur le Plateau suisse.
        let milieu = (self.chaud + self.froid) / 2.0 - GRADIENT * y;
        let belle = (libm::acosf(((5.0 - milieu) * 2.0 / ample).clamp(-1.0, 1.0)) / std::f32::consts::PI * 365.0 / 250.0).clamp(0.3, 1.4);
        let jour = ((self.depuis + 182).rem_euclid(365) - 182) as f32 / belle;
        let passe = |d: i32| doux(d as f32 - 8.0, d as f32 + 8.0, jour);
        if debut <= fin { passe(*debut) * (1.0 - passe(*fin)) } else { passe(*debut).max(1.0 - passe(*fin)) }
    }

    /// Celles de toutes les fleurs, a l'altitude `y`.
    pub fn floraisons(&self, y: f32) -> impl Iterator<Item = f32> + '_ {
        FLEURS.iter().map(move |f| self.floraison(y, f.0))
    }

    /// Ce que montre la plante `b` de la case `p` a cette saison : chacune a son jour, un peu avant ou apres ses voisines.
    pub fn port(&self, b: B, m: u8, p: [i32; 3]) -> Port {
        use crate::{apport::*, flowers::*};
        let double = crate::kusa::double(b);
        let haut = double && m & UPPER != 0;
        let pied = p[1] - haut as i32;
        let sort = |n: u32| hash(p[0], pied, p[2], n) as f32 / u32::MAX as f32;
        let fleurie = self.floraison(pied as f32, b) > 0.01 + 0.98 * sort(0xFE05);
        let passe = petals(b) || b == crate::blocks::CACTUS_FLOWER;
        if fane(b) {
            let [gel, soif] = self.herbe(p[1] as f32);
            let soif = if matches!(b, KAKITSUBATA | LINAIGRETTE | PAPYRUS | QUENOUILLE) { 0.0 } else { soif };
            if 1.0 - (1.0 - gel) * (1.0 - soif) > 0.1 + 0.5 * sort(0xFE04) {
                return if haut || passe { Port::Rien } else { Port::Seche };
            }
        }
        match b {
            _ if fleurie => Port::Fleurie,
            _ if passe => Port::Rien,
            RHODODENDRON | TSUBAKI | TSUTSUJI | BRUYERE | LAVANDE | CISTE | IMMORTELLE => Port::Buisson,
            _ => Port::Touffe,
        }
    }
}

impl Arbres {
    /// Une abeille trouve-t-elle une fleur ouverte sur la plante `b` de la case `p`, ces jours-ci ? (Le cerisier n'en a que quelques jours.)
    pub fn butine(&self, b: B, m: u8, p: [i32; 3]) -> bool {
        match caduc_de(b) {
            Some(c) => matches!(self.montre(c, p), Montre::Fleurs),
            None => self.port(b, m, p) == Port::Fleurie,
        }
    }
}

/// La couleur de l'herbe toute fanee.
pub const PAILLE: u32 = 0xB0A066;

/// Une fleur de plein air, que le gel fane. (Les buissons toujours verts, non.)
pub fn fane(b: B) -> bool {
    use crate::{apport, flowers};
    let verte = matches!(b, apport::RHODODENDRON | apport::CANNEBERGE | apport::FOUGERE_EPEE | apport::SARRACENIE | apport::PALMIER | apport::LOBELIE_GEANTE | apport::PUYA | flowers::TSUBAKI | flowers::TSUTSUJI);
    let seche = matches!(b, apport::TULIPE_SAUVAGE | apport::PAVOT | apport::CASTILLEJA | apport::SAUGE | apport::ASPHODELE | apport::EDELWEISS);
    !verte && (seche || flowers::small(b) || flowers::tall(b) || matches!(b, flowers::NOBANA | apport::MYRTILLIER) || matches!(apport::genre(b), Some(apport::Genre::Plante | apport::Genre::Haute)))
}

/// Un arbre qui perd ses feuilles : ce qui les fait tomber, leur couleur juste avant, et celle de ses branches nues.
#[derive(Clone, Copy, Debug)]
pub struct Caduc {
    pub chute: Chute,
    pub automne: u32,
    pub ramure: u32,
    /// Son image est celle de ses fleurs, ou de ses feuilles d'automne : le vert de ses feuilles d'ete.
    pub ete: Option<u32>,
    pub fleurit: bool,
}

use Chute::{Froid, Soif};
/// Ceux du Japon.
const JAPON: [(Essence, Chute, u32, u32); 5] = [
    (woods::SHIRAKABA, Froid(1.5), 0xDCB432, 0x6E564C),
    (woods::KEYAKI, Froid(0.0), 0xB8692E, 0x6E6054),
    (woods::SAKURA, Froid(0.0), 0xC25B34, 0x5E4A44),
    (woods::YANAGI, Froid(1.0), 0xCDBC4A, 0x93854E),
    (woods::KAEDE, Froid(0.0), 0xC8321E, 0x6C5A50),
];
/// Ceux des autres pays, par leur nom (`woods::NEUVES`) ; leurs branches ont la couleur de leur ecorce.
const AILLEURS: [(&str, Chute, u32); 27] = [
    ("chene_blanc", Froid(0.0), 0xA65A34),
    ("erable_a_sucre", Froid(0.5), 0xE4702A),
    ("hickory", Froid(0.0), 0xD6A42C),
    ("pacanier", Froid(-0.5), 0xC8A63E),
    ("bouleau_a_papier", Froid(1.5), 0xE2B832),
    ("cypres_chauve", Froid(-0.5), 0xAA6430),
    ("cornouiller", Froid(0.0), 0xA23634),
    ("tremble", Froid(1.5), 0xE8B626),
    ("mesquite", Froid(-1.5), 0xAEA650),
    ("pommier", Froid(0.0), 0xBC9A3C),
    ("hetre", Froid(0.0), 0xBA6C2C),
    ("meleze", Froid(2.5), 0xDC9E2E),
    ("chataignier", Froid(0.0), 0xBC8A32),
    ("noyer", Froid(-0.5), 0xB4943C),
    ("tilleul", Froid(0.5), 0xD2B23A),
    ("erable_sycomore", Froid(0.5), 0xC4A23C),
    ("frene", Froid(0.0), 0xBCB24C),
    ("cerisier", Froid(0.0), 0xCC6C32),
    ("abricotier", Froid(0.0), 0xD49434),
    ("aulne", Froid(0.5), 0x7C8440),
    ("lenga", Froid(-1.0), 0xC44E26),
    ("tamaris", Froid(0.0), 0xC48C3C),
    ("acacia", Soif, 0xA29A4C),
    ("baobab", Soif, 0xB09C4C),
    ("fromager", Soif, 0xA89C46),
    ("teck", Soif, 0xAA8A4A),
    ("jacaranda", Soif, 0xB0A44C),
];

/// Ceux dont l'image est celle de leur belle saison : leur vert de l'ete, et si c'est de fleurs qu'ils se parent.
const PARES: [(&str, u32, bool); 5] = [
    ("erable_a_sucre", 0x4E8434, false),
    ("tremble", 0x7EA24A, false),
    ("cornouiller", 0x5A8A42, true),
    ("tamaris", 0x8C9C72, true),
    ("jacaranda", 0x6A9A48, true),
];

/// L'arbre de cette essence, s'il perd ses feuilles.
pub fn caduc(e: Essence) -> Option<&'static Caduc> {
    static TABLE: OnceLock<Vec<Option<Caduc>>> = OnceLock::new();
    let t = TABLE.get_or_init(|| {
        let mut v = vec![None; woods::PREMIERE as usize + woods::NEUVES.len()];
        for (e, chute, automne, ramure) in JAPON {
            // (L'image du cerisier et de l'erable est celle de leur fete ; l'ete, `mesh` leur prete les feuilles du keyaki.)
            let ete = [(woods::SAKURA, 0x4E8436), (woods::KAEDE, 0x6C9C3C)].into_iter().find(|p| p.0 == e).map(|p| p.1);
            v[e as usize] = Some(Caduc { chute, automne, ramure, ete, fleurit: e == woods::SAKURA });
        }
        for (mot, chute, automne) in AILLEURS {
            if let Some(k) = woods::NEUVES.iter().position(|n| n.mot == mot) {
                let pare = PARES.iter().find(|p| p.0 == mot);
                v[woods::PREMIERE as usize + k] = Some(Caduc { chute, automne, ramure: woods::NEUVES[k].ecorce[0], ete: pare.map(|p| p.1), fleurit: pare.is_some_and(|p| p.2) });
            }
        }
        v
    });
    t.get(e as usize)?.as_ref()
}

/// L'arbre de ce feuillage, s'il perd ses feuilles.
pub fn caduc_de(b: B) -> Option<&'static Caduc> {
    caduc(woods::leaves_of(b)?)
}

/// Ce que montre un bloc de feuillage.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Montre {
    /// Ses feuilles, vertes (0) ou de leur couleur d'automne (1).
    Feuilles(f32),
    /// Ses fleurs.
    Fleurs,
    /// Des branches nues.
    Ramure,
}

impl Arbres {
    /// Le feuillage pose en `p`. Un arbre ne change pas d'un coup : une touffe jaunit avant l'autre, et elles tombent une a une.
    pub fn montre(&self, c: &Caduc, p: [i32; 3]) -> Montre {
        let sort = |p: [i32; 3], n: u32| hash(p[0], p[1], p[2], n) as f32 / u32::MAX as f32;
        let (h, y) = (sort(p, 0xFE01), p[1] as f32);
        if c.fleurit && self.fleurs(y, c.chute) > h {
            return Montre::Fleurs;
        }
        let (part, jaune) = self.feuilles(y, c.chute);
        if part <= h * 0.98 + 0.01 {
            return Montre::Ramure;
        }
        let avance = 0.65 * sort(p.map(|v| v >> 2), 0xFE02) + 0.35 * sort(p, 0xFE03);
        Montre::Feuilles((jaune * 1.8 - 0.8 * avance).clamp(0.0, 1.0))
    }

    /// La couleur `c` du bloc `b` de la case `p`, sur une carte, a cette saison.
    pub fn peindre(&self, b: B, c: [u8; 3], p: [i32; 3]) -> [u8; 3] {
        let de = |v: u32| [16, 8, 0].map(|d| (v >> d & 255) as u8);
        let mele = |a: [u8; 3], b: [u8; 3], k: f32| std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * k) as u8);
        if matches!(b, crate::blocks::GRASS | crate::blocks::TALLGRASS) {
            let [gel, soif] = self.herbe(p[1] as f32);
            return mele(c, de(PAILLE), 1.0 - (1.0 - gel) * (1.0 - soif));
        }
        let Some(arbre) = caduc_de(b) else { return c };
        match self.montre(arbre, p) {
            Montre::Fleurs => c,
            Montre::Ramure => de(arbre.ramure),
            Montre::Feuilles(k) => mele(arbre.ete.map_or(c, de), de(arbre.automne), k),
        }
    }
}

/// Ce que le soleil envoie en haut de l'air un jour de l'annee (MJ par metre carre).
fn rayons(lat: f64, jour: f64) -> f64 {
    let d = 0.409 * libm::sin(TAU * jour - 1.39);
    let p = lat.to_radians();
    let h = libm::acos((-libm::tan(p) * libm::tan(d)).clamp(-1.0, 1.0));
    37.6 * (1.0 + 0.033 * libm::cos(TAU * jour)) * (h * libm::sin(p) * libm::sin(d) + libm::cos(p) * libm::cos(d) * libm::sin(h))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque arbre de la table est dans le jeu.
    #[test]
    fn les_arbres_qui_perdent_leurs_feuilles_sont_connus() {
        for (mot, ..) in AILLEURS {
            assert!(woods::NEUVES.iter().any(|n| n.mot == mot), "{mot}");
        }
        assert!(caduc(woods::SUGI).is_none() && caduc(woods::KAEDE).is_some());
        assert!(caduc_de(crate::blocks::LEAVES).is_some() && caduc_de(woods::leaves(woods::MATSU)).is_none() && caduc_de(crate::blocks::STONE).is_none());
    }

    /// Les jours ou les feuilles sortent, et ou l'arbre est nu, contre ceux que l'on note sur place (jour et mois), a trois semaines pres.
    #[test]
    fn les_feuilles_sortent_et_tombent_a_leur_date() {
        let rang = |(j, m): (i32, i32)| ((m - 1) as f64 * 30.44 + j as f64) / 365.25 * PAS as f64;
        type Jour = (i32, i32);
        let lieux: [(&str, f64, f64, f32, Chute, Jour, Jour); 14] = [
            ("Zurich, hetre", 47.37, 8.54, 430.0, Froid(0.0), (25, 4), (8, 11)),
            ("Davos, meleze", 46.81, 9.84, 1560.0, Froid(2.5), (15, 5), (4, 11)),
            ("Kyoto, erable", 35.01, 135.77, 50.0, Froid(0.0), (7, 4), (18, 12)),
            ("Tokyo, cerisier", 35.68, 139.76, 20.0, Froid(0.0), (8, 4), (22, 12)),
            ("Sapporo", 43.06, 141.35, 20.0, Froid(0.0), (5, 5), (12, 11)),
            ("New York", 40.71, -74.0, 10.0, Froid(0.0), (22, 4), (28, 11)),
            ("Moscou, bouleau", 55.75, 37.62, 150.0, Froid(1.5), (3, 5), (15, 10)),
            ("Paris", 48.86, 2.35, 40.0, Froid(0.0), (12, 4), (22, 11)),
            ("Rome", 41.9, 12.5, 20.0, Froid(0.0), (1, 4), (15, 12)),
            ("Lisbonne", 38.7, -9.1, 50.0, Froid(0.0), (20, 3), (20, 12)),
            ("Fairbanks, bouleau", 64.84, -147.7, 140.0, Froid(1.5), (10, 5), (28, 9)),
            ("Yakoutsk, meleze", 62.03, 129.73, 100.0, Froid(2.5), (24, 5), (25, 9)),
            ("Ushuaia, lenga", -54.8, -68.3, 30.0, Froid(-1.0), (12, 10), (10, 5)),
            ("Bamako, baobab", 12.65, -8.0, 350.0, Soif, (15, 6), (10, 12)),
        ];
        for (nom, lat, lon, y, c, sort, nu) in lieux {
            let v: Vec<f32> = (0..PAS).map(|q| Arbres::en(lat, lon, q).feuilles(y, c).0).collect();
            let passe = |f: &dyn Fn(f32) -> bool| (0..PAS).find(|k| f(v[*k]) && !f(v[(k + PAS - 1) % PAS])).map(|k| k as f64 + 0.5);
            for (quoi, vu, vrai) in [("sortent", passe(&|p| p > 0.5), rang(sort)), ("sont tombees", passe(&|p| p < 0.1), rang(nu))] {
                let vu = vu.unwrap_or_else(|| panic!("{nom} : jamais elles ne {quoi}"));
                let d = (vu - vrai).rem_euclid(PAS as f64).min((vrai - vu).rem_euclid(PAS as f64)) * 5.0;
                assert!(d < 22.0, "{nom} : elles {quoi} {d:.0} jours trop tot ou trop tard");
            }
        }
        // Sous l'equateur, rien ne tombe.
        for (lat, lon, y, c) in [(-0.2, -78.5, 2800.0, Froid(0.0)), (1.3, 103.8, 20.0, Soif), (-3.1, -60.0, 50.0, Soif)] {
            assert!((0..PAS).all(|q| Arbres::en(lat, lon, q).feuilles(y, c).0 > 0.9), "{lat} {lon}");
        }
        // Les cerisiers de Kyoto fleurissent entre la mi-mars et la mi-avril.
        let fleurs = |lat: f64, lon: f64, y: f32, c: Chute| -> Vec<usize> { (0..PAS).filter(|q| Arbres::en(lat, lon, *q).fleurs(y, c) > 0.4).collect() };
        let kyoto = fleurs(35.01, 135.77, 50.0, Froid(0.0));
        assert!(!kyoto.is_empty() && kyoto.iter().all(|q| (14..=21).contains(q)), "{kyoto:?}");
        // Les jacarandas de Pretoria, en octobre et en novembre.
        let pretoria = fleurs(-25.75, 28.2, 1330.0, Soif);
        assert!(!pretoria.is_empty() && pretoria.iter().all(|q| (52..=67).contains(q)), "{pretoria:?}");
    }

    /// Chaque fruit est mur a sa saison, et seulement la : le jour et le mois, d'apres les calendriers des recoltes.
    #[test]
    fn les_fruits_ont_leur_saison() {
        use crate::apport::*;
        let en = |(lat, lon): (f64, f64), (j, m): (i32, i32), b: B| {
            Arbres::en(lat, lon, (((m - 1) as f64 * 30.44 + j as f64) / 365.25 * PAS as f64) as usize % PAS).fruit(b, 3)
        };
        let (zurich, kyoto, maine, hobart, pekin) = ((47.37, 8.54), (35.01, 135.77), (44.5, -68.5), (-42.9, 147.3), (39.9, 116.4));
        for (ou, b, murs, non) in [
            (zurich, POMMES_BRANCHE, [(5, 9), (10, 10)], [(22, 1), (10, 7)]),
            (zurich, CERISES_BRANCHE, [(20, 6), (10, 7)], [(5, 5), (1, 9)]),
            (zurich, NOIX_BRANCHE, [(1, 10), (20, 10)], [(1, 8), (1, 12)]),
            (zurich, CHATAIGNES_BRANCHE, [(10, 10), (5, 11)], [(1, 9), (1, 1)]),
            (zurich, MYRTILLIER, [(20, 7), (5, 9)], [(22, 1), (10, 5)]),
            (pekin, ABRICOTS_BRANCHE, [(5, 7), (20, 7)], [(1, 5), (1, 10)]),
            (kyoto, MIKANS_BRANCHE, [(5, 11), (31, 12)], [(1, 4), (1, 9)]),
            (kyoto, crate::blocks::KOKEMOMO, [(15, 9), (10, 10)], [(1, 2), (1, 7)]),
            (maine, CANNEBERGIER, [(25, 9), (20, 10)], [(1, 7), (1, 2)]),
            (maine, PLANT_MANOOMIN, [(1, 9), (10, 9)], [(1, 7), (1, 1)]),
            (hobart, POMMES_BRANCHE, [(10, 3), (10, 4)], [(1, 9), (1, 7)]),
        ] {
            assert!(murs.iter().all(|d| en(ou, *d, b) == Some(3)), "{b} {ou:?} : {:?}", murs.map(|d| en(ou, d, b)));
            assert!(non.iter().all(|d| en(ou, *d, b) != Some(3)), "{b} {ou:?} : {:?}", non.map(|d| en(ou, d, b)));
        }
        // L'hiver, la branche est nue ; un buisson garde son bois ; en mai, le pommier est en fleurs.
        assert_eq!((en(zurich, (22, 1), POMMES_BRANCHE), en(zurich, (22, 1), MYRTILLIER), en(zurich, (10, 5), POMMES_BRANCHE)), (None, Some(1), Some(0)));
        // Un fruit encore vert le reste ; sous l'equateur, et pour ce qui n'est pas un fruit, rien ne change.
        assert_eq!(Arbres::en(47.37, 8.54, 50).fruit(POMMES_BRANCHE, 1), Some(1));
        assert!((0..PAS).all(|q| Arbres::en(1.3, 103.8, q).fruit(POMMES_BRANCHE, 3) == Some(3) && Arbres::en(47.37, 8.54, q).fruit(crate::blocks::WHEAT, 7) == Some(7)));
    }

    /// Chaque fleur s'ouvre a sa saison : des jours et des mois ou l'on en voit, et d'autres ou l'on n'en voit pas.
    #[test]
    fn les_fleurs_ont_leur_saison() {
        use crate::{apport::*, flowers::*};
        let en = |(lat, lon, _): (f64, f64, f32), (j, m): (i32, i32)| Arbres::en(lat, lon, (((m - 1) as f64 * 30.44 + j as f64) / 365.25 * PAS as f64) as usize % PAS);
        let (zurich, davos, kyoto, austin, rome, hobart) =
            ((47.37, 8.54, 430.0), (46.8, 9.84, 1560.0), (35.01, 135.77, 50.0), (30.27, -97.74, 150.0), (41.9, 12.5, 20.0), (-42.9, 147.3, 50.0));
        let mut fautes = Vec::new();
        for (nom, ou, b, ouvertes, closes) in [
            ("primevere, Zurich", zurich, PRIMEVERE, [(25, 3), (15, 4)], [(1, 1), (15, 7)]),
            ("anemone, Zurich", zurich, ANEMONE, [(25, 3), (12, 4)], [(1, 2), (1, 6)]),
            ("pissenlit, Zurich", zurich, TANPOPO, [(20, 4), (10, 5)], [(1, 1), (20, 9)]),
            ("pissenlit, Davos", davos, TANPOPO, [(22, 5), (5, 6)], [(15, 4), (1, 9)]),
            ("coquelicot, Zurich", zurich, COQUELICOT, [(1, 6), (5, 7)], [(1, 4), (15, 9)]),
            ("coquelicot, Rome", rome, COQUELICOT, [(1, 5), (20, 5)], [(1, 1), (1, 11)]),
            ("bouton-d'or, Zurich", zurich, BOUTON_D_OR, [(10, 5), (20, 6)], [(1, 1), (1, 11)]),
            ("marguerite, Zurich", zurich, MARGUERITE, [(1, 6), (1, 8)], [(1, 3), (1, 12)]),
            ("aster, Zurich", zurich, ASTER_SAUVAGE, [(10, 9), (10, 10)], [(1, 5), (1, 1)]),
            ("iris, Kyoto", kyoto, KAKITSUBATA, [(15, 5), (5, 6)], [(1, 2), (1, 9)]),
            ("higanbana, Kyoto", kyoto, crate::blocks::FLOWER, [(22, 9), (30, 9)], [(1, 7), (1, 1)]),
            ("camelia, Kyoto", kyoto, TSUBAKI, [(10, 1), (10, 3)], [(1, 7), (1, 9)]),
            ("nojigiku, Kyoto", kyoto, NOJIGIKU, [(5, 11), (20, 11)], [(1, 5), (1, 8)]),
            ("lupin, Austin", austin, LUPIN, [(1, 4), (20, 4)], [(1, 1), (1, 8)]),
            ("jonquille, Hobart", hobart, NARCISSE, [(20, 9), (20, 10)], [(1, 3), (1, 6)]),
        ] {
            let part = |d: (i32, i32)| en(ou, d).floraison(ou.2, b);
            if !(ouvertes.iter().all(|d| part(*d) > 0.5) && closes.iter().all(|d| part(*d) < 0.05)) {
                fautes.push(format!("{nom} : ouverte {:.2?}, close {:.2?} ({:?})", ouvertes.map(part), closes.map(part), en(ou, (1, 1))));
            }
        }
        assert!(fautes.is_empty(), "{}", fautes.join("\n"));
        // Le 1er janvier a Zurich, aucune fleur des champs ; en juin, presque toutes.
        let vues = |d: (i32, i32), b: B| (0..200).filter(|k| en(zurich, d).port(b, 0, [*k, 430, 7]) == Port::Fleurie).count();
        for b in [PRIMEVERE, TANPOPO, COQUELICOT, BOUTON_D_OR, MARGUERITE, NOBANA] {
            assert_eq!(vues((1, 1), b), 0, "{b}");
        }
        assert!(vues((12, 6), COQUELICOT) > 180 && vues((12, 6), MARGUERITE) > 180);
        // Une touffe verte, ou seche s'il gele ; le rhododendron garde son buisson ; un tapis de fleurs disparait.
        let ports = |ou: (f64, f64, f32), d: (i32, i32), b: B| (0..200).map(|k| en(ou, d).port(b, 0, [k, ou.2 as i32, 7])).collect::<Vec<_>>();
        assert!(ports(zurich, (1, 10), COQUELICOT).iter().all(|p| *p == Port::Touffe));
        assert!(ports(davos, (20, 1), COQUELICOT).iter().all(|p| *p == Port::Seche));
        assert!(ports(davos, (20, 1), RHODODENDRON).iter().all(|p| *p == Port::Buisson));
        assert!(ports(davos, (20, 1), NOBANA).iter().all(|p| *p == Port::Rien));
        // Les deux moities d'une grande fleur vont ensemble.
        for k in 0..100 {
            let a = en(zurich, (15, 7));
            let (bas, haut) = (a.port(HIMAWARI, 0, [k, 430, 7]), a.port(HIMAWARI, UPPER, [k, 431, 7]));
            assert!((bas == Port::Fleurie) == (haut == Port::Fleurie), "{k} {bas:?} {haut:?}");
        }
        // A Singapour, des fleurs toute l'annee ; a Bamako, avec les pluies. Et ce qui n'est pas une fleur ne change jamais.
        let bamako = (12.65, -8.0, 350.0);
        assert!((1..=12).all(|m| en((1.3, 103.8, 20.0), (15, m)).floraison(20.0, ORCHIDEE) == 1.0));
        assert!(en(bamako, (1, 9)).floraison(350.0, KIKYO) > 0.9 && en(bamako, (15, 3)).floraison(350.0, KIKYO) < 0.1);
        assert!((1..=12).all(|m| ports(davos, (15, m), crate::blocks::STONE).iter().all(|p| *p == Port::Fleurie)));
    }

    /// L'herbe gele a Moscou en janvier, pas a Londres ; elle seche a Bamako en mars et a Rome en aout, pas a Kyoto.
    #[test]
    fn l_herbe_fane_au_gel_et_a_la_soif() {
        let en = |lat: f64, lon: f64, y: f32, mois: f64| Arbres::en(lat, lon, (mois / 12.0 * PAS as f64) as usize).herbe(y);
        for (nom, lat, lon, y, mois, gel, soif) in [
            ("Moscou, janvier", 55.75, 37.62, 150.0, 0.5, 0.9..1.01, 0.0..0.2),
            ("Zurich, janvier", 47.37, 8.54, 430.0, 0.5, 0.2..0.8, 0.0..0.1),
            ("Londres, janvier", 51.5, -0.1, 20.0, 0.5, 0.0..0.15, 0.0..0.1),
            ("Zurich, juillet", 47.37, 8.54, 430.0, 6.5, 0.0..0.01, 0.0..0.1),
            ("Kyoto, aout", 35.01, 135.77, 50.0, 7.5, 0.0..0.01, 0.0..0.2),
            ("Rome, aout", 41.9, 12.5, 20.0, 7.5, 0.0..0.01, 0.5..1.01),
            ("Bamako, mars", 12.65, -8.0, 350.0, 2.5, 0.0..0.01, 0.9..1.01),
            ("Bamako, septembre", 12.65, -8.0, 350.0, 8.5, 0.0..0.01, 0.0..0.1),
        ] {
            let h = en(lat, lon, y, mois);
            println!("{nom} : {h:.2?}");
            assert!(gel.contains(&h[0]) && soif.contains(&h[1]), "{nom} : {h:?}");
        }
        assert!(fane(crate::blocks::FLOWER) && !fane(crate::blocks::TALLGRASS) && !fane(crate::blocks::STONE));
        // Sur la carte aussi ; et l'erable de Kyoto, vert en juillet, y est rouge fin novembre.
        let (vert, rouge) = ([110, 170, 70], [200, 40, 30]);
        let peint = |lat: f64, lon: f64, y: i32, q: usize, b: B, c: [u8; 3]| Arbres::en(lat, lon, q).peindre(b, c, [3, y, 5]);
        assert_eq!(peint(51.5, -0.1, 20, 36, crate::blocks::GRASS, vert), vert);
        assert_eq!(peint(55.75, 37.62, 150, 3, crate::blocks::GRASS, vert), [0xB0, 0xA0, 0x66]);
        let verts = |q: usize| (0..60).filter(|k| {
            let c = Arbres::en(35.01, 135.77, q).peindre(woods::leaves(woods::KAEDE), rouge, [*k, 50, 5]);
            c[1] > c[0]
        }).count();
        assert!(verts(38) == 60 && verts(66) < 20, "{} {}", verts(38), verts(66));
    }
}
