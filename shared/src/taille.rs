//! La vraie taille de chaque chose (docs/plan-postes.md) : la boite ou elle tient, en metres, une fois demontee du monde. Un ouvrage a celle
//! de son schema, un bloc brut celle qu'il a pose, une matiere celle que lui donnent son poids et sa densite. Rien ne retrecit : ni dans un
//! coffre, ni dans une malle.
use crate::apport as ap;
use crate::blocks::{self as bl, Shape, B};
use crate::items::{self as it, Id, Stack};
use ::science::matieres::matiere;
use ::science::substances::SUBSTANCES;
use std::collections::HashMap;
use std::sync::RwLock;

/// Ce dont on ne sait rien : ni tout a fait de l'eau, ni tout a fait du vide (kg/m3).
const VIVANT: f64 = 700.0;
/// Des morceaux jetes les uns sur les autres laissent de l'air entre eux.
const TAS: f64 = 1.35;

const FROMAGE: [f64; 3] = [0.15, 0.15, 0.06];

/// Une masse ramassee : un peu plus longue que large, un peu plus large que haute.
fn motte(v: f64) -> [f64; 3] {
    let a = v.max(1e-9).cbrt();
    [1.25 * a, a, 0.8 * a]
}
fn volume(de: &[(u8, f64)]) -> f64 {
    de.iter().map(|(k, x)| x / SUBSTANCES[*k as usize].densite.max(50.0)).sum::<f64>()
}
/// Ce que pese un metre cube de cet objet, plein, quand sa fiche ne dit pas de quoi il est fait (kg/m3) : sa matiere de l'atelier.
fn rho(id: Id) -> f64 {
    match id {
        ap::PHOSPHATE => 3150.0,
        ap::POTASSE => 1990.0,
        ap::BARYTINE => 4480.0,
        ap::TALC => 2750.0,
        ap::AMIANTE => 2550.0,
        ap::ZIRCON => 4650.0,
        ap::BORAX => 1715.0,
        it::SNOWBALL => 500.0,
        // La chair d'une pomme est un quart d'air ; une racine n'en a pas, et coule.
        it::APPLE => 800.0,
        it::CARROT_ITEM | it::KABU_ITEM | ap::POMME_DE_TERRE | ap::PATATE_DOUCE | ap::TOPINAMBOUR_TUBERCULE | ap::BETTERAVE => 1080.0,
        _ => {
            let m = matiere(crate::sortes::matiere_de(id));
            match m.mot {
                "piece" => VIVANT,
                // Une mie est pleine d'air ; un grain, non : c'est le tas qui en a.
                "pate" => 350.0,
                "grain" => 1350.0,
                _ => m.densite,
            }
        }
    }
}
/// La place que prend un kilo de cet objet, sa seule matiere (m3) : ce que dit sa fiche ; pour le reste, ce dont on le batit, ou ce qu'il est.
fn au_kilo(id: Id, fond: u8) -> f64 {
    // Dix litres d'un mineral, cinq centimetres d'un element : leur poids le dit deja.
    let Some(f) = crate::pesee::fiche(id).filter(|f| f.kg > 0.0) else { return 1.0 / rho(id) };
    if id >= ap::ELEMENTS {
        return if id >= ap::MINERAUX { 0.01 } else { crate::pesee::LINGOT } / f.kg;
    }
    let reste = (f.kg - f.de.iter().map(|x| x.1).sum::<f64>()).max(0.0);
    if reste > 0.02 * f.kg {
        if let Some(m) = crate::modeles::de(id).filter(|m| fond > 0 && m.cout.iter().any(|x| x.1 > 0.0)) {
            let un = |s: &crate::sortes::Sorte| match s.n {
                0 => 1.0 / s.matiere().densite.max(50.0),
                n if crate::craft::is_family(n) => crate::craft::members(n).first().map_or(1.0 / VIVANT, |x| au_kilo(*x, fond - 1)),
                n => au_kilo(n, fond - 1),
            };
            return m.cout.iter().map(|(s, kg)| kg * un(s)).sum::<f64>() / m.cout.iter().map(|x| x.1).sum::<f64>();
        }
    }
    (volume(&f.de) + reste / rho(id)) / f.kg
}
/// Du vrac (un lot, une chute) : la place qu'il prend, tasse comme il se tasse (m3).
pub fn vrac(st: &Stack) -> Option<f64> {
    if st.id == ap::LOT && crate::lots::masse(st.art) > 0.0 {
        let kg = crate::lots::masse(st.art);
        let c = crate::lots::compo(st.art);
        return Some(TAS * c.map_or(kg / 2000.0, |c| volume(&c.iter().map(|x| (x.0, x.1 * kg)).collect::<Vec<_>>())));
    }
    // Ce qui reste d'un objet en a la matiere.
    let (de, kg) = crate::sortes::chute(st)?;
    let f = crate::pesee::fiche(de);
    let connu = f.map_or(0.0, |f| f.de.iter().map(|x| x.1).sum::<f64>());
    // La terre, le sable, le bois plein : un metre cube fait le poids de leur bloc. (La laine, les feuilles se tassent, elles.)
    if let Some(f) = f.filter(|f| f.kg > 400.0 && connu < f.kg * 0.5 && bl::is_block_item(de) && bl::opaque(de as bl::B)) {
        return Some(TAS * kg / f.kg);
    }
    Some(TAS * kg * au_kilo(de, 3))
}
/// La place que prend la seule matiere d'une unite, sans l'air qu'elle enferme (m3) : elle dit s'il flotte.
pub fn plein(st: &Stack) -> f64 {
    if let Some(v) = vrac(st) {
        return v / TAS;
    }
    let un = Stack { n: 1, ..*st };
    let kg = crate::pesee::kilos(&un).max(1e-6);
    // Un seau plein vaut le fer du seau, et les dix litres qu'il tient.
    if crate::craft::remainder(st.id) == Some(it::BUCKET) {
        return 0.01 + 2.9 / 7874.0;
    }
    kg * au_kilo(st.id, 3)
}
/// Du plus long au plus mince.
fn range(mut d: [f64; 3]) -> [f64; 3] {
    d.sort_by(|a, b| b.total_cmp(a));
    d.map(|x| x.clamp(1e-3, 8.0))
}

