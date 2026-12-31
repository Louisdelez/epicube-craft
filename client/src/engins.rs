//! Les engins : leurs pieces dessinees dans leur grille, puis portees ou le serveur dit qu'ils sont. Entre deux nouvelles, ils
//! continuent sur leur lancee.
use super::*;
use glam::DVec3;
use shared::proto::{EnginVu, PoseVue};
use shared::science::geometrie as geo;

type P3 = [i32; 3];

/// Un carre de matiere, dans la grille de l'engin : de quel groupe et de quelle piece, sa normale, son ombre deja comptee.
struct Carreau {
    membre: u16,
    piece: u16,
    verre: bool,
    n: Vec3,
    ombre: f32,
    p: [Vtx; 4],
}

pub(crate) struct Engin {
    pub vu: EnginVu,
    /// Quand est venue la derniere pose.
    recu: f32,
    /// Ou on le montre : son centre de gravite dans le monde, son orientation, l'angle de chaque groupe.
    pub ou: DVec3,
    pub q: Quat,
    angles: Vec<f32>,
    /// La ou il etait a l'image d'avant.
    avant: (DVec3, Quat),
    carreaux: Vec<Carreau>,
    sale: bool,
    /// Ce qui y est plein, case par case, du chassis : on s'y tient debout.
    pleins: HashMap<P3, Vec<bool>>,
    /// De chaque groupe : sa place dans la grille du chassis.
    membres: Vec<(Mat3, Vec3)>,
    pub rayon: f32,
    /// Ses toiles, et ce dont on les a tendues.
    toiles: Vec<toile::Toile>,
    cousues: u64,
    /// Le creux de sa coque, colonne par colonne de six centimetres : du fond au bord, dans sa grille.
    creux: HashMap<(i32, i32), (i32, i32)>,
    /// Son dessus, par bandes le long de X : de quelle case a quelle case, sa hauteur, son rang.
    dessus: Vec<[i32; 4]>,
}

/// Le creux d'une coque : couche par couche, ce que ses bords separent du dehors, dans les cases que le serveur dit au sec.
fn creuser(pleins: &HashMap<P3, Vec<bool>>, seches: &[P3]) -> HashMap<(i32, i32), (i32, i32)> {
    let mut l = HashMap::new();
    let Some(bas) = seches.iter().copied().reduce(|a, b| [0, 1, 2].map(|k| a[k].min(b[k]))) else { return l };
    let haut = seches.iter().copied().reduce(|a, b| [0, 1, 2].map(|k| a[k].max(b[k]))).unwrap();
    // Une case de marge tout autour : le dehors y fait le tour.
    let (x0, z0) = (bas[0] * 16 - 1, bas[2] * 16 - 1);
    let (dx, dz) = (((haut[0] - bas[0] + 1) * 16 + 2) as usize, ((haut[2] - bas[2] + 1) * 16 + 2) as usize);
    for y in bas[1] * 16..(haut[1] + 1) * 16 {
        // 0 : pas vu ; 1 : plein ; 2 : dehors.
        let mut c: Vec<u8> = (0..dx * dz).map(|i| {
            let p = IVec3::new(x0 + (i % dx) as i32, y, z0 + (i / dx) as i32);
            let (b, q) = (p.div_euclid(IVec3::splat(16)), p.rem_euclid(IVec3::splat(16)));
            pleins.get(&b.to_array()).is_some_and(|l| l[(q.x + 16 * (q.y + 16 * q.z)) as usize]) as u8
        }).collect();
        let mut pile = vec![0];
        while let Some(i) = pile.pop() {
            if c[i] != 0 {
                continue;
            }
            c[i] = 2;
            let (x, z) = (i % dx, i / dx);
            pile.extend([(x > 0).then(|| i - 1), (x + 1 < dx).then_some(i + 1), (z > 0).then(|| i.wrapping_sub(dx)), (z + 1 < dz).then_some(i + dx)].into_iter().flatten());
        }
        for (i, _) in c.iter().enumerate().filter(|c| *c.1 == 0) {
            let e = l.entry((x0 + (i % dx) as i32, z0 + (i / dx) as i32)).or_insert((y, y));
            e.1 = y;
        }
    }
    l
}

/// Ce que l'on vise d'un engin.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Vise {
    pub t: f32,
    pub id: u32,
    pub piece: P3,
    pub face: P3,
    pub ou: Vec3,
}

fn quat(q: [f32; 4]) -> Quat {
    Quat::from_xyzw(q[1], q[2], q[3], q[0]).normalize()
}
fn lance(q: Quat, w: Vec3, dt: f32) -> Quat {
    (Quat::from_scaled_axis(w * dt) * q).normalize()
}
fn coin(p: P3) -> Vec3 {
    IVec3::from(p).as_vec3()
}
const AXES: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];

