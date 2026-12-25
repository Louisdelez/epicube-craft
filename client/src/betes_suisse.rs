//! Les modeles des betes de ferme de la Suisse (lot B4 de son plan ; voir `shared::suisse::betes`) : decrits par le
//! code comme ceux des USA (`betes_pays`), peints a la premiere rencontre.
use crate::models::{b, eyes, feet, legs, pair, pair_r, r, Col, Raw, BLACK};
use shared::mobs::Espece;
use shared::suisse::betes::*;

/// Le modele d'une bete de Suisse, s'il en est une.
pub fn brut(e: Espece, v: &mut Vec<Raw>) -> bool {
    match e {
        // La brune : gris-brun uni, le mufle clair cerne, cornes courtes et claires a bout noir.
        VACHE_BRUNE => vache(v, [132, 112, 96], None, [228, 220, 206], 1.0),
        // La tachetee : rouge et blanche, la tete blanche.
        VACHE_TACHETEE => vache(v, [168, 72, 40], Some([246, 240, 228]), [246, 240, 228], 1.02),
        // L'Herens : noire, trapue, un peu plus basse, cornes en lyre.
        VACHE_D_HERENS => {
            vache(v, [44, 34, 32], None, [92, 70, 62], 0.92);
            pair_r(v, [0.3, 1.36, 0.84], [0.1, 0.03, 0.03], [230, 222, 200], [0.0, 0.0, 30.0]);
        }
        CHEVRE_COL_NOIR => chevre(v),
        NEZ_NOIR => mouton(v),
        SAINT_BERNARD => crate::betes_suisse_faune::saint_bernard(v),
        BOUVIER => crate::betes_suisse_faune::bouvier(v),
        _ => return crate::betes_suisse_nuits::brut(e, v) || crate::betes_suisse_legendes::brut(e, v) || crate::betes_suisse_faune::brut(e, v),
    }
    true
}

/// Une vache des Alpes : `robe`, ses taches et leur couleur (la tete est alors de la couleur des taches), le mufle.
fn vache(v: &mut Vec<Raw>, robe: Col, taches: Option<Col>, mufle: Col, k: f32) {
    let s = |x: [f32; 3]| x.map(|c| c * k);
    let sombre = [robe[0] / 2, robe[1] / 2, robe[2] / 2];
    let tete = taches.unwrap_or(robe);
    b(v, s([0.0, 0.94, -0.04]), s([0.33, 0.3, 0.64]), robe);
    if let Some(t) = taches {
        // Des plaques blanches sur les flancs, le ventre, les pattes.
        pair(v, s([0.332, 0.92, 0.18]), s([0.004, 0.18, 0.16]), t);
        pair(v, s([0.332, 1.02, -0.36]), s([0.004, 0.13, 0.18]), t);
        b(v, s([0.0, 1.242, 0.1]), s([0.12, 0.006, 0.2]), t);
        b(v, s([0.0, 0.638, -0.04]), s([0.27, 0.006, 0.56]), t);
    }
    // Le cou, la tete, le mufle cerne de clair.
    r(v, s([0.0, 1.06, 0.64]), s([0.19, 0.19, 0.2]), robe, [-16.0, 0.0, 0.0]);
    b(v, s([0.0, 1.16, 0.92]), s([0.17, 0.18, 0.19]), tete);
    b(v, s([0.0, 1.04, 1.13]), s([0.13, 0.09, 0.07]), mufle);
    b(v, s([0.0, 1.04, 1.202]), s([0.1, 0.07, 0.006]), [76, 60, 58]);
    eyes(v, 0.13 * k, 1.23 * k, 1.112 * k, 0.034, [52, 36, 26]);
    pair_r(v, s([0.24, 1.2, 0.86]), s([0.08, 0.045, 0.03]), tete, [0.0, 0.0, -14.0]);
    // Des cornes courtes, claires, au bout sombre.
    pair_r(v, s([0.2, 1.36, 0.88]), s([0.06, 0.025, 0.028]), [230, 222, 200], [0.0, 0.0, 22.0]);
    pair(v, s([0.265, 1.4, 0.88]), s([0.02, 0.022, 0.022]), [60, 52, 48]);
    // La cloche au cou, sur son collier de cuir.
    b(v, s([0.0, 0.9, 0.78]), s([0.2, 0.03, 0.03]), [96, 58, 34]);
    b(v, s([0.0, 0.8, 0.82]), s([0.06, 0.07, 0.05]), [214, 176, 72]);
    // Le pis, la queue et son toupet.
    b(v, s([0.0, 0.58, -0.4]), s([0.13, 0.06, 0.14]), [236, 178, 168]);
    r(v, s([0.0, 0.92, -0.72]), s([0.03, 0.26, 0.03]), robe, [8.0, 0.0, 0.0]);
    b(v, s([0.0, 0.62, -0.76]), s([0.05, 0.08, 0.05]), sombre);
    let patte = taches.unwrap_or(robe);
    for (z, phase) in [(0.44, 1), (-0.52, -1)] {
        legs(v, s([0.2, 0.39, z]), s([0.085, 0.29, 0.09]), patte, phase);
        feet(v, s([0.2, 0.06, z]), s([0.09, 0.06, 0.095]), [58, 48, 44], phase, 0.7 * k);
    }
}

