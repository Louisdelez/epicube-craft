//! La neige de saison (`docs/plan-realisme.md`) : celle qui est deja tombee quand on arrive, l'hiver ou en montagne. La generation ne la
//! connait pas et rien ne l'ecrit sur le disque : elle se pose sur les cubes quand ils se chargent, telle que la date, le lieu et
//! l'altitude la veulent (`planete::neige`), puis suit l'annee. Ce qui tombe, ce qui fond et ce qu'un joueur degage changent ces memes
//! couches.
use crate::cubes::Cle;
use crate::world::World;
use crate::Server;
use shared::blocks::{self, Shape, AIR, B, DOOR_UPPER, FARMLAND, ICE, SNOW_LAYER};
use shared::cube::{ci, Cube};
use shared::planete::{feuillage, globe, neige, source::Source};
use shared::util::hash;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Dans la meta d'une couche de neige : la saison l'a posee, elle ne se sauve pas.
pub const SAISON: u8 = 8;
/// Et elle couvre une petite plante, qui revient quand elle fond.
pub const PLANTE: u8 = 16;
/// Cette plante, un joueur l'a mise la : la Terre ne saurait pas la refaire. La parure de la case la garde (voir `ranger`).
const SEMEE: u8 = 32;
/// Ce que la saison prend de chaque tick pour rejoindre les colonnes deja chargees.
const PAR_TICK: Duration = Duration::from_micros(1500);
/// Jusqu'ou l'on cherche le sol sous un arbre.
const ARBRE: i32 = 70;

/// Les derniers manteaux calcules : les cubes d'une colonne se demandent l'un apres l'autre.
type Gardes = Mutex<HashMap<(i32, i32), (usize, Option<Arc<Manteau>>)>>;

/// Ou en est la neige de la saison dans un monde (rien hors de la Terre).
#[derive(Default)]
pub struct Hiver {
    /// Le pas de l'annee que montrent ses cubes.
    pub quand: Option<usize>,
    /// Les colonnes a reprendre ; et celles dont il manquait des cubes, a reprendre quand il en viendra.
    a_couvrir: HashSet<(i32, i32)>,
    attendent: HashSet<(i32, i32)>,
    /// Elle se pose en ce moment : rien a sauver, rien a reveiller.
    pub pose: bool,
    pub gardes: Arc<Gardes>,
}

pub fn de_saison(b: B, m: u8) -> bool {
    b == SNOW_LAYER && m & SAISON != 0
}

/// Ce sur quoi la neige tient.
fn porte(b: B, m: u8) -> bool {
    b != ICE && (b == FARMLAND || blocks::shape(b) == Shape::Cube && blocks::solid(b, m) || blocks::foliage(b))
}
/// Une petite plante, que la neige couche et recouvre : une herbe, une fleur, un semis.
pub(crate) fn plante(b: B, m: u8) -> bool {
    b != AIR && b != blocks::FIRE && !blocks::foliage(b) && !haute(b) && (blocks::shape(b) == Shape::Cross && blocks::emit(b, m) == 0 || blocks::segmented(b) || crate::tempete::sauvage(b, m))
}
/// Une plante de deux cases.
fn haute(b: B) -> bool {
    shared::kusa::double(b)
}
/// Ce qui pousse dans un jardin. (Un levier, une lampe, une toile ou un corail ont la forme d'une plante : ils restent a l'air.)
fn vegetal(b: B, m: u8) -> bool {
    !matches!(b, blocks::LEVER | blocks::SIGTORCH | blocks::COBWEB) && !shared::sango::is(b) && !blocks::is_kelp(b, m) && !blocks::is_amamo(b, m)
}
/// La plante d'un joueur, dans la parure de la neige qui la couvre : le bloc, sa meta, et si elle tient deux cases.
fn ranger(b: B, m: u8, deux: bool) -> u64 {
    (deux as u64) << 40 | (b as u64) << 8 | m as u64
}
fn rendre(art: u64) -> (B, u8, bool) {
    ((art >> 8) as u32, art as u8, art >> 40 & 1 != 0)
}
/// La meme plante : un buisson a grandi, ou l'on y a cueilli, depuis que la Terre l'a fait pousser.
fn la_meme(a: (B, u8), b: (B, u8)) -> bool {
    a == b || a.0 == b.0 && (shared::apport::agee(a.0) || a.0 == blocks::KOKEMOMO)
}
/// Son pied : la neige la couche tout entiere. (A cheval sur deux cubes, elle reste debout : chacun se sauve sans voir l'autre.)
fn pied(b: B, m: u8, y: i32) -> bool {
    haute(b) && m & DOOR_UPPER == 0 && y & 15 != 15
}
/// Ce qui ne fait pas un toit : un arbre.
fn arbre(b: B) -> bool {
    blocks::foliage(b) || shared::woods::is_log(b)
}
/// Un arbre qui perd ses feuilles : l'hiver, la neige passe entre ses branches.
pub(crate) fn nu(b: B) -> bool {
    feuillage::caduc_de(b).is_some()
}

/// Un bruit doux de quelques metres, et son grain (0 a 1) : la neige n'est jamais tout a fait egale.
pub fn inegale(x: i32, z: i32) -> f64 {
    let (gx, gz) = (x.div_euclid(6), z.div_euclid(6));
    let h = |i: i32, j: i32| hash(gx + i, 0x6E16, gz + j, 3) as f64 / u32::MAX as f64;
    let doux = |v: i32| {
        let t = v.rem_euclid(6) as f64 / 6.0;
        t * t * (3.0 - 2.0 * t)
    };
    let (fx, fz) = (doux(x), doux(z));
    let gros = (h(0, 0) * (1.0 - fx) + h(1, 0) * fx) * (1.0 - fz) + (h(0, 1) * (1.0 - fx) + h(1, 1) * fx) * fz;
    gros * 0.75 + 0.25 * (hash(x, 0x6E17, z, 3) as f64 / u32::MAX as f64)
}

