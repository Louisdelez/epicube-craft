//! G11 : les droits d'aventure d'un objet (les composants `can_break` et `can_place_on` de Minecraft 26.3,
//! AdventureModePredicate). En mode aventure, on ne casse un bloc qu'avec un objet qui le permet, et on ne pose un bloc
//! que contre un bloc que l'objet nomme.
//!
//! Un objet porte la cle de ses droits (`Stack::rights`) ; le texte des droits se garde avec les noms (`noms.bin`) et
//! va aux clients de la meme facon. Il s'ecrit `casser=pierre|terre;poser_sur=herbe` (les noms de blocs de
//! `/poser`, ou leur nom anglais), et se donne avec `/donner` : `/donner pioche_de_fer[casser=pierre] 1`.
//!
//! G99 : le meme texte porte les autres composants libres de l'objet : `lore`, `custom_data`, `attribute_modifiers`,
//! `tooltip_display`, `custom_model_data` et `container_loot` (`lore=…;donnees=…;attributs=…;cacher=…;
//! info_bulle_cachee=1;modele=…;butin=…`), leurs valeurs echappees (`%3B` pour `;`, etc.).
use crate::blocks::B;

/// Les groupes d'emplacements d'un modificateur (EquipmentSlotGroup).
pub const SLOTS: [&str; 11] = ["any", "mainhand", "offhand", "hand", "feet", "legs", "chest", "head", "armor", "body", "saddle"];
pub const SLOTS_FR: [&str; 11] = ["Partout", "Dans la main principale", "Dans la main secondaire", "En main", "Aux pieds", "Aux jambes", "Sur le corps", "Sur la tête", "Porté", "Sur le corps de la monture", "En selle"];
pub const ANY: u8 = 0;
pub const MAINHAND: u8 = 1;
pub const OFFHAND: u8 = 2;
pub const HAND: u8 = 3;
pub const FEET: u8 = 4;
pub const LEGS: u8 = 5;
pub const CHEST: u8 = 6;
pub const HEAD: u8 = 7;
pub const ARMOR: u8 = 8;

/// Le groupe d'emplacements d'un mot (nom de Minecraft).
pub fn slot_group(word: &str) -> Option<u8> {
    let w = crate::selecteur::bare(word.trim().trim_matches('"'));
    SLOTS.iter().position(|s| *s == w).map(|k| k as u8)
}

/// Le groupe vaut-il pour cet emplacement (0 a 3 : tete, torse, jambes, pieds ; 4 : main principale ; 5 : secondaire) ?
pub fn slot_matches(group: u8, slot: u8) -> bool {
    match group {
        ANY => true,
        MAINHAND => slot == 4,
        OFFHAND => slot == 5,
        HAND => slot >= 4,
        ARMOR => slot < 4,
        HEAD => slot == 0,
        CHEST => slot == 1,
        LEGS => slot == 2,
        FEET => slot == 3,
        _ => false,
    }
}

/// Un modificateur d'attribut porte par l'objet (ItemAttributeModifiers.Entry).
#[derive(Clone, Debug, PartialEq)]
pub struct ItemAttr {
    pub attr: usize,
    pub id: String,
    pub amount: f64,
    pub op: u8,
    pub slot: u8,
}

/// Les modificateurs qu'un objet a de lui-meme (ceux que remplacent les siens) : degats et cadence d'une arme,
/// armure, robustesse et resistance au recul d'une piece d'armure.
pub fn default_attrs(id: crate::items::Id) -> Vec<ItemAttr> {
    use crate::zokusei as zk;
    let one = |attr: usize, id: &str, amount: f64, slot: u8| ItemAttr { attr, id: format!("minecraft:{id}"), amount, op: 0, slot };
    let mut out = Vec::new();
    if let Some(k) = crate::items::armor_slot_of(id).filter(|k| *k < 4) {
        let (points, tough, steady) = crate::items::defense(&[Some(crate::items::Stack::new(id, 1))]);
        let slot = HEAD - k;
        let name = ["armor.helmet", "armor.chestplate", "armor.leggings", "armor.boots"][k as usize];
        for (attr, v) in [(zk::ARMOR, points), (zk::ARMOR_TOUGHNESS, tough), (zk::KNOCKBACK_RESISTANCE, steady)] {
            if v > 0.0 {
                out.push(one(attr, name, v, slot));
            }
        }
    }
    let w = crate::items::weapon(Some(id));
    let fist = crate::items::weapon(None);
    if w.wear > 0 {
        out.push(one(zk::ATTACK_DAMAGE, "base_attack_damage", w.dmg - fist.dmg, MAINHAND));
        out.push(one(zk::ATTACK_SPEED, "base_attack_speed", w.speed - fist.speed, MAINHAND));
    }
    out
}

