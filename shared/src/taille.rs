//! La vraie taille de chaque chose (docs/plan-postes.md) : la boite ou elle tient, en metres, une fois demontee du monde. Un ouvrage a celle
//! de son schema, un bloc brut celle qu'il a pose, une matiere celle que lui donnent son poids et sa densite. Rien ne retrecit : ni dans un
//! coffre, ni dans une malle.
use crate::apport as ap;
use crate::blocks::{self as bl, Shape, B};
use crate::items::{self as it, Id, Stack};
use ::science::substances::SUBSTANCES;
use std::collections::HashMap;
use std::sync::RwLock;

/// Ce qui pousse, ce qui se mange, le cuir et la plume : ni tout a fait de l'eau, ni tout a fait du vide (kg/m3).
const VIVANT: f64 = 700.0;
/// Des morceaux jetes les uns sur les autres laissent de l'air entre eux.
const TAS: f64 = 1.35;

/// Une masse ramassee : un peu plus longue que large, un peu plus large que haute.
fn motte(v: f64) -> [f64; 3] {
    let a = v.max(1e-9).cbrt();
    [1.25 * a, a, 0.8 * a]
}
fn volume(de: &[(u8, f64)], reste: f64) -> f64 {
    de.iter().map(|(k, x)| x / SUBSTANCES[*k as usize].densite.max(50.0)).sum::<f64>() + reste / VIVANT
}
/// Du vrac (un lot, une chute) : la place qu'il prend, tasse comme il se tasse (m3).
pub fn vrac(st: &Stack) -> Option<f64> {
    if st.id == ap::LOT && crate::lots::masse(st.art) > 0.0 {
        let kg = crate::lots::masse(st.art);
        let c = crate::lots::compo(st.art);
        return Some(TAS * c.map_or(kg / 2000.0, |c| volume(&c.iter().map(|x| (x.0, x.1 * kg)).collect::<Vec<_>>(), 0.0)));
    }
    // Ce qui reste d'un objet en a la matiere.
    let (de, kg) = crate::sortes::chute(st)?;
    let f = crate::pesee::fiche(de);
    let connu = f.map_or(0.0, |f| f.de.iter().map(|x| x.1).sum::<f64>());
    // La terre, le sable, le bois plein : un metre cube fait le poids de leur bloc. (La laine, les feuilles se tassent, elles.)
    if let Some(f) = f.filter(|f| f.kg > 400.0 && connu < f.kg * 0.5 && bl::is_block_item(de) && bl::opaque(de as bl::B)) {
        return Some(TAS * kg / f.kg);
    }
    Some(TAS * f.filter(|f| f.kg > 0.0).map_or(kg / VIVANT, |f| volume(&f.de, (f.kg - connu).max(0.0)) * kg / f.kg))
}
/// Du plus long au plus mince.
fn range(mut d: [f64; 3]) -> [f64; 3] {
    d.sort_by(|a, b| b.total_cmp(a));
    d.map(|x| x.clamp(1e-3, 8.0))
}

