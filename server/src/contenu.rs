//! G100 : les fonctions d'objet de Minecraft 26.3 qui touchent au contenu et aux pages d'un objet, sur ce que les
//! objets d'Epicube portent deja :
//! - `fill_player_head` (le profil de la tete de joueur, gardee avec les noms) ;
//! - `set_banner_pattern` (les motifs d'une banniere ou d'un bouclier, noms de Minecraft ou d'Epicube) ;
//! - `set_fireworks` et `set_firework_explosion` (la parure d'une fusee et d'une etoile de hanabi) ;
//! - `set_book_cover`, `set_written_book_pages` et `set_writable_book_pages` (les soshi et les cahiers) ;
//! - `set_contents` et `modify_contents` (le contenu d'un jūbako, d'une bourse, ou les traits d'un dokyu bande),
//!   avec les entrees de butin (`item`, `loot_table`, `empty`, `alternatives`, `group`, `sequence`) et leurs
//!   conditions (`random_chance`, `inverted`, `all_of`, `any_of`, `value_check`) ;
//! - `exploration_map` (l'ezu vierge trace vers l'ouvrage d'une etiquette de Minecraft, avec son embleme).
//!
//! Comme dans Minecraft, une fonction qui vise un composant que l'objet ne porte pas le laisse tel quel.
use super::*;
use crate::fiche::list_op;
use serde_json::Value;
use shared::commands as cmd;
use shared::ezu;
use shared::selecteur::bare;

/// Les fonctions d'objet de G100.
pub const FUNCTIONS: [&str; 10] = ["fill_player_head", "set_banner_pattern", "set_fireworks", "set_firework_explosion", "set_book_cover", "set_written_book_pages", "set_writable_book_pages", "set_contents", "modify_contents", "exploration_map"];

/// Les motifs de banniere, par leurs noms de Minecraft (BannerPatterns), dans l'ordre d'Epicube.
pub const PATTERNS: [&str; 42] = [
    "square_bottom_left", "square_bottom_right", "square_top_left", "square_top_right", "stripe_bottom", "stripe_top", "stripe_left", "stripe_right", "stripe_center", "stripe_middle", "stripe_downright", "stripe_downleft", "small_stripes", "cross", "straight_cross", "triangle_bottom", "triangle_top", "triangles_bottom", "triangles_top", "diagonal_left", "diagonal_up_right", "diagonal_up_left", "diagonal_right", "circle", "rhombus", "half_vertical", "half_horizontal", "half_vertical_right", "half_horizontal_bottom", "border", "gradient", "gradient_up", "curly_border", "bricks", "creeper", "skull", "flower", "mojang", "globe", "piglin", "flow", "guster",
];
/// Les motifs propres a Epicube (a partir du 32e), sous leurs noms.
pub const OWN_PATTERNS: [&str; 10] = ["yamagata", "ishigaki", "chochin", "dokuro", "kiku", "tomoe", "globe", "inoshishi", "uzumaki", "kaze"];

/// Les teintures de Minecraft (DyeColor), dans l'ordre d'Epicube.
pub const DYES: [&str; 16] = ["white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray", "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black"];

/// Les formes d'une etoile (FireworkExplosion.Shape).
pub const SHAPES: [&str; 5] = ["small_ball", "large_ball", "star", "creeper", "burst"];

/// Les etiquettes d'ouvrages des cartes (`on_…_maps`) et le genre d'ezu de chacune.
pub const DESTINATIONS: [(&str, u8); 11] = [
    ("on_treasure_maps", ezu::BURIED),
    ("on_ocean_explorer_maps", ezu::MONUMENT),
    ("on_woodland_explorer_maps", ezu::MANSION),
    ("on_jungle_explorer_maps", ezu::JUNGLE),
    ("on_swamp_explorer_maps", ezu::SWAMP),
    ("on_trial_chambers_maps", ezu::TRIAL),
    ("on_desert_village_maps", ezu::VILLAGE_DESERT),
    ("on_plains_village_maps", ezu::VILLAGE_PLAINS),
    ("on_savanna_village_maps", ezu::VILLAGE_SAVANNA),
    ("on_snowy_village_maps", ezu::VILLAGE_SNOWY),
    ("on_taiga_village_maps", ezu::VILLAGE_TAIGA),
];

