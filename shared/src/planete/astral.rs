//! Les lieux inventes, dans l'Astral seul (lot A6 de `docs/plan-terre/09-pays-et-astral.md`) : la Terre du service, plus la
//! cite celeste au-dessus du Japon, Onigashima sur ses mers, l'antre du dragon dans les Alpes suisses. La carte est decoupee
//! en carres d'un kilometre et demi ; chacun en a un au plus, toujours le meme.
use super::bourgs::Resume;
use super::horizon::Tuile;
use super::source::Source;
use super::{globe, pays};
use crate::blocks::{self, AIR, B};
use crate::cube::Cube;
use crate::ishi;
use crate::mobs::Espece;
use crate::terre;
use crate::util::{hash, Rng};
use crate::villages::Maquette;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex, OnceLock};

/// Le cote d'un carre, en blocs, et l'ecart d'un lieu a ses bords : il y tient tout entier.
const COTE: i32 = 1536;
const BORD: i32 = 200;
const GRAINE: u32 = 0xA57A;
const GARDES: usize = 256;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sorte {
    Cite,
    Onigashima,
    Antre,
    Reitre,
    Manufacture,
    Hotel,
}

pub const SORTES: [(&str, &str, Sorte); 6] = [
    ("cite_celeste", "Cité céleste", Sorte::Cite),
    ("onigashima", "Onigashima", Sorte::Onigashima),
    ("antre_du_dragon", "Antre du dragon", Sorte::Antre),
    ("chateau_du_reitre", "Château du reître", Sorte::Reitre),
    ("manufacture_arretee", "Manufacture arrêtée", Sorte::Manufacture),
    ("grand_hotel_ferme", "Grand Hôtel fermé", Sorte::Hotel),
];

type Cases = Vec<(u16, B, u8)>;

/// Un lieu invente, dessine.
pub struct Ouvrage {
    pub sorte: Sorte,
    /// Ou l'on arrive.
    pub place: [i32; 3],
    pub gardes: Vec<([i32; 3], Espece)>,
    cubes: HashMap<[i32; 3], Cases>,
    /// La plus haute case de chaque colonne.
    hauts: HashMap<(i32, i32), i32>,
}

impl Ouvrage {
    fn de(sorte: Sorte, place: [i32; 3], gardes: Vec<([i32; 3], Espece)>, blocs: HashMap<[i32; 3], (B, u8)>) -> Ouvrage {
        let mut o = Ouvrage { sorte, place, gardes, cubes: HashMap::new(), hauts: HashMap::new() };
        for (p, (b, m)) in blocs {
            let k = ((p[1] & 15) * 256 + (p[2] & 15) * 16 + (p[0] & 15)) as u16;
            o.cubes.entry(p.map(|v| v >> 4)).or_default().push((k, b, m));
            if b != AIR {
                let h = o.hauts.entry((p[0], p[2])).or_insert(p[1]);
                *h = (*h).max(p[1]);
            }
        }
        o
    }
}

type Un = Arc<OnceLock<Option<Arc<Ouvrage>>>>;

pub struct TerreAstrale {
    terre: Arc<dyn Source>,
    vus: Mutex<HashMap<(i32, i32), Un>>,
}

impl TerreAstrale {
    pub fn new(terre: Arc<dyn Source>) -> TerreAstrale {
        TerreAstrale { terre, vus: Default::default() }
    }

