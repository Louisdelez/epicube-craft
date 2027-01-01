//! G7 cote client : les noms donnes (a l'enclume, la nafuda) et les contenus des kinchaku, que le serveur nous dit
//! sous leur cle (`ServerMsg::ItemName`, `ServerMsg::Bag`). Les cases de l'interface y lisent le nom d'un objet et
//! la barre d'une bourse.
use shared::items::{self, Stack};
use shared::kinchaku as kc;
use std::cell::RefCell;
use std::collections::HashMap;

#[derive(Default)]
struct Store {
    names: HashMap<u64, String>,
    bags: HashMap<u64, Vec<Stack>>,
}

thread_local! {
    static STORE: RefCell<Store> = RefCell::new(Store::default());
}

pub fn set_name(key: u64, name: String) {
    STORE.with(|s| s.borrow_mut().names.insert(key, name));
}

pub fn set_bag(key: u64, list: Vec<Stack>) {
    // Ce que tient un sac pese dans ce qui le range.
    shared::rangement::retenir(key, list.iter().copied());
    STORE.with(|s| s.borrow_mut().bags.insert(key, list));
}

/// Le nom donne a un objet, s'il en a un que l'on connait.
pub fn given(st: &Stack) -> Option<String> {
    (st.name != 0).then(|| STORE.with(|s| s.borrow().names.get(&st.name).cloned())).flatten()
}

/// G11 : les droits d'aventure d'un objet, s'il en porte que l'on connait (leur texte vient avec les noms).
pub fn rights(st: &Stack) -> Option<shared::aventure::Rights> {
    (st.rights != 0).then(|| STORE.with(|s| s.borrow().names.get(&st.rights).and_then(|t| shared::aventure::parse(t).ok()))).flatten()
}

/// Le nom qu'on lit sur un objet : son nom donne, sinon celui de son genre.
pub fn label(st: &Stack) -> String {
    given(st).or_else(|| (st.id == shared::apport::PIECE as items::Id || st.id == shared::apport::OUVRAGE || crate::pieces::dessine(st.id, st.art)).then(|| crate::pieces::nom(st.art).map(|n| crate::redire(n))).flatten()).or_else(|| (st.id == shared::apport::LOT).then(|| lot(st)).flatten()).or_else(|| morceaux(st)).or_else(|| profile(st).and_then(|t| shared::dokuro::profile_label(&t))).unwrap_or_else(|| items::label(st))
}

/// Une chute de l'atelier, ou une charge prise a un tas : de quoi, et ses kilos.
fn morceaux(st: &Stack) -> Option<String> {
    let (id, kg) = shared::sortes::chute(st)?;
    let (de, _) = shared::portage::divise(st)?;
    let nom = if de.art != 0 || de.name != 0 { label(&de) } else { items::name(id).to_string() };
    let quoi = if shared::portage::lourd(&de) { "{} en morceaux, {}" } else { "Chute : {}, {}" };
    Some(crate::redire(shared::usa::dits::dit(quoi, &[&nom, &shared::lots::kilos(kg)])))
}
/// Un lot de matiere : ce qu'il est, et ses kilos.
fn lot(st: &Stack) -> Option<String> {
    let c = shared::lots::compo(st.art)?;
    Some(format!("{} · {}", crate::redire(shared::lots::nommer(&c)), shared::lots::kilos(shared::lots::masse(st.art))))
}
/// De quoi un lot est fait, et ce que contient un minerai.
pub fn matiere_lines(st: &Stack) -> Vec<String> {
    let lignes = |c: &shared::lots::Compo| shared::lots::lignes(c).into_iter().map(|(nom, reste)| format!("  {} {reste}", crate::redire(nom))).collect();
    if st.id == shared::apport::LOT {
        return shared::lots::compo(st.art).map_or(Vec::new(), |c| lignes(&c));
    }
    // Les choses des contes ne se pesent pas ; une charge dit deja ses kilos dans son nom.
    if shared::fictif::chose(st.id) || st.id == shared::apport::CHUTE {
        return Vec::new();
    }
    let Some(f) = shared::pesee::fiche(st.id) else { return Vec::new() };
    let mut l = vec![format!("  {}{}", shared::lots::kilos(f.kg), if st.n > 1 { format!(" (× {} : {})", st.n, shared::lots::kilos(f.kg * st.n as f64)) } else { String::new() })];
    // Un pan de roche, un bloc de bois : tout le monde sait ce que c'est. Un minerai, un outil se lisent.
    if let Some((_, c)) = shared::lots::brut(st.id).filter(|(_, c)| c.len() > 1 && shared::lots::au_four(st.id, true)) {
        l.extend(lignes(&c));
    }
    l
}