/// Les emblemes de carte (MapDecorationTypes) et leur marque.
pub const DECORATIONS: [(&str, u8); 12] = [
    ("red_x", ezu::TARGET_X),
    ("mansion", ezu::STRUCTURE + ezu::MANSION),
    ("monument", ezu::STRUCTURE + ezu::MONUMENT),
    ("jungle_temple", ezu::STRUCTURE + ezu::JUNGLE),
    ("swamp_hut", ezu::STRUCTURE + ezu::SWAMP),
    ("trial_chambers", ezu::STRUCTURE + ezu::TRIAL),
    ("village_desert", ezu::STRUCTURE + ezu::VILLAGE_DESERT),
    ("village_plains", ezu::STRUCTURE + ezu::VILLAGE_PLAINS),
    ("village_savanna", ezu::STRUCTURE + ezu::VILLAGE_SAVANNA),
    ("village_snowy", ezu::STRUCTURE + ezu::VILLAGE_SNOWY),
    ("village_taiga", ezu::STRUCTURE + ezu::VILLAGE_TAIGA),
    ("target_x", ezu::TARGET_X),
];

/// Un motif de banniere, par son nom.
pub fn pattern_of(word: &str) -> Option<u8> {
    let w = bare(word.trim_start_matches('#'));
    PATTERNS.iter().position(|p| *p == w).or_else(|| OWN_PATTERNS.iter().position(|p| *p == w).map(|k| k + 32)).map(|k| k as u8)
}

/// Une teinture, par son nom de Minecraft ou d'Epicube.
pub fn dye_of(word: &str) -> Option<u8> {
    let w = bare(word);
    DYES.iter().position(|d| *d == w).or_else(|| shared::dyes::KEYS.iter().position(|d| *d == w)).map(|k| k as u8)
}

/// La teinture la plus proche d'une couleur RGB.
pub fn nearest_dye(rgb: u32) -> u8 {
    let d = |a: u32, b: u32| (0..3).map(|k| { let (x, y) = ((a >> (8 * k)) & 255, (b >> (8 * k)) & 255); (x as i32 - y as i32).pow(2) }).sum::<i32>();
    (0..16).min_by_key(|k| d(rgb, shared::dyes::RGB[*k as usize])).unwrap_or(0)
}

/// Des couleurs (des RGB, ou des noms de teinture) en masque de teintures.
fn dye_mask(v: &Value) -> Result<u16, String> {
    let Value::Array(list) = v else { return Err("Couleurs attendues : une liste".into()) };
    let mut m = 0u16;
    for c in list {
        let k = match c {
            Value::Number(n) => nearest_dye(n.as_i64().unwrap_or(0) as u32 & 0xFF_FFFF),
            Value::String(s) => dye_of(s).ok_or_else(|| format!("Teinture inconnue : {s}"))?,
            _ => return Err(format!("Couleur invalide : {c}")),
        };
        m |= 1 << k;
    }
    Ok(m)
}

/// Une etoile (FireworkExplosion) : `{shape, colors, fade_colors, has_trail, has_twinkle}`, sur `base`.
pub fn star_of(v: &Value, base: shared::hanabi::Star, trail: &str, twinkle: &str) -> Result<shared::hanabi::Star, String> {
    let mut s = base;
    if let Some(w) = v.get("shape").and_then(|x| x.as_str()) {
        s.shape = SHAPES.iter().position(|p| *p == bare(w)).ok_or_else(|| format!("Forme inconnue : {w} ({})", SHAPES.join(", ")))? as u8;
    }
    if let Some(c) = v.get("colors") {
        s.colors = dye_mask(c)?;
    }
    if let Some(c) = v.get("fade_colors") {
        s.fades = dye_mask(c)?;
    }
    if let Some(b) = v.get(trail).and_then(|x| x.as_bool()) {
        s.trail = b;
    }
    if let Some(b) = v.get(twinkle).and_then(|x| x.as_bool()) {
        s.twinkle = b;
    }
    Ok(s)
}

impl Server {
    /// Une fonction d'objet de G100 ; `None` : ce n'en est pas une.
    pub(crate) fn content_function(&mut self, who: u32, st: Stack, name: &str, f: &Value) -> Option<Result<Option<Stack>, String>> {
        if !FUNCTIONS.contains(&name) {
            return None;
        }
        Some(self.content_function_do(who, st, name, f))
    }