/// La chevre a col noir : l'avant noir, l'arriere blanc ; long poil, cornes en arriere.
fn chevre(v: &mut Vec<Raw>) {
    let (noir, blanc, corne) = ([36, 32, 34], [244, 240, 232], [118, 104, 88]);
    b(v, [0.0, 0.86, -0.22], [0.25, 0.24, 0.28], blanc);
    b(v, [0.0, 0.86, 0.24], [0.255, 0.245, 0.2], noir);
    // Le long poil qui pend sous le ventre.
    b(v, [0.0, 0.6, -0.2], [0.24, 0.04, 0.26], [226, 220, 210]);
    b(v, [0.0, 0.6, 0.22], [0.24, 0.04, 0.18], [52, 46, 48]);
    r(v, [0.0, 1.08, 0.5], [0.12, 0.18, 0.12], noir, [-24.0, 0.0, 0.0]);
    b(v, [0.0, 1.22, 0.66], [0.12, 0.12, 0.17], noir);
    b(v, [0.0, 1.16, 0.85], [0.08, 0.08, 0.05], [58, 52, 54]);
    // La barbiche.
    b(v, [0.0, 1.02, 0.78], [0.04, 0.07, 0.03], noir);
    eyes(v, 0.1, 1.27, 0.754, 0.026, [196, 160, 60]);
    pair_r(v, [0.17, 1.24, 0.6], [0.07, 0.03, 0.025], noir, [0.0, 0.0, -24.0]);
    // Les cornes, vers l'arriere puis vers le haut.
    pair_r(v, [0.07, 1.4, 0.56], [0.03, 0.1, 0.03], corne, [-40.0, 0.0, 0.0]);
    pair_r(v, [0.08, 1.48, 0.44], [0.025, 0.07, 0.025], corne, [-70.0, 0.0, 0.0]);
    r(v, [0.0, 1.0, -0.52], [0.04, 0.08, 0.03], blanc, [-30.0, 0.0, 0.0]);
    for (z, phase, c) in [(0.3, 1, noir), (-0.36, -1, blanc)] {
        legs(v, [0.16, 0.33, z], [0.065, 0.29, 0.07], c, phase);
        feet(v, [0.16, 0.04, z], [0.068, 0.04, 0.072], [70, 62, 58], phase, 0.6);
    }
}