impl Engin {
    pub fn neuf(vu: EnginVu, clock: f32, vieux: Option<Engin>) -> Engin {
        let pose = &vu.pose;
        let (ou, q) = (DVec3::from(pose.ou), quat(pose.q));
        let centre = Vec3::from(vu.centre);
        let rayon = vu.pieces.iter().map(|p| p.0).chain(vu.blocs.iter().map(|b| b.0)).map(|p| (coin(p) + Vec3::splat(0.5) - centre).length() + 0.87).fold(1.0, f32::max) * vu.cote;
        let mut pleins = HashMap::new();
        for (p, art, g) in &vu.pieces {
            if *g != 0 {
                continue;
            }
            let Some(v) = pieces::vue(*art) else { continue };
            let Some(a) = v.analyse() else { continue };
            let t = geo::tour(shared::science::tour_de(*art));
            let mut l = vec![false; 4096];
            for i in 0..4096usize {
                // (Une toile s'ecarte devant qui la pousse.)
                if a.cases[i] == 0 || v.plan.corps_de(i).is_some_and(|c| c.toile()) {
                    continue;
                }
                let c = geo::tourne(&t, shared::science::plan::milieu(i)).map(|x| (((x + 0.5) * 16.0).floor() as usize).min(15));
                l[c[0] + 16 * (c[1] + 16 * c[2])] = true;
            }
            pleins.insert(*p, l);
        }
        for (p, _, _, g) in vu.blocs.iter().filter(|b| blocks::solid(b.1, b.2)) {
            if *g == 0 {
                pleins.insert(*p, vec![true; 4096]);
            }
        }
        let creux = creuser(&pleins, &vu.seches);
        let mut dessus: Vec<[i32; 4]> = Vec::new();
        let mut l: Vec<[i32; 3]> = creux.iter().map(|((x, z), (_, y))| [*z, *y, *x]).collect();
        l.sort_unstable();
        for [z, y, x] in l {
            match dessus.last_mut().filter(|d| d[1] == x && d[2] == y && d[3] == z) {
                Some(d) => d[1] += 1,
                None => dessus.push([x, x + 1, y, z]),
            }
        }
        let mut e = Engin { recu: clock, ou, q, angles: pose.angles.iter().map(|a| a[0]).collect(), avant: (ou, q), carreaux: Vec::new(), sale: true, toiles: Vec::new(), cousues: 0, creux, dessus, pleins, membres: Vec::new(), rayon, vu };
        // Le meme engin, change : il ne saute pas.
        if let Some(v) = vieux.filter(|v| v.vu.centre == e.vu.centre) {
            (e.ou, e.q, e.avant) = (v.ou, v.q, v.avant);
            if v.angles.len() == e.angles.len() {
                e.angles = v.angles;
            }
            (e.toiles, e.cousues) = (v.toiles, v.cousues);
        }
        e.placer();
        e
    }
    pub fn pose(&mut self, pose: PoseVue, clock: f32) {
        self.vu.pose = pose;
        self.recu = clock;
    }
    /// Une de ses pieces a change d'etat : elle se redessine.
    pub fn changer(&mut self) {
        self.sale = true;
    }

    /// Ou il en est a cette image : sur sa lancee, ramene doucement vers ce qu'en dit le serveur.
    pub fn avancer(&mut self, dt: f32, clock: f32) {
        self.avant = (self.ou, self.q);
        let pose = &self.vu.pose;
        let (v, w) = (Vec3::from(pose.v), Vec3::from(pose.w));
        let t = (clock - self.recu).clamp(0.0, 0.25);
        let (but, tourne) = (DVec3::from(pose.ou) + (v * t).as_dvec3(), lance(quat(pose.q), w, t));
        let k = 1.0 - (-14.0 * dt).exp();
        let roule = if clock - self.recu < 0.25 { dt } else { 0.0 };
        self.ou += (v * roule).as_dvec3();
        self.q = lance(self.q, w, roule);
        if self.ou.distance(but) > 4.0 + 0.3 * v.length() as f64 {
            (self.ou, self.q) = (but, tourne);
        } else {
            self.ou = self.ou.lerp(but, k as f64);
            self.q = self.q.slerp(tourne, k);
        }
        self.angles.resize(pose.angles.len(), 0.0);
        for (a, p) in self.angles.iter_mut().zip(&pose.angles) {
            let but = p[0] + p[1] * t;
            *a += p[1] * roule;
            *a += wrap(but - *a) * k;
        }
        self.placer();
    }
    fn placer(&mut self) {
        self.membres.clear();
        self.membres.push((Mat3::IDENTITY, Vec3::ZERO));
        for (k, (_, axe, c)) in self.vu.groupes.iter().enumerate() {
            let q = Mat3::from_axis_angle(AXES[*axe as usize % 3], self.angles.get(k).copied().unwrap_or(0.0));
            let c = Vec3::from(*c);
            self.membres.push((q, c - q * c));
        }
        // Un rotor porte par un autre tourne avec lui.
        let seuls = self.membres.clone();
        for k in 0..self.vu.groupes.len() {
            let (mut m, mut n) = (seuls[k + 1], self.vu.groupes[k].0 as usize);
            for _ in 0..8 {
                if n == 0 || n >= seuls.len() {
                    break;
                }
                let p = seuls[n];
                m = (p.0 * m.0, p.0 * m.1 + p.1);
                n = self.vu.groupes[n - 1].0 as usize;
            }
            self.membres[k + 1] = m;
        }
    }
    /// Un point de sa grille, dans le monde, a l'image d'avant ou a celle-ci.
    pub fn monde(&self, p: Vec3) -> DVec3 {
        self.ou + (self.q * (p - Vec3::from(self.vu.centre)) * self.vu.cote).as_dvec3()
    }
    fn grille_en(&self, (ou, q): (DVec3, Quat), p: DVec3) -> Vec3 {
        q.inverse() * (p - ou).as_vec3() / self.vu.cote + Vec3::from(self.vu.centre)
    }
    pub fn grille(&self, p: DVec3) -> Vec3 {
        self.grille_en((self.ou, self.q), p)
    }
    pub fn vitesse(&self) -> Vec3 {
        Vec3::from(self.vu.pose.v)
    }
    /// Son cap (le lacet de son axe X), pour que le regard tourne avec lui.
    pub fn cap(&self, vers: P3) -> f32 {
        let d = self.q * coin(vers);
        d.x.atan2(d.z)
    }

