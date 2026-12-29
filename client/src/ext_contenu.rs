//! Ce que les extensions lisent du contenu du jeu (vague 2 du plan des extensions, `docs/plan-extensions.md`) :
//! la fiche d'un objet (C7), la case survolee et l'ecran ouvert (C8), les recettes, la liste des objets, les
//! commerces, les exploits et les statistiques (C10). Tout est lu dans le jeu du joueur, rien n'est demande au
//! serveur, sauf l'emaki et le carnet, qu'il n'envoie que sur demande (`Ask`).
use crate::App;
use shared::items::{self, Id, Stack};
use shared::proto::SlotRef;
use shared::script::Val;

/// Le nom d'une case, tel que l'extension l'ecrit : `slot:0` a `slot:35` (0 a 8 : la barre rapide), `armure:1` a
/// `armure:4` (tete a pieds), `main-gauche`, `cont:i` (le coffre ou la machine ouverte), `grille:i` (la grille
/// d'artisanat, et les cases de travail des autres fenetres), `resultat`.
pub(crate) fn slot_word(r: SlotRef) -> String {
    match r {
        SlotRef::Inv(i) => format!("slot:{i}"),
        SlotRef::Armor(i) => format!("armure:{}", i + 1),
        SlotRef::Offhand => "main-gauche".into(),
        SlotRef::Cont(i) => format!("cont:{i}"),
        SlotRef::Craft(i) => format!("grille:{i}"),
        SlotRef::CraftOut => "resultat".into(),
    }
}

pub(crate) fn slot_of(word: &str) -> Option<SlotRef> {
    if word == "main-gauche" {
        return Some(SlotRef::Offhand);
    }
    if word == "resultat" {
        return Some(SlotRef::CraftOut);
    }
    let (k, i) = word.split_once(':')?;
    let i: u8 = i.parse().ok()?;
    Some(match k {
        "slot" if i < 36 => SlotRef::Inv(i),
        "armure" if (1..=4).contains(&i) => SlotRef::Armor(i - 1),
        "cont" => SlotRef::Cont(i),
        "grille" => SlotRef::Craft(i),
        _ => return None,
    })
}

/// Le mot d'une sorte d'outil (le meme que pour l'outil qui casse un bloc).
pub(crate) fn tool_word(kind: u8) -> &'static str {
    match kind {
        items::PICK => "pioche",
        items::AXE => "hache",
        items::SHOVEL => "pelle",
        items::HOE => "houe",
        items::SWORD => "katana",
        _ => "",
    }
}

fn s(t: impl Into<String>) -> Val {
    Val::Str(t.into())
}

fn n(v: impl Into<f64>) -> Val {
    Val::Num(v.into())
}

/// Un objet dont on ne demande que le genre (et, pour une fiole, son remede).
fn of_id(id: f64, variant: Option<f64>) -> Option<Stack> {
    if !(1.0..shared::items::Id::MAX as f64).contains(&id) || items::name(id as Id).is_empty() {
        return None;
    }
    let mut st = Stack::new(id as Id, 1);
    // Seule une fiole porte sa variante (son remede) dans son usure : un outil garde son usure neuve.
    if let Some(v) = variant.filter(|v| (1.0..u16::MAX as f64).contains(v) && items::max_dur(id as Id) == 0) {
        st.dur = v as u16;
    }
    Some(st)
}

/// Les cases d'un objet dans un ecran du jeu : (cle de recette, cellules), et l'objet que represente une famille
/// d'ingredients (les planches : les premieres).
fn cell(need: Id) -> Id {
    if shared::craft::is_family(need) {
        shared::craft::members(need).first().copied().unwrap_or(0)
    } else {
        need
    }
}

/// Une recette vue d'une extension : sorte, largeur, hauteur, objet obtenu (genre, variante, nombre), connue,
/// puis ses cases (genre, variante ; 0 : vide).
fn recipe(kind: &str, w: u8, h: u8, out: (Id, u16, u8), known: bool, cells: &[(Id, u16)]) -> Vec<Val> {
    let mut v = vec![s(kind), n(w), n(h), n(out.0), n(out.1), n(out.2), Val::Bool(known)];
    for &(id, var) in cells.iter().take(w as usize * h as usize) {
        v.extend([n(id), n(var)]);
    }
    v
}

