//! Les ecrans et les claviers des pieces, dans le monde : chaque point allume d'une memoire d'ecran luit sur sa vitre, chaque touche a
//! son capuchon et sa lettre ; et le joueur qui a les mains sur un clavier, dont chaque touche tenue part au serveur.
use crate::atlas::glyph;
use crate::gfx::{Vtx, NO_TINT};
use crate::kanban::width;
use crate::pieces::Vue;
use crate::ui::Ui;
use crate::Input;
use glam::{Mat3, Vec3};
use shared::science::informatique::{masque::nu, montage::Vitre, puce::Puce};
use std::collections::HashMap;
use winit::keyboard::KeyCode;

/// L'ambre d'une couche de zinc et de manganese (585 nm).
const AMBRE: [f32; 3] = [255.0, 176.0, 44.0];
/// Au-dela, un point est plus petit qu'un pixel : on ne montre que la clarte de chaque lettre.
pub const PRES: f32 = 14.0;

/// Ce qu'un ecran montre : ses points allumes, reunis en rectangles, et la clarte de chaque carre de huit points.
#[derive(Default, Debug)]
pub struct Image {
    large: u32,
    haute: u32,
    pleins: Vec<[u16; 4]>,
    loin: Vec<([u16; 2], u8)>,
}

/// Le dernier ecran recu d'une piece. On ne le lit qu'une fois son plan connu.
#[derive(Default)]
pub struct Ecran {
    octets: Vec<u8>,
    pub version: u32,
    lu: Option<Image>,
}

impl Ecran {
    pub fn recevoir(&mut self, octets: Vec<u8>) {
        (self.octets, self.lu) = (octets, None);
        self.version += 1;
    }
    fn image(&mut self, p: &Puce) -> &Image {
        let octets = &self.octets;
        self.lu.get_or_insert_with(|| p.ecran().map_or(Image::default(), |(k, large, haute)| Image::lire(large, haute, p.memoires[k].largeur as u32, &p.deplier_ecran(octets))))
    }
}

impl Image {
    /// Le premier point d'un mot est son bit de tete.
    pub fn lire(large: u32, haute: u32, bits: u32, mots: &[u64]) -> Image {
        let mut i = Image { large, haute, ..Default::default() };
        if mots.is_empty() {
            return i;
        }
        let par = large / bits;
        let point = |x: u32, y: u32| mots.get((y * par + x / bits) as usize).is_some_and(|m| m >> (bits - 1 - x % bits) & 1 != 0);
        // Les traits du rang d'avant qui n'ont pas change se prolongent.
        let mut vifs: Vec<[u16; 4]> = Vec::new();
        for y in 0..=haute {
            let mut ici = Vec::new();
            let mut x = 0;
            while y < haute && x < large {
                if !point(x, y) {
                    x += 1;
                    continue;
                }
                let x0 = x;
                while x < large && point(x, y) {
                    x += 1;
                }
                ici.push(match vifs.iter().position(|v| v[0] as u32 == x0 && v[2] as u32 == x) {
                    Some(k) => vifs.swap_remove(k),
                    None => [x0 as u16, y as u16, x as u16, 0],
                });
            }
            i.pleins.extend(vifs.drain(..).map(|v| [v[0], v[1], v[2], y as u16]));
            vifs = ici;
        }
        for y in 0..haute.div_ceil(8) {
            for x in 0..large.div_ceil(8) {
                let n = (0..64).filter(|k| x * 8 + k % 8 < large && y * 8 + k / 8 < haute && point(x * 8 + k % 8, y * 8 + k / 8)).count();
                if n > 0 {
                    i.loin.push(([x as u16, y as u16], (n * 4 - 1) as u8));
                }
            }
        }
        i
    }
}