    /// Ce qu'il y a dans le carre (i, j) : la sorte et la place, sans rien batir.
    fn choisir(&self, i: i32, j: i32) -> Option<(Sorte, [i32; 2])> {
        let mut rng = Rng::new((hash(i, 11, j, GRAINE) as u64) << 8 | 5);
        let (x, z) = (i * COTE + rng.range(BORD, COTE - BORD), j * COTE + rng.range(BORD, COTE - BORD));
        // Loin des aretes : un lieu ne se plie pas.
        if globe::couche_de_z(z as f64) != 0 || !coins(BORD, BORD).iter().all(|c| globe::sur_face(x + c.0, z + c.1)) {
            return None;
        }
        let de = |x: i32, z: i32| {
            let (la, lo) = globe::latlon_de(x as f64, z as f64);
            pays::nation(la, lo).map(|n| n.terre)
        };
        let sort = rng.range(0, 6);
        match de(x, z) {
            Some(terre::JAPON) if sort < 2 && !self.terre.sol(x, z).1 => Some((Sorte::Cite, [x, z])),
            Some(terre::SUISSE) if sort < 3 => {
                // Le dragon sur les hauteurs ; les autres plus bas. Le replat le plus plat d'une vingtaine d'endroits.
                let haut = self.terre.sol(x, z).0;
                let sorte = if haut > 1500 { Sorte::Antre } else { [Sorte::Reitre, Sorte::Manufacture, Sorte::Hotel][rng.range(0, 3) as usize] };
                let r = if sorte == Sorte::Antre { 13 } else { 20 };
                let pente = |x: i32, z: i32| {
                    let h: Vec<(i32, bool)> = coins(r, r).iter().map(|d| self.terre.sol(x + d.0, z + d.1)).collect();
                    let (a, b) = (h.iter().map(|v| v.0).min().unwrap_or(0), h.iter().map(|v| v.0).max().unwrap_or(0));
                    // Ni dans l'eau, ni sur un village.
                    let (la, lo) = globe::latlon_de(x as f64, z as f64);
                    (h.iter().all(|v| !v.1) && super::lieux::table().autour(la, lo, 350.0).is_empty()).then_some(b - a)
                };
                let essais: Vec<[i32; 2]> = (0..20).map(|_| [i * COTE + rng.range(BORD, COTE - BORD), j * COTE + rng.range(BORD, COTE - BORD)]).collect();
                essais.into_iter().filter_map(|p| pente(p[0], p[1]).map(|e| (e, p))).filter(|v| v.0 <= 9).min_by_key(|v| v.0).map(|v| (sorte, v.1))
            }
            // En mer, a trois kilometres au plus des cotes du Japon.
            None if sort < 3 && self.terre.sol(x, z).1 && [(-3000, 0), (3000, 0), (0, -3000), (0, 3000)].iter().any(|d| de(x + d.0, z + d.1) == Some(terre::JAPON)) => Some((Sorte::Onigashima, [x, z])),
            _ => None,
        }
    }

    fn du_carre(&self, i: i32, j: i32) -> Option<Arc<Ouvrage>> {
        let un = {
            let mut v = self.vus.lock().unwrap_or_else(|e| e.into_inner());
            if v.len() >= GARDES {
                v.clear();
            }
            v.entry((i, j)).or_default().clone()
        };
        un.get_or_init(|| {
            let (sorte, p) = self.choisir(i, j)?;
            let g = hash(i, 12, j, GRAINE);
            Some(Arc::new(match sorte {
                Sorte::Cite => self.cite(p, g),
                Sorte::Onigashima => self.onigashima(p, g),
                _ => self.donjon(sorte, p, g),
            }))
        }).clone()
    }

    /// Le lieu du carre ou tombe cette colonne.
    pub fn ici(&self, x: i32, z: i32) -> Option<Arc<Ouvrage>> {
        self.du_carre(x.div_euclid(COTE), z.div_euclid(COTE))
    }

    /// Le plus proche de cette sorte, a une vingtaine de kilometres au plus.
    pub fn chercher(&self, sorte: Sorte, x: i32, z: i32) -> Option<[i32; 3]> {
        let (i, j) = (x.div_euclid(COTE), z.div_euclid(COTE));
        for r in 0..=14i32 {
            let tour = (-r..=r).flat_map(|a| (-r..=r).map(move |b| (a, b))).filter(|(a, b)| a.abs().max(b.abs()) == r);
            let pres = tour.filter_map(|(a, b)| self.choisir(i + a, j + b).filter(|v| v.0 == sorte).map(|v| (v.1, i + a, j + b))).min_by_key(|(p, ..)| ((p[0] - x) as i64).pow(2) + ((p[1] - z) as i64).pow(2));
            if let Some((_, i, j)) = pres {
                return self.du_carre(i, j).map(|o| o.place);
            }
        }
        None
    }