/// Les recettes au plus, pour une demande.
const MAX_RECIPES: usize = 96;

impl App {
    /// L'objet d'une case nommee par une extension : `main`, `curseur`, `survol` (la case sous la souris dans un
    /// ecran du jeu), ou une case (`slot_word`).
    pub(crate) fn ext_stack(&self, word: &str) -> Option<Stack> {
        match word {
            "main" => self.inv.get(self.sel).copied().flatten(),
            "curseur" => self.cursor,
            "survol" => self.ext_hover.get().and_then(|h| self.slot_stack(h.0)),
            _ => self.slot_stack(slot_of(word)?),
        }
    }

    /// L'objet que designe l'argument `i` : le nom d'une case, ou le numero d'un genre (et sa variante en `i + 1`).
    pub(crate) fn ext_item_arg(&self, a: &[Val], i: usize) -> Option<Stack> {
        match a.get(i) {
            Some(Val::Str(w)) => self.ext_stack(w),
            Some(Val::Num(id)) => of_id(*id, match a.get(i + 1) {
                Some(Val::Num(v)) => Some(*v),
                _ => None,
            }),
            _ => None,
        }
    }

    /// La case survolee dans l'ecran ouvert : son nom, sa position et sa taille en pixels.
    pub(crate) fn ext_hover_vals(&self, k: f32) -> Vec<Val> {
        match self.ext_hover.get() {
            Some((r, x, y, size)) if self.window != shared::proto::WindowKind::None => vec![s(slot_word(r)), n(x / k), n(y / k), n(size / k)],
            _ => vec![Val::Nil],
        }
    }

    /// L'ecran du jeu ouvert (`inventory`, `chest`, `table`... vide : aucun) et le nombre de cases de son contenu.
    pub(crate) fn ext_window_vals(&self) -> Vec<Val> {
        let kind = if self.window == shared::proto::WindowKind::None { String::new() } else { format!("{:?}", self.window).to_lowercase() };
        vec![s(kind), n(self.cont.len() as f64)]
    }

    /// Le temps pour casser un bloc avec un objet (en secondes ; -1 : incassable), si c'est le bon outil, et si le
    /// bloc tombe.
    pub(crate) fn ext_dig(&self, st: Stack, word: &str) -> Result<Vec<Val>, String> {
        let b = shared::commands::block_from(word).ok_or_else(|| format!("dig : bloc « {word} » inconnu"))?;
        let eff = st.ench.level(shared::ench::EFFICIENCY);
        let t = items::break_time_attr(b, 0, Some(st.id), eff, 0.0);
        let right = items::tool(st.id).is_some_and(|(k, _)| items::best_tool(b) == Some(k));
        Ok(vec![n(t.unwrap_or(-1.0)), Val::Bool(right), Val::Bool(items::can_harvest_at(b, 0, Some(st.id)))])
    }

    /// Les recettes qui donnent un objet (`pour`), ou qui s'en servent (`usages`), d'apres le recueil du joueur.
    pub(crate) fn ext_recipes(&self, st: Stack, uses: bool) -> Vec<Val> {
        recipes_for(st, uses, &self.recipes_known, &self.smelts_known)
    }

    /// Les objets du jeu (d'un onglet de l'inventaire creatif, ou tous : -1) : numero, mot, nom.
    pub(crate) fn ext_items(&self, tab: Option<f64>) -> Vec<Val> {
        let tab = tab.filter(|t| *t >= 0.0).map(|t| t as u8);
        shared::creatif::catalogue()
            .iter()
            .filter(|o| !o.operateur && tab.is_none_or(|t| o.onglet == t))
            .flat_map(|o| [n(o.id), s(o.mot.clone()), s(items::name(o.id))])
            .collect()
    }

