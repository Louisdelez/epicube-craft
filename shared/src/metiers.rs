//! Les metiers de tous les pays (lots F2 et F4 du plan de la Suisse). Ceux du Japon sont dans `trade` ; chaque autre pays
//! apporte sa table (`terre::Nation::metiers`), sa monnaie et les noms de ses cinq niveaux. Dans les offres, « koban »
//! veut dire la monnaie du metier : `trade::roll_en` paie en monnaie du pays.
use crate::blocks::B;
use crate::items::Id;
use crate::terre::{Nation, Table, Terre};
use crate::trade::{Deal, Metier};
use std::sync::OnceLock;

/// Un metier d'un pays.
pub struct Fiche {
    pub nom: &'static str,
    pub poste: B,
    /// L'allure du tsukimono qu'il devient (voir `trade::look`).
    pub allure: u8,
    /// Ce qu'il offre au heros du village.
    pub cadeaux: &'static [Id],
    /// Son tablier ou son gilet, et le ruban de son chapeau.
    pub tenue: [[u8; 3]; 2],
    pub offres: fn(u8) -> Vec<Deal>,
}

fn table() -> &'static Table<Fiche> {
    static T: OnceLock<Table<Fiche>> = OnceLock::new();
    T.get_or_init(|| Table::de(|n| n.metiers))
}

#[inline]
pub fn fiche(p: Metier) -> Option<&'static Fiche> {
    table().ligne(p)
}

/// Le pays de ce metier ; None : le Japon, ou rien.
pub fn nation(p: Metier) -> Option<&'static Nation> {
    table().nation(p)
}

/// Les metiers de tous les pays, sauf ceux du Japon.
pub fn tous() -> impl Iterator<Item = Metier> {
    table().numeros()
}

/// Ceux de ce pays, dans l'ordre de sa table.
pub fn de(terre: Terre) -> impl Iterator<Item = Metier> {
    tous().filter(move |p| nation(*p).is_some_and(|n| n.terre == terre))
}

/// Le metier de ce poste.
pub fn du_poste(b: B) -> Option<Metier> {
    tous().find(|p| fiche(*p).is_some_and(|f| f.poste == b))
}