    /// La cite flotte ; un escalier de pierre celeste y monte, en tournant sous son socle.
    fn cite(&self, [x, z]: [i32; 2], g: u32) -> Ouvrage {
        let haut = coins(40, 40).iter().chain(&[(-50, 0), (50, 0), (0, -50), (0, 50)]).map(|d| self.terre.sol(x + d.0, z + d.1).0).max().unwrap_or(0);
        let o = [x, haut + 48, z];
        let mut c = crate::tenku::plan(crate::gen::Seed::current(g), o);
        let marche = ishi::block(ishi::CELESTE);
        let mut p = [7, 0];
        let mut pas = [0, 1];
        let mut bas = [x + 9, 0, z];
        for k in 0..400 {
            let y = o[1] - 1 - k;
            let (a, b) = ([x + p[0], y, z + p[1]], [x + p[0].clamp(-6, 6), y, z + p[1].clamp(-6, 6)]);
            if y < self.terre.sol(a[0], a[2]).0 {
                bas = [a[0], self.terre.sol(a[0], a[2]).0, a[2]];
                break;
            }
            c.blocks.insert(a, (marche, 0));
            c.blocks.entry(b).or_insert((marche, 0));
            // On tourne au coin.
            if p[0].abs() == 7 && p[1].abs() == 7 {
                pas = [-p[0].signum() * (pas[0] == 0) as i32, -p[1].signum() * (pas[1] == 0) as i32];
            }
            p = [p[0] + pas[0], p[1] + pas[1]];
        }
        let gardes = c.guards.iter().map(|p| (*p, crate::mobs::SAZAE_ONI)).collect();
        Ouvrage::de(Sorte::Cite, bas, gardes, c.blocks)
    }

    /// La forteresse des oni, sur un ilot de roche noire a fleur d'eau.
    fn onigashima(&self, [x, z]: [i32; 2], g: u32) -> Ouvrage {
        let mer = self.terre.sol(x, z).0;
        let mut rng = Rng::new(g as u64);
        let debut = crate::shiro::start(&mut rng, [x, z]);
        let b = crate::onigashima::Bastion4::of(crate::shiro::grow(&mut rng, debut));
        let dy = mer - crate::onigashima::BASE;
        let mut blocs: HashMap<[i32; 3], (B, u8)> = HashMap::new();
        for (p, (lo, hi)) in b.parts.iter().zip(&b.boxes) {
            let ps = g.wrapping_add(p.origin[0] as u32 ^ (p.origin[2] as u32).rotate_left(16) ^ p.id as u32);
            for y in lo[1]..=hi[1] {
                for z in lo[2]..=hi[2] {
                    for x in lo[0]..=hi[0] {
                        let w = [x, y, z];
                        if let Some(c) = crate::shiro::cell4(p.id, crate::shiro::local(p, w), w, crate::onigashima::BASE - 1, ps) {
                            blocs.insert([x, y + dy, z], c);
                        }
                    }
                }
            }
        }
        let mut pieds: HashMap<(i32, i32), i32> = HashMap::new();
        for (p, _) in blocs.iter().filter(|(_, c)| c.0 != AIR) {
            let h = pieds.entry((p[0], p[2])).or_insert(p[1]);
            *h = (*h).min(p[1]);
        }
        for ((x, z), y) in pieds {
            for y in y.min(mer) - 24..y {
                blocs.entry([x, y, z]).or_insert((ishi::block(ishi::KURO), 0));
            }
        }
        let gardes = crate::shiro::guards(&b.parts).into_iter().map(|(p, e)| ([p[0], p[1] + dy, p[2]], e)).collect();
        Ouvrage::de(Sorte::Onigashima, [x, mer, z], gardes, blocs)
    }