    /// Redessine ses pieces dans sa grille.
    fn batir(&mut self, etats: &HashMap<P3, (shared::proto::PieceVue, f32)>, clock: f32) {
        self.sale = false;
        self.carreaux.clear();
        let mut l: Vec<Vtx> = Vec::new();
        let ranger = |carreaux: &mut Vec<Carreau>, l: &mut Vec<Vtx>, membre: u16, piece: u16, verre: bool| {
            for q in l.chunks_exact(6) {
                let p = [q[0], q[1], q[2], q[5]];
                let n = (Vec3::from(p[1].pos) - Vec3::from(p[0].pos)).cross(Vec3::from(p[2].pos) - Vec3::from(p[0].pos)).normalize_or_zero();
                carreaux.push(Carreau { membre, piece, verre, n, ombre: pieces::ombre(n).max(0.05), p });
            }
            l.clear();
        };
        for (i, (p, art, g)) in self.vu.pieces.iter().enumerate() {
            let suite = (0..6).filter(|f| { let n = crate::mesh::FACES[*f].0; self.vu.pieces.iter().any(|x| x.2 == *g && x.0 == std::array::from_fn(|k| p[k] + n[k])) }).fold(0, |a, f| a | 1 << f);
            let Some(v) = pieces::vue_suivie(*art, suite) else { continue };
            let etat = etats.get(&shared::science::case_d_engin(self.vu.id, *p));
            let chaud = etat.map_or(&[][..], |e| &e.0.chaud);
            let glisses = pieces::glisses(etat.map(|e| &e.0), etat.map_or(0.0, |e| clock - e.1));
            self.sale |= etat.is_some_and(|e| e.0.glisses.iter().any(|g| g.3 != 0.0));
            let tour = shared::science::tour_de(*art);
            let (m, o) = pieces::place_de(coin(*p), tour, None, 0.0);
            pieces::pousser_sans_toile(&mut l, &v, m, o, (chaud, &glisses), [0; 4]);
            if let Some(e) = etat.filter(|e| !e.0.tas.is_empty()) {
                pieces::pousser_tas(&mut l, &v, coin(*p), tour, &e.0, [0; 4]);
            }
            ranger(&mut self.carreaux, &mut l, *g, i as u16, false);
            if v.a_du_verre() {
                // Des deux cotes : chaque face se choisit au moment de la montrer.
                for d in AXES.iter().flat_map(|a| [*a, -*a]) {
                    pieces::pousser_verre(&mut l, &v, m, o, coin(*p) + Vec3::splat(0.5) + d * 1e4, (chaud, &glisses), [0; 4]);
                    let debut = self.carreaux.len();
                    ranger(&mut self.carreaux, &mut l, *g, i as u16, true);
                    let suite = self.carreaux.split_off(debut);
                    self.carreaux.extend(suite.into_iter().filter(|x| x.n.dot(d) >= x.n.abs().max_element() - 1e-4));
                }
            }
            if let Some(e) = etat.filter(|e| !e.0.eaux.is_empty()) {
                pieces::pousser_eau(&mut l, &v, coin(*p), tour, &e.0, [0; 4]);
                ranger(&mut self.carreaux, &mut l, *g, i as u16, true);
            }
        }
        let n = self.vu.pieces.len();
        for (i, (p, b, meta, g)) in self.vu.blocs.iter().enumerate() {
            // Un bloc entier ne dit aucune boite ; ce qui pousse en croix (un levier, une torche) est fait de deux plans.
            let mut boites = blocks::boxes(*b, *meta, false, |_, _| AIR);
            if boites.is_empty() && blocks::shape(*b) == blocks::Shape::Cross {
                let (tu, tv) = atlas::tile_uv(blocks::tile(*b, *meta, 0));
                for (a, c) in [((0.15, 0.15), (0.85, 0.85)), ((0.15, 0.85), (0.85, 0.15))] {
                    for (a, c) in [(a, c), (c, a)] {
                        let p = [(a, 0.0), (c, 0.0), (c, 1.0), (a, 1.0)].map(|((x, z), y): ((f32, f32), f32)| coin(*p) + Vec3::new(x, y, z));
                        let gris = (255.0 * pieces::ombre((p[1] - p[0]).cross(p[2] - p[0]).normalize())) as u8;
                        l.extend([0, 1, 2, 0, 2, 3].map(|k: usize| {
                            let [u, v] = mesh::UVS[k];
                            Vtx { pos: p[k].to_array(), uv: [tu + (0.01 + 0.98 * u) / 32.0, tv + (0.01 + 0.98 * v) / 32.0], color: [gris, gris, gris, 255], light: [0; 4], tint: gfx::NO_TINT }
                        }));
                    }
                }
            } else if boites.is_empty() {
                boites.push([0.0, 0.0, 0.0, 1.0, 1.0, 1.0]);
            }
            for x in boites {
                let (a, c) = (Vec3::new(x[0], x[1], x[2]), Vec3::new(x[3], x[4], x[5]));
                let faces: [[f32; 4]; 6] = std::array::from_fn(|f| {
                    let (u, v) = atlas::tile_uv(blocks::tile(*b, *meta, f));
                    // La part de la tuile que montre cette face de la boite.
                    let (h, k) = match f / 2 {
                        0 => ((a.z, c.z), (1.0 - c.y, 1.0 - a.y)),
                        1 => ((a.x, c.x), (a.z, c.z)),
                        _ => ((a.x, c.x), (1.0 - c.y, 1.0 - a.y)),
                    };
                    let c = |t: f32| t.clamp(0.01, 0.99) / 32.0;
                    [u + c(h.0), v + c(k.0), u + c(h.1), v + c(k.1)]
                });
                push_box(&mut l, coin(*p), AXES, (a + c) / 2.0, (c - a) / 2.0, [255; 4], Tex::Faces(&faces), [0; 4]);
            }
            ranger(&mut self.carreaux, &mut l, *g, (n + i) as u16, false);
        }
        // Ses courroies, d'une poulie a l'autre.
        let rayon_de = |p: &P3| self.vu.pieces.iter().position(|x| x.0 == *p).and_then(|i| Some((i, rayon(self.vu.pieces[i].1, *self.vu.groupes.get((self.vu.pieces[i].2 as usize).checked_sub(1)?).map(|g| &g.1)? as usize)?)));
        for (a, b, croisee) in &self.vu.courroies {
            let (Some((i, ra)), Some((_, rb))) = (rayon_de(a), rayon_de(b)) else { continue };
            let axe = self.vu.groupes[self.vu.pieces[i].2 as usize - 1].1 as usize;
            courroie(&mut l, coin(*a) + Vec3::splat(0.5), coin(*b) + Vec3::splat(0.5), axe, (ra, rb), *croisee, [0; 4]);
            ranger(&mut self.carreaux, &mut l, 0, i as u16, false);
        }
    }