    fn content_function_do(&mut self, who: u32, mut st: Stack, name: &str, f: &Value) -> Result<Option<Stack>, String> {
        let need = |k: &str| f.get(k).ok_or_else(|| format!("{name} sans « {k} »"));
        match name {
            "fill_player_head" => {
                let entity = need("entity")?.as_str().map(bare).unwrap_or("this");
                let player = (entity == "this").then(|| self.clients.get(&who).map(|c| c.name.clone())).flatten();
                if let (true, Some(who)) = (st.id == shared::dokuro::HITO as items::Id, player) {
                    let (text, key) = (shared::dokuro::profile_text(&who), shared::dokuro::profile_key(&who));
                    self.names.entry(key).or_insert(text);
                    st.art = key;
                }
            }
            "set_banner_pattern" => {
                let append = need("append")?.as_bool().ok_or("set_banner_pattern : « append » doit être vrai ou faux")?;
                let Value::Array(list) = need("patterns")? else { return Err("set_banner_pattern : « patterns » doit être une liste".into()) };
                let mut layers = if append { shared::nobori::unpack(st.art) } else { Vec::new() };
                for p in list {
                    let w = p.get("pattern").and_then(|x| x.as_str()).ok_or("Motif sans « pattern »")?;
                    let pattern = pattern_of(w).ok_or_else(|| format!("Motif inconnu : {w}"))?;
                    let c = p.get("color").and_then(|x| x.as_str()).ok_or("Motif sans « color »")?;
                    layers.push((pattern, dye_of(c).ok_or_else(|| format!("Teinture inconnue : {c}"))?));
                }
                if shared::nobori::banner(st.id).is_some() {
                    st.art = shared::nobori::pack(&layers);
                } else if st.id == items::SHIELD {
                    st.art = match shared::nobori::shield_base(st.art) {
                        Some(b) => shared::nobori::shield_art(b, shared::nobori::pack(&layers)),
                        None => shared::nobori::pack(&layers),
                    };
                }
            }
            "set_fireworks" => {
                if st.id == items::HANABI {
                    let mut codes: Vec<u64> = shared::hanabi::stars(st.art).iter().map(|s| s.code()).collect();
                    if let Some(op) = f.get("explosions") {
                        let Value::Array(values) = op.get("values").ok_or("explosions sans « values »")? else { return Err("explosions : « values » doit être une liste".into()) };
                        let fresh = values.iter().map(|v| star_of(v, shared::hanabi::Star { shape: 0, trail: false, twinkle: false, colors: 0, fades: 0 }, "has_trail", "has_twinkle").map(|s| s.code())).collect::<Result<Vec<u64>, String>>()?;
                        codes = list_op(&codes, fresh, op, 256)?;
                    }
                    let flight = f.get("flight_duration").and_then(|x| x.as_i64()).map_or(shared::hanabi::flight(st.art), |n| n.clamp(1, 3) as u8);
                    st.art = shared::hanabi::register(flight, &codes);
                }
            }
            "set_firework_explosion" => {
                if st.id == items::HANABI_BOSHI {
                    st.art = star_of(f, shared::hanabi::Star::from_code(st.art), "trail", "twinkle")?.code();
                }
            }
            "set_book_cover" => {
                if st.id == items::WRITTEN_BOOK {
                    let mut book = self.books.get(&shared::soshi::content(st.art)).cloned().unwrap_or_default();
                    if let Some(t) = f.get("title") {
                        let raw = t.get("raw").unwrap_or(t).as_str().ok_or("set_book_cover : titre invalide")?;
                        if raw.chars().count() > shared::soshi::TITLE_CHARS {
                            return Err(format!("Titre trop long : {} lettres au plus", shared::soshi::TITLE_CHARS));
                        }
                        book.title = raw.to_string();
                    }
                    if let Some(a) = f.get("author").and_then(|x| x.as_str()) {
                        book.author = a.to_string();
                    }
                    let generation = match f.get("generation") {
                        Some(g) => g.as_i64().filter(|g| (0..=3).contains(g)).ok_or("set_book_cover : génération de 0 à 3")? as u8,
                        None => shared::soshi::generation(st.art),
                    };
                    st.art = shared::soshi::with_generation(self.store_book(book), generation);
                }
            }
            "set_written_book_pages" | "set_writable_book_pages" => {
                let written = name == "set_written_book_pages";
                if st.id == if written { items::WRITTEN_BOOK } else { items::WRITABLE_BOOK } {
                    let Value::Array(list) = need("pages")? else { return Err(format!("{name} : « pages » doit être une liste")) };
                    let mut pages = Vec::new();
                    for p in list {
                        // Une page filtrable ({raw, filtered}) se lit par son texte brut.
                        let p = p.get("raw").unwrap_or(p);
                        let text = if written { self.rich_line(who, p) } else { p.as_str().ok_or("Page invalide : un texte est attendu")?.to_string() };
                        if !written && text.chars().count() > shared::soshi::PAGE_CHARS {
                            return Err(format!("Page trop longue : {} lettres au plus", shared::soshi::PAGE_CHARS));
                        }
                        pages.push(shared::soshi::clean_page(&text));
                    }
                    let mut book = self.books.get(&shared::soshi::content(st.art)).cloned().unwrap_or_default();
                    book.pages = list_op(&book.pages, pages, f, shared::soshi::MAX_PAGES)?;
                    st.art = shared::soshi::with_generation(self.store_book(book), shared::soshi::generation(st.art));
                }
            }
            "set_contents" => {
                let component = bare(need("component")?.as_str().ok_or("set_contents : composant invalide")?).to_string();
                let Value::Array(entries) = need("entries")? else { return Err("set_contents : « entries » doit être une liste".into()) };
                let mut list = Vec::new();
                for e in entries {
                    self.loot_entry(who, e, &mut list)?;
                }
                st = self.put_contents(st, &component, list)?;
            }
            "modify_contents" => {
                let component = bare(need("component")?.as_str().ok_or("modify_contents : composant invalide")?).to_string();
                let modifier = need("modifier")?.clone();
                let Some(list) = self.contents_of(&st, &component)? else { return Ok(Some(st)) };
                let mut out = Vec::new();
                for it in list {
                    if let Some(x) = self.item_functions(who, it, std::slice::from_ref(&modifier))? {
                        out.push(x);
                    }
                }
                st = self.put_contents(st, &component, out)?;
            }
            "exploration_map" => {
                let dest = f.get("destination").and_then(|x| x.as_str()).map_or("on_treasure_maps", |w| bare(w.trim_start_matches('#')));
                let kind = DESTINATIONS.iter().find(|d| d.0 == dest).map(|d| d.1).ok_or_else(|| format!("Étiquette d'ouvrage inconnue : {dest} ({})", DESTINATIONS.map(|d| d.0).join(", ")))?;
                let deco = f.get("decoration").and_then(|x| x.as_str()).map_or("mansion", bare);
                let mark = DECORATIONS.iter().find(|d| d.0 == deco).map(|d| d.1).ok_or_else(|| format!("Emblème inconnu : {deco}"))?;
                let zoom = f.get("zoom").and_then(|x| x.as_i64()).unwrap_or(2).clamp(0, ezu::MAX_SCALE as i64) as u8;
                let radius = f.get("search_radius").and_then(|x| x.as_i64()).unwrap_or(50).max(0) as i32;
                // Un ezu vierge seulement, trace depuis celui qui fait la commande.
                let Some(c) = self.clients.get(&who) else { return Ok(Some(st)) };
                if st.id == items::EZU_SHIRO {
                    let (x, z, dim) = (c.pos[0].floor() as i32, c.pos[2].floor() as i32, c.dim);
                    let map = self.chart_explorer(ezu::explorer(kind).art, x, z, dim, zoom, Some(mark), radius * 16);
                    if map.id == items::EZU {
                        st = map;
                    }
                }
            }
            _ => unreachable!(),
        }
        Ok(Some(st))
    }

