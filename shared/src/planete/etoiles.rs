//! Les etoiles de la Terre (lot K3 du plan, `docs/plan-terre/06-interieur-ciel.md`) : les plus brillantes, chacune a sa
//! vraie place, avec son eclat et sa couleur, puis un semis d'etoiles faibles tirees au sort, plus serre le long de la
//! Voie lactee. Les places sont celles de l'epoque J2000, au dixieme de degre : la precession n'y change rien a l'oeil.
use crate::util::hash;
use glam::DVec3;

/// (ascension droite en heures, declinaison en degres, magnitude, couleur) : B bleue, W blanche, Y jaune, O orange, R rouge.
type Ligne = (f64, f64, f64, u8);
const BRILLANTES: &[Ligne] = &[
    // Orion et ses voisines : le ciel d'hiver.
    (6.752, -16.72, -1.46, b'W'), // Sirius
    (6.378, -17.96, 1.98, b'B'),
    (6.977, -28.97, 1.50, b'B'), // Adhara
    (7.140, -26.39, 1.84, b'Y'),
    (7.402, -29.30, 2.45, b'B'),
    (5.919, 7.41, 0.50, b'R'), // Betelgeuse
    (5.242, -8.20, 0.13, b'B'), // Rigel
    (5.419, 6.35, 1.64, b'B'), // Bellatrix
    (5.533, -0.30, 2.23, b'B'), // Mintaka
    (5.604, -1.20, 1.69, b'B'), // Alnilam
    (5.679, -1.94, 1.77, b'B'), // Alnitak
    (5.796, -9.67, 2.09, b'B'), // Saiph
    (5.585, 9.93, 3.33, b'B'),
    (5.588, -5.91, 2.77, b'B'),
    (7.655, 5.22, 0.34, b'W'), // Procyon
    (7.453, 8.29, 2.89, b'B'),
    (7.577, 31.89, 1.58, b'W'), // Castor
    (7.755, 28.03, 1.14, b'O'), // Pollux
    (6.629, 16.40, 1.93, b'W'), // Alhena
    (6.383, 22.51, 2.87, b'R'),
    (6.732, 25.13, 3.06, b'Y'),
    (7.335, 21.98, 3.53, b'W'),
    (4.599, 16.51, 0.85, b'O'), // Aldebaran
    (5.438, 28.61, 1.65, b'B'), // Elnath
    (5.627, 21.14, 3.00, b'B'),
    (4.330, 15.63, 3.65, b'Y'),
    (4.382, 17.54, 3.76, b'Y'),
    (4.477, 19.18, 3.53, b'Y'),
    (4.478, 15.87, 3.40, b'W'),
    // Les Pleiades.
    (3.791, 24.11, 2.87, b'B'),
    (3.819, 24.05, 3.63, b'B'),
    (3.747, 24.11, 3.70, b'B'),
    (3.763, 24.37, 3.87, b'B'),
    (3.772, 23.95, 4.18, b'B'),
    (3.753, 24.47, 4.30, b'B'),
    // Le Cocher et Persee.
    (5.278, 46.00, 0.08, b'Y'), // Capella
    (5.992, 44.95, 1.90, b'W'),
    (5.995, 37.21, 2.62, b'W'),
    (4.950, 33.17, 2.69, b'O'),
    (3.405, 49.86, 1.79, b'Y'), // Mirfak
    (3.136, 40.96, 2.12, b'B'), // Algol
    (3.902, 31.88, 2.85, b'B'),
    (3.964, 40.01, 2.89, b'B'),
    (3.080, 53.51, 2.93, b'Y'),
    (3.715, 47.79, 3.01, b'B'),
    // Autour du pole nord.
    (2.530, 89.26, 1.98, b'Y'), // Polaire
    (14.845, 74.16, 2.08, b'O'), // Kochab
    (15.345, 71.83, 3.05, b'W'),
    (17.537, 86.59, 4.35, b'W'),
    (16.766, 82.04, 4.23, b'Y'),
    (15.734, 77.79, 4.32, b'W'),
    (16.292, 75.76, 4.95, b'W'),
    // La Grande Ourse.
    (11.062, 61.75, 1.79, b'Y'), // Dubhe
    (11.031, 56.38, 2.37, b'W'),
    (11.897, 53.69, 2.44, b'W'),
    (12.257, 57.03, 3.31, b'W'),
    (12.900, 55.96, 1.77, b'W'),
    (13.399, 54.93, 2.27, b'W'), // Mizar
    (13.792, 49.31, 1.86, b'B'), // Alkaid
    (11.161, 44.50, 3.01, b'O'),
    (9.547, 51.68, 3.17, b'W'),
    (8.987, 48.04, 3.14, b'W'),
    (10.372, 41.50, 3.05, b'R'),
    (8.505, 60.72, 3.36, b'Y'),
    // Cassiopee et Cephee.
    (0.153, 59.15, 2.27, b'W'),
    (0.675, 56.54, 2.23, b'O'),
    (0.945, 60.72, 2.47, b'B'),
    (1.430, 60.24, 2.68, b'W'),
    (1.907, 63.67, 3.38, b'B'),
    (21.310, 62.59, 2.51, b'W'),
    (21.478, 70.56, 3.23, b'B'),
    (23.656, 77.63, 3.21, b'O'),
    (22.181, 58.20, 3.35, b'O'),
    // Le Dragon.
    (17.943, 51.49, 2.23, b'O'),
    (17.507, 52.30, 2.79, b'Y'),
    (16.400, 61.51, 2.74, b'Y'),
    (15.415, 58.97, 3.29, b'O'),
    (14.073, 64.38, 3.65, b'W'),
    (19.209, 67.66, 3.07, b'Y'),
    // Le triangle d'ete.
    (18.616, 38.78, 0.03, b'W'), // Vega
    (18.835, 33.36, 3.45, b'B'),
    (18.982, 32.69, 3.24, b'B'),
    (20.690, 45.28, 1.25, b'W'), // Deneb
    (20.370, 40.26, 2.20, b'Y'),
    (19.512, 27.96, 3.08, b'O'), // Albireo
    (20.770, 33.97, 2.46, b'O'),
    (19.749, 45.13, 2.87, b'B'),
    (19.846, 8.87, 0.77, b'W'), // Altair
    (19.771, 10.61, 2.72, b'O'),
    (19.922, 6.41, 3.71, b'Y'),
    (19.090, 13.86, 2.99, b'W'),
    (19.425, 3.11, 3.36, b'W'),
    // Le Bouvier, la Couronne, Hercule, le Serpentaire.
    (14.261, 19.18, -0.05, b'O'), // Arcturus
    (14.750, 27.07, 2.37, b'O'),
    (13.911, 18.40, 2.68, b'Y'),
    (14.535, 38.31, 3.03, b'W'),
    (15.032, 40.39, 3.50, b'Y'),
    (15.578, 26.71, 2.23, b'W'), // Gemma
    (16.503, 21.49, 2.77, b'Y'),
    (16.688, 31.60, 2.81, b'Y'),
    (17.250, 24.84, 3.14, b'W'),
    (17.582, 12.56, 2.07, b'W'), // Rasalhague
    (17.173, -15.72, 2.43, b'W'),
    (16.619, -10.57, 2.56, b'B'),
    (17.725, 4.57, 2.77, b'O'),
    (15.738, 6.43, 2.63, b'O'),
    // Le Lion, la Vierge, l'Hydre, le Corbeau.
    (10.139, 11.97, 1.35, b'B'), // Regulus
    (11.818, 14.57, 2.14, b'W'), // Denebola
    (10.333, 19.84, 2.01, b'O'),
    (11.235, 20.52, 2.56, b'W'),
    (9.764, 23.77, 2.98, b'Y'),
    (10.278, 23.42, 3.44, b'W'),
    (10.122, 16.76, 3.52, b'W'),
    (13.420, -11.16, 0.98, b'B'), // Spica
    (12.694, -1.45, 2.74, b'W'),
    (13.036, 10.96, 2.83, b'Y'),
    (9.460, -8.66, 1.98, b'O'), // Alphard
    (12.263, -17.54, 2.59, b'B'),
    (12.573, -23.40, 2.65, b'Y'),
    (12.498, -16.52, 2.95, b'B'),
    (12.169, -22.62, 3.00, b'O'),
    // Pegase, Andromede, le Belier, la Baleine.
    (0.140, 29.09, 2.06, b'B'), // Alpheratz
    (23.063, 28.08, 2.42, b'R'),
    (23.079, 15.21, 2.49, b'B'),
    (0.220, 15.18, 2.83, b'B'),
    (21.736, 9.88, 2.39, b'O'),
    (1.162, 35.62, 2.06, b'R'),
    (2.065, 42.33, 2.17, b'O'),
    (2.120, 23.46, 2.00, b'O'),
    (1.911, 20.81, 2.64, b'W'),
    (0.726, -17.99, 2.04, b'O'),
    (3.038, 4.09, 2.53, b'R'),
    // Le Scorpion et le Sagittaire.
    (16.490, -26.43, 1.06, b'R'), // Antares
    (17.560, -37.10, 1.63, b'B'), // Shaula
    (17.622, -43.00, 1.87, b'Y'),
    (16.006, -22.62, 2.32, b'B'),
    (16.091, -19.81, 2.62, b'B'),
    (15.981, -26.11, 2.89, b'B'),
    (16.836, -34.29, 2.29, b'O'),
    (16.598, -28.22, 2.82, b'B'),
    (17.708, -39.03, 2.41, b'B'),
    (17.512, -37.30, 2.69, b'B'),
    (16.864, -38.05, 3.00, b'B'),
    (17.203, -43.24, 3.33, b'W'),
    (18.403, -34.38, 1.85, b'W'), // Kaus Australis
    (18.921, -26.30, 2.05, b'B'),
    (19.044, -29.88, 2.60, b'W'),
    (18.350, -29.83, 2.70, b'O'),
    (18.466, -25.42, 2.81, b'O'),
    (18.097, -30.42, 2.98, b'O'),
    (18.761, -26.99, 3.17, b'B'),
    // Le Poisson austral, le Capricorne, le Verseau.
    (22.961, -29.62, 1.16, b'W'), // Fomalhaut
    (21.784, -16.13, 2.81, b'W'),
    (21.526, -5.57, 2.87, b'Y'),
    (22.096, -0.32, 2.94, b'Y'),
    // La Croix du Sud et le Centaure.
    (12.443, -63.10, 0.77, b'B'), // Acrux
    (12.795, -59.69, 1.25, b'B'), // Mimosa
    (12.519, -57.11, 1.63, b'R'), // Gacrux
    (12.252, -58.75, 2.80, b'B'),
    (12.356, -60.40, 3.59, b'O'),
    (14.660, -60.83, -0.27, b'Y'), // Alpha du Centaure
    (14.064, -60.37, 0.61, b'B'), // Hadar
    (14.111, -36.37, 2.06, b'O'),
    (12.692, -48.96, 2.17, b'W'),
    (13.665, -53.47, 2.30, b'B'),
    (14.592, -42.16, 2.31, b'B'),
    (13.926, -47.29, 2.55, b'B'),
    (12.139, -50.72, 2.60, b'B'),
    (13.343, -36.71, 2.75, b'W'),
    (14.699, -47.39, 2.30, b'B'),
    (14.976, -43.13, 2.68, b'B'),
    // La Carene, les Voiles, la Poupe.
    (6.399, -52.70, -0.74, b'W'), // Canopus
    (9.220, -69.72, 1.68, b'W'), // Miaplacidus
    (8.375, -59.51, 1.86, b'O'), // Avior
    (9.285, -59.28, 2.25, b'W'),
    (10.716, -64.39, 2.76, b'B'),
    (8.159, -47.34, 1.78, b'B'),
    (8.745, -54.71, 1.96, b'W'),
    (9.133, -43.43, 2.21, b'O'),
    (9.369, -55.01, 2.50, b'B'),
    (10.779, -49.42, 2.69, b'Y'),
    (8.060, -40.00, 2.25, b'B'),
    (7.286, -37.10, 2.70, b'O'),
    (8.126, -24.30, 2.81, b'W'),
    // Le grand Sud.
    (1.629, -57.24, 0.46, b'B'), // Achernar
    (22.137, -46.96, 1.74, b'B'), // Alnair
    (22.711, -46.88, 2.11, b'R'),
    (20.427, -56.74, 1.94, b'B'), // Paon
    (0.438, -42.31, 2.38, b'O'),
    (16.811, -69.03, 1.92, b'O'), // Atria
    (15.919, -63.43, 2.85, b'W'),
    (15.315, -68.68, 2.89, b'W'),
    (5.661, -34.07, 2.64, b'B'),
    (5.850, -35.77, 3.12, b'O'),
    (5.545, -17.82, 2.58, b'W'),
    (5.471, -20.76, 2.84, b'Y'),
    (5.131, -5.09, 2.79, b'W'),
    (2.971, -40.30, 2.90, b'W'),
    (17.531, -49.88, 2.95, b'B'),
    (17.422, -55.53, 2.85, b'O'),
    (0.429, -77.25, 2.80, b'Y'),
    (1.980, -61.57, 2.86, b'W'),
    (3.787, -74.24, 3.24, b'R'),
    (12.620, -69.14, 2.69, b'B'),
    (22.308, -60.26, 2.86, b'O'),
];