/// Ou la neige se pose sur chaque colonne de cases, du haut vers le bas : sur son toit, puis au pied de l'arbre qui la couvre ; la case, et
/// combien de couches (aucune : il pourrait y en avoir, il n'y en a pas). Puis les colonnes ou elle couche une plante plus haute qu'elle.
pub struct Manteau(Vec<[Option<(i32, u8)>; 2]>, Vec<usize>);

/// Ce qu'une pente garde de neige (0 a 1) : raide, elle la laisse glisser. Une pente descend d'un cote et monte de l'autre ; le bord d'un toit ou
/// d'une falaise, a plat, garde la sienne. (La colonne d'a cote ne se lit pas d'ici : la pente y continue.)
fn tient(toit: &[i32; 256], x: i32, z: i32, y: i32) -> f64 {
    let raide = [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().map(|(i, j)| {
        let en = |n: i32| {
            let (a, c) = (x + i * n, z + j * n);
            if n == 0 { Some(y) } else if (0..16).contains(&a) && (0..16).contains(&c) { Some(toit[(c * 16 + a) as usize]).filter(|t| *t > i32::MIN) } else { None }
        };
        let entre = |a: i32, b: i32| Some(en(a)? - en(b)?);
        let (descend, monte) = (entre(0, 1).or_else(|| entre(-2, -1)), entre(-1, 0).or_else(|| entre(1, 2)));
        descend.unwrap_or(0).min(monte.unwrap_or(0))
    }).max().unwrap_or(0);
    [1.0, 1.0, 0.5, 0.2, 0.0][raide.clamp(0, 4) as usize]
}

impl Manteau {
    /// La neige d'une colonne de cubes a ce pas de l'annee. `toit` : le plus haut bloc de chaque colonne de cases ; `lire` : une case, None si
    /// on ne la connait pas. Rien : il n'y en a nulle part.
    fn de(cx: i32, cz: i32, quand: usize, toit: &[i32; 256], lire: &mut dyn FnMut(usize, i32, usize) -> Option<(B, u8)>) -> Option<Manteau> {
        if globe::couche_de_z(cz as f64 * 16.0) != 0 {
            return None;
        }
        let vus = || toit.iter().copied().filter(|t| *t > i32::MIN);
        let (bas, haut) = (vus().min()? as f64, vus().max()? as f64);
        let (lat, lon) = globe::latlon_de(cx as f64 * 16.0 + 8.0, cz as f64 * 16.0 + 8.0);
        let annee = neige::Annee::en(lat, lon);
        let (en_bas, en_haut) = (annee.neige(bas, quand), annee.neige(haut, quand));
        if en_bas.max(en_haut) < 0.01 {
            return None;
        }
        let chez_soi = globe::sur_face(cx * 16, cz * 16);
        let mut couchees = Vec::new();
        let places = (0..256usize).map(|k| {
            let (x, z) = (k % 16, k / 16);
            let (px, pz) = (cx * 16 + x as i32, cz * 16 + z as i32);
            let (px, pz) = if chez_soi { (px, pz) } else { globe::bloc([px, toit[k], pz]).map_or((px, pz), |q| (q[0], q[2])) };
            let grain = inegale(px, pz);
            let couches = |y: i32, part: f64| {
                let d = en_bas + (en_haut - en_bas) * ((y as f64 - bas) / (haut - bas).max(1.0)).clamp(0.0, 1.0);
                (d * part * 8.0 + grain).floor().clamp(0.0, 8.0) as u8
            };
            let pente = |y: i32| tient(toit, x as i32, z as i32, y);
            let la = Manteau::colonne(toit[k], &mut |y| lire(x, y, z), &couches, &pente).unwrap_or([None; 2]);
            if matches!(la, [None, Some((y, 1..))] if toit[k] == y + 1 && lire(x, y, z).is_some_and(|(b, m)| pied(b, m, y))) {
                couchees.push(k);
            }
            la
        }).collect();
        Some(Manteau(places, couchees))
    }

    fn colonne(toit: i32, lire: &mut dyn FnMut(i32) -> Option<(B, u8)>, couches: &dyn Fn(i32, f64) -> u8, pente: &dyn Fn(i32) -> f64) -> Option<[Option<(i32, u8)>; 2]> {
        if toit == i32::MIN {
            return None;
        }
        let mut la = [None; 2];
        let mut t = toit;
        // (La neige qui y est deja fait partie du compte.)
        while matches!(lire(t)?.0, SNOW_LAYER | AIR) {
            t -= 1;
            if t < toit - 8 {
                return None;
            }
        }
        let (b, m) = lire(t)?;
        if nu(b) {
            // (Rien ne s'arrete sur sa cime.)
        } else if porte(b, m) {
            la[0] = Some((t + 1, couches(t + 1, if arbre(b) { 0.5 } else { pente(t) })));
            if !arbre(b) {
                return Some(la);
            }
        } else if !plante(b, m) && !haute(b) {
            return Some(la);
        }
        // Sous l'arbre, ou sous l'herbe, le sol.
        let sous = if arbre(b) && !nu(b) { 0.6 } else { 1.0 };
        for y in (t - ARBRE..t).rev() {
            let Some((b, m)) = lire(y) else { break };
            if matches!(b, AIR | SNOW_LAYER) || arbre(b) || plante(b, m) || haute(b) {
                continue;
            }
            if porte(b, m) && lire(y + 1).is_some_and(|(d, dm)| matches!(d, AIR | SNOW_LAYER) || plante(d, dm) || pied(d, dm, y + 1)) {
                la[1] = Some((y + 1, couches(y + 1, sous * pente(y))));
            }
            break;
        }
        Some(la)
    }

    fn places(&self) -> impl Iterator<Item = (usize, i32, u8)> + '_ {
        self.0.iter().enumerate().flat_map(|(k, p)| p.iter().flatten().map(move |(y, n)| (k, *y, *n)))
    }

    /// Le toit de la colonne, sa neige comprise.
    pub fn monter(&self, toit: &mut [i32; 256]) {
        for (k, y, n) in self.places() {
            if n > 0 {
                toit[k] = toit[k].max(y);
            }
        }
        for k in &self.1 {
            toit[*k] -= 1;
        }
    }

    /// Le cube `cy` de cette colonne, tel qu'il est genere, sous sa neige.
    pub fn couvrir(&self, cy: i32, c: Cube) -> Cube {
        let neuves: HashMap<usize, (B, u8)> = self.places().filter(|(_, y, _)| y >> 4 == cy).filter_map(|(k, y, n)| {
            let (x, y, z) = (k % 16, (y & 15) as usize, k / 16);
            let (b, m) = c.get(x, y, z);
            let v = case(b, m, n, y as i32, &mut || (b, m))?;
            Some([Some((ci(x, y, z), v)), haute(b).then(|| (ci(x, y + 1, z), (AIR, 0)))])
        }).flatten().flatten().collect();
        if neuves.is_empty() {
            return c;
        }
        match c {
            Cube::Plein(mut p) => {
                for (i, (b, m)) in neuves {
                    (p.b[i], p.m[i]) = (b, m);
                }
                p.b.compact();
                p.m.compact();
                Cube::Plein(p)
            }
            Cube::Uniforme { b, m } => Cube::de(|x, y, z| neuves.get(&ci(x, y, z)).copied().unwrap_or((b, m))),
        }
    }
}