/// Un bloc qu'aucun schema ne batit, tel qu'on le deterre ou qu'on le cueille.
fn du_bloc(b: B) -> [f64; 3] {
    match bl::shape(b) {
        Shape::Cube | Shape::None => [1.0; 3],
        Shape::Fluid => [1.0; 3],
        Shape::Slab => [1.0, 1.0, 0.5],
        Shape::Door => [2.0, 1.0, 0.19],
        // Une plante arrachee : ses tiges se couchent.
        Shape::Cross | Shape::Bush | Shape::Leaf | Shape::Pod => [0.45, 0.18, 0.12],
        Shape::Flat | Shape::Vine => [0.60, 0.25, 0.08],
        Shape::Bamboo => [1.0, 0.10, 0.10],
        Shape::Candle => [0.18, 0.06, 0.06],
        // L'etoffe se roule ; la natte, pliee en deux, aussi ; le couchage se plie.
        Shape::Banner => [0.90, 0.10, 0.10],
        Shape::Mat | Shape::MossyMat => [0.64, 0.33, 0.33],
        Shape::Bed => [0.95, 0.60, 0.45],
        _ => {
            let l = bl::boxes(b, 0, false, |_, _| bl::AIR);
            if l.is_empty() {
                return [0.40, 0.30, 0.20];
            }
            let v = |k: usize| l.iter().map(|q| q[k + 3]).fold(f32::MIN, f32::max) - l.iter().map(|q| q[k]).fold(f32::MAX, f32::min);
            [v(0), v(1), v(2)].map(|x| (x as f64).clamp(0.02, 2.0))
        }
    }
}
/// Ce qui se range en rouleau.
pub fn roulee(id: Id) -> bool {
    bl::is_block_item(id) && matches!(bl::shape(id as B), Shape::Banner | Shape::Mat | Shape::MossyMat)
}
/// Ce que l'on ramasse et qui n'est pas une simple motte.
fn cueilli(id: Id, kg: f64) -> Option<[f64; 3]> {
    Some(match id {
        // Un sac plein a la taille de ce qu'il tient, et sa toile.
        _ if crate::kinchaku::is(id) && id != ap::ATLAS => crate::kinchaku::dedans(id).dims.map(|x| x + 0.04),
        it::STRING => [0.10, 0.10, 0.06],
        it::FEATHER => [0.25, 0.05, 0.01],
        it::LEATHER | it::USAGI_HIDE | ap::CUIR_BISON => [0.50, 0.40, 0.03],
        it::BONE => [0.42, 0.07, 0.06],
        it::WHEAT_ITEM | ap::GERBE_BLE => [0.80, 0.14, 0.14],
        it::RAW_FISH => [0.32, 0.10, 0.05],
        it::YARI => [1.80, 0.12, 0.04],
        ap::MARTEAU_HENRY => [0.90, 0.20, 0.08],
        ap::HACHE_BUNYAN => [0.95, 0.32, 0.05],
        it::HAGOROMO => [0.60, 0.40, 0.10],
        it::ARROW | it::TIPPED_ARROW | it::HOTARU_YA => [0.80, 0.03, 0.03],
        // Un caparacon plie, une armure d'omugai.
        _ if it::bajo(id).is_some() || it::omugai_yoroi(id).is_some() => [0.80, 0.45, 0.12],
        _ if it::armor(id).is_some() => return None,
        // Une poignee de graines.
        _ if it::name(id).starts_with("Graines") => motte(kg / VIVANT),
        // Dix litres, pleins ou vides.
        _ if it::name(id).starts_with("Seau") => [0.30, 0.28, 0.28],
        _ if crate::chikuonki::disc(id).is_some() => [0.30, 0.30, 0.004],
        _ if it::max_dur(id) > 0 && crate::modeles::de(id).is_none() => {
            // Un outil sans schema : long comme un avant-bras, plus long s'il est lourd.
            let l = (0.45 * (kg / 0.8).cbrt()).clamp(0.2, 1.6);
            [l, l * 0.35, l * 0.08]
        }
        _ => return None,
    })
}

/// Celle d'un objet du jeu, d'apres son numero.
fn d_un(id: Id) -> [f64; 3] {
    let bloc = bl::is_block_item(id);
    let schema = crate::modeles::de(id);
    if let Some(d) = cueilli(id, crate::pesee::fiche(id).map_or(0.25, |f| f.kg)).filter(|_| !bloc) {
        return d;
    }
    // L'etoffe et le couchage se plient, meme batis.
    let souple = bloc && matches!(bl::shape(id as B), Shape::Banner | Shape::Mat | Shape::MossyMat | Shape::Bed);
    if let Some(m) = schema.filter(|_| !souple) {
        let c = m.pas as f64 * 1e-9;
        let mut d = range(m.dims.map(|n| n as f64 * c));
        // Un ouvrage qui en donne plusieurs se partage, en tranches.
        let mut n = m.n.max(1) as f64;
        while n > 1.0 {
            let k = if d[0] > 2.0 * d[1] { 0 } else { (0..3).max_by(|a, b| d[*a].total_cmp(&d[*b])).unwrap_or(0) };
            let p = n.min((d[k] / d[2].max(1e-3)).round().clamp(2.0, 8.0));
            d[k] /= p;
            n /= p;
        }
        return d;
    }
    if bloc {
        return du_bloc(id as B);
    }
    let Some(f) = crate::pesee::fiche(id) else { return [0.20, 0.16, 0.12] };
    let connu: f64 = f.de.iter().map(|x| x.1).sum();
    motte(volume(&f.de, (f.kg - connu).max(0.0)) * if f.kg > 5.0 { TAS } else { 1.0 })
}

