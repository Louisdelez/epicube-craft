//! Les schemas de tous les objets du jeu (docs/plan-fabrication.md) : chaque chose qui se fabrique se batit cube par cube, d'apres un
//! plan que l'on suit. Ils sont faits par `outils/fabrique` et ranges dans `data/schemas.bin` ; un ouvrage qui en a exactement la forme et
//! les matieres sort de l'atelier comme l'objet qu'il est.
use crate::items::{self, Id};
use crate::science::ouvrage::Ouvrage;
use crate::science::plan::Corps;
use crate::sortes::{self, Sorte};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock};

static DONNEES: &[u8] = include_bytes!("../data/schemas.bin");
/// La fabrique repart de ce qu'elle vient d'ecrire : un schema s'y pese avec le poids de ceux dont il est fait.
static GRAINE: OnceLock<Vec<u8>> = OnceLock::new();
pub fn semer(d: Vec<u8>) {
    let _ = GRAINE.set(d);
}
fn donnees() -> &'static [u8] {
    GRAINE.get().map_or(DONNEES, |g| g)
}
pub const MAGIE: &[u8; 8] = b"SCHEMA01";
/// Dans la bibliotheque, le numero du schema d'un objet du jeu est celui de l'objet, plus ceci : il ne quitte pas cette machine.
pub const DU_JEU: u64 = 1 << 40;

#[derive(Clone, Debug)]
pub struct Modele {
    pub id: Id,
    /// Combien d'objets donne un ouvrage.
    pub n: u8,
    pub empreinte: u64,
    /// Ce qui est plein, sans dire de quoi : ce que partagent les coffres de tous les bois.
    pub contour: u64,
    /// Le cote d'un cube (nm), ce que tient l'ouvrage, combien de cubes, combien d'etapes.
    pub pas: u32,
    pub dims: [u8; 3],
    pub cubes: u32,
    pub etapes: u8,
    /// Le rang de la machine la plus simple qui sait le faire.
    pub machine: u8,
    /// Ce qu'il pese (kg), et ce que chaque sorte y met.
    pub kg: f64,
    pub cout: Vec<(Sorte, f64)>,
    ecrit: Ecrit,
}
#[derive(Clone, Debug)]
enum Ecrit {
    Donnees(usize, usize),
    Mod(Arc<Vec<u8>>),
}

/// Ce que chaque cube d'un ouvrage est, sans son nom, ses etapes ni l'air autour : deux ouvrages de meme empreinte sont la meme chose.
pub fn empreinte(o: &Ouvrage) -> (u64, u64) {
    let Some((a, b)) = o.bornes() else { return (0, 0) };
    let mut h = [0xcbf2_9ce4_8422_2325u64; 2];
    let met = |h: &mut u64, x: u64| *h = (*h ^ x).wrapping_mul(0x0000_0100_0000_01b3).rotate_left(23);
    for x in std::iter::once(o.pas as u64).chain((0..3).map(|k| (b[k] - a[k]) as u64)) {
        met(&mut h[0], x);
        met(&mut h[1], x);
    }
    let corps: Vec<u64> = o.corps.iter().map(|c| 1 + (c.matiere as u64 | (c.forme as u64) << 8 | (c.mesure as u64) << 16 | (c.axe as u64) << 32)).collect();
    for y in a[1]..=b[1] {
        for z in a[2]..=b[2] {
            for x in a[0]..=b[0] {
                let c = o.cases[o.i([x, y, z])];
                met(&mut h[0], if c == 0 { 0 } else { corps[c as usize - 1] });
                met(&mut h[1], (c != 0) as u64);
            }
        }
    }
    (h[0].max(1), h[1].max(1))
}

