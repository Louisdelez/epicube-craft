//! Ce qui fait vivre la Terre (etape 5 du plan, `docs/plan-terre/05-surface.md`) : les arbres et les plantes de chaque
//! milieu (lot V6), les coraux et les algues (V3), les grottes et les minerais selon la roche (V7). Tout se tire au sort
//! de la place seule : le meme cube est toujours le meme, sur toute machine.
use super::*;
use planete_recette::milieu::*;
use planete_recette::terrain::bruit;
use shared::apport as ap;
use shared::blocks::*;
use shared::planete::contrees::{self, choisir, flore};
use shared::planete::{ecoregions, gisements, mineraux};
use shared::trees::{self as tr, Cell, Forme};
use shared::util::{hash, noise2, Rng};

/// Un bloc qui n'est ni le sol ni la roche : sa place (`x`, `z` dans le carre dont il part, ou autour), et sa force :
/// un tronc prend la place d'un feuillage, qui prend celle d'une herbe.
#[derive(Clone, Copy)]
pub(super) struct Case {
    pub b: B,
    pub y: i16,
    pub x: i8,
    pub z: i8,
    pub m: u8,
    pub force: u8,
}
const HERBE: u8 = 0;
const FEUILLE: u8 = 1;
const TRONC: u8 = 2;
/// Ce qui est bati prend la place de tout, l'air de ses pieces compris.
const BATI: u8 = 3;

/// Tout ce qui pousse sur un carre, du bas vers le haut, et son toit : le plus haut bloc de chaque colonne.
pub(super) struct Vert {
    pub cases: Vec<Case>,
    pub toit: [i32; 256],
    /// Les enseignes et les panneaux : (y, colonne, texte).
    pub textes: Vec<(i16, u8, String)>,
}

/// Un pied d'arbre.
#[derive(Clone, Copy)]
struct Pied {
    x: i32,
    z: i32,
    y: i32,
    forme: Forme,
    /// Le plus fort de deux voisins trop serres pousse, l'autre non.
    rang: u32,
}

/// Une place d'arbre tous les cinq blocs, dans les deux sens.
const MAILLE: i32 = 5;
/// Le tirage des arbres et des plantes, le meme pour toutes les parties : il n'y a qu'une Terre.
const SEL: u32 = 0x7e44_1ea5;
/// Plus bas sous le sol, plus de grottes ni de minerais : la roche pleine (l'etape 6 la travaillera).
const PROFOND: i32 = 300;

/// Les carres autour d'un endroit, lus une fois chacun.
struct Voisins<'a> {
    s: &'a Service,
    vus: std::cell::RefCell<HashMap<(i32, i32), Arc<Carre>>>,
}

impl Voisins<'_> {
    fn carre(&self, cx: i32, cz: i32) -> Arc<Carre> {
        self.vus.borrow_mut().entry((cx, cz)).or_insert_with(|| self.s.carre(cx, cz)).clone()
    }
    fn colonne(&self, x: i32, z: i32) -> Colonne {
        self.vus.borrow_mut().entry((x >> 4, z >> 4)).or_insert_with(|| self.s.carre(x >> 4, z >> 4)).c[((z & 15) * 16 + (x & 15)) as usize]
    }
}

/// Un recif de corail ne vit pas le long des cotes ou remonte une eau froide.
fn eau_a_corail(lat: f64, lon: f64) -> bool {
    lat.abs() < 30.0 && !((-28.0..-2.0).contains(&lat) && (-90.0..-69.0).contains(&lon) || (8.0..30.0).contains(&lat) && (-32.0..-8.0).contains(&lon) || (-30.0..-4.0).contains(&lat) && (5.0..20.0).contains(&lon))
}

/// Les laminaires meurent dans une eau a plus de vingt et un degres : il n'y en a ni en Mediterranee, ni dans la mer Noire.
pub(super) fn eau_a_laminaires(lat: f64, lon: f64) -> bool {
    (0..12).all(|m| shared::planete::air::normales(lat, lon, (m as f64 + 0.5) / 12.0).mer < 21.5)
}

/// Le bloc d'une matiere. La recette et le jeu lisent le meme fichier (`milieu.rs`), chacun de son cote : un rang pour
/// passer de l'un a l'autre.
fn bloc(m: Matiere) -> B {
    contrees::bloc(shared::planete::milieu::MATIERES[m as usize])
}

