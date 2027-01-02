//! Ce qui flotte : la houle le souleve et le penche, et l'eau du monde ne se voit pas dans le creux d'une barque.
use super::*;
use shared::mobs::Espece;

/// Ce que la houle souleve en un point (m), par ce vent (m/s) : celle que l'on voit (`shader.wgsl`, `houle`). D'un coin de case a
/// l'autre, elle est droite.
pub fn houle(x: f32, z: f32, t: f32, vent: f32) -> f32 {
    let h = (0.25 + vent * 0.09).min(1.0);
    let en = |x: f32, z: f32| ((t * 3.26 - x * 0.9 - z * 0.6).sin() * 0.035 + (t * 3.57 - z * 1.3).sin() * 0.025 - 0.03) * h;
    let (x0, z0) = (x.floor(), z.floor());
    let entre = |a: f32, b: f32, k: f32| a + (b - a) * k;
    entre(entre(en(x0, z0), en(x0 + 1.0, z0), x - x0), entre(en(x0, z0 + 1.0), en(x0 + 1.0, z0 + 1.0), x - x0), z - z0)
}

/// La demi-longueur et la demi-largeur d'une barque, la ou l'eau la porte (m).
pub const TAILLE: [f32; 2] = [1.0, 0.45];

/// Le creux d'une barque : a quelle hauteur il s'ouvre, et sa demi-largeur, de la poupe a la proue (ou, combien). Un radeau n'en a pas.
fn creux(k: Espece, essence: shared::woods::Essence) -> Option<(f32, &'static [[f32; 2]])> {
    match k {
        mk::BOAT | mk::CHEST_BOAT if essence != shared::woods::TAKE => Some((0.56, &[[-0.86, 0.57], [0.76, 0.57], [1.16, 0.06]])),
        mk::CANOE | mk::CANOE_LAQUE => Some((0.52, &[[-1.34, 0.03], [-0.87, 0.42], [0.87, 0.42], [1.34, 0.03]])),
        _ => None,
    }
}

/// Pose sur ce creux ce qui cache l'eau.
pub fn couvrir(out: &mut Vec<Vtx>, k: Espece, essence: shared::woods::Essence, ou: Vec3, yaw: f32) {
    let Some((y, l)) = creux(k, essence) else { return };
    let base = yaw_basis(yaw);
    let coin = |z: f32, x: f32| ou + base[0] * x + base[1] * y + base[2] * z;
    for w in l.windows(2) {
        let ([a, la], [b, lb]) = (w[0], w[1]);
        cacher(out, [coin(a, -la), coin(a, la), coin(b, lb), coin(b, -lb)]);
    }
}

/// Quatre coins que l'eau ne traverse pas.
pub fn cacher(out: &mut Vec<Vtx>, p: [Vec3; 4]) {
    let (u, v) = atlas::tile_uv(t::WHITE);
    // Un centieme d'encre : assez pour que sa profondeur s'ecrive, trop peu pour se voir.
    out.extend([0, 1, 2, 0, 2, 3].map(|i| Vtx { pos: p[i].to_array(), uv: [u + 0.5 / 32.0, v + 0.5 / 32.0], color: [60, 44, 30, 4], light: [0, 0, 255, 0], tint: gfx::NO_TINT }));
}

impl App {
    /// Ce que la houle fait de ce qui flotte la : de combien elle le souleve, et comme elle le penche. Rien : il n'est pas a la surface.
    pub(super) fn bercer(&self, p: Vec3, yaw: f32, [long, large]: [f32; 2], vent: f32) -> Option<(f32, Quat)> {
        let (x, y, z) = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
        let eau = |y: i32| {
            let (b, m) = self.world.block(x, y, z);
            (b == shared::blocks::WATER).then(|| shared::liquide::hauteur(b, m) as f32)
        };
        let h = eau(y)?;
        if eau(y + 1).is_some() {
            return None;
        }
        // Une flaque n'ondule pas ; un demi-metre d'eau, pleinement.
        let k = if eau(y - 1).is_some() { 1.0 } else { (h / 0.5).min(1.0) };
        let [gauche, _, avant] = yaw_basis(yaw);
        let en = |v: Vec3| houle(p.x + v.x, p.z + v.z, self.clock, vent) * k;
        let (proue, poupe, d, g) = (en(avant * long), en(avant * -long), en(gauche * large), en(gauche * -large));
        let haut = Vec3::Y - avant * ((proue - poupe) / (2.0 * long)) - gauche * ((d - g) / (2.0 * large));
        Some(((proue + poupe + d + g) * 0.25, Quat::from_rotation_arc(Vec3::Y, haut.normalize())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La houle qui porte les barques est celle que l'on voit : si l'une change, l'autre aussi.
    #[test]
    fn la_meme_houle_que_le_dessin() {
        let s = include_str!("shader.wgsl");
        let i = s.find("fn houle(").unwrap();
        let corps = &s[i..i + s[i..].find("\n}").unwrap()];
        for mot in ["0.25 + u.eau.w * 0.09, 1.0", "sin(t * 3.26 - p.x * 0.9 - p.y * 0.6) * 0.035", "sin(t * 3.57 - p.y * 1.3) * 0.025 - 0.03) * h"] {
            assert!(corps.contains(mot), "{mot} : {corps}");
        }
        // Elle est continue d'une case a l'autre, et ne depasse pas dix centimetres.
        for k in 0..4000 {
            let (x, z, t) = (k as f32 * 0.013 - 20.0, k as f32 * 0.007, k as f32 * 0.31);
            assert!((houle(x, z, t, 20.0) - houle(x + 1e-3, z, t, 20.0)).abs() < 1e-3 && houle(x, z, t, 20.0).abs() < 0.1);
        }
    }

    /// Ce qui cache l'eau tient dans la coque, et la couvre presque toute.
    #[test]
    fn le_creux_tient_dans_la_coque() {
        let mut b = crate::betes_pays::Betes::default();
        b.charger([mk::CANOE, mk::CANOE_LAQUE].into_iter());
        let modeles = models::build(&mut atlas::build());
        for k in [mk::BOAT, mk::CANOE, mk::CANOE_LAQUE] {
            let m = if mk::d_amerique(k) { b.modele(k).unwrap() } else { &modeles[models::model_index(k, shared::woods::HINOKI as i16)] };
            let mut coque: Vec<Vtx> = Vec::new();
            push_parts(&mut coque, &m.parts, Vec3::ZERO, 0.0, 1.0, 0.0, [255; 4], [0; 4]);
            let (a, z) = coque.iter().map(|q| Vec3::from(q.pos)).fold((Vec3::MAX, Vec3::MIN), |(a, z), p| (a.min(p), z.max(p)));
            let mut v = Vec::new();
            couvrir(&mut v, k, shared::woods::HINOKI, Vec3::ZERO, 0.0);
            assert!(v.len() >= 12 && v.iter().all(|q| q.pos[0].abs() < z.x && q.pos[2] > a.z && q.pos[2] < z.z && q.pos[1] < z.y), "{k} : {a} {z}");
            let long = v.iter().map(|q| q.pos[2]).fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(x), b.max(x)));
            assert!(long.1 - long.0 > (z.z - a.z) * 0.75, "{k} : {long:?}, {a} {z}");
        }
        let mut v = Vec::new();
        couvrir(&mut v, mk::BOAT, shared::woods::TAKE, Vec3::ZERO, 0.0);
        assert!(v.is_empty(), "un radeau");
    }
}