/// Ecrit un catalogue : la table, puis les ouvrages, chacun compresse.
pub fn ecrire(l: &[(Modele, Vec<u8>)]) -> Vec<u8> {
    let mut t = Vec::new();
    t.extend(MAGIE);
    t.extend((l.len() as u32).to_le_bytes());
    let mut place = 0u32;
    for (m, o) in l {
        t.extend(m.id.to_le_bytes());
        t.push(m.n);
        t.extend(m.empreinte.to_le_bytes());
        t.extend(m.contour.to_le_bytes());
        t.extend(m.pas.to_le_bytes());
        t.extend(m.dims);
        t.extend(m.cubes.to_le_bytes());
        t.push(m.etapes);
        t.push(m.machine);
        t.extend((m.kg as f32).to_le_bytes());
        t.push(m.cout.len() as u8);
        for (s, kg) in &m.cout {
            t.push(s.m);
            t.extend(s.n.to_le_bytes());
            t.extend((*kg as f32).to_le_bytes());
        }
        t.extend(place.to_le_bytes());
        t.extend((o.len() as u32).to_le_bytes());
        place += o.len() as u32;
    }
    l.iter().for_each(|x| t.extend(&x.1));
    t
}
fn lire(d: &[u8]) -> Option<Vec<Modele>> {
    struct L<'a>(&'a [u8], usize);
    impl L<'_> {
        fn n<const N: usize>(&mut self) -> Option<[u8; N]> {
            let r = self.0.get(self.1..self.1 + N)?.try_into().ok()?;
            self.1 += N;
            Some(r)
        }
        fn u(&mut self) -> Option<u32> {
            self.n().map(u32::from_le_bytes)
        }
        fn f(&mut self) -> Option<f64> {
            // Un reel court relu tel qu'il s'ecrit : 0,25 reste 0,25.
            self.n().map(|x| f32::from_le_bytes(x).to_string().parse().unwrap())
        }
    }
    let mut l = L(d, 0);
    if l.n::<8>()? != *MAGIE {
        return None;
    }
    let combien = l.u()?;
    let mut v = Vec::with_capacity(combien as usize);
    for _ in 0..combien {
        let id = l.u()?;
        let [n] = l.n()?;
        let (empreinte, contour) = (u64::from_le_bytes(l.n()?), u64::from_le_bytes(l.n()?));
        let (pas, dims, cubes) = (l.u()?, l.n()?, l.u()?);
        let [etapes, machine] = l.n()?;
        let kg = l.f()?;
        let [k] = l.n()?;
        let cout = (0..k).map(|_| { let [m] = l.n()?; Some((Sorte { m, n: l.u()? }, l.f()?)) }).collect::<Option<Vec<_>>>()?;
        let (a, long) = (l.u()? as usize, l.u()? as usize);
        v.push(Modele { id, n, empreinte, contour, pas, dims, cubes, etapes, machine, kg, cout, ecrit: Ecrit::Donnees(a, long) });
    }
    let base = l.1;
    v.iter_mut().for_each(|m| if let Ecrit::Donnees(a, _) = &mut m.ecrit { *a += base });
    Some(v)
}

struct Catalogue {
    liste: Vec<&'static Modele>,
    par_id: HashMap<Id, usize>,
    par_empreinte: HashMap<u64, usize>,
    par_contour: HashMap<u64, Vec<usize>>,
}
impl Catalogue {
    fn de(liste: Vec<&'static Modele>) -> Catalogue {
        let mut c = Catalogue { par_id: HashMap::new(), par_empreinte: HashMap::new(), par_contour: HashMap::new(), liste };
        for (k, m) in c.liste.iter().enumerate() {
            c.par_id.insert(m.id, k);
            c.par_empreinte.entry(m.empreinte).or_insert(k);
            c.par_contour.entry(m.contour).or_default().push(k);
        }
        c
    }
}
fn du_jeu() -> &'static Catalogue {
    static T: OnceLock<Catalogue> = OnceLock::new();
    T.get_or_init(|| Catalogue::de(lire(donnees()).expect("data/schemas.bin").into_iter().map(|m| &*Box::leak(Box::new(m))).collect()))
}
/// Les seuls objets du jeu, sans ceux des mods : un schema ne change pas quand un mod arrive.
pub fn catalogue() -> &'static [&'static Modele] {
    &du_jeu().liste
}
static DES_MODS: RwLock<Option<Catalogue>> = RwLock::new(None);
fn des_mods<T>(f: impl FnOnce(&Catalogue) -> Option<T>) -> Option<T> {
    DES_MODS.read().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(f)
}

/// Tous les objets qui se fabriquent, ceux des mods apres ceux du jeu.
pub fn tous() -> Vec<&'static Modele> {
    let mut l = du_jeu().liste.clone();
    l.extend(des_mods(|c| Some(c.liste.clone())).unwrap_or_default());
    l
}
/// Le schema de cet objet.
pub fn de(id: Id) -> Option<&'static Modele> {
    let c = du_jeu();
    c.par_id.get(&id).map(|k| c.liste[*k]).or_else(|| des_mods(|c| c.par_id.get(&id).map(|k| c.liste[*k])))
}