/// Ce que devient une case (a l'altitude `y`) ou la saison veut `n` couches ; None : rien n'y change. `genere` : ce que la Terre y a fait pousser,
/// ou, sous une neige qui couvre un jardin, la plante du joueur.
fn case(b: B, m: u8, n: u8, y: i32, genere: &mut dyn FnMut() -> (B, u8)) -> Option<(B, u8)> {
    let neuf = match b {
        AIR if n > 0 => (SNOW_LAYER, SAISON | (n - 1)),
        SNOW_LAYER if m & SAISON != 0 && n > 0 => (SNOW_LAYER, m & !7 | (n - 1)),
        SNOW_LAYER if m & SAISON != 0 && m & PLANTE != 0 => genere(),
        SNOW_LAYER if m & SAISON != 0 => (AIR, 0),
        // Ce qui est tombe sous les yeux du joueur : la saison ne fait qu'y ajouter.
        SNOW_LAYER if n > (m & 7) + 1 => (SNOW_LAYER, SAISON | (n - 1)),
        // Une plante se couche dessous : celle de la Terre, ou celle d'un jardin.
        _ if n > 0 && b != SNOW_LAYER && (plante(b, m) || pied(b, m, y)) => match la_meme(genere(), (b, m)) {
            true => (SNOW_LAYER, SAISON | PLANTE | (n - 1)),
            false if vegetal(b, m) => (SNOW_LAYER, SAISON | PLANTE | SEMEE | (n - 1)),
            false => return None,
        },
        _ => return None,
    };
    (neuf != (b, m)).then_some(neuf)
}

/// La neige d'une colonne ou personne n'a rien change ; `c` : un de ses cubes, deja genere. (La reserve la calcule.)
pub fn manteau(gardes: &Gardes, s: &dyn Source, k: Cle, quand: usize, toit: &[i32; 256], c: &Cube) -> Option<Arc<Manteau>> {
    let col = (k[0], k[2]);
    if let Some((q, m)) = gardes.lock().unwrap_or_else(|e| e.into_inner()).get(&col) {
        if *q == quand {
            return m.clone();
        }
    }
    let mut cubes: HashMap<i32, Cube> = HashMap::from([(k[1], c.clone())]);
    let m = Manteau::de(k[0], k[2], quand, toit, &mut |x, y, z| Some(cubes.entry(y >> 4).or_insert_with(|| s.cube(k[0], y >> 4, k[2])).get(x, (y & 15) as usize, z))).map(Arc::new);
    let mut g = gardes.lock().unwrap_or_else(|e| e.into_inner());
    if g.len() >= 2048 {
        let mut un = false;
        g.retain(|_, _| {
            un = !un;
            un
        });
    }
    g.insert(col, (quand, m.clone()));
    m
}

/// Ce cube sans la neige de la saison, tel qu'il se sauve : les plantes qu'elle couvre y sont, et ce qu'on a ote avant elle manque. None :
/// il n'en a pas.
pub fn sans_neige(genere: impl FnOnce() -> Cube, ici: &Cube) -> Option<Cube> {
    let Cube::Plein(p) = ici else {
        return match ici {
            Cube::Uniforme { b, m } if de_saison(*b, *m) => Some(Cube::AIR),
            _ => None,
        };
    };
    if !p.b.palette(|b| b == SNOW_LAYER) || !p.m.palette(|m| m & SAISON != 0) {
        return None;
    }
    let neiges: Vec<usize> = (0..4096usize).filter(|i| de_saison(p.b[*i], p.m[*i])).collect();
    if neiges.is_empty() {
        return None;
    }
    let genere = neiges.iter().any(|i| p.m[*i] & (PLANTE | SEMEE) == PLANTE).then(genere);
    let mut p = p.clone();
    for i in neiges {
        let semee = (p.m[i] & SEMEE != 0).then(|| rendre(p.art.remove(&(i as u16)).unwrap_or(0)));
        let dessous = match semee {
            Some((b, m, _)) => (b, m),
            None => genere.as_ref().filter(|_| p.m[i] & PLANTE != 0).map_or((AIR, 0), |g| g.get(i % 16, i / 256, i / 16 % 16)),
        };
        // (Une plante de deux cases se releve entiere, ou pas du tout si l'on a bati au-dessus.)
        let haut = semee.map_or(haute(dessous.0), |s| s.2).then_some(i + 256).filter(|j| *j < 4096);
        let libre = haut.is_none_or(|j| p.b[j] == AIR);
        (p.b[i], p.m[i]) = if libre { dessous } else { (AIR, 0) };
        if let (Some(j), true) = (haut, libre) {
            (p.b[j], p.m[j]) = match (semee, &genere) {
                (None, Some(g)) => g.get(j % 16, j / 256, j / 16 % 16),
                _ => (dessous.0, dessous.1 | DOOR_UPPER),
            };
        }
    }
    p.b.compact();
    p.m.compact();
    Some(Cube::Plein(p))
}