    /// Une ligne de texte riche (un composant, ou un texte brut).
    fn rich_line(&mut self, who: u32, v: &Value) -> String {
        match v {
            Value::String(s) if !matches!(s.trim().chars().next(), Some('{' | '[' | '"')) => s.clone(),
            Value::String(s) => self.rich(who, s),
            other => self.rich(who, &other.to_string()),
        }
    }

    /// Range un livre et rend sa cle de contenu.
    fn store_book(&mut self, book: shared::soshi::Book) -> u64 {
        let key = shared::soshi::key(&book);
        self.books.insert(key, book);
        key
    }

    /// Le contenu d'un objet par composant (`container`, `bundle_contents`, `charged_projectiles`) ; `None` s'il ne
    /// le porte pas.
    fn contents_of(&self, st: &Stack, component: &str) -> Result<Option<Vec<Stack>>, String> {
        Ok(match component {
            "container" if shared::jubako::is_item(st.id) => Some(self.jubako.get(&st.art).map(|s| s.iter().flatten().copied().collect()).unwrap_or_default()),
            "bundle_contents" if shared::kinchaku::is(st.id) => Some(self.bags.get(&st.art).cloned().unwrap_or_default()),
            "charged_projectiles" if st.id == items::DOKYU => Some(items::dokyu_loaded(st).map(|(a, n)| vec![a; n as usize]).unwrap_or_default()),
            "container" | "bundle_contents" | "charged_projectiles" => None,
            other => return Err(format!("Contenu inconnu : {other} (container, bundle_contents, charged_projectiles)")),
        })
    }