impl Modele {
    pub fn nom(&self) -> String {
        items::name(self.id)
    }
    /// L'ouvrage, a batir cube par cube.
    pub fn ouvrage(&self) -> Ouvrage {
        let lu = match &self.ecrit {
            Ecrit::Donnees(a, n) => miniz_oxide::inflate::decompress_to_vec(&donnees()[*a..*a + *n]).ok().and_then(|v| Ouvrage::lire(&v)),
            Ecrit::Mod(v) => Ouvrage::lire(v),
        };
        let mut o = lu.unwrap_or_else(|| panic!("le schema de {} est abime", self.id));
        o.nom = self.nom().chars().take(crate::science::plan::NOM_MAX).collect();
        o
    }
    /// Sa plus grande longueur (m).
    pub fn grand(&self) -> f64 {
        self.dims.iter().copied().max().unwrap_or(1) as f64 * self.pas as f64 * 1e-9
    }
    /// Ce qu'il est, en une ligne : combien de cubes, de quel cote, quel poids.
    pub fn resume(&self) -> String {
        crate::usa::dits::dit("{} cubes de {}, {}", &[&self.cubes.to_string(), &crate::science::grandeur(self.pas as f64 * 1e-9, "m"), &crate::lots::kilos(self.kg)])
    }
    /// A-t-on dans ce sac de quoi en faire un ?
    pub fn faisable(&self, sac: &[Option<items::Stack>]) -> bool {
        let mut reste = sac.to_vec();
        sortes::payer(&mut reste, self.cout.clone()).is_ok()
    }
}

/// L'objet du jeu qu'est cet ouvrage, s'il en a la forme et les matieres : du meme bois, de n'importe quel bois si le schema le permet.
pub fn reconnaitre(o: &Ouvrage) -> Option<&'static Modele> {
    if let Some(m) = pigments_meles(o) {
        return reconnaitre(&m);
    }
    let (e, c) = empreinte(o);
    let cherche = |cat: &Catalogue| {
        if let Some(k) = cat.par_empreinte.get(&e) {
            return Some(cat.liste[*k]);
        }
        cat.par_contour.get(&c)?.iter().map(|k| cat.liste[*k]).filter(|m| m.pas == o.pas).find(|m| pareil(&m.ouvrage(), o))
    };
    cherche(du_jeu()).or_else(|| des_mods(cherche))
}
/// Un tas de pigments de plusieurs couleurs : le meme, de la couleur qu'ils font ensemble.
fn pigments_meles(o: &Ouvrage) -> Option<Ouvrage> {
    use crate::dyes::{dye, dye_color, melange, COUNT};
    let couleurs: Vec<u8> = o.corps.iter().map(|c| dye_color(sortes::nuance_de(c))).collect::<Option<_>>()?;
    if couleurs.windows(2).all(|c| c[0] == c[1]) {
        return None;
    }
    let mut part = [0.0; COUNT as usize];
    o.cases.iter().filter(|n| **n != 0).for_each(|n| part[couleurs[*n as usize - 1] as usize] += 1.0);
    let c = sortes::Sorte::de("pigment", dye(melange(&part)?)).corps();
    let mut m = o.clone();
    m.corps.iter_mut().for_each(|x| *x = Corps { taille: x.taille, ..c });
    Some(m)
}
/// Les memes cubes, chacun d'une matiere qui convient au schema.
fn pareil(schema: &Ouvrage, o: &Ouvrage) -> bool {
    let (Some((a, b)), Some((c, d))) = (schema.bornes(), o.bornes()) else { return false };
    if (0..3).any(|k| b[k] - a[k] != d[k] - c[k]) {
        return false;
    }
    let mut vus: HashMap<(u8, u8), bool> = HashMap::new();
    for y in 0..=b[1] - a[1] {
        for z in 0..=b[2] - a[2] {
            for x in 0..=b[0] - a[0] {
                let (p, q) = (schema.cases[schema.i([a[0] + x, a[1] + y, a[2] + z])], o.cases[o.i([c[0] + x, c[1] + y, c[2] + z])]);
                if (p == 0) != (q == 0) || p != 0 && !*vus.entry((p, q)).or_insert_with(|| convient(&schema.corps[p as usize - 1], &o.corps[q as usize - 1])) {
                    return false;
                }
            }
        }
    }
    true
}
/// Ce corps-la tient-il la place de celui que veut le schema ?
pub fn convient(voulu: &Corps, c: &Corps) -> bool {
    if voulu == c {
        return true;
    }
    let bois = |c: &Corps| matches!(c.m().mot, "pin" | "chene");
    (voulu.matiere == c.matiere || bois(voulu) && bois(c)) && voulu.forme == c.forme && voulu.taille == c.taille && match (sortes::nuance_de(voulu), sortes::nuance_de(c)) {
        _ if voulu.forme != crate::science::plan::Forme::Massif => voulu.mesure == c.mesure,
        (0, _) => true,
        (_, 0) => false,
        (n, m) => sortes::nuance(n, m) || crate::craft::is_family(m) && crate::craft::members(m).iter().all(|x| sortes::nuance(n, *x)),
    }
}