    /// Le dernier marchand vu : son titre, son niveau, puis chaque offre (prix, second prix, objet, epuisee).
    pub(crate) fn ext_trades(&self) -> Vec<Val> {
        if self.window != shared::proto::WindowKind::Trade {
            return vec![Val::Nil];
        }
        let mut v = vec![s(self.trade_title.clone()), n(self.trade_level)];
        for o in &self.trades {
            let c2 = o.cost2.map_or((0, 0), |c| (c.id, c.n));
            v.extend([n(o.cost.id), n(o.cost.n), n(c2.0), n(c2.1), n(o.out.id), n(o.out.n), Val::Bool(o.sold_out)]);
        }
        v
    }

    /// Tous les exploits : cle, rouleau, parent, icone, titre, description, cadre, cache, obtenu, criteres coches,
    /// criteres attendus. Rien tant que l'emaki n'est pas venu (`ask`).
    pub(crate) fn ext_exploits(&self) -> Vec<Val> {
        let Some(p) = self.emaki.as_ref() else { return vec![Val::Nil] };
        let mut v = Vec::new();
        for e in shared::emaki::ALL {
            let need = shared::emaki::needed(&e.crit);
            let have = if p.has(e.key) { need } else { p.bits.get(e.key).map_or(0, |b| b.count_ones() as usize).min(need) };
            let frame = match e.frame {
                shared::emaki::Frame::Task => 0,
                shared::emaki::Frame::Goal => 1,
                shared::emaki::Frame::Challenge => 2,
            };
            v.extend([s(e.key), n(e.tab), s(e.parent.unwrap_or("")), n(e.icon), s(e.title), s(e.desc), n(frame), Val::Bool(e.hidden), Val::Bool(p.has(e.key)), n(have as f64), n(need as f64)]);
        }
        v
    }

    /// Ce qui manque a un exploit qui se coche un a un : le nom de chaque entree pas encore faite.
    pub(crate) fn ext_missing(&self, key: &str) -> Vec<Val> {
        use shared::emaki::Crit;
        let (Some(p), Some(e)) = (self.emaki.as_ref(), shared::emaki::find(key)) else { return Vec::new() };
        if p.has(key) {
            return Vec::new();
        }
        let bits = p.bits.get(key).copied().unwrap_or(0);
        let open = |i: usize| i < 64 && bits & (1 << i) == 0;
        let names: Vec<String> = match e.crit {
            Crit::HaveAll(l) | Crit::EatAll(l) => l.iter().enumerate().filter(|(i, _)| open(*i)).map(|(_, &id)| items::name(id)).collect(),
            Crit::KillAll(l) | Crit::BreedAll(l) => l.iter().enumerate().filter(|(i, _)| open(*i)).map(|(_, &k)| shared::mobs::label(k)).collect(),
            Crit::Effects(l) => l.iter().enumerate().filter(|(i, _)| open(*i)).filter_map(|(_, &k)| shared::effects::def_of(k).map(|d| d.name.to_string())).collect(),
            Crit::Diet => shared::emaki::foods().iter().enumerate().filter(|(i, _)| open(*i)).map(|(_, &id)| items::name(id)).collect(),
            _ => Vec::new(),
        };
        names.into_iter().map(Val::Str).collect()
    }

    /// Le carnet : les statistiques generales (nom, valeur ecrite, valeur), puis les objets (numero, nom, et six
    /// colonnes : mines, fabriques, utilises, uses, ramasses, jetes), puis les creatures (nom, tuees, qui ont tue).
    /// Rien tant que le carnet n'est pas venu (`ask`).
    pub(crate) fn ext_stats(&self) -> Vec<Val> {
        let Some(k) = self.kiroku.as_ref() else { return vec![Val::Nil] };
        let mut v = vec![n(k.custom.len() as f64)];
        for (&key, &value) in &k.custom {
            let (label, unit) = shared::kiroku::CUSTOM.iter().find(|c| c.0 == key).map_or(("?", shared::kiroku::Unit::Count), |c| (c.2, c.3));
            v.extend([s(label), s(shared::kiroku::format(unit, value)), n(value as f64)]);
        }
        v.push(n(k.items.len() as f64));
        for (&id, cols) in &k.items {
            v.extend([n(id), s(items::name(id))]);
            v.extend(cols.iter().map(|&c| n(c)));
        }
        v.push(n(k.mobs.len() as f64));
        for (&kind, &[killed, by]) in &k.mobs {
            v.extend([s(shared::mobs::label(kind)), n(killed), n(by)]);
        }
        v
    }
}