/// La saison ne couvre que la surface, sur la face ou elle est vraiment.
fn a_ciel(cx: i32, cz: i32) -> bool {
    globe::couche_de_z(cz as f64 * 16.0) == 0 && globe::sur_face(cx * 16, cz * 16)
}

impl World {
    /// L'annee avance : les colonnes chargees suivent, quelques-unes a chaque tick.
    pub(crate) fn suivre_l_hiver(&mut self, jd: f64) {
        if self.terre.is_none() || !shared::terre::globe(self.dim) || shared::terre::fige(self.dim) {
            return;
        }
        let quand = neige::pas(jd);
        if self.hiver.quand.replace(quand) != Some(quand) {
            self.hiver.attendent.clear();
            self.hiver.a_couvrir = self.chunks.keys().copied().filter(|(x, z)| a_ciel(*x, *z)).collect();
        }
        let debut = Instant::now();
        while debut.elapsed() < PAR_TICK {
            let Some(&(cx, cz)) = self.hiver.a_couvrir.iter().next() else { return };
            self.hiver.a_couvrir.remove(&(cx, cz));
            if self.chunks.contains_key(&(cx, cz)) {
                self.recouvrir(cx, cz, quand);
            }
        }
    }

    /// Le cube `k` vient d'arriver, sous la neige de ce pas de l'annee (ou nu).
    pub(crate) fn neige_arrive(&mut self, k: Cle, pas: Option<usize>) {
        let col = (k[0], k[2]);
        if self.hiver.quand.is_some() && (pas != self.hiver.quand || self.hiver.attendent.contains(&col)) && a_ciel(k[0], k[2]) {
            self.hiver.a_couvrir.insert(col);
        }
    }

    /// La neige d'une colonne chargee, ou que l'on y ait bati : un toit abrite, ce qu'on a creuse se remplit.
    fn recouvrir(&mut self, cx: i32, cz: i32, quand: usize) {
        self.hiver.attendent.remove(&(cx, cz));
        let toit = self.toit(cx, cz);
        let en = |k: usize, y: i32| [cx * 16 + (k % 16) as i32, y, cz * 16 + (k / 16) as i32];
        let manque = Cell::new(false);
        let m = Manteau::de(cx, cz, quand, &toit, &mut |x, y, z| {
            let c = self.get(en(z * 16 + x, y));
            manque.set(manque.get() || c.is_none());
            c
        });
        if manque.get() {
            self.hiver.attendent.insert((cx, cz));
        }
        let places: Vec<(usize, i32, u8)> = match m {
            Some(m) => m.places().collect(),
            None if !self.chunks[&(cx, cz)].c.b.palette(|b| b == SNOW_LAYER) => return,
            // Il n'y en a plus : celle qui restait s'en va.
            None => (0..256).filter(|k| toit[*k] > i32::MIN).flat_map(|k| {
                let bas = (toit[k] - ARBRE..toit[k]).rev().find(|y| self.get(en(k, *y)).is_some_and(|(b, m)| de_saison(b, m)));
                [Some((k, toit[k], 0)), bas.map(|y| (k, y, 0))].into_iter().flatten()
            }).collect(),
        };
        let mut cubes: HashMap<i32, Cube> = HashMap::new();
        for (k, y, n) in places {
            let p = en(k, y);
            let Some((b, v)) = self.get(p) else { continue };
            let semee = self.semee(p);
            let neuf = case(b, v, n, y, &mut || match semee {
                Some((b, m, _)) => (b, m),
                None => cubes.entry(y >> 4).or_insert_with(|| self.cube_genere([cx, y >> 4, cz])).get(k % 16, (y & 15) as usize, k / 16),
            });
            if let Some((b2, v2)) = neuf.filter(|n| n.1 & SEMEE == 0 || n.0 != SNOW_LAYER || semee.is_some() || self.se_couche(p, b)) {
                self.poser_la_neige(p, b2, v2);
            }
        }
    }

    /// Change une case de la neige de la saison : ni sauvee, ni sentie par ses voisines. Une plante de deux cases se couche et se releve entiere.
    pub(crate) fn poser_la_neige(&mut self, p: [i32; 3], b: B, m: u8) {
        self.hiver.pose = true;
        let dessus = [p[0], p[1] + 1, p[2]];
        let avant = self.get(p).filter(|a| b == SNOW_LAYER && !matches!(a.0, SNOW_LAYER | AIR));
        let deux = avant.is_some_and(|(b, v)| haute(b) || m & SEMEE != 0 && self.en_haut(p, b, v));
        self.relever(p, b, m);
        if deux {
            self.set(dessus, AIR, 0);
        }
        if let Some((b, v)) = avant.filter(|_| m & SEMEE != 0) {
            self.set_art(p, ranger(b, v, deux));
        }
        self.hiver.pose = false;
    }

    /// La plante semee que couvre la neige de la case `p`, s'il y en a une.
    fn semee(&self, p: [i32; 3]) -> Option<(B, u8, bool)> {
        self.get(p).filter(|(b, m)| de_saison(*b, *m) && m & SEMEE != 0).map(|_| rendre(self.art(p)))
    }