impl Service {
    fn voisins(&self) -> Voisins<'_> {
        Voisins { s: self, vus: Default::default() }
    }

    /// L'arbre qui voudrait pousser a cette place de la grille.
    fn pied(&self, v: &Voisins, gx: i32, gz: i32) -> Option<Pied> {
        let r = hash(gx, 0x71, gz, SEL);
        let (x, z) = (gx * MAILLE + (r % 5) as i32, gz * MAILLE + (r / 5 % 5) as i32);
        if !globe::sur_face(x, z) {
            return None;
        }
        let c = v.colonne(x, z);
        let f = flore(c.milieu);
        let (part, sortes) = match c.couvert {
            Couvert::Foret => f.foret,
            Couvert::Fourre => f.fourre,
            Couvert::Herbe | Couvert::Marais => f.isoles,
            Couvert::Mangrove => (74, &[(tr::HIRUGI, 3), (tr::TALL_HIRUGI, 2)][..]),
            _ => return None,
        };
        if r / 25 % 100 >= part || c.dessus().eau() {
            return None;
        }
        // Les vrais arbres de l'ecoregion, la ou on les connait.
        let vrais = (c.couvert != Couvert::Mangrove && self.regles(x as f64, z as f64) >= 2)
            .then(|| {
                let (lat, lon) = globe::latlon_de(x as f64 + 0.5, z as f64 + 0.5);
                ecoregions::peuplement(ecoregions::melee(lat, lon, hash(gx, 0x76, gz, SEL)), c.milieu)
            })
            .flatten();
        let sortes = match (vrais, c.couvert) {
            (Some(p), Couvert::Foret) => &p.foret[..],
            (Some(p), Couvert::Fourre) => &p.fourre,
            (Some(p), _) => &p.isoles,
            _ => sortes,
        };
        let dessous = bloc(c.dessus());
        let forme = choisir(sortes, hash(gx, 0x72, gz, SEL))?;
        // Un palmier vient aussi sur le sable, comme les buissons des deserts.
        if !(is_dirt(dessous) || matches!(dessous, GRASS | MOSS) || matches!(dessous, SAND | AKASUNA | ap::SABLE_CORAIL) && matches!(tr::essence(forme), shared::woods::PALMIER | shared::woods::SAXAOUL | shared::woods::TAMARIS)) {
            return None;
        }
        // Ni dans le petrole qui suinte, ni sur son bitume.
        if self.regles(x as f64, z as f64) >= editions::TENUES && self.depots(x >> 4, z >> 4).noir(&v.carre(x >> 4, z >> 4), x, z).is_some() {
            return None;
        }
        // Rien ne pousse sur les maisons ni contre leurs murs.
        let large = tr::crown(forme) as i32 + 1;
        let la = v.carre(x >> 4, z >> 4);
        if la.bourgs.iter().any(|b| b.tient(x, z, large)) || la.rails.as_ref().is_some_and(|r| r.tient(((z & 15) * 16 + (x & 15)) as usize, large as f64)) {
            return None;
        }
        Some(Pied { x, z, y: c.haut, forme, rang: hash(gx, 0x73, gz, SEL) })
    }

    /// Les arbres dont le pied est dans ce carre, en blocs ; ils debordent sur les carres voisins.
    fn pousses(&self, cx: i32, cz: i32) -> Arc<Vec<Case>> {
        if let Some(p) = self.pousses.lire(&(cx, cz)) {
            return p;
        }
        let v = self.voisins();
        let (x0, z0) = (cx * 16, cz * 16);
        const AUTOUR: i32 = 2;
        let (ga, gb) = (x0.div_euclid(MAILLE) - AUTOUR, z0.div_euclid(MAILLE) - AUTOUR);
        let n = (x0 + 15).div_euclid(MAILLE) + AUTOUR - ga + 1;
        let m = (z0 + 15).div_euclid(MAILLE) + AUTOUR - gb + 1;
        let mut out = Vec::new();
        // Rien ne pousse ici : inutile de regarder autour.
        let ici = self.carre(cx, cz);
        if ici.c.iter().any(|c| matches!(c.couvert, Couvert::Foret | Couvert::Fourre | Couvert::Herbe | Couvert::Marais | Couvert::Mangrove)) {
            let pieds: Vec<Option<Pied>> = (0..n * m).map(|k| self.pied(&v, ga + k % n, gb + k / n)).collect();
            for j in AUTOUR..m - AUTOUR {
                for i in AUTOUR..n - AUTOUR {
                    let Some(p) = pieds[(j * n + i) as usize] else { continue };
                    if (p.x >> 4, p.z >> 4) != (cx, cz) {
                        continue;
                    }
                    let serre = (-AUTOUR..=AUTOUR).flat_map(|a| (-AUTOUR..=AUTOUR).map(move |b| (a, b))).filter(|d| *d != (0, 0)).any(|(a, b)| {
                        pieds[((j + b) * n + i + a) as usize].is_some_and(|q| {
                            let d = (p.x - q.x).pow(2) + (p.z - q.z).pow(2);
                            // Deux houppiers se touchent, sans se confondre.
                            let r = (tr::crown(p.forme) + tr::crown(q.forme)) * 5;
                            (q.rang, q.x, q.z) > (p.rang, p.x, p.z) && d * 64 < r * r
                        })
                    });
                    if !serre {
                        self.planter(&v, p, (x0, z0), &mut out);
                    }
                }
            }
        }
        self.pousses.garder((cx, cz), out)
    }

    fn planter(&self, v: &Voisins, p: Pied, (x0, z0): (i32, i32), out: &mut Vec<Case>) {
        // Un arbre a cheval sur une arete de la Terre se verrait coupe : il ne pousse pas.
        let r = tr::reach(p.forme);
        if !globe::sur_face(p.x - r, p.z - r) || !globe::sur_face(p.x + r, p.z + r) {
            return;
        }
        let sol = |q: [i32; 3]| v.colonne(p.x + q[0], p.z + q[2]).matiere(p.y + q[1]);
        let at = |q: [i32; 3]| match sol(q) {
            None => Cell::Air,
            Some(m) if m.eau() => Cell::Water,
            Some(Matiere::Vase) => Cell::Mud,
            Some(_) => Cell::Hard,
        };
        let mut rng = Rng::new((hash(p.x, 0x74, p.z, SEL) as u64) << 32 | hash(p.z, 0x75, p.x, SEL) as u64);
        // Les formes se dressent dans un monde de 384 blocs : on les y pose a une hauteur ordinaire.
        let Some(t) = tr::build(p.forme, &mut rng, 100, 384, &at) else { return };
        let mut mettre = |q: [i32; 3], b: B, m: u8, force: u8| {
            let (x, z) = (p.x + q[0] - x0, p.z + q[2] - z0);
            if (-16..32).contains(&x) && (-16..32).contains(&z) {
                out.push(Case { b, y: (p.y + q[1]) as i16, x: x as i8, z: z as i8, m, force });
            }
        };
        for q in &t.soil {
            if sol(*q).is_some_and(|m| !m.eau() && t.turns_soil(bloc(m))) {
                mettre(*q, t.soil_block(), 0, TRONC);
            }
        }
        for q in &t.leaves {
            if at(*q) == Cell::Air {
                mettre(*q, t.leaf(), shared::woods::LEAF_WILD, FEUILLE);
            }
        }
        for (q, axe) in &t.logs {
            if matches!(at(*q), Cell::Air | Cell::Water) {
                mettre(*q, t.log(), *axe, TRONC);
            }
        }
        for (q, b, m) in &t.extra {
            let libre = match *b {
                DORO_NE => at(*q) == Cell::Mud,
                MOSS_CARPET | ap::MOUSSE_ESPAGNOLE => at(*q) == Cell::Air,
                _ => matches!(at(*q), Cell::Air | Cell::Water),
            };
            if libre {
                mettre(*q, *b, *m, if *b == DORO_NE { TRONC } else { FEUILLE });
            }
        }
        for (q, m) in tr::vines(&t, &mut rng, false, &|q| at(q) == Cell::Air) {
            mettre(q, TSUTA, m, HERBE);
        }
    }

    /// Tout ce qui pousse sur un carre d'une face.
    pub(super) fn vert(&self, cx: i32, cz: i32) -> Arc<Vert> {
        if let Some(v) = self.verts.lire(&(cx, cz)) {
            return v;
        }
        let ici = self.carre(cx, cz);
        let mut t: std::collections::BTreeMap<(i16, i8, i8), Case> = Default::default();
        // Les arbres d'ici et des carres voisins, toujours dans le meme ordre : deux carres voisins montrent le meme arbre.
        for dz in -1..=1 {
            for dx in -1..=1 {
                for c in self.pousses(cx + dx, cz + dz).iter() {
                    let (x, z) = (c.x as i32 + dx * 16, c.z as i32 + dz * 16);
                    if (0..16).contains(&x) && (0..16).contains(&z) {
                        let c = Case { x: x as i8, z: z as i8, ..*c };
                        t.entry((c.y, c.z, c.x)).and_modify(|d| if c.force > d.force { *d = c }).or_insert(c);
                    }
                }
            }
        }
        let (lat, lon) = globe::latlon_de(cx as f64 * 16.0 + 8.0, cz as f64 * 16.0 + 8.0);
        let corail = eau_a_corail(lat, lon);
        // Les vraies plantes de l'ecoregion ; les parties d'avant gardent celles du milieu.
        let regles = self.regles(cx as f64 * 16.0 + 8.0, cz as f64 * 16.0 + 8.0);
        let neuves = regles >= 2;
        let laminaires = regles < editions::TENUES || ici.c.iter().any(|c| matches!(c.milieu, MER_TEMPEREE | MER_FROIDE)) && eau_a_laminaires(lat, lon);
        let petrole = (regles >= editions::TENUES).then(|| self.depots(cx, cz)).filter(|d| !d.bouches.is_empty());
        for (k, c) in ici.c.iter().enumerate() {
            let (x, z) = (k as i32 % 16, k as i32 / 16);
            let mut poser = |y: i32, b: B, m: u8| {
                let c = Case { b, y: y as i16, x: x as i8, z: z as i8, m, force: HERBE };
                t.entry((c.y, c.z, c.x)).or_insert(c);
            };
            let (gx, gz) = (cx * 16 + x, cz * 16 + z);
            if ici.bourgs.iter().any(|b| b.tient(gx, gz, 0)) || ici.rails.as_ref().is_some_and(|r| r.nu(k)) {
                continue;
            }
            if c.dessus().eau() {
                sous_l_eau(c, (gx, gz), corail, laminaires, &mut poser);
                continue;
            }
            let herbier = neuves.then(|| ecoregions::herbier(ecoregions::melee(lat, lon, hash(gx, 0x83, gz, SEL)), c.milieu)).flatten();
            // Un tronc est la, ou la racine d'un arbre.
            if t.get(&(c.haut as i16, z as i8, x as i8)).is_some() {
                continue;
            }
            if petrole.as_ref().is_some_and(|d| d.noir(&ici, gx, gz).is_some()) {
                continue;
            }
            let seul = |b: B| b != CACTUS || [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|d| {
                let (a, b) = (x + d.0, z + d.1);
                (0..16).contains(&a) && (0..16).contains(&b) && ici.c[(b * 16 + a) as usize].haut <= c.haut && !t.contains_key(&(c.haut as i16, b as i8, a as i8))
            });
            let Some((b, m, n)) = plante(c, gx, gz, herbier).filter(|p| seul(p.0)) else { continue };
            for i in 0..n {
                let c = Case { b, y: (c.haut + i) as i16, x: x as i8, z: z as i8, m: if i == 1 && shared::kusa::double(b) { shared::flowers::UPPER } else { m }, force: HERBE };
                t.entry((c.y, c.z, c.x)).or_insert(c);
            }
        }
        if regles >= editions::TENUES {
            self.chutes(&ici, cx, cz, &mut |x, y, z| {
                t.insert((y as i16, z, x), Case { b: WATER, y: y as i16, x, z, m: shared::liquide::CHUTE, force: BATI });
            });
        }
        let mut toit: [i32; 256] = std::array::from_fn(|k| ici.c[k].haut - 1);
        for c in t.values() {
            let h = &mut toit[c.z as usize * 16 + c.x as usize];
            *h = (*h).max(c.y as i32);
        }
        let mut ouvertes = [false; 256];
        let mut batir = |&(y, k, b, m): &(i16, u8, B, u8)| {
            let c = Case { b, y, x: (k % 16) as i8, z: (k / 16) as i8, m, force: BATI };
            t.insert((c.y, c.z, c.x), c);
            let h = &mut toit[k as usize];
            if b != AIR {
                *h = (*h).max(y as i32);
            } else if y as i32 == *h {
                ouvertes[k as usize] = true;
            }
        };
        let ici_batis: Vec<_> = ici.bourgs.iter().filter_map(|b| b.carres.get(&(cx, cz))).collect();
        ici_batis.iter().flat_map(|k| &k.cases).for_each(&mut batir);
        let mut textes: Vec<(i16, u8, String)> = ici_batis.iter().flat_map(|k| k.textes.iter().cloned()).collect();
        // Le chemin de fer, par-dessus les rues des villages.
        if let Some(r) = &ici.rails {
            let (cases, noms) = r.batir(shared::planete::rails::reseau(), &|k| (ici.c[k].sol(), ici.c[k].haut), !ici.bourgs.is_empty());
            cases.iter().for_each(&mut batir);
            textes.extend(noms);
        }
        // La ou batir a ote le dessus du sol : le toit descend jusqu'au premier bloc.
        for k in (0..256).filter(|k| ouvertes[*k]) {
            let (x, z) = ((k % 16) as i8, (k / 16) as i8);
            while toit[k] > ici.c[k].fond() - 100 {
                let la = t.get(&(toit[k] as i16, z, x)).map_or(toit[k] < ici.c[k].haut, |c| c.b != AIR);
                if la {
                    break;
                }
                toit[k] -= 1;
            }
        }
        self.verts.garder((cx, cz), Vert { cases: t.into_values().collect(), toit, textes })
    }

    /// Le rideau des chutes : devant chaque riviere dont l'eau arrive au moins deux metres au-dessus de la colonne d'a cote.
    fn chutes(&self, ici: &Carre, cx: i32, cz: i32, poser: &mut dyn FnMut(i8, i32, i8)) {
        for (k, c) in ici.c.iter().enumerate() {
            let (x, z) = (k as i32 % 16, k as i32 / 16);
            let haut = [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().filter_map(|(i, j)| {
                let (a, b) = (x + i, z + j);
                let lire = |c: &Colonne| (c.dessus() == Matiere::Lac && c.haut >= ici.c[k].haut + 2).then_some(c.haut);
                if (0..16).contains(&a) && (0..16).contains(&b) { lire(&ici.c[(b * 16 + a) as usize]) } else { lire(&self.carre(cx + (a >> 4), cz + (b >> 4)).c[((b & 15) * 16 + (a & 15)) as usize]) }
            }).max();
            for y in haut.into_iter().flat_map(|h| c.haut..h) {
                poser(x as i8, y, z as i8);
            }
        }
    }

    /// Un cube de la Terre, arbres, grottes et minerais compris.
    pub(super) fn cube_vivant(&self, cx: i32, cy: i32, cz: i32) -> Cube {
        if !globe::sur_face(cx * 16, cz * 16) {
            // Au-dela d'une arete : les colonnes de la face voisine, telles qu'elles sont la-bas.
            let mut vrais: HashMap<(i32, i32), Cube> = HashMap::new();
            let places: Vec<_> = (0..256).map(|k| globe::bloc([cx * 16 + k % 16, 0, cz * 16 + k / 16]).map(|q| (q[0], q[2]))).collect();
            for (x, z) in places.iter().flatten() {
                vrais.entry((x >> 4, z >> 4)).or_insert_with(|| self.cube_vivant(x >> 4, cy, z >> 4));
            }
            return Cube::de(|x, y, z| places[z * 16 + x].map_or((AIR, 0), |(a, b)| vrais[&(a >> 4, b >> 4)].get((a & 15) as usize, y, (b & 15) as usize)));
        }
        let ici = self.carre(cx, cz);
        let (y0, y1) = (cy * 16, cy * 16 + 16);
        let (bas, haut) = ici.c.iter().fold((i32::MAX, i32::MIN), |(a, b), c| (a.min(c.fond()), b.max(c.haut)));
        // Les vrais gisements, qui descendent parfois a des kilometres.
        let depots = (y0 < haut && y1 > bas - 4_200 && self.regles(cx as f64 * 16.0 + 8.0, cz as f64 * 16.0 + 8.0) >= 2).then(|| self.depots(cx, cz));
        let ici_dessous = depots.as_ref().is_some_and(|d| d.locaux.iter().any(|l| l.touche(bas - y1, haut - y0)) || !d.bouches.is_empty() && y1 > bas - 80);
        let bati = ici.bourgs.iter().filter_map(|b| b.carres.get(&(cx, cz))).filter_map(|k| k.cases.first()).map(|c| c.0 as i32).chain(ici.rails.as_ref().and_then(|r| r.bas())).min();
        if y1 <= bas - ROCHES && !ici_dessous && bati.is_none_or(|b| y1 <= b) {
            // Sous les roches nommees de la surface : la croute, puis le manteau.
            let croute = self.croute(cx, cz);
            return Cube::de(|x, y, z| (profondeur::roche(y0 + y as i32, &croute[z * 16 + x]), 0));
        }
        // Les plus grands arbres font une soixantaine de blocs.
        if y0 >= haut + 100 && bati.is_none() {
            return Cube::AIR;
        }
        let vert = self.vert(cx, cz);
        if y0 > vert.toit.iter().copied().max().unwrap_or(i32::MIN) {
            return Cube::AIR;
        }
        let mut t = vec![(AIR, 0u8); 4096];
        let croute = (y0 < haut - ROCHES).then(|| self.croute(cx, cz));
        for (k, c) in ici.c.iter().enumerate() {
            for y in y0..y1.min(c.haut) {
                if let Some(l) = croute.as_ref().filter(|_| y < c.fond() - ROCHES) {
                    t[((y - y0) as usize) << 8 | k] = (profondeur::roche(y, &l[k]), 0);
                } else if let Some(m) = c.matiere(y) {
                    t[((y - y0) as usize) << 8 | k] = (bloc(m), 0);
                }
            }
        }
        if y0 < haut && y1 > bas - PROFOND {
            let vraie = self.regles(cx as f64 * 16.0 + 8.0, cz as f64 * 16.0 + 8.0) >= 3;
            minerais(&ici, [cx, cy, cz], vraie, depots.as_ref().map(|d| &d.province[..]), &mut t);
        }
        if let Some(d) = depots.as_ref().filter(|_| ici_dessous) {
            gisements_du_cube(&ici, d, [cx, cy, cz], &mut t);
        }
        if y0 < haut && y1 > bas - PROFOND && self.regles(cx as f64 * 16.0 + 8.0, cz as f64 * 16.0 + 8.0) >= CRISTALLINE {
            cristaux(&ici, [cx, cy, cz], depots.as_ref().is_some_and(|d| d.celebre), &mut t);
        }
        if y0 < haut && y1 > bas - PROFOND {
            self.grottes(&ici, [cx, cy, cz], &mut t);
        }
        let de = vert.cases.partition_point(|c| (c.y as i32) < y0);
        for c in vert.cases[de..].iter().take_while(|c| (c.y as i32) < y1) {
            t[((c.y as i32 - y0) as usize) << 8 | (c.z as usize) << 4 | c.x as usize] = (c.b, c.m);
        }
        let mut cube = Cube::de(|x, y, z| t[y << 8 | z << 4 | x]);
        // Les enseignes et le panneau au nom du lieu.
        if let Cube::Plein(c) = &mut cube {
            for (y, k, s) in &vert.textes {
                if (y0..y1).contains(&(*y as i32)) {
                    c.text.insert(((*y as i32 - y0) as u16) << 8 | *k as u16, s.clone());
                }
            }
        }
        cube
    }

    /// Les grottes (V7) : de vastes salles et beaucoup de galeries dans le calcaire, de rares boyaux dans le granit et le
    /// basalte, rien dans le sel ni le sol meuble ; jamais pres du fond d'une eau, qui s'y viderait.
    fn grottes(&self, ici: &Carre, [cx, cy, cz]: [i32; 3], t: &mut [(B, u8)]) {
        if ici.c.iter().all(|c| c.dessus().eau()) {
            return;
        }
        let (y0, x0, z0) = (cy * 16, cx * 16, cz * 16);
        let sec = (-1..=1).flat_map(|i| (-1..=1).map(move |j| (i, j))).map(|(i, j)| self.carre(cx + i, cz + j).eau).min().unwrap_or(i32::MAX).saturating_sub(10);
        if y0 >= sec {
            return;
        }
        // Trois champs de bruit dans l'espace (ils n'ont donc pas de couture), lus tous les quatre blocs et adoucis entre.
        const N: usize = 5;
        let mut champ = [[0f32; N * N * N]; 3];
        for k in 0..N * N {
            let d = globe::direction((x0 + (k % N) as i32 * 4) as f64, (z0 + (k / N) as i32 * 4) as f64);
            for y in 0..N {
                let p = (d * (globe::RAYON + (y0 + y as i32 * 4) as f64)).to_array();
                for (i, (onde, sel)) in [(33.0, 0x61), (33.0, 0x62), (61.0, 0x63)].into_iter().enumerate() {
                    champ[i][y * N * N + k] = bruit(p.map(|v| v / onde), sel) as f32;
                }
            }
        }
        let lire = |i: usize, x: usize, y: usize, z: usize| {
            let (a, b, c) = (x / 4, y / 4, z / 4);
            let (u, v, w) = ((x % 4) as f32 / 4.0, (y % 4) as f32 / 4.0, (z % 4) as f32 / 4.0);
            let g = |x: usize, y: usize, z: usize| champ[i][y * N * N + z * N + x];
            let l = |p: f32, q: f32, t: f32| p + (q - p) * t;
            let bas = l(l(g(a, b, c), g(a + 1, b, c), u), l(g(a, b, c + 1), g(a + 1, b, c + 1), u), w);
            let haut = l(l(g(a, b + 1, c), g(a + 1, b + 1, c), u), l(g(a, b + 1, c + 1), g(a + 1, b + 1, c + 1), u), w);
            l(bas, haut, v)
        };
        for (k, c) in ici.c.iter().enumerate() {
            // La largeur des galeries, et le seuil des salles.
            let (galerie, salle) = match c.pile {
                CARBONATES => (0.105, 0.62),
                EVAPORITES | MEUBLE | FOND_MARIN => continue,
                CANYON | MIXTE => (0.075, 0.76),
                GRANITES | BASALTES | GABBROS | DIORITES => (0.05, 2.0),
                _ => (0.06, 0.82),
            };
            // Sous la foret, et partout ailleurs qu'aux entrees, le plafond tient.
            // Sous une maison, il n'y a pas de trou.
            let maison = ici.bourgs.iter().any(|b| b.tient(x0 + (k % 16) as i32, z0 + (k / 16) as i32, 2)) || ici.rails.as_ref().is_some_and(|r| r.tient(k, 2.0));
            let ouvert = !maison && matches!(c.couvert, Couvert::Rien | Couvert::Herbe | Couvert::Nu) && c.couches().iter().all(|m| !matches!(m.0, Matiere::Glace | Matiere::Neige));
            for y in y0..(y0 + 16).min(c.haut).min(sec) {
                let sous = c.haut - y;
                if sous > PROFOND || sous < 7 && !ouvert || maison && sous < 40 {
                    continue;
                }
                let (x, h, z) = (k % 16, (y - y0) as usize, k / 16);
                let etroit = if sous < 14 { 0.7 } else { 1.0 } * if sous > PROFOND - 24 { (PROFOND - sous) as f32 / 24.0 } else { 1.0 };
                let creux = lire(0, x, h, z).abs() < galerie * etroit && lire(1, x, h, z).abs() < galerie * etroit || sous > 14 && lire(2, x, h, z) > salle + (1.0 - etroit);
                if creux {
                    t[h << 8 | k] = (AIR, 0);
                }
            }
        }
    }
}

