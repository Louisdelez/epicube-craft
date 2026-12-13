//! G110 : le panorama de l'ecran titre, comme Panorama et CubeMap de Minecraft : six vues d'un monde d'Epicube
//! (prises par la capture panoramique, F3 + F2) collees sur un cube autour de la camera, qui tourne de 0,1 degre par
//! tick (fois la vitesse du panorama des options), vu a 85 degres de champ, 10 degres vers le bas. Il est derriere
//! tous les menus hors partie ; hors de l'ecran titre, le flou des menus le brouille.
use crate::gfx::{self, Gfx, Uniforms, Vtx};
use glam::{Mat4, Vec3};

/// Les six vues : quatre de cote, le ciel, le sol (`panorama_0.png` a `panorama_5.png`, 1024 sur 1024).
const FACES: [&[u8]; 6] = [
    include_bytes!("../panorama/panorama_0.png"),
    include_bytes!("../panorama/panorama_1.png"),
    include_bytes!("../panorama/panorama_2.png"),
    include_bytes!("../panorama/panorama_3.png"),
    include_bytes!("../panorama/panorama_4.png"),
    include_bytes!("../panorama/panorama_5.png"),
];

/// Pour chaque vue : ou elle regarde, sa droite et son haut, tels que la capture de F3 + F2 les prend (la vue 0
/// regarde vers +Z, les suivantes tournent d'un quart de tour, puis le ciel et le sol).
pub const BASIS: [[[f32; 3]; 3]; 6] = [
    [[0.0, 0.0, 1.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
    [[-1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]],
    [[0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
    [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]],
    [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, -1.0]],
    [[0.0, -1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
];

/// CubeMap de Minecraft : 85 degres de champ, de 0,05 a 10 blocs, 10 degres vers le bas.
pub const FOV: f32 = 85.0;
pub const PITCH: f32 = 10.0;

/// Range les six vues dans l'atlas. Une image absente ou d'une autre taille laisse sa vue vide.
pub fn load(gfx: &mut Gfx) {
    for (face, data) in FACES.iter().enumerate() {
        match crate::assets::decode_png(data) {
            Ok((rgba, w, h)) if w == gfx::PANO_SIDE as usize && h == w => gfx.write_panorama(face, &rgba),
            _ => eprintln!("panorama : vue {face} illisible"),
        }
    }
}

/// Panorama.extractRenderState : `spin` avance de 0,1 degre par tick reel, fois la vitesse du panorama.
pub fn turn(spin: f32, dt: f32, speed: f32) -> f32 {
    let s = spin + dt * 20.0 * speed * 0.1;
    if s >= 180.0 { s - 360.0 } else { s }
}

/// L'endroit ou un point (`u`, `v` de 0 a 1, `v` vers le bas) de la vue `face` se trouve sur le cube.
pub fn corner(face: usize, u: f32, v: f32) -> Vec3 {
    let [d, s, up] = BASIS[face].map(Vec3::from);
    d + s * (2.0 * u - 1.0) + up * (1.0 - 2.0 * v)
}

/// Le cube : deux triangles par vue, sans eclairage ni brouillard.
pub fn cube() -> Vec<Vtx> {
    // Un demi-pixel de marge : les vues voisines dans l'atlas ne deteignent pas au bord.
    let m = 0.5 / gfx::PANO_SIDE as f32;
    let mut out = Vec::with_capacity(36);
    for face in 0..6 {
        let (u0, v0) = gfx::pano_uv(face);
        let at = |u: f32, v: f32| Vtx {
            pos: corner(face, u, v).to_array(),
            uv: [u0 + m + u * (0.5 - 2.0 * m), v0 + m + v * (0.5 - 2.0 * m)],
            color: [255; 4],
            light: [0, 0, 255, 0],
            tint: [128, 128, 128, 255],
        };
        let q = [at(0.0, 0.0), at(1.0, 0.0), at(1.0, 1.0), at(0.0, 1.0)];
        out.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
    }
    out
}

/// Ou regarde la camera du panorama apres `spin` degres.
pub fn forward(spin: f32) -> Vec3 {
    let (y, p) = (spin.to_radians(), PITCH.to_radians());
    Vec3::new(p.cos() * y.sin(), -p.sin(), p.cos() * y.cos())
}

/// Les reglages du dessin : la camera au centre du cube, `t` les secondes ecoulees.
pub fn uniforms(spin: f32, w: f32, h: f32, t: f32) -> Uniforms {
    let view = Mat4::look_to_rh(Vec3::ZERO, forward(spin), Vec3::Y);
    // Profondeur inversee, comme la scene (voir `gfx`).
    let proj = Mat4::perspective_rh(FOV.to_radians(), w / h.max(1.0), 10.0, 0.05);
    Uniforms {
        view_proj: (proj * view).to_cols_array_2d(),
        cam: [0.0, 0.0, 0.0, t],
        fog: [0.0, 0.0, 0.0, 100.0],
        params: [1.0, 200.0, 0.5, 0.0],
        sun: [1.0; 4],
        opts: [0.0, 1.0, (gfx::MIPS - 1) as f32, 1.0],
        look: [0.75, 0.0, 0.0, 0.0],
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les vues se raccordent : le bord droit d'une vue de cote est le bord gauche de la suivante (elle tourne dans
    /// le sens de la capture), le haut des vues de cote touche le ciel, leur bas le sol.
    #[test]
    fn panorama_cube_like_minecraft() {
        for k in 0..4 {
            let next = (k + 1) % 4;
            for v in [0.0, 0.5, 1.0] {
                assert!(corner(k, 1.0, v).abs_diff_eq(corner(next, 0.0, v), 1e-6), "vue {k}");
            }
        }
        // Le haut de la vue 0 (vers +Z) borde le ciel du cote +Z ; le bas, le sol du cote +Z.
        assert!(corner(0, 0.5, 0.0).abs_diff_eq(corner(4, 0.5, 1.0), 1e-6));
        assert!(corner(0, 0.5, 1.0).abs_diff_eq(corner(5, 0.5, 0.0), 1e-6));
        // Toutes les vues sont sur le cube de cote 2.
        for f in 0..6 {
            assert_eq!(corner(f, 0.5, 0.5).abs().max_element(), 1.0);
        }
        assert_eq!(cube().len(), 36);
        // Vingt ticks par seconde a 0,1 degre : deux degres par seconde ; la vitesse des options le multiplie.
        assert!((turn(0.0, 1.0, 1.0) - 2.0).abs() < 1e-5);
        assert!((turn(0.0, 1.0, 0.5) - 1.0).abs() < 1e-5);
        assert!((turn(179.5, 1.0, 1.0) + 178.5).abs() < 1e-4);
        assert_eq!(turn(30.0, 1.0, 0.0), 30.0);
        // 10 degres vers le bas.
        assert!((forward(0.0).y + PITCH.to_radians().sin()).abs() < 1e-6);
        // Les six vues : deux couches de l'atlas apres ses pages, quatre par couche.
        assert_eq!(gfx::pano_uv(0), (0.0, gfx::PANO_LAYER as f32));
        assert_eq!(gfx::pano_uv(3), (0.5, gfx::PANO_LAYER as f32 + 0.5));
        assert_eq!(gfx::pano_uv(5), (0.5, gfx::PANO_LAYER as f32 + 1.0));
    }
}