/// Le schema de cet objet demande-t-il de cette chose-la ?
pub fn demande(id: Id, chose: Id) -> bool {
    de(id).is_some_and(|m| m.cout.iter().any(|(s, _)| sortes::vaut(*s, &items::Stack::new(chose, 1)).is_some()))
}

/// Les objets du jeu que l'on sait faire de ces matieres-la, sans egard aux quantites ni aux machines.
pub fn faisables(tout: &std::collections::HashSet<Id>) -> Vec<Id> {
    let mut vus: HashMap<sortes::Sorte, bool> = HashMap::new();
    catalogue().iter().filter(|m| m.cout.iter().all(|(s, _)| *vus.entry(*s).or_insert_with(|| sortes::trouvable(*s, &|id| tout.contains(&id))))).map(|m| m.id).collect()
}

/// Un ouvrage, tel que le catalogue le range.
pub fn ranger(id: Id, n: u8, o: &Ouvrage) -> Modele {
    let (empreinte, contour) = empreinte(o);
    let cout = crate::ateliers::cout(o, 1);
    Modele {
        id, n, empreinte, contour,
        pas: o.pas,
        dims: o.bornes().map_or([1; 3], |(a, b)| std::array::from_fn(|k| (b[k] - a[k] + 1) as u8)),
        cubes: o.pleins() as u32,
        etapes: o.etapes.len() as u8,
        machine: crate::ateliers::pour(o).unwrap_or(0) as u8,
        kg: cout.iter().map(|x| x.1).sum(),
        cout,
        ecrit: Ecrit::Mod(Arc::new(o.ecrire())),
    }
}

/// Les fabrications que declarent les mods : leur grille devient un schema, un cube par ingredient.
pub fn apprendre_des_mods(l: &[crate::mods::RecipeDef]) {
    sortes::oublier();
    let mut liste = Vec::new();
    for r in l.iter().filter(|r| (1..=3).contains(&r.w) && (1..=3).contains(&r.h) && r.cells.len() == r.w as usize * r.h as usize && r.out != 0 && r.n > 0) {
        let mut o = Ouvrage::neuf(&items::name(r.out), crate::science::plan::PAS, [r.w as usize, r.h as usize, 1]);
        for (k, id) in r.cells.iter().enumerate().filter(|x| *x.1 != 0) {
            let p = [k % r.w as usize, r.h as usize - 1 - k / r.w as usize, 0];
            if let Some(n) = o.numero(Sorte::de("piece", *id).corps()) {
                let i = o.i(p);
                o.cases[i] = n;
            }
        }
        if !o.vide() {
            liste.push(&*Box::leak(Box::new(ranger(r.out, r.n, &o))));
        }
    }
    *DES_MODS.write().unwrap_or_else(|e| e.into_inner()) = (!liste.is_empty()).then(|| Catalogue::de(liste));
}