/// Ce que le sous-sol d'un carre a de connu : ses gisements, et ce dont sa region est riche.
pub(super) struct Depots {
    locaux: Vec<gisements::Local>,
    /// Par ou le petrole en sort.
    bouches: Vec<gisements::Bouche>,
    province: Vec<(u8, f32)>,
    /// On y a decrit un mineral pour la premiere fois.
    celebre: bool,
}

impl Depots {
    /// Le petrole ou le bitume de cette colonne (voir `gisements::Bouche::sous`) ; rien sous une maison, une rue ou une voie ferree.
    fn noir(&self, ici: &Carre, x: i32, z: i32) -> Option<(i32, bool)> {
        let s = self.bouches.iter().filter_map(|b| b.sous(x, z)).max_by_key(|s| (s.1, s.0))?;
        let bati = ici.bourgs.iter().any(|b| b.tient(x, z, 1)) || ici.rails.as_ref().is_some_and(|r| r.tient(((z & 15) * 16 + (x & 15)) as usize, 1.0));
        (!bati).then_some(s)
    }
}

impl Service {
    fn depots(&self, cx: i32, cz: i32) -> Arc<Depots> {
        if let Some(d) = self.depots.lire(&(cx, cz)) {
            return d;
        }
        let (lat, lon) = globe::latlon_de(cx as f64 * 16.0 + 8.0, cz as f64 * 16.0 + 8.0);
        let locaux = gisements::du_carre(lat, lon);
        let bouches = if self.regles(cx as f64 * 16.0 + 8.0, cz as f64 * 16.0 + 8.0) >= editions::TENUES { gisements::bouches(&locaux, cx, cz) } else { Vec::new() };
        self.depots.garder((cx, cz), Depots { locaux, bouches, province: gisements::province(lat, lon), celebre: !mineraux::decouvertes(lat, lon, mineraux::AUTOUR).is_empty() })
    }
}

