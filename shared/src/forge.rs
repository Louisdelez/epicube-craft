//! Ce que la main fait d'un metal chaud, et de son fil : reparer a l'enclume, tremper et faire revenir au bac, affuter a la meule. Rien
//! que des chaleurs, des kilos et des coups ; ni niveau, ni hasard qui donne (`shared::postes`, le serveur : `forge`).
//!
//! - L'enclume : ce qui s'est use a perdu du metal. On le lui rend au marteau, a la chaleur ou ce metal se forge, la ou il manque.
//! - Le bac : un acier chauffe au rouge, puis plonge, devient dur et cassant. Un petit feu le fait revenir : un peu moins dur, bien
//!   plus tenace. Sa couleur dit ou l'on en est, du jaune paille au bleu.
//! - La meule : elle ote du metal pour refaire un fil. A sec, la lame chauffe, bleuit, et perd sa trempe.
use crate::ench::{self, Ench};
use crate::items::{self, Id, Stack};
use crate::lots;
use crate::science::substances::{self, SUBSTANCES};

/// Le metal d'une piece : sa substance, ses kilos, sa fusion et entre quelles chaleurs il se forge (degres Celsius) ; de l'acier ?
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Metal {
    pub quoi: usize,
    pub kg: f64,
    pub fond: f64,
    pub bon: (f64, f64),
    pub acier: bool,
}
pub fn metal(st: &Stack) -> Option<Metal> {
    let (kg, c) = if st.id == crate::apport::LOT {
        (lots::masse(st.art), lots::compo(st.art)?)
    } else {
        let (id, reste) = crate::sortes::chute(st).map_or((st.id, None), |(id, kg)| (id, Some(kg)));
        lots::brut(id).map(|(un, c)| (reste.unwrap_or(un), c))?
    };
    let (k, part) = c.iter().filter(|x| lots::metal(x.0)).max_by(|a, b| a.1.total_cmp(&b.1)).copied()?;
    let (quoi, fond) = (k as usize, SUBSTANCES[k as usize].fusion);
    (part > 0.08 && fond.is_finite()).then(|| Metal { quoi, kg: kg * part, fond: fond - 273.15, bon: (0.6 * fond - 273.15, 0.85 * fond - 273.15), acier: quoi == substances::de("fer") })
}

// ---- L'enclume ----

/// Ce que perd un outil use jusqu'au bout, en part de son metal.
pub const PERTE: f64 = 0.15;
/// Les bons coups qu'il faut pour le refaire a neuf.
pub const COUPS: f64 = 24.0;

pub fn usure(st: &Stack) -> f64 {
    let max = items::max_dur(st.id);
    if max == 0 { 0.0 } else { 1.0 - st.dur as f64 / max as f64 }
}
/// Le metal qu'il lui manque (kg).
pub fn manque(st: &Stack, m: &Metal) -> f64 {
    usure(st) * PERTE * m.kg
}
/// Ou frapper, de zero a un le long de la piece : la ou il manque le plus de metal. Chaque bon coup en montre un autre.
pub fn creux(coups: u32) -> f32 {
    // (Le nombre d'or : jamais deux fois au meme endroit.)
    0.08 + 0.84 * ((coups as f32 + 0.35) * 0.618_034).fract()
}
/// Ce que vaut un coup : sa force, sa place, et si le metal cede a cette chaleur. Froid, il sonne et ne bouge pas.
pub fn coup(m: Option<&Metal>, t: f64, force: f64, loin: f64) -> f64 {
    let cede = m.map_or(1.0, |m| ((t - 0.82 * m.bon.0) / (0.18 * m.bon.0)).clamp(0.0, 1.0));
    cede * force.clamp(0.0, 1.0) * (-(loin / 0.11).powi(2)).exp()
}
/// Un metal trop chaud brule sous le marteau : des etincelles, et du metal perdu.
pub fn brule(m: &Metal, t: f64) -> bool {
    t > m.bon.1 + 60.0
}
/// Ce que met une piece a changer de chaleur (s), dans le feu et a l'air.
pub fn inertie(kg: f64) -> f64 {
    28.0 * kg.clamp(0.05, 20.0).powf(0.6)
}
/// Sa chaleur apres `dt` secondes : dans un feu de cette chaleur, ou a l'air, ou elle rayonne.
pub fn chauffer(t: f64, feu: Option<f64>, dehors: f64, kg: f64, dt: f64) -> f64 {
    let tau = inertie(kg);
    match feu {
        Some(f) => f + (t - f) * (-dt / tau).exp(),
        None => {
            // Au rouge, l'essentiel part en lumiere : plus elle est chaude, plus vite elle refroidit.
            let k = (t + 273.15) / 1173.0;
            dehors + (t - dehors) * (-dt / (tau * 3.4) * (0.35 + 0.65 * k.powi(3))).exp()
        }
    }
}