/// Un ouvrage, tel qu'il s'ecrit dans `data/schemas.bin`.
pub fn compresser(o: &Ouvrage) -> Vec<u8> {
    miniz_oxide::deflate::compress_to_vec(&o.ecrire(), 9)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{apport as ap, ateliers, blocks as bl};
    use std::collections::HashSet;

    /// Ce que la terre, les plantes et les betes donnent tel quel : ce que laisse un bloc que personne ne sait batir, une culture mure, et
    /// ce que l'on trouve bien qu'un schema sache aussi le tirer d'autre chose.
    fn cueilli() -> HashSet<Id> {
        use items::*;
        let mut l: HashSet<Id> = [STICK, STRING, FEATHER, LEATHER, DIAMOND, KOBAN, HACHIMITSU].into_iter().collect();
        l.extend(bl::all_ids().filter(|b| crate::woods::is_log(*b as bl::B)).map(|b| b as Id));
        let mut rng = crate::util::Rng::new(7);
        let seul = |b: bl::B| de(b as Id).is_none() || [bl::STONE, bl::KODAMA, ap::BOTTE_FOIN].contains(&b);
        for b in bl::all_ids().filter(|b| seul(*b)) {
            for m in 0..16 {
                for _ in 0..12 {
                    l.extend(items::drops_by(b, m, &mut rng, crate::ench::Ench::NONE, Some(items::tool_id(items::PICK, 3))).into_iter().map(|s| s.id));
                }
            }
        }
        l
    }

    /// En partant de ses mains et de ce qui se ramasse, tout finit par se batir : chaque schema a ses matieres, sa machine, et son feu.
    #[test]
    fn tout_se_construit() {
        let mut a: HashSet<Id> = crate::commands::all_items().into_iter().filter(|id| de(*id).is_none()).collect();
        // Ce qui n'existe que cuit attend un four.
        let cuit: Vec<(Id, Id)> = crate::commands::all_items().into_iter().filter_map(|id| Some((id, crate::craft::smelt(id)?))).collect();
        cuit.iter().for_each(|x| { a.remove(&x.1); });
        a.extend(cueilli());
        // Les metaux coulent d'un four en brique ou en pierre (`science::fluides`) : pas avant lui.
        let metaux: Vec<Id> = crate::pesee::METAUX.iter().map(|x| x.0).chain([items::TAMAHAGANE]).collect();
        metaux.iter().for_each(|m| { a.remove(m); });
        loop {
            let avant = a.len();
            let four = a.contains(&(bl::FURNACE as Id));
            // Un alliage se coule de ses metaux (`science::alliage`).
            let paye = |a: &HashSet<Id>, s: &sortes::Sorte| sortes::trouvable(*s, &|id| a.contains(&id)) || four && s.n == 0 && crate::science::alliage(s.m).is_some();
            if four {
                a.extend(cuit.iter().filter(|x| a.contains(&x.0)).map(|x| x.1).collect::<Vec<_>>());
                a.extend(&metaux);
            }
            let faits: Vec<Id> = catalogue().iter().filter(|m| !a.contains(&m.id)).filter(|m| {
                let b = ateliers::MACHINES[m.machine as usize].bloc;
                (b == ateliers::SANS_BLOC || a.contains(&(b as Id))) && (b != bl::KAJIBA || four) && m.cout.iter().all(|(s, _)| paye(&a, s))
            }).map(|m| m.id).collect();
            a.extend(faits);
            if a.len() == avant {
                break;
            }
        }
        let dur: Vec<String> = catalogue().iter().filter(|m| !a.contains(&m.id)).map(|m| {
            let manque: Vec<String> = m.cout.iter().filter(|(s, _)| !sortes::trouvable(*s, &|id| a.contains(&id))).map(|x| x.0.nom()).collect();
            format!("{} ({}) : {}", m.nom(), ateliers::MACHINES[m.machine as usize].nom, manque.join(", "))
        }).collect();
        assert!(dur.is_empty(), "{} sans chemin :\n{}", dur.len(), dur.join("\n"));
    }

    /// Le prix ecrit dans les donnees est celui que l'on paierait a l'atelier, et la machine ecrite est la plus simple qui convient.
    #[test]
    fn les_prix_ecrits_sont_les_vrais() {
        let l = catalogue();
        let faux: Vec<String> = std::thread::scope(|s| {
            let h: Vec<_> = (0..6).map(|k| s.spawn(move || {
                l.iter().skip(k).step_by(6).filter_map(|m| {
                    let v = ranger(m.id, m.n, &m.ouvrage());
                    let pareil = v.cout.len() == m.cout.len() && v.cout.iter().all(|(s, kg)| m.cout.iter().any(|(t, k)| s == t && (kg - k).abs() < 1e-3 * kg.max(1e-3)));
                    (!pareil || v.machine != m.machine || v.empreinte != m.empreinte).then(|| format!("{} : {} et {}", m.nom(), ateliers::MACHINES[m.machine as usize].nom, ateliers::MACHINES[v.machine as usize].nom))
                }).collect::<Vec<_>>()
            })).collect();
            h.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        assert!(faux.is_empty(), "{} schemas a refaire (shared/examples/fabrique) :\n{}", faux.len(), faux[..faux.len().min(20)].join("\n"));
    }
}