/// Combien d'etoiles faibles : avec les autres, a peu pres ce qu'un bon oeil voit d'un coup sous un ciel de campagne.
const FAIBLES: i32 = 2600;

/// Une etoile : sa direction (x vers le point vernal, z vers le pole nord celeste), sa magnitude, sa couleur.
#[derive(Clone, Copy, Debug)]
pub struct Etoile {
    pub dir: DVec3,
    pub magnitude: f64,
    pub couleur: [u8; 3],
}

fn vers(ascension: f64, declinaison: f64) -> DVec3 {
    let (a, d) = ((ascension * 15.0).to_radians(), declinaison.to_radians());
    DVec3::new(libm::cos(d) * libm::cos(a), libm::cos(d) * libm::sin(a), libm::sin(d))
}

fn couleur(c: u8) -> [u8; 3] {
    match c {
        b'B' => [190, 212, 255],
        b'Y' => [255, 240, 205],
        b'O' => [255, 214, 160],
        b'R' => [255, 178, 128],
        _ => [240, 245, 255],
    }
}

/// Toutes les etoiles du ciel, les vraies d'abord.
pub fn toutes() -> Vec<Etoile> {
    let mut v: Vec<Etoile> = BRILLANTES.iter().map(|l| Etoile { dir: vers(l.0, l.1), magnitude: l.2, couleur: couleur(l.3) }).collect();
    // Le pole de la Voie lactee.
    let pole = vers(12.857, 27.13);
    let mut k = 0;
    while v.len() < BRILLANTES.len() + FAIBLES as usize {
        k += 1;
        let r = |n: i32| hash(k, n, 0, 0x57A2) as f64 / u32::MAX as f64;
        let z = r(0) * 2.0 - 1.0;
        let a = r(1) * std::f64::consts::TAU;
        let c = (1.0 - z * z).sqrt();
        let dir = DVec3::new(c * libm::cos(a), c * libm::sin(a), z);
        // Trois fois plus d'etoiles dans la Voie lactee que loin d'elle.
        let haut = dir.dot(pole).abs();
        if r(2) > 0.3 + 0.7 * libm::exp(-(haut / 0.22) * (haut / 0.22)) {
            continue;
        }
        // Chaque magnitude a trois fois plus d'etoiles que la precedente ; de 3,6 a 6,2.
        let magnitude = 6.2 + libm::log10(r(3).max(0.0005)) / 0.48 * 0.38;
        let teinte = [b'B', b'W', b'W', b'Y', b'O'][(r(4) * 5.0) as usize % 5];
        v.push(Etoile { dir, magnitude: magnitude.max(3.6), couleur: couleur(teinte) });
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La plus grande hauteur d'une etoile vue de cette latitude, en degres.
    fn culmine(e: &Ligne, lat: f64) -> f64 {
        90.0 - (lat - e.1).abs()
    }

    /// K3 : la Croix du Sud ne se voit jamais de Suisse, toujours de Sydney ; l'etoile Polaire est l'inverse.
    #[test]
    fn chaque_hemisphere_a_son_ciel() {
        let croix: Vec<&Ligne> = BRILLANTES.iter().filter(|l| (12.2..12.9).contains(&l.0) && (-64.0..-56.0).contains(&l.1)).collect();
        assert_eq!(croix.len(), 5);
        assert!(croix.iter().all(|l| culmine(l, 46.5) < 0.0 && culmine(l, -33.9) > 60.0));
        let polaire = BRILLANTES.iter().find(|l| l.1 > 89.0).unwrap();
        assert!(culmine(polaire, -33.9) < 0.0);
        // A Geneve, elle reste a moins d'un degre de sa place toute la nuit.
        assert!((90.0 - polaire.1) < 1.0);
        let d = vers(polaire.0, polaire.1);
        assert!(d.z.acos().to_degrees() < 0.8);
    }

    /// Orion et la Grande Ourse ont leurs vraies formes : des ecarts connus, en degres.
    #[test]
    fn les_constellations_ont_leur_forme() {
        let d = |a: (f64, f64), b: (f64, f64)| vers(a.0, a.1).angle_between(vers(b.0, b.1)).to_degrees();
        assert!((d((5.919, 7.41), (5.242, -8.20)) - 18.6).abs() < 0.3, "Betelgeuse et Rigel");
        assert!((d((11.062, 61.75), (11.031, 56.38)) - 5.4).abs() < 0.1, "Dubhe et Merak");
        assert!((d((11.062, 61.75), (2.530, 89.26)) - 28.7).abs() < 0.4, "Dubhe et la Polaire");
        // Pas deux fois la meme etoile.
        for (i, a) in BRILLANTES.iter().enumerate() {
            assert!(BRILLANTES[..i].iter().all(|b| d((a.0, a.1), (b.0, b.1)) > 0.05), "{a:?}");
            assert!((0.0..24.0).contains(&a.0) && a.1.abs() <= 90.0 && (-1.5..5.0).contains(&a.2));
        }
    }

    #[test]
    fn le_semis_suit_la_voie_lactee() {
        let v = toutes();
        assert_eq!(v.len(), BRILLANTES.len() + FAIBLES as usize);
        let pole = vers(12.857, 27.13);
        let part = |a: f64, b: f64| v.iter().filter(|e| (a..b).contains(&e.dir.dot(pole).abs())).count() as f64 / (b - a);
        assert!(part(0.0, 0.15) > 2.0 * part(0.5, 1.0));
        assert!(v.iter().all(|e| (e.dir.length() - 1.0).abs() < 1e-9 && e.magnitude < 6.3));
    }
}
