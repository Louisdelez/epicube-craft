//! Ce que laisse une vraie bete, au poids. Rien ne nait de rien : un cerf rend vingt-quatre kilos de viande et un cuir, un lievre un kilo, un
//! bison plus qu'un homme n'en porte. Il faut une lame : a mains nues, on n'arrache que des lambeaux. Un petit pese le huitieme de sa mere, une
//! bete de ferme ce que l'eleveur en a fait (voir `etable`).
//!
//! Parts du poids vif : quarante pour cent de viande sans os (la moitie chez un porc, un lapin, un poisson), huit pour cent d'os que l'on
//! garde ; la peau suit la surface du corps, un metre carre pour soixante-dix kilos.
use crate::mobs::Mob;
use crate::*;
use shared::apport as ap;
use shared::items::{self, Id};
use shared::mobs as mk;
use shared::usa::dits::dit;

/// Les piles au plus d'une meme chose, et leur taille : d'une baleine, le reste va aux charognards.
const PILES: usize = 8;
const PILE: usize = 64;
/// Ce que l'on ne depece pas a mains nues (kg).
const A_MAINS_NUES: f64 = 5.0;

#[derive(PartialEq)]
enum Part {
    Viande(f64),
    Cuir,
    Fourrure,
    Plumes,
}

fn poisson(id: Id) -> bool {
    matches!(id, items::RAW_FISH | items::RAW_SAKE | ap::POISSON_CHAT | ap::ACHIGAN)
}

fn part(id: Id) -> Option<Part> {
    Some(match id {
        items::LEATHER | ap::CUIR_BISON => Part::Cuir,
        ap::FOURRURE | items::USAGI_HIDE => Part::Fourrure,
        items::FEATHER => Part::Plumes,
        ap::HOMARD_CRU | ap::CRABE_CRU => return None,
        ap::PORC_CRU | items::RAW_USAGI => Part::Viande(0.5),
        _ if poisson(id) => Part::Viande(0.5),
        items::RAW_BIRD | ap::DINDE_CRUE => Part::Viande(0.45),
        _ if items::meal(id).is_some() && shared::craft::smelt(id).is_some_and(|c| items::meal(c).is_some()) => Part::Viande(0.4),
        _ => return None,
    })
}

/// Ce que donne cette bete, sans dire combien : ce qu'en dit sa fiche ; celles du Japon, de leur genre.
fn donne(m: &Mob) -> Vec<(Id, u8, u8)> {
    if let Some(f) = shared::betes::fiche(m.skin) {
        return f.butin.to_vec();
    }
    let l: &[(Id, u8, u8)] = match m.kind {
        mk::COW | mk::KAMOSHIKA | mk::UMA | mk::ROBA | mk::RABA | mk::RAKUDA => &[(items::RAW_MEAT, 1, 3), (items::LEATHER, 0, 2)],
        mk::PIG => &[(items::RAW_MEAT, 1, 3)],
        mk::SHEEP => &[(blocks::WOOL as Id, 1, 1), (items::RAW_MUTTON, 1, 2)],
        mk::YAGI => &[(items::RAW_MUTTON, 1, 2), (items::LEATHER, 0, 1)],
        mk::CHICKEN => &[(items::RAW_BIRD, 1, 1), (items::FEATHER, 0, 2)],
        mk::USAGI => &[(items::RAW_USAGI, 0, 1), (items::USAGI_HIDE, 1, 1), (items::USAGI_FOOT, 0, 1)],
        mk::HIGUMA => &[(ap::GIBIER_CRU, 2, 4), (ap::FOURRURE, 1, 1)],
        mk::OKAMI | mk::KITSUNE | mk::YAMANEKO if !m.tame() => &[(ap::FOURRURE, 1, 1)],
        mk::SAKE => &[(items::RAW_SAKE, 1, 1)],
        _ => &[],
    };
    l.to_vec()
}