    /// Tend ses toiles, si l'on y a touche : la forme de chacune vient des pieces dont on l'a cousue.
    fn coudre(&mut self, etats: &HashMap<P3, (shared::proto::PieceVue, f32)>) {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        let mut l = Vec::new();
        for (i, (p, art, g)) in self.vu.pieces.iter().enumerate() {
            let Some(v) = pieces::vue(*art) else { continue };
            // Un morceau brule n'est plus la.
            let chaud = etats.get(&shared::science::case_d_engin(self.vu.id, *p)).map_or(&[][..], |e| &e.0.chaud);
            let parti: Vec<u16> = (0..chaud.len()).filter(|k| chaud[*k] == 0).map(|k| k as u16 + 1).collect();
            (p, art, g, &parti).hash(&mut h);
            l.push((i as u16, *p, *art, *g, v, parti));
        }
        if std::mem::replace(&mut self.cousues, h.finish()) == h.finish() {
            return;
        }
        self.toiles.clear();
        let mut groupes: Vec<u16> = l.iter().filter(|x| x.4.plan.corps.iter().any(|c| c.toile())).map(|x| x.3).collect();
        groupes.sort();
        groupes.dedup();
        for g in groupes {
            let (mut toile, mut raide) = (HashMap::new(), std::collections::HashSet::new());
            for (i, p, art, _, v, parti) in l.iter().filter(|x| x.3 == g) {
                let t = geo::tour(shared::science::tour_de(*art));
                for k in 0..4096usize {
                    let Some(c) = v.plan.corps_de(k) else { continue };
                    if v.analyse().is_some_and(|a| parti.contains(&a.cases[k])) {
                        continue;
                    }
                    let q = geo::tourne(&t, shared::science::plan::milieu(k)).map(|x| (((x + 0.5) * 16.0) as i32).clamp(0, 15));
                    let q = [0, 1, 2].map(|k| p[k] * 16 + q[k]);
                    if c.toile() {
                        toile.insert(q, (*i, c.matiere));
                    } else {
                        raide.insert(q);
                    }
                }
            }
            self.toiles.extend(toile::tendre(g, &toile, &raide, if g == 0 { &self.vu.poches } else { &[] }));
        }
        let centre = Vec3::from(self.vu.centre);
        self.rayon = self.toiles.iter().map(|t| t.loin(centre) * self.vu.cote).fold(self.rayon, f32::max);
    }

    /// Le montre. `base` : ou est son centre de gravite dans le repere de l'image.
    pub fn dessiner(&mut self, out: &mut Vec<Vtx>, verres: &mut Vec<Vtx>, etats: &HashMap<P3, (shared::proto::PieceVue, f32)>, clock: f32, base: Vec3, oeil: Vec3, lumiere: impl Fn(Vec3) -> [u8; 4]) {
        if self.sale {
            self.batir(etats, clock);
            self.coudre(etats);
        }
        let c = Vec3::from(self.vu.centre);
        let r = Mat3::from_quat(self.q);
        // (Un ouvrage fin se montre a sa vraie taille : toute sa grille est reduite.)
        let cote = self.vu.cote;
        let places: Vec<(Mat3, Vec3)> = self.membres.iter().map(|(m, t)| (r * *m * cote, base + r * (*t - c) * cote)).collect();
        let claire = |p: P3, g: u16| {
            let (m, t) = places[(g as usize).min(places.len() - 1)];
            let q = t + m * (coin(p) + Vec3::splat(0.5));
            let (a, b) = (lumiere(q), lumiere(q + Vec3::Y * (0.6 * cote).max(0.1)));
            [0, 1, 2, 3].map(|k| a[k].max(b[k]))
        };
        let lum: Vec<[u8; 4]> = self.vu.pieces.iter().map(|p| claire(p.0, p.2)).chain(self.vu.blocs.iter().map(|b| claire(b.0, b.3))).collect();
        // Les toiles : le vent qu'elles sentent est celui du dehors moins celui de la marche.
        let vent = Vec3::from(self.vu.pose.vent) - self.vitesse();
        for x in &mut self.toiles {
            let (m, t) = places[(x.membre as usize).min(places.len() - 1)];
            let [plein, leger] = x.poche.and_then(|k| self.vu.pose.poches.get(k).copied()).unwrap_or([1.0, 0.0]);
            if (base - oeil).length() < 160.0 {
                x.vivre(clock, &toile::Air { vent: m.transpose() * vent / cote, haut: m.transpose() * Vec3::Y / cote, plein, leger }, (base - oeil).length() > 50.0);
            }
            x.dessiner(out, m, t, oeil, &lumiere);
        }
        for x in &self.carreaux {
            let (m, t) = places[(x.membre as usize).min(places.len() - 1)];
            let n = m * x.n / cote;
            let p = x.p.map(|v| t + m * Vec3::from(v.pos));
            if n.dot(oeil - p[0]) <= 0.0 {
                continue;
            }
            let k = pieces::ombre(n) / x.ombre;
            let l = lum[x.piece as usize];
            let out = if x.verre { &mut *verres } else { &mut *out };
            for i in [0, 1, 2, 0, 2, 3] {
                let v = x.p[i];
                // Ce qui rougeoie s'eclaire tout seul, et n'a pas d'ombre.
                let k = if v.light[2] > 0 { 1.0 } else { k };
                let c = [0, 1, 2].map(|j| (v.color[j] as f32 * k).min(255.0) as u8);
                out.push(Vtx { pos: p[i].to_array(), color: [c[0], c[1], c[2], v.color[3]], light: [0, 1, 2, 3].map(|j| v.light[j].max(l[j])), ..v });
            }
        }
    }