/// G49 : le texte de profil d'une tete de joueur, s'il est venu.
pub fn profile(st: &Stack) -> Option<String> {
    (st.id == shared::dokuro::HITO as items::Id && st.art != 0).then(|| STORE.with(|s| s.borrow().names.get(&st.art).cloned())).flatten()
}

/// G42 : ce que dit l'info-bulle d'un jūbako-objet : ses cinq premiers objets et leur nombre, puis combien d'autres
/// (ItemContainerContents.addToTooltip).
pub fn box_lines(st: &Stack) -> Vec<String> {
    if !shared::jubako::is_item(st.id) || st.art == 0 {
        return Vec::new();
    }
    let list = STORE.with(|s| s.borrow().bags.get(&st.art).cloned().unwrap_or_default());
    let mut out: Vec<String> = list.iter().take(5).map(|s| format!("  {} ×{}", label(s), s.n)).collect();
    if list.len() > 5 {
        out.push(format!("  Et {} de plus…", list.len() - 5));
    }
    out
}

/// Le contenu d'une bourse ou d'un jūbako-objet (vide s'il n'est pas encore venu), pour les extensions.
pub fn contents(st: &Stack) -> Vec<Stack> {
    if !(kc::is(st.id) || shared::jubako::is_item(st.id)) || st.art == 0 {
        return Vec::new();
    }
    STORE.with(|s| s.borrow().bags.get(&st.art).cloned().unwrap_or_default())
}

/// Le contenu d'une bourse (vide s'il n'est pas encore venu).
pub fn bag(st: &Stack) -> Vec<Stack> {
    if !kc::is(st.id) || st.art == 0 {
        return Vec::new();
    }
    STORE.with(|s| s.borrow().bags.get(&st.art).cloned().unwrap_or_default())
}

/// Ce qui est pris de la place d'un sac, de 0 a 1.
pub fn plein(st: &Stack) -> f64 {
    let list = bag(st);
    if list.is_empty() {
        return 0.0;
    }
    // (Chaque case du sac le demande a chaque image.)
    thread_local!(static DIT: RefCell<HashMap<(items::Id, u64, usize), f64>> = RefCell::default());
    DIT.with(|d| {
        let mut d = d.borrow_mut();
        if d.len() > 512 {
            d.clear();
        }
        *d.entry((st.id, st.art, list.len())).or_insert_with(|| kc::plein(st.id, &list))
    })
}

/// Les lignes de l'infobulle d'une bourse : ce qu'elle tient (douze au plus, `chosen` marque) et son remplissage.
pub fn lines(st: &Stack, chosen: Option<usize>) -> Vec<String> {
    if !kc::is(st.id) {
        return Vec::new();
    }
    let list = bag(st);
    let mut out = Vec::new();
    if list.is_empty() {
        out.push("  Vide".to_string());
    }
    let n = kc::shown(list.len());
    for (k, s) in list.iter().take(n).enumerate() {
        let mark = if chosen == Some(k) { "> " } else { "  " };
        out.push(format!("{mark}{} ×{}", label(s), s.n));
    }
    if list.len() > n {
        out.push(format!("  et {} de plus…", list[n..].iter().map(|s| s.n as u32).sum::<u32>()));
    }
    if st.id == shared::apport::ATLAS {
        out.push(format!("  {}/{} cartes", list.len(), kc::CARTES));
    } else {
        let (d, l) = (kc::dedans(st.id), list.iter().map(|s| Some(*s)).collect::<Vec<_>>());
        out.push(format!("  {} / {} · {:.1} / {:.0} L", shared::lots::kilos(shared::rangement::kilos(&l)), shared::lots::kilos(d.charge), shared::rangement::litres(&l), d.litres()));
    }
    out
}
