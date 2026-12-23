//! Les portails entre pays (plan USA, etape 2). Un cadre de pierre de passage, touche du sceau d'un pays, se remplit du
//! voile de ce pays. Le premier passage dresse son jumeau la-bas ; la paire se garde avec la partie (`portails.txt`),
//! et chaque portail ramene toujours au sien.
//!
//! Le jumeau a la meme taille et le meme sens. Il se dresse au meme endroit du monde d'arrivee, sur le sol (ou dans une
//! salle creusee si l'on part de sous terre, sur un ponton si c'est la mer), et il ne remplace jamais que de l'air et
//! du terrain intact (la Terre a 1:1 : au foyer du pays, voir `portail::en_face`) : devant une construction, il se decale, jusqu'a trente-deux blocs, sinon il se pose au-dessus.
//!
//! Ce qui passe passe d'un bloc : le vehicule ou la monture, tous ceux qu'il porte, les betes tenues en laisse, les
//! compagnons debout a huit pas. Les creatures changent de monde telles quelles, sans etre refaites : rien ne s'oublie.
use super::*;
use crate::bateau::Seat;
use shared::blocks::*;
use shared::mobs as mk;
use shared::portail::{self as pt, LEVE, PASSAGE};
use shared::proto::Tether;
use shared::signal::add;
use shared::terre;
use std::collections::BTreeMap;

/// Jusqu'ou le jumeau se decale pour trouver une place libre.
const RAYON: i32 = 32;
/// Un compagnon debout suit son maitre s'il est a huit blocs au plus.
const SUITE: f64 = 8.0;
/// Le fichier des paires, dans le dossier de la partie.
const FICHIER: &str = "portails.txt";

/// Un portail : son monde, le coin bas de son ouverture, son axe (0 : X, 1 : Z), sa largeur et sa hauteur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Bout {
    pub terre: Terre,
    pub o: [i32; 3],
    pub axe: u8,
    pub w: i32,
    pub h: i32,
}

impl Bout {
    /// Le sens de sa largeur, et celui ou on le traverse.
    fn sens(&self) -> ([i32; 3], [i32; 3]) {
        if self.axe == 0 { ([1, 0, 0], [0, 0, 1]) } else { ([0, 0, 1], [1, 0, 0]) }
    }

    /// La case a `i` de large, `j` de haut et `k` devant.
    fn case(&self, i: i32, j: i32, k: i32) -> [i32; 3] {
        let (d, n) = self.sens();
        [self.o[0] + d[0] * i + n[0] * k, self.o[1] + j, self.o[2] + d[2] * i + n[2] * k]
    }

    fn ouverture(self) -> impl Iterator<Item = [i32; 3]> {
        (0..self.w).flat_map(move |i| (0..self.h).map(move |j| self.case(i, j, 0)))
    }

    /// Le cadre, coins compris.
    fn cadre(self) -> impl Iterator<Item = [i32; 3]> {
        (-1..=self.w).flat_map(move |i| (-1..=self.h).map(move |j| (i, j))).filter(move |(i, j)| *i < 0 || *j < 0 || *i == self.w || *j == self.h).map(move |(i, j)| self.case(i, j, 0))
    }

    /// Les chunks que touchent le portail et ses abords, a `r` blocs.
    fn chunks(&self, r: i32) -> impl Iterator<Item = (i32, i32)> {
        let b = self.case(self.w, 0, 0);
        let (x0, x1, z0, z1) = ((self.o[0] - r) >> 4, (b[0] + r) >> 4, (self.o[2] - r) >> 4, (b[2] + r) >> 4);
        (z0..=z1).flat_map(move |z| (x0..=x1).map(move |x| (x, z)))
    }

    /// Ou arrive ce qui se tenait en `p` dans `de` : a la meme place dans l'ouverture, sans toucher le cadre (`l` sa
    /// demi-largeur, `haut` sa hauteur).
    fn place(&self, de: &Bout, p: Vec3, l: f64, haut: f64) -> Vec3 {
        let (large, devant) = if de.axe == 0 { (p.x - de.o[0] as f64, p.z - de.o[2] as f64) } else { (p.z - de.o[2] as f64, p.x - de.o[0] as f64) };
        let w = self.w as f64;
        let large = if w > 2.0 * l { large.clamp(l, w - l) } else { w / 2.0 };
        let y = (p.y - de.o[1] as f64).clamp(0.0, (self.h as f64 - haut).max(0.0));
        let devant = devant.clamp(0.0, 1.0);
        let o = Vec3::new(self.o[0] as f64, self.o[1] as f64 + y, self.o[2] as f64);
        o + if self.axe == 0 { Vec3::new(large, 0.0, devant) } else { Vec3::new(devant, 0.0, large) }
    }
}

/// Les paires de la partie : chaque portail connu, par son monde et son coin, avec lui-meme et son jumeau.
#[derive(Default)]
pub(crate) struct Paires {
    bouts: BTreeMap<(Terre, [i32; 3]), (Bout, Bout)>,
}