/// Les recettes qui donnent un objet (`pour`), ou qui s'en servent (`usages`) : artisanat, cuisson, alambic,
/// tailleur de pierre, forge. Chacune est une suite de valeurs (voir `recipe`), precedee de sa longueur ; `known`
/// et `smelts` sont le recueil du joueur (les recettes et les cuissons apprises).
pub(crate) fn recipes_for(st: Stack, uses: bool, known: &std::collections::HashSet<shared::items::Id>, smelts: &std::collections::HashSet<shared::items::Id>) -> Vec<Val> {
    let mut out: Vec<Vec<Val>> = Vec::new();
    let id = st.id;
    let all = shared::craft::recipes();
    // L'artisanat.
    let picked: Vec<usize> = if uses { shared::recueil::taught_by(id) } else { shared::craft::pour(id).into_iter().filter(|&i| shared::recueil::shown(&all[i])).collect() };
    for i in picked {
        let r = &all[i];
        let cells: Vec<(Id, u16)> = r.cells.iter().map(|&c| (cell(c), 0)).collect();
        out.push(recipe("artisanat", r.w as u8, r.h as u8, (r.out, 0, r.n), known.contains(&(i as shared::items::Id)), &cells));
    }
    // La cuisson.
    if uses {
        if let Some(o) = shared::craft::smelt(id) {
            out.push(recipe("cuisson", 1, 1, (o, 0, 1), smelts.contains(&id), &[(id, 0)]));
        }
    } else {
        for i in shared::recueil::smelt_inputs().into_iter().filter(|&i| shared::craft::smelt(i) == Some(id)) {
            out.push(recipe("cuisson", 1, 1, (id, 0, 1), smelts.contains(&i), &[(i, 0)]));
        }
    }
    // Le tailleur de pierre.
    if uses {
        for (o, k) in shared::ishikiri::cuts(id) {
            out.push(recipe("tailleur", 1, 1, (o, 0, k), true, &[(id, 0)]));
        }
    } else {
        for i in shared::commands::all_items().into_iter().filter(|&i| shared::ishikiri::accepts(i)) {
            if let Some((_, k)) = shared::ishikiri::cuts(i).into_iter().find(|c| c.0 == id) {
                out.push(recipe("tailleur", 1, 1, (id, 0, k), true, &[(i, 0)]));
            }
        }
    }
    // La forge : le gabarit, la piece de diamant, le tamahagane.
    let forge = |base: Id| recipe("forge", 3, 1, (shared::kajiba::upgrade(base).unwrap_or(0), 0, 1), true, &[(items::TAMA_GABARIT, 0), (base, 0), (items::TAMAHAGANE, 0)]);
    if uses && matches!(id, items::TAMA_GABARIT | items::TAMAHAGANE) {
        out.extend(shared::commands::all_items().into_iter().filter(|&b| shared::kajiba::upgrade(b).is_some()).map(forge));
    } else if uses {
        if shared::kajiba::upgrade(id).is_some() {
            out.push(forge(id));
        }
    } else if let Some(b) = shared::commands::all_items().into_iter().find(|&b| shared::kajiba::upgrade(b) == Some(id)) {
        out.push(forge(b));
    }
    // L'alambic : un ingredient sur une fiole.
    let potion = shared::potion::of(&st);
    let bottles = [items::POTION, items::SPLASH_POTION];
    if (uses && (shared::potion::is_ingredient(id) || potion.is_some())) || (!uses && potion.is_some()) {
        let ings: Vec<Id> = shared::commands::all_items().into_iter().filter(|&i| shared::potion::is_ingredient(i)).collect();
        'all: for &bottle in &bottles {
            for p in 0..shared::potion::COUNT {
                for &ing in &ings {
                    let Some((item, q)) = shared::potion::brew(ing, bottle, p) else { continue };
                    let keep = if uses { ing == id || (bottle == id && Some(p) == potion) } else { item == id && Some(q) == potion };
                    if keep {
                        out.push(recipe("alambic", 2, 1, (item, q, 1), true, &[(ing, 0), (bottle, p)]));
                        if out.len() >= MAX_RECIPES {
                            break 'all;
                        }
                    }
                }
            }
        }
    }
    out.truncate(MAX_RECIPES);
    out.into_iter().flat_map(|r| std::iter::once(n(r.len() as f64)).chain(r)).collect()
}