    /// Le haut de cette plante est dans la case du dessus (le mais, quand il a monte).
    fn en_haut(&self, p: [i32; 3], b: B, m: u8) -> bool {
        shared::usa::cultures::double_des(b).is_some() && m & DOOR_UPPER == 0 && self.get([p[0], p[1] + 1, p[2]]) == Some((b, m | DOOR_UPPER))
    }

    /// La neige peut coucher cette plante d'un jardin : elle n'a pas de parure a elle, et ne monte pas plus haut que deux cases (une canne a
    /// sucre, une liane restent debout).
    fn se_couche(&self, p: [i32; 3], b: B) -> bool {
        let m = self.get(p).map_or(0, |x| x.1);
        self.art(p) == 0 && (haute(b) || p[1] & 15 != 15 && self.en_haut(p, b, m) || self.get([p[0], p[1] + 1, p[2]]).is_some_and(|x| x.0 != b))
    }

    /// Met `b` a la place d'une neige ; d'une plante de deux cases, le haut aussi, ou rien si l'on a bati au-dessus.
    fn relever(&mut self, p: [i32; 3], b: B, m: u8) {
        let dessus = [p[0], p[1] + 1, p[2]];
        let semee = self.semee(p).filter(|_| b != SNOW_LAYER);
        if !semee.map_or(haute(b), |s| s.2) {
            self.set(p, b, m);
        } else if self.get(dessus).is_some_and(|c| c.0 == AIR) {
            let (h, hm) = if semee.is_some() { (b, m | DOOR_UPPER) } else { self.genere_en(dessus) };
            self.set(p, b, m);
            self.set(dessus, h, hm);
        } else {
            self.set(p, AIR, 0);
        }
    }

    /// Une neige s'en va : ce qu'elle couvrait reparait.
    pub(crate) fn decouvrir(&mut self, p: [i32; 3], m: u8) {
        let (b, m) = self.sous_la_neige(p, m);
        self.relever(p, b, m);
    }

    /// La neige qui tombe couche la petite plante de la case `p` : celle que la Terre y a fait pousser, ou celle d'un jardin.
    pub(crate) fn coucher(&mut self, p: [i32; 3], b: B, m: u8) {
        if self.terre.is_none() || !plante(b, m) {
            return;
        }
        let semee = !la_meme(self.genere_en(p), (b, m));
        if semee && (!vegetal(b, m) || !self.se_couche(p, b) || self.en_haut(p, b, m)) {
            return;
        }
        self.set(p, SNOW_LAYER, SAISON | PLANTE | if semee { SEMEE } else { 0 });
        if semee {
            self.set_art(p, ranger(b, m, false));
        }
    }

    fn genere_en(&self, p: [i32; 3]) -> (B, u8) {
        self.cube_genere(p.map(|v| v >> 4)).get((p[0] & 15) as usize, (p[1] & 15) as usize, (p[2] & 15) as usize)
    }

    /// Ce qu'une couche de neige laisse en s'en allant : la petite plante qu'elle couvrait, si son sol est toujours la, ou rien.
    fn sous_la_neige(&self, p: [i32; 3], m: u8) -> (B, u8) {
        if m & (SAISON | PLANTE) != SAISON | PLANTE {
            return (AIR, 0);
        }
        // (Celle d'un jardin revient toujours ; sans son sol, elle tombe d'elle-meme, et se ramasse.)
        if let Some((b, m, _)) = self.semee(p) {
            return (b, m);
        }
        let sol = self.get([p[0], p[1] - 1, p[2]]).map_or(AIR, |x| x.0);
        Some(self.genere_en(p)).filter(|(b, _)| *b != AIR && shared::items::support_ok(*b, sol)).unwrap_or((AIR, 0))
    }
}

impl World {
    /// Le pied de l'arbre dont `top` est la cime, ou la neige qu'elle porte : la case ou la neige se pose dessous.
    pub(crate) fn pied_de_l_arbre(&self, x: i32, top: i32, z: i32) -> Option<[i32; 3]> {
        let en = |y: i32| self.get([x, y, z]);
        if !(arbre(en(top)?.0) || en(top)?.0 == SNOW_LAYER && arbre(en(top - 1)?.0)) {
            return None;
        }
        for y in (top - ARBRE..top - 1).rev() {
            let (b, m) = en(y)?;
            if matches!(b, AIR | SNOW_LAYER) || arbre(b) || plante(b, m) || haute(b) {
                continue;
            }
            return porte(b, m).then_some([x, y + 1, z]);
        }
        None
    }
}