/// Les vrais gisements qui passent dans un cube.
fn gisements_du_cube(ici: &Carre, d: &Depots, [cx, cy, cz]: [i32; 3], t: &mut [(B, u8)]) {
    let y0 = cy * 16;
    for (k, c) in ici.c.iter().enumerate() {
        let (x, z, sol) = (cx * 16 + k as i32 % 16, cz * 16 + k as i32 / 16, c.sol());
        if y0 >= sol {
            continue;
        }
        let u = globe::direction(x as f64 + 0.5, z as f64 + 0.5);
        let mut place = gisements::Place { p: u * globe::RAYON, x, z, e: [0.0; 2] };
        for l in &d.locaux {
            place.e = l.ecart(u);
            gisements::colonne(l, &place, sol, sol - c.fond(), (sol - y0 - 15, sol - y0), &mut |s, m| {
                let y = sol - s;
                if let Some(q) = usize::try_from(y - y0).ok().filter(|h| *h < 16 && y < sol) {
                    t[q << 8 | k] = gisements::bloc(m, y < c.fond() && est_sombre(c, y));
                }
            });
        }
        // Une source de petrole, jusqu'a sa poche ; et le bitume qu'elle a laisse.
        if let Some((n, brut)) = d.noir(ici, x, z) {
            for y in (sol - n).max(y0)..sol.min(y0 + 16) {
                t[((y - y0) as usize) << 8 | k] = (if brut { ap::SUINTEMENT } else { ap::ROCHE_ASPHALTE }, 0);
            }
        }
    }
}