    /// La premiere piece que rencontre ce rayon, a moins de `max`.
    pub fn viser(&self, oeil: DVec3, dir: Vec3, max: f32) -> Option<Vise> {
        if (self.ou - oeil).length() as f32 > max + self.rayon {
            return None;
        }
        // Dans sa grille, tout se compte en pieces.
        let cote = self.vu.cote;
        let (oeil_, max) = (oeil, max / cote);
        let (o, d) = (self.grille(oeil_), self.q.inverse() * dir);
        let rayons: Vec<(Vec3, Vec3)> = self.membres.iter().map(|(m, t)| (m.transpose() * (o - *t), m.transpose() * d)).collect();
        let mut pres: Option<(f32, u16, Vec3, u16)> = None;
        for x in &self.carreaux {
            let (o, d) = rayons[(x.membre as usize).min(rayons.len() - 1)];
            let vers = d.dot(x.n);
            if vers >= -1e-6 {
                continue;
            }
            let p = x.p.map(|v| Vec3::from(v.pos));
            let t = (p[0] - o).dot(x.n) / vers;
            if t < 0.0 || t > pres.map_or(max, |e| e.0) {
                continue;
            }
            let q = o + d * t;
            // Dedans si l'on est du meme cote de chacun de ses bords.
            if (0..4).all(|k| (p[(k + 1) % 4] - p[k]).cross(q - p[k]).dot(x.n) >= -1e-5) {
                pres = Some((t, x.piece, x.n, x.membre));
            }
        }
        for x in &self.toiles {
            let (o, d) = rayons[(x.membre as usize).min(rayons.len() - 1)];
            if let Some((t, i, n)) = x.viser(o, d, pres.map_or(max, |e| e.0)) {
                pres = Some((t, i, n, x.membre));
            }
        }
        let (t, i, n, g) = pres?;
        let n = self.membres[(g as usize).min(self.membres.len() - 1)].0 * n;
        let a = (0..3).max_by(|a, b| n[*a].abs().total_cmp(&n[*b].abs()))?;
        let mut face = [0; 3];
        face[a] = n[a].signum() as i32;
        let i = i as usize;
        let piece = self.vu.pieces.get(i).map(|p| p.0).or_else(|| self.vu.blocs.get(i - self.vu.pieces.len()).map(|b| b.0))?;
        Some(Vise { t: t * cote, id: self.vu.id, piece, face, ou: o + d * t })
    }

    /// Ce point est-il dans le creux de sa coque, a l'abri de l'eau ?
    pub fn au_sec(&self, p: DVec3) -> bool {
        if self.creux.is_empty() || (self.ou - p).length() as f32 > self.rayon {
            return false;
        }
        let q = (self.grille(p) * 16.0).floor().as_ivec3();
        self.creux.get(&(q.x, q.z)).is_some_and(|(a, b)| q.y >= *a - 1 && q.y <= *b)
    }
    /// Le dessus de ce creux, que l'eau du monde ne doit pas montrer.
    fn couvrir(&self, out: &mut Vec<Vtx>, base: Vec3) {
        let (u, v) = atlas::tile_uv(t::WHITE);
        let c = Vec3::from(self.vu.centre);
        for [a, b, y, z] in &self.dessus {
            let coin = |x: i32, z: i32| base + self.q * (Vec3::new(x as f32, (y + 1) as f32, z as f32) / 16.0 - c) * self.vu.cote;
            let p = [coin(*a, *z), coin(*b, *z), coin(*b, z + 1), coin(*a, z + 1)];
            // Un centieme d'encre : assez pour que sa profondeur s'ecrive, trop peu pour se voir.
            out.extend([0, 1, 2, 0, 2, 3].map(|i| Vtx { pos: p[i].to_array(), uv: [u + 0.5 / 32.0, v + 0.5 / 32.0], color: [60, 44, 30, 4], light: [0, 0, 255, 0], tint: gfx::NO_TINT }));
        }
    }

    fn plein(&self, p: Vec3) -> bool {
        let c = p.floor();
        self.pleins.get(&c.as_ivec3().to_array()).is_some_and(|l| {
            let q = ((p - c) * 16.0).as_uvec3().min(glam::UVec3::splat(15));
            l[(q.x + 16 * (q.y + 16 * q.z)) as usize]
        })
    }

    /// Le corps d'un marcheur contre lui : emporte s'il se tient dessus, pose sur son pont, repousse par ses flancs. Rend sa place, et
    /// s'il y est debout. `porte` : il l'etait a l'image d'avant.
    pub fn porter(&self, pieds: DVec3, demi: f32, haut: f32, porte: bool) -> Option<(DVec3, bool)> {
        if (self.ou - pieds).length() as f32 > self.rayon + 2.5 {
            return None;
        }
        let mut p = pieds;
        if porte {
            p = self.monde(self.grille_en(self.avant, pieds));
        }
        let plein = |v: DVec3| self.plein(self.grille(v));
        // Le plus haut appui sous ses semelles, jusqu'a une marche au-dessus.
        const MARCHE: i32 = 10;
        let semelle: Vec<DVec3> = [(0.0, 0.0), (0.8, 0.8), (-0.8, 0.8), (0.8, -0.8), (-0.8, -0.8)].iter().map(|(x, z)| DVec3::new((x * demi) as f64, 0.0, (z * demi) as f64)).collect();
        let pas = 1.0 / 16.0;
        let bas = if porte { -4 } else { -1 };
        let appui = (bas..=MARCHE).rev().find(|k| semelle.iter().any(|s| plein(p + *s + DVec3::Y * (*k as f64 * pas))) && !semelle.iter().any(|s| plein(p + *s + DVec3::Y * ((*k + 1) as f64 * pas))));
        let mut debout = false;
        if let Some(k) = appui {
            // On monte au bord exact de la matiere.
            let (mut a, mut b) = (k as f64 * pas, (k + 1) as f64 * pas);
            for _ in 0..5 {
                let m = (a + b) / 2.0;
                if semelle.iter().any(|s| plein(p + *s + DVec3::Y * m)) { a = m } else { b = m }
            }
            let libre = !(1..8).any(|n| plein(p + DVec3::Y * (b + haut as f64 * n as f64 / 8.0)));
            if libre {
                p.y += b;
                debout = true;
            }
        }
        // Ses flancs : on recule de ce qui entre dans le corps.
        let mut pousse = DVec3::ZERO;
        for n in 0..8 {
            let y = p.y + 0.65 + (haut as f64 - 0.7) * n as f64 / 7.0;
            for k in 0..12 {
                let (s, c) = (k as f64 / 12.0 * std::f64::consts::TAU).sin_cos();
                let mut r = 0.0;
                while r <= demi as f64 {
                    if plein(DVec3::new(p.x + c * r, y, p.z + s * r)) {
                        let creux = demi as f64 - r;
                        if creux > pousse.length() {
                            pousse = DVec3::new(-c, 0.0, -s) * creux;
                        }
                        break;
                    }
                    r += 0.05;
                }
            }
        }
        p += pousse;
        (debout || porte || pousse != DVec3::ZERO).then_some((p, debout))
    }
}