/// La fiche d'un objet : mot, nom, nombre, pile, usure restante, usure neuve, rarete, numero, remede (-1 : aucun) ;
/// nourriture (faim, saturation ; -1 : ne se mange pas) ; outil (sorte, rang, niveau de recolte ; vide : aucun) ;
/// coup (degats, coups par seconde) ; armure (piece 1 a 4, 0 : aucune ; points, robustesse, resistance au recul) ;
/// puis trois listes, chacune precedee de sa longueur : les enchantements (nom, niveau, niveau maximal,
/// description, malediction), les effets de la nourriture (nom, niveau, secondes, chance) et le contenu (bourse ou
/// jubako : mot, nom, nombre, numero).
pub(crate) fn sheet_vals(st: &Stack) -> Vec<Val> {
    let id = st.id;
    let potion = shared::potion::of(st).map_or(-1.0, |p| p as f64);
    let mut v = vec![s(shared::commands::item_word(id)), s(crate::kinchaku::label(st)), n(st.n), n(items::max_stack(id)), n(st.dur), n(items::max_dur(id)), n(items::rarity_of(st)), n(id), n(potion)];
    match items::meal(id) {
        Some((food, sat)) => v.extend([n(food), n(sat)]),
        None => v.extend([n(-1.0), n(0.0)]),
    }
    match items::tool(id) {
        Some((kind, tier)) => v.extend([s(tool_word(kind)), n(tier), n(items::harvest_level(tier))]),
        None => v.extend([s(""), n(-1.0), n(0.0)]),
    }
    let w = items::weapon(Some(id));
    v.extend([n(w.dmg), n(w.speed)]);
    match items::armor(id) {
        Some((slot, _)) => v.extend([n(slot + 1), n(items::armor_points(id)), n(items::armor_toughness(id)), n(items::armor_steady(id))]),
        None => v.extend([n(0.0), n(0.0), n(0.0), n(0.0)]),
    }
    let ench = st.ench.list();
    v.push(n(ench.len() as f64));
    for (e, level) in ench {
        let d = &shared::ench::DEFS[e as usize];
        v.extend([s(d.name), n(level), n(d.max), s(shared::ench::desc(e)), Val::Bool(d.curse)]);
    }
    let (effects, chance) = if items::meal(id).is_some() { items::food_effects(id) } else { (Vec::new(), 0.0) };
    v.push(n(effects.len() as f64));
    for e in effects {
        let name = shared::effects::def_of(e.kind).map_or(String::new(), |d| d.name.to_string());
        v.extend([s(name), n(e.amp as f64 + 1.0), n(e.ticks as f64 / 20.0), n(chance)]);
    }
    let inside = crate::kinchaku::contents(st);
    v.push(n(inside.len() as f64));
    for c in inside {
        v.extend([s(shared::commands::item_word(c.id)), s(crate::kinchaku::label(&c)), n(c.n), n(c.id)]);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn num(v: &[Val], i: usize) -> f64 {
        match v.get(i) {
            Some(Val::Num(x)) => *x,
            other => panic!("valeur {i} : {other:?}"),
        }
    }

    #[test]
    fn noms_des_cases() {
        for r in [SlotRef::Inv(0), SlotRef::Inv(35), SlotRef::Armor(0), SlotRef::Armor(3), SlotRef::Offhand, SlotRef::Cont(26), SlotRef::Craft(4), SlotRef::CraftOut] {
            assert_eq!(slot_of(&slot_word(r)), Some(r));
        }
        assert_eq!(slot_word(SlotRef::Armor(0)), "armure:1");
        assert_eq!(slot_of("slot:36"), None);
        assert_eq!(slot_of("armure:0"), None);
        assert_eq!(slot_of("rien"), None);
    }

    #[test]
    fn fiche_d_un_objet() {
        // Un katana de diamant affute : un outil et une arme, sans faim ni armure, et son enchantement explique.
        let mut st = Stack::new(items::tool_id(items::SWORD, 3), 1);
        st.ench = st.ench.with(shared::ench::SHARPNESS, 5);
        let v = sheet_vals(&st);
        assert_eq!(v[0], Val::Str(shared::commands::item_word(st.id)));
        assert_eq!(num(&v, 5), items::max_dur(st.id) as f64);
        assert_eq!(num(&v, 9), -1.0);
        assert_eq!(v[11], Val::Str("katana".into()));
        assert_eq!(num(&v, 12), 3.0);
        assert_eq!((num(&v, 14), num(&v, 15)), (7.0, 1.6));
        assert_eq!(num(&v, 16), 0.0);
        assert_eq!(num(&v, 20), 1.0);
        assert_eq!(v[23], Val::Num(shared::ench::DEFS[shared::ench::SHARPNESS as usize].max as f64));
        assert_eq!(v[24], Val::Str(shared::ench::desc(shared::ench::SHARPNESS).into()));
        // Puis deux listes vides : les effets d'une nourriture, le contenu d'une bourse.
        assert_eq!((num(&v, 26), num(&v, 27), v.len()), (0.0, 0.0, 28));
        // Un onigiri se mange.
        let food = sheet_vals(&Stack::new(items::BREAD, 3));
        assert_eq!(num(&food, 2), 3.0);
        assert_eq!(num(&food, 9), items::meal(items::BREAD).unwrap().0 as f64);
        assert_eq!(food[11], Val::Str(String::new()));
        // Chaque enchantement a sa description.
        assert!((0..shared::ench::COUNT).all(|e| !shared::ench::desc(e).is_empty()));
    }

    /// Les recettes, decoupees en listes (sorte, largeur, hauteur, objet, variante, nombre, connue, cases...).
    fn split(v: &[Val]) -> Vec<Vec<Val>> {
        let mut out = Vec::new();
        let mut i = 0;
        while i < v.len() {
            let k = num(v, i) as usize;
            out.push(v[i + 1..i + 1 + k].to_vec());
            i += 1 + k;
        }
        out
    }

    #[test]
    fn recettes_et_usages() {
        let none = HashSet::new();
        // L'etabli se fabrique a l'artisanat, et rien ne le dit appris dans un recueil vide.
        let table = Stack::new(shared::blocks::CRAFT as Id, 1);
        let made = split(&recipes_for(table, false, &none, &none));
        assert!(!made.is_empty());
        for r in &made {
            assert_eq!(r[0], Val::Str("artisanat".into()));
            assert_eq!(num(r, 3), table.id as f64);
            assert_eq!(r[6], Val::Bool(false));
            assert_eq!(r.len(), 7 + 2 * (num(r, 1) * num(r, 2)) as usize);
        }
        // La boule d'argile : ses usages comptent sa cuisson.
        let ore = Stack::new(items::NENDO_BALL, 1);
        let uses = split(&recipes_for(ore, true, &none, &none));
        assert!(uses.iter().any(|r| r[0] == Val::Str("cuisson".into())), "{uses:?}");
        // Et la tuile se fait en la cuisant ; un lingot, lui, ne sort d'aucun kamado.
        assert!(split(&recipes_for(Stack::new(items::IRON_INGOT, 1), false, &none, &none)).iter().all(|r| r[0] != Val::Str("cuisson".into())));
        let ingot = split(&recipes_for(Stack::new(items::KAWARA_HEN, 1), false, &none, &none));
        assert!(ingot.iter().any(|r| r[0] == Val::Str("cuisson".into()) && r[7] == Val::Num(ore.id as f64)));
        // Jamais plus que la borne, meme pour un objet qui sert partout.
        let stick = split(&recipes_for(Stack::new(items::STICK, 1), true, &none, &none));
        assert!(!stick.is_empty() && stick.len() <= MAX_RECIPES);
    }
}