/// Le nom d'un attribut tel qu'il se lit.
pub fn attr_label(a: usize) -> String {
    let mut t = format!("_{}_", crate::zokusei::DEFS[a].fr).replace("_l_", " l'").replace("_d_", " d'").replace('_', " ");
    for (from, to) in [("degats", "dégâts"), ("gravite", "gravité"), ("efficacite", "efficacité"), ("portee", "portée"), ("duree", "durée"), ("resistance", "résistance"), ("camera", "caméra"), ("reception", "réception"), ("emission", "émission"), ("appat", "appât")] {
        t = t.replace(from, to);
    }
    let t = t.trim().replace("' ", "'");
    let mut c = t.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// Les lignes des modificateurs d'un objet dans son info-bulle (ItemAttributeModifiers.addToTooltip) : par groupe
/// d'emplacements, ceux de l'objet en vert (la base du joueur comprise), les autres en bleu, ou en rouge s'ils otent.
pub fn attr_lines(list: &[ItemAttr]) -> Vec<String> {
    let num = |v: f64| {
        let t = format!("{:.2}", v);
        t.trim_end_matches('0').trim_end_matches('.').to_string()
    };
    let mut out = Vec::new();
    for g in 0..SLOTS.len() as u8 {
        let here: Vec<&ItemAttr> = list.iter().filter(|a| a.slot == g).collect();
        if here.is_empty() {
            continue;
        }
        out.push(String::new());
        out.push(format!("§7{} :", SLOTS_FR[g as usize]));
        for a in here {
            let base = a.op == 0 && matches!(a.id.as_str(), "minecraft:base_attack_damage" | "minecraft:base_attack_speed");
            let (v, pct) = if a.op == 0 { (a.amount, "") } else { (a.amount * 100.0, " %") };
            let name = attr_label(a.attr);
            if base {
                out.push(format!("§2 {}{pct} {name}", num(v + crate::zokusei::player_base(a.attr))));
            } else if a.amount > 0.0 {
                out.push(format!("§9+{}{pct} {name}", num(v)));
            } else if a.amount < 0.0 {
                out.push(format!("§c-{}{pct} {name}", num(-v)));
            }
        }
    }
    out
}

/// Les droits d'un objet, et ses composants libres (G99).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rights {
    /// Les blocs qu'il casse en aventure (can_break).
    pub can_break: Vec<B>,
    /// Les blocs contre lesquels il se pose en aventure (can_place_on).
    pub can_place_on: Vec<B>,
    /// Ses lignes de description (lore), codes de couleur compris.
    pub lore: Vec<String>,
    /// Ses donnees libres (custom_data) : un compose, en JSON compact ; vide : aucune.
    pub custom_data: String,
    /// Ses modificateurs d'attributs (attribute_modifiers) : quand il y en a, ils remplacent ceux de l'objet.
    pub attributes: Vec<ItemAttr>,
    /// Son info-bulle (tooltip_display) : cachee toute entiere, ou ces composants caches.
    pub hide_tooltip: bool,
    pub hidden: Vec<String>,
    /// Ses donnees de modele (custom_model_data), en JSON compact.
    pub model_data: String,
    /// La table de butin de ce qu'il pose (container_loot) : `table@graine`.
    pub loot: String,
}