// ---- Le bac de trempe ----

/// Les bains : leur nom, ce qu'ils prennent de la durete possible, et la part des pieces qui s'y fendent.
pub const BAINS: [(&str, f64, f64); 4] = [("Eau", 1.0, 0.16), ("Eau salée", 1.04, 0.34), ("Huile", 0.93, 0.02), ("Air", 0.36, 0.0)];
/// La ou le fer se change en ce qui durcit : rien en dessous, tout au-dessus.
pub const ROUGE: (f64, f64) = (727.0, 800.0);

/// Ce qu'une piece a dans le corps : sa durete (Rockwell C), et sa tenacite (de zero a un).
#[derive(Clone, Copy, PartialEq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Corps {
    pub hrc: f32,
    pub tenace: f32,
    /// Son grain, grossi par trop de feu (de zero a un), et la plus forte chaleur du revenu.
    pub grain: f32,
    pub revenu: f32,
}
pub const DOUX: Corps = Corps { hrc: 18.0, tenace: 1.0, grain: 0.0, revenu: 0.0 };
/// Un acier plonge de cette chaleur dans ce bain ; et la chance qu'il s'y fende.
pub fn tremper(t: f64, bain: usize) -> (Corps, f64) {
    let (_, prend, fend) = BAINS[bain.min(3)];
    let k = ((t - ROUGE.0) / (ROUGE.1 - ROUGE.0)).clamp(0.0, 1.0);
    let (m, grain) = (k * k * (3.0 - 2.0 * k), ((t - 880.0) / 260.0).clamp(0.0, 1.0));
    let c = Corps { hrc: (18.0 + 47.0 * m * prend) as f32, tenace: (1.0 - 0.95 * m * prend.min(1.0)) as f32, grain: grain as f32, revenu: 0.0 };
    (c, m * (fend + if bain < 3 { 0.45 * grain } else { 0.0 }))
}
/// Il revient a cette chaleur : la plus forte seule compte.
pub fn revenir(c: &Corps, brut: &Corps, t: f64) -> Corps {
    let r = (c.revenu as f64).max(t);
    let doux = ((r - 120.0) / 190.0).clamp(0.0, 1.0) * (1.0 - 0.7 * brut.grain as f64);
    Corps {
        hrc: (brut.hrc as f64 - 0.055 * (r - 120.0).max(0.0)).max(18.0) as f32,
        tenace: (brut.tenace as f64).max(doux) as f32,
        revenu: r as f32,
        ..*brut
    }
}
/// La couleur que prend l'acier poli qui revient, et son nom.
pub const COULEURS: [(f32, &str, [u8; 3]); 7] = [
    (150.0, "blanc", [206, 208, 212]), (200.0, "jaune paille", [232, 208, 120]), (225.0, "jaune d'or", [214, 164, 58]), (250.0, "brun", [158, 96, 50]),
    (275.0, "violet", [124, 62, 122]), (300.0, "bleu", [54, 86, 186]), (340.0, "gris", [120, 134, 150]),
];
pub fn couleur(t: f32) -> (&'static str, [u8; 3]) {
    let k = COULEURS.iter().rposition(|c| c.0 <= t).unwrap_or(0);
    let (a, b) = (COULEURS[k], COULEURS[(k + 1).min(COULEURS.len() - 1)]);
    let f = if b.0 > a.0 { ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0) } else { 0.0 };
    (a.1, std::array::from_fn(|z| (a.2[z] as f32 + (b.2[z] as f32 - a.2[z] as f32) * f) as u8))
}
/// Ce que sa durete sert a cet objet : trancher, creuser, proteger.
pub fn sert(id: Id) -> Option<u8> {
    [ench::SHARPNESS, ench::EFFICIENCY, ench::PROTECTION, ench::IMPALING].into_iter().find(|e| ench::fits(*e, id))
}
/// Ce que ce corps donne a l'objet : un acier dur mord mieux, un acier tenace dure plus. Cassant, il ne vaut rien.
pub fn qualites(id: Id, avant: Ench, c: &Corps) -> Ench {
    let dur = if c.tenace < 0.25 { 0 } else { [62.0, 59.0, 56.0, 52.0, 46.0].iter().position(|h| c.hrc >= *h).map_or(0, |k| 5 - k as u8) };
    let tient = if dur == 0 { 0 } else { [0.85, 0.6, 0.3].iter().position(|t| c.tenace >= *t).map_or(0, |k| 3 - k as u8) };
    let mut e = avant.with(ench::UNBREAKING, if ench::fits(ench::UNBREAKING, id) { tient } else { 0 });
    if let Some(q) = sert(id) {
        e = e.with(q, dur.min(ench::DEFS[q as usize].max));
    }
    e
}