impl Server {
    /// Ou la neige tombe, ou fond, dans ce morceau de pays : la ou elle a du retard sur ses voisines, ou de l'avance ; au hasard, un pre se
    /// couvrirait de quilles. Une case qui n'en porte pas garde son tour : l'eau y gele, la marmite s'y remplit.
    pub(crate) fn ou_la_neige_change(&mut self, x: i32, z: i32) -> (i32, i32) {
        let Some(y) = self.top_solid_any(x, z) else { return (x, z) };
        let t = self.temps_terre([x, y, z]);
        let fond = t.degres >= 1.0;
        if !fond && !(t.pluie && self.sky_kind(x, y + 1, z) == crate::meteo::Precip::Snow) {
            return (x, z);
        }
        let couches = |s: &Server, x: i32, z: i32| -> Option<f64> {
            let y = s.top_solid_any(x, z)?;
            let (b, m) = s.world.get([x, y, z])?;
            let (b, m, libre) = if nu(b) {
                let p = s.world.pied_de_l_arbre(x, y, z)?;
                let (b, m) = s.world.get(p)?;
                (b, m, true)
            } else {
                (b, m, s.snow_fits([x, y + 1, z]))
            };
            let n = if b == SNOW_LAYER { (m & 7) as f64 + 1.0 } else if plante(b, m) || libre { 0.0 } else { return None };
            Some(n - inegale(x, z))
        };
        let Some(ici) = couches(self, x, z) else { return (x, z) };
        let mut mieux = (ici, (x, z));
        for _ in 0..7 {
            let q = ((x & !15) + self.rng.range(0, 16), (z & !15) + self.rng.range(0, 16));
            if let Some(n) = couches(self, q.0, q.1).filter(|n| if fond { *n > mieux.0 } else { *n < mieux.0 }) {
                mieux = (n, q);
            }
        }
        mieux.1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::{DIRT, GRASS, STONE, TALLGRASS};
    use shared::woods;

    /// Une colonne de cases, du bas vers le haut, et la neige qu'une demi-epaisseur y pose.
    fn pose(l: &[(B, u8)], couches: u8) -> [Option<(i32, u8)>; 2] {
        let toit = l.iter().rposition(|c| c.0 != AIR).unwrap() as i32;
        Manteau::colonne(toit, &mut |y| l.get(y as usize).copied(), &|_, part| (couches as f64 * part) as u8, &|_| 1.0).unwrap()
    }

    #[test]
    fn la_neige_se_pose_sur_le_sol_et_sur_les_arbres() {
        let (air, herbe, feuille, tronc) = ((AIR, 0), (TALLGRASS, 0), (woods::leaves(0), woods::LEAF_WILD), (woods::log(0), 0));
        // Un pre ; une touffe d'herbe, qu'elle couche ; le sol d'une foret, moins couvert que la cime.
        assert_eq!(pose(&[(STONE, 0), (GRASS, 0), air], 4), [Some((2, 4)), None]);
        assert_eq!(pose(&[(STONE, 0), (GRASS, 0), herbe, air], 4), [None, Some((2, 4))]);
        assert_eq!(pose(&[(GRASS, 0), air, air, feuille, feuille, air], 10), [Some((5, 5)), Some((1, 6))]);
        // Un arbre nu : tout tombe au sol.
        let hetre = (shared::blocks::LEAVES, woods::LEAF_WILD);
        assert_eq!(pose(&[(GRASS, 0), air, air, hetre, hetre, air], 4), [None, Some((1, 4))]);
        // Un tronc prend sa place ; un toit abrite ; l'eau n'en garde pas.
        assert_eq!(pose(&[(GRASS, 0), tronc, tronc, feuille, air], 10), [Some((4, 5)), None]);
        assert_eq!(pose(&[(GRASS, 0), air, air, (STONE, 0), air], 4), [Some((4, 4)), None]);
        assert_eq!(pose(&[(DIRT, 0), (blocks::WATER, 0), air], 4), [None, None]);
        // Celle qui y est deja compte pour rien.
        assert_eq!(pose(&[(GRASS, 0), (SNOW_LAYER, SAISON | 2), air], 4), [Some((1, 4)), None]);
    }

    /// Une pente raide laisse glisser la neige, d'un bord a l'autre de la colonne ; un toit et un rebord la gardent.
    #[test]
    fn une_pente_raide_la_laisse_glisser() {
        let pays = |h: &dyn Fn(i32, i32) -> i32| -> [i32; 256] { std::array::from_fn(|k| h(k as i32 % 16, k as i32 / 16)) };
        for (pas, garde) in [(0, 1.0), (1, 1.0), (2, 0.5), (3, 0.2), (4, 0.0), (7, 0.0)] {
            for (i, j) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let t = pays(&|x, z| 100 + pas * (x * i + z * j));
                assert!((0..256).all(|k| tient(&t, k % 16, k / 16, t[k as usize]) == garde), "{pas} {i} {j}");
            }
        }
        let t = pays(&|x, z| if (4..8).contains(&x) && z > 11 { 110 } else { 100 });
        assert!((0..256).all(|k| tient(&t, k % 16, k / 16, t[k as usize]) == 1.0));
    }

    /// Ce que la saison change dans une case, et ce qu'elle laisse.
    #[test]
    fn la_saison_couvre_et_decouvre() {
        let herbe = (TALLGRASS, 0);
        let va = |c: (B, u8), n: u8| case(c.0, c.1, n, 3, &mut || herbe);
        assert_eq!(va((AIR, 0), 3), Some((SNOW_LAYER, SAISON | 2)));
        assert_eq!(va(herbe, 3), Some((SNOW_LAYER, SAISON | PLANTE | 2)));
        assert_eq!(va((SNOW_LAYER, SAISON | PLANTE | 2), 0), Some(herbe), "la plante revient au printemps");
        assert_eq!(va((SNOW_LAYER, SAISON | 2), 0), Some((AIR, 0)));
        assert_eq!(va((SNOW_LAYER, SAISON | 2), 3), None);
        // Ce qui est tombe sous les yeux du joueur ne s'en va pas d'un coup, et ce qu'il a bati reste.
        assert_eq!((va((SNOW_LAYER, 4), 2), va((SNOW_LAYER, 4), 7)), (None, Some((SNOW_LAYER, SAISON | 6))));
        assert_eq!((va((STONE, 0), 3), va((blocks::LEVER, 0), 3), va((blocks::COBWEB, 0), 3)), (None, None, None));
        // Son ble, lui, passe l'hiver sous la neige.
        assert_eq!(va((blocks::WHEAT, 7), 3), Some((SNOW_LAYER, SAISON | PLANTE | SEMEE | 2)));
        for (b, m, deux) in [(blocks::WHEAT, 7, false), (shared::apport::MAIS, 5, true), (shared::flowers::HIMAWARI, 0, true)] {
            assert_eq!(rendre(ranger(b, m, deux)), (b, m, deux));
        }
        // Un buisson a mûri depuis : elle le couvre aussi.
        let baies = |ne: u8, la: u8| case(shared::apport::MYRTILLIER, la, 3, 3, &mut || (shared::apport::MYRTILLIER, ne));
        assert_eq!((baies(2, 3), baies(3, 3), baies(3, 1)), (Some((SNOW_LAYER, SAISON | PLANTE | 2)), Some((SNOW_LAYER, SAISON | PLANTE | 2)), Some((SNOW_LAYER, SAISON | PLANTE | 2))));
        // Une plante de deux cases se couche par le pied, sauf a cheval sur deux cubes.
        let grande = |y: i32, m: u8| case(blocks::KAYA, m, 3, y, &mut || (blocks::KAYA, m));
        assert_eq!((grande(14, 0), grande(15, 0), grande(4, blocks::DOOR_UPPER)), (Some((SNOW_LAYER, SAISON | PLANTE | 2)), None, None));
    }