    /// L'objet avec ce contenu (s'il porte ce composant).
    fn put_contents(&mut self, st: Stack, component: &str, list: Vec<Stack>) -> Result<Stack, String> {
        Ok(match component {
            "container" if shared::jubako::is_item(st.id) => {
                let mut slots: Vec<items::Slot> = list.into_iter().take(27).map(Some).collect();
                slots.resize(27, None);
                let key = shared::jubako::key(&slots);
                if key != 0 {
                    self.jubako.entry(key).or_insert(slots);
                }
                Stack { art: key, ..st }
            }
            "bundle_contents" if shared::kinchaku::is(st.id) => {
                let key = shared::kinchaku::key(&list);
                if key != 0 {
                    self.bags.entry(key).or_insert(list);
                }
                Stack { art: key, ..st }
            }
            "charged_projectiles" if st.id == items::DOKYU => match list.first() {
                Some(a) => Stack { art: items::dokyu_load(a, list.len().min(255) as u8), ..st },
                None => Stack { art: 0, ..st },
            },
            "container" | "bundle_contents" | "charged_projectiles" => st,
            other => return Err(format!("Contenu inconnu : {other} (container, bundle_contents, charged_projectiles)")),
        })
    }

    /// Une entree de butin (LootPoolEntries) : ce qu'elle donne s'ajoute a `out` ; faux si ses conditions ne
    /// passent pas.
    fn loot_entry(&mut self, who: u32, e: &Value, out: &mut Vec<Stack>) -> Result<bool, String> {
        if let Some(Value::Array(list)) = e.get("conditions") {
            for c in list {
                if !self.loot_condition(c)? {
                    return Ok(false);
                }
            }
        }
        let children = || e.get("children").and_then(|x| x.as_array()).cloned().unwrap_or_default();
        let kind = e.get("type").and_then(|x| x.as_str()).map_or("item", bare).to_string();
        let functions = |st: Stack, srv: &mut Server| -> Result<Option<Stack>, String> {
            match e.get("functions") {
                Some(Value::Array(fs)) => srv.item_functions(who, st, fs),
                _ => Ok(Some(st)),
            }
        };
        match kind.as_str() {
            "item" => {
                let w = e.get("name").and_then(|x| x.as_str()).ok_or("Entrée sans « name »")?;
                let id = cmd::item_from(bare(w)).ok_or_else(|| format!("Objet inconnu : {w}"))?;
                if let Some(st) = functions(Stack::new(id, 1), self)? {
                    out.push(st);
                }
            }
            "loot_table" => {
                let w = e.get("value").or_else(|| e.get("name")).and_then(|x| x.as_str()).ok_or("Entrée sans « value »")?;
                let loot: Vec<Stack> = match crate::fiche::loot_table(w) {
                    Some(crate::fiche::Table::Vault) => shared::shiren::vault_loot(&mut self.rng, false),
                    Some(crate::fiche::Table::Chest(dim, t)) => {
                        let p = [self.rng.range(-1_000_000, 1_000_000), self.rng.range(0, 300), self.rng.range(-1_000_000, 1_000_000)];
                        shared::gen::chest_loot(dim, self.world.graine(), p, t).into_iter().flatten().collect()
                    }
                    None => return Err(format!("Table inconnue : {w}")),
                };
                for st in loot {
                    if let Some(st) = functions(st, self)? {
                        out.push(st);
                    }
                }
            }
            "empty" => {}
            "alternatives" => {
                for c in children() {
                    if self.loot_entry(who, &c, out)? {
                        break;
                    }
                }
            }
            "group" => {
                for c in children() {
                    self.loot_entry(who, &c, out)?;
                }
            }
            "sequence" => {
                for c in children() {
                    if !self.loot_entry(who, &c, out)? {
                        break;
                    }
                }
            }
            "tag" => return Err("Les entrées « tag » demandent des étiquettes d'objets, qu'Epicube n'a pas".into()),
            "dynamic" => return Err("Les entrées « dynamic » demandent un bloc, que /objet ne fournit pas".into()),
            other => return Err(format!("Entrée inconnue : {other} (item, loot_table, empty, alternatives, group, sequence)")),
        }
        Ok(true)
    }