    /// Un donjon de Suisse sur son replat, ses gardiens autour de leurs steles, et la roche dessous jusqu'au sol.
    fn donjon(&self, sorte: Sorte, [x, z]: [i32; 2], g: u32) -> Ouvrage {
        let Some(q) = dessin(sorte, g) else { return Ouvrage::de(sorte, [x, 0, z], vec![], HashMap::new()) };
        let [l, h, p] = q.dim;
        let (x0, z0) = (x - l / 2, z - p / 2);
        let sol = coins(l / 2 - 1, p / 2 - 1).iter().map(|d| self.terre.sol(x + d.0, z + d.1).0).max().unwrap_or(0) - 1;
        let y0 = sol - q.creux;
        let (mut blocs, mut gardes) = (HashMap::new(), vec![]);
        for (a, c) in (0..l).flat_map(|a| (0..p).map(move |c| (a, c))) {
            let mut pied = None;
            for y in 0..h {
                let Some(b) = q.case([a, y, c]) else { continue };
                blocs.insert([x0 + a, y0 + y, z0 + c], b);
                if b.0 != AIR {
                    pied.get_or_insert(y0 + y);
                }
                if let Some(e) = (b.0 == blocks::SPAWNER).then(|| crate::betes::gardien(terre::SUISSE, b.1)).flatten() {
                    gardes.extend([(2, 0), (-2, 0), (0, 2), (0, -2)].map(|d| ([x0 + a + d.0, y0 + y, z0 + c + d.1], e)));
                }
            }
            for y in pied.map_or(0..0, |y| (self.terre.sol(x0 + a, z0 + c).0 - 1).min(y)..y) {
                blocs.insert([x0 + a, y, z0 + c], (blocks::STONE, 0));
            }
        }
        // On arrive devant ; chez le dragon, au milieu de son nid.
        let place = if sorte == Sorte::Antre {
            gardes = vec![([x, sol + 1, z], crate::suisse::betes::DRAGON_DU_PILATE)];
            [x, sol + 1, z]
        } else {
            [x, self.terre.sol(x, z0 - 6).0, z0 - 6]
        };
        Ouvrage::de(sorte, place, gardes, blocs)
    }
}

fn coins(l: i32, p: i32) -> [(i32, i32); 5] {
    [(0, 0), (-l, -p), (l, -p), (-l, p), (l, p)]
}

/// La maquette d'un lieu de Suisse.
fn dessin(sorte: Sorte, g: u32) -> Option<Rc<Maquette>> {
    use crate::suisse::donjons as d;
    Some(match sorte {
        Sorte::Antre => d::antre_bati(g),
        Sorte::Reitre => d::chateau(g),
        Sorte::Manufacture => d::manufacture(g),
        Sorte::Hotel => d::hotel(g),
        Sorte::Cite | Sorte::Onigashima => return None,
    })
}