/// Ce que sait en tirer celui qui l'a tuee : tout avec un couteau de chasse, un peu moins avec une hache ou un sabre, presque rien sans lame.
fn adresse(c: &Client) -> f64 {
    let a = |oui: fn(Id) -> bool| c.inv.iter().chain([&c.offhand]).flatten().any(|s| oui(s.id));
    if c.mode == shared::rules::CREATIVE || a(|id| id == ap::COUTEAU) {
        1.0
    } else if a(items::lame) {
        0.8
    } else {
        0.2
    }
}

/// La depouille d'une vraie bete, et s'il a manque une lame pour la depecer ; rien si ce n'en est pas une, ou si elle ne laisse rien.
pub(crate) fn de(m: &mut Mob, c: &Client, rng: &mut Rng) -> Option<(Vec<Stack>, bool)> {
    let e = m.espece();
    // (Une creature de mod garde le butin que son mod a choisi ; ce qu'un gama avale est a lui.)
    let de_mod = shared::betes::fiche(m.skin).is_none() && shared::mods::with_mob(m.skin, |_| ()).is_some();
    let la = shared::masse::vraie(e) && !de_mod && m.gama.eaten_by.is_none();
    let l = if la { donne(m) } else { Vec::new() };
    if l.is_empty() {
        return None;
    }
    let ferme = m.ferme.as_deref().map(|q| (q.bete.espece().carcasse * 0.7, q.laine));
    let kg = kilos(m);
    let adresse = adresse(c);
    let ecorche = adresse > 0.5 || kg < A_MAINS_NUES;
    let peau = 0.06 * kg.powf(2.0 / 3.0);
    let mut v = Vec::new();
    let mut met = |id: Id, n: f64, rng: &mut Rng| {
        // (Une part d'unite : une fois sur tant.)
        let mut n = n.floor() as usize + rng.chance(n.fract()) as usize;
        for _ in 0..PILES {
            let k = n.min(PILE).min(items::max_stack(id) as usize);
            if k > 0 {
                v.push(Stack::new(id, k as u8));
            }
            n -= k;
        }
    };
    let (mut viande, mut corps) = (false, false);
    for (id, bas, haut) in l {
        match part(id) {
            // (Une seule viande par bete.)
            Some(Part::Viande(_)) if viande => {}
            Some(Part::Viande(x)) => {
                viande = true;
                corps |= !poisson(id);
                let n = kg * ferme.map_or(x, |f| f.0) * adresse / shared::pesee::kilos(&Stack::new(id, 1));
                let cuite = if m.fire > 0 { shared::craft::smelt(id).unwrap_or(id) } else { id };
                met(cuite, n, rng);
            }
            Some(Part::Cuir) => {
                corps = true;
                met(id, if ecorche { peau } else { 0.0 }, rng);
            }
            Some(Part::Fourrure) => {
                corps = true;
                met(id, if ecorche { peau.round().max(1.0) } else { 0.0 }, rng);
            }
            // Les pennes des ailes et de la queue ; celles d'un passereau ne servent a rien.
            Some(Part::Plumes) if kg > 0.4 => met(id, rng.range(18, 30) as f64, rng),
            _ => met(id, rng.range(bas as i32, haut as i32 + 1) as f64, rng),
        }
    }
    if corps && kg > 4.0 {
        met(items::BONE, kg * 0.08 * adresse / shared::pesee::kilos(&Stack::new(items::BONE, 1)), rng);
    }
    if let Some((_, laine)) = ferme {
        if laine >= 1.0 {
            met(m.fleece() as Id, laine, rng);
        }
    } else if m.shorn <= 0.0 && (m.skin == shared::usa::betes::MOUTON || shared::ferme::toison(m.skin).is_some()) {
        met(m.fleece() as Id, 1.0, rng);
    }
    // Le raton rend ce qu'il a vole, le renard ce qu'il tenait en gueule.
    v.extend(m.am.faune.vol.take());
    if m.kind == mk::KITSUNE {
        v.extend(m.hand.take());
    }
    Some((v, !ecorche))
}