/// Le rayon d'une poulie autour de cet axe du monde.
fn rayon(art: u64, axe: usize) -> Option<f32> {
    let v = pieces::vue(art)?;
    let t = geo::inverse(&geo::tour(shared::science::tour_de(art)));
    let k = geo::tourne(&t, geo::axe(axe)).iter().position(|x| x.abs() > 0.5)?;
    Some(v.analyse()?.rayon[k] as f32)
}

/// Une courroie autour de deux poulies de meme axe : deux brins tendus, et ce qui les embrasse.
fn courroie(out: &mut Vec<Vtx>, a: Vec3, b: Vec3, axe: usize, (ra, rb): (f32, f32), croisee: bool, l: [u8; 4]) {
    let n = AXES[axe];
    let (d, u) = ((b - a).length(), (b - a).normalize_or_zero());
    let w = n.cross(u);
    let (ra, rb) = (ra + 0.012, rb + 0.012);
    let c = ((if croisee { ra + rb } else { ra - rb }) / d).clamp(-1.0, 1.0).acos();
    let en = |o: Vec3, r: f32, t: f32| o + (u * t.cos() + w * t.sin()) * r;
    // Le tour de la premiere, par derriere ; puis celui de l'autre, par devant.
    let (tau, k) = (std::f32::consts::TAU, 14);
    let mut points: Vec<Vec3> = (0..=k).map(|i| en(a, ra, c + (tau - 2.0 * c) * i as f32 / k as f32)).collect();
    if croisee {
        let d = std::f32::consts::PI - c;
        points.extend((0..=k).map(|i| en(b, rb, d - (tau - 2.0 * c) * i as f32 / k as f32)));
    } else {
        points.extend((0..=k).map(|i| en(b, rb, -c + 2.0 * c * i as f32 / k as f32)));
    }
    for i in 0..points.len() {
        let (p, q) = (points[i], points[(i + 1) % points.len()]);
        let long = (q - p).length();
        if long < 1e-3 {
            continue;
        }
        let x = (q - p) / long;
        push_box(out, (p + q) / 2.0, [x, n, x.cross(n)], Vec3::ZERO, Vec3::new(long / 2.0 + 0.004, 0.1, 0.012), [122, 82, 50, 255], Tex::Flat, l);
    }
}