    /// Un pre a la hauteur de Davos, partout : une touffe d'herbe toutes les trois cases, et de hautes herbes toutes les onze.
    struct Pre;
    const SOL: i32 = 1560;
    fn touffe(x: i32, z: i32) -> i32 {
        if (x + 2 * z).rem_euclid(11) == 0 { 2 } else { ((x + z).rem_euclid(3) == 0) as i32 }
    }
    impl Source for Pre {
        fn edition(&self) -> String {
            "pre".into()
        }
        fn cube(&self, cx: i32, cy: i32, cz: i32) -> Cube {
            Cube::de(|x, y, z| match (cy * 16 + y as i32 - SOL, touffe(cx * 16 + x as i32, cz * 16 + z as i32)) {
                (0, 1) => (TALLGRASS, 0),
                (0, 2) => (blocks::KAYA, 0),
                (1, 2) => (blocks::KAYA, blocks::DOOR_UPPER),
                (-1, _) => (GRASS, 0),
                (h, _) if h < 0 => (DIRT, 0),
                _ => (AIR, 0),
            })
        }
        fn toit(&self, cx: i32, cz: i32) -> [i32; 256] {
            std::array::from_fn(|k| SOL - 1 + touffe(cx * 16 + k as i32 % 16, cz * 16 + k as i32 / 16))
        }
        fn sol(&self, _: i32, _: i32) -> (i32, bool) {
            (SOL, false)
        }
        fn milieux(&self, _: i32, _: i32) -> [u8; 16] {
            [0; 16]
        }
        fn horizon(&self, _: shared::planete::horizon::Tuile) -> Option<Vec<u8>> {
            None
        }
        fn bourg(&self, _: usize) -> Option<shared::planete::bourgs::Resume> {
            None
        }
        fn naissance(&self, _: u64) -> (f64, f64) {
            (46.81, 9.84)
        }
    }

    /// Le 20 janvier et le 20 juillet 2027 (jours juliens).
    const JANVIER: f64 = 2_461_425.5;
    const JUILLET: f64 = 2_461_606.5;
    fn suivre(w: &mut World, jd: f64) {
        (0..100).for_each(|_| w.suivre_l_hiver(jd));
    }
    /// Un dossier pour un monde, et le cube du sol a Davos.
    fn dossier(nom: &str) -> (std::path::PathBuf, Cle) {
        let d = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../target/essais/{nom}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let (x, z) = globe::colonne_de(46.81, 9.84);
        (d, [x.floor() as i32 >> 4, SOL >> 4, z.floor() as i32 >> 4])
    }
    fn ouvrir(d: &std::path::Path, k: Cle, jd: f64) -> World {
        let mut w = World::open(7, Some(d.to_path_buf()), shared::terre::GLOBE);
        w.terre = Some(Arc::new(Pre));
        suivre(&mut w, jd);
        w.charger_cube(k);
        suivre(&mut w, jd);
        w
    }