/// Le plan d'une vitre dans le monde : son coin en haut a gauche, ses axes entiers, et vers ou elle regarde.
struct Pose {
    coin: Vec3,
    droite: Vec3,
    bas: Vec3,
    devant: Vec3,
}
fn pose(v: &Vitre, m: Mat3, o: Vec3) -> Pose {
    let axe = v.face as usize / 2;
    let f = |x: [i32; 3]| Vec3::from(x.map(|k| k as f32));
    let mut coin = f(v.coin);
    for k in 0..3 {
        coin[k] += if k == axe { (v.face % 2 == 0) as i32 as f32 } else { (v.droite[k] + v.bas[k] < 0) as i32 as f32 };
    }
    Pose { coin: o + m * (coin / 16.0), droite: m * f(v.droite) * (v.large as f32 / 16.0), bas: m * f(v.bas) * (v.hautes as f32 / 16.0), devant: m * Vec3::from(crate::mesh::FACES[v.face as usize].0.map(|k| k as f32)) }
}
impl Pose {
    /// Un rectangle de la vitre, en parts de sa largeur et de sa hauteur.
    fn plein(&self, out: &mut Vec<Vtx>, r: [f32; 4], hors: f32, uv: [[f32; 2]; 4], color: [u8; 4], light: [u8; 4]) {
        let p = |x: f32, y: f32| (self.coin + self.droite * x + self.bas * y + self.devant * hors).to_array();
        let c = [p(r[0], r[1]), p(r[0], r[3]), p(r[2], r[3]), p(r[2], r[1])];
        // Les faces se dessinent des deux cotes : une piece retournee n'y change rien.
        for k in [0, 1, 2, 0, 2, 3] {
            out.push(Vtx { pos: c[k], uv: uv[k], color, light, tint: NO_TINT });
        }
    }
}

/// Dessine les ecrans et les claviers d'une piece posee. `touches` : celles que l'on tient ici. `loin` : le carre de la distance.
pub fn pousser(out: &mut Vec<Vtx>, v: &Vue, m: Mat3, o: Vec3, ecran: Option<&mut Ecran>, touches: u64, loin: f32, lumiere: [u8; 4]) {
    let Some(a) = v.analyse() else { return };
    let blanc = [Ui::white(); 4];
    let mut ecran = ecran;
    let recul = 0.002 + loin.sqrt() * 0.0004;
    for p in &a.puces {
        let Some(vitre) = &p.vitre else { continue };
        let pose = pose(vitre, m, o);
        if let (Some(e), true) = (ecran.as_deref_mut(), p.dessin.puce.ecran().is_some()) {
            let i = e.image(&p.dessin.puce);
            // Une marge noire : la vitre va jusqu'au bord, l'image non.
            let (mx, my) = (0.03, 0.03);
            let (dx, dy) = ((1.0 - 2.0 * mx) / i.large.max(1) as f32, (1.0 - 2.0 * my) / i.haute.max(1) as f32);
            let r = |x0: f32, y0: f32, x1: f32, y1: f32| [mx + x0 * dx, my + y0 * dy, mx + x1 * dx, my + y1 * dy];
            let luit = [lumiere[0], 255, 255, lumiere[3]];
            if loin < PRES * PRES {
                for q in &i.pleins {
                    let [x0, y0, x1, y1] = q.map(|v| v as f32);
                    pose.plein(out, r(x0, y0, x1, y1), recul, blanc, [AMBRE[0] as u8, AMBRE[1] as u8, AMBRE[2] as u8, 255], luit);
                }
            } else {
                for ([x, y], n) in &i.loin {
                    let c = AMBRE.map(|c| (c * (*n as f32 / 255.0).sqrt()) as u8);
                    let (x, y) = (*x as f32 * 8.0, *y as f32 * 8.0);
                    pose.plein(out, r(x, y, x + 8.0, y + 8.0), recul, blanc, [c[0], c[1], c[2], 255], luit);
                }
            }
        }
        if loin > 24.0 * 24.0 {
            continue;
        }
        for t in &p.dessin.puce.touches {
            let par = t.par.max(1) as usize;
            let rangs = t.noms.len().div_ceil(par).max(1);
            let (dx, dy) = (1.0 / par as f32, 1.0 / rangs as f32);
            // Ce qu'un seizieme de bloc fait dans chaque sens.
            let (px, py) = (pose.droite.length(), pose.bas.length());
            for (k, nom) in t.noms.iter().enumerate() {
                let (x, y) = ((k % par) as f32 * dx, (k / par) as f32 * dy);
                let tenue = touches >> k & 1 != 0;
                let fond = if tenue { [214, 150, 48, 255] } else { [66, 70, 82, 255] };
                pose.plein(out, [x + dx * 0.06, y + dy * 0.06, x + dx * 0.94, y + dy * 0.94], recul, blanc, [30, 32, 38, 255], lumiere);
                pose.plein(out, [x + dx * 0.06, y + dy * 0.06, x + dx * 0.9, y + dy * 0.88], recul * 1.6, blanc, fond, lumiere);
                if loin > 8.0 * 8.0 {
                    continue;
                }
                // La lettre, aussi grande que la touche le permet, au milieu.
                let point = (dy * py * 0.6 / 8.0).min(dx * px * 0.74 / width(nom).max(1.0));
                let (lx, ly) = (x + dx * 0.48 - width(nom) * point / px / 2.0, y + dy * 0.47 - 4.0 * point / py);
                let mut pen = 0.0;
                for c in nom.chars() {
                    let g = glyph(c);
                    if g.w > 0.5 {
                        let (x0, y0) = (lx + (pen + g.ox) * point / px, ly + g.oy * point / py);
                        let (x1, y1) = (x0 + g.w * point / px, y0 + g.h * point / py);
                        let uv = [[g.uv[0], g.uv[1]], [g.uv[0], g.uv[3]], [g.uv[2], g.uv[3]], [g.uv[2], g.uv[1]]];
                        pose.plein(out, [x0, y0, x1, y1], recul * 2.2, uv, if tenue { [40, 24, 6, 255] } else { [236, 238, 244, 255] }, lumiere);
                    }
                    pen += g.adv;
                }
            }
        }
    }
}

