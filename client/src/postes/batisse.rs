//! La machine d'un poste, en trois dimensions : ses vrais blocs, leur peau lisse, coupes par le milieu pour voir dedans. Ses parois
//! prennent la couleur de leur chaleur, de la face qui touche le feu a celle que l'on touche ; ses plaques coulissent.
use crate::gfx::Vtx;
use crate::scene;
use crate::vues::Lot;
use glam::Vec3;
use shared::postes::{Creux, Reglage, P3};
use shared::proto::PieceVue;
use shared::science::ouvrage::Ouvrage;
use shared::science::plan::{Forme, N};

/// Une plaque qui coulisse : son numero, son axe, sa boite la ou elle est dessinee (en cubes), sa peau.
pub struct Plaque {
    pub quoi: u16,
    pub axe: usize,
    pub boite: (Vec3, Vec3),
    peau: Vec<Vtx>,
}
/// Un sommet d'une paroi : quelle part de la chaleur d'un creux lui arrive, et de quel creux.
type Paroi = (Vtx, f32, u8);

#[derive(Default)]
pub struct Batisse {
    cle: Vec<(P3, u64)>,
    /// Le plus bas de ses blocs (depuis celui que l'on a ouvert).
    bas: P3,
    pub o: Option<Ouvrage>,
    pub plaques: Vec<Plaque>,
    formes: u64,
    /// De chaque cube : la part de chaleur qui lui arrive, et de quel creux ; moins un : de l'air.
    champ: Vec<(f32, u8)>,
    /// Ce que ses parois ont de cubes, du plus froid au plus chaud : pour retrouver leur chaleur moyenne.
    parts: [f32; 16],
    coupe: Option<Coupe>,
    murs: Vec<Paroi>,
    verre: Vec<Vtx>,
    lot: Option<(u64, Lot)>,
}
/// Un plan debout : l'axe qu'il coupe, ou (en cubes), et le cote que l'on enleve.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Coupe {
    pub axe: usize,
    pub ou: i32,
    pub plus: bool,
}
impl Coupe {
    pub fn garde(&self, p: Vec3) -> bool {
        (p[self.axe] > self.ou as f32) != self.plus
    }
}

fn hache(l: &[Creux]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    l.iter().for_each(|c| (c.bloc, &c.cases).hash(&mut h));
    h.finish()
}