fn est_sombre(c: &Colonne, y: i32) -> bool {
    matches!(c.roche(y), Matiere::Basalte | Matiere::ArdoiseNoire | Matiere::ArdoiseBleue)
}

/// Les minerais d'un cube (V7) : des amas tires au sort, dans la roche qui les porte et a la profondeur ou on les trouve.
/// `vraie` : rien d'invente dans la roche. `province` : ce dont la region est riche, d'apres ses vrais gisements ; None : les anciennes regles, qui l'ignorent.
fn minerais(ici: &Carre, [cx, cy, cz]: [i32; 3], vraie: bool, province: Option<&[(u8, f32)]>, t: &mut [(B, u8)]) {
    let c = &ici.c[8 * 16 + 8];
    let sous = c.haut - (cy * 16 + 8);
    if c.dessus().eau() && sous > 60 {
        return;
    }
    let sedimentaire = matches!(c.pile, MEUBLE | GRES | CANYON | MIXTE | CARBONATES | ROUGE);
    let cristallin = matches!(c.pile, GRANITES | GNEISS | DIORITES | RHYOLITES);
    let volcanique = matches!(c.pile, BASALTES | ANDESITES | GABBROS);
    // Ce qui est rare ne l'est moins que pres de ses gisements.
    let rare = if province.is_some() { 2 } else { 1 };
    // (minerai, amas pour cent cubes, taille, de telle a telle profondeur)
    let sortes: [(B, u32, i32, i32, i32); 8] = [
        (COAL_ORE, if c.pile == CARBONATES { 90 } else if sedimentaire { 230 } else { 0 }, 16, 0, 260),
        (IRON_ORE, if volcanique || c.pile == ROUGE { 230 } else { 160 }, 9, 0, 300),
        (COPPER_ORE, if volcanique || c.pile == DIORITES { 170 } else { 60 }, 10, 0, 200),
        (GOLD_ORE, if cristallin { 45 } else { 12 } / rare, 8, 40, 300),
        (GUNJO_ORE, if matches!(c.pile, GNEISS | CARBONATES) { 40 } else { 14 } / rare, 7, 40, 260),
        // Cette pierre-la n'existe pas : sur la Terre habitee, la poudre des signaux se fait de cuivre et de charbon.
        (VOLT_ORE, if vraie { 0 } else { 110 }, 8, 130, 300),
        (DIAMOND_ORE, if matches!(c.pile, GNEISS | GABBROS) { 45 } else { 16 } / rare, 6, 170, 300),
        (shared::maizokin::MAIZOKIN, if cristallin && c.haut > 1200 { 60 } else { 0 }, 3, 10, 300),
    ];
    let mut amas = |s: u32, (b, part, taille, de, a): (B, u32, i32, i32, i32), deux_roches: bool| {
        if part == 0 || sous + 8 < de || sous - 8 > a {
            return;
        }
        let mut rng = Rng::new((hash(cx, cy, cz, SEL + 0x100 + s) as u64) << 32 | hash(cz, cx, cy, SEL + 0x200) as u64);
        for _ in 0..part / 100 + (rng.range(0, 100) < (part % 100) as i32) as u32 {
            // Un amas marche au hasard depuis son coeur, sans sortir du cube.
            let mut p = [rng.range(1, 15), rng.range(1, 15), rng.range(1, 15)];
            for _ in 0..taille * 2 {
                let k = (p[2] * 16 + p[0]) as usize;
                let (c, y) = (&ici.c[k], cy * 16 + p[1]);
                let sous = c.haut - y;
                if y < c.fond() && (de..=a).contains(&sous) {
                    t[(p[1] as usize) << 8 | k] = (b, (deux_roches && est_sombre(c, y)) as u8);
                }
                let i = rng.range(0, 3) as usize;
                p[i] = (p[i] + rng.range(0, 2) * 2 - 1).clamp(0, 15);
            }
        }
    };
    for (s, sorte) in sortes.into_iter().enumerate() {
        amas(s as u32, sorte, true);
    }
    for &(m, force) in province.unwrap_or_default() {
        // Les pierres fines restent rares, meme chez elles.
        let part = match m {
            gisements::DIAMANT | 40..=48 => 14.0,
            gisements::OR | 6 | 13 | 23 => 45.0,
            _ => 80.0,
        };
        amas(0x40 + m as u32, (gisements::matiere(m).bloc, (part * force) as u32, 6, 4, 300), gisements::du_jeu(m));
    }
}