impl Paires {
    pub(crate) fn lire(dir: &Option<PathBuf>) -> Paires {
        let texte = dir.as_ref().and_then(|d| disque::lire(&d.join(FICHIER), |b| String::from_utf8(b.to_vec()).ok()).ok()).unwrap_or_default();
        let mut p = Paires::default();
        for l in texte.lines() {
            let n: Vec<i64> = l.split_whitespace().filter_map(|w| w.parse().ok()).collect();
            let bout = |n: &[i64]| Bout { terre: n[0] as Terre, o: [n[1] as i32, n[2] as i32, n[3] as i32], axe: n[4] as u8 & 1, w: (n[5] as i32).clamp(2, 21), h: (n[6] as i32).clamp(3, 21) };
            if n.len() == 14 {
                p.lier(bout(&n[..7]), bout(&n[7..]));
            }
        }
        p
    }

    pub(crate) fn texte(&self) -> String {
        let ecrit = |b: &Bout| format!("{} {} {} {} {} {} {}", b.terre, b.o[0], b.o[1], b.o[2], b.axe, b.w, b.h);
        self.bouts.values().filter(|(a, b)| a < b).map(|(a, b)| format!("{} {}\n", ecrit(a), ecrit(b))).collect()
    }

    pub(crate) fn jumeau(&self, b: &Bout) -> Option<Bout> {
        self.bouts.get(&(b.terre, b.o)).map(|x| x.1)
    }

    fn lier(&mut self, a: Bout, b: Bout) {
        self.delier(&a);
        self.delier(&b);
        self.bouts.insert((a.terre, a.o), (a, b));
        self.bouts.insert((b.terre, b.o), (b, a));
    }

    fn delier(&mut self, a: &Bout) -> Option<Bout> {
        let (_, b) = self.bouts.remove(&(a.terre, a.o))?;
        self.bouts.remove(&(b.terre, b.o));
        Some(b)
    }

    /// Le portail connu le plus proche de `p` dans ce monde (le milieu de son seuil), et le pays ou il mene.
    pub(crate) fn proche(&self, terre: Terre, p: [f64; 3]) -> Option<([i32; 3], Terre)> {
        // Sur la Terre, a vol d'oiseau : le monde plat met loin l'une de l'autre deux faces qui se touchent.
        let globe = shared::terre::globe(terre);
        let vrai = |q: [f64; 3]| if globe { shared::planete::globe::monde(q.into()) } else { q.into() };
        let ici = vrai(p);
        let d = |q: &[i32; 3]| vrai(q.map(f64::from)).distance_squared(ici);
        self.bouts.range((terre, [i32::MIN; 3])..=(terre, [i32::MAX; 3])).map(|(_, (a, b))| (a.case(a.w / 2, 0, 0), b.terre)).min_by(|a, b| d(&a.0).total_cmp(&d(&b.0)))
    }

    /// Le portail connu dont l'ouverture contient `p`.
    fn de(&self, terre: Terre, p: [i32; 3]) -> Option<Bout> {
        self.bouts.range((terre, [i32::MIN; 3])..=(terre, [i32::MAX; 3])).map(|(_, (a, _))| *a).find(|a| (0..3).all(|k| (a.o[k]..=a.case(a.w - 1, a.h - 1, 0)[k]).contains(&p[k])))
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.bouts.len() / 2
    }
}

/// Ce que la generation met dans ce monde, chunk par chunk : pour savoir ce qui est intact.
struct Intact {
    globe: Globe,
    terre: Terre,
    graine: gen::Seed,
    chunks: HashMap<(i32, i32), shared::chunk::Chunk>,
    /// Sur la Terre, cube par cube.
    cubes: HashMap<crate::cubes::Cle, shared::cube::Cube>,
}

/// Ce dont le sol d'un pays est fait, et ce qui y pousse : terres, roches, minerais, glaces, arbres, plantes, liquides.
/// Ni la roche-mere, ni rien de ce qu'on batit.
fn du_terrain(b: B) -> bool {
    b != BEDROCK
        && (shared::creatif::natural(b)
            || shared::ishi::natural(b)
            || shared::haigoke::replaceable(b)
            || matches!(b, WATER | LAVA | SLATE | SNOW_BLOCK | shared::kori::ASSHUKU | shared::kori::AOGORI))
}

impl Intact {
    /// Cette case n'a jamais change, et c'est du terrain (ni maison, ni coffre).
    fn terrain(&mut self, p: [i32; 3], b: B) -> bool {
        if terre::bornes(self.terre).is_some_and(|(bas, haut)| !(bas..haut).contains(&p[1])) || !du_terrain(b) {
            return false;
        }
        let (terre, graine) = (self.terre, self.graine);
        if terre::globe(terre) {
            let k = crate::cubes::cle_de(p);
            let globe = &self.globe;
            let c = self.cubes.entry(k).or_insert_with(|| globe.as_ref().map_or(shared::cube::Cube::AIR, |s| s.cube(k[0], k[1], k[2])));
            return c.get((p[0] & 15) as usize, (p[1] & 15) as usize, (p[2] & 15) as usize).0 == b;
        }
        let c = self.chunks.entry((p[0] >> 4, p[2] >> 4)).or_insert_with(|| gen::generate(terre, graine, p[0] >> 4, p[2] >> 4));
        c.get((p[0] & 15) as usize, p[1] as usize, (p[2] & 15) as usize) == b
    }
}

/// La Terre de la partie, pour un passage qui y mene ou en vient.
type Globe = Option<std::sync::Arc<dyn shared::planete::source::Source>>;

