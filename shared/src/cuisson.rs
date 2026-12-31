//! Ce que la chaleur fait d'un objet que l'on pose dans un four : a quelle temperature il cuit, a laquelle il brule, et en combien de temps
//! du monde. Un four n'est rien d'autre qu'un creux bati en pierre ou en brique, ou l'on fait du feu : c'est sa vraie temperature qui
//! compte (`science::fluides`), donc son tirage, sa cheminee, son charbon.
use crate::blocks::B;
use crate::items::{self as it, Id};

/// Une cuisson (degres Celsius, secondes du monde).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cuisson {
    pub sort: Id,
    /// En dessous de `bas`, rien ne se passe ; a `bon`, elle va a son pas ; au-dessus de `haut`, c'est brule.
    pub bas: f64,
    pub bon: f64,
    pub haut: f64,
    pub temps: f64,
}

/// Ce que devient `id` au four. Le bois et le charbon n'y cuisent pas : ils s'y jettent, et brulent.
pub fn de(id: Id) -> Option<Cuisson> {
    if crate::blocks::is_block_item(id) && crate::woods::is_log(id as B) {
        return None;
    }
    let sort = crate::craft::smelt(id)?;
    // La croute brunit vers cent cinquante degres, la viande est cuite a soixante a coeur, et tout noircit au-dela de trois cents ; une
    // feuille seche des soixante. Une brique veut le rouge cerise, neuf cents degres ; la terre prend des six cents, mais bien plus lentement.
    let (bas, bon, haut) = if it::meal(sort).is_some() {
        (90.0, 180.0, 320.0)
    } else if it::meal(id).is_some() || crate::dyes::dye_color(sort).is_some() || crate::blocks::is_block_item(id) && crate::woods::is_leaves(id as B) || matches!(sort, it::DRIED_TEA | it::NORI | it::URUSHI_RENGA) || id == crate::kaimen::NURE as Id {
        (45.0, 110.0, 240.0)
    } else {
        (600.0, 950.0, 1350.0)
    };
    Some(Cuisson { sort, bas, bon, haut, temps: crate::temps::cuisson(id) })
}
/// La cuisson d'une pile : une chute d'argile se cuit comme sa boule.
pub fn du(st: &crate::items::Stack) -> Option<Cuisson> {
    de(crate::sortes::chute(st).map_or(st.id, |c| c.0))
}
/// Ce que pese une pile (kg).
pub fn poids(st: &crate::items::Stack) -> f64 {
    crate::sortes::chute(st).map_or_else(|| st.n as f64 * crate::sortes::utile(st.id).unwrap_or(0.3), |c| c.1)
}
impl Cuisson {
    /// Ce que devient cette pile, cuite : autant d'objets, ou, d'une chute, ce qu'il en reste au kilo.
    pub fn cuite(&self, st: &crate::items::Stack) -> crate::items::Stack {
        use crate::items::Stack;
        use crate::sortes::{chute, en_chute, utile};
        let n = |id| utile(id).unwrap_or(0.3);
        chute(st).and_then(|(id, kg)| en_chute(self.sort, kg * n(self.sort) / n(id))).unwrap_or(Stack::new(self.sort, st.n))
    }
    /// La part de la cuisson que fait une seconde a cette temperature : zero trop froid, au plus deux fois son pas.
    pub fn allure(&self, t: f64) -> f64 {
        ((t - self.bas) / (self.bon - self.bas)).clamp(0.0, 2.0) / self.temps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_chose_a_sa_chaleur() {
        let v = de(it::RAW_MEAT).unwrap();
        assert_eq!((v.sort, v.allure(60.0)), (it::COOKED_MEAT, 0.0));
        assert!((v.allure(180.0) * v.temps - 1.0).abs() < 1e-9 && v.haut < 400.0);
        // Un feu de cuisine ne cuit pas une brique.
        let b = de(it::NENDO_BALL).unwrap();
        assert!(b.allure(300.0) == 0.0 && b.allure(950.0) > 0.0 && b.sort == it::KAWARA_HEN);
        assert_eq!(de(it::COAL), None);
        assert_eq!(de(crate::woods::log(0) as Id), None);
    }
}