/// La boite ou tient une unite de cette chose (m) : du plus long au plus mince.
pub fn boite(st: &Stack) -> [f64; 3] {
    if let Some(v) = vrac(st) {
        return range(motte(v));
    }
    if let Some((_, d)) = (st.id == ap::PIECE as Id && st.art != 0).then(|| crate::science::pesee_de(st.art)).flatten() {
        return range(d.map(|x| x.max(0.001)));
    }
    if st.id == ap::OUVRAGE || crate::outils::dessine(st) {
        if let Some(o) = crate::ateliers::connu(st.art) {
            return range(crate::ateliers::taille(&o));
        }
    }
    static FAITES: RwLock<Option<HashMap<Id, [f64; 3]>>> = RwLock::new(None);
    if let Some(d) = FAITES.read().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(&st.id)) {
        return *d;
    }
    let d = range(d_un(st.id));
    // (Un mod peut encore dire son schema : on ne retient que ce qui est au jeu.)
    if crate::mods::with_item(st.id, |_| ()).is_none() {
        FAITES.write().unwrap_or_else(|e| e.into_inner()).get_or_insert_default().insert(st.id, d);
    }
    d
}
/// Ce que prend sa boite (litres).
pub fn litres(st: &Stack) -> f64 {
    vrac(st).unwrap_or_else(|| boite(st).iter().product::<f64>()) * 1e3
}
/// Une longueur, comme on la lit.
fn metres(x: f64) -> String {
    if x >= 0.995 { format!("{x:.2} m") } else if x >= 0.0995 { format!("{:.0} cm", x * 100.0) } else if x >= 0.0095 { format!("{:.1} cm", x * 100.0) } else { format!("{:.1} mm", x * 1000.0) }.replace('.', ",")
}
/// « 82 cm × 40 cm × 6,0 cm ».
pub fn dite(st: &Stack) -> String {
    boite(st).map(metres).join(" × ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(id: Id) -> [f64; 3] {
        boite(&Stack::new(id, 1))
    }

    /// Chaque chose du jeu a sa taille, qui va avec son poids : rien n'est plus lourd que de l'osmium, ni plus grand que ce que l'on bat.
    #[test]
    fn tout_a_sa_taille() {
        let mut fautes = Vec::new();
        for id in crate::commands::du_jeu() {
            let (t, kg) = (d(id), crate::pesee::fiche(id).unwrap().kg);
            let v: f64 = t.iter().product();
            if !(t[0] >= t[1] && t[1] >= t[2] && t[2] > 0.0 && t[0] <= 4.0) || kg / v > 23_000.0 {
                fautes.push(format!("{} ({id}) : {} pour {kg:.3} kg, {:.0} kg/m3", it::name(id), dite(&Stack::new(id, 1)), kg / v));
            }
        }
        println!("{}", fautes.join("\n"));
        assert!(fautes.is_empty(), "{} fautes", fautes.len());
        assert_eq!(d(bl::STONE as Id), [1.0; 3]);
        for (id, bas, haut) in [(it::IRON_INGOT, 0.04, 0.14), (it::tool_id(it::PICK, 2), 0.5, 1.2), (it::tool_id(it::SWORD, 2), 0.6, 1.3), (it::APPLE, 0.06, 0.14), (it::STICK, 0.2, 1.1), (it::BOOK, 0.15, 0.35)] {
            assert!((bas..haut).contains(&d(id)[0]), "{} : {}", it::name(id), dite(&Stack::new(id, 1)));
        }
    }

    #[test]
    #[ignore]
    fn ecrire_les_tailles() {
        for id in crate::commands::du_jeu() {
            println!("TAILLE {id};{};{};{:.3};{:.2};{}", it::name(id), dite(&Stack::new(id, 1)), crate::pesee::fiche(id).unwrap().kg, litres(&Stack::new(id, 1)), if crate::modeles::de(id).is_some() { "schema" } else if bl::is_block_item(id) { "bloc" } else { "brut" });
        }
    }
}