/// Les regles a partir desquelles la roche a ses poches de cristaux (`docs/plan-terre/11-tout-sur-terre.md`).
const CRISTALLINE: u16 = 5;

/// Une poche de cristaux dans un cube sur douze ; dans deux sur trois autour des lieux ou l'on a decrit des mineraux. La
/// poche n'a qu'un mineral, que `mineraux::poche` retrouve quand on la casse ; la meta garde sa roche.
fn cristaux(ici: &Carre, [cx, cy, cz]: [i32; 3], celebre: bool, t: &mut [(B, u8)]) {
    if hash(cx, cy, cz, SEL + 0x300) % 100 >= if celebre { 66 } else { 8 } {
        return;
    }
    let roche = mineraux::de_la_pile(ici.c[8 * 16 + 8].pile);
    let m = &mineraux::tous()[mineraux::poche([cx * 16, cy * 16, cz * 16], roche) as usize];
    let b = mineraux::cristaux(m);
    let mut rng = Rng::new((hash(cx, cy, cz, SEL + 0x301) as u64) << 32 | hash(cz, cx, cy, SEL + 0x302) as u64);
    let mut p = [rng.range(1, 15), rng.range(1, 15), rng.range(1, 15)];
    for _ in 0..14 {
        let k = (p[2] * 16 + p[0]) as usize;
        let c = &ici.c[k];
        let y = cy * 16 + p[1];
        if y < c.fond() && c.haut - y < PROFOND {
            t[(p[1] as usize) << 8 | k] = (b, roche as u8);
        }
        let i = rng.range(0, 3) as usize;
        p[i] = (p[i] + rng.range(0, 2) * 2 - 1).clamp(0, 15);
    }
}