    /// Il est la avant nous : le pre est blanc en janvier, vert en juillet, et rien de tout cela ne se sauve.
    #[test]
    fn l_hiver_est_la_avant_nous() {
        let (d, k) = dossier("hiver");
        let (janvier, juillet) = (JANVIER, JUILLET);
        let ouvrir = |jd: f64| ouvrir(&d, k, jd);
        let en = |i: i32, y: i32, j: i32| [k[0] * 16 + i, y, k[2] * 16 + j];
        let neige = |w: &World| (0..256).filter(|n| w.get(en(n % 16, SOL, n / 16)).is_some_and(|(b, m)| de_saison(b, m))).count();

        let mut w = ouvrir(janvier);
        assert_eq!(neige(&w), 256);
        assert!((0..256).all(|n| w.get(en(n % 16, SOL + 1, n / 16)) == Some((AIR, 0))), "les hautes herbes sont couchees");
        assert!(w.toit(k[0], k[2]).iter().all(|t| *t == SOL), "et le ciel commence juste au-dessus d'elle");
        assert!(w.cubes.changes.is_empty() && w.updates.is_empty(), "elle ne marque rien et ne reveille rien");
        // Un toit de pierre, et l'on s'en va.
        for (i, j) in (4..8).flat_map(|i| (4..8).map(move |j| (i, j))) {
            w.set(en(i, SOL + 4, j), STONE, 0);
        }
        w.sauver_cubes();
        drop(w);

        // L'ete : l'herbe est la ou la Terre l'avait mise, et le toit ou on l'a pose.
        let mut w = ouvrir(juillet);
        let genere = Pre.cube(k[0], k[1], k[2]);
        for (i, y, j) in (0..16).flat_map(|i| (0..16).flat_map(move |y| (0..16).map(move |j| (i, y, j)))) {
            let p = en(i, k[1] * 16 + y, j);
            let du = if p[1] == SOL + 4 && (4..8).contains(&i) && (4..8).contains(&j) { (STONE, 0) } else { genere.get(i as usize, y as usize, j as usize) };
            assert_eq!(w.get(p), Some(du), "{i} {y} {j}");
        }
        // L'hiver revient sous nos yeux : blanc partout, sauf sous le toit, qui la porte.
        suivre(&mut w, janvier);
        assert_eq!(neige(&w), 256 - 16);
        assert!((4..8).all(|i| w.get(en(i, SOL + 5, 5)).is_some_and(|(b, m)| de_saison(b, m))));
        suivre(&mut w, juillet);
        assert_eq!((neige(&w), w.get(en(5, SOL + 5, 5))), (0, Some((AIR, 0))));
        drop(w);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Un jardin passe l'hiver sous la neige : tout y est encore au printemps, meme si l'on a quitte le monde entre-temps.
    #[test]
    fn un_jardin_passe_l_hiver_sous_la_neige() {
        use shared::{apport::{COQUELICOT, MAIS}, blocks::{crop_meta, LEVER, SATOKIBI, WHEAT}, flowers::HIMAWARI};
        let (d, k) = dossier("jardin");
        let en = |i: i32, y: i32| [k[0] * 16 + i, SOL + y, k[2] * 16 + 7];
        let couchees = [(1, 0, COQUELICOT, 0), (2, 0, WHEAT, crop_meta(5)), (3, 0, MAIS, crop_meta(6)), (3, 1, MAIS, crop_meta(6) | DOOR_UPPER), (4, 0, HIMAWARI, 0), (4, 1, HIMAWARI, DOOR_UPPER)];
        let debout = [(6, 0, LEVER, 0), (7, 0, SATOKIBI, 0), (7, 1, SATOKIBI, 8), (7, 2, SATOKIBI, 3)];
        let sol = [(2, -1, FARMLAND, 7), (3, -1, FARMLAND, 7), (5, -1, FARMLAND, 0)];
        let au_complet = |w: &World, quand: &str| {
            for (i, y, b, m) in couchees.into_iter().chain(debout).chain(sol) {
                assert_eq!(w.get(en(i, y)), Some((b, m)), "{quand}, en {i} {y}");
                assert_eq!(w.art(en(i, y)), 0, "{quand}, en {i} {y}");
            }
            assert_eq!(w.get(en(5, 0)), Some((AIR, 0)), "{quand}");
        };
        let sous_la_neige = |w: &World, quand: &str| {
            assert!((1..6).all(|i| w.get(en(i, 0)).is_some_and(|(b, m)| de_saison(b, m))), "{quand}");
            assert!([3, 4].iter().all(|i| w.get(en(*i, 1)) == Some((AIR, 0))), "{quand} : les grandes sont couchees");
            assert!(debout.iter().all(|(i, y, b, m)| w.get(en(*i, *y)) == Some((*b, *m))), "{quand} : un levier et une canne a sucre restent debout");
        };
        let mut w = ouvrir(&d, k, JUILLET);
        for (i, y) in (1..8).flat_map(|i| (0..3).map(move |y| (i, y))) {
            w.set(en(i, y), AIR, 0);
        }
        for (i, y, b, m) in sol.into_iter().chain(couchees).chain(debout) {
            assert!(w.set(en(i, y), b, m));
        }
        au_complet(&w, "en juillet");
        w.sauver_cubes();
        w.updates.clear();
        suivre(&mut w, JANVIER);
        sous_la_neige(&w, "en janvier");
        assert!(w.cubes.changes.is_empty() && w.updates.is_empty(), "elle ne marque rien et ne reveille rien");
        // On en degage un peu : la plante est la. Un autre pas de l'annee la recouvre.
        let (b, m) = w.get(en(2, 0)).unwrap();
        assert_eq!(b, SNOW_LAYER);
        w.decouvrir(en(2, 0), m);
        assert_eq!((w.get(en(2, 0)), w.art(en(2, 0))), (Some((WHEAT, crop_meta(5))), 0));
        suivre(&mut w, JANVIER + 12.0);
        sous_la_neige(&w, "fin janvier");
        w.sauver_cubes();
        drop(w);
        // On revient en hiver, puis en ete.
        let mut w = ouvrir(&d, k, JANVIER);
        sous_la_neige(&w, "de retour en janvier");
        suivre(&mut w, JUILLET);
        au_complet(&w, "l'ete d'apres");
        drop(w);
        au_complet(&ouvrir(&d, k, JUILLET), "de retour en juillet");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Un cube se sauve sans sa neige : les plantes qu'elle couvre y sont.
    #[test]
    fn la_neige_de_la_saison_ne_se_sauve_pas() {
        let nu = Cube::de(|x, y, _| if y < 4 { (GRASS, 0) } else if y == 4 && x % 3 == 0 { (TALLGRASS, 0) } else { (AIR, 0) });
        let m = Manteau((0..256).map(|_| [Some((4, 3)), None]).collect(), Vec::new());
        let blanc = m.couvrir(0, nu.clone());
        assert_eq!((blanc.get(0, 4, 0), blanc.get(1, 4, 0)), ((SNOW_LAYER, SAISON | PLANTE | 2), (SNOW_LAYER, SAISON | 2)));
        assert!(sans_neige(|| nu.clone(), &blanc) == Some(nu.clone()));
        assert!(sans_neige(|| nu.clone(), &nu).is_none());
        assert!(crate::cubes::difference(&nu, &blanc).is_none());
        // Un trou creuse sous la neige, lui, se sauve.
        let troue = Cube::de(|x, y, z| if (x, y, z) == (5, 3, 5) { (AIR, 0) } else { blanc.get(x, y, z) });
        let garde = crate::cubes::appliquer(&nu, &crate::cubes::difference(&nu, &troue).unwrap()).unwrap();
        assert_eq!((garde.get(5, 3, 5).0, garde.get(0, 4, 0).0, garde.get(1, 4, 0).0), (AIR, TALLGRASS, AIR));
    }
}