impl Source for TerreAstrale {
    fn edition(&self) -> String {
        self.terre.edition()
    }
    fn cube(&self, cx: i32, cy: i32, cz: i32) -> Cube {
        let c = self.terre.cube(cx, cy, cz);
        let Some(o) = self.ici(cx * 16, cz * 16) else { return c };
        let Some(l) = o.cubes.get(&[cx, cy, cz]) else { return c };
        let ajouts: HashMap<u16, (B, u8)> = l.iter().map(|v| (v.0, (v.1, v.2))).collect();
        Cube::de(|x, y, z| ajouts.get(&((y * 256 + z * 16 + x) as u16)).copied().unwrap_or_else(|| c.get(x, y, z)))
    }
    fn toit(&self, cx: i32, cz: i32) -> [i32; 256] {
        let mut t = self.terre.toit(cx, cz);
        if let Some(o) = self.ici(cx * 16, cz * 16) {
            for (k, h) in t.iter_mut().enumerate() {
                if let Some(y) = o.hauts.get(&(cx * 16 + (k % 16) as i32, cz * 16 + (k / 16) as i32)) {
                    *h = (*h).max(*y);
                }
            }
        }
        t
    }
    fn sol(&self, x: i32, z: i32) -> (i32, bool) {
        self.terre.sol(x, z)
    }
    fn milieux(&self, cx: i32, cz: i32) -> [u8; 16] {
        self.terre.milieux(cx, cz)
    }
    fn horizon(&self, t: Tuile) -> Option<Vec<u8>> {
        self.terre.horizon(t)
    }
    fn bourg(&self, i: usize) -> Option<Resume> {
        self.terre.bourg(i)
    }
    fn naissance(&self, n: u64) -> (f64, f64) {
        self.terre.naissance(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une Terre toute simple : un plateau de cette hauteur, ou la mer.
    struct Plate(bool, i32);
    impl Source for Plate {
        fn edition(&self) -> String {
            String::new()
        }
        fn cube(&self, _: i32, cy: i32, _: i32) -> Cube {
            Cube::de(|_, y, _| if cy * 16 + (y as i32) < self.1 { (if self.0 { blocks::WATER } else { blocks::STONE }, 0) } else { (AIR, 0) })
        }
        fn toit(&self, _: i32, _: i32) -> [i32; 256] {
            [self.1 - 1; 256]
        }
        fn sol(&self, _: i32, _: i32) -> (i32, bool) {
            (self.1, self.0)
        }
        fn milieux(&self, _: i32, _: i32) -> [u8; 16] {
            [0; 16]
        }
        fn horizon(&self, _: Tuile) -> Option<Vec<u8>> {
            None
        }
        fn bourg(&self, _: usize) -> Option<Resume> {
            None
        }
        fn naissance(&self, _: u64) -> (f64, f64) {
            (0.0, 0.0)
        }
    }

    /// Chaque lieu invente est dans son pays, se tient dans son carre, et a ses gardes ; son toit le connait.
    #[test]
    fn les_lieux_inventes_sont_dans_leur_pays() {
        for (la, lo, sorte, mer, haut) in [(36.2, 138.0, Sorte::Cite, false, 900), (46.6, 8.4, Sorte::Antre, false, 1800), (46.6, 8.4, Sorte::Reitre, false, 900), (46.6, 8.4, Sorte::Hotel, false, 900), (46.6, 8.4, Sorte::Manufacture, false, 900), (33.4, 135.7, Sorte::Onigashima, true, 0)] {
            let t = TerreAstrale::new(Arc::new(Plate(mer, haut)));
            let (x, z) = globe::colonne_de(la, lo);
            let p = t.chercher(sorte, x as i32, z as i32).unwrap_or_else(|| panic!("pas de {sorte:?}"));
            let o = t.ici(p[0], p[2]).unwrap();
            assert_eq!(o.sorte, sorte);
            assert!(!o.gardes.is_empty() || sorte == Sorte::Cite);
            let carre = |x: i32, z: i32| (x.div_euclid(COTE), z.div_euclid(COTE));
            assert!(o.hauts.len() > 300 && o.hauts.keys().all(|k| carre(k.0, k.1) == carre(p[0], p[2])), "{sorte:?} : {}", o.hauts.len());
            for (&(x, z), &y) in o.hauts.iter().take(40) {
                let c = t.cube(x >> 4, y >> 4, z >> 4);
                assert_ne!(c.get((x & 15) as usize, (y & 15) as usize, (z & 15) as usize).0, AIR);
                assert!(t.toit(x >> 4, z >> 4)[((z & 15) * 16 + (x & 15)) as usize] >= y);
            }
            println!("{sorte:?} {p:?} {} gardes, {} cubes", o.gardes.len(), o.cubes.len());
        }
        // Aucun ailleurs.
        let t = TerreAstrale::new(Arc::new(Plate(false, 1500)));
        let (x, z) = globe::colonne_de(39.0, -98.0);
        assert!(SORTES.iter().all(|s| t.chercher(s.2, x as i32, z as i32).is_none()));
    }

    /// L'escalier de la cite se monte : du sol au socle, un bloc a la fois.
    #[test]
    fn l_escalier_de_la_cite_se_monte() {
        let t = TerreAstrale::new(Arc::new(Plate(false, 1500)));
        let (x, z) = globe::colonne_de(36.2, 138.0);
        let p = t.chercher(Sorte::Cite, x as i32, z as i32).unwrap();
        let o = t.ici(p[0], p[2]).unwrap();
        let plein = |q: [i32; 3]| {
            let k = ((q[1] & 15) * 256 + (q[2] & 15) * 16 + (q[0] & 15)) as u16;
            q[1] < 1500 || o.cubes.get(&q.map(|v| v >> 4)).is_some_and(|l| l.iter().any(|c| c.0 == k && c.1 != AIR))
        };
        // De proche en proche, un pas de cote et un bloc de haut au plus, deux blocs libres au-dessus.
        let debout = |q: [i32; 3]| plein([q[0], q[1] - 1, q[2]]) && !plein(q) && !plein([q[0], q[1] + 1, q[2]]);
        let (mut vus, mut file, mut haut) = (std::collections::HashSet::from([p]), vec![p], 0);
        while let Some(q) = file.pop() {
            haut = haut.max(q[1]);
            for d in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                for dy in [-1, 0, 1] {
                    let n = [q[0] + d[0], q[1] + dy, q[2] + d[1]];
                    if (n[0] - p[0]).abs() < 30 && (n[2] - p[2]).abs() < 30 && debout(n) && !(dy == 1 && plein([q[0], q[1] + 2, q[2]])) && vus.insert(n) {
                        file.push(n);
                    }
                }
            }
        }
        assert!(haut >= 1500 + 48, "{haut}");
    }
}