/// Un joueur, les mains sur un clavier.
pub struct Mains {
    /// La piece, dans le repere du serveur, et ce qui est ecrit sur chaque touche.
    pub pos: [i32; 3],
    noms: Vec<String>,
    tenues: HashMap<KeyCode, u64>,
    pub bits: u64,
}

impl Mains {
    pub fn sur(pos: [i32; 3], v: &Vue) -> Option<Mains> {
        let noms = v.analyse()?.puces.iter().flat_map(|p| &p.dessin.puce.touches).next()?.noms.clone();
        Some(Mains { pos, noms, tenues: HashMap::new(), bits: 0 })
    }
    /// La touche du clavier de l'ordinateur que fait celle-ci.
    fn bit(&self, k: KeyCode, lettre: Option<&str>) -> Option<u64> {
        let ici = |n: &str| self.noms.iter().position(|x| x == n).or_else(|| self.noms.iter().position(|x| nu(x) == nu(n))).map(|k| 1 << k);
        match k {
            KeyCode::Enter | KeyCode::NumpadEnter => ici("Ent"),
            KeyCode::Space => ici("Esp"),
            KeyCode::Backspace => ici("Eff"),
            KeyCode::Tab => ici("Esc"),
            KeyCode::ArrowUp => ici("Haut"),
            KeyCode::ArrowDown => ici("Bas"),
            KeyCode::ArrowLeft => ici("Gch"),
            KeyCode::ArrowRight => ici("Drt"),
            // Les lettres a accent d'un clavier français sont sur ses chiffres.
            _ => lettre.and_then(|l| self.noms.iter().position(|x| x == l).map(|k| 1 << k)).or_else(|| ici(["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"][DIGITS.iter().position(|d| *d == k)?])),
        }
    }
    /// Le clavier du joueur, a chaque image : ce qui part au serveur, dans l'ordre ; rien, si rien n'a change. `None` : il s'en va.
    pub fn clavier(&mut self, inp: &Input) -> Option<Vec<u64>> {
        if inp.pressed.contains(&KeyCode::Escape) {
            return None;
        }
        let mut envois = Vec::new();
        for k in &inp.pressed {
            let lettre = inp.typed.iter().find(|t| t.0 == *k).map(|t| t.1.as_str());
            if let Some(b) = self.bit(*k, lettre) {
                self.tenues.insert(*k, b);
                // Chaque appui part a part : deux touches de la meme image gardent leur ordre.
                self.dire(&mut envois);
            }
        }
        self.tenues.retain(|k, _| inp.keys.contains(k));
        self.dire(&mut envois);
        // Un texte qui ne vient d'aucune touche : le clavier de l'ecran, une methode de saisie.
        if inp.pressed.is_empty() {
            for c in inp.text.chars() {
                let b = match c {
                    '\r' | '\n' => self.bit(KeyCode::Enter, None),
                    ' ' => self.bit(KeyCode::Space, None),
                    c => self.bit(KeyCode::F35, Some(&c.to_uppercase().to_string())),
                };
                if let Some(b) = b.filter(|b| self.bits & b == 0) {
                    envois.extend([self.bits | b, self.bits]);
                }
            }
        }
        Some(envois)
    }
    fn dire(&mut self, envois: &mut Vec<u64>) {
        let b = self.tenues.values().fold(0, |a, b| a | b);
        if b != self.bits {
            self.bits = b;
            envois.push(b);
        }
    }
}
const DIGITS: [KeyCode; 10] = [KeyCode::Digit0, KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9];

#[cfg(test)]
mod tests {
    use super::*;
    use shared::science::exemples;