impl Batisse {
    /// Relit la machine : ses blocs s'ils ont change, ses creux s'ils n'ont plus la meme forme.
    pub fn lire(&mut self, blocs: &[(P3, u64, PieceVue)], creux: &[Creux], reglages: &[Reglage]) {
        let cle: Vec<(P3, u64)> = blocs.iter().map(|b| (b.0, b.1)).collect();
        if cle != self.cle {
            let l: Option<Vec<_>> = blocs.iter().map(|b| Some((b.0, crate::pieces::vue(b.1)?.plan.clone(), shared::science::tour_de(b.1)))).collect();
            // (Un plan que l'on ne connait pas encore arrive a l'image d'apres.)
            let Some(l) = l.filter(|l| !l.is_empty()) else { return };
            let o = Ouvrage::de_montage("poste", &l);
            *self = Batisse { cle, bas: std::array::from_fn(|k| l.iter().map(|b| b.0[k]).min().unwrap_or(0)), ..Default::default() };
            for r in reglages {
                let (m, d) = (self.en_cubes(r.ou), Vec3::from(r.taille) * N as f32 / 2.0);
                let boite = (m - d, m + d);
                let voir = |i: usize| {
                    let p = place(&o, i);
                    o.cases[i] != 0 && o.corps[o.cases[i] as usize - 1].forme == Forme::Coulisse && p.cmpge(boite.0).all() && p.cmple(boite.1).all()
                };
                self.plaques.push(Plaque { quoi: r.quoi, axe: r.axe as usize % 3, boite, peau: scene::fini(&o, &voir).0 });
            }
            self.o = Some(o);
        }
        let formes = hache(creux);
        if formes != self.formes || self.champ.is_empty() {
            self.formes = formes;
            self.chauffer(blocs, creux);
            self.coupe = None;
            self.murs.clear();
        }
    }
    /// Un point dit en metres depuis le bloc ouvert, en cubes de la scene.
    pub fn en_cubes(&self, m: [f32; 3]) -> Vec3 {
        (Vec3::from(m) - Vec3::from(self.bas.map(|x| x as f32))) * N as f32
    }
    pub fn coin(&self, bloc: P3) -> Vec3 {
        self.en_cubes(bloc.map(|x| x as f32))
    }
    pub fn dims(&self) -> [usize; 3] {
        self.o.as_ref().map_or([N; 3], |o| o.dims)
    }
    /// Les cubes d'un creux, dans la scene.
    pub fn cubes_du_creux<'a>(&'a self, blocs: &'a [(P3, u64, PieceVue)], c: &'a Creux) -> impl Iterator<Item = [usize; 3]> + 'a {
        let coin = blocs.get(c.bloc as usize).map_or([0; 3], |b| [0, 1, 2].map(|k| ((b.0[k] - self.bas[k]).max(0) as usize) * N));
        c.cases.iter().flat_map(|(a, n)| *a as usize..*a as usize + *n as usize).map(move |i| [coin[0] + i % N, coin[1] + i / (N * N), coin[2] + i / N % N])
    }

    /// Ce qui arrive de chaleur a chaque cube des parois : un regime etabli entre l'air du creux et celui du dehors.
    fn chauffer(&mut self, blocs: &[(P3, u64, PieceVue)], creux: &[Creux]) {
        let Some(o) = &self.o else { return };
        let d = o.dims;
        let rang = |p: [usize; 3]| p[0] + d[0] * (p[2] + d[2] * p[1]);
        let n = o.cases.len();
        // 0 : du dehors ; 255 : de la matiere ; le reste, un creux plus un.
        let mut quoi = vec![0u8; n];
        for (i, c) in o.cases.iter().enumerate() {
            if *c != 0 && o.corps[*c as usize - 1].forme != Forme::Coulisse {
                quoi[i] = 255;
            }
        }
        for (k, c) in creux.iter().enumerate().take(250) {
            for p in self.cubes_du_creux(blocs, c) {
                if (0..3).all(|a| p[a] < d[a]) && quoi[rang(p)] == 0 {
                    quoi[rang(p)] = k as u8 + 1;
                }
            }
        }
        let voisins = |i: usize| {
            let p = [i % d[0], i / (d[0] * d[2]), i / d[0] % d[2]];
            (0..6).map(move |f| {
                let a = f / 2;
                let mut q = p;
                if f % 2 == 0 { q[a] += 1 } else { q[a] = q[a].wrapping_sub(1) }
                (q[a] < d[a]).then(|| rang(q))
            })
        };
        let murs: Vec<usize> = (0..n).filter(|i| quoi[*i] == 255).collect();
        let mut champ = vec![(-1.0f32, 0u8); n];
        // De quel creux vient sa chaleur : le plus proche.
        let mut file = std::collections::VecDeque::new();
        let mut vu = vec![false; n];
        for i in &murs {
            champ[*i].0 = 0.3;
            if let Some(q) = voisins(*i).flatten().map(|j| quoi[j]).find(|q| (1..255).contains(q)) {
                (champ[*i].1, vu[*i]) = (q - 1, true);
                file.push_back(*i);
            }
        }
        while let Some(i) = file.pop_front() {
            for j in voisins(i).flatten() {
                if quoi[j] == 255 && !std::mem::replace(&mut vu[j], true) {
                    champ[j].1 = champ[i].1;
                    file.push_back(j);
                }
            }
        }
        let tours = if n > 40_000 { 25 } else { 90 };
        for _ in 0..tours {
            for i in &murs {
                let (mut s, mut l) = (0.0, 0.0);
                for j in voisins(*i) {
                    let (v, k) = match j.map(|j| (quoi[j], j)) {
                        Some((255, j)) => (champ[j].0, 1.0),
                        Some((0, _)) | None => (0.0, 0.7),
                        Some(_) => (1.0, 3.0),
                    };
                    (s, l) = (s + v * k, l + k);
                }
                champ[*i].0 = s / l;
            }
        }
        self.parts = [0.0; 16];
        murs.iter().for_each(|i| self.parts[((champ[*i].0 * 16.0) as usize).min(15)] += 1.0 / murs.len() as f32);
        self.champ = champ;
        self.lot = None;
    }
    /// La part de chaleur en ce point d'une paroi, un peu en dedans.
    fn part(&self, p: Vec3, n: Vec3) -> (f32, u8) {
        let d = self.dims();
        let q = p - n * 0.55 - 0.5;
        let b = q.floor();
        let (mut s, mut l, mut de) = (0.0, 0.0, (0.0, 0));
        for k in 0..8 {
            let c = b + Vec3::new((k & 1) as f32, (k >> 1 & 1) as f32, (k >> 2) as f32);
            if c.cmplt(Vec3::ZERO).any() || (0..3).any(|a| c[a] as usize >= d[a]) {
                continue;
            }
            let (v, creux) = self.champ[c.x as usize + d[0] * (c.z as usize + d[2] * c.y as usize)];
            let e = Vec3::ONE - (q - c).abs();
            let e = (e.x * e.y * e.z).max(1e-3);
            if v >= 0.0 {
                (s, l) = (s + v * e, l + e);
                if e > de.0 {
                    de = (e, creux);
                }
            }
        }
        if l > 0.0 { (s / l, de.1) } else { (0.0, 0) }
    }

    /// Ou l'on coupe, vu de la : le cote de l'oeil s'enleve. La coupe ne change d'axe que si l'on en a vraiment fait le tour.
    pub fn couper(&mut self, vers_oeil: Vec3, milieu: Vec3, entier: bool) -> Option<Coupe> {
        let voulue = (!entier).then(|| {
            let (x, z) = (vers_oeil.x.abs(), vers_oeil.z.abs());
            let axe = match self.coupe {
                Some(c) if c.axe == 0 => if z > x * 1.35 { 2 } else { 0 },
                Some(_) => if x > z * 1.35 { 0 } else { 2 },
                None => if x >= z { 0 } else { 2 },
            };
            let d = vers_oeil[axe];
            let plus = match self.coupe {
                Some(c) if c.axe == axe && d.abs() < 0.12 => c.plus,
                _ => d > 0.0,
            };
            Coupe { axe, ou: milieu[axe].round() as i32, plus }
        });
        if voulue != self.coupe || self.murs.is_empty() {
            self.coupe = voulue;
            let Some(o) = &self.o else { return voulue };
            let voir = |i: usize| o.cases[i] != 0 && o.corps[o.cases[i] as usize - 1].forme != Forme::Coulisse && voulue.is_none_or(|c| c.garde(place(o, i)));
            let (plein, verre) = scene::fini(o, &voir);
            let mut murs = Vec::with_capacity(plein.len());
            for t in plein.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(t[k].pos));
                let n = (b - a).cross(c - a).normalize_or(Vec3::Y);
                for v in t {
                    let (f, k) = self.part(Vec3::from(v.pos), n);
                    murs.push((*v, f, k));
                }
            }
            (self.murs, self.verre, self.lot) = (murs, verre, None);
        }
        voulue
    }

    /// Le maillage des parois, a leur chaleur. `t` : celle de chaque creux ; `dehors` ; `corps` : la chaleur moyenne de la matiere ;
    /// `carte` : en couleurs de carte plutot que telles qu'on les voit.
    pub fn murs(&mut self, t: &[f32], dehors: f32, corps: f32, carte: bool) -> Option<Lot> {
        let cle = t.iter().fold(carte as u64 | ((dehors * 0.2) as i64 as u64) << 1 | ((corps * 0.2) as i64 as u64) << 20, |a, t| a.wrapping_mul(0x100_0000_01b3) ^ (*t / 4.0) as i64 as u64);
        if self.lot.as_ref().is_none_or(|l| l.0 != cle) {
            // La chaleur n'a pas encore traverse un four que l'on vient d'allumer : on creuse le profil jusqu'a ce que sa moyenne soit
            // celle de la matiere.
            let chaud = t.iter().copied().fold(dehors, f32::max);
            let but = if chaud > dehors + 5.0 { ((corps - dehors) / (chaud - dehors)).clamp(0.01, 0.99) } else { 0.5 };
            let moyenne = |e: f32| self.parts.iter().enumerate().map(|(k, p)| p * ((k as f32 + 0.5) / 16.0).powf(e)).sum::<f32>();
            let (mut a, mut b) = (0.15f32, 14.0f32);
            for _ in 0..18 {
                let m = (a + b) / 2.0;
                if moyenne(m) > but { a = m } else { b = m }
            }
            let ici = |f: f32, k: u8| dehors + (t.get(k as usize).copied().unwrap_or(dehors) - dehors) * f.max(0.0).powf(a);
            let blanc = crate::ui::Ui::white();
            let plein = self.murs.iter().map(|(v, f, k)| {
                let mut v = *v;
                let c = ici(*f, *k);
                if carte {
                    let s = v.color[..3].iter().copied().max().unwrap_or(255) as f32 / 255.0;
                    let g = super::chaleur(c);
                    v.uv = blanc;
                    v.color = [(g[0] * s * 255.0) as u8, (g[1] * s * 255.0) as u8, (g[2] * s * 255.0) as u8, 255];
                } else {
                    rougir(&mut v, c);
                }
                v
            }).collect();
            self.lot = Some((cle, scene::lot((plein, self.verre.clone()))));
        }
        self.lot.as_ref().map(|l| l.1.clone())
    }
    /// Une plaque, la ou elle est, a sa chaleur.
    pub fn pousser_plaque(&self, out: &mut Vec<Vtx>, p: &Plaque, s: f32, t: f32, carte: bool, vive: bool) {
        let d = [Vec3::X, Vec3::Y, Vec3::Z][p.axe] * s * N as f32;
        for v in &p.peau {
            let mut v = *v;
            v.pos = (Vec3::from(v.pos) + d).to_array();
            if carte {
                let s = v.color[..3].iter().copied().max().unwrap_or(255) as f32 / 255.0;
                v.uv = crate::ui::Ui::white();
                v.color = super::chaleur(t).map(|c| (c * s * 255.0) as u8);
                v.color[3] = 255;
            } else {
                rougir(&mut v, t);
            }
            if vive {
                v.tint = [v.tint[0].saturating_add(40), v.tint[1].saturating_add(52), v.tint[2].saturating_add(78), v.tint[3]];
            }
            out.push(v);
        }
    }
}
/// Ce qui est tres chaud eclaire.
pub fn rougir(v: &mut Vtx, celsius: f32) {
    if let Some((c, k)) = crate::pieces::lueur((celsius + 273.15).clamp(1.0, 6e4) as u16) {
        let k = k.sqrt();
        for z in 0..3 {
            v.color[z] = (v.color[z] as f32 + (c[z] as f32 - v.color[z] as f32) * k) as u8;
            v.tint[z] = (v.tint[z] as f32 + 110.0 * k).min(255.0) as u8;
        }
    }
}
fn place(o: &Ouvrage, i: usize) -> Vec3 {
    let d = o.dims;
    Vec3::new((i % d[0]) as f32 + 0.5, (i / (d[0] * d[2])) as f32 + 0.5, (i / d[0] % d[2]) as f32 + 0.5)
}
/// Le rayon qui part de `o` vers `d` entre-t-il dans cette boite ? Ou.
pub fn touche(o: Vec3, d: Vec3, (a, b): (Vec3, Vec3)) -> Option<f32> {
    let (u, v) = ((a - o) / d, (b - o) / d);
    let (de, a) = (u.min(v).max_element().max(0.0), u.max(v).min_element());
    (de <= a).then_some(de)
}