    /// Une condition de butin (LootItemConditions) que l'on sait juger sans contexte de bloc ni d'entite.
    fn loot_condition(&mut self, c: &Value) -> Result<bool, String> {
        let name = c.get("condition").and_then(|x| x.as_str()).map(bare).ok_or("Condition sans « condition »")?;
        let terms = || c.get("terms").and_then(|x| x.as_array()).cloned().unwrap_or_default();
        match name {
            "random_chance" => {
                let p = self.loot_num(c.get("chance").ok_or("random_chance sans « chance »")?, false)?;
                Ok(self.rng.d() < p)
            }
            "inverted" => Ok(!self.loot_condition(c.get("term").ok_or("inverted sans « term »")?)?),
            "all_of" => {
                for t in terms() {
                    if !self.loot_condition(&t)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            "any_of" => {
                for t in terms() {
                    if self.loot_condition(&t)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            "value_check" => {
                let v = self.loot_num(c.get("value").ok_or("value_check sans « value »")?, true)?;
                match c.get("range").ok_or("value_check sans « range »")? {
                    Value::Object(m) => {
                        let lo = match m.get("min") { Some(x) => self.loot_num(x, true)?, None => f64::MIN };
                        let hi = match m.get("max") { Some(x) => self.loot_num(x, true)?, None => f64::MAX };
                        Ok(lo <= v && v <= hi)
                    }
                    r => Ok(Some(v) == r.as_f64()),
                }
            }
            other => Err(format!("Condition que /objet ne sait pas juger : {other} (random_chance, inverted, all_of, any_of, value_check)")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn player(srv: &mut Server) {
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [0.5, 80.0, 0.5]);
        c.ready = true;
        c.name = "Ren".into();
        srv.clients.insert(1, c);
    }

    fn hold(srv: &mut Server, st: Stack) {
        let c = srv.clients.get_mut(&1).unwrap();
        let k = c.sel;
        c.inv[k] = Some(st);
    }

    fn held(srv: &Server) -> Stack {
        let c = &srv.clients[&1];
        c.inv[c.sel].unwrap()
    }

    fn modify(srv: &mut Server, f: &str) -> Result<String, String> {
        srv.cmd_item(1, &["modifier", "entite", "@s", "main", f])
    }

    #[test]
    fn names_like_minecraft() {
        assert_eq!(pattern_of("minecraft:stripe_bottom"), Some(shared::nobori::STRIPE_BOTTOM));
        assert_eq!(pattern_of("skull"), Some(shared::nobori::DOKURO));
        assert_eq!(pattern_of("kiku"), Some(shared::nobori::KIKU));
        assert_eq!(pattern_of("guster"), Some(shared::nobori::KAZE));
        assert_eq!(dye_of("minecraft:light_blue"), Some(3));
        assert_eq!(dye_of("rouge"), Some(14));
        assert_eq!(nearest_dye(shared::dyes::RGB[11]), 11);
    }

    /// Les fonctions de G100 sur l'objet en main : tete, banniere, bouclier, fusee, etoile, livres, contenus et
    /// carte ; ce qui ne porte pas le composant reste tel quel.
    #[test]
    fn content_functions_like_minecraft() {
        let mut srv = Server::new(63, None);
        player(&mut srv);
        // La tete prend le profil du joueur ; une autre tete, rien.
        hold(&mut srv, Stack::new(shared::dokuro::HITO as items::Id, 1));
        modify(&mut srv, r#"{function:"fill_player_head",entity:"this"}"#).unwrap();
        assert_eq!(held(&srv).art, shared::dokuro::profile_key("Ren"));
        hold(&mut srv, Stack::new(shared::dokuro::ONI as items::Id, 1));
        modify(&mut srv, r#"{function:"fill_player_head",entity:"this"}"#).unwrap();
        assert_eq!(held(&srv).art, 0);
        // La banniere : des motifs, ajoutes ou remplaces.
        let banner = shared::dyes::banner(shared::dyes::WHITE) as items::Id;
        hold(&mut srv, Stack::new(banner, 1));
        modify(&mut srv, r#"{function:"set_banner_pattern",append:true,patterns:[{pattern:"minecraft:cross",color:"red"}]}"#).unwrap();
        modify(&mut srv, r#"{function:"set_banner_pattern",append:true,patterns:[{pattern:"border",color:"black"}]}"#).unwrap();
        assert_eq!(shared::nobori::unpack(held(&srv).art), vec![(shared::nobori::CROSS, 14), (shared::nobori::BORDER, 15)]);
        modify(&mut srv, r#"{function:"set_banner_pattern",append:false,patterns:[{pattern:"globe",color:"blue"}]}"#).unwrap();
        assert_eq!(shared::nobori::unpack(held(&srv).art), vec![(shared::nobori::GLOBE, 11)]);
        assert!(modify(&mut srv, r#"{function:"set_banner_pattern",patterns:[]}"#).is_err());
        // Le bouclier garde son fond.
        hold(&mut srv, Stack { art: shared::nobori::shield_art(4, 0), ..Stack::new(items::SHIELD, 1) });
        modify(&mut srv, r#"{function:"set_banner_pattern",append:true,patterns:[{pattern:"circle",color:"white"}]}"#).unwrap();
        assert_eq!((shared::nobori::shield_base(held(&srv).art), shared::nobori::unpack(held(&srv).art)), (Some(4), vec![(shared::nobori::CIRCLE, 0)]));
        // La fusee : ses etoiles et sa duree de vol ; l'etoile, ses champs.
        hold(&mut srv, Stack::new(items::HANABI, 3));
        modify(&mut srv, r#"{function:"set_fireworks",flight_duration:3,explosions:{values:[{shape:"star",colors:[11546150],has_trail:true}],mode:"append"}}"#).unwrap();
        let st = held(&srv);
        assert_eq!(shared::hanabi::flight(st.art), 3);
        let stars = shared::hanabi::stars(st.art);
        assert_eq!((stars.len(), stars[0].shape, stars[0].trail), (1, shared::hanabi::STAR, true));
        assert_eq!(stars[0].colors, 1 << nearest_dye(11546150));
        hold(&mut srv, Stack::new(items::HANABI_BOSHI, 1));
        modify(&mut srv, r#"{function:"set_firework_explosion",shape:"creeper",colors:["red"],fade_colors:["white"],twinkle:true}"#).unwrap();
        let s = shared::hanabi::Star::from_code(held(&srv).art);
        assert_eq!((s.shape, s.colors, s.fades, s.twinkle, s.trail), (shared::hanabi::MASK, 1 << 14, 1, true, false));
        // Les livres : pages du cahier, pages et couverture du soshi.
        hold(&mut srv, Stack::new(items::WRITABLE_BOOK, 1));
        modify(&mut srv, r#"{function:"set_writable_book_pages",pages:["un","deux"],mode:"replace_all"}"#).unwrap();
        modify(&mut srv, r#"{function:"set_writable_book_pages",pages:[{raw:"zero"}],mode:"insert",offset:0}"#).unwrap();
        assert_eq!(srv.books[&shared::soshi::content(held(&srv).art)].pages, vec!["zero", "un", "deux"]);
        hold(&mut srv, Stack::new(items::WRITTEN_BOOK, 1));
        modify(&mut srv, r#"{function:"set_written_book_pages",pages:['{"text":"Il était","color":"red"}'],mode:"append"}"#).unwrap();
        modify(&mut srv, r#"{function:"set_book_cover",title:"Contes",author:"Ren",generation:1}"#).unwrap();
        let st = held(&srv);
        let book = &srv.books[&shared::soshi::content(st.art)];
        assert_eq!((book.title.as_str(), book.author.as_str(), shared::soshi::generation(st.art)), ("Contes", "Ren", 1));
        assert_eq!(shared::texte::strip(&book.pages[0]), "Il était");
        assert!(modify(&mut srv, r#"{function:"set_book_cover",title:"Un titre beaucoup trop long pour un soshi"}"#).is_err());
        let w = |t: &str| t.replace("STICK", &cmd::item_word(items::STICK)).replace("STONE", &cmd::item_word(shared::blocks::STONE as items::Id)).replace("DIAMOND", &cmd::item_word(items::DIAMOND)).replace("ARROW", &cmd::item_word(items::ARROW));
        // Le contenu d'une bourse, d'un jubako, d'un dokyu ; puis modifie.
        hold(&mut srv, Stack::new(shared::kinchaku::KINCHAKU, 1));
        modify(&mut srv, &w(r#"{function:"set_contents",component:"bundle_contents",entries:[{type:"item",name:"STICK",functions:[{function:"set_count",count:5}]},{type:"empty"},{type:"alternatives",children:[{type:"item",name:"STONE",conditions:[{condition:"random_chance",chance:0}]},{type:"item",name:"DIAMOND"}]}]}"#)).unwrap();
        let bag = srv.bags[&held(&srv).art].clone();
        assert_eq!(bag.iter().map(|s| (s.id, s.n)).collect::<Vec<_>>(), vec![(items::STICK, 5), (items::DIAMOND, 1)]);
        modify(&mut srv, &w(r#"{function:"modify_contents",component:"bundle_contents",modifier:{function:"set_count",count:2}}"#)).unwrap();
        assert!(srv.bags[&held(&srv).art].iter().all(|s| s.n == 2));
        let shulker = shared::jubako::START as items::Id;
        hold(&mut srv, Stack::new(shulker, 1));
        modify(&mut srv, &w(r#"{function:"set_contents",component:"container",entries:[{type:"group",children:[{type:"item",name:"STICK"},{type:"item",name:"DIAMOND"}]}]}"#)).unwrap();
        let slots = &srv.jubako[&held(&srv).art];
        assert_eq!((slots.len(), slots[0].map(|s| s.id), slots[1].map(|s| s.id)), (27, Some(items::STICK), Some(items::DIAMOND)));
        hold(&mut srv, Stack::new(items::DOKYU, 1));
        modify(&mut srv, &w(r#"{function:"set_contents",component:"charged_projectiles",entries:[{type:"item",name:"ARROW"}]}"#)).unwrap();
        assert_eq!(items::dokyu_loaded(&held(&srv)).map(|(a, n)| (a.id, n)), Some((items::ARROW, 1)));
        // Ce qui ne porte pas le composant reste tel quel ; un composant inconnu, une erreur.
        hold(&mut srv, Stack::new(items::STICK, 4));
        modify(&mut srv, &w(r#"{function:"set_contents",component:"container",entries:[{type:"item",name:"STICK"}]}"#)).unwrap();
        assert_eq!(held(&srv), Stack::new(items::STICK, 4));
        assert!(modify(&mut srv, r#"{function:"set_contents",component:"pot_decorations",entries:[]}"#).is_err());
        assert!(modify(&mut srv, r#"{function:"set_contents",component:"container",entries:[{type:"tag",name:"logs"}]}"#).is_err());
        // La carte : une etiquette et un embleme connus ; sur un ezu vierge seulement.
        hold(&mut srv, Stack::new(items::EZU_SHIRO, 1));
        assert!(modify(&mut srv, r#"{function:"exploration_map",destination:"on_nowhere_maps"}"#).is_err());
        modify(&mut srv, r#"{function:"exploration_map",destination:"on_treasure_maps",decoration:"red_x",zoom:1,skip_existing_chunks:false}"#).unwrap();
        assert!(matches!(held(&srv).id, items::EZU | items::EZU_SHIRO));
        let _ = json!({});
    }
}