/// Le mouton nez-noir : la face, les oreilles, les genoux et les jarrets noirs, de grandes cornes en spirale ; sa
/// laine (`toison`) se pose par-dessus et tombe a la tonte.
fn mouton(v: &mut Vec<Raw>) {
    let (laine, noir, corne) = ([238, 232, 218], [30, 28, 30], [208, 190, 150]);
    b(v, [0.0, 0.8, -0.04], [0.27, 0.26, 0.45], [200, 192, 178]);
    b(v, [0.0, 1.04, 0.56], [0.14, 0.16, 0.15], laine);
    b(v, [0.0, 1.06, 0.78], [0.135, 0.15, 0.14], noir);
    b(v, [0.0, 0.98, 0.922], [0.08, 0.06, 0.012], [64, 56, 58]);
    b(v, [0.0, 1.24, 0.72], [0.15, 0.07, 0.14], laine);
    eyes(v, 0.095, 1.11, 0.922, 0.03, [190, 150, 70]);
    pair_r(v, [0.21, 1.08, 0.72], [0.08, 0.04, 0.03], noir, [0.0, 0.0, -26.0]);
    // Les cornes : une boucle de chaque cote de la tete.
    pair(v, [0.19, 1.24, 0.62], [0.05, 0.06, 0.1], corne);
    pair(v, [0.24, 1.12, 0.54], [0.05, 0.1, 0.05], corne);
    pair(v, [0.25, 1.0, 0.63], [0.045, 0.045, 0.08], corne);
    pair(v, [0.24, 1.04, 0.72], [0.035, 0.05, 0.03], [176, 156, 118]);
    b(v, [0.0, 0.94, -0.6], [0.08, 0.1, 0.05], laine);
    for (z, phase) in [(0.34, 1), (-0.4, -1)] {
        legs(v, [0.18, 0.25, z], [0.07, 0.25, 0.07], laine, phase);
        // Les genoux et les sabots noirs.
        pair(v, [0.18, 0.26, z], [0.074, 0.05, 0.074], noir);
        feet(v, [0.18, 0.05, z], [0.074, 0.05, 0.076], BLACK, phase, 0.3);
    }
}

/// La laine du nez-noir, longue et frisee jusqu'aux pattes : centre, demi-tailles, nuance.
pub fn toison() -> Vec<([f32; 3], [f32; 3], f32)> {
    let mut v = vec![([0.0, 0.82, -0.04], [0.38, 0.36, 0.56], 1.0), ([0.0, 1.12, 0.58], [0.2, 0.2, 0.15], 1.0), ([0.0, 1.3, 0.74], [0.17, 0.06, 0.1], 1.04)];
    for (x, z) in [(0.24, 0.24), (-0.22, -0.1), (0.2, -0.38), (-0.1, 0.34)] {
        v.push(([x, 1.19, z], [0.13, 0.04, 0.12], 1.05));
    }
    for z in [0.3, -0.36] {
        v.extend([0.3, -0.3].map(|x| ([x, 0.48, z], [0.08, 0.1, 0.12], 0.9)));
    }
    v
}

/// Le blanc creme de sa laine.
pub const LAINE: u32 = 0xEEE8DA;

/// Ce qui luit dans le noir.
pub fn luit(e: Espece) -> bool {
    crate::betes_suisse_nuits::luit(e) || crate::betes_suisse_legendes::luit(e)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chacune a son modele, a ses couleurs d'ema, et le nez-noir a sa laine.
    #[test]
    fn chaque_bete_de_ferme_a_son_modele() {
        // L'habitant a le sien dans `betes_pays`.
        for e in shared::betes::de(shared::terre::SUISSE).filter(|e| !shared::betes::habitant(*e)) {
            let mut v = Vec::new();
            assert!(brut(e, &mut v) && v.len() > 10, "{}", shared::mobs::label(e));
            assert!(crate::betes_pays::peint(e).is_some() && crate::betes_pays::couleurs(e).is_some());
        }
        assert!(!toison().is_empty());
    }
}