impl App {
    /// Les engins de l'image : chacun a sa place.
    pub(crate) fn avancer_engins(&mut self, dt: f32) {
        for e in self.engins.values_mut() {
            e.avancer(dt, self.clock);
        }
    }
    /// Assis dans un engin : il emporte le regard, les touches vont a ses commandes ; s'accroupir, c'est se lever.
    pub(crate) fn conduire(&mut self, id: u32, dt: f32, inp: &Input, grabbed: bool) -> bool {
        self.vel = Vec3::ZERO;
        self.on_ground = true;
        self.use_cd -= dt;
        if let Some((p, cap)) = self.siege(id, self.me) {
            self.pos = p;
            if let Some(vieux) = self.ride_yaw {
                self.yaw += wrap(cap - vieux);
            }
            self.ride_yaw = Some(cap);
        }
        let mut keys = 0u8;
        if grabbed {
            use controls::Act;
            use shared::proto::steer::*;
            let k = &self.keys;
            if inp.pressed.contains(&k.key(Act::Down)) && self.use_cd <= 0.0 {
                self.use_cd = 0.5;
                self.net.send(ClientMsg::Interact { id });
            }
            let (mut fwd, mut side) = (inp.axis(k.key(Act::Forward), k.key(Act::Back)), inp.axis(k.key(Act::Right), k.key(Act::Left)));
            if let Some((sx, sy)) = inp.stick {
                (fwd, side) = (sy, sx);
            }
            for (on, bit) in [(fwd > 0.3, FORWARD), (fwd < -0.3, BACK), (side < -0.3, LEFT), (side > 0.3, RIGHT), (inp.down(k.key(Act::Sprint)), SPRINT), (inp.down(k.key(Act::Jump)), UP)] {
                if on {
                    keys |= bit;
                }
            }
        }
        if keys != self.steer_sent {
            self.steer_sent = keys;
            self.net.send(ClientMsg::Steer { keys });
        }
        self.rebase_if_far();
        self.send_acc += dt;
        if self.send_acc >= 1.0 / TPS as f32 {
            self.send_acc = 0.0;
            self.net.send(ClientMsg::Pos { pos: self.abs(self.pos), yaw: self.yaw as f64, pitch: self.pitch as f64, on_ground: true });
        }
        false
    }
    /// A pied contre un engin, ou sur son pont.
    pub(crate) fn marcher_sur_les_engins(&mut self, demi: f32, haut: f32) {
        let vieux = self.sur_engin.take().filter(|_| self.vel.y <= 0.1);
        if self.fly || self.engins.is_empty() {
            return;
        }
        let saute = self.vel.y > 0.1;
        for (id, e) in &self.engins {
            let Some((p, debout)) = e.porter(DVec3::from(self.abs(self.pos)), demi, haut, vieux == Some(*id)) else { continue };
            let p = self.loc(p.to_array());
            if saute {
                (self.pos.x, self.pos.z) = (p.x, p.z);
                continue;
            }
            self.pos = p;
            if debout {
                self.on_ground = true;
                (self.vel.y, self.vel_end.y) = (0.0, 0.0);
                self.sur_engin = Some(*id);
            }
        }
    }
    /// Ce point est-il au sec dans une coque ?
    pub(crate) fn au_sec(&self, p: Vec3) -> bool {
        !self.engins.is_empty() && self.engins.values().any(|e| e.au_sec(DVec3::from(self.abs(p))))
    }
    /// Est-on dans l'eau, a cette hauteur au-dessus de ses pieds ?
    pub(crate) fn mouille(&self, haut: f32) -> bool {
        let p = self.pos + Vec3::Y * haut;
        self.world.water_at(p) && !self.au_sec(p)
    }
    /// Un clic sur l'engin vise.
    pub(crate) fn toucher_un_engin(&mut self, inp: &Input) {
        self.target = None;
        self.dig = None;
        self.eat_t = 0.0;
        let Some(v) = self.engin_vise else { return };
        // On le pousse tant que l'on tient le clic, accroupi.
        let pousse = self.sneaking && inp.rmb && self.use_cd <= 0.0;
        if !(inp.lmb_click || inp.rmb_click || pousse) {
            return;
        }
        self.use_cd = 0.25;
        self.swing = SWING;
        self.net.send(ClientMsg::Engin { id: v.id, piece: v.piece, face: v.face, ou: v.ou.to_array(), coup: inp.lmb_click });
    }
    /// La piece d'engin visee, si rien n'est devant elle.
    pub(crate) fn viser_engin(&self, oeil: Vec3, dir: Vec3, max: f32) -> Option<Vise> {
        let o = DVec3::from(self.abs(oeil));
        let mur = self.target.and_then(|(p, _)| ray_box(oeil, dir, p.as_vec3(), p.as_vec3() + Vec3::ONE)).unwrap_or(max);
        self.engins.values().filter_map(|e| e.viser(o, dir, max.min(mur + 0.02))).min_by(|a, b| a.t.total_cmp(&b.t))
    }
    /// Ou s'assied ce passager : ses pieds sont sous le siege, sa tete au-dessus.
    pub(crate) fn siege(&self, engin: u32, qui: u32) -> Option<(Vec3, f32)> {
        let e = self.engins.get(&engin)?;
        let g = e.vu.gens.iter().find(|g| g.0 == qui)?;
        let p = e.monde(Vec3::from(g.1));
        Some((self.loc(p.to_array()) - Vec3::Y * 0.6, e.cap(g.2)))
    }
    pub(crate) fn dessiner_engins(&mut self, ents: &mut Vec<Vtx>, overlay: &mut Vec<Vtx>, masques: &mut Vec<Vtx>, oeil: Vec3, voit: impl Fn(Vec3, f32) -> bool) {
        let mut l = std::mem::take(&mut self.engins);
        for e in l.values_mut() {
            let base = self.loc(e.ou.to_array());
            if voit(base, e.rayon) {
                e.dessiner(ents, overlay, &self.pieces, self.clock, base, oeil, |p| self.light_at(p));
                e.couvrir(masques, base);
            }
        }
        self.engins = l;
        // Le tour de la piece visee.
        if let Some((v, e)) = self.engin_vise.and_then(|v| Some((v, self.engins.get(&v.id)?))) {
            let g = e.vu.pieces.iter().map(|p| (p.0, p.2)).chain(e.vu.blocs.iter().map(|b| (b.0, b.3))).find(|p| p.0 == v.piece).map_or(0, |p| p.1);
            let (m, t) = e.membres[(g as usize).min(e.membres.len() - 1)];
            let r = Mat3::from_quat(e.q);
            let c = self.loc(e.ou.to_array()) + r * (m * (coin(v.piece) + Vec3::splat(0.5)) + t - Vec3::from(e.vu.centre)) * e.vu.cote;
            let b = AXES.map(|a| r * (m * a) * e.vu.cote);
            for k in 0..3 {
                for (x, y) in [(-0.5, -0.5), (-0.5, 0.5), (0.5, -0.5), (0.5, 0.5)] {
                    let mut o = Vec3::ZERO;
                    (o[(k + 1) % 3], o[(k + 2) % 3]) = (x, y);
                    let mut d = Vec3::splat(0.006);
                    d[k] = 0.506;
                    push_box(ents, c, b, o, d, [18, 18, 20, 255], Tex::Flat, [255; 4]);
                }
            }
        }
        // Les courroies du monde.
        for (a, b, croisee) in &self.courroies {
            let (p, q) = (self.loc_cell(*a), self.loc_cell(*b));
            let (x, y) = (coin(p) + Vec3::splat(0.5), coin(q) + Vec3::splat(0.5));
            if x.distance(oeil) > 96.0 || !voit((x + y) / 2.0, 9.0) {
                continue;
            }
            let art = |q: P3| {
                let c = self.world.chunks.get(&(q[0] >> 4, q[2] >> 4)).filter(|_| (0..H as i32).contains(&q[1]))?;
                let (x, y, z) = ((q[0] & 15) as usize, q[1] as usize, (q[2] & 15) as usize);
                (c.b[idx(x, y, z)] == shared::apport::PIECE).then(|| c.art_at(x, y, z))
            };
            let axe = self.pieces.get(a).and_then(|e| e.0.rotor).map(|r| r.0 as usize).or_else(|| (0..3).find(|k| a[*k] == b[*k]));
            let (Some(k), Some(m), Some(n)) = (axe, art(p), art(q)) else { continue };
            if let (Some(ra), Some(rb)) = (rayon(m, k), rayon(n, k)) {
                courroie(ents, x, y, k, (ra, rb), *croisee, self.light_at(x + Vec3::Y * 0.6));
            }
        }
    }
    /// Son compteur, sous les yeux de qui est assis : sa vitesse, son altitude.
    pub(crate) fn compteur(&self) -> Option<String> {
        let e = self.engins.get(&self.riding.filter(|v| *v >= shared::science::ENGIN)?)?;
        let v = e.vitesse().length() * 3.6;
        let nombre = |x: f32| if x < 10.0 { format!("{x:.1}") } else { format!("{x:.0}") }.replace('.', ",");
        let haut = e.ou.y;
        let haut = if haut.abs() < 10_000.0 { format!("{haut:.0} m") } else { format!("{:.1} km", haut / 1000.0).replace('.', ",") };
        Some(format!("{} km/h   {haut}", nombre(v)))
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Une plaque pleine d'un bloc, en deux pieces cote a cote, posee a plat.
    fn plaque() -> Engin {
        let art = pieces::apprendre(shared::science::exemples::plancher());
        let vu = EnginVu { id: shared::science::ENGIN + 1, pieces: vec![([0, 0, 0], art, 0), ([1, 0, 0], art, 0)], cote: 1.0, centre: [1.0, 0.5, 0.5], pose: PoseVue { ou: [10.0, 5.0, 10.0], q: [1.0, 0.0, 0.0, 0.0], ..Default::default() }, ..Default::default() };
        Engin::neuf(vu, 0.0, None)
    }

    #[test]
    fn on_le_vise_et_l_on_s_y_tient() {
        let mut e = plaque();
        e.batir(&HashMap::new(), 0.0);
        let v = e.viser(DVec3::new(10.5, 9.0, 10.0), Vec3::NEG_Y, 6.0).unwrap();
        assert_eq!((v.piece, v.face), ([1, 0, 0], [0, 1, 0]));
        let dessus = 9.0 - v.t as f64;
        assert!(e.viser(DVec3::new(13.5, 9.0, 10.0), Vec3::NEG_Y, 6.0).is_none());
        // Un peu enfonce : on remonte pile dessus.
        let (p, debout) = e.porter(DVec3::new(10.0, dessus - 0.2, 10.0), 0.3, 1.8, false).unwrap();
        assert!(debout && (p.y - dessus).abs() < 0.01, "{p} {dessus}");
        // Il avance d'un metre et tourne d'un quart : on le suit.
        e.vu.pose = PoseVue { ou: [11.0, 5.0, 10.0], q: [0.15f32.cos(), 0.0, 0.15f32.sin(), 0.0], ..Default::default() };
        let de = e.grille(p);
        for _ in 0..100 {
            e.avancer(0.02, 0.0);
        }
        assert!((e.monde(de) - DVec3::new(11.0, p.y, 10.0)).length() < 0.6);
        assert!((e.ou.x - 11.0).abs() < 1e-3);
    }

    /// Un voilier : on y est au sec, et son creux se couvre en entier, sans deborder.
    #[test]
    fn une_coque_garde_au_sec() {
        let l = shared::science::exemples::voilier(true);
        let pieces: Vec<_> = l.into_iter().map(|(p, plan, t)| (p, pieces::apprendre(plan) | shared::science::parure(0, t), 0)).collect();
        let seches = (0..6).flat_map(|x| (-1..2).map(move |z| [x, 0, z])).collect();
        let vu = EnginVu { id: shared::science::ENGIN + 2, pieces, seches, cote: 1.0, pose: PoseVue { q: [1.0, 0.0, 0.0, 0.0], ..Default::default() }, ..Default::default() };
        let e = Engin::neuf(vu, 0.0, None);
        assert!(e.au_sec(DVec3::new(2.2, 0.5, 0.9)) && e.au_sec(DVec3::new(1.5, 0.3, -0.2)));
        // Devant la proue, sous la quille, au-dessus du bord, a cote : c'est la mer.
        for p in [[5.9, 0.5, 1.6], [2.5, -0.5, 0.9], [2.5, 1.3, 0.9], [2.5, 0.5, 2.2]] {
            assert!(!e.au_sec(DVec3::from(p)), "{p:?}");
        }
        let aire = e.dessus.iter().map(|d| (d[1] - d[0]) as f32 / 256.0).sum::<f32>();
        assert!((8.0..14.0).contains(&aire) && e.dessus.len() < 200, "{aire} m2 en {} bandes", e.dessus.len());
        let mut v = Vec::new();
        e.couvrir(&mut v, Vec3::ZERO);
        assert_eq!(v.len(), 6 * e.dessus.len());
    }

    #[test]
    fn une_courroie_fait_le_tour() {
        for croisee in [false, true] {
            let mut l: Vec<Vtx> = Vec::new();
            courroie(&mut l, Vec3::ZERO, Vec3::X * 3.0, 2, (0.5, 0.2), croisee, [0; 4]);
            assert!(!l.is_empty());
            // Aucun brin n'entre dans une poulie.
            for v in l.chunks(36) {
                let c = v.iter().fold(Vec3::ZERO, |a, v| a + Vec3::from(v.pos)) / v.len() as f32;
                assert!(c.truncate().length() > 0.49 && (c - Vec3::X * 3.0).truncate().length() > 0.19, "{croisee} {c}");
            }
        }
    }

    /// Une batterie et un levier emportes se voient comme les pieces.
    #[test]
    fn ses_blocs_se_voient() {
        let vu = EnginVu { id: shared::science::ENGIN + 3, blocs: vec![([0, 0, 0], blocks::VOLT_BLOCK, 3, 0), ([1, 0, 0], blocks::LEVER, 0, 0)], cote: 1.0, pose: PoseVue { q: [1.0, 0.0, 0.0, 0.0], ..Default::default() }, ..Default::default() };
        let mut e = Engin::neuf(vu, 0.0, None);
        e.batir(&HashMap::new(), 0.0);
        let de = |i: u16| e.carreaux.iter().filter(|x| x.piece == i).collect::<Vec<_>>();
        println!("{} et {} carres ; {:?}", de(0).len(), de(1).len(), blocks::boxes(blocks::LEVER, 0, false, |_, _| AIR));
        assert!(de(0).len() == 6 && de(1).len() >= 2);
        // Tournes vers dehors.
        assert!(de(0).iter().all(|x| x.n.dot(Vec3::from(x.p[0].pos) - Vec3::splat(0.5)) > 0.0));
    }
}