/// La plante d'une colonne : son bloc, sa meta et sa hauteur.
fn plante(c: &Colonne, x: i32, z: i32, herbier: Option<&ecoregions::Herbier>) -> Option<(B, u8, i32)> {
    let f = herbier.map_or_else(|| flore(c.milieu), |h| &h.0);
    let dessous = bloc(c.dessus());
    let (part, sortes) = match (c.couvert, dessous) {
        (Couvert::Mangrove, _) => return None,
        (_, SAND | AKASUNA | GRAVEL | ap::SABLE_CORAIL) if c.couvert != Couvert::Rien => f.sec,
        (Couvert::Foret, _) => f.sousbois,
        (Couvert::Fourre, _) => f.buissons,
        // Ni roseaux ni massettes dans les tourbieres du froid : de l'herbe rase.
        (Couvert::Marais, _) if froid(c.milieu) => (380, &[(TALLGRASS, 6), (KAYA, 2)][..]),
        (Couvert::Marais, _) if herbier.is_some_and(|h| !h.1 .1.is_empty()) => herbier?.1,
        (Couvert::Marais, _) => (520, &[(ap::QUENOUILLE, 5), (TALLGRASS, 6), (KAYA, 3)][..]),
        (Couvert::Herbe | Couvert::Toundra, _) => f.pre,
        (Couvert::Nu, _) => (f.pre.0 / 5, f.pre.1),
        _ => return None,
    };
    let (r, r2) = (hash(x, 0x81, z, SEL), hash(x, 0x82, z, SEL));
    // Rien ne pousse sur le sel.
    if herbier.is_some() && dessous == ap::CROUTE_SEL {
        return None;
    }
    // Les fleurs et les hautes herbes viennent par taches.
    let tache = noise2(x as f64 * 0.045, z as f64 * 0.045, SEL + 3);
    if (r % 1000) as f32 >= part as f32 * (1.0 + 0.6 * tache) {
        return None;
    }
    let total: u32 = sortes.iter().map(|s| s.1).sum();
    let n = if r2 % 3 == 0 { ((noise2(x as f64 * 0.09, z as f64 * 0.09, SEL + 4) * 0.5 + 0.5).clamp(0.0, 0.999) * total as f32) as u32 } else { r2 / 3 };
    let mut b = choisir(sortes, n)?;
    if herbier.is_some() && !ecoregions::herbe(b) {
        // Les vraies fleurs poussent entre elles, une sorte par tache d'une dizaine de metres, et l'herbe nue entre les taches.
        let bord = |s: u32, onde: f64| (noise2(x as f64 / 5.0, z as f64 / 5.0, SEL + s) as f64 * 4.0 + if s == 6 { x as f64 } else { z as f64 }).div_euclid(onde) as i32;
        let (px, pz) = (bord(6, 11.0), bord(7, 11.0));
        let ilot = hash(px, 0x84, pz, SEL);
        let l: Vec<(B, u32)> = sortes.iter().copied().filter(|s| ecoregions::herbe(s.0) == (ilot % 100 >= 45 && (r2 >> 12) % 8 != 0)).collect();
        let la_leur = if (r2 >> 16) % 5 == 0 { r2 / 7 } else { ilot / 100 };
        b = choisir(&l, la_leur).unwrap_or(b);
    }
    if !shared::items::support_ok(b, dessous) {
        return None;
    }
    Some(match b {
        CACTUS => (b, 0, 1 + (r2 >> 8) as i32 % 3),
        _ if shared::kusa::double(b) => (b, 0, 2),
        _ => (b, if ap::agee(b) { 2 + (r2 >> 9 & 1) as u8 } else { 0 }, 1),
    })
}