/// La derniere couche pleine de ce monde en (x, z), ou celle de l'eau qui la couvre.
fn sol_de(globe: &Globe, graine: gen::Seed, x: i32, z: i32) -> i32 {
    if terre::globe(graine.terre) {
        return globe.as_ref().map_or(0, |s| s.sol(x, z).0) - 1;
    }
    gen::column_pays(graine, x, z).0.max(graine.sea())
}

impl Server {
    /// La Terre de la partie, si l'un de ces mondes l'est.
    fn globe_de(&self, mondes: &[Terre]) -> Globe {
        if mondes.iter().any(|t| terre::globe(*t)) { self.terre() } else { None }
    }

    /// Charge les abords d'un portail, a `r` blocs : ses colonnes, ou les seuls cubes qu'il touche sur la Terre.
    fn abords(&mut self, b: &Bout, r: i32) {
        for k in b.chunks(r) {
            if terre::globe(self.dim) {
                for cy in (b.o[1] - 4) >> 4..=(b.o[1] + b.h + 4) >> 4 {
                    self.world.charger_cube([k.0, cy, k.1]);
                }
            } else {
                self.world.ensure(k);
            }
        }
    }

    fn bloc(&self, p: [i32; 3]) -> B {
        self.world.get(p).map_or(AIR, |x| x.0)
    }

    /// Le portail dont `p` est une case vide (ou voilee), si son cadre est complet.
    pub(crate) fn cadre_autour(&self, p: [i32; 3]) -> Option<Bout> {
        let libre = |q: [i32; 3]| self.world.get(q).is_some_and(|(b, _)| b == AIR || pt::mene(b).is_some());
        let pierre = |q: [i32; 3]| self.world.get(q).is_some_and(|(b, _)| b == PASSAGE);
        if !libre(p) {
            return None;
        }
        (0..2u8).find_map(|axe| {
            let mut b = Bout { terre: self.dim, o: p, axe, w: 1, h: 1 };
            for _ in 0..21 {
                if libre(b.case(0, -1, 0)) {
                    b.o = b.case(0, -1, 0);
                }
            }
            for _ in 0..21 {
                if libre(b.case(-1, 0, 0)) {
                    b.o = b.case(-1, 0, 0);
                }
            }
            b.w = (0..22).take_while(|i| libre(b.case(*i, 0, 0))).count() as i32;
            b.h = (0..22).take_while(|j| libre(b.case(0, *j, 0))).count() as i32;
            let plein = (2..=21).contains(&b.w)
                && (3..=21).contains(&b.h)
                && b.ouverture().all(libre)
                && (0..b.w).all(|i| pierre(b.case(i, -1, 0)) && pierre(b.case(i, b.h, 0)))
                && (0..b.h).all(|j| pierre(b.case(-1, j, 0)) && pierre(b.case(b.w, j, 0)));
            plein.then_some(b)
        })
    }

    /// Ce portail est debout : son cadre tient, et son voile mene a `vers`.
    fn debout(&mut self, b: &Bout, vers: Terre) -> bool {
        self.abords(b, 1);
        b.ouverture().all(|c| pt::mene(self.bloc(c)) == Some(vers)) && self.cadre_autour(b.o) == Some(*b)
    }