/// Echappe une valeur du texte des composants.
pub fn esc(v: &str) -> String {
    let mut out = String::new();
    for c in v.chars() {
        match c {
            '%' => out.push_str("%25"),
            ';' => out.push_str("%3B"),
            ',' => out.push_str("%2C"),
            '|' => out.push_str("%7C"),
            '=' => out.push_str("%3D"),
            ':' => out.push_str("%3A"),
            '\n' => out.push_str("%0A"),
            c => out.push(c),
        }
    }
    out
}

/// L'inverse de `esc`.
pub fn unesc(v: &str) -> String {
    let mut out = String::new();
    let mut rest = v;
    while let Some(k) = rest.find('%') {
        out.push_str(&rest[..k]);
        match rest.get(k + 1..k + 3).and_then(|h| u8::from_str_radix(h, 16).ok()) {
            Some(b) => {
                out.push(b as char);
                rest = &rest[k + 3..];
            }
            None => {
                out.push('%');
                rest = &rest[k + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

impl Rights {
    pub fn is_empty(&self) -> bool {
        self.can_break.is_empty() && self.can_place_on.is_empty() && self.lore.is_empty() && self.custom_data.is_empty() && self.attributes.is_empty() && !self.hide_tooltip && self.hidden.is_empty() && self.model_data.is_empty() && self.loot.is_empty()
    }

    /// Ce composant est-il cache de l'info-bulle (nom de Minecraft, sans espace de noms) ?
    pub fn hides(&self, component: &str) -> bool {
        self.hide_tooltip || self.hidden.iter().any(|h| h == component)
    }

    /// Le texte des droits (sa forme gardee).
    pub fn text(&self) -> String {
        let list = |v: &[B]| v.iter().map(|b| crate::commands::item_word(*b as crate::items::Id)).collect::<Vec<_>>().join("|");
        let mut parts = Vec::new();
        if !self.can_break.is_empty() {
            parts.push(format!("casser={}", list(&self.can_break)));
        }
        if !self.can_place_on.is_empty() {
            parts.push(format!("poser_sur={}", list(&self.can_place_on)));
        }
        if !self.lore.is_empty() {
            parts.push(format!("lore={}", self.lore.iter().map(|l| esc(l)).collect::<Vec<_>>().join("|")));
        }
        if !self.custom_data.is_empty() {
            parts.push(format!("donnees={}", esc(&self.custom_data)));
        }
        if !self.attributes.is_empty() {
            let one = |a: &ItemAttr| format!("{}:{}:{}:{}:{}", crate::zokusei::DEFS[a.attr].key, esc(&a.id), a.amount, a.op, SLOTS[a.slot as usize % SLOTS.len()]);
            parts.push(format!("attributs={}", self.attributes.iter().map(one).collect::<Vec<_>>().join("|")));
        }
        if self.hide_tooltip {
            parts.push("info_bulle_cachee=1".into());
        }
        if !self.hidden.is_empty() {
            parts.push(format!("cacher={}", self.hidden.iter().map(|h| esc(h)).collect::<Vec<_>>().join("|")));
        }
        if !self.model_data.is_empty() {
            parts.push(format!("modele={}", esc(&self.model_data)));
        }
        if !self.loot.is_empty() {
            parts.push(format!("butin={}", esc(&self.loot)));
        }
        parts.join(";")
    }

    /// Ce bloc se casse-t-il avec cet objet, en aventure ?
    pub fn breaks(&self, b: B) -> bool {
        self.can_break.contains(&b)
    }

    /// Un bloc se pose-t-il contre celui-ci avec cet objet, en aventure ?
    pub fn places_on(&self, b: B) -> bool {
        self.can_place_on.contains(&b)
    }
}

/// Un resolveur muet : le lore ne se resout pas (les selecteurs restent ecrits).
struct Plain;
impl crate::texte::Resolver for Plain {
    fn selector(&mut self, sel: &str) -> String {
        sel.to_string()
    }
    fn score(&mut self, _: &str, _: &str) -> String {
        String::new()
    }
}

/// Une ligne de texte (un composant de Minecraft, en JSON ou en SNBT, ou un texte brut), en ligne a codes.
pub fn text_line(v: &serde_json::Value) -> String {
    use serde_json::Value as V;
    match v {
        V::String(s) => {
            let t = s.trim();
            if t.starts_with('{') || t.starts_with('[') || t.starts_with('"') {
                crate::texte::render_text(t, &mut Plain)
            } else {
                s.clone()
            }
        }
        other => crate::texte::render(other, &mut Plain),
    }
}

/// Le nom d'un composant, sans espace de noms.
pub fn component_name(word: &str) -> String {
    crate::selecteur::bare(word.trim().trim_matches('"')).to_string()
}

/// Les modificateurs d'une valeur (ItemAttributeModifiers : `[{type, id, amount, operation, slot}]`).
pub fn attrs_of(v: &serde_json::Value) -> Result<Vec<ItemAttr>, String> {
    let list = match v {
        serde_json::Value::Array(a) => a.clone(),
        serde_json::Value::Object(m) => m.get("modifiers").and_then(|x| x.as_array()).cloned().unwrap_or_else(|| vec![v.clone()]),
        _ => return Err("Modificateurs attendus : [{type, id, amount, operation, slot}]".into()),
    };
    let mut out = Vec::new();
    for e in &list {
        let word = e.get("type").or_else(|| e.get("attribute")).and_then(|x| x.as_str()).ok_or("Modificateur sans « type »")?;
        let attr = crate::zokusei::find(word).ok_or_else(|| format!("Attribut inconnu : {word}"))?;
        let id = crate::zokusei::modifier_id(e.get("id").and_then(|x| x.as_str()).ok_or("Modificateur sans « id »")?);
        let amount = e.get("amount").and_then(|x| x.as_f64()).ok_or("Modificateur sans « amount »")?;
        let op = op_of(e.get("operation").and_then(|x| x.as_str()).unwrap_or("add_value"))?;
        let slot = match e.get("slot") {
            None => ANY,
            Some(s) => slot_group(s.as_str().unwrap_or_default()).ok_or_else(|| format!("Emplacement inconnu : {s}"))?,
        };
        out.push(ItemAttr { attr, id, amount, op, slot });
    }
    Ok(out)
}

/// Une operation de modificateur (AttributeModifier.Operation), en anglais ou en francais.
pub fn op_of(word: &str) -> Result<u8, String> {
    let w = component_name(word);
    crate::zokusei::OPS.iter().position(|o| *o == w).or_else(|| crate::zokusei::OPS_FR.iter().position(|o| *o == w)).map(|k| k as u8).ok_or_else(|| format!("Opération inconnue : {word}"))
}

/// Donne a l'objet un composant libre (lore, custom_data, attribute_modifiers, tooltip_display, custom_model_data,
/// container_loot) ; faux si ce n'en est pas un.
pub fn set_component(r: &mut Rights, key: &str, v: &serde_json::Value) -> Result<bool, String> {
    use serde_json::Value as V;
    match component_name(key).as_str() {
        "lore" => {
            let V::Array(list) = v else { return Err("lore : une liste de lignes est attendue".into()) };
            if list.len() > 256 {
                return Err("lore : 256 lignes au plus".into());
            }
            r.lore = list.iter().map(text_line).collect();
        }
        "custom_data" | "donnees" => {
            let v = match v {
                V::String(s) => crate::snbt::parse(s)?,
                v => v.clone(),
            };
            if !v.is_object() {
                return Err("custom_data : un composé est attendu".into());
            }
            r.custom_data = if v.as_object().is_some_and(|m| m.is_empty()) { String::new() } else { v.to_string() };
        }
        "attribute_modifiers" | "attributs" => r.attributes = attrs_of(v)?,
        "tooltip_display" | "info_bulle" => {
            r.hide_tooltip = v.get("hide_tooltip").and_then(|x| x.as_bool()).unwrap_or(false);
            r.hidden = v.get("hidden_components").and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(component_name)).collect()).unwrap_or_default();
        }
        "custom_model_data" | "modele" => r.model_data = if v.as_object().is_some_and(|m| m.is_empty()) { String::new() } else { v.to_string() },
        "container_loot" | "butin" => {
            let table = v.get("loot_table").and_then(|x| x.as_str()).ok_or("container_loot sans « loot_table »")?;
            let seed = v.get("seed").and_then(|x| x.as_i64()).unwrap_or(0);
            r.loot = format!("{table}@{seed}");
        }
        _ => return Ok(false),
    }
    Ok(true)
}

/// Les composants libres de l'objet, en valeurs (pour `/donnees`), sous leurs noms de Minecraft.
pub fn component_values(r: &Rights) -> serde_json::Map<String, serde_json::Value> {
    use serde_json::json;
    let mut m = serde_json::Map::new();
    if !r.lore.is_empty() {
        m.insert("lore".into(), json!(r.lore));
    }
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&r.custom_data) {
        m.insert("custom_data".into(), v);
    }
    if !r.attributes.is_empty() {
        let list: Vec<serde_json::Value> = r.attributes.iter().map(|a| json!({"type": crate::zokusei::DEFS[a.attr].key, "id": a.id, "amount": a.amount, "operation": crate::zokusei::OPS[a.op as usize % 3], "slot": SLOTS[a.slot as usize % SLOTS.len()]})).collect();
        m.insert("attribute_modifiers".into(), json!(list));
    }
    if r.hide_tooltip || !r.hidden.is_empty() {
        m.insert("tooltip_display".into(), json!({"hide_tooltip": r.hide_tooltip, "hidden_components": r.hidden}));
    }
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&r.model_data) {
        m.insert("custom_model_data".into(), v);
    }
    if let Some((t, seed)) = r.loot.rsplit_once('@') {
        m.insert("container_loot".into(), json!({"loot_table": t, "seed": seed.parse::<i64>().unwrap_or(0)}));
    }
    m
}

/// Lit des droits (`casser=...;poser_sur=...`, separes par `;` ou `,`).
pub fn parse(text: &str) -> Result<Rights, String> {
    let mut r = Rights::default();
    for part in text.split([';', ',']).map(str::trim).filter(|p| !p.is_empty()) {
        let (k, v) = part.split_once('=').ok_or_else(|| format!("Droit mal ecrit : {part} (casser=... ou poser_sur=...)"))?;
        let blocks = || v.split('|').map(str::trim).filter(|w| !w.is_empty()).map(|w| crate::commands::block_from(w).ok_or_else(|| format!("Bloc inconnu : {w}"))).collect::<Result<Vec<B>, String>>();
        let words = || v.split('|').filter(|w| !w.is_empty()).map(unesc).collect::<Vec<String>>();
        match crate::commands::plain(k).as_str() {
            "casser" | "can_break" | "peut_casser" => r.can_break.extend(blocks()?),
            "poser_sur" | "can_place_on" | "peut_poser_sur" => r.can_place_on.extend(blocks()?),
            "lore" => r.lore = v.split('|').map(unesc).collect(),
            "donnees" => r.custom_data = unesc(v),
            "attributs" => {
                for one in v.split('|').filter(|w| !w.is_empty()) {
                    let f: Vec<&str> = one.split(':').collect();
                    let [a, id, amount, op, slot] = f[..] else { return Err(format!("Modificateur mal ecrit : {one}")) };
                    let attr = crate::zokusei::find(a).ok_or_else(|| format!("Attribut inconnu : {a}"))?;
                    let amount = amount.parse::<f64>().map_err(|_| format!("Valeur invalide : {amount}"))?;
                    r.attributes.push(ItemAttr { attr, id: unesc(id), amount, op: op.parse::<u8>().unwrap_or(0).min(2), slot: slot_group(slot).unwrap_or(ANY) });
                }
            }
            "info_bulle_cachee" => r.hide_tooltip = v == "1",
            "cacher" => r.hidden = words(),
            "modele" => r.model_data = unesc(v),
            "butin" => r.loot = unesc(v),
            other => return Err(format!("Droit inconnu : {other} (casser ou poser_sur)")),
        }
    }
    r.can_break.dedup();
    r.can_place_on.dedup();
    Ok(r)
}

/// La cle de droits (jamais 0, qui veut dire « aucun droit »), dans un autre espace que les noms.
pub fn key(r: &Rights) -> u64 {
    let mut h: u64 = 0x6176_656e_7475_7265;
    for byte in r.text().bytes() {
        h ^= byte as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h.max(1)
}

/// Separe le nom d'un objet de ses droits entre crochets : `pioche_de_fer[casser=pierre]`.
pub fn split(word: &str) -> (&str, Option<&str>) {
    match word.split_once('[') {
        Some((name, rest)) => (name, Some(rest.trim_end_matches(']'))),
        None => (word, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::*;

    #[test]
    fn rights_are_read_written_and_keyed() {
        let r = parse("casser=pierre|terre;poser_sur=herbe").unwrap();
        assert_eq!((r.can_break.clone(), r.can_place_on.clone()), (vec![STONE, DIRT], vec![GRASS]));
        assert!(r.breaks(STONE) && !r.breaks(GRASS) && r.places_on(GRASS));
        assert_eq!(parse(&r.text()).unwrap(), r);
        assert_ne!(key(&r), 0);
        assert_ne!(key(&r), key(&parse("casser=pierre").unwrap()));
        assert!(parse("casser=nimporte").is_err() && parse("voler=pierre").is_err());
        assert_eq!(split("pioche_de_fer[casser=pierre]"), ("pioche_de_fer", Some("casser=pierre")));
        assert_eq!(split("pierre"), ("pierre", None));
        // G99 : les composants libres traversent le texte, quels que soient leurs caracteres.
        let full = Rights {
            lore: vec!["§5Une lame; ancienne".into(), "a=b|c:d, 100%".into()],
            custom_data: r#"{"a":1,"b":"x;y"}"#.into(),
            attributes: vec![ItemAttr { attr: crate::zokusei::ATTACK_DAMAGE, id: "epicube:lame".into(), amount: 5.5, op: 0, slot: MAINHAND }],
            hide_tooltip: false,
            hidden: vec!["enchantments".into()],
            model_data: r#"{"floats":[1.0]}"#.into(),
            loot: "epicube:chests/kura@7".into(),
            ..r.clone()
        };
        assert_eq!(parse(&full.text()).unwrap(), full);
        assert!(full.hides("enchantments") && !full.hides("lore"));
        assert!(slot_matches(HAND, 5) && slot_matches(ARMOR, 2) && !slot_matches(MAINHAND, 5) && slot_matches(FEET, 3));
        // Les composants en valeurs, comme /donner, /objet et /donnees les lisent et les ecrivent.
        let mut c = Rights::default();
        let v = crate::snbt::parse(r#"[{type:"attack_damage",id:"lame",amount:5,operation:"add_value",slot:"mainhand"}]"#).unwrap();
        assert!(set_component(&mut c, "minecraft:attribute_modifiers", &v).unwrap());
        assert_eq!(c.attributes, vec![ItemAttr { attr: crate::zokusei::ATTACK_DAMAGE, id: "minecraft:lame".into(), amount: 5.0, op: 0, slot: MAINHAND }]);
        assert!(set_component(&mut c, "lore", &crate::snbt::parse(r#"["Ancienne",{text:"rouge",color:"red"}]"#).unwrap()).unwrap());
        assert_eq!(c.lore[0], "Ancienne");
        assert_eq!(crate::texte::strip(&c.lore[1]), "rouge");
        assert!(c.lore[1].starts_with("§c"));
        assert!(set_component(&mut c, "custom_data", &serde_json::json!("{a:1b}")).unwrap());
        assert!(set_component(&mut c, "container_loot", &serde_json::json!({"loot_table": "chests/x", "seed": 3})).unwrap());
        assert!(!set_component(&mut c, "minecraft:damage", &serde_json::json!(1)).unwrap());
        let back = component_values(&c);
        assert_eq!(back["container_loot"], serde_json::json!({"loot_table": "chests/x", "seed": 3}));
        assert_eq!(parse(&c.text()).unwrap(), c);
        // L'objet qui porte des droits les garde a l'ecriture.
        let st = crate::items::Stack { rights: key(&r), ..crate::items::Stack::new(crate::items::STICK, 3) };
        let back: crate::items::Stack = bincode::deserialize(&bincode::serialize(&st).unwrap()).unwrap();
        assert_eq!(back, st);
    }
}