/// Ce qui vit dans l'eau : les recifs des mers chaudes, les forets de varech des mers froides, les herbiers, les lotus.
fn sous_l_eau(c: &Colonne, (x, z): (i32, i32), corail: bool, laminaires: bool, poser: &mut dyn FnMut(i32, B, u8)) {
    use shared::sango::{block, place, Coral, Form};
    let (sol, fond) = (c.sol(), c.haut - c.sol());
    let (r, r2) = (hash(x, 0x91, z, SEL), hash(x, 0x92, z, SEL));
    let bruit = |onde: f64, s: u32| noise2(x as f64 / onde, z as f64 / onde, SEL + s);
    if c.dessus() != Matiere::Mer {
        if chaud(c.milieu) && fond <= 2 && r % 9 == 0 {
            poser(c.haut, LOTUS, 0);
        } else if (2..8).contains(&fond) && r % 9 == 0 && bruit(23.0, 5) > 0.1 {
            poser(sol, WATER, AMAMO_SHORT);
        }
        return;
    }
    match c.milieu {
        MER_CHAUDE if corail && (2..=24).contains(&fond) && bruit(47.0, 6) + 0.5 * bruit(13.0, 7) > 0.18 => {
            // Le recif : des bosses de corail, plus hautes au milieu, et des eventails.
            let couleur = (hash(x >> 2, 0x93, z >> 2, SEL) % 5) as u8;
            let n = ((r % 3) as i32 + (bruit(9.0, 8) * 3.0) as i32).clamp(0, fond - 2);
            for y in sol..sol + n {
                poser(y, block(Form::Block, couleur, false), 0);
            }
            if r2 % 3 != 0 {
                let (b, m) = place(Coral { form: if r2 % 2 == 0 { Form::Plant } else { Form::Fan }, color: (couleur + (r2 >> 4) as u8 % 2) % 5, dead: false, wall: None, wet: true });
                poser(sol + n, b, m);
            }
        }
        MER_TEMPEREE | MER_FROIDE if laminaires && (5..=30).contains(&fond) && r % 5 == 0 && bruit(61.0, 9) > 0.2 => {
            let haut = c.haut - 1 - (r2 % 3) as i32;
            for y in sol..=haut {
                poser(y, WATER, KELP + if y == haut { 20 } else { (r2 % 20) as u8 });
            }
        }
        MER_POLAIRE => {}
        _ if (1..=16).contains(&fond) && r % 3 == 0 && bruit(31.0, 10) > 0.15 => poser(sol, WATER, AMAMO_SHORT),
        _ => {}
    }
}