/// Un bloc qu'aucun schema ne batit, tel qu'on le deterre ou qu'on le cueille.
fn du_bloc(b: B) -> [f64; 3] {
    match bl::shape(b) {
        _ if crate::suisse::fromage::est_meule(b) => FROMAGE,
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
        _ if crate::ema::kind_of(id).is_some() => [0.15, 0.10, 0.008],
        it::POTION | it::SPLASH_POTION | it::LINGERING_POTION | it::XP_BOTTLE | it::RYUJIN_BREATH | it::OMINOUS_BOTTLE => d_un(it::TOKKURI),
        it::WRITTEN_BOOK | crate::kaseki::DENSHO => d_un(it::BOOK),
        it::EZU => d_un(it::EZU_SHIRO),
        crate::meirei::GURUMA => d_un(it::CART),
        crate::meirei::SHIRABE_BO => d_un(it::STICK),
        it::MAKIMONO => [0.30, 0.05, 0.05],
        it::USAGI_FOOT => [0.10, 0.035, 0.03],
        crate::shiren::KAGI | crate::shiren::KAGI_MAGA => [0.10, 0.035, 0.008],
        it::OMAMORI => [0.08, 0.045, 0.01],
        it::HORAGAI => [0.35, 0.18, 0.15],
        it::KAMA_E => [0.45, 0.035, 0.03],
        it::HANABI => [0.45, 0.05, 0.05],
        ap::BILLET | ap::BILLET_MONTAGNE => [0.10, 0.05, 0.001],
        ap::PLAN_TELEGRAPHE => [0.35, 0.05, 0.05],
        ap::SONNETTE => [0.06, 0.015, 0.012],
        ap::SARMENT => [0.60, 0.02, 0.02],
        ap::LASSO_PECOS => d_un(ap::LASSO),
        ap::BESACE_JOHNNY => [0.38, 0.32, 0.08],
        ap::FER_BALEINE => [0.75, 0.14, 0.03],
        ap::CHAUDRON_EMIGRANT => [0.36, 0.36, 0.28],
        ap::MONTRE_TRAITE => d_un(ap::MONTRE_POCHE),
        ap::ARBALETE_TELL => [0.85, 0.65, 0.10],
        ap::CORNE_ROLLIBOCK => [0.50, 0.12, 0.09],
        ap::CLEF_HORLOGER => [0.07, 0.03, 0.006],
        // Une darne, une cuisse, une tranche : de la chair se pose a plat.
        it::RAW_SAKE | it::COOKED_FISH | it::COOKED_SABA => [0.20, 0.08, 0.02],
        it::RAW_USAGI | it::COOKED_USAGI => [0.18, 0.08, 0.025],
        it::YAKITORI => [0.20, 0.04, 0.04],
        it::TAMAGOYAKI => [0.10, 0.035, 0.018],
        ap::MAIS_GRILLE => [0.20, 0.06, 0.06],
        ap::PATATE_DOUCE | ap::PATATE_DOUCE_ROTIE => [0.15, 0.06, 0.055],
        ap::SAUCISSE => [0.20, 0.045, 0.04],
        it::KABU_ITEM => [0.10, 0.08, 0.08],
        // Des graines, de la farine : une poignee en tas, quoi que l'image en dise.
        it::KABOCHA_SEEDS | it::SUIKA_SEEDS | ap::GRAINS_MAIS | ap::GRAINES_COURGE | ap::FARINE => motte(kg * au_kilo(id, 3) * TAS),
        it::STRING => [0.10, 0.10, 0.06],
        it::FEATHER => [0.25, 0.05, 0.01],
        it::LEATHER | it::USAGI_HIDE | ap::CUIR_BISON => [0.50, 0.40, 0.03],
        it::BONE => [0.42, 0.07, 0.06],
        it::WHEAT_ITEM | ap::GERBE_BLE => [0.80, 0.14, 0.14],
        // Elle se roule d'elle-meme.
        ap::ECORCE_BOULEAU => [1.0, 0.16, 0.16],
        it::RAW_FISH => [0.32, 0.10, 0.05],
        ap::COMPOST_MUR => [0.34, 0.27, 0.13],
        it::YARI => [1.80, 0.12, 0.04],
        ap::MARTEAU_HENRY => [0.90, 0.20, 0.08],
        ap::HACHE_BUNYAN => [0.95, 0.32, 0.05],
        it::HAGOROMO => [0.60, 0.40, 0.10],
        it::ARROW | it::TIPPED_ARROW | it::HOTARU_YA => [0.80, 0.03, 0.03],
        // Un caparacon plie, une armure d'omugai.
        _ if it::bajo(id).is_some() || it::omugai_yoroi(id).is_some() => [0.80, 0.45, 0.12],
        _ if it::armor(id).is_some() => return None,
        it::CARROT_ITEM => [0.24, 0.06, 0.05],
        ap::POIREAU => [0.45, 0.04, 0.04],
        ap::EPI_MAIS => [0.20, 0.06, 0.06],
        // Un fromage d'un kilo, rond comme une assiette a dessert.
        ap::PATE_MOLLE_JEUNE | ap::PATE_MOLLE_MI_VIEILLE | ap::PATE_MOLLE_VIEILLE | ap::RACLER_JEUNE | ap::RACLER_MI_VIEUX | ap::RACLER_VIEUX => FROMAGE,
        ap::ALPAGE_JEUNE | ap::ALPAGE_MI_VIEILLE | ap::ALPAGE_VIEILLE => FROMAGE,
        // Dix litres, pleins ou vides.
        _ if id == it::BUCKET || crate::craft::remainder(id) == Some(it::BUCKET) => [0.30, 0.28, 0.28],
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
        // Une seule chose, entiere, et ce dont on l'enduit : elle a toujours sa taille.
        if let [(s, kg)] = m.cout.iter().filter(|x| !x.0.couche()).collect::<Vec<_>>()[..] {
            if s.entiere() && s.n != id && crate::sortes::utile(s.n).is_some_and(|un| *kg < 1.5 * un) {
                return d_un(s.n);
            }
        }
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
    // Des kilos de vrac, une poignee de grains : de l'air entre les morceaux. Un mineral, lui, est d'un seul bloc.
    let vrac = id < ap::ELEMENTS && (f.kg > 5.0 || matiere(crate::sortes::matiere_de(id)).mot == "grain");
    motte(f.kg * au_kilo(id, 3) * if vrac { TAS } else { 1.0 })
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
/// Tant d'unites de cette chose font-elles encore un seul petit tas, par terre ?
pub fn ensemble(st: &Stack, n: usize) -> bool {
    n <= 1 || litres(&Stack { n: 1, ..*st }) * n as f64 <= 250.0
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

    /// Toute la table, pour la relire : numero, nom, poids, boite, densite de la matiere, d'ou vient sa taille.
    #[test]
    #[ignore]
    fn voir_la_table() {
        for id in crate::commands::du_jeu() {
            let st = Stack::new(id, 1);
            let (b, kg) = (boite(&st), crate::pesee::kilos(&st));
            let d_ou = if bl::is_block_item(id) { "bloc" } else { "objet" };
            let forme = if bl::is_block_item(id) { format!("{:?}", bl::shape(id as B)) } else { String::new() };
            println!("TABLE\t{id}\t{}\t{kg:.4}\t{:.3}\t{:.3}\t{:.3}\t{:.0}\t{d_ou}\t{}\t{}\t{forme}", it::name(id), b[0], b[1], b[2], kg / plein(&st).max(1e-9), crate::modeles::de(id).is_some(), crate::portage::lourd(&st));
        }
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