/// Le change que tient un marchand : la monnaie d'un autre pays contre la sienne, un pour un dans les deux sens, au meme
/// prix pour tout le monde. Sans perte, aucune boucle ne rapporte, si nombreux que soient les pays.
pub fn change(autre: Id) -> [Deal; 2] {
    use crate::trade::Gen::*;
    let d = |gen| Deal { gen, uses: 64, xp: 1, mult: 0.0 };
    [d(Pay(autre, 1, 1)), d(Sell(1, autre, 1))]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terre::{JAPON, NATIONS};
    use crate::trade::{self as t, Gen::*, Offer};
    use std::collections::HashMap;

    /// Ce que proposent ces metiers, a leur meilleur prix, payes dans la monnaie `argent`.
    fn offres(metiers: impl Iterator<Item = Metier>, argent: Id) -> Vec<Offer> {
        metiers.flat_map(|p| (1..=5).flat_map(move |n| t::deals(p, n))).flat_map(|x| (0..80u64).map(move |g| t::roll_en(&x, g * 104_729, argent))).collect()
    }

    /// Le cout le plus bas de chaque chose, achetee, taillee ou cuite ; puis ce que gagne la meilleure revente. Toutes
    /// les monnaies y valent un : un change qui rendrait plus qu'il ne prend se voit comme le reste.
    fn gains(offres: &[Offer], monnaies: &[Id]) -> HashMap<Id, f64> {
        let argent = |id: Id| monnaies.contains(&id);
        let mut cout: HashMap<Id, f64> = monnaies.iter().map(|m| (*m, 1.0)).collect();
        loop {
            let mut change = false;
            let mut mettre = |c: &mut HashMap<Id, f64>, id: Id, v: f64| {
                if !argent(id) && c.get(&id).is_none_or(|x| v < x - 1e-9) {
                    c.insert(id, v);
                    change = true;
                }
            };
            for o in offres {
                let prix = cout.get(&o.cost.id).map(|x| x * o.cost.n as f64).zip(o.cost2.map_or(Some(0.0), |c| cout.get(&c.id).map(|x| x * c.n as f64)));
                if let Some((a, b)) = prix {
                    mettre(&mut cout, o.out.id, (a + b) / o.out.n as f64);
                }
            }
            // Bati a l'atelier : chaque matiere au kilo, de l'objet qui la donne au meilleur prix.
            let mut au_kilo: HashMap<crate::sortes::Sorte, Option<f64>> = HashMap::new();
            for m in crate::modeles::catalogue() {
                let mut un_kilo = |s: crate::sortes::Sorte| *au_kilo.entry(s).or_insert_with(|| crate::sortes::fournisseurs(s).iter().filter_map(|(id, un)| Some(cout.get(id)? / un)).min_by(f64::total_cmp));
                // Un pigment se mele aussi de deux autres.
                let mut prix = |s: crate::sortes::Sorte| -> Option<f64> {
                    use crate::dyes::{dye, dye_color, parts, COUNT};
                    let mut melanges: Vec<f64> = dye_color(s.n).map_or(Vec::new(), parts).iter().filter_map(|p| (0..COUNT).filter(|k| p[*k as usize] > 0.0).map(|k| Some(p[k as usize] * un_kilo(crate::sortes::Sorte { n: dye(k), ..s })?)).sum()).collect();
                    melanges.extend(un_kilo(s));
                    melanges.into_iter().min_by(f64::total_cmp)
                };
                let total: Option<f64> = m.cout.iter().map(|(s, kg)| Some(prix(*s)? * kg)).sum();
                if let Some(total) = total {
                    mettre(&mut cout, m.id, total / m.n as f64);
                }
            }
            for (id, v) in cout.clone() {
                if let Some(x) = crate::craft::smelt(id) {
                    mettre(&mut cout, x, v);
                }
            }
            if !change {
                break;
            }
        }
        let mut g: HashMap<Id, f64> = HashMap::new();
        for o in offres.iter().filter(|o| argent(o.out.id)) {
            if let Some(c) = cout.get(&o.cost.id) {
                let gain = o.out.n as f64 - c * o.cost.n as f64;
                if gain > 1e-9 {
                    let x = g.entry(o.cost.id).or_default();
                    *x = x.max(gain);
                }
            }
        }
        g
    }

    fn noms(g: &HashMap<Id, f64>) -> Vec<(String, f64)> {
        g.iter().map(|(k, v)| (crate::items::name(*k), *v)).collect()
    }

    /// H5, F4 : acheter, tailler, cuire, changer et revendre ne rapporte jamais : ni dans un pays, ni de l'un a l'autre
    /// (on compare au Japon seul, dont les prix sont ceux de Minecraft). Avec les pays du jeu, et un de plus, invente
    /// ici, qui a sa monnaie a lui et le change de toutes les autres : trois monnaies au moins.
    #[test]
    fn aucun_echange_en_boucle_si_nombreux_que_soient_les_pays() {
        // Une chose sans recette ni prix : la monnaie du pays invente.
        const FRANC: Id = crate::mods::FIRST_ITEM;
        assert_eq!(crate::items::max_stack(FRANC), 64);
        let mut monnaies: Vec<Id> = NATIONS.iter().map(|n| n.monnaie).chain([FRANC]).collect();
        monnaies.sort_unstable();
        monnaies.dedup();
        assert!(monnaies.len() >= 3);

        let mut tout = offres(t::ARMORER..=t::WEAPONSMITH, crate::items::KOBAN);
        let deja = gains(&tout, &monnaies);
        for n in NATIONS.iter().filter(|n| n.terre != JAPON) {
            let ici = offres(de(n.terre), n.monnaie);
            assert!(gains(&ici, &monnaies).is_empty(), "{} : {:?}", n.nom, noms(&gains(&ici, &monnaies)));
            tout.extend(ici);
        }
        // Le pays invente vend et achete ce que vendent et achetent tous les autres, dans sa monnaie.
        tout.extend(offres((t::ARMORER..=t::WEAPONSMITH).chain(tous()), FRANC));
        for m in monnaies.iter().filter(|m| **m != FRANC) {
            tout.extend(change(*m).iter().map(|d| t::roll_en(d, 1, FRANC)));
        }
        let mut neufs = gains(&tout, &monnaies);
        neufs.retain(|k, v| deja.get(k).is_none_or(|d| *v > d + 1e-9));
        assert!(neufs.is_empty() && deja.is_empty(), "{:?} ; {:?}", noms(&neufs), noms(&deja));

        // Et l'essai voit bien une boucle : du pain moitie moins cher que ce qu'un autre en donnerait, ou un change qui
        // rend deux francs pour un koban.
        let d = |gen| Deal { gen, uses: 12, xp: 1, mult: 0.0 };
        for (faux, quoi) in [(Buy(crate::apport::PAIN, 3), crate::apport::PAIN), (Pay(crate::items::KOBAN, 1, 2), crate::items::KOBAN)] {
            let mut avec = tout.clone();
            avec.push(t::roll_en(&d(faux), 1, FRANC));
            assert!(gains(&avec, &monnaies).contains_key(&quoi), "{}", crate::items::name(quoi));
        }
    }

    /// Chaque pays a sa monnaie, et cinq niveaux qui ont leur nom.
    #[test]
    fn chaque_pays_paie_dans_sa_monnaie() {
        for p in tous() {
            let n = nation(p).unwrap();
            assert_eq!(t::monnaie(p), n.monnaie);
            assert!(n.niveaux.iter().all(|x| !x.is_empty()));
        }
        assert_eq!(t::monnaie(t::ARMORER), crate::items::KOBAN);
    }
}