/// Ce qu'elle pese (kg) : une bete de ferme, ce qu'elle a mange ; les autres, le poids de leur espece ; un petit, le huitieme.
pub(crate) fn kilos(m: &Mob) -> f64 {
    m.ferme.as_deref().map_or_else(|| shared::masse::poids(m.espece()) * if m.age < 0.0 { shared::masse::PETIT } else { 1.0 }, |q| q.bete.masse)
}

impl Server {
    pub(crate) fn il_faut_une_lame(&mut self, id: u32) {
        self.info(id, &dit("Sans lame, on n'en tire presque rien : il faut un couteau, une hache ou un sabre pour dépecer.", &[]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tuee(e: shared::mobs::Espece, age: f64, outil: Option<Id>) -> Vec<Stack> {
        let mut srv = Server::new(5, None);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, [0.5, 300.0, 0.5]);
        c.inv[7] = outil.map(|id| Stack::new(id, 1));
        srv.spawn_mob(e, glam::DVec3::new(2.5, 300.0, 2.5), age, 10.0);
        let mut m = srv.mobs.pop().unwrap();
        de(&mut m, &c, &mut Rng::new(11)).map_or(Vec::new(), |x| x.0)
    }
    fn kilos(l: &[Stack], id: Id) -> f64 {
        l.iter().filter(|s| s.id == id).map(|s| shared::pesee::kilos(s) * s.n as f64).sum()
    }

    /// Ce que l'on tire d'une bete suit son poids et ne le depasse jamais ; un bison nourrit un village, un lievre un homme.
    #[test]
    fn une_bete_laisse_ce_qu_elle_pese() {
        let couteau = Some(ap::COUTEAU);
        let cerf = tuee(mk::COW, 0.0, couteau);
        assert!((20.0..28.0).contains(&kilos(&cerf, items::RAW_MEAT)), "{cerf:?}");
        assert!(kilos(&cerf, items::BONE) > 3.0);
        let lievre = tuee(mk::USAGI, 0.0, couteau);
        assert!((0.9..1.6).contains(&kilos(&lievre, items::RAW_USAGI)) && lievre.iter().any(|s| s.id == items::USAGI_HIDE), "{lievre:?}");
        let bison = tuee(shared::usa::betes::BISON, 0.0, couteau);
        assert!(kilos(&bison, ap::BISON_CRU) > 100.0 && bison.iter().filter(|s| s.id == ap::BISON_CRU).count() <= PILES, "{bison:?}");
        assert!((3..=6).contains(&bison.iter().filter(|s| s.id == ap::CUIR_BISON).map(|s| s.n).sum::<u8>()), "{bison:?}");
        for e in shared::betes::toutes().filter(|e| shared::masse::vraie(*e) && !mk::vehicle(mk::base(*e))) {
            let l = tuee(e, 0.0, couteau);
            let kg: f64 = l.iter().map(|s| shared::pesee::kilos(s) * s.n as f64).sum();
            assert!(kg <= shared::masse::poids(e) * 0.75 + 2.3, "{} : {kg:.2} kg pour {:.2}", mk::label(e), shared::masse::poids(e));
        }
    }

    /// Sans lame, presque rien, et pas de cuir ; un petit, le huitieme ; un etre de legende garde son butin a lui.
    #[test]
    fn il_faut_une_lame() {
        let viande = |l: &[Stack]| kilos(l, items::RAW_MEAT);
        let (sans, avec, sabre) = (tuee(mk::COW, 0.0, None), tuee(mk::COW, 0.0, Some(ap::COUTEAU)), tuee(mk::COW, 0.0, Some(items::tool_id(items::SWORD, 2))));
        assert!(viande(&sans) < 0.3 * viande(&avec) && !sans.iter().any(|s| s.id == items::LEATHER), "{sans:?}");
        assert!(viande(&sabre) > 0.7 * viande(&avec) && viande(&sabre) < viande(&avec));
        let faon = tuee(mk::COW, -600.0, Some(ap::COUTEAU));
        assert!((1.5..4.5).contains(&viande(&faon)), "{faon:?}");
        assert!(tuee(mk::ZOMBIE, 0.0, None).is_empty() && tuee(shared::usa::betes::JACKALOPE, 0.0, None).is_empty());
    }
}