    fn vue(k: usize) -> Vue {
        Vue::neuve(exemples::ordinateur()[k].clone())
    }

    /// Les rectangles couvrent chaque point allume, une fois et une seule ; un ecran eteint ne montre rien.
    #[test]
    fn chaque_point_s_allume_une_fois() {
        let mut graine = 7u64;
        let mots: Vec<u64> = (0..3072).map(|k| { graine = graine.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); if k % 5 == 0 { 0xFFFF } else { graine >> 40 & graine >> 20 & 0xFFFF } }).collect();
        let i = Image::lire(256, 192, 16, &mots);
        let mut vu = vec![0u8; 256 * 192];
        for q in &i.pleins {
            for y in q[1]..q[3] {
                for x in q[0]..q[2] {
                    vu[y as usize * 256 + x as usize] += 1;
                }
            }
        }
        for (k, n) in vu.iter().enumerate() {
            assert_eq!(*n as u64, mots[k / 16] >> (15 - k % 16) & 1, "{k}");
        }
        assert!(Image::lire(256, 192, 16, &[]).pleins.is_empty());
    }

    /// L'ecran et le clavier se posent sur la vitre de leur carte, devant elle, dans tous les sens ; et ce que le serveur serre se lit.
    #[test]
    fn la_vitre_porte_son_image() {
        let v = vue(5);
        let p = &v.analyse().unwrap().puces[0].dessin.puce;
        let mut mots = vec![0u64; 3072];
        mots[0] = 0x8000;
        let mut e = Ecran::default();
        e.recevoir(p.serrer_ecran(&mots));
        for tour in 0..24 {
            let (m, o) = crate::pieces::place_de(Vec3::ZERO, tour, None, 0.0);
            let mut out = Vec::new();
            pousser(&mut out, &v, m, o, Some(&mut e), 0, 4.0, [255, 0, 0, 0]);
            assert_eq!(out.len(), 6);
            let c = out.iter().fold(Vec3::ZERO, |a, x| a + Vec3::from(x.pos)) / 6.0;
            // En haut a gauche, vu de l'ouest : au nord ; juste devant la face.
            let local = m.transpose() * (c - o);
            assert!(local.x < 0.0 && local.x > -0.01 && local.y > 0.88 && local.z < 0.06, "{tour} : {local}");
        }
        // Les lettres n'ont leur largeur qu'une fois l'atlas fait.
        crate::atlas::build();
        let mut out = Vec::new();
        let v = vue(6);
        pousser(&mut out, &v, Mat3::IDENTITY, Vec3::ZERO, None, 1, 4.0, [255, 0, 0, 0]);
        assert!(out.len() > 64 * 18, "{}", out.len());
        assert!(out.iter().all(|x| x.pos[1] > 0.37 && x.pos[1] < 0.63 && x.pos[2] > -0.001 && x.pos[2] < 1.001));
    }

    /// Taper : chaque appui part, puis la touche se leve ; Echap rend les mains.
    #[test]
    fn les_mains_sur_le_clavier() {
        let mut m = Mains::sur([0; 3], &vue(6)).unwrap();
        let k = |n: &str| 1u64 << m.noms.iter().position(|x| x == n).unwrap();
        let (a, ent, deux) = (k("A"), k("Ent"), k("2"));
        let mut i = Input { pressed: vec![KeyCode::KeyQ], typed: vec![(KeyCode::KeyQ, "A".into())], ..Default::default() };
        i.keys.insert(KeyCode::KeyQ);
        assert_eq!(m.clavier(&i), Some(vec![a]), "la lettre, pas la place de la touche");
        assert_eq!(m.clavier(&Input { keys: i.keys.clone(), ..Default::default() }), Some(vec![]));
        assert_eq!(m.clavier(&Input::default()), Some(vec![0]));
        // Un appui si bref qu'il finit dans la meme image.
        assert_eq!(m.clavier(&Input { pressed: vec![KeyCode::Enter], ..Default::default() }), Some(vec![ent, 0]));
        assert_eq!(m.clavier(&Input { pressed: vec![KeyCode::Digit2], typed: vec![(KeyCode::Digit2, "É".into())], ..Default::default() }), Some(vec![deux, 0]));
        assert_eq!(m.clavier(&Input { text: "a\r".into(), ..Default::default() }), Some(vec![a, 0, ent, 0]));
        assert_eq!(m.clavier(&Input { pressed: vec![KeyCode::Escape], ..Default::default() }), None);
    }
}