/// Ce que porte cette piece vient-il d'un vrai travail de forge ? La durete et la tenue d'un acier trempe, les coups recus a l'enclume.
pub fn de_forge(st: &Stack) -> bool {
    let l = st.ench.list();
    l.is_empty() || l.iter().all(|(q, _)| *q == ench::UNBREAKING || Some(*q) == sert(st.id)) && metal(st).is_some_and(|m| m.acier)
}

// ---- La meule ----

/// L'angle de son fil (degres, entre la lame et la pierre).
pub fn angle(id: Id) -> f64 {
    if !items::lame(id) {
        return 38.0;
    }
    match items::tool(id) {
        Some((items::AXE, _)) => 28.0,
        _ => 20.0,
    }
}
/// Une piece que la meule affute : un outil ou une arme de metal, qui s'use.
pub fn s_affute(st: &Stack) -> bool {
    items::max_dur(st.id) > 0 && items::armor(st.id).is_none() && metal(st).is_some()
}
/// Jusqu'ou la meule la refait, apres tant de passages : elle mange chaque fois un peu de la lame.
pub fn plafond(passages: u32) -> f64 {
    (1.0 - 0.08 * (passages + 1) as f64).max(0.4)
}
/// Ce que fait un tour de pierre : la part du fil refaite, et de combien la lame chauffe (degres).
pub fn passer(ecart: f64, appui: f64, mouillee: bool) -> (f64, f64) {
    let p = appui.clamp(0.0, 1.0);
    (0.022 * p * (-(ecart / 6.0).powi(2)).exp(), if mouillee { 1.2 } else { 13.0 } * p)
}
/// Au-dela, la lame bleuit sur la pierre et perd de sa trempe.
pub const BLEUIT: f64 = 230.0;

#[cfg(test)]
mod tests {
    use super::*;

    fn fer() -> Metal {
        metal(&Stack::new(items::tool_id(items::SWORD, 2), 1)).expect("du fer")
    }