    /// Le clic d'un sceau sur la pierre du cadre (`pos`) ou dans son ouverture (`place`). Vrai si c'etait un sceau.
    pub(crate) fn sceller(&mut self, id: u32, pos: [i32; 3], place: [i32; 3]) -> bool {
        let Some(vers) = self.clients.get(&id).and_then(|c| c.inv[c.sel]).and_then(|st| pt::ouvre(st.id)) else { return false };
        if self.bloc(pos) != PASSAGE && pt::mene(self.bloc(pos)).is_none() {
            return false;
        }
        // Un portail relie deux pays : il ne s'ouvre ni a Yomi, ni a Takamagahara, ni sur le pays ou l'on est.
        if !pt::relie(self.dim) {
            self.info(id, "Aucun portail ne s'ouvre ici : il faut être dans un pays");
            return true;
        }
        if terre::globe(vers) && !crate::planete::prete() {
            self.info(id, "La Terre n'est pas là : ses données (la recette) ne sont pas branchées");
            return true;
        }
        if vers == self.dim {
            self.info(id, if terre::globe(vers) { "Vous êtes déjà sur la Terre : il faut le sceau d'un pays" } else { "C'est le sceau du pays où vous êtes : il faut celui d'un autre pays" });
            return true;
        }
        // L'ouverture, d'ou que l'on touche la pierre : la case visee, ou celle que borde la pierre.
        let autour = [[0, 1, 0], [0, -1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];
        let Some(b) = [pos, place].into_iter().chain(autour.iter().map(|d| add(pos, *d))).find_map(|p| self.cadre_autour(p)) else {
            self.info(id, "Le cadre n'est pas complet : une ouverture d'au moins 2 sur 3, bordée de pierre de passage");
            return true;
        };
        let avant: Vec<Option<Terre>> = b.ouverture().map(|c| pt::mene(self.bloc(c))).collect();
        if avant.iter().all(|a| *a == Some(vers)) {
            return true;
        }
        // Un autre sceau : une autre paire ; l'ancien jumeau s'eteint. Le meme, apres que les deux ont ete brises : la
        // paire s'oublie, et un jumeau neuf se dressera.
        if let Some(vieux) = self.portails.jumeau(&b) {
            let ici = self.dim;
            let change = vieux.terre != vers;
            self.enter(vieux.terre);
            if change {
                self.portails.delier(&b);
                self.eteindre(&vieux, ici);
                self.flush();
            } else if !self.debout(&vieux, ici) {
                self.portails.delier(&b);
            }
            self.enter(ici);
        }
        self.lever(&b, vers);
        self.sound(b.o, shared::proto::sound::BLOC, shared::proto::sound::BLOC_TORII_ENTREE);
        true
    }

    /// Remplit l'ouverture du voile de `vers`.
    fn lever(&mut self, b: &Bout, vers: Terre) {
        let Some(voile) = pt::voile_vers(vers) else { return };
        for c in b.ouverture() {
            self.world.set(c, voile, LEVE | b.axe);
        }
    }

    /// Le voile de ce portail tombe, s'il mene a `vers`.
    fn eteindre(&mut self, b: &Bout, vers: Terre) {
        self.abords(b, 1);
        for c in b.ouverture() {
            if pt::mene(self.bloc(c)) == Some(vers) {
                self.world.set(c, AIR, 0);
            }
        }
    }

    /// Un voile de portail ne tient que borde de pierre de passage ou de son propre voile.
    pub(crate) fn voile_tient(&self, p: [i32; 3], b: B, m: u8) -> bool {
        let d = if m & 1 == 0 { [1, 0, 0] } else { [0, 0, 1] };
        [[0, 1, 0], [0, -1, 0], d, [-d[0], 0, -d[2]]].iter().all(|e| match self.world.get(add(p, *e)) {
            Some((PASSAGE, _)) | None => true,
            Some((q, qm)) => q == b && qm == m,
        })
    }

    /// Un portail dont le voile est tombe, et dont le jumeau l'est aussi : la paire s'oublie.
    fn oublier_les_paires_brisees(&mut self) {
        let mut tombes: std::collections::BTreeSet<Bout> = Default::default();
        for (dim, world) in self.parked.iter_mut().map(|(d, r)| (*d, &mut r.world)).chain([(self.dim, &mut self.world)]) {
            for p in std::mem::take(&mut world.voiles_tombes) {
                tombes.extend(self.portails.de(dim, p));
            }
        }
        for b in tombes {
            let Some(j) = self.portails.jumeau(&b) else { continue };
            self.enter(b.terre);
            if self.debout(&b, j.terre) {
                continue;
            }
            self.enter(j.terre);
            if !self.debout(&j, b.terre) {
                self.portails.delier(&b);
            }
        }
    }

    /// Le jumeau de `de` dans le pays `vers`, dresse ou refait s'il le faut ; None s'il n'y a vraiment pas de place. Le
    /// monde d'arrivee est actif au retour.
    pub(crate) fn jumeau(&mut self, de: &Bout, vers: Terre) -> Option<Bout> {
        let seed = self.world.graine();
        let globe = self.globe_de(&[de.terre, vers]);
        // Sous la mer de la Terre, on n'est pas sous terre.
        let mer = terre::globe(de.terre) && globe.as_ref().is_some_and(|s| s.sol(de.o[0], de.o[2]).1);
        let sol = if terre::globe(de.terre) { sol_de(&globe, seed, de.o[0], de.o[2]) } else { gen::column_pays(seed, de.o[0], de.o[2]).0 };
        let dessous = de.o[1] + de.h < sol && !mer;
        let (fond, ici) = (sol - de.o[1], *de);
        let connu = self.portails.jumeau(de).filter(|j| j.terre == vers);
        self.enter(vers);
        if self.dim != vers {
            return None;
        }
        if let Some(j) = connu {
            if self.debout(&j, de.terre) {
                return Some(j);
            }
        }
        let mut intact = Intact { globe: globe.clone(), terre: vers, graine: self.world.graine(), chunks: HashMap::new(), cubes: HashMap::new() };
        // Vers la Terre et depuis elle, on arrive ailleurs, et les hauteurs n'ont plus rien de commun : sous terre, c'est
        // la profondeur que l'on garde.
        let mut de = ici;
        (de.o[0], de.o[2]) = pt::en_face(ici.terre, vers, ici.o[0], ici.o[2]);
        if terre::globe(vers) || terre::globe(ici.terre) {
            de.o[1] = sol_de(&globe, intact.graine, de.o[0], de.o[2]) - fond;
        }
        // A sa place d'avant s'il y tient encore, sinon au plus pres de la case de depart.
        let place = match connu.filter(|j| self.place_libre(j, false, true, &mut intact)) {
            Some(j) => j,
            None => self.chercher(&de, vers, dessous, &mut intact)?,
        };
        self.dresser(&place, ici.terre, &mut intact);
        self.portails.lier(ici, place);
        Some(place)
    }

    /// La place libre la plus proche de `de` dans le monde actif.
    fn chercher(&mut self, de: &Bout, vers: Terre, dessous: bool, intact: &mut Intact) -> Option<Bout> {
        let (graine, globe) = (intact.graine, intact.globe.clone());
        let mut autour: Vec<(i32, i32)> = (-RAYON..=RAYON).flat_map(|x| (-RAYON..=RAYON).map(move |z| (x, z))).filter(|(x, z)| x * x + z * z <= RAYON * RAYON).collect();
        autour.sort_by_key(|(x, z)| (x * x + z * z, *x, *z));
        let dans = |s: &Server, b: &Bout| {
            let (a, c) = (b.case(-3, 0, -3), b.case(b.w + 2, 0, 3));
            let bord = s.border_in(vers);
            bord.holds(a) && bord.holds(c)
        };
        let (bas, haut) = terre::bornes(vers).map_or((i32::MIN, i32::MAX), |(b, h)| (b + 6, h - de.h - 2));
        // D'abord sur du plat, tout pres ; sinon la ou l'on peut.
        let plat = |b: &Bout, sol: i32| (-2..=2).all(|k| [-1, b.w / 2, b.w].iter().all(|i| (sol_de(&globe, graine, b.case(*i, 0, k)[0], b.case(*i, 0, k)[2]) - sol).abs() <= 1));
        for (passe, &(dx, dz)) in [true, false].into_iter().flat_map(|p| autour.iter().map(move |a| (p, a))) {
            if passe && (dessous || dx * dx + dz * dz > 100) {
                continue;
            }
            let mut b = Bout { terre: vers, o: [de.o[0] + dx, 0, de.o[2] + dz], ..*de };
            let m = b.case(b.w / 2, 0, 0);
            // Sous terre, a la meme hauteur ; sinon sur le sol, ou sur l'eau.
            let sol = sol_de(&globe, graine, m[0], m[2]);
            b.o[1] = if dessous { de.o[1].min(sol - de.h - 4).max(bas) } else { sol + 1 }.min(haut);
            if passe && !plat(&b, sol) {
                continue;
            }
            if dans(self, &b) && self.place_libre(&b, dessous, false, intact) {
                return Some(b);
            }
        }
        // Tout est bati, ou creuse d'eau et de lave : au-dessus de tout, la ou c'est le moins haut.
        let mut mieux: Option<Bout> = None;
        for &(dx, dz) in autour.iter().filter(|(x, z)| x % 4 == 0 && z % 4 == 0) {
            let mut b = Bout { terre: vers, o: [de.o[0] + dx, 0, de.o[2] + dz], ..*de };
            let cases: Vec<[i32; 3]> = (-1..=b.w).flat_map(|i| (-1..=1).map(move |k| b.case(i, 0, k))).collect();
            let top = if terre::globe(vers) {
                // Le toit de la colonne compte aussi ce qu'on y a bati.
                cases.iter().map(|c| self.world.toit(c[0] >> 4, c[2] >> 4)[((c[2] & 15) * 16 + (c[0] & 15)) as usize]).max()
            } else {
                for k in b.chunks(2) {
                    self.world.ensure(k);
                }
                cases.iter().filter_map(|c| self.top_solid_any(c[0], c[2])).max()
            };
            let top = top.unwrap_or(graine.sea());
            b.o[1] = top + 2;
            if b.o[1] <= haut && dans(self, &b) && mieux.is_none_or(|m| b.o[1] < m.o[1]) {
                mieux = Some(b);
            }
        }
        mieux
    }

    /// Le portail tient-il en `b` sans rien remplacer que de l'air et du terrain intact ? `sec` : dans une salle creusee,
    /// aucun liquide ne doit toucher ses abords. `refaire` : c'est sa place d'avant, ce qui reste de lui ne gene pas.
    fn place_libre(&mut self, b: &Bout, sec: bool, refaire: bool, intact: &mut Intact) -> bool {
        if terre::bornes(b.terre).is_some_and(|(bas, haut)| b.o[1] < bas + 2 || b.o[1] + b.h + 1 >= haut) {
            return false;
        }
        self.abords(b, 3);
        // Pas dans un village ni un donjon : leurs blocs sont intacts, mais ce n'est pas du terrain.
        let (p, q) = (b.case(-2, -2, -2), b.case(b.w + 1, b.h + 1, 2));
        let touche = |x: &shared::haichi::Placed| (0..3).all(|k| x.lo[k] <= q[k] && x.hi[k] >= p[k]);
        if !refaire && shared::terre::sol(intact.graine.terre).is_none() && shared::structures::near_area(intact.graine, p[0], p[2], q[0], q[2]).iter().any(|l| l.pieces.iter().any(touche)) {
            return false;
        }
        if !refaire {
            if let Some(sol) = shared::terre::sol(intact.graine.terre) {
                if (sol.boites)(intact.graine, [p[0].min(q[0]), p[2].min(q[2]), p[0].max(q[0]), p[2].max(q[2])]).iter().any(|(a, z)| a[1] <= q[1] && z[1] >= p[1]) {
                    return false;
                }
            }
        }
        // Ce qui changera : l'ouverture et le cadre ; devant et derriere, le passage et son sol.
        let reste = |x: B| refaire && (x == PASSAGE || pt::mene(x).is_some());
        for c in b.ouverture().chain(b.cadre()) {
            let x = self.bloc(c);
            if x != AIR && !reste(x) && !intact.terrain(c, x) {
                return false;
            }
        }
        for k in [-1, 1] {
            for i in 0..b.w {
                for j in 0..3 {
                    let c = b.case(i, j, k);
                    let x = self.bloc(c);
                    if x != AIR && !intact.terrain(c, x) {
                        return false;
                    }
                }
            }
        }
        if sec {
            for k in -2..=2 {
                for i in -2..=b.w + 1 {
                    for j in -2..=b.h + 1 {
                        if matches!(self.bloc(b.case(i, j, k)), WATER | LAVA) {
                            return false;
                        }
                    }
                }
            }
        }
        true
    }

    /// Dresse le portail : son cadre, son voile, un passage degage des deux cotes et de quoi poser le pied (des planches
    /// sur l'eau, de la pierre lisse ailleurs).
    fn dresser(&mut self, b: &Bout, vers: Terre, intact: &mut Intact) {
        for c in b.cadre() {
            self.world.set(c, PASSAGE, 0);
        }
        self.lever(b, vers);
        let eau = (-1..=1).any(|k| (0..b.w).any(|i| self.bloc(b.case(i, -1, k)) == WATER || self.bloc(b.case(i, -2, k)) == WATER));
        let (large, sol) = if eau { (2, PLANKS) } else { (1, shared::ishi::block(shared::ishi::LISSE)) };
        for k in (-large..=large).filter(|k| *k != 0) {
            for i in -1..=b.w {
                let c = b.case(i, -1, k);
                let x = self.world.get(c).unwrap_or((AIR, 0));
                if !blocks::solid(x.0, x.1) && (x.0 == AIR || intact.terrain(c, x.0)) {
                    self.world.set(c, sol, 0);
                }
            }
        }
        for k in [-1, 1] {
            for i in 0..b.w {
                for j in 0..3 {
                    let c = b.case(i, j, k);
                    let x = self.bloc(c);
                    if x != AIR && intact.terrain(c, x) {
                        self.world.set(c, AIR, 0);
                    }
                }
            }
        }
    }

    /// Le portail dont le voile touche ces pieds, et le pays ou il mene.
    fn dans_un_voile(&self, p: Vec3) -> Option<(Bout, Terre)> {
        let feet = [p.x.floor() as i32, (p.y + 0.2).floor() as i32, p.z.floor() as i32];
        [feet, add(feet, [0, 1, 0])].into_iter().find_map(|q| {
            let vers = pt::mene(self.world.get(q)?.0)?;
            self.cadre_autour(q).map(|b| (b, vers))
        })
    }

    pub(crate) fn portail_sous(&self, pos: [f64; 3]) -> bool {
        self.dans_un_voile(Vec3::from(pos)).is_some()
    }

    /// Prepare l'arrivee pendant que l'on attend dans le voile : les chunks de l'autre cote se lisent ou se generent en
    /// fond.
    pub(crate) fn preparer_passage(&mut self, pos: [f64; 3]) {
        let Some((b, vers)) = self.dans_un_voile(Vec3::from(pos)) else { return };
        let j = self.portails.jumeau(&b).filter(|j| j.terre == vers);
        let ici = self.dim;
        self.enter(vers);
        if self.dim == vers {
            let (x, z) = j.map_or_else(|| pt::en_face(b.terre, vers, b.o[0], b.o[2]), |j| (j.o[0], j.o[2]));
            let (cx, cz) = (x >> 4, z >> 4);
            if terre::globe(vers) {
                self.world.ranger_cubes();
                let cy = j.map_or_else(|| sol_de(&self.globe_de(&[self.dim]), self.world.graine(), x, z), |j| j.o[1]) >> 4;
                for k in (-4..=4).flat_map(|x| (-4..=4).flat_map(move |z| (-1..=1).map(move |y| [cx + x, cy + y, cz + z]))) {
                    self.world.demander_cube(k, shared::fils::Urgence::Proche);
                }
                return self.enter(ici);
            }
            self.world.take_generated();
            for k in (-4..=4).flat_map(|x| (-4..=4).map(move |z| (cx + x, cz + z))) {
                if !self.world.at_hand(k) {
                    self.world.ask(k);
                }
            }
        }
        self.enter(ici);
    }

    /// A chaque tick, apres les mondes : les vehicules et les objets lances qui touchent un voile passent aussitot.
    pub(crate) fn tick_portails(&mut self) {
        self.oublier_les_paires_brisees();
        for dim in self.opened() {
            let frais = self.ouverts.remove(&dim);
            if !pt::relie(dim) {
                continue;
            }
            let realm = if dim == self.dim { Some((&self.world, &self.mobs, &self.drops)) } else { self.parked.get(&dim).map(|r| (&r.world, &r.mobs, &r.drops)) };
            let Some((world, mobs, drops)) = realm else { continue };
            if mobs.is_empty() && drops.is_empty() {
                continue;
            }
            let touche = |p: Vec3| world.get([p.x.floor() as i32, (p.y + 0.2).floor() as i32, p.z.floor() as i32]).is_some_and(|(b, _)| pt::mene(b).is_some());
            let roule: Vec<u32> = mobs.iter().filter(|m| mk::vehicle(m.kind) && !shared::kazari::is(m.kind) && m.hp > 0.0 && !m.dead && touche(m.pos)).map(|m| m.id).collect();
            let jete: Vec<u32> = drops.iter().filter(|d| touche(d.pos)).map(|d| d.id).collect();
            // Ce qui vient d'arriver ne repart qu'apres etre sorti du voile.
            if !self.arrives.is_empty() {
                let dedans: HashSet<u32> = roule.iter().chain(&jete).copied().collect();
                let ici: HashSet<u32> = mobs.iter().map(|m| m.id).chain(drops.iter().map(|d| d.id)).collect();
                self.arrives.retain(|id| dedans.contains(id) || !ici.contains(id));
            }
            // Un monde que l'on vient d'ouvrir : ce qui dormait dans un voile y reste.
            if frais {
                self.arrives.extend(roule.iter().chain(&jete));
            }
            for v in roule {
                if !self.arrives.contains(&v) {
                    self.enter(dim);
                    self.passer(Voyageur::Vehicule(v));
                }
            }
            for d in jete {
                if !self.arrives.contains(&d) {
                    self.enter(dim);
                    self.passer_objet(d);
                }
            }
        }
        if self.tick % 1200 == 0 && !self.arrives.is_empty() {
            let la: HashSet<u32> = self.mobs.iter().map(|m| m.id).chain(self.drops.iter().map(|d| d.id)).chain(self.parked.values().flat_map(|r| r.mobs.iter().map(|m| m.id).chain(r.drops.iter().map(|d| d.id)))).collect();
            self.arrives.retain(|id| la.contains(id));
        }
    }

    /// Un objet jete dans le voile ressort de l'autre cote, avec son elan.
    fn passer_objet(&mut self, id: u32) {
        let Some(k) = self.drops.iter().position(|d| d.id == id) else { return };
        let Some((de, vers)) = self.dans_un_voile(self.drops[k].pos) else { return };
        let ici = self.dim;
        let Some(a) = self.jumeau(&de, vers) else { return self.enter(ici) };
        self.enter(ici);
        let Some(k) = self.drops.iter().position(|d| d.id == id) else { return };
        let mut d = self.drops.remove(k);
        self.broadcast(ServerMsg::DropRemove { id }, None);
        d.pos = a.place(&de, d.pos, 0.125, 0.25);
        self.enter(vers);
        self.broadcast(ServerMsg::DropSpawn { id, pos: d.pos.to_array(), vel: d.vel.to_array(), item: d.stack.id, art: d.stack.art }, None);
        self.drops.push(d);
        self.arrives.insert(id);
        self.traverse = true;
    }

    /// Le joueur `id` est reste assez longtemps dans un voile de portail : il passe, avec tout ce qui l'accompagne.
    pub(crate) fn franchir(&mut self, id: u32) {
        if !self.passer(Voyageur::Joueur(id)) {
            self.info(id, "Pas de place de l'autre côté : le portail ne peut pas s'ouvrir ici");
        }
        if let Some(c) = self.clients.get_mut(&id) {
            // Arrive (ou refuse) dans un voile, on n'est pas repris tant qu'on n'en est pas sorti.
            c.veil_t = -1.0;
        }
    }

    /// Tous ceux qui passent ensemble : les creatures, les joueurs.
    fn equipage(&self, v: Voyageur) -> (Vec<u32>, Vec<u32>) {
        let (mut mobs, mut joueurs): (Vec<u32>, Vec<u32>) = (Vec::new(), Vec::new());
        // Au bas de la pile : la monture du joueur, le vehicule de la monture.
        let mut bas = match v {
            Voyageur::Vehicule(m) => Some(m),
            Voyageur::Joueur(p) => {
                joueurs.push(p);
                self.clients.get(&p).and_then(|c| c.riding)
            }
        };
        while let Some(m) = bas.and_then(|b| self.mobs.iter().find(|m| m.id == b)) {
            if mobs.contains(&m.id) {
                break;
            }
            mobs.push(m.id);
            bas = m.seat;
        }
        // Puis, de proche en proche, ce qu'ils portent, tiennent en laisse, et les compagnons debout de chacun.
        let maitre = |p: &u32| self.clients.get(p).map(|c| (compagnons_de(&c.account), Vec3::from(c.pos)));
        loop {
            let avant = mobs.len() + joueurs.len();
            for k in 0..mobs.len() {
                let Some(m) = self.mobs.iter().find(|m| m.id == mobs[k]) else { continue };
                for s in &m.ride.seats {
                    match *s {
                        Seat::Player(p) if !joueurs.contains(&p) => joueurs.push(p),
                        // Un monstre assis reste la, sauf tenu en laisse.
                        Seat::Mob(x) if !mobs.contains(&x) && self.mobs.iter().any(|o| o.id == x && !mk::hostile(o.kind)) => mobs.push(x),
                        _ => {}
                    }
                }
            }
            let maitres: Vec<(String, Vec3)> = joueurs.iter().filter_map(maitre).collect();
            for m in &self.mobs {
                if mobs.contains(&m.id) || m.hp <= 0.0 || m.dead {
                    continue;
                }
                let tenu = match m.leash.to {
                    Some(Tether::Player(p)) => joueurs.contains(&p),
                    Some(Tether::Mob(x)) => mobs.contains(&x),
                    _ => false,
                };
                let suit = m.seat.is_none() && m.leash.to.is_none() && !m.pet.sitting && maitres.iter().any(|(nom, p)| m.pet.owner.as_ref() == Some(nom) && m.pos.distance(*p) <= SUITE && mk::tamable(m.kind));
                if tenu || suit {
                    mobs.push(m.id);
                }
            }
            if mobs.len() + joueurs.len() == avant {
                return (mobs, joueurs);
            }
        }
    }

    /// Fait passer tout un equipage. Faux s'il n'y a pas de place de l'autre cote (rien ne bouge alors).
    fn passer(&mut self, v: Voyageur) -> bool {
        let ou = match v {
            Voyageur::Joueur(p) => self.clients.get(&p).map(|c| Vec3::from(c.pos)),
            Voyageur::Vehicule(m) => self.mobs.iter().find(|x| x.id == m).map(|m| m.pos),
        };
        let Some((de, vers)) = ou.and_then(|p| self.dans_un_voile(p)) else { return true };
        let ici = self.dim;
        let Some(a) = self.jumeau(&de, vers) else {
            self.enter(ici);
            return false;
        };
        self.enter(ici);
        let (ids, joueurs) = self.equipage(v);
        let pris: HashSet<u32> = ids.iter().copied().collect();
        // Ce qui reste lache prise : les monstres assis descendent, une laisse nouee a une palissade tombe.
        for i in 0..self.mobs.len() {
            let m = &mut self.mobs[i];
            if pris.contains(&m.id) {
                m.ride.seats.retain(|s| match s {
                    Seat::Player(p) => joueurs.contains(p),
                    Seat::Mob(x) => pris.contains(x),
                });
                let libre = match m.leash.to {
                    Some(Tether::Player(p)) => !joueurs.contains(&p),
                    Some(Tether::Mob(x)) => !pris.contains(&x),
                    Some(Tether::Knot(_)) => true,
                    None => false,
                };
                if libre {
                    self.untie(i, true);
                }
            } else {
                if m.seat.is_some_and(|s| pris.contains(&s)) {
                    m.seat = None;
                }
                m.ride.seats.retain(|s| !matches!(s, Seat::Player(p) if joueurs.contains(p)));
            }
        }
        // Les creatures quittent ce monde, dans l'ordre, avec leur charge.
        let tous = std::mem::take(&mut self.mobs);
        let (partants, restants): (Vec<mobs::Mob>, Vec<mobs::Mob>) = tous.into_iter().partition(|m| pris.contains(&m.id));
        self.mobs = restants;
        let charges: Vec<(u32, Vec<Slot>)> = ids.iter().filter_map(|m| self.world.cargo.remove(m).map(|c| (*m, c))).collect();
        for m in &partants {
            self.broadcast(ServerMsg::MobRemove { id: m.id }, None);
        }
        for p in &joueurs {
            self.enter(ici);
            self.close_window(*p);
        }
        self.enter(vers);
        self.world.cargo.extend(charges);
        for mut m in partants {
            let (l, haut) = m.dims();
            // Celles qui se tenaient hors du voile (une laisse, un compagnon) arrivent en son milieu.
            let dedans = m.seat.is_some() || joueurs.iter().any(|p| self.clients.get(p).is_some_and(|c| c.riding == Some(m.id))) || matches!(v, Voyageur::Vehicule(x) if x == m.id);
            let p = if dedans { m.pos } else { Vec3::new(de.o[0] as f64, de.o[1] as f64, de.o[2] as f64) + if de.axe == 0 { Vec3::new(de.w as f64 / 2.0, 0.0, 0.5) } else { Vec3::new(0.5, 0.0, de.w as f64 / 2.0) } };
            let p = a.place(&de, p, l, haut);
            m.arriver_ailleurs(p, &pris);
            self.arrives.insert(m.id);
            self.mobs.push(m);
        }
        for m in self.mobs.iter().filter(|m| pris.contains(&m.id)) {
            for msg in self.mob_msgs_de(m) {
                self.broadcast(msg, None);
            }
        }
        for p in &joueurs {
            let Some(pos) = self.clients.get(p).map(|c| a.place(&de, Vec3::from(c.pos), 0.3, 1.8)) else { continue };
            self.move_to_dim(*p, vers, pos.to_array());
            if let Some(c) = self.clients.get_mut(p) {
                c.veil_t = -1.0;
                c.on_ground = false;
                if c.riding.is_some() {
                    let id = c.riding;
                    c.send(ServerMsg::Ride { id });
                }
            }
        }
        for m in &ids {
            self.announce_seats(*m);
        }
        let devant = a.o;
        self.sound(devant, shared::proto::sound::BLOC, shared::proto::sound::BLOC_TORII_VOYAGE);
        self.traverse = true;
        true
    }

    /// Les paires, ecrites avec la partie.
    pub(crate) fn save_portails(&self) {
        if let Some(d) = &self.save_dir {
            let texte = self.portails.texte();
            if !texte.is_empty() || disque::existe(&d.join(FICHIER)) {
                disque::ecrire_en_gardant_plus_tard(d.join(FICHIER), texte.into_bytes());
            }
        }
    }
}

fn compagnons_de(compte: &shared::account::Id) -> String {
    mobs::compagnons::owner_key(compte)
}

/// Qui franchit le voile.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Voyageur {
    Joueur(u32),
    Vehicule(u32),
}

#[cfg(test)]
#[path = "portail_essais.rs"]
mod essais;