    /// Chaque metal se forge a sa chaleur, et chaque outil de metal a de quoi se reparer.
    #[test]
    fn chaque_metal_a_sa_chaleur() {
        let m = fer();
        assert!(m.acier && m.kg > 0.2 && (780.0..840.0).contains(&m.bon.0) && (1200.0..1300.0).contains(&m.bon.1), "{m:?}");
        assert!(metal(&Stack::new(items::STICK, 1)).is_none());
        // Froid, un coup ne fait rien ; au rouge, au bon endroit, il compte ; a cote, presque pas.
        assert_eq!(coup(Some(&m), 20.0, 1.0, 0.0), 0.0);
        assert!(coup(Some(&m), 950.0, 1.0, 0.0) > 0.99 && coup(Some(&m), 950.0, 1.0, 0.3) < 0.01);
        assert!(brule(&m, 1400.0) && !brule(&m, 1100.0));
        for k in 0..200 {
            assert!((0.05..0.95).contains(&creux(k)));
        }
    }

    /// Une lame rougit en deux minutes dans une forge, et laisse le temps de frapper a l'air.
    #[test]
    fn une_lame_chauffe_et_refroidit() {
        let (mut t, mut s) = (15.0, 0.0);
        while t < 900.0 {
            t = chauffer(t, Some(1050.0), 15.0, 1.0, 0.1);
            s += 0.1;
        }
        assert!((25.0..90.0).contains(&s), "{s} s pour rougir");
        let mut s = 0.0;
        while t > 700.0 {
            t = chauffer(t, None, 15.0, 1.0, 0.1);
            s += 0.1;
        }
        assert!((12.0..90.0).contains(&s), "{s} s pour refroidir");
    }

    /// L'eau durcit plus que l'huile et fend plus ; le revenu rend la tenacite ; rien ne prend sous le rouge.
    #[test]
    fn tremper_puis_revenir() {
        let id = items::tool_id(items::SWORD, 2);
        let ((eau, f), (huile, g)) = (tremper(820.0, 0), tremper(820.0, 2));
        assert!(eau.hrc > huile.hrc && f > g && eau.hrc > 63.0);
        assert!(tremper(600.0, 0).0.hrc < 20.0 && tremper(1150.0, 0).1 > 0.5);
        // Cassante, elle ne vaut rien ; au jaune paille, elle tranche ; au bleu, elle tient.
        assert!(qualites(id, Ench::NONE, &eau).is_empty());
        let (jaune, bleu) = (revenir(&eau, &eau, 205.0), revenir(&eau, &eau, 300.0));
        let (a, b) = (qualites(id, Ench::NONE, &jaune), qualites(id, Ench::NONE, &bleu));
        assert!(a.level(ench::SHARPNESS) > b.level(ench::SHARPNESS) && a.level(ench::UNBREAKING) < b.level(ench::UNBREAKING), "{:?} {:?}", a.list(), b.list());
        assert!(a.level(ench::SHARPNESS) >= 4 && b.level(ench::UNBREAKING) == 3);
        // Un revenu plus fort efface le premier, jamais l'inverse.
        assert_eq!(revenir(&bleu, &eau, 200.0), bleu);
        assert_eq!((couleur(205.0).0, couleur(310.0).0), ("jaune paille", "bleu"));
        // Ce qu'elle portait d'autre reste.
        assert_eq!(qualites(id, Ench::NONE.with(ench::LOOTING, 2), &jaune).level(ench::LOOTING), 2);
    }

    /// A sec, une lame bleuit en quelques tours ; mouillee, jamais.
    #[test]
    fn la_meule_chauffe_a_sec() {
        assert!(passer(0.0, 1.0, false).1 > 8.0 * passer(0.0, 1.0, true).1);
        assert!(passer(15.0, 1.0, true).0 < 0.1 * passer(0.0, 1.0, true).0);
        assert!(plafond(0) > plafond(3) && plafond(50) >= 0.4);
        assert!(s_affute(&Stack::new(items::tool_id(items::AXE, 2), 1)) && !s_affute(&Stack::new(items::STICK, 1)));
    }
}
